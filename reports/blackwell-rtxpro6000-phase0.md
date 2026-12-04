# RTX PRO 6000 Blackwell (GB202) — phase 0: environment, gaps, plan

Written 2026-12-02. Goal set by the user: **faster generative-AI / LLM inference** on
this workstation's RTX PRO 6000 Blackwell Workstation Edition, with `nvidia_rs.ko`.

## 1. Machine (not geodd03)

| | |
|---|---|
| Host | `darask-N7-Z690`, i9-12900KS, 123 GiB RAM, kernel `7.0.0-44-generic` |
| GPU | RTX PRO 6000 Blackwell WS `10de:2bb1`, GB202 (`PMC_BOOT_42` arch `0x1b`), 188 SMs, cc 12.0, 96 GB GDDR7, VBIOS `98.02.81.00.07`, `0000:01:00.0` (+ HDA `.1`, IOMMU group 15) |
| Stock driver | NVIDIA **595.99.02** open kernel modules (CUDA driver API 13020), drives the Wayland desktop |
| Firmware | `/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin` (`.fwversion "595.99.02"`, `.fwsignature_gb20x`, `_cc_gb20x`, `_gb20y`) |
| Link | PCIe Gen5 x16 under load (Gen1 at P8 idle); BAR1 = 128 GiB (ReBAR on) |
| Safety | `panic_on_oops=1` but `kernel.panic=0` (an oops halts, no auto reboot); no IPMI watchdog; no iGPU usable |

The geodd03 VFIO/watchdog workflow in `AGENTS.md` does not exist here. The only GPU is
the display GPU, so any bring-up of `nvidia_rs.ko` on it takes the desktop down.

## 2. Offline state of this tree

- `cargo test --workspace`: 944 passed, 0 failed.
- `make modules`: builds `nvidia_rs.ko` for 7.0.0-44; `check_kernel_module.py` 10/10
  once run under `LC_ALL=C` (it parsed localized `readelf` output; fixed in this change).
- `tools/validate_all.sh` ends with a `live` step that `insmod`s the module on the host:
  **do not run that step on this machine** without the user's go-ahead.

## 3. Blackwell gaps (why GB202 cannot boot today)

1. **Version.** `gsp_image.rs` accepts only `580.178.04`, `620.70.06`, `620.73.04`
   firmware. This host has only `595.99.02` firmware and 595 userspace (libcuda, NVML).
2. **595 is its own GSP ABI** (verified against the public `open-gpu-kernel-modules`
   tags, checked out at `~/src/open-gpu-kernel-modules-{580.178.04,595.99.02}`):
   - Transport: legacy message queue like R580 — **no** MCTP/NVDM (`mctp_format.h`,
     `nvdm_format.h`, `gmcapi_base.h` absent). So R595 builds on R580, not R620.
   - `MESSAGE_QUEUE_INIT_ARGUMENTS` gained `queueElementHdrSize`/`SizeMin`/`SizeMax`/
     `queueHeaderAlign`/`queueElementAlign`; `GSP_ARGUMENTS_CACHED` gained
     `rmStateMonitorBufferArgs`; queue element sizes are now runtime values.
   - RPC enums: `NUM_FUNCTIONS = 229` (R580 228, R620 233); events up to
     `PMU_HALTED 0x1029`, `NUM_EVENTS = 0x102a` (R580 `0x1024`, R620 `0x102e`).
   - `GspFwWprMeta`: unchanged from R580 (0-line diff).
   - `g_sdk-structures.h` 191 diff lines, `gsp_static_config.h` 21; 101 files differ
     under `src/common/sdk/nvidia/inc` (ctrl/class params seen by libcuda).
   - Escapes: `NV_ESC_RM_CONFIG_{GET,SET}{,_EX}` (0x32/0x33/0x37/0x38) removed.
3. **FSP boot is missing.** GH100/GB10x/GB20x boot GSP-FMC only after the CPU sends the
   COT boot commands to FSP over its EMEM queue (MCTP/NVDM `kfspPrepareBootCommands_GH100`
   → `kfspSendBootCommands_GH100`, GB202 HAL in `fsp/arch/blackwell/kern_fsp_gb202.c`).
   `nvdriver` programs the BCR FMC registers but has no FSP command path, so
   `kgspBootstrap_GH100`'s sequence is incomplete for GB202.
   Checked 2026-12-02 against 595.99.02 `kgspBootstrap_GH100`: on production GB202 (FSP
   present, `PDB_PROP_KFSP_DISABLE_GSPFMC` clear) GSP-FMC is started **by FSP**
   (`kfspSendBootCommands_HAL`); direct BCR programming (`_kgspBootstrapGspFmc_GH100`,
   what `bootstrap_riscv_os_early` models) is only the no-FSP fallback. Then the driver
   waits on `kfspWaitForGspTargetMaskReleased_HAL`.
4. **GSP boot arguments are missing (all GSP arches, not only Blackwell).**
   - `gsp_transport.rs` passes `libos_args_dma: cfg.wpr_meta_dma`, and the GH100/GB
     path writes the WPR-meta address to `MAILBOX0/1`. In 595, `MAILBOX0/1` carry the
     `GSP_FMC_BOOT_PARAMS` buffer (`pGspFmcArgumentsDescriptor`), whose
     `bootGspRmParams.gspRmDescOffset` points at `GspFwWprMeta` and
     `gspRmParams.bootArgsOffset` at the LibOS init-argument array.
   - No LibOS init-argument array (`LOGINIT`/`LOGINTR`/`LOGRM`/`RMARGS`), no
     `GSP_ARGUMENTS_CACHED` (`RMARGS`), and no message-queue shared-memory region
     (page table + queue headers that `MESSAGE_QUEUE_INIT_ARGUMENTS` describes) are
     built anywhere, so GSP-RM could not find its command/status queues.
5. **GSP reset on GH100/GB is not implemented** (`stop_gsp_engine` in
   `kernel/gsp_bringup.rs` returns `false` for these families), so a failed boot
   cannot be torn down cleanly.
6. Nothing Blackwell has run on silicon (`docs/PARITY_AND_UNLOCKS.md`).

## 4. Benchmark tool

`tools/blackwell/llm_driver_bench.c` (+ `llm_kernels.cu`, `build.sh`): Driver-API-only
microbenchmark of the paths the kernel driver controls during LLM inference — context
start, launch/sync round trip per scheduling mode (blocking sync = interrupt path),
eager launch cost, 64-kernel graph replay (decode step), event sync, large
alloc/free, pinned/pageable/registered H2D/D2H (weight load, KV offload), VMM 2 MiB
map growth (paged KV cache), VRAM D2D and streaming-read bandwidth. It needs only
`cuda.h` + `libcuda`, so the same binary runs on stock and on `nvidia_rs.ko` in a guest.

```sh
CUDA_HOME=/mnt/6tb/Hy-MT3/toolchain/nvidia/cu13 sh tools/blackwell/build.sh
timeout 300 target/blackwell/llm_driver_bench target/blackwell/llm_kernels.ptx
```

A first `--quick` run overlapped another job (100 % / 41 GB) and is kept only as a
smoke test (`reports/blackwell-rtxpro6000-bench-quick-contended.json`).

### Stock 595.99.02 baseline (2026-12-02 02:08–02:12 UTC, idle GPU)

`reports/blackwell-rtxpro6000-bench-stock595-baseline.json`:

| Path | Stock 595 |
|---|---|
| launch+sync round trip, spin / yield / blocking-sync (median, p99 µs) | 5.11 / 6.49 · 5.35 / 9.39 · **9.12 / 44.27** |
| eager launch, CPU cost per kernel | 3.02 µs |
| 64-kernel graph: instantiate / replay+sync (median, p99) | 479 µs / 29.0 µs, 69.0 µs |
| launch + event sync | 5.11 µs |
| `cuMemAlloc` 1 GiB / `cuMemFree` 1 GiB / alloc 4 GiB | 1.81 ms / 0.75 ms / 4.57 ms |
| VMM create+map+access / unmap+release per 2 MiB | 46.5 µs / 53.0 µs |
| pinned alloc 1 GiB / host register 1 GiB | **1,433 ms / 416 ms** |
| H2D pinned / D2H pinned / H2D pageable / H2D registered | **8.33 / 7.95 / 3.95 / 7.92 GB/s** |
| VRAM D2D copy / streaming read | 1,441 / 1,615 GB/s |

`reports/blackwell-rtxpro6000-hymt3-stock595-baseline.json` (Hy-MT3-30B-A3B INT8, 1 slot):

| | Stock 595 |
|---|---|
| weight load 30.4 GB (page cache) | 11.2 s (2.7 GB/s); 11.9 s process start → healthy |
| decode, 56-token prompt | 311.2 tok/s |
| decode, 1,850-token prompt | 267.1 tok/s |
| prefill, 1,858 / 7,378 tokens (no prefix cache) | 22,300 / 19,550 tok/s |

Runs were reproducible to ±0.1 % (3 reps each).

**Host DMA finding.** PCIe trains to Gen5 x16, yet pinned H2D/D2H reach only ~8 GB/s
and pinning 1 GiB takes 1.4 s. The host IOMMU is in translated mode
(`iommu: Default domain type: Translated`, group type `DMA-FQ`), so every GPU DMA is
translated through 4 KiB IOMMU mappings and every pin builds them. Leading hypothesis,
not proven: the earlier contended `--quick` run on the same setting got 16.2 GB/s and a
216 ms pin, so these metrics vary ~2× between runs (host memory state is another
candidate). Tested 2026-12-02 after an `iommu=pt` reboot
(`reports/blackwell-rtxpro6000-iommu-pt-comparison.md`): pinning got ~3.5–4.6× cheaper,
but pinned H2D/D2H stayed ~7 GB/s, so the IOMMU is not the bandwidth limit; the cause is
still open (that run was GPU-contended). **Root cause found 2026-12-02 21:00 UTC: the PCIe
link is stuck at Gen1 x16** (2.5 GT/s, ~3.5 GB/s) even at P1 / 100 % load —
`reports/blackwell-rtxpro6000-pcie-gen1-finding.md`.
This also bounds model-load time (2.7 GB/s here) for any driver, stock or `nvidia_rs`.

## 5. Plan

- **Target ABI: 595.99.02** (`gsp_abi=595`, `driver_version=595.99.02`) — matches the
  installed firmware and userspace; no other stack to install. The parity reference
  for this card becomes stock 595.99.02 on the same card.
- **Bring-up: VFIO guest with the host headless over SSH.** No iGPU, so the desktop is
  down for every hardware session either way; a guest keeps an `nvidia_rs` oops or GSP
  hang inside the VM. Each hardware session needs the user's explicit yes at the time
  (unbinding `nvidia`, `vfio-pci` bind, and rebinding stock afterwards). Before the
  first one: set `kernel.panic` to a non-zero value and add `intel_iommu=on` (user's call).

Phase 0 (no module changes on the host)
1. Real baseline on stock 595 in an idle window the user picks: full
   `llm_driver_bench`, plus end-to-end decode/prefill tok/s with an LLM engine already on
   the machine (Hy-MT3 server, torch cu130 venv).
2. Explain the 16 GB/s pinned H2D (link state under transfer, IOMMU, NUMA/pinning).

Phase 1 (offline)
1. `GspAbiVersion::R595`: 595 firmware release, init-args/queue layout, RPC/event
   enums, static-config and sdk-structure deltas; header oracle `tools/oracle_gsp_595.py`
   compiled against the 595.99.02 tag (same method as `oracle_gsp_620.py`).
2. FSP COT boot-command path and GH100/GB `kgspResetHw` / teardown.
3. 595 userspace ABI: escape changes and the ctrl/class param deltas libcuda 595 uses;
   capture them from stock with userspace-only tracing (no kernel tracing of stock).
4. Guest-side QEMU tests for all of the above before any silicon.

Phase 2 (silicon, VFIO guest, user-approved sessions only)
1. GSP boot → `nvidia-smi` → CUDA hello → `llm_driver_bench` → LLM engine, each
   compared with stock 595 on the same card.

Phase 3 (inference optimization, measured against the stock baseline)
- Sync latency: interrupt → waiter wake-up path (blocking-sync round trip).
- GSP RPC round-trip cost on alloc/map/control paths (memalloc, VMM map, graph instantiate).
- Large-page mappings for weights/KV (2 MiB; GB20x MMU v3 larger pages), fewer TLB misses.
- Weight load: pinned/registered H2D, `cuMemHostRegister` cost, BAR1 write-combining.
- UVM fault batching for managed/offloaded weights.
GPU clocks stay under GSP control; no clock or voltage overrides on this card.
