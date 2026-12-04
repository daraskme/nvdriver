//! `SET_GUEST_SYSTEM_INFO` (0x01) for 595.99.02: the RPC stock GSP-client RM sends right
//! after `GSP_INIT_DONE`, before `GET_GSP_STATIC_INFO` (`kgspInitRm`), to exchange driver
//! identity and negotiate the VGX RPC version (`rpcSetGuestSystemInfo_v03_00`).
//!
//! Payload `rpc_set_guest_system_info_v03_00` (0x318 bytes): VGX major, minor, three buffer
//! lengths (256 each, `NV0000_CTRL_CMD_SYSTEM_GET_VGX_SYSTEM_INFO_BUFFER_SIZE`), changelist,
//! then three 256-byte strings. The strings are what the stock open 595.99.02 build carries
//! (checked in the installed `nvidia-595-open` module): `NV_VERSION_STRING`,
//! `NV_BUILD_BRANCH_VERSION` and `NV_DISPLAY_DRIVER_TITLE` of a non-buildmeister build
//! (`NV_BUILD_TYPE` "Private", `NV_BUILD_CHANGELIST_NUM` = `NV_BUILD_CL` = 0).

use super::gsp_boot_r595::{issue_rpc_and_wait_r595, R595Rpc, PAYLOAD_OFF_PUB};
use super::gsp_msgq::{GspRpcQueue, QueueMem, ELEMENT_BUF_BYTES};
use super::gsp_rpc::func;
use super::gsp_sequencer::SequencerHost;
use nv_rs_abi::NvStatus;

pub const SET_GUEST_SYSTEM_INFO_595_BYTES: usize = 0x318;
/// `VGX_MAJOR_VERSION_NUMBER` / `VGX_MINOR_VERSION_NUMBER` (vgpu_version.h).
pub const VGX_MAJOR: u32 = 0x2d;
pub const VGX_MINOR: u32 = 0x03;
/// `NV_VGPU_GRIDSW_VERSION_MIN_SUPPORTED_INTERNAL_{MAJOR,MINOR}`.
const MIN_MAJOR: u32 = 0x25;
const MIN_MINOR: u32 = 0x0e;
pub const GUEST_DRIVER_VERSION: &[u8] = b"595.99.02";
pub const GUEST_VERSION: &[u8] = b"rel/gpu_drv/r595/r597_06-386";
pub const GUEST_TITLE: &[u8] = b"Private r597_06 rel/gpu_drv/r595/r597_06-386 unknown";
const BUF: u32 = 256;

/// `RPC_VERSION_FROM_VGX_VERSION`: major 31:24, minor 23:16.
const fn rpc_version(major: u32, minor: u32) -> u32 {
    ((major & 0xff) << 24) | ((minor & 0xff) << 16)
}

/// Writes the payload for VGX version `major.minor` into `out[..0x318]`.
pub fn encode_guest_system_info(major: u32, minor: u32, out: &mut [u8]) -> Option<usize> {
    let o = out.get_mut(..SET_GUEST_SYSTEM_INFO_595_BYTES)?;
    super::gsp_queues::zero_bytes_novec(o);
    for (i, v) in [major, minor, BUF, BUF, BUF, 0].iter().enumerate() {
        o[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
    }
    super::gsp_queues::copy_bytes_novec(
        &mut o[0x18..0x18 + GUEST_DRIVER_VERSION.len()],
        GUEST_DRIVER_VERSION,
    );
    super::gsp_queues::copy_bytes_novec(&mut o[0x118..0x118 + GUEST_VERSION.len()], GUEST_VERSION);
    super::gsp_queues::copy_bytes_novec(&mut o[0x218..0x218 + GUEST_TITLE.len()], GUEST_TITLE);
    Some(SET_GUEST_SYSTEM_INFO_595_BYTES)
}

/// `rpcSetGuestSystemInfo_v03_00`. `scratch` holds the payload (0x318 bytes, out of the
/// caller's stack). Returns the negotiated VGX version. A nonzero `rpc_result_private`
/// whose reply carries a different version at least the minimum supported one is retried
/// once with that version (a second counted RPC), as stock does; otherwise it is the error.
#[allow(clippy::too_many_arguments)]
pub fn set_guest_system_info_r595<H: SequencerHost>(
    host: &mut H,
    q: &mut GspRpcQueue,
    mem: &mut (impl QueueMem + ?Sized),
    elem: &mut [u8; ELEMENT_BUF_BYTES],
    st: &mut R595Rpc,
    scratch: &mut [u8; SET_GUEST_SYSTEM_INFO_595_BYTES],
    send_polls: u32,
    reply_polls: u32,
) -> Result<(u32, u32), NvStatus> {
    encode_guest_system_info(VGX_MAJOR, VGX_MINOR, scratch).ok_or(NvStatus::INVALID_ARGUMENT)?;
    let reply = |elem: &[u8; ELEMENT_BUF_BYTES]| {
        let at = |o: usize| u32::from_le_bytes([elem[o], elem[o + 1], elem[o + 2], elem[o + 3]]);
        // rpc_result_private is header word 5 (RPC header at the element's RPC offset).
        (
            at(PAYLOAD_OFF_PUB),
            at(PAYLOAD_OFF_PUB + 4),
            at(PAYLOAD_OFF_PUB - 0x20 + 20),
        )
    };
    issue_rpc_and_wait_r595(
        host,
        q,
        mem,
        elem,
        st,
        func::SET_GUEST_SYSTEM_INFO,
        &scratch[..],
        send_polls,
        reply_polls,
    )?;
    let (mut major, mut minor, private) = reply(elem);
    if private != 0 {
        if (major, minor) != (VGX_MAJOR, VGX_MINOR)
            && rpc_version(major, minor) >= rpc_version(MIN_MAJOR, MIN_MINOR)
        {
            // Retry with the version the host asked for.
            encode_guest_system_info(major, minor, scratch).ok_or(NvStatus::INVALID_ARGUMENT)?;
            issue_rpc_and_wait_r595(
                host,
                q,
                mem,
                elem,
                st,
                func::SET_GUEST_SYSTEM_INFO,
                &scratch[..],
                send_polls,
                reply_polls,
            )?;
            let r = reply(elem);
            (major, minor) = (r.0, r.1);
        } else {
            return Err(NvStatus(private));
        }
    }
    Ok((major, minor))
}
