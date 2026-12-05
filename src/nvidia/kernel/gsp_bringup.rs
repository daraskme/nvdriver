//! Live-ready Turing–Blackwell GSP-RM firmware loader, boot handshake driver,
//! and persistent RPC forwarding bridge (`GspRpcSession`).
//!
//! Pre-GSP architectures (Maxwell, Pascal, Volta) remain on the pre-GSP first-open
//! path in `adapter_start.rs`. Turing (`TU10x`/`TU11x`), Ampere (`GA10x`),
//! Ada (`AD10x`), Hopper (`GH100`), and Blackwell (`GB10x`/`GB20x`) route here via
//! `BootId::from_pmc_boot(pmc_boot_0, pmc_boot_42)`.
//!
//! REA symbols wired from `nv-kernel.o_binary` (580.178.04):
//! - `_nv054965rm` / `_nv054967rm`: `rpc_message_header_v` init
//! - `_nv000343rm` / `_nv000342rm`: `GspMsgQueueSendCommand` / `ReceiveStatusMessage`
//! - `_nv013893rm`: `CONTINUATION_RECORD` (`0x47`) fragmentation & reassembly
//! - `_nv041450rm`: `kgspWaitForRmInitDone` (`GSP_INIT_DONE` `0x1001`, `GSP_RUN_CPU_SEQUENCER` `0x1002`, `GSP_POST_NOCAT_RECORD` `0x1020`)
//! - `_nv054434rm`: `ALLOC_ROOT` (`0x02`)
//! - `_nv054866rm`: `rpcRmApiAlloc` (`GSP_RM_ALLOC` `0x67`)
//! - `_nv054869rm`: `rpcRmApiControl` (`GSP_RM_CONTROL` `0x4c`)
//! - `_nv054889rm`: `rpcRmApiFree` (`FREE` `0x0a`)
//! - `_nv054887rm`: `rpcRmApiDupObject` (`DUP_OBJECT` `0x15`)
//! - `_nv054844rm`: `rpcMapMemoryDma` (`MAP_MEMORY_DMA` `0x0e`)
//! - `_nv054924rm`: `UNLOADING_GUEST_DRIVER` v1 (`0x2f`)
use crate::{
    dma::LinuxDma,
    gpu::{GpuLease, LockedGpuRegisters},
};
use core::{ffi::c_void, mem, ptr, ptr::NonNull};
use nv_rs_abi::NvStatus;
use nv_rs_core::{
    dma::{Backend, Backing, DeviceMapping},
    gpu::{
        chip_arch::{ArchFamily, BootId},
        gsp_boot::{
            reset_gsp_falcon, reset_gsp_falcon_applies_to, GspBootstrapClass,
            GspFirmwareChipFamily, GspFwWprMeta, GspRadix3Layout, PageRun,
        },
        gsp_image,
        gsp_rpc::{
            event, func, ContinuationAssembler, DupObjectPayload, FreePayload, GspAbiVersion,
            GspPostNocatRecord, MapMemoryDmaPayload, RmAllocHeader, RmControlHeader,
            UnloadingGuestDriverPayload, ALLOC_ROOT_PAYLOAD_BYTES, DEFAULT_GSP_ABI,
            DUP_OBJECT_PAYLOAD_BYTES, FREE_PAYLOAD_BYTES, MAP_MEMORY_DMA_PAYLOAD_BYTES,
            MSG_ELEM_HEADER_BYTES, MSG_ELEM_HDR_620_NO_ENC, MSG_PAGE_BYTES, RM_ALLOC_HEADER_BYTES,
            RM_CONTROL_HEADER_BYTES, RPC_HEADER_BYTES, UNLOADING_GUEST_DRIVER_V1_BYTES,
        },
        gsp_boot_args::{log_regions, LibosVersion, LIBOS_INIT_ARGS_BYTES},
        gsp_boot_r595::R595BootDma,
        gsp_msgq::{GspRpcQueue, QueueMem, ELEMENT_BUF_BYTES},
        gsp_queues::SharedQueueLayout,
        gsp_sequencer::SequencerHost,
        gsp_transport::{self, GspBootConfig, RingIndices, PRIMARY_QUEUE_ID},
        registers::RegisterIo,
    },
};

const GSP_RING_PAGES: u32 = 4;
const GSP_RING_BYTES: usize = (GSP_RING_PAGES as usize) * MSG_PAGE_BYTES;
const GSP_SCRATCH_BYTES: usize = 2 * MSG_PAGE_BYTES;
/// Maximum payload bytes buffered in the heap-allocated `GspWorkspace` per RPC call.
pub const GSP_MAX_RPC_PAYLOAD: usize = 4 * MSG_PAGE_BYTES;
/// Per-packet RPC chunk cap (`MSG_PAGE_BYTES - MSG_ELEM_HEADER_BYTES = 0xfd0`) so
/// every packet fits in one 4 KiB ring slot and larger payloads exercise `CONTINUATION_RECORD`.
pub const GSP_PACKET_MAX_RPC_BYTES: usize = MSG_PAGE_BYTES - MSG_ELEM_HEADER_BYTES;
const GSP_WPR_META_DMA_BYTES: u64 = 0x1000;
/// Size of one radix3 firmware-data run. 580.178.04 asks `memdescCreate` for
/// `NV_MEMORY_NONCONTIGUOUS` and fills the level-2 entries from `memdescGetPhysAddrs`, so the
/// run size is only an allocator choice: this keeps the ~30 MB `.fwimage` from ever needing a
/// single contiguous allocation while staying far below the per-context DMA slot count.
const GSP_RADIX3_CHUNK_BYTES: u64 = 0x20_0000;
/// Runs of firmware data at [`GSP_RADIX3_CHUNK_BYTES`]: 80 MiB. 595.99.02's
/// `gsp_ga10x.bin` carries a 72.8 MB `.fwimage` (35 runs), so the former 32 refused it.
const GSP_RADIX3_MAX_CHUNKS: usize = 40;
const GSP_DEFAULT_FB_SIZE: u64 = 16u64 << 30;
const GSP_BOOT_POLL_ITERS: u32 = 100_000;
const GSP_RPC_POLL_ITERS: u32 = 100_000;
const REG_PFB_CSTATUS: u32 = 0x0010_0ce0;
const MAX_GSP_SESSIONS: usize = 8;

const NOTE_GSP_STAGE: u32 = 0x4753_0001;
const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
/// R595 boot-path unload: bit 0 HALTED observed, bit 1 processor suspended.
const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
/// Post-INIT_DONE RPCs: +0 FB MiB, +1 internal client handle, +2 failure status,
/// +3 negotiated VGX version (major << 8 | minor).
const NOTE_GSP_STATIC_INFO: u32 = 0x4753_0020;
/// GB20x FSP start failure evidence (`Gb20xDiag`), one note per field.
const NOTE_GB20X_DIAG: u32 = 0x4753_0010;

static mut GSP_ABI: GspAbiVersion = DEFAULT_GSP_ABI;

/// Sets the active GSP-RM wire protocol ABI (`620` -> `R620` MCTP+NVDM, `580` -> `R580` legacy).
pub fn set_gsp_abi(abi: GspAbiVersion) {
    unsafe {
        *ptr::addr_of_mut!(GSP_ABI) = abi;
    }
}

/// Returns the active GSP-RM wire protocol ABI (default: `GspAbiVersion::R620` = `620.70.06`).
pub fn gsp_abi() -> GspAbiVersion {
    unsafe { *ptr::addr_of!(GSP_ABI) }
}

extern "C" {
    fn nv_rs_firmware_request(
        pci: *mut c_void,
        name: *const u8,
        data: *mut *const u8,
        size: *mut usize,
        handle: *mut *mut c_void,
    ) -> i32;
    fn nv_rs_firmware_release(handle: *mut c_void);
    fn nv_rs_clock_store_alloc(bytes: usize) -> *mut c_void;
    fn nv_rs_clock_store_free(pointer: *mut c_void) -> i32;
    fn nv_rs_bringup_note(pci: *mut c_void, code: u32, value: u32);
    fn nv_rs_bringup_dump(pci: *mut c_void, tag: *const u8, tag_len: u32, offset: u32, line: *const u8);
    fn nv_rs_os_busy_us(microseconds: u32);
    fn nv_rs_pci_gpu_id(pci: *mut c_void) -> u32;
    fn nv_rs_pci_read32(pci: *mut c_void, offset: u64, value: *mut u32) -> i32;
    fn nv_rs_pci_write32(pci: *mut c_void, offset: u64, value: u32) -> i32;
    fn nv_rs_unlock_ada_tensor() -> bool;
    fn nv_rs_ada_tensor_unlock_log(gpu_id: u32, status: u8, plm: u32, ss0: u32, ss1: u32);
    fn nv_rs_dyn_bar1_p2p() -> bool;
    fn nv_rs_unpriv_profiling() -> bool;
    fn nv_rs_disable_ecc() -> bool;
}

#[inline]
fn zero_bytes_novec(dst: &mut [u8]) {
    let mut i = 0usize;
    while i < dst.len() {
        dst[i] = core::hint::black_box(0);
        i += 1;
    }
}

#[inline]
fn copy_bytes_novec(dst: &mut [u8], src: &[u8]) {
    let n = dst.len().min(src.len());
    let mut i = 0usize;
    while i < n {
        dst[i] = core::hint::black_box(src[i]);
        i += 1;
    }
}

#[inline]
fn rd_u32_le(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

#[inline]
fn rd_u64_le(buf: &[u8], off: usize) -> u64 {
    u64::from_le_bytes([
        buf[off],
        buf[off + 1],
        buf[off + 2],
        buf[off + 3],
        buf[off + 4],
        buf[off + 5],
        buf[off + 6],
        buf[off + 7],
    ])
}

#[inline]
fn wr_u32_le(buf: &mut [u8], off: usize, val: u32) {
    let b = val.to_le_bytes();
    buf[off] = b[0];
    buf[off + 1] = b[1];
    buf[off + 2] = b[2];
    buf[off + 3] = b[3];
}

#[inline]
fn wr_u64_le(buf: &mut [u8], off: usize, val: u64) {
    let b = val.to_le_bytes();
    let mut i = 0usize;
    while i < 8 {
        buf[off + i] = b[i];
        i += 1;
    }
}

struct LoadedGspFirmware {
    handle: NonNull<c_void>,
    data: NonNull<u8>,
    size: usize,
}

impl LoadedGspFirmware {
    unsafe fn request(pci: *mut c_void, family: GspFirmwareChipFamily) -> Result<Self, i32> {
        // One candidate per release the session's ABI is defined for: R580 has one,
        // R620 has 620.70.06 and then 620.73.04. A host installs one of them, so the
        // first path that loads wins; -ENOENT on a missing one is expected.
        let mut last = -95;
        for release in gsp_image::releases_for_abi(gsp_abi()) {
            let Some(name) = gsp_image::firmware_filename_cstr_for_release(family, *release)
            else {
                continue;
            };
            let mut data = ptr::null();
            let mut size = 0usize;
            let mut handle = ptr::null_mut();
            let err = nv_rs_firmware_request(pci, name.as_ptr(), &mut data, &mut size, &mut handle);
            if err != 0 {
                last = err;
                continue;
            }
            let (Some(handle), Some(data)) = (NonNull::new(handle), NonNull::new(data.cast_mut()))
            else {
                if !handle.is_null() {
                    nv_rs_firmware_release(handle);
                }
                return Err(-5);
            };
            return Ok(Self { handle, data, size });
        }
        Err(last)
    }

    fn bytes(&self) -> &[u8] {
        unsafe { core::slice::from_raw_parts(self.data.as_ptr(), self.size) }
    }
}

impl Drop for LoadedGspFirmware {
    fn drop(&mut self) {
        unsafe { nv_rs_firmware_release(self.handle.as_ptr()) };
    }
}

/// Heap-allocated workspace keeping kernel stack frames well below 1,024 bytes.
pub(crate) struct GspWorkspace {
    wpr_meta: GspFwWprMeta,
    wpr_bytes: [u8; 256],
    cmdq: [u8; GSP_RING_BYTES],
    msgq: [u8; GSP_RING_BYTES],
    scratch: [u8; GSP_SCRATCH_BYTES],
    payload_page: [u8; 0x1000],
    // Boot payload buffers live on the heap so `boot_gsp_rm`'s frame stays under 1 KiB.
    /// Page tables only; the firmware data pages are the chunks below.
    radix3_dma: Option<DmaBuffer>,
    /// `.fwimage` data pages, allocated as [`GSP_RADIX3_CHUNK_BYTES`] runs.
    radix3_data: [Option<DmaBuffer>; GSP_RADIX3_MAX_CHUNKS],
    /// Device address and length of each `radix3_data` run, for the level-2 PTEs.
    radix3_runs: [PageRun; GSP_RADIX3_MAX_CHUNKS],
    signature_dma: Option<DmaBuffer>,
    crash_report_dma: Option<DmaBuffer>,
    bootloader_dma: Option<DmaBuffer>,
    /// `sizeOfBootloader`: the raw ucode image length, not the padded allocation.
    bootloader_bytes: u64,
    tx_payload: [u8; GSP_MAX_RPC_PAYLOAD],
    rx_payload: [u8; GSP_MAX_RPC_PAYLOAD],
    // `gsp_abi=595` boot memory (`boot_gsp_rm_r595`). The `Option`s are set to `None` by
    // `init_workspace_options`; the rest is valid zeroed.
    r595_wpr: Option<DmaBuffer>,
    r595_queue: Option<DmaBuffer>,
    /// Fallback when the contiguous queue block cannot be allocated: one page each
    /// (`GspMsgQueuesInit` accepts a non-contiguous `pQueueMemDesc`).
    r595_queue_pages: [Option<DmaBuffer>; R595_QUEUE_PAGES],
    r595_libos: Option<DmaBuffer>,
    r595_rmargs: Option<DmaBuffer>,
    r595_state_monitor: Option<DmaBuffer>,
    /// The FB hub's sysmem flush page (`kmemsysInitFlushSysmemBuffer`), GB20x R595 only.
    r595_flush: Option<DmaBuffer>,
    r595_logs: [Option<DmaBuffer>; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS],
    r595_libos_page: [u8; LIBOS_INIT_ARGS_BYTES],
    r595_rmargs_page: [u8; LIBOS_INIT_ARGS_BYTES],
    r595_elem: [u8; ELEMENT_BUF_BYTES],
    r595_q: GspRpcQueue,
    r595_addrs: R595BootDma,
    // GB20x FSP chain-of-trust start (`gsp_boot_gb20x`).
    r595_fmc_image: Option<DmaBuffer>,
    r595_fmc_params: Option<DmaBuffer>,
    /// `_kgspAllocNotifyOpSharedSurface`: one zeroed page GSP writes notify-op completions to.
    r595_notify: Option<DmaBuffer>,
    r595_fsp_pkt: [u8; nv_rs_core::gpu::gsp_fsp::FSP_PACKET_BYTES],
    r595_cot: [u8; nv_rs_core::gpu::gsp_fsp::COT_PAYLOAD_BYTES],
    r595_fmc_params_page: [u8; nv_rs_core::gpu::gsp_fsp::GSP_FMC_BOOT_PARAMS_BYTES],
    // Init-RPC payloads (`GspSystemInfo`, packed registry).
    r595_sysinfo: [u8; nv_rs_core::gpu::gsp_sysinfo_595::GSP_SYSTEM_INFO_595_BYTES],
    r595_registry: [u8; R595_REGISTRY_BYTES],
    r595_registry_len: usize,
    /// `SET_GUEST_SYSTEM_INFO` payload scratch.
    r595_guest_info: [u8; nv_rs_core::gpu::gsp_guest_info_595::SET_GUEST_SYSTEM_INFO_595_BYTES],
    /// `GET_GSP_STATIC_INFO` result (valid when zeroed: integers, bools, byte arrays).
    r595_static_info: nv_rs_core::gpu::gsp_static_info_595::GspStaticInfo595,
}

/// Pages of the shared queue block (`SharedQueueLayout::silicon_default`: page table,
/// 256 KiB command queue, 256 KiB status queue).
const R595_QUEUE_PAGES: usize = 129;

/// Room for the stock registry table (`gsp_registry_595`, ~1.6 KiB).
const R595_REGISTRY_BYTES: usize = 2048;

struct HeapWorkspace(NonNull<GspWorkspace>);

impl HeapWorkspace {
    fn allocate() -> Result<Self, i32> {
        let raw = unsafe { nv_rs_clock_store_alloc(mem::size_of::<GspWorkspace>()) }
            .cast::<GspWorkspace>();
        let ws = NonNull::new(raw).ok_or(-12)?;
        // The allocator zero-fills, but an all-zero `Option<DmaBuffer>` is not `None` (the
        // built object uses tag 2 for `None`). Write every `Option` before any reference
        // to the workspace exists. Everything else in it is valid when zeroed (byte
        // arrays, integers, `GspRpcQueue`, `R595BootDma`).
        unsafe { init_workspace_options(ws.as_ptr()) };
        Ok(Self(ws))
    }

    fn as_mut(&mut self) -> &mut GspWorkspace {
        unsafe { self.0.as_mut() }
    }

    fn into_raw(self) -> *mut GspWorkspace {
        let ptr = self.0.as_ptr();
        mem::forget(self);
        ptr
    }
}

/// # Safety
/// `ws` must point to a freshly allocated, writable `GspWorkspace`.
#[inline(never)]
unsafe fn init_workspace_options(ws: *mut GspWorkspace) {
    use core::ptr::addr_of_mut;
    unsafe {
        addr_of_mut!((*ws).radix3_dma).write(None);
        for i in 0..GSP_RADIX3_MAX_CHUNKS {
            addr_of_mut!((*ws).radix3_data[i]).write(None);
        }
        addr_of_mut!((*ws).signature_dma).write(None);
        addr_of_mut!((*ws).crash_report_dma).write(None);
        addr_of_mut!((*ws).bootloader_dma).write(None);
        addr_of_mut!((*ws).r595_wpr).write(None);
        addr_of_mut!((*ws).r595_queue).write(None);
        for i in 0..R595_QUEUE_PAGES {
            addr_of_mut!((*ws).r595_queue_pages[i]).write(None);
        }
        addr_of_mut!((*ws).r595_libos).write(None);
        addr_of_mut!((*ws).r595_rmargs).write(None);
        addr_of_mut!((*ws).r595_state_monitor).write(None);
        addr_of_mut!((*ws).r595_flush).write(None);
        for i in 0..nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS {
            addr_of_mut!((*ws).r595_logs[i]).write(None);
        }
        addr_of_mut!((*ws).r595_fmc_image).write(None);
        addr_of_mut!((*ws).r595_fmc_params).write(None);
        addr_of_mut!((*ws).r595_notify).write(None);
    }
}

impl Drop for HeapWorkspace {
    fn drop(&mut self) {
        let _ = unsafe { nv_rs_clock_store_free(self.0.as_ptr().cast()) };
    }
}

struct DmaBuffer {
    backing: Backing,
    mapping: DeviceMapping,
    /// Set once `unmap` succeeded, so a buffer handed back after a failed free retries
    /// only the free (the C adapter rejects a second unmap; Codex K5).
    unmapped: bool,
}

impl DmaBuffer {
    fn allocate(dma: &mut LinuxDma, bytes: u64) -> Result<Self, i32> {
        let backing = dma.allocate(bytes, 0x1000).map_err(|e| e.0)?;
        let mapping = match dma.map(&backing) {
            Ok(m) => m,
            Err(e) => {
                let _ = dma.release(&backing);
                return Err(e.0);
            }
        };
        Ok(Self {
            backing,
            mapping,
            unmapped: false,
        })
    }

    fn release(self, dma: &mut LinuxDma) {
        let _ = self.try_release(dma);
    }

    /// Unmaps and frees; on failure hands the buffer back so its owner keeps it (and the
    /// DMA context it belongs to) instead of losing the descriptor.
    fn try_release(mut self, dma: &mut LinuxDma) -> Result<(), Self> {
        if !self.unmapped {
            if dma.unmap(&self.backing, &self.mapping).is_err() {
                return Err(self);
            }
            self.unmapped = true;
        }
        dma.release(&self.backing).map_err(|_| self)
    }
}

/// Releases the buffer in `slot`, if any. A buffer that fails to release goes back into
/// `slot`; returns whether the slot ended up empty.
#[inline(never)]
fn release_slot(slot: &mut Option<DmaBuffer>, dma: &mut LinuxDma) -> bool {
    match slot.take() {
        None => true,
        Some(b) => match b.try_release(dma) {
            Ok(()) => true,
            Err(b) => {
                *slot = Some(b);
                false
            }
        },
    }
}

/// Releases the scattered firmware-data pages.
#[inline(never)]
fn release_radix3_data(chunks: &mut [Option<DmaBuffer>], dma: &mut LinuxDma) {
    for chunk in chunks.iter_mut() {
        if let Some(b) = chunk.take() {
            b.release(dma);
        }
    }
}

/// Allocates the radix3, signature, crash-report and bootloader buffers into the heap
/// workspace and fills them (`kgspCreateRadix3`, `_kgspCreateSignatureMemdesc`, CrashCat
/// queue, `kgspPrepareBootBinaryImage`).
#[inline(never)]
fn prepare_boot_payload_dma(
    ws: &mut GspWorkspace,
    dma: &mut LinuxDma,
    fw_bytes: &[u8],
    boot_id: nv_rs_core::gpu::chip_arch::BootId,
) -> Result<(), i32> {
    // The bootloader is its own ucode image (`kgspPrepareBootBinaryImage_IMPL`). 580.178.04
    // always gets one from `kgspGetGspRmBootUcodeStorage_HAL`, and without it the RISC-V
    // core would execute whatever happens to be at the address we hand it, so a family with
    // no bundled image is refused here instead of booting with the command queue as ucode.
    let fw_family = nv_rs_core::gpu::gsp_boot::GspFirmwareChipFamily::from_boot_id(&boot_id);
    let ucode = if gsp_abi() == GspAbiVersion::R595 {
        nv_rs_core::gpu::gsp_ucode::r595_bootloader_for(fw_family)
    } else {
        nv_rs_core::gpu::gsp_ucode::bootloader_for(fw_family)
    };
    let Some(ucode) = ucode else {
        return Err(-95);
    };
    let sizes = gsp_transport::boot_payload_sizes(fw_bytes, boot_id, false, gsp_abi())
        .map_err(status_errno)?;
    let layout = GspRadix3Layout::compute(sizes.fwimage_bytes).ok_or(-22)?;
    // Page tables stay one small contiguous allocation; only the firmware data pages are
    // scattered, and the level-2 entries carry each page's real address.
    let radix3 = DmaBuffer::allocate(dma, layout.pt_bytes)?;
    // The run list lives in the heap workspace: 32 entries on this frame would blow the
    // 1 KiB budget, and moving an array of them lowers to `memcpy`, which the module gate
    // rejects.
    for chunk in ws.radix3_data.iter_mut() {
        *chunk = None;
    }
    let mut run_count = 0usize;
    let mut remaining = layout.num_pages * 0x1000;
    while remaining != 0 {
        if run_count == GSP_RADIX3_MAX_CHUNKS {
            release_radix3_data(&mut ws.radix3_data, dma);
            radix3.release(dma);
            return Err(-12);
        }
        let bytes = remaining.min(GSP_RADIX3_CHUNK_BYTES);
        let chunk = match DmaBuffer::allocate(dma, bytes) {
            Ok(b) => b,
            Err(e) => {
                release_radix3_data(&mut ws.radix3_data, dma);
                radix3.release(dma);
                return Err(e);
            }
        };
        ws.radix3_runs[run_count] = PageRun::new(chunk.mapping.address, bytes);
        ws.radix3_data[run_count] = Some(chunk);
        run_count += 1;
        remaining -= bytes;
    }
    let signature = match DmaBuffer::allocate(dma, sizes.signature_alloc_bytes) {
        Ok(b) => b,
        Err(e) => {
            release_radix3_data(&mut ws.radix3_data, dma);
            radix3.release(dma);
            return Err(e);
        }
    };
    let crash_report = match DmaBuffer::allocate(dma, gsp_transport::GSP_CRASH_REPORT_BYTES) {
        Ok(b) => b,
        Err(e) => {
            signature.release(dma);
            release_radix3_data(&mut ws.radix3_data, dma);
            radix3.release(dma);
            return Err(e);
        }
    };

    // The bootloader is never a section of the firmware container and never a queue alias.
    let bootloader_alloc_bytes = (ucode.image.len() as u64 + 0xfff) & !0xfff;
    let bootloader = match DmaBuffer::allocate(dma, bootloader_alloc_bytes) {
        Ok(b) => b,
        Err(e) => {
            crash_report.release(dma);
            signature.release(dma);
            release_radix3_data(&mut ws.radix3_data, dma);
            radix3.release(dma);
            return Err(e);
        }
    };

    let radix3_addr = radix3.mapping.address;
    let res = gsp_transport::write_boot_payloads(
        fw_bytes,
        boot_id,
        false,
        gsp_abi(),
        radix3_addr,
        &ws.radix3_runs[..run_count],
        &mut ws.payload_page,
        &mut KernelPayloadSink {
            dma,
            radix3: &radix3,
            radix3_chunks: &ws.radix3_data,
            radix3_runs: &ws.radix3_runs[..run_count],
            signature: &signature,
            crash_report: &crash_report,
            bootloader: &bootloader,
        },
        Some(ucode),
    )
    .map_err(status_errno)
    .and_then(|_| dma.flush_backing(&radix3.backing).map_err(|e| e.0))
    .and_then(|_| dma.flush_backing(&signature.backing).map_err(|e| e.0))
    .and_then(|_| dma.flush_backing(&crash_report.backing).map_err(|e| e.0));

    // Every data chunk received part of the image, so each one needs its own write-back.
    let res = if res.is_ok() {
        let mut flushed: Result<(), i32> = Ok(());
        for chunk in ws.radix3_data.iter().flatten() {
            if let Err(e) = dma.flush_backing(&chunk.backing) {
                flushed = Err(e.0);
                break;
            }
        }
        flushed
    } else {
        res
    };

    let res = match res {
        Ok(()) => dma.flush_backing(&bootloader.backing).map_err(|e| e.0),
        Err(e) => Err(e),
    };

    if let Err(e) = res {
        bootloader.release(dma);
        crash_report.release(dma);
        signature.release(dma);
        release_radix3_data(&mut ws.radix3_data, dma);
        radix3.release(dma);
        return Err(e);
    }

    ws.radix3_dma = Some(radix3);
    ws.signature_dma = Some(signature);
    ws.crash_report_dma = Some(crash_report);
    ws.bootloader_dma = Some(bootloader);
    // `sizeOfBootloader` is `pKernelGsp->gspRmBootUcodeSize`: the image length, not the
    // page-aligned allocation `kgspPrepareBootBinaryImage_IMPL` maps it into.
    ws.bootloader_bytes = ucode.image.len() as u64;
    Ok(())
}

/// Addresses of the four boot payload buffers: radix3 page tables, signature, crash-report
/// queue, and the bootloader image with its `sizeOfBootloader`. Every one is mandatory once
/// `prepare_boot_payload_dma` succeeds, and a zero device address is a valid mapping, so
/// absence is reported by the `Option` itself rather than by an address test.
#[inline(never)]
fn payload_boot_dma(ws: &mut GspWorkspace) -> Result<(u64, u64, u64, (u64, u64)), i32> {
    match (
        ws.radix3_dma.as_ref(),
        ws.signature_dma.as_ref(),
        ws.crash_report_dma.as_ref(),
        ws.bootloader_dma.as_ref(),
    ) {
        (Some(r), Some(s), Some(c), Some(b)) => Ok((
            r.mapping.address,
            s.mapping.address,
            c.mapping.address,
            (b.mapping.address, ws.bootloader_bytes),
        )),
        _ => Err(-12),
    }
}

/// Stops the GSP RISC-V core before its boot payload DMA goes back to the allocator.
///
/// `reset_gsp_falcon` is `kflcnReset_TU102`, the sequence `kgspTeardown_TU102` reaches
/// through `kflcnReset_HAL` (`kflcnPreResetWait_GA102`, `kgspResetHw_TU102` then
/// `kflcnWaitForResetToFinish_TU102`), so `true` means the pre-reset handshake, the
/// `ENGINE.RESET` toggle and the IMEM/DMEM scrubbers all completed before the caller
/// frees these buffers. Keeping the register lease and its `Result` out of line leaves
/// `boot_gsp_rm`'s frame under its 1,024-byte budget.
///
/// Families whose `kflcnResetHw` we have not implemented (`kgspResetHw_GH100`,
/// `kgspResetHw_GB100` wait on `ENGINE.RESET_STATUS` instead of just the propagation
/// reads) report `false`, so their buffers stay allocated rather than being freed on a
/// reset that does not prove the engine stopped.
#[inline(never)]
fn stop_gsp_engine(lease: &GpuLease, family: ArchFamily) -> bool {
    if !reset_gsp_falcon_applies_to(family) {
        return false;
    }
    unsafe { lease.lock_register_io() }
        .map(|mut guard| reset_gsp_falcon(&mut guard).is_ok())
        .unwrap_or(false)
}

/// Streams the GSP boot payloads into their own DMA buffers, one page at a time.
struct KernelPayloadSink<'a> {
    dma: &'a mut LinuxDma,
    radix3: &'a DmaBuffer,
    radix3_chunks: &'a [Option<DmaBuffer>],
    radix3_runs: &'a [PageRun],
    signature: &'a DmaBuffer,
    crash_report: &'a DmaBuffer,
    bootloader: &'a DmaBuffer,
}

impl gsp_transport::GspPayloadSink for KernelPayloadSink<'_> {
    fn write(
        &mut self,
        buffer: gsp_transport::GspPayloadBuffer,
        offset: u64,
        bytes: &[u8],
    ) -> Result<(), NvStatus> {
        let target = match buffer {
            gsp_transport::GspPayloadBuffer::Radix3 => self.radix3,
            gsp_transport::GspPayloadBuffer::Radix3Data => {
                return self.write_radix3_data(offset, bytes)
            }
            gsp_transport::GspPayloadBuffer::Signature => self.signature,
            gsp_transport::GspPayloadBuffer::CrashReport => self.crash_report,
            gsp_transport::GspPayloadBuffer::Bootloader => self.bootloader,
        };
        unsafe {
            self.dma
                .write_backing(&target.backing, offset, bytes)
                .map_err(|_| NvStatus(0x40))
        }
    }
}

impl KernelPayloadSink<'_> {
    /// Scatters one contiguous payload slice across the firmware data runs, so a 30 MB
    /// `.fwimage` can land in several physically separate chunks.
    fn write_radix3_data(&mut self, offset: u64, bytes: &[u8]) -> Result<(), NvStatus> {
        let dma = &mut *self.dma;
        let runs = self.radix3_runs;
        let chunks = self.radix3_chunks;
        let mut written = 0usize;
        let mut base = 0u64;
        for (index, run) in runs.iter().enumerate() {
            if written == bytes.len() {
                return Ok(());
            }
            let end = base.checked_add(run.bytes).ok_or(NvStatus(0x40))?;
            let at = offset.checked_add(written as u64).ok_or(NvStatus(0x40))?;
            if at >= end {
                base = end;
                continue;
            }
            let start = at - base;
            let take = ((run.bytes - start) as usize).min(bytes.len() - written);
            let chunk = chunks
                .get(index)
                .and_then(Option::as_ref)
                .ok_or(NvStatus(0x40))?;
            unsafe {
                dma.write_backing(&chunk.backing, start, &bytes[written..written + take])
                    .map_err(|_| NvStatus(0x40))?;
            }
            written += take;
            base = end;
        }
        if written == bytes.len() {
            Ok(())
        } else {
            Err(NvStatus(0x40))
        }
    }
}

struct KernelSequencerHost<'a> {
    regs: &'a mut LockedGpuRegisters,
    reg_save_area: [u32; 8],
    dma: &'a mut LinuxDma,
    cmdq_dma: &'a DmaBuffer,
    msgq_dma: &'a DmaBuffer,
}

impl RegisterIo for KernelSequencerHost<'_> {
    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
        self.regs.read32(offset)
    }
    fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
        self.regs.write32(offset, value)
    }
    fn publish_cmdq(&mut self, ring: &[u8]) -> Result<(), NvStatus> {
        // Publish the payload before the caller rings the producer index.
        unsafe {
            self.dma
                .write_backing(&self.cmdq_dma.backing, 0, ring)
                .map_err(|_| NvStatus(0x40))?;
        }
        self.dma
            .flush_backing(&self.cmdq_dma.backing)
            .map_err(|_| NvStatus(0x40))
    }
    fn refresh_msgq(&mut self, ring: &mut [u8]) -> Result<(), NvStatus> {
        // Copy device-written messages into the CPU ring before decoding.
        unsafe {
            self.dma
                .read_backing(&self.msgq_dma.backing, 0, ring)
                .map_err(|_| NvStatus(0x40))
        }
    }
}

impl SequencerHost for KernelSequencerHost<'_> {
    fn delay_us(&mut self, us: u32) {
        unsafe { nv_rs_os_busy_us(us) };
    }
    fn store_reg(&mut self, index: u32, value: u32) -> Result<(), NvStatus> {
        let slot = self
            .reg_save_area
            .get_mut(index as usize)
            .ok_or(NvStatus::INVALID_ARGUMENT)?;
        *slot = value;
        Ok(())
    }
    fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
        Ok(())
    }
}

/// DMA-backed queue sync shared by the live and boot hosts.
struct GspQueueDma<'a> {
    dma: &'a mut LinuxDma,
    cmdq: &'a DmaBuffer,
    msgq: &'a DmaBuffer,
}

impl GspQueueDma<'_> {
    fn publish_cmdq(&mut self, ring: &[u8]) -> Result<(), NvStatus> {
        unsafe {
            self.dma
                .write_backing(&self.cmdq.backing, 0, ring)
                .map_err(|_| NvStatus(0x40))?;
        }
        self.dma
            .flush_backing(&self.cmdq.backing)
            .map_err(|_| NvStatus(0x40))
    }

    fn refresh_msgq(&mut self, ring: &mut [u8]) -> Result<(), NvStatus> {
        unsafe {
            self.dma
                .read_backing(&self.msgq.backing, 0, ring)
                .map_err(|_| NvStatus(0x40))
        }
    }
}

/// Live PCI BAR0 + sequencer host used by `GspRpcSession` under `nv_rs_rmapi_lock`.
struct GspPciHost<'a> {
    pci: *mut c_void,
    reg_save_area: [u32; 8],
    queue: Option<GspQueueDma<'a>>,
}

impl RegisterIo for GspPciHost<'_> {
    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
        if self.pci.is_null() {
            return Err(NvStatus(0x40));
        }
        let mut val = 0u32;
        let rc = unsafe { nv_rs_pci_read32(self.pci, u64::from(offset), &mut val) };
        if rc == 0 {
            Ok(val)
        } else {
            Err(NvStatus(0x40))
        }
    }

    fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
        if self.pci.is_null() {
            return Err(NvStatus(0x40));
        }
        let rc = unsafe { nv_rs_pci_write32(self.pci, u64::from(offset), value) };
        if rc == 0 {
            Ok(())
        } else {
            Err(NvStatus(0x40))
        }
    }
    fn publish_cmdq(&mut self, ring: &[u8]) -> Result<(), NvStatus> {
        self.queue
            .as_mut()
            .map_or(Ok(()), |queue| queue.publish_cmdq(ring))
    }
    fn refresh_msgq(&mut self, ring: &mut [u8]) -> Result<(), NvStatus> {
        self.queue
            .as_mut()
            .map_or(Ok(()), |queue| queue.refresh_msgq(ring))
    }
}

impl SequencerHost for GspPciHost<'_> {
    fn delay_us(&mut self, us: u32) {
        unsafe { nv_rs_os_busy_us(us) };
    }

    fn store_reg(&mut self, index: u32, value: u32) -> Result<(), NvStatus> {
        let slot = self
            .reg_save_area
            .get_mut(index as usize)
            .ok_or(NvStatus::INVALID_ARGUMENT)?;
        *slot = value;
        Ok(())
    }

    fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
        Ok(())
    }
    /// Wall-clock deadlines for the live-session waits, as for the boot host.
    fn now_us(&mut self) -> Option<u64> {
        Some(crate::clock::LinuxClock.monotonic_ns() / 1000)
    }
}

/// Pure, transport-agnostic GSP-RM RPC client engine operating on any `SequencerHost`
/// (`GspPciHost` in live kernel mode, or a synthetic GSP-RM responder in unit tests).
///
/// Mirrors the exact 580.178.04 RPC dispatch sequence (`_nv013008rm` / `_nv013890rm` /
/// `_nv013893rm` `CONTINUATION_RECORD` fragmentation & reassembly) and handles async
/// `GSP_RUN_CPU_SEQUENCER` (`0x1002`) and `GSP_POST_NOCAT_RECORD` (`0x1020`) events
/// arriving on the status queue while waiting for a synchronous RPC reply.
pub struct GspRpcEngine {
    pub indices: RingIndices,
    pub max_poll_iters: u32,
    /// R595 transport of a live session (null workspace for the R580/R620 page rings).
    r595: R595Link,
    pub sequencer_cmds_executed: u32,
    pub nocat_records_seen: u32,
    pub last_nocat: Option<GspPostNocatRecord>,
}

/// What an R595 live session's engine needs to reach its `msgq` transport. The pointers
/// address the session's own heap workspace (only its `r595_*` queue fields, disjoint from
/// the R580 buffers the forwarding code borrows) and the session's DMA context.
#[derive(Clone, Copy)]
struct R595Link {
    ws: *mut GspWorkspace,
    dma: *mut LinuxDma,
    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
    clock_boost: bool,
}

impl R595Link {
    const NONE: Self = Self {
        ws: ptr::null_mut(),
        dma: ptr::null_mut(),
        rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
            sequence: 0,
            fatal: false,
        },
        clock_boost: false,
    };
}

impl GspRpcEngine {
    pub const fn new(indices: RingIndices, max_poll_iters: u32) -> Self {
        Self {
            indices,
            max_poll_iters,
            r595: R595Link::NONE,
            sequencer_cmds_executed: 0,
            nocat_records_seen: 0,
            last_nocat: None,
        }
    }

    /// Sends `(function, tx_payload)` with automatic `CONTINUATION_RECORD` (`0x47`)
    /// fragmentation and waits for the matching response (reassembling any response
    /// `CONTINUATION_RECORD`s into `rx_out`), while servicing intervening async events
    /// (`GSP_RUN_CPU_SEQUENCER`, `GSP_POST_NOCAT_RECORD`).
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub fn rpc_call<H: SequencerHost>(
        &mut self,
        host: &mut H,
        cmdq: &mut [u8],
        msgq: &mut [u8],
        scratch: &mut [u8],
        function: u32,
        tx_payload: &[u8],
        rx_out: &mut [u8],
        expected_rx_len: usize,
    ) -> Result<(NvStatus, usize), NvStatus> {
        self.rpc_call_with_abi(
            host,
            cmdq,
            msgq,
            scratch,
            function,
            tx_payload,
            rx_out,
            expected_rx_len,
            gsp_abi(),
        )
    }

    /// `_issueRpcAndWaitLarge(bBidirectional)` over the live session's `msgq`. A reply with
    /// a failing RPC result or a transport failure is an `Err`, as the R580 callers treat
    /// both alike (`unwrap_or_else(|e| e)`).
    #[inline(never)]
    fn rpc_call_r595<H: SequencerHost>(
        &mut self,
        host: &mut H,
        function: u32,
        tx_payload: &[u8],
        rx_out: &mut [u8],
        expected_rx_len: usize,
    ) -> Result<(NvStatus, usize), NvStatus> {
        let link = &mut self.r595;
        if link.ws.is_null() || link.dma.is_null() {
            return Err(NvStatus::NOT_SUPPORTED);
        }
        // SAFETY: both pointers belong to the live session that owns this engine; only the
        // workspace's `r595_*` fields are touched here, which no caller borrows.
        let (ws, dma) = unsafe { (link.ws, &mut *link.dma) };
        let cap = expected_rx_len.min(rx_out.len());
        let (q, elem, queue, pages) = unsafe {
            (
                &mut (*ws).r595_q,
                &mut (*ws).r595_elem,
                (*ws).r595_queue.as_ref(),
                &(*ws).r595_queue_pages,
            )
        };
        let mut mem = DmaQueueMem {
            dma,
            buf: queue,
            pages,
            len: (R595_QUEUE_PAGES as usize) * 0x1000,
        };
        let n = nv_rs_core::gpu::gsp_boot_r595::issue_rpc_and_wait_large_r595(
            host,
            q,
            &mut mem,
            elem,
            &mut link.rpc,
            function,
            tx_payload,
            &mut rx_out[..cap],
            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send,
            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply,
        )?;
        Ok((NvStatus::OK, n))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn rpc_call_with_abi<H: SequencerHost>(
        &mut self,
        host: &mut H,
        cmdq: &mut [u8],
        msgq: &mut [u8],
        scratch: &mut [u8],
        function: u32,
        tx_payload: &[u8],
        rx_out: &mut [u8],
        expected_rx_len: usize,
        abi: GspAbiVersion,
    ) -> Result<(NvStatus, usize), NvStatus> {
        // R595 talks over `msgq` shared memory (`gsp_boot_r595`), not this page ring.
        if abi == GspAbiVersion::R595 {
            let _ = (cmdq, msgq, scratch);
            return self.rpc_call_r595(host, function, tx_payload, rx_out, expected_rx_len);
        }
        let (start_seq, _packets) = match abi {
            GspAbiVersion::R620 => gsp_transport::send_rpc_fragmented_620(
                host,
                &mut self.indices,
                PRIMARY_QUEUE_ID,
                cmdq,
                scratch,
                function,
                tx_payload,
                0,
                MSG_PAGE_BYTES - MSG_ELEM_HDR_620_NO_ENC,
            )?,
            GspAbiVersion::R580 | GspAbiVersion::R595 => gsp_transport::send_rpc_fragmented(
                host,
                &mut self.indices,
                PRIMARY_QUEUE_ID,
                cmdq,
                scratch,
                function,
                tx_payload,
                0,
                GSP_PACKET_MAX_RPC_BYTES,
            )?,
        };
        let cap = expected_rx_len.min(rx_out.len());
        let mut asm = ContinuationAssembler::new(function, start_seq, cap);
        let polls = self.max_poll_iters.max(1);
        let pstart = match abi {
            GspAbiVersion::R620 => MSG_ELEM_HDR_620_NO_ENC + RPC_HEADER_BYTES,
            GspAbiVersion::R580 | GspAbiVersion::R595 => MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES,
        };
        for _ in 0..polls {
            let received = match abi {
                GspAbiVersion::R620 => gsp_transport::recv_rpc_620(
                    host,
                    &mut self.indices,
                    PRIMARY_QUEUE_ID,
                    msgq,
                    scratch,
                )?
                .map(|(_, rpc, plen)| (rpc, plen)),
                GspAbiVersion::R580 | GspAbiVersion::R595 => gsp_transport::recv_rpc(
                    host,
                    &mut self.indices,
                    PRIMARY_QUEUE_ID,
                    msgq,
                    scratch,
                )?
                .map(|(_, rpc, plen)| (rpc, plen)),
            };
            match received {
                Some((rpc, plen)) => {
                    if rpc.function == event::GSP_RUN_CPU_SEQUENCER {
                        let ran = gsp_transport::dispatch_sequencer_event(
                            host,
                            &rpc,
                            &scratch[pstart..pstart + plen],
                        )?;
                        self.sequencer_cmds_executed =
                            self.sequencer_cmds_executed.saturating_add(ran);
                        continue;
                    }
                    if rpc.function == event::GSP_POST_NOCAT_RECORD {
                        if let Ok(rec) =
                            GspPostNocatRecord::decode(&scratch[pstart..pstart + plen])
                        {
                            self.last_nocat = Some(rec);
                        }
                        self.nocat_records_seen = self.nocat_records_seen.saturating_add(1);
                        continue;
                    }
                    if rpc.function >= event::FIRST_EVENT {
                        // Other async GSP notification events (e.g. POST_EVENT, UCODE_LIBOS_PRINT)
                        continue;
                    }
                    let done = asm
                        .push(&rpc, &scratch[pstart..pstart + plen], &mut rx_out[..cap])
                        .map_err(|_| NvStatus(0x25))?;
                    if done {
                        return Ok((asm.primary_status(), asm.received_bytes()));
                    }
                }
                None => host.delay_us(10),
            }
        }
        Err(NvStatus(0x65)) // NV_ERR_TIMEOUT
    }

    /// `_nv054434rm`: `ALLOC_ROOT` (`0x02`, 108-byte payload).
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub fn alloc_root<H: SequencerHost>(
        &mut self,
        host: &mut H,
        cmdq: &mut [u8],
        msgq: &mut [u8],
        scratch: &mut [u8],
        tx_buf: &mut [u8],
        rx_buf: &mut [u8],
        client: u32,
        process_id: u32,
        name: &[u8],
    ) -> Result<NvStatus, NvStatus> {
        if tx_buf.len() < ALLOC_ROOT_PAYLOAD_BYTES {
            return Err(NvStatus::INVALID_ARGUMENT);
        }
        zero_bytes_novec(&mut tx_buf[..ALLOC_ROOT_PAYLOAD_BYTES]);
        wr_u32_le(tx_buf, 0x00, client);
        wr_u32_le(tx_buf, 0x04, process_id);
        let copy_len = name.len().min(99);
        copy_bytes_novec(&mut tx_buf[0x08..0x08 + copy_len], &name[..copy_len]);
        let (st, _) = self.rpc_call(
            host,
            cmdq,
            msgq,
            scratch,
            func::ALLOC_ROOT,
            &tx_buf[..ALLOC_ROOT_PAYLOAD_BYTES],
            rx_buf,
            ALLOC_ROOT_PAYLOAD_BYTES,
        )?;
        Ok(st)
    }

    /// `_nv054869rm`: `rpcRmApiControl` (`GSP_RM_CONTROL` `0x4c`).
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub fn rm_control<H: SequencerHost>(
        &mut self,
        host: &mut H,
        cmdq: &mut [u8],
        msgq: &mut [u8],
        scratch: &mut [u8],
        tx_buf: &mut [u8],
        rx_buf: &mut [u8],
        client: u32,
        object: u32,
        cmd: u32,
        params: &mut [u8],
    ) -> Result<NvStatus, NvStatus> {
        let total = RM_CONTROL_HEADER_BYTES
            .checked_add(params.len())
            .ok_or(NvStatus::INVALID_ARGUMENT)?;
        if total > tx_buf.len() || total > rx_buf.len() {
            return Err(NvStatus::INVALID_ARGUMENT);
        }
        zero_bytes_novec(&mut tx_buf[..RM_CONTROL_HEADER_BYTES]);
        wr_u32_le(tx_buf, 0x00, client);
        wr_u32_le(tx_buf, 0x04, object);
        wr_u32_le(tx_buf, 0x08, cmd);
        wr_u32_le(tx_buf, 0x0c, 0);
        wr_u32_le(tx_buf, 0x10, params.len() as u32);
        copy_bytes_novec(&mut tx_buf[RM_CONTROL_HEADER_BYTES..total], params);
        let (st, rx_len) = self.rpc_call(
            host,
            cmdq,
            msgq,
            scratch,
            func::GSP_RM_CONTROL,
            &tx_buf[..total],
            rx_buf,
            total,
        )?;
        if rx_len >= RM_CONTROL_HEADER_BYTES {
            if let Ok((_out_hdr, out_params)) = RmControlHeader::decode(&rx_buf[..rx_len]) {
                copy_bytes_novec(params, out_params);
            }
        }
        Ok(st)
    }

    /// `_nv054866rm`: `rpcRmApiAlloc` (`GSP_RM_ALLOC` `0x67`).
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub fn rm_alloc<H: SequencerHost>(
        &mut self,
        host: &mut H,
        cmdq: &mut [u8],
        msgq: &mut [u8],
        scratch: &mut [u8],
        tx_buf: &mut [u8],
        rx_buf: &mut [u8],
        client: u32,
        parent: u32,
        object: u32,
        class: u32,
        params: &mut [u8],
    ) -> Result<NvStatus, NvStatus> {
        let total = RM_ALLOC_HEADER_BYTES
            .checked_add(params.len())
            .ok_or(NvStatus::INVALID_ARGUMENT)?;
        if total > tx_buf.len() || total > rx_buf.len() {
            return Err(NvStatus::INVALID_ARGUMENT);
        }
        zero_bytes_novec(&mut tx_buf[..RM_ALLOC_HEADER_BYTES]);
        wr_u32_le(tx_buf, 0x00, client);
        wr_u32_le(tx_buf, 0x04, parent);
        wr_u32_le(tx_buf, 0x08, object);
        wr_u32_le(tx_buf, 0x0c, class);
        wr_u32_le(tx_buf, 0x10, 0);
        wr_u32_le(tx_buf, 0x14, params.len() as u32);
        copy_bytes_novec(&mut tx_buf[RM_ALLOC_HEADER_BYTES..total], params);
        let (st, rx_len) = self.rpc_call(
            host,
            cmdq,
            msgq,
            scratch,
            func::GSP_RM_ALLOC,
            &tx_buf[..total],
            rx_buf,
            total,
        )?;
        if rx_len >= RM_ALLOC_HEADER_BYTES {
            if let Ok((_out_hdr, out_params)) = RmAllocHeader::decode(&rx_buf[..rx_len]) {
                copy_bytes_novec(params, out_params);
            }
        }
        Ok(st)
    }

    /// `_nv054889rm`: `rpcRmApiFree` (`FREE` `0x0a`).
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub fn rm_free<H: SequencerHost>(
        &mut self,
        host: &mut H,
        cmdq: &mut [u8],
        msgq: &mut [u8],
        scratch: &mut [u8],
        tx_buf: &mut [u8],
        rx_buf: &mut [u8],
        client: u32,
        object: u32,
    ) -> Result<NvStatus, NvStatus> {
        let payload = FreePayload {
            client,
            parent: 0,
            object,
            status: 0,
        };
        let n = payload
            .encode(tx_buf)
            .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
        let (st, _) = self.rpc_call(
            host,
            cmdq,
            msgq,
            scratch,
            func::FREE,
            &tx_buf[..n],
            rx_buf,
            FREE_PAYLOAD_BYTES,
        )?;
        Ok(st)
    }

    /// `_nv054887rm`: `rpcRmApiDupObject` (`DUP_OBJECT` `0x15`).
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub fn rm_dup_object<H: SequencerHost>(
        &mut self,
        host: &mut H,
        cmdq: &mut [u8],
        msgq: &mut [u8],
        scratch: &mut [u8],
        tx_buf: &mut [u8],
        rx_buf: &mut [u8],
        payload: DupObjectPayload,
    ) -> Result<NvStatus, NvStatus> {
        let n = payload
            .encode(tx_buf)
            .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
        let (st, _) = self.rpc_call(
            host,
            cmdq,
            msgq,
            scratch,
            func::DUP_OBJECT,
            &tx_buf[..n],
            rx_buf,
            DUP_OBJECT_PAYLOAD_BYTES,
        )?;
        Ok(st)
    }

    /// `_nv054844rm`: `rpcMapMemoryDma` (`MAP_MEMORY_DMA` `0x0e`).
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub fn map_memory_dma<H: SequencerHost>(
        &mut self,
        host: &mut H,
        cmdq: &mut [u8],
        msgq: &mut [u8],
        scratch: &mut [u8],
        tx_buf: &mut [u8],
        rx_buf: &mut [u8],
        payload: &mut MapMemoryDmaPayload,
    ) -> Result<NvStatus, NvStatus> {
        let n = payload
            .encode(tx_buf)
            .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
        let (st, rx_len) = self.rpc_call(
            host,
            cmdq,
            msgq,
            scratch,
            func::MAP_MEMORY_DMA,
            &tx_buf[..n],
            rx_buf,
            MAP_MEMORY_DMA_PAYLOAD_BYTES,
        )?;
        if st == NvStatus::OK && rx_len >= MAP_MEMORY_DMA_PAYLOAD_BYTES {
            if let Ok(decoded) = MapMemoryDmaPayload::decode(&rx_buf[..rx_len]) {
                payload.dma_offset = decoded.dma_offset;
            }
        }
        Ok(st)
    }

    /// `_nv054924rm`: `UNLOADING_GUEST_DRIVER` v1 (`0x2f`, 8-byte payload).
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub fn unloading_guest_driver<H: SequencerHost>(
        &mut self,
        host: &mut H,
        cmdq: &mut [u8],
        msgq: &mut [u8],
        scratch: &mut [u8],
        tx_buf: &mut [u8],
        rx_buf: &mut [u8],
        in_pm_transition: bool,
        gc6_entering: bool,
        new_level: u32,
    ) -> Result<NvStatus, NvStatus> {
        let payload = UnloadingGuestDriverPayload {
            in_pm_transition,
            gc6_entering,
            new_level,
        };
        let n = payload
            .encode_v1(tx_buf)
            .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
        let (st, _) = self.rpc_call(
            host,
            cmdq,
            msgq,
            scratch,
            func::UNLOADING_GUEST_DRIVER,
            &tx_buf[..n],
            rx_buf,
            UNLOADING_GUEST_DRIVER_V1_BYTES,
        )?;
        Ok(st)
    }
}

/// Persistent live GSP-RM RPC session for one Turing–Blackwell GPU.
struct LiveGspSession {
    active: bool,
    gpu_id: u32,
    pci: *mut c_void,
    family: ArchFamily,
    engine: GspRpcEngine,
    workspace: *mut GspWorkspace,
    dma: Option<LinuxDma>,
    wpr_dma: Option<DmaBuffer>,
    cmdq_dma: Option<DmaBuffer>,
    msgq_dma: Option<DmaBuffer>,
    /// `kgspCreateRadix3` page tables; the `.fwimage` data pages are the chunks below.
    radix3_dma: Option<DmaBuffer>,
    /// `.fwimage` data pages, allocated as [`GSP_RADIX3_CHUNK_BYTES`] runs.
    radix3_data: [Option<DmaBuffer>; GSP_RADIX3_MAX_CHUNKS],
    /// `_kgspCreateSignatureMemdesc` buffer (`.fwsignature_<chip>`, 256-byte aligned).
    signature_dma: Option<DmaBuffer>,
    /// CrashCat sysmem queue handed to GSP-RM as `sysmemAddrOfCrashReportQueue`.
    crash_report_dma: Option<DmaBuffer>,
    bootloader_dma: Option<DmaBuffer>,
}

impl LiveGspSession {
    const fn empty() -> Self {
        Self {
            active: false,
            gpu_id: 0,
            pci: ptr::null_mut(),
            family: ArchFamily::Turing,
            engine: GspRpcEngine::new(RingIndices::new(GSP_RING_PAGES), GSP_RPC_POLL_ITERS),
            workspace: ptr::null_mut(),
            dma: None,
            wpr_dma: None,
            cmdq_dma: None,
            msgq_dma: None,
            radix3_dma: None,
            radix3_data: [const { None }; GSP_RADIX3_MAX_CHUNKS],
            signature_dma: None,
            crash_report_dma: None,
            bootloader_dma: None,
        }
    }

    /// R595 live session: `kgspUnloadRm` over `msgq` (no RPC once fatal), FSP clock-boost
    /// disable, then release on a valid halt or park otherwise (bus mastering cleared,
    /// recovery latched), exactly as the boot path decides.
    #[inline(never)]
    fn teardown_r595(&mut self) {
        // Withdraw the link before the DMA context it points into moves out of the slot
        // (Codex round 10, J2): from here only the local `dma` is used.
        let link = self.engine.r595;
        self.engine.r595 = R595Link::NONE;
        let ws = self.workspace;
        let Some(mut dma) = self.dma.take() else {
            return;
        };
        let mut host = GspPciHost {
            pci: self.pci,
            reg_save_area: [0; 8],
            queue: None,
        };
        let mut rpc = link.rpc;
        let unloaded = {
            let (q, elem, queue, pages) = unsafe {
                (
                    &mut (*ws).r595_q,
                    &mut (*ws).r595_elem,
                    (*ws).r595_queue.as_ref(),
                    &(*ws).r595_queue_pages,
                )
            };
            let mut mem = DmaQueueMem {
                dma: &mut dma,
                buf: queue,
                pages,
                len: (R595_QUEUE_PAGES as usize) * 0x1000,
            };
            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
                &mut host,
                q,
                &mut mem,
                elem,
                &mut rpc,
                nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
            )
        };
        if link.clock_boost {
            let _ = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
                &mut host,
                unsafe { &mut (*ws).r595_fsp_pkt },
                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
            );
        }
        if rpc.fatal {
            r595_latch_recovery(self.gpu_id);
        }
        let note_val = match unloaded.status {
            Ok(()) => 0,
            Err(s) => 0x8000_0000 | s.0,
        };
        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
        let decision =
            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
        let owned = HeapWorkspace(unsafe { NonNull::new_unchecked(ws) });
        self.workspace = ptr::null_mut();
        self.engine.r595 = R595Link::NONE;
        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
        } else {
            if unsafe { nv_rs_bus_master_off(self.pci) } != 0 {
                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
            }
            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
            park_r595(self.gpu_id, owned, dma, true);
        }
        self.active = false;
        self.gpu_id = 0;
        self.pci = ptr::null_mut();
    }

    #[inline(never)]
    fn teardown(&mut self) {
        if self.active && !self.engine.r595.ws.is_null() && !self.pci.is_null() {
            self.teardown_r595();
            return;
        }
        if self.active && !self.pci.is_null() && !self.workspace.is_null() {
            let queue = match (
                self.dma.as_mut(),
                self.cmdq_dma.as_ref(),
                self.msgq_dma.as_ref(),
            ) {
                (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
                    dma,
                    cmdq,
                    msgq,
                }),
                _ => None,
            };
            let mut host = GspPciHost {
                pci: self.pci,
                reg_save_area: [0; 8],
                queue,
            };
            let ws = unsafe { &mut *self.workspace };
            let st = self.engine.unloading_guest_driver(
                &mut host,
                &mut ws.cmdq,
                &mut ws.msgq,
                &mut ws.scratch,
                &mut ws.tx_payload,
                &mut ws.rx_payload,
                false,
                false,
                0,
            );
            let note_val = match st {
                Ok(s) => s.0,
                Err(s) => 0x8000_0000 | s.0,
            };
            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
        }
        // `kgspTeardown_TU102` resets the GSP before FWSEC-SB and Booter Unload, so the
        // engine can no longer write through the addresses it was handed before anything
        // it addressed is torn down. A failed `UNLOADING_GUEST_DRIVER` leaves GSP-RM
        // running, which is exactly when that ordering matters.
        let engine_stopped = if self.pci.is_null() || !reset_gsp_falcon_applies_to(self.family) {
            false
        } else {
            let mut host = GspPciHost {
                pci: self.pci,
                reg_save_area: [0; 8],
                queue: None,
            };
            reset_gsp_falcon(&mut host).is_ok()
        };
        if let Some(mut dma) = self.dma.take() {
            if engine_stopped {
                if let Some(b) = self.bootloader_dma.take() {
                    b.release(&mut dma);
                }
                if let Some(b) = self.crash_report_dma.take() {
                    b.release(&mut dma);
                }
                if let Some(b) = self.signature_dma.take() {
                    b.release(&mut dma);
                }
                if let Some(b) = self.radix3_dma.take() {
                    b.release(&mut dma);
                }
                release_radix3_data(&mut self.radix3_data, &mut dma);
                if let Some(b) = self.msgq_dma.take() {
                    b.release(&mut dma);
                }
                if let Some(b) = self.cmdq_dma.take() {
                    b.release(&mut dma);
                }
                if let Some(b) = self.wpr_dma.take() {
                    b.release(&mut dma);
                }
                let _ = dma.close_in_place();
            }
            // If the engine could not be stopped, everything it can address stays
            // allocated: only the host-side descriptors are dropped.
        }
        if !self.workspace.is_null() {
            let raw = self.workspace;
            self.workspace = ptr::null_mut();
            let _ = unsafe { nv_rs_clock_store_free(raw.cast()) };
        }
        self.active = false;
        self.gpu_id = 0;
        self.pci = ptr::null_mut();
    }
}

struct GspSessionPool {
    sessions: [LiveGspSession; MAX_GSP_SESSIONS],
}

impl GspSessionPool {
    const fn new() -> Self {
        Self {
            sessions: [const { LiveGspSession::empty() }; MAX_GSP_SESSIONS],
        }
    }

    /// Teardown lookup: the session of exactly `gpu_id`; `0` is a real GPU id here, never a
    /// wildcard (Codex round 47, M5).
    fn exact_mut(&mut self, gpu_id: u32) -> Option<&mut LiveGspSession> {
        self.sessions
            .iter_mut()
            .find(|s| s.active && s.gpu_id == gpu_id)
    }

    /// Forwarding lookup (`0` = "the only live GPU"); never used to tear a session down.
    fn by_gpu_mut(&mut self, gpu_id: u32) -> Option<&mut LiveGspSession> {
        if gpu_id == 0 {
            // "Any GPU" is only unambiguous with exactly one live session; forwarding an RM
            // call to the wrong GPU is worse than not forwarding it (Codex round 10, J5, until
            // calls are routed by the GPU that owns their objects).
            if self.sessions.iter().filter(|s| s.active).count() != 1 {
                return None;
            }
            self.sessions.iter_mut().find(|s| s.active)
        } else {
            self.sessions
                .iter_mut()
                .find(|s| s.active && s.gpu_id == gpu_id)
        }
    }

    fn any_active(&self) -> bool {
        self.sessions.iter().any(|s| s.active)
    }

    fn has_active(&self, gpu_id: u32) -> bool {
        self.sessions
            .iter()
            .any(|s| s.active && (gpu_id == 0 || s.gpu_id == gpu_id))
    }

    /// Exact lookup: unlike [`Self::has_active`], `0` is a real GPU id and not a wildcard.
    fn has_session(&self, gpu_id: u32) -> bool {
        self.sessions.iter().any(|s| s.active && s.gpu_id == gpu_id)
    }

    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn install(
        &mut self,
        gpu_id: u32,
        pci: *mut c_void,
        family: ArchFamily,
        indices: RingIndices,
        mut dma: LinuxDma,
        wpr_dma: DmaBuffer,
        cmdq_dma: DmaBuffer,
        msgq_dma: DmaBuffer,
        mut workspace: HeapWorkspace,
    ) -> Result<(), i32> {
        if let Some(existing) = self
            .sessions
            .iter_mut()
            .find(|s| s.active && s.gpu_id == gpu_id)
        {
            existing.teardown();
        }
        let Some(slot) = self.sessions.iter_mut().find(|s| !s.active) else {
            // No slot will take these buffers. The GPU has already booted, so its GSP is
            // running with these addresses: stop it first, exactly as the non-install path
            // does. `DmaBuffer` has no `Drop`, so whatever cannot be released safely is
            // leaked deliberately rather than freed under a live engine.
            let engine_stopped = if pci.is_null() || !reset_gsp_falcon_applies_to(family) {
                false
            } else {
                let mut host = GspPciHost {
                    pci,
                    reg_save_area: [0; 8],
                    queue: None,
                };
                reset_gsp_falcon(&mut host).is_ok()
            };
            if engine_stopped {
                let state = workspace.as_mut();
                if let Some(b) = state.bootloader_dma.take() {
                    b.release(&mut dma);
                }
                if let Some(b) = state.crash_report_dma.take() {
                    b.release(&mut dma);
                }
                if let Some(b) = state.signature_dma.take() {
                    b.release(&mut dma);
                }
                if let Some(b) = state.radix3_dma.take() {
                    b.release(&mut dma);
                }
                release_radix3_data(&mut state.radix3_data, &mut dma);
                msgq_dma.release(&mut dma);
                cmdq_dma.release(&mut dma);
                wpr_dma.release(&mut dma);
                let _ = dma.close_in_place();
            }
            return Err(-12);
        };
        slot.active = true;
        slot.gpu_id = gpu_id;
        slot.pci = pci;
        slot.family = family;
        slot.engine = GspRpcEngine::new(indices, GSP_RPC_POLL_ITERS);
        {
            let state = workspace.as_mut();
            slot.radix3_dma = state.radix3_dma.take();
            for (dst, src) in slot.radix3_data.iter_mut().zip(state.radix3_data.iter_mut()) {
                *dst = src.take();
            }
            slot.signature_dma = state.signature_dma.take();
            slot.crash_report_dma = state.crash_report_dma.take();
            slot.bootloader_dma = state.bootloader_dma.take();
        }
        slot.workspace = workspace.into_raw();
        slot.dma = Some(dma);
        slot.wpr_dma = Some(wpr_dma);
        slot.cmdq_dma = Some(cmdq_dma);
        slot.msgq_dma = Some(msgq_dma);
        Ok(())
    }
}

static mut GSP_SESSIONS: GspSessionPool = GspSessionPool::new();

/// R595 boot memory that FSP / GSP-FMC may still address after a failed boot whose stop
/// could not be confirmed. Clearing bus mastering only stops new requests; it does not
/// prove earlier transactions drained, and the IOMMU mapping stays live. So the memory is
/// never freed here: it stays owned (reachable) until a verified reset, and the GPU is
/// latched "recovery required" so no later open re-enables mastering or boots again.
struct ParkedR595 {
    gpu_id: u32,
    active: bool,
    /// Why it is parked: `true` = the device may still address the memory (reset
    /// required, latched in `R595_RECOVERY`); `false` = host cleanup failed after the
    /// device was proven quiet (cleanup pending; Codex K6). Both block a new boot of
    /// this GPU while the slot is held.
    reset_required: bool,
    workspace: *mut GspWorkspace,
    dma: Option<LinuxDma>,
}

const MAX_PARKED_R595: usize = 4;
static mut R595_PARKED: [ParkedR595; MAX_PARKED_R595] = [const {
    ParkedR595 {
        gpu_id: 0,
        active: false,
        reset_required: false,
        workspace: ptr::null_mut(),
        dma: None,
    }
}; MAX_PARKED_R595];

/// GPUs that need a reset before another R595 boot (`gpu_id + 1`; 0 = free slot). Kept
/// apart from the parking table so the latch survives even when no parking slot is left;
/// an overflow refuses every R595 boot.
static R595_RECOVERY: [core::sync::atomic::AtomicU32; 16] =
    [const { core::sync::atomic::AtomicU32::new(0) }; 16];
static R595_RECOVERY_OVERFLOW: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);
/// One R595 boot at a time, claimed before the firmware request: serialises the latch
/// check, the boot and `R595_PARKED` across GPUs and entry paths.
static R595_BOOT_BUSY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

struct R595BootClaim;

impl R595BootClaim {
    fn take() -> Option<Self> {
        use core::sync::atomic::Ordering;
        R595_BOOT_BUSY
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .ok()
            .map(|_| Self)
    }
}

impl Drop for R595BootClaim {
    fn drop(&mut self) {
        R595_BOOT_BUSY.store(false, core::sync::atomic::Ordering::Release);
    }
}

/// Latches "reset required" for `gpu_id`.
fn r595_latch_recovery(gpu_id: u32) {
    use core::sync::atomic::Ordering;
    let key = gpu_id.wrapping_add(1);
    if R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key) {
        return;
    }
    for s in R595_RECOVERY.iter() {
        if s.compare_exchange(0, key, Ordering::AcqRel, Ordering::Acquire).is_ok() {
            return;
        }
    }
    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
}

/// Whether `gpu_id` needs a reset before any new R595 boot.
fn r595_recovery_required(gpu_id: u32) -> bool {
    use core::sync::atomic::Ordering;
    let key = gpu_id.wrapping_add(1);
    R595_RECOVERY_OVERFLOW.load(Ordering::Acquire)
        || R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key)
        || r595_cleanup_pending(gpu_id)
}

/// Whether `gpu_id` still has parked R595 memory (either reason). Callers hold the R595
/// boot claim.
fn r595_cleanup_pending(gpu_id: u32) -> bool {
    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| p.active && p.gpu_id == gpu_id) }
}

/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
fn r595_park_slot_free() -> bool {
    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| !p.active) }
}

/// Keeps `ws` and `dma` alive for `gpu_id`. With no free slot they are leaked on purpose
/// (still never freed under a possibly live device).
#[inline(never)]
fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
    let slot = parked.iter_mut().find(|p| !p.active);
    if reset_required || slot.is_none() {
        // With no slot left nothing else would block a new boot of this GPU.
        r595_latch_recovery(gpu_id);
    }
    match slot {
        Some(slot) => {
            slot.gpu_id = gpu_id;
            slot.active = true;
            slot.reset_required = reset_required;
            slot.workspace = ws.into_raw();
            slot.dma = Some(dma);
        }
        None => {
            let _ = ws.into_raw();
            mem::forget(dma);
        }
    }
}

/// Returns `true` if `gpu_id` (or any GPU when `gpu_id == 0`) has an active live GSP-RM RPC session.
pub fn has_active_session(gpu_id: u32) -> bool {
    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_active(gpu_id) }
}

/// Returns `true` if `gpu_id` (exact match, `0` included) has an active live GSP-RM
/// session. `nv_rs_gpu_first_open` uses it to reuse a session instead of booting GSP a
/// second time for a GPU that already owns one.
pub fn has_session_for(gpu_id: u32) -> bool {
    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_session(gpu_id) }
}

/// Returns `true` if any Turing–Blackwell GPU has an active live GSP-RM RPC session.
pub fn any_active_session() -> bool {
    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).any_active() }
}

/// Sends `UNLOADING_GUEST_DRIVER` (`0x2f`) and tears down the live GSP-RM session of exactly
/// `gpu_id`, taking the forwarding lock (`nv_rs_rmapi_lock`) for it. Lock order: a caller may
/// hold the RM API lock, never `nv_rs_rmapi_lock` (use [`teardown_gsp_rm_locked`] then).
#[inline(never)]
pub fn teardown_gsp_rm(gpu_id: u32) {
    let _publish = SessionPublishGuard::acquire();
    unsafe { teardown_gsp_rm_locked(gpu_id) };
}

/// As [`teardown_gsp_rm`], for a caller that already holds `nv_rs_rmapi_lock` (RM API node
/// release, the publish guard of `run_gsp_live_session`). Forwarding reads the pool under the
/// same lock, so no forwarded call can hold the session's DMA context while it goes, and the
/// lookup is exact: GPU id 0 is not a wildcard for teardown (Codex round 47, M5).
///
/// # Safety
/// The caller holds `nv_rs_rmapi_lock` (checked with lockdep / a warning in the kernel).
#[inline(never)]
pub unsafe fn teardown_gsp_rm_locked(gpu_id: u32) {
    unsafe { nv_rs_rmapi_session_assert_held() };
    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
    if let Some(session) = pool.exact_mut(gpu_id) {
        session.teardown();
    }
}

/// Keeps a live GSP-RM session (`bringup=9` / `runtime_engines=1`) for as long as the GPU's
/// runtime owner runs (Codex round 10, J3/J4): the first-open thread parks the way the GV100
/// runtime does, so the opening file succeeds instead of reading `-EIO`; a stop request (last
/// close, PCI removal, suspend) wakes it, and the session is withdrawn and torn down under
/// the forwarding lock. Returns when the session is gone.
pub fn run_gsp_live_session(pci: *mut c_void) {
    extern "C" {
        fn nv_rs_runtime_park(pci: *mut c_void);
        fn nv_rs_runtime_current_is_worker(pci: *mut c_void) -> bool;
        fn nv_rs_runtime_worker_parked(pci: *mut c_void) -> bool;
        fn nv_rs_rm_api_lock();
        fn nv_rs_rm_api_unlock();
    }
    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
    // Exact GPU id, read under the forwarding lock (Codex round 49): GPU 0 must not mistake
    // another GPU's session for its own, and the guard is released before any park.
    let live = {
        let _publish = SessionPublishGuard::acquire();
        has_session_for(gpu_id)
    };
    if !live {
        return;
    }
    // Only the GPU's runtime worker parks (Codex round 46). A first-open on any other thread
    // (the diagnostic node) leaves a session a parked worker owns alone; one it installed
    // itself has no owner to keep it, so it is torn down again, as before level 9 existed.
    if !unsafe { nv_rs_runtime_current_is_worker(pci) } {
        if !unsafe { nv_rs_runtime_worker_parked(pci) } {
            teardown_gsp_rm(gpu_id);
        }
        return;
    }
    // `nv_rs_runtime_park` expects the RM API lock held: it drops it on the first park (so
    // other GPUs can initialize), completes GV100-only GR-reset/HSHUB requests with -ENOSYS,
    // and takes the lock back when stop is requested.
    unsafe { nv_rs_rm_api_lock() };
    unsafe { nv_rs_runtime_park(pci) };
    // Lock order rm_api -> nv_rs_rmapi_lock, as everywhere else.
    teardown_gsp_rm(gpu_id);
    unsafe { nv_rs_rm_api_unlock() };
}

/// Tears down all live GSP-RM sessions (sending `UNLOADING_GUEST_DRIVER` on each) during shutdown.
///
/// # Safety
/// The caller holds `nv_rs_rmapi_lock` (the shutdown close of the RM API node).
#[inline(never)]
pub unsafe fn teardown_all_gsp_sessions() {
    unsafe { nv_rs_rmapi_session_assert_held() };
    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
    for session in pool.sessions.iter_mut() {
        if session.active {
            session.teardown();
        }
    }
}

/// Forwards an RM ioctl escape (`ALLOC` `0x2b`, `CONTROL` `0x2a`, `FREE` `0x29`,
/// `DUP_OBJECT` `0x34`, `MAP_MEMORY_DMA` `0x57`) over the live GSP-RM RPC command queue
/// for `gpu_id`.
///
/// Returns `Some(status)` when forwarded to GSP-RM (with `top` status word and `params`
/// updated in-place), or `None` when no GSP-RM session owns `gpu_id` or the escape is
/// handled locally.
#[inline(never)]
pub fn forward_escape(
    gpu_id: u32,
    escape: u32,
    top: &mut [u8],
    params: &mut [u8],
) -> Option<NvStatus> {
    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
    let session = pool.by_gpu_mut(gpu_id)?;
    if !session.active || session.pci.is_null() || session.workspace.is_null() {
        return None;
    }
    // An R595 session reaches its DMA context only through its link (one exclusive
    // `&mut LinuxDma` per call, under `nv_rs_rmapi_lock`); the R580 page-ring queue is built
    // only for R580 sessions, so the two never borrow the same context (Codex round 10, J2).
    let r595 = !session.engine.r595.ws.is_null();
    // R595: the link reaches the DMA context only for this call, through a pointer freshly
    // derived from the locked session's own field (disjoint from `engine`), and cleared
    // again below; nothing stores it between calls (Codex round 46, M5).
    if r595 {
        session.engine.r595.dma = session.dma.as_mut().map_or(ptr::null_mut(), |d| d as *mut _);
    }
    let queue = if r595 {
        None
    } else {
        match (
            session.dma.as_mut(),
            session.cmdq_dma.as_ref(),
            session.msgq_dma.as_ref(),
        ) {
            (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
                dma,
                cmdq,
                msgq,
            }),
            _ => None,
        }
    };
    let mut host = GspPciHost {
        pci: session.pci,
        reg_save_area: [0; 8],
        queue,
    };
    let ws = unsafe { &mut *session.workspace };
    let status = match escape {
        // NV_ESC_RM_FREE (0x29, 0x10 bytes: hRoot, hObjectParent, hObjectOld, status)
        0x29 if top.len() >= 0x10 => {
            let client = rd_u32_le(top, 0);
            let object = rd_u32_le(top, 8);
            let st = session
                .engine
                .rm_free(
                    &mut host,
                    &mut ws.cmdq,
                    &mut ws.msgq,
                    &mut ws.scratch,
                    &mut ws.tx_payload,
                    &mut ws.rx_payload,
                    client,
                    object,
                )
                .unwrap_or_else(|e| e);
            wr_u32_le(top, 12, st.0);
            Some(st)
        }
        // NV_ESC_RM_CONTROL (0x2a, 0x20 bytes: hClient, hObject, cmd, flags, params_ptr, params_size, status)
        0x2a if top.len() >= 0x20 => {
            let client = rd_u32_le(top, 0);
            let object = rd_u32_le(top, 4);
            let cmd = rd_u32_le(top, 8);
            let st = session
                .engine
                .rm_control(
                    &mut host,
                    &mut ws.cmdq,
                    &mut ws.msgq,
                    &mut ws.scratch,
                    &mut ws.tx_payload,
                    &mut ws.rx_payload,
                    client,
                    object,
                    cmd,
                    params,
                )
                .unwrap_or_else(|e| e);
            wr_u32_le(top, 28, st.0);
            Some(st)
        }
        // NV_ESC_RM_ALLOC (0x2b, 0x20 or 0x30 bytes: hRoot, hObjectParent, hObjectNew, hClass, ...)
        0x2b if top.len() >= 0x20 => {
            let client = rd_u32_le(top, 0);
            let parent = rd_u32_le(top, 4);
            let object = rd_u32_le(top, 8);
            let class = rd_u32_le(top, 12);
            let status_off = if top.len() >= 0x30 { 40 } else { 28 };
            let st = if class == 0x0000 || class == 0x0041 {
                session
                    .engine
                    .alloc_root(
                        &mut host,
                        &mut ws.cmdq,
                        &mut ws.msgq,
                        &mut ws.scratch,
                        &mut ws.tx_payload,
                        &mut ws.rx_payload,
                        client,
                        0,
                        b"nvidia-rs",
                    )
                    .unwrap_or_else(|e| e)
            } else {
                session
                    .engine
                    .rm_alloc(
                        &mut host,
                        &mut ws.cmdq,
                        &mut ws.msgq,
                        &mut ws.scratch,
                        &mut ws.tx_payload,
                        &mut ws.rx_payload,
                        client,
                        parent,
                        object,
                        class,
                        params,
                    )
                    .unwrap_or_else(|e| e)
            };
            wr_u32_le(top, status_off, st.0);
            Some(st)
        }
        // NV_ESC_RM_DUP_OBJECT (0x34, 0x1c bytes)
        0x34 if top.len() >= 0x1c => {
            let payload = DupObjectPayload {
                client: rd_u32_le(top, 0),
                parent: rd_u32_le(top, 4),
                object: rd_u32_le(top, 8),
                client_src: rd_u32_le(top, 12),
                object_src: rd_u32_le(top, 16),
                flags: rd_u32_le(top, 20),
                status: 0,
            };
            let st = session
                .engine
                .rm_dup_object(
                    &mut host,
                    &mut ws.cmdq,
                    &mut ws.msgq,
                    &mut ws.scratch,
                    &mut ws.tx_payload,
                    &mut ws.rx_payload,
                    payload,
                )
                .unwrap_or_else(|e| e);
            wr_u32_le(top, 24, st.0);
            Some(st)
        }
        // NV_ESC_RM_MAP_MEMORY_DMA (0x57): `NVOS46_PARAMETERS` (0x40 bytes) — hClient,
        // hDevice, hDma, hMemory, offset 0x10, length 0x18, flags 0x20, flags2 0x24,
        // kindOverride 0x28, dmaOffset 0x30, status 0x38. The wire form is
        // `NVOS46_PARAMETERS_v2C_05` (no flags2; kindOverride 0x24, dmaOffset 0x28).
        0x57 if top.len() >= 0x40 => {
            let mut payload = MapMemoryDmaPayload {
                client: rd_u32_le(top, 0x00),
                device: rd_u32_le(top, 0x04),
                dma: rd_u32_le(top, 0x08),
                memory: rd_u32_le(top, 0x0c),
                offset: rd_u64_le(top, 0x10),
                length: rd_u64_le(top, 0x18),
                flags: rd_u32_le(top, 0x20),
                kind_override: rd_u32_le(top, 0x28),
                dma_offset: rd_u64_le(top, 0x30),
            };
            let st = session
                .engine
                .map_memory_dma(
                    &mut host,
                    &mut ws.cmdq,
                    &mut ws.msgq,
                    &mut ws.scratch,
                    &mut ws.tx_payload,
                    &mut ws.rx_payload,
                    &mut payload,
                )
                .unwrap_or_else(|e| e);
            if st == NvStatus::OK {
                wr_u64_le(top, 0x30, payload.dma_offset);
            }
            wr_u32_le(top, 0x38, st.0);
            Some(st)
        }
        _ => None,
    };
    session.engine.r595.dma = ptr::null_mut();
    status
}

fn status_errno(status: NvStatus) -> i32 {
    match status {
        NvStatus::OK => 0,
        NvStatus::NOT_SUPPORTED => -95,
        NvStatus::INVALID_ARGUMENT => -22,
        NvStatus(0x65) => -110, // ETIMEDOUT
        _ => -5,
    }
}

/// Returns `true` when `boot_id` identifies a Turing–Blackwell GSP-RM architecture.
pub const fn is_gsp_rm_arch(boot_id: &BootId) -> bool {
    match boot_id.arch_family() {
        Some(family) => family.uses_gsp_rm(),
        None => false,
    }
}

/// The R595 shared queue block, reached word by word (`read/write_shared_word`) and entry
/// by entry (`read/write_backing`): GSP writes other parts of the same coherent block
/// concurrently, so it is never copied wholesale.
struct DmaQueueMem<'a> {
    dma: &'a mut LinuxDma,
    /// The contiguous block, or `None` when the block is `pages`.
    buf: Option<&'a DmaBuffer>,
    pages: &'a [Option<DmaBuffer>],
    len: usize,
}

impl DmaQueueMem<'_> {
    /// The buffer holding byte `off` and the offset inside it.
    fn at(&self, off: usize) -> Option<(&DmaBuffer, usize)> {
        match self.buf {
            Some(b) => Some((b, off)),
            None => Some((self.pages.get(off / 0x1000)?.as_ref()?, off % 0x1000)),
        }
    }
    /// Bytes from `off` to the end of its buffer.
    fn run(&self, off: usize) -> usize {
        match self.buf {
            Some(_) => self.len - off,
            None => 0x1000 - off % 0x1000,
        }
    }
}

impl QueueMem for DmaQueueMem<'_> {
    fn len(&self) -> usize {
        self.len
    }
    fn rd32(&mut self, off: usize) -> Option<u32> {
        if off + 4 > self.len || off % 4 != 0 {
            return None;
        }
        let (b, o) = self.at(off)?;
        let (backing, mapping) = (b.backing, b.mapping);
        unsafe { self.dma.read_shared_word(&backing, &mapping, o as u64) }.ok()
    }
    fn wr32(&mut self, off: usize, v: u32) -> Option<()> {
        if off + 4 > self.len || off % 4 != 0 {
            return None;
        }
        let (b, o) = self.at(off)?;
        let (backing, mapping) = (b.backing, b.mapping);
        unsafe { self.dma.write_shared_word(&backing, &mapping, o as u64, v) }.ok()
    }
    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {
        if off + dst.len() > self.len {
            return None;
        }
        let mut done = 0;
        while done < dst.len() {
            let n = self.run(off + done).min(dst.len() - done);
            let (b, o) = self.at(off + done)?;
            let backing = b.backing;
            unsafe { self.dma.read_backing(&backing, o as u64, &mut dst[done..done + n]) }.ok()?;
            done += n;
        }
        Some(())
    }
    fn write(&mut self, off: usize, src: &[u8]) -> Option<()> {
        if off + src.len() > self.len {
            return None;
        }
        let mut done = 0;
        while done < src.len() {
            let n = self.run(off + done).min(src.len() - done);
            let (b, o) = self.at(off + done)?;
            let backing = b.backing;
            unsafe { self.dma.write_backing(&backing, o as u64, &src[done..done + n]) }.ok()?;
            done += n;
        }
        Some(())
    }
    fn fence(&mut self) {
        match self.buf {
            Some(b) => {
                let _ = self.dma.flush_backing(&b.backing);
            }
            // Every page: non-coherent ARM64 needs each one cleaned.
            None => {
                for b in self.pages.iter().flatten() {
                    let _ = self.dma.flush_backing(&b.backing);
                }
            }
        }
    }
}

/// Register host for the R595 boot: no ring-copy hooks, the queues live in shared memory.
struct R595Host<'a> {
    regs: &'a mut LockedGpuRegisters,
    reg_save_area: [u32; 8],
}

impl RegisterIo for R595Host<'_> {
    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
        self.regs.read32(offset)
    }
    fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
        self.regs.write32(offset, value)
    }
}

impl SequencerHost for R595Host<'_> {
    fn delay_us(&mut self, us: u32) {
        unsafe { nv_rs_os_busy_us(us) };
    }
    fn store_reg(&mut self, index: u32, value: u32) -> Result<(), NvStatus> {
        let slot = self
            .reg_save_area
            .get_mut(index as usize)
            .ok_or(NvStatus::INVALID_ARGUMENT)?;
        *slot = value;
        Ok(())
    }
    fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
        Ok(())
    }
    fn now_us(&mut self) -> Option<u64> {
        Some(crate::clock::LinuxClock.monotonic_ns() / 1000)
    }
}

/// Releases every buffer the R595 boot allocated, payloads included. Returns `false` if
/// any buffer failed to release; those stay in their workspace slots (Codex J13), so the
/// caller must keep the workspace and its DMA context (`retire_r595`).
#[inline(never)]
fn release_r595(ws: &mut GspWorkspace, dma: &mut LinuxDma) -> bool {
    // One at a time: gathering the `Option<DmaBuffer>`s in an array costs a 1.2 KiB frame
    // and a `memcpy`.
    let mut ok = release_slot(&mut ws.r595_queue, dma);
    for slot in ws.r595_queue_pages.iter_mut() {
        ok &= release_slot(slot, dma);
    }
    ok &= release_slot(&mut ws.r595_libos, dma);
    ok &= release_slot(&mut ws.r595_rmargs, dma);
    ok &= release_slot(&mut ws.r595_state_monitor, dma);
    ok &= release_slot(&mut ws.r595_flush, dma);
    ok &= release_slot(&mut ws.r595_wpr, dma);
    ok &= release_slot(&mut ws.r595_fmc_image, dma);
    ok &= release_slot(&mut ws.r595_fmc_params, dma);
    ok &= release_slot(&mut ws.r595_notify, dma);
    ok &= release_slot(&mut ws.bootloader_dma, dma);
    ok &= release_slot(&mut ws.crash_report_dma, dma);
    ok &= release_slot(&mut ws.signature_dma, dma);
    ok &= release_slot(&mut ws.radix3_dma, dma);
    for slot in ws.r595_logs.iter_mut() {
        ok &= release_slot(slot, dma);
    }
    for slot in ws.radix3_data.iter_mut() {
        ok &= release_slot(slot, dma);
    }
    ok
}

/// Frees an R595 boot's memory once nothing on the device can address it (COT never sent,
/// or GSP confirmed halted). Any buffer that fails to release, or a DMA context that fails
/// to close, keeps the whole workspace and context owned in the parking table (as "cleanup
/// pending", which blocks a new boot of this GPU) instead of dropping descriptors or
/// leaking an open context unowned. Returns whether everything was freed.
#[inline(never)]
fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
        drop(ws);
        return true;
    }
    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
    park_r595(gpu_id, ws, dma, false);
    false
}

/// Allocates and fills the R595 boot memory (steps 1–2 of `gsp_boot_r595`): queue block,
/// LibOS init arguments, `RMARGS`, log buffers. Leaves the CPU queue state in
/// `ws.r595_q` and the bus addresses in `ws.r595_addrs`.
#[inline(never)]
fn prepare_r595_dma(
    ws: &mut GspWorkspace,
    dma: &mut LinuxDma,
    fw_family: GspFirmwareChipFamily,
    layout: &SharedQueueLayout,
) -> Result<(), i32> {
    let v = LibosVersion::for_family(fw_family).ok_or(-95)?;
    ws.r595_wpr = Some(DmaBuffer::allocate(dma, GSP_WPR_META_DMA_BYTES)?);
    if layout.total_bytes() != (R595_QUEUE_PAGES as u64) * 0x1000 {
        return Err(-22);
    }
    // Contiguous first; under DMA32 pressure fall back to single pages, as stock does.
    match DmaBuffer::allocate(dma, layout.total_bytes()) {
        Ok(b) => ws.r595_queue = Some(b),
        Err(_) => {
            for i in 0..R595_QUEUE_PAGES {
                ws.r595_queue_pages[i] = Some(DmaBuffer::allocate(dma, 0x1000)?);
            }
        }
    }
    ws.r595_libos = Some(DmaBuffer::allocate(dma, LIBOS_INIT_ARGS_BYTES as u64)?);
    ws.r595_rmargs = Some(DmaBuffer::allocate(
        dma,
        nv_rs_core::gpu::gsp_boot_args::RMARGS_BYTES,
    )?);
    ws.r595_addrs.logs = [0; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
    for (i, r) in log_regions(v).enumerate() {
        // Owned by the workspace before anything can fail, so `release_r595` finds it.
        ws.r595_logs[i] = Some(DmaBuffer::allocate(dma, r.size)?);
        let Some(b) = ws.r595_logs[i].as_ref() else {
            return Err(-12);
        };
        // `_setupLogBufferBaremetal`: word 1 holds the buffer's own bus address.
        let mut head = [0u8; 16];
        head[8..16].copy_from_slice(&b.mapping.address.to_le_bytes());
        unsafe { dma.write_backing(&b.backing, 0, &head) }.map_err(|e| e.0)?;
        ws.r595_addrs.logs[i] = b.mapping.address;
    }
    // `kgspAllocRmStateMonitorBuffer`: one 4 KiB page, described in RMARGS. Stock only
    // logs an allocation failure and boots with (0, 0) in RMARGS; so does this.
    ws.r595_state_monitor = DmaBuffer::allocate(dma, 0x1000).ok();
    // `kmemsysInitFlushSysmemBuffer_GA100`: one page, RM_PAGE_SIZE, uncached sysmem; unlike
    // the state monitor, stock fails the attach without it, and so does this.
    ws.r595_flush = Some(DmaBuffer::allocate(dma, 0x1000)?);
    ws.r595_addrs.state_monitor = ws
        .r595_state_monitor
        .as_ref()
        .map_or(0, |b| b.mapping.address);
    let (Some(libos), Some(rmargs)) = (ws.r595_libos.as_ref(), ws.r595_rmargs.as_ref()) else {
        return Err(-12);
    };
    let queue = ws.r595_queue.as_ref();
    let page0 = match queue {
        Some(q) => q.mapping.address,
        None => ws.r595_queue_pages[0].as_ref().ok_or(-12)?.mapping.address,
    };
    ws.r595_addrs.queue_block = page0;
    ws.r595_addrs.libos_args = libos.mapping.address;
    ws.r595_addrs.rmargs = rmargs.mapping.address;
    {
        let pages = &ws.r595_queue_pages;
        let page_pa = |i: u64| match queue {
            Some(q) => q.mapping.address + i * 0x1000,
            None => pages
                .get(i as usize)
                .and_then(|p| p.as_ref())
                .map_or(0, |p| p.mapping.address),
        };
        let mut mem = DmaQueueMem {
            dma,
            buf: queue,
            pages,
            len: layout.total_bytes() as usize,
        };
        nv_rs_core::gpu::gsp_boot_r595::prepare_r595_boot_memory_paged(
            fw_family,
            layout,
            &ws.r595_addrs,
            0,
            &mut mem,
            &mut ws.r595_libos_page,
            &mut ws.r595_rmargs_page,
            &mut ws.r595_q,
            &page_pa,
        )
        .map_err(status_errno)?;
        mem.fence();
    }
    unsafe {
        dma.write_backing(&libos.backing, 0, &ws.r595_libos_page)
            .map_err(|e| e.0)?;
        dma.write_backing(&rmargs.backing, 0, &ws.r595_rmargs_page)
            .map_err(|e| e.0)?;
    }
    Ok(())
}

/// The GB20x FSP chain-of-trust start (`gsp_boot_gb20x`) is wired end to end but stays
/// off until a hardware bring-up session (VFIO guest, explicit approval) turns it on.
/// Booter Load (TU10x–AD10x) and GH100/GB10x are not implemented for R595.
const R595_GB20X_FSP_BOOT_ENABLED: bool = false;

/// R595 live session (level >= 9) is held back (Codex round 10): the forwarding layer it
/// plugs into needs a common session lock, a guarded session reference, the runtime-worker
/// success path, last-close/PCI-removal teardown, and the stock CONTROL/ALLOC contracts
/// first. Until then level >= 9 boots, unloads and returns `-EOPNOTSUPP` as before.
const R595_LIVE_SESSION_ENABLED: bool = false;

/// The gate's value as a string in the built module, so the trial tooling can check the
/// binary itself (`strings nvidia_rs.ko | grep NV_RS_R595_GB20X_GATE=`), not the source.
#[used]
static R595_GATE_MARKER: [u8; 24] = if R595_GB20X_FSP_BOOT_ENABLED {
    *b"NV_RS_R595_GB20X_GATE=1\0"
} else {
    *b"NV_RS_R595_GB20X_GATE=0\0"
};

/// Whether a real R595 bootstrap exists for `fw_family`. Until then the R595 path
/// allocates nothing and writes no register.
fn r595_bootstrap_available(fw_family: GspFirmwareChipFamily) -> bool {
    R595_GB20X_FSP_BOOT_ENABLED && fw_family == GspFirmwareChipFamily::Gb20x
}

/// `struct nv_rs_host_pci_info` (`pci_adapter.c`).
#[repr(C)]
#[derive(Default)]
struct HostPciInfoFfi {
    bar0: u64,
    bar1: u64,
    bar2: u64,
    max_user_va: u64,
    page_size: u64,
    domain: u32,
    link_cap: u32,
    device_caps2: u32,
    vendor: u16,
    device: u16,
    subsystem_vendor: u16,
    subsystem_device: u16,
    bus: u8,
    slot: u8,
    revision: u8,
    bar0_is_64bit: u8,
    flr_supported: u8,
    is_primary: u8,
    kvm_guest: u8,
    pad: u8,
}

extern "C" {
    fn nv_rs_pci_host_info(pci: *mut core::ffi::c_void, out: *mut HostPciInfoFfi) -> i32;
    fn nv_rs_pci_bus_master(pci: *mut core::ffi::c_void, enabled: bool) -> i32;
    fn nv_rs_pci_wait_no_pending(pci: *mut core::ffi::c_void, timeout_us: u32) -> i32;
    fn nv_rs_rmapi_session_lock();
    fn nv_rs_rmapi_session_unlock();
    fn nv_rs_rmapi_session_assert_held();
}

/// Holds `nv_rs_rmapi_lock` (the lock RM ioctl forwarding reads the session pool under)
/// while a live session is published or withdrawn (Codex round 10, J1). Only taken by the
/// GPU's first-open thread, which never waits on anything while holding it.
pub(crate) struct SessionPublishGuard;

impl SessionPublishGuard {
    pub(crate) fn acquire() -> Self {
        unsafe { nv_rs_rmapi_session_lock() };
        SessionPublishGuard
    }
}

impl Drop for SessionPublishGuard {
    fn drop(&mut self) {
        unsafe { nv_rs_rmapi_session_unlock() };
    }
}

/// Containment only: stops new requests from the function.
unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
    unsafe { nv_rs_pci_bus_master(pci, false) }
}

/// Builds the two init-RPC payloads into the workspace: `GspSystemInfo` from the PCI
/// function (`_kgspPrepareSystemInfo`) and the stock registry table
/// (`_kgspPrepareRegistry`, `nv-reg.h` defaults).
#[inline(never)]
fn prepare_r595_payloads(
    ws: &mut GspWorkspace,
    dma: &mut LinuxDma,
    pci: *mut core::ffi::c_void,
) -> Result<(), i32> {
    use nv_rs_core::gpu::{gsp_registry_595, gsp_sysinfo_595};
    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
    let mut f = HostPciInfoFfi::default();
    let rc = unsafe { nv_rs_pci_host_info(pci, &mut f) };
    if rc != 0 {
        return Err(rc);
    }
    let h = gsp_sysinfo_595::HostPciInfo {
        bar0: f.bar0,
        bar1: f.bar1,
        bar2: f.bar2,
        bar0_is_64bit: f.bar0_is_64bit != 0,
        domain: f.domain,
        bus: f.bus,
        slot: f.slot,
        vendor_id: f.vendor,
        device_id: f.device,
        subsystem_vendor_id: f.subsystem_vendor,
        subsystem_id: f.subsystem_device,
        revision_id: f.revision,
        link_cap: f.link_cap,
        device_caps2: f.device_caps2,
        flr_supported: f.flr_supported != 0,
        is_primary: f.is_primary != 0,
        kvm_passthrough_guest: f.kvm_guest != 0,
        max_user_va: f.max_user_va,
        host_page_size: f.page_size,
        preserve_video_memory_allocations: false,
    };
    let mut info = gsp_sysinfo_595::GspSystemInfo595::for_host(&h);
    info.notify_op_shared_surface_phys_addr = notify;
    info.encode(&mut ws.r595_sysinfo).ok_or(-22)?;
    ws.r595_registry_len = gsp_registry_595::encode_stock_registry_595(
        &gsp_registry_595::NV_PARMS_595_DEFAULTS,
        &mut ws.r595_registry,
    )
    .ok_or(-22)?;
    Ok(())
}

/// Logs a failed GB20x FSP start: stage, status, then the captured registers. A failure
/// after the secure-boot stage leaves the GPU needing a function-level reset.
#[inline(never)]
fn note_gb20x_diag(pci: *mut core::ffi::c_void, d: &nv_rs_core::gpu::gsp_boot_gb20x::Gb20xDiag) {
    let fields = [
        d.stage as u32,
        d.status,
        d.fsp_boot_scratch,
        d.fmc_error,
        d.mailbox0,
        d.mailbox1,
        d.hwcfg2,
        d.riscv_cpuctl,
    ];
    for (i, v) in fields.iter().enumerate() {
        unsafe { nv_rs_bringup_note(pci, NOTE_GB20X_DIAG + i as u32, *v) };
    }
}

/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
/// `r595_failure_snapshot` order.
const NOTE_R595_FAILURE: u32 = 0x4753_0030;

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn note_r595_failure(
    pci: *mut core::ffi::c_void,
    host: &mut R595Host<'_>,
    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
    status: NvStatus,
    elem: &[u8; nv_rs_core::gpu::gsp_msgq::ELEMENT_BUF_BYTES],
    q: &GspRpcQueue,
    fsp_pkt: &[u8; nv_rs_core::gpu::gsp_fsp::FSP_PACKET_BYTES],
    gsp_regs_accessible: bool,
) {
    // Everything that needs no MMIO first (Codex rounds 16/17): step and status, what FSP
    // last answered, and the boot-event evidence. A register read that wedges below must
    // not cost the primary diagnosis.
    unsafe {
        nv_rs_bringup_note(pci, NOTE_R595_FAILURE, step as u32);
        nv_rs_bringup_note(pci, NOTE_R595_FAILURE + 1, status.0);
    }
    // NVDM type, taskId, commandNvdmType, errorCode (after the snapshot words).
    let fsp = nv_rs_core::gpu::gsp_fsp::last_response_fields(fsp_pkt);
    let base = NOTE_R595_FAILURE + nv_rs_core::gpu::gsp_boot_r595::R595_SNAPSHOT_WORDS as u32;
    for (i, v) in fsp.iter().enumerate() {
        unsafe { nv_rs_bringup_note(pci, base + i as u32, *v) };
    }
    // `gsp_boot_r595::diag`: host-service requests, the first OS_ERROR_LOG with its text,
    // the first HS-binary request's parameters, at notes 0x47530050..77.
    for (i, v) in q.rpc_diag.iter().enumerate() {
        unsafe { nv_rs_bringup_note(pci, NOTE_R595_BOOT_EVENTS + i as u32, *v) };
    }
    // Registers last; GSP falcon registers only once FSP released the target mask.
    let words = nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(
        host,
        step,
        status,
        elem,
        q,
        gsp_regs_accessible,
    );
    for (i, v) in words.iter().enumerate().skip(2) {
        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
    }
}

const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;

/// Largest prefix of one buffer dumped on an R595 failure (LibOS log rings, status queue).
const R595_DUMP_MAX: usize = 0x2000;
/// Status-queue prefix dumped on an R595 failure: its header page and the records after it.
const R595_STATQ_DUMP: usize = 0x1_0000;

/// Prints `bytes` as `NVDUMP <tag> <offset> <hex>` lines, skipping all-zero lines (the
/// decoder treats missing lines as zero).
fn dump_r595_bytes(pci: *mut c_void, tag: &[u8], base: usize, bytes: &[u8]) {
    for (i, line) in bytes.chunks(32).enumerate() {
        if line.iter().all(|&b| b == 0) {
            continue;
        }
        // No memcpy/memset in the module (GOT audit): a byte loop over a zeroed line.
        let mut l = [0u8; 32];
        let mut j = 0usize;
        while j < 32 {
            l[j] = core::hint::black_box(if j < line.len() { line[j] } else { 0 });
            j += 1;
        }
        unsafe { nv_rs_bringup_dump(pci, tag.as_ptr(), tag.len() as u32, (base + 32 * i) as u32, l.as_ptr()) };
    }
}

/// Paired-capture evidence for an R595 boot that GSP-RM answered (Codex r27 R6, attempt-3
/// analysis): what GSP-RM read from memory (RMARGS, the LibOS init args, the FMC boot
/// params), the used part of its LibOS log rings, and the start of the status queue (the
/// `UCODE_LIBOS_PRINT` payloads). Read-only; nothing here touches GPU registers.
#[inline(never)]
fn dump_r595_failure_memory(
    pci: *mut c_void,
    mem: &mut DmaQueueMem<'_>,
    logs: &[Option<DmaBuffer>],
    log_tags: &[&[u8]],
    rmargs: &[u8],
    libos: &[u8],
    fmc_params: &[u8],
    statq_offset: usize,
) {
    dump_r595_bytes(pci, b"rmargs", 0, rmargs);
    dump_r595_bytes(pci, b"libos", 0, &libos[..libos.len().min(0x400)]);
    dump_r595_bytes(pci, b"fmcparams", 0, fmc_params);
    let mut line = [0u8; 32];
    for (b, tag) in logs.iter().zip(log_tags.iter()) {
        let Some(b) = b.as_ref() else { continue };
        let cap = b.backing.bytes as usize;
        // LIBOS_LOG ring: qword 0 is the monotonic `put` (qwords written after the header).
        let mut put = [0u8; 8];
        let ok = unsafe { mem.dma.read_backing(&b.backing, 0, &mut put) }.is_ok();
        let put = u64::from_le_bytes(put);
        // GSP-RM's init rings are dumped whole once they wrapped (stock's decoder walks
        // back from `put` modulo the capacity); the others, and unwrapped rings, up to `put`.
        let whole = *tag == b"LOGINIT" || *tag == b"LOGRM";
        let wanted = (put.saturating_add(2) * 8) as usize;
        let limit = if whole { cap } else { R595_DUMP_MAX.min(cap) };
        let used = if ok { wanted.min(limit) } else { 0 };
        // Meta line at the reserved offset 0xfffff: put, capacity, bytes dumped, read status
        // (1 = put readable).
        let mut meta = [0u8; 32];
        wr_u64_le(&mut meta, 0, put);
        wr_u64_le(&mut meta, 8, cap as u64);
        wr_u64_le(&mut meta, 16, used as u64);
        wr_u64_le(&mut meta, 24, ok as u64);
        unsafe { nv_rs_bringup_dump(pci, tag.as_ptr(), tag.len() as u32, 0xfffff, meta.as_ptr()) };
        let mut off = 0usize;
        while off < used {
            if unsafe { mem.dma.read_backing(&b.backing, off as u64, &mut line) }.is_err() {
                // A failed read must not look like zeros.
                let mut bad = [0xeeu8; 32];
                wr_u64_le(&mut bad, 0, off as u64);
                unsafe { nv_rs_bringup_dump(pci, tag.as_ptr(), tag.len() as u32, 0xffffe, bad.as_ptr()) };
                break;
            }
            dump_r595_bytes(pci, tag, off, &line);
            off += 32;
        }
    }
    // Header page plus the records GSP-RM sent (attempts 2/3: six, each at least 4 KiB).
    let mut off = 0usize;
    while off < R595_STATQ_DUMP {
        if mem.read(statq_offset + off, &mut line).is_none() {
            // A missing tail must not look like zeros: mark the first unread offset.
            let mut bad = [0xeeu8; 32];
            wr_u64_le(&mut bad, 0, off as u64);
            unsafe { nv_rs_bringup_dump(pci, b"statq".as_ptr(), 5, 0xffffe, bad.as_ptr()) };
            break;
        }
        dump_r595_bytes(pci, b"statq", off, &line);
        off += 32;
    }
}

/// FSP start memory (`kgspPrepareForBootstrap_GH100`): the GSP-FMC image (mapped and
/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
/// page. No sysmem FRTS: `PF_KERNEL_ONLY` disables it. The params page points pointing at the WPR meta
/// (cached sysmem → coherent target) and the LibOS init args (uncached → non-coherent),
/// as `_kgspMemdescToDmaTarget` maps them. `regkeys` is 0: no CC, no NVLink encryption.
#[inline(never)]
fn prepare_r595_fsp_dma(
    ws: &mut GspWorkspace,
    dma: &mut LinuxDma,
    fw_family: GspFirmwareChipFamily,
) -> Result<(), i32> {
    use nv_rs_core::gpu::gsp_fsp::{GspDmaTarget, GspFmcBootParams};
    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
    let image_alloc = (fmc.image.len() as u64).next_multiple_of(0x1000);
    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
    ws.r595_fmc_params = Some(DmaBuffer::allocate(dma, 0x1000)?);
    let img = ws.r595_fmc_image.as_ref().ok_or(-12)?;
    unsafe { dma.write_backing(&img.backing, 0, fmc.image) }.map_err(|e| e.0)?;
    dma.flush_backing(&img.backing).map_err(|e| e.0)?;
    let wpr = ws.r595_wpr.as_ref().ok_or(-12)?.mapping.address;
    let libos = ws.r595_libos.as_ref().ok_or(-12)?.mapping.address;
    GspFmcBootParams {
        regkeys: 0,
        wpr_meta_target: GspDmaTarget::CoherentSystem,
        wpr_meta_size: 256, // sizeof(GspFwWprMeta)
        wpr_meta_offset: wpr,
        libos_args_target: GspDmaTarget::NoncoherentSystem,
        libos_args_offset: libos,
    }
    .encode(&mut ws.r595_fmc_params_page);
    let params = ws.r595_fmc_params.as_ref().ok_or(-12)?;
    unsafe { dma.write_backing(&params.backing, 0, &ws.r595_fmc_params_page) }.map_err(|e| e.0)?;
    dma.flush_backing(&params.backing).map_err(|e| e.0)?;
    Ok(())
}

/// `gsp_abi=595` boot (`nv_rs_core::gpu::gsp_boot_r595`). Refused with `-EOPNOTSUPP`
/// before any allocation while no bootstrap exists for the chip
/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
/// because R595 has no live RPC session yet (level >= 9 then reports `-EOPNOTSUPP`). If
/// the engine cannot be confirmed stopped, the buffers are kept (a device may still DMA
/// into them) and `-EIO` is returned.
#[inline(never)]
fn boot_gsp_rm_r595(
    lease: &GpuLease,
    boot_id: BootId,
    fw_family: GspFirmwareChipFamily,
    family: ArchFamily,
    loaded: &LoadedGspFirmware,
    level: u32,
) -> Result<(), i32> {
    let mut phase = R595Phase::Admission;
    let r = boot_gsp_rm_r595_phased(lease, boot_id, fw_family, family, loaded, level, &mut phase);
    // Terminal note for every exit, after retirement or parking (Codex round 16): 0 on
    // success, else phase << 16 | -errno.
    note_r595_exit(lease.pci_token(), phase as u32, r);
    r
}

/// `NOTE_R595_EXIT`: 0 on success, else `phase << 16 | -errno`. Phase 0 is the R595 entry
/// before `boot_gsp_rm_r595` (bootstrap availability, boot claim, recovery latch,
/// firmware request).
fn note_r595_exit(pci: *mut c_void, phase: u32, r: Result<(), i32>) {
    let v = match r {
        Ok(()) => 0,
        Err(e) => (phase << 16) | (e.unsigned_abs() & 0xffff),
    };
    unsafe { nv_rs_bringup_note(pci, NOTE_R595_EXIT, v) };
}

/// Where a `gsp_abi=595` boot was when it returned (`NOTE_R595_EXIT` bits 16..).
#[derive(Clone, Copy)]
#[repr(u32)]
enum R595Phase {
    /// Bootstrap availability, recovery latch, park/live-slot admission.
    Admission = 1,
    /// Workspace/DMA allocation and staging (`prepare_r595_*`).
    Prepare = 2,
    /// Read-only pre-boot checks (GFW boot, fuse, CC).
    PreBootChecks = 3,
    /// `pci_set_master`.
    BusMaster = 4,
    /// Clock boost, WPR2, FB size, FSP/COT, INIT_DONE, post-init RPCs and unload.
    Boot = 5,
    /// Teardown: clock-boost disable, release or park.
    Teardown = 6,
}

const NOTE_R595_EXIT: u32 = 0x4753_0007;
/// FB hub sysmem flush: the pair at admission (0x08 LO, 0x09 HI, must be 0/0) and the
/// readback after programming (0x0a LO, 0x0b HI).
const NOTE_R595_FLUSH: u32 = 0x4753_0008;

#[inline(never)]
fn boot_gsp_rm_r595_phased(
    lease: &GpuLease,
    boot_id: BootId,
    fw_family: GspFirmwareChipFamily,
    family: ArchFamily,
    loaded: &LoadedGspFirmware,
    level: u32,
    phase: &mut R595Phase,
) -> Result<(), i32> {
    let pci = lease.pci_token();
    let Some(class) = GspBootstrapClass::from_fw_family(fw_family) else {
        return Err(-95);
    };
    let _ = class;
    if !r595_bootstrap_available(fw_family) {
        return Err(-95);
    }
    // A previous boot left memory the device may still address: never re-enable mastering
    // or boot again until the GPU has been reset (stock marks it for recovery as well).
    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
    if r595_recovery_required(gpu_id) {
        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
    }
    // Every failure from here on may park the workspace and DMA context. Admit the boot
    // only if a parking slot is free, so a park never falls into the overflow path that
    // forgets its owner (Codex K3). The boot claim keeps it free until the boot returns.
    if !r595_park_slot_free() {
        return Err(-16);
    }
    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
    // anything is booted (the boot claim keeps it free until install).
    if level >= 9 && R595_LIVE_SESSION_ENABLED {
        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
        if !pool.sessions.iter().any(|s| !s.active) {
            return Err(-12);
        }
    }
    let layout = SharedQueueLayout::silicon_default();
    *phase = R595Phase::Prepare;
    let mut ws = HeapWorkspace::allocate()?;
    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
    if let Err(e) = prepared {
        let _ = retire_r595(gpu_id, pci, ws, dma);
        return Err(e);
    }

    *phase = R595Phase::PreBootChecks;
    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
    // (stock marks it so), so the latch is set even though nothing was published.
    let admitted = (|| {
        let mut guard = unsafe { lease.lock_register_io() }?;
        let mut probe = R595Host {
            regs: &mut guard,
            reg_save_area: [0; 8],
        };
        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
            &mut probe,
            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
        )
        .map_err(|e| {
            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
                r595_latch_recovery(gpu_id);
            }
            status_errno(e)
        })?;
        // A live WPR2 means an earlier GSP may still run and DMA: refuse before bus
        // mastering is enabled (read-only; checked again where stock checks it).
        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe).map_err(status_errno)?;
        // The FB hub sysmem-flush pair must be the reset value: anything else may name a
        // stale mapping, which this boot could neither safely keep nor restore.
        let flush = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_read_sysmem_flush(&mut probe)
            .map_err(status_errno)?;
        unsafe {
            nv_rs_bringup_note(pci, NOTE_R595_FLUSH, flush.0);
            nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 1, flush.1);
        }
        if flush != (0, 0) {
            return Err(-16);
        }
        Ok(())
    })();
    if let Err(e) = admitted {
        let _ = retire_r595(gpu_id, pci, ws, dma);
        return Err(e);
    }
    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
    // cold first-open path reaches here without any other bring-up stage enabling it.
    *phase = R595Phase::BusMaster;
    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
        let _ = retire_r595(gpu_id, pci, ws, dma);
        return Err(-5);
    }
    let mut touched = false;
    let mut cot_sent = false;
    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
    let mut halted = false;
    let mut clock_boost = false;
    // Set before the first FB hub sysmem-flush write: from then on the registers may name
    // our page, and the page may only go once they verifiably hold the reset pair again.
    let mut flush_touched = false;
    *phase = R595Phase::Boot;
    let res = (|| {
        let mut guard = unsafe { lease.lock_register_io() }?;
        {
            let mut probe = R595Host {
                regs: &mut guard,
                reg_save_area: [0; 8],
            };
            let st = ws.as_mut();
            // kgspInitRm: tmrSetCurrentTime after GFW boot (status ignored, as stock), the
            // offset published as `sysTimerOffsetNs`.
            let t = crate::clock::LinuxClock.system_time();
            let os_ns = (u64::from(t.seconds) * 1_000_000 + u64::from(t.microseconds)) * 1000;
            let off = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_set_current_time(&mut probe, os_ns)
                .unwrap_or(0);
            let o = nv_rs_core::gpu::gsp_sysinfo_595::SYS_TIMER_OFFSET_NS_OFFSET;
            for (i, b) in off.to_le_bytes().iter().enumerate() {
                st.r595_sysinfo[o + i] = *b;
            }
            // kmemsysConstructEngine (GSP client): the sysmem flush page must be programmed
            // before GSP-RM starts, which only asserts it (attempts 2 and 3: INIT_DONE
            // NV_ERR_INVALID_STATE with it unset).
            let flush_pa = st.r595_flush.as_ref().ok_or(-12)?.mapping.address;
            let words = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_sysmem_flush_words(flush_pa)
                .map_err(status_errno)?;
            flush_touched = true;
            // One readback sample: logged (what GSP-RM will find) and compared.
            let rb = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut probe, words)
                .map_err(status_errno)?;
            unsafe {
                nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 2, rb.0);
                nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 3, rb.1);
            }
            if rb != words {
                return Err(-5);
            }
            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
                &mut probe,
                &mut st.r595_fsp_pkt,
                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
            );
            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
                clock_boost as u8;
            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
                .map_err(status_errno)?;
        }
        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
            // An unreadable FB-size register must not size the WPR heap.
            match guard.read(a) {
                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
                _ => Err(NvStatus(0x40)),
            }
        })
        .map_err(status_errno)?;
        let state = ws.as_mut();
        let payload = payload_boot_dma(state)?;
        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
        let cfg = GspBootConfig {
            boot_id,
            fb_size,
            wpr_meta_dma: wpr.mapping.address,
            radix3_elf_dma: payload.0,
            bootloader_dma: payload.3 .0,
            bootloader_size: payload.3 .1,
            signature_dma: payload.1,
            crash_report_dma: payload.2,
            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
            ring_pages: GSP_RING_PAGES,
            max_poll_iters: GSP_BOOT_POLL_ITERS,
            confidential_compute: false,
        };
        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
            .map_err(status_errno)?;
        state
            .wpr_meta
            .write_le_bytes(&mut state.wpr_bytes)
            .ok_or(-22)?;
        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
        let mut mem = DmaQueueMem {
            dma: &mut dma,
            buf: state.r595_queue.as_ref(),
            pages: &state.r595_queue_pages,
            len: layout.total_bytes() as usize,
        };
        let mut host = R595Host {
            regs: &mut guard,
            reg_save_area: [0; 8],
        };
        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
            system_info: &state.r595_sysinfo,
            registry: &state.r595_registry[..state.r595_registry_len],
        };
        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
            fmc_hash384: fmc.hash384,
            fmc_signature: fmc.signature,
            fmc_public_key: fmc.public_key,
            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
            app_version: 0,
            clock_boost_supported: clock_boost,
            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
        };
        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
            inp,
            pkt: &mut state.r595_fsp_pkt,
            cot: &mut state.r595_cot,
            touched: false,
            diag: Default::default(),
            cot_sent: false,
            target_mask_released: false,
        };
        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
            &mut host,
            &mut bootstrap,
            rpcs,
            &mut state.r595_q,
            &mut mem,
            &layout,
            &mut state.r595_elem,
            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
            &mut step,
        );
        if let Err(e) = ran {
            // Which step failed, its raw status, the GSP/FSP registers and the queue element
            // in hand (attempt-1 analysis: a post-COT failure left no other evidence).
            note_r595_failure(
                pci,
                &mut host,
                step,
                e,
                &state.r595_elem,
                &state.r595_q,
                &*bootstrap.pkt,
                bootstrap.target_mask_released,
            );
            // GSP-RM ran (queues linked): dump what it read and logged, for the paired
            // comparison with the stock oracle capture.
            if step as u32 >= nv_rs_core::gpu::gsp_boot_r595::R595Step::LinkStatusQueue as u32 {
                let mut tags: [&[u8]; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS] =
                    [b""; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
                if let Some(v) = LibosVersion::for_family(fw_family) {
                    for (t, r) in tags.iter_mut().zip(nv_rs_core::gpu::gsp_boot_args::log_regions(v)) {
                        *t = r.tag;
                    }
                }
                dump_r595_failure_memory(
                    pci,
                    &mut mem,
                    &state.r595_logs,
                    &tags,
                    &state.r595_rmargs_page,
                    &state.r595_libos_page,
                    &state.r595_fmc_params_page,
                    layout.statq_offset() as usize,
                );
            }
        }
        touched = bootstrap.touched;
        cot_sent = bootstrap.cot_sent;
        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
            // Registers only now, after every cached note was emitted.
            bootstrap.capture_diag(&mut host);
            note_gb20x_diag(pci, &bootstrap.diag);
            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
                r595_latch_recovery(gpu_id);
            }
        }
        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
            r595_latch_recovery(gpu_id);
        }
        let done = ran.map_err(status_errno)?;
        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
        if done.reset_required_events != 0 {
            r595_latch_recovery(gpu_id);
        }
        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
        // rest, as stock does; the unload below runs either way.
        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
            sequence: done.next_rpc_sequence,
            // `pRpc->bFatalError` is not cleared by INIT_DONE: a fatal event during the wait
            // refuses further RPCs (`_kgspRpcSanityCheck`); the unload still awaits HALTED.
            fatal: done.reset_required_events != 0,
        };
        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
            &mut host,
            &mut state.r595_q,
            &mut mem,
            &mut state.r595_elem,
            &mut rpc,
            &mut state.r595_guest_info,
            send,
            reply,
        )
        .and_then(|(major, minor)| {
            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
                &mut host,
                &mut state.r595_q,
                &mut mem,
                &mut state.r595_elem,
                &mut rpc,
                send,
                reply,
                &mut state.r595_static_info,
            )
        });
        let info = &state.r595_static_info;
        match &post_init {
            Ok(()) => unsafe {
                // FB size in MiB and the internal client handle, as evidence of a live RM.
                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
            },
            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
        }
        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
            keep = Some(rpc);
            return Ok(());
        }
        // No live R595 session yet: unload right away (`kgspUnloadRm` →
        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
        // awaited. A clean halt lets the buffers go back.
        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
            &mut host,
            &mut state.r595_q,
            &mut mem,
            &mut state.r595_elem,
            &mut rpc,
            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
        );
        halted = unloaded.halted;
        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
        // halt still lets the buffers go, but the reset requirement must outlive them.
        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
        if rpc.fatal || post_init == reset || unloaded.status == reset {
            r595_latch_recovery(gpu_id);
        }
        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
        // the suspend / HALTED observations (bit 1 / bit 0).
        unsafe {
            nv_rs_bringup_note(
                pci,
                NOTE_GSP_UNLOAD,
                match unloaded.status {
                    Ok(()) => 0,
                    Err(s) => 0x8000_0000 | s.0,
                },
            );
            nv_rs_bringup_note(
                pci,
                NOTE_GSP_UNLOAD_STATE,
                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
            );
        }
        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
        // follows does not replace it.
        post_init.map_err(status_errno)?;
        unloaded.status.map_err(status_errno)?;
        unsafe {
            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
        }
        Ok(())
    })();

    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
    if let (Some(rpc), Ok(())) = (keep, &res) {
        // Stage 4 only once the session is published (Codex round 46, M9); a session that
        // could not be published was parked, so the open fails.
        return if install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost) {
            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
            Ok(())
        } else {
            Err(-16)
        };
    }
    if res.is_ok() {
        *phase = R595Phase::Teardown;
    }
    // FSP state destroy: once the capability was reported, clock boost is turned off again
    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
    // stock attempts it and only logs a failure.
    if clock_boost {
        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
            let mut host = R595Host {
                regs: &mut guard,
                reg_save_area: [0; 8],
            };
            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
                &mut host,
                &mut ws.as_mut().r595_fsp_pkt,
                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
            )
            .is_err()
            {
                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
            }
        } else {
            // The register lock was not available: clock boost was left enabled.
            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
        }
    }
    // Buffers may be freed when FSP was never handed the COT (nothing points the device
    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
    let _ = touched;
    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
        cot_sent,
        halted,
        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
        cot_sent && !halted && stop_gsp_engine(lease, family),
    );
    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
        // Before anything the device might address is freed or retargeted, the function
        // stops mastering, verified by config readback (Codex rounds 17 and 31). A boot
        // that is torn down here (levels 1..8 keep no session) needs no mastering after,
        // and the next boot re-enables it. A failed clear parks everything.
        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
            // Mastering could not be confirmed off: never free what the device might still
            // address. Keep everything owned and require a reset (Codex round 18).
            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
            park_r595(gpu_id, ws, dma, true);
            return Err(res.err().unwrap_or(-5));
        }
        // Drain evidence (Codex round 32): the BME readback's completion already pushed every
        // earlier posted write ahead of it; non-posted requests still in flight show as
        // Transactions Pending. Not idle within 100 ms: keep everything owned.
        if unsafe { nv_rs_pci_wait_no_pending(pci, 100_000) } != 0 {
            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0007) };
            park_r595(gpu_id, ws, dma, true);
            return Err(res.err().unwrap_or(-5));
        }
        // The flush page is about to be freed: the FB hub must verifiably name nothing again
        // (the reset pair this boot was admitted with). Mastering is off and drained (above);
        // 1 ms more margin before the target changes.
        if flush_touched {
            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
                let mut host = R595Host {
                    regs: &mut guard,
                    reg_save_area: [0; 8],
                };
                nv_rs_core::gpu::gsp_sequencer::SequencerHost::delay_us(&mut host, 1000);
                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
            });
            if restored != Some((0, 0)) {
                // The register may still name the page: keep it (and everything) owned, and
                // stop the function from mastering whatever an unload left running.
                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
                if unsafe { nv_rs_bus_master_off(pci) } != 0 {
                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
                }
                park_r595(gpu_id, ws, dma, true);
                return Err(res.err().unwrap_or(-5));
            }
        }
        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
        // earlier boot/unload error keeps precedence (stock unload error ordering).
        if !retire_r595(gpu_id, pci, ws, dma) {
            return Err(res.err().unwrap_or(-5));
        }
    } else {
        // The COT may have been published and the halt is unconfirmed: contain (no new
        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
        // BME clear is noted; the memory stays owned either way.
        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
        }
        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
        park_r595(gpu_id, ws, dma, true);
        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
        return Err(res.err().unwrap_or(-5));
    }
    match res {
        // Without a live R595 session the boot was torn down again.
        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
        other => other,
    }
}

/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
/// boot buffer, queue included) and the DMA context stay owned by the session; RM
/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
/// at boot entry under the R595 boot claim.
#[inline(never)]
fn install_r595_session(
    gpu_id: u32,
    pci: *mut c_void,
    family: ArchFamily,
    ws: HeapWorkspace,
    dma: LinuxDma,
    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
    clock_boost: bool,
) -> bool {
    // Published under the forwarding lock, with `active` set only once the slot is complete.
    let _publish = SessionPublishGuard::acquire();
    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
    let Some(slot) = pool.sessions.iter_mut().find(|s| !s.active) else {
        // Unreachable: checked at entry. Never free memory a running GSP addresses.
        park_r595(gpu_id, ws, dma, true);
        return false;
    };
    slot.gpu_id = gpu_id;
    slot.pci = pci;
    slot.family = family;
    slot.engine = GspRpcEngine::new(RingIndices::new(GSP_RING_PAGES), GSP_RPC_POLL_ITERS);
    slot.workspace = ws.into_raw();
    slot.dma = Some(dma);
    slot.engine.r595 = R595Link {
        ws: slot.workspace,
        // Set per forwarded call only (`forward_escape`), never stored between calls.
        dma: ptr::null_mut(),
        rpc,
        clock_boost,
    };
    slot.active = true;
    true
}

/// Executes the Turing–Blackwell GSP-RM firmware loader and boot handshake pipeline:
/// 1. Resolves architecture family & firmware filename (`gsp_tu10x.bin` / `gsp_ga10x.bin`).
/// 2. Requests firmware via the Linux `request_firmware` C bridge (outside the register lock).
/// 3. Validates ELF64 sections & `"580.178.04"` `.fwversion`, computes `GspRadix3Layout`,
///    and builds architecture-exact 256-byte `GspFwWprMeta`.
/// 4. Allocates DMA-coherent WPR2 metadata and `cmdq`/`msgq` page rings.
/// 5. Writes `NV_PGSP_QUEUE_HEAD/TAIL` + `NV_PGSP_FALCON_MAILBOX0/1` and runs the
///    `GSP_RUN_CPU_SEQUENCER` (`0x1002`) + `GSP_INIT_DONE` (`0x1001`) RPC handshake loop.
/// 6. When `level >= 9` (runtime mode), installs a persistent live `GspRpcSession` so
///    RM ioctls forward over the GSP command queue until teardown sends `UNLOADING_GUEST_DRIVER`.
#[inline(never)]
pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
    let family = boot_id.arch_family().ok_or(-95)?;
    if !family.uses_gsp_rm() {
        return Err(-95);
    }
    let fw_family = GspFirmwareChipFamily::from_boot_id(&boot_id);
    if fw_family == GspFirmwareChipFamily::Null {
        return Err(-95);
    }
    let pci = lease.pci_token();
    unsafe {
        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
    }
    // Preserve software-only no-write gate when bringup=0.
    if level == 0 {
        return Err(-95);
    }

    // A live session already owns this GPU's GSP, so a second open of the node must reuse
    // it. Booting again would hand GSP a second set of payload addresses, and
    // `GspSessionPool::install` would then tear down (reset included) the session it had
    // just created, publishing a session whose engine is stopped.
    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
        return Ok(());
    }

    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
    if gsp_abi() == GspAbiVersion::R595
        && !r595_bootstrap_available(fw_family)
    {
        note_r595_exit(pci, 0, Err(-95));
        return Err(-95);
    }
    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
    // decided before the firmware request and held until the boot returns.
    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
        let Some(claim) = R595BootClaim::take() else {
            note_r595_exit(pci, 0, Err(-16));
            return Err(-16);
        };
        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
            note_r595_exit(pci, 0, Err(-16));
            return Err(-16);
        }
        Some(claim)
    } else {
        None
    };

    // Request firmware in sleepable process context before locking registers.
    let loaded = match unsafe { LoadedGspFirmware::request(pci, fw_family) } {
        Ok(fw) => {
            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
            fw
        }
        Err(err) => {
            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
            if gsp_abi() == GspAbiVersion::R595 {
                note_r595_exit(pci, 0, Err(err));
            }
            return Err(err);
        }
    };

    if gsp_abi() == GspAbiVersion::R595 {
        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
    }

    let mut ws = HeapWorkspace::allocate()?;
    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
    let wpr_dma = DmaBuffer::allocate(&mut dma, GSP_WPR_META_DMA_BYTES)?;
    let cmdq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
        Ok(b) => b,
        Err(e) => {
            wpr_dma.release(&mut dma);
            let _ = dma.close_in_place();
            return Err(e);
        }
    };
    let msgq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
        Ok(b) => b,
        Err(e) => {
            cmdq_dma.release(&mut dma);
            wpr_dma.release(&mut dma);
            let _ = dma.close_in_place();
            return Err(e);
        }
    };

    // `kgspCreateRadix3` / `_kgspCreateSignatureMemdesc` / CrashCat each get their own
    // sysmem buffer; none of them may alias the command or message queue. The buffers are
    // owned by the heap workspace, which also keeps this frame small.
    if let Err(e) = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id) {
        msgq_dma.release(&mut dma);
        cmdq_dma.release(&mut dma);
        wpr_dma.release(&mut dma);
        let _ = dma.close_in_place();
        return Err(e);
    }

    // Set once the register lease is held: from that point the boot may have handed GSP a
    // payload address, so the buffers can only be released after a confirmed reset.
    let mut bootstrap_begun = false;
    let outcome_res = (|| {
        let mut guard = unsafe { lease.lock_register_io() }?;
        bootstrap_begun = true;
        if unsafe { nv_rs_unlock_ada_tensor() } {
            use nv_rs_core::gpu::ada_tensor_unlock::{try_unlock_ada_tensor, AdaUnlockStatus};
            let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
            match try_unlock_ada_tensor(&mut guard) {
                AdaUnlockStatus::Unlocked {
                    ss0_after,
                    ss1_after,
                    ..
                } => unsafe {
                    nv_rs_ada_tensor_unlock_log(gpu_id, 1, 0, ss0_after, ss1_after);
                },
                AdaUnlockStatus::AlreadyUnlocked => unsafe {
                    nv_rs_ada_tensor_unlock_log(gpu_id, 2, 0, 0, 0);
                },
                AdaUnlockStatus::PlmLocked { plm } => unsafe {
                    nv_rs_ada_tensor_unlock_log(gpu_id, 3, plm, 0, 0);
                },
                AdaUnlockStatus::UnsupportedArch { arch } => unsafe {
                    nv_rs_ada_tensor_unlock_log(gpu_id, 4, arch, 0, 0);
                },
                AdaUnlockStatus::BusError => unsafe {
                    nv_rs_ada_tensor_unlock_log(gpu_id, 5, 0, 0, 0);
                },
            }
        }
        let fb_mb = guard.read(REG_PFB_CSTATUS).unwrap_or(0) & 0x00ff_ffff;
        let fb_size = if fb_mb >= 64 {
            u64::from(fb_mb) << 20
        } else {
            GSP_DEFAULT_FB_SIZE
        };
        let state = ws.as_mut();
        let payload = payload_boot_dma(state)?;
        let cfg = GspBootConfig {
            boot_id,
            fb_size,
            wpr_meta_dma: wpr_dma.mapping.address,
            radix3_elf_dma: payload.0,
            // Always the bundled ucode image: `prepare_boot_payload_dma` refuses a family
            // that has none, so this never aliases the command or message queue.
            bootloader_dma: payload.3.0,
            bootloader_size: payload.3.1,
            signature_dma: payload.1,
            crash_report_dma: payload.2,
            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
            ring_pages: GSP_RING_PAGES,
            max_poll_iters: GSP_BOOT_POLL_ITERS,
            confidential_compute: false,
        };
        let state = ws.as_mut();
        let plan = gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, gsp_abi())
            .map_err(status_errno)?;
        state
            .wpr_meta
            .write_le_bytes(&mut state.wpr_bytes)
            .ok_or(-22)?;
        unsafe {
            dma.write_backing(&wpr_dma.backing, 0, &state.wpr_bytes)
                .map_err(|e| e.0)?;
        }
        dma.flush_backing(&wpr_dma.backing).map_err(|e| e.0)?;
        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };

        let mut host = KernelSequencerHost {
            regs: &mut guard,
            reg_save_area: [0; 8],
            dma: &mut dma,
            cmdq_dma: &cmdq_dma,
            msgq_dma: &msgq_dma,
        };
        let outcome = gsp_transport::execute_gsp_boot(
            &mut host,
            plan,
            &cfg,
            &mut state.cmdq,
            &mut state.msgq,
            &mut state.scratch,
        )
        .map_err(status_errno)?;
        drop(host);
        unsafe {
            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, outcome.sequencer_cmds_executed);
            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
        }
        Ok(outcome)
    })();

    match outcome_res {
        Ok(outcome) if level >= 9 => {
            let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
            let _publish = SessionPublishGuard::acquire();
            let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
            if let Err(e) = pool.install(
                gpu_id,
                pci,
                family,
                outcome.indices,
                dma,
                wpr_dma,
                cmdq_dma,
                msgq_dma,
                ws,
            ) {
                return Err(e);
            }
            // Push Dynamic BAR1 P2P + unprivileged profiling + optional ECC disable registry table.
            if let Some(session) = pool
                .sessions
                .iter_mut()
                .find(|s| s.active && s.gpu_id == gpu_id)
            {
                if !session.workspace.is_null() {
                    let ws = unsafe { &mut *session.workspace };
                    let reg_cfg = nv_rs_core::gpu::gsp_rpc::GspUnlockRegistryConfig {
                        enable_resizable_bar: true,
                        enable_dyn_bar1_p2p: unsafe { nv_rs_dyn_bar1_p2p() },
                        unpriv_profiling: unsafe { nv_rs_unpriv_profiling() },
                        disable_ecc: unsafe { nv_rs_disable_ecc() },
                    };
                    if let Ok(reg_len) = nv_rs_core::gpu::gsp_rpc::pack_unlock_registry(
                        reg_cfg,
                        &mut ws.tx_payload,
                    ) {
                        let queue = match (
                            session.dma.as_mut(),
                            session.cmdq_dma.as_ref(),
                            session.msgq_dma.as_ref(),
                        ) {
                            (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
                                dma,
                                cmdq,
                                msgq,
                            }),
                            _ => None,
                        };
                        let mut host = GspPciHost {
                            pci: session.pci,
                            reg_save_area: [0; 8],
                            queue,
                        };
                        let _ = session.engine.rpc_call(
                            &mut host,
                            &mut ws.cmdq,
                            &mut ws.msgq,
                            &mut ws.scratch,
                            func::SET_REGISTRY,
                            &ws.tx_payload[..reg_len],
                            &mut ws.rx_payload,
                            0,
                        );
                    }
                }
            }
            Ok(())
        }
        res => {
            // A GSP that failed to boot, or booted but will not be kept, may still be
            // running with the CrashCat/radix3/signature addresses in its registers.
            // Stop it before handing those pages back to the allocator, or the device
            // can write into memory the kernel has already reused. A failure that never
            // reached the register lease cannot have handed GSP anything, so it releases
            // without a reset instead of leaking when the lock has been lost for good.
            if !bootstrap_begun || stop_gsp_engine(lease, family) {
                let state = ws.as_mut();
                if let Some(b) = state.bootloader_dma.take() {
                    b.release(&mut dma);
                }
                if let Some(b) = state.crash_report_dma.take() {
                    b.release(&mut dma);
                }
                if let Some(b) = state.signature_dma.take() {
                    b.release(&mut dma);
                }
                if let Some(b) = state.radix3_dma.take() {
                    b.release(&mut dma);
                }
                release_radix3_data(&mut state.radix3_data, &mut dma);
                msgq_dma.release(&mut dma);
                cmdq_dma.release(&mut dma);
                wpr_dma.release(&mut dma);
                let _ = dma.close_in_place();
            }
            // With no confirmation that the engine stopped, every payload buffer stays
            // allocated: leaking them is preferable to a device writing into pages the
            // kernel has already reused.
            res.map(|_| ())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nv_rs_core::gpu::gsp_rpc::{
        cmdq_head_reg, msgq_head_reg, pack_message, unpack_message, AllocRootPayload,
        ContinuationSplitter, NV_PGSP_CMDQ_TAIL_0, NV_PGSP_MSGQ_TAIL_0,
    };

    /// Pure mock BAR0 + sequencer host for unit-testing `GspRpcEngine` round-trips.
    struct MockGspHost {
        regs: [u32; 64],
    }

    impl MockGspHost {
        fn new() -> Self {
            Self { regs: [0; 64] }
        }

        fn idx(offset: u32) -> usize {
            ((offset >> 2) & 63) as usize
        }

        fn set_reg(&mut self, offset: u32, val: u32) {
            self.regs[Self::idx(offset)] = val;
        }
    }

    impl RegisterIo for MockGspHost {
        fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
            Ok(self.regs[Self::idx(offset)])
        }

        fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
            self.regs[Self::idx(offset)] = value;
            Ok(())
        }
    }

    impl SequencerHost for MockGspHost {
        fn delay_us(&mut self, _us: u32) {}
        fn store_reg(&mut self, _index: u32, _value: u32) -> Result<(), NvStatus> {
            Ok(())
        }
        fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
            Ok(())
        }
    }

    fn push_gsp_reply(
        host: &mut MockGspHost,
        msgq: &mut [u8],
        msgq_head: &mut u32,
        func_id: u32,
        start_seq: u32,
        status: u32,
        payload: &[u8],
    ) {
        let mut split = ContinuationSplitter::new(
            func_id,
            payload,
            start_seq,
            0,
            GSP_PACKET_MAX_RPC_BYTES,
        )
        .unwrap();
        let mut frame = [0u8; MSG_PAGE_BYTES];
        let mut first = true;
        while let Some((mut hdr, chunk)) = split.next_chunk() {
            hdr.rpc_result = if first { status } else { 0 };
            hdr.rpc_result_private = 0;
            first = false;
            let (len, _) = pack_message(&mut frame, hdr.sequence, &hdr, chunk).unwrap();
            *msgq_head = gsp_transport::write_ring_pages(
                msgq,
                GSP_RING_PAGES,
                *msgq_head,
                &frame[..len],
            )
            .unwrap();
            host.set_reg(msgq_head_reg(0).unwrap(), *msgq_head);
        }
    }

    #[test]
    fn gsp_rpc_engine_end_to_end_and_continuation_roundtrip() {
        let mut host = MockGspHost::new();
        let mut eng = GspRpcEngine::new(RingIndices::new(GSP_RING_PAGES), 16);
        let mut cmdq = [0u8; GSP_RING_BYTES];
        let mut msgq = [0u8; GSP_RING_BYTES];
        let mut scratch = [0u8; GSP_SCRATCH_BYTES];
        let mut tx_buf = [0u8; GSP_MAX_RPC_PAYLOAD];
        let mut rx_buf = [0u8; GSP_MAX_RPC_PAYLOAD];
        let mut msgq_head = 0u32;

        // 1. ALLOC_ROOT (0x02): pre-queue synthetic GSP reply at seq 0
        let root_reply = [0u8; ALLOC_ROOT_PAYLOAD_BYTES];
        push_gsp_reply(
            &mut host,
            &mut msgq,
            &mut msgq_head,
            func::ALLOC_ROOT,
            0,
            0,
            &root_reply,
        );
        let st = eng
            .alloc_root(
                &mut host,
                &mut cmdq,
                &msgq,
                &mut scratch,
                &mut tx_buf,
                &mut rx_buf,
                0xc1d0_0001,
                4242,
                b"cuda",
            )
            .unwrap();
        assert_eq!(st, NvStatus::OK);
        assert_eq!(host.regs[MockGspHost::idx(cmdq_head_reg(0).unwrap())], 1);
        host.set_reg(NV_PGSP_CMDQ_TAIL_0, 1);

        // Verify TX frame in cmdq[0..MSG_PAGE_BYTES]
        let (_seq, tx_rpc, tx_body) = unpack_message(&cmdq[..MSG_PAGE_BYTES]).unwrap();
        assert_eq!(tx_rpc.function, func::ALLOC_ROOT);
        assert_eq!(AllocRootPayload::decode(tx_body).unwrap().client, 0xc1d0_0001);

        // 2. MAP_MEMORY_DMA (0x0e): synthetic GSP assigns GPU VA 0x7f00_1000_0000
        let mut mdma = MapMemoryDmaPayload {
            client: 0xc1d0_0001,
            device: 0x0001_0001,
            dma: 0x0002_0001,
            memory: 0x0003_0001,
            offset: 0,
            length: 0x10000,
            flags: 0,
            kind_override: 0,
            dma_offset: 0,
        };
        let mut mdma_reply = [0u8; MAP_MEMORY_DMA_PAYLOAD_BYTES];
        let mut mdma_out = mdma;
        mdma_out.dma_offset = 0x0000_7f00_1000_0000;
        mdma_out.encode(&mut mdma_reply).unwrap();
        push_gsp_reply(
            &mut host,
            &mut msgq,
            &mut msgq_head,
            func::MAP_MEMORY_DMA,
            1,
            0,
            &mdma_reply,
        );
        let st = eng
            .map_memory_dma(
                &mut host,
                &mut cmdq,
                &msgq,
                &mut scratch,
                &mut tx_buf,
                &mut rx_buf,
                &mut mdma,
            )
            .unwrap();
        assert_eq!(st, NvStatus::OK);
        assert_eq!(mdma.dma_offset, 0x0000_7f00_1000_0000);
        host.set_reg(NV_PGSP_CMDQ_TAIL_0, 2);

        // 3. Multi-page CONTINUATION_RECORD (0x47) GSP_RM_CONTROL (0x4c) round-trip (6000B payload)
        let mut big_params = [0u8; 6000];
        for (i, b) in big_params.iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(13).wrapping_add(5);
        }
        let mut reply_params = big_params;
        reply_params[0] ^= 0xff;
        let hdr = RmControlHeader {
            client: 0xc1d0_0001,
            object: 0x0002_0001,
            cmd: 0x2080_0102,
            status: 0,
            params_size: big_params.len() as u32,
        };
        let mut ctrl_reply = [0u8; RM_CONTROL_HEADER_BYTES + 6000];
        let total = hdr.encode(&reply_params, &mut ctrl_reply).unwrap();
        push_gsp_reply(
            &mut host,
            &mut msgq,
            &mut msgq_head,
            func::GSP_RM_CONTROL,
            2,
            0,
            &ctrl_reply[..total],
        );
        let st = eng
            .rm_control(
                &mut host,
                &mut cmdq,
                &msgq,
                &mut scratch,
                &mut tx_buf,
                &mut rx_buf,
                0xc1d0_0001,
                0x0002_0001,
                0x2080_0102,
                &mut big_params,
            )
            .unwrap();
        assert_eq!(st, NvStatus::OK);
        assert_eq!(big_params, reply_params);
        host.set_reg(NV_PGSP_CMDQ_TAIL_0, eng.indices.tx_head);

        // 4. UNLOADING_GUEST_DRIVER v1 (0x2f)
        let unload_reply = [0u8; UNLOADING_GUEST_DRIVER_V1_BYTES];
        let unload_seq = eng.indices.next_seq;
        push_gsp_reply(
            &mut host,
            &mut msgq,
            &mut msgq_head,
            func::UNLOADING_GUEST_DRIVER,
            unload_seq,
            0,
            &unload_reply,
        );
        let st = eng
            .unloading_guest_driver(
                &mut host,
                &mut cmdq,
                &msgq,
                &mut scratch,
                &mut tx_buf,
                &mut rx_buf,
                false,
                false,
                0,
            )
            .unwrap();
        assert_eq!(st, NvStatus::OK);
        let _ = NV_PGSP_MSGQ_TAIL_0;
    }
}
