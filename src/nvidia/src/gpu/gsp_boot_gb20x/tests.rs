//! GB20x FSP start against the simulated FSP (from `gsp_fsp::tests`) plus a scripted GSP.
extern crate std;
use super::*;
use crate::gpu::gsp_fsp::tests::SimFsp;
use crate::gpu::registers::RegisterIo;
use std::vec::Vec;

struct Host {
    fsp: SimFsp,
    /// GSP falcon / RISC-V / PBUS registers.
    regs: std::collections::BTreeMap<u32, u32>,
    log: Vec<(char, u32, u32)>,
    /// GSP-FMC releases the target mask after the COT was acknowledged...
    cot_seen: bool,
    /// ... and, `lockdown_after` polls later, its PRIV lockdown.
    lockdown_after: u32,
    fmc_error: u32,
    riscv_active: bool,
}

impl Host {
    fn new() -> Self {
        let mut fsp = SimFsp::new(0);
        fsp.scratch = 0xff; // FSP boot complete
        let mut regs = std::collections::BTreeMap::new();
        regs.insert(NV_FUSE_OPT_SECURE_GSP_DEBUG_DIS, 1); // production fuse
        Self {
            fsp,
            regs,
            log: Vec::new(),
            cot_seen: false,
            lockdown_after: 3,
            fmc_error: 0,
            riscv_active: true,
        }
    }
}

const FSP_RANGE: core::ops::RangeInclusive<u32> = 0x008f_0000..=0x008f_ffff;

impl RegisterIo for Host {
    fn read32(&mut self, a: u32) -> Result<u32, NvStatus> {
        if FSP_RANGE.contains(&a) || a == gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202 {
            return self.fsp.read32(a);
        }
        let v = match a {
            gsp_fsp::NV_PGSP_FALCON_HWCFG2 => {
                if !self.cot_seen {
                    0xbadf_4101 // target mask still held by FSP
                } else if self.lockdown_after > 0 {
                    self.lockdown_after -= 1;
                    HWCFG2_RISCV_BR_PRIV_LOCKDOWN
                } else {
                    0
                }
            }
            NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR => self.fmc_error,
            NV_PGSP_RISCV_CPUCTL => (self.riscv_active as u32) << 7,
            _ => *self.regs.get(&a).unwrap_or(&0),
        };
        self.log.push(('R', a, v));
        Ok(v)
    }
    fn write32(&mut self, a: u32, v: u32) -> Result<(), NvStatus> {
        if FSP_RANGE.contains(&a) {
            self.fsp.write32(a, v)?;
            if self.fsp.packets > 0 && self.fsp.nvdm_type == NVDM_TYPE_COT {
                self.cot_seen = true;
            }
            return Ok(());
        }
        self.log.push(('W', a, v));
        self.regs.insert(a, v);
        Ok(())
    }
}

impl SequencerHost for Host {
    fn delay_us(&mut self, _us: u32) {}
    fn store_reg(&mut self, _i: u32, _v: u32) -> Result<(), NvStatus> {
        Ok(())
    }
    fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
        Ok(())
    }
}

fn inputs<'a>() -> Gb20xFspInputs<'a> {
    let fmc =
        crate::gpu::gsp_ucode::r595_fmc_for(crate::gpu::gsp_boot::GspFirmwareChipFamily::Gb20x)
            .unwrap();
    Gb20xFspInputs {
        fmc_image_dma: 0x10_0000_0000,
        fmc_hash384: fmc.hash384,
        fmc_signature: fmc.signature,
        fmc_public_key: fmc.public_key,
        fmc_params_dma: 0x10_0010_0000,
        app_version: 0,
        clock_boost_supported: false,
        polls: Gb20xPolls {
            secure_boot: 5,
            fsp: FspPolls {
                can_send: 5,
                response: 5,
            },
            target_mask: 5,
            lockdown: 10,
        },
    }
}

#[test]
fn fsp_start_and_confirm_follow_595_order() {
    let mut h = Host::new();
    let mut pkt = [0u8; FSP_PACKET_BYTES];
    let mut cot = [0u8; COT_PAYLOAD_BYTES];
    let mut b = Gb20xFspBootstrap {
        inp: inputs(),
        pkt: &mut pkt,
        cot: &mut cot,
        touched: false,
        diag: Default::default(),
        cot_sent: false,
        target_mask_released: false,
    };
    b.start(&mut h).unwrap();
    assert!(b.touched && b.cot_sent);
    // FSP received exactly one COT message carrying our addresses.
    assert_eq!(h.fsp.nvdm_type, NVDM_TYPE_COT);
    let m = &h.fsp.msg;
    let u64_at = |o: usize| u64::from_le_bytes(m[o..o + 8].try_into().unwrap());
    assert_eq!(u16::from_le_bytes([m[0], m[1]]), 2); // version
    assert_eq!(u16::from_le_bytes([m[2], m[3]]), 860); // size
    assert_eq!(u64_at(4), 0x10_0000_0000); // gspFmcSysmemOffset
    assert_eq!(u64_at(12), 0); // frtsSysmemOffset: PF_KERNEL_ONLY disables sysmem FRTS
    assert_eq!(u32::from_le_bytes(m[20..24].try_into().unwrap()), 0); // frtsSysmemSize
    assert_eq!(u64_at(24), 0x1b4_0000); // frtsVidmemOffset (from end of FB)
    assert_eq!(u64_at(852), 0x10_0010_0000); // gspBootArgsSysmemOffset
                                             // No sysmem FRTS programming; the FMC error register cleared exactly once.
    assert!(!h
        .log
        .iter()
        .any(|e| e.0 == 'W' && (0x14f4..=0x14fc).contains(&e.1)));
    assert_eq!(
        h.log
            .iter()
            .filter(|e| e.1 == NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR && e.0 == 'W')
            .count(),
        1
    );
    b.confirm_running(&mut h).unwrap();
    assert!(h.log.contains(&('W', NV_PGSP_FALCON_OS, 0)));
}

#[test]
fn fmc_error_and_inactive_core_fail_the_boot() {
    for (err, active) in [(0x1234, true), (0, false)] {
        let mut h = Host::new();
        let mut pkt = [0u8; FSP_PACKET_BYTES];
        let mut cot = [0u8; COT_PAYLOAD_BYTES];
        let mut b = Gb20xFspBootstrap {
            inp: inputs(),
            pkt: &mut pkt,
            cot: &mut cot,
            touched: false,
            diag: Default::default(),
            cot_sent: false,
            target_mask_released: false,
        };
        b.start(&mut h).unwrap();
        h.fmc_error = err;
        h.riscv_active = active;
        assert_eq!(b.confirm_running(&mut h), Err(NvStatus(0x55)));
        b.capture_diag(&mut h);
        let want = if err != 0 {
            Gb20xStage::FmcError
        } else {
            Gb20xStage::RiscvInactive
        };
        assert_eq!(
            (b.diag.stage, b.diag.status, b.diag.fmc_error),
            (want, 0x55, err)
        );
    }
}

#[test]
fn fsp_not_booted_times_out_before_any_write() {
    let mut h = Host::new();
    h.fsp.scratch = 0;
    let mut pkt = [0u8; FSP_PACKET_BYTES];
    let mut cot = [0u8; COT_PAYLOAD_BYTES];
    let mut b = Gb20xFspBootstrap {
        inp: inputs(),
        pkt: &mut pkt,
        cot: &mut cot,
        touched: false,
        diag: Default::default(),
        cot_sent: false,
        target_mask_released: false,
    };
    assert_eq!(b.start(&mut h), Err(gsp_fsp::status::TIMEOUT));
    assert!(!b.touched);
    assert!(h.log.iter().all(|e| e.0 == 'R'));
}

#[test]
fn rejected_cot_is_an_error() {
    let mut h = Host::new();
    h.fsp.error_code = 0xa1; // FSP_ERR_IFS_ERR_INVALID_DATA
    let mut pkt = [0u8; FSP_PACKET_BYTES];
    let mut cot = [0u8; COT_PAYLOAD_BYTES];
    let mut b = Gb20xFspBootstrap {
        inp: inputs(),
        pkt: &mut pkt,
        cot: &mut cot,
        touched: false,
        diag: Default::default(),
        cot_sent: false,
        target_mask_released: false,
    };
    assert_eq!(b.start(&mut h), Err(gsp_fsp::status::INVALID_DATA));
    // The failure itself reads nothing; the capture afterwards skips the GSP registers.
    let reads = h.log.len();
    assert_eq!(b.diag.fmc_error, GSP_REG_NOT_READ);
    assert_eq!(h.log.len(), reads);
    b.capture_diag(&mut h);
    assert_ne!(b.diag.fmc_error, GSP_REG_NOT_READ);
    // FSP still holds the GSP target mask: the failure evidence reads no GSP falcon or
    // RISC-V register (stock: MAILBOX0 is not accessible then).
    assert!(!b.target_mask_released);
    assert_eq!(b.diag.stage, Gb20xStage::Cot);
    assert_eq!(b.diag.mailbox0, GSP_REG_NOT_READ);
    assert_eq!(b.diag.riscv_cpuctl, GSP_REG_NOT_READ);
    for a in [
        NV_PGSP_FALCON_MAILBOX0,
        NV_PGSP_FALCON_MAILBOX1,
        NV_PGSP_RISCV_CPUCTL,
    ] {
        assert!(!h.log.iter().any(|e| e.0 == 'R' && e.1 == a), "read {a:#x}");
    }
}

#[test]
fn pre_boot_checks_wait_for_gfw_and_wpr2_check_rejects_live_wpr2() {
    let mut h = Host::new();
    gb20x_pre_boot_checks(&mut h, 5).unwrap();
    gb20x_check_wpr2_down(&mut h).unwrap();
    assert!(h.log.iter().all(|e| e.0 == 'R'));
    h.regs.insert(NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI, 0x0001_2340);
    assert_eq!(gb20x_check_wpr2_down(&mut h), Err(NvStatus(0x40)));
    // Low nibble is outside `_VAL` (31:4).
    h.regs.insert(NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI, 0xf);
    gb20x_check_wpr2_down(&mut h).unwrap();
    h.regs.insert(NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI, u32::MAX);
    assert_eq!(gb20x_check_wpr2_down(&mut h), Err(NvStatus(0x40)));
    let mut cold = Host::new();
    cold.fsp.scratch = 0;
    assert_eq!(
        gb20x_pre_boot_checks(&mut cold, 5),
        Err(gsp_fsp::status::TIMEOUT)
    );
}

#[test]
fn short_signing_material_is_refused_before_any_access() {
    let mut h = Host::new();
    let mut pkt = [0u8; FSP_PACKET_BYTES];
    let mut cot = [0u8; COT_PAYLOAD_BYTES];
    let mut inp = inputs();
    inp.fmc_signature = &inp.fmc_signature[..95];
    let mut b = Gb20xFspBootstrap {
        inp,
        pkt: &mut pkt,
        cot: &mut cot,
        touched: false,
        diag: Default::default(),
        cot_sent: false,
        target_mask_released: false,
    };
    assert_eq!(b.start(&mut h), Err(gsp_fsp::status::INVALID_ARGUMENT));
    assert!(h.log.is_empty() && !b.touched);
}

#[test]
fn clock_boost_is_queried_enabled_before_cot_and_disabled() {
    let mut h = Host::new();
    let mut pkt = [0u8; FSP_PACKET_BYTES];
    let polls = inputs().polls.fsp;
    assert!(gb20x_query_clock_boost(&mut h, &mut pkt, polls));
    assert_eq!(h.fsp.msg[0], NVDM_TYPE_CLOCK_BOOST); // dword-padded on the wire
    let mut cot = [0u8; COT_PAYLOAD_BYTES];
    let mut inp = inputs();
    inp.clock_boost_supported = true;
    let mut b = Gb20xFspBootstrap {
        inp,
        pkt: &mut pkt,
        cot: &mut cot,
        touched: false,
        diag: Default::default(),
        cot_sent: false,
        target_mask_released: false,
    };
    b.start(&mut h).unwrap();
    assert_eq!(
        h.fsp.history,
        [NVDM_TYPE_CAPS_QUERY, NVDM_TYPE_CLOCK_BOOST, NVDM_TYPE_COT]
    );
    gb20x_disable_clock_boost(&mut h, &mut pkt, polls).unwrap();
    assert_eq!(h.fsp.msg[0], 0); // FSP_CLOCK_BOOST_FEATURE_DISABLE
}

#[test]
fn clock_boost_query_failure_means_unsupported_and_failed_enable_fails_start() {
    let mut h = Host::new();
    h.fsp.reject = std::vec![NVDM_TYPE_CAPS_QUERY, NVDM_TYPE_CLOCK_BOOST];
    let mut pkt = [0u8; FSP_PACKET_BYTES];
    assert!(!gb20x_query_clock_boost(
        &mut h,
        &mut pkt,
        inputs().polls.fsp
    ));
    let mut cot = [0u8; COT_PAYLOAD_BYTES];
    let mut inp = inputs();
    inp.clock_boost_supported = true;
    let mut b = Gb20xFspBootstrap {
        inp,
        pkt: &mut pkt,
        cot: &mut cot,
        touched: false,
        diag: Default::default(),
        cot_sent: false,
        target_mask_released: false,
    };
    assert!(b.start(&mut h).is_err());
    assert!(!h.fsp.history.contains(&NVDM_TYPE_COT));
    assert!(b.touched && !b.cot_sent); // registers written, but nothing for FSP to DMA
}

#[test]
fn debug_fused_board_is_refused() {
    let mut h = Host::new();
    h.regs.insert(NV_FUSE_OPT_SECURE_GSP_DEBUG_DIS, 0);
    assert_eq!(
        gb20x_pre_boot_checks(&mut h, 5),
        Err(NvStatus::NOT_SUPPORTED)
    );
}

#[test]
fn board_in_cc_mode_is_refused() {
    let mut h = Host::new();
    h.regs.insert(NV_PMC_ZB_SCRATCH_RESET_2_CC, 1);
    assert_eq!(
        gb20x_pre_boot_checks(&mut h, 5),
        Err(NvStatus::NOT_SUPPORTED)
    );
    h.regs.insert(NV_PMC_ZB_SCRATCH_RESET_2_CC, 0xbadf_1100);
    assert_eq!(
        gb20x_pre_boot_checks(&mut h, 5),
        Err(NvStatus::NOT_SUPPORTED)
    );
    h.regs.insert(NV_PMC_ZB_SCRATCH_RESET_2_CC, 0);
    gb20x_pre_boot_checks(&mut h, 5).unwrap();
}

#[test]
fn unreadable_fuse_is_not_production() {
    for bad in [u32::MAX, 0xbadf_1101] {
        let mut h = Host::new();
        h.regs.insert(NV_FUSE_OPT_SECURE_GSP_DEBUG_DIS, bad); // bit 0 set, but invalid
        assert_eq!(
            gb20x_pre_boot_checks(&mut h, 5),
            Err(NvStatus::NOT_SUPPORTED)
        );
    }
}

#[test]
fn current_time_programs_the_offset_hi_first_like_tmr_set_current_time_gh100() {
    let mut h = Host::new();
    h.regs.insert(NV_PGC6_SCI_SEC_TIMER_TIME_0, 0x2000_0000);
    h.regs.insert(NV_PGC6_SCI_SEC_TIMER_TIME_1, 0x1);
    let os = 0x5_0000_0000u64;
    let off = gb20x_set_current_time(&mut h, os).unwrap();
    assert_eq!(off, os - 0x1_2000_0000);
    let w: Vec<_> = h
        .log
        .iter()
        .filter(|e| e.0 == 'W')
        .map(|e| (e.1, e.2))
        .collect();
    assert_eq!(
        w,
        [
            (NV_PGC6_SCI_SYS_TIMER_OFFSET_1, (off >> 32) as u32),
            (NV_PGC6_SCI_SYS_TIMER_OFFSET_0, off as u32 | 1),
        ]
    );
}

#[test]
fn current_time_ahead_of_the_host_clock_or_dead_bus_publishes_nothing() {
    let mut h = Host::new();
    h.regs.insert(NV_PGC6_SCI_SEC_TIMER_TIME_1, 0x10);
    assert_eq!(gb20x_set_current_time(&mut h, 0x5_0000_0000), None);
    let mut h = Host::new();
    h.regs.insert(NV_PGC6_SCI_SEC_TIMER_TIME_0, 0xffff_ffff);
    h.regs.insert(NV_PGC6_SCI_SEC_TIMER_TIME_1, 0xffff_ffff);
    assert_eq!(gb20x_set_current_time(&mut h, u64::MAX), None);
    assert!(h.log.iter().all(|e| e.0 == 'R'));
}

#[test]
fn sysmem_flush_is_written_hi_first_and_verified() {
    let mut h = Host::new();
    assert_eq!(gb20x_read_sysmem_flush(&mut h).unwrap(), (0, 0));
    let pair = gb20x_sysmem_flush_words(0x0000_0001_2345_6700).unwrap();
    assert_eq!(pair, (0x2345_6700, 1));
    assert_eq!(gb20x_write_sysmem_flush(&mut h, pair).unwrap(), pair);
    let w: Vec<_> = h
        .log
        .iter()
        .filter(|e| e.0 == 'W')
        .map(|e| (e.1, e.2))
        .collect();
    assert_eq!(
        w,
        [
            (NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI, 1),
            (NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, 0x2345_6700),
        ]
    );
    // Restoring the reset pair reads back as zero.
    assert_eq!(gb20x_write_sysmem_flush(&mut h, (0, 0)).unwrap(), (0, 0));
}

#[test]
fn sysmem_flush_rejects_unaligned_null_or_too_wide_addresses() {
    for pa in [0u64, 0x1000_0080, 1 << 52] {
        assert!(gb20x_sysmem_flush_words(pa).is_err(), "{pa:#x}");
    }
}

#[test]
fn a_dropped_flush_write_fails_the_readback() {
    struct Drop1(Host);
    impl RegisterIo for Drop1 {
        fn read32(&mut self, a: u32) -> Result<u32, NvStatus> {
            self.0.read32(a)
        }
        fn write32(&mut self, a: u32, v: u32) -> Result<(), NvStatus> {
            if a == NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO {
                return Ok(()); // posted write lost
            }
            self.0.write32(a, v)
        }
    }
    impl SequencerHost for Drop1 {
        fn delay_us(&mut self, _us: u32) {}
        fn store_reg(&mut self, _i: u32, _v: u32) -> Result<(), NvStatus> {
            Ok(())
        }
        fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
            Ok(())
        }
    }
    let mut h = Drop1(Host::new());
    // The readback shows the lost LO write; the caller's comparison fails.
    assert_eq!(
        gb20x_write_sysmem_flush(&mut h, (0x2345_6700, 1)).unwrap(),
        (0, 1)
    );
}
