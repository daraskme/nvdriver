# RTX PRO 6000 Blackwell Workstation Edition on nvdriver

Target board: `GB202GL`, PCI `10de:2bb1`, board `900-5G144-2500-000`, VBIOS `98.02.81.00.07`,
96 GiB GDDR7, 600 W default TGP, PCIe Gen5 x16, BAR1 already resized to 128 GiB by firmware.
Host used for this study: single-GPU desktop, no iGPU, Ubuntu kernel `7.0.0-44-generic`, stock
NVIDIA open kernel module and userspace `595.99.02`. (Board numbers are what `nvidia-smi` and
`lspci` reported on this host.)

## Status: GB202 bring-up is not implemented

Do not load `nvidia_rs.ko` on a GB202 that drives the only display. These are the gaps
between the current tree and a working GB202 boot, in the order the code would reach them.
They were checked against NVIDIA's open sources (`open-gpu-kernel-modules` tags `580.178.04`
and `595.99.02`):

0. **No matching firmware on a 595-only host.** The bring-up path (`gsp_bringup.rs`) first
   requests `nvidia/<release>/gsp_ga10x.bin` for a release its ABI knows (580.178.04 or 620.x),
   before it locks registers. A host that only has `nvidia/595.99.02/` stops there.
1. **No boot ucode for GB20x.** This is reached only when a matching firmware file loads.
   `gsp_ucode::bootloader_for` returns an image only for `Tu10x`/`Tu11x`, so for GB202,
   `prepare_boot_payload_dma` (`src/nvidia/kernel/gsp_bringup.rs`) stops with `-95`
   (EOPNOTSUPP) before any GSP boot register is written.
2. **No FSP boot path.** On a normal GB202 configuration, NVIDIA's `kgspBootstrap_GH100`
   (`src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c`, which GB202's HAL also uses) boots
   GSP-FMC by sending a Chain-of-Trust message to the FSP (`kfspSendBootCommands_HAL`). It then
   waits for the FSP to release the GSP target mask. The function also has a SEC2 branch and a
   direct `_kgspBootstrapGspFmc_GH100` fallback, but those are not the GB202 default.
   nvdriver's `bootstrap_riscv_os_early` (`src/nvidia/src/gpu/gsp_boot.rs`,
   `GspBootstrapClass::Gh100Blackwell`) only writes the BCR DMA registers and `RISCV_CPUCTL`
   from the CPU, and the tree has no FSP code. NVIDIA's FSP code for GB202 is
   `src/kernel/gpu/fsp/{kern_fsp.c, arch/blackwell/kern_fsp_gb100.c, kern_fsp_gb202.c}` plus the
   Hopper base `arch/hopper/kern_fsp_gh100.c` (about 3,200 lines).
3. ~~**The boot path hard-codes the R580 ABI.**~~ *Fixed on this branch.* The kernel prepared
   the boot plan with `gsp_abi()` (R620 by default) but called `execute_gsp_boot`, which always
   framed with R580. So the default configuration sent 580-framed RPCs to a 620 firmware. Now
   `GspBootPlan` carries the `abi` it was validated for, `execute_gsp_boot` uses `plan.abi`, and
   `execute_gsp_boot_with_abi` refuses a mismatching ABI before any BAR0 write. The test is
   `execute_gsp_boot_follows_plan_abi_and_rejects_mismatch`.
4. **Boot RPC payloads are placeholders.** `execute_gsp_boot_with_abi` sends
   `GSP_SET_SYSTEM_INFO` as 16 zero bytes and `SET_REGISTRY` as 8 zero bytes. That is what the
   code does; it is not a result observed on GB202 hardware, which never gets that far (item 1).
   The real `GspSystemInfo` is 0x3a8 bytes (580) or 0x3b0 bytes (595).
5. ~~**`GspSetSystemInfo` (`gsp_rpc.rs`) did not match the 580 header.**~~ *Fixed on this
   branch.* The old encoder wrote `max_user_va` as two u32 halves at `+0x50/+0x54` (really
   `pciConfigMirrorBase/Size`; `maxUserVa` is at `+0x48`), wrote `is_passthru` at `+0x68`
   (`oorArch`; `bIsPassthru` is at `+0x34a`), and gave several fields the wrong names (`+0x38`,
   `+0x344`, `+0x350`, `+0x398`). Its only test was an encode→decode round-trip. The encoder now
   models every `GspSystemInfo` member, with `BUSINFO`, `GSP_VF_INFO` and `pcieConfigReg` nested
   as in the header. `acpiMethodData` is copied through raw by `encode_with_acpi`, the same way
   580 copies `pGpu->acpiMethodData`; `encode` leaves it zero (`bValid = 0`).
   Test `gsp_set_system_info_matches_580_header_golden` compares the encoder's output byte for
   byte with eight images built from the C header
   (`src/nvidia/src/gpu/testdata/gsp_system_info_580.golden`, regenerated and checked with
   `tools/oracle_gsp_595.py --golden-write/--golden-check`). Seven of the images give every
   byte of the scalar fields (everything except `acpiMethodData` and padding) a unique value
   tuple, which the generator checks. A scalar field read or written at any wrong offset
   therefore fails. The eighth carries `acpiMethodData` with `bValid = 1`.
   The Unicorn oracle `tools/oracle_gsp_rm.py` emulates the closed 580 binary's
   `_nv054780rm`. It still checks the same bytes, but its labels now use the header field names
   (it used to call `+0x68` `is_passthru`). It was not re-run here because it needs the
   580.178.04 `nv-kernel.o_binary`. The encoder is still not called from the live path
   (item 4).
6. **No 595 ABI.** In the standard stock-driver setup on this host, the kernel module and
   `libcuda.so` come from the same release (595.99.02). CUDA Forward Compatibility packages
   exist for some SKUs, but this host does not use them. nvdriver only speaks GSP ABI 580 and
   620. 595 keeps the 580-style legacy message queue (no MCTP/NVDM/GMCAPI headers), so `R595`
   is a delta on `R580`, not on `R620`. The delta does include the libos init arguments (see
   below), so 580 boot arguments cannot be reused unchanged.

## 580.178.04 → 595.99.02 GSP deltas (compiler-exact)

`tools/oracle_gsp_595.py` measures all four structures. It needs shallow checkouts of both tags,
checks each checkout's `version.mk`, and reads `GSP_SET_SYSTEM_INFO_BYTES` straight from
`gsp_rpc.rs`. Everything in this table was confirmed either by that tool or by diffing the two
tags' headers.

| Item | 580.178.04 | 595.99.02 |
|---|---|---|
| Message-queue framing | legacy `GSP_MSG_QUEUE_ELEMENT` | same framing; element/header sizes and alignment become runtime fields of `MESSAGE_QUEUE_INFO` |
| `MESSAGE_QUEUE_INIT_ARGUMENTS` (sent to GSP) | `0x20` | `0x40`: adds `queueElementHdrSize @0x20`, `queueElementSizeMin @0x28`, `queueElementSizeMax @0x30`, `queueHeaderAlign @0x38`, `queueElementAlign @0x3c`; 595 `kernel_gsp.c` fills them |
| `GSP_ARGUMENTS_CACHED` (libos init args) | `0x58` | `0x88`: everything after `messageQueueInitArguments` moves by `+0x20` (`srInitArguments @0x40`, `gpuInstance @0x4c`, `bDmemStack @0x50`, `profilerArgs @0x58`, `sysmemHeapArgs @0x68`), and `rmStateMonitorBufferArgs @0x78` is added |
| RPC function numbers | — | unchanged |
| RPC event numbers | `NUM_EVENTS = 0x1024` (`0x1023` = `NVLINK_ABM_FABRIC_HEALTH_MASK_UPDATE`) | `0x1023` = `TRIGGER_BUGCHECK`, `0x1024` = `BIND_BAR2`, `0x1025` = `FORCED_DRIVER_SHUTDOWN`, `0x1026` = `GSP_LOAD_EXEC_GENERIC_BOOTLOADER`, `0x1027` = `GSP_LOAD_EXEC_HS_BINARY`, `0x1028` = `UPDATE_GRID_DISPLAYLESS_PARAMS`, `0x1029` = `PMU_HALTED`, `NUM_EVENTS = 0x102a` |
| `VGX_MAJOR/MINOR_VERSION_NUMBER` | `0x2B / 0x13` | `0x2D / 0x03` |
| `sizeof(GspSystemInfo)` | `0x3a8` | `0x3b0`: `pciePowerControlValue @0x3a4`, `bPciePowerControlPresent @0x3a8` and `pf0DeviceControl2Reg @0x3ac` are added; earlier members keep their offsets |
| `sizeof(GspStaticConfigInfo)` | `0x700` | `0x638`: `grCapsBits`, `fbio_mask`…`l2_cache_size`, `gpuNameString_Unicode` and the `displayless*` fields are removed; `bPdiValid`/`pdi` are added; `ecidInfo` becomes a single entry. `hInternalClient` moves from `0x6c0` to `0x600` |
| `GspFwWprMeta` | — | unchanged |
| `NV_VGPU_MSG_RESULT_NO_MEMORY` | — | added |
| Firmware files | `nvidia/580.178.04/gsp_{tu10x,ga10x}.bin` | `nvidia/595.99.02/gsp_{tu10x,ga10x}.bin`; `nv-firmware.h` maps the GB20X family to `gsp_ga10x.bin` |

## What a kernel driver can and cannot change on this board

Confirmed from source: on Blackwell, the clock, voltage and power policy run inside the signed
GSP firmware, and any kernel driver loads the same `gsp_ga10x.bin`. nvdriver's GV100 HBM2 and
P0 unlocks work by programming pre-GSP Volta clocks directly from the host, and that route does
not exist on GB202.

Still in the kernel driver's control:

- `SET_REGISTRY`. It is sent to every GPU, single or multi, and 595's `RmPackageRegistry` packs
  both global and per-device keys. Some keys, such as `RMDynBar1P2PEnable`, only matter with
  more than one GPU.
- BAR1 sizing, which is already 128 GiB on this host.
- Host-side IRQ/RPC paths.

Not measured: how much host-side changes could gain on GB202. Treat any number as speculation
until it is benchmarked.

## Stock-driver tuning on this host

`contrib/rtx-pro-6000-ws/tune-stock.sh` uses only documented `nvidia-smi` controls. It targets
the GPU by UUID and validates every input before changing anything. Before each change it
saves the setting's value and records that the change is in progress, so an interrupted run
can still be reverted. Runs are serialised with `flock`, and the boot unit is per GPU
(`rtx-pro-6000-tune-<UUID>.service`). `revert` restores only what was changed, to the value
each setting had right before the script first changed it. When this study ran, the board was capped at **300 W of its
600 W TGP**, `SW Power Cap` was the active clock-event reason, and SM clocks sat at
1.5–1.8 GHz against a 3.09 GHz maximum. The 300 W cap came from the miner running on the card
(`bzminer ... --oc-power-limit 300`), which sets it at startup. Starting the miner again
re-applies 300 W over any limit set with `tune-stock.sh`.

## Roadmap for an actual GB202 bring-up (offline first)

1. ~~Fix `GspSetSystemInfo` against the 580 header, with a byte-exact test against C-built
   images.~~ Done (status item 5).
2. ~~Pass the selected ABI through `execute_gsp_boot` instead of hard-coding R580.~~ Done
   (status item 3).
3. Add `GspAbiVersion::R595` and `GspFwRelease::V595_99_02`: legacy framing, the 595 event table,
   the 0x40 `MESSAGE_QUEUE_INIT_ARGUMENTS` and 0x88 `GSP_ARGUMENTS_CACHED` boot arguments,
   the 0x3b0 `GspSystemInfo`, the 0x638 `GspStaticConfigInfo` offsets, and
   `driver_version=595.99.02`.
4. Add GB20x boot ucode and port the FSP Chain-of-Trust boot (GH100 base plus GB100/GB202
   overrides), with mock-BAR0 tests in the style of `tools/mock_gv100_diff.py`.
5. Wire the real `GspSystemInfo` and `SET_REGISTRY` payloads into `execute_gsp_boot_with_abi`.
6. Run live tests only where a GB202 failure cannot take the host's console or management
   access with it. That means an independent management path (serial, BMC or SSH from another
   machine) and, preferably, a VFIO guest, following the safety rules in `AGENTS.md`.
