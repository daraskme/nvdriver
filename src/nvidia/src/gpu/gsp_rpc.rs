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

/// GSP-RM wire protocol ABI version (`R580` = 580.178.04 and `R595` = 595.99.02 legacy 0x30
/// XOR-checksum framing; `R620` = 620.70.06 MCTP + NVDM + GMCAPI framing from
/// `message_queue_priv.h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GspAbiVersion {
    /// NVIDIA 580.178.04 (`0x30`-byte `GSP_MSG_QUEUE_ELEMENT` with XOR-fold checksum).
    R580,
    /// NVIDIA 595.99.02. Same message-queue framing as R580: the element header, RPC header and
    /// queue sizes are unchanged (595 `message_queue_cpu.c` sets them to the 580 constants at
    /// runtime). The payloads differ: `GspSystemInfo` (0x3b0), `GspStaticConfigInfo` (0x638),
    /// `MESSAGE_QUEUE_INIT_ARGUMENTS` (0x40), `GSP_ARGUMENTS_CACHED` (0x88), and events from
    /// 0x1023 up (see [`event::r595`]).
    R595,
    /// NVIDIA 620.70.06 (MCTP + NVDM transport header, optional 16B CC AEAD tag, GMCAPI + vGPU RPC).
    R620,
}

/// Default GSP-RM ABI for Turing–Blackwell–Rubin (`620.70.06`).
pub const DEFAULT_GSP_ABI: GspAbiVersion = GspAbiVersion::R620;

impl GspAbiVersion {
    /// Parses the `gsp_abi` module parameter, which takes only `580`, `595` or `620`.
    ///
    /// Anything else is rejected rather than coerced: the value selects how bytes
    /// are framed on the GSP queues, so a typo must not silently switch protocols.
    pub const fn from_module_param(value: u32) -> Option<Self> {
        match value {
            580 => Some(Self::R580),
            595 => Some(Self::R595),
            620 => Some(Self::R620),
            _ => None,
        }
    }

    /// `true` for the MCTP/NVDM-framed queues (R620), `false` for the legacy
    /// `GSP_MSG_QUEUE_ELEMENT` framing (R580, R595).
    pub const fn uses_mctp(self) -> bool {
        matches!(self, Self::R620)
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

/// `NV_VGPU_MSG_EVENT_*` IDs (`rpc_global_enums.h`). IDs up to `RECOVERY_ACTION` (0x1022) are
/// the same in 580.178.04, 595.99.02 and 620.70.06. From 0x1023 up they differ per release:
/// the top-level constants below are the 595/620 numbering, and [`event::r580`] /
/// [`event::r595`] give each release's own table. (0x1023 is `TRIGGER_BUGCHECK` in 595/620
/// but `NVLINK_ABM_FABRIC_HEALTH_MASK_UPDATE` in 580.)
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

    /// 580.178.04 events from 0x1023 up.
    pub mod r580 {
        pub const NVLINK_ABM_FABRIC_HEALTH_MASK_UPDATE: u32 = 0x1023;
        pub const NUM_EVENTS: u32 = 0x1024;
    }

    /// 595.99.02 events from 0x1023 up (`rpc_global_enums.h`).
    pub mod r595 {
        pub const TRIGGER_BUGCHECK: u32 = 0x1023;
        pub const BIND_BAR2: u32 = 0x1024;
        pub const FORCED_DRIVER_SHUTDOWN: u32 = 0x1025;
        pub const GSP_LOAD_EXEC_GENERIC_BOOTLOADER: u32 = 0x1026;
        pub const GSP_LOAD_EXEC_HS_BINARY: u32 = 0x1027;
        pub const UPDATE_GRID_DISPLAYLESS_PARAMS: u32 = 0x1028;
        pub const PMU_HALTED: u32 = 0x1029;
        pub const NUM_EVENTS: u32 = 0x102a;
    }

    /// One past the last event ID `abi`'s GSP-RM can send.
    pub const fn num_events(abi: super::GspAbiVersion) -> u32 {
        match abi {
            super::GspAbiVersion::R580 => r580::NUM_EVENTS,
            super::GspAbiVersion::R595 => r595::NUM_EVENTS,
            super::GspAbiVersion::R620 => NUM_EVENTS_620,
        }
    }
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
/// `sizeof(GspSystemInfo)` in 595.99.02: the 580 layout plus `pciePowerControlValue`,
/// `bPciePowerControlPresent` and `pf0DeviceControl2Reg` at the end.
pub const GSP_SET_SYSTEM_INFO_BYTES_595: usize = 0x3b0;
/// `sizeof(GSP_ARGUMENTS_CACHED)` (libos init args): 580.178.04 and 595.99.02.
pub const GSP_ARGUMENTS_CACHED_BYTES_580: usize = 0x58;
pub const GSP_ARGUMENTS_CACHED_BYTES_595: usize = 0x88;
/// `sizeof(GspStaticConfigInfo)` (`GET_GSP_STATIC_INFO` reply): 580.178.04 and 595.99.02.
pub const GSP_STATIC_INFO_BYTES_580: usize = 0x700;
pub const GSP_STATIC_INFO_BYTES_595: usize = 0x638;
/// `GspStaticConfigInfo.hInternalClient/Device/Subdevice` offsets per release.
pub const GSP_STATIC_INFO_H_INTERNAL_CLIENT_580: usize = 0x6c0;
pub const GSP_STATIC_INFO_H_INTERNAL_DEVICE_580: usize = 0x6c4;
pub const GSP_STATIC_INFO_H_INTERNAL_SUBDEVICE_580: usize = 0x6c8;
pub const GSP_STATIC_INFO_H_INTERNAL_CLIENT_595: usize = 0x600;
pub const GSP_STATIC_INFO_H_INTERNAL_DEVICE_595: usize = 0x604;
pub const GSP_STATIC_INFO_H_INTERNAL_SUBDEVICE_595: usize = 0x608;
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

/// `MAP_MEMORY_DMA` RPC payload (`func::MAP_MEMORY_DMA = 0x0e`): 56 bytes in both versions.
///
/// - `NVOS46_PARAMETERS_v03_00` (580.178.04, and 595 for VGX < 0x2C05): `flags @0x20`, padding
///   `@0x24`, `dmaOffset @0x28`, `status @0x30`.
/// - `NVOS46_PARAMETERS_v2C_05` (595.99.02, VGX 0x2D03 selects `rpcMapMemoryDma_v2C_05`):
///   `kindOverride` takes the former padding at `+0x24`; everything else is unchanged.
///
/// `kind_override` is sent only by [`Self::encode_for`] with R595. The v03_00 encoding has
/// no room for it and drops it, as 580's `rpcMapMemoryDma_v03_00` does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct MapMemoryDmaPayload {
    pub client: u32,        // +0x00 hClient
    pub device: u32,        // +0x04 hDevice
    pub dma: u32,           // +0x08 hDma
    pub memory: u32,        // +0x0c hMemory
    pub offset: u64,        // +0x10 offset
    pub length: u64,        // +0x18 length
    pub flags: u32,         // +0x20 flags
    pub kind_override: u32, // +0x24 kindOverride (v2C_05 only)
    pub dma_offset: u64,    // +0x28 dmaOffset (in/out)
}

/// Offset of `kindOverride` in `NVOS46_PARAMETERS_v2C_05` (595.99.02, compiler-measured).
pub const MAP_MEMORY_DMA_V2C_05_KIND_OVERRIDE: usize = 0x24;

impl MapMemoryDmaPayload {
    /// The v03_00 (580) encoding.
    pub fn encode(&self, out: &mut [u8]) -> Result<usize, Error> {
        self.encode_for(GspAbiVersion::R580, out)
    }

    /// Encodes the `MAP_MEMORY_DMA` version `abi`'s CPU-RM sends: v2C_05 for R595, v03_00
    /// otherwise. (R620 keeps the v03_00 encoding nvdriver used before; its selection is
    /// not verified against 620 sources.)
    pub fn encode_for(&self, abi: GspAbiVersion, out: &mut [u8]) -> Result<usize, Error> {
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
        if abi == GspAbiVersion::R595 {
            wr_u32(out, MAP_MEMORY_DMA_V2C_05_KIND_OVERRIDE, self.kind_override);
        }
        wr_u64(out, 0x28, self.dma_offset);
        Ok(MAP_MEMORY_DMA_PAYLOAD_BYTES)
    }

    /// Decodes a v03_00 (580) payload.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        Self::decode_for(GspAbiVersion::R580, bytes)
    }

    pub fn decode_for(abi: GspAbiVersion, bytes: &[u8]) -> Result<Self, Error> {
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
            kind_override: if abi == GspAbiVersion::R595 {
                rd_u32(bytes, MAP_MEMORY_DMA_V2C_05_KIND_OVERRIDE)
            } else {
                0
            },
            dma_offset: rd_u64(bytes, 0x28),
        })
    }
}

/// `NV_ESC_RM_MAP_MEMORY_DMA` ioctl argument (`NVOS46_PARAMETERS`, `nvos.h`): 0x40 bytes, the
/// same in 580.178.04 and 595.99.02. Offsets are compiler-measured (`tools/oracle_gsp_595.py`).
pub const NVOS46_BYTES: usize = 0x40;
pub const NVOS46_FLAGS2: usize = 0x24;
pub const NVOS46_KIND_OVERRIDE: usize = 0x28;
pub const NVOS46_DMA_OFFSET: usize = 0x30;
pub const NVOS46_STATUS: usize = 0x38;
/// `NVOS46_FLAGS_PAGE_KIND` (bit 3) = `_VIRTUAL`: take the PTE kind from the virtual memory.
pub const NVOS46_FLAGS_PAGE_KIND_VIRTUAL: u32 = 1 << 3;
/// `NVOS46_FLAGS_PAGE_KIND_OVERRIDE` (bit 19) = `_YES`: use `kindOverride`.
pub const NVOS46_FLAGS_PAGE_KIND_OVERRIDE_YES: u32 = 1 << 19;

/// The userspace `NVOS46_PARAMETERS` of a map-memory-DMA ioctl.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Nvos46Params {
    pub client: u32,
    pub device: u32,
    pub dma: u32,
    pub memory: u32,
    pub offset: u64,
    pub length: u64,
    pub flags: u32,
    pub flags2: u32,
    pub kind_override: u32,
    pub dma_offset: u64,
}

impl Nvos46Params {
    pub fn decode(top: &[u8]) -> Result<Self, Error> {
        if top.len() < NVOS46_BYTES {
            return Err(Error::BufferTooSmall);
        }
        Ok(Self {
            client: rd_u32(top, 0x00),
            device: rd_u32(top, 0x04),
            dma: rd_u32(top, 0x08),
            memory: rd_u32(top, 0x0c),
            offset: rd_u64(top, 0x10),
            length: rd_u64(top, 0x18),
            flags: rd_u32(top, 0x20),
            flags2: rd_u32(top, NVOS46_FLAGS2),
            kind_override: rd_u32(top, NVOS46_KIND_OVERRIDE),
            dma_offset: rd_u64(top, NVOS46_DMA_OFFSET),
        })
    }

    /// The RPC payload for this request under `abi`, with the PTE kind resolved the way
    /// `virtmemMapTo` (`virtual_mem.c`) does before it calls `rpcMapMemoryDma`:
    /// - `PAGE_KIND_OVERRIDE_YES` together with `PAGE_KIND_VIRTUAL` is `INVALID_ARGUMENT`
    ///   (580 and 595);
    /// - `PAGE_KIND_OVERRIDE_YES` sends `kindOverride`; neither flag sends kind 0;
    /// - `PAGE_KIND_VIRTUAL` takes the kind from the virtual memory's descriptor. nvdriver
    ///   does not track that, so under R595 (where v2C_05 carries the kind) it is refused
    ///   with `NOT_SUPPORTED`. The v03_00 encoding of R580/R620 carries no kind, so there it
    ///   is not needed.
    ///
    /// `flags2` is consumed by CPU-RM and not forwarded, as in NVIDIA's
    /// `rpcMapMemoryDma_v03_00` / `_v2C_05`.
    pub const fn rpc_payload(
        &self,
        abi: GspAbiVersion,
    ) -> Result<MapMemoryDmaPayload, nv_rs_abi::NvStatus> {
        let override_yes = self.flags & NVOS46_FLAGS_PAGE_KIND_OVERRIDE_YES != 0;
        let virtual_kind = self.flags & NVOS46_FLAGS_PAGE_KIND_VIRTUAL != 0;
        if override_yes && virtual_kind {
            return Err(nv_rs_abi::NvStatus::INVALID_ARGUMENT);
        }
        if virtual_kind && matches!(abi, GspAbiVersion::R595) {
            return Err(nv_rs_abi::NvStatus::NOT_SUPPORTED);
        }
        Ok(MapMemoryDmaPayload {
            client: self.client,
            device: self.device,
            dma: self.dma,
            memory: self.memory,
            offset: self.offset,
            length: self.length,
            flags: self.flags,
            kind_override: if override_yes { self.kind_override } else { 0 },
            dma_offset: self.dma_offset,
        })
    }

    /// Writes the ioctl result back: `dmaOffset` only on success, `status` always.
    pub fn write_reply(top: &mut [u8], dma_offset: Option<u64>, status: u32) -> Result<(), Error> {
        if top.len() < NVOS46_BYTES {
            return Err(Error::BufferTooSmall);
        }
        if let Some(off) = dma_offset {
            wr_u64(top, NVOS46_DMA_OFFSET, off);
        }
        wr_u32(top, NVOS46_STATUS, status);
        Ok(())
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
    // 595.99.02 only (must be zero/false when encoding for R580):
    pub pcie_power_control_value: u32, // +0x3a4 pciePowerControlValue
    pub pcie_power_control_present: bool, // +0x3a8 bPciePowerControlPresent
    pub pf0_device_control2_reg: u32,  // +0x3ac pf0DeviceControl2Reg
}

impl GspSetSystemInfo {
    /// Payload size for `abi`; R620's `GspSystemInfo` is not modelled (`BadVersion`).
    pub const fn encoded_len(abi: GspAbiVersion) -> Result<usize, Error> {
        match abi {
            GspAbiVersion::R580 => Ok(GSP_SET_SYSTEM_INFO_BYTES),
            GspAbiVersion::R595 => Ok(GSP_SET_SYSTEM_INFO_BYTES_595),
            GspAbiVersion::R620 => Err(Error::BadVersion),
        }
    }

    /// R580 encoding with `acpiMethodData` all zero (`bValid = 0`).
    pub fn encode(&self, out: &mut [u8]) -> Result<usize, Error> {
        self.encode_for(GspAbiVersion::R580, None, out)
    }

    /// R580 encoding with `acpi_method_data` (exactly [`GSP_SYSTEM_INFO_ACPI_BYTES`] bytes of a
    /// 580 `ACPI_METHOD_DATA`) copied verbatim to `+0xa0`, or zero when `None`.
    pub fn encode_with_acpi(
        &self,
        acpi_method_data: Option<&[u8]>,
        out: &mut [u8],
    ) -> Result<usize, Error> {
        self.encode_for(GspAbiVersion::R580, acpi_method_data, out)
    }

    /// Encodes the `GspSystemInfo` of `abi`. `ACPI_METHOD_DATA` is the same 0x2a4 bytes at
    /// `+0xa0` in 580 and 595. Encoding for R580 refuses (`BadVersion`) a value in a 595-only
    /// field, which the 580 layout has no room for.
    pub fn encode_for(
        &self,
        abi: GspAbiVersion,
        acpi_method_data: Option<&[u8]>,
        out: &mut [u8],
    ) -> Result<usize, Error> {
        let len = Self::encoded_len(abi)?;
        if abi == GspAbiVersion::R580
            && (self.pcie_power_control_value != 0
                || self.pcie_power_control_present
                || self.pf0_device_control2_reg != 0)
        {
            return Err(Error::BadVersion);
        }
        if out.len() < len {
            return Err(Error::BufferTooSmall);
        }
        if acpi_method_data.is_some_and(|a| a.len() != GSP_SYSTEM_INFO_ACPI_BYTES) {
            return Err(Error::BadLength);
        }
        let out = &mut out[..len];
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
        if abi == GspAbiVersion::R595 {
            wr_u32(out, 0x3a4, self.pcie_power_control_value);
            out[0x3a8] = u8::from(self.pcie_power_control_present);
            wr_u32(out, 0x3ac, self.pf0_device_control2_reg);
        }
        Ok(len)
    }

    /// The raw `acpiMethodData` bytes of an encoded payload.
    pub fn acpi_method_data(bytes: &[u8]) -> Result<&[u8], Error> {
        if bytes.len() < GSP_SET_SYSTEM_INFO_BYTES {
            return Err(Error::BufferTooSmall);
        }
        Ok(&bytes
            [GSP_SYSTEM_INFO_ACPI_OFFSET..GSP_SYSTEM_INFO_ACPI_OFFSET + GSP_SYSTEM_INFO_ACPI_BYTES])
    }

    /// Decodes an R580 payload.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        Self::decode_for(GspAbiVersion::R580, bytes)
    }

    /// Decodes the `GspSystemInfo` of `abi` (not `acpiMethodData`; see
    /// [`Self::acpi_method_data`]).
    pub fn decode_for(abi: GspAbiVersion, bytes: &[u8]) -> Result<Self, Error> {
        let len = Self::encoded_len(abi)?;
        if bytes.len() < len {
            return Err(Error::BufferTooSmall);
        }
        let r595 = abi == GspAbiVersion::R595;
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
            pcie_power_control_value: if r595 { rd_u32(bytes, 0x3a4) } else { 0 },
            pcie_power_control_present: r595 && bytes[0x3a8] != 0,
            pf0_device_control2_reg: if r595 { rd_u32(bytes, 0x3ac) } else { 0 },
        })
    }
}

/// `rpc_set_guest_system_info_v03_00` (580 and 595): six `NvU32` then three 0x100-byte strings.
pub const SET_GUEST_SYSTEM_INFO_BYTES: usize = 0x318;
/// `rpc_set_guest_system_info_ext_v25_1B` (the version both 580 and 595 select).
pub const SET_GUEST_SYSTEM_INFO_EXT_BYTES: usize = 0x10c;
/// `NV0000_CTRL_CMD_SYSTEM_GET_VGX_SYSTEM_INFO_BUFFER_SIZE`: each string buffer.
pub const GUEST_INFO_STRING_BYTES: usize = 0x100;
/// `func::SET_GUEST_SYSTEM_INFO_EXT` (`NV_VGPU_MSG_FUNCTION_SET_GUEST_SYSTEM_INFO_EXT = 64`).
pub const FUNC_SET_GUEST_SYSTEM_INFO_EXT: u32 = 64;
/// `NV_VGPU_GRIDSW_VERSION_MIN_SUPPORTED_INTERNAL_MAJOR/MINOR` (580 and 595).
pub const VGX_MIN_SUPPORTED: (u32, u32) = (0x25, 0x0e);

/// `RPC_VERSION_FROM_VGX_VERSION(major, minor)`.
pub const fn rpc_version_from_vgx(major: u32, minor: u32) -> u32 {
    ((major & 0xff) << 24) | ((minor & 0xff) << 16)
}

/// What CPU-RM tells GSP-RM about itself in `SET_GUEST_SYSTEM_INFO` / `_EXT`
/// (`RmRpcSetGuestSystemInfo`, `rpcSetGuestSystemInfoExt_v25_1B`): the release's
/// `VGX_MAJOR/MINOR_VERSION_NUMBER`, `NV_VERSION_STRING`, `NV_BUILD_BRANCH_VERSION`,
/// `NV_DISPLAY_DRIVER_TITLE`, `NV_BUILD_CHANGELIST_NUM` and `STRINGIZE(NV_BUILD_BRANCH)`.
///
/// 595.99.02's values were read from the shipped `nv-kernel.o_binary` on this host: its
/// `RmRpcSetGuestSystemInfo` stores VGX 0x2d/0x03, string lengths 0x100 and changelist 0, and
/// its title string is "Private r597_06 rel/gpu_drv/r595/r597_06-386 unknown" (a
/// non-buildmeister build: `NV_BUILD_TYPE_NON_BM` and `DVS_SW_CHANGELIST = 0`). 580.178.04's
/// strings follow the same pattern from its `nvBldVer.h`; no 580 binary was available to
/// confirm them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuestDriverInfo {
    pub vgx: (u32, u32),
    pub driver_version: &'static [u8],
    pub branch_version: &'static [u8],
    pub title: &'static [u8],
    pub changelist: u32,
    pub branch: &'static [u8],
}

impl GuestDriverInfo {
    pub const fn for_abi(abi: GspAbiVersion) -> Option<Self> {
        match abi {
            GspAbiVersion::R580 => Some(Self {
                vgx: (0x2b, 0x13),
                driver_version: b"580.178.04",
                branch_version: b"rel/gpu_drv/r580/r582_73-627",
                title: b"Private r582_73 rel/gpu_drv/r580/r582_73-627 unknown",
                changelist: 0,
                branch: b"r582_73",
            }),
            GspAbiVersion::R595 => Some(Self {
                vgx: (0x2d, 0x03),
                driver_version: b"595.99.02",
                branch_version: b"rel/gpu_drv/r595/r597_06-386",
                title: b"Private r597_06 rel/gpu_drv/r595/r597_06-386 unknown",
                changelist: 0,
                branch: b"r597_06",
            }),
            GspAbiVersion::R620 => None,
        }
    }

    /// `rpc_set_guest_system_info_v03_00` with VGX version `vgx` (the release's own, or the
    /// one GSP-RM asked for when it rejected ours).
    pub fn encode_system_info(&self, vgx: (u32, u32), out: &mut [u8]) -> Result<usize, Error> {
        if out.len() < SET_GUEST_SYSTEM_INFO_BYTES {
            return Err(Error::BufferTooSmall);
        }
        let out = &mut out[..SET_GUEST_SYSTEM_INFO_BYTES];
        zero_slice(out);
        wr_u32(out, 0x00, vgx.0);
        wr_u32(out, 0x04, vgx.1);
        wr_u32(out, 0x08, GUEST_INFO_STRING_BYTES as u32);
        wr_u32(out, 0x0c, GUEST_INFO_STRING_BYTES as u32);
        wr_u32(out, 0x10, GUEST_INFO_STRING_BYTES as u32);
        wr_u32(out, 0x14, self.changelist);
        put_cstr(&mut out[0x18..0x118], self.driver_version);
        put_cstr(&mut out[0x118..0x218], self.branch_version);
        put_cstr(&mut out[0x218..0x318], self.title);
        Ok(SET_GUEST_SYSTEM_INFO_BYTES)
    }

    /// `rpc_set_guest_system_info_ext_v25_1B`: branch, the GPU's PCI domain/bus/device and
    /// `gridBuildCsp` (0: not a GRID build).
    pub fn encode_system_info_ext(
        &self,
        domain: u32,
        bus: u16,
        device: u16,
        out: &mut [u8],
    ) -> Result<usize, Error> {
        if out.len() < SET_GUEST_SYSTEM_INFO_EXT_BYTES {
            return Err(Error::BufferTooSmall);
        }
        let out = &mut out[..SET_GUEST_SYSTEM_INFO_EXT_BYTES];
        zero_slice(out);
        put_cstr(&mut out[..0x100], self.branch);
        wr_u32(out, 0x100, domain);
        wr_u16(out, 0x104, bus);
        wr_u16(out, 0x106, device);
        wr_u32(out, 0x108, 0);
        Ok(SET_GUEST_SYSTEM_INFO_EXT_BYTES)
    }
}

/// `portStringCopy` into a zeroed fixed buffer: copies up to `dst.len() - 1` bytes, leaving a NUL.
fn put_cstr(dst: &mut [u8], s: &[u8]) {
    let n = s.len().min(dst.len().saturating_sub(1));
    copy_slice(&mut dst[..n], &s[..n]);
}

/// `{ NvU64 pa; NvU64 size; }` regions inside `GSP_ARGUMENTS_CACHED`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GspMemRegion {
    pub pa: u64,
    pub size: u64,
}

/// `MESSAGE_QUEUE_INIT_ARGUMENTS` (`gsp_init_args.h`). The `queue_*` fields exist only in 595
/// (0x40 bytes; 580 is 0x20) and must be zero when encoding for R580.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct MessageQueueInitArguments {
    pub shared_mem_phys_addr: u64,   // +0x00 sharedMemPhysAddr
    pub page_table_entry_count: u32, // +0x08 pageTableEntryCount
    pub cmd_queue_offset: u64,       // +0x10 cmdQueueOffset (NvLength)
    pub stat_queue_offset: u64,      // +0x18 statQueueOffset (NvLength)
    pub queue_element_hdr_size: u64, // +0x20 queueElementHdrSize (595)
    pub queue_element_size_min: u64, // +0x28 queueElementSizeMin (595)
    pub queue_element_size_max: u64, // +0x30 queueElementSizeMax (595)
    pub queue_header_align: u32,     // +0x38 queueHeaderAlign (595)
    pub queue_element_align: u32,    // +0x3c queueElementAlign (595)
}

impl MessageQueueInitArguments {
    /// The values 595.99.02 `message_queue_cpu.c` (`GspMsgQueuesInit`) stores in
    /// `MESSAGE_QUEUE_INFO` and `kernel_gsp.c` copies here: header = `offsetof(
    /// GSP_MSG_QUEUE_ELEMENT, rpc)`, elements of 1..16 pages, header alignment 4 and element
    /// alignment `RM_PAGE_SHIFT` (both log2).
    pub const fn with_595_queue_params(mut self) -> Self {
        self.queue_element_hdr_size = MSG_ELEM_HEADER_BYTES as u64;
        self.queue_element_size_min = MSG_PAGE_BYTES as u64;
        self.queue_element_size_max = 16 * MSG_PAGE_BYTES as u64;
        self.queue_header_align = 4;
        self.queue_element_align = 12;
        self
    }

    fn has_595_fields(&self) -> bool {
        self.queue_element_hdr_size != 0
            || self.queue_element_size_min != 0
            || self.queue_element_size_max != 0
            || self.queue_header_align != 0
            || self.queue_element_align != 0
    }
}

/// `GSP_SR_INIT_ARGUMENTS` (`gsp_init_args.h`): 12 bytes, same in 580 and 595.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GspSrInitArguments {
    pub old_level: u32,         // +0x0 oldLevel
    pub flags: u32,             // +0x4 flags
    pub in_pm_transition: bool, // +0x8 bInPMTransition
}

/// `GSP_ARGUMENTS_CACHED` (libos init arguments, `gsp_init_args.h`), filled by NVIDIA's
/// `kgspPopulateGspRmInitArgs` (`kernel_gsp.c`). In 595 the larger message-queue block moves
/// every later field by 0x20, and `rmStateMonitorBufferArgs` is added at the end.
///
/// Checked byte-for-byte against C-built images in
/// `testdata/gsp_arguments_cached_{580,595}.golden`. Not yet used by the live boot path, which
/// still passes the WPR-meta address in its place (see `docs/RTX_PRO_6000_WS.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GspArgumentsCached {
    pub message_queue: MessageQueueInitArguments,
    pub sr: GspSrInitArguments,
    pub gpu_instance: u32,
    pub dmem_stack: bool,
    pub profiler: GspMemRegion,
    pub sysmem_heap: GspMemRegion,
    /// 595 only; must be zero when encoding for R580.
    pub rm_state_monitor_buffer: GspMemRegion,
}

impl GspArgumentsCached {
    /// Zeroes every field in place (no whole-struct copy, for the kernel's no-`memset` rule).
    pub fn clear(&mut self) {
        let mq = &mut self.message_queue;
        mq.shared_mem_phys_addr = 0;
        mq.page_table_entry_count = 0;
        mq.cmd_queue_offset = 0;
        mq.stat_queue_offset = 0;
        mq.queue_element_hdr_size = 0;
        mq.queue_element_size_min = 0;
        mq.queue_element_size_max = 0;
        mq.queue_header_align = 0;
        mq.queue_element_align = 0;
        self.sr.old_level = 0;
        self.sr.flags = 0;
        self.sr.in_pm_transition = false;
        self.gpu_instance = 0;
        self.dmem_stack = false;
        self.profiler.pa = 0;
        self.profiler.size = 0;
        self.sysmem_heap.pa = 0;
        self.sysmem_heap.size = 0;
        self.rm_state_monitor_buffer.pa = 0;
        self.rm_state_monitor_buffer.size = 0;
    }

    /// Size for `abi`; R620's layout is not modelled (`BadVersion`).
    pub const fn encoded_len(abi: GspAbiVersion) -> Result<usize, Error> {
        match abi {
            GspAbiVersion::R580 => Ok(GSP_ARGUMENTS_CACHED_BYTES_580),
            GspAbiVersion::R595 => Ok(GSP_ARGUMENTS_CACHED_BYTES_595),
            GspAbiVersion::R620 => Err(Error::BadVersion),
        }
    }

    /// Offset of `srInitArguments`; every later field sits at a fixed distance from it.
    const fn sr_offset(abi: GspAbiVersion) -> usize {
        match abi {
            GspAbiVersion::R595 => 0x40,
            _ => 0x20,
        }
    }

    pub fn encode_for(&self, abi: GspAbiVersion, out: &mut [u8]) -> Result<usize, Error> {
        let len = Self::encoded_len(abi)?;
        if abi == GspAbiVersion::R580
            && (self.message_queue.has_595_fields()
                || self.rm_state_monitor_buffer != GspMemRegion::default())
        {
            return Err(Error::BadVersion);
        }
        if out.len() < len {
            return Err(Error::BufferTooSmall);
        }
        let out = &mut out[..len];
        zero_slice(out);
        let mq = &self.message_queue;
        wr_u64(out, 0x00, mq.shared_mem_phys_addr);
        wr_u32(out, 0x08, mq.page_table_entry_count);
        wr_u64(out, 0x10, mq.cmd_queue_offset);
        wr_u64(out, 0x18, mq.stat_queue_offset);
        if abi == GspAbiVersion::R595 {
            wr_u64(out, 0x20, mq.queue_element_hdr_size);
            wr_u64(out, 0x28, mq.queue_element_size_min);
            wr_u64(out, 0x30, mq.queue_element_size_max);
            wr_u32(out, 0x38, mq.queue_header_align);
            wr_u32(out, 0x3c, mq.queue_element_align);
        }
        let b = Self::sr_offset(abi);
        wr_u32(out, b, self.sr.old_level);
        wr_u32(out, b + 0x04, self.sr.flags);
        out[b + 0x08] = u8::from(self.sr.in_pm_transition);
        wr_u32(out, b + 0x0c, self.gpu_instance);
        out[b + 0x10] = u8::from(self.dmem_stack);
        wr_u64(out, b + 0x18, self.profiler.pa);
        wr_u64(out, b + 0x20, self.profiler.size);
        wr_u64(out, b + 0x28, self.sysmem_heap.pa);
        wr_u64(out, b + 0x30, self.sysmem_heap.size);
        if abi == GspAbiVersion::R595 {
            wr_u64(out, b + 0x38, self.rm_state_monitor_buffer.pa);
            wr_u64(out, b + 0x40, self.rm_state_monitor_buffer.size);
        }
        Ok(len)
    }

    pub fn decode_for(abi: GspAbiVersion, bytes: &[u8]) -> Result<Self, Error> {
        let len = Self::encoded_len(abi)?;
        if bytes.len() < len {
            return Err(Error::BufferTooSmall);
        }
        let r595 = abi == GspAbiVersion::R595;
        let b = Self::sr_offset(abi);
        let q64 = |off| if r595 { rd_u64(bytes, off) } else { 0 };
        let q32 = |off| if r595 { rd_u32(bytes, off) } else { 0 };
        Ok(Self {
            message_queue: MessageQueueInitArguments {
                shared_mem_phys_addr: rd_u64(bytes, 0x00),
                page_table_entry_count: rd_u32(bytes, 0x08),
                cmd_queue_offset: rd_u64(bytes, 0x10),
                stat_queue_offset: rd_u64(bytes, 0x18),
                queue_element_hdr_size: q64(0x20),
                queue_element_size_min: q64(0x28),
                queue_element_size_max: q64(0x30),
                queue_header_align: q32(0x38),
                queue_element_align: q32(0x3c),
            },
            sr: GspSrInitArguments {
                old_level: rd_u32(bytes, b),
                flags: rd_u32(bytes, b + 0x04),
                in_pm_transition: bytes[b + 0x08] != 0,
            },
            gpu_instance: rd_u32(bytes, b + 0x0c),
            dmem_stack: bytes[b + 0x10] != 0,
            profiler: GspMemRegion {
                pa: rd_u64(bytes, b + 0x18),
                size: rd_u64(bytes, b + 0x20),
            },
            sysmem_heap: GspMemRegion {
                pa: rd_u64(bytes, b + 0x28),
                size: rd_u64(bytes, b + 0x30),
            },
            rm_state_monitor_buffer: GspMemRegion {
                pa: q64(b + 0x38),
                size: q64(b + 0x40),
            },
        })
    }
}

/// The internal RM handles GSP-RM reports in its `GET_GSP_STATIC_INFO` reply
/// (`GspStaticConfigInfo.hInternalClient/Device/Subdevice`); their offsets moved in 595.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GspStaticInfoHandles {
    pub h_internal_client: u32,
    pub h_internal_device: u32,
    pub h_internal_subdevice: u32,
}

impl GspStaticInfoHandles {
    pub fn decode_for(abi: GspAbiVersion, static_info: &[u8]) -> Result<Self, Error> {
        let (len, c, d, sd) = match abi {
            GspAbiVersion::R580 => (
                GSP_STATIC_INFO_BYTES_580,
                GSP_STATIC_INFO_H_INTERNAL_CLIENT_580,
                GSP_STATIC_INFO_H_INTERNAL_DEVICE_580,
                GSP_STATIC_INFO_H_INTERNAL_SUBDEVICE_580,
            ),
            GspAbiVersion::R595 => (
                GSP_STATIC_INFO_BYTES_595,
                GSP_STATIC_INFO_H_INTERNAL_CLIENT_595,
                GSP_STATIC_INFO_H_INTERNAL_DEVICE_595,
                GSP_STATIC_INFO_H_INTERNAL_SUBDEVICE_595,
            ),
            GspAbiVersion::R620 => return Err(Error::BadVersion),
        };
        if static_info.len() < len {
            return Err(Error::BufferTooSmall);
        }
        Ok(Self {
            h_internal_client: rd_u32(static_info, c),
            h_internal_device: rd_u32(static_info, d),
            h_internal_subdevice: rd_u32(static_info, sd),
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
            kind_override: 0,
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
    fn gsp_abi_module_param_accepts_580_595_and_620_only() {
        assert_eq!(
            GspAbiVersion::from_module_param(580),
            Some(GspAbiVersion::R580)
        );
        assert_eq!(
            GspAbiVersion::from_module_param(595),
            Some(GspAbiVersion::R595)
        );
        assert_eq!(
            GspAbiVersion::from_module_param(620),
            Some(GspAbiVersion::R620)
        );
        // Everything that is not 580 used to select R620 silently.
        assert_eq!(GspAbiVersion::from_module_param(594), None);
        assert_eq!(GspAbiVersion::from_module_param(59_599), None);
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

    // ---- Golden-image helpers: the value scheme of tools/oracle_gsp_595.py (`GOLDEN_*`). ----
    // Leaf `j` (declaration order, nested typedefs and inline structs flattened, ACPI_METHOD_DATA
    // raw) gets, in pattern `p`: `NvBool` -> `(j >> p) & 1`; other bytes `k` -> `2+j` (p=0),
    // `2+k` (p=1), else `2 + ((j*13 + k*5 + p*29) % 250)`. Every scalar byte therefore has a
    // unique tuple across the 7 pattern images, so a field read or written at any wrong offset
    // fails. A struct with a raw member gets an 8th image: pattern 0 plus the raw blob.
    const GOLDEN_PATTERNS: usize = 7;

    fn gpat<const N: usize>(j: usize, p: usize) -> [u8; N] {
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
    fn u8_(j: usize, p: usize) -> u8 {
        gpat::<1>(j, p)[0]
    }
    fn u16_(j: usize, p: usize) -> u16 {
        u16::from_le_bytes(gpat::<2>(j, p))
    }
    fn u32_(j: usize, p: usize) -> u32 {
        u32::from_le_bytes(gpat::<4>(j, p))
    }
    fn u64_(j: usize, p: usize) -> u64 {
        u64::from_le_bytes(gpat::<8>(j, p))
    }
    fn b(j: usize, p: usize) -> bool {
        (j >> p) & 1 == 1
    }
    fn golden_acpi() -> [u8; GSP_SYSTEM_INFO_ACPI_BYTES] {
        let mut acpi = [0u8; GSP_SYSTEM_INFO_ACPI_BYTES];
        for (i, v) in acpi.iter_mut().enumerate() {
            *v = if i == 0 {
                1
            } else {
                (((i * 7 + 3) % 251) + 1) as u8
            };
        }
        acpi
    }

    /// Asserts `got` equals golden image `image` byte for byte.
    fn assert_image(golden: &[u8], len: usize, image: usize, got: &[u8], what: &str) {
        let want = &golden[image * len..(image + 1) * len];
        for (off, (&g, &e)) in got[..len].iter().zip(want).enumerate() {
            assert_eq!(
                g, e,
                "{what} image {image}: byte +{off:#x} differs from the C header image"
            );
        }
    }

    /// Leaves 0..=66 are the 580 `GspSystemInfo`; 595 appends leaves 67..=69.
    fn system_info_pattern(p: usize, abi: GspAbiVersion) -> GspSetSystemInfo {
        let mut si = GspSetSystemInfo {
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
            ..GspSetSystemInfo::default()
        };
        if abi == GspAbiVersion::R595 {
            si.pcie_power_control_value = u32_(67, p);
            si.pcie_power_control_present = b(68, p);
            si.pf0_device_control2_reg = u32_(69, p);
        }
        si
    }

    fn check_system_info_golden(abi: GspAbiVersion, golden: &[u8]) {
        let len = GspSetSystemInfo::encoded_len(abi).unwrap();
        assert_eq!(golden.len(), (GOLDEN_PATTERNS + 1) * len);
        let acpi = golden_acpi();
        for image in 0..=GOLDEN_PATTERNS {
            let p = if image < GOLDEN_PATTERNS { image } else { 0 };
            let si = system_info_pattern(p, abi);
            // Image 7 is the only one encoded with an ACPI blob.
            let acpi_in = (image == GOLDEN_PATTERNS).then_some(&acpi[..]);
            let mut buf = [0xa5u8; GSP_SET_SYSTEM_INFO_BYTES_595 + 8];
            assert_eq!(si.encode_for(abi, acpi_in, &mut buf).unwrap(), len);
            assert_image(golden, len, image, &buf, "GspSystemInfo");
            // Bytes past the payload are untouched.
            assert!(buf[len..].iter().all(|&x| x == 0xa5));
            let want = &golden[image * len..(image + 1) * len];
            assert_eq!(GspSetSystemInfo::decode_for(abi, want).unwrap(), si);
            let acpi_out = GspSetSystemInfo::acpi_method_data(want).unwrap();
            match acpi_in {
                Some(a) => {
                    assert_eq!(acpi_out, a);
                    assert_eq!(acpi_out[0], 1, "bValid");
                }
                None => assert!(acpi_out.iter().all(|&x| x == 0)),
            }
        }
        // A wrong-length ACPI blob is refused.
        let mut buf = [0u8; GSP_SET_SYSTEM_INFO_BYTES_595];
        assert_eq!(
            GspSetSystemInfo::default().encode_for(abi, Some(&acpi[1..]), &mut buf),
            Err(Error::BadLength)
        );
    }

    #[test]
    fn gsp_set_system_info_matches_580_header_golden() {
        check_system_info_golden(
            GspAbiVersion::R580,
            include_bytes!("testdata/gsp_system_info_580.golden"),
        );
        // The R580 wrappers are the same encoding.
        let si = system_info_pattern(3, GspAbiVersion::R580);
        let (mut a, mut b) = (
            [0u8; GSP_SET_SYSTEM_INFO_BYTES],
            [0u8; GSP_SET_SYSTEM_INFO_BYTES],
        );
        si.encode(&mut a).unwrap();
        si.encode_for(GspAbiVersion::R580, None, &mut b).unwrap();
        assert_eq!(a, b);
        assert_eq!(GspSetSystemInfo::decode(&a).unwrap(), si);
    }

    #[test]
    fn gsp_set_system_info_matches_595_header_golden() {
        check_system_info_golden(
            GspAbiVersion::R595,
            include_bytes!("testdata/gsp_system_info_595.golden"),
        );
    }

    #[test]
    fn gsp_set_system_info_abi_limits() {
        let mut buf = [0u8; GSP_SET_SYSTEM_INFO_BYTES_595];
        // 595-only fields cannot be sent to a 580 GSP-RM.
        let si = GspSetSystemInfo {
            pf0_device_control2_reg: 1,
            ..GspSetSystemInfo::default()
        };
        assert_eq!(
            si.encode_for(GspAbiVersion::R580, None, &mut buf),
            Err(Error::BadVersion)
        );
        assert_eq!(
            si.encode_for(GspAbiVersion::R595, None, &mut buf),
            Ok(0x3b0)
        );
        // R620's GspSystemInfo is not modelled.
        assert_eq!(
            GspSetSystemInfo::default().encode_for(GspAbiVersion::R620, None, &mut buf),
            Err(Error::BadVersion)
        );
        // A 580-sized buffer is too small for 595.
        assert_eq!(
            GspSetSystemInfo::default().encode_for(
                GspAbiVersion::R595,
                None,
                &mut buf[..GSP_SET_SYSTEM_INFO_BYTES]
            ),
            Err(Error::BufferTooSmall)
        );
    }

    /// Leaf order of `GSP_ARGUMENTS_CACHED` (see `--golden-manifest`): 580 has 13 leaves, 595
    /// inserts the 5 queue parameters after leaf 3 and appends `rmStateMonitorBufferArgs`.
    fn arguments_cached_pattern(p: usize, abi: GspAbiVersion) -> GspArgumentsCached {
        let r595 = abi == GspAbiVersion::R595;
        // 595 shifts every leaf after the message-queue block by 5.
        let s = if r595 { 5 } else { 0 };
        let mut mq = MessageQueueInitArguments {
            shared_mem_phys_addr: u64_(0, p),
            page_table_entry_count: u32_(1, p),
            cmd_queue_offset: u64_(2, p),
            stat_queue_offset: u64_(3, p),
            ..MessageQueueInitArguments::default()
        };
        if r595 {
            mq.queue_element_hdr_size = u64_(4, p);
            mq.queue_element_size_min = u64_(5, p);
            mq.queue_element_size_max = u64_(6, p);
            mq.queue_header_align = u32_(7, p);
            mq.queue_element_align = u32_(8, p);
        }
        GspArgumentsCached {
            message_queue: mq,
            sr: GspSrInitArguments {
                old_level: u32_(4 + s, p),
                flags: u32_(5 + s, p),
                in_pm_transition: b(6 + s, p),
            },
            gpu_instance: u32_(7 + s, p),
            dmem_stack: b(8 + s, p),
            profiler: GspMemRegion {
                pa: u64_(9 + s, p),
                size: u64_(10 + s, p),
            },
            sysmem_heap: GspMemRegion {
                pa: u64_(11 + s, p),
                size: u64_(12 + s, p),
            },
            rm_state_monitor_buffer: if r595 {
                GspMemRegion {
                    pa: u64_(18, p),
                    size: u64_(19, p),
                }
            } else {
                GspMemRegion::default()
            },
        }
    }

    fn check_arguments_cached_golden(abi: GspAbiVersion, golden: &[u8]) {
        let len = GspArgumentsCached::encoded_len(abi).unwrap();
        assert_eq!(golden.len(), GOLDEN_PATTERNS * len);
        for p in 0..GOLDEN_PATTERNS {
            let args = arguments_cached_pattern(p, abi);
            let mut buf = [0xa5u8; GSP_ARGUMENTS_CACHED_BYTES_595 + 8];
            assert_eq!(args.encode_for(abi, &mut buf).unwrap(), len);
            assert_image(golden, len, p, &buf, "GSP_ARGUMENTS_CACHED");
            assert!(buf[len..].iter().all(|&x| x == 0xa5));
            let want = &golden[p * len..(p + 1) * len];
            assert_eq!(GspArgumentsCached::decode_for(abi, want).unwrap(), args);
        }
    }

    #[test]
    fn gsp_arguments_cached_matches_580_header_golden() {
        check_arguments_cached_golden(
            GspAbiVersion::R580,
            include_bytes!("testdata/gsp_arguments_cached_580.golden"),
        );
    }

    #[test]
    fn gsp_arguments_cached_matches_595_header_golden() {
        check_arguments_cached_golden(
            GspAbiVersion::R595,
            include_bytes!("testdata/gsp_arguments_cached_595.golden"),
        );
    }

    #[test]
    fn gsp_arguments_cached_abi_limits() {
        let mut buf = [0u8; GSP_ARGUMENTS_CACHED_BYTES_595];
        let with_queue_params = GspArgumentsCached {
            message_queue: MessageQueueInitArguments::default().with_595_queue_params(),
            ..GspArgumentsCached::default()
        };
        assert_eq!(
            with_queue_params.encode_for(GspAbiVersion::R580, &mut buf),
            Err(Error::BadVersion)
        );
        let n = with_queue_params
            .encode_for(GspAbiVersion::R595, &mut buf)
            .unwrap();
        // The 595 queue parameters are the 580 framing constants (message_queue_cpu.c).
        assert_eq!(rd_u64(&buf[..n], 0x20), 0x30);
        assert_eq!(rd_u64(&buf[..n], 0x28), 0x1000);
        assert_eq!(rd_u64(&buf[..n], 0x30), 0x10000);
        assert_eq!(rd_u32(&buf[..n], 0x38), 4);
        assert_eq!(rd_u32(&buf[..n], 0x3c), 12);
        assert_eq!(
            GspArgumentsCached::default().encode_for(GspAbiVersion::R620, &mut buf),
            Err(Error::BadVersion)
        );
    }

    #[test]
    fn gsp_static_info_handles_follow_abi_offsets() {
        let mut info = [0u8; GSP_STATIC_INFO_BYTES_580];
        wr_u32(
            &mut info,
            GSP_STATIC_INFO_H_INTERNAL_CLIENT_580,
            0xc1e0_0001,
        );
        wr_u32(
            &mut info,
            GSP_STATIC_INFO_H_INTERNAL_DEVICE_580,
            0xde00_0002,
        );
        wr_u32(
            &mut info,
            GSP_STATIC_INFO_H_INTERNAL_SUBDEVICE_580,
            0x5d00_0003,
        );
        wr_u32(
            &mut info,
            GSP_STATIC_INFO_H_INTERNAL_CLIENT_595,
            0xc1e0_0595,
        );
        wr_u32(
            &mut info,
            GSP_STATIC_INFO_H_INTERNAL_DEVICE_595,
            0xde00_0595,
        );
        wr_u32(
            &mut info,
            GSP_STATIC_INFO_H_INTERNAL_SUBDEVICE_595,
            0x5d00_0595,
        );
        assert_eq!(
            GspStaticInfoHandles::decode_for(GspAbiVersion::R580, &info),
            Ok(GspStaticInfoHandles {
                h_internal_client: 0xc1e0_0001,
                h_internal_device: 0xde00_0002,
                h_internal_subdevice: 0x5d00_0003,
            })
        );
        assert_eq!(
            GspStaticInfoHandles::decode_for(
                GspAbiVersion::R595,
                &info[..GSP_STATIC_INFO_BYTES_595]
            ),
            Ok(GspStaticInfoHandles {
                h_internal_client: 0xc1e0_0595,
                h_internal_device: 0xde00_0595,
                h_internal_subdevice: 0x5d00_0595,
            })
        );
        // A 595-sized reply is too short to be a 580 one.
        assert_eq!(
            GspStaticInfoHandles::decode_for(
                GspAbiVersion::R580,
                &info[..GSP_STATIC_INFO_BYTES_595]
            ),
            Err(Error::BufferTooSmall)
        );
        assert_eq!(
            GspStaticInfoHandles::decode_for(GspAbiVersion::R620, &info),
            Err(Error::BadVersion)
        );
    }

    #[test]
    fn r595_abi_param_events_and_framing() {
        assert_eq!(
            GspAbiVersion::from_module_param(595),
            Some(GspAbiVersion::R595)
        );
        assert!(!GspAbiVersion::R595.uses_mctp());
        assert!(!GspAbiVersion::R580.uses_mctp());
        assert!(GspAbiVersion::R620.uses_mctp());
        assert_eq!(event::num_events(GspAbiVersion::R580), 0x1024);
        assert_eq!(event::num_events(GspAbiVersion::R595), 0x102a);
        assert_eq!(event::num_events(GspAbiVersion::R620), 0x102e);
        // 0x1023 means different things in 580 and 595.
        assert_eq!(event::r580::NVLINK_ABM_FABRIC_HEALTH_MASK_UPDATE, 0x1023);
        assert_eq!(event::r595::TRIGGER_BUGCHECK, 0x1023);
    }

    #[test]
    fn map_memory_dma_v2c05_carries_kind_override_for_r595_only() {
        let p = MapMemoryDmaPayload {
            client: 0x1111_1111,
            device: 0x2222_2222,
            dma: 0x3333_3333,
            memory: 0x4444_4444,
            offset: 0x5555_5555_5555_5555,
            length: 0x6666_6666_6666_6666,
            flags: 0x7777_7777,
            kind_override: 0x0000_00fe,
            dma_offset: 0x8888_8888_8888_8888,
        };
        let (mut a, mut b) = ([0u8; 0x40], [0u8; 0x40]);
        assert_eq!(p.encode_for(GspAbiVersion::R595, &mut a), Ok(0x38));
        assert_eq!(p.encode_for(GspAbiVersion::R580, &mut b), Ok(0x38));
        // v2C_05 puts kindOverride in v03_00's padding; nothing else moves.
        assert_eq!(rd_u32(&a, MAP_MEMORY_DMA_V2C_05_KIND_OVERRIDE), 0xfe);
        assert_eq!(rd_u32(&b, MAP_MEMORY_DMA_V2C_05_KIND_OVERRIDE), 0);
        for off in (0..0x38).filter(|o| !(0x24..0x28).contains(o)) {
            assert_eq!(a[off], b[off], "byte +{off:#x}");
        }
        assert_eq!(rd_u64(&a, 0x28), 0x8888_8888_8888_8888);
        assert_eq!(
            MapMemoryDmaPayload::decode_for(GspAbiVersion::R595, &a),
            Ok(p)
        );
        assert_eq!(
            MapMemoryDmaPayload::decode_for(GspAbiVersion::R580, &b),
            Ok(MapMemoryDmaPayload {
                kind_override: 0,
                ..p
            })
        );
    }

    #[test]
    fn nvos46_ioctl_reads_dma_offset_at_0x30_not_kind_override() {
        let mut top = [0u8; NVOS46_BYTES];
        wr_u32(&mut top, 0x00, 0xc1);
        wr_u32(&mut top, 0x04, 0xde);
        wr_u32(&mut top, 0x08, 0xd3);
        wr_u32(&mut top, 0x0c, 0x3e);
        wr_u64(&mut top, 0x10, 0x1000);
        wr_u64(&mut top, 0x18, 0x2000);
        wr_u32(&mut top, 0x20, 0x11);
        wr_u32(&mut top, NVOS46_FLAGS2, 0x22);
        wr_u32(&mut top, NVOS46_KIND_OVERRIDE, 0xfe);
        wr_u64(&mut top, NVOS46_DMA_OFFSET, 0x0000_7f00_0000_0000);
        let p = Nvos46Params::decode(&top).unwrap();
        assert_eq!(p.flags2, 0x22);
        assert_eq!(p.kind_override, 0xfe);
        assert_eq!(p.dma_offset, 0x0000_7f00_0000_0000);
        // flags = 0x11 has no PAGE_KIND_OVERRIDE, so the kind is not forwarded.
        let rpc = p.rpc_payload(GspAbiVersion::R595).unwrap();
        assert_eq!(
            (rpc.kind_override, rpc.dma_offset),
            (0, 0x0000_7f00_0000_0000)
        );
        // The reply writes dmaOffset and status only; kindOverride is left as the caller set it.
        Nvos46Params::write_reply(&mut top, Some(0x0000_7f00_1234_0000), 0).unwrap();
        assert_eq!(rd_u64(&top, NVOS46_DMA_OFFSET), 0x0000_7f00_1234_0000);
        assert_eq!(rd_u32(&top, NVOS46_KIND_OVERRIDE), 0xfe);
        assert_eq!(rd_u32(&top, NVOS46_STATUS), 0);
        // A failed map leaves dmaOffset alone and reports the status.
        Nvos46Params::write_reply(&mut top, None, 0x56).unwrap();
        assert_eq!(rd_u64(&top, NVOS46_DMA_OFFSET), 0x0000_7f00_1234_0000);
        assert_eq!(rd_u32(&top, NVOS46_STATUS), 0x56);
        assert_eq!(
            Nvos46Params::decode(&top[..0x3f]),
            Err(Error::BufferTooSmall)
        );
    }

    #[test]
    fn nvos46_page_kind_is_resolved_like_virtmem_map_to() {
        let base = Nvos46Params {
            flags: 0x11,
            kind_override: 0xfe,
            ..Nvos46Params::default()
        };
        let with = |flags: u32| Nvos46Params { flags, ..base };
        for abi in [
            GspAbiVersion::R580,
            GspAbiVersion::R595,
            GspAbiVersion::R620,
        ] {
            // Neither flag: kind 0.
            assert_eq!(base.rpc_payload(abi).unwrap().kind_override, 0);
            // Explicit override: kindOverride is used.
            let ov = with(0x11 | NVOS46_FLAGS_PAGE_KIND_OVERRIDE_YES);
            assert_eq!(ov.rpc_payload(abi).unwrap().kind_override, 0xfe);
            // Both: INVALID_ARGUMENT in 580 and 595 alike.
            let both =
                with(0x11 | NVOS46_FLAGS_PAGE_KIND_OVERRIDE_YES | NVOS46_FLAGS_PAGE_KIND_VIRTUAL);
            assert_eq!(both.rpc_payload(abi), Err(NvStatus::INVALID_ARGUMENT));
        }
        // PAGE_KIND_VIRTUAL needs the virtual memory's kind, which only v2C_05 carries.
        let virt = with(0x11 | NVOS46_FLAGS_PAGE_KIND_VIRTUAL);
        assert_eq!(
            virt.rpc_payload(GspAbiVersion::R595),
            Err(NvStatus::NOT_SUPPORTED)
        );
        assert_eq!(
            virt.rpc_payload(GspAbiVersion::R580).unwrap().kind_override,
            0
        );
    }
}
