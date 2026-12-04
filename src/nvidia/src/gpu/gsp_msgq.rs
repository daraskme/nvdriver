//! LibOS `msgq` shared-memory queues and the GSP-RM message-element layer (595.99.02).
//!
//! Source of truth: NVIDIA `open-gpu-kernel-modules` 595.99.02 —
//! `src/nvidia/src/libraries/msgq/msgq.c` (ported function by function into
//! [`MsgqEndpoint`]) and `message_queue_cpu.c` `GspMsgQueueSendCommand` /
//! `GspMsgQueueReceiveStatus` (non-Confidential-Computing path, [`GspRpcQueue`]).
//! `tools/oracle_gsp_595.py` runs one scripted CPU<->GSP exchange through 595's own
//! `msgq.c` and through this module and compares the whole shared block after every step.
//!
//! All queue state shared with GSP lives in one block reached through [`QueueMem`]
//! (`mem`): offsets below are relative to it. Tests and the oracle use a plain byte
//! slice; the kernel implements it over the coherent DMA block, touching only the
//! words and entries the C touches, because GSP writes other parts of the same block
//! concurrently. In the driver, `mem` is the shared queue block of
//! [`super::gsp_queues::SharedQueueLayout`]; the command queue starts at `cmdq_offset()`
//! and GSP-RM's status queue at `statq_offset()`.

use super::gsp_queues::{copy_bytes_novec, zero_bytes_novec};
use super::gsp_queues::{
    MsgqTxHeader, MSGQ_FLAGS_SWAP_RX, MSGQ_TX_HEADER_BYTES, MSGQ_VERSION, QUEUE_ELEMENT_HDR_SIZE,
    QUEUE_ELEMENT_SIZE_MAX, QUEUE_ELEMENT_SIZE_MIN,
};
use nv_rs_abi::NvStatus;

/// `nvstatuscodes.h` values this module returns.
pub mod status {
    use nv_rs_abi::NvStatus;
    pub const BUSY_RETRY: NvStatus = NvStatus(0x03);
    pub const INVALID_DATA: NvStatus = NvStatus(0x25);
    pub const INVALID_PARAM_STRUCT: NvStatus = NvStatus(0x3a);
    pub const INVALID_STATE: NvStatus = NvStatus(0x40);
    pub const NOT_READY: NvStatus = NvStatus(0x55);
    pub const GENERIC: NvStatus = NvStatus(0xffff);
}

const TX_WRITE_PTR: usize = 16; // offsetof(msgqTxHeader, writePtr)
const MSGQ_MSG_SIZE_MIN: u32 = 16;
const MSGQ_RX_HEADER_BYTES: u32 = 4;

fn rd32(buf: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes(buf.get(off..off + 4)?.try_into().ok()?))
}

/// The memory block holding both queues, as seen by the CPU. `None` = out of range or
/// an access the backing could not perform.
pub trait QueueMem {
    /// Block size in bytes.
    fn len(&self) -> usize;
    /// One aligned shared 32-bit word (`volatile` access in the C).
    fn rd32(&mut self, off: usize) -> Option<u32>;
    fn wr32(&mut self, off: usize, v: u32) -> Option<()>;
    /// Bulk copies of queue entries and headers.
    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()>;
    fn write(&mut self, off: usize, src: &[u8]) -> Option<()>;
    /// Store fence before publishing a write pointer (`portAtomicMemoryFenceStore`).
    fn fence(&mut self) {}
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl QueueMem for [u8] {
    fn len(&self) -> usize {
        <[u8]>::len(self)
    }
    fn rd32(&mut self, off: usize) -> Option<u32> {
        rd32(self, off)
    }
    fn wr32(&mut self, off: usize, v: u32) -> Option<()> {
        self.get_mut(off..off + 4)?
            .copy_from_slice(&v.to_le_bytes());
        Some(())
    }
    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {
        let n = dst.len();
        copy_bytes_novec(dst, self.get(off..off + n)?);
        Some(())
    }
    fn write(&mut self, off: usize, src: &[u8]) -> Option<()> {
        copy_bytes_novec(self.get_mut(off..off + src.len())?, src);
        Some(())
    }
}

fn read_tx_header(mem: &mut (impl QueueMem + ?Sized), off: usize) -> Option<MsgqTxHeader> {
    let mut b = [0u8; MSGQ_TX_HEADER_BYTES];
    mem.read(off, &mut b)?;
    let f = |i: usize| rd32(&b, 4 * i);
    Some(MsgqTxHeader {
        version: f(0)?,
        size: f(1)?,
        msg_size: f(2)?,
        msg_count: f(3)?,
        write_ptr: f(4)?,
        flags: f(5)?,
        rx_hdr_off: f(6)?,
        entry_off: f(7)?,
    })
}

/// `Option<MsgqTxHeader>` whose all-zero bit pattern is `None`, so a `GspRpcQueue` in
/// zero-filled kernel heap memory is already the `new()` state.
#[derive(Clone, Copy, Debug, Default)]
struct Linked {
    hdr: MsgqTxHeader,
    linked: bool,
}

impl Linked {
    const NONE: Self = Self {
        hdr: MsgqTxHeader {
            version: 0,
            size: 0,
            msg_size: 0,
            msg_count: 0,
            write_ptr: 0,
            flags: 0,
            rx_hdr_off: 0,
            entry_off: 0,
        },
        linked: false,
    };
    fn get(&self) -> Option<MsgqTxHeader> {
        self.linked.then_some(self.hdr)
    }
    fn set(&mut self, v: Option<MsgqTxHeader>) {
        match v {
            Some(h) => {
                self.hdr = h;
                self.linked = true;
            }
            None => self.linked = false,
        }
    }
}

/// A location in the queue block standing in for a C pointer; `None` (NULL) is all-zero
/// (`Option<NonZeroUsize>`). Real locations are never 0: they are header words at
/// offset >= 0x10 inside a queue that itself starts after the page table.
#[derive(Clone, Copy, Debug, Default)]
struct Loc(Option<core::num::NonZeroUsize>);

impl Loc {
    const NONE: Self = Self(None);
    fn from(v: Option<usize>) -> Self {
        Self(v.and_then(core::num::NonZeroUsize::new))
    }
    fn get(&self) -> Option<usize> {
        self.0.map(core::num::NonZeroUsize::get)
    }
}

/// One end of a `msgq` pair (`msgqMetadata`): our TX queue plus the peer's TX queue we
/// receive from. `Option<usize>` locations stand in for the C pointers, `None` = NULL.
#[derive(Clone, Copy, Debug, Default)]
pub struct MsgqEndpoint {
    tx: Linked,
    our_tx: usize,
    tx_read_ptr: u32,
    tx_free: u32,
    rx: Linked,
    their_tx: usize,
    rx_read_ptr: u32,
    rx_avail: u32,
    rx_swapped: bool,
    read_incoming: Loc,
    write_incoming: Loc,
    read_outgoing: Loc,
}

impl MsgqEndpoint {
    pub const fn new() -> Self {
        Self {
            tx: Linked::NONE,
            our_tx: 0,
            tx_read_ptr: 0,
            tx_free: 0,
            rx: Linked::NONE,
            their_tx: 0,
            rx_read_ptr: 0,
            rx_avail: 0,
            rx_swapped: false,
            read_incoming: Loc::NONE,
            write_incoming: Loc::NONE,
            read_outgoing: Loc::NONE,
        }
    }

    /// Back to the `new()` state, field by field (no bulk store for the kernel gate).
    pub fn reset(&mut self) {
        self.tx.set(None);
        self.our_tx = 0;
        self.tx_read_ptr = 0;
        self.tx_free = 0;
        self.rx.set(None);
        self.their_tx = 0;
        self.rx_read_ptr = 0;
        self.rx_avail = 0;
        self.rx_swapped = false;
        self.read_incoming = Loc::from(None);
        self.write_incoming = Loc::from(None);
        self.read_outgoing = Loc::from(None);
    }

    fn our_rx_hdr(&self) -> Option<usize> {
        self.tx.get().map(|t| self.our_tx + t.rx_hdr_off as usize)
    }

    fn their_rx_hdr(&self) -> Option<usize> {
        self.rx.get().map(|r| self.their_tx + r.rx_hdr_off as usize)
    }

    /// `msgqTxCreate`: our TX queue at `mem[off..off + size]`. `Err` carries the C status.
    /// Arguments follow the C signature one for one.
    #[allow(clippy::too_many_arguments)]
    pub fn tx_create(
        &mut self,
        mem: &mut (impl QueueMem + ?Sized),
        off: usize,
        size: u32,
        msg_size: u32,
        hdr_align: u32,
        entry_align: u32,
        flags: u32,
    ) -> Result<(), i32> {
        if self.tx.get().is_some() {
            return Err(-1);
        }
        if (off as u64) & ((1u64 << hdr_align.min(63)) - 1) != 0 {
            return Err(-1);
        }
        let tx = MsgqTxHeader::create(size, msg_size, hdr_align, entry_align, flags).ok_or(-1)?;
        if QueueMem::len(mem) < off + size as usize {
            return Err(-1);
        }
        // Publish the header first; commit local state only once that worked, so a failed
        // attempt can be retried on the same endpoint.
        mem.write(off, &tx.encode()).ok_or(-1)?;
        self.tx.set(Some(tx));
        self.our_tx = off;
        self.rx_avail = 0;
        self.tx_free = tx.msg_count - 1;
        self.rx_swapped = (flags & MSGQ_FLAGS_SWAP_RX != 0)
            && self
                .rx
                .get()
                .is_some_and(|r| r.flags & MSGQ_FLAGS_SWAP_RX != 0);
        if self.rx_swapped {
            self.read_outgoing = Loc::from(self.our_rx_hdr());
            self.read_incoming = Loc::from(self.their_rx_hdr());
        } else {
            self.read_incoming = Loc::from(self.our_rx_hdr());
            if self.rx.get().is_some() {
                self.read_outgoing = Loc::from(self.their_rx_hdr());
            }
        }
        Ok(())
    }

    /// `msgqRxLink`: the peer's TX queue at `mem[off..off + size]`.
    pub fn rx_link(
        &mut self,
        mem: &mut (impl QueueMem + ?Sized),
        off: usize,
        size: u32,
        msg_size: u32,
    ) -> Result<(), i32> {
        if self.rx.get().is_some() {
            return Err(-1);
        }
        if msg_size < MSGQ_MSG_SIZE_MIN {
            return Err(-2);
        }
        if msg_size > size {
            return Err(-3);
        }
        let rx = read_tx_header(mem, off).ok_or(-5)?;
        if (size as u64) < rx.entry_off as u64 + msg_size as u64 {
            return Err(-6);
        }
        if rx.size != size {
            return Err(-7);
        }
        if rx.msg_size != msg_size {
            return Err(-8);
        }
        if rx.version != MSGQ_VERSION {
            return Err(-9);
        }
        // Note: like the C, the entryOff bound uses *our* tx.rxHdrOff.
        let our_rx_hdr_off = self.tx.get().map_or(0, |t| t.rx_hdr_off);
        if (rx.rx_hdr_off as usize) < MSGQ_TX_HEADER_BYTES
            || (rx.entry_off as u64) < our_rx_hdr_off as u64 + MSGQ_RX_HEADER_BYTES as u64
            || rx.msg_count != (size - rx.entry_off) / msg_size
        {
            return Err(-10);
        }
        // Not in the C: the peer's read-pointer word must be aligned and lie between its
        // header and its first entry, so a corrupt status-queue header cannot point our
        // pointer reads/writes into message data.
        if rx.rx_hdr_off % 4 != 0
            || u64::from(rx.rx_hdr_off) + u64::from(MSGQ_RX_HEADER_BYTES) > u64::from(rx.entry_off)
        {
            return Err(-10);
        }
        let swapped = self
            .tx
            .get()
            .is_some_and(|t| t.flags & MSGQ_FLAGS_SWAP_RX != 0)
            && (rx.flags & MSGQ_FLAGS_SWAP_RX != 0);
        let their_rx_hdr = off + rx.rx_hdr_off as usize;
        let (read_outgoing, read_incoming) = if swapped {
            (self.our_rx_hdr(), Some(their_rx_hdr))
        } else {
            (
                Some(their_rx_hdr),
                if self.tx.get().is_some() {
                    self.our_rx_hdr()
                } else {
                    self.read_incoming.get()
                },
            )
        };
        // Publish our zero read pointer first; commit the link only if that worked, so a
        // failed attempt can be retried (the C would report "already linked" forever).
        mem.wr32(read_outgoing.ok_or(-12)?, 0).ok_or(-12)?;
        self.rx.set(Some(rx));
        self.their_tx = off;
        self.rx_swapped = swapped;
        self.write_incoming = Loc::from(Some(off + TX_WRITE_PTR));
        self.read_outgoing = Loc::from(read_outgoing);
        self.read_incoming = Loc::from(read_incoming);
        self.rx_read_ptr = 0;
        Ok(())
    }

    /// `msgqTxGetFreeSpace`.
    pub fn tx_free_space(&mut self, mem: &mut (impl QueueMem + ?Sized)) -> u32 {
        let (Some(tx), Some(ri)) = (self.tx.get(), self.read_incoming.get()) else {
            return 0;
        };
        let Some(rp) = mem.rd32(ri) else { return 0 };
        self.tx_read_ptr = rp;
        if rp >= tx.msg_count {
            return 0;
        }
        let mut free = rp
            .wrapping_add(tx.msg_count)
            .wrapping_sub(tx.write_ptr)
            .wrapping_sub(1);
        if free >= tx.msg_count {
            free -= tx.msg_count;
        }
        self.tx_free = free;
        free
    }

    /// `msgqTxGetWriteBuffer`: offset of the `n`-th free entry.
    pub fn tx_write_buffer(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Option<usize> {
        let tx = self.tx.get()?;
        if n >= self.tx_free && n >= self.tx_free_space(mem) {
            return None;
        }
        let mut wp = tx.write_ptr + n;
        if wp >= tx.msg_count {
            wp -= tx.msg_count;
        }
        Some(self.our_tx + tx.entry_off as usize + (wp * tx.msg_size) as usize)
    }

    /// `msgqTxSubmitBuffers`.
    pub fn tx_submit(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Result<(), i32> {
        let Some(mut tx) = self.tx.get() else {
            return Err(-1);
        };
        if n > self.tx_free && n > self.tx_free_space(mem) {
            return Err(-1);
        }
        tx.write_ptr += n;
        if tx.write_ptr >= tx.msg_count {
            tx.write_ptr -= tx.msg_count;
        }
        mem.wr32(self.our_tx + TX_WRITE_PTR, tx.write_ptr)
            .ok_or(-2)?;
        self.tx.set(Some(tx));
        self.tx_free -= n;
        Ok(())
    }

    /// `msgqRxGetReadAvailable`.
    /// Diagnostics: (our status-queue read pointer, its last observed write pointer, our
    /// command-queue write pointer, GSP's last observed read pointer of it). 0 if unlinked.
    pub fn pointers(&self) -> [u32; 4] {
        [
            self.rx_read_ptr,
            self.rx.get().map_or(0, |h| h.write_ptr),
            self.tx.get().map_or(0, |h| h.write_ptr),
            self.tx_read_ptr,
        ]
    }

    pub fn rx_available(&mut self, mem: &mut (impl QueueMem + ?Sized)) -> u32 {
        let (Some(mut rx), Some(wi)) = (self.rx.get(), self.write_incoming.get()) else {
            return 0;
        };
        let Some(wp) = mem.rd32(wi) else { return 0 };
        rx.write_ptr = wp;
        self.rx.set(Some(rx));
        if wp >= rx.msg_count {
            return 0;
        }
        let mut avail = wp + rx.msg_count - self.rx_read_ptr;
        if avail >= rx.msg_count {
            avail -= rx.msg_count;
        }
        self.rx_avail = avail;
        avail
    }

    /// `msgqRxGetReadBuffer`: offset of the `n`-th unread entry.
    pub fn rx_read_buffer(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Option<usize> {
        let rx = self.rx.get()?;
        if n >= self.rx_avail && n >= self.rx_available(mem) {
            return None;
        }
        let mut rp = self.rx_read_ptr + n;
        if rp >= rx.msg_count {
            rp -= rx.msg_count;
        }
        Some(self.their_tx + rx.entry_off as usize + (rp * rx.msg_size) as usize)
    }

    /// `msgqRxMarkConsumed`.
    pub fn rx_mark_consumed(
        &mut self,
        mem: &mut (impl QueueMem + ?Sized),
        n: u32,
    ) -> Result<(), i32> {
        let Some(rx) = self.rx.get() else {
            return Err(-1);
        };
        if n > self.rx_avail && n > self.rx_available(mem) {
            return Err(-1);
        }
        let mut rp = self.rx_read_ptr + n;
        if rp >= rx.msg_count {
            rp -= rx.msg_count;
        }
        // Our reads of the consumed entries must complete before GSP may reuse them.
        mem.fence();
        mem.wr32(self.read_outgoing.get().ok_or(-2)?, rp)
            .ok_or(-2)?;
        self.rx_read_ptr = rp;
        self.rx_avail -= n;
        Ok(())
    }
}

/// `GSP_MSG_QUEUE_ELEMENT` field offsets.
const ELEM_CHECKSUM: usize = 0x20;
const ELEM_SEQ: usize = 0x24;
const ELEM_COUNT: usize = 0x28;
/// `offsetof(rpc_message_header_v, length)` within the element.
const ELEM_RPC_LENGTH: usize = QUEUE_ELEMENT_HDR_SIZE as usize + 8;
/// `sizeof(GSP_MSG_QUEUE_ELEMENT)`: element header + 32-byte RPC header.
const ELEM_MIN_LEN: usize = QUEUE_ELEMENT_HDR_SIZE as usize + 0x20;
const PAGE: usize = QUEUE_ELEMENT_SIZE_MIN as usize;
/// Work buffer every send/receive needs (`queueElementSizeMax`).
pub const ELEMENT_BUF_BYTES: usize = QUEUE_ELEMENT_SIZE_MAX as usize;

/// `_checkSum32` over `len` bytes rounded up to 8 (the C reads the zero padding).
fn checksum32(buf: &[u8], len: usize) -> u32 {
    let mut x = 0u64;
    for w in buf[..len.div_ceil(8) * 8].as_chunks::<8>().0 {
        x ^= u64::from_le_bytes(*w);
    }
    ((x >> 32) as u32) ^ (x as u32)
}

/// CPU side of the RM RPC queue pair (`MESSAGE_QUEUE_INFO` + its msgq handle).
#[derive(Clone, Copy, Debug)]
pub struct GspRpcQueue {
    pub msgq: MsgqEndpoint,
    pub tx_seq: u32,
    pub rx_seq: u32,
    /// Diagnostics only. Why the last `receive` rejected a record:
    /// `reason << 24 | elemCount << 16 | (seqNum & 0xffff)`, reason 1 = element count,
    /// 2 = incomplete record, 3 = checksum, 4 = sequence, 5 = RPC length, 6 = consume.
    /// 0 = no rejection yet.
    pub last_rx_reject: u32,
    /// RPC functions of the last [`RX_HISTORY`] records received (ring, newest at
    /// `rx_records - 1`), and the count of records received.
    pub rx_history: [u32; RX_HISTORY],
    pub rx_records: u32,
    /// Diagnostic words owned by the RPC layer above (R595: `gsp_boot_r595::diag`); they
    /// survive a timed-out wait.
    pub rpc_diag: [u32; RPC_DIAG_WORDS],
}

/// Length of [`GspRpcQueue::rpc_diag`].
pub const RPC_DIAG_WORDS: usize = 40;

/// Depth of [`GspRpcQueue::rx_history`].
pub const RX_HISTORY: usize = 4;

/// Reasons recorded in [`GspRpcQueue::last_rx_reject`].
pub mod rx_reject {
    pub const COUNT: u32 = 1;
    pub const INCOMPLETE: u32 = 2;
    pub const CHECKSUM: u32 = 3;
    pub const SEQUENCE: u32 = 4;
    pub const LENGTH: u32 = 5;
    pub const CONSUME: u32 = 6;
}

impl Default for GspRpcQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl GspRpcQueue {
    pub const fn new() -> Self {
        Self {
            msgq: MsgqEndpoint::new(),
            tx_seq: 0,
            rx_seq: 0,
            last_rx_reject: 0,
            rx_history: [0; RX_HISTORY],
            rx_records: 0,
            rpc_diag: [0; RPC_DIAG_WORDS],
        }
    }

    fn note_reject(&mut self, reason: u32, elem: &[u8]) {
        let count = rd32(elem, ELEM_COUNT).unwrap_or(0) & 0xff;
        let seq = rd32(elem, ELEM_SEQ).unwrap_or(0) & 0xffff;
        self.last_rx_reject = reason << 24 | count << 16 | seq;
    }

    /// Back to the `new()` state in place.
    pub fn reset(&mut self) {
        // Field by field: a whole-struct assignment lowers to `memset`, which the kernel
        // module gate rejects.
        self.msgq.reset();
        self.tx_seq = 0;
        self.rx_seq = 0;
        self.last_rx_reject = 0;
        // `black_box` keeps these loops from being lowered to `memset` too.
        for h in self.rx_history.iter_mut() {
            *h = core::hint::black_box(0);
        }
        self.rx_records = 0;
        for d in self.rpc_diag.iter_mut() {
            *d = core::hint::black_box(0);
        }
    }

    /// `GspMsgQueueSendCommand` (non-CC). `elem` holds the element: bytes `0x30..` are
    /// the RPC (header + payload) the caller wrote; the element header is filled here.
    /// Bytes past the 8-byte-padded message are zeroed (the C leaves the work buffer's
    /// stale contents there; GSP ignores them). After `Ok`, ring the doorbell:
    /// `NV_PGSP_QUEUE_HEAD(0) = 0` (`kgspSetCmdQueueHead_TU102`).
    /// `BUSY_RETRY` = not enough free entries; nothing was submitted, retry later.
    pub fn send(
        &mut self,
        mem: &mut (impl QueueMem + ?Sized),
        elem: &mut [u8; ELEMENT_BUF_BYTES],
    ) -> Result<u32, NvStatus> {
        let rpc_len = rd32(elem, ELEM_RPC_LENGTH).ok_or(status::INVALID_PARAM_STRUCT)? as usize;
        let msg_len = QUEUE_ELEMENT_HDR_SIZE as usize + rpc_len;
        if !(ELEM_MIN_LEN..=ELEMENT_BUF_BYTES).contains(&msg_len) {
            return Err(status::INVALID_PARAM_STRUCT);
        }
        let count = msg_len.div_ceil(PAGE);
        zero_bytes_novec(&mut elem[msg_len..count * PAGE]);
        elem[ELEM_SEQ..ELEM_SEQ + 4].copy_from_slice(&self.tx_seq.to_le_bytes());
        elem[ELEM_COUNT..ELEM_COUNT + 4].copy_from_slice(&(count as u32).to_le_bytes());
        elem[ELEM_CHECKSUM..ELEM_CHECKSUM + 4].copy_from_slice(&0u32.to_le_bytes());
        let sum = checksum32(elem, msg_len);
        elem[ELEM_CHECKSUM..ELEM_CHECKSUM + 4].copy_from_slice(&sum.to_le_bytes());
        // Like the C, copy element by element as slots turn out free; the C spins with a
        // 1 s timeout per slot, this returns at once. On `BUSY_RETRY` the copied slots are
        // not submitted, so GSP never sees them.
        for i in 0..count {
            let dst = self
                .msgq
                .tx_write_buffer(mem, i as u32)
                .ok_or(status::BUSY_RETRY)?;
            mem.write(dst, &elem[i * PAGE..(i + 1) * PAGE])
                .ok_or(status::INVALID_STATE)?;
        }
        // Entries must be visible before the write pointer publishes them.
        mem.fence();
        self.msgq
            .tx_submit(mem, count as u32)
            .map_err(|_| status::INVALID_STATE)?;
        self.tx_seq = self.tx_seq.wrapping_add(1);
        Ok(count as u32)
    }

    /// `GspMsgQueueReceiveStatus` (non-CC). On `Ok(Some(len))`, `elem[..len]` is the
    /// element (header + RPC). `Ok(None)` = `NV_WARN_NOTHING_TO_DO`.
    pub fn receive(
        &mut self,
        mem: &mut (impl QueueMem + ?Sized),
        elem: &mut [u8; ELEMENT_BUF_BYTES],
    ) -> Result<Option<usize>, NvStatus> {
        let mut max_retries = 3u32;
        let mut retries = 0u32;
        let mut n_elements = 1u32;
        let mut status = Ok(());
        let mut seq_mismatch_diff = u32::MAX;
        while retries < max_retries {
            status = Ok(());
            n_elements = 1;
            let mut i = 0u32;
            while i < n_elements {
                let Some(src) = self.msgq.rx_read_buffer(mem, i) else {
                    if i == 0 {
                        return Ok(None);
                    }
                    self.note_reject(rx_reject::INCOMPLETE, elem);
                    status = Err(status::NOT_READY);
                    break;
                };
                let o = i as usize * PAGE;
                mem.read(src, &mut elem[o..o + PAGE])
                    .ok_or(status::INVALID_STATE)?;
                if i == 0 {
                    n_elements = rd32(elem, ELEM_COUNT).unwrap_or(0);
                    // The C trusts `elemCount` and checksums the logical length. Here it
                    // must at least cover the advertised RPC (else the checksum and decoder
                    // would read bytes left from an earlier message) and fit the staging
                    // buffer, and must not be 0 (no progress); refuse those without
                    // consuming. A padded count (more slots than the RPC needs) is accepted
                    // as in the C, but only once all its slots are published: otherwise it
                    // is a record still in flight, and consuming it would swallow slots of
                    // the next one.
                    let rpc_len = u64::from(rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0));
                    let need = (QUEUE_ELEMENT_HDR_SIZE + rpc_len).div_ceil(PAGE as u64);
                    if n_elements == 0
                        || u64::from(n_elements) < need
                        || n_elements as usize * PAGE > ELEMENT_BUF_BYTES
                    {
                        self.note_reject(rx_reject::COUNT, elem);
                        return Err(status::INVALID_DATA);
                    }
                    if self.msgq.rx_available(mem) < n_elements {
                        self.note_reject(rx_reject::INCOMPLETE, elem);
                        return Ok(None);
                    }
                }
                i += 1;
            }
            if status.is_ok() {
                let len = QUEUE_ELEMENT_HDR_SIZE as usize
                    + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
                if len > ELEMENT_BUF_BYTES || checksum32(elem, len) != 0 {
                    self.note_reject(rx_reject::CHECKSUM, elem);
                    status = Err(status::INVALID_DATA);
                } else {
                    let seq = rd32(elem, ELEM_SEQ).unwrap_or(0);
                    if seq != self.rx_seq {
                        if seq < self.rx_seq && self.rx_seq - seq < seq_mismatch_diff {
                            seq_mismatch_diff = self.rx_seq - seq;
                            let _ = self.msgq.rx_mark_consumed(mem, n_elements);
                            max_retries += 1;
                        }
                        self.note_reject(rx_reject::SEQUENCE, elem);
                        status = Err(status::INVALID_DATA);
                    } else {
                        break;
                    }
                }
            }
            retries += 1;
        }
        let mut result = status.map(|_| 0usize);
        if retries == 0 || status.is_ok() {
            let msg_len =
                QUEUE_ELEMENT_HDR_SIZE as usize + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
            result = if !(ELEM_MIN_LEN..=ELEMENT_BUF_BYTES).contains(&msg_len) {
                self.note_reject(rx_reject::LENGTH, elem);
                Err(status::INVALID_PARAM_STRUCT)
            } else {
                Ok(msg_len)
            };
        }
        self.rx_seq = self.rx_seq.wrapping_add(1);
        if self.msgq.rx_mark_consumed(mem, n_elements).is_err() {
            self.note_reject(rx_reject::CONSUME, elem);
            result = Err(status::GENERIC);
        }
        if result.is_ok() {
            let f = rd32(elem, QUEUE_ELEMENT_HDR_SIZE as usize + 12).unwrap_or(0);
            self.rx_history[self.rx_records as usize % RX_HISTORY] = f;
            self.rx_records = self.rx_records.wrapping_add(1);
        }
        result.map(Some)
    }
}

#[cfg(test)]
mod tests;
