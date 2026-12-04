//! LibOS init-argument array for GSP-RM boot (595.99.02).
//!
//! Source of truth: NVIDIA `open-gpu-kernel-modules` 595.99.02 —
//! `kernel_gsp.c` `_kgspInitLibosLoggingStructures` / `_setupLogBufferBaremetal` /
//! `kgspSetupLibosInitArgs_IMPL` / `_kgspGenerateInitArgId`,
//! `nv-firmware-chip-family-select.h` `nv_firmware_get_task_log_infos`,
//! `kernel_gsp_tu102.c` `kgspAllocBootArgs_TU102`, `nvrm_registry.h` (release defaults),
//! `libos_init_args.h`. Checked byte-for-byte by `tools/oracle_gsp_595.py`.
//!
//! The array lives in its own 4 KiB sysmem page (`LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX`).
//! Its bus address goes to GSP as `GSP_FMC_BOOT_PARAMS.gspRmParams.bootArgsOffset`
//! (GH100+) or `NV_PGSP_FALCON_MAILBOX0/1` (TU10x–AD10x). Entries, in order: one
//! contiguous sysmem log buffer per LibOS task the firmware's LibOS version runs, on
//! LibOS 3 the 64 KiB kernel log `LOGKRNL` (`kgspHasLibosKernelLogging_HAL` is true for
//! exactly the LibOS 3 chips, and every one of them has a `.fwlogging_kernel_*` section),
//! then `RMARGS` (the page holding `GSP_ARGUMENTS_CACHED`, see `gsp_queues`).

use super::gsp_boot::{
    encode_libos_id8, GspFirmwareChipFamily, LibosMemoryRegionInitArgument, LibosMemoryRegionKind,
    LibosMemoryRegionLoc,
};

/// `LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX`: bytes in the init-argument page.
pub const LIBOS_INIT_ARGS_BYTES: usize = 4096;
/// Size of the `RMARGS` allocation (`kgspAllocBootArgs_TU102`: 0x1000).
pub const RMARGS_BYTES: u64 = 0x1000;

/// `kgspGetLibosVersion_HAL`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibosVersion {
    /// TU10x, TU11x, GA100.
    V2,
    /// GA10x, AD10x, GH100, GB10x, GB20x (incl. GB202).
    V3,
}

impl LibosVersion {
    pub const fn for_family(family: GspFirmwareChipFamily) -> Option<Self> {
        match family {
            GspFirmwareChipFamily::Tu10x
            | GspFirmwareChipFamily::Tu11x
            | GspFirmwareChipFamily::Ga100 => Some(Self::V2),
            GspFirmwareChipFamily::Ga10x
            | GspFirmwareChipFamily::Ad10x
            | GspFirmwareChipFamily::Gh100
            | GspFirmwareChipFamily::Gb10x
            | GspFirmwareChipFamily::Gb20x
            | GspFirmwareChipFamily::Gb10y
            | GspFirmwareChipFamily::Gb20y => Some(Self::V3),
            GspFirmwareChipFamily::Null => None,
        }
    }
}

/// One LibOS task log buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogRegion {
    /// `memory_id`, the init-argument tag.
    pub tag: &'static [u8],
    /// Buffer bytes (release-build registry defaults).
    pub size: u64,
    libos2: bool,
    libos3: bool,
}

/// `logInitValues[]` in `_kgspInitLibosLoggingStructures` order, joined with
/// `nv_firmware_get_task_log_infos` for tags and LibOS support.
pub const LOG_REGIONS: [LogRegion; 7] = [
    LogRegion {
        tag: b"LOGINIT",
        size: 0x1_0000,
        libos2: true,
        libos3: true,
    },
    LogRegion {
        tag: b"LOGINTR",
        size: 0x1_0000,
        libos2: false,
        libos3: true,
    },
    LogRegion {
        tag: b"LOGRM",
        size: 0x1_0000,
        libos2: true,
        libos3: true,
    },
    LogRegion {
        tag: b"LOGMNOC",
        size: 0x1_0000,
        libos2: false,
        libos3: true,
    },
    LogRegion {
        tag: b"LOGDBG",
        size: 0x1_0000,
        libos2: false,
        libos3: true,
    },
    LogRegion {
        tag: b"LOGROOT",
        size: 0x1000,
        libos2: false,
        libos3: true,
    },
    LogRegion {
        tag: b"LOGRMON",
        size: 0x1000,
        libos2: false,
        libos3: true,
    },
];

/// `NV_FIRMWARE_KERNEL_LOG_MEMORY_ID`, appended after the task logs on LibOS 3.
pub const KERNEL_LOG: LogRegion = LogRegion {
    tag: b"LOGKRNL",
    size: 0x1_0000,
    libos2: false,
    libos3: true,
};

/// Most log buffers any LibOS version registers (7 task logs + `LOGKRNL`).
pub const MAX_LOG_REGIONS: usize = 8;

impl LogRegion {
    pub const fn used_by(&self, v: LibosVersion) -> bool {
        match v {
            LibosVersion::V2 => self.libos2,
            LibosVersion::V3 => self.libos3,
        }
    }

    /// `_kgspGenerateInitArgId(memory_id)`.
    pub const fn id8(&self) -> u64 {
        encode_libos_id8(self.tag)
    }
}

/// The log buffers `v` registers, in init-argument order (`registeredIdx`): the task
/// logs, then `LOGKRNL` on LibOS 3.
pub fn log_regions(v: LibosVersion) -> impl Iterator<Item = &'static LogRegion> {
    LOG_REGIONS
        .iter()
        .chain(core::iter::once(&KERNEL_LOG))
        .filter(move |r| r.used_by(v))
}

/// Number of init arguments: the log buffers plus `RMARGS`.
pub fn init_arg_count(v: LibosVersion) -> usize {
    log_regions(v).count() + 1
}

/// Prepares a freshly allocated, zeroed log buffer the way `_setupLogBufferBaremetal`
/// does: the second `u64` (after the put pointer) holds the buffer's own bus address.
pub fn init_log_buffer(buf: &mut [u8], bus_addr: u64) -> Option<()> {
    buf.get_mut(8..16)?.copy_from_slice(&bus_addr.to_le_bytes());
    Some(())
}

/// Fills the 4 KiB init-argument page (`kgspSetupLibosInitArgs_IMPL`).
/// `log_pa(i)` is the bus address of the `i`-th log buffer of `log_regions(v)`.
/// Returns the number of entries written.
pub fn write_init_args(
    page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
    v: LibosVersion,
    mut log_pa: impl FnMut(usize) -> u64,
    rmargs_pa: u64,
) -> usize {
    super::gsp_queues::zero_bytes_novec(page);
    let mut idx = 0usize;
    let put =
        |page: &mut [u8; LIBOS_INIT_ARGS_BYTES], idx: usize, a: LibosMemoryRegionInitArgument| {
            let o = idx * 32;
            page[o..o + 8].copy_from_slice(&a.id8.to_le_bytes());
            page[o + 8..o + 16].copy_from_slice(&a.pa.to_le_bytes());
            page[o + 16..o + 24].copy_from_slice(&a.size.to_le_bytes());
            page[o + 24] = a.kind;
            page[o + 25] = a.loc;
        };
    for r in log_regions(v) {
        let mut a = LibosMemoryRegionInitArgument::new(
            [0; 8],
            log_pa(idx),
            r.size,
            LibosMemoryRegionKind::Contiguous,
            LibosMemoryRegionLoc::Sysmem,
        );
        a.id8 = r.id8();
        put(page, idx, a);
        idx += 1;
    }
    let rmargs = LibosMemoryRegionInitArgument::new(
        *b"RMARGS\0\0",
        rmargs_pa,
        RMARGS_BYTES,
        LibosMemoryRegionKind::Contiguous,
        LibosMemoryRegionLoc::Sysmem,
    );
    put(page, idx, rmargs);
    idx + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gb202_uses_libos3_with_eight_logs() {
        assert_eq!(
            LibosVersion::for_family(GspFirmwareChipFamily::Gb20x),
            Some(LibosVersion::V3)
        );
        assert_eq!(
            LibosVersion::for_family(GspFirmwareChipFamily::Tu10x),
            Some(LibosVersion::V2)
        );
        assert_eq!(init_arg_count(LibosVersion::V3), 9);
        assert_eq!(init_arg_count(LibosVersion::V2), 3);
        let v2: [&[u8]; 2] = [b"LOGINIT", b"LOGRM"];
        assert!(log_regions(LibosVersion::V2).map(|r| r.tag).eq(v2));
    }

    #[test]
    fn init_args_page_layout() {
        let mut page = [0xffu8; LIBOS_INIT_ARGS_BYTES];
        let n = write_init_args(
            &mut page,
            LibosVersion::V3,
            |i| 0x1_0000_0000 + i as u64 * 0x10_0000,
            0x2_0000_0000,
        );
        assert_eq!(n, 9);
        let u64_at = |o: usize| u64::from_le_bytes(page[o..o + 8].try_into().unwrap());
        assert_eq!(u64_at(0), encode_libos_id8(b"LOGINIT"));
        assert_eq!(u64_at(8), 0x1_0000_0000);
        assert_eq!(u64_at(16), 0x1_0000);
        assert_eq!((page[24], page[25]), (1, 1));
        assert_eq!(u64_at(7 * 32), encode_libos_id8(b"LOGKRNL"));
        assert_eq!(u64_at(7 * 32 + 16), 0x1_0000);
        assert_eq!(u64_at(8 * 32), encode_libos_id8(b"RMARGS"));
        assert_eq!(u64_at(8 * 32 + 8), 0x2_0000_0000);
        assert_eq!(u64_at(8 * 32 + 16), RMARGS_BYTES);
        assert!(page[9 * 32..].iter().all(|&b| b == 0));
    }

    #[test]
    fn log_buffer_carries_its_own_address() {
        let mut b = [0u8; 64];
        init_log_buffer(&mut b, 0xabc_d000).unwrap();
        assert_eq!(u64::from_le_bytes(b[8..16].try_into().unwrap()), 0xabc_d000);
        assert!(b[..8].iter().all(|&x| x == 0));
    }

    /// Bytes for `tools/oracle_gsp_595.py`; silent unless `NV_RS_ORACLE_DUMP=1`.
    #[test]
    fn dump_for_oracle() {
        extern crate std;
        if std::env::var("NV_RS_ORACLE_DUMP").as_deref() != Ok("1") {
            return;
        }
        for (name, v) in [
            ("libos_init_args_v2", LibosVersion::V2),
            ("libos_init_args_v3", LibosVersion::V3),
        ] {
            let mut page = [0u8; LIBOS_INIT_ARGS_BYTES];
            write_init_args(
                &mut page,
                v,
                |i| 0x1_0000_0000 + i as u64 * 0x10_0000,
                0x2_0000_0000,
            );
            let hex: std::string::String = page.iter().map(|x| std::format!("{x:02x}")).collect();
            std::println!("ORACLE\t{name}\t{hex}");
        }
    }
}
