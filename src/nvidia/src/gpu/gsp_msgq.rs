//! NVIDIA `msgq` shared-memory message queues as CPU-RM drives them for GSP-RM.
//!
//! A faithful port of `src/nvidia/src/libraries/msgq/msgq.c` (595.99.02; identical apart from
//! comments to 580.178.04 `src/common/shared/msgq/msgq.c`) and of the queue-element layer in
//! `src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c` (`GspMsgQueuesInit`,
//! `GspMsgQueueSendCommand`, `GspMsgQueueReceiveStatus`).
//!
//! Layout of the one shared sysmem buffer (`_getMsgQueueParams` / `GspMsgQueuesInit`):
//!
//! ```text
//! +0                 page table: pageTableEntryCount little-endian u64 PAs, one per 4 KiB page
//! +pageTableSize     command queue (CPU TX):  msgqTxHeader | msgqRxHeader | 4 KiB entries
//! +cmdq + cmdqSize   status queue  (GSP TX):  msgqTxHeader | msgqRxHeader | 4 KiB entries
//! ```
//!
//! GSP-RM learns this layout from `GSP_ARGUMENTS_CACHED.messageQueueInitArguments`
//! ([`GspQueueLayout::init_arguments`]). Positions live only in the shared headers
//! (`writePtr` / `readPtr`); the `NV_PGSP_QUEUE_HEAD` register is just a doorbell that CPU-RM
//! writes `0` to after a send (`kgspSetCmdQueueHead_HAL(..., 0)`).
//!
//! Both sides create their TX queue with `MSGQ_FLAGS_SWAP_RX`, so each side's read pointer for
//! the *other* queue is stored in the RX header of its *own* TX queue page.
use super::gsp_rpc::{
    message_checksum, pack_message, GspAbiVersion, MessageQueueInitArguments, RpcHeader,
    MSG_ELEM_HEADER_BYTES, MSG_PAGE_BYTES, RPC_HEADER_BYTES,
};
use nv_rs_abi::NvStatus;

/// `MSGQ_VERSION` (`msgq_priv.h`).
pub const MSGQ_VERSION: u32 = 0;
/// `MSGQ_FLAGS_SWAP_RX` (`msgq.h`).
pub const MSGQ_FLAGS_SWAP_RX: u32 = 1;
/// `MSGQ_MSG_SIZE_MIN` (`msgq.h`).
pub const MSGQ_MSG_SIZE_MIN: u32 = 16;
/// `MSGQ_META_MIN_ALIGN` / `MSGQ_META_MAX_ALIGN` (`msgq.h`, log2).
pub const MSGQ_META_MIN_ALIGN: u32 = 3;
pub const MSGQ_META_MAX_ALIGN: u32 = 12;
/// `sizeof(msgqTxHeader)` / `sizeof(msgqRxHeader)`.
pub const MSGQ_TX_HEADER_BYTES: usize = 32;
pub const MSGQ_RX_HEADER_BYTES: usize = 4;
/// `offsetof(msgqTxHeader, writePtr)`.
pub const MSGQ_TX_WRITE_PTR_OFFSET: usize = 0x10;

/// `queueHeaderAlign` / `queueElementAlign` (log2) and element sizes CPU-RM uses
/// (`_getMsgQueueParams`; 580 has the same values as compile-time constants).
pub const GSP_QUEUE_HEADER_ALIGN: u32 = 4;
pub const GSP_QUEUE_ELEMENT_ALIGN: u32 = 12;
pub const GSP_QUEUE_ELEMENT_SIZE_MIN: usize = MSG_PAGE_BYTES;
pub const GSP_QUEUE_ELEMENT_SIZE_MAX: usize = 16 * MSG_PAGE_BYTES;
/// `sizeof(GSP_MSG_QUEUE_ELEMENT)`: the smallest valid message (element header + RPC header).
pub const GSP_MSG_QUEUE_ELEMENT_BYTES: usize = 0x50;
/// Default command / status queue sizes on silicon (`_getMsgQueueParams`).
pub const GSP_DEFAULT_CMDQ_BYTES: usize = 0x40000;
pub const GSP_DEFAULT_STATQ_BYTES: usize = 0x40000;

pub const NV_ERR_BUSY_RETRY: NvStatus = NvStatus(0x03);
pub const NV_ERR_INVALID_DATA: NvStatus = NvStatus(0x25);
pub const NV_ERR_INVALID_PARAM_STRUCT: NvStatus = NvStatus(0x3a);
pub const NV_ERR_INVALID_STATE: NvStatus = NvStatus(0x40);
pub const NV_ERR_NOT_READY: NvStatus = NvStatus(0x55);
pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xffff);

/// Byte access to the shared queue buffer, by offset from its start (the page table).
/// Implementations on non-coherent DMA must invalidate before `read` and flush after `write`.
pub trait QueueMemory {
    fn read(&mut self, offset: usize, out: &mut [u8]) -> Result<(), NvStatus>;
    fn write(&mut self, offset: usize, data: &[u8]) -> Result<(), NvStatus>;

    fn read_u32(&mut self, offset: usize) -> Result<u32, NvStatus> {
        let mut b = [0u8; 4];
        self.read(offset, &mut b)?;
        Ok(u32::from_le_bytes(b))
    }

    fn write_u32(&mut self, offset: usize, value: u32) -> Result<(), NvStatus> {
        self.write(offset, &value.to_le_bytes())
    }
}

/// Zero source for clearing shared memory without a stack array (which would lower to `memset`,
/// rejected by the kernel module gate).
pub static ZERO_BLOCK: [u8; 256] = [0; 256];

/// Writes `len` zero bytes at `offset`.
pub fn zero_fill(mem: &mut impl QueueMemory, offset: usize, len: usize) -> Result<(), NvStatus> {
    let mut off = 0;
    while off < len {
        let n = (len - off).min(ZERO_BLOCK.len());
        mem.write(offset + off, &ZERO_BLOCK[..n])?;
        off += n;
    }
    Ok(())
}

const fn align_up(v: usize, align: usize) -> usize {
    (v + align - 1) & !(align - 1)
}

/// `msgqTxHeader` (32 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MsgqTxHeader {
    pub version: u32,    // +0x00
    pub size: u32,       // +0x04 bytes, page aligned
    pub msg_size: u32,   // +0x08 entry size
    pub msg_count: u32,  // +0x0c
    pub write_ptr: u32,  // +0x10 id of the next slot
    pub flags: u32,      // +0x14 MSGQ_FLAGS_*
    pub rx_hdr_off: u32, // +0x18 msgqRxHeader offset from the queue start
    pub entry_off: u32,  // +0x1c first entry offset from the queue start
}

impl MsgqTxHeader {
    pub const WRITE_PTR_OFFSET: usize = MSGQ_TX_WRITE_PTR_OFFSET;

    /// Zeroes every field in place (no whole-struct copy, for the kernel's no-`memset` rule).
    pub fn clear(&mut self) {
        self.version = 0;
        self.size = 0;
        self.msg_size = 0;
        self.msg_count = 0;
        self.write_ptr = 0;
        self.flags = 0;
        self.rx_hdr_off = 0;
        self.entry_off = 0;
    }

    pub fn encode(&self) -> [u8; MSGQ_TX_HEADER_BYTES] {
        let mut b = [0u8; MSGQ_TX_HEADER_BYTES];
        let words = [
            self.version,
            self.size,
            self.msg_size,
            self.msg_count,
            self.write_ptr,
            self.flags,
            self.rx_hdr_off,
            self.entry_off,
        ];
        for (i, w) in words.iter().enumerate() {
            let le = w.to_le_bytes();
            b[i * 4] = le[0];
            b[i * 4 + 1] = le[1];
            b[i * 4 + 2] = le[2];
            b[i * 4 + 3] = le[3];
        }
        b
    }

    pub fn decode(b: &[u8; MSGQ_TX_HEADER_BYTES]) -> Self {
        let w = |i: usize| u32::from_le_bytes([b[i * 4], b[i * 4 + 1], b[i * 4 + 2], b[i * 4 + 3]]);
        Self {
            version: w(0),
            size: w(1),
            msg_size: w(2),
            msg_count: w(3),
            write_ptr: w(4),
            flags: w(5),
            rx_hdr_off: w(6),
            entry_off: w(7),
        }
    }
}

/// Geometry of the shared queue buffer (`_getMsgQueueParams`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GspQueueLayout {
    pub page_table_entry_count: u32,
    pub page_table_bytes: usize,
    pub cmdq_offset: usize,
    pub cmdq_bytes: usize,
    pub statq_offset: usize,
    pub statq_bytes: usize,
    pub total_bytes: usize,
}

impl GspQueueLayout {
    /// Both sizes must be non-zero multiples of 4 KiB.
    pub const fn new(cmdq_bytes: usize, statq_bytes: usize) -> Option<Self> {
        if cmdq_bytes == 0
            || statq_bytes == 0
            || !cmdq_bytes.is_multiple_of(MSG_PAGE_BYTES)
            || !statq_bytes.is_multiple_of(MSG_PAGE_BYTES)
        {
            return None;
        }
        let queue_pages = (cmdq_bytes + statq_bytes) / MSG_PAGE_BYTES;
        // "Account for the pages needed to store the PTEs".
        let ptes = queue_pages + (queue_pages * 8).div_ceil(MSG_PAGE_BYTES);
        let page_table_bytes = align_up(ptes * 8, MSG_PAGE_BYTES);
        Some(Self {
            page_table_entry_count: ptes as u32,
            page_table_bytes,
            cmdq_offset: page_table_bytes,
            cmdq_bytes,
            statq_offset: page_table_bytes + cmdq_bytes,
            statq_bytes,
            total_bytes: page_table_bytes + cmdq_bytes + statq_bytes,
        })
    }

    /// The silicon default: 256 KiB command and status queues.
    pub const fn default_silicon() -> Self {
        match Self::new(GSP_DEFAULT_CMDQ_BYTES, GSP_DEFAULT_STATQ_BYTES) {
            Some(l) => l,
            None => panic!("default GSP queue layout"),
        }
    }

    /// Writes the page table (`memdescGetPhysAddrs` with a 4 KiB stride): entry `i` is the
    /// device address of 4 KiB page `i` of the shared buffer.
    pub fn write_page_table(
        &self,
        mem: &mut impl QueueMemory,
        mut page_pa: impl FnMut(usize) -> u64,
    ) -> Result<(), NvStatus> {
        for i in 0..self.page_table_entry_count as usize {
            mem.write(i * 8, &page_pa(i).to_le_bytes())?;
        }
        Ok(())
    }

    /// [`Self::init_arguments`] written field by field into `out`.
    pub fn fill_init_arguments(
        &self,
        out: &mut MessageQueueInitArguments,
        shared_mem_pa: u64,
        abi: GspAbiVersion,
    ) {
        out.shared_mem_phys_addr = shared_mem_pa;
        out.page_table_entry_count = self.page_table_entry_count;
        out.cmd_queue_offset = self.cmdq_offset as u64;
        out.stat_queue_offset = self.statq_offset as u64;
        let r595 = abi == GspAbiVersion::R595;
        out.queue_element_hdr_size = if r595 {
            MSG_ELEM_HEADER_BYTES as u64
        } else {
            0
        };
        out.queue_element_size_min = if r595 {
            GSP_QUEUE_ELEMENT_SIZE_MIN as u64
        } else {
            0
        };
        out.queue_element_size_max = if r595 {
            GSP_QUEUE_ELEMENT_SIZE_MAX as u64
        } else {
            0
        };
        out.queue_header_align = if r595 { GSP_QUEUE_HEADER_ALIGN } else { 0 };
        out.queue_element_align = if r595 { GSP_QUEUE_ELEMENT_ALIGN } else { 0 };
    }

    /// `messageQueueInitArguments` for `GSP_ARGUMENTS_CACHED` (`kgspPopulateGspRmInitArgs`):
    /// `sharedMemPhysAddr` is page-table entry 0, i.e. the device address of the buffer start.
    pub const fn init_arguments(
        &self,
        shared_mem_pa: u64,
        abi: GspAbiVersion,
    ) -> MessageQueueInitArguments {
        let args = MessageQueueInitArguments {
            shared_mem_phys_addr: shared_mem_pa,
            page_table_entry_count: self.page_table_entry_count,
            cmd_queue_offset: self.cmdq_offset as u64,
            stat_queue_offset: self.statq_offset as u64,
            queue_element_hdr_size: 0,
            queue_element_size_min: 0,
            queue_element_size_max: 0,
            queue_header_align: 0,
            queue_element_align: 0,
        };
        match abi {
            GspAbiVersion::R595 => args.with_595_queue_params(),
            _ => args,
        }
    }
}

/// One `msgq` endpoint (`msgqMetadata`): a TX queue it owns and an RX queue the peer owns.
/// CPU-RM's endpoint transmits on the command queue and receives on the status queue.
/// Offsets are absolute within the shared buffer.
#[derive(Clone, Copy, Debug)]
pub struct MsgqEndpoint {
    tx_base: usize,
    tx_size: usize,
    rx_base: usize,
    rx_size: usize,
    tx: MsgqTxHeader,
    tx_read_ptr: u32,
    tx_free: u32,
    tx_linked: bool,
    rx: MsgqTxHeader,
    rx_read_ptr: u32,
    rx_avail: u32,
    rx_linked: bool,
    rx_swapped: bool,
    // Absolute offsets of the pointers (msgqMetadata pRead/WriteIncoming/Outgoing).
    read_incoming: Option<usize>,
    read_outgoing: Option<usize>,
    write_incoming: Option<usize>,
    write_outgoing: Option<usize>,
}

impl MsgqEndpoint {
    pub const fn new(tx_base: usize, tx_size: usize, rx_base: usize, rx_size: usize) -> Self {
        Self {
            tx_base,
            tx_size,
            rx_base,
            rx_size,
            tx: MsgqTxHeader {
                version: 0,
                size: 0,
                msg_size: 0,
                msg_count: 0,
                write_ptr: 0,
                flags: 0,
                rx_hdr_off: 0,
                entry_off: 0,
            },
            tx_read_ptr: 0,
            tx_free: 0,
            tx_linked: false,
            rx: MsgqTxHeader {
                version: 0,
                size: 0,
                msg_size: 0,
                msg_count: 0,
                write_ptr: 0,
                flags: 0,
                rx_hdr_off: 0,
                entry_off: 0,
            },
            rx_read_ptr: 0,
            rx_avail: 0,
            rx_linked: false,
            rx_swapped: false,
            read_incoming: None,
            read_outgoing: None,
            write_incoming: None,
            write_outgoing: None,
        }
    }

    /// Re-initialises every field in place (see [`MsgqTxHeader::clear`]).
    pub fn reset(&mut self, tx_base: usize, tx_size: usize, rx_base: usize, rx_size: usize) {
        self.tx_base = tx_base;
        self.tx_size = tx_size;
        self.rx_base = rx_base;
        self.rx_size = rx_size;
        self.tx.clear();
        self.tx_read_ptr = 0;
        self.tx_free = 0;
        self.tx_linked = false;
        self.rx.clear();
        self.rx_read_ptr = 0;
        self.rx_avail = 0;
        self.rx_linked = false;
        self.rx_swapped = false;
        self.read_incoming = None;
        self.read_outgoing = None;
        self.write_incoming = None;
        self.write_outgoing = None;
    }

    /// The CPU-RM endpoint for `layout`: TX = command queue, RX = status queue.
    pub const fn cpu(layout: &GspQueueLayout) -> Self {
        Self::new(
            layout.cmdq_offset,
            layout.cmdq_bytes,
            layout.statq_offset,
            layout.statq_bytes,
        )
    }

    pub const fn tx_linked(&self) -> bool {
        self.tx_linked
    }

    pub const fn rx_linked(&self) -> bool {
        self.rx_linked
    }

    pub const fn tx_header(&self) -> MsgqTxHeader {
        self.tx
    }

    /// `msgqTxCreate`: formats our TX queue and publishes its header.
    pub fn tx_create(
        &mut self,
        mem: &mut impl QueueMemory,
        msg_size: u32,
        hdr_align: u32,
        entry_align: u32,
        flags: u32,
    ) -> Result<(), i32> {
        if self.tx_linked {
            return Err(-1);
        }
        if msg_size < MSGQ_MSG_SIZE_MIN || msg_size as usize > self.tx_size {
            return Err(-1);
        }
        if !(MSGQ_META_MIN_ALIGN..=MSGQ_META_MAX_ALIGN).contains(&hdr_align)
            || !(MSGQ_META_MIN_ALIGN..=MSGQ_META_MAX_ALIGN).contains(&entry_align)
        {
            return Err(-1);
        }
        if self.tx_base & ((1usize << hdr_align) - 1) != 0 {
            return Err(-1);
        }
        let rx_hdr_off = align_up(MSGQ_TX_HEADER_BYTES, 1 << hdr_align);
        let entry_off = align_up(rx_hdr_off + MSGQ_RX_HEADER_BYTES, 1 << entry_align);
        if self.tx_size < entry_off + msg_size as usize {
            return Err(-1);
        }
        self.tx = MsgqTxHeader {
            version: MSGQ_VERSION,
            size: self.tx_size as u32,
            msg_size,
            msg_count: ((self.tx_size - entry_off) / msg_size as usize) as u32,
            write_ptr: 0,
            flags,
            rx_hdr_off: rx_hdr_off as u32,
            entry_off: entry_off as u32,
        };
        self.tx_linked = true;
        self.rx_avail = 0;
        self.tx_free = self.tx.msg_count - 1;
        self.rx_swapped =
            flags & MSGQ_FLAGS_SWAP_RX != 0 && self.rx.flags & MSGQ_FLAGS_SWAP_RX != 0;
        self.write_outgoing = Some(self.tx_base + MsgqTxHeader::WRITE_PTR_OFFSET);
        let our_rx = self.tx_base + rx_hdr_off;
        if self.rx_swapped {
            self.read_outgoing = Some(our_rx);
            self.read_incoming = Some(self.rx_base + self.rx.rx_hdr_off as usize);
        } else {
            self.read_incoming = Some(our_rx);
            if self.rx_linked {
                self.read_outgoing = Some(self.rx_base + self.rx.rx_hdr_off as usize);
            }
        }
        mem.write(self.tx_base, &self.tx.encode()).map_err(|_| -1)?;
        Ok(())
    }

    /// `msgqRxLink`: validates the peer's TX header. `Err` codes are msgq's (the caller
    /// retries until the peer has created its queue, as `GspStatusQueueInit` does).
    pub fn rx_link(&mut self, mem: &mut impl QueueMemory, msg_size: u32) -> Result<(), i32> {
        if self.rx_linked {
            return Err(-1);
        }
        if msg_size < MSGQ_MSG_SIZE_MIN {
            return Err(-2);
        }
        if msg_size as usize > self.rx_size {
            return Err(-3);
        }
        let mut hdr = [0u8; MSGQ_TX_HEADER_BYTES];
        mem.read(self.rx_base, &mut hdr).map_err(|_| -11)?;
        self.rx = MsgqTxHeader::decode(&hdr);
        let rx = self.rx;
        if self.rx_size < rx.entry_off as usize + msg_size as usize {
            return Err(-6);
        }
        if rx.size as usize != self.rx_size {
            return Err(-7);
        }
        if rx.msg_size != msg_size {
            return Err(-8);
        }
        if rx.version != MSGQ_VERSION {
            return Err(-9);
        }
        if (rx.rx_hdr_off as usize) < MSGQ_TX_HEADER_BYTES
            || (rx.entry_off as usize) < self.tx.rx_hdr_off as usize + MSGQ_RX_HEADER_BYTES
            || rx.msg_count as usize != (self.rx_size - rx.entry_off as usize) / msg_size as usize
        {
            return Err(-10);
        }
        self.rx_linked = true;
        self.rx_swapped =
            self.tx.flags & MSGQ_FLAGS_SWAP_RX != 0 && rx.flags & MSGQ_FLAGS_SWAP_RX != 0;
        self.write_incoming = Some(self.rx_base + MsgqTxHeader::WRITE_PTR_OFFSET);
        let their_rx = self.rx_base + rx.rx_hdr_off as usize;
        if self.rx_swapped {
            self.read_outgoing = Some(self.tx_base + self.tx.rx_hdr_off as usize);
            self.read_incoming = Some(their_rx);
        } else {
            self.read_outgoing = Some(their_rx);
            if self.tx_linked {
                self.read_incoming = Some(self.tx_base + self.tx.rx_hdr_off as usize);
            }
        }
        self.rx_read_ptr = 0;
        let out = self.read_outgoing.ok_or(-12)?;
        mem.write_u32(out, self.rx_read_ptr).map_err(|_| -12)?;
        Ok(())
    }

    /// `msgqTxGetFreeSpace`.
    pub fn tx_free_space(&mut self, mem: &mut impl QueueMemory) -> u32 {
        if !self.tx_linked {
            return 0;
        }
        let Some(ri) = self.read_incoming else {
            return 0;
        };
        let Ok(rp) = mem.read_u32(ri) else {
            return 0;
        };
        self.tx_read_ptr = rp;
        if rp >= self.tx.msg_count {
            return 0;
        }
        let mut free = rp + self.tx.msg_count - self.tx.write_ptr - 1;
        if free >= self.tx.msg_count {
            free -= self.tx.msg_count;
        }
        self.tx_free = free;
        free
    }

    /// `msgqTxGetWriteBuffer`: absolute offset of the `n`th free entry.
    pub fn tx_write_buffer(&mut self, mem: &mut impl QueueMemory, n: u32) -> Option<usize> {
        if !self.tx_linked {
            return None;
        }
        if n >= self.tx_free && n >= self.tx_free_space(mem) {
            return None;
        }
        let mut wp = self.tx.write_ptr + n;
        if wp >= self.tx.msg_count {
            wp -= self.tx.msg_count;
        }
        Some(self.tx_base + self.tx.entry_off as usize + wp as usize * self.tx.msg_size as usize)
    }

    /// `msgqTxSubmitBuffers`: publishes `n` written entries by advancing `writePtr`.
    pub fn tx_submit(&mut self, mem: &mut impl QueueMemory, n: u32) -> Result<(), i32> {
        if !self.tx_linked {
            return Err(-1);
        }
        if n > self.tx_free && n > self.tx_free_space(mem) {
            return Err(-1);
        }
        let prev = self.tx.write_ptr;
        let mut wp = prev + n;
        if wp >= self.tx.msg_count {
            wp -= self.tx.msg_count;
        }
        let out = self.write_outgoing.ok_or(-2)?;
        if mem.write_u32(out, wp).is_err() {
            return Err(-2);
        }
        self.tx.write_ptr = wp;
        self.tx_free -= n;
        Ok(())
    }

    /// `msgqRxGetReadAvailable`.
    pub fn rx_read_available(&mut self, mem: &mut impl QueueMemory) -> u32 {
        if !self.rx_linked {
            return 0;
        }
        let Some(wi) = self.write_incoming else {
            return 0;
        };
        let Ok(wp) = mem.read_u32(wi) else {
            return 0;
        };
        self.rx.write_ptr = wp;
        if wp >= self.rx.msg_count {
            return 0;
        }
        let mut avail = wp + self.rx.msg_count - self.rx_read_ptr;
        if avail >= self.rx.msg_count {
            avail -= self.rx.msg_count;
        }
        self.rx_avail = avail;
        avail
    }

    /// `msgqRxGetReadBuffer`: absolute offset of the `n`th unread entry.
    pub fn rx_read_buffer(&mut self, mem: &mut impl QueueMemory, n: u32) -> Option<usize> {
        if !self.rx_linked {
            return None;
        }
        if n >= self.rx_avail && n >= self.rx_read_available(mem) {
            return None;
        }
        let mut rp = self.rx_read_ptr + n;
        if rp >= self.rx.msg_count {
            rp -= self.rx.msg_count;
        }
        Some(self.rx_base + self.rx.entry_off as usize + rp as usize * self.rx.msg_size as usize)
    }

    /// `msgqRxMarkConsumed`: releases `n` entries by advancing our read pointer.
    pub fn rx_mark_consumed(&mut self, mem: &mut impl QueueMemory, n: u32) -> Result<(), i32> {
        if !self.rx_linked {
            return Err(-1);
        }
        if n > self.rx_avail && n > self.rx_read_available(mem) {
            return Err(-1);
        }
        let mut rp = self.rx_read_ptr + n;
        if rp >= self.rx.msg_count {
            rp -= self.rx.msg_count;
        }
        let out = self.read_outgoing.ok_or(-2)?;
        if mem.write_u32(out, rp).is_err() {
            return Err(-2);
        }
        self.rx_read_ptr = rp;
        self.rx_avail -= n;
        Ok(())
    }
}

/// CPU-RM's GSP message queue (`MESSAGE_QUEUE_INFO`): an [`MsgqEndpoint`] plus the
/// `GSP_MSG_QUEUE_ELEMENT` layer with its own transmit / receive sequence numbers.
#[derive(Clone, Copy, Debug)]
pub struct GspMsgQueue {
    pub endpoint: MsgqEndpoint,
    /// 595 advances `rxSeqNum` before releasing a received message, so even when releasing it
    /// fails; 580 advances it only after a successful release.
    pub rx_seq_before_release: bool,
    /// `txSeqNum`: stamped into each sent element's `seqNum`.
    pub tx_seq: u32,
    /// `rxSeqNum`: the `seqNum` the next received element must carry.
    pub rx_seq: u32,
}

/// A received message: its RPC header and payload length. The element (header, RPC header and
/// payload) is in the caller's scratch from offset 0; the payload starts at
/// `MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReceivedMessage {
    pub seq_num: u32,
    pub rpc: RpcHeader,
    pub payload_len: usize,
    pub elements: u32,
}

impl GspMsgQueue {
    /// `GspMsgQueuesInit` / `_gspMsgQueueInit` for CPU-RM: zeroes the shared buffer, writes the
    /// page table and creates the command queue (`MSGQ_FLAGS_SWAP_RX`). The status queue is
    /// linked later with [`Self::link_status_queue`], once GSP-RM has created it.
    pub fn init(
        layout: &GspQueueLayout,
        mem: &mut impl QueueMemory,
        page_pa: impl FnMut(usize) -> u64,
    ) -> Result<Self, NvStatus> {
        let mut q = Self {
            endpoint: MsgqEndpoint::new(0, 0, 0, 0),
            rx_seq_before_release: false,
            tx_seq: 0,
            rx_seq: 0,
        };
        q.init_in_place(layout, mem, page_pa)?;
        Ok(q)
    }

    /// [`Self::init`] on an existing value, assigning every field in place, so a queue that
    /// lives in kernel heap memory is set up without a whole-struct copy.
    pub fn init_in_place(
        &mut self,
        layout: &GspQueueLayout,
        mem: &mut impl QueueMemory,
        page_pa: impl FnMut(usize) -> u64,
    ) -> Result<(), NvStatus> {
        zero_fill(mem, 0, layout.total_bytes)?;
        layout.write_page_table(mem, page_pa)?;
        self.endpoint.reset(
            layout.cmdq_offset,
            layout.cmdq_bytes,
            layout.statq_offset,
            layout.statq_bytes,
        );
        self.tx_seq = 0;
        self.rx_seq = 0;
        self.rx_seq_before_release = false;
        self.endpoint
            .tx_create(
                mem,
                GSP_QUEUE_ELEMENT_SIZE_MIN as u32,
                GSP_QUEUE_HEADER_ALIGN,
                GSP_QUEUE_ELEMENT_ALIGN,
                MSGQ_FLAGS_SWAP_RX,
            )
            .map_err(|_| NV_ERR_GENERIC)?;
        Ok(())
    }

    /// One `msgqRxLink` attempt on the status queue (`GspStatusQueueInit` retries this until it
    /// succeeds or times out). `Err` carries msgq's code.
    pub fn link_status_queue(&mut self, mem: &mut impl QueueMemory) -> Result<(), i32> {
        self.endpoint
            .rx_link(mem, GSP_QUEUE_ELEMENT_SIZE_MIN as u32)
    }

    /// `GspMsgQueueSendCommand`: frames `rpc` + `payload` as a `GSP_MSG_QUEUE_ELEMENT` with
    /// `seqNum = txSeqNum`, copies it into the command queue one 4 KiB element at a time and
    /// submits. `scratch` must hold `elemCount` whole elements. Returns `NV_ERR_BUSY_RETRY` when
    /// the queue has no room yet (NVIDIA polls for up to 1 s; the caller retries).
    ///
    /// The caller rings the doorbell (`NV_PGSP_QUEUE_HEAD(queueIdx) = 0`) afterwards.
    pub fn send(
        &mut self,
        mem: &mut impl QueueMemory,
        scratch: &mut [u8],
        rpc: &RpcHeader,
        payload: &[u8],
    ) -> Result<u32, NvStatus> {
        let msg_len = MSG_ELEM_HEADER_BYTES + rpc.length as usize;
        if !(GSP_MSG_QUEUE_ELEMENT_BYTES..=GSP_QUEUE_ELEMENT_SIZE_MAX).contains(&msg_len) {
            return Err(NV_ERR_INVALID_PARAM_STRUCT);
        }
        let elements = msg_len.div_ceil(GSP_QUEUE_ELEMENT_SIZE_MIN);
        if scratch.len() < elements * GSP_QUEUE_ELEMENT_SIZE_MIN {
            return Err(NV_ERR_INVALID_PARAM_STRUCT);
        }
        // Zero the element tail so the copied bytes are deterministic.
        for b in &mut scratch[msg_len..elements * GSP_QUEUE_ELEMENT_SIZE_MIN] {
            *b = core::hint::black_box(0);
        }
        let (_, elem_count) = pack_message(scratch, self.tx_seq, rpc, payload)
            .map_err(|_| NV_ERR_INVALID_PARAM_STRUCT)?;
        for i in 0..elem_count {
            let Some(dst) = self.endpoint.tx_write_buffer(mem, i) else {
                return Err(NV_ERR_BUSY_RETRY);
            };
            let s = i as usize * GSP_QUEUE_ELEMENT_SIZE_MIN;
            mem.write(dst, &scratch[s..s + GSP_QUEUE_ELEMENT_SIZE_MIN])?;
        }
        self.endpoint
            .tx_submit(mem, elem_count)
            .map_err(|_| NV_ERR_INVALID_STATE)?;
        self.tx_seq = self.tx_seq.wrapping_add(1);
        Ok(elem_count)
    }

    /// `GspMsgQueueReceiveStatus`: copies the next status message into `scratch`, verifies its
    /// checksum and `seqNum`, and releases its elements. `Ok(None)` is
    /// `NV_WARN_NOTHING_TO_DO`. A stale message (`seqNum` below the expected one) is consumed
    /// and the read retried, as NVIDIA does; any other mismatch, a bad checksum or a bad
    /// length still advances `rxSeqNum` and consumes the message, then fails.
    pub fn receive(
        &mut self,
        mem: &mut impl QueueMemory,
        scratch: &mut [u8],
    ) -> Result<Option<ReceivedMessage>, NvStatus> {
        let elem = GSP_QUEUE_ELEMENT_SIZE_MIN;
        let mut max_retries = 3u32;
        let mut retries = 0u32;
        let mut n_elements = 1u32;
        let mut seq_mismatch_diff = u32::MAX;
        let mut status = NvStatus::OK;
        while retries < max_retries {
            status = NvStatus::OK;
            n_elements = 1;
            let mut i = 0u32;
            while i < n_elements {
                let Some(src) = self.endpoint.rx_read_buffer(mem, i) else {
                    if i == 0 {
                        return Ok(None);
                    }
                    status = NV_ERR_NOT_READY;
                    break;
                };
                let s = i as usize * elem;
                if s + elem > scratch.len() {
                    status = NV_ERR_INVALID_PARAM_STRUCT;
                    break;
                }
                mem.read(src, &mut scratch[s..s + elem])?;
                if i == 0 {
                    n_elements = rd32(scratch, 0x28);
                    if n_elements == 0 || n_elements as usize > GSP_QUEUE_ELEMENT_SIZE_MAX / elem {
                        n_elements = 1;
                        status = NV_ERR_INVALID_PARAM_STRUCT;
                        break;
                    }
                }
                i += 1;
            }
            if status != NvStatus::OK {
                retries += 1;
                continue;
            }
            // `_checkSum32` folds whole qwords up to the 8-byte-aligned end of the message. A
            // message claiming more bytes than its elements hold cannot pass (NVIDIA would
            // read past what it copied); treat it like a checksum failure.
            let rpc_len = rd32(scratch, MSG_ELEM_HEADER_BYTES + 8) as usize;
            let sum_len = (MSG_ELEM_HEADER_BYTES + rpc_len + 7) & !7;
            if sum_len > n_elements as usize * elem || message_checksum(&scratch[..sum_len]) != 0 {
                status = NV_ERR_INVALID_DATA;
                retries += 1;
                continue;
            }
            let seq = rd32(scratch, 0x24);
            if seq != self.rx_seq {
                if seq < self.rx_seq && self.rx_seq - seq < seq_mismatch_diff {
                    // A stale message: skip it and try again.
                    seq_mismatch_diff = self.rx_seq - seq;
                    let _ = self.endpoint.rx_mark_consumed(mem, n_elements);
                    max_retries += 1;
                }
                status = NV_ERR_INVALID_DATA;
                retries += 1;
                continue;
            }
            break;
        }
        let mut result = None;
        if retries == 0 || status == NvStatus::OK {
            let msg_len = MSG_ELEM_HEADER_BYTES + rd32(scratch, MSG_ELEM_HEADER_BYTES + 8) as usize;
            if !(GSP_MSG_QUEUE_ELEMENT_BYTES..=GSP_QUEUE_ELEMENT_SIZE_MAX).contains(&msg_len) {
                status = NV_ERR_INVALID_PARAM_STRUCT;
            } else {
                match RpcHeader::decode(&scratch[MSG_ELEM_HEADER_BYTES..]) {
                    Ok(rpc) => {
                        result = Some(ReceivedMessage {
                            seq_num: rd32(scratch, 0x24),
                            rpc,
                            payload_len: msg_len - MSG_ELEM_HEADER_BYTES - RPC_HEADER_BYTES,
                            elements: n_elements,
                        })
                    }
                    // Still released below, so a bad record cannot wedge the queue.
                    Err(_) => status = NV_ERR_INVALID_PARAM_STRUCT,
                }
            }
        }
        // exit: the elements are released on every path; rxSeqNum advances per release.
        if self.rx_seq_before_release {
            self.rx_seq = self.rx_seq.wrapping_add(1);
        }
        if self.endpoint.rx_mark_consumed(mem, n_elements).is_err() {
            status = NV_ERR_GENERIC;
        } else if !self.rx_seq_before_release {
            self.rx_seq = self.rx_seq.wrapping_add(1);
        }
        if status != NvStatus::OK {
            return Err(status);
        }
        Ok(result)
    }
}

fn rd32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec;
    use std::vec::Vec;

    struct Mem(Vec<u8>);
    impl QueueMemory for Mem {
        fn read(&mut self, offset: usize, out: &mut [u8]) -> Result<(), NvStatus> {
            out.copy_from_slice(&self.0[offset..offset + out.len()]);
            Ok(())
        }
        fn write(&mut self, offset: usize, data: &[u8]) -> Result<(), NvStatus> {
            self.0[offset..offset + data.len()].copy_from_slice(data);
            Ok(())
        }
    }

    /// CPU and a simulated GSP-RM over one shared buffer, both queues created and linked.
    fn pair(layout: &GspQueueLayout) -> (Mem, GspMsgQueue, GspMsgQueue) {
        let mut mem = Mem(vec![0xcc; layout.total_bytes]);
        let mut cpu =
            GspMsgQueue::init(layout, &mut mem, |i| 0x1_0000_0000 + (i as u64) * 0x1000).unwrap();
        // GSP-RM: TX = status queue, RX = command queue.
        let mut gsp = GspMsgQueue {
            endpoint: MsgqEndpoint::new(
                layout.statq_offset,
                layout.statq_bytes,
                layout.cmdq_offset,
                layout.cmdq_bytes,
            ),
            rx_seq_before_release: false,
            tx_seq: 0,
            rx_seq: 0,
        };
        // CPU cannot link before GSP created its queue.
        assert!(cpu.link_status_queue(&mut mem).is_err());
        gsp.endpoint
            .tx_create(
                &mut mem,
                0x1000,
                GSP_QUEUE_HEADER_ALIGN,
                GSP_QUEUE_ELEMENT_ALIGN,
                MSGQ_FLAGS_SWAP_RX,
            )
            .unwrap();
        gsp.endpoint.rx_link(&mut mem, 0x1000).unwrap();
        // CPU links last; its endpoint switches to swapped read pointers once the peer exists.
        cpu.link_status_queue(&mut mem).unwrap();
        (mem, cpu, gsp)
    }

    #[test]
    fn default_layout_matches_get_msg_queue_params() {
        let l = GspQueueLayout::default_silicon();
        // 2 x 256 KiB = 128 pages, + 1 page of PTEs = 129 entries in one 4 KiB table page.
        assert_eq!(l.page_table_entry_count, 129);
        assert_eq!(l.page_table_bytes, 0x1000);
        assert_eq!(l.cmdq_offset, 0x1000);
        assert_eq!(l.statq_offset, 0x1000 + 0x40000);
        assert_eq!(l.total_bytes, 0x1000 + 0x80000);
        let a = l.init_arguments(0x1_0000_0000, GspAbiVersion::R595);
        assert_eq!(a.shared_mem_phys_addr, 0x1_0000_0000);
        assert_eq!(a.page_table_entry_count, 129);
        assert_eq!((a.cmd_queue_offset, a.stat_queue_offset), (0x1000, 0x41000));
        assert_eq!(a.queue_element_hdr_size, 0x30);
        assert_eq!(
            l.init_arguments(0, GspAbiVersion::R580)
                .queue_element_hdr_size,
            0
        );
        assert!(GspQueueLayout::new(0x1001, 0x1000).is_none());
    }

    #[test]
    fn tx_create_writes_msgq_header_with_swap_rx() {
        let l = GspQueueLayout::default_silicon();
        let mut mem = Mem(vec![0; l.total_bytes]);
        let q = GspMsgQueue::init(&l, &mut mem, |i| 0x2000_0000 + i as u64 * 0x1000).unwrap();
        let mut hdr = [0u8; 32];
        hdr.copy_from_slice(&mem.0[l.cmdq_offset..l.cmdq_offset + 32]);
        let h = MsgqTxHeader::decode(&hdr);
        assert_eq!(
            h,
            MsgqTxHeader {
                version: 0,
                size: 0x40000,
                msg_size: 0x1000,
                // (256 KiB - entryOff 4 KiB) / 4 KiB
                msg_count: 63,
                write_ptr: 0,
                flags: MSGQ_FLAGS_SWAP_RX,
                // align_up(32, 1 << 4), align_up(32 + 4, 1 << 12)
                rx_hdr_off: 0x20,
                entry_off: 0x1000,
            }
        );
        assert_eq!(q.endpoint.tx_header(), h);
        // Page table: entry i = PA of page i.
        assert_eq!(
            u64::from_le_bytes(mem.0[0..8].try_into().unwrap()),
            0x2000_0000
        );
        assert_eq!(
            u64::from_le_bytes(mem.0[128 * 8..129 * 8].try_into().unwrap()),
            0x2000_0000 + 128 * 0x1000
        );
    }

    #[test]
    fn swapped_read_pointers_live_in_each_owners_tx_page() {
        let l = GspQueueLayout::default_silicon();
        let (mut mem, mut cpu, mut gsp) = pair(&l);
        let mut s = vec![0u8; 0x1000];
        let rpc = RpcHeader::request(0x48, 4, 0, 0);
        cpu.send(&mut mem, &mut s, &rpc, &[1, 2, 3, 4]).unwrap();
        // CPU's writePtr is in the command queue header.
        assert_eq!(rd32(&mem.0, l.cmdq_offset + 0x10), 1);
        let mut r = vec![0u8; 0x10000];
        let m = gsp.receive(&mut mem, &mut r).unwrap().unwrap();
        assert_eq!((m.rpc.function, m.payload_len, m.elements), (0x48, 4, 1));
        // GSP's read pointer for the command queue sits in GSP's own (status queue) RX header.
        assert_eq!(rd32(&mem.0, l.statq_offset + 0x20), 1);
        // And CPU's read pointer for the status queue in CPU's own (command queue) RX header.
        let ev = RpcHeader::request(0x1001, 1, 0, 0);
        gsp.send(&mut mem, &mut s, &ev, &[1]).unwrap();
        let m = cpu.receive(&mut mem, &mut r).unwrap().unwrap();
        assert_eq!(m.rpc.function, 0x1001);
        assert_eq!(rd32(&mem.0, l.cmdq_offset + 0x20), 1);
        assert_eq!(cpu.receive(&mut mem, &mut r), Ok(None));
    }

    #[test]
    fn multi_element_messages_wrap_around_the_ring() {
        // A small queue: 8 pages -> 7 entries, so a 3-element message wraps after a few sends.
        let l = GspQueueLayout::new(8 * 0x1000, 8 * 0x1000).unwrap();
        let (mut mem, mut cpu, mut gsp) = pair(&l);
        let mut s = vec![0u8; 0x10000];
        let mut r = vec![0u8; 0x10000];
        let payload: Vec<u8> = (0..9000u32).map(|i| (i * 7 + 3) as u8).collect();
        for round in 0..6u32 {
            let rpc = RpcHeader::request(0x2a, payload.len() as u32, round, 0);
            assert_eq!(cpu.send(&mut mem, &mut s, &rpc, &payload), Ok(3));
            let m = gsp.receive(&mut mem, &mut r).unwrap().unwrap();
            assert_eq!(m.elements, 3);
            assert_eq!(m.seq_num, round);
            assert_eq!(m.rpc.sequence, round);
            let p0 = MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES;
            assert_eq!(&r[p0..p0 + m.payload_len], &payload[..]);
        }
    }

    #[test]
    fn full_command_queue_reports_busy_retry_until_drained() {
        let l = GspQueueLayout::new(4 * 0x1000, 4 * 0x1000).unwrap(); // 3 entries, 2 usable
        let (mut mem, mut cpu, mut gsp) = pair(&l);
        let mut s = vec![0u8; 0x1000];
        let rpc = RpcHeader::request(0x2a, 0, 0, 0);
        cpu.send(&mut mem, &mut s, &rpc, &[]).unwrap();
        cpu.send(&mut mem, &mut s, &rpc, &[]).unwrap();
        assert_eq!(
            cpu.send(&mut mem, &mut s, &rpc, &[]),
            Err(NV_ERR_BUSY_RETRY)
        );
        let mut r = vec![0u8; 0x10000];
        gsp.receive(&mut mem, &mut r).unwrap().unwrap();
        cpu.send(&mut mem, &mut s, &rpc, &[]).unwrap();
        // A failed send does not consume a sequence number.
        assert_eq!(cpu.tx_seq, 3);
    }

    #[test]
    fn stale_sequence_is_skipped_and_future_or_corrupt_ones_fail() {
        let l = GspQueueLayout::default_silicon();
        let mut s = vec![0u8; 0x1000];
        let mut r = vec![0u8; 0x10000];
        let ev = RpcHeader::request(0x1001, 0, 0, 0);

        // Stale: GSP re-sends seq 0 after CPU already consumed it, then sends seq 1.
        let (mut mem, mut cpu, mut gsp) = pair(&l);
        gsp.send(&mut mem, &mut s, &ev, &[]).unwrap();
        cpu.receive(&mut mem, &mut r).unwrap().unwrap();
        gsp.tx_seq = 0;
        gsp.send(&mut mem, &mut s, &ev, &[]).unwrap(); // stale seq 0
        gsp.tx_seq = 1;
        gsp.send(&mut mem, &mut s, &ev, &[]).unwrap(); // expected seq 1
        let m = cpu.receive(&mut mem, &mut r).unwrap().unwrap();
        assert_eq!(m.seq_num, 1);
        assert_eq!(cpu.rx_seq, 2);
        assert_eq!(cpu.receive(&mut mem, &mut r), Ok(None));

        // Future sequence: fails, but is consumed and rxSeqNum still advances.
        let (mut mem, mut cpu, mut gsp) = pair(&l);
        gsp.tx_seq = 5;
        gsp.send(&mut mem, &mut s, &ev, &[]).unwrap();
        assert_eq!(cpu.receive(&mut mem, &mut r), Err(NV_ERR_INVALID_DATA));
        assert_eq!(cpu.rx_seq, 1);
        assert_eq!(cpu.receive(&mut mem, &mut r), Ok(None));

        // Corrupt checksum: fails after the retries.
        let (mut mem, mut cpu, mut gsp) = pair(&l);
        gsp.send(&mut mem, &mut s, &ev, &[]).unwrap();
        let entry = l.statq_offset + 0x1000;
        mem.0[entry + MSG_ELEM_HEADER_BYTES + 0x14] ^= 0xff;
        assert_eq!(cpu.receive(&mut mem, &mut r), Err(NV_ERR_INVALID_DATA));
        assert_eq!(cpu.receive(&mut mem, &mut r), Ok(None));
    }

    #[test]
    fn link_rejects_a_peer_queue_with_other_geometry() {
        let l = GspQueueLayout::default_silicon();
        let mut mem = Mem(vec![0; l.total_bytes]);
        let mut cpu = GspMsgQueue::init(&l, &mut mem, |_| 0).unwrap();
        let mut gsp = MsgqEndpoint::new(l.statq_offset, l.statq_bytes, l.cmdq_offset, l.cmdq_bytes);
        gsp.tx_create(
            &mut mem,
            0x800,
            GSP_QUEUE_HEADER_ALIGN,
            GSP_QUEUE_ELEMENT_ALIGN,
            MSGQ_FLAGS_SWAP_RX,
        )
        .unwrap();
        assert_eq!(cpu.link_status_queue(&mut mem), Err(-8)); // msgSize mismatch
        assert!(!cpu.endpoint.rx_linked());
    }
}
