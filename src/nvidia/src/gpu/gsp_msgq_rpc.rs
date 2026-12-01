//! GSP-RM RPC and boot over the shared-memory `msgq` queues ([`super::gsp_msgq`]) with the
//! legacy `GSP_MSG_QUEUE_ELEMENT` framing (R580, R595).
//!
//! Follows NVIDIA's CPU-RM (580.178.04 / 595.99.02):
//! - `_kgspRpcSendMessage`: a synchronous RPC's header carries `pRpc->sequence++`, an
//!   asynchronous one carries `0`; after `GspMsgQueueSendCommand` the doorbell
//!   `NV_PGSP_QUEUE_HEAD(queueIdx)` is written with `0`.
//! - `_issueRpcLarge`: a message larger than `maxRpcSize` (`queueElementSizeMax -
//!   queueElementHdrSize`) is split into `CONTINUATION_RECORD`s, each with its own sequence;
//!   the reply is awaited on the first sequence.
//! - Events that arrive while waiting are handled in line (`rpcRecvPoll` /
//!   `_kgspProcessRpcEvent`), per [`classify_gsp_event`].
//! - Boot (Turing/GA100 order): queue the initial async RPCs, program the libos argument
//!   address, start GSP, link the status queue once GSP has created it (`GspStatusQueueInit`),
//!   then wait for `GSP_INIT_DONE` (RPC sequence 0).
use super::gsp_boot::{bootstrap_riscv_os_early, GspBootstrapClass, GspRiscvBootstrapArgs};
use super::gsp_msgq::{
    GspMsgQueue, QueueMemory, GSP_QUEUE_ELEMENT_SIZE_MAX, NV_ERR_BUSY_RETRY, NV_ERR_INVALID_DATA,
};
use super::gsp_rpc::{
    event, func, rpc_version_from_vgx, ContinuationSplitter, GspAbiVersion, GspPostNocatRecord,
    GspStaticInfoHandles, GuestDriverInfo, RpcHeader, GSP_STATIC_INFO_BYTES_580,
    GSP_STATIC_INFO_BYTES_595, MSG_ELEM_HEADER_BYTES, NV_PGSP_QUEUE_HEAD_0, RPC_HEADER_BYTES,
    VGX_MIN_SUPPORTED,
};
use super::gsp_sequencer::SequencerHost;
use super::gsp_transport::{
    classify_gsp_event, dispatch_sequencer_event, GspBootConfig, GspBootPlan, GspEventAction,
    GspEventStats, InitDoneSummary, NV_ERR_RESET_REQUIRED,
};
use nv_rs_abi::NvStatus;

/// `pRpc->maxRpcSize`: the largest RPC (header + payload) one queue message carries.
pub const GSP_MSGQ_MAX_RPC_BYTES: usize = GSP_QUEUE_ELEMENT_SIZE_MAX - MSG_ELEM_HEADER_BYTES;
/// Scratch needed to stage one message (up to 16 elements).
pub const GSP_MSGQ_SCRATCH_BYTES: usize = GSP_QUEUE_ELEMENT_SIZE_MAX;
/// Payload offset of a received message in the scratch buffer.
pub const GSP_MSGQ_PAYLOAD_OFFSET: usize = MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES;
/// `NV_ERR_TIMEOUT`.
pub const NV_ERR_TIMEOUT: NvStatus = NvStatus(0x65);

/// Polls of 10 us while the command queue is full (`GspMsgQueueSendCommand` waits 1 s).
const SEND_BUSY_POLLS: u32 = 100_000;
/// Polls of 10 us for GSP to create its status queue (`GspStatusQueueInit`: 4 s).
const STATUS_QUEUE_LINK_POLLS: u32 = 400_000;

/// Byte copy that does not lower to `memcpy` (kernel module gate).
fn copy_bytes(dst: &mut [u8], src: &[u8]) {
    for (d, &s) in dst.iter_mut().zip(src.iter()) {
        *d = core::hint::black_box(s);
    }
}

/// Everything a host needs for the msgq transport: BAR0 registers, sequencer callbacks and
/// the shared queue buffer.
pub trait MsgqHost: SequencerHost + QueueMemory {}
impl<T: SequencerHost + QueueMemory> MsgqHost for T {}

/// CPU-RM's RPC state for one GPU (`OBJRPC` + its `MESSAGE_QUEUE_INFO`).
#[derive(Clone, Copy, Debug)]
pub struct GspRpcChannel {
    pub queue: GspMsgQueue,
    pub abi: GspAbiVersion,
    /// `pRpc->sequence`: the next synchronous RPC's header sequence.
    pub rpc_sequence: u32,
    pub stats: GspEventStats,
    /// Set by a fatal event; every later RPC fails with `NV_ERR_RESET_REQUIRED`.
    pub fatal: bool,
    pub max_poll_iters: u32,
}

impl GspRpcChannel {
    /// Only the legacy framing runs over this transport.
    pub const fn new(
        mut queue: GspMsgQueue,
        abi: GspAbiVersion,
        max_poll_iters: u32,
    ) -> Result<Self, NvStatus> {
        if abi.uses_mctp() {
            return Err(NvStatus::NOT_SUPPORTED);
        }
        queue.rx_seq_before_release = matches!(abi, GspAbiVersion::R595);
        Ok(Self {
            queue,
            abi,
            rpc_sequence: 0,
            stats: GspEventStats {
                sequencer_cmds_executed: 0,
                nocat_records_seen: 0,
                last_nocat: None,
            },
            fatal: false,
            max_poll_iters,
        })
    }

    /// Re-initialises every field except `queue` in place (for a channel in kernel heap
    /// memory; see [`GspMsgQueue::init_in_place`] for the queue).
    pub fn reset_in_place(
        &mut self,
        abi: GspAbiVersion,
        max_poll_iters: u32,
    ) -> Result<(), NvStatus> {
        if abi.uses_mctp() {
            return Err(NvStatus::NOT_SUPPORTED);
        }
        self.abi = abi;
        self.rpc_sequence = 0;
        self.stats.sequencer_cmds_executed = 0;
        self.stats.nocat_records_seen = 0;
        self.stats.last_nocat = None;
        self.fatal = false;
        self.max_poll_iters = max_poll_iters;
        self.queue.rx_seq_before_release = abi == GspAbiVersion::R595;
        Ok(())
    }

    /// `_kgspRpcSendMessage`: one queue message, then the doorbell.
    fn send_message<H: MsgqHost>(
        &mut self,
        host: &mut H,
        scratch: &mut [u8],
        hdr: &RpcHeader,
        payload: &[u8],
    ) -> Result<(), NvStatus> {
        if self.fatal {
            return Err(NV_ERR_RESET_REQUIRED);
        }
        let mut polls = 0u32;
        loop {
            match self.queue.send(host, scratch, hdr, payload) {
                Ok(_) => break,
                Err(s) if s == NV_ERR_BUSY_RETRY && polls < SEND_BUSY_POLLS => {
                    polls += 1;
                    host.delay_us(10);
                }
                Err(s) => return Err(s),
            }
        }
        host.write32(NV_PGSP_QUEUE_HEAD_0, 0)
    }

    /// Sends `function` + `payload` without waiting for a reply (`_issueRpcAsync`, header
    /// sequence 0). A payload that does not fit one message goes out as
    /// `_issueRpcLarge(bWait = false)`, which numbers its records.
    pub fn send_async<H: MsgqHost>(
        &mut self,
        host: &mut H,
        scratch: &mut [u8],
        function: u32,
        payload: &[u8],
    ) -> Result<(), NvStatus> {
        if RPC_HEADER_BYTES + payload.len() <= GSP_MSGQ_MAX_RPC_BYTES {
            let hdr = RpcHeader::request(function, payload.len() as u32, 0, 0);
            return self.send_message(host, scratch, &hdr, payload);
        }
        self.send_large(host, scratch, function, payload)
            .map(|_| ())
    }

    /// `rpcRecvPoll(expectedFunc, expectedSequence)`: waits for that reply. Events are handled
    /// in line; any other message (e.g. a late reply to an RPC that already timed out) is
    /// ignored, as `_kgspProcessRpcEvent` logs and drops it. The reply stays in `scratch`.
    fn wait_reply<H: MsgqHost>(
        &mut self,
        host: &mut H,
        scratch: &mut [u8],
        function: u32,
        sequence: u32,
    ) -> Result<(RpcHeader, usize), NvStatus> {
        for _ in 0..self.max_poll_iters.max(1) {
            match self.receive(host, scratch)? {
                Some((rpc, plen)) => {
                    if rpc.function == function && rpc.sequence == sequence {
                        return Ok((rpc, plen));
                    }
                    if rpc.function >= event::FIRST_EVENT {
                        let p = GSP_MSGQ_PAYLOAD_OFFSET;
                        self.handle_event(host, &rpc, &scratch[p..p + plen])?;
                    }
                }
                None => host.delay_us(10),
            }
        }
        Err(NV_ERR_TIMEOUT)
    }

    /// `_issueRpcLarge`: sends the primary message and any `CONTINUATION_RECORD`s, each with
    /// the next `pRpc->sequence`, which is consumed before each send attempt (as
    /// `_kgspRpcSendMessage` does), so a failed send never lets a later RPC reuse a number.
    /// Returns the first sequence (the one the reply carries) and the number of messages sent.
    pub fn send_large<H: MsgqHost>(
        &mut self,
        host: &mut H,
        scratch: &mut [u8],
        function: u32,
        payload: &[u8],
    ) -> Result<(u32, u32), NvStatus> {
        let first = self.rpc_sequence;
        let mut splitter =
            ContinuationSplitter::new(function, payload, first, 0, GSP_MSGQ_MAX_RPC_BYTES)
                .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
        let mut sent = 0u32;
        while let Some((hdr, chunk)) = splitter.next_chunk() {
            self.rpc_sequence = hdr.sequence.wrapping_add(1);
            self.send_message(host, scratch, &hdr, chunk)?;
            sent += 1;
        }
        Ok((first, sent))
    }

    /// `GspMsgQueueReceiveStatus`: the next message, with its payload at
    /// [`GSP_MSGQ_PAYLOAD_OFFSET`] in `scratch`.
    pub fn receive<H: MsgqHost>(
        &mut self,
        host: &mut H,
        scratch: &mut [u8],
    ) -> Result<Option<(RpcHeader, usize)>, NvStatus> {
        Ok(self
            .queue
            .receive(host, scratch)?
            .map(|m| (m.rpc, m.payload_len)))
    }

    /// Handles one inbound event per [`classify_gsp_event`].
    fn handle_event<H: MsgqHost>(
        &mut self,
        host: &mut H,
        rpc: &RpcHeader,
        payload: &[u8],
    ) -> Result<(), NvStatus> {
        match classify_gsp_event(self.abi, rpc.function) {
            GspEventAction::RunSequencer => {
                let ran = dispatch_sequencer_event(host, rpc, payload)?;
                self.stats.sequencer_cmds_executed =
                    self.stats.sequencer_cmds_executed.saturating_add(ran);
            }
            GspEventAction::NocatRecord => {
                if let Ok(rec) = GspPostNocatRecord::decode(payload) {
                    self.stats.last_nocat = Some(rec);
                }
                self.stats.nocat_records_seen = self.stats.nocat_records_seen.saturating_add(1);
            }
            GspEventAction::Fatal(status) => {
                self.fatal = true;
                return Err(status);
            }
            GspEventAction::InitDone | GspEventAction::Ignore => {}
        }
        Ok(())
    }

    /// Processes every message already waiting (events in line, stale replies dropped), so a
    /// fatal event that arrived while idle stops the next RPC before it is sent.
    pub fn drain_events<H: MsgqHost>(
        &mut self,
        host: &mut H,
        scratch: &mut [u8],
    ) -> Result<(), NvStatus> {
        while let Some((rpc, plen)) = self.receive(host, scratch)? {
            if rpc.function >= event::FIRST_EVENT {
                let p = GSP_MSGQ_PAYLOAD_OFFSET;
                self.handle_event(host, &rpc, &scratch[p..p + plen])?;
            }
        }
        Ok(())
    }

    /// `_issueRpcAndWait` / `_issueRpcLarge(bWait = true)`: sends `function` + `tx_payload` and
    /// reassembles the reply (primary + `CONTINUATION_RECORD`s from the first sequence) into
    /// `rx_out`, handling events that arrive meanwhile. Returns the reply's `rpc_result` and the
    /// number of payload bytes received.
    #[allow(clippy::too_many_arguments)]
    pub fn call<H: MsgqHost>(
        &mut self,
        host: &mut H,
        scratch: &mut [u8],
        function: u32,
        tx_payload: &[u8],
        rx_out: &mut [u8],
        expected_rx_len: usize,
    ) -> Result<(NvStatus, usize), NvStatus> {
        self.call_full(host, scratch, function, tx_payload, rx_out, expected_rx_len)
            .map(|(hdr, got)| (NvStatus(hdr.rpc_result), got))
    }

    /// [`Self::call`], returning the primary reply's whole RPC header (for callers that look
    /// at `rpc_result_private`, such as `SET_GUEST_SYSTEM_INFO`).
    #[allow(clippy::too_many_arguments)]
    pub fn call_full<H: MsgqHost>(
        &mut self,
        host: &mut H,
        scratch: &mut [u8],
        function: u32,
        tx_payload: &[u8],
        rx_out: &mut [u8],
        expected_rx_len: usize,
    ) -> Result<(RpcHeader, usize), NvStatus> {
        if self.fatal {
            return Err(NV_ERR_RESET_REQUIRED);
        }
        self.drain_events(host, scratch)?;
        // `_issueRpcAndWait`: a send that gives up on a full queue reports NV_ERR_GENERIC, not
        // BUSY_RETRY (which NVIDIA found turns stuck queues into app hangs).
        let (first, sent) = self
            .send_large(host, scratch, function, tx_payload)
            .map_err(|e| {
                if e == NV_ERR_BUSY_RETRY {
                    NV_ERR_GENERIC
                } else {
                    e
                }
            })?;
        let cap = expected_rx_len.min(rx_out.len());
        let p = GSP_MSGQ_PAYLOAD_OFFSET;
        // The primary reply carries the first sequence.
        let (reply, plen) = self.wait_reply(host, scratch, function, first)?;
        let mut got = plen.min(cap);
        copy_bytes(&mut rx_out[..got], &scratch[p..p + got]);
        // A request that went out in several records gets its reply back the same way
        // (`_issueRpcLarge`, bidirectional with recordCount > 0): one CONTINUATION_RECORD per
        // extra request record, on the following sequences, until the buffer is full.
        let mut seq = first;
        let mut records = sent.saturating_sub(1);
        while records > 0 && got < cap {
            seq = seq.wrapping_add(1);
            let (_, plen) = self.wait_reply(host, scratch, func::CONTINUATION_RECORD, seq)?;
            let take = plen.min(cap - got);
            copy_bytes(&mut rx_out[got..got + take], &scratch[p..p + take]);
            got += take;
            records -= 1;
        }
        Ok((reply, got))
    }

    /// `kgspWaitForRmInitDone`: waits for `GSP_INIT_DONE` with RPC sequence 0
    /// (`rpcRecvPoll(INIT_DONE, 0)` in 580 and 595), handling boot events. For R595 the
    /// payload's `bIsD3Hot` is reported.
    pub fn wait_init_done<H: MsgqHost>(
        &mut self,
        host: &mut H,
        scratch: &mut [u8],
    ) -> Result<InitDoneSummary, NvStatus> {
        for _ in 0..self.max_poll_iters.max(1) {
            let Some((rpc, plen)) = self.receive(host, scratch)? else {
                host.delay_us(10);
                continue;
            };
            let p = GSP_MSGQ_PAYLOAD_OFFSET;
            if rpc.function == event::GSP_INIT_DONE {
                if rpc.sequence != 0 {
                    continue;
                }
                if rpc.rpc_result != 0 {
                    return Err(NvStatus(rpc.rpc_result));
                }
                let d3_hot = if self.abi == GspAbiVersion::R595 {
                    if plen < 1 {
                        return Err(NvStatus::INVALID_ARGUMENT);
                    }
                    Some(scratch[p] != 0)
                } else {
                    None
                };
                return Ok(InitDoneSummary {
                    sequencer_cmds_executed: self.stats.sequencer_cmds_executed,
                    nocat_records_seen: self.stats.nocat_records_seen,
                    last_nocat: self.stats.last_nocat,
                    d3_hot,
                });
            }
            if rpc.function >= event::FIRST_EVENT {
                self.handle_event(host, &rpc, &scratch[p..p + plen])?;
            }
        }
        Err(NV_ERR_TIMEOUT)
    }
}

/// `NV_ERR_GENERIC`.
pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xFFFF);

/// `_issueRpcAndWait`'s view of a reply's `rpc_result`: values in the VMIOP range
/// (at or above `DRF_BASE(NV_VGPU_MSG_RESULT__VMIOP)` = `0xFF000000`) other than
/// `RPC_API_CONTROL_NOT_SUPPORTED` (`0xFF100009`) become `NV_ERR_GENERIC`; anything below is
/// an `NV_STATUS`.
pub fn rpc_result_status(rpc_result: u32) -> NvStatus {
    const VMIOP_BASE: u32 = 0xFF00_0000;
    const RPC_API_CONTROL_NOT_SUPPORTED: u32 = 0xFF10_0009;
    if rpc_result < VMIOP_BASE || rpc_result == RPC_API_CONTROL_NOT_SUPPORTED {
        NvStatus(rpc_result)
    } else {
        NV_ERR_GENERIC
    }
}

/// The init RPCs after `GSP_INIT_DONE` for a physical GPU (`kgspInitRm`, 580 and 595):
/// - `SET_GUEST_SYSTEM_INFO` (`RmRpcSetGuestSystemInfo`): the release's VGX version and driver
///   strings. If GSP-RM answers with a private error and a different VGX version that is at
///   least `NV_VGPU_GRIDSW_VERSION_MIN_SUPPORTED_INTERNAL`, the reply buffer is sent back as is,
///   as NVIDIA does. NVIDIA would then switch its RPC encoders to the negotiated version
///   (`rpcSetIpVersion`); nvdriver only has the release's encoders, so a negotiated version
///   other than the release's is refused with `NOT_SUPPORTED`.
/// - `SET_GUEST_SYSTEM_INFO_EXT` is vGPU-only (`GPU_GET_VGPU_RPC` is NULL on a physical GPU)
///   and is not sent.
/// - `GET_GSP_STATIC_INFO` (`rpcGetGspStaticInfo_v14_00`): a full-size `GspStaticConfigInfo`
///   request and reply. Its internal RM handles are returned.
///
/// Not reproduced: the three `LOG` RPCs NVIDIA sends when the host VGX version is too old.
///
/// `tx` and `rx` are staging buffers of at least `GSP_STATIC_INFO_BYTES_580` bytes.
pub fn complete_gsp_boot<H: MsgqHost>(
    channel: &mut GspRpcChannel,
    host: &mut H,
    scratch: &mut [u8],
    tx: &mut [u8],
    rx: &mut [u8],
) -> Result<GspStaticInfoHandles, NvStatus> {
    let info = GuestDriverInfo::for_abi(channel.abi).ok_or(NvStatus::NOT_SUPPORTED)?;
    let n = info
        .encode_system_info(info.vgx, tx)
        .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
    if rx.len() < n {
        return Err(NvStatus::INVALID_ARGUMENT);
    }
    let (hdr, got) =
        channel.call_full(host, scratch, func::SET_GUEST_SYSTEM_INFO, &tx[..n], rx, n)?;
    let mut status = rpc_result_status(hdr.rpc_result);
    // The version GSP-RM settled on: the reply's, which echoes the request's on success.
    let mut negotiated = info.vgx;
    if got >= 8 {
        negotiated = (rd_u32(rx, 0), rd_u32(rx, 4));
    }
    if status == NvStatus::OK && hdr.rpc_result_private != 0 {
        status = NvStatus(hdr.rpc_result_private);
        if got >= 8
            && negotiated != info.vgx
            && rpc_version_from_vgx(negotiated.0, negotiated.1)
                >= rpc_version_from_vgx(VGX_MIN_SUPPORTED.0, VGX_MIN_SUPPORTED.1)
        {
            // "Retrying with the VGX version requested by the host": the same message buffer,
            // now holding the reply, goes out again.
            // Its length is the reply's (the header now holds the reply's `length`); bytes the
            // reply did not cover keep the request's contents, as in NVIDIA's shared buffer.
            copy_bytes(&mut tx[..got], &rx[..got]);
            let (hdr, got2) = channel.call_full(
                host,
                scratch,
                func::SET_GUEST_SYSTEM_INFO,
                &tx[..got],
                rx,
                n,
            )?;
            // Only the retry's transport status counts; the private result is not rechecked.
            status = rpc_result_status(hdr.rpc_result);
            if got2 >= 8 {
                negotiated = (rd_u32(rx, 0), rd_u32(rx, 4));
            }
        }
    }
    if status != NvStatus::OK {
        return Err(status);
    }
    if negotiated != info.vgx {
        return Err(NvStatus::NOT_SUPPORTED);
    }

    let len = match channel.abi {
        GspAbiVersion::R595 => GSP_STATIC_INFO_BYTES_595,
        _ => GSP_STATIC_INFO_BYTES_580,
    };
    if tx.len() < len || rx.len() < len {
        return Err(NvStatus::INVALID_ARGUMENT);
    }
    for b in tx[..len].iter_mut() {
        *b = core::hint::black_box(0);
    }
    let (hdr, got) = channel.call_full(
        host,
        scratch,
        func::GET_GSP_STATIC_INFO,
        &tx[..len],
        rx,
        len,
    )?;
    let status = rpc_result_status(hdr.rpc_result);
    if status != NvStatus::OK {
        return Err(status);
    }
    if got < len {
        return Err(NV_ERR_INVALID_DATA);
    }
    GspStaticInfoHandles::decode_for(channel.abi, &rx[..len]).map_err(|_| NV_ERR_INVALID_DATA)
}

fn rd_u32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

/// Boots GSP-RM over the shared-memory queues. The caller has already:
/// - initialised `channel.queue` on the shared buffer ([`GspMsgQueue::init`]);
/// - written the libos boot arguments, whose `RMARGS` → `GSP_ARGUMENTS_CACHED` carries the
///   queue location ([`super::gsp_libos::GspBootArgsLayout::write`]), at `libos_args_pa`.
///
/// Sends `GSP_SET_SYSTEM_INFO` and `SET_REGISTRY` asynchronously before GSP starts (NVIDIA
/// "stuffs them into the message queue before the GSP is booted"), starts GSP with the libos
/// argument address in `NV_PGSP_FALCON_MAILBOX0/1`, links the status queue once GSP has
/// created it, and waits for `GSP_INIT_DONE`. Returns its `bIsD3Hot` (R595); the event
/// counters are in `channel.stats`.
#[allow(clippy::too_many_arguments)]
pub fn execute_gsp_boot_msgq<H: MsgqHost>(
    host: &mut H,
    plan: GspBootPlan,
    cfg: &GspBootConfig,
    libos_args_pa: u64,
    channel: &mut GspRpcChannel,
    scratch: &mut [u8],
    system_info: &[u8],
    registry: &[u8],
) -> Result<Option<bool>, NvStatus> {
    if plan.abi != channel.abi || plan.abi.uses_mctp() {
        return Err(NvStatus::INVALID_ARGUMENT);
    }
    if scratch.len() < GSP_MSGQ_SCRATCH_BYTES {
        return Err(NvStatus::INVALID_ARGUMENT);
    }
    channel.send_async(
        host,
        scratch,
        super::gsp_rpc::func::GSP_SET_SYSTEM_INFO,
        system_info,
    )?;
    channel.send_async(host, scratch, super::gsp_rpc::func::SET_REGISTRY, registry)?;

    let class = GspBootstrapClass::from_fw_family(plan.fw_family).ok_or(NvStatus::NOT_SUPPORTED)?;
    let bootloader = super::gsp_ucode::bootloader_for(plan.fw_family);
    bootstrap_riscv_os_early(
        host,
        &GspRiscvBootstrapArgs {
            class,
            wpr_meta_dma: cfg.wpr_meta_dma,
            libos_args_dma: libos_args_pa,
            bootloader_dma: cfg.bootloader_dma,
            bootloader_code_offset: bootloader.map_or(0, |u| u.code_offset),
            bootloader_data_offset: bootloader.map_or(0, |u| u.data_offset),
            bootloader_manifest_offset: bootloader.map_or(0, |u| u.manifest_offset),
            os_version: 0,
            cc_scratch_val: 0,
        },
    )?;

    // GspStatusQueueInit: GSP creates its TX (status) queue during init; retry the link for
    // up to 4 s (its silicon timeout). NVIDIA also runs kgspHealthCheck while waiting, which
    // is not ported.
    let mut linked = false;
    for _ in 0..STATUS_QUEUE_LINK_POLLS {
        if channel.queue.link_status_queue(host).is_ok() {
            linked = true;
            break;
        }
        host.delay_us(10);
    }
    if !linked {
        return Err(NV_ERR_TIMEOUT);
    }
    Ok(channel.wait_init_done(host, scratch)?.d3_hot)
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::gpu::chip_arch::profile_for;
    use crate::gpu::gsp_boot::{GspFirmwareChipFamily, GspRadix3Layout};
    use crate::gpu::gsp_msgq::{
        GspQueueLayout, MsgqEndpoint, GSP_QUEUE_ELEMENT_ALIGN, GSP_QUEUE_HEADER_ALIGN,
        MSGQ_FLAGS_SWAP_RX,
    };
    use crate::gpu::gsp_rpc::func;
    use crate::gpu::registers::RegisterIo;
    use std::collections::BTreeMap;
    use std::vec;
    use std::vec::Vec;

    type Responder = fn(&mut Gsp, &mut Vec<u8>, RpcHeader, &[u8]);

    /// The simulated GSP-RM: its own msgq endpoint over the same buffer.
    struct Gsp {
        q: GspMsgQueue,
        seen: Vec<(u32, u32)>, // (function, header sequence)
    }

    struct Host {
        mem: Vec<u8>,
        regs: BTreeMap<u32, u32>,
        doorbells: u32,
        gsp: Gsp,
        responder: Option<Responder>,
    }

    struct Buf<'a>(&'a mut Vec<u8>);
    impl QueueMemory for Buf<'_> {
        fn read(&mut self, offset: usize, out: &mut [u8]) -> Result<(), NvStatus> {
            out.copy_from_slice(&self.0[offset..offset + out.len()]);
            Ok(())
        }
        fn write(&mut self, offset: usize, data: &[u8]) -> Result<(), NvStatus> {
            self.0[offset..offset + data.len()].copy_from_slice(data);
            Ok(())
        }
    }

    impl QueueMemory for Host {
        fn read(&mut self, offset: usize, out: &mut [u8]) -> Result<(), NvStatus> {
            Buf(&mut self.mem).read(offset, out)
        }
        fn write(&mut self, offset: usize, data: &[u8]) -> Result<(), NvStatus> {
            Buf(&mut self.mem).write(offset, data)
        }
    }

    impl RegisterIo for Host {
        fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
            Ok(*self.regs.get(&offset).unwrap_or(&0))
        }
        fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
            self.regs.insert(offset, value);
            if offset == NV_PGSP_QUEUE_HEAD_0 {
                assert_eq!(
                    value, 0,
                    "the queue head register is a doorbell written with 0"
                );
                self.doorbells += 1;
                self.service();
            }
            Ok(())
        }
    }

    impl SequencerHost for Host {
        fn delay_us(&mut self, _us: u32) {}
        fn store_reg(&mut self, _index: u32, _value: u32) -> Result<(), NvStatus> {
            Ok(())
        }
        fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
            Ok(())
        }
    }

    impl Host {
        /// GSP reads every command once its status queue exists.
        fn service(&mut self) {
            if !self.gsp.q.endpoint.rx_linked() {
                return;
            }
            let mut s = vec![0u8; GSP_MSGQ_SCRATCH_BYTES];
            while let Some(m) = self.gsp.q.receive(&mut Buf(&mut self.mem), &mut s).unwrap() {
                self.gsp.seen.push((m.rpc.function, m.rpc.sequence));
                let p = GSP_MSGQ_PAYLOAD_OFFSET;
                let payload = s[p..p + m.payload_len].to_vec();
                if let Some(r) = self.responder {
                    r(&mut self.gsp, &mut self.mem, m.rpc, &payload);
                }
            }
        }

        /// GSP-RM init: create the status queue, link the command queue, process what was
        /// queued, then post `events`.
        fn gsp_boot(&mut self, layout: &GspQueueLayout, events: &[(u32, u32, &[u8])]) {
            let mut ep = MsgqEndpoint::new(
                layout.statq_offset,
                layout.statq_bytes,
                layout.cmdq_offset,
                layout.cmdq_bytes,
            );
            ep.tx_create(
                &mut Buf(&mut self.mem),
                0x1000,
                GSP_QUEUE_HEADER_ALIGN,
                GSP_QUEUE_ELEMENT_ALIGN,
                MSGQ_FLAGS_SWAP_RX,
            )
            .unwrap();
            ep.rx_link(&mut Buf(&mut self.mem), 0x1000).unwrap();
            self.gsp.q.endpoint = ep;
            self.service();
            for &(f, seq, payload) in events {
                gsp_send(&mut self.gsp, &mut self.mem, f, seq, payload);
            }
        }
    }

    fn gsp_send(gsp: &mut Gsp, mem: &mut Vec<u8>, function: u32, seq: u32, payload: &[u8]) {
        let mut s = vec![0u8; GSP_MSGQ_SCRATCH_BYTES];
        let mut hdr = RpcHeader::request(function, payload.len() as u32, seq, 0);
        hdr.rpc_result = 0;
        hdr.rpc_result_private = 0;
        gsp.q.send(&mut Buf(mem), &mut s, &hdr, payload).unwrap();
    }

    fn setup(abi: GspAbiVersion) -> (Host, GspQueueLayout, GspRpcChannel) {
        let layout = GspQueueLayout::default_silicon();
        let mut mem = vec![0u8; layout.total_bytes];
        let q = GspMsgQueue::init(&layout, &mut Buf(&mut mem), |i| {
            0x8000_0000 + i as u64 * 0x1000
        })
        .unwrap();
        let host = Host {
            mem,
            regs: BTreeMap::new(),
            doorbells: 0,
            gsp: Gsp {
                q: GspMsgQueue {
                    endpoint: MsgqEndpoint::new(0, 0, 0, 0),
                    rx_seq_before_release: false,
                    tx_seq: 0,
                    rx_seq: 0,
                },
                seen: Vec::new(),
            },
            responder: None,
        };
        (host, layout, GspRpcChannel::new(q, abi, 64).unwrap())
    }

    fn turing_plan(abi: GspAbiVersion) -> GspBootPlan {
        GspBootPlan {
            abi,
            profile: profile_for(0x16, 0x2).unwrap(),
            fw_family: GspFirmwareChipFamily::Tu10x,
            radix3: GspRadix3Layout::compute(0x10000).unwrap(),
            fwimage_bytes: 0x10000,
            signature_bytes: 0x1000,
        }
    }

    fn cfg() -> GspBootConfig {
        GspBootConfig {
            boot_id: crate::gpu::chip_arch::BootId::from_pmc_boot(0x1620_00a1, 0x1620_0000),
            fb_size: 16 << 30,
            wpr_meta_dma: 0x1_0000_0000,
            radix3_elf_dma: 0x1_1000_0000,
            bootloader_dma: 0x1_2000_0000,
            bootloader_size: 0x1000,
            signature_dma: 0x1_3000_0000,
            crash_report_dma: 0x1_4000_0000,
            crash_report_size: 0x1000,
            ring_pages: 0,
            max_poll_iters: 8,
            confidential_compute: false,
        }
    }

    #[test]
    fn mctp_abi_is_not_carried_over_msgq() {
        let (_, _, ch) = setup(GspAbiVersion::R595);
        assert_eq!(
            GspRpcChannel::new(ch.queue, GspAbiVersion::R620, 1).map(|_| ()),
            Err(NvStatus::NOT_SUPPORTED)
        );
    }

    /// The boot queues SET_SYSTEM_INFO and SET_REGISTRY (header sequence 0) before GSP runs,
    /// points the mailbox at the libos arguments, links the status queue and waits for INIT_DONE.
    #[test]
    fn turing_r595_boot_over_msgq_reaches_init_done() {
        let (mut host, layout, mut ch) = setup(GspAbiVersion::R595);
        let mut scratch = vec![0u8; GSP_MSGQ_SCRATCH_BYTES];
        let sysinfo = [0x5a; 0x3b0];
        let registry = [0x11; 0x40];
        // Commands sent before GSP has linked the command queue only accumulate.
        ch.send_async(&mut host, &mut scratch, func::GSP_SET_SYSTEM_INFO, &sysinfo)
            .unwrap();
        assert!(host.gsp.seen.is_empty());
        // The real sequence on a fresh channel: GSP comes up (creates its queue, will process the
        // queued commands on the doorbell) and posts INIT_DONE with sequence 0, bIsD3Hot = 1.
        let (mut host, _, mut ch) = setup(GspAbiVersion::R595);
        host.gsp_boot(&layout, &[(event::GSP_INIT_DONE, 0, &[1])]);
        let out = execute_gsp_boot_msgq(
            &mut host,
            turing_plan(GspAbiVersion::R595),
            &cfg(),
            0x0000_0004_0000_0000,
            &mut ch,
            &mut scratch,
            &sysinfo,
            &registry,
        )
        .unwrap();
        assert_eq!(out, Some(true));
        // Both async RPCs carried header sequence 0 and went out as queue messages 0 and 1.
        assert_eq!(
            host.gsp.seen,
            [(func::GSP_SET_SYSTEM_INFO, 0), (func::SET_REGISTRY, 0)]
        );
        assert_eq!(ch.queue.tx_seq, 2);
        assert_eq!(host.doorbells, 2);
        // Turing: NV_PGSP_FALCON_MAILBOX0/1 hold the libos init-argument address.
        assert_eq!(host.regs[&0x0011_0040], 0x0000_0000);
        assert_eq!(host.regs[&0x0011_0044], 0x0000_0004);
    }

    #[test]
    fn boot_times_out_when_gsp_never_creates_its_queue() {
        let (mut host, _, mut ch) = setup(GspAbiVersion::R595);
        let mut scratch = vec![0u8; GSP_MSGQ_SCRATCH_BYTES];
        assert_eq!(
            execute_gsp_boot_msgq(
                &mut host,
                turing_plan(GspAbiVersion::R595),
                &cfg(),
                0x4000,
                &mut ch,
                &mut scratch,
                &[0; 0x3b0],
                &[0; 8],
            )
            .map(|_| ()),
            Err(NV_ERR_TIMEOUT)
        );
    }

    #[test]
    fn init_done_needs_sequence_0_and_boot_events_are_handled() {
        let (mut host, layout, mut ch) = setup(GspAbiVersion::R595);
        let mut scratch = vec![0u8; GSP_MSGQ_SCRATCH_BYTES];
        host.gsp_boot(
            &layout,
            &[
                (event::UCODE_LIBOS_PRINT, 0, &[]),
                (event::GSP_RUN_CPU_SEQUENCER, 0, &[0; 0x28]), // ignored under R595
                (event::GSP_INIT_DONE, 4, &[1]),               // wrong sequence: ignored
                (event::GSP_INIT_DONE, 0, &[0]),
            ],
        );
        ch.queue.link_status_queue(&mut host).unwrap();
        let s = ch.wait_init_done(&mut host, &mut scratch).unwrap();
        assert_eq!(s.d3_hot, Some(false));
        assert_eq!(s.sequencer_cmds_executed, 0);

        let (mut host, layout, mut ch) = setup(GspAbiVersion::R595);
        host.gsp_boot(&layout, &[(event::r595::GSP_LOAD_EXEC_HS_BINARY, 0, &[])]);
        ch.queue.link_status_queue(&mut host).unwrap();
        assert_eq!(
            ch.wait_init_done(&mut host, &mut scratch).map(|_| ()),
            Err(NvStatus::NOT_SUPPORTED)
        );
        assert!(ch.fatal);
    }

    /// A synchronous call: header sequences count up per RPC (and per continuation record),
    /// the reply is matched on the first sequence and may itself be split.
    #[test]
    fn call_numbers_sync_rpcs_and_reassembles_split_replies() {
        let (mut host, layout, mut ch) = setup(GspAbiVersion::R595);
        let mut scratch = vec![0u8; GSP_MSGQ_SCRATCH_BYTES];
        host.gsp_boot(&layout, &[]);
        ch.queue.link_status_queue(&mut host).unwrap();
        // GSP answers each primary RPC with a 100 KiB reply split like _issueRpcLarge.
        host.responder = Some(|gsp, mem, rpc, _payload| {
            if rpc.function == func::CONTINUATION_RECORD {
                return;
            }
            let reply: Vec<u8> = (0..100_000u32).map(|i| (i % 251) as u8).collect();
            let mut sp = ContinuationSplitter::new(
                rpc.function,
                &reply,
                rpc.sequence,
                0,
                GSP_MSGQ_MAX_RPC_BYTES,
            )
            .unwrap();
            while let Some((h, chunk)) = sp.next_chunk() {
                gsp_send(gsp, mem, h.function, h.sequence, chunk);
            }
        });
        let mut out = vec![0u8; 100_000];
        // A 70 KiB request: one primary + one continuation record.
        let req = vec![0x33u8; 70_000];
        let (st, n) = ch
            .call(
                &mut host,
                &mut scratch,
                func::GSP_RM_CONTROL,
                &req,
                &mut out,
                100_000,
            )
            .unwrap();
        assert_eq!((st, n), (NvStatus::OK, 100_000));
        assert_eq!(out[99_999], (99_999u32 % 251) as u8);
        assert_eq!(
            host.gsp.seen,
            [(func::GSP_RM_CONTROL, 0), (func::CONTINUATION_RECORD, 1)]
        );
        assert_eq!(ch.rpc_sequence, 2);
        // The next call starts at sequence 2.
        ch.call(
            &mut host,
            &mut scratch,
            func::GSP_RM_CONTROL,
            &[1, 2, 3],
            &mut out,
            100_000,
        )
        .unwrap();
        assert_eq!(host.gsp.seen.last(), Some(&(func::GSP_RM_CONTROL, 2)));
    }

    #[test]
    fn a_fatal_event_waiting_while_idle_blocks_the_next_rpc() {
        let (mut host, layout, mut ch) = setup(GspAbiVersion::R595);
        let mut scratch = vec![0u8; GSP_MSGQ_SCRATCH_BYTES];
        host.gsp_boot(&layout, &[(event::r595::FORCED_DRIVER_SHUTDOWN, 0, &[])]);
        ch.queue.link_status_queue(&mut host).unwrap();
        let mut out = [0u8; 16];
        assert_eq!(
            ch.call(
                &mut host,
                &mut scratch,
                func::GSP_RM_CONTROL,
                &[],
                &mut out,
                16
            ),
            Err(NV_ERR_RESET_REQUIRED)
        );
        // Nothing was sent.
        assert_eq!(ch.queue.tx_seq, 0);
        assert_eq!(
            ch.call(
                &mut host,
                &mut scratch,
                func::GSP_RM_CONTROL,
                &[],
                &mut out,
                16
            ),
            Err(NV_ERR_RESET_REQUIRED)
        );
    }

    /// A request that fits one message gets one reply: its rpc_result comes back at once even
    /// when it is shorter than the caller's buffer, and a late reply for another sequence that
    /// arrives first is ignored.
    #[test]
    fn single_record_rpc_returns_on_its_reply_and_skips_unrelated_ones() {
        let (mut host, layout, mut ch) = setup(GspAbiVersion::R595);
        let mut scratch = vec![0u8; GSP_MSGQ_SCRATCH_BYTES];
        host.gsp_boot(&layout, &[]);
        ch.queue.link_status_queue(&mut host).unwrap();
        host.responder = Some(|gsp, mem, rpc, _payload| {
            // A stale reply to some earlier RPC first, then the real (failing) one.
            gsp_send(
                gsp,
                mem,
                rpc.function,
                rpc.sequence.wrapping_add(7),
                &[9; 4],
            );
            let mut s = vec![0u8; GSP_MSGQ_SCRATCH_BYTES];
            let mut hdr = RpcHeader::request(rpc.function, 8, rpc.sequence, 0);
            hdr.rpc_result = 0x1f;
            hdr.rpc_result_private = 0;
            gsp.q.send(&mut Buf(mem), &mut s, &hdr, &[0xab; 8]).unwrap();
        });
        let mut out = vec![0u8; 0x100];
        let (st, n) = ch
            .call(
                &mut host,
                &mut scratch,
                func::GSP_RM_CONTROL,
                &[1, 2, 3, 4],
                &mut out,
                0x100,
            )
            .unwrap();
        assert_eq!((st, n), (NvStatus(0x1f), 8));
        assert_eq!(&out[..8], &[0xab; 8]);
    }

    fn reply(gsp: &mut Gsp, mem: &mut Vec<u8>, rpc: RpcHeader, res: (u32, u32), payload: &[u8]) {
        let mut s = vec![0u8; GSP_MSGQ_SCRATCH_BYTES];
        let mut hdr = RpcHeader::request(rpc.function, payload.len() as u32, rpc.sequence, 0);
        hdr.rpc_result = res.0;
        hdr.rpc_result_private = res.1;
        gsp.q.send(&mut Buf(mem), &mut s, &hdr, payload).unwrap();
    }

    fn static_info_595() -> Vec<u8> {
        use crate::gpu::gsp_rpc::{
            GSP_STATIC_INFO_H_INTERNAL_CLIENT_595, GSP_STATIC_INFO_H_INTERNAL_DEVICE_595,
            GSP_STATIC_INFO_H_INTERNAL_SUBDEVICE_595,
        };
        let mut out = vec![0u8; GSP_STATIC_INFO_BYTES_595];
        out[GSP_STATIC_INFO_H_INTERNAL_CLIENT_595..][..4]
            .copy_from_slice(&0xc1d0_0001u32.to_le_bytes());
        out[GSP_STATIC_INFO_H_INTERNAL_DEVICE_595..][..4]
            .copy_from_slice(&0xde00_0002u32.to_le_bytes());
        out[GSP_STATIC_INFO_H_INTERNAL_SUBDEVICE_595..][..4]
            .copy_from_slice(&0x5d00_0003u32.to_le_bytes());
        out
    }

    /// GSP-RM's side of a physical GPU's post-INIT_DONE RPCs: echoes the guest info, answers
    /// the static info with handles at the release's offsets. No vGPU-only `_EXT` is expected.
    fn init_rm_responder(gsp: &mut Gsp, mem: &mut Vec<u8>, rpc: RpcHeader, payload: &[u8]) {
        match rpc.function {
            func::SET_GUEST_SYSTEM_INFO => {
                assert_eq!(payload.len(), 0x318);
                assert_eq!((rd_u32(payload, 0), rd_u32(payload, 4)), (0x2d, 0x03));
                reply(gsp, mem, rpc, (0, 0), payload);
            }
            func::GET_GSP_STATIC_INFO => {
                assert_eq!(payload.len(), GSP_STATIC_INFO_BYTES_595);
                assert!(payload.iter().all(|&b| b == 0));
                reply(gsp, mem, rpc, (0, 0), &static_info_595());
            }
            f => panic!("unexpected RPC {f:#x}"),
        }
    }

    fn booted(abi: GspAbiVersion) -> (Host, GspRpcChannel, Vec<u8>) {
        let (mut host, layout, mut ch) = setup(abi);
        host.gsp_boot(&layout, &[]);
        ch.queue.link_status_queue(&mut host).unwrap();
        (host, ch, vec![0u8; GSP_MSGQ_SCRATCH_BYTES])
    }

    fn run(
        host: &mut Host,
        ch: &mut GspRpcChannel,
        scratch: &mut [u8],
    ) -> Result<GspStaticInfoHandles, NvStatus> {
        let (mut tx, mut rx) = (vec![0u8; 0x800], vec![0u8; 0x800]);
        complete_gsp_boot(ch, host, scratch, &mut tx, &mut rx)
    }

    /// Physical GPU: SET_GUEST_SYSTEM_INFO, then GET_GSP_STATIC_INFO, whose internal handles are
    /// returned. Both are synchronous RPCs with consecutive header sequences.
    #[test]
    fn boot_completion_sends_guest_info_then_reads_static_info() {
        let (mut host, mut ch, mut scratch) = booted(GspAbiVersion::R595);
        host.responder = Some(init_rm_responder);
        let handles = run(&mut host, &mut ch, &mut scratch).unwrap();
        assert_eq!(
            handles,
            GspStaticInfoHandles {
                h_internal_client: 0xc1d0_0001,
                h_internal_device: 0xde00_0002,
                h_internal_subdevice: 0x5d00_0003,
            }
        );
        let f: Vec<u32> = host.gsp.seen.iter().map(|&(f, _)| f).collect();
        assert_eq!(f, [func::SET_GUEST_SYSTEM_INFO, func::GET_GSP_STATIC_INFO]);
        let seqs: Vec<u32> = host.gsp.seen.iter().map(|&(_, s)| s).collect();
        assert_eq!(seqs[1], seqs[0] + 1);
    }

    /// GSP-RM asks for another supported VGX version: the reply buffer goes back unchanged, as
    /// NVIDIA does, but the session is refused because only the release's encoders exist.
    #[test]
    fn boot_completion_resends_the_reply_and_refuses_another_vgx() {
        let (mut host, mut ch, mut scratch) = booted(GspAbiVersion::R595);
        host.responder = Some(|gsp, mem, rpc, payload| {
            assert_eq!(rpc.function, func::SET_GUEST_SYSTEM_INFO);
            if gsp.seen.len() == 1 {
                let mut out = payload.to_vec();
                out[0..4].copy_from_slice(&0x2du32.to_le_bytes());
                out[4..8].copy_from_slice(&0x01u32.to_le_bytes());
                out[0x300] = 0x77; // host-written byte that must come back
                reply(gsp, mem, rpc, (0, 0x56), &out);
            } else {
                assert_eq!((rd_u32(payload, 0), rd_u32(payload, 4)), (0x2d, 0x01));
                assert_eq!(payload[0x300], 0x77);
                reply(gsp, mem, rpc, (0, 0), payload);
            }
        });
        assert_eq!(
            run(&mut host, &mut ch, &mut scratch),
            Err(NvStatus::NOT_SUPPORTED)
        );
        assert_eq!(host.gsp.seen.len(), 2);
    }

    /// A private error with a VGX version below the minimum is not retried.
    #[test]
    fn boot_completion_rejects_an_unsupported_host_vgx() {
        let (mut host, mut ch, mut scratch) = booted(GspAbiVersion::R595);
        host.responder = Some(|gsp, mem, rpc, payload| {
            let mut out = payload.to_vec();
            out[0..4].copy_from_slice(&0x24u32.to_le_bytes());
            reply(gsp, mem, rpc, (0, 0x56), &out);
        });
        assert_eq!(run(&mut host, &mut ch, &mut scratch), Err(NvStatus(0x56)));
        assert_eq!(host.gsp.seen.len(), 1);
    }

    /// A failing GET_GSP_STATIC_INFO is reported (VMIOP results as NV_ERR_GENERIC), and so is
    /// a short reply.
    #[test]
    fn boot_completion_reports_static_info_failures() {
        for (result, want) in [(0x1fu32, NvStatus(0x1f)), (0xFF00_0003, NvStatus(0xffff))] {
            let (mut host, mut ch, mut scratch) = booted(GspAbiVersion::R595);
            host.responder = Some(if result == 0x1f {
                |gsp: &mut Gsp, mem: &mut Vec<u8>, rpc: RpcHeader, payload: &[u8]| {
                    let res = if rpc.function == func::GET_GSP_STATIC_INFO {
                        0x1f
                    } else {
                        0
                    };
                    reply(gsp, mem, rpc, (res, 0), payload);
                }
            } else {
                |gsp: &mut Gsp, mem: &mut Vec<u8>, rpc: RpcHeader, payload: &[u8]| {
                    let res = if rpc.function == func::GET_GSP_STATIC_INFO {
                        0xFF00_0003
                    } else {
                        0
                    };
                    reply(gsp, mem, rpc, (res, 0), payload);
                }
            });
            assert_eq!(run(&mut host, &mut ch, &mut scratch), Err(want));
        }
        let (mut host, mut ch, mut scratch) = booted(GspAbiVersion::R595);
        host.responder = Some(|gsp, mem, rpc, payload| {
            let n = if rpc.function == func::GET_GSP_STATIC_INFO {
                0x100
            } else {
                payload.len()
            };
            reply(gsp, mem, rpc, (0, 0), &vec![0u8; n]);
        });
        // The zeroed guest-info echo also changes the VGX version, which is refused first.
        assert_eq!(
            run(&mut host, &mut ch, &mut scratch),
            Err(NvStatus::NOT_SUPPORTED)
        );
        let (mut host, mut ch, mut scratch) = booted(GspAbiVersion::R595);
        host.responder = Some(|gsp, mem, rpc, payload| {
            if rpc.function == func::GET_GSP_STATIC_INFO {
                reply(gsp, mem, rpc, (0, 0), &[0u8; 0x100]);
            } else {
                reply(gsp, mem, rpc, (0, 0), payload);
            }
        });
        assert_eq!(
            run(&mut host, &mut ch, &mut scratch),
            Err(NV_ERR_INVALID_DATA)
        );
    }

    #[test]
    fn rpc_results_map_like_issue_rpc_and_wait() {
        assert_eq!(rpc_result_status(0), NvStatus::OK);
        assert_eq!(rpc_result_status(0x56), NvStatus(0x56));
        assert_eq!(rpc_result_status(0xFF00_0000), NvStatus(0xffff));
        assert_eq!(rpc_result_status(0xFF00_000A), NvStatus(0xffff));
        assert_eq!(rpc_result_status(0xFF10_0009), NvStatus(0xFF10_0009));
    }

    /// R620 (MCTP) has no guest info encoding here.
    #[test]
    fn boot_completion_needs_a_msgq_abi() {
        let (mut host, mut ch, mut scratch) = booted(GspAbiVersion::R595);
        ch.abi = GspAbiVersion::R620;
        assert_eq!(
            run(&mut host, &mut ch, &mut scratch),
            Err(NvStatus::NOT_SUPPORTED)
        );
        assert!(host.gsp.seen.is_empty());
    }

    /// A record whose RPC header does not decode is still released, so the next message is
    /// read normally instead of the bad one being re-read forever.
    #[test]
    fn an_undecodable_record_is_released() {
        use crate::gpu::gsp_rpc::message_checksum;
        let (mut host, layout, mut ch) = setup(GspAbiVersion::R595);
        let mut scratch = vec![0u8; GSP_MSGQ_SCRATCH_BYTES];
        host.gsp_boot(
            &layout,
            &[
                (event::UCODE_LIBOS_PRINT, 0, &[]),
                (event::GSP_INIT_DONE, 0, &[1]),
            ],
        );
        // Corrupt the first status-queue record's RPC signature and re-seal its checksum.
        let e = layout.statq_offset + 0x1000;
        host.mem[e + MSG_ELEM_HEADER_BYTES + 4] ^= 0xff;
        host.mem[e + 0x20..e + 0x24].copy_from_slice(&[0; 4]);
        let len = (MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES + 7) & !7;
        let sum = message_checksum(&host.mem[e..e + len]);
        host.mem[e + 0x20..e + 0x24].copy_from_slice(&sum.to_le_bytes());
        ch.queue.link_status_queue(&mut host).unwrap();
        assert!(ch.receive(&mut host, &mut scratch).is_err());
        let (rpc, _) = ch.receive(&mut host, &mut scratch).unwrap().unwrap();
        assert_eq!(rpc.function, event::GSP_INIT_DONE);
    }

    #[test]
    fn rx_sequence_release_order_follows_the_abi() {
        let (_, _, ch580) = setup(GspAbiVersion::R580);
        let (_, _, ch595) = setup(GspAbiVersion::R595);
        assert!(!ch580.queue.rx_seq_before_release);
        assert!(ch595.queue.rx_seq_before_release);
    }
}
