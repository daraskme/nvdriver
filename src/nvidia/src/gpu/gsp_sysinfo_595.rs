//! `GspSystemInfo` for the 595.99.02 `GSP_SET_SYSTEM_INFO` init RPC (`0x48`).
//!
//! Source of truth: `src/nvidia/inc/kernel/gpu/gsp/gsp_static_config.h` (layout, 0x3b0
//! bytes, offsets checked by `tools/oracle_gsp_595.py`) and `_kgspPrepareSystemInfo` /
//! `clSyncWithGsp_IMPL` in 595 (what stock fills). The 580 encoder in `gsp_rpc` has a
//! different layout and must not be used for R595.
//!
//! `acpiMethodData` (0xa0..0x344): this driver evaluates no ACPI `_DOD`/`_DSM` methods. It
//! sends what stock `_acpiCacheMethodData` caches when they are absent (byte-checked
//! against the stock oracle capture, `reports/blackwell-gb202-oracle-analysis.md`): `bValid`
//! set, `_DOD` failed with `NV_ERR_GENERIC` (list length left at its 0x40-byte buffer),
//! JT and CAPS `_DSM` failed with `NV_ERR_OPERATING_SYSTEM`, MUX table empty.

/// `sizeof(GspSystemInfo)` in 595.99.02.
pub const GSP_SYSTEM_INFO_595_BYTES: usize = 0x3b0;

/// `BUSINFO` (`g_chipset_nvoc.h`), 10 bytes, 2-byte aligned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BusInfo {
    pub device_id: u16,
    pub vendor_id: u16,
    pub subdevice_id: u16,
    pub subvendor_id: u16,
    pub revision_id: u8,
}

/// `GSP_VF_INFO` (SR-IOV), all zero when SR-IOV is off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GspVfInfo {
    pub total_vfs: u32,
    pub first_vf_offset: u32,
    pub first_vf_bar0: u64,
    pub first_vf_bar1: u64,
    pub first_vf_bar2: u64,
    pub b64bit_bar0: bool,
    pub b64bit_bar1: bool,
    pub b64bit_bar2: bool,
}

/// Bit positions of `clPdbProperties`: the `CL_SYNC_PDB` order of 595.99.02
/// `clSyncWithGsp_IMPL` (`chipset.c`), which added `WAR_4802761_ENABLED` at 10 (Codex r20:
/// the 580-era 26/30/31 were stale).
pub mod cl_pdb {
    pub const PCIE_CONFIG_ACCESSIBLE: u32 = 0;
    pub const IS_CHIPSET_IN_ASPM_POR_LIST: u32 = 7;
    pub const ASPM_L1_UPSTREAM_PORT_SUPPORTED: u32 = 13;
    pub const NOSNOOP_NOT_CAPABLE: u32 = 17;
    pub const UPSTREAM_LTR_SUPPORTED: u32 = 27;
    pub const UNSUPPORTED_CHIPSET: u32 = 31;
    pub const IS_CHIPSET_IO_COHERENT: u32 = 32;
}

/// Every scalar `GspSystemInfo` field stock 595 fills; anything not listed is zero.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GspSystemInfo595 {
    pub gpu_phys_addr: u64,                           // 0x00 BAR0 bus address
    pub gpu_phys_fb_addr: u64,                        // 0x08 BAR1
    pub gpu_phys_inst_addr: u64,                      // 0x10 BAR2/3
    pub gpu_phys_io_addr: u64,                        // 0x18
    pub nv_domain_bus_device_func: u64,               // 0x20 gpuEncodeDomainBusDevice
    pub sim_access_buf_phys_addr: u64,                // 0x28 simulation only
    pub notify_op_shared_surface_phys_addr: u64,      // 0x30
    pub pcie_atomics_op_mask: u64,                    // 0x38
    pub console_mem_size: u64,                        // 0x40
    pub max_user_va: u64,                             // 0x48
    pub pci_config_mirror_base: u32,                  // 0x50 (GB20x: NV_EP_PCFGM)
    pub pci_config_mirror_size: u32,                  // 0x54
    pub pci_device_id: u32,                           // 0x58 (device << 16) | vendor
    pub pci_sub_device_id: u32,                       // 0x5c (subdevice << 16) | subvendor
    pub pci_revision_id: u32,                         // 0x60
    pub pcie_atomics_cpl_device_cap_mask: u32,        // 0x64
    pub oor_arch: u8,                                 // 0x68
    pub cl_pdb_properties: u64,                       // 0x70
    pub chipset: u32,                                 // 0x78
    pub gpu_behind_bridge: bool,                      // 0x7c
    pub flr_supported: bool,                          // 0x7d
    pub b64b_bar0_supported: bool,                    // 0x7e
    pub mnoc_available: bool,                         // 0x7f
    pub chipset_l1ss_enable: u32,                     // 0x80
    pub upstream_l0s_unsupported: bool,               // 0x84
    pub upstream_l1_unsupported: bool,                // 0x85
    pub upstream_l1_por_supported: bool,              // 0x86
    pub upstream_l1_por_mobile_only: bool,            // 0x87
    pub system_has_mux: bool,                         // 0x88
    pub upstream_address_valid: u8,                   // 0x89
    pub fhb_bus_info: BusInfo,                        // 0x8a
    pub chipset_id_info: BusInfo,                     // 0x94
    pub hypervisor_type: u32,                         // 0x344
    pub virtual_config_bits: u16,                     // 0x348
    pub is_passthru: bool,                            // 0x34a
    pub sys_timer_offset_ns: u64,                     // 0x350
    pub vf_info: GspVfInfo,                           // 0x358
    pub is_primary: bool,                             // 0x380
    pub unix_hdmi_frl_compliance: bool,               // 0x381
    pub is_grid_build: bool,                          // 0x382
    pub pcie_link_cap: u32,                           // 0x384 pcieConfigReg.linkCap
    pub grid_build_csp: u32,                          // 0x388
    pub preserve_video_memory_allocations: bool,      // 0x38c
    pub tdr_event_supported: bool,                    // 0x38d
    pub feature_stretch_vblank_capable: bool,         // 0x38e
    pub enable_dynamic_granularity_page_arrays: bool, // 0x38f
    pub clock_boost_supported: bool,                  // 0x390
    pub host_page_size: u64,                          // 0x398
    pub is_cmc_based_hws: bool,                       // 0x3a0
    pub gsp_nocat_enabled: bool,                      // 0x3a1
    pub s0ix_support: bool,                           // 0x3a2
    pub window_channel_always_mapped: bool,           // 0x3a3
    pub pcie_power_control_value: u32,                // 0x3a4
    pub pcie_power_control_present: bool,             // 0x3a8
    pub pf0_device_control2_reg: u32,                 // 0x3ac
    /// Encode `acpiMethodData` as stock does with no ACPI methods (see module docs).
    pub acpi_methods_absent: bool,
}

/// `NV_EP_PCFGM` (`kbifGetPciConfigSpacePriMirror_GH100`, which GB202 binds): the BAR0
/// window of the GPU's config space. Only GB100/GB102/GB110/GB112 have none.
pub const GB20X_PCI_CONFIG_MIRROR_BASE: u32 = 0x9_2000;
pub const GB20X_PCI_CONFIG_MIRROR_SIZE: u32 = 0x1000;

/// `kbifReadPcieCplCapsFromConfigSpace_GB10B` (GB202): the completer-atomics mask
/// (`BIF_PCIE_CPL_ATOMICS_*`: FETCHADD_32 0, FETCHADD_64 1, SWAP_32 2, SWAP_64 3, CAS_32 4,
/// CAS_64 5, CAS_128 6) from `NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2` bits 7, 8, 9.
pub const fn cpl_atomics_mask(device_caps2: u32) -> u32 {
    let mut m = 0;
    if device_caps2 & (1 << 7) != 0 {
        m |= (1 << 0) | (1 << 2) | (1 << 4);
    }
    if device_caps2 & (1 << 8) != 0 {
        m |= (1 << 1) | (1 << 3) | (1 << 5);
    }
    if device_caps2 & (1 << 9) != 0 {
        m |= 1 << 6;
    }
    m
}

/// `NV_ERR_GENERIC` / `NV_ERR_OPERATING_SYSTEM`, as the absent ACPI methods report them.
const ACPI_DOD_ABSENT: u32 = 0xffff;
const ACPI_DSM_ABSENT: u32 = 0x59;

fn w16(o: &mut [u8], at: usize, v: u16) {
    o[at..at + 2].copy_from_slice(&v.to_le_bytes());
}
fn w32(o: &mut [u8], at: usize, v: u32) {
    o[at..at + 4].copy_from_slice(&v.to_le_bytes());
}
fn w64(o: &mut [u8], at: usize, v: u64) {
    o[at..at + 8].copy_from_slice(&v.to_le_bytes());
}

fn bus_info(o: &mut [u8], at: usize, b: &BusInfo) {
    w16(o, at, b.device_id);
    w16(o, at + 2, b.vendor_id);
    w16(o, at + 4, b.subdevice_id);
    w16(o, at + 6, b.subvendor_id);
    o[at + 8] = b.revision_id;
}

impl GspSystemInfo595 {
    /// Writes the whole 0x3b0-byte structure (padding and ACPI data zeroed). Returns the
    /// byte count, `None` if `out` is too small.
    pub fn encode(&self, out: &mut [u8]) -> Option<usize> {
        let o = out.get_mut(..GSP_SYSTEM_INFO_595_BYTES)?;
        crate::gpu::gsp_queues::zero_bytes_novec(o);
        w64(o, 0x00, self.gpu_phys_addr);
        w64(o, 0x08, self.gpu_phys_fb_addr);
        w64(o, 0x10, self.gpu_phys_inst_addr);
        w64(o, 0x18, self.gpu_phys_io_addr);
        w64(o, 0x20, self.nv_domain_bus_device_func);
        w64(o, 0x28, self.sim_access_buf_phys_addr);
        w64(o, 0x30, self.notify_op_shared_surface_phys_addr);
        w64(o, 0x38, self.pcie_atomics_op_mask);
        w64(o, 0x40, self.console_mem_size);
        w64(o, 0x48, self.max_user_va);
        w32(o, 0x50, self.pci_config_mirror_base);
        w32(o, 0x54, self.pci_config_mirror_size);
        w32(o, 0x58, self.pci_device_id);
        w32(o, 0x5c, self.pci_sub_device_id);
        w32(o, 0x60, self.pci_revision_id);
        w32(o, 0x64, self.pcie_atomics_cpl_device_cap_mask);
        o[0x68] = self.oor_arch;
        w64(o, 0x70, self.cl_pdb_properties);
        w32(o, 0x78, self.chipset);
        o[0x7c] = self.gpu_behind_bridge as u8;
        o[0x7d] = self.flr_supported as u8;
        o[0x7e] = self.b64b_bar0_supported as u8;
        o[0x7f] = self.mnoc_available as u8;
        w32(o, 0x80, self.chipset_l1ss_enable);
        o[0x84] = self.upstream_l0s_unsupported as u8;
        o[0x85] = self.upstream_l1_unsupported as u8;
        o[0x86] = self.upstream_l1_por_supported as u8;
        o[0x87] = self.upstream_l1_por_mobile_only as u8;
        o[0x88] = self.system_has_mux as u8;
        o[0x89] = self.upstream_address_valid;
        bus_info(o, 0x8a, &self.fhb_bus_info);
        bus_info(o, 0x94, &self.chipset_id_info);
        if self.acpi_methods_absent {
            // ACPI_METHOD_DATA: bValid 0xa0, dod {status 0xa4, acpiIdListLen 0xa8, list},
            // jt {status 0xec, ..}, mux 0xf8..0x33c (empty), caps {status 0x33c, ..}.
            o[0xa0] = 1;
            w32(o, 0xa4, ACPI_DOD_ABSENT);
            w32(o, 0xa8, 0x40);
            w32(o, 0xec, ACPI_DSM_ABSENT);
            w32(o, 0x33c, ACPI_DSM_ABSENT);
        }
        w32(o, 0x344, self.hypervisor_type);
        w16(o, 0x348, self.virtual_config_bits);
        o[0x34a] = self.is_passthru as u8;
        w64(o, 0x350, self.sys_timer_offset_ns);
        let vf = &self.vf_info;
        w32(o, 0x358, vf.total_vfs);
        w32(o, 0x35c, vf.first_vf_offset);
        w64(o, 0x360, vf.first_vf_bar0);
        w64(o, 0x368, vf.first_vf_bar1);
        w64(o, 0x370, vf.first_vf_bar2);
        o[0x378] = vf.b64bit_bar0 as u8;
        o[0x379] = vf.b64bit_bar1 as u8;
        o[0x37a] = vf.b64bit_bar2 as u8;
        o[0x380] = self.is_primary as u8;
        o[0x381] = self.unix_hdmi_frl_compliance as u8;
        o[0x382] = self.is_grid_build as u8;
        w32(o, 0x384, self.pcie_link_cap);
        w32(o, 0x388, self.grid_build_csp);
        o[0x38c] = self.preserve_video_memory_allocations as u8;
        o[0x38d] = self.tdr_event_supported as u8;
        o[0x38e] = self.feature_stretch_vblank_capable as u8;
        o[0x38f] = self.enable_dynamic_granularity_page_arrays as u8;
        o[0x390] = self.clock_boost_supported as u8;
        w64(o, 0x398, self.host_page_size);
        o[0x3a0] = self.is_cmc_based_hws as u8;
        o[0x3a1] = self.gsp_nocat_enabled as u8;
        o[0x3a2] = self.s0ix_support as u8;
        o[0x3a3] = self.window_channel_always_mapped as u8;
        w32(o, 0x3a4, self.pcie_power_control_value);
        o[0x3a8] = self.pcie_power_control_present as u8;
        w32(o, 0x3ac, self.pf0_device_control2_reg);
        Some(GSP_SYSTEM_INFO_595_BYTES)
    }
}

/// `gpuEncodeDomainBusDevice` (`g_gpu_nvoc.h`: `NVGPU_BUSDEVICE_DOMAIN 63:32`, `_BUS 15:8`,
/// `_DEVICE 7:0`), fed from `nv_encode_pci_info` with the PCI *slot* (no function bits).
pub const fn encode_domain_bus_device(domain: u32, bus: u8, slot: u8) -> u64 {
    ((domain as u64) << 32) | ((bus as u64) << 8) | slot as u64
}

/// What the host knows about the GPU's PCI function, as stock reads it at attach time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HostPciInfo {
    /// CPU physical addresses of NV BAR0 (regs), BAR1 (FB) and BAR2 (IMEM: OS BAR 3 for
    /// 64-bit BARs), as `nv->bars[NV_GPU_BAR_INDEX_*].cpu_address`.
    pub bar0: u64,
    pub bar1: u64,
    pub bar2: u64,
    pub bar0_is_64bit: bool,
    pub domain: u32,
    pub bus: u8,
    pub slot: u8,
    pub vendor_id: u16,
    pub device_id: u16,
    pub subsystem_vendor_id: u16,
    pub subsystem_id: u16,
    pub revision_id: u8,
    /// `NV_EP_PCFG_GPU_LINK_CAPABILITIES` (0x6c, `kbifGetGpuLinkCapabilities`) and
    /// `NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2` (0x84, completer atomics), read at the GPU's
    /// fixed config offsets as stock does: a VFIO guest on the q35 root bus does not link
    /// the PCIe capability into the chain, so capability-walking helpers find nothing.
    pub link_cap: u32,
    pub device_caps2: u32,
    pub flr_supported: bool,
    /// The VGA/boot device (`PDB_PROP_GPU_PRIMARY_DEVICE`).
    pub is_primary: bool,
    /// Running as a KVM guest with the GPU passed through (`bIsPassthru`, KVM type).
    pub kvm_passthrough_guest: bool,
    /// `TASK_SIZE` (`os_get_max_user_va`) and `PAGE_SIZE`.
    pub max_user_va: u64,
    pub host_page_size: u64,
    /// `NVreg_PreserveVideoMemoryAllocations != 0` resolved by the caller.
    pub preserve_video_memory_allocations: bool,
}

/// `OOR_ARCH_X86_64` (`g_gpu_nvoc.h`).
pub const OOR_ARCH_X86_64: u8 = 0;
/// `HYPERVISOR_TYPE` (`nv-hypervisor.h`).
pub const OS_HYPERVISOR_KVM: u32 = 3;
pub const OS_HYPERVISOR_UNKNOWN: u32 = 4;

impl GspSystemInfo595 {
    /// `_kgspPrepareSystemInfo` for a GB20x GPU on an x86-64 Linux host. Checked field by
    /// field against stock 595.99.02 in the same KVM/VFIO guest (oracle capture,
    /// `reports/blackwell-gb202-oracle-analysis.md`). Zero, as stock sends them there:
    /// `Chipset`, `FHBBusInfo`, `chipsetIDInfo`, `chipsetL1ssEnable`, the upstream-port ASPM
    /// flags, `pcieAtomicsOpMask`, `pciePowerControl*`, `consoleMemSize`,
    /// `bEnableDynamicGranularityPageArrays`, `bTdrEventSupported`; SR-IOV and simulation
    /// are off. On bare metal stock may also fill the chipset fields from its tables.
    /// `sysTimerOffsetNs` is patched in at boot (`SYS_TIMER_OFFSET_NS_OFFSET`), as stock sets
    /// it after GFW boot.
    pub fn for_host(h: &HostPciInfo) -> Self {
        Self {
            gpu_phys_addr: h.bar0,
            gpu_phys_fb_addr: h.bar1,
            // gpumgrAttachGpu: no IMEM BAR → the BAR0 PRAMIN window.
            gpu_phys_inst_addr: if h.bar2 != 0 {
                h.bar2
            } else {
                h.bar0 + 0x70_0000
            },
            nv_domain_bus_device_func: encode_domain_bus_device(h.domain, h.bus, h.slot),
            max_user_va: h.max_user_va,
            pci_device_id: (u32::from(h.device_id) << 16) | u32::from(h.vendor_id),
            pci_sub_device_id: (u32::from(h.subsystem_id) << 16) | u32::from(h.subsystem_vendor_id),
            pci_revision_id: h.revision_id.into(),
            oor_arch: OOR_ARCH_X86_64,
            // `clConstruct_IMPL` sets IO coherency by default (only Tegra clears it). In an
            // HVM guest `gpuDetermineVirtualMode`-path `_setPlatformNoHostbridgeDetect(TRUE)`
            // skips host-bridge detection, so no chipset setup function sets
            // PCIE_CONFIG_ACCESSIBLE; passthrough sets NOSNOOP_NOT_CAPABLE (Codex r21, a
            // static prediction to confirm with the stock oracle capture).
            cl_pdb_properties: (1 << cl_pdb::IS_CHIPSET_IO_COHERENT)
                | if h.kvm_passthrough_guest {
                    1 << cl_pdb::NOSNOOP_NOT_CAPABLE
                } else {
                    1 << cl_pdb::PCIE_CONFIG_ACCESSIBLE
                },
            // `objClInitGpuPortData`: valid either for the found upstream port or, when none
            // is found (hypervisor), for the assumed 0:0.0.
            upstream_address_valid: 1,
            flr_supported: h.flr_supported,
            b64b_bar0_supported: h.bar0_is_64bit,
            hypervisor_type: if h.kvm_passthrough_guest {
                OS_HYPERVISOR_KVM
            } else {
                OS_HYPERVISOR_UNKNOWN
            },
            is_passthru: h.kvm_passthrough_guest,
            is_primary: h.is_primary,
            pcie_link_cap: h.link_cap,
            preserve_video_memory_allocations: h.preserve_video_memory_allocations,
            host_page_size: h.host_page_size,
            // kbifCacheDeviceControlStatus2Reg is the no-op stub off GB100/GB102/GB11x.
            pf0_device_control2_reg: 0,
            pci_config_mirror_base: GB20X_PCI_CONFIG_MIRROR_BASE,
            pci_config_mirror_size: GB20X_PCI_CONFIG_MIRROR_SIZE,
            pcie_atomics_cpl_device_cap_mask: cpl_atomics_mask(h.device_caps2),
            // NVOC defaults: PDB_PROP_GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED (g_gpu_nvoc.c) and
            // PDB_PROP_KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED (g_kern_disp_nvoc.c) are set.
            unix_hdmi_frl_compliance: true,
            window_channel_always_mapped: true,
            acpi_methods_absent: true,
            ..Self::default()
        }
    }
}

/// Byte offset of `bClockBoostSupported`, for setting it after the FSP capability query
/// (which runs once registers are reachable, after the payload was built).
pub const CLOCK_BOOST_SUPPORTED_OFFSET: usize = 0x390;

/// Byte offset of `sysTimerOffsetNs` (u64, little-endian), set from
/// `gsp_boot_gb20x::gb20x_set_current_time` once registers are reachable.
pub const SYS_TIMER_OFFSET_NS_OFFSET: usize = 0x350;

#[cfg(test)]
mod tests;
