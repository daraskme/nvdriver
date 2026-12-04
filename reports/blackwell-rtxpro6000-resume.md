# RTX PRO 6000 Blackwell work — paused for the `iommu=pt` reboot (2026-12-02)

## Status 2026-12-04 — VM validation unblocked

- `target/vm/vmlinuz` supplied by the operator (verified: size, sha256, build string = running
  kernel). Guest boots with `kho=off`; `guest`, `guest_iommu`, `result_gate` pass. Gate 28/29
  (`test_native_compute` waits for an open-gpu-doc checkout).
- GB202 preflight: only the gate-enabled build is missing, by design. The hardware attempt
  needs its own approval (user + Muse, desktop handoff).

## Status 2026-12-03 ~22:00 local — Codex round 6 addressed

- Boot claim + separate recovery latch (checked before the firmware request), GFW/fuse/CC
  admission before bus mastering, BME readback, validity checks on fuse/FB/CPUCTL, final
  drain in reply waits, single clock-boost cleanup point, stricter VM tooling.
- First hardware attempt: `python3 tools/blackwell/vfio_gb202_plan.py` (read-only) must say
  READY apart from the gate; then build with `R595_GB20X_FSP_BOOT_ENABLED = true` only for
  the approved session and follow its printed steps.

## Status 2026-12-03 ~21:00 local — Codex rounds 4–5 addressed, round 6 running

- Fixed since round 3: bus mastering before COT; never free after a possible COT without a
  valid halt (park + recovery latch, -EBUSY on re-open); PRI/all-ones reads never count as
  halted; HW CC-mode and debug-fuse refusal; clock-boost query/enable/disable incl. failures;
  WPR2 check at stock position; paged queue fallback (+ DMA slots 256); CONTINUATION_RECORD
  with stock sequence accounting; wall-clock deadlines for INIT_DONE / unload; notify page;
  stock BAR enumeration + PRAMIN fallback.
- Gate (no `live`): 24/29 pass. Remaining 5 need the operator: target/vm/vmlinuz (root-only
  /boot image: `sudo cat /boot/vmlinuz-$(uname -r) > target/vm/vmlinuz`) for the 4 VM steps,
  and an open-gpu-doc checkout (`NV_OPEN_GPU_DOC`) for native_compute.
- `R595_GB20X_FSP_BOOT_ENABLED` is still **false**. Opening it needs a VFIO guest session
  approved by the user and Muse (the GPU drives the desktop).

## Status 2026-12-03 ~19:00 local — R595 GB202 boot path wired (gate off)

- Core: GB202 GspRmBoot + GSP-FMC images from 595 bindata (`tools/extract_bindata_595.py`,
  `licenses/gsp-gb202-bindata-mit.txt`); `gsp_boot_gb20x` (FSP COT start, pre-boot GFW/WPR2
  checks, lockdown/FMC/RISC-V confirm); `gsp_sysinfo_595` (0x3b0-byte `GspSystemInfo`, byte
  compare vs C in `tools/oracle_gsp_595.py`); `gsp_registry_595` (stock `nv_parms` table);
  `unload_gsp_rm_r595`; R595 WPR meta uses self-init PMU 0x1920000 + aligned signature size.
- Kernel: `boot_gsp_rm_r595` stages FMC/params, builds payloads from `nv_rs_pci_host_info`,
  runs the FSP start, init RPCs, INIT_DONE and the unload. **Off** behind
  `R595_GB20X_FSP_BOOT_ENABLED = false`; module checks pass with it on and off.
- Codex round 3: blockers C1–C3 and C4, C6, C9, C10, C14, C15 fixed; C5, C7, C8, C16 partly;
  open: elapsed-time deadlines, timer offset, effective registry, #15 queue allocation, B4,
  GB10B-family FRTS size, gpuInstance. Table: `reports/blackwell-rtxpro6000-codex-reviews.md`.
- Codex round 4 (verification of those fixes) running; raw output goes to
  `reports/codex-review-r595-round4.md`.
- Tooling note: start `codex exec` with `< /dev/null` when backgrounded, or it waits on stdin.

## Status 2026-12-02 ~13:30 UTC

Rebooted with `iommu=pt` (verified: cmdline, group type `identity`, "Default domain
type: Passthrough", clean previous shutdown, no new crash dump). **The rerun is waiting for
Muse's signal** — the GPU is in use by comfy-cuda magi2 (~49 GB); the rerun script's idle
check would refuse to start anyway.

## Status 2026-12-03 21:43 UTC

- After the operator's reboot the PCIe link trains to Gen5 x16 under load; pinned
  H2D 30–39 GB/s, D2H 29–46 GB/s (was 3.5 on the Gen1 boot). See the end of
  `reports/blackwell-rtxpro6000-pcie-gen1-finding.md`. Check link speed under load after
  every boot (`bash tools/blackwell/link_watch.sh 15`, needs a Muse window).
- Not yet re-run on this boot: `llm_driver_bench` / Hy-MT3 (model-load time should drop).

## Status 2026-12-03 (before the operator's second reboot)

- Measurements done in Muse's windows: idle rerun, link watch, 1 MiB–4 GiB sweep →
  root cause of slow H2D: **PCIe link held at Gen1 x16 by the root port's LnkCtl2 target
  (2.5 GT/s)**, likely set by firmware at POST. Details, options A/B/C, and the post-boot
  read-only checks: `reports/blackwell-rtxpro6000-pcie-gen1-finding.md`.
- On resume (`--continue`): run the read-only post-boot checks in that file and report the
  link speed; ask Muse for a window before any GPU measurement; nothing is to be written to
  PCI config / `cooling_device*/cur_state` without an explicit go.
- Phase 1 (offline) continues after that: LibOS init args + msgq transport (see below).

## Why paused

Decision (user / GPU scheduler "Muse"): add `iommu=pt` to the kernel command line and
reboot once, to test whether host-IOMMU translation is what limits CPU↔GPU DMA
(baseline: pinned H2D 8.3 GB/s on Gen5 x16, 1 GiB pin 1.4 s). **The reboot is done by
the operator on Muse's signal. Agents must not reboot or edit the boot config.**

Caveat found while preparing the rerun: the earlier contended `--quick` run on the same
IOMMU setting measured H2D 16.2 GB/s and a 216 ms pin, so host-DMA numbers vary ~2×
run to run (host memory state, e.g. 77 GB page cache at baseline, is a candidate).
IOMMU is the leading hypothesis, not a proven cause; the rerun takes 3 runs and medians.

## State at pause

- Phase 0 done: environment, gaps and baseline in `reports/blackwell-rtxpro6000-phase0.md`;
  baselines `reports/blackwell-rtxpro6000-{bench,hymt3}-stock595-baseline.json`.
- Phase 1 (offline R595 / FSP / GSP-reset work) — progress 2026-12-02 (after the reboot):
  - Done: `GspAbiVersion::R595` (`gsp_abi=595`, firmware `nvidia/595.99.02/`, legacy
    framing shared with R580, `NUM_FUNCTIONS_595 = 229`, `NUM_EVENTS_595 = 0x102a`);
    `src/nvidia/src/gpu/gsp_queues.rs` (shared queue layout + page table, command-queue
    `msgqTxHeader`, 595 `GSP_ARGUMENTS_CACHED`/`RMARGS`), **not wired into boot yet**.
  - Oracle `tools/oracle_gsp_595.py` → `reports/oracle-gsp-595.json`: 56/56 constants
    plus 4/4 byte-for-byte queue/RMARGS checks against 595's own C (`msgq.c`,
    `_getMsgQueueParams`). Offline gate: fmt, clippy, 950/950 tests, `make modules`
    (10/10, largest stack 1000).
  - Real 595 containers parse under R595 only:
    `NV_RS_GSP_CONTAINER=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin cargo test -p nv-rs-core --lib -- real_container --nocapture`.
  - Done 2026-12-03 (offline, not wired into boot yet):
    `gsp_boot_args.rs` — LibOS init-arg page (LibOS3/GB202: `LOGINIT`, `LOGINTR`, `LOGRM`,
    `LOGMNOC`, `LOGDBG`, `LOGROOT`, `LOGRMON`, `RMARGS`; LibOS2: `LOGINIT`, `LOGRM`, `RMARGS`),
    log-buffer self-address word, `RMARGS` = 0x1000;
    `gsp_msgq.rs` — `msgq.c` ported function by function (`MsgqEndpoint`) + the GSP element
    layer (`GspRpcQueue::send/receive` = `GspMsgQueueSendCommand/ReceiveStatus`, non-CC).
    Doorbell after send is `NV_PGSP_QUEUE_HEAD(0) = 0` (the old `RingIndices` path writes
    the write pointer there and has no msgq headers — it does not match 595).
    Oracle now also: both LibOS pages byte-identical to 595's own tables/encoder, and a
    484-step CPU<->GSP exchange (120 msgs, 1–4 elements, ring wraparound, BUSY path) whose
    per-step whole-block FNV chain matches 595's compiled `msgq.c` exactly. Mutations are
    caught (failing, not hanging). Gate: 959/959 tests, `make modules` 10/10, stack 1000.
  - Done 2026-12-03: **R595 boot protocol in core, kernel gated off** (offline only):
    - `gsp_boot_r595.rs`: `prepare_r595_boot_memory` (page table, cmdq `msgqTxCreate`,
      RMARGS incl. state-monitor page, LibOS page); `execute_gsp_boot_r595` =
      `R595Bootstrap::start` -> `GSP_SET_SYSTEM_INFO` + `SET_REGISTRY` (async, RPC sequence 0,
      doorbell `QUEUE_HEAD(0)=0`) -> `confirm_running` -> link status queue (4 s) ->
      `GSP_INIT_DONE` with sequence 0 (D3Hot captured; lockdown notices tracked; 595 has no
      CPU sequencer; `LOAD_EXEC_*` events fail closed). `usable_fb_size_595`,
      `fw_heap_sizes_595` (GB202 96 GiB: heap 141 MiB, non-WPR 3 MiB) used by R595 WPR prep.
    - LibOS 3 init args: 7 task logs + `LOGKRNL` + `RMARGS` (index 8); LibOS 2: 2 + RMARGS.
    - kernel `gsp_bringup.rs`: `gsp_abi=595` is refused with -EOPNOTSUPP before the firmware
      request for every chip (`r595_bootstrap_available` = false: no Booter Load, no FSP, no
      real `GspSystemInfo`/registry payloads yet). The allocation/teardown code behind the
      gate builds (8 log buffers, state-monitor page, `Option`s initialised via raw
      pointers) but has never run.
    - Codex (`gpt-6.2-astra`, read-only) reviews: round 1 20 findings, round 2 15 new;
      fixes applied per `reports/blackwell-rtxpro6000-codex-reviews.md`.
    - Found, not changed: the existing kernel boot calls `gsp_transport::execute_gsp_boot`,
      which hard-codes `GspAbiVersion::R580`, so `gsp_abi=620` boots were framed as R580.
  - Done 2026-12-03: **FSP channel + boot-command structures** (`gsp_fsp.rs`, offline):
    EMEM channel-RM packet send/read (GH100 HAL, as bound for GB202 with MNOC off),
    MCTP/NVDM headers, multi-packet `kfspSendMessage`, `kfspReadMessage` + command-response
    error mapping, `kfspWaitForSecureBoot_GB202` (`NV_THERM_I2CS_SCRATCH` is 0xad00bc on
    GB202, not GH100's 0x200bc), GSP target-mask check, `NVDM_PAYLOAD_COT` (v2, 860 B,
    sig 96 / pkey 97 on GB20x), `GSP_FMC_BOOT_PARAMS` (0x58 B). Oracle: 595's own
    `kfspSendMessage`/`kfspReadMessage` + 20 GH100 HAL functions cut from the source run
    against the same simulated EMEM device; register traces match exactly (COT 243 ops,
    2,500 B split message 673 ops); COT and FMC-params bytes match.
  - Next, in order: (1) FRTS: sysmem buffer + `NV_PBUS_ZB_SW_FRTS_INSECURE_*` (GB100 HAL)
    and the vidmem offset (`memmgrGetFBEndReserveSizeEstimate` + PMU reserve + WPR end
    margin); (2) GB202 FMC / GSP-RM-boot ucode extraction from 595 bindata
    (`kgspGetBinArchiveGspRmFmcGfwProdSigned_GB202`, `..GspRmBoot_GB202`) + licence;
    (3) kernel `R595Bootstrap` for GB20x: secure-boot wait, COT send, target-mask wait,
    lockdown / FMC-error checks; GH100/GB `kgspResetHw`; (4) real `GspSystemInfo` /
    registry payloads (+ `CONTINUATION_RECORD`); (5) R595 live RPC session; (6) 595
    userspace ABI deltas.
  Findings are in `phase0.md` §3. Reference trees: `~/src/open-gpu-kernel-modules-580.178.04`,
  `~/src/open-gpu-kernel-modules-595.99.02` (shallow clones of the public tags).
- Uncommitted changes in the tree (nothing committed): `HANDOFF.md` pointer,
  `tools/check_kernel_module.py` + `tools/validate_all.sh` (`LC_ALL=C` fix),
  `tools/blackwell/*`, `reports/blackwell-rtxpro6000-*`, R595 work in
  `gsp_rpc.rs`/`gsp_image.rs`/`gsp_transport.rs`/`kernel/gsp_bringup.rs`/`rmapi_node.c`,
  new `gsp_queues.rs`, `gsp_boot_args.rs`, `gsp_msgq.rs` (+ `gsp_msgq/tests.rs`),
  `gsp_boot_r595.rs` (+ tests), `gsp_fsp.rs` (+ tests), R595 path in `kernel/gsp_bringup.rs`,
  `tools/oracle_gsp_595.py`, `reports/oracle-gsp-595.json`, `tools/blackwell/{h2d_sweep.c,gpu_busy.c,link_watch.sh}`.
- Benchmark binary: `target/blackwell/llm_driver_bench` + `llm_kernels.ptx` (rebuilt by the
  rerun script if missing; `CUDA_HOME=/mnt/6tb/Hy-MT3/toolchain/nvidia/cu13`).
- No module was loaded, swapped or rebound at any point; stock `nvidia` 595.99.02 is untouched.

## Operator steps (for reference; not run by the agent)

```sh
sudo sed -i 's/^GRUB_CMDLINE_LINUX_DEFAULT="\(.*\)"/GRUB_CMDLINE_LINUX_DEFAULT="\1 iommu=pt"/' /etc/default/grub
sudo update-grub
# reboot on Muse's signal
```
VFIO still works with `iommu=pt` (only host-owned devices get identity mappings).

## Resume after the reboot

1. Confirm: `grep -w iommu=pt /proc/cmdline` and
   `cat /sys/bus/pci/devices/0000:01:00.0/iommu_group/type` → `identity`.
   If the machine came back unexpectedly (crash rather than planned reboot), check
   `journalctl -b -1 -k | tail` and `/var/crash` first and record it in `HANDOFF.md`.
2. Get a measurement window from Muse (about 10 minutes; GPU idle).
3. Run: `bash tools/blackwell/rerun_after_iommu_pt.sh`
   - preflight: cmdline, IOMMU group type, taint, no `D`-state nvidia tasks,
     GPU idle (≤10 % util, ≤4 GiB used; `FORCE=1` overrides), port 8791 free
   - 3× `llm_driver_bench` → `-iommu-pt-run{1,2,3}.json`, per-metric median → `-iommu-pt.json`
   - warms the page cache with the 30 GB INT8 pack (baseline load was from page cache),
     starts `hy-server` on 8791 (ctx 16384, 1 slot), runs `tools/blackwell/hymt3_bench.py`,
     stops the server by PID
   - writes `reports/blackwell-rtxpro6000-iommu-pt-comparison.md` (before/after table)
4. Report results; update `phase0.md` §4 "Host DMA finding" with the verdict.
5. Then resume phase 1 (offline): `GspAbiVersion::R595` + `tools/oracle_gsp_595.py`,
   FSP COT boot path, GH100/GB `kgspResetHw`, 595 userspace ABI deltas.
