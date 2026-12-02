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
            reset_gsp_falcon, reset_gsp_falcon_applies_to, GspFirmwareChipFamily, GspFwWprMeta,
            GspRadix3Layout, PageRun, GSP_RADIX3_DATA_MAX_BYTES,
        },
        gsp_image,
        gsp_rpc::{
            func, DupObjectPayload, FreePayload, GspAbiVersion, GspArgumentsCached,
            GspSetSystemInfo, GspStaticInfoHandles, MapMemoryDmaPayload, Nvos46Params, RmAllocHeader, RmControlHeader,
            UnloadingGuestDriverPayload, ALLOC_ROOT_PAYLOAD_BYTES, DEFAULT_GSP_ABI,
            DUP_OBJECT_PAYLOAD_BYTES, FREE_PAYLOAD_BYTES, MAP_MEMORY_DMA_PAYLOAD_BYTES, NVOS46_BYTES,
            MSG_PAGE_BYTES, RM_ALLOC_HEADER_BYTES, RM_CONTROL_HEADER_BYTES,
            UNLOADING_GUEST_DRIVER_V1_BYTES,
        },
        gsp_sequencer::SequencerHost,
        gsp_libos::{GspBootArgsLayout, LibosVersion},
        gsp_msgq::{GspQueueLayout, QueueMemory},
        gsp_msgq_rpc::{
            complete_gsp_boot, execute_gsp_boot_msgq, GspRpcChannel, MsgqHost,
            GSP_MSGQ_SCRATCH_BYTES,
        },
        gsp_transport::{self, GspBootConfig},
        registers::RegisterIo,
    },
};

/// Scratch for one queue message (up to `queueElementSizeMax`, 64 KiB).
const GSP_SCRATCH_BYTES: usize = GSP_MSGQ_SCRATCH_BYTES;
/// Maximum payload bytes buffered in the heap-allocated `GspWorkspace` per RPC call.
pub const GSP_MAX_RPC_PAYLOAD: usize = 4 * MSG_PAGE_BYTES;
const GSP_WPR_META_DMA_BYTES: u64 = 0x1000;
/// Size of one radix3 firmware-data run. 580.178.04 asks `memdescCreate` for
/// `NV_MEMORY_NONCONTIGUOUS` and fills the level-2 entries from `memdescGetPhysAddrs`, so the
/// run size is only an allocator choice: this keeps the ~30 MB `.fwimage` from ever needing a
/// single contiguous allocation while staying far below the per-context DMA slot count.
const GSP_RADIX3_CHUNK_BYTES: u64 = 0x20_0000;
/// Runs needed to cover [`GSP_RADIX3_DATA_MAX_BYTES`] (112 MiB) of firmware data at
/// [`GSP_RADIX3_CHUNK_BYTES`]. The old 32 runs (64 MiB) would refuse the 72.8 MB 595.99.02
/// `gsp_ga10x.bin` with `-ENOMEM`.
const GSP_RADIX3_MAX_CHUNKS: usize =
    GSP_RADIX3_DATA_MAX_BYTES.div_ceil(GSP_RADIX3_CHUNK_BYTES) as usize;
/// `NV_RS_DMA_SLOTS` in `kernel-open/nvidia/dma_adapter.c`: buffers one DMA context can hold.
const NV_RS_DMA_SLOTS: usize = 64;
/// Boot buffers allocated in the same context as the radix3 data runs: WPR meta, the shared
/// message-queue buffer, the packed libos boot arguments, radix3 page tables, signature, crash
/// report and bootloader.
const GSP_BOOT_FIXED_DMA_BUFFERS: usize = 7;
const _: () = assert!(GSP_RADIX3_MAX_CHUNKS + GSP_BOOT_FIXED_DMA_BUFFERS <= NV_RS_DMA_SLOTS);
const GSP_DEFAULT_FB_SIZE: u64 = 16u64 << 30;
const GSP_BOOT_POLL_ITERS: u32 = 100_000;
const GSP_RPC_POLL_ITERS: u32 = 100_000;
const REG_PFB_CSTATUS: u32 = 0x0010_0ce0;
/// One slot per GPU the registry can hold (`gpu_registry`): in runtime mode a session lives
/// until remove or suspend, so slots are not freed by closing files.
const MAX_GSP_SESSIONS: usize = 32;

const NOTE_GSP_STAGE: u32 = 0x4753_0001;
const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
/// `complete_gsp_boot` result: `0` on success, otherwise the NV_STATUS it failed with.
const NOTE_GSP_INIT_RM: u32 = 0x4753_0006;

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
    fn nv_rs_os_busy_us(microseconds: u32);
    fn nv_rs_pci_gpu_id(pci: *mut c_void) -> u32;
    fn nv_rs_gsp_sessions_lock();
    fn nv_rs_gsp_sessions_unlock();
    fn nv_rs_runtime_park(pci: *mut c_void);
    fn nv_rs_runtime_is_owner_thread(pci: *mut c_void) -> bool;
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
fn wr_u32_le(buf: &mut [u8], off: usize, val: u32) {
    let b = val.to_le_bytes();
    buf[off] = b[0];
    buf[off + 1] = b[1];
    buf[off + 2] = b[2];
    buf[off + 3] = b[3];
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
    /// The RPC engine lives here, initialised in place, so neither boot nor session install
    /// copies it (the module gate rejects the `memcpy` a whole-struct move would emit).
    engine: GspRpcEngine,
    /// `GSP_ARGUMENTS_CACHED` staging before it is written into the boot-argument buffer.
    gsp_args: GspArgumentsCached,
    /// `GSP_SET_SYSTEM_INFO` contents. The workspace comes from `kvzalloc`, so this starts as
    /// all-zero, the same as `GspSetSystemInfo::default()`, without a stack copy.
    sysinfo: GspSetSystemInfo,
    /// GSP-RM's internal client/device/subdevice handles from `GET_GSP_STATIC_INFO`.
    static_handles: GspStaticInfoHandles,
    /// Root clients forwarded to GSP-RM, by the RM API file that allocated them, so closing
    /// that file frees them (NVIDIA's `RmFreeUnusedClients`). Handle `0` marks a free entry.
    clients: [GspClientRecord; GSP_MAX_CLIENTS],
    /// Next index tried for a generated client handle (`RS_CLIENT_HANDLE_BASE + n`).
    next_client: u32,
    /// Where the next close starts retrying orphaned clients, so one that keeps failing does
    /// not starve the ones after it.
    orphan_cursor: usize,
}

/// One root client a file created in GSP-RM.
#[derive(Clone, Copy)]
struct GspClientRecord {
    owner: u64,
    handle: u32,
    /// Its file closed but the free could not be confirmed: retried at the next close, and
    /// no file may use it meanwhile.
    orphaned: bool,
}

const NO_CLIENT: GspClientRecord = GspClientRecord {
    owner: 0,
    handle: 0,
    orphaned: false,
};

/// Root clients tracked per GSP session; an allocation past this fails with
/// `NV_ERR_INSUFFICIENT_RESOURCES` rather than create a client nothing would free.
const GSP_MAX_CLIENTS: usize = 4096;
/// `RS_CLIENT_HANDLE_BASE`: handles resserv hands out for clients created without one (GSP-RM's
/// own internal clients use `RS_CLIENT_INTERNAL_HANDLE_BASE`, `0xC1E00000`).
const RS_CLIENT_HANDLE_BASE: u32 = 0xC1D0_0000;
const RS_CLIENT_HANDLE_DECODE_MASK: u32 = 0x10_0000 - 1;
const RS_CLIENT_HANDLE_BUCKET_COUNT: u32 = 0x400;

const NV_ERR_INVALID_CLIENT: NvStatus = NvStatus(0x23);
const NV_ERR_INVALID_OBJECT_HANDLE: NvStatus = NvStatus(0x33);
const NV_ERR_OBJECT_NOT_FOUND: NvStatus = NvStatus(0x57);
const NV_ERR_INSERT_DUPLICATE_NAME: NvStatus = NvStatus(0x19);
const RS_CLIENT_HANDLE_BUCKET_MASK: u32 = RS_CLIENT_HANDLE_BUCKET_COUNT - 1;

impl GspWorkspace {
    fn free_client_slot(&self) -> Option<usize> {
        self.clients.iter().position(|c| c.handle == 0)
    }

    fn has_client(&self, handle: u32) -> bool {
        self.clients.iter().any(|c| c.handle == handle)
    }

    /// `true` if `handle` is a tracked client that `owner` may not use: another file's, or
    /// one left orphaned by a close (rmclientValidate's OS-info check).
    fn client_denied(&self, handle: u32, owner: u64) -> bool {
        handle != 0
            && self
                .clients
                .iter()
                .any(|c| c.handle == handle && (c.orphaned || c.owner != owner))
    }

    /// `true` if `handle` is a tracked client a close left orphaned (no request may use it,
    /// as a duplication source either).
    fn client_orphaned(&self, handle: u32) -> bool {
        handle != 0 && self.clients.iter().any(|c| c.handle == handle && c.orphaned)
    }

    /// `_serverCreateEntryAndLockForNewClient` with `hClient == 0`: from the current index,
    /// the first handle free in its bucket (stepping by the bucket count), the index then
    /// moving on by one; `None` once every bucket was tried.
    fn generate_client_handle(&mut self) -> Option<u32> {
        let mut index = self.next_client & RS_CLIENT_HANDLE_DECODE_MASK;
        let bucket_init = index & RS_CLIENT_HANDLE_BUCKET_MASK;
        loop {
            let mut handle = RS_CLIENT_HANDLE_BASE + index;
            index = (index + 1) & RS_CLIENT_HANDLE_DECODE_MASK;
            // As resserv: back at the first bucket fails before this candidate is tried.
            if index & RS_CLIENT_HANDLE_BUCKET_MASK == bucket_init {
                return None;
            }
            while handle <= RS_CLIENT_HANDLE_BASE + RS_CLIENT_HANDLE_DECODE_MASK
                && self.has_client(handle)
            {
                handle += RS_CLIENT_HANDLE_BUCKET_COUNT;
            }
            if handle <= RS_CLIENT_HANDLE_BASE + RS_CLIENT_HANDLE_DECODE_MASK {
                self.next_client = index;
                return Some(handle);
            }
        }
    }

    fn forget_client(&mut self, handle: u32) {
        for c in self.clients.iter_mut().filter(|c| c.handle == handle) {
            *c = NO_CLIENT;
        }
    }
}

struct HeapWorkspace(NonNull<GspWorkspace>);

impl HeapWorkspace {
    fn allocate() -> Result<Self, i32> {
        let raw = unsafe { nv_rs_clock_store_alloc(mem::size_of::<GspWorkspace>()) }
            .cast::<GspWorkspace>();
        NonNull::new(raw).map(Self).ok_or(-12)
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

impl Drop for HeapWorkspace {
    fn drop(&mut self) {
        let _ = unsafe { nv_rs_clock_store_free(self.0.as_ptr().cast()) };
    }
}

struct DmaBuffer {
    backing: Backing,
    mapping: DeviceMapping,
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
        Ok(Self { backing, mapping })
    }

    fn release(self, dma: &mut LinuxDma) {
        let _ = dma.unmap(&self.backing, &self.mapping);
        let _ = dma.release(&self.backing);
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
    let Some(ucode) = nv_rs_core::gpu::gsp_ucode::bootloader_for(
        nv_rs_core::gpu::gsp_boot::GspFirmwareChipFamily::from_boot_id(&boot_id),
    ) else {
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

/// A DMA buffer seen as a [`QueueMemory`]: the shared message-queue buffer, or the libos
/// boot arguments while they are written. Coherent memory: each write is followed by a CPU
/// publication fence.
struct DmaMem<'a> {
    dma: &'a mut LinuxDma,
    buf: &'a DmaBuffer,
}

impl QueueMemory for DmaMem<'_> {
    fn read(&mut self, offset: usize, out: &mut [u8]) -> Result<(), NvStatus> {
        unsafe {
            self.dma
                .read_backing(&self.buf.backing, offset as u64, out)
                .map_err(|_| NvStatus(0x40))
        }
    }

    fn write(&mut self, offset: usize, data: &[u8]) -> Result<(), NvStatus> {
        unsafe {
            self.dma
                .write_backing(&self.buf.backing, offset as u64, data)
                .map_err(|_| NvStatus(0x40))?;
        }
        self.dma
            .flush_backing(&self.buf.backing)
            .map_err(|_| NvStatus(0x40))
    }

    /// The msgq `writePtr` / `readPtr` words: single aligned 32-bit accesses on the coherent
    /// mapping, fenced so payload writes are visible before a pointer is published and a
    /// pointer read happens before the payload it covers is read.
    fn read_u32(&mut self, offset: usize) -> Result<u32, NvStatus> {
        let v = unsafe {
            self.dma
                .read_shared_word(&self.buf.backing, &self.buf.mapping, offset as u64)
                .map_err(|_| NvStatus(0x40))?
        };
        self.dma
            .flush_backing(&self.buf.backing)
            .map_err(|_| NvStatus(0x40))?;
        Ok(v)
    }

    fn write_u32(&mut self, offset: usize, value: u32) -> Result<(), NvStatus> {
        self.dma
            .flush_backing(&self.buf.backing)
            .map_err(|_| NvStatus(0x40))?;
        unsafe {
            self.dma
                .write_shared_word(&self.buf.backing, &self.buf.mapping, offset as u64, value)
                .map_err(|_| NvStatus(0x40))?;
        }
        self.dma
            .flush_backing(&self.buf.backing)
            .map_err(|_| NvStatus(0x40))
    }
}

/// Boot host: locked BAR0 plus the shared queue buffer.
struct KernelSequencerHost<'a> {
    regs: &'a mut LockedGpuRegisters,
    reg_save_area: [u32; 8],
    queue: DmaMem<'a>,
}

impl RegisterIo for KernelSequencerHost<'_> {
    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
        self.regs.read32(offset)
    }
    fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
        self.regs.write32(offset, value)
    }
}

impl QueueMemory for KernelSequencerHost<'_> {
    fn read(&mut self, offset: usize, out: &mut [u8]) -> Result<(), NvStatus> {
        self.queue.read(offset, out)
    }
    fn write(&mut self, offset: usize, data: &[u8]) -> Result<(), NvStatus> {
        self.queue.write(offset, data)
    }
    fn read_u32(&mut self, offset: usize) -> Result<u32, NvStatus> {
        self.queue.read_u32(offset)
    }
    fn write_u32(&mut self, offset: usize, value: u32) -> Result<(), NvStatus> {
        self.queue.write_u32(offset, value)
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

/// Live PCI BAR0 host used by the RPC engine under `nv_rs_rmapi_lock`. `queue` is the shared
/// message-queue buffer; a host without one (e.g. for a reset) refuses queue access.
struct GspPciHost<'a> {
    pci: *mut c_void,
    reg_save_area: [u32; 8],
    queue: Option<DmaMem<'a>>,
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
}

impl QueueMemory for GspPciHost<'_> {
    fn read(&mut self, offset: usize, out: &mut [u8]) -> Result<(), NvStatus> {
        self.queue
            .as_mut()
            .ok_or(NvStatus(0x40))?
            .read(offset, out)
    }
    fn write(&mut self, offset: usize, data: &[u8]) -> Result<(), NvStatus> {
        self.queue
            .as_mut()
            .ok_or(NvStatus(0x40))?
            .write(offset, data)
    }
    fn read_u32(&mut self, offset: usize) -> Result<u32, NvStatus> {
        self.queue.as_mut().ok_or(NvStatus(0x40))?.read_u32(offset)
    }
    fn write_u32(&mut self, offset: usize, value: u32) -> Result<(), NvStatus> {
        self.queue
            .as_mut()
            .ok_or(NvStatus(0x40))?
            .write_u32(offset, value)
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
}

/// Pure, transport-agnostic GSP-RM RPC client engine operating on any `SequencerHost`
/// (`GspPciHost` in live kernel mode, or a synthetic GSP-RM responder in unit tests).
///
/// Mirrors the exact 580.178.04 RPC dispatch sequence (`_nv013008rm` / `_nv013890rm` /
/// `_nv013893rm` `CONTINUATION_RECORD` fragmentation & reassembly) and handles async
/// `GSP_RUN_CPU_SEQUENCER` (`0x1002`) and `GSP_POST_NOCAT_RECORD` (`0x1020`) events
/// arriving on the status queue while waiting for a synchronous RPC reply.
pub struct GspRpcEngine {
    /// The msgq RPC channel (`OBJRPC` + `MESSAGE_QUEUE_INFO`); see `gsp_msgq_rpc`.
    pub channel: GspRpcChannel,
}

impl GspRpcEngine {
    /// Sends `(function, tx_payload)` (split into `CONTINUATION_RECORD`s when large) and waits
    /// for the matching reply, handling events meanwhile (`GspRpcChannel::call`).
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub fn rpc_call<H: MsgqHost>(
        &mut self,
        host: &mut H,
        scratch: &mut [u8],
        function: u32,
        tx_payload: &[u8],
        rx_out: &mut [u8],
        expected_rx_len: usize,
    ) -> Result<(NvStatus, usize), NvStatus> {
        self.channel
            .call(host, scratch, function, tx_payload, rx_out, expected_rx_len)
    }

    /// `_nv054434rm`: `ALLOC_ROOT` (`0x02`, 108-byte payload).
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub fn alloc_root<H: MsgqHost>(
        &mut self,
        host: &mut H,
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
    pub fn rm_control<H: MsgqHost>(
        &mut self,
        host: &mut H,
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
    pub fn rm_alloc<H: MsgqHost>(
        &mut self,
        host: &mut H,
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
    pub fn rm_free<H: MsgqHost>(
        &mut self,
        host: &mut H,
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
    pub fn rm_dup_object<H: MsgqHost>(
        &mut self,
        host: &mut H,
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
    pub fn map_memory_dma<H: MsgqHost>(
        &mut self,
        host: &mut H,
        scratch: &mut [u8],
        tx_buf: &mut [u8],
        rx_buf: &mut [u8],
        payload: &mut MapMemoryDmaPayload,
    ) -> Result<NvStatus, NvStatus> {
        let abi = gsp_abi();
        let n = payload
            .encode_for(abi, tx_buf)
            .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
        let (st, rx_len) = self.rpc_call(
            host,
            scratch,
            func::MAP_MEMORY_DMA,
            &tx_buf[..n],
            rx_buf,
            MAP_MEMORY_DMA_PAYLOAD_BYTES,
        )?;
        if st == NvStatus::OK && rx_len >= MAP_MEMORY_DMA_PAYLOAD_BYTES {
            if let Ok(decoded) = MapMemoryDmaPayload::decode_for(abi, &rx_buf[..rx_len]) {
                payload.dma_offset = decoded.dma_offset;
            }
        }
        Ok(st)
    }

    /// `_nv054924rm`: `UNLOADING_GUEST_DRIVER` v1 (`0x2f`, 8-byte payload).
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub fn unloading_guest_driver<H: MsgqHost>(
        &mut self,
        host: &mut H,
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
    /// Published: every field below is set and RPCs may use it. Set last, under the pool lock.
    active: bool,
    /// Claimed by a boot in progress for `gpu_id`; not yet usable.
    reserved: bool,
    /// A boot for `gpu_id` failed and its GSP could not be confirmed stopped: the GPU may still
    /// be running GSP-RM with addresses nvdriver leaked on purpose. It needs a reset (or driver
    /// reload) before another boot; the slot stays claimed.
    stuck: bool,
    gpu_id: u32,
    pci: *mut c_void,
    family: ArchFamily,
    /// Owns the RPC engine (`GspWorkspace::engine`) and the boot buffers' bookkeeping.
    workspace: *mut GspWorkspace,
    dma: Option<LinuxDma>,
    wpr_dma: Option<DmaBuffer>,
    queue_dma: Option<DmaBuffer>,
    args_dma: Option<DmaBuffer>,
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
            reserved: false,
            stuck: false,
            gpu_id: 0,
            pci: ptr::null_mut(),
            family: ArchFamily::Turing,
            workspace: ptr::null_mut(),
            dma: None,
            wpr_dma: None,
            queue_dma: None,
            args_dma: None,
            radix3_dma: None,
            radix3_data: [const { None }; GSP_RADIX3_MAX_CHUNKS],
            signature_dma: None,
            crash_report_dma: None,
            bootloader_dma: None,
        }
    }

    #[inline(never)]
    fn teardown(&mut self) {
        if self.active && !self.pci.is_null() && !self.workspace.is_null() {
            let queue = match (self.dma.as_mut(), self.queue_dma.as_ref()) {
                (Some(dma), Some(buf)) => Some(DmaMem { dma, buf }),
                _ => None,
            };
            let mut host = GspPciHost {
                pci: self.pci,
                reg_save_area: [0; 8],
                queue,
            };
            let ws = unsafe { &mut *self.workspace };
            let st = ws.engine.unloading_guest_driver(
                &mut host,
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
                if let Some(b) = self.args_dma.take() {
                    b.release(&mut dma);
                }
                if let Some(b) = self.queue_dma.take() {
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
        self.pci = ptr::null_mut();
        if engine_stopped {
            self.reserved = false;
            self.stuck = false;
            self.gpu_id = 0;
        } else {
            // The GSP may still run with the addresses kept above: the GPU stays claimed
            // (`stuck`), so no new boot starts against it until a reset or driver reload.
            self.reserved = true;
            self.stuck = true;
        }
    }

    fn is_fatal(&self) -> bool {
        // SAFETY: a published session's workspace stays valid until teardown, which runs under
        // the same pool lock as every caller of this.
        self.active && !self.workspace.is_null() && unsafe { (*self.workspace).engine.channel.fatal }
    }
}

struct GspSessionPool {
    sessions: [LiveGspSession; MAX_GSP_SESSIONS],
    /// Set by [`teardown_all_gsp_sessions`] (driver shutdown): no slot is published after it.
    closing: bool,
}

impl GspSessionPool {
    const fn new() -> Self {
        Self {
            sessions: [const { LiveGspSession::empty() }; MAX_GSP_SESSIONS],
            closing: false,
        }
    }

    fn by_gpu_mut(&mut self, gpu_id: u32) -> Option<&mut LiveGspSession> {
        if gpu_id == 0 {
            // The RM ioctl path does not yet resolve an escape's GPU, so `0` means "the only
            // session". With several, forwarding to the first would misroute: refuse instead.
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

    /// Claims a slot for booting `gpu_id` (exact match: `0` is a real GPU id here).
    /// `Ok(None)`: a published session already owns the GPU and is reused. A fatal one needs a
    /// reset first (595's `bFatalError`); a boot already in progress for it is `-EBUSY`.
    fn reserve(&mut self, gpu_id: u32) -> Result<Option<usize>, i32> {
        if let Some(s) = self.sessions.iter().find(|s| s.active && s.gpu_id == gpu_id) {
            if s.is_fatal() {
                return Err(status_errno(gsp_transport::NV_ERR_RESET_REQUIRED));
            }
            return Ok(None);
        }
        if self.closing {
            return Err(-108); // -ESHUTDOWN
        }
        if self.sessions.iter().any(|s| s.stuck && s.gpu_id == gpu_id) {
            return Err(status_errno(gsp_transport::NV_ERR_RESET_REQUIRED));
        }
        if self.sessions.iter().any(|s| s.reserved && s.gpu_id == gpu_id) {
            return Err(-16);
        }
        let (index, slot) = self
            .sessions
            .iter_mut()
            .enumerate()
            .find(|(_, s)| !s.active && !s.reserved)
            .ok_or(-12)?;
        slot.reserved = true;
        slot.gpu_id = gpu_id;
        Ok(Some(index))
    }

    /// Publishes a booted GPU into the slot [`Self::reserve`] claimed for it. Every field is
    /// stored before `active` is set; the caller holds the pool lock throughout.
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn install(
        &mut self,
        index: usize,
        pci: *mut c_void,
        family: ArchFamily,
        dma: LinuxDma,
        wpr_dma: DmaBuffer,
        queue_dma: DmaBuffer,
        args_dma: DmaBuffer,
        mut workspace: HeapWorkspace,
    ) {
        let slot = &mut self.sessions[index];
        slot.pci = pci;
        slot.family = family;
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
        slot.queue_dma = Some(queue_dma);
        slot.args_dma = Some(args_dma);
        slot.reserved = false;
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::Release);
        slot.active = true;
    }
}

/// The GSP session pool behind its kernel mutex (`nv_rs_gsp_sessions_lock`). Every access to
/// [`GSP_SESSIONS`] goes through one of these, so publication, lookup, RPC forwarding and
/// teardown are serialized. Lock order: the RM API / rmapi node mutex, then this one.
struct PoolGuard(());

impl PoolGuard {
    fn lock() -> Self {
        unsafe { nv_rs_gsp_sessions_lock() };
        Self(())
    }

    fn pool(&mut self) -> &mut GspSessionPool {
        // SAFETY: the pool mutex is held for this guard's lifetime.
        unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) }
    }
}

impl Drop for PoolGuard {
    fn drop(&mut self) {
        unsafe { nv_rs_gsp_sessions_unlock() };
    }
}

/// A slot claimed for a boot in progress. Dropped without being published (any failed boot),
/// it gives the slot back, unless the boot left a GSP it could not stop (`stuck`).
struct SlotReservation {
    index: usize,
    armed: bool,
    stuck: bool,
}

impl Drop for SlotReservation {
    fn drop(&mut self) {
        if self.armed {
            let mut guard = PoolGuard::lock();
            let slot = &mut guard.pool().sessions[self.index];
            if !slot.active {
                if self.stuck {
                    slot.stuck = true;
                } else {
                    slot.reserved = false;
                    slot.gpu_id = 0;
                }
            }
        }
    }
}

static mut GSP_SESSIONS: GspSessionPool = GspSessionPool::new();

/// `true` if `gpu_id`'s published session saw a fatal GSP event. The runtime owner checks it
/// (under its `runtime_lock`, then this pool's lock) before reporting an open of an already
/// running runtime as successful: like 595's `bFatalError`, the GPU needs a reset first.
#[no_mangle]
pub extern "C" fn nv_rs_gsp_session_fatal(gpu_id: u32) -> bool {
    PoolGuard::lock()
        .pool()
        .sessions
        .iter()
        .any(|s| s.active && s.gpu_id == gpu_id && s.is_fatal())
}

/// Returns `true` if `gpu_id` (exact match: `0` is a real GPU id) has a published session.
pub fn has_session_exact(gpu_id: u32) -> bool {
    PoolGuard::lock()
        .pool()
        .sessions
        .iter()
        .any(|s| s.active && s.gpu_id == gpu_id)
}

/// Returns `true` if any Turing–Blackwell GPU has an active live GSP-RM RPC session.
pub fn any_active_session() -> bool {
    PoolGuard::lock().pool().any_active()
}

/// Runtime-engine owners keep their first-open thread parked for the GPU's lifetime (as the
/// pre-GSP runtimes do in `bar1_bringup`): it serves stop requests and tears the session down
/// when asked. Call it only from that thread, with the RM API lock held, after
/// [`boot_gsp_rm`] published a session. GR-reset and HSHUB requests are answered with
/// `-ENOSYS`, as `nv_rs_runtime_park` does: GSP-RM owns those engines.
#[inline(never)]
pub fn park_runtime_session(pci: *mut c_void) {
    if !unsafe { nv_rs_runtime_is_owner_thread(pci) } {
        return;
    }
    unsafe { nv_rs_runtime_park(pci) };
    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
    if gpu_id != u32::MAX {
        teardown_gsp_rm_exact(gpu_id);
    }
}

/// Frees in GSP-RM every root client the RM API file `owner` created, as NVIDIA's
/// `RmFreeUnusedClients` does when a file closes, and retries clients earlier closes could not
/// free. Called with the RM API node lock held (lock order: node lock, then the session pool).
/// A free that GSP-RM does not confirm leaves the client orphaned (unusable, retried next
/// time); after a transport failure (such as a timeout) the rest of this close's clients are
/// orphaned without waiting again, so one close holds the locks for at most one timeout per
/// session. A fatal session takes no RPCs: its clients go when it is torn down.
#[inline(never)]
pub fn free_clients_of(owner: u64) {
    let mut guard = PoolGuard::lock();
    for session in guard.pool().sessions.iter_mut() {
        if !session.active || session.pci.is_null() || session.workspace.is_null() {
            continue;
        }
        let queue = match (session.dma.as_mut(), session.queue_dma.as_ref()) {
            (Some(dma), Some(buf)) => Some(DmaMem { dma, buf }),
            _ => None,
        };
        let mut host = GspPciHost {
            pci: session.pci,
            reg_save_area: [0; 8],
            queue,
        };
        let ws = unsafe { &mut *session.workspace };
        let mut transport_failed = false;
        // Starting where the last transport failure stopped, so every orphan gets its turn.
        let start = ws.orphan_cursor % GSP_MAX_CLIENTS;
        for step in 0..GSP_MAX_CLIENTS {
            let i = (start + step) % GSP_MAX_CLIENTS;
            let record = ws.clients[i];
            if record.handle == 0 || !(record.orphaned || record.owner == owner) {
                continue;
            }
            if ws.engine.channel.fatal {
                ws.clients[i] = NO_CLIENT;
                continue;
            }
            let freed = if transport_failed {
                false
            } else {
                match ws.engine.rm_free(
                    &mut host,
                    &mut ws.scratch,
                    &mut ws.tx_payload,
                    &mut ws.rx_payload,
                    record.handle,
                    record.handle,
                ) {
                    // Gone either way: freed now, or no longer known to GSP-RM (a retry after an
                    // earlier free whose reply was lost). INVALID_CLIENT is not proof: RM also
                    // returns it for a client that exists but fails validation.
                    Ok(st) => {
                        st == NvStatus::OK
                            || st == NV_ERR_INVALID_OBJECT_HANDLE
                            || st == NV_ERR_OBJECT_NOT_FOUND
                    }
                    Err(_) => {
                        transport_failed = true;
                        ws.orphan_cursor = (i + 1) % GSP_MAX_CLIENTS;
                        false
                    }
                }
            };
            ws.clients[i] = if freed {
                NO_CLIENT
            } else {
                GspClientRecord {
                    owner: 0,
                    handle: record.handle,
                    orphaned: true,
                }
            };
        }
    }
}

pub(crate) fn is_root_class(class: u32) -> bool {
    // NV01_ROOT, NV01_ROOT_NON_PRIV, NV01_ROOT_CLIENT
    matches!(class, 0x0000 | 0x0001 | 0x0041)
}

/// Writes `NV_ERR_INVALID_STATE` into a forwardable escape's status field.
fn refuse_ambiguous_escape(escape: u32, top: &mut [u8]) -> Option<NvStatus> {
    refuse_escape(escape, top, NvStatus(0x40))
}

/// Writes `st` into a forwardable escape's status field without forwarding it.
fn refuse_escape(escape: u32, top: &mut [u8], st: NvStatus) -> Option<NvStatus> {
    match escape {
        0x29 if top.len() >= 0x10 => wr_u32_le(top, 12, st.0),
        0x2a if top.len() >= 0x20 => wr_u32_le(top, 28, st.0),
        0x2b if top.len() >= 0x30 => wr_u32_le(top, 40, st.0),
        0x2b if top.len() >= 0x20 => wr_u32_le(top, 28, st.0),
        0x34 if top.len() >= 0x1c => wr_u32_le(top, 24, st.0),
        0x57 if top.len() >= NVOS46_BYTES => {
            let _ = Nvos46Params::write_reply(top, None, st.0);
        }
        _ => return None,
    }
    Some(st)
}

/// Sends `UNLOADING_GUEST_DRIVER` (`0x2f`) and tears down the live GSP-RM session of `gpu_id`
/// (exact match: `0` is a real GPU id, not "the first session").
pub fn teardown_gsp_rm_exact(gpu_id: u32) {
    let mut guard = PoolGuard::lock();
    if let Some(session) = guard
        .pool()
        .sessions
        .iter_mut()
        .find(|s| s.active && s.gpu_id == gpu_id)
    {
        session.teardown();
    }
}

/// Tears down all live GSP-RM sessions (sending `UNLOADING_GUEST_DRIVER` on each) during shutdown.
#[inline(never)]
pub fn teardown_all_gsp_sessions() {
    let mut guard = PoolGuard::lock();
    guard.pool().closing = true;
    for session in guard.pool().sessions.iter_mut() {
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
    owner: u64,
    control_node: bool,
    escape: u32,
    top: &mut [u8],
    params: &mut [u8],
) -> Option<NvStatus> {
    // Held for the whole RPC: teardown cannot free the workspace or queues underneath it, and
    // no other caller can consume this RPC's reply.
    let mut guard = PoolGuard::lock();
    if gpu_id == 0 && guard.pool().sessions.iter().filter(|s| s.active).count() > 1 {
        // The escape's GPU is not resolved yet, so with several sessions it cannot be routed.
        // Fail it instead of handing it to the local RM, which holds none of GSP-RM's handles.
        return refuse_ambiguous_escape(escape, top);
    }
    let session = guard.pool().by_gpu_mut(gpu_id)?;
    if !session.active || session.pci.is_null() || session.workspace.is_null() {
        return None;
    }
    let queue = match (session.dma.as_mut(), session.queue_dma.as_ref()) {
        (Some(dma), Some(buf)) => Some(DmaMem { dma, buf }),
        _ => None,
    };
    let mut host = GspPciHost {
        pci: session.pci,
        reg_save_area: [0; 8],
        queue,
    };
    let ws = unsafe { &mut *session.workspace };
    // rmclientValidate: a tracked client belongs to the file that created it. (The root alloc
    // arm checks its own handle; untracked handles, such as GSP-RM's internal ones, pass.)
    let is_root_alloc = escape == 0x2b && top.len() >= 0x10 && is_root_class(rd_u32_le(top, 12));
    if !is_root_alloc && top.len() >= 4 && ws.client_denied(rd_u32_le(top, 0), owner) {
        return refuse_escape(escape, top, NV_ERR_INVALID_CLIENT);
    }
    // DUP_OBJECT's source may be another file's client (sharing), but not an orphaned one.
    if escape == 0x34 && top.len() >= 0x1c && ws.client_orphaned(rd_u32_le(top, 12)) {
        return refuse_escape(escape, top, NV_ERR_INVALID_CLIENT);
    }
    let status = match escape {
        // NV_ESC_RM_FREE (0x29, 0x10 bytes: hRoot, hObjectParent, hObjectOld, status)
        0x29 if top.len() >= 0x10 => {
            let client = rd_u32_le(top, 0);
            let object = rd_u32_le(top, 8);
            let st = ws
                .engine
                .rm_free(
                    &mut host,
                    &mut ws.scratch,
                    &mut ws.tx_payload,
                    &mut ws.rx_payload,
                    client,
                    object,
                )
                .unwrap_or_else(|e| e);
            // Freeing the client itself (hObjectOld == hRoot) ends it in GSP-RM.
            if st == NvStatus::OK && object == client {
                ws.forget_client(client);
            }
            wr_u32_le(top, 12, st.0);
            Some(st)
        }
        // NV_ESC_RM_CONTROL (0x2a, 0x20 bytes: hClient, hObject, cmd, flags, params_ptr, params_size, status)
        0x2a if top.len() >= 0x20 => {
            let client = rd_u32_le(top, 0);
            let object = rd_u32_le(top, 4);
            let cmd = rd_u32_le(top, 8);
            let st = ws
                .engine
                .rm_control(
                    &mut host,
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
            let st = if is_root_class(class) {
                // escape.c: client allocations are control-node only (the caller fails them
                // with -EINVAL elsewhere) and forced to NV01_ROOT_CLIENT.
                if !control_node {
                    return None;
                }
                wr_u32_le(top, 12, 0x0041);
                // `_rmAlloc` → `serverAllocClient` in the stock build (RS_COMPATABILITY_MODE=1):
                // the requested client handle is hRoot; 0 asks RM to generate one. The handle
                // is returned in hObjectNew and in the allocation parameters' first word.
                let handle = if client != 0 {
                    client
                } else if let Some(h) = ws.generate_client_handle() {
                    h
                } else {
                    wr_u32_le(top, status_off, NvStatus::INSUFFICIENT_RESOURCES.0);
                    return Some(NvStatus::INSUFFICIENT_RESOURCES);
                };
                if ws.has_client(handle) {
                    // serverAllocClient: the handle already exists.
                    wr_u32_le(top, status_off, NV_ERR_INSERT_DUPLICATE_NAME.0);
                    return Some(NV_ERR_INSERT_DUPLICATE_NAME);
                }
                // _clientAllocResourceHelper: a client's parent is 0 or the client itself.
                if parent != 0 && parent != handle {
                    wr_u32_le(top, status_off, NV_ERR_OBJECT_NOT_FOUND.0);
                    return Some(NV_ERR_OBJECT_NOT_FOUND);
                }
                let Some(slot) = ws.free_client_slot() else {
                    wr_u32_le(top, status_off, NvStatus::INSUFFICIENT_RESOURCES.0);
                    return Some(NvStatus::INSUFFICIENT_RESOURCES);
                };
                let st = ws
                    .engine
                    .alloc_root(
                        &mut host,
                        &mut ws.scratch,
                        &mut ws.tx_payload,
                        &mut ws.rx_payload,
                        handle,
                        0,
                        b"nvidia-rs",
                    )
                    .unwrap_or_else(|e| e);
                if st == NvStatus::OK {
                    ws.clients[slot] = GspClientRecord {
                        owner,
                        handle,
                        orphaned: false,
                    };
                    wr_u32_le(top, 8, handle);
                    if params.len() >= 4 {
                        wr_u32_le(params, 0, handle);
                    }
                }
                st
            } else {
                ws.engine
                    .rm_alloc(
                        &mut host,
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
            let st = ws
                .engine
                .rm_dup_object(
                    &mut host,
                    &mut ws.scratch,
                    &mut ws.tx_payload,
                    &mut ws.rx_payload,
                    payload,
                )
                .unwrap_or_else(|e| e);
            wr_u32_le(top, 24, st.0);
            Some(st)
        }
        // NV_ESC_RM_MAP_MEMORY_DMA (0x57): NVOS46_PARAMETERS, 0x40 bytes. dmaOffset is at
        // +0x30 (in/out), after flags2 @0x24 and kindOverride @0x28; this used to read and
        // write +0x28 (kindOverride) as dmaOffset.
        0x57 if top.len() >= NVOS46_BYTES => {
            let Ok(params) = Nvos46Params::decode(top) else {
                return Some(NvStatus::INVALID_ARGUMENT);
            };
            let mut payload = match params.rpc_payload(gsp_abi()) {
                Ok(p) => p,
                Err(st) => {
                    let _ = Nvos46Params::write_reply(top, None, st.0);
                    return Some(st);
                }
            };
            let st = ws
                .engine
                .map_memory_dma(
                    &mut host,
                    &mut ws.scratch,
                    &mut ws.tx_payload,
                    &mut ws.rx_payload,
                    &mut payload,
                )
                .unwrap_or_else(|e| e);
            let dma_offset = (st == NvStatus::OK).then_some(payload.dma_offset);
            let _ = Nvos46Params::write_reply(top, dma_offset, st.0);
            Some(st)
        }
        _ => None,
    };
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

/// Executes the Turing–Blackwell GSP-RM firmware loader and boot handshake pipeline:
/// 1. Resolves architecture family & firmware filename (`gsp_tu10x.bin` / `gsp_ga10x.bin`).
/// 2. Requests firmware via the Linux `request_firmware` C bridge (outside the register lock).
/// 3. Validates ELF64 sections & `"580.178.04"` `.fwversion`, computes `GspRadix3Layout`,
///    and builds architecture-exact 256-byte `GspFwWprMeta`.
/// 4. Allocates DMA-coherent WPR2 metadata and `cmdq`/`msgq` page rings.
/// 5. Writes `NV_PGSP_QUEUE_HEAD/TAIL` + `NV_PGSP_FALCON_MAILBOX0/1` and runs the
///    `GSP_RUN_CPU_SEQUENCER` (`0x1002`) + `GSP_INIT_DONE` (`0x1001`) RPC handshake loop.
/// 6. Runs the post-`INIT_DONE` init RPCs (`complete_gsp_boot`).
/// 7. When `level >= 9` (runtime mode), publishes a persistent live session so RM ioctls
///    forward over the GSP command queue until teardown sends `UNLOADING_GUEST_DRIVER`.
///
/// Returns `Ok(true)` when this call published a new session, `Ok(false)` when it reused one
/// or ran without keeping a session.
#[inline(never)]
pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<bool, i32> {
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

    // Runtime mode keeps the session: claim its slot first, under the pool lock. A live
    // session already owning this GPU's GSP is reused (booting again would hand GSP a second
    // set of payload addresses), and a second boot of the same GPU is refused while one runs.
    // The lock is not held across the boot itself; the slot only becomes visible to RPCs
    // once `install` has filled it in.
    let mut reservation = if level >= 9 {
        let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
        if gpu_id == u32::MAX {
            return Err(-19);
        }
        match PoolGuard::lock().pool().reserve(gpu_id)? {
            None => return Ok(false),
            Some(index) => Some(SlotReservation {
                index,
                armed: true,
                stuck: false,
            }),
        }
    } else {
        None
    };

    // The shared-memory msgq transport carries the legacy GSP_MSG_QUEUE_ELEMENT framing only
    // (R580/R595). R620's MCTP framing has not been ported to it, and the old BAR0-indexed
    // ring it used does not match NVIDIA's queue protocol, so R620 boot is refused.
    let abi = gsp_abi();
    if abi.uses_mctp() {
        return Err(-95);
    }
    let libos = LibosVersion::for_family(fw_family).ok_or(-95)?;
    let queue_layout = GspQueueLayout::default_silicon();
    let args_layout = GspBootArgsLayout::new(abi, libos);

    // Request firmware in sleepable process context before locking registers.
    let loaded = match unsafe { LoadedGspFirmware::request(pci, fw_family) } {
        Ok(fw) => {
            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
            fw
        }
        Err(err) => {
            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
            return Err(err);
        }
    };

    let mut ws = HeapWorkspace::allocate()?;
    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
    let wpr_dma = match DmaBuffer::allocate(&mut dma, GSP_WPR_META_DMA_BYTES) {
        Ok(b) => b,
        Err(e) => {
            // Nothing has been handed to GSP yet: close the empty context instead of
            // leaking it (and its PCI reference) through `LinuxDma::drop`.
            let _ = dma.close_in_place();
            return Err(e);
        }
    };
    // GspMsgQueuesInit: page table + command queue + status queue in one shared buffer.
    let queue_dma = match DmaBuffer::allocate(&mut dma, queue_layout.total_bytes as u64) {
        Ok(b) => b,
        Err(e) => {
            wpr_dma.release(&mut dma);
            let _ = dma.close_in_place();
            return Err(e);
        }
    };
    // libos init arguments + GSP_ARGUMENTS_CACHED + task log buffers, packed.
    let args_dma = match DmaBuffer::allocate(&mut dma, args_layout.total_bytes as u64) {
        Ok(b) => b,
        Err(e) => {
            queue_dma.release(&mut dma);
            wpr_dma.release(&mut dma);
            let _ = dma.close_in_place();
            return Err(e);
        }
    };

    // `kgspCreateRadix3` / `_kgspCreateSignatureMemdesc` / CrashCat each get their own
    // sysmem buffer; none of them may alias the command or message queue. The buffers are
    // owned by the heap workspace, which also keeps this frame small.
    if let Err(e) = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id) {
        args_dma.release(&mut dma);
        queue_dma.release(&mut dma);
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
            ring_pages: 0,
            max_poll_iters: GSP_BOOT_POLL_ITERS,
            confidential_compute: false,
        };
        let state = ws.as_mut();
        // `execute_gsp_boot` frames the boot RPCs with `plan.abi`, the same ABI the firmware
        // release and WPR metadata were validated for here.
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

        // GspMsgQueuesInit + kgspPopulateGspRmInitArgs + kgspSetupLibosInitArgs, all in place
        // in the heap workspace.
        let queue_pa = queue_dma.mapping.address;
        state
            .engine
            .channel
            .reset_in_place(abi, GSP_RPC_POLL_ITERS)
            .map_err(status_errno)?;
        state
            .engine
            .channel
            .queue
            .init_in_place(
                &queue_layout,
                &mut DmaMem {
                    dma: &mut dma,
                    buf: &queue_dma,
                },
                |i| queue_pa + (i * MSG_PAGE_BYTES) as u64,
            )
            .map_err(status_errno)?;
        state.gsp_args.clear();
        queue_layout.fill_init_arguments(&mut state.gsp_args.message_queue, queue_pa, abi);
        // kgspPopulateGspRmInitArgs, normal boot: RmGspStackPlacement defaults to 0, which
        // selects the DMEM stack; sr args stay zero. gpuInstance is RM's GPU instance number;
        // nvdriver drives one GPU per session and reports instance 0.
        state.gsp_args.dmem_stack = true;
        state.gsp_args.gpu_instance = 0;
        let libos_pa = args_layout
            .write(
                &mut DmaMem {
                    dma: &mut dma,
                    buf: &args_dma,
                },
                args_dma.mapping.address,
                abi,
                &state.gsp_args,
                &mut state.rx_payload,
            )
            .map_err(status_errno)?;
        // Initial async RPCs, queued before GSP starts: GSP_SET_SYSTEM_INFO and the packed
        // registry (Dynamic BAR1 P2P, unprivileged profiling, optional ECC disable). NVIDIA
        // sends SET_REGISTRY once, here; it is not repeated after boot.
        let reg_cfg = nv_rs_core::gpu::gsp_rpc::GspUnlockRegistryConfig {
            enable_resizable_bar: true,
            enable_dyn_bar1_p2p: unsafe { nv_rs_dyn_bar1_p2p() },
            unpriv_profiling: unsafe { nv_rs_unpriv_profiling() },
            disable_ecc: unsafe { nv_rs_disable_ecc() },
        };
        let reg_len = nv_rs_core::gpu::gsp_rpc::pack_unlock_registry(reg_cfg, &mut state.tx_payload)
            .map_err(|_| -22)?;
        // TODO(C3): fill BAR, PCI-ID and host fields from the device; zero is a placeholder.
        let sysinfo_len = state
            .sysinfo
            .encode_for(abi, None, &mut state.rx_payload)
            .map_err(|_| -22)?;
        let mut host = KernelSequencerHost {
            regs: &mut guard,
            reg_save_area: [0; 8],
            queue: DmaMem {
                dma: &mut dma,
                buf: &queue_dma,
            },
        };
        let _d3_hot = execute_gsp_boot_msgq(
            &mut host,
            plan,
            &cfg,
            libos_pa,
            &mut state.engine.channel,
            &mut state.scratch,
            &state.rx_payload[..sysinfo_len],
            &state.tx_payload[..reg_len],
        )
        .map_err(status_errno)?;
        unsafe {
            nv_rs_bringup_note(
                pci,
                NOTE_GSP_SEQ_CMDS,
                state.engine.channel.stats.sequencer_cmds_executed,
            );
            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
        }
        // kgspInitRm after GSP_INIT_DONE: SET_GUEST_SYSTEM_INFO and GET_GSP_STATIC_INFO must
        // succeed before the session is usable (and published).
        let init = complete_gsp_boot(
            &mut state.engine.channel,
            &mut host,
            &mut state.scratch,
            &mut state.tx_payload,
            &mut state.rx_payload,
        );
        drop(host);
        let note = match &init {
            Ok(_) => 0,
            Err(st) => st.0,
        };
        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_INIT_RM, note) };
        state.static_handles = init.map_err(status_errno)?;
        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) };
        Ok(())
    })();

    // Publish under the pool lock, unless a driver shutdown began during the boot: a
    // shutdown either finds this session published (and tears it down) or this boot sees
    // `closing` here and stops its GSP below.
    if let (Ok(()), Some(slot)) = (&outcome_res, reservation.as_mut()) {
        let mut guard = PoolGuard::lock();
        if !guard.pool().closing {
            guard
                .pool()
                .install(slot.index, pci, family, dma, wpr_dma, queue_dma, args_dma, ws);
            slot.armed = false;
            return Ok(true);
        }
    }
    let res = match outcome_res {
        Ok(()) if level >= 9 => Err(-108), // -ESHUTDOWN: not published
        Ok(()) => Ok(false),
        Err(e) => Err(e),
    };
    // A GSP that failed to boot, or booted but will not be kept, may still be running with
    // the CrashCat/radix3/signature addresses in its registers. Stop it before handing those
    // pages back to the allocator, or the device can write into memory the kernel has already
    // reused. A failure that never reached the register lease cannot have handed GSP
    // anything, so it releases without a reset instead of leaking when the lock has been lost
    // for good.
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
        args_dma.release(&mut dma);
        queue_dma.release(&mut dma);
        wpr_dma.release(&mut dma);
        let _ = dma.close_in_place();
    } else if let Some(slot) = reservation.as_mut() {
        // With no confirmation that the engine stopped, every payload buffer stays allocated
        // (better leaked than written by a device into reused pages), and the GPU stays
        // claimed so no new boot runs against a GSP that may still be live.
        slot.stuck = true;
    }
    res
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
