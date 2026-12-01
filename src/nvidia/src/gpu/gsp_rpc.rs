//! GSP-RM RPC message header (`_nv054965rm` / `_nv054967rm`) and message queue
//! element framing (`GSP_MSG_QUEUE_ELEMENT`) for Turing/Ampere/Ada/Hopper/Blackwell.
//!
//! Zero-allocation, `no_std`, bounds-checked wire encoding/decoding matching
//! `nv-kernel.o_binary` (580.178.04).
use nv_rs_abi::NvStatus;

/// `rpc_message_header_v` byte size (`0x20`).
pub const RPC_HEADER_BYTES: usize = 0x20;
/// `header_version` written by `_nv054965rm` (`3 << 24`).
pub const RPC_HEADER_VERSION: u32 = 0x0300_0000;
/// `signature` written by `_nv054965rm` (`"VRPC"` little-endian).
pub const RPC_SIGNATURE: u32 = 0x4350_5256;
/// Sentinel stored in `rpc_result` and `rpc_result_private` before dispatch.
pub const RPC_RESULT_SENTINEL: u32 = 0xffff_ffff;

/// `GSP_MSG_QUEUE_ELEMENT` header size (`0x30` bytes: 16B `authTagBuffer`, 16B `aadBuffer`,
/// 4B `checkSum`, 4B `seqNum`, 4B `elemCount`, 4B `reserved`; verified in `_nv000343rm`
/// and `_nv000342rm` `[A]`).
pub const MSG_ELEM_HEADER_BYTES: usize = 0x30;
/// Maximum `rpc_message_header_v.length` accepted by `_nv000343rm` / `_nv000342rm` (`0xffd0`,
/// so `MSG_ELEM_HEADER_BYTES + rpc.length <= 0x10000` = 64 KiB = 16 pages `[A]`).
pub const RPC_MAX_LENGTH: usize = 0xffd0;
/// GSP-RM queue element page stride (`4 KiB`).
pub const MSG_PAGE_BYTES: usize = 0x1000;
/// `NV_PGSP_QUEUE_HEAD(0)` BAR0 doorbell register (`_nv034199rm`/`_nv041429rm`, stride 8, count 8 `[A]`).
pub const NV_PGSP_QUEUE_HEAD_0: u32 = 0x0011_0c00;
/// `NV_PGSP_QUEUE_TAIL(0)` BAR0 command-queue tail register (`_nv034199rm`, stride 8, count 8 `[A]`).
pub const NV_PGSP_CMDQ_TAIL_0: u32 = 0x0011_0c04;
/// `NV_PGSP_MSGQ_HEAD(0)` BAR0 status-queue head register (`_nv034199rm`, stride 8, count 8 `[A]`).
pub const NV_PGSP_QUEUE_TAIL_0: u32 = 0x0011_0c80;
/// `NV_PGSP_MSGQ_TAIL(0)` BAR0 status-queue tail register (`_nv034199rm`, stride 8, count 8 `[A]`).
pub const NV_PGSP_MSGQ_TAIL_0: u32 = 0x0011_0c84;
/// Maximum GSP queue count verified in `_nv041429rm` (`queue_id < 8`).
pub const GSP_QUEUE_COUNT: u32 = 8;

/// Computes `NV_PGSP_QUEUE_HEAD(queue_id)` matching `_nv041429rm` (`0x110c00 + queue_id * 8`).
pub const fn cmdq_head_reg(queue_id: u32) -> Option<u32> {
    if queue_id < GSP_QUEUE_COUNT {
        Some(NV_PGSP_QUEUE_HEAD_0 + queue_id * 8)
    } else {
        None
    }
}

/// Computes `NV_PGSP_MSGQ_HEAD(queue_id)` matching `_nv034199rm` (`0x110c80 + queue_id * 8`).
pub const fn msgq_head_reg(queue_id: u32) -> Option<u32> {
    if queue_id < GSP_QUEUE_COUNT {
        Some(NV_PGSP_QUEUE_TAIL_0 + queue_id * 8)
    } else {
        None
    }
}

/// GSP-RM wire protocol ABI version (`R580` = 580.178.04 legacy 0x30 XOR-checksum framing;
/// `R620` = 620.70.06 MCTP + NVDM + GMCAPI framing from `message_queue_priv.h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GspAbiVersion {
    /// NVIDIA 580.178.04 (`0x30`-byte `GSP_MSG_QUEUE_ELEMENT` with XOR-fold checksum).
    R580,
    /// NVIDIA 620.70.06 (MCTP + NVDM transport header, optional 16B CC AEAD tag, GMCAPI + vGPU RPC).
    R620,
}

/// Default GSP-RM ABI for Turing–Blackwell–Rubin (`620.70.06`).
pub const DEFAULT_GSP_ABI: GspAbiVersion = GspAbiVersion::R620;

impl GspAbiVersion {
    /// Parses the `gsp_abi` module parameter, which takes only `580` or `620`.
    ///
    /// Anything else is rejected rather than coerced: the value selects how bytes
    /// are framed on the GSP queues, so a typo must not silently switch protocols.
    pub const fn from_module_param(value: u32) -> Option<Self> {
        match value {
            580 => Some(Self::R580),
            620 => Some(Self::R620),
            _ => None,
        }
    }
}

/// 620.70.06 MCTP/NVDM framing constants (`mctp_format.h`, `nvdm_format.h`, `message_queue_priv.h`).
pub const MCTP_MAGIC: u32 = 0x4d43_5450; // "MCTP"
pub const MCTP_MAGIC_SEEN: u32 = 0x5345_454e; // "SEEN"
pub const MCTP_HEADER_VERSION_1: u32 = 0x1;
pub const MCTP_MSG_HEADER_TYPE_VENDOR_PCI: u32 = 0x7e;
pub const MCTP_MSG_HEADER_VENDOR_ID_NV: u32 = 0x10de;
pub const NVDM_TYPE_RM_RPC: u8 = 0x25;
pub const NVDM_TYPE_GMCAPI: u8 = 0x26;
/// `GSP_MSG_QUEUE_ELEMENT_SIZE_NO_ENCRYPTION` (`16B MCTP/NVDM + 8B nvdmPayloadSize/reserved = 24B`).
pub const MSG_ELEM_HDR_620_NO_ENC: usize = 0x18;
/// `GSP_MSG_QUEUE_ELEMENT_SIZE_WITH_ENCRYPTION` (`24B + 16B authTag = 40B`).
pub const MSG_ELEM_HDR_620_WITH_ENC: usize = 0x28;
/// `GSP_MSG_QUEUE_ELEMENT_ENCRYPTION_OFFSET` (`+0x20`, start of encrypted region).
pub const MSG_ELEM_620_ENC_OFFSET: usize = 0x20;
/// `sizeof(GMCAPI_HEADER)` (`0x28` = 40 bytes: `command`, `size`, `sequence`, `union`, `reserved[5]`).
pub const GMCAPI_HEADER_BYTES: usize = 0x28;
pub const GMCAPI_HEADER_COMMAND_ID_MASK: u32 = 0x00ff_ffff;
pub const GMCAPI_HEADER_COMMAND_FLAGS_RESPONSE: u32 = 0x0100_0000;

/// Exact 620.70.06 `GMCAPI_COMMANDS` IDs (`gmcapi_table.h`, category `GSP_MGMT = 0x01`).
pub mod gmcapi_cmd {
    pub const GSP_INIT: u32 = 0x0001_0001;
    pub const EXEC_GENERIC_BOOTLOADER: u32 = 0x0001_0002;
    pub const EXEC_HS_BINARY: u32 = 0x0001_0003;
    pub const GSP_SUSPEND: u32 = 0x0001_0004;
    pub const GSP_RESUME_DONE: u32 = 0x0001_0005;
}

/// Exact `mctpCreateTransportHeader(som, eom, seid, deid, seq)` (`mctp_format.h:82`).
#[inline]
pub const fn mctp_create_transport_header(som: u8, eom: u8, seid: u8, deid: u8, seq: u8) -> u32 {
    (MCTP_HEADER_VERSION_1 & 0xf)
        | (((deid as u32) & 0xff) << 8)
        | (((seid as u32) & 0xff) << 16)
        | (((seq as u32) & 0x3) << 28)
        | (((eom as u32) & 0x1) << 30)
        | (((som as u32) & 0x1) << 31)
}

/// Exact `mctpCreateNvdmHeader(nvdmType)` (`mctp_format.h:112`).
#[inline]
pub const fn mctp_create_nvdm_header(nvdm_type: u8) -> u32 {
    (MCTP_MSG_HEADER_TYPE_VENDOR_PCI & 0x7f)
        | ((MCTP_MSG_HEADER_VENDOR_ID_NV & 0xffff) << 8)
        | ((nvdm_type as u32) << 24)
}

/// Extracts `MCTP_HEADER_VERSION` (bits `3:0`).
#[inline]
pub const fn mctp_header_version(hdr: u32) -> u8 {
    (hdr & 0xf) as u8
}

/// Extracts `MCTP_MSG_HEADER_VENDOR_ID` (bits `23:8`).
#[inline]
pub const fn nvdm_header_vendor_id(hdr: u32) -> u16 {
    ((hdr >> 8) & 0xffff) as u16
}

/// Extracts `MCTP_MSG_HEADER_NVDM_TYPE` (bits `31:24`).
#[inline]
pub const fn nvdm_header_type(hdr: u32) -> u8 {
    ((hdr >> 24) & 0xff) as u8
}

/// Exact 580.178.04 & 620.70.06 `NV_VGPU_MSG_FUNCTION_*` IDs (`rpc_global_enums.h`).
pub mod func {
    pub const NOP: u32 = 0x00;
    pub const SET_GUEST_SYSTEM_INFO: u32 = 0x01;
    pub const ALLOC_ROOT: u32 = 0x02;
    pub const ALLOC_DEVICE: u32 = 0x03;
    pub const ALLOC_MEMORY: u32 = 0x04;
    pub const ALLOC_CTX_DMA: u32 = 0x05;
    pub const ALLOC_CHANNEL_DMA: u32 = 0x06;
    pub const MAP_MEMORY: u32 = 0x07;
    pub const BIND_CTX_DMA: u32 = 0x08;
    pub const ALLOC_OBJECT: u32 = 0x09;
    pub const FREE: u32 = 0x0a;
    pub const LOG: u32 = 0x0b;
    pub const ALLOC_VIDMEM: u32 = 0x0c;
    pub const UNMAP_MEMORY: u32 = 0x0d;
    pub const MAP_MEMORY_DMA: u32 = 0x0e;
    pub const UNMAP_MEMORY_DMA: u32 = 0x0f;
    pub const ALLOC_SUBDEVICE: u32 = 0x13;
    pub const DUP_OBJECT: u32 = 0x15;
    pub const IDLE_CHANNELS: u32 = 0x16;
    pub const UNLOADING_GUEST_DRIVER: u32 = 0x2f;
    pub const GET_GSP_STATIC_INFO: u32 = 0x41;
    pub const UPDATE_BAR_PDE: u32 = 0x46;
    pub const CONTINUATION_RECORD: u32 = 0x47;
    pub const GSP_SET_SYSTEM_INFO: u32 = 0x48;
    pub const SET_REGISTRY: u32 = 0x49;
    pub const GSP_INIT_POST_OBJGPU: u32 = 0x4a;
    pub const SUBDEV_EVENT_SET_NOTIFICATION: u32 = 0x4b;
    pub const GSP_RM_CONTROL: u32 = 0x4c;
    pub const GSP_RM_ALLOC: u32 = 0x67;
    // 620.70.06 additions (`rpc_global_enums.h`):
    pub const INIT_GSP_TRACE_CRASH_BUFFER: u32 = 228;
    pub const CTRL_GPU_SET_MIGRATION_BLOCK: u32 = 229;
    pub const CTRL_FIFO_VGPU_SWRUNLIST_SUBMIT: u32 = 230;
    pub const CTRL_FIFO_VGPU_SWRUNLIST_CHANNEL_UPDATE: u32 = 231;
    pub const SEND_GUEST_STUN_COMPLETION: u32 = 232;
    pub const NUM_FUNCTIONS_620: u32 = 233;
}

/// Exact 580.178.04 & 620.70.06 `NV_VGPU_MSG_EVENT_*` IDs (`rpc_global_enums.h`).
pub mod event {
    pub const FIRST_EVENT: u32 = 0x1000;
    pub const GSP_INIT_DONE: u32 = 0x1001;
    pub const GSP_RUN_CPU_SEQUENCER: u32 = 0x1002;
    pub const POST_EVENT: u32 = 0x1003;
    pub const RC_TRIGGERED: u32 = 0x1004;
    pub const MMU_FAULT_QUEUED: u32 = 0x1005;
    pub const OS_ERROR_LOG: u32 = 0x1006;
    pub const UCODE_LIBOS_PRINT: u32 = 0x100c;
    pub const GSP_LOCKDOWN_NOTICE: u32 = 0x101c;
    pub const GSP_POST_NOCAT_RECORD: u32 = 0x1020;
    pub const FECS_ERROR: u32 = 0x1021;
    pub const RECOVERY_ACTION: u32 = 0x1022;
    pub const TRIGGER_BUGCHECK: u32 = 0x1023;
    pub const NUM_EVENTS: u32 = 0x1024;
    // 620.70.06 additions (`rpc_global_enums.h`):
    pub const BIND_BAR2: u32 = 0x1024;
    pub const FORCED_DRIVER_SHUTDOWN: u32 = 0x1025;
    pub const GSP_LOAD_EXEC_GENERIC_BOOTLOADER: u32 = 0x1026;
    pub const GSP_LOAD_EXEC_HS_BINARY: u32 = 0x1027;
    pub const UPDATE_GRID_DISPLAYLESS_PARAMS: u32 = 0x1028;
    pub const PMU_HALTED: u32 = 0x1029;
    pub const ECC_POSSIBLE_ERR_FAST_PATH: u32 = 0x102a;
    pub const NVLINK_TRAFFIC_QUIESCE_NOTIFY: u32 = 0x102b;
    pub const GPU_GFM_STATE_CHANGE: u32 = 0x102c;
    pub const NVLINK_ABM_FABRIC_HEALTH_MASK_UPDATE: u32 = 0x102d;
    pub const NUM_EVENTS_620: u32 = 0x102e;
}

/// GSP-RM boot RPC phase progression (`GSP_SET_SYSTEM_INFO` -> `SET_REGISTRY` ->
/// `GSP_INIT_DONE` -> `GET_GSP_STATIC_INFO` -> `GSP_INIT_POST_OBJGPU` -> `Ready`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BootPhase {
    Reset,
    SystemInfoSent,
    RegistrySent,
    InitDoneReceived,
    StaticInfoReceived,
    Ready,
}

impl BootPhase {
    /// Returns the next outbound RPC function expected in this boot phase, if any.
    pub const fn next_outbound_rpc(self) -> Option<u32> {
        match self {
            Self::Reset => Some(func::GSP_SET_SYSTEM_INFO),
            Self::SystemInfoSent => Some(func::SET_REGISTRY),
            Self::RegistrySent => None, // waiting for GSP_INIT_DONE event
            Self::InitDoneReceived => Some(func::GET_GSP_STATIC_INFO),
            Self::StaticInfoReceived => Some(func::GSP_INIT_POST_OBJGPU),
            Self::Ready => None,
        }
    }

    /// Advances the boot phase after an outbound RPC completes or an inbound event arrives.
    pub const fn advance(self, msg_id: u32) -> Option<Self> {
        match (self, msg_id) {
            (Self::Reset, func::GSP_SET_SYSTEM_INFO) => Some(Self::SystemInfoSent),
            (Self::SystemInfoSent, func::SET_REGISTRY) => Some(Self::RegistrySent),
            (Self::RegistrySent, event::GSP_INIT_DONE) => Some(Self::InitDoneReceived),
            (Self::InitDoneReceived, func::GET_GSP_STATIC_INFO) => Some(Self::StaticInfoReceived),
            (Self::StaticInfoReceived, func::GSP_INIT_POST_OBJGPU) => Some(Self::Ready),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    BufferTooSmall,
    BadVersion,
    BadSignature,
    BadLength,
    BadChecksum,
    QueueFull,
    StaleMessage,
}

/// Exact 32-byte `rpc_message_header_v` initialized by `_nv054965rm` / `_nv054967rm`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RpcHeader {
    pub header_version: u32,
    pub signature: u32,
    pub length: u32,
    pub function: u32,
    pub rpc_result: u32,
    pub rpc_result_private: u32,
    pub sequence: u32,
    pub cpu_rm_gfid: u32,
}

impl RpcHeader {
    /// Constructs a new outbound RPC header matching `_nv054965rm`.
    pub const fn request(function: u32, payload_bytes: u32, sequence: u32, gfid: u32) -> Self {
        Self {
            header_version: RPC_HEADER_VERSION,
            signature: RPC_SIGNATURE,
            length: payload_bytes.saturating_add(RPC_HEADER_BYTES as u32),
            function,
            rpc_result: RPC_RESULT_SENTINEL,
            rpc_result_private: RPC_RESULT_SENTINEL,
            sequence,
            cpu_rm_gfid: gfid,
        }
    }

    pub fn encode(&self, out: &mut [u8]) -> Result<(), Error> {
        if out.len() < RPC_HEADER_BYTES {
            return Err(Error::BufferTooSmall);
        }
        out[0..4].copy_from_slice(&self.header_version.to_le_bytes());
        out[4..8].copy_from_slice(&self.signature.to_le_bytes());
        out[8..12].copy_from_slice(&self.length.to_le_bytes());
        out[12..16].copy_from_slice(&self.function.to_le_bytes());
        out[16..20].copy_from_slice(&self.rpc_result.to_le_bytes());
        out[20..24].copy_from_slice(&self.rpc_result_private.to_le_bytes());
        out[24..28].copy_from_slice(&self.sequence.to_le_bytes());
        out[28..32].copy_from_slice(&self.cpu_rm_gfid.to_le_bytes());
        Ok(())
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() < RPC_HEADER_BYTES {
            return Err(Error::BufferTooSmall);
        }
        let rd =
            |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
        let hdr = Self {
            header_version: rd(0),
            signature: rd(4),
            length: rd(8),
            function: rd(12),
            rpc_result: rd(16),
            rpc_result_private: rd(20),
            sequence: rd(24),
            cpu_rm_gfid: rd(28),
        };
        if hdr.header_version != RPC_HEADER_VERSION {
            return Err(Error::BadVersion);
        }
        if hdr.signature != RPC_SIGNATURE {
            return Err(Error::BadSignature);
        }
        if (hdr.length as usize) < RPC_HEADER_BYTES {
            return Err(Error::BadLength);
        }
        Ok(hdr)
    }

    pub const fn status(&self) -> NvStatus {
        NvStatus(self.rpc_result)
    }
}

/// Computes the 32-bit folded 64-bit XOR checksum used by `GSP_MSG_QUEUE_ELEMENT`.
pub fn message_checksum(bytes: &[u8]) -> u32 {
    let mut acc = 0u64;
    let (chunks, rem) = bytes.as_chunks::<8>();
    for chunk in chunks {
        acc ^= u64::from_le_bytes(*chunk);
    }
    if !rem.is_empty() {
        let mut tail = 0u64;
        for (i, &b) in rem.iter().enumerate() {
            tail |= u64::from(b) << (i * 8);
        }
        acc ^= tail;
    }
    (acc as u32) ^ ((acc >> 32) as u32)
}

/// Writes a `GSP_MSG_QUEUE_ELEMENT` header (`0x30` bytes) + `RpcHeader` (`0x20` bytes) + `payload`
/// into `frame`, returning the total byte length (`0x30 + 0x20 + payload.len()`) and element count.
///
/// Exact layout and 64-bit XOR-fold checksum match `_nv000343rm` (`GspMsgQueueSendCommand` `[A]`).
pub fn pack_message(
    frame: &mut [u8],
    seq_num: u32,
    rpc: &RpcHeader,
    payload: &[u8],
) -> Result<(usize, u32), Error> {
    let rpc_len = rpc.length as usize;
    if !(RPC_HEADER_BYTES..=RPC_MAX_LENGTH).contains(&rpc_len) {
        return Err(Error::BadLength);
    }
    let total = MSG_ELEM_HEADER_BYTES
        .checked_add(RPC_HEADER_BYTES)
        .and_then(|n| n.checked_add(payload.len()))
        .ok_or(Error::BadLength)?;
    if frame.len() < total || rpc_len != RPC_HEADER_BYTES + payload.len() {
        return Err(Error::BufferTooSmall);
    }
    for b in &mut frame[..MSG_ELEM_HEADER_BYTES] {
        *b = core::hint::black_box(0);
    }
    let elem_count = total.div_ceil(MSG_PAGE_BYTES) as u32;
    // Offset +0x24 = seq_num, +0x28 = elem_count; +0x20 = checksum (filled after RPC+payload).
    frame[0x24..0x28].copy_from_slice(&seq_num.to_le_bytes());
    frame[0x28..0x2c].copy_from_slice(&elem_count.to_le_bytes());
    rpc.encode(&mut frame[MSG_ELEM_HEADER_BYTES..MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES])?;
    for (dst, &src) in frame[MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES..total]
        .iter_mut()
        .zip(payload.iter())
    {
        *dst = core::hint::black_box(src);
    }
    // `_nv000343rm` zero-pads any trailing non-8-byte tail and XOR-folds from +0x00..total.
    let aligned_total = (total + 7) & !7;
    if frame.len() >= aligned_total {
        for b in &mut frame[total..aligned_total] {
            *b = core::hint::black_box(0);
        }
    }
    let csum = message_checksum(&frame[0..total]);
    frame[0x20..0x24].copy_from_slice(&csum.to_le_bytes());
    Ok((total, elem_count))
}

/// Verifies checksum and decodes a `GSP_MSG_QUEUE_ELEMENT` frame into `(seq_num, RpcHeader, payload)`.
///
/// Exact validation order and checksum range match `_nv000342rm` (`GspMsgQueueReceiveStatusMessage` `[A]`).
pub fn unpack_message(frame: &[u8]) -> Result<(u32, RpcHeader, &[u8]), Error> {
    if frame.len() < MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES {
        return Err(Error::BufferTooSmall);
    }
    let rpc = RpcHeader::decode(&frame[MSG_ELEM_HEADER_BYTES..])?;
    let rpc_len = rpc.length as usize;
    if !(RPC_HEADER_BYTES..=RPC_MAX_LENGTH).contains(&rpc_len) {
        return Err(Error::BadLength);
    }
    let total = MSG_ELEM_HEADER_BYTES
        .checked_add(rpc_len)
        .ok_or(Error::BadLength)?;
    if total > frame.len() {
        return Err(Error::BadLength);
    }
    // XORing the entire region from +0x00..total including the stored checksum must yield 0.
    if message_checksum(&frame[0..total]) != 0 {
        return Err(Error::BadChecksum);
    }
    let seq_num = u32::from_le_bytes([frame[0x24], frame[0x25], frame[0x26], frame[0x27]]);
    Ok((
        seq_num,
        rpc,
        &frame[MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES..total],
    ))
}

/// 40-byte `GMCAPI_HEADER` (`gmcapi_base.h`, 620.70.06).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GmcApiHeader {
    pub command: u32,
    pub size: u32,
    pub sequence: u64,
    /// `max_response_size` on requests; `NV_STATUS` on responses.
    pub param: u32,
}

impl GmcApiHeader {
    pub const fn request(command: u32, size: u32, sequence: u64, max_response_size: u32) -> Self {
        Self {
            command: command & GMCAPI_HEADER_COMMAND_ID_MASK,
            size,
            sequence,
            param: max_response_size,
        }
    }

    pub const fn response(command: u32, size: u32, sequence: u64, status: u32) -> Self {
        Self {
            command: (command & GMCAPI_HEADER_COMMAND_ID_MASK)
                | GMCAPI_HEADER_COMMAND_FLAGS_RESPONSE,
            size,
            sequence,
            param: status,
        }
    }

    pub const fn is_response(&self) -> bool {
        (self.command & GMCAPI_HEADER_COMMAND_FLAGS_RESPONSE) != 0
    }

    pub const fn command_id(&self) -> u32 {
        self.command & GMCAPI_HEADER_COMMAND_ID_MASK
    }

    pub fn encode(&self, out: &mut [u8]) -> Result<(), Error> {
        if out.len() < GMCAPI_HEADER_BYTES {
            return Err(Error::BufferTooSmall);
        }
        out[0x00..0x04].copy_from_slice(&self.command.to_le_bytes());
        out[0x04..0x08].copy_from_slice(&self.size.to_le_bytes());
        out[0x08..0x10].copy_from_slice(&self.sequence.to_le_bytes());
        out[0x10..0x14].copy_from_slice(&self.param.to_le_bytes());
        for b in &mut out[0x14..GMCAPI_HEADER_BYTES] {
            *b = core::hint::black_box(0);
        }
        Ok(())
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() < GMCAPI_HEADER_BYTES {
            return Err(Error::BufferTooSmall);
        }
        Ok(Self {
            command: u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            size: u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
            sequence: u64::from_le_bytes([
                bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14],
                bytes[15],
            ]),
            param: u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]),
        })
    }
}

/// Packs a 620.70.06 MCTP+NVDM `GSP_MSG_QUEUE_ELEMENT` frame carrying a vGPU RPC
/// (`NVDM_TYPE_RM_RPC = 0x25`), matching `GspMsgQueueSendCommand` (`message_queue_cpu.c:483`).
pub fn pack_message_620(
    frame: &mut [u8],
    nvdm_type: u8,
    rpc: &RpcHeader,
    payload: &[u8],
    encrypted: bool,
    auth_tag: Option<&[u8; 16]>,
) -> Result<(usize, u32), Error> {
    let hdr_bytes = if encrypted {
        MSG_ELEM_HDR_620_WITH_ENC
    } else {
        MSG_ELEM_HDR_620_NO_ENC
    };
    let rpc_len = rpc.length as usize;
    if !(RPC_HEADER_BYTES..=RPC_MAX_LENGTH).contains(&rpc_len) {
        return Err(Error::BadLength);
    }
    if rpc_len != RPC_HEADER_BYTES + payload.len() {
        return Err(Error::BufferTooSmall);
    }
    let total = hdr_bytes.checked_add(rpc_len).ok_or(Error::BadLength)?;
    let elem_count = total.div_ceil(MSG_PAGE_BYTES) as u32;
    let mctp_payload_size = if encrypted {
        (elem_count as usize) * MSG_PAGE_BYTES
    } else {
        total
    };
    if frame.len() < total {
        return Err(Error::BufferTooSmall);
    }
    for b in &mut frame[..hdr_bytes] {
        *b = core::hint::black_box(0);
    }
    frame[0x00..0x04].copy_from_slice(&MCTP_MAGIC.to_le_bytes());
    frame[0x04..0x08].copy_from_slice(&(mctp_payload_size as u32).to_le_bytes());
    frame[0x08..0x0c].copy_from_slice(&mctp_create_transport_header(1, 1, 0, 0, 0).to_le_bytes());
    frame[0x0c..0x10].copy_from_slice(&mctp_create_nvdm_header(nvdm_type).to_le_bytes());
    if encrypted {
        if let Some(tag) = auth_tag {
            for (dst, &src) in frame[0x10..0x20].iter_mut().zip(tag.iter()) {
                *dst = core::hint::black_box(src);
            }
        }
        frame[0x20..0x24].copy_from_slice(&(rpc_len as u32).to_le_bytes());
        frame[0x24..0x28].copy_from_slice(&0u32.to_le_bytes());
    } else {
        frame[0x10..0x14].copy_from_slice(&(rpc_len as u32).to_le_bytes());
        frame[0x14..0x18].copy_from_slice(&0u32.to_le_bytes());
    }
    rpc.encode(&mut frame[hdr_bytes..hdr_bytes + RPC_HEADER_BYTES])?;
    for (dst, &src) in frame[hdr_bytes + RPC_HEADER_BYTES..total]
        .iter_mut()
        .zip(payload.iter())
    {
        *dst = core::hint::black_box(src);
    }
    Ok((total, elem_count))
}

/// Validates and unpacks a 620.70.06 MCTP+NVDM `GSP_MSG_QUEUE_ELEMENT` frame carrying
/// a vGPU RPC (`NVDM_TYPE_RM_RPC`), matching `GspMsgQueueReceiveStatus` (`message_queue_cpu.c:634`).
pub fn unpack_message_620(frame: &[u8], encrypted: bool) -> Result<(u8, RpcHeader, &[u8]), Error> {
    let hdr_bytes = if encrypted {
        MSG_ELEM_HDR_620_WITH_ENC
    } else {
        MSG_ELEM_HDR_620_NO_ENC
    };
    if frame.len() < hdr_bytes + RPC_HEADER_BYTES {
        return Err(Error::BufferTooSmall);
    }
    let magic = u32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
    if magic == MCTP_MAGIC_SEEN {
        return Err(Error::StaleMessage);
    }
    if magic != MCTP_MAGIC {
        return Err(Error::BadSignature);
    }
    let mctp_payload_size = u32::from_le_bytes([frame[4], frame[5], frame[6], frame[7]]) as usize;
    let mctp_hdr = u32::from_le_bytes([frame[8], frame[9], frame[10], frame[11]]);
    let nvdm_hdr = u32::from_le_bytes([frame[12], frame[13], frame[14], frame[15]]);
    if mctp_header_version(mctp_hdr) != MCTP_HEADER_VERSION_1 as u8 {
        return Err(Error::BadVersion);
    }
    if nvdm_header_vendor_id(nvdm_hdr) != MCTP_MSG_HEADER_VENDOR_ID_NV as u16 {
        return Err(Error::BadSignature);
    }
    if mctp_payload_size < hdr_bytes || mctp_payload_size > frame.len() {
        return Err(Error::BadLength);
    }
    let nvdm_size_off = if encrypted { 0x20 } else { 0x10 };
    let nvdm_size = u32::from_le_bytes([
        frame[nvdm_size_off],
        frame[nvdm_size_off + 1],
        frame[nvdm_size_off + 2],
        frame[nvdm_size_off + 3],
    ]) as usize;
    let rpc = RpcHeader::decode(&frame[hdr_bytes..])?;
    let rpc_len = rpc.length as usize;
    if !(RPC_HEADER_BYTES..=RPC_MAX_LENGTH).contains(&rpc_len) || rpc_len > nvdm_size {
        return Err(Error::BadLength);
    }
    let total = hdr_bytes.checked_add(rpc_len).ok_or(Error::BadLength)?;
    if total > frame.len() {
        return Err(Error::BadLength);
    }
    Ok((
        nvdm_header_type(nvdm_hdr),
        rpc,
        &frame[hdr_bytes + RPC_HEADER_BYTES..total],
    ))
}

/// Ring-buffer page arithmetic for one GSP-RM command or status queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueueRing {
    pub pages: u32,
    pub read_ptr: u32,
    pub write_ptr: u32,
}

impl QueueRing {
    pub const fn new(pages: u32) -> Self {
        Self {
            pages,
            read_ptr: 0,
            write_ptr: 0,
        }
    }

    /// Number of free 4 KiB pages available (one sentinel page reserved so full != empty).
    pub const fn free_pages(&self) -> u32 {
        if self.pages <= 1 {
            return 0;
        }
        let used = (self.write_ptr.wrapping_add(self.pages) - self.read_ptr) % self.pages;
        self.pages - 1 - used
    }

    /// Advances `write_ptr` by `elem_pages` if space is available, returning the start page index.
    pub fn reserve(&mut self, elem_pages: u32) -> Result<u32, Error> {
        if elem_pages == 0 || elem_pages > self.free_pages() {
            return Err(Error::QueueFull);
        }
        let start = self.write_ptr;
        self.write_ptr = (self.write_ptr + elem_pages) % self.pages;
        Ok(start)
    }

    /// Advances `read_ptr` by `elem_pages` after consuming a message.
    pub fn consume(&mut self, elem_pages: u32) {
        if self.pages != 0 {
            self.read_ptr = (self.read_ptr + elem_pages) % self.pages;
        }
    }
}

/// Fixed header byte size of `GSP_RM_CONTROL` (`func::GSP_RM_CONTROL = 0x4c`, `_nv054869rm`).
pub const RM_CONTROL_HEADER_BYTES: usize = 0x28;
/// Fixed header byte size of `GSP_RM_ALLOC` (`func::GSP_RM_ALLOC = 0x67`, `_nv054866rm`).
pub const RM_ALLOC_HEADER_BYTES: usize = 0x20;
/// Fixed payload byte size of `FREE` (`func::FREE = 0x0a`, `_nv054889rm`).
pub const FREE_PAYLOAD_BYTES: usize = 0x10;
/// Fixed payload byte size of `DUP_OBJECT` (`func::DUP_OBJECT = 0x15`, `_nv054887rm`).
pub const DUP_OBJECT_PAYLOAD_BYTES: usize = 0x1c;

/// Exact 40-byte `rpc_gsp_rm_control_v03_00` header (`_nv054869rm` `[A]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmControlHeader {
    pub client: u32,      // +0x00 (RPC +0x20)
    pub object: u32,      // +0x04 (RPC +0x24)
    pub cmd: u32,         // +0x08 (RPC +0x28)
    pub status: u32,      // +0x0c (RPC +0x2c)
    pub params_size: u32, // +0x10 (RPC +0x30)
}

impl RmControlHeader {
    pub fn encode(&self, params: &[u8], out: &mut [u8]) -> Result<usize, Error> {
        let total = RM_CONTROL_HEADER_BYTES
            .checked_add(params.len())
            .ok_or(Error::BadLength)?;
        if out.len() < total || self.params_size as usize != params.len() {
            return Err(Error::BufferTooSmall);
        }
        for b in &mut out[..RM_CONTROL_HEADER_BYTES] {
            *b = core::hint::black_box(0);
        }
        out[0x00..0x04].copy_from_slice(&self.client.to_le_bytes());
        out[0x04..0x08].copy_from_slice(&self.object.to_le_bytes());
        out[0x08..0x0c].copy_from_slice(&self.cmd.to_le_bytes());
        out[0x0c..0x10].copy_from_slice(&self.status.to_le_bytes());
        out[0x10..0x14].copy_from_slice(&self.params_size.to_le_bytes());
        out[RM_CONTROL_HEADER_BYTES..total].copy_from_slice(params);
        Ok(total)
    }

    pub fn decode(bytes: &[u8]) -> Result<(Self, &[u8]), Error> {
        if bytes.len() < RM_CONTROL_HEADER_BYTES {
            return Err(Error::BufferTooSmall);
        }
        let rd =
            |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
        let hdr = Self {
            client: rd(0x00),
            object: rd(0x04),
            cmd: rd(0x08),
            status: rd(0x0c),
            params_size: rd(0x10),
        };
        let total = RM_CONTROL_HEADER_BYTES
            .checked_add(hdr.params_size as usize)
            .ok_or(Error::BadLength)?;
        if total > bytes.len() {
            return Err(Error::BadLength);
        }
        Ok((hdr, &bytes[RM_CONTROL_HEADER_BYTES..total]))
    }
}

/// Exact 32-byte `rpc_gsp_rm_alloc_v03_00` header (`_nv054866rm` `[A]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmAllocHeader {
    pub client: u32,      // +0x00 (RPC +0x20)
    pub parent: u32,      // +0x04 (RPC +0x24)
    pub object: u32,      // +0x08 (RPC +0x28)
    pub class: u32,       // +0x0c (RPC +0x2c)
    pub status: u32,      // +0x10 (RPC +0x30)
    pub params_size: u32, // +0x14 (RPC +0x34)
}

impl RmAllocHeader {
    pub fn encode(&self, params: &[u8], out: &mut [u8]) -> Result<usize, Error> {
        let total = RM_ALLOC_HEADER_BYTES
            .checked_add(params.len())
            .ok_or(Error::BadLength)?;
        if out.len() < total || self.params_size as usize != params.len() {
            return Err(Error::BufferTooSmall);
        }
        for b in &mut out[..RM_ALLOC_HEADER_BYTES] {
            *b = core::hint::black_box(0);
        }
        out[0x00..0x04].copy_from_slice(&self.client.to_le_bytes());
        out[0x04..0x08].copy_from_slice(&self.parent.to_le_bytes());
        out[0x08..0x0c].copy_from_slice(&self.object.to_le_bytes());
        out[0x0c..0x10].copy_from_slice(&self.class.to_le_bytes());
        out[0x10..0x14].copy_from_slice(&self.status.to_le_bytes());
        out[0x14..0x18].copy_from_slice(&self.params_size.to_le_bytes());
        out[RM_ALLOC_HEADER_BYTES..total].copy_from_slice(params);
        Ok(total)
    }

    pub fn decode(bytes: &[u8]) -> Result<(Self, &[u8]), Error> {
        if bytes.len() < RM_ALLOC_HEADER_BYTES {
            return Err(Error::BufferTooSmall);
        }
        let rd =
            |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
        let hdr = Self {
            client: rd(0x00),
            parent: rd(0x04),
            object: rd(0x08),
            class: rd(0x0c),
            status: rd(0x10),
            params_size: rd(0x14),
        };
        let total = RM_ALLOC_HEADER_BYTES
            .checked_add(hdr.params_size as usize)
            .ok_or(Error::BadLength)?;
        if total > bytes.len() {
            return Err(Error::BadLength);
        }
        Ok((hdr, &bytes[RM_ALLOC_HEADER_BYTES..total]))
    }
}

/// Exact 16-byte `FREE` payload (`_nv054889rm` `[A]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FreePayload {
    pub client: u32, // +0x00
    pub parent: u32, // +0x04 (always 0 in _nv054889rm)
    pub object: u32, // +0x08
    pub status: u32, // +0x0c
}

impl FreePayload {
    pub fn encode(&self, out: &mut [u8]) -> Result<usize, Error> {
        if out.len() < FREE_PAYLOAD_BYTES {
            return Err(Error::BufferTooSmall);
        }
        out[0x00..0x04].copy_from_slice(&self.client.to_le_bytes());
        out[0x04..0x08].copy_from_slice(&self.parent.to_le_bytes());
        out[0x08..0x0c].copy_from_slice(&self.object.to_le_bytes());
        out[0x0c..0x10].copy_from_slice(&self.status.to_le_bytes());
        Ok(FREE_PAYLOAD_BYTES)
    }
}

/// Exact 28-byte `DUP_OBJECT` payload (`_nv054887rm` `[A]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DupObjectPayload {
    pub client: u32,     // +0x00
    pub parent: u32,     // +0x04
    pub object: u32,     // +0x08
    pub client_src: u32, // +0x0c
    pub object_src: u32, // +0x10
    pub flags: u32,      // +0x14
    pub status: u32,     // +0x18
}

impl DupObjectPayload {
    pub fn encode(&self, out: &mut [u8]) -> Result<usize, Error> {
        if out.len() < DUP_OBJECT_PAYLOAD_BYTES {
            return Err(Error::BufferTooSmall);
        }
        out[0x00..0x04].copy_from_slice(&self.client.to_le_bytes());
        out[0x04..0x08].copy_from_slice(&self.parent.to_le_bytes());
        out[0x08..0x0c].copy_from_slice(&self.object.to_le_bytes());
        out[0x0c..0x10].copy_from_slice(&self.client_src.to_le_bytes());
        out[0x10..0x14].copy_from_slice(&self.object_src.to_le_bytes());
        out[0x14..0x18].copy_from_slice(&self.flags.to_le_bytes());
        out[0x18..0x1c].copy_from_slice(&self.status.to_le_bytes());
        Ok(DUP_OBJECT_PAYLOAD_BYTES)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() < DUP_OBJECT_PAYLOAD_BYTES {
            return Err(Error::BufferTooSmall);
        }
        let rd =
            |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
        Ok(Self {
            client: rd(0x00),
            parent: rd(0x04),
            object: rd(0x08),
            client_src: rd(0x0c),
            object_src: rd(0x10),
            flags: rd(0x14),
            status: rd(0x18),
        })
    }
}

fn zero_slice(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        *b = core::hint::black_box(0);
    }
}

fn copy_slice(dst: &mut [u8], src: &[u8]) {
    for (d, &s) in dst.iter_mut().zip(src.iter()) {
        *d = core::hint::black_box(s);
    }
}

fn rd_u16(bytes: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([bytes[off], bytes[off + 1]])
}

fn wr_u16(out: &mut [u8], off: usize, v: u16) {
    let b = v.to_le_bytes();
    out[off] = b[0];
    out[off + 1] = b[1];
}

fn rd_u32(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

fn rd_u64(bytes: &[u8], off: usize) -> u64 {
    u64::from_le_bytes([
        bytes[off],
        bytes[off + 1],
        bytes[off + 2],
        bytes[off + 3],
        bytes[off + 4],
        bytes[off + 5],
        bytes[off + 6],
        bytes[off + 7],
    ])
}

fn wr_u32(out: &mut [u8], off: usize, v: u32) {
    let b = v.to_le_bytes();
    out[off] = b[0];
    out[off + 1] = b[1];
    out[off + 2] = b[2];
    out[off + 3] = b[3];
}

#[allow(clippy::manual_memcpy)]
fn wr_u64(out: &mut [u8], off: usize, v: u64) {
    let b = v.to_le_bytes();
    for i in 0..8 {
        out[off + i] = b[i];
    }
}

/// Fixed payload byte size of `ALLOC_ROOT` (`func::ALLOC_ROOT = 0x02`, `_nv054434rm`).
pub const ALLOC_ROOT_PAYLOAD_BYTES: usize = 0x6c;
/// Fixed header byte size of `ALLOC_MEMORY` (`func::ALLOC_MEMORY = 0x04`, `_nv054409rm`).
pub const ALLOC_MEMORY_HEADER_BYTES: usize = 0x38;
/// Fixed payload byte size of `MAP_MEMORY_DMA` (`func::MAP_MEMORY_DMA = 0x0e`, `_nv054844rm`).
pub const MAP_MEMORY_DMA_PAYLOAD_BYTES: usize = 0x38;
/// Extended payload byte size of `UNLOADING_GUEST_DRIVER` (`func::UNLOADING_GUEST_DRIVER = 0x2f`, `_nv054924rm`).
pub const UNLOADING_GUEST_DRIVER_V1_BYTES: usize = 0x08;
/// Fixed payload byte size of `GSP_SET_SYSTEM_INFO` (`func::GSP_SET_SYSTEM_INFO = 0x48`, `_nv054780rm`).
pub const GSP_SET_SYSTEM_INFO_BYTES: usize = 0x3a8;
/// Offset of `GspSystemInfo.acpiMethodData` (580.178.04, compiler-measured).
pub const GSP_SYSTEM_INFO_ACPI_OFFSET: usize = 0xa0;
/// `sizeof(ACPI_METHOD_DATA)` (580.178.04, compiler-measured); it ends exactly at `+0x344`.
pub const GSP_SYSTEM_INFO_ACPI_BYTES: usize = 0x2a4;
/// Minimum payload byte size of `GSP_POST_NOCAT_RECORD` (`event::GSP_POST_NOCAT_RECORD = 0x1020`, `_nv013982rm`).
pub const GSP_POST_NOCAT_RECORD_MIN_BYTES: usize = 0xb4;

/// Exact 108-byte `ALLOC_ROOT` payload (`func::ALLOC_ROOT = 0x02`, `_nv054434rm` `[A]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AllocRootPayload {
    pub client: u32,             // +0x00 (RPC +0x20)
    pub process_id: u32,         // +0x04 (RPC +0x24)
    pub process_name: [u8; 100], // +0x08..+0x6c (RPC +0x28..+0x8c)
}

impl AllocRootPayload {
    pub fn new(client: u32, process_id: u32, name: &[u8]) -> Self {
        let mut process_name = [0u8; 100];
        let copy_len = name.len().min(99);
        copy_slice(&mut process_name[..copy_len], &name[..copy_len]);
        Self {
            client,
            process_id,
            process_name,
        }
    }

    pub fn encode(&self, out: &mut [u8]) -> Result<usize, Error> {
        if out.len() < ALLOC_ROOT_PAYLOAD_BYTES {
            return Err(Error::BufferTooSmall);
        }
        wr_u32(out, 0x00, self.client);
        wr_u32(out, 0x04, self.process_id);
        copy_slice(&mut out[0x08..0x6c], &self.process_name);
        Ok(ALLOC_ROOT_PAYLOAD_BYTES)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() < ALLOC_ROOT_PAYLOAD_BYTES {
            return Err(Error::BufferTooSmall);
        }
        let mut process_name = [0u8; 100];
        copy_slice(&mut process_name, &bytes[0x08..0x6c]);
        Ok(Self {
            client: rd_u32(bytes, 0x00),
            process_id: rd_u32(bytes, 0x04),
            process_name,
        })
    }
}

/// Exact `ALLOC_MEMORY` (`func::ALLOC_MEMORY = 0x04`) header matching `_nv054409rm` + `_nv013889rm` `[A]`.
///
/// Wire layout (payload after `0x20` RPC header):
/// - `+0x00`: `client`, `+0x04`: `device`, `+0x08`: `memory`, `+0x0c`: `class`
/// - `+0x10`: `flags`, `+0x14`: `pte_adjust`, `+0x18`: `format`, `+0x20`: `length` (u64)
/// - `+0x28`: `page_count` (u32)
/// - `+0x30`: `pte_desc` (`+0x30`: `idr_flags & 0xfc`, `+0x32`: `num_ptes: u16`, `+0x38..`: `[u64; page_count]` PFNs `pa >> 12`)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AllocMemoryHeader {
    pub client: u32,
    pub device: u32,
    pub memory: u32,
    pub class: u32,
    pub flags: u32,
    pub pte_adjust: u32,
    pub format: u32,
    pub length: u64,
    pub page_count: u32,
}

impl AllocMemoryHeader {
    /// Encodes header + PTE descriptor + `page_addrs` (physical addresses shifted right by 12,
    /// matching `_nv013889rm` `*(u64*)(pbVar5 + i*8 + 8) = pa[i] >> 12`).
    pub fn encode(&self, page_addrs: &[u64], out: &mut [u8]) -> Result<usize, Error> {
        if self.page_count as usize != page_addrs.len() || page_addrs.len() > u16::MAX as usize {
            return Err(Error::BadLength);
        }
        let pte_bytes = page_addrs.len().checked_mul(8).ok_or(Error::BadLength)?;
        let total = ALLOC_MEMORY_HEADER_BYTES
            .checked_add(pte_bytes)
            .ok_or(Error::BadLength)?;
        if out.len() < total {
            return Err(Error::BufferTooSmall);
        }
        zero_slice(&mut out[..ALLOC_MEMORY_HEADER_BYTES]);
        wr_u32(out, 0x00, self.client);
        wr_u32(out, 0x04, self.device);
        wr_u32(out, 0x08, self.memory);
        wr_u32(out, 0x0c, self.class);
        wr_u32(out, 0x10, self.flags);
        wr_u32(out, 0x14, self.pte_adjust);
        wr_u32(out, 0x18, self.format);
        wr_u64(out, 0x20, self.length);
        wr_u32(out, 0x28, self.page_count);
        // PTE descriptor at +0x30 (RPC +0x50): idr=0 (& 0xfc), numPtes at +0x32 (u16).
        let num_ptes = (page_addrs.len() as u16).to_le_bytes();
        out[0x32] = num_ptes[0];
        out[0x33] = num_ptes[1];
        for (i, &pa) in page_addrs.iter().enumerate() {
            wr_u64(out, ALLOC_MEMORY_HEADER_BYTES + i * 8, pa >> 12);
        }
        Ok(total)
    }

    pub fn decode(bytes: &[u8]) -> Result<(Self, usize), Error> {
        if bytes.len() < ALLOC_MEMORY_HEADER_BYTES {
            return Err(Error::BufferTooSmall);
        }
        let hdr = Self {
            client: rd_u32(bytes, 0x00),
            device: rd_u32(bytes, 0x04),
            memory: rd_u32(bytes, 0x08),
            class: rd_u32(bytes, 0x0c),
            flags: rd_u32(bytes, 0x10),
            pte_adjust: rd_u32(bytes, 0x14),
            format: rd_u32(bytes, 0x18),
            length: rd_u64(bytes, 0x20),
            page_count: rd_u32(bytes, 0x28),
        };
        let num_ptes = u16::from_le_bytes([bytes[0x32], bytes[0x33]]) as usize;
        let total = ALLOC_MEMORY_HEADER_BYTES
            .checked_add(num_ptes.checked_mul(8).ok_or(Error::BadLength)?)
            .ok_or(Error::BadLength)?;
        if total > bytes.len() {
            return Err(Error::BadLength);
        }
        Ok((hdr, num_ptes))
    }
}

/// Exact 56-byte `MAP_MEMORY_DMA` payload (`func::MAP_MEMORY_DMA = 0x0e`, `_nv054844rm` `[A]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapMemoryDmaPayload {
    pub client: u32,     // +0x00 (RPC +0x20)
    pub device: u32,     // +0x04 (RPC +0x24)
    pub dma: u32,        // +0x08 (RPC +0x28)
    pub memory: u32,     // +0x0c (RPC +0x2c)
    pub offset: u64,     // +0x10 (RPC +0x30)
    pub length: u64,     // +0x18 (RPC +0x38)
    pub flags: u32,      // +0x20 (RPC +0x40)
    pub dma_offset: u64, // +0x28 (RPC +0x48, in/out)
}

impl MapMemoryDmaPayload {
    pub fn encode(&self, out: &mut [u8]) -> Result<usize, Error> {
        if out.len() < MAP_MEMORY_DMA_PAYLOAD_BYTES {
            return Err(Error::BufferTooSmall);
        }
        zero_slice(&mut out[..MAP_MEMORY_DMA_PAYLOAD_BYTES]);
        wr_u32(out, 0x00, self.client);
        wr_u32(out, 0x04, self.device);
        wr_u32(out, 0x08, self.dma);
        wr_u32(out, 0x0c, self.memory);
        wr_u64(out, 0x10, self.offset);
        wr_u64(out, 0x18, self.length);
        wr_u32(out, 0x20, self.flags);
        wr_u64(out, 0x28, self.dma_offset);
        Ok(MAP_MEMORY_DMA_PAYLOAD_BYTES)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() < MAP_MEMORY_DMA_PAYLOAD_BYTES {
            return Err(Error::BufferTooSmall);
        }
        Ok(Self {
            client: rd_u32(bytes, 0x00),
            device: rd_u32(bytes, 0x04),
            dma: rd_u32(bytes, 0x08),
            memory: rd_u32(bytes, 0x0c),
            offset: rd_u64(bytes, 0x10),
            length: rd_u64(bytes, 0x18),
            flags: rd_u32(bytes, 0x20),
            dma_offset: rd_u64(bytes, 0x28),
        })
    }
}

/// Exact `UNLOADING_GUEST_DRIVER` payload (`func::UNLOADING_GUEST_DRIVER = 0x2f`):
/// - v0 (`_nv054923rm`): 0 bytes
/// - v1 (`_nv054924rm`): 8 bytes (`in_pm_transition`, `gc6_entering`, `new_level`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnloadingGuestDriverPayload {
    pub in_pm_transition: bool, // +0x00
    pub gc6_entering: bool,     // +0x01
    pub new_level: u32,         // +0x04
}

impl UnloadingGuestDriverPayload {
    pub fn encode_v1(&self, out: &mut [u8]) -> Result<usize, Error> {
        if out.len() < UNLOADING_GUEST_DRIVER_V1_BYTES {
            return Err(Error::BufferTooSmall);
        }
        zero_slice(&mut out[..UNLOADING_GUEST_DRIVER_V1_BYTES]);
        out[0x00] = u8::from(self.in_pm_transition);
        out[0x01] = u8::from(self.gc6_entering);
        wr_u32(out, 0x04, self.new_level);
        Ok(UNLOADING_GUEST_DRIVER_V1_BYTES)
    }

    pub fn decode_v1(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() < UNLOADING_GUEST_DRIVER_V1_BYTES {
            return Err(Error::BufferTooSmall);
        }
        Ok(Self {
            in_pm_transition: bytes[0x00] != 0,
            gc6_entering: bytes[0x01] != 0,
            new_level: rd_u32(bytes, 0x04),
        })
    }
}

/// `BUSINFO` (`g_chipset_nvoc.h`): 10 bytes, `u16` aligned.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GspBusInfo {
    pub device_id: u16,    // +0x0
    pub vendor_id: u16,    // +0x2
    pub subdevice_id: u16, // +0x4
    pub subvendor_id: u16, // +0x6
    pub revision_id: u8,   // +0x8
}

impl GspBusInfo {
    fn encode_at(&self, out: &mut [u8], off: usize) {
        wr_u16(out, off, self.device_id);
        wr_u16(out, off + 0x2, self.vendor_id);
        wr_u16(out, off + 0x4, self.subdevice_id);
        wr_u16(out, off + 0x6, self.subvendor_id);
        out[off + 0x8] = self.revision_id;
    }

    fn decode_at(bytes: &[u8], off: usize) -> Self {
        Self {
            device_id: rd_u16(bytes, off),
            vendor_id: rd_u16(bytes, off + 0x2),
            subdevice_id: rd_u16(bytes, off + 0x4),
            subvendor_id: rd_u16(bytes, off + 0x6),
            revision_id: bytes[off + 0x8],
        }
    }
}

/// `GSP_VF_INFO` (`gsp_static_config.h`): 0x28 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GspVfInfo {
    pub total_vfs: u32,             // +0x00
    pub first_vf_offset: u32,       // +0x04
    pub first_vf_bar0_address: u64, // +0x08
    pub first_vf_bar1_address: u64, // +0x10
    pub first_vf_bar2_address: u64, // +0x18
    pub b64bit_bar0: bool,          // +0x20
    pub b64bit_bar1: bool,          // +0x21
    pub b64bit_bar2: bool,          // +0x22
}

impl GspVfInfo {
    fn encode_at(&self, out: &mut [u8], off: usize) {
        wr_u32(out, off, self.total_vfs);
        wr_u32(out, off + 0x04, self.first_vf_offset);
        wr_u64(out, off + 0x08, self.first_vf_bar0_address);
        wr_u64(out, off + 0x10, self.first_vf_bar1_address);
        wr_u64(out, off + 0x18, self.first_vf_bar2_address);
        out[off + 0x20] = u8::from(self.b64bit_bar0);
        out[off + 0x21] = u8::from(self.b64bit_bar1);
        out[off + 0x22] = u8::from(self.b64bit_bar2);
    }

    fn decode_at(bytes: &[u8], off: usize) -> Self {
        Self {
            total_vfs: rd_u32(bytes, off),
            first_vf_offset: rd_u32(bytes, off + 0x04),
            first_vf_bar0_address: rd_u64(bytes, off + 0x08),
            first_vf_bar1_address: rd_u64(bytes, off + 0x10),
            first_vf_bar2_address: rd_u64(bytes, off + 0x18),
            b64bit_bar0: bytes[off + 0x20] != 0,
            b64bit_bar1: bytes[off + 0x21] != 0,
            b64bit_bar2: bytes[off + 0x22] != 0,
        }
    }
}

/// `GSP_SET_SYSTEM_INFO` payload (`func::GSP_SET_SYSTEM_INFO = 0x48`): the 580.178.04
/// `GspSystemInfo` (`src/nvidia/inc/kernel/gpu/gsp/gsp_static_config.h`, 0x3a8 bytes),
/// filled by NVIDIA's `rpcGspSetSystemInfo_v17_00` (`src/kernel/vgpu/rpc.c`).
///
/// Offsets are compiler-measured from the open 580.178.04 header [S]
/// (`tools/oracle_gsp_595.py`), and the encoder is checked byte-for-byte against C-built images
/// in `testdata/gsp_system_info_580.golden`.
///
/// `acpiMethodData` (`ACPI_METHOD_DATA`, `+0xa0..+0x344`) is not modelled field by field: 580
/// copies `pGpu->acpiMethodData` into it whole. [`Self::encode_with_acpi`] passes that cache
/// through as raw bytes, and [`Self::encode`] sends zero. A zero `bValid` tells GSP-RM there is
/// no ACPI method data (`gpu.c` checks `bValid` before it uses any of it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GspSetSystemInfo {
    pub gpu_phys_addr: u64,                      // +0x000 gpuPhysAddr (BAR0)
    pub gpu_phys_fb_addr: u64,                   // +0x008 gpuPhysFbAddr (BAR1)
    pub gpu_phys_inst_addr: u64,                 // +0x010 gpuPhysInstAddr (BAR2/3)
    pub gpu_phys_io_addr: u64,                   // +0x018 gpuPhysIoAddr
    pub nv_domain_bus_device_func: u64,          // +0x020 nvDomainBusDeviceFunc
    pub sim_access_buf_phys_addr: u64,           // +0x028 simAccessBufPhysAddr
    pub notify_op_shared_surface_phys_addr: u64, // +0x030 notifyOpSharedSurfacePhysAddr
    pub pcie_atomics_op_mask: u64,               // +0x038 pcieAtomicsOpMask
    pub console_mem_size: u64,                   // +0x040 consoleMemSize
    pub max_user_va: u64,                        // +0x048 maxUserVa
    pub pci_config_mirror_base: u32,             // +0x050 pciConfigMirrorBase
    pub pci_config_mirror_size: u32,             // +0x054 pciConfigMirrorSize
    /// `(device_id << 16) | vendor_id`, as cached in `pGpu->idInfo.PCIDeviceID`.
    pub pci_device_id: u32, // +0x058 PCIDeviceID
    pub pci_sub_device_id: u32,                  // +0x05c PCISubDeviceID
    pub pci_revision_id: u32,                    // +0x060 PCIRevisionID
    pub pcie_atomics_cpl_device_cap_mask: u32,   // +0x064 pcieAtomicsCplDeviceCapMask
    pub oor_arch: u8,                            // +0x068 oorArch
    pub cl_pdb_properties: u64,                  // +0x070 clPdbProperties
    pub chipset: u32,                            // +0x078 Chipset
    pub gpu_behind_bridge: bool,                 // +0x07c bGpuBehindBridge
    pub flr_supported: bool,                     // +0x07d bFlrSupported
    pub b64b_bar0_supported: bool,               // +0x07e b64bBar0Supported
    pub mnoc_available: bool,                    // +0x07f bMnocAvailable
    pub chipset_l1ss_enable: u32,                // +0x080 chipsetL1ssEnable
    pub upstream_l0s_unsupported: bool,          // +0x084 bUpstreamL0sUnsupported
    pub upstream_l1_unsupported: bool,           // +0x085 bUpstreamL1Unsupported
    pub upstream_l1_por_supported: bool,         // +0x086 bUpstreamL1PorSupported
    pub upstream_l1_por_mobile_only: bool,       // +0x087 bUpstreamL1PorMobileOnly
    pub system_has_mux: bool,                    // +0x088 bSystemHasMux
    pub upstream_address_valid: u8,              // +0x089 upstreamAddressValid
    pub fhb_bus_info: GspBusInfo,                // +0x08a FHBBusInfo
    pub chipset_id_info: GspBusInfo,             // +0x094 chipsetIDInfo
    // +0x0a0..+0x344 acpiMethodData: raw bytes via encode_with_acpi, zero via encode (see above).
    pub hypervisor_type: u32,                      // +0x344 hypervisorType
    pub virtual_config_bits: u16,                  // +0x348 virtualConfigBits
    pub is_passthru: bool,                         // +0x34a bIsPassthru
    pub sys_timer_offset_ns: u64,                  // +0x350 sysTimerOffsetNs
    pub gsp_vf_info: GspVfInfo,                    // +0x358 gspVFInfo
    pub is_primary: bool,                          // +0x380 bIsPrimary
    pub is_unix_hdmi_frl_compliance_enabled: bool, // +0x381 bIsUnixHdmiFrlComplianceEnabled
    pub is_grid_build: bool,                       // +0x382 isGridBuild
    pub pcie_link_cap: u32,                        // +0x384 pcieConfigReg.linkCap
    pub grid_build_csp: u32,                       // +0x388 gridBuildCsp
    pub preserve_video_memory_allocations: bool,   // +0x38c bPreserveVideoMemoryAllocations
    pub tdr_event_supported: bool,                 // +0x38d bTdrEventSupported
    pub feature_stretch_vblank_capable: bool,      // +0x38e bFeatureStretchVblankCapable
    pub enable_dynamic_granularity_page_arrays: bool, // +0x38f bEnableDynamicGranularityPageArrays
    pub clock_boost_supported: bool,               // +0x390 bClockBoostSupported
    pub host_page_size: u64,                       // +0x398 hostPageSize
    pub is_cmc_based_hws: bool,                    // +0x3a0 bIsCmcBasedHws
    pub gsp_nocat_enabled: bool,                   // +0x3a1 bGspNocatEnabled
    pub s0ix_support: bool,                        // +0x3a2 bS0ixSupport
    pub window_channel_always_mapped: bool,        // +0x3a3 bWindowChannelAlwaysMapped
}

impl GspSetSystemInfo {
    /// Encodes with `acpiMethodData` all zero (`bValid = 0`).
    pub fn encode(&self, out: &mut [u8]) -> Result<usize, Error> {
        self.encode_with_acpi(None, out)
    }

    /// Encodes with `acpi_method_data` (exactly [`GSP_SYSTEM_INFO_ACPI_BYTES`] bytes of a 580
    /// `ACPI_METHOD_DATA`) copied verbatim to `+0xa0`, or zero when `None`.
    pub fn encode_with_acpi(
        &self,
        acpi_method_data: Option<&[u8]>,
        out: &mut [u8],
    ) -> Result<usize, Error> {
        if out.len() < GSP_SET_SYSTEM_INFO_BYTES {
            return Err(Error::BufferTooSmall);
        }
        if acpi_method_data.is_some_and(|a| a.len() != GSP_SYSTEM_INFO_ACPI_BYTES) {
            return Err(Error::BadLength);
        }
        let out = &mut out[..GSP_SET_SYSTEM_INFO_BYTES];
        zero_slice(out);
        if let Some(acpi) = acpi_method_data {
            copy_slice(
                &mut out[GSP_SYSTEM_INFO_ACPI_OFFSET
                    ..GSP_SYSTEM_INFO_ACPI_OFFSET + GSP_SYSTEM_INFO_ACPI_BYTES],
                acpi,
            );
        }
        wr_u64(out, 0x000, self.gpu_phys_addr);
        wr_u64(out, 0x008, self.gpu_phys_fb_addr);
        wr_u64(out, 0x010, self.gpu_phys_inst_addr);
        wr_u64(out, 0x018, self.gpu_phys_io_addr);
        wr_u64(out, 0x020, self.nv_domain_bus_device_func);
        wr_u64(out, 0x028, self.sim_access_buf_phys_addr);
        wr_u64(out, 0x030, self.notify_op_shared_surface_phys_addr);
        wr_u64(out, 0x038, self.pcie_atomics_op_mask);
        wr_u64(out, 0x040, self.console_mem_size);
        wr_u64(out, 0x048, self.max_user_va);
        wr_u32(out, 0x050, self.pci_config_mirror_base);
        wr_u32(out, 0x054, self.pci_config_mirror_size);
        wr_u32(out, 0x058, self.pci_device_id);
        wr_u32(out, 0x05c, self.pci_sub_device_id);
        wr_u32(out, 0x060, self.pci_revision_id);
        wr_u32(out, 0x064, self.pcie_atomics_cpl_device_cap_mask);
        out[0x068] = self.oor_arch;
        wr_u64(out, 0x070, self.cl_pdb_properties);
        wr_u32(out, 0x078, self.chipset);
        out[0x07c] = u8::from(self.gpu_behind_bridge);
        out[0x07d] = u8::from(self.flr_supported);
        out[0x07e] = u8::from(self.b64b_bar0_supported);
        out[0x07f] = u8::from(self.mnoc_available);
        wr_u32(out, 0x080, self.chipset_l1ss_enable);
        out[0x084] = u8::from(self.upstream_l0s_unsupported);
        out[0x085] = u8::from(self.upstream_l1_unsupported);
        out[0x086] = u8::from(self.upstream_l1_por_supported);
        out[0x087] = u8::from(self.upstream_l1_por_mobile_only);
        out[0x088] = u8::from(self.system_has_mux);
        out[0x089] = self.upstream_address_valid;
        self.fhb_bus_info.encode_at(out, 0x08a);
        self.chipset_id_info.encode_at(out, 0x094);
        wr_u32(out, 0x344, self.hypervisor_type);
        wr_u16(out, 0x348, self.virtual_config_bits);
        out[0x34a] = u8::from(self.is_passthru);
        wr_u64(out, 0x350, self.sys_timer_offset_ns);
        self.gsp_vf_info.encode_at(out, 0x358);
        out[0x380] = u8::from(self.is_primary);
        out[0x381] = u8::from(self.is_unix_hdmi_frl_compliance_enabled);
        out[0x382] = u8::from(self.is_grid_build);
        wr_u32(out, 0x384, self.pcie_link_cap);
        wr_u32(out, 0x388, self.grid_build_csp);
        out[0x38c] = u8::from(self.preserve_video_memory_allocations);
        out[0x38d] = u8::from(self.tdr_event_supported);
        out[0x38e] = u8::from(self.feature_stretch_vblank_capable);
        out[0x38f] = u8::from(self.enable_dynamic_granularity_page_arrays);
        out[0x390] = u8::from(self.clock_boost_supported);
        wr_u64(out, 0x398, self.host_page_size);
        out[0x3a0] = u8::from(self.is_cmc_based_hws);
        out[0x3a1] = u8::from(self.gsp_nocat_enabled);
        out[0x3a2] = u8::from(self.s0ix_support);
        out[0x3a3] = u8::from(self.window_channel_always_mapped);
        Ok(GSP_SET_SYSTEM_INFO_BYTES)
    }

    /// The raw `acpiMethodData` bytes of an encoded payload.
    pub fn acpi_method_data(bytes: &[u8]) -> Result<&[u8], Error> {
        if bytes.len() < GSP_SET_SYSTEM_INFO_BYTES {
            return Err(Error::BufferTooSmall);
        }
        Ok(&bytes
            [GSP_SYSTEM_INFO_ACPI_OFFSET..GSP_SYSTEM_INFO_ACPI_OFFSET + GSP_SYSTEM_INFO_ACPI_BYTES])
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() < GSP_SET_SYSTEM_INFO_BYTES {
            return Err(Error::BufferTooSmall);
        }
        Ok(Self {
            gpu_phys_addr: rd_u64(bytes, 0x000),
            gpu_phys_fb_addr: rd_u64(bytes, 0x008),
            gpu_phys_inst_addr: rd_u64(bytes, 0x010),
            gpu_phys_io_addr: rd_u64(bytes, 0x018),
            nv_domain_bus_device_func: rd_u64(bytes, 0x020),
            sim_access_buf_phys_addr: rd_u64(bytes, 0x028),
            notify_op_shared_surface_phys_addr: rd_u64(bytes, 0x030),
            pcie_atomics_op_mask: rd_u64(bytes, 0x038),
            console_mem_size: rd_u64(bytes, 0x040),
            max_user_va: rd_u64(bytes, 0x048),
            pci_config_mirror_base: rd_u32(bytes, 0x050),
            pci_config_mirror_size: rd_u32(bytes, 0x054),
            pci_device_id: rd_u32(bytes, 0x058),
            pci_sub_device_id: rd_u32(bytes, 0x05c),
            pci_revision_id: rd_u32(bytes, 0x060),
            pcie_atomics_cpl_device_cap_mask: rd_u32(bytes, 0x064),
            oor_arch: bytes[0x068],
            cl_pdb_properties: rd_u64(bytes, 0x070),
            chipset: rd_u32(bytes, 0x078),
            gpu_behind_bridge: bytes[0x07c] != 0,
            flr_supported: bytes[0x07d] != 0,
            b64b_bar0_supported: bytes[0x07e] != 0,
            mnoc_available: bytes[0x07f] != 0,
            chipset_l1ss_enable: rd_u32(bytes, 0x080),
            upstream_l0s_unsupported: bytes[0x084] != 0,
            upstream_l1_unsupported: bytes[0x085] != 0,
            upstream_l1_por_supported: bytes[0x086] != 0,
            upstream_l1_por_mobile_only: bytes[0x087] != 0,
            system_has_mux: bytes[0x088] != 0,
            upstream_address_valid: bytes[0x089],
            fhb_bus_info: GspBusInfo::decode_at(bytes, 0x08a),
            chipset_id_info: GspBusInfo::decode_at(bytes, 0x094),
            hypervisor_type: rd_u32(bytes, 0x344),
            virtual_config_bits: rd_u16(bytes, 0x348),
            is_passthru: bytes[0x34a] != 0,
            sys_timer_offset_ns: rd_u64(bytes, 0x350),
            gsp_vf_info: GspVfInfo::decode_at(bytes, 0x358),
            is_primary: bytes[0x380] != 0,
            is_unix_hdmi_frl_compliance_enabled: bytes[0x381] != 0,
            is_grid_build: bytes[0x382] != 0,
            pcie_link_cap: rd_u32(bytes, 0x384),
            grid_build_csp: rd_u32(bytes, 0x388),
            preserve_video_memory_allocations: bytes[0x38c] != 0,
            tdr_event_supported: bytes[0x38d] != 0,
            feature_stretch_vblank_capable: bytes[0x38e] != 0,
            enable_dynamic_granularity_page_arrays: bytes[0x38f] != 0,
            clock_boost_supported: bytes[0x390] != 0,
            host_page_size: rd_u64(bytes, 0x398),
            is_cmc_based_hws: bytes[0x3a0] != 0,
            gsp_nocat_enabled: bytes[0x3a1] != 0,
            s0ix_support: bytes[0x3a2] != 0,
            window_channel_always_mapped: bytes[0x3a3] != 0,
        })
    }
}

/// `PACKED_REGISTRY_ENTRY` value type matching `_nv053902rm` (`1=DWORD, 2=BINARY, 3=STRING`).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistryEntryType {
    None = 0,
    Dword = 1,
    Binary = 2,
    String = 3,
}

/// One registry key/value pair for `SET_REGISTRY` (`func::SET_REGISTRY = 0x49`,
/// `_nv054909rm` + `_nv000813rm` + `_nv053902rm` `[A]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistryValue<'a> {
    Dword(u32),
    Binary(&'a [u8]),
    String(&'a [u8]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegistryEntry<'a> {
    pub name: &'a str,
    pub value: RegistryValue<'a>,
}

/// Computes the exact `PACKED_REGISTRY_TABLE` byte size matching `_nv000813rm`.
pub fn packed_registry_size(entries: &[RegistryEntry<'_>]) -> Result<usize, Error> {
    let mut total = 8usize
        .checked_add(entries.len().checked_mul(16).ok_or(Error::BadLength)?)
        .ok_or(Error::BadLength)?;
    for entry in entries {
        total = total
            .checked_add(entry.name.len())
            .and_then(|n| n.checked_add(1))
            .ok_or(Error::BadLength)?;
        match entry.value {
            RegistryValue::Dword(_) => {}
            RegistryValue::Binary(b) | RegistryValue::String(b) => {
                total = total.checked_add(b.len()).ok_or(Error::BadLength)?;
            }
        }
    }
    Ok(total)
}

/// Encodes `PACKED_REGISTRY_TABLE` for `SET_REGISTRY` (`0x49`) matching `_nv000813rm` + `_nv053902rm` `[A]`.
pub fn encode_packed_registry(
    entries: &[RegistryEntry<'_>],
    out: &mut [u8],
) -> Result<usize, Error> {
    let total = packed_registry_size(entries)?;
    if out.len() < total {
        return Err(Error::BufferTooSmall);
    }
    zero_slice(&mut out[..total]);
    wr_u32(out, 0x00, total as u32);
    wr_u32(out, 0x04, entries.len() as u32);
    let mut data_off = 8 + entries.len() * 16;
    for (idx, entry) in entries.iter().enumerate() {
        let eoff = 8 + idx * 16;
        let name_bytes = entry.name.as_bytes();
        wr_u32(out, eoff, data_off as u32);
        copy_slice(&mut out[data_off..data_off + name_bytes.len()], name_bytes);
        out[data_off + name_bytes.len()] = 0;
        data_off += name_bytes.len() + 1;
        match entry.value {
            RegistryValue::Dword(v) => {
                out[eoff + 4] = RegistryEntryType::Dword as u8;
                wr_u32(out, eoff + 8, v);
                wr_u32(out, eoff + 12, 4);
            }
            RegistryValue::Binary(b) => {
                out[eoff + 4] = RegistryEntryType::Binary as u8;
                if !b.is_empty() {
                    wr_u32(out, eoff + 8, data_off as u32);
                    wr_u32(out, eoff + 12, b.len() as u32);
                    copy_slice(&mut out[data_off..data_off + b.len()], b);
                    data_off += b.len();
                }
            }
            RegistryValue::String(s) => {
                out[eoff + 4] = RegistryEntryType::String as u8;
                if !s.is_empty() {
                    wr_u32(out, eoff + 8, data_off as u32);
                    wr_u32(out, eoff + 12, s.len() as u32);
                    copy_slice(&mut out[data_off..data_off + s.len()], s);
                    data_off += s.len();
                }
            }
        }
    }
    Ok(total)
}

/// Feature-unlock registry configuration sent to GSP-RM in `SET_REGISTRY` (`0x49`).
///
/// Matches community `geforce-dynbar1-p2p` / `tinygrad/open-gpu-kernel-modules` unlock keys:
/// - `EnableResizableBar = 1`
/// - `RMDynBar1P2PEnable = 1` (dynamic BAR1 P2P even when VRAM > BAR1 aperture)
/// - `RMDisableFeatureDisablement = 1`
/// - `RMForceP2PType = 2` (BAR1 P2P)
/// - `RMRestrictProfilingToAdminUsers = 0` (unprivileged CUPTI / `ncu` / `nsys`)
/// - `RMEnableEcc = 0` (when `disable_ecc = true`)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GspUnlockRegistryConfig {
    pub enable_resizable_bar: bool,
    pub enable_dyn_bar1_p2p: bool,
    pub unpriv_profiling: bool,
    pub disable_ecc: bool,
}

impl Default for GspUnlockRegistryConfig {
    fn default() -> Self {
        Self {
            enable_resizable_bar: true,
            enable_dyn_bar1_p2p: true,
            unpriv_profiling: true,
            disable_ecc: false,
        }
    }
}

/// Encodes the default `nvdriver` GSP-RM unlock registry table into `out`.
pub fn pack_unlock_registry(cfg: GspUnlockRegistryConfig, out: &mut [u8]) -> Result<usize, Error> {
    let mut entries = [RegistryEntry {
        name: "",
        value: RegistryValue::Dword(0),
    }; 6];
    let mut n = 0usize;
    if cfg.enable_resizable_bar {
        entries[n] = RegistryEntry {
            name: "EnableResizableBar",
            value: RegistryValue::Dword(1),
        };
        n += 1;
    }
    if cfg.enable_dyn_bar1_p2p {
        entries[n] = RegistryEntry {
            name: "RMDynBar1P2PEnable",
            value: RegistryValue::Dword(1),
        };
        n += 1;
        entries[n] = RegistryEntry {
            name: "RMDisableFeatureDisablement",
            value: RegistryValue::Dword(1),
        };
        n += 1;
        entries[n] = RegistryEntry {
            name: "RMForceP2PType",
            value: RegistryValue::Dword(2),
        };
        n += 1;
    }
    if cfg.unpriv_profiling {
        entries[n] = RegistryEntry {
            name: "RMRestrictProfilingToAdminUsers",
            value: RegistryValue::Dword(0),
        };
        n += 1;
    }
    if cfg.disable_ecc {
        entries[n] = RegistryEntry {
            name: "RMEnableEcc",
            value: RegistryValue::Dword(0),
        };
        n += 1;
    }
    encode_packed_registry(&entries[..n], out)
}

/// Decoded `GSP_POST_NOCAT_RECORD` (`event::GSP_POST_NOCAT_RECORD = 0x1020`, `_nv013982rm` `[A]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GspPostNocatRecord {
    pub timestamp: u64,  // +0x08 (RPC +0x28)
    pub source: u8,      // +0x10 (RPC +0x30)
    pub error_code: u32, // +0x14 (RPC +0x34)
    pub pstate: u32,     // +0x5c (RPC +0x7c)
    pub error_id: u64,   // +0x60 (RPC +0x80)
    pub bugcheck: u32,   // +0xac (RPC +0xcc)
    pub flags: u32,      // +0xb0 (RPC +0xd0)
}

impl GspPostNocatRecord {
    pub fn decode(payload: &[u8]) -> Result<Self, Error> {
        if payload.len() < GSP_POST_NOCAT_RECORD_MIN_BYTES {
            return Err(Error::BufferTooSmall);
        }
        Ok(Self {
            timestamp: rd_u64(payload, 0x08),
            source: payload[0x10],
            error_code: rd_u32(payload, 0x14),
            pstate: rd_u32(payload, 0x5c),
            error_id: rd_u64(payload, 0x60),
            bugcheck: rd_u32(payload, 0xac),
            flags: rd_u32(payload, 0xb0),
        })
    }
}

/// Exact multi-page `CONTINUATION_RECORD` (`func::CONTINUATION_RECORD = 0x47`) fragmentation
/// iterator matching `_nv013893rm` (`rpcSendMessageSplit` `[A]`).
///
/// Splits a complete RPC message (`[RpcHeader (0x20) | payload]`) into one primary packet
/// (`<= max_rpc_bytes`) followed by zero or more `CONTINUATION_RECORD` packets (each carrying
/// up to `max_rpc_bytes - 0x20` continuation payload bytes after a `0x20`-byte `RpcHeader`).
#[derive(Clone, Copy, Debug)]
pub struct ContinuationSplitter<'a> {
    function: u32,
    gfid: u32,
    next_seq: u32,
    max_rpc_bytes: usize,
    payload: &'a [u8],
    offset: usize,
    sent_primary: bool,
}

impl<'a> ContinuationSplitter<'a> {
    pub fn new(
        function: u32,
        payload: &'a [u8],
        start_seq: u32,
        gfid: u32,
        max_rpc_bytes: usize,
    ) -> Result<Self, Error> {
        if max_rpc_bytes <= RPC_HEADER_BYTES || max_rpc_bytes > RPC_MAX_LENGTH {
            return Err(Error::BadLength);
        }
        Ok(Self {
            function,
            gfid,
            next_seq: start_seq,
            max_rpc_bytes,
            payload,
            offset: 0,
            sent_primary: false,
        })
    }

    /// Number of RPC packets (1 primary + N continuation records) required to transmit `payload`.
    pub fn packet_count(&self) -> usize {
        let max_body = self.max_rpc_bytes - RPC_HEADER_BYTES;
        if self.payload.is_empty() {
            1
        } else {
            self.payload.len().div_ceil(max_body)
        }
    }

    /// Yields the next `(RpcHeader, payload_slice)` to pack and transmit on the command queue.
    pub fn next_chunk(&mut self) -> Option<(RpcHeader, &'a [u8])> {
        let max_body = self.max_rpc_bytes - RPC_HEADER_BYTES;
        if !self.sent_primary {
            self.sent_primary = true;
            let take = self.payload.len().min(max_body);
            let slice = &self.payload[..take];
            self.offset = take;
            let seq = self.next_seq;
            self.next_seq = self.next_seq.wrapping_add(1);
            return Some((
                RpcHeader::request(self.function, take as u32, seq, self.gfid),
                slice,
            ));
        }
        if self.offset >= self.payload.len() {
            return None;
        }
        let rem = self.payload.len() - self.offset;
        let take = rem.min(max_body);
        let slice = &self.payload[self.offset..self.offset + take];
        self.offset += take;
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1);
        Some((
            RpcHeader::request(func::CONTINUATION_RECORD, take as u32, seq, self.gfid),
            slice,
        ))
    }
}

/// Exact `CONTINUATION_RECORD` (`0x47`) reassembler matching the receive loop in `_nv013893rm` `[A]`.
#[derive(Clone, Copy, Debug)]
pub struct ContinuationAssembler {
    expected_func: u32,
    expected_seq: u32,
    expected_payload_len: usize,
    received_bytes: usize,
    received_primary: bool,
    primary_status: u32,
}

impl ContinuationAssembler {
    pub const fn new(expected_func: u32, start_seq: u32, expected_payload_len: usize) -> Self {
        Self {
            expected_func,
            expected_seq: start_seq,
            expected_payload_len,
            received_bytes: 0,
            received_primary: false,
            primary_status: RPC_RESULT_SENTINEL,
        }
    }

    pub const fn is_complete(&self) -> bool {
        self.received_primary && self.received_bytes >= self.expected_payload_len
    }

    pub const fn received_bytes(&self) -> usize {
        self.received_bytes
    }

    pub const fn primary_status(&self) -> NvStatus {
        NvStatus(self.primary_status)
    }

    /// Feeds one decoded `(RpcHeader, payload)` packet into `out`, validating function/sequence
    /// progression (`expected_func @ start_seq`, then `CONTINUATION_RECORD @ start_seq + k`).
    pub fn push(&mut self, hdr: &RpcHeader, payload: &[u8], out: &mut [u8]) -> Result<bool, Error> {
        if hdr.sequence != self.expected_seq {
            return Err(Error::BadLength);
        }
        if !self.received_primary {
            if hdr.function != self.expected_func {
                return Err(Error::BadSignature);
            }
            self.received_primary = true;
            self.primary_status = hdr.rpc_result;
        } else if hdr.function != func::CONTINUATION_RECORD {
            return Err(Error::BadSignature);
        }
        let rem = self
            .expected_payload_len
            .saturating_sub(self.received_bytes);
        let take = payload.len().min(rem);
        if self.received_bytes + take > out.len() {
            return Err(Error::BufferTooSmall);
        }
        copy_slice(
            &mut out[self.received_bytes..self.received_bytes + take],
            &payload[..take],
        );
        self.received_bytes += take;
        self.expected_seq = self.expected_seq.wrapping_add(1);
        Ok(self.is_complete())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rpc_header_matches_nv054965rm_layout() {
        let hdr = RpcHeader::request(0xcc, 0x40, 7, 0);
        let mut buf = [0u8; RPC_HEADER_BYTES];
        hdr.encode(&mut buf).unwrap();
        assert_eq!(
            u32::from_le_bytes(buf[0..4].try_into().unwrap()),
            0x0300_0000
        );
        assert_eq!(
            u32::from_le_bytes(buf[4..8].try_into().unwrap()),
            0x4350_5256
        );
        assert_eq!(u32::from_le_bytes(buf[8..12].try_into().unwrap()), 0x60);
        assert_eq!(u32::from_le_bytes(buf[12..16].try_into().unwrap()), 0xcc);
        assert_eq!(
            u32::from_le_bytes(buf[16..20].try_into().unwrap()),
            0xffff_ffff
        );
        assert_eq!(
            u32::from_le_bytes(buf[20..24].try_into().unwrap()),
            0xffff_ffff
        );
        assert_eq!(RpcHeader::decode(&buf).unwrap(), hdr);
    }

    #[test]
    fn pack_and_unpack_roundtrip_and_checksum_detects_corruption() {
        let payload = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99];
        let rpc = RpcHeader::request(0x16, payload.len() as u32, 42, 0);
        let mut frame = [0u8; 256];
        let (total, elems) = pack_message(&mut frame, 9, &rpc, &payload).unwrap();
        assert_eq!(
            total,
            MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES + payload.len()
        );
        assert_eq!(elems, 1);

        let (seq, decoded, body) = unpack_message(&frame[..total]).unwrap();
        assert_eq!(seq, 9);
        assert_eq!(decoded, rpc);
        assert_eq!(body, &payload);

        // Corrupt 1 bit in payload -> BadChecksum.
        frame[MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES] ^= 1;
        assert_eq!(
            unpack_message(&frame[..total]).unwrap_err(),
            Error::BadChecksum
        );
        // Restore payload and corrupt 1 bit in authTagBuffer (+0x00) -> BadChecksum (`_nv000342rm` XORs from +0x00).
        frame[MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES] ^= 1;
        frame[0] ^= 1;
        assert_eq!(
            unpack_message(&frame[..total]).unwrap_err(),
            Error::BadChecksum
        );
        assert_eq!(MSG_ELEM_HEADER_BYTES, 0x30);
        // Oversized RPC (> 0xffd0) rejected matching `_nv000343rm`.
        let big_rpc = RpcHeader::request(0x16, RPC_MAX_LENGTH as u32, 1, 0);
        assert_eq!(
            pack_message(&mut frame, 1, &big_rpc, &[]).unwrap_err(),
            Error::BadLength
        );
    }

    #[test]
    fn queue_ring_wraparound_and_full_detection() {
        let mut q = QueueRing::new(8);
        assert_eq!(q.free_pages(), 7);
        assert_eq!(q.reserve(5).unwrap(), 0);
        assert_eq!(q.free_pages(), 2);
        assert_eq!(q.reserve(3).unwrap_err(), Error::QueueFull);
        q.consume(4);
        assert_eq!(q.free_pages(), 6);
        assert_eq!(q.reserve(5).unwrap(), 5); // wraps past 8 to write_ptr = 2
        assert_eq!(q.write_ptr, 2);
        assert_eq!(q.free_pages(), 1);
    }

    #[test]
    fn gsp_boot_rpc_state_machine_follows_580_sequence() {
        let mut phase = BootPhase::Reset;
        assert_eq!(phase.next_outbound_rpc(), Some(func::GSP_SET_SYSTEM_INFO));
        phase = phase.advance(func::GSP_SET_SYSTEM_INFO).unwrap();
        assert_eq!(phase, BootPhase::SystemInfoSent);
        assert_eq!(phase.next_outbound_rpc(), Some(func::SET_REGISTRY));
        phase = phase.advance(func::SET_REGISTRY).unwrap();
        assert_eq!(phase, BootPhase::RegistrySent);
        assert_eq!(phase.next_outbound_rpc(), None);
        // Out-of-order RPC rejected
        assert_eq!(phase.advance(func::GSP_RM_CONTROL), None);
        // GSP_INIT_DONE event arrives
        phase = phase.advance(event::GSP_INIT_DONE).unwrap();
        assert_eq!(phase, BootPhase::InitDoneReceived);
        phase = phase.advance(func::GET_GSP_STATIC_INFO).unwrap();
        assert_eq!(phase, BootPhase::StaticInfoReceived);
        phase = phase.advance(func::GSP_INIT_POST_OBJGPU).unwrap();
        assert_eq!(phase, BootPhase::Ready);
        assert_eq!(phase.next_outbound_rpc(), None);
    }

    #[test]
    fn gsp_rm_control_and_alloc_payload_codecs_match_580_offsets() {
        let ctrl = RmControlHeader {
            client: 0xc1d0_0001,
            object: 0x0002_0001,
            cmd: 0x2080_1701,
            status: 0,
            params_size: 4,
        };
        let mut buf = [0u8; 64];
        let n = ctrl.encode(&[0xaa, 0xbb, 0xcc, 0xdd], &mut buf).unwrap();
        assert_eq!(n, RM_CONTROL_HEADER_BYTES + 4);
        let (dec, body) = RmControlHeader::decode(&buf[..n]).unwrap();
        assert_eq!(dec, ctrl);
        assert_eq!(body, &[0xaa, 0xbb, 0xcc, 0xdd]);

        let alloc = RmAllocHeader {
            client: 0xc1d0_0001,
            parent: 0x0001_0001,
            object: 0x0002_0001,
            class: 0x2080,
            status: 0,
            params_size: 4,
        };
        let n2 = alloc.encode(&[1, 2, 3, 4], &mut buf).unwrap();
        assert_eq!(n2, RM_ALLOC_HEADER_BYTES + 4);
        let (dec2, body2) = RmAllocHeader::decode(&buf[..n2]).unwrap();
        assert_eq!(dec2, alloc);
        assert_eq!(body2, &[1, 2, 3, 4]);

        let free = FreePayload {
            client: 0xc1d0_0001,
            parent: 0,
            object: 0x0002_0001,
            status: 0,
        };
        assert_eq!(free.encode(&mut buf).unwrap(), FREE_PAYLOAD_BYTES);

        let dup = DupObjectPayload {
            client: 0xc1d0_0002,
            parent: 0x0001_0002,
            object: 0x0003_0001,
            client_src: 0xc1d0_0001,
            object_src: 0x0002_0001,
            flags: 0,
            status: 0,
        };
        assert_eq!(dup.encode(&mut buf).unwrap(), DUP_OBJECT_PAYLOAD_BYTES);
        assert_eq!(DupObjectPayload::decode(&buf).unwrap(), dup);
    }

    #[test]
    fn alloc_root_alloc_memory_map_dma_unload_sysinfo_registry_and_nocat_codecs() {
        let mut buf = [0u8; 1024];

        // 1. ALLOC_ROOT (0x02, 0x6c bytes, _nv054434rm)
        let root = AllocRootPayload::new(0xc1d0_0001, 4242, b"cuda-test");
        let n = root.encode(&mut buf).unwrap();
        assert_eq!(n, ALLOC_ROOT_PAYLOAD_BYTES);
        assert_eq!(AllocRootPayload::decode(&buf[..n]).unwrap(), root);

        // 2. ALLOC_MEMORY (0x04, 0x38 + N*8 bytes, _nv054409rm + _nv013889rm)
        let pages = [0x0000_0001_2345_6000u64, 0x0000_0001_2345_7000u64];
        let amem = AllocMemoryHeader {
            client: 0xc1d0_0001,
            device: 0x0001_0001,
            memory: 0x0002_0001,
            class: 0x003e,
            flags: 0x100,
            pte_adjust: 0,
            format: 0,
            length: 0x2000,
            page_count: 2,
        };
        let n = amem.encode(&pages, &mut buf).unwrap();
        assert_eq!(n, ALLOC_MEMORY_HEADER_BYTES + 16);
        let (dec_amem, num_ptes) = AllocMemoryHeader::decode(&buf[..n]).unwrap();
        assert_eq!(dec_amem, amem);
        assert_eq!(num_ptes, 2);
        assert_eq!(rd_u64(&buf, 0x38), 0x0012_3456);
        assert_eq!(rd_u64(&buf, 0x40), 0x0012_3457);

        // 3. MAP_MEMORY_DMA (0x0e, 0x38 bytes, _nv054844rm)
        let mdma = MapMemoryDmaPayload {
            client: 0xc1d0_0001,
            device: 0x0001_0001,
            dma: 0x0003_0001,
            memory: 0x0002_0001,
            offset: 0x1000,
            length: 0x20000,
            flags: 0x3,
            dma_offset: 0x0000_7f00_0000_0000,
        };
        let n = mdma.encode(&mut buf).unwrap();
        assert_eq!(n, MAP_MEMORY_DMA_PAYLOAD_BYTES);
        assert_eq!(MapMemoryDmaPayload::decode(&buf[..n]).unwrap(), mdma);

        // 4. UNLOADING_GUEST_DRIVER v1 (0x2f, 8 bytes, _nv054924rm)
        let unload = UnloadingGuestDriverPayload {
            in_pm_transition: true,
            gc6_entering: false,
            new_level: 3,
        };
        let n = unload.encode_v1(&mut buf).unwrap();
        assert_eq!(n, UNLOADING_GUEST_DRIVER_V1_BYTES);
        assert_eq!(
            UnloadingGuestDriverPayload::decode_v1(&buf[..n]).unwrap(),
            unload
        );

        // 5. GSP_SET_SYSTEM_INFO (0x48, 0x3a8 bytes; byte-exact check in
        //    gsp_set_system_info_matches_580_header_golden)
        let si = GspSetSystemInfo {
            gpu_phys_addr: 0xfb00_0000,
            gpu_phys_fb_addr: 0x100_0000_0000,
            pci_device_id: 0x2684_10de,
            max_user_va: 0x0000_7fff_ffff_0000,
            host_page_size: 0x1000,
            is_passthru: true,
            ..GspSetSystemInfo::default()
        };
        let n = si.encode(&mut buf).unwrap();
        assert_eq!(n, GSP_SET_SYSTEM_INFO_BYTES);
        assert_eq!(GspSetSystemInfo::decode(&buf[..n]).unwrap(), si);

        // 6. SET_REGISTRY (0x49, _nv000813rm + _nv053902rm)
        let entries = [
            RegistryEntry {
                name: "EnableGpuFirmware",
                value: RegistryValue::Dword(1),
            },
            RegistryEntry {
                name: "RmMsg",
                value: RegistryValue::String(b"all\0"),
            },
        ];
        let n = encode_packed_registry(&entries, &mut buf).unwrap();
        assert_eq!(rd_u32(&buf, 0), n as u32);
        assert_eq!(rd_u32(&buf, 4), 2);
        assert_eq!(buf[8 + 4], RegistryEntryType::Dword as u8);
        assert_eq!(rd_u32(&buf, 8 + 8), 1);
        assert_eq!(rd_u32(&buf, 8 + 12), 4);
        assert_eq!(buf[24 + 4], RegistryEntryType::String as u8);
        assert_eq!(rd_u32(&buf, 24 + 12), 4);

        // 7. GSP_POST_NOCAT_RECORD (0x1020, _nv013982rm)
        let mut nocat = [0u8; GSP_POST_NOCAT_RECORD_MIN_BYTES];
        wr_u64(&mut nocat, 0x08, 0x1122_3344_5566_7788);
        nocat[0x10] = 2;
        wr_u32(&mut nocat, 0x14, 0x65);
        wr_u32(&mut nocat, 0x5c, 8);
        wr_u64(&mut nocat, 0x60, 0xabcd_ef01);
        wr_u32(&mut nocat, 0xac, 0x77);
        wr_u32(&mut nocat, 0xb0, 0x1);
        let dec = GspPostNocatRecord::decode(&nocat).unwrap();
        assert_eq!(dec.timestamp, 0x1122_3344_5566_7788);
        assert_eq!(dec.source, 2);
        assert_eq!(dec.error_code, 0x65);
        assert_eq!(dec.pstate, 8);
        assert_eq!(dec.bugcheck, 0x77);
    }

    #[test]
    fn continuation_record_splitter_and_assembler_roundtrip() {
        let mut payload = [0u8; 300];
        for (i, b) in payload.iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(37).wrapping_add(11);
        }
        // max_rpc_bytes = 0x80 => 0x60 payload bytes per packet => 4 packets (96+96+96+12)
        let mut split =
            ContinuationSplitter::new(func::SET_REGISTRY, &payload, 10, 0, 0x80).unwrap();
        assert_eq!(split.packet_count(), 4);

        let mut asm = ContinuationAssembler::new(func::SET_REGISTRY, 10, payload.len());
        let mut out = [0u8; 300];
        let mut seen = 0usize;
        while let Some((mut hdr, chunk)) = split.next_chunk() {
            if seen == 0 {
                assert_eq!(hdr.function, func::SET_REGISTRY);
                assert_eq!(hdr.sequence, 10);
                hdr.rpc_result = 0;
            } else {
                assert_eq!(hdr.function, func::CONTINUATION_RECORD);
                assert_eq!(hdr.sequence, 10 + seen as u32);
            }
            let done = asm.push(&hdr, chunk, &mut out).unwrap();
            seen += 1;
            assert_eq!(done, seen == 4);
        }
        assert!(asm.is_complete());
        assert_eq!(asm.primary_status(), NvStatus::OK);
        assert_eq!(out, payload);
    }

    #[test]
    fn gsp_abi_module_param_accepts_580_and_620_only() {
        assert_eq!(
            GspAbiVersion::from_module_param(580),
            Some(GspAbiVersion::R580)
        );
        assert_eq!(
            GspAbiVersion::from_module_param(620),
            Some(GspAbiVersion::R620)
        );
        // Everything that is not 580 used to select R620 silently.
        assert_eq!(GspAbiVersion::from_module_param(0), None);
        assert_eq!(GspAbiVersion::from_module_param(1), None);
        assert_eq!(GspAbiVersion::from_module_param(62_073), None);
        assert_eq!(GspAbiVersion::from_module_param(u32::MAX), None);
        // The module default stays 620.70.06 framing.
        assert_eq!(DEFAULT_GSP_ABI, GspAbiVersion::R620);
    }

    #[test]
    fn gsp_620_mctp_nvdm_gmcapi_wire_parity() {
        // Exact mctp_format.h + nvdm_format.h + message_queue_priv.h bitfields.
        let mctp_hdr = mctp_create_transport_header(1, 1, 0, 0, 0);
        assert_eq!(mctp_hdr, 0xc000_0001);
        assert_eq!(mctp_header_version(mctp_hdr), 1);

        let nvdm_rpc = mctp_create_nvdm_header(NVDM_TYPE_RM_RPC);
        assert_eq!(nvdm_rpc, 0x2510_de7e);
        assert_eq!(nvdm_header_vendor_id(nvdm_rpc), 0x10de);
        assert_eq!(nvdm_header_type(nvdm_rpc), 0x25);

        let nvdm_gmc = mctp_create_nvdm_header(NVDM_TYPE_GMCAPI);
        assert_eq!(nvdm_gmc, 0x2610_de7e);

        // Plaintext pack/unpack round-trip.
        let rpc = RpcHeader::request(func::GSP_RM_CONTROL, 8, 7, 0);
        let body = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88];
        let mut frame = [0u8; 4096];
        let (total, elems) =
            pack_message_620(&mut frame, NVDM_TYPE_RM_RPC, &rpc, &body, false, None).unwrap();
        assert_eq!(total, MSG_ELEM_HDR_620_NO_ENC + RPC_HEADER_BYTES + 8);
        assert_eq!(elems, 1);
        let (ty, dec_rpc, dec_body) = unpack_message_620(&frame, false).unwrap();
        assert_eq!(ty, NVDM_TYPE_RM_RPC);
        assert_eq!(dec_rpc, rpc);
        assert_eq!(dec_body, &body);

        // Stale "SEEN" magic detection.
        frame[0..4].copy_from_slice(&MCTP_MAGIC_SEEN.to_le_bytes());
        assert_eq!(unpack_message_620(&frame, false), Err(Error::StaleMessage));

        // Encrypted (CC) pack/unpack round-trip with 16B authTag and 4 KiB mctpPayloadSize.
        let tag = [0xa5u8; 16];
        let mut enc_frame = [0u8; 4096];
        let (enc_total, enc_elems) = pack_message_620(
            &mut enc_frame,
            NVDM_TYPE_RM_RPC,
            &rpc,
            &body,
            true,
            Some(&tag),
        )
        .unwrap();
        assert_eq!(enc_total, MSG_ELEM_HDR_620_WITH_ENC + RPC_HEADER_BYTES + 8);
        assert_eq!(enc_elems, 1);
        assert_eq!(
            u32::from_le_bytes([enc_frame[4], enc_frame[5], enc_frame[6], enc_frame[7]]),
            4096
        );
        assert_eq!(&enc_frame[0x10..0x20], &tag);
        let (ty2, dec_rpc2, dec_body2) = unpack_message_620(&enc_frame, true).unwrap();
        assert_eq!(ty2, NVDM_TYPE_RM_RPC);
        assert_eq!(dec_rpc2, rpc);
        assert_eq!(dec_body2, &body);

        // GMCAPI_HEADER 40-byte encode/decode.
        let gmc_req = GmcApiHeader::request(gmcapi_cmd::GSP_INIT, 128, 0x1234_5678, 512);
        let mut gmc_buf = [0u8; GMCAPI_HEADER_BYTES];
        gmc_req.encode(&mut gmc_buf).unwrap();
        let gmc_dec = GmcApiHeader::decode(&gmc_buf).unwrap();
        assert_eq!(gmc_dec, gmc_req);
        assert!(!gmc_dec.is_response());
        assert_eq!(gmc_dec.command_id(), gmcapi_cmd::GSP_INIT);

        let gmc_rsp = GmcApiHeader::response(gmcapi_cmd::GSP_INIT, 64, 0x1234_5678, 0);
        assert!(gmc_rsp.is_response());
        assert_eq!(gmc_rsp.command_id(), gmcapi_cmd::GSP_INIT);
    }

    #[test]
    fn unlock_registry_packs_dynbar1_p2p_unpriv_prof_and_ecc() {
        let mut buf = [0u8; 512];
        let default_len =
            pack_unlock_registry(GspUnlockRegistryConfig::default(), &mut buf).unwrap();
        assert!(default_len > 64);
        let default_bytes = &buf[..default_len];
        assert!(default_bytes
            .windows(b"RMDynBar1P2PEnable".len())
            .any(|w| w == b"RMDynBar1P2PEnable"));
        assert!(default_bytes
            .windows(b"RMDisableFeatureDisablement".len())
            .any(|w| w == b"RMDisableFeatureDisablement"));
        assert!(default_bytes
            .windows(b"RMRestrictProfilingToAdminUsers".len())
            .any(|w| w == b"RMRestrictProfilingToAdminUsers"));
        assert!(!default_bytes
            .windows(b"RMEnableEcc".len())
            .any(|w| w == b"RMEnableEcc"));

        let ecc_off = GspUnlockRegistryConfig {
            disable_ecc: true,
            ..GspUnlockRegistryConfig::default()
        };
        let ecc_len = pack_unlock_registry(ecc_off, &mut buf).unwrap();
        assert!(ecc_len > default_len);
        assert!(buf[..ecc_len]
            .windows(b"RMEnableEcc".len())
            .any(|w| w == b"RMEnableEcc"));
    }

    /// Golden images built from the 580.178.04 C header by `tools/oracle_gsp_595.py
    /// --golden-write` (see `GOLDEN_*` there). Leaf `j` (declaration order, BUSINFO /
    /// GSP_VF_INFO / GSP_PCIE_CONFIG_REG flattened, ACPI_METHOD_DATA raw) gets, in pattern `p`:
    /// `NvBool` -> `(j >> p) & 1`; other bytes `k` -> `2+j` (p=0), `2+k` (p=1), else
    /// `2 + ((j*13 + k*5 + p*29) % 250)`. That gives every non-padding byte a unique tuple across
    /// the 7 images, so a field read or written at any wrong offset fails. Image 7 repeats
    /// pattern 0 with `acpiMethodData` filled (`bValid = 1`).
    #[test]
    fn gsp_set_system_info_matches_580_header_golden() {
        const PATTERNS: usize = 7;
        static GOLDEN: &[u8] = include_bytes!("testdata/gsp_system_info_580.golden");
        assert_eq!(GOLDEN.len(), (PATTERNS + 1) * GSP_SET_SYSTEM_INFO_BYTES);

        fn pat<const N: usize>(j: usize, p: usize) -> [u8; N] {
            let mut b = [0u8; N];
            for (k, v) in b.iter_mut().enumerate() {
                *v = match p {
                    0 => 2 + j,
                    1 => 2 + k,
                    _ => 2 + ((j * 13 + k * 5 + p * 29) % 250),
                } as u8;
            }
            b
        }
        let mut acpi = [0u8; GSP_SYSTEM_INFO_ACPI_BYTES];
        for (i, v) in acpi.iter_mut().enumerate() {
            *v = if i == 0 {
                1
            } else {
                (((i * 7 + 3) % 251) + 1) as u8
            };
        }
        let u8_ = |j, p| pat::<1>(j, p)[0];
        let u16_ = |j, p| u16::from_le_bytes(pat::<2>(j, p));
        let u32_ = |j, p| u32::from_le_bytes(pat::<4>(j, p));
        let u64_ = |j, p| u64::from_le_bytes(pat::<8>(j, p));
        let b = |j: usize, p: usize| (j >> p) & 1 == 1;

        for image in 0..=PATTERNS {
            let p = if image < PATTERNS { image } else { 0 };
            let si = GspSetSystemInfo {
                gpu_phys_addr: u64_(0, p),
                gpu_phys_fb_addr: u64_(1, p),
                gpu_phys_inst_addr: u64_(2, p),
                gpu_phys_io_addr: u64_(3, p),
                nv_domain_bus_device_func: u64_(4, p),
                sim_access_buf_phys_addr: u64_(5, p),
                notify_op_shared_surface_phys_addr: u64_(6, p),
                pcie_atomics_op_mask: u64_(7, p),
                console_mem_size: u64_(8, p),
                max_user_va: u64_(9, p),
                pci_config_mirror_base: u32_(10, p),
                pci_config_mirror_size: u32_(11, p),
                pci_device_id: u32_(12, p),
                pci_sub_device_id: u32_(13, p),
                pci_revision_id: u32_(14, p),
                pcie_atomics_cpl_device_cap_mask: u32_(15, p),
                oor_arch: u8_(16, p),
                cl_pdb_properties: u64_(17, p),
                chipset: u32_(18, p),
                gpu_behind_bridge: b(19, p),
                flr_supported: b(20, p),
                b64b_bar0_supported: b(21, p),
                mnoc_available: b(22, p),
                chipset_l1ss_enable: u32_(23, p),
                upstream_l0s_unsupported: b(24, p),
                upstream_l1_unsupported: b(25, p),
                upstream_l1_por_supported: b(26, p),
                upstream_l1_por_mobile_only: b(27, p),
                system_has_mux: b(28, p),
                upstream_address_valid: u8_(29, p),
                fhb_bus_info: GspBusInfo {
                    device_id: u16_(30, p),
                    vendor_id: u16_(31, p),
                    subdevice_id: u16_(32, p),
                    subvendor_id: u16_(33, p),
                    revision_id: u8_(34, p),
                },
                chipset_id_info: GspBusInfo {
                    device_id: u16_(35, p),
                    vendor_id: u16_(36, p),
                    subdevice_id: u16_(37, p),
                    subvendor_id: u16_(38, p),
                    revision_id: u8_(39, p),
                },
                hypervisor_type: u32_(40, p),
                virtual_config_bits: u16_(41, p),
                is_passthru: b(42, p),
                sys_timer_offset_ns: u64_(43, p),
                gsp_vf_info: GspVfInfo {
                    total_vfs: u32_(44, p),
                    first_vf_offset: u32_(45, p),
                    first_vf_bar0_address: u64_(46, p),
                    first_vf_bar1_address: u64_(47, p),
                    first_vf_bar2_address: u64_(48, p),
                    b64bit_bar0: b(49, p),
                    b64bit_bar1: b(50, p),
                    b64bit_bar2: b(51, p),
                },
                is_primary: b(52, p),
                is_unix_hdmi_frl_compliance_enabled: b(53, p),
                is_grid_build: b(54, p),
                pcie_link_cap: u32_(55, p),
                grid_build_csp: u32_(56, p),
                preserve_video_memory_allocations: b(57, p),
                tdr_event_supported: b(58, p),
                feature_stretch_vblank_capable: b(59, p),
                enable_dynamic_granularity_page_arrays: b(60, p),
                clock_boost_supported: b(61, p),
                host_page_size: u64_(62, p),
                is_cmc_based_hws: b(63, p),
                gsp_nocat_enabled: b(64, p),
                s0ix_support: b(65, p),
                window_channel_always_mapped: b(66, p),
            };
            // Image 7 is the only one encoded with an ACPI blob; images 0..7 pass `None`.
            let acpi_in = (image == PATTERNS).then_some(&acpi[..]);
            let mut buf = [0xa5u8; GSP_SET_SYSTEM_INFO_BYTES + 8];
            let n = match acpi_in {
                Some(a) => si.encode_with_acpi(Some(a), &mut buf).unwrap(),
                None => si.encode(&mut buf).unwrap(),
            };
            assert_eq!(n, GSP_SET_SYSTEM_INFO_BYTES);
            let want =
                &GOLDEN[image * GSP_SET_SYSTEM_INFO_BYTES..(image + 1) * GSP_SET_SYSTEM_INFO_BYTES];
            for (off, (&got, &exp)) in buf.iter().zip(want).enumerate() {
                assert_eq!(
                    got, exp,
                    "image {image}: byte +{off:#x} differs from the 580 C header image"
                );
            }
            // Bytes past the payload are untouched.
            assert!(buf[GSP_SET_SYSTEM_INFO_BYTES..].iter().all(|&x| x == 0xa5));
            assert_eq!(GspSetSystemInfo::decode(want).unwrap(), si);
            let acpi_out = GspSetSystemInfo::acpi_method_data(want).unwrap();
            match acpi_in {
                Some(a) => {
                    assert_eq!(acpi_out.len(), GSP_SYSTEM_INFO_ACPI_BYTES);
                    assert_eq!(acpi_out, a);
                    assert_eq!(acpi_out[0], 1, "bValid");
                }
                None => assert!(acpi_out.iter().all(|&x| x == 0)),
            }
        }
        // A wrong-length ACPI blob is refused.
        let mut buf = [0u8; GSP_SET_SYSTEM_INFO_BYTES];
        assert_eq!(
            GspSetSystemInfo::default().encode_with_acpi(Some(&acpi[1..]), &mut buf),
            Err(Error::BadLength)
        );
    }
}
