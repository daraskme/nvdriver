//! libos boot arguments: the `LibosMemoryRegionInitArgument[]` page GSP-RM's bootloader reads
//! first, the per-task log buffers it lists, and the `RMARGS` entry that points GSP-RM at
//! `GSP_ARGUMENTS_CACHED` (and through it at the message queues).
//!
//! Ported from 580.178.04 / 595.99.02 `kernel_gsp.c` (`kgspSetupLibosInitArgs_IMPL`,
//! `_kgspInitLibosLoggingStructures`, `_setupLogBufferBaremetal`, `_kgspGenerateInitArgId`),
//! `arch/turing/kernel_gsp_tu102.c` (`kgspAllocBootArgs_TU102`,
//! `kgspProgramLibosBootArgsAddr_TU102`) and `nv-firmware-chip-family-select.h`.
//!
//! NVIDIA allocates each of these separately; nvdriver packs them into one DMA buffer
//! ([`GspBootArgsLayout`]) with the same alignment, which keeps the boot path's DMA slot count
//! low. GSP-RM only ever sees the physical addresses written here.
use super::gsp_boot::GspFirmwareChipFamily;
use super::gsp_msgq::QueueMemory;
use super::gsp_rpc::{GspAbiVersion, GspArgumentsCached};
use nv_rs_abi::NvStatus;

/// `LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX`: size (and alignment) of the init-argument page.
pub const LIBOS_INIT_ARGS_BYTES: usize = 0x1000;
/// `sizeof(LibosMemoryRegionInitArgument)` and its `kind` / `loc` offsets (compiler-measured).
pub const LIBOS_INIT_ARG_BYTES: usize = 0x20;
pub const LIBOS_INIT_ARG_KIND: usize = 0x18;
pub const LIBOS_INIT_ARG_LOC: usize = 0x19;
/// `LibosMemoryRegionKind` / `LibosMemoryRegionLoc`.
pub const LIBOS_MEMORY_REGION_CONTIGUOUS: u8 = 1;
pub const LIBOS_MEMORY_REGION_LOC_SYSMEM: u8 = 1;
/// The `GSP_ARGUMENTS_CACHED` buffer: one 4 KiB page (`kgspAllocBootArgs_TU102` asserts the
/// struct fits); its `RMARGS` entry reports this size.
pub const GSP_ARGUMENTS_BUFFER_BYTES: usize = 0x1000;

/// `_kgspGenerateInitArgId`: up to eight characters, first character most significant.
pub const fn libos_id8(name: &[u8]) -> u64 {
    let mut id = 0u64;
    let mut i = 0;
    while i < name.len() && i < 8 {
        if name[i] == 0 {
            break;
        }
        id = (id << 8) | name[i] as u64;
        i += 1;
    }
    id
}

/// `kgspGetLibosVersion`: TU10x/TU11x/GA100 run libos2; GA102 and later run libos3, which
/// also has the kernel log (`kgspHasLibosKernelLogging`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibosVersion {
    V2,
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

/// One task log buffer: memory id and size (release-build defaults).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibosLog {
    pub memory_id: &'static [u8],
    pub bytes: usize,
}

const fn log(memory_id: &'static [u8], bytes: usize) -> LibosLog {
    LibosLog { memory_id, bytes }
}

/// `_kgspInitLibosLoggingStructures` on a release build: the task logs in registration order,
/// filtered by the libos version each task supports (`nv_firmware_log_info_for_task`), then
/// the libos3 kernel log. 595 adds `LOGRMON` (`NV_FIRMWARE_TASK_RM_STATE_MONITOR`).
pub const fn libos_logs(abi: GspAbiVersion, libos: LibosVersion) -> &'static [LibosLog] {
    const V2: &[LibosLog] = &[log(b"LOGINIT", 0x10000), log(b"LOGRM", 0x10000)];
    const V3_580: &[LibosLog] = &[
        log(b"LOGINIT", 0x10000),
        log(b"LOGINTR", 0x10000),
        log(b"LOGRM", 0x10000),
        log(b"LOGMNOC", 0x10000),
        log(b"LOGDBG", 0x10000),
        log(b"LOGROOT", 0x1000),
        log(b"LOGKRNL", 0x10000),
    ];
    const V3_595: &[LibosLog] = &[
        log(b"LOGINIT", 0x10000),
        log(b"LOGINTR", 0x10000),
        log(b"LOGRM", 0x10000),
        log(b"LOGMNOC", 0x10000),
        log(b"LOGDBG", 0x10000),
        log(b"LOGROOT", 0x1000),
        log(b"LOGRMON", 0x1000),
        log(b"LOGKRNL", 0x10000),
    ];
    match (libos, abi) {
        (LibosVersion::V2, _) => V2,
        (LibosVersion::V3, GspAbiVersion::R595) => V3_595,
        (LibosVersion::V3, _) => V3_580,
    }
}

/// Maximum number of log buffers in any layout.
pub const LIBOS_MAX_LOGS: usize = 8;

/// The packed boot-argument buffer:
/// `+0` libos init arguments (4 KiB), `+0x1000` `GSP_ARGUMENTS_CACHED` (4 KiB), then each log
/// buffer, 4 KiB aligned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GspBootArgsLayout {
    pub logs: &'static [LibosLog],
    pub gsp_args_offset: usize,
    pub log_offsets: [usize; LIBOS_MAX_LOGS],
    pub total_bytes: usize,
}

impl GspBootArgsLayout {
    pub const fn new(abi: GspAbiVersion, libos: LibosVersion) -> Self {
        let logs = libos_logs(abi, libos);
        let gsp_args_offset = LIBOS_INIT_ARGS_BYTES;
        let mut log_offsets = [0usize; LIBOS_MAX_LOGS];
        let mut off = gsp_args_offset + GSP_ARGUMENTS_BUFFER_BYTES;
        let mut i = 0;
        while i < logs.len() {
            log_offsets[i] = off;
            off += (logs[i].bytes + 0xfff) & !0xfff;
            i += 1;
        }
        Self {
            logs,
            gsp_args_offset,
            log_offsets,
            total_bytes: off,
        }
    }

    /// Writes the whole buffer for a buffer at device address `base_pa`:
    /// - each log buffer zeroed, with its own device address in qword 1 ("Pass the GPA for the
    ///   log buffer in the log buffer, after the put pointer");
    /// - `GSP_ARGUMENTS_CACHED` for `abi`;
    /// - the init-argument page: one contiguous sysmem entry per log, then `RMARGS`.
    ///
    /// Returns the device address to program into `NV_PGSP_FALCON_MAILBOX0/1` (Turing,
    /// `kgspProgramLibosBootArgsAddr_TU102`): the init-argument page.
    pub fn write(
        &self,
        mem: &mut impl QueueMemory,
        base_pa: u64,
        abi: GspAbiVersion,
        gsp_args: &GspArgumentsCached,
    ) -> Result<u64, NvStatus> {
        let zero = [0u8; 64];
        let mut off = 0;
        while off < self.total_bytes {
            let n = (self.total_bytes - off).min(zero.len());
            mem.write(off, &zero[..n])?;
            off += n;
        }
        for (i, _) in self.logs.iter().enumerate() {
            let pa = base_pa + self.log_offsets[i] as u64;
            mem.write(self.log_offsets[i] + 8, &pa.to_le_bytes())?;
        }
        let mut args = [0u8; 0x88];
        let n = gsp_args
            .encode_for(abi, &mut args)
            .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
        mem.write(self.gsp_args_offset, &args[..n])?;
        let mut idx = 0usize;
        for (i, l) in self.logs.iter().enumerate() {
            let pa = base_pa + self.log_offsets[i] as u64;
            write_init_arg(mem, idx, libos_id8(l.memory_id), pa, l.bytes as u64)?;
            idx += 1;
        }
        write_init_arg(
            mem,
            idx,
            libos_id8(b"RMARGS"),
            base_pa + self.gsp_args_offset as u64,
            GSP_ARGUMENTS_BUFFER_BYTES as u64,
        )?;
        Ok(base_pa)
    }
}

fn write_init_arg(
    mem: &mut impl QueueMemory,
    idx: usize,
    id8: u64,
    pa: u64,
    size: u64,
) -> Result<(), NvStatus> {
    let mut e = [0u8; LIBOS_INIT_ARG_BYTES];
    let put = |e: &mut [u8; LIBOS_INIT_ARG_BYTES], off: usize, v: u64| {
        let b = v.to_le_bytes();
        let mut k = 0;
        while k < 8 {
            e[off + k] = b[k];
            k += 1;
        }
    };
    put(&mut e, 0x00, id8);
    put(&mut e, 0x08, pa);
    put(&mut e, 0x10, size);
    e[LIBOS_INIT_ARG_KIND] = LIBOS_MEMORY_REGION_CONTIGUOUS;
    e[LIBOS_INIT_ARG_LOC] = LIBOS_MEMORY_REGION_LOC_SYSMEM;
    mem.write(idx * LIBOS_INIT_ARG_BYTES, &e)
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::gpu::gsp_msgq::GspQueueLayout;
    use crate::gpu::gsp_rpc::{GspArgumentsCached, GSP_ARGUMENTS_CACHED_BYTES_595};
    use std::vec;
    use std::vec::Vec;

    struct Mem(Vec<u8>);
    impl QueueMemory for Mem {
        fn read(&mut self, offset: usize, out: &mut [u8]) -> Result<(), NvStatus> {
            out.copy_from_slice(&self.0[offset..offset + out.len()]);
            Ok(())
        }
        fn write(&mut self, offset: usize, data: &[u8]) -> Result<(), NvStatus> {
            self.0[offset..offset + data.len()].copy_from_slice(data);
            Ok(())
        }
    }

    fn q(b: &[u8], off: usize) -> u64 {
        u64::from_le_bytes(b[off..off + 8].try_into().unwrap())
    }

    #[test]
    fn id8_packs_first_character_highest() {
        assert_eq!(libos_id8(b"RMARGS"), 0x0000_524d_4152_4753);
        assert_eq!(libos_id8(b"LOGINIT"), 0x004c_4f47_494e_4954);
        // At most eight characters.
        assert_eq!(libos_id8(b"ABCDEFGHIJ"), libos_id8(b"ABCDEFGH"));
    }

    #[test]
    fn libos_version_and_logs_follow_the_chip_family() {
        assert_eq!(
            LibosVersion::for_family(GspFirmwareChipFamily::Tu10x),
            Some(LibosVersion::V2)
        );
        assert_eq!(
            LibosVersion::for_family(GspFirmwareChipFamily::Ga100),
            Some(LibosVersion::V2)
        );
        assert_eq!(
            LibosVersion::for_family(GspFirmwareChipFamily::Gb20x),
            Some(LibosVersion::V3)
        );
        let names =
            |abi, v| -> Vec<&[u8]> { libos_logs(abi, v).iter().map(|l| l.memory_id).collect() };
        assert_eq!(
            names(GspAbiVersion::R595, LibosVersion::V2),
            [&b"LOGINIT"[..], b"LOGRM"]
        );
        let v3 = names(GspAbiVersion::R595, LibosVersion::V3);
        assert_eq!(v3.first(), Some(&&b"LOGINIT"[..]));
        assert_eq!(v3.last(), Some(&&b"LOGKRNL"[..]));
        assert!(v3.contains(&&b"LOGRMON"[..]));
        assert!(!names(GspAbiVersion::R580, LibosVersion::V3).contains(&&b"LOGRMON"[..]));
        for abi in [GspAbiVersion::R580, GspAbiVersion::R595] {
            for v in [LibosVersion::V2, LibosVersion::V3] {
                assert!(libos_logs(abi, v).len() <= LIBOS_MAX_LOGS);
                // Every entry plus RMARGS fits in the init-argument page.
                assert!(
                    (libos_logs(abi, v).len() + 1) * LIBOS_INIT_ARG_BYTES <= LIBOS_INIT_ARGS_BYTES
                );
            }
        }
    }

    #[test]
    fn turing_r595_boot_args_point_rmargs_at_gsp_arguments_and_queues() {
        let layout = GspBootArgsLayout::new(GspAbiVersion::R595, LibosVersion::V2);
        assert_eq!(layout.gsp_args_offset, 0x1000);
        assert_eq!(&layout.log_offsets[..2], &[0x2000, 0x12000]);
        assert_eq!(layout.total_bytes, 0x22000);

        let base = 0x0000_0004_0000_0000u64;
        let queues = GspQueueLayout::default_silicon();
        let args = GspArgumentsCached {
            message_queue: queues.init_arguments(0x0000_0005_0000_0000, GspAbiVersion::R595),
            ..GspArgumentsCached::default()
        };
        let mut mem = Mem(vec![0xcc; layout.total_bytes]);
        let mailbox = layout
            .write(&mut mem, base, GspAbiVersion::R595, &args)
            .unwrap();
        assert_eq!(mailbox, base);
        let b = &mem.0;
        // Entry 0: LOGINIT, entry 1: LOGRM, entry 2: RMARGS, entry 3: empty.
        for (i, (id, pa, size)) in [
            (libos_id8(b"LOGINIT"), base + 0x2000, 0x10000u64),
            (libos_id8(b"LOGRM"), base + 0x12000, 0x10000),
            (libos_id8(b"RMARGS"), base + 0x1000, 0x1000),
        ]
        .into_iter()
        .enumerate()
        {
            let e = i * LIBOS_INIT_ARG_BYTES;
            assert_eq!(
                (q(b, e), q(b, e + 8), q(b, e + 16)),
                (id, pa, size),
                "entry {i}"
            );
            assert_eq!(
                (b[e + LIBOS_INIT_ARG_KIND], b[e + LIBOS_INIT_ARG_LOC]),
                (1, 1)
            );
        }
        assert!(b[3 * LIBOS_INIT_ARG_BYTES..LIBOS_INIT_ARGS_BYTES]
            .iter()
            .all(|&x| x == 0));
        // Each log buffer: zero, with its own address in qword 1.
        assert_eq!((q(b, 0x2000), q(b, 0x2008)), (0, base + 0x2000));
        assert_eq!(q(b, 0x12008), base + 0x12000);
        // GSP_ARGUMENTS_CACHED carries the queue location.
        let decoded = GspArgumentsCached::decode_for(
            GspAbiVersion::R595,
            &b[0x1000..0x1000 + GSP_ARGUMENTS_CACHED_BYTES_595],
        )
        .unwrap();
        assert_eq!(
            decoded.message_queue.shared_mem_phys_addr,
            0x0000_0005_0000_0000
        );
        assert_eq!(decoded.message_queue.cmd_queue_offset, 0x1000);
        assert_eq!(decoded.message_queue.stat_queue_offset, 0x41000);
        assert_eq!(decoded.message_queue.queue_element_size_max, 0x10000);
        // The rest of the GSP_ARGUMENTS_CACHED page is zero.
        assert!(b[0x1000 + GSP_ARGUMENTS_CACHED_BYTES_595..0x2000]
            .iter()
            .all(|&x| x == 0));
    }
}
