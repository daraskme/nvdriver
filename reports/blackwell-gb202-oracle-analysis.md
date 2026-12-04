# GB202 stock oracle run: analysis (2026-12-04)

The operator approved and ran the oracle at 13:07 JST with `run-oracle.sh`. The guest was the
same as in attempts 1 and 2: q35, VFIO, GPU at guest 00:03.0 on the root bus, no PCIe root port.

- Log: `reports/blackwell-gb202-oracle-serial.log`
- Tools: `tools/blackwell/oracle_diff.py`, `reports/blackwell-gb202-oracle-patch.diff`
- Review trail: Codex rounds 20–26

## Result

| Evidence | Value |
|---|---|
| QEMU rc | 0 |
| `GB202_ORACLE_BOUND` | driver=nvidia minor=0 |
| `GB202_ORACLE_OPEN_RC` | 0 |
| `NVORACLE initdone result` | **0x0** (private 0x0) |
| `GB202_ORACLE_RMMOD` | OK |
| `GB202_ORACLE_STAGE` | open_ok |

**Stock 595.99.02 initialises GSP-RM on this GB202, in this exact guest.** This rules out the
guest topology as the cause of attempt 2's `NV_ERR_INVALID_STATE`. The cause is in our inputs.

## What stock sent, compared with what we sent

`oracle_diff.py` decoded both init RPCs and the WPR meta. All dump lines were present, the wire
headers and sequences were consistent, and there was one GPU and one dmesg copy.

**Registry (`SET_REGISTRY`, 39 entries, 1454 B):** byte-identical to ours, in the same order.

**`GspFwWprMeta`:** identical to ours given the same DMA addresses. The only fields that differ
are the two derived from the image (`sizeOfRadix3Elf`, `sizeOfSignature`). For the real
firmware, ours resolve to stock's values. A new test now pins this:
`gsp_transport::tests::r595_gb202_wpr_meta_matches_the_stock_oracle_capture`.

**`GspSystemInfo` (`GSP_SET_SYSTEM_INFO`):** this is where we diverged. Rows marked † were found
from the guest config dump in the oracle log: our attempt-2 values came from Linux capability
helpers, which find no PCIe capability here (see the note below the table).

| Field (offset) | Stock | Attempt 2 (ours) | Stock source |
|---|---|---|---|
| `pciConfigMirrorBase/Size` (0x50/0x54) | 0x92000 / 0x1000 | 0 / 0 | `kbifGetPciConfigSpacePriMirror_GH100` = `NV_EP_PCFGM`. GB202 binds the GH100 HAL. Our "Blackwell has no mirror" was true only for GB100/GB102/GB11x |
| `pcieAtomicsCplDeviceCapMask` (0x64) | 0x3f | 0 | `kbifReadPcieCplCapsFromConfigSpace_GB10B`: DEVCAP2 at config 0x84 (32/64-bit completer) |
| `clPdbProperties` (0x70) | 0x100020000 | 0x1 | `clSyncWithGsp_IMPL` order: IO_COHERENT bit 32 (`clConstruct` default), NOSNOOP_NOT_CAPABLE bit 17 (passthrough). An HVM guest skips host-bridge detection, so bit 0 stays clear |
| `upstreamAddressValid` (0x89) | 1 | 0 | `objClInitGpuPortData`: valid even when no upstream port is found |
| `acpiMethodData` (0xa0..0x344) | bValid 1, DOD status 0xffff with len 0x40, JT and CAPS status 0x59 | all 0 | `_acpiCacheMethodData` with the ACPI methods absent |
| `bIsUnixHdmiFrlComplianceEnabled` (0x381) | 1 | 0 | NVOC default (`g_gpu_nvoc.c`) |
| `bWindowChannelAlwaysMapped` (0x3a3) | 1 | 0 | NVOC default (`g_kern_disp_nvoc.c`) |
| `pcieLinkCap` (0x384) † | 0x457905 | (0) | `kbifGetGpuLinkCapabilities`: fixed `NV_EP_PCFG_GPU_LINK_CAPABILITIES` 0x6c |
| `bFlrSupported` (0x7d) † | 1 | (0) | `kbifCacheFlrSupport_GH100`: config 0x64 bit 28 |
| `pf0DeviceControl2Reg` (0x3ac) | 0 | (DEVCTL2 or 0) | `kbifCacheDeviceControlStatus2Reg` is a no-op stub off GB100/GB11x |

† **Why the capability helpers fail here.** In this guest QEMU presents the GPU as conventional PCI
on the root bus. The PCIe capability at config 0x60 exists but is not linked into the capability
chain (0x40 PM → 0x48 MSI → 0x9c vendor). Stock does not walk the chain: it reads the fixed
`NV_EP_PCFG_GPU_*` offsets. Linux `pcie_capability_read_dword` finds nothing.

Which of these divergences triggered GSP-RM's `INVALID_STATE` cannot be told from the host. The
config mirror, the link capability and the platform flags are the plausible ones. All of them are
now fixed, so the question no longer blocks.

## Fixes (offline, no GPU access)

- **`src/nvidia/src/gpu/gsp_sysinfo_595.rs`.**
  - Field fixes:
    - the GB20x config mirror;
    - the completer-atomics mask from DEVCAP2 (`cpl_atomics_mask`);
    - `pf0DeviceControl2Reg` set to 0;
    - the HDMI FRL and window-channel defaults;
    - the "ACPI methods absent" cache (`acpi_methods_absent`);
    - `clPdbProperties`, now in 595 order (bits 17 and 32 under KVM, 0 and 32 on bare metal);
    - `upstreamAddressValid` set to 1.
  - `HostPciInfo.device_control2` becomes `device_caps2`.
- **`kernel-open/nvidia/pci_adapter.c`.** `link_cap`, `device_caps2` and `flr_supported` now come
  from the GPU's fixed config offsets 0x6c, 0x84 and 0x64 bit 28, as stock reads them. They no
  longer come from Linux capability helpers. The struct layout is unchanged.
- **Tests.**
  - `gsp_sysinfo_595::tests::for_host_matches_the_stock_oracle_capture_byte_for_byte`. It takes
    the guest's own facts from the oracle config dump, encodes them, and compares all 944 bytes
    with the stock capture (`stock_gb202_kvm_guest.bin`). They are equal. Only the fields set
    later from run-specific state are patched in: the notifier surface address, the timer offset
    and clock boost.
  - The WPR-meta oracle test described above.
- **`oracle_diff.py` against the capture:** **0 differences** in the policy fields and the
  registry.

## GPU state

Stock unloaded GSP-RM itself (`RMMOD_OK`). That is better evidence of a clean teardown than any
run of ours so far, though it is still not a hardware proof that GSP halted. The group stays on
vfio-pci until the operator's reset procedure has run.

**Note on `run-oracle.sh`:** it has no `-no-reboot`. With `panic=-1`, a guest panic would have
rebooted the guest and run the init a second time. That did not happen: one dmesg block, one
stage line. Add `-no-reboot` for future runs.

## Next step (attempt 3 needs separate approval)

1. Codex review of these fixes.
2. Gate-on build, audit, archive, `vfio_gb202_plan.py` READY.
3. An operator-approved attempt 3 at `bringup=1`. The expected outcome is INIT_DONE with result 0,
   then the post-INIT_DONE RPCs and a clean unload.
