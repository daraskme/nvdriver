//! GSP-RM boot ucode: the RISC-V bootloader image and its `RM_RISCV_UCODE_DESC`.
//!
//! 580.178.04 does not take this from `gsp_tu10x.bin`. `kgspPrepareBootBinaryImage`
//! copies a separate bindata resource (`kgspGetBinArchiveGspRmBoot_*`,
//! `g_gsprm_tu1xx_riscv_image.bin`) into its own sysmem buffer and hands
//! `pGspRmBootUcodeMemdesc` to `sysmemAddrOfBootloader`, with the code, data and
//! manifest offsets taken from `RM_RISCV_UCODE_DESC`.
//!
//! The Turing image below was extracted from that resource at tag 580.178.04
//! (MIT, `Copyright (c) 2016-2022 NVIDIA CORPORATION & AFFILIATES`): the generated
//! `g_bindata_kgspGetBinArchiveGspRmBoot_TU102.c` stores 4096 bytes of ucode
//! deflate-compressed, and the matching descriptor reports version 4 with
//! `monitorCodeOffset`, `monitorDataOffset` and `manifestOffset` all zero. The
//! copyright and permission notice that must accompany this image is kept with it in
//! `licenses/gsp-rm-boot-tu10x-mit.txt`.
//!
//! Per-family images differ (GA102 is 24576 bytes, GH100 and GB10x are larger still),
//! so only the families whose image is present here are accepted.

use crate::gpu::gsp_boot::GspFirmwareChipFamily;

/// One bootloader ucode image plus the descriptor fields the WPR metadata needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GspBootUcode {
    pub image: &'static [u8],
    /// `RM_RISCV_UCODE_DESC.monitorCodeOffset` -> `GspFwWprMeta.bootloader_code_offset`.
    pub code_offset: u32,
    /// `RM_RISCV_UCODE_DESC.monitorDataOffset` -> `GspFwWprMeta.bootloader_data_offset`.
    pub data_offset: u32,
    /// `RM_RISCV_UCODE_DESC.manifestOffset` -> `GspFwWprMeta.bootloader_manifest_offset`.
    pub manifest_offset: u32,
    /// `RM_RISCV_UCODE_DESC.version`.
    pub version: u32,
}

const TU10X: GspBootUcode = GspBootUcode {
    image: include_bytes!("ucode/gsp_rm_boot_tu10x.bin"),
    code_offset: 0,
    data_offset: 0,
    manifest_offset: 0,
    version: 4,
};

/// Returns the bootloader ucode for a firmware family, or `None` when this tree does
/// not carry that family's image yet.
pub const fn bootloader_for(family: GspFirmwareChipFamily) -> Option<GspBootUcode> {
    match family {
        GspFirmwareChipFamily::Tu10x | GspFirmwareChipFamily::Tu11x => Some(TU10X),
        _ => None,
    }
}

/// GB202 (GB20x: GB202/GB203/GB205/GB206/GB207) GSP-RM boot ucode from the 595.99.02
/// open-kernel bindata (`kgspGetBinArchiveGspRmBoot_GB202`, `_PROD` labels, chosen by
/// `kgspGetGspRmBootUcodeStorage_GA102` when debug mode is off). Descriptor
/// (`RM_RISCV_UCODE_DESC` v6): manifest 0+2560, monitor data 2560+59392, monitor code
/// 61952+225280, monitor enabled. Licence: `licenses/gsp-gb202-bindata-mit.txt`.
const GB20X_595_PROD: GspBootUcode = GspBootUcode {
    image: include_bytes!("ucode/gsp_rm_boot_gb202_prod.bin"),
    code_offset: 61952,
    data_offset: 2560,
    manifest_offset: 0,
    version: 6,
};

/// The bootloader a 595.99.02 session uses for `family`. Kept apart from
/// [`bootloader_for`] so 580/620 sessions never pick up a 595 image.
pub const fn r595_bootloader_for(family: GspFirmwareChipFamily) -> Option<GspBootUcode> {
    match family {
        GspFirmwareChipFamily::Gb20x => Some(GB20X_595_PROD),
        _ => None,
    }
}

/// GSP-FMC image and its signing material for `NVDM_PAYLOAD_COT` (595.99.02,
/// `kgspGetBinArchiveGspRmFmcGfwProdSigned_*` via `kfspSetupGspImages`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GspFmcImage {
    pub image: &'static [u8],
    pub hash384: &'static [u8],
    pub signature: &'static [u8],
    pub public_key: &'static [u8],
}

const GB20X_595_FMC: GspFmcImage = GspFmcImage {
    image: include_bytes!("ucode/gsp_fmc_gb202_prod_image.bin"),
    hash384: include_bytes!("ucode/gsp_fmc_gb202_prod_hash.bin"),
    signature: include_bytes!("ucode/gsp_fmc_gb202_prod_sig.bin"),
    public_key: include_bytes!("ucode/gsp_fmc_gb202_prod_pkey.bin"),
};

/// FMC image for a 595.99.02 FSP boot of `family` (`GspRmFmcGfwProdSigned_GB202` covers
/// GB202/GB203/GB205/GB206/GB207).
pub const fn r595_fmc_for(family: GspFirmwareChipFamily) -> Option<GspFmcImage> {
    match family {
        GspFirmwareChipFamily::Gb20x => Some(GB20X_595_FMC),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gb202_595_images_match_their_descriptors() {
        let b = r595_bootloader_for(GspFirmwareChipFamily::Gb20x).unwrap();
        assert_eq!(b.image.len(), 290_816);
        // The descriptor blob carried next to the image, decoded field by field.
        let d = include_bytes!("ucode/gsp_rm_boot_gb202_prod_desc.bin");
        let w = |i: usize| u32::from_le_bytes(d[i * 4..i * 4 + 4].try_into().unwrap());
        assert_eq!(d.len(), 92);
        assert_eq!(w(0), b.version); // version
        assert_eq!(w(8), b.manifest_offset); // manifestOffset
        assert_eq!(w(10), b.data_offset); // monitorDataOffset
        assert_eq!(w(12), b.code_offset); // monitorCodeOffset
        assert!(w(12) + w(13) <= b.image.len() as u32); // monitor code lies inside the image
        assert_eq!(w(14), 1); // bIsMonitorEnabled
        let f = r595_fmc_for(GspFirmwareChipFamily::Gb20x).unwrap();
        assert_eq!(
            (
                f.image.len(),
                f.hash384.len(),
                f.signature.len(),
                f.public_key.len()
            ),
            (287_304, 48, 96, 97)
        );
        // 580/620 sessions keep their own images.
        assert!(bootloader_for(GspFirmwareChipFamily::Gb20x).is_none());
        assert!(r595_bootloader_for(GspFirmwareChipFamily::Gb20y).is_none());
    }

    #[test]
    fn turing_bootloader_matches_580_bindata() {
        let u = bootloader_for(GspFirmwareChipFamily::Tu10x).unwrap();
        assert_eq!(u.image.len(), 4096);
        assert_eq!(u.version, 4);
        assert_eq!((u.code_offset, u.data_offset, u.manifest_offset), (0, 0, 0));
        // First bytes of the decoded `g_gsprm_tu10x_riscv_image.bin`.
        assert_eq!(
            &u.image[..8],
            &[0x1b, 0x01, 0x10, 0x00, 0x13, 0x11, 0x01, 0x02]
        );
        assert_eq!(u, bootloader_for(GspFirmwareChipFamily::Tu11x).unwrap());
    }

    #[test]
    fn families_without_a_bundled_image_are_reported_unsupported() {
        for f in [
            GspFirmwareChipFamily::Ga100,
            GspFirmwareChipFamily::Ga10x,
            GspFirmwareChipFamily::Ad10x,
            GspFirmwareChipFamily::Gh100,
            GspFirmwareChipFamily::Gb10x,
            GspFirmwareChipFamily::Gb20x,
            GspFirmwareChipFamily::Null,
        ] {
            assert!(bootloader_for(f).is_none());
        }
    }
}
