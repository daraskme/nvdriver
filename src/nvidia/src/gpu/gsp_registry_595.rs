//! The `SET_REGISTRY` init-RPC table a stock 595.99.02 Linux driver sends.
//!
//! Source of truth (595.99.02): `os_registry_init` (`kernel-open/nvidia/os-registry.c`)
//! writes every `nv_parms[]` entry (`kernel-open/nvidia/nv-reg.h`) as a global DWORD;
//! `initUnixSpecificRegistry` (`osinit.c`) adds `RMSecBusResetEnable` and
//! `RMForcePcieConfigSave` (= 1) to the per-GPU registry. `regCreateNewRegistryKey`
//! *prepends*, and `RmPackageRegistry` packs the global list then the per-GPU list, so the
//! packed order is: `nv_parms` reversed, then `RMForcePcieConfigSave`, `RMSecBusResetEnable`.
//! DWORD entries carry no data bytes (`len == 0`), so the table is
//! `8 + 16·n + Σ(strlen(name) + 1)` bytes.
//!
//! Not reproduced: the conditional keys `RmInitRegistry`'s caller writes when
//! `EnablePCIeGen3`, `EnableStreamMemOPs`, `RmForceBarPath`, `NvLinkDisable` or
//! `EnablePCIERelaxedOrderingMode` are set (all off by default), `RegistryDwords` /
//! `RmMsg` / `RmNvlinkBandwidth` strings (empty by default) and the notebook
//! `nb_reg_table` keys (not a notebook GPU).

/// `nv_parms[]` names in table order.
pub const NV_PARMS_595: [&str; 37] = [
    "ResmanDebugLevel",
    "RmLogonRC",
    "ModifyDeviceFiles",
    "DeviceFileUID",
    "DeviceFileGID",
    "DeviceFileMode",
    "InitializeSystemMemoryAllocations",
    "UsePageAttributeTable",
    "EnableMSI",
    "EnablePCIeGen3",
    "MemoryPoolSize",
    "KMallocHeapMaxSize",
    "VMallocHeapMaxSize",
    "IgnoreMMIOCheck",
    "EnableStreamMemOPs",
    "EnableUserNUMAManagement",
    "NvLinkDisable",
    "RmProfilingAdminOnly",
    "PreserveVideoMemoryAllocations",
    "UseKernelSuspendNotifiers",
    "EnableS0ixPowerManagement",
    "S0ixPowerManagementVideoMemoryThreshold",
    "DynamicPowerManagement",
    "DynamicPowerManagementVideoMemoryThreshold",
    "TegraGpuPgMask",
    "RegisterPCIDriver",
    "EnablePCIERelaxedOrderingMode",
    "EnableResizableBar",
    "EnableGpuFirmware",
    "EnableGpuFirmwareLogs",
    "RmNvlinkBandwidthLinkCount",
    "EnableDbgBreakpoint",
    "OpenRmEnableUnsupportedGpus",
    "DmaRemapPeerMmio",
    "ImexChannelCount",
    "CreateImexChannel0",
    "EnableSystemMemoryPools",
];

/// `nv-reg.h` defaults, index-matched to [`NV_PARMS_595`].
pub const NV_PARMS_595_DEFAULTS: [u32; 37] = [
    !0,    // ResmanDebugLevel
    1,     // RmLogonRC
    1,     // ModifyDeviceFiles
    0,     // DeviceFileUID
    0,     // DeviceFileGID
    0o666, // DeviceFileMode
    1,     // InitializeSystemMemoryAllocations
    !0,    // UsePageAttributeTable
    1,     // EnableMSI
    0,     // EnablePCIeGen3
    0,     // MemoryPoolSize
    0,     // KMallocHeapMaxSize
    0,     // VMallocHeapMaxSize
    0,     // IgnoreMMIOCheck
    0,     // EnableStreamMemOPs
    1,     // EnableUserNUMAManagement
    0,     // NvLinkDisable
    1,     // RmProfilingAdminOnly
    2,     // PreserveVideoMemoryAllocations (_AUTO)
    0,     // UseKernelSuspendNotifiers
    0,     // EnableS0ixPowerManagement
    256,   // S0ixPowerManagementVideoMemoryThreshold
    3,     // DynamicPowerManagement
    200,   // DynamicPowerManagementVideoMemoryThreshold
    !0,    // TegraGpuPgMask
    1,     // RegisterPCIDriver
    0,     // EnablePCIERelaxedOrderingMode
    0,     // EnableResizableBar
    0x12,  // EnableGpuFirmware (_DEFAULT_VALUE)
    2,     // EnableGpuFirmwareLogs (_ENABLE_ON_DEBUG)
    0,     // RmNvlinkBandwidthLinkCount
    0,     // EnableDbgBreakpoint
    1,     // OpenRmEnableUnsupportedGpus
    1,     // DmaRemapPeerMmio (_ENABLE)
    2048,  // ImexChannelCount
    0,     // CreateImexChannel0
    0x211, // EnableSystemMemoryPools (_DEFAULT)
];

/// Per-GPU keys from `initUnixSpecificRegistry`, in packed (reverse-write) order.
pub const UNIX_PER_GPU_KEYS_595: [&str; 2] = ["RMForcePcieConfigSave", "RMSecBusResetEnable"];

const ENTRY_COUNT: usize = NV_PARMS_595.len() + UNIX_PER_GPU_KEYS_595.len();
/// `REGISTRY_TABLE_ENTRY_TYPE_DWORD`.
const TYPE_DWORD: u8 = 1;

/// The `(name, value)` of packed entry `i` (no allocation; kernel-stack friendly).
fn entry(values: &[u32; 37], i: usize) -> (&'static str, u32) {
    if i < NV_PARMS_595.len() {
        let j = NV_PARMS_595.len() - 1 - i;
        (NV_PARMS_595[j], values[j])
    } else {
        (UNIX_PER_GPU_KEYS_595[i - NV_PARMS_595.len()], 1)
    }
}

/// Exact packed size for any `values`.
pub fn stock_registry_size_595() -> usize {
    let mut n = 8 + 16 * ENTRY_COUNT;
    let mut i = 0;
    while i < ENTRY_COUNT {
        n += entry(&NV_PARMS_595_DEFAULTS, i).0.len() + 1;
        i += 1;
    }
    n
}

/// Writes the packed table (`PACKED_REGISTRY_TABLE`) for `values` (index-matched to
/// [`NV_PARMS_595`]). Returns the size, `None` if `out` is too small.
pub fn encode_stock_registry_595(values: &[u32; 37], out: &mut [u8]) -> Option<usize> {
    let total = stock_registry_size_595();
    let o = out.get_mut(..total)?;
    crate::gpu::gsp_queues::zero_bytes_novec(o);
    o[0..4].copy_from_slice(&(total as u32).to_le_bytes());
    o[4..8].copy_from_slice(&(ENTRY_COUNT as u32).to_le_bytes());
    let mut name_at = 8 + 16 * ENTRY_COUNT;
    for i in 0..ENTRY_COUNT {
        let (name, value) = entry(values, i);
        let e = 8 + 16 * i;
        o[e..e + 4].copy_from_slice(&(name_at as u32).to_le_bytes());
        o[e + 4] = TYPE_DWORD;
        o[e + 8..e + 12].copy_from_slice(&value.to_le_bytes());
        o[e + 12..e + 16].copy_from_slice(&4u32.to_le_bytes());
        crate::gpu::gsp_queues::copy_bytes_novec(
            &mut o[name_at..name_at + name.len()],
            name.as_bytes(),
        );
        name_at += name.len() + 1; // NUL already zeroed
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::gpu::gsp_rpc::{encode_packed_registry, RegistryEntry, RegistryValue};
    use std::vec::Vec;

    #[test]
    fn matches_generic_packer_in_stock_order() {
        let mut v = NV_PARMS_595_DEFAULTS;
        v[18] = 1; // PreserveVideoMemoryAllocations=1, as modprobe.d sets it on this host
        let mut entries: Vec<RegistryEntry<'_>> = NV_PARMS_595
            .iter()
            .zip(v.iter())
            .rev()
            .map(|(n, d)| RegistryEntry {
                name: n,
                value: RegistryValue::Dword(*d),
            })
            .collect();
        for n in UNIX_PER_GPU_KEYS_595 {
            entries.push(RegistryEntry {
                name: n,
                value: RegistryValue::Dword(1),
            });
        }
        let mut a = [0u8; 4096];
        let mut b = [0u8; 4096];
        let na = encode_packed_registry(&entries, &mut a).unwrap();
        let nb = encode_stock_registry_595(&v, &mut b).unwrap();
        assert_eq!(na, nb);
        assert_eq!(&a[..na], &b[..nb]);
        // First packed entry is the last nv_parms key; the per-GPU keys close the table.
        let name_of = |i: usize| {
            let off = u32::from_le_bytes(b[8 + 16 * i..12 + 16 * i].try_into().unwrap()) as usize;
            let end = off + b[off..].iter().position(|&c| c == 0).unwrap();
            std::string::String::from(std::str::from_utf8(&b[off..end]).unwrap())
        };
        assert_eq!(name_of(0), "EnableSystemMemoryPools");
        assert_eq!(name_of(36), "ResmanDebugLevel");
        assert_eq!(name_of(38), "RMSecBusResetEnable");
        assert!(nb < 2048, "fits one RPC without CONTINUATION_RECORD: {nb}");
        assert_eq!(encode_stock_registry_595(&v, &mut [0u8; 100]), None);
    }
}
