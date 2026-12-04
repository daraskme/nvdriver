//! FSP (Foundation Security Processor) command channel and the GSP-FMC boot commands for
//! GH100 and Blackwell, as bound for GB202 in 595.99.02.
//!
//! Source of truth: NVIDIA `open-gpu-kernel-modules` 595.99.02 —
//! `src/nvidia/src/kernel/gpu/fsp/kern_fsp.c` (`kfspSendMessage`, `kfspReadMessage`,
//! `kfspSendAndReadMessage_IMPL`), `fsp/arch/hopper/kern_fsp_gh100.c` (EMEM queue
//! transport, MCTP/NVDM headers, response handling, GSP target-mask check),
//! `fsp/arch/blackwell/kern_fsp_gb202.c` (`kfspWaitForSecureBoot_GB202`),
//! `inc/kernel/gpu/fsp/kern_fsp_cot_payload.h`, `arch/nvalloc/common/inc/gsp/gspifpub.h`.
//!
//! GB202's HAL bindings (`g_kern_fsp_nvoc.c`): packet send/read and sizes are `_GB100`,
//! which use the EMEM path below unless the `RmFspUseMnoc` registry key is set (it is not
//! by default); headers, COT and responses are `_GH100`; secure-boot wait is `_GB202`.
//! Register addresses therefore come from the GH100 headers the `_GH100` functions are
//! compiled against, except `NV_THERM_I2CS_SCRATCH`, which is GB202's own.
//! `tools/oracle_gsp_595.py` runs 595's own `kfspSendMessage` / `kfspReadMessage` (cut from
//! the source) against the same simulated EMEM and compares the register traces.

use super::gsp_queues::{copy_bytes_novec, zero_bytes_novec};
use super::gsp_sequencer::SequencerHost;
use nv_rs_abi::NvStatus;

/// `NV_PFSP_EMEMC(FSP_EMEM_CHANNEL_RM)` (hopper/gh100 `dev_fsp_pri.h`).
pub const NV_PFSP_EMEMC_RM: u32 = 0x008f_2ac0;
/// `NV_PFSP_EMEMD(FSP_EMEM_CHANNEL_RM)`.
pub const NV_PFSP_EMEMD_RM: u32 = 0x008f_2ac4;
pub const NV_PFSP_QUEUE_HEAD_RM: u32 = 0x008f_2c00;
pub const NV_PFSP_QUEUE_TAIL_RM: u32 = 0x008f_2c04;
pub const NV_PFSP_MSGQ_HEAD_RM: u32 = 0x008f_2c80;
pub const NV_PFSP_MSGQ_TAIL_RM: u32 = 0x008f_2c84;
/// `NV_THERM_I2CS_SCRATCH` on GB202 (blackwell/gb202 `dev_therm.h`; GH100/GB100 use
/// `0x200bc`). FSP writes `0xff` here when its boot is complete.
pub const NV_THERM_I2CS_SCRATCH_GB202: u32 = 0x00ad_00bc;
pub const FSP_BOOT_COMPLETE_SUCCESS: u32 = 0xff;
/// `DRF_BASE(NV_PGSP) + NV_PFALCON_FALCON_HWCFG2`.
pub const NV_PGSP_FALCON_HWCFG2: u32 = 0x0011_00f4;

/// `FSP_EMEM_CHANNEL_RM_SIZE`: largest packet either way, bytes.
pub const FSP_PACKET_BYTES: usize = 1024;
const DWORDS_PER_EMEM_BLOCK: u32 = 64;
const EMEMC_AINCW: u32 = 1 << 24;
const EMEMC_AINCR: u32 = 1 << 25;

pub const NVDM_TYPE_HULK: u8 = 0x11;
pub const NVDM_TYPE_COT: u8 = 0x14;
pub const NVDM_TYPE_FSP_RESPONSE: u8 = 0x15;
pub const NVDM_TYPE_INFOROM: u8 = 0x17;
pub const NVDM_TYPE_SMBPBI: u8 = 0x18;
const MCTP_MSG_HEADER_TYPE_VENDOR_PCI: u32 = 0x7e;
const MCTP_MSG_HEADER_VENDOR_ID_NV: u32 = 0x10de;
/// `sizeof(MCTP_HEADER)` (packed: constBlob, msgType, vendorId).
const MCTP_HEADER_BYTES: usize = 7;

/// `nvstatuscodes.h` values used here.
pub mod status {
    use nv_rs_abi::NvStatus;
    pub const GENERIC: NvStatus = NvStatus(0xffff);
    pub const INSUFFICIENT_RESOURCES: NvStatus = NvStatus(0x1a);
    pub const INVALID_ARGUMENT: NvStatus = NvStatus(0x1f);
    pub const INVALID_DATA: NvStatus = NvStatus(0x25);
    pub const INVALID_STATE: NvStatus = NvStatus(0x40);
    pub const NOT_SUPPORTED: NvStatus = NvStatus(0x56);
    pub const OBJECT_NOT_FOUND: NvStatus = NvStatus(0x57);
    pub const TIMEOUT: NvStatus = NvStatus(0x65);
}

/// `kfspCreateMctpHeader_GH100`: SOM 31, EOM 30, SEQ 29:28, SEID 23:16.
pub const fn mctp_header(som: bool, eom: bool, seid: u8, seq: u8) -> u32 {
    ((som as u32) << 31) | ((eom as u32) << 30) | (((seq & 3) as u32) << 28) | ((seid as u32) << 16)
}

/// `kfspCreateNvdmHeader_GH100`: type 6:0, vendor 23:8, NVDM type 31:24.
pub const fn nvdm_header(nvdm_type: u8) -> u32 {
    MCTP_MSG_HEADER_TYPE_VENDOR_PCI
        | (MCTP_MSG_HEADER_VENDOR_ID_NV << 8)
        | ((nvdm_type as u32) << 24)
}

/// `kfspNvdmToSeid_GH100`.
pub const fn nvdm_to_seid(nvdm_type: u8) -> u8 {
    if nvdm_type == NVDM_TYPE_INFOROM {
        1
    } else {
        0
    }
}

/// `kfspErrorCode2NvStatusMap_GH100`.
pub const fn fsp_error_to_status(code: u32) -> NvStatus {
    match code {
        0x00 => NvStatus::OK,
        0x9f => status::OBJECT_NOT_FOUND,
        0x9e | 0xa1 => status::INVALID_DATA,
        0x1e3 => status::INVALID_ARGUMENT,
        _ => status::GENERIC,
    }
}

/// `MCTP_PACKET_STATE`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PacketState {
    Start,
    Intermediate,
    End,
    Single,
}

/// Poll budgets (each poll waits 10 µs). `GPU_TIMEOUT_DEFAULT` is 4 s on silicon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FspPolls {
    pub can_send: u32,
    pub response: u32,
}

impl FspPolls {
    pub const SILICON: Self = Self {
        can_send: 400_000,
        response: 400_000,
    };
}

fn ememc_offset(v: u32) -> u32 {
    ((v >> 2) & 0x3f) + ((v >> 8) & 0xff) * DWORDS_PER_EMEM_BLOCK
}

/// `_kfspConfigEmemc_GH100` (offset in dwords).
fn config_ememc(
    h: &mut impl SequencerHost,
    offset: u32,
    aincw: bool,
    aincr: bool,
) -> Result<(), NvStatus> {
    let blk = offset / DWORDS_PER_EMEM_BLOCK;
    let offs = offset % DWORDS_PER_EMEM_BLOCK;
    let mut v = ((offs & 0x3f) << 2) | ((blk & 0xff) << 8);
    if aincw {
        v |= EMEMC_AINCW;
    }
    if aincr {
        v |= EMEMC_AINCR;
    }
    h.write32(NV_PFSP_EMEMC_RM, v)
}

fn le32(b: &[u8], i: usize) -> u32 {
    let mut w = [0u8; 4];
    copy_bytes_novec(&mut w, &b[i * 4..i * 4 + 4]);
    u32::from_le_bytes(w)
}

/// `kfspCanSendPacket_GH100`: both channel-RM queues empty.
pub fn can_send(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
    let ch = h.read32(NV_PFSP_QUEUE_HEAD_RM)?;
    let ct = h.read32(NV_PFSP_QUEUE_TAIL_RM)?;
    let mh = h.read32(NV_PFSP_MSGQ_HEAD_RM)?;
    let mt = h.read32(NV_PFSP_MSGQ_TAIL_RM)?;
    Ok(ch == ct && mh == mt)
}

/// `kfspIsResponseAvailable_GH100`.
pub fn response_available(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
    let mh = h.read32(NV_PFSP_MSGQ_HEAD_RM)?;
    let mt = h.read32(NV_PFSP_MSGQ_TAIL_RM)?;
    Ok(mh != mt)
}

/// `kfspSendPacket_GH100` (with `kfspPollForCanSend`).
pub fn send_packet(
    h: &mut impl SequencerHost,
    packet: &[u8],
    polls: FspPolls,
) -> Result<(), NvStatus> {
    if packet.is_empty() || packet.len() > FSP_PACKET_BYTES {
        return Err(status::INVALID_ARGUMENT);
    }
    let mut ok = false;
    for _ in 0..polls.can_send.max(1) {
        if can_send(h)? {
            ok = true;
            break;
        }
        h.delay_us(10);
    }
    // Final check at expiry, as `gpuTimeoutCondWait` in `kfspPollForCanSend`.
    if !ok {
        ok = can_send(h)?;
    }
    if !ok {
        return Err(status::INSUFFICIENT_RESOURCES);
    }
    config_ememc(h, 0, true, false)?;
    // `_kfspWriteToEmem_GH100`
    let start = ememc_offset(h.read32(NV_PFSP_EMEMC_RM)?);
    let words = packet.len() / 4;
    for i in 0..words {
        h.write32(NV_PFSP_EMEMD_RM, le32(packet, i))?;
    }
    let mut written = words as u32;
    let left = packet.len() % 4;
    if left != 0 {
        let mut w = [0u8; 4];
        copy_bytes_novec(&mut w[..left], &packet[packet.len() - left..]);
        h.write32(NV_PFSP_EMEMD_RM, u32::from_le_bytes(w))?;
        written += 1;
    }
    let end = ememc_offset(h.read32(NV_PFSP_EMEMC_RM)?);
    if end.wrapping_sub(start) != written {
        // The C asserts and returns NV_ERR_INVALID_STATE from the helper; its caller
        // ignores that value and still publishes the packet. Kept: the queue update follows.
    }
    let padded = packet.len().div_ceil(4) * 4;
    // `_kfspUpdateQueueHeadTail_GH100`: tail first, then head.
    h.write32(NV_PFSP_QUEUE_TAIL_RM, (padded - 4) as u32)?;
    h.write32(NV_PFSP_QUEUE_HEAD_RM, 0)?;
    Ok(())
}

/// `kfspReadPacket_GH100`: one packet from the message queue into `buf`; returns its size.
pub fn read_packet(
    h: &mut impl SequencerHost,
    buf: &mut [u8; FSP_PACKET_BYTES],
) -> Result<usize, NvStatus> {
    let head = h.read32(NV_PFSP_MSGQ_HEAD_RM)?;
    let tail = h.read32(NV_PFSP_MSGQ_TAIL_RM)?;
    let size = tail.wrapping_sub(head).wrapping_add(4) as usize;
    if !(4..=FSP_PACKET_BYTES).contains(&size) {
        return Err(status::INVALID_DATA);
    }
    config_ememc(h, 0, false, true)?;
    for i in 0..size / 4 {
        let v = h.read32(NV_PFSP_EMEMD_RM)?;
        copy_bytes_novec(&mut buf[i * 4..i * 4 + 4], &v.to_le_bytes());
    }
    let end = ememc_offset(h.read32(NV_PFSP_EMEMC_RM)?);
    // `_kfspUpdateMsgQueueHeadTail_GH100(head, head)`: tail first, then head.
    h.write32(NV_PFSP_MSGQ_TAIL_RM, head)?;
    h.write32(NV_PFSP_MSGQ_HEAD_RM, head)?;
    if end != (size / 4) as u32 {
        return Err(status::INVALID_STATE);
    }
    // The C rounds an unaligned size down when reading; the size it reports is unrounded.
    Ok(size)
}

/// `kfspGetPacketInfo_GH100` + `kfspValidateMctpPayloadHeader_GH100`.
pub fn packet_info(packet: &[u8]) -> Result<PacketState, NvStatus> {
    if packet.len() < 4 {
        return Err(status::INVALID_DATA);
    }
    let h = le32(packet, 0);
    let state = match (h >> 31 & 1, h >> 30 & 1) {
        (1, 0) => PacketState::Start,
        (0, 1) => PacketState::End,
        (1, 1) => PacketState::Single,
        _ => PacketState::Intermediate,
    };
    if matches!(state, PacketState::Start | PacketState::Single) {
        if packet.len() < 8 {
            return Err(status::INVALID_DATA);
        }
        let p = le32(packet, 1);
        if p & 0x7f != MCTP_MSG_HEADER_TYPE_VENDOR_PCI
            || (p >> 8) & 0xffff != MCTP_MSG_HEADER_VENDOR_ID_NV
        {
            return Err(status::INVALID_DATA);
        }
        if packet.len() < MCTP_HEADER_BYTES + 1 {
            return Err(status::INVALID_DATA);
        }
    }
    Ok(state)
}

/// `kfspSendMessage`: `payload` as one or more packets of NVDM type `nvdm_type`.
pub fn send_message(
    h: &mut impl SequencerHost,
    payload: &[u8],
    nvdm_type: u8,
    pkt: &mut [u8; FSP_PACKET_BYTES],
    polls: FspPolls,
) -> Result<(), NvStatus> {
    let header = 8usize;
    let packet_size = (payload.len() + header).min(FSP_PACKET_BYTES);
    let cap = packet_size - header;
    let single = payload.len() <= cap;
    zero_bytes_novec(&mut pkt[..packet_size]);
    let seid = nvdm_to_seid(nvdm_type);
    let mut seq = 0u8;
    copy_bytes_novec(
        &mut pkt[0..4],
        &mctp_header(true, single, seid, seq).to_le_bytes(),
    );
    copy_bytes_novec(&mut pkt[4..8], &nvdm_header(nvdm_type).to_le_bytes());
    let first = payload.len().min(cap);
    copy_bytes_novec(&mut pkt[header..header + first], &payload[..first]);
    send_packet(h, &pkt[..first + header], polls)?;
    if !single {
        let mut sent = first;
        let cap = FSP_PACKET_BYTES - 4;
        while sent < payload.len() {
            let left = payload.len() - sent;
            let last = left <= cap;
            let cur = if last { left } else { cap };
            seq = seq.wrapping_add(1);
            copy_bytes_novec(
                &mut pkt[0..4],
                &mctp_header(false, last, seid, seq % 4).to_le_bytes(),
            );
            copy_bytes_novec(&mut pkt[4..4 + cur], &payload[sent..sent + cur]);
            send_packet(h, &pkt[..cur + 4], polls)?;
            sent += cur;
        }
    }
    Ok(())
}

/// `kfspWaitForResponse` after `kfspSetResponseTimeout`.
fn wait_response(h: &mut impl SequencerHost, polls: FspPolls) -> Result<(), NvStatus> {
    for _ in 0..polls.response.max(1) {
        if response_available(h)? {
            return Ok(());
        }
        h.delay_us(10);
    }
    if response_available(h)? {
        Ok(())
    } else {
        Err(status::TIMEOUT)
    }
}

/// `kfspReadMessage` + `kfspProcessNvdmMessage_GH100` with no caller buffer (the boot
/// commands pass `NULL`): a single-packet `FSP_RESPONSE`/`SMBPBI` command response.
/// Returns the status `kfspProcessCommandResponse_GH100` maps the FSP error code to.
pub fn read_response(
    h: &mut impl SequencerHost,
    pkt: &mut [u8; FSP_PACKET_BYTES],
    polls: FspPolls,
) -> Result<NvStatus, NvStatus> {
    // No verdict from an earlier exchange survives a failed receive (Codex round 17).
    pkt[MCTP_HEADER_BYTES] = NVDM_TYPE_UNAVAILABLE;
    if !response_available(h)? {
        return Ok(NvStatus::OK);
    }
    wait_response(h, polls)?;
    // Whatever goes wrong from here, stale or partly copied bytes must not be read back as
    // this response's fields (`last_response_fields`): mark the type unavailable.
    let unavailable =
        |pkt: &mut [u8; FSP_PACKET_BYTES], e: NvStatus| -> Result<NvStatus, NvStatus> {
            pkt[MCTP_HEADER_BYTES] = NVDM_TYPE_UNAVAILABLE;
            Err(e)
        };
    let size = match read_packet(h, pkt) {
        Ok(size) => size,
        Err(e) => return unavailable(pkt, e),
    };
    let state = match packet_info(&pkt[..size]) {
        Ok(s) => s,
        Err(e) => return unavailable(pkt, e),
    };
    if state != PacketState::Single {
        // A multi-packet response needs a caller buffer, which the boot path never gives.
        return unavailable(pkt, status::INSUFFICIENT_RESOURCES);
    }
    if size <= MCTP_HEADER_BYTES {
        return unavailable(pkt, status::INVALID_DATA);
    }
    let body = &pkt[MCTP_HEADER_BYTES..size];
    // `kfspProcessNvdmMessage_GH100`: byte 0 is the NVDM type.
    match body.first().copied() {
        Some(NVDM_TYPE_FSP_RESPONSE | NVDM_TYPE_SMBPBI) => {
            // `NVDM_PAYLOAD_COMMAND_RESPONSE` (packed): taskId, commandNvdmType, errorCode.
            if body.len() < 1 + 12 {
                return unavailable(pkt, status::INVALID_DATA);
            }
            let mut w = [0u8; 4];
            copy_bytes_novec(&mut w, &body[9..13]);
            Ok(fsp_error_to_status(u32::from_le_bytes(w)))
        }
        _ => Err(status::NOT_SUPPORTED),
    }
}

/// Diagnostics: the fields of the last single-packet response left in `pkt` by
/// [`read_response`]: NVDM type, `taskId`, `commandNvdmType`, `errorCode` (packed
/// `NVDM_PAYLOAD_COMMAND_RESPONSE`). If `pkt` does not hold a response (e.g. a receive
/// timed out and the outgoing request is still there), the NVDM type is reported and the
/// other three words are `u32::MAX`, so a request is never read as an FSP verdict.
/// Written over the NVDM type byte when a received packet could not be parsed: not an
/// NVDM type FSP sends, so its fields read back as unavailable.
pub const NVDM_TYPE_UNAVAILABLE: u8 = 0xff;

pub fn last_response_fields(pkt: &[u8; FSP_PACKET_BYTES]) -> [u32; 4] {
    let b = &pkt[MCTP_HEADER_BYTES..];
    let w = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    match b[0] {
        NVDM_TYPE_FSP_RESPONSE | NVDM_TYPE_SMBPBI => [u32::from(b[0]), w(1), w(5), w(9)],
        t => [u32::from(t), u32::MAX, u32::MAX, u32::MAX],
    }
}

/// `kfspSendAndReadMessage_IMPL(.., pResponsePayload = NULL, 0)` (not busy).
pub fn send_and_read(
    h: &mut impl SequencerHost,
    payload: &[u8],
    nvdm_type: u8,
    pkt: &mut [u8; FSP_PACKET_BYTES],
    polls: FspPolls,
) -> Result<(), NvStatus> {
    send_message(h, payload, nvdm_type, pkt, polls)?;
    wait_response(h, polls)?;
    let st = read_response(h, pkt, polls)?;
    if st == NvStatus::OK {
        Ok(())
    } else {
        Err(st)
    }
}

/// `kfspWaitForSecureBoot_GB202`: FSP finished its own boot (`I2CS_SCRATCH == 0xff`).
pub fn wait_secure_boot_gb202(h: &mut impl SequencerHost, polls: u32) -> Result<(), NvStatus> {
    for _ in 0..polls.max(1) {
        if h.read32(NV_THERM_I2CS_SCRATCH_GB202)? == FSP_BOOT_COMPLETE_SUCCESS {
            return Ok(());
        }
        h.delay_us(10);
    }
    // `gpuTimeoutCondWait` tests the condition once more when the deadline has passed.
    if h.read32(NV_THERM_I2CS_SCRATCH_GB202)? == FSP_BOOT_COMPLETE_SUCCESS {
        return Ok(());
    }
    Err(status::TIMEOUT)
}

/// `_kfspIsGspTargetMaskReleased`: GSP's `HWCFG2` reads non-zero and not `0xbadf41xx`.
pub fn gsp_target_mask_released(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
    let v = h.read32(NV_PGSP_FALCON_HWCFG2)?;
    Ok(v != 0 && (v & 0xffff_ff00) != 0xbadf_4100)
}

/// FRTS ("firmware runtime security") size: `NV_PGC6_AON_FRTS_INPUT_WPR_SIZE_..._1MB_IN_4K
/// << 12`, used for both the sysmem and the vidmem copy.
pub const FRTS_BYTES: u64 = 0x100 << 12;

/// `kpmuReservedMemorySizeGet` on a self-init PMU (GB100/GB102/GB11x/GB20x incl.
/// GB20B/GB20C): align128K(backing store 0x900000 + surfaces 0x1000000 + misc 4 KiB).
pub const PMU_RESERVED_SELF_INIT: u64 = (0x90_0000 + 0x100_0000 + 0x1000 + 0x1_ffff) & !0x1_ffff;

/// `memmgrGetFBEndReserveSizeEstimate_GB100` (GB10x and GB20x).
pub const FB_END_RESERVE_ESTIMATE_GB100: u64 = 0x22_0000;

/// `NVDM_PAYLOAD_COT.frtsVidmemOffset` for GB20x on a normal boot (no `RmGspWprEndMargin`
/// override, first attempt, so `kgspGetWprEndMargin` is 0; `kfspGetExtraReservedMemorySize`
/// is 0 on GB20x): offset of the vidmem FRTS from the end of FB, 128 KiB aligned.
pub const fn frts_vidmem_offset_gb20x() -> u64 {
    (FB_END_RESERVE_ESTIMATE_GB100 + PMU_RESERVED_SELF_INIT + 0x1_ffff) & !0x1_ffff
}

/// `NV_PBUS0_PRI_BASE + NV_PBUS_ZB_SW_FRTS_INSECURE_{ADDR_LO32,ADDR_HI32,CONFIG}`
/// (blackwell/gb100 `dev_bus_zb_addendum.h`: SW_SCRATCH 0x3d..0x3f at 0x400).
pub const NV_PBUS0_FRTS_INSECURE_ADDR_LO32: u32 = 0x1000 + 0x400 + 0x3d * 4;
pub const NV_PBUS0_FRTS_INSECURE_ADDR_HI32: u32 = 0x1000 + 0x400 + 0x3e * 4;
pub const NV_PBUS0_FRTS_INSECURE_CONFIG: u32 = 0x1000 + 0x400 + 0x3f * 4;

/// `kfspFrtsSysmemLocationProgram_GB100`: point FSP at the sysmem FRTS buffer.
/// CONFIG = MEDIA_TYPE_SYSMEM (bit 16) | SIZE_4K (15:0).
pub fn program_frts_sysmem_gb100(
    h: &mut impl SequencerHost,
    addr: u64,
    size: u64,
) -> Result<(), NvStatus> {
    let pages = size >> 12;
    if pages == 0 || pages > 0xffff {
        return Err(status::INVALID_ARGUMENT);
    }
    h.write32(NV_PBUS0_FRTS_INSECURE_ADDR_LO32, addr as u32)?;
    h.write32(NV_PBUS0_FRTS_INSECURE_ADDR_HI32, (addr >> 32) as u32)?;
    h.write32(NV_PBUS0_FRTS_INSECURE_CONFIG, (1 << 16) | pages as u32)
}

/// `NVDM_PAYLOAD_COT` (`#pragma pack(1)`), as `kfspPrepareBootCommands_GH100` fills it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CotPayload<'a> {
    /// `pKernelFsp->cotPayloadVersion`: 2 on GB10x/GB20x, 1 on GH100.
    pub version: u16,
    pub gsp_fmc_sysmem_offset: u64,
    pub frts_sysmem_offset: u64,
    pub frts_sysmem_size: u32,
    /// Offset from the end of FB.
    pub frts_vidmem_offset: u64,
    pub frts_vidmem_size: u32,
    /// FMC image hash (48 bytes), public key and signature from the FMC bindata.
    pub hash384: &'a [u8],
    pub public_key: &'a [u8],
    pub signature: &'a [u8],
    /// `GSP_FMC_BOOT_PARAMS` bus address (`kfspGetGspBootArgs`, GSP-RM mode).
    pub gsp_boot_args_sysmem_offset: u64,
}

/// `sizeof(NVDM_PAYLOAD_COT)`.
pub const COT_PAYLOAD_BYTES: usize = 2 + 2 + 8 + 8 + 4 + 8 + 4 + 48 + 384 + 384 + 8;

impl CotPayload<'_> {
    pub fn encode(&self, out: &mut [u8; COT_PAYLOAD_BYTES]) -> Result<(), NvStatus> {
        if self.hash384.len() != 48 || self.public_key.len() > 384 || self.signature.len() > 384 {
            return Err(status::INVALID_ARGUMENT);
        }
        zero_bytes_novec(out);
        let mut o = 0usize;
        let mut put = |b: &[u8], len: usize| {
            copy_bytes_novec(&mut out[o..o + b.len()], b);
            o += len;
        };
        put(&self.version.to_le_bytes(), 2);
        put(&(COT_PAYLOAD_BYTES as u16).to_le_bytes(), 2);
        put(&self.gsp_fmc_sysmem_offset.to_le_bytes(), 8);
        put(&self.frts_sysmem_offset.to_le_bytes(), 8);
        put(&self.frts_sysmem_size.to_le_bytes(), 4);
        put(&self.frts_vidmem_offset.to_le_bytes(), 8);
        put(&self.frts_vidmem_size.to_le_bytes(), 4);
        put(self.hash384, 48);
        put(self.public_key, 384);
        put(self.signature, 384);
        put(&self.gsp_boot_args_sysmem_offset.to_le_bytes(), 8);
        Ok(())
    }
}

/// `GSP_DMA_TARGET`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GspDmaTarget {
    LocalFb = 0,
    CoherentSystem = 1,
    NoncoherentSystem = 2,
}

/// `sizeof(GSP_FMC_BOOT_PARAMS)` (natural alignment; checked by the oracle).
pub const GSP_FMC_BOOT_PARAMS_BYTES: usize = 0x58;

/// `GSP_FMC_BOOT_PARAMS` as `kgspSetupGspFmcArgs_GH100` fills it for a normal boot with no
/// Confidential Computing, no NVLink proxy keys and no SPDM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GspFmcBootParams {
    pub regkeys: u32,
    pub wpr_meta_target: GspDmaTarget,
    pub wpr_meta_size: u32,
    pub wpr_meta_offset: u64,
    pub libos_args_target: GspDmaTarget,
    pub libos_args_offset: u64,
}

impl GspFmcBootParams {
    /// Layout (595 `gspifpub.h`, verified by `tools/oracle_gsp_595.py`): initParams 0x00;
    /// bootGspRmParams 0x08 {target, gspRmDescSize 0x0c, gspRmDescOffset 0x10,
    /// wprCarveoutOffset 0x18, wprCarveoutSize 0x20, bIsGspRmBoot 0x24, bInstInSysMode 0x25};
    /// gspRmParams 0x28 {target, bootArgsOffset 0x30}; gspSpdmParams 0x38; gspRmMemParams 0x4c.
    pub fn encode(&self, out: &mut [u8; GSP_FMC_BOOT_PARAMS_BYTES]) {
        zero_bytes_novec(out);
        let mut put = |o: usize, b: &[u8]| copy_bytes_novec(&mut out[o..o + b.len()], b);
        // initParams.regkeys
        put(0x00, &self.regkeys.to_le_bytes());
        // bootGspRmParams: target, gspRmDescSize, gspRmDescOffset, wprCarveoutOffset,
        // wprCarveoutSize, bIsGspRmBoot, bInstInSysMode
        put(0x08, &(self.wpr_meta_target as u32).to_le_bytes());
        put(0x0c, &self.wpr_meta_size.to_le_bytes());
        put(0x10, &self.wpr_meta_offset.to_le_bytes());
        put(0x24, &[1]); // bIsGspRmBoot
                         // gspRmParams: target, bootArgsOffset
        put(0x28, &(self.libos_args_target as u32).to_le_bytes());
        put(0x30, &self.libos_args_offset.to_le_bytes());
    }
}

#[cfg(test)]
pub(crate) mod tests;
