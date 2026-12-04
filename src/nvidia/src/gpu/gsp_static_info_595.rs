//! `GET_GSP_STATIC_INFO` for 595.99.02: the first RPC stock GSP-client RM issues after
//! `GSP_INIT_DONE` (`rpcGetGspStaticInfo_v14_00`, `_issueRpcAndWait`). The reply carries
//! `GspStaticConfigInfo` (595 `gsp_static_config.h`, 0x638 bytes; offsets checked against
//! the C struct by `tools/oracle_gsp_595.py`).

use super::gsp_boot_r595::{issue_rpc_and_wait_r595, R595Rpc, PAYLOAD_OFF_PUB};
use super::gsp_msgq::{GspRpcQueue, QueueMem, ELEMENT_BUF_BYTES};
use super::gsp_rpc::func;
use super::gsp_sequencer::SequencerHost;
use nv_rs_abi::NvStatus;

/// `sizeof(GspStaticConfigInfo)` in 595.99.02.
pub const GSP_STATIC_CONFIG_INFO_595_BYTES: usize = 0x638;
static ZERO_REQUEST: [u8; GSP_STATIC_CONFIG_INFO_595_BYTES] = [0; GSP_STATIC_CONFIG_INFO_595_BYTES];
/// `NV2080_GPU_MAX_NAME_STRING_LENGTH`.
pub const GPU_NAME_BYTES: usize = 0x40;

/// The fields the rest of the driver needs from `GspStaticConfigInfo`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GspStaticInfo595 {
    pub fb_length: u64,                       // 0x540
    pub gpu_name: [u8; GPU_NAME_BYTES],       // 0x548
    pub gpu_short_name: [u8; GPU_NAME_BYTES], // 0x588
    pub is_mig_supported: bool,               // 0x5d5
    pub bar1_pde_base: u64,                   // 0x5e0
    pub bar2_pde_base: u64,                   // 0x5e8
    pub vbios_valid: bool,                    // 0x5f0
    pub vbios_sub_vendor: u32,                // 0x5f4
    pub vbios_sub_device: u32,                // 0x5f8
    /// Handles of GSP-RM's internal client / device / subdevice (internal RMAPI control).
    pub h_internal_client: u32, // 0x600
    pub h_internal_device: u32,               // 0x604
    pub h_internal_subdevice: u32,            // 0x608
    pub self_hosted_mode: bool,               // 0x60c
    pub non_wpr_heap_offset: u64,             // 0x620 fwWprLayoutOffset.nonWprHeapOffset
    pub frts_offset: u64,                     // 0x628 fwWprLayoutOffset.frtsOffset
    pub system_reboot_required: bool,         // 0x630
}

impl Default for GspStaticInfo595 {
    fn default() -> Self {
        Self {
            fb_length: 0,
            gpu_name: [0; GPU_NAME_BYTES],
            gpu_short_name: [0; GPU_NAME_BYTES],
            is_mig_supported: false,
            bar1_pde_base: 0,
            bar2_pde_base: 0,
            vbios_valid: false,
            vbios_sub_vendor: 0,
            vbios_sub_device: 0,
            h_internal_client: 0,
            h_internal_device: 0,
            h_internal_subdevice: 0,
            self_hosted_mode: false,
            non_wpr_heap_offset: 0,
            frts_offset: 0,
            system_reboot_required: false,
        }
    }
}

impl GspStaticInfo595 {
    /// Fills `self` from a `GspStaticConfigInfo` image in place (no struct-sized moves, so
    /// the kernel object needs no `memcpy`). `false` if `b` is too short.
    pub fn decode_into(&mut self, b: &[u8]) -> bool {
        let Some(b) = b.get(..GSP_STATIC_CONFIG_INFO_595_BYTES) else {
            return false;
        };
        let u32_at = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
        let u64_at = |o: usize| u64::from(u32_at(o)) | (u64::from(u32_at(o + 4)) << 32);
        self.fb_length = u64_at(0x540);
        super::gsp_queues::copy_bytes_novec(&mut self.gpu_name, &b[0x548..0x588]);
        super::gsp_queues::copy_bytes_novec(&mut self.gpu_short_name, &b[0x588..0x5c8]);
        self.is_mig_supported = b[0x5d5] != 0;
        self.bar1_pde_base = u64_at(0x5e0);
        self.bar2_pde_base = u64_at(0x5e8);
        self.vbios_valid = b[0x5f0] != 0;
        self.vbios_sub_vendor = u32_at(0x5f4);
        self.vbios_sub_device = u32_at(0x5f8);
        self.h_internal_client = u32_at(0x600);
        self.h_internal_device = u32_at(0x604);
        self.h_internal_subdevice = u32_at(0x608);
        self.self_hosted_mode = b[0x60c] != 0;
        self.non_wpr_heap_offset = u64_at(0x620);
        self.frts_offset = u64_at(0x628);
        self.system_reboot_required = b[0x630] != 0;
        true
    }

    /// Convenience for tests and the oracle.
    pub fn decode(b: &[u8]) -> Option<Self> {
        let mut s = Self::default();
        s.decode_into(b).then_some(s)
    }
}

/// `rpcGetGspStaticInfo_v14_00` → `_issueRpcAndWait` (shared mapping, fatal events, counted
/// sequence): a zeroed 0x638-byte request; the reply is decoded in place into `out`.
#[allow(clippy::too_many_arguments)]
pub fn get_gsp_static_info_r595<H: SequencerHost>(
    host: &mut H,
    q: &mut GspRpcQueue,
    mem: &mut (impl QueueMem + ?Sized),
    elem: &mut [u8; ELEMENT_BUF_BYTES],
    st: &mut R595Rpc,
    send_polls: u32,
    reply_polls: u32,
    out: &mut GspStaticInfo595,
) -> Result<(), NvStatus> {
    // The zeroed request comes from static storage: kernel stack frames stay small.
    let plen = issue_rpc_and_wait_r595(
        host,
        q,
        mem,
        elem,
        st,
        func::GET_GSP_STATIC_INFO,
        &ZERO_REQUEST,
        send_polls,
        reply_polls,
    )?;
    if plen < GSP_STATIC_CONFIG_INFO_595_BYTES || !out.decode_into(&elem[PAYLOAD_OFF_PUB..]) {
        return Err(NvStatus(0x25)); // NV_ERR_INVALID_DATA
    }
    Ok(())
}

// Tests: `gsp_boot_r595::tests` (simulated GSP-RM).
