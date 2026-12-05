# Codex adversarial reviews of the R595 GSP work

Reviewer: Codex CLI 0.171, model `gpt-6.2-astra`, `codex exec -s read-only` (no GPU access).
Raw outputs: `reports/codex-review-r595-round1.md`, `reports/codex-review-r595-round2.md`,
`reports/codex-review-r595-round3.md`.
Every finding was checked against `~/src/open-gpu-kernel-modules-595.99.02` before acting.

## Round 1 (20 findings) → state after round 2 fixes

| # | Finding | Resolution |
|---|---|---|
| 1 | No Booter Load; doorbell before GSP runs | `R595Bootstrap` trait; kernel refuses R595 for all chips until a real start exists |
| 2 | Sequencer executed / LOAD_EXEC ignored | 0x1002 not executed (595 has no CPU sequencer); LOAD_EXEC fail closed |
| 3 | FB size decode | `usable_fb_size_595` per `kmemsysReadUsableFbSize_GP102/_GA102` |
| 4 | Fabricated init payloads | payloads caller-supplied; kernel gated until real ones exist |
| 5 | Untrusted `elemCount` | must equal ceil((0x30+len)/4 KiB); refused without consuming |
| 6 | Teardown | reset only if registers touched; failed stop → -EIO, buffers kept |
| 7 | link_watch reopens after timeout | stops on smi timeout; preflight taint/D-state; no sample after failed workload |
| 8 | LOGKRNL missing | added (LibOS 3), RMARGS at index 8; oracle C updated |
| 9 | RPC vs element sequence | boot RPCs sequence 0; INIT_DONE must be sequence 0 |
| 10 | Peer header can aim pointers into data | extra bounds; commit after pointer write |
| 11 | No fence before readPtr publish | `fence()` before publish and per link attempt (ARM64 whole-block sync remains) |
| 12 | Timeouts | send 1 s × slots; link 4 s; INIT_DONE budget counts idle polls (no health check) |
| 13 | Log buffer leak on header write | owned by workspace first |
| 14 | Zeroed `Option<DmaBuffer>` is `Some` | raw-pointer `None` init; `GspRpcQueue` all-zero-valid |
| 15 | 516 KiB contiguous DMA32 queue | **open** |
| 16 | Oracle too weak | BUSY path asserted, stale duplicates injected; non-swap path open |
| 17 | Benchmark labelling | dies on non-identity IOMMU / non-595 driver; pipefail; null-safe compare |
| 18 | RMARGS gpuInstance / state monitor | state-monitor page added; gpuInstance 0 (single GPU) **open** |
| 19 | NOCAT misdecode | not decoded on R595 |
| 20 | Y-family signatures | gb10y / gb20y; old test expecting gb20x for GB20B corrected |

## Round 2 new findings → resolution

| # | Finding | Resolution |
|---|---|---|
| B1 | WPR heap 105 vs 141 MiB, non-WPR 1 vs 3 MiB (GB202) | `fw_heap_sizes_595` used for R595 WPR prep |
| B2 | link_watch opens before health check | taint / D-state preflight |
| B3 | Refusal after 72 MB firmware request | refused before the request |
| B4 | Large SET_REGISTRY needs CONTINUATION_RECORD | **open** (with real registry payload) |
| B5 | INIT_DONE body (bIsD3Hot) dropped | captured; header-only INIT_DONE rejected |
| B6 | LOCKDOWN / PFM events dropped | lockdown tracked; PFM counted (handler **open**) |
| B7 | GB20C family / WPR override | GB2xx impl >= 0xb is gb20y; GB10B WPR override for GB10B/GB20B/GB20C |
| B8 | Rubin accepted with 595 firmware | refused for R595 |
| B9 | Non-default queue sizes leave a page unmapped | such layouts refused |
| B10 | Rerun truncates results; contended provenance | temp file + mv; `merged_from` fixed |
| B11 | HY_WEIGHTS could switch to BF16 | pinned to int8 |
| B12 | Empty `--load-s` | omitted when absent |
| B13 | `tx_create` commits before write | commit after write |
| B14 | C oracle can hang | loop bounds + subprocess timeouts |
| B15 | Handoff inaccurate | HANDOFF.md / resume.md updated |

## Round 3 (GB202 FSP boot, bindata, sysinfo/registry, unload) → resolution

Verdict: keep the GB202 VFIO gate closed (`R595_GB20X_FSP_BOOT_ENABLED = false`). Register
map, COT/FMC wire layout, WPR sizes for GB202 and the six bindata blobs + licence notice were
confirmed correct.

| # | Finding | Checked against 595 | Resolution |
|---|---|---|---|
| C1 | Sysmem FRTS published although `PF_KERNEL_ONLY` disables it | `g_kern_fsp_nvoc.c` property HAL: `DISABLE_FRTS_SYSMEM` for VF \| PF_KERNEL_ONLY | **fixed**: no allocation, no `0x14f4..0x14fc` writes, COT sysmem fields 0; test asserts it |
| C2 | FB size read before the GFW-boot wait | `kgspInitRm` → `kgspWaitForGfwBootOk_GH100` → `kfspWaitForSecureBoot_GB202` before `_kgspBootGspRm` | **fixed**: `gb20x_pre_boot_checks` runs before `usable_fb_size_595`; `tmrSetCurrentTime` still not reproduced |
| C3 | Live WPR2 not rejected | `_kgspBootGspRm` + `kgspIsWpr2Up_GB100` (`0x88a828` bits 31:4), no preinit WPR on GB202 | **fixed**: `INVALID_STATE` before any write; tested |
| C4 | Clock-boost CAPS query missing | `kgspInitRm` → `kfspCheckForClockBoostCapability_GB100` (CAPS_QUERY 0x16 / sub 0x20); enable in `kfspPrepareBootCommands_GH100`; disable in FSP state destroy | **fixed**: query after GFW wait, `bClockBoostSupported` (0x390) published, enable before COT (failure fails start), disable after unload; tested |
| C5 | Poll counts instead of elapsed-time deadlines; no final predicate check | `gpuTimeoutCondWait` | **partly fixed**: final check at expiry on secure-boot, can-send, target-mask, lockdown. Counts of ≥10 µs delays give timeouts no shorter than stock; elapsed-time deadlines still open |
| C6 | Failure diagnostics / reset-needed state discarded | `kfspDumpDebugState_GB100`, `kgspFmcReportErrorCode_GH100` | **fixed**: `Gb20xDiag` (stage, status, FSP scratch, FMC error, MAILBOX0/1, HWCFG2, CPUCTL) captured read-only, emitted as notes `0x4753001x`; a started-but-failed boot keeps its buffers and returns -EIO (needs FLR, which VFIO does on release) |
| C7 | Firmware mode (debug fuse / CC) not resolved | `kgspIsDebugModeEnabled_GB100`: fuse 0x820000+0x74c bit 0 | **partly fixed**: debug-fused board refused before any write; CC is never enabled by this driver (`confidential_compute: false`), SPDM not needed |
| C8 | Sysinfo: notify surface, timer offset, BAR positions, effective registry | `nv_bar_index_to_os_bar_index` | BAR enumeration **fixed** (stock algorithm); notify surface **fixed** (one zeroed page, address published); timer offset / effective registry **open** |
| C9 | Unload: halt conflated with RPC status; event stream extends wait | `kgspUnloadRm`, `kgspTeardown_GH100` | **fixed**: `R595Unload { status, halted }`, DMA released on observed HALTED; every iteration counts |
| C10 | WPR preparer accepts caller bootloader size | `kgspPrepareBootBinaryImage` | **fixed** for R595: image required, size must equal the image; truncated fixture is now a rejection test |
| C11 | #15 contiguous 516 KiB DMA32 queue | `GspMsgQueuesInit` non-contiguous `pQueueMemDesc` | **fixed**: contiguous first, falls back to 129 single pages; PTEs from `prepare_r595_boot_memory_paged`, `DmaQueueMem` splits accesses at page boundaries, fence flushes every page |
| C12 | B4 CONTINUATION_RECORD | `_issueRpcLarge`: first record + `CONTINUATION_RECORD` (71), `pRpc->sequence++` per record | **fixed** in the core (`send_rpc_large_r595`, tested with a 70 000-byte table); `next_rpc_sequence` feeds the unload RPC. Kernel staging is still 2 KiB (the table is the fixed stock default) |
| C13 | FRTS size for GB10B/GB20B/GB20C should be 0 | `kgspGetFrtsSize_b2b553` (0) on GA100/GB10B/GB20B/GB20C | **fixed** for R595 (unreachable until those chips have an R595 bootloader) |
| C14 | FMC error scratch cleared twice | `kfspResetGspFmcErrorCode` binds to no-op `_d44104` | **fixed**: one write, tested |
| C15 | FMC allocation not page-rounded; COT accepts short keys | — | **fixed**: `align_up(4 KiB)`; 48/96/97-byte check before any access |
| C16 | #16 non-swap oracle path | `msgq.c` two-endpoint `SWAP_RX` rule | **partly fixed**: oracle now runs all four flag combinations (distinct chains, all equal to 595 `msgq.c`); the C side's high-level send/receive are still transcriptions of `GspMsgQueueSendCommand`/`ReceiveStatus` |
| C17 | #18 gpuInstance | — | **open** (single GPU) |

## Round 4 (verification of round-3 fixes) → resolution

Raw: `reports/codex-review-r595-round4.md`. Verified fixed by Codex: C1, C3, C10 (kernel path),
C14, C15 (start path). New findings:

| # | Finding | Resolution |
|---|---|---|
| D1 | Cold first open never enables PCI bus mastering before COT | **fixed**: `nv_rs_pci_bus_master(pci, true)` (stock `pci_set_master` in `nv_pci_probe`) before the boot |
| D2 | All-ones MMIO read counted as SUSPENDED/HALTED → DMA freed | **fixed**: `0xffffffff` never satisfies either predicate; test with a dead bus |
| D3 | Unconfirmed stop loses the only DMA owner | **fixed differently**: if COT was never sent, buffers are released (`cot_sent`); otherwise bus mastering is cleared first (the function can no longer DMA), then buffers are freed and -EIO returned; only if clearing fails are they kept |
| D4 | FSP clock-boost cleanup only on success | **fixed**: disable on every failed start/boot after the capability was reported |
| D5 | WPR2 checked before the CAPS query | **fixed**: `gb20x_check_wpr2_down` right before WPR population; all-ones refused |
| D6 | Unload returned the suspend result | **fixed**: RPC status, then halt status; `suspended` is diagnostic |
| D7 | Unload reply budget 4 s vs stock 6 s | **fixed**: 600 000 polls; INIT_DONE wait now spends budget on events too |
| D8 | BAR enumeration (empty / I/O BARs, absent IMEM) | **fixed**: `nv_pci_probe` algorithm; IMEM fallback BAR0 + 0x700000 (`gpumgrAttachGpu`) |
| D9 | State-monitor allocation should be non-fatal | **fixed**: failure → RMARGS (0, 0), as `kgspAllocRmStateMonitorBuffer` |

## Round 5 → resolution

Raw: `reports/codex-review-r595-round5.md`. Verified by Codex: D5, D6, D8, D9, C13 (dispatch), C1/C3/C10/C14.

| # | Finding | Resolution |
|---|---|---|
| E1 | Clearing bus mastering is not proof DMA drained; freeing afterwards is unsafe | **fixed**: after possible COT publication without a valid halt, master is cleared as containment only and the workspace + DMA context are **parked** per GPU (never freed) |
| E2 | A later open re-enables mastering before any check | **fixed**: `r595_recovery_required(gpu_id)` refuses (-EBUSY) before any allocation or master enable while memory is parked |
| E3 | PRI error `0xbadXXXXX` can satisfy HALTED | **fixed**: `valid_reg_read` (not all ones, not `0xbad`-prefixed) gates halt/suspend/WPR2/CC samples; tested with `0xbadf4110` |
| E4 | Paged fallback exhausts the 64-slot DMA context | **fixed**: `NV_RS_DMA_SLOTS` 256 (35 firmware runs + ~20 boot buffers + 129 pages) |
| E5 | Deadlines | **fixed** for INIT_DONE and unload reply: `Deadline` uses the host's monotonic clock (`R595Host::now_us`), 6 s = `defaultus * 1.5`; poll counts only without a clock. FSP waits still count 10 µs polls |
| E6 | Large-RPC sequence on failure | **fixed**: sequence reserved before each record is sent; VMIOP→NV status mapping on unload still raw (open, minor) |
| E7 | Paged fence cost | open (perf; correctness first) |
| E8 | initramfs builder accepts stale kernel / hides archive failures | **fixed**: kernel version checked with `file`, explicit override must be readable, each stage checked, `/dev/console` 5:1 verified in the archive |
| E9 | Old guest PASS survives a failed run; run as root | **fixed**: missing inputs write a failed result; running as root without the geodd wrapper is refused; verifier honours `$RUSTC` |
| D4 | Clock-boost disable skipped after a failed second GFW wait | **fixed**: disable whenever the capability was reported |
| C7 | Hardware CC mode | **fixed**: `gpuIsCCEnabledInHw_GB100` (0x590 bit 0) refused before any write |

## Round 6 → resolution

Raw: `reports/codex-review-r595-round6.md`. Verified by Codex: E3 (release decision), E4 (capacity),
E6 (sequence reservation), C7 (CC predicate).

| # | Finding | Resolution |
|---|---|---|
| F1 | Recovery lookup / park race across entry paths; `static mut` table unsynchronised | **fixed**: `R595BootClaim` (atomic) taken in `boot_gsp_rm` before the firmware request, with the recovery check, held until the boot returns; serialises all R595 boots and the parking table |
| F2 | Fifth park loses the latch; no PM guard; master helper without readback | **partly fixed**: latch is a separate 16-entry atomic table, overflow refuses every R595 boot; `nv_rs_pci_bus_master` reads PCI_COMMAND back (BME must match, all-ones = -EIO). PM-resume restore of BME is **open** (first attempt = one-shot disposable guest) |
| F3 | DMA publication vs reset-required coupled | **partly fixed**: secure-boot timeout latches recovery (stock marks reset-required) while unpublished staging is freed; `cot_sent` stays conservative (set before the send) |
| F4 | Invalid fuse / FB-size / CPUCTL samples accepted; fuse+CC checked after BME enable | **fixed**: `valid_reg_read` on all three; GFW/fuse/CC admission runs in its own lock scope before bus mastering is enabled |
| E5 | Deadline checked before receive | **fixed**: receive first, then deadline (final drain); events spend budget in both waits |
| D4 | Clock-boost cleanup skipped after CAPS on WPR2/FB/WPR failures | **fixed**: one cleanup point after the boot: disable whenever the capability was reported (success: after unload); failure noted (`0xdead0002`) |
| E8/E9 | Archive listing exit hidden; old PASS on early exits; `RUSTC=rustc` | **fixed**: listing written to a file and its exit checked; run_guest writes a failed record before anything else; `$RUSTC` resolved through PATH |
| F5 | VFIO launcher (geodd/Volta oriented) | **prepared**: `tools/blackwell/vfio_gb202_plan.py` — read-only preflight (whole IOMMU group 01:00.0+01:00.1, BAR sizes → 512 GiB hole64, `.ko.zst` guest modules, kernel image version, gate state, firmware digest) and the exact operator steps (`gsp_abi=595 runtime_engines=0 bringup=1..8`, one first-open, success = note `47530001 00000003`). It never binds or starts QEMU |

## Round 7 (scope: what must change before ONE first attempt) → resolution

Raw: `reports/codex-review-r595-round7.md`. Verified: F1 (claim), F4 (invalid samples), D4 (post-CAPS cleanup);
stage-3 note accepted as the success criterion.

| # | Must-fix before the attempt | Resolution |
|---|---|---|
| G1 | Plan omitted `pci_target` (probe refuses, no node) | **fixed**: guest init resolves the 10de:2bb1 BDF and passes `pci_target=<BDF> gsp_abi=595 runtime_engines=0 bringup=N` |
| G2 | One bounded first-open, exact scoring | **fixed**: `tools/blackwell/build_gb202_initramfs.sh` (module + firmware in the archive, vermagic checked) opens `/dev/nvidia-rs-<BDF>` once under `timeout 120`, verdict PASS only for `<BDF>: bringup note 47530001 00000003`; host-side `timeout 900` on QEMU, serial logged |
| G3 | READY without module/archive; group check too loose | **fixed**: group must be exactly {01:00.0 10de:2bb1, 01:00.1 10de:22e8}, BAR0 and FB BAR present, archive present and its module hash equal to the current `nvidia_rs.ko` |
| G4 | Final drain misses a reply queued behind an event | **fixed**: bounded final drain (≤64 records) after the deadline in both waits; tested with event + INIT_DONE and a one-poll budget |
| G5 | PCI mock reported BME set after clear | **fixed**: base command word 0x0002; fixture checks enable, clear, and -EIO on a stuck BME |
| G6 | Second secure-boot wait timeout not latched | **fixed**: `SecureBoot` diag stage latches recovery |
| G7 | Evidence binding of EDU guest runs to current inputs | **open**: needs `target/vm/vmlinuz` (operator) to produce current runs |

## Round 8 → resolution

Raw: `reports/codex-review-r595-round8.md`. Verified: G1 (PCI target → `boot_gsp_rm_r595` route), G6.

| # | Must-fix | Resolution |
|---|---|---|
| H1 | Gate-enabled binary not established | **fixed**: module carries `NV_RS_R595_GB20X_GATE=<0|1>`; archive builder refuses a gate-off module; preflight checks the marker in `kernel-open/nvidia_rs.ko` and the recorded gate of the archive |
| H2 | READY on unusable inputs | **fixed**: preflight hashes the module and firmware **inside** the compressed archive, `gzip -t`, requires a passing `check_kernel_module.py` audit of that exact object, level match, BAR0 (≥16 MiB, non-prefetch) and BAR1 (≥1 GiB, 64-bit prefetch), subsystem 10de:204b; no handoff/launch steps are printed while any problem remains |
| H3 | PASS after a failed open; host status masked by `tee` | **fixed**: guest PASS needs a character node, open exit 0 and the exact `<BDF>: bringup note 47530001 00000003` line; host runs `timeout -k 30 900` with output to a log and the exit status to a file; `--score` = PASS only for QEMU exit 0 + `OPEN_RC=0` + guest PASS (synthetic logs: timeout or failed open score FAIL) |
| H4 | Unload final drain after a matching reply | **fixed**: drain only when the deadline passed without the reply; first matching reply is terminal; tests for event-then-reply at expiry and for a timeout reply followed by a duplicate success |
| H5 | Containment branch untested | **fixed**: decision is `r595_teardown(cot_sent, halted, engine_reset)` in the core (tested: only published + unconfirmed parks; the BME clear result does not change it); kernel uses it |

End-to-end offline dry run (gate-enabled build → archive → preflight): the only remaining
problem is `target/vm/vmlinuz` (operator). The workspace module was rebuilt gate-off afterwards.

### 2026-12-04 — G7 closed with current evidence

Operator supplied `target/vm/vmlinuz` (from the `linux-image-7.0.0-44-generic` package, sha256
`c03704b5…dd7`, `#44-Ubuntu … Fri Nov 6 02:38:04 UTC 2026` = running kernel). The 7.0 guest
kernel's default kexec-handover scratch held ~280 MB as MIGRATE_CMA in the 512 MB guest and
OOM-killed the RM API test; `run_guest.py` now boots the guest with `kho=off`. Both EDU guest
runs pass (144 adapter checks, 457 RM API checks, IRQ modes 2 and 4, clean unload; IOMMU run
too) and both reports name the module current at that run (later reruns: see the reports themselves). Gate: 28/29 non-live steps; only
`test_native_compute` (open-gpu-doc header) remains.

### 2026-12-04 — post-INIT_DONE: `GET_GSP_STATIC_INFO`

`gsp_static_info_595` (595 `GspStaticConfigInfo`, 0x638 bytes; 17 fields + sizeof checked
against the C struct by the oracle, a shifted offset is caught). The kernel boot now follows
stock `kgspInitRm`: INIT_DONE → `GET_GSP_STATIC_INFO` (counted sequence) → unload with the
next sequence; notes `47530020` (FB MiB), `47530021` (internal client handle), `47530022`
(failure). Stage 3 requires both the static info and the unload. No `memcpy`/`memset`: the
result is decoded in place into the zero-valid heap workspace.

## Round 9 → resolution

Raw: `reports/codex-review-r595-round9.md`. Verified: H1 mechanism, H4, `kho=off`, guest reports
bound to the current EDU module, static-info layout (16 offsets + sizeof by an independent GCC check).

| # | Finding | Resolution |
|---|---|---|
| I1 | Missing counted `SET_GUEST_SYSTEM_INFO` after INIT_DONE (my earlier "vGPU only" was wrong: `kgspInitRm` sends it before `GET_GSP_STATIC_INFO`) | **fixed**: `gsp_guest_info_595` (`rpc_set_guest_system_info_v03_00`, 0x318 bytes, VGX 0x2d.0x03, the strings of the installed open 595.99.02 build: "595.99.02", "rel/gpu_drv/r595/r597_06-386", "Private r597_06 rel/gpu_drv/r595/r597_06-386 unknown", changelist 0), version retry as stock; order tested `0x01/0 → 0x41/1 → unload/2` |
| I2 | Static-info wait drops fatal events | **fixed**: shared `issue_rpc_and_wait_r595` + `R595Rpc { sequence, fatal }`: `PMU_HALTED`/`FORCED_DRIVER_SHUTDOWN` set fatal and end the wait with RESET_REQUIRED; later RPCs (unload included) are refused without a send, the halt is still awaited |
| I3 | Audit transferable between modules | **fixed**: builder keeps the auditor's full report; preflight requires `passed` and `module_sha256` == the module inside the archive |
| I4 | Level mismatch still READY; masked cpio status | **fixed**: archived `/init` must carry `bringup=<level>`; `ready`/exit derive from one problem list; archive reads run with `pipefail` |
| I5 | BAR0 not checked as memory | **fixed**: `IORESOURCE_MEM` required |
| I6 | Sync-RPC error mapping | **fixed**: `map_rpc_result` / `map_send_error` (stock `_issueRpcAndWait`) for guest info, static info and unload |
| I7 | Scoring: contradictory transcript passed; regex BDF | **fixed**: exactly one `OPEN_RC=0`, exactly one verdict PASS, a stage-3 note with a literal BDF, QEMU exit 0; guest uses `grep -F` |
| I8 | Oracle Boolean coverage | **fixed**: static-info oracle runs with every Boolean = 1 and = 0; a shifted Boolean offset (0x5f0→0x5f1) is caught only by the 0 run |
| H5 | Kernel parking branch not integration-tested | open: the decision is unit-tested in the core; the kernel branch needs a kernel fixture |

Offline dry run with a gate-enabled build: preflight READY (audit bound to the archived
module); the workspace module is gate-off again (preflight NOT READY), as intended until the
approved session.

### 2026-12-04 — R595 live-session groundwork (core)

`issue_rpc_and_wait_large_r595`: stock `_issueRpcAndWaitLarge(bBidirectional)` over msgq — request
split into first record + `CONTINUATION_RECORD`s (counted sequences), reply reassembled from the
record at the first sequence plus one continuation per extra request record; shared
`wait_reply_r595` (fatal events, final drain, stock result mapping). Tested with a 150 000-byte
echo (3 records each way). Next: a kernel R595 live session (level 9) that routes the RM
forwarding (`rm_alloc`/`rm_control`/…) through it instead of the R580 page ring.

### 2026-12-04 — R595 live session (level 9), kernel

Level ≥ 9 no longer unloads after the post-INIT_DONE RPCs: `install_r595_session` keeps the
workspace (all boot buffers) and the DMA context in a `GSP_SESSIONS` slot (reserved at entry
under the boot claim); the engine's `R595Link` routes every RM forwarding call
(`rpc_call_with_abi` R595 branch → `issue_rpc_and_wait_large_r595`) over the session's msgq.
Teardown (`teardown_r595`): unload RPC (none once fatal), clock-boost disable, then release on a
valid halt or park + recovery latch. Stage note 4 = live session.

## Round 10 → resolution

Raw: `reports/codex-review-r595-round10.md`. Verdict: hold level 9 on GB202.

| # | Finding | Resolution |
|---|---|---|
| J1–J5 | Live-session lock/publication, DMA self-pointer aliasing, runtime worker `-EIO` after install, last-close/PCI-removal teardown, forwarding crossing the host RM ownership boundary | **held**: `R595_LIVE_SESSION_ENABLED = false` — level ≥ 9 boots, unloads, returns `-EOPNOTSUPP` as before. The session code stays as groundwork; these are the prerequisites for enabling it |
| J6/J7 | CONTROL handler status / FINN serialization; class-aware ALLOC | **open** (shared with the R580 forwarding layer); prerequisite for level 9 |
| J8 | `MAP_MEMORY_DMA` ioctl/wire offsets | **fixed** (also affected the R580 path): user `kindOverride` 0x28 → wire 0x24, user `dmaOffset` 0x30 ↔ wire 0x28, status user 0x38; encoder test asserts the v2C_05 offsets |
| J9/J10 | 16 KiB CONTROL buffers; large receive by remaining bytes and final-header status | J10 **fixed**: reply continuations consumed while request bytes remain (independent of `rx_out` size, zero-progress rejected), status from the final header without the API-control exception (tests: short destination leaves nothing queued; first-error/final-success = OK; VMIOP → generic). J9 **open** (level 9) |
| J11/J12 | Live event dispatch / recovery persistence; live host without monotonic clock | J12 **fixed**: `GspPciHost::now_us` (monotonic), so live R595 waits use wall-clock deadlines; R580 paths count polls and are unchanged. J11 **open** (level 9) |
| J13 | Cleanup failures lose the retry owner | **fixed (kernel; unexercised)**: `DmaBuffer::try_release` hands a buffer back on unmap/free failure; `release_r595` leaves failed buffers in their slots and reports it; every R595 release path goes through `retire_r595`, which parks the workspace + DMA context (recovery latched, note `dead0003`) if any buffer or `close_in_place` failed, and the attempt fails with -EIO. A failed BME clear on the park path is noted (`dead0004`); memory stays owned regardless. Audit passes gate on/off. No offline kernel fixture yet (the kernel crate has no host harness for this path) |
| J14 | Archive builder restored the report with `git checkout` | **fixed**: the existing report is copied aside and put back |
| I4/I5/I7/I8 follow-ups | init level regex, disabled/unset BARs, stale stage-3 note, Boolean oracle | **fixed**: level read from the `insmod` line only (`bringup=[1-8]`); `IORESOURCE_DISABLED/UNSET` rejected; scorer counts only notes after `GB202_R595_ATTEMPT_START`; oracle runs each Boolean alone plus all-0/all-1, reports 16 fields + 1 size check |


## Round 11 (J13 fix review, `reports/codex-review-r595-round11.md`)

Verdict: J13 partially fixed. Codex found no changed path that frees published memory after an unconfirmed halt or double-releases.

| # | Finding | Status |
|---|---|---|
| K1 | Confirmed halt erased a reset requirement after `PMU_HALTED`/`FORCED_DRIVER_SHUTDOWN` (`rpc.fatal`) | **fixed**: boot and live teardown latch recovery when `rpc.fatal`, independent of buffer release |
| K2 | Late cleanup failure overwrote an earlier boot/unload errno | **fixed**: the existing error keeps precedence; -EIO only when cleanup is the sole failure (`dead0003` still noted) |
| K3 | Park table overflow (5th park) forgets the workspace/context; no reclaim path; live teardown vs boot race on the table | **partly fixed**: an R595 boot is admitted only with a free parking slot (checked under the boot claim before any allocation), so a boot-path park never overflows. Open: reclaim path, and live teardown (level 9, gated) parking outside the boot claim |
| K4 | Shared (R580) payload rollback and the first R580 WPR allocation still drop descriptors / an open context on failure | **open** (pre-existing, pre-publication paths) |
| K5 | `try_release` restores an already-unmapped descriptor when free fails after unmap | **fixed**: `DmaBuffer.unmapped` is set once unmap succeeds; a retry only frees |
| K6 | Cleanup failure is recorded as "reset required" rather than "cleanup pending" | **fixed**: `park_r595(.., reset_required)`; cleanup failures park as cleanup-pending without touching `R595_RECOVERY` (no global overflow). A held park slot for the GPU blocks its boots either way. Unchanged when no slot is left (latches) |

## Round 12 (K-fix review, `reports/codex-review-r595-round12.md`)

K5 confirmed fixed. No R580 behaviour change found.

| # | Finding | Status |
|---|---|---|
| L1 | Reset requirement missed when the fatal event arrives before INIT_DONE, or a reply carries `NV_ERR_RESET_REQUIRED` | **fixed**: `R595InitDone.reset_required_events` (test `fatal_events_before_init_done_are_reported_as_reset_required`); the kernel latches on it, on an INIT_DONE wait, post-init or unload result of `RESET_REQUIRED`, and on `rpc.fatal` |
| L2 | The recovery latch is module-lifetime only; stock writes a device scratch reset marker (`SW_SCRATCH30 GPU_RESET_REQUIRED`) | **open**. For the disposable VFIO guest attempt the guest is destroyed and the device is reset by VFIO, so this does not apply to the single attempt |
| L3 | Live-teardown park vs boot capacity race; session reuse bypasses admission | **open** (level 9, gated) |
| L4 | Unconfirmed halt returns -EIO over an earlier errno; post-init vs unload error precedence | **open** (diagnostic: notes carry each status) |
| L5 | Cleanup-only parks have no reclaim; four exhaust capacity | **open** (multi-GPU / repeated failures) |

## Rounds 16-19: gate-enabled build before attempt 2 (2026-12-04)

Raw output: `reports/codex-review-r595-round16.md` .. `round19.md`. Verdicts: 16 NO-GO, 17 NO-GO,
18 NO-GO, **19 GO** for one evidence-gathering attempt at `bringup=1`.

| Id | Finding | Outcome |
|---|---|---|
| P1 | `sysTimerOffsetNs` sent as 0; stock GB202 binds `tmrSetCurrentTime_GH100` (WAR off) | Fixed: `gsp_boot_gb20x::gb20x_set_current_time` programs `SYS_TIMER_OFFSET` and publishes the offset at sysinfo 0x350 (r17 verified against stock) |
| P2 | Failure notes read GSP registers before step/status; MAILBOX0 not accessible while FSP holds the target mask | Fixed: step, status, cached FSP fields and `rpc_diag` first; `fail()` records no MMIO; `capture_diag()` and the snapshot read MAILBOX0/1 and CPUCTL only after mask release (`0xfffffffe` = not read) |
| P3 | Fatal event before INIT_DONE did not survive into post-init RPCs | Fixed: `R595Rpc.fatal` starts from `reset_required_events` |
| P4 | Not every exit left a note | Fixed: `0x47530007` = `phase << 16 | -errno` on every R595 exit, phase 0 for entry/claim/latch/firmware; `dead0005` when the clock-boost cleanup lock fails |
| P5 | Stale FSP fields after a short or missing response | Fixed: `read_response` invalidates the NVDM type at entry and on every read/parse failure |
| P6 | Bus mastering enabled before the WPR2 check; left on after a failed pre-COT boot | Fixed: WPR2 checked before `pci_set_master`; failed boots clear BME on Release, and park with recovery latched if the clear fails |
| P7 | `GSP_LOAD_EXEC_HS_BINARY` not serviced | Deferred, accepted by r17: params are captured; a blind port would reset a COT-started GSP core. Port after attempt 2 if `0x1027` is seen |
| P8 | No CrashCat-based `kgspHealthCheck` during waits | Deferred, accepted by r17: a timeout's cause stays open; the snapshot keeps CPUCTL/MAILBOX |
| P9 | Attempt 1 recovery not proven | Closed by evidence: the GPU was returned to stock 595.99.02 and runs CUDA jobs |

Final build: module `e431b9bf…`, gate 1, audit passed (stack 1000, GOT 0), 29/29 non-live
validation (1035 tests), `vfio_gb202_plan.py --level 1` READY.

## Rounds 20-26: attempt 2 analysis and the stock oracle run (2026-12-04)

Attempt 2: GSP-RM answered `GSP_INIT_DONE` with `rpc_result 0x40` (`NV_ERR_INVALID_STATE`); see
`reports/blackwell-gb202-r595-attempt-2-analysis.md`. Raw reviews: `codex-review-r595-round20.md`
.. `round26.md`. Rounds 21-25 NOT READY, **round 26 READY** to propose the oracle run.

| Id | Finding | Outcome |
|---|---|---|
| Q1 | `clPdbProperties` bit indices were the 580 order (595 added `WAR_4802761` at 10) | Fixed: 17 NOSNOOP, 27 LTR, 31 UNSUPPORTED, 32 IO_COHERENT |
| Q2 | Stock sets IO_COHERENT (bit 32, `clConstruct` default) and NOSNOOP_NOT_CAPABLE (bit 17) under passthrough; in an HVM guest no host-bridge detection, so no bit 0 | Fixed: KVM guest sends bits 17,32; bare metal 0,32. Static prediction, to be confirmed by the oracle capture |
| Q3 | `upstreamAddressValid` is 1 in stock whether or not an upstream port is found | Fixed |
| Q4 | ACPI method cache: stock marks it valid with per-method statuses | Open: the exact guest bytes come from the oracle capture |
| Q5 | GSP-RM log not decodable on Linux (no log ELF, format strings not in `.fwimage`) | Replaced by the stock oracle run |
| Q6 | Oracle tooling (patch, guest, `oracle_diff.py`): header order, GPU minor parsing, completeness, duplicates, sequence continuity, stage/INIT_DONE strictness, CRLF | Fixed over rounds 21-25; fail-closed fixtures exit 2 |
| Q7 | Oracle teardown does not prove GSP halted | The guest reports `rmmod` separately; the group stays on vfio-pci until the operator reset |

## Round 27: oracle-driven GspSystemInfo fixes (2026-12-04)

The stock oracle succeeded in the same guest (INIT_DONE 0); see
`reports/blackwell-gb202-oracle-analysis.md`. Raw review: `codex-review-r595-round27.md`.
Verdict: **GO** for preparing the gate-on attempt 3 build for this GB202 guest.

| Id | Finding | Outcome |
|---|---|---|
| R1 | ACPI cache always "methods absent"; on bare metal with real `_DOD`/`_DSM`/MUX, stock sends their data | Open (bare metal only): populate from host ACPI before bare-metal use |
| R2 | Bare-metal `clPdbProperties`, chipset IDs, upstream ASPM, requester atomics come from platform tables in stock | Open (bare metal only) |
| R3 | Fixed-offset PCI reads are GB20x-specific (GB100 DEVCAP2 is at 0x64) | Accepted: only caller is the gated GB20x R595 path; dispatch by chip before adding callers |
| R4 | Window-channel flag is 0 in stock when there is no KernelDisplay | Open for display-less SKUs; GB202 RTX PRO 6000 has display |
| R5 | Parity tests compare 927/944 (sysinfo) and 240/256 (WPR) bytes; WPR uses a synthetic ELF | Accepted; Codex checked the real firmware's excluded sizes match stock (0x4575000, 0x1000) |
| R6 | LibOS/RMARGS and FMC parameter pages were not captured | Open: compare them if INIT_DONE 0x40 recurs |

Attempt 3 build: module `a30dda73…`, gate 1, audit passed, archive level 1, preflight READY.

## Rounds 28-30: attempt 3 and the sysmem flush root cause (2026-12-04)

Attempt 3 failed like attempt 2 (INIT_DONE 0x40); see
`reports/blackwell-gb202-r595-attempt-3-analysis.md`. Root cause found offline: the FB hub
sysmem flush pair (`NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`, 0x8a1d58/5c) was never
programmed. GSP-RM's `kmemsysStatePreLoad` asserts it (`_GB10B`: zero/zero → `NV_ERR_INVALID_STATE`).
Raw reviews: `codex-review-r595-round28.md` .. `round30.md`. Verdicts: 28 NO-GO (hypothesis
sound, fix unsafe), 29 NO-GO, **30 GO** for the gate-on attempt 4 build.

| Id | Finding | Outcome |
|---|---|---|
| S1 | Flush page could be freed while the FB hub still names it (posted writes, no readback) | Fixed: admission requires the reset pair 0/0 (notes 0x47530008/09); every write is readback-verified; Release restores 0/0 with readback, else `dead0006`, BME clear (`dead0004` on failure), park |
| S2 | A failed LO write after HI lost the rollback state | Fixed: `flush_touched` set before the first write |
| S3 | Logged readback was a second sample | Fixed: one sample, logged (0x4753000a/0b) and compared; mismatch → −EIO |
| S4 | Other pre-boot writes stock does (PCIe Device Control, LTR) | Open: both guests now dump config space after the open for comparison |
| S5 | Capture gaps: UCODE prints, wrapped rings, silent truncation | Fixed: statq 64 KiB with `ffffe` read-failure marker; LOGINIT/LOGRM whole with meta (0xfffff); oracle v2 dumps each UCODE print with `captured N` |
| S6 | Live-session teardown would lose the flush state | Open (live sessions gated off) |

Attempt 4 build: module `f06c3e79…`, gate 1, audit passed (stack 1000), archive level 1,
preflight READY; 29/29 non-live validation (1041 tests).

## Rounds 31-45: attempt-4 PASS confirmation and the attempt scorer (2026-12-04)

Round 31 confirmed the attempt-4 PASS (GSP-RM INIT_DONE 0, post-init RPCs, unload 0,
HALTED) and qualified the root cause as strongly supported, not proven by a firmware trace.
Rounds 31-45 then hardened teardown (verified BME clear + Transactions Pending drain before any
DMA page is freed or retargeted, conditions stated as assumptions) and the attempt tooling:
guest protocol 4 (single kernel-log snapshot, delimited replay, kernel-log boundary, final
sweep with FINAL_OK, module digest), a runner bound to the READY preflight snapshot
(`run_gb202_attempt.sh`, `-no-reboot`, run manifest), and a strict sequential scorer with 59
regression fixtures (`test_vfio_score.py`). Round 45's last Low (corrupt manifest treated as
absent) is fixed. The recorded attempt-4 capture still scores PASS under legacy rules.

## Round 46: R595 live-session lifecycle (level 9, gated off)

Raw: `codex-review-r595-round46.md`. Verdict: J1-J4 OPEN.

| # | Finding | Status |
|---|---|---|
| M1 | Diagnostic open could park in another thread / double-take `rm_api` | **fixed**: only the GPU's runtime worker parks (`nv_rs_runtime_current_is_worker`); a non-worker open tears down a session it installed itself unless a parked worker owns it |
| M10 | GSP park loop swallowed GR-reset/HSHUB requests | **fixed**: uses `nv_rs_runtime_park`, which completes them with -ENOSYS |
| M2 | Last close (file / modeset) does not stop the worker; `freed > 0` heuristic | **open**: needs last-attachment tracking independent of object destruction (shared with GV100 runtime) |
| M3 | Removal vs. delayed open can start a worker after stop | **open**: open admission pinning + drain before removal joins the worker |
| M4 | Session/parking tables read outside the publication lock; GV100 deactivate with gpu_id 0 | **open**: one registry lock for exact-GPU reserve/withdraw; common lock for the parking table |
| M5 | DMA exclusivity: stored `*mut LinuxDma` | **open**: replace the stored pointer with call-scoped disjoint borrows from the locked session |
| M6/M7 | System suspend / runtime resume ordering with a parked worker | **open** (pre-existing runtime-owner PM design, also GV100) |
| M8 | Modeset/UVM FFI mutate RM state under `rm_api`, ioctls under `nv_rs_rmapi_lock` | **open** (pre-existing; guard shared node access with the node mutex at the FFI boundary) |
| M9 | Install should return an explicit handle; stage 4 after publication | **open** |

Level 9 stays gated (`R595_LIVE_SESSION_ENABLED = false`) until M2-M9 and J5-J7/J9/J11 are done.

## Round 47: M5/M9 and the interim J5 guard

Raw: `codex-review-r595-round47.md`. Verdict: M9 closed, M5 open.

| # | Finding | Status |
|---|---|---|
| M9 | Install result and stage-4 ordering | **closed**: `install_r595_session` returns whether it published; stage 4 only after publication; a failed publication parks and the open fails with -EBUSY |
| M5 (call) | Stored DMA pointer | **fixed within a forwarded call**: the link's DMA pointer is derived from the locked session per call and cleared on every exit; nothing stores it between calls |
| M5 (teardown) | GV100 deactivate calls teardown without the forwarding lock, and its wildcard lookup (GPU ID 0) can select an R595 session | **fixed 2026-12-05**: `teardown_gsp_rm` takes `nv_rs_rmapi_lock` and looks up the exact GPU id (`exact_mut`, 0 included). `teardown_gsp_rm_locked` / `teardown_all_gsp_sessions` are `unsafe` and assert that the lock is held (lockdep plus `WARN_ON_ONCE`). The wildcard `by_gpu_mut` is used only by forwarding. Not yet re-reviewed by Codex |
| J5 interim | `forward_escape(0, ..)` picked an arbitrary GPU | **guarded**: wildcard routing only with exactly one active session (single-GPU R580 unchanged); real per-object GPU routing still open |

## Round 49: M5 teardown, and the daraskDSH engine (2026-12-05)

Raw output: `codex-review-r595-round49.md`. Codex's verdict: M5 is still open on two paths, both fixed here.

### Driver findings

| # | Finding | Triage |
|---|---|---|
| 1 | The shutdown close (`nv_rs_rmapi_node_exit`, also reached from init unwind) ran `teardown_all_gsp_sessions` without `nv_rs_rmapi_lock`, which trips the new assertion | **fixed**: the C side takes the mutex around the `U64_MAX` close |
| 2 | First-open checked for a session with unlocked, wildcard `has_active_session` | **fixed**: exact `has_session_for` under a short `SessionPublishGuard`, released before parking |
| 3 | GV100 deactivate mutates `LIVE_ENGINES` and node facts after the forwarding lock is released | **open** (pre-existing GV100, tracked with M8) |
| 4 | `freed > 0` heuristic leaves a parked worker with no session | **open** (= M2 / J4 lifecycle) |

**M5 status:** the teardown and first-open parts are done. The lifecycle parts are still open (M2 / M3 / M4 / M6–M8). Level 9 stays gated.

### Engine findings (`daraskDSH/plugins/deepseek-gen`, not this repo)

| # | Finding | Status |
|---|---|---|
| 5 | Two-evaluation samplers counted the step twice | **fixed**: steps are mapped from sigma |
| 6 | A cache hit could reuse a tail computed under a different attention mode | **fixed** |
| 7 | H3 dropped CFG and the negative prompt | **fixed** |
| 8 | JSON booleans were treated as unset | **fixed** |
| 9 | A fourth user LoRA was silently dropped | **fixed** |
| 10 | The gateway's readiness check was not per engine | **fixed** |
| 12 | Adapter tensors were checked by size, not logical shape | **fixed** |
| 11 | The cache's threshold arithmetic differs slightly from V4 | Kept as is. Note: V4 bypasses keyframe and reference layouts, while ours caches them as well. |

Verified on the GPU at 640×384×39:

| Engine | Sampling | Block cache |
|---|---|---|
| Full, 50 steps | 4.5 s | 18 full / 32 reused |
| Full, 50 steps, cache off | 11.7 s | — |
| Full, 50 steps, CFG 3 | 9.6 s | — |
| pi, 2 steps | 0.5 s | — |
