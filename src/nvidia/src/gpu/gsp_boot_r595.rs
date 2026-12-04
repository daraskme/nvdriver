//! GSP-RM boot over 595.99.02 shared memory: LibOS init arguments, `RMARGS`, and the
//! `msgq` RPC queues (`gsp_boot_args`, `gsp_queues`, `gsp_msgq`).
//!
//! Order follows 595's `kgspInitRm_IMPL` → `kgspBootstrap_{TU102,GH100}`:
//! 1. `GspMsgQueuesInit`: shared queue block, its page table, CPU command queue
//!    (`msgqTxCreate`) — [`prepare_r595_boot_memory`];
//! 2. `kgspSetupLibosInitArgs` + `kgspPopulateGspRmInitArgs` — same function;
//! 3. architecture start ([`R595Bootstrap::start`]): TU10x–AD10x reset into RISC-V,
//!    program the LibOS mailboxes and run Booter Load; GH100+ send the FSP COT commands
//!    and wait for the GSP target mask;
//! 4. `kgspSendInitRpcs`: `GSP_SET_SYSTEM_INFO`, `SET_REGISTRY`, asynchronous (RPC
//!    sequence 0), doorbell `QUEUE_HEAD(0) = 0` after each;
//! 5. [`R595Bootstrap::confirm_running`]: `FALCON_OS` / lockdown release, RISC-V active;
//! 6. `GspStatusQueueInit`: link GSP-RM's status queue (4 s, fence per attempt);
//! 7. `kgspWaitForRmInitDone`: `GSP_INIT_DONE` with sequence 0. 595 has no CPU
//!    sequencer: `GSP_RUN_CPU_SEQUENCER` is not executed; the host-service events
//!    `GSP_LOAD_EXEC_{GENERIC_BOOTLOADER,HS_BINARY}` fail the boot (not implemented).
//!
//! The architecture start and the init-RPC payloads are supplied by the caller. The
//! kernel has neither Booter Load nor the FSP path yet, and no real `GspSystemInfo` /
//! registry payloads, so it refuses the R595 boot before allocating anything
//! (`kernel/gsp_bringup.rs::r595_bootstrap_available`). Tests drive this module against
//! a simulated GSP-RM.

use super::gsp_boot::GspFirmwareChipFamily;
use super::gsp_boot_args::{write_init_args, LibosVersion, LIBOS_INIT_ARGS_BYTES, MAX_LOG_REGIONS};
use super::gsp_msgq::{GspRpcQueue, QueueMem, ELEMENT_BUF_BYTES, RX_HISTORY};
use super::gsp_queues::{
    copy_bytes_novec, zero_bytes_novec, GspArgumentsCached595, SharedQueueLayout,
    MSGQ_FLAGS_SWAP_RX, QUEUE_ELEMENT_ALIGN_LOG2, QUEUE_ELEMENT_HDR_SIZE, QUEUE_ELEMENT_SIZE_MIN,
    QUEUE_HEADER_ALIGN_LOG2, RM_PAGE_SIZE,
};
use super::gsp_rpc::{event, func, RpcHeader, NV_PGSP_QUEUE_HEAD_0, RPC_HEADER_BYTES};
use super::gsp_sequencer::{Deadline, SequencerHost};

/// `rpcRecvPoll` timeout on silicon: `defaultus + defaultus / 2` with the Linux graphics
/// `defaultus` of 4 s (`osGetTimeoutParams`).
pub const RPC_RECV_TIMEOUT_US: u64 = 6_000_000;
use nv_rs_abi::NvStatus;

const NV_ERR_TIMEOUT: NvStatus = NvStatus(0x65);
const RPC_OFF: usize = QUEUE_ELEMENT_HDR_SIZE as usize;
const PAYLOAD_OFF: usize = RPC_OFF + RPC_HEADER_BYTES;
/// Offset of an RPC payload in a received element.
pub(crate) const PAYLOAD_OFF_PUB: usize = PAYLOAD_OFF;

/// Bus addresses of the boot memory (all coherent sysmem).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R595BootDma {
    /// Bus address of the shared queue block's first page (`sharedMemPA` in RMARGS: the page
    /// table GSP reads). With [`prepare_r595_boot_memory`] the block is contiguous; with
    /// [`prepare_r595_boot_memory_paged`] each page has its own address.
    pub queue_block: u64,
    /// LibOS init-argument page (`LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX`).
    pub libos_args: u64,
    /// `RMARGS` page (`GSP_ARGUMENTS_CACHED`, 0x1000).
    pub rmargs: u64,
    /// Log buffers in `gsp_boot_args::log_regions` order; unused slots ignored.
    pub logs: [u64; MAX_LOG_REGIONS],
    /// 4 KiB RM state-monitor page (`kgspAllocRmStateMonitorBuffer`), 0 if none.
    pub state_monitor: u64,
}

/// Fills the boot memory GSP-RM reaches through LibOS and sets up `q`, the CPU queue state
/// (an out-parameter so the kernel can keep it in its heap workspace).
/// `queue` is the zeroed shared block; `libos_page` / `rmargs_page` are the CPU images of
/// those two pages for the caller to place at `dma.libos_args` / `dma.rmargs`. The log
/// buffers are prepared separately with `gsp_boot_args::init_log_buffer`.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn prepare_r595_boot_memory(
    family: GspFirmwareChipFamily,
    layout: &SharedQueueLayout,
    dma: &R595BootDma,
    gpu_instance: u32,
    queue: &mut (impl QueueMem + ?Sized),
    libos_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
    rmargs_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
    q: &mut GspRpcQueue,
) -> Result<(), NvStatus> {
    let base = dma.queue_block;
    prepare_r595_boot_memory_paged(
        family,
        layout,
        dma,
        gpu_instance,
        queue,
        libos_page,
        rmargs_page,
        q,
        &|i| base + i * RM_PAGE_SIZE,
    )
}

/// [`prepare_r595_boot_memory`] for a queue block whose pages are not contiguous
/// (`GspMsgQueuesInit` allows a non-contiguous `pQueueMemDesc`): `page_pa(i)` is the bus
/// address of page `i`, and `dma.queue_block` must equal `page_pa(0)`.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn prepare_r595_boot_memory_paged(
    family: GspFirmwareChipFamily,
    layout: &SharedQueueLayout,
    dma: &R595BootDma,
    gpu_instance: u32,
    queue: &mut (impl QueueMem + ?Sized),
    libos_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
    rmargs_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
    q: &mut GspRpcQueue,
    page_pa: &dyn Fn(u64) -> u64,
) -> Result<(), NvStatus> {
    let v = LibosVersion::for_family(family).ok_or(NvStatus::NOT_SUPPORTED)?;
    if page_pa(0) != dma.queue_block {
        return Err(NvStatus::INVALID_ARGUMENT);
    }
    if (queue.len() as u64) < layout.total_bytes() {
        return Err(NvStatus::INVALID_ARGUMENT);
    }
    // Page table: one bus address per 4 KiB page, `pageTableEntryCount` entries.
    for i in 0..u64::from(layout.page_table_entry_count) {
        let pa = page_pa(i);
        queue
            .write((i * 8) as usize, &pa.to_le_bytes())
            .ok_or(NvStatus::INVALID_ARGUMENT)?;
    }
    q.reset();
    q.msgq
        .tx_create(
            queue,
            layout.cmdq_offset() as usize,
            layout.cmdq_size as u32,
            QUEUE_ELEMENT_SIZE_MIN as u32,
            QUEUE_HEADER_ALIGN_LOG2,
            QUEUE_ELEMENT_ALIGN_LOG2,
            MSGQ_FLAGS_SWAP_RX,
        )
        .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
    zero_bytes_novec(rmargs_page);
    // `gpu_instance` is RM's enumeration index (`pGpu->gpuInstance`), 0 for the first GPU.
    let args = GspArgumentsCached595::normal_boot(
        layout,
        dma.queue_block,
        gpu_instance,
        dma.state_monitor,
    )
    .encode();
    copy_bytes_novec(rmargs_page, &args);
    write_init_args(
        libos_page,
        v,
        |i| dma.logs.get(i).copied().unwrap_or(0),
        dma.rmargs,
    );
    Ok(())
}

/// `NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE` (pascal/gp102 `dev_fb.h`).
pub const NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE: u32 = 0x0010_0ce0;
/// `NV_USABLE_FB_SIZE_IN_MB` = `NV_PGC6_AON_SECURE_SCRATCH_GROUP_42` (ampere/ga102), MiB
/// published by VBIOS devinit.
pub const NV_USABLE_FB_SIZE_IN_MB: u32 = 0x0011_83a4;

/// `kmemsysReadUsableFbSize_HAL` as 595 binds it: `_GP102` on TU10x/TU11x/GA100
/// (`LOWER_MAG << (LOWER_SCALE + 20)`, 15/16 with ECC), `_GA102` on GA102 and later,
/// including GB202 (`NV_USABLE_FB_SIZE_IN_MB << 20`). A zero size is an error rather than
/// a guess: the WPR layout is computed from it.
pub fn usable_fb_size_595(
    family: GspFirmwareChipFamily,
    read32: &mut impl FnMut(u32) -> Result<u32, NvStatus>,
) -> Result<u64, NvStatus> {
    let size = match family {
        GspFirmwareChipFamily::Tu10x
        | GspFirmwareChipFamily::Tu11x
        | GspFirmwareChipFamily::Ga100 => {
            let v = read32(NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE)?;
            let scale = v & 0xf;
            let mag = u64::from((v >> 4) & 0x3f);
            let size = mag << (scale + 20);
            if (v >> 30) & 1 == 1 {
                size / 16 * 15
            } else {
                size
            }
        }
        GspFirmwareChipFamily::Null => return Err(NvStatus::NOT_SUPPORTED),
        _ => u64::from(read32(NV_USABLE_FB_SIZE_IN_MB)?) << 20,
    };
    if size == 0 {
        return Err(NvStatus(0x40)); // NV_ERR_INVALID_STATE
    }
    Ok(size)
}

/// `(gspFwHeapSize, nonWprHeapSize)` as 595 computes them on bare metal with no
/// `RmGspFirmwareHeapSizeMB` override (`kgspGetFwHeapSize_IMPL` →
/// `_kgspCalculateFwHeapSize`, `gsp_fw_heap.h`, per-chip HALs):
///
/// heap = OS carveout + base + align1M(96 KiB × ceil(fb GiB)) + align1M(48 KiB × 2048),
/// at least the LibOS minimum. The LibOS maximum is only applied to an override; the only
/// default-path upper bound is the pre-scrubbed FB limit, which applies when the scrubber
/// ucode is not supported — not modelled here (assumed unlimited).
///
/// | chips | OS carveout | base | min | non-WPR |
/// |---|---|---|---|---|
/// | TU10x, TU11x, GA100 (LibOS 2) | 0 | 8 MiB | 64 MiB | 1 MiB |
/// | GA10x, AD10x (LibOS 3) | 22 MiB | 8 MiB | 88 MiB | 1 MiB |
/// | GH100, GB10x/GB10B | 22 MiB | 14 MiB | 88 MiB | 2 MiB |
/// | GB20x incl. GB20B/GB20C | 22 MiB | 14 MiB | 88 MiB | 3 MiB |
pub fn fw_heap_sizes_595(family: GspFirmwareChipFamily, fb_size: u64) -> Option<(u64, u64)> {
    const MIB: u64 = 1 << 20;
    let (os, base, min, non_wpr) = match family {
        GspFirmwareChipFamily::Tu10x
        | GspFirmwareChipFamily::Tu11x
        | GspFirmwareChipFamily::Ga100 => (0, 8 * MIB, 64 * MIB, MIB),
        GspFirmwareChipFamily::Ga10x | GspFirmwareChipFamily::Ad10x => {
            (22 * MIB, 8 * MIB, 88 * MIB, MIB)
        }
        GspFirmwareChipFamily::Gh100
        | GspFirmwareChipFamily::Gb10x
        | GspFirmwareChipFamily::Gb10y => (22 * MIB, 14 * MIB, 88 * MIB, 2 * MIB),
        GspFirmwareChipFamily::Gb20x | GspFirmwareChipFamily::Gb20y => {
            (22 * MIB, 14 * MIB, 88 * MIB, 3 * MIB)
        }
        GspFirmwareChipFamily::Null => return None,
    };
    let gb = fb_size.div_ceil(1 << 30);
    let per_gb = (96 * 1024 * gb).div_ceil(MIB) * MIB;
    let client = (48 * 1024 * 2048u64).div_ceil(MIB) * MIB;
    Some(((os + base + per_gb + client).max(min), non_wpr))
}

/// Idle-poll budgets; each idle poll waits 10 µs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595Polls {
    /// Command queue full: `GspMsgQueueSendCommand` waits up to 1 s per slot (applied per
    /// slot of the message being sent).
    pub send: u32,
    /// `GspStatusQueueInit`: 4 s on silicon.
    pub link: u32,
    /// Empty status queue while waiting for `GSP_INIT_DONE`. Messages that do arrive
    /// do not use up this budget.
    pub init_done: u32,
}

impl R595Polls {
    pub const SILICON: Self = Self {
        send: 100_000,
        link: 400_000,
        init_done: 400_000,
    };
}

/// Builds one RPC in `elem`, queues it, and rings the doorbell. `sequence` is the RPC
/// header sequence: 0 for the asynchronous boot RPCs (`_issueRpcAsync` →
/// `_kgspRpcSendMessage(pSequence = NULL)`). A full queue is retried for `polls` × 10 µs.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn send_rpc_r595<H: SequencerHost>(
    host: &mut H,
    q: &mut GspRpcQueue,
    mem: &mut (impl QueueMem + ?Sized),
    elem: &mut [u8; ELEMENT_BUF_BYTES],
    function: u32,
    payload: &[u8],
    sequence: u32,
    polls: u32,
) -> Result<(), NvStatus> {
    if PAYLOAD_OFF + payload.len() > ELEMENT_BUF_BYTES {
        return Err(NvStatus::INVALID_ARGUMENT); // CONTINUATION_RECORD not implemented
    }
    let rpc = RpcHeader::request(function, payload.len() as u32, sequence, 0);
    // Stock gives every slot its own deadline; this retries the whole message, so the
    // budget is per slot times the slots the message needs.
    let slots = (PAYLOAD_OFF + payload.len()).div_ceil(QUEUE_ELEMENT_SIZE_MIN as usize) as u32;
    let polls = polls.saturating_mul(slots.max(1));
    let mut tries = 0u32;
    loop {
        zero_bytes_novec(&mut elem[..PAYLOAD_OFF]);
        rpc.encode(&mut elem[RPC_OFF..PAYLOAD_OFF])
            .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
        copy_bytes_novec(&mut elem[PAYLOAD_OFF..PAYLOAD_OFF + payload.len()], payload);
        match q.send(mem, elem) {
            Ok(_) => break,
            Err(e) if e == super::gsp_msgq::status::BUSY_RETRY && tries < polls => {
                tries += 1;
                host.delay_us(10);
            }
            Err(e) => return Err(e),
        }
    }
    // `kgspSetCmdQueueHead_TU102(queueIdx 0, value 0)`: a doorbell, not an index.
    host.write32(NV_PGSP_QUEUE_HEAD_0, 0)?;
    Ok(())
}

/// Receives one RPC; payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`.
pub fn recv_rpc_r595(
    q: &mut GspRpcQueue,
    mem: &mut (impl QueueMem + ?Sized),
    elem: &mut [u8; ELEMENT_BUF_BYTES],
) -> Result<Option<(RpcHeader, usize)>, NvStatus> {
    let Some(len) = q.receive(mem, elem)? else {
        return Ok(None);
    };
    // Stock (`GspMsgQueueReceiveStatus`, `_kgspRpcDrainOneEvent`) validates only the element
    // checksum and sequence; it never checks `header_version` or `signature` of what GSP
    // sends. Neither does this: a strict decode would fail the boot on a header stock
    // accepts. The length still bounds the payload.
    let b = &elem[RPC_OFF..PAYLOAD_OFF];
    let rd = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    let rpc = RpcHeader {
        header_version: rd(0),
        signature: rd(4),
        length: rd(8),
        function: rd(12),
        rpc_result: rd(16),
        rpc_result_private: rd(20),
        sequence: rd(24),
        cpu_rm_gfid: rd(28),
    };
    if (rpc.length as usize) < RPC_HEADER_BYTES {
        return Err(NvStatus(0x25)); // NV_ERR_INVALID_DATA
    }
    Ok(Some((rpc, len.saturating_sub(PAYLOAD_OFF))))
}

/// `GspStatusQueueInit`: link the status queue once GSP-RM has created it, with a full
/// fence before every attempt.
pub fn link_status_queue_r595<H: SequencerHost>(
    host: &mut H,
    q: &mut GspRpcQueue,
    mem: &mut (impl QueueMem + ?Sized),
    layout: &SharedQueueLayout,
    polls: u32,
) -> Result<(), NvStatus> {
    for _ in 0..polls.max(1) {
        mem.fence();
        if q.msgq
            .rx_link(
                mem,
                layout.statq_offset() as usize,
                layout.statq_size as u32,
                QUEUE_ELEMENT_SIZE_MIN as u32,
            )
            .is_ok()
        {
            return Ok(());
        }
        host.delay_us(10);
    }
    Err(NV_ERR_TIMEOUT)
}

/// What [`wait_for_rm_init_done_r595`] saw before `GSP_INIT_DONE`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R595InitDone {
    /// `GSP_POST_NOCAT_RECORD` events (not decoded: the 595 record layout differs from
    /// `GspPostNocatRecord`).
    pub nocat_records_seen: u32,
    /// Other events, including `GSP_RUN_CPU_SEQUENCER`, for which 595's
    /// `_kgspProcessRpcEvent` has no handler, and an `INIT_DONE` with a nonzero sequence.
    pub other_events: u32,
    /// `rpc_init_done_v17_00.bIsD3Hot` (stock reports it for GC6 / RTD3 exit).
    pub is_d3hot: bool,
    /// Last `rpc_gsp_lockdown_notice_v17_00.bLockdownEngaging` (`pKernelGsp->bInLockdown`):
    /// while set, some GSP registers (interrupt status/control) are not accessible.
    pub in_lockdown: bool,
    /// `PFM_REQ_HNDLR_STATE_SYNC_CALLBACK` events. Stock forwards platform state (e.g.
    /// SMBPBI sensor limits) to the PFM handler; that handler does not exist here.
    pub pfm_state_sync_events: u32,
    /// `pRpc->sequence` after the init RPCs: the sequence the next `_issueRpcAndWait`
    /// (e.g. `UNLOADING_GUEST_DRIVER`) uses. 0 unless the registry needed continuations.
    pub next_rpc_sequence: u32,
    /// `PMU_HALTED` / `FORCED_DRIVER_SHUTDOWN` seen during the wait. Stock marks the GPU
    /// for reset on these; the wait itself goes on (the caller must keep the reset
    /// requirement even if the later unload halts GSP cleanly).
    pub reset_required_events: u32,
    /// `GSP_LOAD_EXEC_GENERIC_BOOTLOADER` / `GSP_LOAD_EXEC_HS_BINARY` requests seen (not
    /// serviced), and the function of the last one.
    pub load_exec_requests: u32,
    pub last_load_exec: u32,
}

/// `kgspWaitForRmInitDone` → `rpcRecvPoll(INIT_DONE, sequence 0)`: process events until
/// `GSP_INIT_DONE` with sequence 0. The two host-service boot events
/// (`GSP_LOAD_EXEC_GENERIC_BOOTLOADER`, `GSP_LOAD_EXEC_HS_BINARY`) need ucode loading
/// this driver does not have; they end the wait with `NOT_SUPPORTED` instead of leaving
/// GSP-RM waiting on a host that will never answer.
#[inline(never)]
pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
    host: &mut H,
    q: &mut GspRpcQueue,
    mem: &mut (impl QueueMem + ?Sized),
    elem: &mut [u8; ELEMENT_BUF_BYTES],
    idle_polls: u32,
) -> Result<R595InitDone, NvStatus> {
    let mut done = R595InitDone::default();
    // `rpcRecvPoll` deadline: `defaultus + defaultus / 2` (6 s with the Linux graphics
    // default) of wall time; without a host clock every iteration spends one poll.
    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, idle_polls);
    loop {
        match recv_rpc_r595(q, mem, elem)? {
            Some((rpc, plen)) => {
                let r = init_done_event(&mut done, rpc, plen, elem);
                note_boot_event(q, rpc, plen, elem);
                if let Some(r) = r {
                    return r;
                }
            }
            None => {
                if deadline.expired(host) {
                    break;
                }
                host.delay_us(10);
                continue;
            }
        }
        // An event: it spends budget too, so a GSP that only streams events times out.
        if deadline.expired(host) {
            break;
        }
    }
    // Final drain: records already queued at the deadline (e.g. the vCPU was descheduled)
    // are still processed, at most one queue's worth so new arrivals cannot extend it.
    for _ in 0..FINAL_DRAIN_RECORDS {
        match recv_rpc_r595(q, mem, elem)? {
            Some((rpc, plen)) => {
                let r = init_done_event(&mut done, rpc, plen, elem);
                note_boot_event(q, rpc, plen, elem);
                if let Some(r) = r {
                    return r;
                }
            }
            None => break,
        }
    }
    Err(NV_ERR_TIMEOUT)
}

/// Layout of [`GspRpcQueue::rpc_diag`] during the R595 boot wait.
pub mod diag {
    /// Unserviced `GSP_LOAD_EXEC_*` requests: `count << 16 | last function & 0xffff`.
    pub const LOAD_EXEC: usize = 0;
    /// `OS_ERROR_LOG` events seen.
    pub const OS_ERROR_COUNT: usize = 1;
    /// The first one's `exceptType` and `preemptiveRemovalPreviousXid`.
    pub const OS_ERROR_EXCEPT: usize = 2;
    pub const OS_ERROR_PREV_XID: usize = 3;
    /// The first one's `errString`, first 64 bytes (little-endian words).
    pub const OS_ERROR_TEXT: usize = 4;
    pub const OS_ERROR_TEXT_WORDS: usize = 16;
    /// The first `GSP_LOAD_EXEC_HS_BINARY` request's `GspLoadExecHsBinaryParams`
    /// (`rmgspseq.h`, 80 bytes: imemPhysAddr, dmemPhysAddr, reserved64[2], ucodeImemVA/PA/
    /// Size, ucodeDmemVA/PA/Size, hsSigDmemAddr, engineIdMask, ucodeId, reserved32[3]),
    /// as little-endian words: what a GB202 port of `kgspLoadAndExecuteHsBinary_GA102`
    /// would have to execute.
    pub const HS_PARAMS: usize = 20;
    pub const HS_PARAMS_WORDS: usize = 20;
}

/// Keeps boot-time evidence in the queue's diagnostic words, where it outlives a
/// timed-out wait: unserviced host-service requests, and the first `OS_ERROR_LOG`
/// (`rpc_os_error_log_v17_00`: exceptType, preemptiveRemovalPreviousXid, runlistId, chid,
/// errString[0x100]), which stock logs as the Xid and its text.
fn note_boot_event(
    q: &mut GspRpcQueue,
    rpc: RpcHeader,
    plen: usize,
    elem: &[u8; ELEMENT_BUF_BYTES],
) {
    let d = &mut q.rpc_diag;
    match rpc.function {
        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
            let first_hs = rpc.function == event::GSP_LOAD_EXEC_HS_BINARY
                && d[diag::HS_PARAMS..diag::HS_PARAMS + diag::HS_PARAMS_WORDS]
                    .iter()
                    .all(|&w| w == 0);
            let n = ((d[diag::LOAD_EXEC] >> 16) + 1).min(0xffff);
            d[diag::LOAD_EXEC] = n << 16 | (rpc.function & 0xffff);
            if first_hs {
                let p = &elem[PAYLOAD_OFF..];
                for i in 0..diag::HS_PARAMS_WORDS {
                    let o = 4 * i;
                    d[diag::HS_PARAMS + i] = if o + 4 <= plen {
                        u32::from_le_bytes([p[o], p[o + 1], p[o + 2], p[o + 3]])
                    } else {
                        0
                    };
                }
            }
        }
        event::OS_ERROR_LOG => {
            d[diag::OS_ERROR_COUNT] = d[diag::OS_ERROR_COUNT].saturating_add(1);
            if d[diag::OS_ERROR_COUNT] == 1 {
                let p = &elem[PAYLOAD_OFF..];
                let w = |o: usize| {
                    if o + 4 <= plen {
                        u32::from_le_bytes([p[o], p[o + 1], p[o + 2], p[o + 3]])
                    } else {
                        0
                    }
                };
                d[diag::OS_ERROR_EXCEPT] = w(0);
                d[diag::OS_ERROR_PREV_XID] = w(4);
                // errString up to its NUL (stock prints it with %s), the bytes present,
                // and at most 64; the rest of the words stay zero.
                let max = plen.saturating_sub(16).min(4 * diag::OS_ERROR_TEXT_WORDS);
                for i in 0..diag::OS_ERROR_TEXT_WORDS {
                    d[diag::OS_ERROR_TEXT + i] = 0;
                }
                let mut i = 0;
                while i < max && p[16 + i] != 0 {
                    d[diag::OS_ERROR_TEXT + i / 4] |= u32::from(p[16 + i]) << (8 * (i % 4));
                    i += 1;
                }
            }
        }
        _ => {}
    }
}

/// Upper bound of the final drain: the status queue holds at most this many messages.
pub(crate) const FINAL_DRAIN_RECORDS: u32 = 64;

/// One event during the INIT_DONE wait; `Some` ends the wait.
fn init_done_event(
    done: &mut R595InitDone,
    rpc: RpcHeader,
    plen: usize,
    elem: &[u8; ELEMENT_BUF_BYTES],
) -> Option<Result<R595InitDone, NvStatus>> {
    match rpc.function {
        event::GSP_INIT_DONE if rpc.sequence == 0 => {
            if rpc.rpc_result != 0 {
                return Some(Err(NvStatus(rpc.rpc_result)));
            }
            // A real reply carries `rpc_init_done_v17_00`; stock reads it unchecked.
            if plen < 1 {
                return Some(Err(NvStatus(0x25))); // NV_ERR_INVALID_DATA
            }
            done.is_d3hot = elem[PAYLOAD_OFF] != 0;
            return Some(Ok(*done));
        }
        event::GSP_LOCKDOWN_NOTICE if plen >= 1 => {
            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
        }
        event::PFM_REQ_HNDLR_STATE_SYNC_CALLBACK => {
            done.pfm_state_sync_events = done.pfm_state_sync_events.saturating_add(1);
        }
        // Host-service requests. Stock `_kgspProcessRpcEvent` logs a failed handler and keeps
        // polling ("soldier on"); on GB202 the generic-bootloader handler itself is the
        // unsupported stub. The HS-binary service (`kgspLoadAndExecuteHsBinary_GA102`) is
        // not implemented here: the request is recorded (attempt-1 candidate) and the wait
        // goes on, so a GSP that depends on it ends in the INIT_DONE timeout with evidence.
        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
            done.load_exec_requests = done.load_exec_requests.saturating_add(1);
            done.last_load_exec = rpc.function;
        }
        event::GSP_POST_NOCAT_RECORD => {
            done.nocat_records_seen = done.nocat_records_seen.saturating_add(1);
        }
        f if is_fatal_event(f) => {
            done.reset_required_events = done.reset_required_events.saturating_add(1);
        }
        _ => done.other_events = done.other_events.saturating_add(1),
    }
    None
}

/// `NV_PFALCON_FALCON_MAILBOX0` of GSP and the LibOS "processor suspended" flag
/// (`INTERRUPT_PROCESSOR_SUSPENDED_VALUE`, `kernel_gsp_tu102.c`).
const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
const PROCESSOR_SUSPENDED: u32 = 0x8000_0000;
/// GSP `NV_PRISCV_RISCV_CPUCTL` and its `HALTED` bit (4:4, ampere `dev_riscv_pri.h`).
const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
const CPUCTL_HALTED: u32 = 1 << 4;

/// A register value that is real data: not all ones (dead bus / surprise removal) and not
/// a PRI error code (`0xbadXXXXX`, the family stock's checked reads flag).
pub const fn valid_reg_read(v: u32) -> bool {
    v != u32::MAX && (v & 0xfff0_0000) != 0xbad0_0000
}

/// Idle-poll budgets (10 µs each) for [`unload_gsp_rm_r595`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595UnloadPolls {
    pub send: u32,
    pub reply: u32,
    pub suspend: u32,
    pub halt: u32,
}

impl R595UnloadPolls {
    /// Reply: `_issueRpcAndWait` grants `defaultus + defaultus / 2` (6 s with the Linux
    /// graphics default); suspend and halt: `GPU_TIMEOUT_DEFAULT` (4 s).
    pub const SILICON: Self = Self {
        send: 100_000,
        reply: 600_000,
        suspend: 400_000,
        halt: 400_000,
    };
}

/// `kgspUnloadRm` (normal unload) for GSP-RM booted by FSP: `UNLOADING_GUEST_DRIVER`
/// (`rpc_unloading_guest_driver_v1F_07` = {bInPMTransition 0, bGc6Entering 0, newLevel 0})
/// sent with `_issueRpcAndWait` (header sequence `sequence`, the RPC counter), wait for
/// its reply (events in between are dropped), `kgspWaitForProcessorSuspend_TU102`
/// (`MAILBOX0 & 0x8000_0000`), then `kgspTeardown_GH100` (`kflcnWaitForHaltRiscv_GA102`:
/// `CPUCTL.HALTED`). Stock logs the RPC failure but still waits; so does this.
/// `halted` reports whether `HALTED` was observed, independent of the RPC outcome: only
/// a halted core lets the caller hand its DMA buffers back.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn unload_gsp_rm_r595<H: SequencerHost>(
    host: &mut H,
    q: &mut GspRpcQueue,
    mem: &mut (impl QueueMem + ?Sized),
    elem: &mut [u8; ELEMENT_BUF_BYTES],
    st: &mut R595Rpc,
    polls: R595UnloadPolls,
) -> R595Unload {
    // bInPMTransition, bGc6Entering, pad, newLevel. `_issueRpcAndWait`: refused without a
    // send once fatal (RESET_REQUIRED), stock result mapping, first matching reply wins.
    let payload = [0u8; 8];
    let rpc_status = issue_rpc_and_wait_r595(
        host,
        q,
        mem,
        elem,
        st,
        func::UNLOADING_GUEST_DRIVER,
        &payload,
        polls.send,
        polls.reply,
    )
    .map(|_| ());
    // An all-ones read is a dead bus or PRI error, never a valid flag.
    let mut suspended = false;
    for _ in 0..polls.suspend.max(1) {
        match host.read32(NV_PGSP_FALCON_MAILBOX0) {
            Ok(v) if valid_reg_read(v) && v & PROCESSOR_SUSPENDED != 0 => {
                suspended = true;
                break;
            }
            Ok(_) => host.delay_us(10),
            Err(_) => break,
        }
    }
    let mut halted = false;
    let mut halt_status = Err(NV_ERR_TIMEOUT);
    for _ in 0..polls.halt.max(1) {
        match host.read32(NV_PGSP_RISCV_CPUCTL) {
            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
                halted = true;
                halt_status = Ok(());
                break;
            }
            Ok(_) => host.delay_us(10),
            Err(e) => {
                halt_status = Err(e);
                break;
            }
        }
    }
    R595Unload {
        // kgspUnloadRm returns the RPC status first, then the teardown status; the
        // suspend wait's result is not part of it.
        status: rpc_status.and(halt_status),
        halted,
        suspended,
    }
}

/// Outcome of [`unload_gsp_rm_r595`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595Unload {
    pub status: Result<(), NvStatus>,
    /// A valid `CPUCTL.HALTED` read was observed: the core no longer runs and DMA may be
    /// released.
    pub halted: bool,
    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
    pub suspended: bool,
}

/// `NV_ERR_GENERIC`, `NV_ERR_RESET_REQUIRED`.
pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xffff);
pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
/// `NV_VGPU_MSG_RESULT_RPC_API_CONTROL_NOT_SUPPORTED` and the VMIOP result range base
/// (`DRF_BASE(NV_VGPU_MSG_RESULT__VMIOP)`).
const RPC_API_CONTROL_NOT_SUPPORTED: u32 = 0xff10_0009;
const VMIOP_RESULT_BASE: u32 = 0xff00_0000;

/// `_issueRpcAndWait`'s reply mapping: success, the API-control "not supported" result
/// as-is, NV status codes below the VMIOP range as-is, every VMIOP result as generic.
pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
    if r == 0 {
        Ok(())
    } else if r == RPC_API_CONTROL_NOT_SUPPORTED || r < VMIOP_RESULT_BASE {
        Err(NvStatus(r))
    } else {
        Err(NV_ERR_GENERIC)
    }
}

/// `_issueRpcAndWait`'s send mapping: an exhausted `BUSY_RETRY` becomes generic.
pub fn map_send_error(e: NvStatus) -> NvStatus {
    if e == super::gsp_msgq::status::BUSY_RETRY {
        NV_ERR_GENERIC
    } else {
        e
    }
}

/// Events after which stock sets `bFatalError` and sends no further RPC
/// (`_kgspRpcGspEventPmuHalted`, `_kgspRpcGspForcedDriverShutdown`).
pub const fn is_fatal_event(function: u32) -> bool {
    function == event::PMU_HALTED || function == event::FORCED_DRIVER_SHUTDOWN
}

/// Synchronous-RPC state of one GSP-RM instance: `pRpc->sequence` and `bFatalError`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R595Rpc {
    pub sequence: u32,
    pub fatal: bool,
}

/// `_issueRpcAndWait`: refuse when fatal (`_kgspRpcSanityCheck` → `RESET_REQUIRED`), send
/// with the next counted sequence, wait for the reply with that function and sequence
/// (fatal events end the wait), bounded final drain, stock result mapping. On success the
/// reply payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`; returns `len`.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn issue_rpc_and_wait_r595<H: SequencerHost>(
    host: &mut H,
    q: &mut GspRpcQueue,
    mem: &mut (impl QueueMem + ?Sized),
    elem: &mut [u8; ELEMENT_BUF_BYTES],
    st: &mut R595Rpc,
    function: u32,
    payload: &[u8],
    send_polls: u32,
    reply_polls: u32,
) -> Result<usize, NvStatus> {
    if st.fatal {
        return Err(NV_ERR_RESET_REQUIRED);
    }
    let seq = st.sequence;
    st.sequence = st.sequence.wrapping_add(1);
    send_rpc_r595(host, q, mem, elem, function, payload, seq, send_polls)
        .map_err(map_send_error)?;
    wait_reply_r595(host, q, mem, elem, st, function, seq, reply_polls)
}

/// `_issueRpcAndWaitLarge` with `bBidirectional` (`_issueRpcLarge`): `payload` goes out as
/// one record or, when larger than one RPC, as a first record plus `CONTINUATION_RECORD`s,
/// every record taking a counted sequence. The reply comes back the same way: the record
/// for `(function, first sequence)`, then one `CONTINUATION_RECORD` per extra request
/// record at the following sequences; their payloads are concatenated into `rx_out`.
/// Returns the reply byte count (at most `rx_out.len()`).
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn issue_rpc_and_wait_large_r595<H: SequencerHost>(
    host: &mut H,
    q: &mut GspRpcQueue,
    mem: &mut (impl QueueMem + ?Sized),
    elem: &mut [u8; ELEMENT_BUF_BYTES],
    st: &mut R595Rpc,
    function: u32,
    payload: &[u8],
    rx_out: &mut [u8],
    send_polls: u32,
    reply_polls: u32,
) -> Result<usize, NvStatus> {
    if st.fatal {
        return Err(NV_ERR_RESET_REQUIRED);
    }
    let chunk = MAX_RPC_BYTES - RPC_HEADER_BYTES;
    let first = st.sequence;
    let mut records = 0u32;
    let mut f = function;
    let mut off = 0usize;
    loop {
        // An empty payload is still one record.
        let end = (off + chunk).min(payload.len());
        let seq = st.sequence;
        st.sequence = st.sequence.wrapping_add(1);
        send_rpc_r595(host, q, mem, elem, f, &payload[off..end], seq, send_polls)
            .map_err(map_send_error)?;
        records += 1;
        f = func::CONTINUATION_RECORD;
        off = end;
        if off >= payload.len() {
            break;
        }
    }
    // Reply: the first record, then — after a fragmented request — continuation records
    // while transaction bytes remain (`remainingSize` counts the original request bytes,
    // independent of how much `rx_out` can hold). Per-record results are not evaluated;
    // the status is the last received header's, mapped without the API-control exception.
    let mut got = 0usize;
    let (plen, mut last_result) =
        wait_reply_raw_r595(host, q, mem, elem, st, function, first, reply_polls)?;
    let take = |elem: &[u8; ELEMENT_BUF_BYTES], plen: usize, got: &mut usize, rx: &mut [u8]| {
        let n = plen.min(rx.len() - *got);
        copy_bytes_novec(&mut rx[*got..*got + n], &elem[PAYLOAD_OFF..PAYLOAD_OFF + n]);
        *got += n;
    };
    take(elem, plen, &mut got, rx_out);
    let mut remaining = payload.len().saturating_sub(plen);
    let mut left = records - 1;
    let mut seq = first.wrapping_add(1);
    while remaining > 0 && left > 0 {
        let (plen, result) = wait_reply_raw_r595(
            host,
            q,
            mem,
            elem,
            st,
            func::CONTINUATION_RECORD,
            seq,
            reply_polls,
        )?;
        let plen = plen.min(remaining);
        if plen == 0 {
            return Err(NvStatus(0x25)); // no progress: NV_ERR_INVALID_DATA
        }
        take(elem, plen, &mut got, rx_out);
        remaining -= plen;
        last_result = result;
        left -= 1;
        seq = seq.wrapping_add(1);
    }
    if last_result != 0 {
        return Err(if last_result < VMIOP_RESULT_BASE {
            NvStatus(last_result)
        } else {
            NV_ERR_GENERIC
        });
    }
    Ok(got)
}

/// `rpcRecvPoll(function, sequence)`: the shared wait of the synchronous RPCs (fatal events
/// end it, bounded final drain, stock result mapping). The payload is left in `elem`.
#[allow(clippy::too_many_arguments)]
fn wait_reply_r595<H: SequencerHost>(
    host: &mut H,
    q: &mut GspRpcQueue,
    mem: &mut (impl QueueMem + ?Sized),
    elem: &mut [u8; ELEMENT_BUF_BYTES],
    st: &mut R595Rpc,
    function: u32,
    seq: u32,
    reply_polls: u32,
) -> Result<usize, NvStatus> {
    let (plen, result) = wait_reply_raw_r595(host, q, mem, elem, st, function, seq, reply_polls)?;
    map_rpc_result(result)?;
    Ok(plen)
}

/// `rpcRecvPoll(function, sequence)` without evaluating the reply's `rpc_result`:
/// returns the payload length and the raw result.
#[allow(clippy::too_many_arguments)]
fn wait_reply_raw_r595<H: SequencerHost>(
    host: &mut H,
    q: &mut GspRpcQueue,
    mem: &mut (impl QueueMem + ?Sized),
    elem: &mut [u8; ELEMENT_BUF_BYTES],
    st: &mut R595Rpc,
    function: u32,
    seq: u32,
    reply_polls: u32,
) -> Result<(usize, u32), NvStatus> {
    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, reply_polls);
    let mut drain = 0u32;
    let mut expired = false;
    loop {
        match recv_rpc_r595(q, mem, elem)? {
            Some((rpc, plen)) => {
                if rpc.function == function && rpc.sequence == seq {
                    return Ok((plen, rpc.rpc_result));
                }
                if is_fatal_event(rpc.function) {
                    st.fatal = true;
                    return Err(NV_ERR_RESET_REQUIRED);
                }
                if expired {
                    drain += 1;
                    if drain >= FINAL_DRAIN_RECORDS {
                        break;
                    }
                } else {
                    expired = deadline.expired(host);
                }
            }
            None => {
                if expired {
                    break;
                }
                if deadline.expired(host) {
                    expired = true;
                    continue;
                }
                host.delay_us(10);
            }
        }
    }
    Err(NV_ERR_TIMEOUT)
}

/// What may happen to the boot memory after an R595 attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R595Teardown {
    /// Nothing points the device at the buffers (no COT handed to FSP), or GSP is
    /// confirmed halted by a valid `CPUCTL` read: free them.
    Release,
    /// The COT may have been published and the halt is unconfirmed: contain (clear bus
    /// mastering, whatever its result), keep every buffer owned, latch recovery.
    Park,
}

/// The ownership decision `boot_gsp_rm_r595` applies after an attempt. `engine_reset`
/// is a confirmed engine reset (never true on Blackwell: an FSP-started GSP cannot be
/// falcon-reset). A failed bus-master clear does not change the decision.
pub const fn r595_teardown(cot_sent: bool, halted: bool, engine_reset: bool) -> R595Teardown {
    if !cot_sent || halted || engine_reset {
        R595Teardown::Release
    } else {
        R595Teardown::Park
    }
}

/// The architecture-specific part of the boot around the init RPCs.
pub trait R595Bootstrap<H> {
    /// Up to the point where 595 queues the init RPCs: TU10x–AD10x reset into RISC-V,
    /// program the LibOS mailboxes and run Booter Load; GH100+ send the FSP boot commands
    /// and wait for the GSP target mask.
    fn start(&mut self, host: &mut H) -> Result<(), NvStatus>;
    /// After the init RPCs are queued: TU10x–AD10x program `FALCON_OS` and check the
    /// RISC-V core is active; GH100+ wait for lockdown release and check FMC errors.
    fn confirm_running(&mut self, host: &mut H) -> Result<(), NvStatus>;
}

/// Payloads of the two init RPCs (`GspSystemInfo`, packed registry table).
#[derive(Clone, Copy, Debug)]
pub struct R595InitRpcs<'a> {
    pub system_info: &'a [u8],
    pub registry: &'a [u8],
}

/// Steps 3–6, after [`prepare_r595_boot_memory`] and the WPR metadata are in place.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn execute_gsp_boot_r595<H: SequencerHost>(
    host: &mut H,
    bootstrap: &mut impl R595Bootstrap<H>,
    init_rpcs: R595InitRpcs<'_>,
    q: &mut GspRpcQueue,
    mem: &mut (impl QueueMem + ?Sized),
    layout: &SharedQueueLayout,
    elem: &mut [u8; ELEMENT_BUF_BYTES],
    polls: R595Polls,
) -> Result<R595InitDone, NvStatus> {
    let mut step = R595Step::Start;
    execute_gsp_boot_r595_traced(
        host, bootstrap, init_rpcs, q, mem, layout, elem, polls, &mut step,
    )
}

/// Where [`execute_gsp_boot_r595_traced`] was when it returned (the failing step on error).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum R595Step {
    #[default]
    Start = 1,
    SendSystemInfo = 2,
    SendRegistry = 3,
    ConfirmRunning = 4,
    LinkStatusQueue = 5,
    WaitInitDone = 6,
    Done = 7,
}

/// [`execute_gsp_boot_r595`] that also reports the step it reached, so a failure can be
/// attributed without a debugger (attempt-1 analysis).
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn execute_gsp_boot_r595_traced<H: SequencerHost>(
    host: &mut H,
    bootstrap: &mut impl R595Bootstrap<H>,
    init_rpcs: R595InitRpcs<'_>,
    q: &mut GspRpcQueue,
    mem: &mut (impl QueueMem + ?Sized),
    layout: &SharedQueueLayout,
    elem: &mut [u8; ELEMENT_BUF_BYTES],
    polls: R595Polls,
    step: &mut R595Step,
) -> Result<R595InitDone, NvStatus> {
    *step = R595Step::Start;
    bootstrap.start(host)?;
    *step = R595Step::SendSystemInfo;
    // `kgspSendInitRpcs`: both asynchronous, RPC sequence 0.
    send_rpc_r595(
        host,
        q,
        mem,
        elem,
        func::GSP_SET_SYSTEM_INFO,
        init_rpcs.system_info,
        0,
        polls.send,
    )?;
    // `rpcSetRegistry_v17_00`: a table larger than one RPC goes out as
    // `_issueRpcAsyncLarge` (first record + CONTINUATION_RECORDs, counted sequences).
    let mut rpc_sequence = 0u32;
    *step = R595Step::SendRegistry;
    send_rpc_large_r595(
        host,
        q,
        mem,
        elem,
        func::SET_REGISTRY,
        init_rpcs.registry,
        &mut rpc_sequence,
        polls.send,
    )?;
    *step = R595Step::ConfirmRunning;
    bootstrap.confirm_running(host)?;
    *step = R595Step::LinkStatusQueue;
    link_status_queue_r595(host, q, mem, layout, polls.link)?;
    *step = R595Step::WaitInitDone;
    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
    done.next_rpc_sequence = rpc_sequence;
    *step = R595Step::Done;
    Ok(done)
}

/// Words of [`r595_failure_snapshot`].
pub const R595_SNAPSHOT_WORDS: usize = 25;

/// Read-only evidence after a failed R595 boot step, in note order:
/// step, status, MAILBOX0, MAILBOX1, RISCV_CPUCTL, HWCFG2, GSP-FMC error scratch, FSP boot
/// scratch, then the queue element in `elem` (the last one sent or received): element
/// `seqNum`, `elemCount`, RPC `header_version`, `length`, `function`, `rpc_result`
/// (shared TX/RX scratch: it may be the last record sent, or one already consumed), then
/// the queue state: `last_rx_reject`, the four `MsgqEndpoint::pointers`, records received,
/// the last [`RX_HISTORY`] received RPC functions (oldest first), and the unserviced
/// host-service requests (`count << 16 | function`).
/// An unreadable register reads as 0xffff_ffff.
pub fn r595_failure_snapshot<H: SequencerHost>(
    h: &mut H,
    step: R595Step,
    status: NvStatus,
    elem: &[u8; ELEMENT_BUF_BYTES],
    q: &GspRpcQueue,
    gsp_regs_accessible: bool,
) -> [u32; R595_SNAPSHOT_WORDS] {
    use super::gsp_boot_gb20x::{
        GSP_REG_NOT_READ, NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR, NV_PGSP_FALCON_MAILBOX1,
    };
    let mut any = |a: u32| h.read32(a).unwrap_or(u32::MAX);
    let fmc_error = any(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR);
    let fsp_scratch = any(super::gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202);
    let hwcfg2 = any(super::gsp_fsp::NV_PGSP_FALCON_HWCFG2);
    // GSP falcon / RISC-V registers only once FSP released the PRIV target mask.
    let mut rd = |a: u32| {
        if gsp_regs_accessible {
            h.read32(a).unwrap_or(u32::MAX)
        } else {
            GSP_REG_NOT_READ
        }
    };
    let w = |o: usize| u32::from_le_bytes([elem[o], elem[o + 1], elem[o + 2], elem[o + 3]]);
    let ptr = q.msgq.pointers();
    // Ring slot of the i-th oldest of the last RX_HISTORY records.
    let hist = |i: usize| (q.rx_records as usize + i) % RX_HISTORY;
    [
        step as u32,
        status.0,
        rd(NV_PGSP_FALCON_MAILBOX0),
        rd(NV_PGSP_FALCON_MAILBOX1),
        rd(NV_PGSP_RISCV_CPUCTL),
        hwcfg2,
        fmc_error,
        fsp_scratch,
        w(0x24),
        w(0x28),
        w(RPC_OFF),
        w(RPC_OFF + 8),
        w(RPC_OFF + 12),
        w(RPC_OFF + 16),
        q.last_rx_reject,
        ptr[0],
        ptr[1],
        ptr[2],
        ptr[3],
        q.rx_records,
        q.rx_history[hist(0)],
        q.rx_history[hist(1)],
        q.rx_history[hist(2)],
        q.rx_history[hist(3)],
        q.rpc_diag[diag::LOAD_EXEC],
    ]
}

/// Largest RPC (header + payload) one queue message carries: `gspMsgQueueGetMaxRpcSize`
/// = `queueElementSizeMax - queueElementHdrSize`.
pub const MAX_RPC_BYTES: usize = ELEMENT_BUF_BYTES - RPC_OFF;

/// `_issueRpcAsync` / `_issueRpcAsyncLarge`. A payload that fits one message is sent with
/// RPC sequence 0 (`rpcSendMessage(pSequence = NULL)`) and leaves `sequence` alone.
/// Otherwise the first record carries `function` and the first `MAX_RPC_BYTES - header`
/// payload bytes, then `CONTINUATION_RECORD` (71) messages carry the rest; every record
/// takes `*sequence` and increments it (`pRpc->sequence++`).
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn send_rpc_large_r595<H: SequencerHost>(
    host: &mut H,
    q: &mut GspRpcQueue,
    mem: &mut (impl QueueMem + ?Sized),
    elem: &mut [u8; ELEMENT_BUF_BYTES],
    function: u32,
    payload: &[u8],
    sequence: &mut u32,
    polls: u32,
) -> Result<(), NvStatus> {
    let chunk = MAX_RPC_BYTES - RPC_HEADER_BYTES;
    if payload.len() <= chunk {
        return send_rpc_r595(host, q, mem, elem, function, payload, 0, polls);
    }
    let mut f = function;
    for part in payload.chunks(chunk) {
        // `_kgspRpcSendMessage` takes `pRpc->sequence++` before it sends, so a failed
        // record still consumes its sequence.
        let seq = *sequence;
        *sequence = sequence.wrapping_add(1);
        send_rpc_r595(host, q, mem, elem, f, part, seq, polls)?;
        f = func::CONTINUATION_RECORD;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
