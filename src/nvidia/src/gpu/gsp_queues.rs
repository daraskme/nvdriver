//! GSP-RM shared message-queue memory and RM boot arguments (595.99.02).
//!
//! Source of truth: NVIDIA `open-gpu-kernel-modules` 595.99.02
//! (`src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c` `_getMsgQueueParams` /
//! `GspMsgQueuesInit`, `src/nvidia/src/libraries/msgq/msgq.c` `msgqTxCreate`,
//! `kernel_gsp.c` `kgspPopulateGspRmInitArgs_IMPL`, `gsp_init_args.h`).
//! Checked byte-for-byte against that C by `tools/oracle_gsp_595.py`.
//!
//! Shared memory, one non-contiguous sysmem block, every part page aligned:
//!
//! ```text
//! 0                 page table: one u64 bus address per 4 KiB page of the whole block
//! page_table_size   command queue (CPU -> GSP): msgqTxHeader | msgqRxHeader | entries
//! + cmdq_size       status queue  (GSP -> CPU): written by GSP-RM
//! ```
//!
//! `MESSAGE_QUEUE_INIT_ARGUMENTS.sharedMemPhysAddr` is the bus address of page 0.

/// `RM_PAGE_SIZE`.
pub const RM_PAGE_SIZE: u64 = 0x1000;
/// Silicon command-queue size (`defaultCommandQueueSize`).
pub const CMDQ_SIZE: u64 = 0x4_0000;
/// Status-queue size unless `RmGspStatusQueueSize` overrides it (`defaultStatusQueueSize`).
pub const STATQ_SIZE: u64 = 0x4_0000;
/// `offsetof(GSP_MSG_QUEUE_ELEMENT, rpc)`.
pub const QUEUE_ELEMENT_HDR_SIZE: u64 = 0x30;
/// `queueElementSizeMin` (`RM_PAGE_SIZE`): the msgq entry size.
pub const QUEUE_ELEMENT_SIZE_MIN: u64 = RM_PAGE_SIZE;
/// `queueElementSizeMax` (`RM_PAGE_SIZE * 16`).
pub const QUEUE_ELEMENT_SIZE_MAX: u64 = RM_PAGE_SIZE * 16;
/// `queueHeaderAlign` (log2: 16 bytes).
pub const QUEUE_HEADER_ALIGN_LOG2: u32 = 4;
/// `queueElementAlign` (log2 of `RM_PAGE_SIZE`).
pub const QUEUE_ELEMENT_ALIGN_LOG2: u32 = 12;
/// `MSGQ_FLAGS_SWAP_RX`.
pub const MSGQ_FLAGS_SWAP_RX: u32 = 1;
/// `MSGQ_VERSION`.
pub const MSGQ_VERSION: u32 = 0;
const MSGQ_MSG_SIZE_MIN: u32 = 16;
const MSGQ_META_MIN_ALIGN: u32 = 3;
const MSGQ_META_MAX_ALIGN: u32 = 12;
/// `sizeof(msgqTxHeader)`.
pub const MSGQ_TX_HEADER_BYTES: usize = 32;
/// `sizeof(msgqRxHeader)`.
pub const MSGQ_RX_HEADER_BYTES: u32 = 4;

/// Byte copy that never lowers to `memcpy` (forbidden by the kernel-module codegen gate).
#[inline]
pub(crate) fn copy_bytes_novec(dst: &mut [u8], src: &[u8]) {
    let n = dst.len().min(src.len());
    let mut i = 0usize;
    while i < n {
        dst[i] = core::hint::black_box(src[i]);
        i += 1;
    }
}

/// Zero fill that never lowers to `memset`.
#[inline]
pub(crate) fn zero_bytes_novec(dst: &mut [u8]) {
    let mut i = 0usize;
    while i < dst.len() {
        dst[i] = core::hint::black_box(0);
        i += 1;
    }
}

const fn align_up(v: u64, a: u64) -> u64 {
    (v + a - 1) & !(a - 1)
}

/// Sizes and offsets of the shared queue block (`_getMsgQueueParams`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SharedQueueLayout {
    pub cmdq_size: u64,
    pub statq_size: u64,
    /// `pageTableEntryCount`: pages of both queues plus the pages holding the table.
    pub page_table_entry_count: u32,
    /// `pageTableSize`, page aligned; also the command-queue offset.
    pub page_table_size: u64,
}

impl SharedQueueLayout {
    /// `None` if a queue size is not page aligned (the C asserts this).
    pub const fn new(cmdq_size: u64, statq_size: u64) -> Option<Self> {
        let queue = cmdq_size + statq_size;
        if queue & (RM_PAGE_SIZE - 1) != 0 || cmdq_size == 0 || statq_size == 0 {
            return None;
        }
        let mut ptes = queue / RM_PAGE_SIZE;
        // NV_DIV_AND_CEIL(numPtes * sizeof(RmPhysAddr), RM_PAGE_SIZE)
        ptes += (ptes * 8).div_ceil(RM_PAGE_SIZE);
        if ptes > u32::MAX as u64 {
            return None;
        }
        // 595's one-pass arithmetic can need one more table page than it counted (e.g.
        // 512 queue pages -> 513 PTEs -> 2 table pages -> 514 pages, the last unmapped).
        // Refuse such layouts instead of handing GSP a block it cannot fully reach; the
        // silicon default (129 pages) is exact.
        if (ptes * 8).div_ceil(RM_PAGE_SIZE) + queue / RM_PAGE_SIZE != ptes {
            return None;
        }
        Some(Self {
            cmdq_size,
            statq_size,
            page_table_entry_count: ptes as u32,
            page_table_size: align_up(ptes * 8, RM_PAGE_SIZE),
        })
    }

    /// The silicon default (256 KiB each way).
    pub const fn silicon_default() -> Self {
        match Self::new(CMDQ_SIZE, STATQ_SIZE) {
            Some(l) => l,
            None => panic!("default queue sizes are page aligned"),
        }
    }

    pub const fn cmdq_offset(&self) -> u64 {
        self.page_table_size
    }

    pub const fn statq_offset(&self) -> u64 {
        self.page_table_size + self.cmdq_size
    }

    /// `sharedBufSize`.
    pub const fn total_bytes(&self) -> u64 {
        self.page_table_size + self.cmdq_size + self.statq_size
    }

    /// Writes the page table (`memdescGetPhysAddrs(..., RM_PAGE_SIZE, count, pPageTbl)`)
    /// into the first `page_table_size` bytes of `block`. `page_addr(i)` is the bus
    /// address of 4 KiB page `i` of the block. Only the first `page_table_entry_count`
    /// pages are listed, exactly like the C (the status queue's tail pages are not).
    pub fn write_page_table(
        &self,
        block: &mut [u8],
        mut page_addr: impl FnMut(u32) -> u64,
    ) -> Option<()> {
        let n = self.page_table_entry_count as usize;
        let table = block.get_mut(..self.page_table_size as usize)?;
        if n * 8 > table.len() {
            return None;
        }
        for (i, slot) in table.as_chunks_mut::<8>().0.iter_mut().take(n).enumerate() {
            slot.copy_from_slice(&page_addr(i as u32).to_le_bytes());
        }
        Some(())
    }
}

/// `msgqTxHeader` as `msgqTxCreate` writes it at the start of the queue backing store.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MsgqTxHeader {
    pub version: u32,
    pub size: u32,
    pub msg_size: u32,
    pub msg_count: u32,
    pub write_ptr: u32,
    pub flags: u32,
    pub rx_hdr_off: u32,
    pub entry_off: u32,
}

impl MsgqTxHeader {
    /// `msgqTxCreate(handle, store, size, msgSize, hdrAlign, entryAlign, flags)`,
    /// returning `None` wherever the C returns `-1`.
    pub const fn create(
        size: u32,
        msg_size: u32,
        hdr_align: u32,
        entry_align: u32,
        flags: u32,
    ) -> Option<Self> {
        if msg_size < MSGQ_MSG_SIZE_MIN || msg_size > size {
            return None;
        }
        if hdr_align < MSGQ_META_MIN_ALIGN || hdr_align > MSGQ_META_MAX_ALIGN {
            return None;
        }
        if entry_align < MSGQ_META_MIN_ALIGN || entry_align > MSGQ_META_MAX_ALIGN {
            return None;
        }
        let rx_hdr_off = align_up(MSGQ_TX_HEADER_BYTES as u64, 1 << hdr_align) as u32;
        let entry_off =
            align_up((rx_hdr_off + MSGQ_RX_HEADER_BYTES) as u64, 1 << entry_align) as u32;
        if (size as u64) < entry_off as u64 + msg_size as u64 {
            return None;
        }
        Some(Self {
            version: MSGQ_VERSION,
            size,
            msg_size,
            msg_count: (size - entry_off) / msg_size,
            write_ptr: 0,
            flags,
            rx_hdr_off,
            entry_off,
        })
    }

    /// The CPU command queue exactly as `_gspMsgQueueInit` creates it.
    pub const fn rm_command_queue(layout: &SharedQueueLayout) -> Option<Self> {
        if layout.cmdq_size > u32::MAX as u64 {
            return None;
        }
        Self::create(
            layout.cmdq_size as u32,
            QUEUE_ELEMENT_SIZE_MIN as u32,
            QUEUE_HEADER_ALIGN_LOG2,
            QUEUE_ELEMENT_ALIGN_LOG2,
            MSGQ_FLAGS_SWAP_RX,
        )
    }

    pub fn encode(&self) -> [u8; MSGQ_TX_HEADER_BYTES] {
        let mut b = [0u8; MSGQ_TX_HEADER_BYTES];
        let f = [
            self.version,
            self.size,
            self.msg_size,
            self.msg_count,
            self.write_ptr,
            self.flags,
            self.rx_hdr_off,
            self.entry_off,
        ];
        for (dst, v) in b.as_chunks_mut::<4>().0.iter_mut().zip(f) {
            dst.copy_from_slice(&v.to_le_bytes());
        }
        b
    }
}

/// `sizeof(GSP_ARGUMENTS_CACHED)` in 595.99.02.
pub const GSP_ARGUMENTS_CACHED_595_BYTES: usize = 136;

/// 595.99.02 `GSP_ARGUMENTS_CACHED` (`RMARGS` LibOS region), normal (non-resume) boot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GspArgumentsCached595 {
    pub shared_mem_phys_addr: u64,
    pub page_table_entry_count: u32,
    pub cmd_queue_offset: u64,
    pub stat_queue_offset: u64,
    pub sr_old_level: u32,
    pub sr_flags: u32,
    pub sr_in_pm_transition: bool,
    pub gpu_instance: u32,
    pub dmem_stack: bool,
    pub profiler: (u64, u64),
    pub sysmem_heap: (u64, u64),
    pub rm_state_monitor: (u64, u64),
}

impl GspArgumentsCached595 {
    /// `kgspPopulateGspRmInitArgs_IMPL(pGpu, pKernelGsp, NULL)` for a discrete GPU with no
    /// profiler buffer and the default `RmGspStackPlacement` (DMEM stack).
    /// `state_monitor_pa` is the 4 KiB `kgspAllocRmStateMonitorBuffer` page, 0 if none.
    pub const fn normal_boot(
        layout: &SharedQueueLayout,
        shared_mem_pa: u64,
        gpu_instance: u32,
        state_monitor_pa: u64,
    ) -> Self {
        Self {
            shared_mem_phys_addr: shared_mem_pa,
            page_table_entry_count: layout.page_table_entry_count,
            cmd_queue_offset: layout.cmdq_offset(),
            stat_queue_offset: layout.statq_offset(),
            sr_old_level: 0,
            sr_flags: 0,
            sr_in_pm_transition: false,
            gpu_instance,
            dmem_stack: true,
            profiler: (0, 0),
            sysmem_heap: (0, 0),
            rm_state_monitor: if state_monitor_pa != 0 {
                (state_monitor_pa, RM_PAGE_SIZE)
            } else {
                (0, 0)
            },
        }
    }

    pub fn encode(&self) -> [u8; GSP_ARGUMENTS_CACHED_595_BYTES] {
        let mut b = [0u8; GSP_ARGUMENTS_CACHED_595_BYTES];
        let mut put =
            |off: usize, bytes: &[u8]| copy_bytes_novec(&mut b[off..off + bytes.len()], bytes);
        // MESSAGE_QUEUE_INIT_ARGUMENTS (64 bytes)
        put(0x00, &self.shared_mem_phys_addr.to_le_bytes());
        put(0x08, &self.page_table_entry_count.to_le_bytes());
        put(0x10, &self.cmd_queue_offset.to_le_bytes());
        put(0x18, &self.stat_queue_offset.to_le_bytes());
        put(0x20, &QUEUE_ELEMENT_HDR_SIZE.to_le_bytes());
        put(0x28, &QUEUE_ELEMENT_SIZE_MIN.to_le_bytes());
        put(0x30, &QUEUE_ELEMENT_SIZE_MAX.to_le_bytes());
        put(0x38, &(QUEUE_HEADER_ALIGN_LOG2).to_le_bytes());
        put(0x3c, &(QUEUE_ELEMENT_ALIGN_LOG2).to_le_bytes());
        // GSP_SR_INIT_ARGUMENTS (12 bytes)
        put(0x40, &self.sr_old_level.to_le_bytes());
        put(0x44, &self.sr_flags.to_le_bytes());
        put(0x48, &[self.sr_in_pm_transition as u8]);
        put(0x4c, &self.gpu_instance.to_le_bytes());
        put(0x50, &[self.dmem_stack as u8]);
        put(0x58, &self.profiler.0.to_le_bytes());
        put(0x60, &self.profiler.1.to_le_bytes());
        put(0x68, &self.sysmem_heap.0.to_le_bytes());
        put(0x70, &self.sysmem_heap.1.to_le_bytes());
        put(0x78, &self.rm_state_monitor.0.to_le_bytes());
        put(0x80, &self.rm_state_monitor.1.to_le_bytes());
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silicon_layout_matches_595_arithmetic() {
        let l = SharedQueueLayout::silicon_default();
        // 0x80000 / 4 KiB = 128 queue pages; their 128 PTEs fit in 1 page -> 129.
        assert_eq!(l.page_table_entry_count, 129);
        assert_eq!(l.page_table_size, 0x1000);
        assert_eq!(l.cmdq_offset(), 0x1000);
        assert_eq!(l.statq_offset(), 0x41000);
        assert_eq!(l.total_bytes(), 0x81000);
        assert!(SharedQueueLayout::new(0x40001, 0x40000).is_none());
        // 2 MiB + 2 MiB would leave the last status page without a PTE.
        assert!(SharedQueueLayout::new(0x10_0000, 0x10_0000).is_none());
    }

    #[test]
    fn command_queue_header_matches_msgq_tx_create() {
        let l = SharedQueueLayout::silicon_default();
        let h = MsgqTxHeader::rm_command_queue(&l).unwrap();
        assert_eq!(h.rx_hdr_off, 0x20); // align_up(32, 16)
        assert_eq!(h.entry_off, 0x1000); // align_up(0x24, 4096)
        assert_eq!(h.msg_count, 63); // (0x40000 - 0x1000) / 0x1000
        assert_eq!(h.flags, MSGQ_FLAGS_SWAP_RX);
        assert!(MsgqTxHeader::create(0x1000, 0x1000, 4, 12, 1).is_none());
        assert!(MsgqTxHeader::create(0x40000, 8, 4, 12, 1).is_none());
        assert!(MsgqTxHeader::create(0x40000, 0x1000, 2, 12, 1).is_none());
    }

    #[test]
    fn page_table_lists_entry_count_pages() {
        let l = SharedQueueLayout::silicon_default();
        let mut block = [0u8; 0x1000];
        l.write_page_table(&mut block, |i| 0x1_0000_0000 + u64::from(i) * 0x1000)
            .unwrap();
        assert_eq!(
            u64::from_le_bytes(block[0..8].try_into().unwrap()),
            0x1_0000_0000
        );
        let last = 128 * 8;
        assert_eq!(
            u64::from_le_bytes(block[last..last + 8].try_into().unwrap()),
            0x1_0000_0000 + 128 * 0x1000
        );
        assert!(block[last + 8..].iter().all(|&b| b == 0));
    }

    /// Prints the bytes `tools/oracle_gsp_595.py` compares with the compiled 595 C.
    /// Silent unless `NV_RS_ORACLE_DUMP=1`.
    #[test]
    fn dump_for_oracle() {
        extern crate std;
        if std::env::var("NV_RS_ORACLE_DUMP").as_deref() != Ok("1") {
            return;
        }
        let hex = |b: &[u8]| {
            b.iter()
                .map(|x| std::format!("{x:02x}"))
                .collect::<std::string::String>()
        };
        let l = SharedQueueLayout::silicon_default();
        std::println!(
            "ORACLE\tpage_table_entry_count\t{}",
            l.page_table_entry_count
        );
        std::println!("ORACLE\tpage_table_size\t{}", l.page_table_size);
        std::println!(
            "ORACLE\tmsgq_tx_header\t{}",
            hex(&MsgqTxHeader::rm_command_queue(&l).unwrap().encode())
        );
        std::println!(
            "ORACLE\trmargs\t{}",
            hex(&GspArgumentsCached595::normal_boot(&l, 0x0000_0012_3456_7000, 3, 0).encode())
        );
    }

    #[test]
    fn rmargs_encodes_595_offsets() {
        let l = SharedQueueLayout::silicon_default();
        let a = GspArgumentsCached595::normal_boot(&l, 0xdead_b000, 0, 0x7000).encode();
        assert_eq!(u64::from_le_bytes(a[0..8].try_into().unwrap()), 0xdead_b000);
        assert_eq!(u32::from_le_bytes(a[8..12].try_into().unwrap()), 129);
        assert_eq!(
            u64::from_le_bytes(a[0x18..0x20].try_into().unwrap()),
            0x41000
        );
        assert_eq!(a[0x50], 1); // bDmemStack
        assert_eq!(
            u64::from_le_bytes(a[0x78..0x80].try_into().unwrap()),
            0x7000
        );
        assert_eq!(
            u64::from_le_bytes(a[0x80..0x88].try_into().unwrap()),
            0x1000
        );
    }
}
