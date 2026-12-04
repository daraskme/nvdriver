//! FSP chain-of-trust start of GSP-RM on GB20x (GB202): the [`R595Bootstrap`] the
//! kernel will hand to `gsp_boot_r595::execute_gsp_boot_r595`.
//!
//! Source of truth: NVIDIA `open-gpu-kernel-modules` 595.99.02 —
//! `kgspPrepareForBootstrap_GH100` → `kfspPrepareBootCommands_GH100` (secure-boot wait,
//! sysmem FRTS programming, COT fill) and `kgspBootstrap_GH100` (FMC error reset, COT send,
//! target-mask wait; after the init RPCs: lockdown release / FMC error, `FALCON_OS`, RISC-V
//! active). Clock boost follows stock GSP-client RM: `kgspInitRm` queries the capability
//! (`kfspCheckForClockBoostCapability_GB100`, [`gb20x_query_clock_boost`]) after the GFW
//! wait; `kfspPrepareBootCommands_GH100` enables it when supported (the
//! `RmBootGspRmWithBoostClocks` override is not set); FSP state destroy disables it
//! ([`gb20x_disable_clock_boost`]). SPDM is not enabled on a non-CC boot.

use super::gsp_boot_r595::R595Bootstrap;
use super::gsp_fsp::{
    self, gsp_target_mask_released, send_and_read, wait_secure_boot_gb202, CotPayload, FspPolls,
    COT_PAYLOAD_BYTES, FRTS_BYTES, FSP_PACKET_BYTES, NVDM_TYPE_COT,
};
use super::gsp_sequencer::SequencerHost;
use nv_rs_abi::NvStatus;

/// `NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR` = `NV_PBUS_SW_SCRATCH(0x37)` (hopper/gh100 `dev_bus.h`).
pub const NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR: u32 = 0x1400 + 0x37 * 4;
/// GSP falcon base `0x110000` + `NV_PFALCON_FALCON_{MAILBOX0,MAILBOX1,OS,HWCFG2}`.
pub const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
pub const NV_PGSP_FALCON_MAILBOX1: u32 = 0x0011_0044;
pub const NV_PGSP_FALCON_OS: u32 = 0x0011_0080;
/// GSP RISC-V base `0x111000` + `NV_PRISCV_RISCV_CPUCTL` (ampere/ga102 `dev_riscv_pri.h`,
/// `kflcnIsRiscvActive_GA102` is GB202's binding); `ACTIVE_STAT` is bit 7.
pub const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
/// `NV_PFALCON_FALCON_HWCFG2_RISCV_BR_PRIV_LOCKDOWN` (bit 13; 0 = unlocked).
const HWCFG2_RISCV_BR_PRIV_LOCKDOWN: u32 = 1 << 13;

/// Everything the FSP start needs, already placed in coherent sysmem by the caller.
#[derive(Clone, Copy, Debug)]
pub struct Gb20xFspInputs<'a> {
    /// GSP-FMC image (`gsp_ucode::r595_fmc_for`), copied to its own 4 KiB-aligned buffer.
    pub fmc_image_dma: u64,
    pub fmc_hash384: &'a [u8],
    pub fmc_signature: &'a [u8],
    pub fmc_public_key: &'a [u8],
    /// `GSP_FMC_BOOT_PARAMS` page (`gsp_fsp::GspFmcBootParams`).
    pub fmc_params_dma: u64,
    /// `RM_RISCV_UCODE_DESC.appVersion` of the GSP-RM boot ucode (0 for GB202 v6).
    pub app_version: u32,
    /// Result of [`gb20x_query_clock_boost`].
    pub clock_boost_supported: bool,
    pub polls: Gb20xPolls,
}

/// Idle-poll budgets (10 µs each).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gb20xPolls {
    /// `kfspWaitForSecureBoot_GB202`: 5 s.
    pub secure_boot: u32,
    pub fsp: FspPolls,
    /// `kfspWaitForGspTargetMaskReleased_GH100` / lockdown release (`GPU_TIMEOUT_DEFAULT`).
    pub target_mask: u32,
    pub lockdown: u32,
}

impl Gb20xPolls {
    pub const SILICON: Self = Self {
        secure_boot: 500_000,
        fsp: FspPolls::SILICON,
        target_mask: 400_000,
        lockdown: 400_000,
    };
}

/// The GB20x FSP start. `pkt` is the 1 KiB FSP packet buffer, `cot` the COT staging area
/// (kept out of the caller's stack frame).
pub struct Gb20xFspBootstrap<'a> {
    pub inp: Gb20xFspInputs<'a>,
    pub pkt: &'a mut [u8; FSP_PACKET_BYTES],
    pub cot: &'a mut [u8; COT_PAYLOAD_BYTES],
    /// Set before the first register write, for the caller's teardown decision.
    pub touched: bool,
    /// Where and how the FSP start failed (zero while nothing failed).
    pub diag: Gb20xDiag,
    /// Set right before the COT is handed to FSP: from then on FSP/GSP-FMC may DMA from the
    /// staged buffers, so they must not be freed without a confirmed halt or a reset.
    pub cot_sent: bool,
    /// FSP released the GSP PRIV target mask. Until then the GSP falcon registers
    /// (MAILBOX0/1, RISC-V CPUCTL) must not be accessed (`_kgspLockdownReleasedOrFmcError`).
    pub target_mask_released: bool,
}

/// Diagnostic value of a GSP register deliberately not read (target mask held by FSP).
pub const GSP_REG_NOT_READ: u32 = 0xffff_fffe;

/// The step that failed, for [`Gb20xDiag::stage`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Gb20xStage {
    #[default]
    None = 0,
    SigningMaterial = 1,
    SecureBoot = 2,
    ClockBoost = 3,
    Cot = 4,
    TargetMask = 5,
    Lockdown = 6,
    FmcError = 7,
    Mailbox = 8,
    RiscvInactive = 9,
}

/// Evidence stock prints on these failures (`kfspDumpDebugState_GB100`,
/// `kgspFmcReportErrorCode_GH100`, the lockdown-timeout mailbox dump), captured read-only
/// before the caller cleans up. After any failure past `SecureBoot` the GPU needs a
/// function-level reset before GSP can be started again (stock marks it for recovery).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gb20xDiag {
    pub stage: Gb20xStage,
    pub status: u32,
    pub fsp_boot_scratch: u32,
    pub fmc_error: u32,
    pub mailbox0: u32,
    pub mailbox1: u32,
    pub hwcfg2: u32,
    pub riscv_cpuctl: u32,
}

impl Gb20xFspBootstrap<'_> {
    /// Records stage and status only: no register access on the failure path, so the
    /// caller can emit its cached evidence before any diagnostic MMIO ([`capture_diag`]).
    ///
    /// [`capture_diag`]: Self::capture_diag
    fn fail<H: SequencerHost>(&mut self, _h: &mut H, stage: Gb20xStage, e: NvStatus) -> NvStatus {
        self.diag = Gb20xDiag {
            stage,
            status: e.0,
            fsp_boot_scratch: GSP_REG_NOT_READ,
            fmc_error: GSP_REG_NOT_READ,
            mailbox0: GSP_REG_NOT_READ,
            mailbox1: GSP_REG_NOT_READ,
            hwcfg2: GSP_REG_NOT_READ,
            riscv_cpuctl: GSP_REG_NOT_READ,
        };
        e
    }

    /// Fills the register evidence of a recorded failure (best effort: an unreadable
    /// register reads 0). Nothing for a refusal before any GPU access or without a failure.
    /// FSP and PBUS scratch and HWCFG2 (which stock polls for the mask release itself) are
    /// always readable; GSP falcon / RISC-V registers only once FSP released the target
    /// mask (they stay [`GSP_REG_NOT_READ`]).
    pub fn capture_diag(&mut self, h: &mut impl SequencerHost) {
        if matches!(
            self.diag.stage,
            Gb20xStage::None | Gb20xStage::SigningMaterial
        ) {
            return;
        }
        let mut rd = |a: u32| h.read32(a).unwrap_or(0);
        self.diag.fsp_boot_scratch = rd(gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202);
        self.diag.fmc_error = rd(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR);
        self.diag.hwcfg2 = rd(gsp_fsp::NV_PGSP_FALCON_HWCFG2);
        if self.target_mask_released {
            self.diag.mailbox0 = rd(NV_PGSP_FALCON_MAILBOX0);
            self.diag.mailbox1 = rd(NV_PGSP_FALCON_MAILBOX1);
            self.diag.riscv_cpuctl = rd(NV_PGSP_RISCV_CPUCTL);
        }
    }
}

impl<H: SequencerHost> R595Bootstrap<H> for Gb20xFspBootstrap<'_> {
    fn start(&mut self, h: &mut H) -> Result<(), NvStatus> {
        let inp = self.inp;
        // GB202 `cotPayloadSignatureSize` / `cotPayloadPublicKeySize` (generated FSP HAL)
        // and the 384-bit hash: refuse short or empty signing material before any write.
        if inp.fmc_hash384.len() != 48
            || inp.fmc_signature.len() != 96
            || inp.fmc_public_key.len() != 97
        {
            return Err(self.fail(
                h,
                Gb20xStage::SigningMaterial,
                gsp_fsp::status::INVALID_ARGUMENT,
            ));
        }
        // kfspPrepareBootCommands_GH100: FSP finished its own boot (second wait; the
        // first is `gb20x_pre_boot_checks`), then the COT payload. The Linux open driver is
        // the `PF_KERNEL_ONLY` RM variant, whose generated `PDB_PROP_KFSP_DISABLE_FRTS_SYSMEM`
        // is true: no sysmem FRTS buffer, no `0x14f4..0x14fc` programming, and the COT's
        // sysmem FRTS fields stay zero. Only the vidmem FRTS request is made.
        if let Err(e) = wait_secure_boot_gb202(h, inp.polls.secure_boot) {
            return Err(self.fail(h, Gb20xStage::SecureBoot, e));
        }
        self.touched = true;
        if inp.clock_boost_supported {
            // A failed enable fails boot-command preparation, as in stock.
            if let Err(e) = send_and_read(
                h,
                &[FSP_CLOCK_BOOST_FEATURE_ENABLE],
                NVDM_TYPE_CLOCK_BOOST,
                self.pkt,
                inp.polls.fsp,
            ) {
                return Err(self.fail(h, Gb20xStage::ClockBoost, e));
            }
        }
        CotPayload {
            version: 2, // cotPayloadVersion on GB10x/GB20x
            gsp_fmc_sysmem_offset: inp.fmc_image_dma,
            frts_sysmem_offset: 0,
            frts_sysmem_size: 0,
            frts_vidmem_offset: gsp_fsp::frts_vidmem_offset_gb20x(),
            frts_vidmem_size: FRTS_BYTES as u32,
            hash384: inp.fmc_hash384,
            public_key: inp.fmc_public_key,
            signature: inp.fmc_signature,
            gsp_boot_args_sysmem_offset: inp.fmc_params_dma,
        }
        .encode(self.cot)?;
        // kgspBootstrap_GH100: kgspFmcResetErrorCode, then kfspSendBootCommands (whose
        // kfspResetGspFmcErrorCode_HAL binds to the generated no-op `_d44104` here).
        h.write32(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR, 0)?;
        self.cot_sent = true;
        if let Err(e) = send_and_read(h, &self.cot[..], NVDM_TYPE_COT, self.pkt, inp.polls.fsp) {
            return Err(self.fail(h, Gb20xStage::Cot, e));
        }
        for _ in 0..inp.polls.target_mask.max(1) {
            if gsp_target_mask_released(h)? {
                self.target_mask_released = true;
                return Ok(());
            }
            h.delay_us(10);
        }
        // Final check at expiry (`gpuTimeoutCondWait`).
        if gsp_target_mask_released(h)? {
            self.target_mask_released = true;
            return Ok(());
        }
        Err(self.fail(h, Gb20xStage::TargetMask, gsp_fsp::status::TIMEOUT))
    }

    fn confirm_running(&mut self, h: &mut H) -> Result<(), NvStatus> {
        let inp = self.inp;
        // _kgspLockdownReleasedOrFmcError, polled with a final check at expiry.
        let mut released = false;
        let budget = inp.polls.lockdown.max(1);
        for i in 0..=budget {
            if lockdown_released_or_fmc_error(h, inp.fmc_params_dma)? {
                released = true;
                break;
            }
            if i < budget {
                h.delay_us(10);
            }
        }
        if !released {
            return Err(self.fail(h, Gb20xStage::Lockdown, gsp_fsp::status::TIMEOUT));
        }
        if h.read32(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR)? != 0 {
            return Err(self.fail(h, Gb20xStage::FmcError, NOT_READY));
        }
        if h.read32(NV_PGSP_FALCON_MAILBOX0)? != 0 {
            return Err(self.fail(h, Gb20xStage::Mailbox, NOT_READY));
        }
        h.write32(NV_PGSP_FALCON_OS, inp.app_version)?;
        let cpuctl = h.read32(NV_PGSP_RISCV_CPUCTL)?;
        if !super::gsp_boot_r595::valid_reg_read(cpuctl) || cpuctl & (1 << 7) == 0 {
            // "Failed to boot GSP"
            return Err(self.fail(h, Gb20xStage::RiscvInactive, NOT_READY));
        }
        Ok(())
    }
}

const NOT_READY: NvStatus = NvStatus(0x55);

/// `_kgspLockdownReleasedOrFmcError`: GSP-FMC either released PRIV lockdown or logged an
/// error in MAILBOX0. A MAILBOX0/1 pair that still echoes the boot-args address means the
/// FMC has not consumed it yet (not an error code), so keep waiting.
fn lockdown_released_or_fmc_error(
    h: &mut impl SequencerHost,
    fmc_params_dma: u64,
) -> Result<bool, NvStatus> {
    let mb0 = h.read32(NV_PGSP_FALCON_MAILBOX0)?;
    if mb0 != 0
        && mb0 == fmc_params_dma as u32
        && h.read32(NV_PGSP_FALCON_MAILBOX1)? == (fmc_params_dma >> 32) as u32
    {
        return Ok(false);
    }
    let hwcfg2 = h.read32(gsp_fsp::NV_PGSP_FALCON_HWCFG2)?;
    Ok(hwcfg2 & HWCFG2_RISCV_BR_PRIV_LOCKDOWN == 0 || mb0 != 0)
}
/// `fsp_nvdm_format.h` / `fsp_clock_boost_rpc.h`.
pub const NVDM_TYPE_CAPS_QUERY: u8 = 0x16;
pub const NVDM_TYPE_CLOCK_BOOST: u8 = 0x20;
const FSP_CLOCK_BOOST_FEATURE_DISABLE: u8 = 0;
const FSP_CLOCK_BOOST_FEATURE_ENABLE: u8 = 1;

/// `kfspCheckForClockBoostCapability_GB100`: `CAPS_QUERY` with sub-message
/// `NVDM_TYPE_CLOCK_BOOST`; supported iff FSP answers success. Any failure means "not
/// supported" (stock only logs it).
pub fn gb20x_query_clock_boost(
    h: &mut impl SequencerHost,
    pkt: &mut [u8; FSP_PACKET_BYTES],
    polls: FspPolls,
) -> bool {
    send_and_read(
        h,
        &[NVDM_TYPE_CLOCK_BOOST],
        NVDM_TYPE_CAPS_QUERY,
        pkt,
        polls,
    )
    .is_ok()
}

/// FSP state destroy (`kern_fsp.c`): disable clock boost again when it was supported.
pub fn gb20x_disable_clock_boost(
    h: &mut impl SequencerHost,
    pkt: &mut [u8; FSP_PACKET_BYTES],
    polls: FspPolls,
) -> Result<(), NvStatus> {
    send_and_read(
        h,
        &[FSP_CLOCK_BOOST_FEATURE_DISABLE],
        NVDM_TYPE_CLOCK_BOOST,
        pkt,
        polls,
    )
}

/// `NV_FUSE0_PRI_BASE` (0x820000, `gpuGetPrimaryFuseBaseAddr_GH100`) +
/// `NV_FUSE_ZB_OPT_SECURE_GSP_DEBUG_DIS` (0x74c); `_DATA` bit 0, 1 = debug disabled (prod).
pub const NV_FUSE_OPT_SECURE_GSP_DEBUG_DIS: u32 = 0x0082_0000 + 0x74c;

/// `NV_PMC0_PRI_BASE` (0) + `NV_PMC_ZB_SCRATCH_RESET_2(4)` (gb100 `dev_boot_zb.h`);
/// `_CC_MODE_ENABLED` is bit 0.
pub const NV_PMC_ZB_SCRATCH_RESET_2_CC: u32 = 0x580 + 4 * 4;

/// `NV_ERR_INVALID_STATE`.
const INVALID_STATE: NvStatus = NvStatus(0x40);
/// `NV_HUBMMU0_PRI_BASE` + `NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI` (gb202), `_VAL` = 31:4.
pub const NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI: u32 = 0x0088_0000 + 0xa828;

/// What `kgspInitRm` checks first: `kgspWaitForGfwBootOk_GH100` →
/// `kfspWaitForSecureBoot_GB202` (the FB size register is only valid after GFW boot), and
/// a production fuse: a debug-fused board (`kgspIsDebugModeEnabled_GB100`:
/// `OPT_SECURE_GSP_DEBUG_DIS` = NO) needs the `_DBG` boot image and debug FMC signatures
/// this tree does not carry. Read-only. Not reproduced: `tmrSetCurrentTime` after the wait.
pub fn gb20x_pre_boot_checks(
    h: &mut impl SequencerHost,
    secure_boot_polls: u32,
) -> Result<(), NvStatus> {
    wait_secure_boot_gb202(h, secure_boot_polls)?;
    // An unreadable fuse (all ones / PRI error) must not pass as "production".
    let fuse = h.read32(NV_FUSE_OPT_SECURE_GSP_DEBUG_DIS)?;
    if !super::gsp_boot_r595::valid_reg_read(fuse) || fuse & 1 == 0 {
        return Err(NvStatus::NOT_SUPPORTED);
    }
    // `gpuIsCCEnabledInHw_GB100`: a board left in confidential-compute mode needs the CC
    // signature, SPDM and the CC FMC image, none of which this driver provides.
    let cc = h.read32(NV_PMC_ZB_SCRATCH_RESET_2_CC)?;
    if !super::gsp_boot_r595::valid_reg_read(cc) || cc & 1 != 0 {
        return Err(NvStatus::NOT_SUPPORTED);
    }
    Ok(())
}

/// `_kgspBootGspRm`'s "fail early if WPR2 is up" (`kgspIsWpr2Up_GB100`; GB202 has no
/// `PREINITIALIZED_WPR_REGION`), run where stock runs it: after the clock-boost query and
/// payload preparation, right before the WPR meta is populated. Read-only.
pub fn gb20x_check_wpr2_down(h: &mut impl SequencerHost) -> Result<(), NvStatus> {
    let v = h.read32(NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI)?;
    // A dead bus or PRI error is not a WPR2 address; refuse it too.
    if !super::gsp_boot_r595::valid_reg_read(v) || (v >> 4) != 0 {
        return Err(INVALID_STATE);
    }
    Ok(())
}
/// `NV_PGC6_SCI_SEC_TIMER_TIME_0/1` (`hopper/gh100/dev_gc6_island.h`, used by GB202).
pub const NV_PGC6_SCI_SEC_TIMER_TIME_0: u32 = 0x0011_8f54;
pub const NV_PGC6_SCI_SEC_TIMER_TIME_1: u32 = 0x0011_8f58;
/// `NV_PGC6_SCI_SYS_TIMER_OFFSET_0/1`; bit 0 of `_0` is `_UPDATE_TRIGGER`.
pub const NV_PGC6_SCI_SYS_TIMER_OFFSET_0: u32 = 0x0011_8df4;
pub const NV_PGC6_SCI_SYS_TIMER_OFFSET_1: u32 = 0x0011_8df8;
const SYS_TIMER_OFFSET_0_UPDATE_TRIGGER: u32 = 1;

/// `tmrSetCurrentTime_GH100`, the HAL GB202 binds (`kfspRequiresBug3957833WAR` is the
/// false stub off GH100, so the offset is programmed). `kgspInitRm` calls it after GFW
/// boot and before the clock-boost query and ignores its status; the offset it leaves in
/// `pTmr->sysTimerOffsetNs` is what `_kgspPrepareSystemInfo` publishes. `None` (stock's
/// NV_ERR_INVALID_STATE assert, or an unreadable timer) leaves the published offset at 0.
pub fn gb20x_set_current_time(h: &mut impl SequencerHost, os_time_ns: u64) -> Option<u64> {
    // Hi-lo-hi read for a consistent 64-bit value. Bounded: stock loops until stable,
    // a dead bus would spin forever.
    let mut hi2 = h.read32(NV_PGC6_SCI_SEC_TIMER_TIME_1).ok()?;
    let mut sec = None;
    for _ in 0..8 {
        let hi = hi2;
        let lo = h.read32(NV_PGC6_SCI_SEC_TIMER_TIME_0).ok()?;
        hi2 = h.read32(NV_PGC6_SCI_SEC_TIMER_TIME_1).ok()?;
        if hi == hi2 {
            sec = Some(u64::from(lo) | (u64::from(hi) << 32));
            break;
        }
    }
    let sec = sec?;
    if !super::gsp_boot_r595::valid_reg_read(hi2) || sec >= os_time_ns {
        return None;
    }
    let off = os_time_ns - sec;
    h.write32(NV_PGC6_SCI_SYS_TIMER_OFFSET_1, (off >> 32) as u32)
        .ok()?;
    h.write32(
        NV_PGC6_SCI_SYS_TIMER_OFFSET_0,
        off as u32 | SYS_TIMER_OFFSET_0_UPDATE_TRIGGER,
    )
    .ok()?;
    Some(off)
}
/// `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI` (`gb10b/dev_fbhub.h`, the header
/// `kmemsysProgramSysmemFlushBuffer_GB10B` uses and GB202 binds). LO holds address bits
/// 31:8 in place (`_LO_ADR_MASK` 0xffffff00, 256-byte alignment), HI bits 51:32.
pub const NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO: u32 = 0x008a_1d58;
pub const NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI: u32 = 0x008a_1d5c;
const FLUSH_SYSMEM_ADDR_HI_MASK: u32 = 0x000f_ffff;

/// The FB hub sysmem-flush pair (LO, HI) as the GPU holds it now.
pub fn gb20x_read_sysmem_flush(h: &mut impl SequencerHost) -> Result<(u32, u32), NvStatus> {
    Ok((
        h.read32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO)?,
        h.read32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI)?,
    ))
}

/// The (LO, HI) pair `kmemsysProgramSysmemFlushBuffer_GB10B` writes for `pa`, or an error
/// for an address it cannot hold (0, not 256-byte aligned, wider than 52 bits).
pub fn gb20x_sysmem_flush_words(pa: u64) -> Result<(u32, u32), NvStatus> {
    if pa == 0 || pa & 0xff != 0 || (pa >> 32) as u32 & !FLUSH_SYSMEM_ADDR_HI_MASK != 0 {
        return Err(INVALID_STATE);
    }
    Ok((pa as u32, (pa >> 32) as u32))
}

/// `kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`: kernel
/// RM (a GSP client) points the FB hub's sysmem flush at a page of its own in
/// `kmemsysConstructEngine`, long before GSP boots. GSP-RM only asserts it
/// (`kmemsysStatePreLoad` → `kmemsysAssertSysmemFlushBufferValid_GB10B`: both registers
/// zero → `NV_ERR_INVALID_STATE`, reported in `GSP_INIT_DONE`).
///
/// Writes `pair` HI then LO (stock order) and returns the one readback sample, which the
/// caller both logs and compares with `pair` (a write or read error is an error). The
/// caller must treat the registers as possibly modified from before the first write,
/// whatever this returns.
pub fn gb20x_write_sysmem_flush(
    h: &mut impl SequencerHost,
    pair: (u32, u32),
) -> Result<(u32, u32), NvStatus> {
    h.write32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI, pair.1)?;
    h.write32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, pair.0)?;
    gb20x_read_sysmem_flush(h)
}

#[cfg(test)]
mod tests;
