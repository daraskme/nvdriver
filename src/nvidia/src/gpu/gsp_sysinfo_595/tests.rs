extern crate std;
use super::*;
use std::{format, string::String, vec::Vec};

/// Every field distinct and non-zero, so a misplaced write shows up in the byte compare.
pub(crate) fn sample() -> GspSystemInfo595 {
    let bus = |k: u16| BusInfo {
        device_id: 0x1000 + k,
        vendor_id: 0x2000 + k,
        subdevice_id: 0x3000 + k,
        subvendor_id: 0x4000 + k,
        revision_id: 0x50 + k as u8,
    };
    GspSystemInfo595 {
        gpu_phys_addr: 0x1111_0000_0000_0001,
        gpu_phys_fb_addr: 0x1111_0000_0000_0002,
        gpu_phys_inst_addr: 0x1111_0000_0000_0003,
        gpu_phys_io_addr: 0x1111_0000_0000_0004,
        nv_domain_bus_device_func: encode_domain_bus_device(0x1234, 0x56, 0x07),
        sim_access_buf_phys_addr: 0x1111_0000_0000_0006,
        notify_op_shared_surface_phys_addr: 0x1111_0000_0000_0007,
        pcie_atomics_op_mask: 0x1111_0000_0000_0008,
        console_mem_size: 0x1111_0000_0000_0009,
        max_user_va: 0x1111_0000_0000_000a,
        pci_config_mirror_base: 0x2222_0001,
        pci_config_mirror_size: 0x2222_0002,
        pci_device_id: 0x2bb1_10de,
        pci_sub_device_id: 0x204b_10de,
        pci_revision_id: 0xa1,
        pcie_atomics_cpl_device_cap_mask: 0x2222_0006,
        oor_arch: 0x33,
        cl_pdb_properties: 0x4444_0000_0000_0001,
        chipset: 0x5555_0001,
        gpu_behind_bridge: true,
        flr_supported: true,
        b64b_bar0_supported: true,
        mnoc_available: true,
        chipset_l1ss_enable: 0x5555_0002,
        upstream_l0s_unsupported: true,
        upstream_l1_unsupported: true,
        upstream_l1_por_supported: true,
        upstream_l1_por_mobile_only: true,
        system_has_mux: true,
        upstream_address_valid: 0x66,
        fhb_bus_info: bus(1),
        chipset_id_info: bus(2),
        hypervisor_type: 0x7777_0001,
        virtual_config_bits: 0x7702,
        is_passthru: true,
        sys_timer_offset_ns: 0x8888_0000_0000_0001,
        vf_info: GspVfInfo {
            total_vfs: 0x9999_0001,
            first_vf_offset: 0x9999_0002,
            first_vf_bar0: 0x9999_0000_0000_0003,
            first_vf_bar1: 0x9999_0000_0000_0004,
            first_vf_bar2: 0x9999_0000_0000_0005,
            b64bit_bar0: true,
            b64bit_bar1: true,
            b64bit_bar2: true,
        },
        is_primary: true,
        unix_hdmi_frl_compliance: true,
        is_grid_build: true,
        pcie_link_cap: 0xaaaa_0001,
        grid_build_csp: 0xaaaa_0002,
        preserve_video_memory_allocations: true,
        tdr_event_supported: true,
        feature_stretch_vblank_capable: true,
        enable_dynamic_granularity_page_arrays: true,
        clock_boost_supported: true,
        host_page_size: 0xbbbb_0000_0000_1000,
        is_cmc_based_hws: true,
        gsp_nocat_enabled: true,
        s0ix_support: true,
        window_channel_always_mapped: true,
        pcie_power_control_value: 0xcccc_0001,
        pcie_power_control_present: true,
        pf0_device_control2_reg: 0xcccc_0002,
        acpi_methods_absent: false,
    }
}

/// `(C member path, value)` for every field `sample()` sets, consumed by the oracle.
pub(crate) fn c_fields(s: &GspSystemInfo595) -> Vec<(String, u64)> {
    let mut v: Vec<(String, u64)> = [
        ("gpuPhysAddr", s.gpu_phys_addr),
        ("gpuPhysFbAddr", s.gpu_phys_fb_addr),
        ("gpuPhysInstAddr", s.gpu_phys_inst_addr),
        ("gpuPhysIoAddr", s.gpu_phys_io_addr),
        ("nvDomainBusDeviceFunc", s.nv_domain_bus_device_func),
        ("simAccessBufPhysAddr", s.sim_access_buf_phys_addr),
        (
            "notifyOpSharedSurfacePhysAddr",
            s.notify_op_shared_surface_phys_addr,
        ),
        ("pcieAtomicsOpMask", s.pcie_atomics_op_mask),
        ("consoleMemSize", s.console_mem_size),
        ("maxUserVa", s.max_user_va),
        ("pciConfigMirrorBase", s.pci_config_mirror_base.into()),
        ("pciConfigMirrorSize", s.pci_config_mirror_size.into()),
        ("PCIDeviceID", s.pci_device_id.into()),
        ("PCISubDeviceID", s.pci_sub_device_id.into()),
        ("PCIRevisionID", s.pci_revision_id.into()),
        (
            "pcieAtomicsCplDeviceCapMask",
            s.pcie_atomics_cpl_device_cap_mask.into(),
        ),
        ("oorArch", s.oor_arch.into()),
        ("clPdbProperties", s.cl_pdb_properties),
        ("Chipset", s.chipset.into()),
        ("bGpuBehindBridge", s.gpu_behind_bridge.into()),
        ("bFlrSupported", s.flr_supported.into()),
        ("b64bBar0Supported", s.b64b_bar0_supported.into()),
        ("bMnocAvailable", s.mnoc_available.into()),
        ("chipsetL1ssEnable", s.chipset_l1ss_enable.into()),
        ("bUpstreamL0sUnsupported", s.upstream_l0s_unsupported.into()),
        ("bUpstreamL1Unsupported", s.upstream_l1_unsupported.into()),
        (
            "bUpstreamL1PorSupported",
            s.upstream_l1_por_supported.into(),
        ),
        (
            "bUpstreamL1PorMobileOnly",
            s.upstream_l1_por_mobile_only.into(),
        ),
        ("bSystemHasMux", s.system_has_mux.into()),
        ("upstreamAddressValid", s.upstream_address_valid.into()),
        ("hypervisorType", s.hypervisor_type.into()),
        ("virtualConfigBits", s.virtual_config_bits.into()),
        ("bIsPassthru", s.is_passthru.into()),
        ("sysTimerOffsetNs", s.sys_timer_offset_ns),
        ("gspVFInfo.totalVFs", s.vf_info.total_vfs.into()),
        ("gspVFInfo.firstVFOffset", s.vf_info.first_vf_offset.into()),
        ("gspVFInfo.FirstVFBar0Address", s.vf_info.first_vf_bar0),
        ("gspVFInfo.FirstVFBar1Address", s.vf_info.first_vf_bar1),
        ("gspVFInfo.FirstVFBar2Address", s.vf_info.first_vf_bar2),
        ("gspVFInfo.b64bitBar0", s.vf_info.b64bit_bar0.into()),
        ("gspVFInfo.b64bitBar1", s.vf_info.b64bit_bar1.into()),
        ("gspVFInfo.b64bitBar2", s.vf_info.b64bit_bar2.into()),
        ("bIsPrimary", s.is_primary.into()),
        (
            "bIsUnixHdmiFrlComplianceEnabled",
            s.unix_hdmi_frl_compliance.into(),
        ),
        ("isGridBuild", s.is_grid_build.into()),
        ("pcieConfigReg.linkCap", s.pcie_link_cap.into()),
        ("gridBuildCsp", s.grid_build_csp.into()),
        (
            "bPreserveVideoMemoryAllocations",
            s.preserve_video_memory_allocations.into(),
        ),
        ("bTdrEventSupported", s.tdr_event_supported.into()),
        (
            "bFeatureStretchVblankCapable",
            s.feature_stretch_vblank_capable.into(),
        ),
        (
            "bEnableDynamicGranularityPageArrays",
            s.enable_dynamic_granularity_page_arrays.into(),
        ),
        ("bClockBoostSupported", s.clock_boost_supported.into()),
        ("hostPageSize", s.host_page_size),
        ("bIsCmcBasedHws", s.is_cmc_based_hws.into()),
        ("bGspNocatEnabled", s.gsp_nocat_enabled.into()),
        ("bS0ixSupport", s.s0ix_support.into()),
        (
            "bWindowChannelAlwaysMapped",
            s.window_channel_always_mapped.into(),
        ),
        ("pciePowerControlValue", s.pcie_power_control_value.into()),
        (
            "bPciePowerControlPresent",
            s.pcie_power_control_present.into(),
        ),
        ("pf0DeviceControl2Reg", s.pf0_device_control2_reg.into()),
    ]
    .iter()
    .map(|(k, v)| (String::from(*k), *v))
    .collect();
    for (name, b) in [
        ("FHBBusInfo", &s.fhb_bus_info),
        ("chipsetIDInfo", &s.chipset_id_info),
    ] {
        v.push((format!("{name}.deviceID"), b.device_id.into()));
        v.push((format!("{name}.vendorID"), b.vendor_id.into()));
        v.push((format!("{name}.subdeviceID"), b.subdevice_id.into()));
        v.push((format!("{name}.subvendorID"), b.subvendor_id.into()));
        v.push((format!("{name}.revisionID"), b.revision_id.into()));
    }
    v
}

#[test]
fn encodes_595_offsets() {
    let mut out = [0xeeu8; GSP_SYSTEM_INFO_595_BYTES + 4];
    assert_eq!(sample().encode(&mut out), Some(0x3b0));
    let u32_at = |o: usize| u32::from_le_bytes(out[o..o + 4].try_into().unwrap());
    let u64_at = |o: usize| u64::from_le_bytes(out[o..o + 8].try_into().unwrap());
    assert_eq!(u64_at(0x20), 0x0000_1234_0000_5607);
    assert_eq!(u32_at(0x58), 0x2bb1_10de);
    assert_eq!(u64_at(0x70), 0x4444_0000_0000_0001);
    assert_eq!(u32_at(0x344), 0x7777_0001);
    assert_eq!(u64_at(0x398), 0xbbbb_0000_0000_1000);
    assert_eq!(u32_at(0x3ac), 0xcccc_0002);
    // ACPI method data stays invalid/zero and nothing past the struct is touched.
    assert!(out[0xa0..0x344].iter().all(|&b| b == 0));
    assert_eq!(&out[0x3b0..], &[0xee; 4]);
    assert_eq!(sample().encode(&mut [0u8; 0x3af]), None);
}

/// `NV_RS_ORACLE_DUMP=1`: field values and encoded bytes for `tools/oracle_gsp_595.py`.
#[test]
fn dump_for_oracle() {
    if std::env::var_os("NV_RS_ORACLE_DUMP").is_none() {
        return;
    }
    let s = sample();
    for (k, v) in c_fields(&s) {
        std::println!("ORACLE\tfield\t{k}\t{v:#x}");
    }
    let mut out = [0u8; GSP_SYSTEM_INFO_595_BYTES];
    s.encode(&mut out).unwrap();
    let hex: String = out.iter().map(|b| format!("{b:02x}")).collect();
    std::println!("ORACLE\tbytes\t{hex}");
}

#[test]
fn for_host_maps_this_machines_gpu() {
    // RTX PRO 6000 Blackwell WS at 0000:01:00.0 in a KVM guest.
    let h = HostPciInfo {
        bar0: 0xfb00_0000,
        bar1: 0x40_0000_0000,
        bar2: 0x60_0000_0000,
        bar0_is_64bit: false,
        domain: 0,
        bus: 1,
        slot: 0,
        vendor_id: 0x10de,
        device_id: 0x2bb1,
        subsystem_vendor_id: 0x10de,
        subsystem_id: 0x204b,
        revision_id: 0xa1,
        link_cap: 0x0047_a845,
        device_caps2: 0x0007_0993,
        flr_supported: true,
        is_primary: false,
        kvm_passthrough_guest: true,
        max_user_va: 0x7fff_ffff_f000,
        host_page_size: 4096,
        preserve_video_memory_allocations: true,
    };
    let s = GspSystemInfo595::for_host(&h);
    assert_eq!(s.pci_device_id, 0x2bb1_10de);
    assert_eq!(s.pci_sub_device_id, 0x204b_10de);
    assert_eq!(s.nv_domain_bus_device_func, 0x100);
    assert_eq!(
        (s.hypervisor_type, s.is_passthru),
        (OS_HYPERVISOR_KVM, true)
    );
    // NOSNOOP_NOT_CAPABLE (17, passthrough) and IS_CHIPSET_IO_COHERENT (32, clConstruct
    // default) in 595 clSyncWithGsp order; no host-bridge detection in an HVM guest, so
    // no PCIE_CONFIG_ACCESSIBLE (0).
    assert_eq!(s.cl_pdb_properties, (1 << 17) | (1 << 32));
    assert_eq!(s.upstream_address_valid, 1);
    let bare = GspSystemInfo595::for_host(&HostPciInfo {
        kvm_passthrough_guest: false,
        ..h
    });
    assert_eq!(
        (bare.hypervisor_type, bare.is_passthru),
        (OS_HYPERVISOR_UNKNOWN, false)
    );
    assert_eq!(bare.cl_pdb_properties, 1 | (1 << 32));
}

/// The `GspSystemInfo` stock 595.99.02 sent GSP-RM (INIT_DONE result 0) in the same
/// KVM/VFIO guest as attempt 2 (`reports/blackwell-gb202-oracle-serial.log`, 2026-12-04).
const STOCK_GB202_KVM_GUEST: &[u8; GSP_SYSTEM_INFO_595_BYTES] =
    include_bytes!("stock_gb202_kvm_guest.bin");

#[test]
fn for_host_matches_the_stock_oracle_capture_byte_for_byte() {
    // The guest's facts, from its config/resource dump in the oracle log.
    let h = HostPciInfo {
        bar0: 0xf800_0000,
        bar1: 0xe00_0000_0000,
        bar2: 0xe20_0000_0000,
        bar0_is_64bit: false,
        domain: 0,
        bus: 0,
        slot: 3,
        vendor_id: 0x10de,
        device_id: 0x2bb1,
        subsystem_vendor_id: 0x10de,
        subsystem_id: 0x204b,
        revision_id: 0xa1,
        link_cap: 0x0045_7905,     // config 0x6c
        device_caps2: 0x0007_0993, // config 0x84
        flr_supported: true,       // config 0x64 bit 28
        is_primary: false,
        kvm_passthrough_guest: true,
        max_user_va: 0x7fff_ffff_f000,
        host_page_size: 4096,
        preserve_video_memory_allocations: false,
    };
    let mut ours = [0u8; GSP_SYSTEM_INFO_595_BYTES];
    GspSystemInfo595::for_host(&h).encode(&mut ours).unwrap();
    // Set later in the boot from run-specific state: the notifier surface address, the
    // timer offset (wall clock) and the FSP clock-boost answer.
    let s = STOCK_GB202_KVM_GUEST;
    ours[0x30..0x38].copy_from_slice(&s[0x30..0x38]);
    ours[SYS_TIMER_OFFSET_NS_OFFSET..SYS_TIMER_OFFSET_NS_OFFSET + 8]
        .copy_from_slice(&s[SYS_TIMER_OFFSET_NS_OFFSET..SYS_TIMER_OFFSET_NS_OFFSET + 8]);
    ours[CLOCK_BOOST_SUPPORTED_OFFSET] = s[CLOCK_BOOST_SUPPORTED_OFFSET];
    let diff: Vec<usize> = (0..GSP_SYSTEM_INFO_595_BYTES)
        .filter(|&i| ours[i] != s[i])
        .collect();
    assert!(diff.is_empty(), "bytes differ from stock at {diff:x?}");
}

#[test]
fn completer_atomics_mask_follows_devcap2_bits() {
    assert_eq!(cpl_atomics_mask(0x0007_0993), 0x3f);
    assert_eq!(cpl_atomics_mask(1 << 9), 1 << 6);
    assert_eq!(cpl_atomics_mask(0), 0);
}
