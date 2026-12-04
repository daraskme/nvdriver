Reading additional input from stdin...
OpenAI Codex v0.171.0-alpha.13.2
--------
workdir: /mnt/6tb/nvdriver
model: gpt-6.2-astra
provider: openai
approval: never
sandbox: read-only
reasoning effort: high
reasoning summaries: none
session id: 01a23e26-2cc5-78b1-b206-4220612f66b3
--------
user
Adversarial review, round 12, narrow scope. Round 11 (reports/codex-review-r595-round11.md) findings K1-K6 are triaged in reports/blackwell-rtxpro6000-codex-reviews.md. Review only the fixes in src/nvidia/kernel/gsp_bringup.rs: K1 (rpc.fatal latches r595_latch_recovery in the boot path and live teardown), K2 (error precedence after retire_r595 failure), K3 (r595_park_slot_free admission check in boot_gsp_rm_r595), K5 (DmaBuffer.unmapped), K6 (park_r595 reset_required parameter, r595_cleanup_pending folded into r595_recovery_required). Look for: a path that now boots despite parked memory or a needed reset, a park that can still overflow on the boot path, any change in R580 behaviour, locking assumptions (boot claim), and stock 595 divergences. Do not modify files. Output a markdown table: severity, finding, evidence (file:line), fix. Be concise.
codex
I’ll trace the five fixes through boot, teardown, and recovery, and check their assumptions against the round 11 triage and available stock 595 evidence.
exec
/bin/bash -lc "rg -n 'r595_|park_r595|retire_r595|unmapped|rpc\\.fatal|boot_gsp_rm|struct DmaBuffer' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc 'cat reports/codex-review-r595-round11.md' in /mnt/6tb/nvdriver
exec
/bin/bash -lc "rg -n 'K[1-6]|Round 11' reports/blackwell-rtxpro6000-codex-reviews.md" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

 succeeded in 0ms:
Reading additional input from stdin...
OpenAI Codex v0.171.0-alpha.13.2
--------
workdir: /mnt/6tb/nvdriver
model: gpt-6.2-astra
provider: openai
approval: never
sandbox: read-only
reasoning effort: high
reasoning summaries: none
session id: 01a23e1d-7d2e-7bf0-a48a-6ea5729762e6
--------
user
Adversarial review, round 11, narrow scope. Previous round 10 (reports/codex-review-r595-round10.md) raised 'Cleanup failures lose the retry owner' (J13). The fix is in src/nvidia/kernel/gsp_bringup.rs: DmaBuffer::try_release, release_slot, release_r595 now returning bool, retire_r595 (parks workspace+DMA context via park_r595 on any failure), and the call sites in boot_gsp_rm_r595 and the live-session teardown (notes 0xdead0003/0xdead0004). Review only that change against stock 595 behavior and kernel-safety: can any path still free memory the device can reach, drop a descriptor, leak an open DMA context unowned, double-release, or latch recovery wrongly; is returning -EIO after a successful boot with failed cleanup right; anything about park_r595 slot exhaustion. Also check the partial-release paths in prepare_boot_payload_dma (shared with R580) that still ignore errors. Do not modify files. Output a markdown table: severity, finding, evidence (file:line), fix.
codex
I’ll trace ownership through the R595 boot and teardown paths, then check the shared payload cleanup and the stock code available in the tree. I’ll keep the review read-only.
exec
/bin/bash -lc "cat reports/codex-review-r595-round10.md; rg --files --hidden -g '"'!**/.git/**'"' | rg -i '(r595|/595\\.|gsp_bringup|AGENTS\\.md)' | head -220" in /mnt/6tb/nvdriver
 succeeded in 0ms:
# Codex round 10 (gpt-6.2-astra, read-only)

## Verdict

**Hold level 9 on GB202.** The live session can be published outside the lock used by ioctl forwarding, and the normal `runtime_engines=1` open can return `-EIO` after installing it. Even with one caller and one GPU, a CONTROL whose transfer succeeds can return `NV_OK` to userspace after the GSP control handler failed. These are source-level findings. Their effects on physical GB202 are **unverified**.

The lower-level probe has better evidence. I ran 32 prebuilt R595 simulator tests, including the counted handshake, fatal-event refusal, unload, and 150,000-byte echo. All passed. The echo exercises the core helper directly. The kernel forwarding path has a 16 KiB buffer and cannot submit that request. [Simulator test] · [Kernel buffer limit]

## Round 9 fixes

| Item | Verdict | Round 10 evidence |
|---|---|---|
| I1 · Guest-system-info handshake | **Partial** | The `0x318` layout, three installed stock-module strings, counted retry, and `0x01 → 0x41 → unload` order check out. Both Rust receive sites discard the reply length before reading the version words. Rust rebuilds the retry with a fresh pending header, whereas C resends the received buffer. The kernel logs the negotiated version and drops it. Stock checks it against the previously negotiated version and installs the matching RPC interfaces. The EXT macro is vGPU-only. [Rust handshake] · [Kernel consumer] · [595 retry and negotiation] · [EXT guard] |
| I2 · Fatal events | **Fixed for the post-init wait. Recovery remains partial.** | Both named events set `fatal` in the normal wait and final drain. Later calls suppress transmission, and unload still checks halt. A confirmed halt can then discard the fatal state without latching device recovery. Stock explicitly marks the device for reset on forced shutdown. Other live events are still consumed without dispatch. [Wait] · [Release decision] · [595 forced shutdown] |
| I3 · Audit identity | **Verified for the archived module digest** | I hashed the module inside the compressed archive. Its digest begins `36ba9a88` and matches the full passing audit. Its gate is `1`. The workspace module begins `383aa779` and its gate is `0`. One provenance gap remains: the auditor measures stack and SIMD on a separate `nv-rust.o_binary`, with no check that this object produced the audited `.ko`. [Preflight comparison] · [Audit inputs] |
| I4 · Archive level and contents | **Partial** | `pipefail` now exposes member-extraction errors, and one problem list determines the plan, JSON and exit status. The init check accepts the first `bringup=(\d)` anywhere, including a comment or the first digit of `bringup=10`. It does not verify executable mode or the expected init program. The firmware check still compares against a sidecar. The actual archived and installed firmware did match, at `f2848c5d…`. Compare the executable init and intended firmware against independently expected values. [Archive checks] · [Readiness decision] |
| I5 · BAR0 type | **Memory-bit defect fixed. Enabled-resource check remains open.** | BAR0 now requires `IORESOURCE_MEM`, minimum size, nonzero start and no prefetch. Neither BAR predicate rejects `IORESOURCE_DISABLED` or `IORESOURCE_UNSET`. Reject both flags before declaring readiness. [BAR checks] |
| I6 · Synchronous error mapping | **Verified for ordinary synchronous RPCs** | Send `BUSY_RETRY`, ordinary NV status, the API-control exception and VMIOP errors match `_issueRpcAndWait`. Guest info, static info and unload use the helper. The large-transfer rule differs, as detailed below. [Rust mapping] · [595 send mapping] · [595 reply mapping] |
| I7 · Attempt scoring | **Partial, reproduced** | A contradictory second numeric open result now scores FAIL. A synthetic transcript with its only stage-3 note **before** `ATTEMPT_START` still scored PASS. The guest searches all of `dmesg`, and the host accepts any syntactically matching BDF. Emit the selected BDF and pre-open boundary, then require the fresh note for that exact device. [Guest verdict] · [Host scorer] |
| I8 · Static-info oracle | **Decoder verified. Regression coverage partial.** | I independently checked all 16 C member offsets and widths plus `sizeof == 0x638`, and ran the prebuilt decoder with each of the four Booleans set alone. All passed. The repository oracle still changes all four together, so swapping two Boolean fields would pass. Its `fields_checked: 17` still includes `sizeof`. Add the independent cases and report 16 fields plus one size check. [Oracle inputs] · [Reported count] |

## New findings

| Severity | Finding and repo file:line | 595.99.02 file:line | Concrete fix |
|---|---|---|---|
| **High** | **Session publication and lookup lack a common lock.** Ordinary ioctls serialize on `nv_rs_rmapi_lock`. Runtime first-open runs outside it, and the diagnostic node calls first-open directly. `install_r595_session` sets `active` before populating the engine, workspace and DMA owner. The boot claim covers neither forwarding nor teardown. Live teardown can also enter the static parking table outside the boot claim. [Install] · [Forward] · [Park] · [Open lock boundary] | [Send requires GPU lock] · [Poll and interrupt exclusion] | Reserve the exact GPU slot under a registry lock. Publish the fully initialized owner in one transition. Give forwarding a guarded session reference, withdraw it before teardown, and drain in-flight calls before moving or freeing DMA. Protect parking on both entry paths. |
| **High** | **The DMA back-pointer lacks a valid exclusive-borrow invariant.** Install saves a pointer derived from `slot.dma.as_mut()`. Each forward takes a fresh mutable borrow of the same `Option` while constructing the legacy queue, then the R595 engine recreates `&mut LinuxDma` through the saved pointer. Teardown moves the value with `take()` while the link remains published. The workspace allocation is stable and the individual buffers are disjoint, but those facts do not establish exclusivity of the DMA owner. A runtime aliasing failure is **unverified**. [Pointer creation] · [Reborrow] · [Dereference] · [Move] | [Per-GPU RPC ownership]. Rust pointer provenance has no C equivalent. | Remove the self-pointer. Select the transport before borrowing legacy fields, then pass short-lived references to the queue, element buffer, DMA owner and RPC state from one locked session borrow. |
| **High** | **Successful runtime boot reports `-EIO` and leaves a live session.** The GSP first-open branch returns immediately after install. The runtime worker interprets a return without `runtime_parked` as failure, including `err == 0`. The opening file fails, while the installed slot survives. [GSP return] · [Worker result] · [File-open result] | [595 initialization completion]. The worker contract is repository-specific. | Give the worker an explicit persistent-GSP success and stop path. Publish readiness only after install succeeds. Make install return a result and emit stage 4 afterward. Its current no-slot fallback parks without clearing BME and returns apparent success. [Stage 4] · [Fallback] |
| **High** | **Last close and PCI removal can miss teardown.** GPU release tests `freed > 0`, which counts local device objects. A genuine last close can free zero. PCI removal deletes the GPU from the RM table without withdrawing its GSP session. `LinuxDma` retains a PCI reference, but that does not keep the device powered, bound or usable after removal. [Release] · [Count semantics] · [Removal] · [Open-scoped power] | [GPU destruction calls unload] · [PM unload] | Track last attachment independently of the freed-object count. Join boot and forwarding and retire the exact session before PCI removal or power loss. Hold the required power reference for the session lifetime or implement the matching PM unload/resume transition. |
| **High** | **Forwarding crosses the host RM ownership boundary.** `nv_rs_rmapi_execute` calls `forward_escape(0, …)` and returns before normal local execution. Zero selects the first active session. A forwarded root ALLOC neither registers a local client nor publishes a generated handle, while a subsequent ordinary CONTROL can fail local preparation with `INVALID_CLIENT`. FREE and MAP also miss execution-time owner checks. Impact across live clients or GPUs is **unverified**. [Dispatch] · [Wildcard lookup] · [Client check] | [Userspace allocation and security context] · [Physical RM API installation] | Keep client ownership, rights, handle allocation and close bookkeeping in CPU RM. Forward at the physical RM operation after resolving the owning GPU. Use exact identity for device lookup and teardown, including GPU ID zero. |
| **High** | **CONTROL reports transport success as handler success.** Rust discards `_out_hdr.status`, skips copyout rules, and returns `Ok(st)` even if the payload header is missing or decoding fails. Request flags are zero, including for commands requiring serialization or copyout on error. [Request and reply] | [Serialization] · [Wire flags] · [Handler result and copyout] | Validate the complete reply before updating caller memory. Preserve transport and handler status separately. Implement FINN serialization and `COPYOUT_ON_ERROR`, and return the handler status after permitted copyout. |
| **High** | **ALLOC uses the wrong request and error contract.** Roots `0` and `0x41` go directly to `ALLOC_ROOT` with PID zero and `"nvidia-rs"`. Generic allocations send flat caller bytes and discard the returned allocation status on RPC failure. Stock’s GSP allocator derives size and nullability from the class, handles root parameters, serializes, and uses one synchronous RPC. Its common header is initialized with the fixed allocation-struct size. [Root shortcut] · [Generic allocator] | [Class and root handling] · [Serialization and error status] · [Separate ALLOC_ROOT path] | Implement the class-aware 595 allocator behind host handle creation. Match its header length, single-record limit, serialization and error precedence. Preserve a received error payload long enough to read its status. |
| **High** | **MAP_MEMORY_DMA reads and writes the wrong ioctl field.** In the 64-byte user struct, `kindOverride` is at `+0x28`, `dmaOffset` at `+0x30`, and `status` at `+0x38`. Rust reads and writes a 64-bit DMA offset at `+0x28` and omits the wire `kindOverride`. I verified the user offsets with C compile-time assertions. [Forwarding] · [Wire encoder] | [User struct] · [Wire struct] · [595 mapping] | Decode the ioctl and wire structures separately. Carry `kindOverride` to wire `+0x24`, carry user `dmaOffset` to wire `+0x28`, and write the successful output back to user `+0x30`. |
| **High** | **Live CONTROL cannot use continuation records.** The fixed 16,384-byte TX/RX buffers reject CONTROL parameters above 16,344 bytes before transport. A single R595 record holds 65,456 payload bytes. [Kernel limit] · [Early rejection] | [Large CONTROL buffer allocation] · [Transport selection] | Size CONTROL storage from the validated serialized request and exercise the ordinary forwarding entry point above both boundaries. Keep ALLOC’s separate single-record limit. |
| **High** | **Large receive can return partial success or leave continuations queued.** Rust stops at outbound record count or output capacity and maps `rpc_result` on every record. Stock tracks remaining bytes of the original transaction, receives continuations while bytes remain after a fragmented request, and evaluates the final current header. Large RPC also maps `0xff100009` to `NV_ERR_GENERIC`. Rust applies the small-RPC exception. [Reassembly] · [Per-record mapping] | [Remaining-byte loop] · [Final status] | Separate record matching from status interpretation. Track transaction bytes independently of destination capacity, consume the required replies, and reject incomplete or zero-progress reassembly. Test unequal fragment lengths, a short destination, and differing first/final statuses. |
| **High** | **Live polling drops asynchronous work and loses reset state.** After matching the two fatal IDs, the wait consumes every other nonmatching record. There is no live-session idle drain here. Stock dispatches notifications and recovery actions, drains from an interrupt bottom half, and health-checks after draining. A fatal indication and an observed HALTED bit answer different questions: the latter can permit memory release while the device still requires reset. [Wait loop] · [Teardown] | [Event dispatcher] · [Health check] · [Idle event drain] | Share a serialized event dispatcher between synchronous polls and idle service. Persist device recovery independently of DMA disposition. Validate boot-context event handling separately, and prevent recursive synchronous polls. |
| **Medium** | **Live waits lose the monotonic deadline.** `R595Host` supplies a clock. `GspPciHost`, used for both forwarding and live teardown, inherits `now_us() == None`. Descheduling can stretch the wait and a busy event queue can consume the poll budget early while the global ioctl lock is held. [Live host] · [Deadline fallback] | [Wall-clock timeout and drain ordering] | Give the live host the same monotonic clock as the boot host and check the deadline after draining available work. Cover descheduling and event traffic in the live-host fixture. |
| **Medium** | **Cleanup failures lose the retry owner.** The normal confirmed-halt path takes every descriptor, ignores unmap/release errors, ignores `close_in_place()` failure, then drops the workspace. `LinuxDma::drop` deliberately leaves an open C context allocated. The leak is conditional and **unobserved**. [Descriptor release] · [Teardown close] · [DMA drop contract] | [595 resource destruction]. Retry ownership is repository-specific. | Return cleanup errors and retain failed descriptors and their DMA context until cleanup completes. Add an offline kernel fixture for release failure and for unconfirmed halt with failed BME clear. |
| **Medium** | **The archive builder can discard a local audit-report edit.** After running the auditor it uses `git checkout --` on the tracked report, which restores the index version over any pre-existing unstaged change. [Builder] | Project tooling | Give the auditor an explicit output path and write the archive audit there directly. |

For an exclusively owned session, the normal unload core does preserve an important part of stock behavior: it sends the zeroed normal-unload payload, attempts the suspend and halt waits after an RPC error, and gives the RPC error precedence. The kernel releases on confirmed halt or otherwise attempts BME clear and parks the workspace and DMA context. The ownership defects above concern how the kernel reaches, publishes and retires that session. [Rust unload] · [595 unload] · [595 halt criterion]

**Verification boundary.** The archived gate-enabled module is a level-1 artifact predating the live-session source. A gate-enabled level-9 build, 30/30 validation for that build, kernel execution of the forwarding and parking paths, and physical GB202 behavior remain **unverified**. The retained native-compute gate log reports a missing `clc3c0qmd.h`. This review changed no files and accessed no GPU. [Archive level] · [Archived audit] · [Validation log]
/bin/bash: line 1: rg: command not found
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "pwd; git status --short; rg -n 'try_release|release_slot|release_r595|retire_r595|park_r595|boot_gsp_rm_r595|prepare_boot_payload_dma|dead000[34]' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/mnt/6tb/nvdriver
 M HANDOFF.md
 M kernel-open/nvidia/dma_adapter.c
 M kernel-open/nvidia/pci_adapter.c
 M kernel-open/nvidia/pci_adapter.h
 M kernel-open/nvidia/rmapi_node.c
 M reports/kernel-module-codegen-validation.json
 M reports/vm-adapter-iommu-serial.log
 M reports/vm-adapter-iommu-validation.json
 M reports/vm-adapter-serial.log
 M reports/vm-adapter-validation.json
 M reports/vm-rust-object-validation.json
 M src/nvidia/kernel/gsp_bringup.rs
 M src/nvidia/kernel/pci-fixtures.c
 M src/nvidia/kernel/pci_mock.h
 M src/nvidia/src/gpu.rs
 M src/nvidia/src/gpu/gsp_boot.rs
 M src/nvidia/src/gpu/gsp_image.rs
 M src/nvidia/src/gpu/gsp_rpc.rs
 M src/nvidia/src/gpu/gsp_sequencer.rs
 M src/nvidia/src/gpu/gsp_transport.rs
 M src/nvidia/src/gpu/gsp_ucode.rs
 M tests/dma-mock/fixture.c
 M tools/check_kernel_module.py
 M tools/test_native_compute.sh
 M tools/test_timeout_runtime.sh
 M tools/validate_all.sh
 M tools/vm/build_initramfs.sh
 M tools/vm/run_guest.py
 M tools/vm/verify_rust_guest.py
?? licenses/gsp-gb202-bindata-mit.txt
?? reports/blackwell-rtxpro6000-bench-quick-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-baseline.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run1-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run1.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run2-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run2.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run3-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run3.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt.json
?? reports/blackwell-rtxpro6000-cloud-trial-plan.md
?? reports/blackwell-rtxpro6000-codex-reviews.md
?? reports/blackwell-rtxpro6000-h2d-sweep-boot3.json
?? reports/blackwell-rtxpro6000-h2d-sweep-idle.json
?? reports/blackwell-rtxpro6000-hymt3-stock595-baseline.json
?? reports/blackwell-rtxpro6000-hymt3-stock595-iommu-pt-contended.json
?? reports/blackwell-rtxpro6000-hymt3-stock595-iommu-pt.json
?? reports/blackwell-rtxpro6000-iommu-pt-comparison-contended.md
?? reports/blackwell-rtxpro6000-iommu-pt-comparison.md
?? reports/blackwell-rtxpro6000-link-watch-boot3.log
?? reports/blackwell-rtxpro6000-link-watch-busy.log
?? reports/blackwell-rtxpro6000-link-watch-idle.log
?? reports/blackwell-rtxpro6000-pcie-gen1-finding.md
?? reports/blackwell-rtxpro6000-phase0.md
?? reports/blackwell-rtxpro6000-resume.md
?? reports/codex-review-r595-round1.md
?? reports/codex-review-r595-round10.md
?? reports/codex-review-r595-round11.md
?? reports/codex-review-r595-round2.md
?? reports/codex-review-r595-round3.md
?? reports/codex-review-r595-round4.md
?? reports/codex-review-r595-round5.md
?? reports/codex-review-r595-round6.md
?? reports/codex-review-r595-round7.md
?? reports/codex-review-r595-round8.md
?? reports/codex-review-r595-round9.md
?? reports/oracle-gsp-595.json
?? src/nvidia/src/gpu/gsp_boot_args.rs
?? src/nvidia/src/gpu/gsp_boot_gb20x.rs
?? src/nvidia/src/gpu/gsp_boot_gb20x/
?? src/nvidia/src/gpu/gsp_boot_r595.rs
?? src/nvidia/src/gpu/gsp_boot_r595/
?? src/nvidia/src/gpu/gsp_fsp.rs
?? src/nvidia/src/gpu/gsp_fsp/
?? src/nvidia/src/gpu/gsp_guest_info_595.rs
?? src/nvidia/src/gpu/gsp_msgq.rs
?? src/nvidia/src/gpu/gsp_msgq/
?? src/nvidia/src/gpu/gsp_queues.rs
?? src/nvidia/src/gpu/gsp_registry_595.rs
?? src/nvidia/src/gpu/gsp_static_info_595.rs
?? src/nvidia/src/gpu/gsp_sysinfo_595.rs
?? src/nvidia/src/gpu/gsp_sysinfo_595/
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_hash.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_image.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_pkey.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_sig.bin
?? src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod.bin
?? src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod_desc.bin
?? tools/blackwell/
?? tools/extract_bindata_595.py
?? tools/oracle_gsp_595.py
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "grep -nE 'try_release|release_slot|release_r595|retire_r595|park_r595|boot_gsp_rm_r595|prepare_boot_payload_dma|dead000[34]|struct DmaBuffer|impl Drop|struct R595|recovery' src/nvidia/kernel/gsp_bringup.rs; ls -a /mnt/6tb; ls -a | head -120" in /mnt/6tb/nvdriver
 succeeded in 0ms:
224:impl Drop for LoadedGspFirmware {
252:    // `gsp_abi=595` boot memory (`boot_gsp_rm_r595`). The `Option`s are set to `None` by
349:impl Drop for HeapWorkspace {
355:struct DmaBuffer {
374:        let _ = self.try_release(dma);
379:    fn try_release(self, dma: &mut LinuxDma) -> Result<(), Self> {
390:fn release_slot(slot: &mut Option<DmaBuffer>, dma: &mut LinuxDma) -> bool {
393:        Some(b) => match b.try_release(dma) {
417:fn prepare_boot_payload_dma(
566:/// `prepare_boot_payload_dma` succeeds, and a zero device address is a valid mapping, so
853:struct R595Link {
1383:    /// recovery latched), exactly as the boot path decides.
1439:            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
1445:            park_r595(self.gpu_id, owned, dma);
1672:/// latched "recovery required" so no later open re-enables mastering or boots again.
1701:struct R595BootClaim;
1713:impl Drop for R595BootClaim {
1720:fn r595_latch_recovery(gpu_id: u32) {
1735:fn r595_recovery_required(gpu_id: u32) -> bool {
1745:fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma) {
1746:    r595_latch_recovery(gpu_id);
2098:struct R595Host<'a> {
2134:/// caller must keep the workspace and its DMA context (`retire_r595`).
2136:fn release_r595(ws: &mut GspWorkspace, dma: &mut LinuxDma) -> bool {
2139:    let mut ok = release_slot(&mut ws.r595_queue, dma);
2141:        ok &= release_slot(slot, dma);
2143:    ok &= release_slot(&mut ws.r595_libos, dma);
2144:    ok &= release_slot(&mut ws.r595_rmargs, dma);
2145:    ok &= release_slot(&mut ws.r595_state_monitor, dma);
2146:    ok &= release_slot(&mut ws.r595_wpr, dma);
2147:    ok &= release_slot(&mut ws.r595_fmc_image, dma);
2148:    ok &= release_slot(&mut ws.r595_fmc_params, dma);
2149:    ok &= release_slot(&mut ws.r595_notify, dma);
2150:    ok &= release_slot(&mut ws.bootloader_dma, dma);
2151:    ok &= release_slot(&mut ws.crash_report_dma, dma);
2152:    ok &= release_slot(&mut ws.signature_dma, dma);
2153:    ok &= release_slot(&mut ws.radix3_dma, dma);
2155:        ok &= release_slot(slot, dma);
2158:        ok &= release_slot(slot, dma);
2166:/// recovery) instead of dropping descriptors or leaking an open context unowned.
2169:fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
2170:    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
2175:    park_r595(gpu_id, ws, dma);
2210:        // Owned by the workspace before anything can fail, so `release_r595` finds it.
2349:    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
2452:fn boot_gsp_rm_r595(
2469:    // or boot again until the GPU has been reset (stock marks it for recovery as well).
2471:    if r595_recovery_required(gpu_id) {
2485:    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
2490:        let _ = retire_r595(gpu_id, pci, ws, dma);
2510:                r595_latch_recovery(gpu_id);
2516:        let _ = retire_r595(gpu_id, pci, ws, dma);
2522:        let _ = retire_r595(gpu_id, pci, ws, dma);
2634:                r595_latch_recovery(gpu_id);
2744:        if !retire_r595(gpu_id, pci, ws, dma) {
2749:        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
2755:        park_r595(gpu_id, ws, dma);
2782:        park_r595(gpu_id, ws, dma);
2853:        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
2874:        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
2901:    if let Err(e) = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id) {
2953:            // Always the bundled ucode image: `prepare_boot_payload_dma` refuses a family
.
..
.Trash-1000
.pnpm-store
Hy-MT3
Koikatsu
comfy-cuda
daraskDSH
lost+found
nvdriver
.
..
.git
.gitignore
.step
AGENTS.md
CLAUDE.md
Cargo.lock
Cargo.toml
HANDOFF.md
LICENSE
Makefile
NOTICE.txt
README.md
README.txt
abi
analysis
contrib
dkms.conf
docs
install.sh
kernel-open
licenses
reports
rust-toolchain.toml
src
target
tests
tools
utils.mk
version.mk

exec
/bin/bash -lc "grep -nE '595\\.99\\.02|kernel_gsp|kgsp' tools/oracle_gsp_595.py | head -60; grep -R -nE 'struct LinuxDma|fn close_in_place' src; grep -nE 'alloc|release|free|unmap|close' kernel-open/nvidia/dma_adapter.c" in /mnt/6tb/nvdriver
 succeeded in 0ms:
3:NVIDIA open-gpu-kernel-modules 595.99.02 headers.
8:as gcc sees them in 595.99.02. Names that 595 does not define (R620-only IDs) are
14:595 `GSP_ARGUMENTS_CACHED` struct filled the way `kgspPopulateGspRmInitArgs_IMPL` does.
21:OPEN_GPU_ROOT defaults to ~/src/open-gpu-kernel-modules-595.99.02.
32:    "OPEN_GPU_ROOT", os.path.expanduser("~/src/open-gpu-kernel-modules-595.99.02"))
254:    /* kgspPopulateGspRmInitArgs_IMPL(pGpu, pKernelGsp, NULL), discrete GPU, no profiler or
321:typedef int kgspLibosVersion;
324:static void build(kgspLibosVersion ver, LibosMemoryRegionInitArgument *args) {
325:    /* registry reads fail -> release-build defaults, as in _kgspInitLibosLoggingStructures */
337:        /* _setupLogBufferBaremetal + kgspSetupLibosInitArgs_IMPL's log loop */
340:        args[registeredIdx].id8  = _kgspGenerateInitArgId(pInfo->memory_id);
345:    /* kgspHasLibosKernelLogging_HAL: true exactly on the LibOS 3 chips (e661f0 HAL);
350:        args[registeredIdx].id8  = _kgspGenerateInitArgId(NV_FIRMWARE_KERNEL_LOG_MEMORY_ID);
357:    args[registeredIdx].id8  = _kgspGenerateInitArgId("RMARGS");
359:    args[registeredIdx].size = 0x1000; /* kgspAllocBootArgs_TU102 */
380:    kg = open(os.path.join(OPEN_GPU_ROOT, "src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c")).read()
381:    genid = re.search(r"static NvU64\s*\n_kgspGenerateInitArgId\(const char \*name\)\s*\n\{.*?\n\}\n", kg, re.S)
382:    body = kg[kg.index("_kgspInitLibosLoggingStructures\n("):]
749:    /* kgspSetupGspFmcArgs_GH100, normal boot, no CC/NVLink/SPDM */
src/nvidia/kernel/dma.rs:113:pub struct LinuxDma {
src/nvidia/kernel/dma.rs:228:    pub fn close_in_place(&mut self) -> Result<(), BackendError> {
17:/* One record per allocation. A GSP boot needs ~35 firmware runs plus ~20 boot buffers,
22: * Per-allocation ceiling. No GSP boot request needs one huge coherent buffer: the
23: * `kgspCreateRadix3` page tables are a separate 69,632-byte allocation for the
33:    size_t allocated;
46:static u64 allocate_token(void)
73:        { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -EINVAL; }
74:    if (nv_rs_pci_is_removed(pci)) { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -ENODEV; }
77:        { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -ERANGE; }
78:    ctx = kzalloc(sizeof(*ctx), GFP_KERNEL);
80:        { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -ENOMEM; }
88:int nv_rs_dma_context_close(struct nv_rs_dma_context *ctx)
96:    nv_rs_pci_dma_release(ctx->pci);
98:    kfree(ctx);
101:int nv_rs_dma_context_force_close(struct nv_rs_dma_context *ctx, unsigned int *freed)
109:        dma_free_coherent(ctx->device, s->allocated, s->cpu, s->dma);
114:    if (freed) *freed = count;
115:    nv_rs_pci_dma_release(ctx->pci);
117:    kfree(ctx);
134:             "nvidia_rs: a DMA context was dropped open with %u allocations; its memory and its PCI reference are kept\n",
158:int nv_rs_dma_allocate(struct nv_rs_dma_context *ctx, u64 bytes, u64 alignment,
162:    size_t allocated;
168:    allocated = max_t(size_t, (size_t)bytes, (size_t)alignment);
171:    token = allocate_token();
176:    s->cpu = dma_alloc_coherent(ctx->device, allocated, &s->dma, GFP_KERNEL);
179:        dma_free_coherent(ctx->device, allocated, s->cpu, s->dma);
184:        dma_free_coherent(ctx->device, allocated, s->cpu, s->dma);
188:    s->bytes = bytes; s->alignment = alignment; s->allocated = allocated; s->mapped = false;
189:    /* Memory may contain data from earlier allocations; initialize before any
191:    memset(s->cpu, 0, allocated);
205:    /* dma_alloc_coherent already established the actual mapping. */
233:int nv_rs_dma_unmap(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
242:    /* Logical unmap only: coherent mapping exists until release. No GPU or IOMMU
247:int nv_rs_dma_release(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b)
253:    dma_free_coherent(ctx->device, s->allocated, s->cpu, s->dma);

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2100,2805p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2100	    reg_save_area: [u32; 8],
  2101	}
  2102	
  2103	impl RegisterIo for R595Host<'_> {
  2104	    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
  2105	        self.regs.read32(offset)
  2106	    }
  2107	    fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
  2108	        self.regs.write32(offset, value)
  2109	    }
  2110	}
  2111	
  2112	impl SequencerHost for R595Host<'_> {
  2113	    fn delay_us(&mut self, us: u32) {
  2114	        unsafe { nv_rs_os_busy_us(us) };
  2115	    }
  2116	    fn store_reg(&mut self, index: u32, value: u32) -> Result<(), NvStatus> {
  2117	        let slot = self
  2118	            .reg_save_area
  2119	            .get_mut(index as usize)
  2120	            .ok_or(NvStatus::INVALID_ARGUMENT)?;
  2121	        *slot = value;
  2122	        Ok(())
  2123	    }
  2124	    fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
  2125	        Ok(())
  2126	    }
  2127	    fn now_us(&mut self) -> Option<u64> {
  2128	        Some(crate::clock::LinuxClock.monotonic_ns() / 1000)
  2129	    }
  2130	}
  2131	
  2132	/// Releases every buffer the R595 boot allocated, payloads included. Returns `false` if
  2133	/// any buffer failed to release; those stay in their workspace slots (Codex J13), so the
  2134	/// caller must keep the workspace and its DMA context (`retire_r595`).
  2135	#[inline(never)]
  2136	fn release_r595(ws: &mut GspWorkspace, dma: &mut LinuxDma) -> bool {
  2137	    // One at a time: gathering the `Option<DmaBuffer>`s in an array costs a 1.2 KiB frame
  2138	    // and a `memcpy`.
  2139	    let mut ok = release_slot(&mut ws.r595_queue, dma);
  2140	    for slot in ws.r595_queue_pages.iter_mut() {
  2141	        ok &= release_slot(slot, dma);
  2142	    }
  2143	    ok &= release_slot(&mut ws.r595_libos, dma);
  2144	    ok &= release_slot(&mut ws.r595_rmargs, dma);
  2145	    ok &= release_slot(&mut ws.r595_state_monitor, dma);
  2146	    ok &= release_slot(&mut ws.r595_wpr, dma);
  2147	    ok &= release_slot(&mut ws.r595_fmc_image, dma);
  2148	    ok &= release_slot(&mut ws.r595_fmc_params, dma);
  2149	    ok &= release_slot(&mut ws.r595_notify, dma);
  2150	    ok &= release_slot(&mut ws.bootloader_dma, dma);
  2151	    ok &= release_slot(&mut ws.crash_report_dma, dma);
  2152	    ok &= release_slot(&mut ws.signature_dma, dma);
  2153	    ok &= release_slot(&mut ws.radix3_dma, dma);
  2154	    for slot in ws.r595_logs.iter_mut() {
  2155	        ok &= release_slot(slot, dma);
  2156	    }
  2157	    for slot in ws.radix3_data.iter_mut() {
  2158	        ok &= release_slot(slot, dma);
  2159	    }
  2160	    ok
  2161	}
  2162	
  2163	/// Frees an R595 boot's memory once nothing on the device can address it (COT never sent,
  2164	/// or GSP confirmed halted). Any buffer that fails to release, or a DMA context that fails
  2165	/// to close, keeps the whole workspace and context owned in the parking table (latching
  2166	/// recovery) instead of dropping descriptors or leaking an open context unowned.
  2167	/// Returns whether everything was freed.
  2168	#[inline(never)]
  2169	fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
  2170	    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
  2171	        drop(ws);
  2172	        return true;
  2173	    }
  2174	    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
  2175	    park_r595(gpu_id, ws, dma);
  2176	    false
  2177	}
  2178	
  2179	/// Allocates and fills the R595 boot memory (steps 1–2 of `gsp_boot_r595`): queue block,
  2180	/// LibOS init arguments, `RMARGS`, log buffers. Leaves the CPU queue state in
  2181	/// `ws.r595_q` and the bus addresses in `ws.r595_addrs`.
  2182	#[inline(never)]
  2183	fn prepare_r595_dma(
  2184	    ws: &mut GspWorkspace,
  2185	    dma: &mut LinuxDma,
  2186	    fw_family: GspFirmwareChipFamily,
  2187	    layout: &SharedQueueLayout,
  2188	) -> Result<(), i32> {
  2189	    let v = LibosVersion::for_family(fw_family).ok_or(-95)?;
  2190	    ws.r595_wpr = Some(DmaBuffer::allocate(dma, GSP_WPR_META_DMA_BYTES)?);
  2191	    if layout.total_bytes() != (R595_QUEUE_PAGES as u64) * 0x1000 {
  2192	        return Err(-22);
  2193	    }
  2194	    // Contiguous first; under DMA32 pressure fall back to single pages, as stock does.
  2195	    match DmaBuffer::allocate(dma, layout.total_bytes()) {
  2196	        Ok(b) => ws.r595_queue = Some(b),
  2197	        Err(_) => {
  2198	            for i in 0..R595_QUEUE_PAGES {
  2199	                ws.r595_queue_pages[i] = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2200	            }
  2201	        }
  2202	    }
  2203	    ws.r595_libos = Some(DmaBuffer::allocate(dma, LIBOS_INIT_ARGS_BYTES as u64)?);
  2204	    ws.r595_rmargs = Some(DmaBuffer::allocate(
  2205	        dma,
  2206	        nv_rs_core::gpu::gsp_boot_args::RMARGS_BYTES,
  2207	    )?);
  2208	    ws.r595_addrs.logs = [0; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
  2209	    for (i, r) in log_regions(v).enumerate() {
  2210	        // Owned by the workspace before anything can fail, so `release_r595` finds it.
  2211	        ws.r595_logs[i] = Some(DmaBuffer::allocate(dma, r.size)?);
  2212	        let Some(b) = ws.r595_logs[i].as_ref() else {
  2213	            return Err(-12);
  2214	        };
  2215	        // `_setupLogBufferBaremetal`: word 1 holds the buffer's own bus address.
  2216	        let mut head = [0u8; 16];
  2217	        head[8..16].copy_from_slice(&b.mapping.address.to_le_bytes());
  2218	        unsafe { dma.write_backing(&b.backing, 0, &head) }.map_err(|e| e.0)?;
  2219	        ws.r595_addrs.logs[i] = b.mapping.address;
  2220	    }
  2221	    // `kgspAllocRmStateMonitorBuffer`: one 4 KiB page, described in RMARGS. Stock only
  2222	    // logs an allocation failure and boots with (0, 0) in RMARGS; so does this.
  2223	    ws.r595_state_monitor = DmaBuffer::allocate(dma, 0x1000).ok();
  2224	    ws.r595_addrs.state_monitor = ws
  2225	        .r595_state_monitor
  2226	        .as_ref()
  2227	        .map_or(0, |b| b.mapping.address);
  2228	    let (Some(libos), Some(rmargs)) = (ws.r595_libos.as_ref(), ws.r595_rmargs.as_ref()) else {
  2229	        return Err(-12);
  2230	    };
  2231	    let queue = ws.r595_queue.as_ref();
  2232	    let page0 = match queue {
  2233	        Some(q) => q.mapping.address,
  2234	        None => ws.r595_queue_pages[0].as_ref().ok_or(-12)?.mapping.address,
  2235	    };
  2236	    ws.r595_addrs.queue_block = page0;
  2237	    ws.r595_addrs.libos_args = libos.mapping.address;
  2238	    ws.r595_addrs.rmargs = rmargs.mapping.address;
  2239	    {
  2240	        let pages = &ws.r595_queue_pages;
  2241	        let page_pa = |i: u64| match queue {
  2242	            Some(q) => q.mapping.address + i * 0x1000,
  2243	            None => pages
  2244	                .get(i as usize)
  2245	                .and_then(|p| p.as_ref())
  2246	                .map_or(0, |p| p.mapping.address),
  2247	        };
  2248	        let mut mem = DmaQueueMem {
  2249	            dma,
  2250	            buf: queue,
  2251	            pages,
  2252	            len: layout.total_bytes() as usize,
  2253	        };
  2254	        nv_rs_core::gpu::gsp_boot_r595::prepare_r595_boot_memory_paged(
  2255	            fw_family,
  2256	            layout,
  2257	            &ws.r595_addrs,
  2258	            0,
  2259	            &mut mem,
  2260	            &mut ws.r595_libos_page,
  2261	            &mut ws.r595_rmargs_page,
  2262	            &mut ws.r595_q,
  2263	            &page_pa,
  2264	        )
  2265	        .map_err(status_errno)?;
  2266	        mem.fence();
  2267	    }
  2268	    unsafe {
  2269	        dma.write_backing(&libos.backing, 0, &ws.r595_libos_page)
  2270	            .map_err(|e| e.0)?;
  2271	        dma.write_backing(&rmargs.backing, 0, &ws.r595_rmargs_page)
  2272	            .map_err(|e| e.0)?;
  2273	    }
  2274	    Ok(())
  2275	}
  2276	
  2277	/// The GB20x FSP chain-of-trust start (`gsp_boot_gb20x`) is wired end to end but stays
  2278	/// off until a hardware bring-up session (VFIO guest, explicit approval) turns it on.
  2279	/// Booter Load (TU10x–AD10x) and GH100/GB10x are not implemented for R595.
  2280	const R595_GB20X_FSP_BOOT_ENABLED: bool = false;
  2281	
  2282	/// R595 live session (level >= 9) is held back (Codex round 10): the forwarding layer it
  2283	/// plugs into needs a common session lock, a guarded session reference, the runtime-worker
  2284	/// success path, last-close/PCI-removal teardown, and the stock CONTROL/ALLOC contracts
  2285	/// first. Until then level >= 9 boots, unloads and returns `-EOPNOTSUPP` as before.
  2286	const R595_LIVE_SESSION_ENABLED: bool = false;
  2287	
  2288	/// The gate's value as a string in the built module, so the trial tooling can check the
  2289	/// binary itself (`strings nvidia_rs.ko | grep NV_RS_R595_GB20X_GATE=`), not the source.
  2290	#[used]
  2291	static R595_GATE_MARKER: [u8; 24] = if R595_GB20X_FSP_BOOT_ENABLED {
  2292	    *b"NV_RS_R595_GB20X_GATE=1\0"
  2293	} else {
  2294	    *b"NV_RS_R595_GB20X_GATE=0\0"
  2295	};
  2296	
  2297	/// Whether a real R595 bootstrap exists for `fw_family`. Until then the R595 path
  2298	/// allocates nothing and writes no register.
  2299	fn r595_bootstrap_available(fw_family: GspFirmwareChipFamily) -> bool {
  2300	    R595_GB20X_FSP_BOOT_ENABLED && fw_family == GspFirmwareChipFamily::Gb20x
  2301	}
  2302	
  2303	/// `struct nv_rs_host_pci_info` (`pci_adapter.c`).
  2304	#[repr(C)]
  2305	#[derive(Default)]
  2306	struct HostPciInfoFfi {
  2307	    bar0: u64,
  2308	    bar1: u64,
  2309	    bar2: u64,
  2310	    max_user_va: u64,
  2311	    page_size: u64,
  2312	    domain: u32,
  2313	    link_cap: u32,
  2314	    device_control2: u32,
  2315	    vendor: u16,
  2316	    device: u16,
  2317	    subsystem_vendor: u16,
  2318	    subsystem_device: u16,
  2319	    bus: u8,
  2320	    slot: u8,
  2321	    revision: u8,
  2322	    bar0_is_64bit: u8,
  2323	    flr_supported: u8,
  2324	    is_primary: u8,
  2325	    kvm_guest: u8,
  2326	    pad: u8,
  2327	}
  2328	
  2329	extern "C" {
  2330	    fn nv_rs_pci_host_info(pci: *mut core::ffi::c_void, out: *mut HostPciInfoFfi) -> i32;
  2331	    fn nv_rs_pci_bus_master(pci: *mut core::ffi::c_void, enabled: bool) -> i32;
  2332	}
  2333	
  2334	/// Containment only: stops new requests from the function.
  2335	unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
  2336	    unsafe { nv_rs_pci_bus_master(pci, false) }
  2337	}
  2338	
  2339	/// Builds the two init-RPC payloads into the workspace: `GspSystemInfo` from the PCI
  2340	/// function (`_kgspPrepareSystemInfo`) and the stock registry table
  2341	/// (`_kgspPrepareRegistry`, `nv-reg.h` defaults).
  2342	#[inline(never)]
  2343	fn prepare_r595_payloads(
  2344	    ws: &mut GspWorkspace,
  2345	    dma: &mut LinuxDma,
  2346	    pci: *mut core::ffi::c_void,
  2347	) -> Result<(), i32> {
  2348	    use nv_rs_core::gpu::{gsp_registry_595, gsp_sysinfo_595};
  2349	    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
  2350	    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2351	    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
  2352	    let mut f = HostPciInfoFfi::default();
  2353	    let rc = unsafe { nv_rs_pci_host_info(pci, &mut f) };
  2354	    if rc != 0 {
  2355	        return Err(rc);
  2356	    }
  2357	    let h = gsp_sysinfo_595::HostPciInfo {
  2358	        bar0: f.bar0,
  2359	        bar1: f.bar1,
  2360	        bar2: f.bar2,
  2361	        bar0_is_64bit: f.bar0_is_64bit != 0,
  2362	        domain: f.domain,
  2363	        bus: f.bus,
  2364	        slot: f.slot,
  2365	        vendor_id: f.vendor,
  2366	        device_id: f.device,
  2367	        subsystem_vendor_id: f.subsystem_vendor,
  2368	        subsystem_id: f.subsystem_device,
  2369	        revision_id: f.revision,
  2370	        link_cap: f.link_cap,
  2371	        device_control2: f.device_control2,
  2372	        flr_supported: f.flr_supported != 0,
  2373	        is_primary: f.is_primary != 0,
  2374	        kvm_passthrough_guest: f.kvm_guest != 0,
  2375	        max_user_va: f.max_user_va,
  2376	        host_page_size: f.page_size,
  2377	        preserve_video_memory_allocations: false,
  2378	    };
  2379	    let mut info = gsp_sysinfo_595::GspSystemInfo595::for_host(&h);
  2380	    info.notify_op_shared_surface_phys_addr = notify;
  2381	    info.encode(&mut ws.r595_sysinfo).ok_or(-22)?;
  2382	    ws.r595_registry_len = gsp_registry_595::encode_stock_registry_595(
  2383	        &gsp_registry_595::NV_PARMS_595_DEFAULTS,
  2384	        &mut ws.r595_registry,
  2385	    )
  2386	    .ok_or(-22)?;
  2387	    Ok(())
  2388	}
  2389	
  2390	/// Logs a failed GB20x FSP start: stage, status, then the captured registers. A failure
  2391	/// after the secure-boot stage leaves the GPU needing a function-level reset.
  2392	#[inline(never)]
  2393	fn note_gb20x_diag(pci: *mut core::ffi::c_void, d: &nv_rs_core::gpu::gsp_boot_gb20x::Gb20xDiag) {
  2394	    let fields = [
  2395	        d.stage as u32,
  2396	        d.status,
  2397	        d.fsp_boot_scratch,
  2398	        d.fmc_error,
  2399	        d.mailbox0,
  2400	        d.mailbox1,
  2401	        d.hwcfg2,
  2402	        d.riscv_cpuctl,
  2403	    ];
  2404	    for (i, v) in fields.iter().enumerate() {
  2405	        unsafe { nv_rs_bringup_note(pci, NOTE_GB20X_DIAG + i as u32, *v) };
  2406	    }
  2407	}
  2408	
  2409	/// FSP start memory (`kgspPrepareForBootstrap_GH100`): the GSP-FMC image (mapped and
  2410	/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
  2411	/// page. No sysmem FRTS: `PF_KERNEL_ONLY` disables it. The params page points pointing at the WPR meta
  2412	/// (cached sysmem → coherent target) and the LibOS init args (uncached → non-coherent),
  2413	/// as `_kgspMemdescToDmaTarget` maps them. `regkeys` is 0: no CC, no NVLink encryption.
  2414	#[inline(never)]
  2415	fn prepare_r595_fsp_dma(
  2416	    ws: &mut GspWorkspace,
  2417	    dma: &mut LinuxDma,
  2418	    fw_family: GspFirmwareChipFamily,
  2419	) -> Result<(), i32> {
  2420	    use nv_rs_core::gpu::gsp_fsp::{GspDmaTarget, GspFmcBootParams};
  2421	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2422	    let image_alloc = (fmc.image.len() as u64).next_multiple_of(0x1000);
  2423	    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
  2424	    ws.r595_fmc_params = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2425	    let img = ws.r595_fmc_image.as_ref().ok_or(-12)?;
  2426	    unsafe { dma.write_backing(&img.backing, 0, fmc.image) }.map_err(|e| e.0)?;
  2427	    dma.flush_backing(&img.backing).map_err(|e| e.0)?;
  2428	    let wpr = ws.r595_wpr.as_ref().ok_or(-12)?.mapping.address;
  2429	    let libos = ws.r595_libos.as_ref().ok_or(-12)?.mapping.address;
  2430	    GspFmcBootParams {
  2431	        regkeys: 0,
  2432	        wpr_meta_target: GspDmaTarget::CoherentSystem,
  2433	        wpr_meta_size: 256, // sizeof(GspFwWprMeta)
  2434	        wpr_meta_offset: wpr,
  2435	        libos_args_target: GspDmaTarget::NoncoherentSystem,
  2436	        libos_args_offset: libos,
  2437	    }
  2438	    .encode(&mut ws.r595_fmc_params_page);
  2439	    let params = ws.r595_fmc_params.as_ref().ok_or(-12)?;
  2440	    unsafe { dma.write_backing(&params.backing, 0, &ws.r595_fmc_params_page) }.map_err(|e| e.0)?;
  2441	    dma.flush_backing(&params.backing).map_err(|e| e.0)?;
  2442	    Ok(())
  2443	}
  2444	
  2445	/// `gsp_abi=595` boot (`nv_rs_core::gpu::gsp_boot_r595`). Refused with `-EOPNOTSUPP`
  2446	/// before any allocation while no bootstrap exists for the chip
  2447	/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
  2448	/// because R595 has no live RPC session yet (level >= 9 then reports `-EOPNOTSUPP`). If
  2449	/// the engine cannot be confirmed stopped, the buffers are kept (a device may still DMA
  2450	/// into them) and `-EIO` is returned.
  2451	#[inline(never)]
  2452	fn boot_gsp_rm_r595(
  2453	    lease: &GpuLease,
  2454	    boot_id: BootId,
  2455	    fw_family: GspFirmwareChipFamily,
  2456	    family: ArchFamily,
  2457	    loaded: &LoadedGspFirmware,
  2458	    level: u32,
  2459	) -> Result<(), i32> {
  2460	    let pci = lease.pci_token();
  2461	    let Some(class) = GspBootstrapClass::from_fw_family(fw_family) else {
  2462	        return Err(-95);
  2463	    };
  2464	    let _ = class;
  2465	    if !r595_bootstrap_available(fw_family) {
  2466	        return Err(-95);
  2467	    }
  2468	    // A previous boot left memory the device may still address: never re-enable mastering
  2469	    // or boot again until the GPU has been reset (stock marks it for recovery as well).
  2470	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  2471	    if r595_recovery_required(gpu_id) {
  2472	        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
  2473	    }
  2474	    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
  2475	    // anything is booted (the boot claim keeps it free until install).
  2476	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
  2477	        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
  2478	        if !pool.sessions.iter().any(|s| !s.active) {
  2479	            return Err(-12);
  2480	        }
  2481	    }
  2482	    let layout = SharedQueueLayout::silicon_default();
  2483	    let mut ws = HeapWorkspace::allocate()?;
  2484	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2485	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2486	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2487	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2488	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2489	    if let Err(e) = prepared {
  2490	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2491	        return Err(e);
  2492	    }
  2493	
  2494	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2495	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2496	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2497	    // (stock marks it so), so the latch is set even though nothing was published.
  2498	    let admitted = (|| {
  2499	        let mut guard = unsafe { lease.lock_register_io() }?;
  2500	        let mut probe = R595Host {
  2501	            regs: &mut guard,
  2502	            reg_save_area: [0; 8],
  2503	        };
  2504	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2505	            &mut probe,
  2506	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2507	        )
  2508	        .map_err(|e| {
  2509	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2510	                r595_latch_recovery(gpu_id);
  2511	            }
  2512	            status_errno(e)
  2513	        })
  2514	    })();
  2515	    if let Err(e) = admitted {
  2516	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2517	        return Err(e);
  2518	    }
  2519	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2520	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2521	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2522	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2523	        return Err(-5);
  2524	    }
  2525	    let mut touched = false;
  2526	    let mut cot_sent = false;
  2527	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2528	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  2529	    let mut halted = false;
  2530	    let mut clock_boost = false;
  2531	    let res = (|| {
  2532	        let mut guard = unsafe { lease.lock_register_io() }?;
  2533	        {
  2534	            let mut probe = R595Host {
  2535	                regs: &mut guard,
  2536	                reg_save_area: [0; 8],
  2537	            };
  2538	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  2539	            let st = ws.as_mut();
  2540	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  2541	                &mut probe,
  2542	                &mut st.r595_fsp_pkt,
  2543	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2544	            );
  2545	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  2546	                clock_boost as u8;
  2547	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  2548	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  2549	                .map_err(status_errno)?;
  2550	        }
  2551	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  2552	            // An unreadable FB-size register must not size the WPR heap.
  2553	            match guard.read(a) {
  2554	                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
  2555	                _ => Err(NvStatus(0x40)),
  2556	            }
  2557	        })
  2558	        .map_err(status_errno)?;
  2559	        let state = ws.as_mut();
  2560	        let payload = payload_boot_dma(state)?;
  2561	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  2562	        let cfg = GspBootConfig {
  2563	            boot_id,
  2564	            fb_size,
  2565	            wpr_meta_dma: wpr.mapping.address,
  2566	            radix3_elf_dma: payload.0,
  2567	            bootloader_dma: payload.3 .0,
  2568	            bootloader_size: payload.3 .1,
  2569	            signature_dma: payload.1,
  2570	            crash_report_dma: payload.2,
  2571	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
  2572	            ring_pages: GSP_RING_PAGES,
  2573	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  2574	            confidential_compute: false,
  2575	        };
  2576	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  2577	            .map_err(status_errno)?;
  2578	        state
  2579	            .wpr_meta
  2580	            .write_le_bytes(&mut state.wpr_bytes)
  2581	            .ok_or(-22)?;
  2582	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  2583	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  2584	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  2585	        let mut mem = DmaQueueMem {
  2586	            dma: &mut dma,
  2587	            buf: state.r595_queue.as_ref(),
  2588	            pages: &state.r595_queue_pages,
  2589	            len: layout.total_bytes() as usize,
  2590	        };
  2591	        let mut host = R595Host {
  2592	            regs: &mut guard,
  2593	            reg_save_area: [0; 8],
  2594	        };
  2595	        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
  2596	            system_info: &state.r595_sysinfo,
  2597	            registry: &state.r595_registry[..state.r595_registry_len],
  2598	        };
  2599	        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
  2600	            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
  2601	            fmc_hash384: fmc.hash384,
  2602	            fmc_signature: fmc.signature,
  2603	            fmc_public_key: fmc.public_key,
  2604	            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
  2605	            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
  2606	            app_version: 0,
  2607	            clock_boost_supported: clock_boost,
  2608	            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
  2609	        };
  2610	        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
  2611	            inp,
  2612	            pkt: &mut state.r595_fsp_pkt,
  2613	            cot: &mut state.r595_cot,
  2614	            touched: false,
  2615	            diag: Default::default(),
  2616	            cot_sent: false,
  2617	        };
  2618	        let ran = execute_gsp_boot_r595(
  2619	            &mut host,
  2620	            &mut bootstrap,
  2621	            rpcs,
  2622	            &mut state.r595_q,
  2623	            &mut mem,
  2624	            &layout,
  2625	            &mut state.r595_elem,
  2626	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  2627	        );
  2628	        touched = bootstrap.touched;
  2629	        cot_sent = bootstrap.cot_sent;
  2630	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  2631	            note_gb20x_diag(pci, &bootstrap.diag);
  2632	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  2633	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  2634	                r595_latch_recovery(gpu_id);
  2635	            }
  2636	        }
  2637	        let done = ran.map_err(status_errno)?;
  2638	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  2639	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  2640	        // rest, as stock does; the unload below runs either way.
  2641	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  2642	            sequence: done.next_rpc_sequence,
  2643	            fatal: false,
  2644	        };
  2645	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  2646	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  2647	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  2648	            &mut host,
  2649	            &mut state.r595_q,
  2650	            &mut mem,
  2651	            &mut state.r595_elem,
  2652	            &mut rpc,
  2653	            &mut state.r595_guest_info,
  2654	            send,
  2655	            reply,
  2656	        )
  2657	        .and_then(|(major, minor)| {
  2658	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  2659	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  2660	                &mut host,
  2661	                &mut state.r595_q,
  2662	                &mut mem,
  2663	                &mut state.r595_elem,
  2664	                &mut rpc,
  2665	                send,
  2666	                reply,
  2667	                &mut state.r595_static_info,
  2668	            )
  2669	        });
  2670	        let info = &state.r595_static_info;
  2671	        match &post_init {
  2672	            Ok(()) => unsafe {
  2673	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  2674	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  2675	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  2676	            },
  2677	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  2678	        }
  2679	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  2680	            keep = Some(rpc);
  2681	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  2682	            return Ok(());
  2683	        }
  2684	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  2685	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  2686	        // awaited. A clean halt lets the buffers go back.
  2687	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  2688	            &mut host,
  2689	            &mut state.r595_q,
  2690	            &mut mem,
  2691	            &mut state.r595_elem,
  2692	            &mut rpc,
  2693	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  2694	        );
  2695	        halted = unloaded.halted;
  2696	        unloaded.status.map_err(status_errno)?;
  2697	        post_init.map_err(status_errno)?;
  2698	        unsafe {
  2699	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  2700	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  2701	        }
  2702	        Ok(())
  2703	    })();
  2704	
  2705	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  2706	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  2707	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  2708	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  2709	    if let (Some(rpc), Ok(())) = (keep, &res) {
  2710	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  2711	        return Ok(());
  2712	    }
  2713	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  2714	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  2715	    // stock attempts it and only logs a failure.
  2716	    if clock_boost {
  2717	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  2718	            let mut host = R595Host {
  2719	                regs: &mut guard,
  2720	                reg_save_area: [0; 8],
  2721	            };
  2722	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  2723	                &mut host,
  2724	                &mut ws.as_mut().r595_fsp_pkt,
  2725	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2726	            )
  2727	            .is_err()
  2728	            {
  2729	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  2730	            }
  2731	        }
  2732	    }
  2733	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  2734	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  2735	    let _ = touched;
  2736	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  2737	        cot_sent,
  2738	        halted,
  2739	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  2740	        cot_sent && !halted && stop_gsp_engine(lease, family),
  2741	    );
  2742	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  2743	        // A cleanup failure keeps everything owned (parked) and fails the attempt.
  2744	        if !retire_r595(gpu_id, pci, ws, dma) {
  2745	            return Err(-5);
  2746	        }
  2747	    } else {
  2748	        // The COT may have been published and the halt is unconfirmed: contain (no new
  2749	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  2750	        // BME clear is noted; the memory stays owned either way.
  2751	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2752	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2753	        }
  2754	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  2755	        park_r595(gpu_id, ws, dma);
  2756	        return Err(-5);
  2757	    }
  2758	    match res {
  2759	        // Without a live R595 session the boot was torn down again.
  2760	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  2761	        other => other,
  2762	    }
  2763	}
  2764	
  2765	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  2766	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
  2767	/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
  2768	/// at boot entry under the R595 boot claim.
  2769	#[inline(never)]
  2770	fn install_r595_session(
  2771	    gpu_id: u32,
  2772	    pci: *mut c_void,
  2773	    family: ArchFamily,
  2774	    ws: HeapWorkspace,
  2775	    dma: LinuxDma,
  2776	    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
  2777	    clock_boost: bool,
  2778	) {
  2779	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  2780	    let Some(slot) = pool.sessions.iter_mut().find(|s| !s.active) else {
  2781	        // Unreachable: checked at entry. Never free memory a running GSP addresses.
  2782	        park_r595(gpu_id, ws, dma);
  2783	        return;
  2784	    };
  2785	    slot.active = true;
  2786	    slot.gpu_id = gpu_id;
  2787	    slot.pci = pci;
  2788	    slot.family = family;
  2789	    slot.engine = GspRpcEngine::new(RingIndices::new(GSP_RING_PAGES), GSP_RPC_POLL_ITERS);
  2790	    slot.workspace = ws.into_raw();
  2791	    slot.dma = Some(dma);
  2792	    let dma_ptr: *mut LinuxDma = match slot.dma.as_mut() {
  2793	        Some(d) => d,
  2794	        None => ptr::null_mut(),
  2795	    };
  2796	    slot.engine.r595 = R595Link {
  2797	        ws: slot.workspace,
  2798	        dma: dma_ptr,
  2799	        rpc,
  2800	        clock_boost,
  2801	    };
  2802	}
  2803	
  2804	/// Executes the Turing–Blackwell GSP-RM firmware loader and boot handshake pipeline:
  2805	/// 1. Resolves architecture family & firmware filename (`gsp_tu10x.bin` / `gsp_ga10x.bin`).

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1170,1515p;1550,1800p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '215,630p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   215	        }
   216	        Err(last)
   217	    }
   218	
   219	    fn bytes(&self) -> &[u8] {
   220	        unsafe { core::slice::from_raw_parts(self.data.as_ptr(), self.size) }
   221	    }
   222	}
   223	
   224	impl Drop for LoadedGspFirmware {
   225	    fn drop(&mut self) {
   226	        unsafe { nv_rs_firmware_release(self.handle.as_ptr()) };
   227	    }
   228	}
   229	
   230	/// Heap-allocated workspace keeping kernel stack frames well below 1,024 bytes.
   231	pub(crate) struct GspWorkspace {
   232	    wpr_meta: GspFwWprMeta,
   233	    wpr_bytes: [u8; 256],
   234	    cmdq: [u8; GSP_RING_BYTES],
   235	    msgq: [u8; GSP_RING_BYTES],
   236	    scratch: [u8; GSP_SCRATCH_BYTES],
   237	    payload_page: [u8; 0x1000],
   238	    // Boot payload buffers live on the heap so `boot_gsp_rm`'s frame stays under 1 KiB.
   239	    /// Page tables only; the firmware data pages are the chunks below.
   240	    radix3_dma: Option<DmaBuffer>,
   241	    /// `.fwimage` data pages, allocated as [`GSP_RADIX3_CHUNK_BYTES`] runs.
   242	    radix3_data: [Option<DmaBuffer>; GSP_RADIX3_MAX_CHUNKS],
   243	    /// Device address and length of each `radix3_data` run, for the level-2 PTEs.
   244	    radix3_runs: [PageRun; GSP_RADIX3_MAX_CHUNKS],
   245	    signature_dma: Option<DmaBuffer>,
   246	    crash_report_dma: Option<DmaBuffer>,
   247	    bootloader_dma: Option<DmaBuffer>,
   248	    /// `sizeOfBootloader`: the raw ucode image length, not the padded allocation.
   249	    bootloader_bytes: u64,
   250	    tx_payload: [u8; GSP_MAX_RPC_PAYLOAD],
   251	    rx_payload: [u8; GSP_MAX_RPC_PAYLOAD],
   252	    // `gsp_abi=595` boot memory (`boot_gsp_rm_r595`). The `Option`s are set to `None` by
   253	    // `init_workspace_options`; the rest is valid zeroed.
   254	    r595_wpr: Option<DmaBuffer>,
   255	    r595_queue: Option<DmaBuffer>,
   256	    /// Fallback when the contiguous queue block cannot be allocated: one page each
   257	    /// (`GspMsgQueuesInit` accepts a non-contiguous `pQueueMemDesc`).
   258	    r595_queue_pages: [Option<DmaBuffer>; R595_QUEUE_PAGES],
   259	    r595_libos: Option<DmaBuffer>,
   260	    r595_rmargs: Option<DmaBuffer>,
   261	    r595_state_monitor: Option<DmaBuffer>,
   262	    r595_logs: [Option<DmaBuffer>; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS],
   263	    r595_libos_page: [u8; LIBOS_INIT_ARGS_BYTES],
   264	    r595_rmargs_page: [u8; LIBOS_INIT_ARGS_BYTES],
   265	    r595_elem: [u8; ELEMENT_BUF_BYTES],
   266	    r595_q: GspRpcQueue,
   267	    r595_addrs: R595BootDma,
   268	    // GB20x FSP chain-of-trust start (`gsp_boot_gb20x`).
   269	    r595_fmc_image: Option<DmaBuffer>,
   270	    r595_fmc_params: Option<DmaBuffer>,
   271	    /// `_kgspAllocNotifyOpSharedSurface`: one zeroed page GSP writes notify-op completions to.
   272	    r595_notify: Option<DmaBuffer>,
   273	    r595_fsp_pkt: [u8; nv_rs_core::gpu::gsp_fsp::FSP_PACKET_BYTES],
   274	    r595_cot: [u8; nv_rs_core::gpu::gsp_fsp::COT_PAYLOAD_BYTES],
   275	    r595_fmc_params_page: [u8; nv_rs_core::gpu::gsp_fsp::GSP_FMC_BOOT_PARAMS_BYTES],
   276	    // Init-RPC payloads (`GspSystemInfo`, packed registry).
   277	    r595_sysinfo: [u8; nv_rs_core::gpu::gsp_sysinfo_595::GSP_SYSTEM_INFO_595_BYTES],
   278	    r595_registry: [u8; R595_REGISTRY_BYTES],
   279	    r595_registry_len: usize,
   280	    /// `SET_GUEST_SYSTEM_INFO` payload scratch.
   281	    r595_guest_info: [u8; nv_rs_core::gpu::gsp_guest_info_595::SET_GUEST_SYSTEM_INFO_595_BYTES],
   282	    /// `GET_GSP_STATIC_INFO` result (valid when zeroed: integers, bools, byte arrays).
   283	    r595_static_info: nv_rs_core::gpu::gsp_static_info_595::GspStaticInfo595,
   284	}
   285	
   286	/// Pages of the shared queue block (`SharedQueueLayout::silicon_default`: page table,
   287	/// 256 KiB command queue, 256 KiB status queue).
   288	const R595_QUEUE_PAGES: usize = 129;
   289	
   290	/// Room for the stock registry table (`gsp_registry_595`, ~1.6 KiB).
   291	const R595_REGISTRY_BYTES: usize = 2048;
   292	
   293	struct HeapWorkspace(NonNull<GspWorkspace>);
   294	
   295	impl HeapWorkspace {
   296	    fn allocate() -> Result<Self, i32> {
   297	        let raw = unsafe { nv_rs_clock_store_alloc(mem::size_of::<GspWorkspace>()) }
   298	            .cast::<GspWorkspace>();
   299	        let ws = NonNull::new(raw).ok_or(-12)?;
   300	        // The allocator zero-fills, but an all-zero `Option<DmaBuffer>` is not `None` (the
   301	        // built object uses tag 2 for `None`). Write every `Option` before any reference
   302	        // to the workspace exists. Everything else in it is valid when zeroed (byte
   303	        // arrays, integers, `GspRpcQueue`, `R595BootDma`).
   304	        unsafe { init_workspace_options(ws.as_ptr()) };
   305	        Ok(Self(ws))
   306	    }
   307	
   308	    fn as_mut(&mut self) -> &mut GspWorkspace {
   309	        unsafe { self.0.as_mut() }
   310	    }
   311	
   312	    fn into_raw(self) -> *mut GspWorkspace {
   313	        let ptr = self.0.as_ptr();
   314	        mem::forget(self);
   315	        ptr
   316	    }
   317	}
   318	
   319	/// # Safety
   320	/// `ws` must point to a freshly allocated, writable `GspWorkspace`.
   321	#[inline(never)]
   322	unsafe fn init_workspace_options(ws: *mut GspWorkspace) {
   323	    use core::ptr::addr_of_mut;
   324	    unsafe {
   325	        addr_of_mut!((*ws).radix3_dma).write(None);
   326	        for i in 0..GSP_RADIX3_MAX_CHUNKS {
   327	            addr_of_mut!((*ws).radix3_data[i]).write(None);
   328	        }
   329	        addr_of_mut!((*ws).signature_dma).write(None);
   330	        addr_of_mut!((*ws).crash_report_dma).write(None);
   331	        addr_of_mut!((*ws).bootloader_dma).write(None);
   332	        addr_of_mut!((*ws).r595_wpr).write(None);
   333	        addr_of_mut!((*ws).r595_queue).write(None);
   334	        for i in 0..R595_QUEUE_PAGES {
   335	            addr_of_mut!((*ws).r595_queue_pages[i]).write(None);
   336	        }
   337	        addr_of_mut!((*ws).r595_libos).write(None);
   338	        addr_of_mut!((*ws).r595_rmargs).write(None);
   339	        addr_of_mut!((*ws).r595_state_monitor).write(None);
   340	        for i in 0..nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS {
   341	            addr_of_mut!((*ws).r595_logs[i]).write(None);
   342	        }
   343	        addr_of_mut!((*ws).r595_fmc_image).write(None);
   344	        addr_of_mut!((*ws).r595_fmc_params).write(None);
   345	        addr_of_mut!((*ws).r595_notify).write(None);
   346	    }
   347	}
   348	
   349	impl Drop for HeapWorkspace {
   350	    fn drop(&mut self) {
   351	        let _ = unsafe { nv_rs_clock_store_free(self.0.as_ptr().cast()) };
   352	    }
   353	}
   354	
   355	struct DmaBuffer {
   356	    backing: Backing,
   357	    mapping: DeviceMapping,
   358	}
   359	
   360	impl DmaBuffer {
   361	    fn allocate(dma: &mut LinuxDma, bytes: u64) -> Result<Self, i32> {
   362	        let backing = dma.allocate(bytes, 0x1000).map_err(|e| e.0)?;
   363	        let mapping = match dma.map(&backing) {
   364	            Ok(m) => m,
   365	            Err(e) => {
   366	                let _ = dma.release(&backing);
   367	                return Err(e.0);
   368	            }
   369	        };
   370	        Ok(Self { backing, mapping })
   371	    }
   372	
   373	    fn release(self, dma: &mut LinuxDma) {
   374	        let _ = self.try_release(dma);
   375	    }
   376	
   377	    /// Unmaps and frees; on failure hands the buffer back so its owner keeps it (and the
   378	    /// DMA context it belongs to) instead of losing the descriptor.
   379	    fn try_release(self, dma: &mut LinuxDma) -> Result<(), Self> {
   380	        if dma.unmap(&self.backing, &self.mapping).is_err() {
   381	            return Err(self);
   382	        }
   383	        dma.release(&self.backing).map_err(|_| self)
   384	    }
   385	}
   386	
   387	/// Releases the buffer in `slot`, if any. A buffer that fails to release goes back into
   388	/// `slot`; returns whether the slot ended up empty.
   389	#[inline(never)]
   390	fn release_slot(slot: &mut Option<DmaBuffer>, dma: &mut LinuxDma) -> bool {
   391	    match slot.take() {
   392	        None => true,
   393	        Some(b) => match b.try_release(dma) {
   394	            Ok(()) => true,
   395	            Err(b) => {
   396	                *slot = Some(b);
   397	                false
   398	            }
   399	        },
   400	    }
   401	}
   402	
   403	/// Releases the scattered firmware-data pages.
   404	#[inline(never)]
   405	fn release_radix3_data(chunks: &mut [Option<DmaBuffer>], dma: &mut LinuxDma) {
   406	    for chunk in chunks.iter_mut() {
   407	        if let Some(b) = chunk.take() {
   408	            b.release(dma);
   409	        }
   410	    }
   411	}
   412	
   413	/// Allocates the radix3, signature, crash-report and bootloader buffers into the heap
   414	/// workspace and fills them (`kgspCreateRadix3`, `_kgspCreateSignatureMemdesc`, CrashCat
   415	/// queue, `kgspPrepareBootBinaryImage`).
   416	#[inline(never)]
   417	fn prepare_boot_payload_dma(
   418	    ws: &mut GspWorkspace,
   419	    dma: &mut LinuxDma,
   420	    fw_bytes: &[u8],
   421	    boot_id: nv_rs_core::gpu::chip_arch::BootId,
   422	) -> Result<(), i32> {
   423	    // The bootloader is its own ucode image (`kgspPrepareBootBinaryImage_IMPL`). 580.178.04
   424	    // always gets one from `kgspGetGspRmBootUcodeStorage_HAL`, and without it the RISC-V
   425	    // core would execute whatever happens to be at the address we hand it, so a family with
   426	    // no bundled image is refused here instead of booting with the command queue as ucode.
   427	    let fw_family = nv_rs_core::gpu::gsp_boot::GspFirmwareChipFamily::from_boot_id(&boot_id);
   428	    let ucode = if gsp_abi() == GspAbiVersion::R595 {
   429	        nv_rs_core::gpu::gsp_ucode::r595_bootloader_for(fw_family)
   430	    } else {
   431	        nv_rs_core::gpu::gsp_ucode::bootloader_for(fw_family)
   432	    };
   433	    let Some(ucode) = ucode else {
   434	        return Err(-95);
   435	    };
   436	    let sizes = gsp_transport::boot_payload_sizes(fw_bytes, boot_id, false, gsp_abi())
   437	        .map_err(status_errno)?;
   438	    let layout = GspRadix3Layout::compute(sizes.fwimage_bytes).ok_or(-22)?;
   439	    // Page tables stay one small contiguous allocation; only the firmware data pages are
   440	    // scattered, and the level-2 entries carry each page's real address.
   441	    let radix3 = DmaBuffer::allocate(dma, layout.pt_bytes)?;
   442	    // The run list lives in the heap workspace: 32 entries on this frame would blow the
   443	    // 1 KiB budget, and moving an array of them lowers to `memcpy`, which the module gate
   444	    // rejects.
   445	    for chunk in ws.radix3_data.iter_mut() {
   446	        *chunk = None;
   447	    }
   448	    let mut run_count = 0usize;
   449	    let mut remaining = layout.num_pages * 0x1000;
   450	    while remaining != 0 {
   451	        if run_count == GSP_RADIX3_MAX_CHUNKS {
   452	            release_radix3_data(&mut ws.radix3_data, dma);
   453	            radix3.release(dma);
   454	            return Err(-12);
   455	        }
   456	        let bytes = remaining.min(GSP_RADIX3_CHUNK_BYTES);
   457	        let chunk = match DmaBuffer::allocate(dma, bytes) {
   458	            Ok(b) => b,
   459	            Err(e) => {
   460	                release_radix3_data(&mut ws.radix3_data, dma);
   461	                radix3.release(dma);
   462	                return Err(e);
   463	            }
   464	        };
   465	        ws.radix3_runs[run_count] = PageRun::new(chunk.mapping.address, bytes);
   466	        ws.radix3_data[run_count] = Some(chunk);
   467	        run_count += 1;
   468	        remaining -= bytes;
   469	    }
   470	    let signature = match DmaBuffer::allocate(dma, sizes.signature_alloc_bytes) {
   471	        Ok(b) => b,
   472	        Err(e) => {
   473	            release_radix3_data(&mut ws.radix3_data, dma);
   474	            radix3.release(dma);
   475	            return Err(e);
   476	        }
   477	    };
   478	    let crash_report = match DmaBuffer::allocate(dma, gsp_transport::GSP_CRASH_REPORT_BYTES) {
   479	        Ok(b) => b,
   480	        Err(e) => {
   481	            signature.release(dma);
   482	            release_radix3_data(&mut ws.radix3_data, dma);
   483	            radix3.release(dma);
   484	            return Err(e);
   485	        }
   486	    };
   487	
   488	    // The bootloader is never a section of the firmware container and never a queue alias.
   489	    let bootloader_alloc_bytes = (ucode.image.len() as u64 + 0xfff) & !0xfff;
   490	    let bootloader = match DmaBuffer::allocate(dma, bootloader_alloc_bytes) {
   491	        Ok(b) => b,
   492	        Err(e) => {
   493	            crash_report.release(dma);
   494	            signature.release(dma);
   495	            release_radix3_data(&mut ws.radix3_data, dma);
   496	            radix3.release(dma);
   497	            return Err(e);
   498	        }
   499	    };
   500	
   501	    let radix3_addr = radix3.mapping.address;
   502	    let res = gsp_transport::write_boot_payloads(
   503	        fw_bytes,
   504	        boot_id,
   505	        false,
   506	        gsp_abi(),
   507	        radix3_addr,
   508	        &ws.radix3_runs[..run_count],
   509	        &mut ws.payload_page,
   510	        &mut KernelPayloadSink {
   511	            dma,
   512	            radix3: &radix3,
   513	            radix3_chunks: &ws.radix3_data,
   514	            radix3_runs: &ws.radix3_runs[..run_count],
   515	            signature: &signature,
   516	            crash_report: &crash_report,
   517	            bootloader: &bootloader,
   518	        },
   519	        Some(ucode),
   520	    )
   521	    .map_err(status_errno)
   522	    .and_then(|_| dma.flush_backing(&radix3.backing).map_err(|e| e.0))
   523	    .and_then(|_| dma.flush_backing(&signature.backing).map_err(|e| e.0))
   524	    .and_then(|_| dma.flush_backing(&crash_report.backing).map_err(|e| e.0));
   525	
   526	    // Every data chunk received part of the image, so each one needs its own write-back.
   527	    let res = if res.is_ok() {
   528	        let mut flushed: Result<(), i32> = Ok(());
   529	        for chunk in ws.radix3_data.iter().flatten() {
   530	            if let Err(e) = dma.flush_backing(&chunk.backing) {
   531	                flushed = Err(e.0);
   532	                break;
   533	            }
   534	        }
   535	        flushed
   536	    } else {
   537	        res
   538	    };
   539	
   540	    let res = match res {
   541	        Ok(()) => dma.flush_backing(&bootloader.backing).map_err(|e| e.0),
   542	        Err(e) => Err(e),
   543	    };
   544	
   545	    if let Err(e) = res {
   546	        bootloader.release(dma);
   547	        crash_report.release(dma);
   548	        signature.release(dma);
   549	        release_radix3_data(&mut ws.radix3_data, dma);
   550	        radix3.release(dma);
   551	        return Err(e);
   552	    }
   553	
   554	    ws.radix3_dma = Some(radix3);
   555	    ws.signature_dma = Some(signature);
   556	    ws.crash_report_dma = Some(crash_report);
   557	    ws.bootloader_dma = Some(bootloader);
   558	    // `sizeOfBootloader` is `pKernelGsp->gspRmBootUcodeSize`: the image length, not the
   559	    // page-aligned allocation `kgspPrepareBootBinaryImage_IMPL` maps it into.
   560	    ws.bootloader_bytes = ucode.image.len() as u64;
   561	    Ok(())
   562	}
   563	
   564	/// Addresses of the four boot payload buffers: radix3 page tables, signature, crash-report
   565	/// queue, and the bootloader image with its `sizeOfBootloader`. Every one is mandatory once
   566	/// `prepare_boot_payload_dma` succeeds, and a zero device address is a valid mapping, so
   567	/// absence is reported by the `Option` itself rather than by an address test.
   568	#[inline(never)]
   569	fn payload_boot_dma(ws: &mut GspWorkspace) -> Result<(u64, u64, u64, (u64, u64)), i32> {
   570	    match (
   571	        ws.radix3_dma.as_ref(),
   572	        ws.signature_dma.as_ref(),
   573	        ws.crash_report_dma.as_ref(),
   574	        ws.bootloader_dma.as_ref(),
   575	    ) {
   576	        (Some(r), Some(s), Some(c), Some(b)) => Ok((
   577	            r.mapping.address,
   578	            s.mapping.address,
   579	            c.mapping.address,
   580	            (b.mapping.address, ws.bootloader_bytes),
   581	        )),
   582	        _ => Err(-12),
   583	    }
   584	}
   585	
   586	/// Stops the GSP RISC-V core before its boot payload DMA goes back to the allocator.
   587	///
   588	/// `reset_gsp_falcon` is `kflcnReset_TU102`, the sequence `kgspTeardown_TU102` reaches
   589	/// through `kflcnReset_HAL` (`kflcnPreResetWait_GA102`, `kgspResetHw_TU102` then
   590	/// `kflcnWaitForResetToFinish_TU102`), so `true` means the pre-reset handshake, the
   591	/// `ENGINE.RESET` toggle and the IMEM/DMEM scrubbers all completed before the caller
   592	/// frees these buffers. Keeping the register lease and its `Result` out of line leaves
   593	/// `boot_gsp_rm`'s frame under its 1,024-byte budget.
   594	///
   595	/// Families whose `kflcnResetHw` we have not implemented (`kgspResetHw_GH100`,
   596	/// `kgspResetHw_GB100` wait on `ENGINE.RESET_STATUS` instead of just the propagation
   597	/// reads) report `false`, so their buffers stay allocated rather than being freed on a
   598	/// reset that does not prove the engine stopped.
   599	#[inline(never)]
   600	fn stop_gsp_engine(lease: &GpuLease, family: ArchFamily) -> bool {
   601	    if !reset_gsp_falcon_applies_to(family) {
   602	        return false;
   603	    }
   604	    unsafe { lease.lock_register_io() }
   605	        .map(|mut guard| reset_gsp_falcon(&mut guard).is_ok())
   606	        .unwrap_or(false)
   607	}
   608	
   609	/// Streams the GSP boot payloads into their own DMA buffers, one page at a time.
   610	struct KernelPayloadSink<'a> {
   611	    dma: &'a mut LinuxDma,
   612	    radix3: &'a DmaBuffer,
   613	    radix3_chunks: &'a [Option<DmaBuffer>],
   614	    radix3_runs: &'a [PageRun],
   615	    signature: &'a DmaBuffer,
   616	    crash_report: &'a DmaBuffer,
   617	    bootloader: &'a DmaBuffer,
   618	}
   619	
   620	impl gsp_transport::GspPayloadSink for KernelPayloadSink<'_> {
   621	    fn write(
   622	        &mut self,
   623	        buffer: gsp_transport::GspPayloadBuffer,
   624	        offset: u64,
   625	        bytes: &[u8],
   626	    ) -> Result<(), NvStatus> {
   627	        let target = match buffer {
   628	            gsp_transport::GspPayloadBuffer::Radix3 => self.radix3,
   629	            gsp_transport::GspPayloadBuffer::Radix3Data => {
   630	                return self.write_radix3_data(offset, bytes)

 succeeded in 0ms:
  1170	            .checked_add(params.len())
  1171	            .ok_or(NvStatus::INVALID_ARGUMENT)?;
  1172	        if total > tx_buf.len() || total > rx_buf.len() {
  1173	            return Err(NvStatus::INVALID_ARGUMENT);
  1174	        }
  1175	        zero_bytes_novec(&mut tx_buf[..RM_ALLOC_HEADER_BYTES]);
  1176	        wr_u32_le(tx_buf, 0x00, client);
  1177	        wr_u32_le(tx_buf, 0x04, parent);
  1178	        wr_u32_le(tx_buf, 0x08, object);
  1179	        wr_u32_le(tx_buf, 0x0c, class);
  1180	        wr_u32_le(tx_buf, 0x10, 0);
  1181	        wr_u32_le(tx_buf, 0x14, params.len() as u32);
  1182	        copy_bytes_novec(&mut tx_buf[RM_ALLOC_HEADER_BYTES..total], params);
  1183	        let (st, rx_len) = self.rpc_call(
  1184	            host,
  1185	            cmdq,
  1186	            msgq,
  1187	            scratch,
  1188	            func::GSP_RM_ALLOC,
  1189	            &tx_buf[..total],
  1190	            rx_buf,
  1191	            total,
  1192	        )?;
  1193	        if rx_len >= RM_ALLOC_HEADER_BYTES {
  1194	            if let Ok((_out_hdr, out_params)) = RmAllocHeader::decode(&rx_buf[..rx_len]) {
  1195	                copy_bytes_novec(params, out_params);
  1196	            }
  1197	        }
  1198	        Ok(st)
  1199	    }
  1200	
  1201	    /// `_nv054889rm`: `rpcRmApiFree` (`FREE` `0x0a`).
  1202	    #[inline(never)]
  1203	    #[allow(clippy::too_many_arguments)]
  1204	    pub fn rm_free<H: SequencerHost>(
  1205	        &mut self,
  1206	        host: &mut H,
  1207	        cmdq: &mut [u8],
  1208	        msgq: &mut [u8],
  1209	        scratch: &mut [u8],
  1210	        tx_buf: &mut [u8],
  1211	        rx_buf: &mut [u8],
  1212	        client: u32,
  1213	        object: u32,
  1214	    ) -> Result<NvStatus, NvStatus> {
  1215	        let payload = FreePayload {
  1216	            client,
  1217	            parent: 0,
  1218	            object,
  1219	            status: 0,
  1220	        };
  1221	        let n = payload
  1222	            .encode(tx_buf)
  1223	            .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
  1224	        let (st, _) = self.rpc_call(
  1225	            host,
  1226	            cmdq,
  1227	            msgq,
  1228	            scratch,
  1229	            func::FREE,
  1230	            &tx_buf[..n],
  1231	            rx_buf,
  1232	            FREE_PAYLOAD_BYTES,
  1233	        )?;
  1234	        Ok(st)
  1235	    }
  1236	
  1237	    /// `_nv054887rm`: `rpcRmApiDupObject` (`DUP_OBJECT` `0x15`).
  1238	    #[inline(never)]
  1239	    #[allow(clippy::too_many_arguments)]
  1240	    pub fn rm_dup_object<H: SequencerHost>(
  1241	        &mut self,
  1242	        host: &mut H,
  1243	        cmdq: &mut [u8],
  1244	        msgq: &mut [u8],
  1245	        scratch: &mut [u8],
  1246	        tx_buf: &mut [u8],
  1247	        rx_buf: &mut [u8],
  1248	        payload: DupObjectPayload,
  1249	    ) -> Result<NvStatus, NvStatus> {
  1250	        let n = payload
  1251	            .encode(tx_buf)
  1252	            .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
  1253	        let (st, _) = self.rpc_call(
  1254	            host,
  1255	            cmdq,
  1256	            msgq,
  1257	            scratch,
  1258	            func::DUP_OBJECT,
  1259	            &tx_buf[..n],
  1260	            rx_buf,
  1261	            DUP_OBJECT_PAYLOAD_BYTES,
  1262	        )?;
  1263	        Ok(st)
  1264	    }
  1265	
  1266	    /// `_nv054844rm`: `rpcMapMemoryDma` (`MAP_MEMORY_DMA` `0x0e`).
  1267	    #[inline(never)]
  1268	    #[allow(clippy::too_many_arguments)]
  1269	    pub fn map_memory_dma<H: SequencerHost>(
  1270	        &mut self,
  1271	        host: &mut H,
  1272	        cmdq: &mut [u8],
  1273	        msgq: &mut [u8],
  1274	        scratch: &mut [u8],
  1275	        tx_buf: &mut [u8],
  1276	        rx_buf: &mut [u8],
  1277	        payload: &mut MapMemoryDmaPayload,
  1278	    ) -> Result<NvStatus, NvStatus> {
  1279	        let n = payload
  1280	            .encode(tx_buf)
  1281	            .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
  1282	        let (st, rx_len) = self.rpc_call(
  1283	            host,
  1284	            cmdq,
  1285	            msgq,
  1286	            scratch,
  1287	            func::MAP_MEMORY_DMA,
  1288	            &tx_buf[..n],
  1289	            rx_buf,
  1290	            MAP_MEMORY_DMA_PAYLOAD_BYTES,
  1291	        )?;
  1292	        if st == NvStatus::OK && rx_len >= MAP_MEMORY_DMA_PAYLOAD_BYTES {
  1293	            if let Ok(decoded) = MapMemoryDmaPayload::decode(&rx_buf[..rx_len]) {
  1294	                payload.dma_offset = decoded.dma_offset;
  1295	            }
  1296	        }
  1297	        Ok(st)
  1298	    }
  1299	
  1300	    /// `_nv054924rm`: `UNLOADING_GUEST_DRIVER` v1 (`0x2f`, 8-byte payload).
  1301	    #[inline(never)]
  1302	    #[allow(clippy::too_many_arguments)]
  1303	    pub fn unloading_guest_driver<H: SequencerHost>(
  1304	        &mut self,
  1305	        host: &mut H,
  1306	        cmdq: &mut [u8],
  1307	        msgq: &mut [u8],
  1308	        scratch: &mut [u8],
  1309	        tx_buf: &mut [u8],
  1310	        rx_buf: &mut [u8],
  1311	        in_pm_transition: bool,
  1312	        gc6_entering: bool,
  1313	        new_level: u32,
  1314	    ) -> Result<NvStatus, NvStatus> {
  1315	        let payload = UnloadingGuestDriverPayload {
  1316	            in_pm_transition,
  1317	            gc6_entering,
  1318	            new_level,
  1319	        };
  1320	        let n = payload
  1321	            .encode_v1(tx_buf)
  1322	            .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
  1323	        let (st, _) = self.rpc_call(
  1324	            host,
  1325	            cmdq,
  1326	            msgq,
  1327	            scratch,
  1328	            func::UNLOADING_GUEST_DRIVER,
  1329	            &tx_buf[..n],
  1330	            rx_buf,
  1331	            UNLOADING_GUEST_DRIVER_V1_BYTES,
  1332	        )?;
  1333	        Ok(st)
  1334	    }
  1335	}
  1336	
  1337	/// Persistent live GSP-RM RPC session for one Turing–Blackwell GPU.
  1338	struct LiveGspSession {
  1339	    active: bool,
  1340	    gpu_id: u32,
  1341	    pci: *mut c_void,
  1342	    family: ArchFamily,
  1343	    engine: GspRpcEngine,
  1344	    workspace: *mut GspWorkspace,
  1345	    dma: Option<LinuxDma>,
  1346	    wpr_dma: Option<DmaBuffer>,
  1347	    cmdq_dma: Option<DmaBuffer>,
  1348	    msgq_dma: Option<DmaBuffer>,
  1349	    /// `kgspCreateRadix3` page tables; the `.fwimage` data pages are the chunks below.
  1350	    radix3_dma: Option<DmaBuffer>,
  1351	    /// `.fwimage` data pages, allocated as [`GSP_RADIX3_CHUNK_BYTES`] runs.
  1352	    radix3_data: [Option<DmaBuffer>; GSP_RADIX3_MAX_CHUNKS],
  1353	    /// `_kgspCreateSignatureMemdesc` buffer (`.fwsignature_<chip>`, 256-byte aligned).
  1354	    signature_dma: Option<DmaBuffer>,
  1355	    /// CrashCat sysmem queue handed to GSP-RM as `sysmemAddrOfCrashReportQueue`.
  1356	    crash_report_dma: Option<DmaBuffer>,
  1357	    bootloader_dma: Option<DmaBuffer>,
  1358	}
  1359	
  1360	impl LiveGspSession {
  1361	    const fn empty() -> Self {
  1362	        Self {
  1363	            active: false,
  1364	            gpu_id: 0,
  1365	            pci: ptr::null_mut(),
  1366	            family: ArchFamily::Turing,
  1367	            engine: GspRpcEngine::new(RingIndices::new(GSP_RING_PAGES), GSP_RPC_POLL_ITERS),
  1368	            workspace: ptr::null_mut(),
  1369	            dma: None,
  1370	            wpr_dma: None,
  1371	            cmdq_dma: None,
  1372	            msgq_dma: None,
  1373	            radix3_dma: None,
  1374	            radix3_data: [const { None }; GSP_RADIX3_MAX_CHUNKS],
  1375	            signature_dma: None,
  1376	            crash_report_dma: None,
  1377	            bootloader_dma: None,
  1378	        }
  1379	    }
  1380	
  1381	    /// R595 live session: `kgspUnloadRm` over `msgq` (no RPC once fatal), FSP clock-boost
  1382	    /// disable, then release on a valid halt or park otherwise (bus mastering cleared,
  1383	    /// recovery latched), exactly as the boot path decides.
  1384	    #[inline(never)]
  1385	    fn teardown_r595(&mut self) {
  1386	        let link = self.engine.r595;
  1387	        let ws = self.workspace;
  1388	        let Some(mut dma) = self.dma.take() else {
  1389	            return;
  1390	        };
  1391	        let mut host = GspPciHost {
  1392	            pci: self.pci,
  1393	            reg_save_area: [0; 8],
  1394	            queue: None,
  1395	        };
  1396	        let mut rpc = link.rpc;
  1397	        let unloaded = {
  1398	            let (q, elem, queue, pages) = unsafe {
  1399	                (
  1400	                    &mut (*ws).r595_q,
  1401	                    &mut (*ws).r595_elem,
  1402	                    (*ws).r595_queue.as_ref(),
  1403	                    &(*ws).r595_queue_pages,
  1404	                )
  1405	            };
  1406	            let mut mem = DmaQueueMem {
  1407	                dma: &mut dma,
  1408	                buf: queue,
  1409	                pages,
  1410	                len: (R595_QUEUE_PAGES as usize) * 0x1000,
  1411	            };
  1412	            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  1413	                &mut host,
  1414	                q,
  1415	                &mut mem,
  1416	                elem,
  1417	                &mut rpc,
  1418	                nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  1419	            )
  1420	        };
  1421	        if link.clock_boost {
  1422	            let _ = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  1423	                &mut host,
  1424	                unsafe { &mut (*ws).r595_fsp_pkt },
  1425	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  1426	            );
  1427	        }
  1428	        let note_val = match unloaded.status {
  1429	            Ok(()) => 0,
  1430	            Err(s) => 0x8000_0000 | s.0,
  1431	        };
  1432	        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1433	        let decision =
  1434	            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
  1435	        let owned = HeapWorkspace(unsafe { NonNull::new_unchecked(ws) });
  1436	        self.workspace = ptr::null_mut();
  1437	        self.engine.r595 = R595Link::NONE;
  1438	        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  1439	            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
  1440	        } else {
  1441	            if unsafe { nv_rs_bus_master_off(self.pci) } != 0 {
  1442	                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  1443	            }
  1444	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  1445	            park_r595(self.gpu_id, owned, dma);
  1446	        }
  1447	        self.active = false;
  1448	        self.gpu_id = 0;
  1449	        self.pci = ptr::null_mut();
  1450	    }
  1451	
  1452	    #[inline(never)]
  1453	    fn teardown(&mut self) {
  1454	        if self.active && !self.engine.r595.ws.is_null() && !self.pci.is_null() {
  1455	            self.teardown_r595();
  1456	            return;
  1457	        }
  1458	        if self.active && !self.pci.is_null() && !self.workspace.is_null() {
  1459	            let queue = match (
  1460	                self.dma.as_mut(),
  1461	                self.cmdq_dma.as_ref(),
  1462	                self.msgq_dma.as_ref(),
  1463	            ) {
  1464	                (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
  1465	                    dma,
  1466	                    cmdq,
  1467	                    msgq,
  1468	                }),
  1469	                _ => None,
  1470	            };
  1471	            let mut host = GspPciHost {
  1472	                pci: self.pci,
  1473	                reg_save_area: [0; 8],
  1474	                queue,
  1475	            };
  1476	            let ws = unsafe { &mut *self.workspace };
  1477	            let st = self.engine.unloading_guest_driver(
  1478	                &mut host,
  1479	                &mut ws.cmdq,
  1480	                &mut ws.msgq,
  1481	                &mut ws.scratch,
  1482	                &mut ws.tx_payload,
  1483	                &mut ws.rx_payload,
  1484	                false,
  1485	                false,
  1486	                0,
  1487	            );
  1488	            let note_val = match st {
  1489	                Ok(s) => s.0,
  1490	                Err(s) => 0x8000_0000 | s.0,
  1491	            };
  1492	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1493	        }
  1494	        // `kgspTeardown_TU102` resets the GSP before FWSEC-SB and Booter Unload, so the
  1495	        // engine can no longer write through the addresses it was handed before anything
  1496	        // it addressed is torn down. A failed `UNLOADING_GUEST_DRIVER` leaves GSP-RM
  1497	        // running, which is exactly when that ordering matters.
  1498	        let engine_stopped = if self.pci.is_null() || !reset_gsp_falcon_applies_to(self.family) {
  1499	            false
  1500	        } else {
  1501	            let mut host = GspPciHost {
  1502	                pci: self.pci,
  1503	                reg_save_area: [0; 8],
  1504	                queue: None,
  1505	            };
  1506	            reset_gsp_falcon(&mut host).is_ok()
  1507	        };
  1508	        if let Some(mut dma) = self.dma.take() {
  1509	            if engine_stopped {
  1510	                if let Some(b) = self.bootloader_dma.take() {
  1511	                    b.release(&mut dma);
  1512	                }
  1513	                if let Some(b) = self.crash_report_dma.take() {
  1514	                    b.release(&mut dma);
  1515	                }
  1550	}
  1551	
  1552	impl GspSessionPool {
  1553	    const fn new() -> Self {
  1554	        Self {
  1555	            sessions: [const { LiveGspSession::empty() }; MAX_GSP_SESSIONS],
  1556	        }
  1557	    }
  1558	
  1559	    fn by_gpu_mut(&mut self, gpu_id: u32) -> Option<&mut LiveGspSession> {
  1560	        if gpu_id == 0 {
  1561	            self.sessions.iter_mut().find(|s| s.active)
  1562	        } else {
  1563	            self.sessions
  1564	                .iter_mut()
  1565	                .find(|s| s.active && s.gpu_id == gpu_id)
  1566	        }
  1567	    }
  1568	
  1569	    fn any_active(&self) -> bool {
  1570	        self.sessions.iter().any(|s| s.active)
  1571	    }
  1572	
  1573	    fn has_active(&self, gpu_id: u32) -> bool {
  1574	        self.sessions
  1575	            .iter()
  1576	            .any(|s| s.active && (gpu_id == 0 || s.gpu_id == gpu_id))
  1577	    }
  1578	
  1579	    /// Exact lookup: unlike [`Self::has_active`], `0` is a real GPU id and not a wildcard.
  1580	    fn has_session(&self, gpu_id: u32) -> bool {
  1581	        self.sessions.iter().any(|s| s.active && s.gpu_id == gpu_id)
  1582	    }
  1583	
  1584	    #[inline(never)]
  1585	    #[allow(clippy::too_many_arguments)]
  1586	    fn install(
  1587	        &mut self,
  1588	        gpu_id: u32,
  1589	        pci: *mut c_void,
  1590	        family: ArchFamily,
  1591	        indices: RingIndices,
  1592	        mut dma: LinuxDma,
  1593	        wpr_dma: DmaBuffer,
  1594	        cmdq_dma: DmaBuffer,
  1595	        msgq_dma: DmaBuffer,
  1596	        mut workspace: HeapWorkspace,
  1597	    ) -> Result<(), i32> {
  1598	        if let Some(existing) = self
  1599	            .sessions
  1600	            .iter_mut()
  1601	            .find(|s| s.active && s.gpu_id == gpu_id)
  1602	        {
  1603	            existing.teardown();
  1604	        }
  1605	        let Some(slot) = self.sessions.iter_mut().find(|s| !s.active) else {
  1606	            // No slot will take these buffers. The GPU has already booted, so its GSP is
  1607	            // running with these addresses: stop it first, exactly as the non-install path
  1608	            // does. `DmaBuffer` has no `Drop`, so whatever cannot be released safely is
  1609	            // leaked deliberately rather than freed under a live engine.
  1610	            let engine_stopped = if pci.is_null() || !reset_gsp_falcon_applies_to(family) {
  1611	                false
  1612	            } else {
  1613	                let mut host = GspPciHost {
  1614	                    pci,
  1615	                    reg_save_area: [0; 8],
  1616	                    queue: None,
  1617	                };
  1618	                reset_gsp_falcon(&mut host).is_ok()
  1619	            };
  1620	            if engine_stopped {
  1621	                let state = workspace.as_mut();
  1622	                if let Some(b) = state.bootloader_dma.take() {
  1623	                    b.release(&mut dma);
  1624	                }
  1625	                if let Some(b) = state.crash_report_dma.take() {
  1626	                    b.release(&mut dma);
  1627	                }
  1628	                if let Some(b) = state.signature_dma.take() {
  1629	                    b.release(&mut dma);
  1630	                }
  1631	                if let Some(b) = state.radix3_dma.take() {
  1632	                    b.release(&mut dma);
  1633	                }
  1634	                release_radix3_data(&mut state.radix3_data, &mut dma);
  1635	                msgq_dma.release(&mut dma);
  1636	                cmdq_dma.release(&mut dma);
  1637	                wpr_dma.release(&mut dma);
  1638	                let _ = dma.close_in_place();
  1639	            }
  1640	            return Err(-12);
  1641	        };
  1642	        slot.active = true;
  1643	        slot.gpu_id = gpu_id;
  1644	        slot.pci = pci;
  1645	        slot.family = family;
  1646	        slot.engine = GspRpcEngine::new(indices, GSP_RPC_POLL_ITERS);
  1647	        {
  1648	            let state = workspace.as_mut();
  1649	            slot.radix3_dma = state.radix3_dma.take();
  1650	            for (dst, src) in slot.radix3_data.iter_mut().zip(state.radix3_data.iter_mut()) {
  1651	                *dst = src.take();
  1652	            }
  1653	            slot.signature_dma = state.signature_dma.take();
  1654	            slot.crash_report_dma = state.crash_report_dma.take();
  1655	            slot.bootloader_dma = state.bootloader_dma.take();
  1656	        }
  1657	        slot.workspace = workspace.into_raw();
  1658	        slot.dma = Some(dma);
  1659	        slot.wpr_dma = Some(wpr_dma);
  1660	        slot.cmdq_dma = Some(cmdq_dma);
  1661	        slot.msgq_dma = Some(msgq_dma);
  1662	        Ok(())
  1663	    }
  1664	}
  1665	
  1666	static mut GSP_SESSIONS: GspSessionPool = GspSessionPool::new();
  1667	
  1668	/// R595 boot memory that FSP / GSP-FMC may still address after a failed boot whose stop
  1669	/// could not be confirmed. Clearing bus mastering only stops new requests; it does not
  1670	/// prove earlier transactions drained, and the IOMMU mapping stays live. So the memory is
  1671	/// never freed here: it stays owned (reachable) until a verified reset, and the GPU is
  1672	/// latched "recovery required" so no later open re-enables mastering or boots again.
  1673	struct ParkedR595 {
  1674	    gpu_id: u32,
  1675	    active: bool,
  1676	    workspace: *mut GspWorkspace,
  1677	    dma: Option<LinuxDma>,
  1678	}
  1679	
  1680	const MAX_PARKED_R595: usize = 4;
  1681	static mut R595_PARKED: [ParkedR595; MAX_PARKED_R595] = [const {
  1682	    ParkedR595 {
  1683	        gpu_id: 0,
  1684	        active: false,
  1685	        workspace: ptr::null_mut(),
  1686	        dma: None,
  1687	    }
  1688	}; MAX_PARKED_R595];
  1689	
  1690	/// GPUs that need a reset before another R595 boot (`gpu_id + 1`; 0 = free slot). Kept
  1691	/// apart from the parking table so the latch survives even when no parking slot is left;
  1692	/// an overflow refuses every R595 boot.
  1693	static R595_RECOVERY: [core::sync::atomic::AtomicU32; 16] =
  1694	    [const { core::sync::atomic::AtomicU32::new(0) }; 16];
  1695	static R595_RECOVERY_OVERFLOW: core::sync::atomic::AtomicBool =
  1696	    core::sync::atomic::AtomicBool::new(false);
  1697	/// One R595 boot at a time, claimed before the firmware request: serialises the latch
  1698	/// check, the boot and `R595_PARKED` across GPUs and entry paths.
  1699	static R595_BOOT_BUSY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
  1700	
  1701	struct R595BootClaim;
  1702	
  1703	impl R595BootClaim {
  1704	    fn take() -> Option<Self> {
  1705	        use core::sync::atomic::Ordering;
  1706	        R595_BOOT_BUSY
  1707	            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
  1708	            .ok()
  1709	            .map(|_| Self)
  1710	    }
  1711	}
  1712	
  1713	impl Drop for R595BootClaim {
  1714	    fn drop(&mut self) {
  1715	        R595_BOOT_BUSY.store(false, core::sync::atomic::Ordering::Release);
  1716	    }
  1717	}
  1718	
  1719	/// Latches "reset required" for `gpu_id`.
  1720	fn r595_latch_recovery(gpu_id: u32) {
  1721	    use core::sync::atomic::Ordering;
  1722	    let key = gpu_id.wrapping_add(1);
  1723	    if R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key) {
  1724	        return;
  1725	    }
  1726	    for s in R595_RECOVERY.iter() {
  1727	        if s.compare_exchange(0, key, Ordering::AcqRel, Ordering::Acquire).is_ok() {
  1728	            return;
  1729	        }
  1730	    }
  1731	    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
  1732	}
  1733	
  1734	/// Whether `gpu_id` needs a reset before any new R595 boot.
  1735	fn r595_recovery_required(gpu_id: u32) -> bool {
  1736	    use core::sync::atomic::Ordering;
  1737	    let key = gpu_id.wrapping_add(1);
  1738	    R595_RECOVERY_OVERFLOW.load(Ordering::Acquire)
  1739	        || R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key)
  1740	}
  1741	
  1742	/// Keeps `ws` and `dma` alive for `gpu_id`. With no free slot they are leaked on purpose
  1743	/// (still never freed under a possibly live device).
  1744	#[inline(never)]
  1745	fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma) {
  1746	    r595_latch_recovery(gpu_id);
  1747	    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
  1748	    match parked.iter_mut().find(|p| !p.active) {
  1749	        Some(slot) => {
  1750	            slot.gpu_id = gpu_id;
  1751	            slot.active = true;
  1752	            slot.workspace = ws.into_raw();
  1753	            slot.dma = Some(dma);
  1754	        }
  1755	        None => {
  1756	            let _ = ws.into_raw();
  1757	            mem::forget(dma);
  1758	        }
  1759	    }
  1760	}
  1761	
  1762	/// Returns `true` if `gpu_id` (or any GPU when `gpu_id == 0`) has an active live GSP-RM RPC session.
  1763	pub fn has_active_session(gpu_id: u32) -> bool {
  1764	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_active(gpu_id) }
  1765	}
  1766	
  1767	/// Returns `true` if `gpu_id` (exact match, `0` included) has an active live GSP-RM
  1768	/// session. `nv_rs_gpu_first_open` uses it to reuse a session instead of booting GSP a
  1769	/// second time for a GPU that already owns one.
  1770	pub fn has_session_for(gpu_id: u32) -> bool {
  1771	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_session(gpu_id) }
  1772	}
  1773	
  1774	/// Returns `true` if any Turing–Blackwell GPU has an active live GSP-RM RPC session.
  1775	pub fn any_active_session() -> bool {
  1776	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).any_active() }
  1777	}
  1778	
  1779	/// Sends `UNLOADING_GUEST_DRIVER` (`0x2f`) and tears down the live GSP-RM session for `gpu_id`.
  1780	#[inline(never)]
  1781	pub fn teardown_gsp_rm(gpu_id: u32) {
  1782	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1783	    if let Some(session) = pool.by_gpu_mut(gpu_id) {
  1784	        session.teardown();
  1785	    }
  1786	}
  1787	
  1788	/// Tears down all live GSP-RM sessions (sending `UNLOADING_GUEST_DRIVER` on each) during shutdown.
  1789	#[inline(never)]
  1790	pub fn teardown_all_gsp_sessions() {
  1791	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1792	    for session in pool.sessions.iter_mut() {
  1793	        if session.active {
  1794	            session.teardown();
  1795	        }
  1796	    }
  1797	}
  1798	
  1799	/// Forwards an RM ioctl escape (`ALLOC` `0x2b`, `CONTROL` `0x2a`, `FREE` `0x29`,
  1800	/// `DUP_OBJECT` `0x34`, `MAP_MEMORY_DMA` `0x57`) over the live GSP-RM RPC command queue

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/dma.rs | sed -n '100,460p'; nl -ba kernel-open/nvidia/dma_adapter.c | sed -n '30,290p'; ls ~/src/" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   100	    }
   101	}
   102	fn mapping(m: &DeviceMapping) -> RawMapping {
   103	    RawMapping {
   104	        token: m.token,
   105	        address: m.address,
   106	        bytes: m.bytes,
   107	    }
   108	}
   109	/// Owns a C context holding its PCI lease. Use Manager::shutdown, then close.
   110	/// Dropping it open frees nothing: outstanding mappings must not be freed
   111	/// implicitly, because the device may still reach them. The drop reports the
   112	/// leak (allocations and the PCI reference stay) in the kernel log.
   113	pub struct LinuxDma {
   114	    context: Option<NonNull<c_void>>,
   115	}
   116	impl Drop for LinuxDma {
   117	    fn drop(&mut self) {
   118	        if let Some(context) = self.context.take() {
   119	            unsafe { nv_rs_dma_context_leaked(context.as_ptr()) };
   120	        }
   121	    }
   122	}
   123	pub struct CloseFailure {
   124	    pub error: BackendError,
   125	    pub backend: LinuxDma,
   126	}
   127	impl LinuxDma {
   128	    /// # Safety
   129	    /// `pci` must be a live driver-owned nv_rs_pci lease, with negotiated DMA mask,
   130	    /// serialized against concurrent removal/configuration. It is never a GPU
   131	    /// currently bound to another driver. C acquires its own lease reference.
   132	    /// The caller separately keeps this module's code alive until close (GPU
   133	    /// lease, active driver callback, or exit-joined owner); PCI krefs do not.
   134	    pub unsafe fn from_owned_pci(pci: *mut c_void, bits: u32) -> Result<Self, BackendError> {
   135	        if pci.is_null() {
   136	            return Err(BackendError(-22));
   137	        }
   138	        let mut raw = core::ptr::null_mut();
   139	        status(nv_rs_dma_context_create(pci, bits, &mut raw))?;
   140	        Ok(Self {
   141	            context: Some(NonNull::new(raw).ok_or(BackendError(-5))?),
   142	        })
   143	    }
   144	    /// # Safety
   145	    /// Caller must establish exclusive CPU ownership of the range or a verified
   146	    /// GPU-coherent protocol. No concurrent device writes may race this copy;
   147	    /// CPU/device barriers alone do not drain in-flight work.
   148	    pub unsafe fn read_backing(
   149	        &mut self,
   150	        b: &Backing,
   151	        offset: u64,
   152	        destination: &mut [u8],
   153	    ) -> Result<(), BackendError> {
   154	        status(nv_rs_dma_read(
   155	            self.context()?,
   156	            &backing(b),
   157	            offset,
   158	            destination.as_mut_ptr(),
   159	            destination.len() as u64,
   160	        ))
   161	    }
   162	    /// # Safety
   163	    /// No GPU walker/engine may read or write the range concurrently unless an
   164	    /// architecture-specific publication protocol proves the transition safe.
   165	    /// Keep backing pinned throughout and complete required TLB work afterward.
   166	    pub unsafe fn write_backing(
   167	        &mut self,
   168	        b: &Backing,
   169	        offset: u64,
   170	        source: &[u8],
   171	    ) -> Result<(), BackendError> {
   172	        status(nv_rs_dma_write(
   173	            self.context()?,
   174	            &backing(b),
   175	            offset,
   176	            source.as_ptr(),
   177	            source.len() as u64,
   178	        ))
   179	    }
   180	    /// Single aligned device-shared coherent word access, without a DMA barrier.
   181	    /// # Safety
   182	    /// Caller retains the mapping and establishes a device-specific ownership
   183	    /// protocol. It must issue an acquire barrier after a valid header and a
   184	    /// release barrier before publishing consumption; the mutex is not DMA sync.
   185	    /// These operations sleep and are not usable in hardirq context.
   186	    pub unsafe fn read_shared_word(
   187	        &self,
   188	        b: &Backing,
   189	        m: &DeviceMapping,
   190	        offset: u64,
   191	    ) -> Result<u32, BackendError> {
   192	        let mut value = 0;
   193	        status(nv_rs_dma_read_word(
   194	            self.context()?,
   195	            &backing(b),
   196	            &mapping(m),
   197	            offset,
   198	            &mut value,
   199	        ))?;
   200	        Ok(value)
   201	    }
   202	    /// # Safety
   203	    /// Same device protocol and retained mapping requirements as read_shared_word.
   204	    /// The producer must no longer access this word until consumer publication.
   205	    pub unsafe fn write_shared_word(
   206	        &self,
   207	        b: &Backing,
   208	        m: &DeviceMapping,
   209	        offset: u64,
   210	        value: u32,
   211	    ) -> Result<(), BackendError> {
   212	        status(nv_rs_dma_write_word(
   213	            self.context()?,
   214	            &backing(b),
   215	            &mapping(m),
   216	            offset,
   217	            value,
   218	        ))
   219	    }
   220	    /// Actual CPU full publication fence on a retained coherent mapping. This
   221	    /// does not touch payload bytes, invalidate GPU caches or complete GPU work.
   222	    pub fn flush_backing(&self, b: &Backing) -> Result<(), BackendError> {
   223	        status(unsafe { nv_rs_dma_flush_sysmem(self.context()?, &backing(b)) })
   224	    }
   225	    fn context(&self) -> Result<*mut c_void, BackendError> {
   226	        self.context.map(NonNull::as_ptr).ok_or(BackendError(-19))
   227	    }
   228	    pub fn close_in_place(&mut self) -> Result<(), BackendError> {
   229	        let context = self.context()?;
   230	        status(unsafe { nv_rs_dma_context_close(context) })?;
   231	        self.context = None;
   232	        Ok(())
   233	    }
   234	    /// Frees every allocation the context still holds and closes it; returns
   235	    /// how many were freed. For a context whose `close` failed.
   236	    /// # Safety
   237	    /// The device must no longer be able to reach system memory: bus
   238	    /// mastering is off (and was confirmed off) or the device is gone. A
   239	    /// device that can still write through an address of this context
   240	    /// writes into freed pages afterwards.
   241	    pub unsafe fn force_close(&mut self) -> Result<u32, BackendError> {
   242	        let context = self.context()?;
   243	        let mut freed = 0;
   244	        status(nv_rs_dma_context_force_close(context, &mut freed))?;
   245	        self.context = None;
   246	        Ok(freed)
   247	    }
   248	    pub fn close(mut self) -> Result<(), CloseFailure> {
   249	        match self.close_in_place() {
   250	            Ok(()) => Ok(()),
   251	            Err(error) => Err(CloseFailure {
   252	                error,
   253	                backend: self,
   254	            }),
   255	        }
   256	    }
   257	}
   258	impl Backend for LinuxDma {
   259	    fn allocate(&mut self, bytes: u64, alignment: u64) -> Result<Backing, BackendError> {
   260	        let mut raw = RawBacking::default();
   261	        status(unsafe { nv_rs_dma_allocate(self.context()?, bytes, alignment, &mut raw) })?;
   262	        Ok(Backing {
   263	            token: raw.token,
   264	            cpu_token: raw.cpu_token,
   265	            bytes: raw.bytes,
   266	            alignment: raw.alignment,
   267	            coherent: raw.coherent == 1,
   268	        })
   269	    }
   270	    fn map(&mut self, b: &Backing) -> Result<DeviceMapping, BackendError> {
   271	        let mut raw = RawMapping::default();
   272	        status(unsafe { nv_rs_dma_map(self.context()?, &backing(b), &mut raw) })?;
   273	        Ok(DeviceMapping {
   274	            token: raw.token,
   275	            address: raw.address,
   276	            bytes: raw.bytes,
   277	        })
   278	    }
   279	    fn sync_for_device(
   280	        &mut self,
   281	        b: &Backing,
   282	        m: &DeviceMapping,
   283	        o: u64,
   284	        n: u64,
   285	    ) -> Result<(), BackendError> {
   286	        status(unsafe { nv_rs_dma_sync_device(self.context()?, &backing(b), &mapping(m), o, n) })
   287	    }
   288	    fn sync_for_cpu(
   289	        &mut self,
   290	        b: &Backing,
   291	        m: &DeviceMapping,
   292	        o: u64,
   293	        n: u64,
   294	    ) -> Result<(), BackendError> {
   295	        status(unsafe { nv_rs_dma_sync_cpu(self.context()?, &backing(b), &mapping(m), o, n) })
   296	    }
   297	    fn unmap(&mut self, b: &Backing, m: &DeviceMapping) -> Result<(), BackendError> {
   298	        status(unsafe { nv_rs_dma_unmap(self.context()?, &backing(b), &mapping(m)) })
   299	    }
   300	    fn release(&mut self, b: &Backing) -> Result<(), BackendError> {
   301	        status(unsafe { nv_rs_dma_release(self.context()?, &backing(b)) })
   302	    }
   303	}
   304	const _: () = assert!(core::mem::size_of::<RawBacking>() == 40);
   305	const _: () = assert!(core::mem::size_of::<RawMapping>() == 24);
   306	
   307	impl nv_rs_core::dma::CpuAccessBackend for LinuxDma {
   308	    fn read_cpu(
   309	        &mut self,
   310	        access: nv_rs_core::dma::CpuAccess<'_>,
   311	        offset: u64,
   312	        destination: &mut [u8],
   313	    ) -> Result<(), BackendError> {
   314	        // Manager alone constructs this permit after checking both pin counts.
   315	        unsafe { self.read_backing(access.backing(), offset, destination) }
   316	    }
   317	    fn write_cpu(
   318	        &mut self,
   319	        access: nv_rs_core::dma::CpuAccess<'_>,
   320	        offset: u64,
   321	        source: &[u8],
   322	    ) -> Result<(), BackendError> {
   323	        unsafe { self.write_backing(access.backing(), offset, source) }
   324	    }
   325	}
   326	
   327	impl nv_rs_core::dma::SystemMemoryBackend for LinuxDma {
   328	    fn flush_system_memory(
   329	        &mut self,
   330	        access: nv_rs_core::dma::CpuAccess<'_>,
   331	    ) -> Result<(), BackendError> {
   332	        status(unsafe { nv_rs_dma_flush_sysmem(self.context()?, &backing(access.backing())) })
   333	    }
   334	}
    30	#define NV_RS_DMA_MAX_BYTES (64UL * 1024 * 1024)
    31	struct nv_rs_dma_slot {
    32	    u64 token, bytes, alignment;
    33	    size_t allocated;
    34	    void *cpu;
    35	    dma_addr_t dma;
    36	    bool mapped;
    37	};
    38	struct nv_rs_dma_context {
    39	    struct device *device;
    40	    struct nv_rs_pci *pci;
    41	    struct mutex lock;
    42	    u64 mask;
    43	    struct nv_rs_dma_slot slots[NV_RS_DMA_SLOTS];
    44	};
    45	static atomic64_t nv_rs_dma_next_token = ATOMIC64_INIT(1);
    46	static u64 allocate_token(void)
    47	{
    48	    s64 old = atomic64_read(&nv_rs_dma_next_token);
    49	    for (;;) {
    50	        s64 previous;
    51	        if (old <= 0 || old == S64_MAX) return 0;
    52	        previous = atomic64_cmpxchg(&nv_rs_dma_next_token, old, old + 1);
    53	        if (previous == old) return (u64)old;
    54	        old = previous;
    55	    }
    56	}
    57	int nv_rs_dma_context_create(struct nv_rs_pci *pci, unsigned int bits,
    58	                            struct nv_rs_dma_context **result)
    59	{
    60	    struct nv_rs_dma_context *ctx;
    61	    struct device *dev;
    62	    u64 mask;
    63	    int error;
    64	    BUILD_BUG_ON(sizeof(struct nv_rs_dma_backing) != 40);
    65	    BUILD_BUG_ON(sizeof(struct nv_rs_dma_mapping) != 24);
    66	    if (!result) return -EINVAL;
    67	    *result = NULL;
    68	    if (!pci || !nv_rs_pci_get(pci)) return -ENODEV;
    69	    error = nv_rs_pci_dma_acquire(pci, bits);
    70	    if (error) { nv_rs_pci_put(pci); return error; }
    71	    dev = nv_rs_pci_device(pci);
    72	    if (!dev || !result || bits == 0 || bits > 64 || !dev->dma_mask)
    73	        { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -EINVAL; }
    74	    if (nv_rs_pci_is_removed(pci)) { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -ENODEV; }
    75	    mask = DMA_BIT_MASK(bits);
    76	    if (mask > *dev->dma_mask || mask > dev->coherent_dma_mask)
    77	        { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -ERANGE; }
    78	    ctx = kzalloc(sizeof(*ctx), GFP_KERNEL);
    79	    if (!ctx)
    80	        { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -ENOMEM; }
    81	    ctx->device = dev;
    82	    ctx->pci = pci;
    83	    mutex_init(&ctx->lock);
    84	    ctx->mask = mask;
    85	    *result = ctx;
    86	    return 0;
    87	}
    88	int nv_rs_dma_context_close(struct nv_rs_dma_context *ctx)
    89	{
    90	    unsigned int i;
    91	    if (!ctx) return -EINVAL;
    92	    mutex_lock(&ctx->lock);
    93	    for (i = 0; i < NV_RS_DMA_SLOTS; ++i)
    94	        if (ctx->slots[i].cpu) { mutex_unlock(&ctx->lock); return -EBUSY; }
    95	    mutex_unlock(&ctx->lock);
    96	    nv_rs_pci_dma_release(ctx->pci);
    97	    nv_rs_pci_put(ctx->pci);
    98	    kfree(ctx);
    99	    return 0;
   100	}
   101	int nv_rs_dma_context_force_close(struct nv_rs_dma_context *ctx, unsigned int *freed)
   102	{
   103	    unsigned int i, count = 0;
   104	    if (!ctx) return -EINVAL;
   105	    mutex_lock(&ctx->lock);
   106	    for (i = 0; i < NV_RS_DMA_SLOTS; ++i) {
   107	        struct nv_rs_dma_slot *s = &ctx->slots[i];
   108	        if (!s->cpu) continue;
   109	        dma_free_coherent(ctx->device, s->allocated, s->cpu, s->dma);
   110	        memset(s, 0, sizeof(*s));
   111	        ++count;
   112	    }
   113	    mutex_unlock(&ctx->lock);
   114	    if (freed) *freed = count;
   115	    nv_rs_pci_dma_release(ctx->pci);
   116	    nv_rs_pci_put(ctx->pci);
   117	    kfree(ctx);
   118	    return 0;
   119	}
   120	unsigned int nv_rs_dma_context_live(struct nv_rs_dma_context *ctx)
   121	{
   122	    unsigned int i, count = 0;
   123	    if (!ctx) return 0;
   124	    mutex_lock(&ctx->lock);
   125	    for (i = 0; i < NV_RS_DMA_SLOTS; ++i)
   126	        if (ctx->slots[i].cpu) ++count;
   127	    mutex_unlock(&ctx->lock);
   128	    return count;
   129	}
   130	void nv_rs_dma_context_leaked(struct nv_rs_dma_context *ctx)
   131	{
   132	    if (!ctx) return;
   133	    dev_warn(ctx->device,
   134	             "nvidia_rs: a DMA context was dropped open with %u allocations; its memory and its PCI reference are kept\n",
   135	             nv_rs_dma_context_live(ctx));
   136	}
   137	static struct nv_rs_dma_slot *lookup(struct nv_rs_dma_context *ctx,
   138	                                     const struct nv_rs_dma_backing *backing)
   139	{
   140	    unsigned int i;
   141	    if (!backing || backing->token == 0 || backing->reserved != 0 || backing->coherent != 1)
   142	        return NULL;
   143	    for (i = 0; i < NV_RS_DMA_SLOTS; ++i) {
   144	        struct nv_rs_dma_slot *s = &ctx->slots[i];
   145	        if (s->cpu && s->token == backing->token &&
   146	            backing->cpu_token == s->token && s->bytes == backing->bytes &&
   147	            s->alignment == backing->alignment)
   148	            return s;
   149	    }
   150	    return NULL;
   151	}
   152	static bool mapping_matches(const struct nv_rs_dma_slot *s,
   153	                             const struct nv_rs_dma_mapping *mapping)
   154	{
   155	    return mapping && mapping->token == s->token && mapping->address == s->dma &&
   156	           mapping->bytes == s->bytes;
   157	}
   158	int nv_rs_dma_allocate(struct nv_rs_dma_context *ctx, u64 bytes, u64 alignment,
   159	                       struct nv_rs_dma_backing *result)
   160	{
   161	    unsigned int i;
   162	    size_t allocated;
   163	    u64 last, token;
   164	    struct nv_rs_dma_slot *s;
   165	    if (!ctx || !result || bytes == 0 || bytes > NV_RS_DMA_MAX_BYTES ||
   166	        alignment < PAGE_SIZE || alignment > NV_RS_DMA_MAX_BYTES ||
   167	        !is_power_of_2(alignment)) return -EINVAL;
   168	    allocated = max_t(size_t, (size_t)bytes, (size_t)alignment);
   169	    mutex_lock(&ctx->lock);
   170	    if (nv_rs_pci_is_removed(ctx->pci)) { mutex_unlock(&ctx->lock); return -ENODEV; }
   171	    token = allocate_token();
   172	    if (!token) { mutex_unlock(&ctx->lock); return -ENOSPC; }
   173	    for (i = 0; i < NV_RS_DMA_SLOTS && ctx->slots[i].cpu; ++i) {}
   174	    if (i == NV_RS_DMA_SLOTS) { mutex_unlock(&ctx->lock); return -ENOSPC; }
   175	    s = &ctx->slots[i];
   176	    s->cpu = dma_alloc_coherent(ctx->device, allocated, &s->dma, GFP_KERNEL);
   177	    if (!s->cpu) { mutex_unlock(&ctx->lock); return -ENOMEM; }
   178	    if (nv_rs_pci_is_removed(ctx->pci)) {
   179	        dma_free_coherent(ctx->device, allocated, s->cpu, s->dma);
   180	        memset(s, 0, sizeof(*s)); mutex_unlock(&ctx->lock); return -ENODEV;
   181	    }
   182	    if (((u64)s->dma & (alignment - 1)) ||
   183	        check_add_overflow((u64)s->dma, bytes - 1, &last) || last > ctx->mask) {
   184	        dma_free_coherent(ctx->device, allocated, s->cpu, s->dma);
   185	        memset(s, 0, sizeof(*s)); mutex_unlock(&ctx->lock); return -ERANGE;
   186	    }
   187	    s->token = token;
   188	    s->bytes = bytes; s->alignment = alignment; s->allocated = allocated; s->mapped = false;
   189	    /* Memory may contain data from earlier allocations; initialize before any
   190	     * caller can publish mappings or DMA descriptors referencing this backing. */
   191	    memset(s->cpu, 0, allocated);
   192	    *result = (struct nv_rs_dma_backing){ .token = s->token, .cpu_token = s->token,
   193	              .bytes = bytes, .alignment = alignment, .coherent = 1 };
   194	    mutex_unlock(&ctx->lock); return 0;
   195	}
   196	int nv_rs_dma_map(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   197	                  struct nv_rs_dma_mapping *result)
   198	{
   199	    struct nv_rs_dma_slot *s;
   200	    if (!ctx || !result) return -EINVAL;
   201	    mutex_lock(&ctx->lock);
   202	    if (nv_rs_pci_is_removed(ctx->pci)) { mutex_unlock(&ctx->lock); return -ENODEV; }
   203	    s = lookup(ctx, b);
   204	    if (!s || s->mapped) { mutex_unlock(&ctx->lock); return s ? -EBUSY : -EINVAL; }
   205	    /* dma_alloc_coherent already established the actual mapping. */
   206	    dma_wmb(); /* Publish initialized coherent backing before handing out DMA identity. */
   207	    s->mapped = true;
   208	    *result = (struct nv_rs_dma_mapping){.token = s->token, .address = s->dma, .bytes = s->bytes};
   209	    mutex_unlock(&ctx->lock); return 0;
   210	}
   211	static int sync_range(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   212	                      const struct nv_rs_dma_mapping *mapping, u64 offset, u64 bytes,
   213	                      bool for_device)
   214	{
   215	    struct nv_rs_dma_slot *s;
   216	    u64 end;
   217	    if (!ctx || bytes == 0 || check_add_overflow(offset, bytes, &end)) return -EINVAL;
   218	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   219	    if (!s || !s->mapped || !mapping_matches(s, mapping) || end > s->bytes) {
   220	        mutex_unlock(&ctx->lock); return -EINVAL;
   221	    }
   222	    /* Coherent memory needs no streaming DMA sync, but ordering remains explicit.
   223	     * Neither barrier waits for GPU work; caller must retain in-flight pins. */
   224	    if (for_device) dma_wmb(); else dma_rmb();
   225	    mutex_unlock(&ctx->lock); return 0;
   226	}
   227	int nv_rs_dma_sync_device(struct nv_rs_dma_context *c, const struct nv_rs_dma_backing *b,
   228	                          const struct nv_rs_dma_mapping *m, u64 o, u64 n)
   229	{ return sync_range(c, b, m, o, n, true); }
   230	int nv_rs_dma_sync_cpu(struct nv_rs_dma_context *c, const struct nv_rs_dma_backing *b,
   231	                       const struct nv_rs_dma_mapping *m, u64 o, u64 n)
   232	{ return sync_range(c, b, m, o, n, false); }
   233	int nv_rs_dma_unmap(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   234	                    const struct nv_rs_dma_mapping *mapping)
   235	{
   236	    struct nv_rs_dma_slot *s;
   237	    if (!ctx) return -EINVAL;
   238	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   239	    if (!s || !s->mapped || !mapping_matches(s, mapping)) {
   240	        mutex_unlock(&ctx->lock); return -EINVAL;
   241	    }
   242	    /* Logical unmap only: coherent mapping exists until release. No GPU or IOMMU
   243	     * quiescence is implied. The owner must remove GPU PTEs and drain work first. */
   244	    s->mapped = false;
   245	    mutex_unlock(&ctx->lock); return 0;
   246	}
   247	int nv_rs_dma_release(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b)
   248	{
   249	    struct nv_rs_dma_slot *s;
   250	    if (!ctx) return -EINVAL;
   251	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   252	    if (!s || s->mapped) { mutex_unlock(&ctx->lock); return s ? -EBUSY : -EINVAL; }
   253	    dma_free_coherent(ctx->device, s->allocated, s->cpu, s->dma);
   254	    memset(s, 0, sizeof(*s)); mutex_unlock(&ctx->lock); return 0;
   255	}
   256	
   257	int nv_rs_dma_read(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   258	                    u64 offset, void *destination, u64 bytes)
   259	{
   260	    struct nv_rs_dma_slot *s;
   261	    u64 end;
   262	    if (!ctx || (!destination && bytes) || check_add_overflow(offset, bytes, &end))
   263	        return -EINVAL;
   264	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   265	    if (!s || end > s->bytes) { mutex_unlock(&ctx->lock); return -EINVAL; }
   266	    if (bytes) {
   267	#if defined(CONFIG_ARM64) && !defined(NV_RS_DMA_HOST_FIXTURE)
   268	        dma_sync_single_for_cpu(ctx->device, s->dma + offset, (size_t)bytes, DMA_FROM_DEVICE);
   269	#endif
   270	        dma_rmb();
   271	        memcpy(destination, (char *)s->cpu + offset, (size_t)bytes);
   272	    }
   273	    mutex_unlock(&ctx->lock); return 0;
   274	}
   275	int nv_rs_dma_write(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   276	                     u64 offset, const void *source, u64 bytes)
   277	{
   278	    struct nv_rs_dma_slot *s;
   279	    u64 end;
   280	    if (!ctx || (!source && bytes) || check_add_overflow(offset, bytes, &end))
   281	        return -EINVAL;
   282	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   283	    if (!s || end > s->bytes) { mutex_unlock(&ctx->lock); return -EINVAL; }
   284	    if (bytes) {
   285	        memcpy((char *)s->cpu + offset, source, (size_t)bytes);
   286	        dma_wmb();
   287	#if defined(CONFIG_ARM64) && !defined(NV_RS_DMA_HOST_FIXTURE)
   288	        dma_sync_single_for_device(ctx->device, s->dma + offset, (size_t)bytes, DMA_TO_DEVICE);
   289	#endif
   290	    }
aichi-inquiry
darask
dsh-integration
nvdriver
open-gpu-kernel-modules-580.178.04
open-gpu-kernel-modules-595.99.02

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2450,2792p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2450	/// into them) and `-EIO` is returned.
  2451	#[inline(never)]
  2452	fn boot_gsp_rm_r595(
  2453	    lease: &GpuLease,
  2454	    boot_id: BootId,
  2455	    fw_family: GspFirmwareChipFamily,
  2456	    family: ArchFamily,
  2457	    loaded: &LoadedGspFirmware,
  2458	    level: u32,
  2459	) -> Result<(), i32> {
  2460	    let pci = lease.pci_token();
  2461	    let Some(class) = GspBootstrapClass::from_fw_family(fw_family) else {
  2462	        return Err(-95);
  2463	    };
  2464	    let _ = class;
  2465	    if !r595_bootstrap_available(fw_family) {
  2466	        return Err(-95);
  2467	    }
  2468	    // A previous boot left memory the device may still address: never re-enable mastering
  2469	    // or boot again until the GPU has been reset (stock marks it for recovery as well).
  2470	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  2471	    if r595_recovery_required(gpu_id) {
  2472	        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
  2473	    }
  2474	    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
  2475	    // anything is booted (the boot claim keeps it free until install).
  2476	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
  2477	        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
  2478	        if !pool.sessions.iter().any(|s| !s.active) {
  2479	            return Err(-12);
  2480	        }
  2481	    }
  2482	    let layout = SharedQueueLayout::silicon_default();
  2483	    let mut ws = HeapWorkspace::allocate()?;
  2484	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2485	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2486	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2487	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2488	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2489	    if let Err(e) = prepared {
  2490	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2491	        return Err(e);
  2492	    }
  2493	
  2494	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2495	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2496	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2497	    // (stock marks it so), so the latch is set even though nothing was published.
  2498	    let admitted = (|| {
  2499	        let mut guard = unsafe { lease.lock_register_io() }?;
  2500	        let mut probe = R595Host {
  2501	            regs: &mut guard,
  2502	            reg_save_area: [0; 8],
  2503	        };
  2504	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2505	            &mut probe,
  2506	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2507	        )
  2508	        .map_err(|e| {
  2509	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2510	                r595_latch_recovery(gpu_id);
  2511	            }
  2512	            status_errno(e)
  2513	        })
  2514	    })();
  2515	    if let Err(e) = admitted {
  2516	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2517	        return Err(e);
  2518	    }
  2519	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2520	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2521	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2522	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2523	        return Err(-5);
  2524	    }
  2525	    let mut touched = false;
  2526	    let mut cot_sent = false;
  2527	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2528	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  2529	    let mut halted = false;
  2530	    let mut clock_boost = false;
  2531	    let res = (|| {
  2532	        let mut guard = unsafe { lease.lock_register_io() }?;
  2533	        {
  2534	            let mut probe = R595Host {
  2535	                regs: &mut guard,
  2536	                reg_save_area: [0; 8],
  2537	            };
  2538	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  2539	            let st = ws.as_mut();
  2540	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  2541	                &mut probe,
  2542	                &mut st.r595_fsp_pkt,
  2543	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2544	            );
  2545	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  2546	                clock_boost as u8;
  2547	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  2548	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  2549	                .map_err(status_errno)?;
  2550	        }
  2551	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  2552	            // An unreadable FB-size register must not size the WPR heap.
  2553	            match guard.read(a) {
  2554	                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
  2555	                _ => Err(NvStatus(0x40)),
  2556	            }
  2557	        })
  2558	        .map_err(status_errno)?;
  2559	        let state = ws.as_mut();
  2560	        let payload = payload_boot_dma(state)?;
  2561	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  2562	        let cfg = GspBootConfig {
  2563	            boot_id,
  2564	            fb_size,
  2565	            wpr_meta_dma: wpr.mapping.address,
  2566	            radix3_elf_dma: payload.0,
  2567	            bootloader_dma: payload.3 .0,
  2568	            bootloader_size: payload.3 .1,
  2569	            signature_dma: payload.1,
  2570	            crash_report_dma: payload.2,
  2571	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
  2572	            ring_pages: GSP_RING_PAGES,
  2573	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  2574	            confidential_compute: false,
  2575	        };
  2576	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  2577	            .map_err(status_errno)?;
  2578	        state
  2579	            .wpr_meta
  2580	            .write_le_bytes(&mut state.wpr_bytes)
  2581	            .ok_or(-22)?;
  2582	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  2583	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  2584	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  2585	        let mut mem = DmaQueueMem {
  2586	            dma: &mut dma,
  2587	            buf: state.r595_queue.as_ref(),
  2588	            pages: &state.r595_queue_pages,
  2589	            len: layout.total_bytes() as usize,
  2590	        };
  2591	        let mut host = R595Host {
  2592	            regs: &mut guard,
  2593	            reg_save_area: [0; 8],
  2594	        };
  2595	        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
  2596	            system_info: &state.r595_sysinfo,
  2597	            registry: &state.r595_registry[..state.r595_registry_len],
  2598	        };
  2599	        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
  2600	            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
  2601	            fmc_hash384: fmc.hash384,
  2602	            fmc_signature: fmc.signature,
  2603	            fmc_public_key: fmc.public_key,
  2604	            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
  2605	            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
  2606	            app_version: 0,
  2607	            clock_boost_supported: clock_boost,
  2608	            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
  2609	        };
  2610	        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
  2611	            inp,
  2612	            pkt: &mut state.r595_fsp_pkt,
  2613	            cot: &mut state.r595_cot,
  2614	            touched: false,
  2615	            diag: Default::default(),
  2616	            cot_sent: false,
  2617	        };
  2618	        let ran = execute_gsp_boot_r595(
  2619	            &mut host,
  2620	            &mut bootstrap,
  2621	            rpcs,
  2622	            &mut state.r595_q,
  2623	            &mut mem,
  2624	            &layout,
  2625	            &mut state.r595_elem,
  2626	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  2627	        );
  2628	        touched = bootstrap.touched;
  2629	        cot_sent = bootstrap.cot_sent;
  2630	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  2631	            note_gb20x_diag(pci, &bootstrap.diag);
  2632	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  2633	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  2634	                r595_latch_recovery(gpu_id);
  2635	            }
  2636	        }
  2637	        let done = ran.map_err(status_errno)?;
  2638	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  2639	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  2640	        // rest, as stock does; the unload below runs either way.
  2641	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  2642	            sequence: done.next_rpc_sequence,
  2643	            fatal: false,
  2644	        };
  2645	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  2646	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  2647	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  2648	            &mut host,
  2649	            &mut state.r595_q,
  2650	            &mut mem,
  2651	            &mut state.r595_elem,
  2652	            &mut rpc,
  2653	            &mut state.r595_guest_info,
  2654	            send,
  2655	            reply,
  2656	        )
  2657	        .and_then(|(major, minor)| {
  2658	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  2659	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  2660	                &mut host,
  2661	                &mut state.r595_q,
  2662	                &mut mem,
  2663	                &mut state.r595_elem,
  2664	                &mut rpc,
  2665	                send,
  2666	                reply,
  2667	                &mut state.r595_static_info,
  2668	            )
  2669	        });
  2670	        let info = &state.r595_static_info;
  2671	        match &post_init {
  2672	            Ok(()) => unsafe {
  2673	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  2674	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  2675	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  2676	            },
  2677	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  2678	        }
  2679	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  2680	            keep = Some(rpc);
  2681	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  2682	            return Ok(());
  2683	        }
  2684	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  2685	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  2686	        // awaited. A clean halt lets the buffers go back.
  2687	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  2688	            &mut host,
  2689	            &mut state.r595_q,
  2690	            &mut mem,
  2691	            &mut state.r595_elem,
  2692	            &mut rpc,
  2693	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  2694	        );
  2695	        halted = unloaded.halted;
  2696	        unloaded.status.map_err(status_errno)?;
  2697	        post_init.map_err(status_errno)?;
  2698	        unsafe {
  2699	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  2700	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  2701	        }
  2702	        Ok(())
  2703	    })();
  2704	
  2705	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  2706	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  2707	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  2708	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  2709	    if let (Some(rpc), Ok(())) = (keep, &res) {
  2710	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  2711	        return Ok(());
  2712	    }
  2713	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  2714	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  2715	    // stock attempts it and only logs a failure.
  2716	    if clock_boost {
  2717	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  2718	            let mut host = R595Host {
  2719	                regs: &mut guard,
  2720	                reg_save_area: [0; 8],
  2721	            };
  2722	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  2723	                &mut host,
  2724	                &mut ws.as_mut().r595_fsp_pkt,
  2725	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2726	            )
  2727	            .is_err()
  2728	            {
  2729	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  2730	            }
  2731	        }
  2732	    }
  2733	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  2734	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  2735	    let _ = touched;
  2736	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  2737	        cot_sent,
  2738	        halted,
  2739	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  2740	        cot_sent && !halted && stop_gsp_engine(lease, family),
  2741	    );
  2742	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  2743	        // A cleanup failure keeps everything owned (parked) and fails the attempt.
  2744	        if !retire_r595(gpu_id, pci, ws, dma) {
  2745	            return Err(-5);
  2746	        }
  2747	    } else {
  2748	        // The COT may have been published and the halt is unconfirmed: contain (no new
  2749	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  2750	        // BME clear is noted; the memory stays owned either way.
  2751	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2752	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2753	        }
  2754	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  2755	        park_r595(gpu_id, ws, dma);
  2756	        return Err(-5);
  2757	    }
  2758	    match res {
  2759	        // Without a live R595 session the boot was torn down again.
  2760	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  2761	        other => other,
  2762	    }
  2763	}
  2764	
  2765	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  2766	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
  2767	/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
  2768	/// at boot entry under the R595 boot claim.
  2769	#[inline(never)]
  2770	fn install_r595_session(
  2771	    gpu_id: u32,
  2772	    pci: *mut c_void,
  2773	    family: ArchFamily,
  2774	    ws: HeapWorkspace,
  2775	    dma: LinuxDma,
  2776	    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
  2777	    clock_boost: bool,
  2778	) {
  2779	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  2780	    let Some(slot) = pool.sessions.iter_mut().find(|s| !s.active) else {
  2781	        // Unreachable: checked at entry. Never free memory a running GSP addresses.
  2782	        park_r595(gpu_id, ws, dma);
  2783	        return;
  2784	    };
  2785	    slot.active = true;
  2786	    slot.gpu_id = gpu_id;
  2787	    slot.pci = pci;
  2788	    slot.family = family;
  2789	    slot.engine = GspRpcEngine::new(RingIndices::new(GSP_RING_PAGES), GSP_RPC_POLL_ITERS);
  2790	    slot.workspace = ws.into_raw();
  2791	    slot.dma = Some(dma);
  2792	    let dma_ptr: *mut LinuxDma = match slot.dma.as_mut() {

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1380,1515p;1630,1775p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1380	
  1381	    /// R595 live session: `kgspUnloadRm` over `msgq` (no RPC once fatal), FSP clock-boost
  1382	    /// disable, then release on a valid halt or park otherwise (bus mastering cleared,
  1383	    /// recovery latched), exactly as the boot path decides.
  1384	    #[inline(never)]
  1385	    fn teardown_r595(&mut self) {
  1386	        let link = self.engine.r595;
  1387	        let ws = self.workspace;
  1388	        let Some(mut dma) = self.dma.take() else {
  1389	            return;
  1390	        };
  1391	        let mut host = GspPciHost {
  1392	            pci: self.pci,
  1393	            reg_save_area: [0; 8],
  1394	            queue: None,
  1395	        };
  1396	        let mut rpc = link.rpc;
  1397	        let unloaded = {
  1398	            let (q, elem, queue, pages) = unsafe {
  1399	                (
  1400	                    &mut (*ws).r595_q,
  1401	                    &mut (*ws).r595_elem,
  1402	                    (*ws).r595_queue.as_ref(),
  1403	                    &(*ws).r595_queue_pages,
  1404	                )
  1405	            };
  1406	            let mut mem = DmaQueueMem {
  1407	                dma: &mut dma,
  1408	                buf: queue,
  1409	                pages,
  1410	                len: (R595_QUEUE_PAGES as usize) * 0x1000,
  1411	            };
  1412	            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  1413	                &mut host,
  1414	                q,
  1415	                &mut mem,
  1416	                elem,
  1417	                &mut rpc,
  1418	                nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  1419	            )
  1420	        };
  1421	        if link.clock_boost {
  1422	            let _ = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  1423	                &mut host,
  1424	                unsafe { &mut (*ws).r595_fsp_pkt },
  1425	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  1426	            );
  1427	        }
  1428	        let note_val = match unloaded.status {
  1429	            Ok(()) => 0,
  1430	            Err(s) => 0x8000_0000 | s.0,
  1431	        };
  1432	        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1433	        let decision =
  1434	            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
  1435	        let owned = HeapWorkspace(unsafe { NonNull::new_unchecked(ws) });
  1436	        self.workspace = ptr::null_mut();
  1437	        self.engine.r595 = R595Link::NONE;
  1438	        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  1439	            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
  1440	        } else {
  1441	            if unsafe { nv_rs_bus_master_off(self.pci) } != 0 {
  1442	                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  1443	            }
  1444	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  1445	            park_r595(self.gpu_id, owned, dma);
  1446	        }
  1447	        self.active = false;
  1448	        self.gpu_id = 0;
  1449	        self.pci = ptr::null_mut();
  1450	    }
  1451	
  1452	    #[inline(never)]
  1453	    fn teardown(&mut self) {
  1454	        if self.active && !self.engine.r595.ws.is_null() && !self.pci.is_null() {
  1455	            self.teardown_r595();
  1456	            return;
  1457	        }
  1458	        if self.active && !self.pci.is_null() && !self.workspace.is_null() {
  1459	            let queue = match (
  1460	                self.dma.as_mut(),
  1461	                self.cmdq_dma.as_ref(),
  1462	                self.msgq_dma.as_ref(),
  1463	            ) {
  1464	                (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
  1465	                    dma,
  1466	                    cmdq,
  1467	                    msgq,
  1468	                }),
  1469	                _ => None,
  1470	            };
  1471	            let mut host = GspPciHost {
  1472	                pci: self.pci,
  1473	                reg_save_area: [0; 8],
  1474	                queue,
  1475	            };
  1476	            let ws = unsafe { &mut *self.workspace };
  1477	            let st = self.engine.unloading_guest_driver(
  1478	                &mut host,
  1479	                &mut ws.cmdq,
  1480	                &mut ws.msgq,
  1481	                &mut ws.scratch,
  1482	                &mut ws.tx_payload,
  1483	                &mut ws.rx_payload,
  1484	                false,
  1485	                false,
  1486	                0,
  1487	            );
  1488	            let note_val = match st {
  1489	                Ok(s) => s.0,
  1490	                Err(s) => 0x8000_0000 | s.0,
  1491	            };
  1492	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1493	        }
  1494	        // `kgspTeardown_TU102` resets the GSP before FWSEC-SB and Booter Unload, so the
  1495	        // engine can no longer write through the addresses it was handed before anything
  1496	        // it addressed is torn down. A failed `UNLOADING_GUEST_DRIVER` leaves GSP-RM
  1497	        // running, which is exactly when that ordering matters.
  1498	        let engine_stopped = if self.pci.is_null() || !reset_gsp_falcon_applies_to(self.family) {
  1499	            false
  1500	        } else {
  1501	            let mut host = GspPciHost {
  1502	                pci: self.pci,
  1503	                reg_save_area: [0; 8],
  1504	                queue: None,
  1505	            };
  1506	            reset_gsp_falcon(&mut host).is_ok()
  1507	        };
  1508	        if let Some(mut dma) = self.dma.take() {
  1509	            if engine_stopped {
  1510	                if let Some(b) = self.bootloader_dma.take() {
  1511	                    b.release(&mut dma);
  1512	                }
  1513	                if let Some(b) = self.crash_report_dma.take() {
  1514	                    b.release(&mut dma);
  1515	                }
  1630	                }
  1631	                if let Some(b) = state.radix3_dma.take() {
  1632	                    b.release(&mut dma);
  1633	                }
  1634	                release_radix3_data(&mut state.radix3_data, &mut dma);
  1635	                msgq_dma.release(&mut dma);
  1636	                cmdq_dma.release(&mut dma);
  1637	                wpr_dma.release(&mut dma);
  1638	                let _ = dma.close_in_place();
  1639	            }
  1640	            return Err(-12);
  1641	        };
  1642	        slot.active = true;
  1643	        slot.gpu_id = gpu_id;
  1644	        slot.pci = pci;
  1645	        slot.family = family;
  1646	        slot.engine = GspRpcEngine::new(indices, GSP_RPC_POLL_ITERS);
  1647	        {
  1648	            let state = workspace.as_mut();
  1649	            slot.radix3_dma = state.radix3_dma.take();
  1650	            for (dst, src) in slot.radix3_data.iter_mut().zip(state.radix3_data.iter_mut()) {
  1651	                *dst = src.take();
  1652	            }
  1653	            slot.signature_dma = state.signature_dma.take();
  1654	            slot.crash_report_dma = state.crash_report_dma.take();
  1655	            slot.bootloader_dma = state.bootloader_dma.take();
  1656	        }
  1657	        slot.workspace = workspace.into_raw();
  1658	        slot.dma = Some(dma);
  1659	        slot.wpr_dma = Some(wpr_dma);
  1660	        slot.cmdq_dma = Some(cmdq_dma);
  1661	        slot.msgq_dma = Some(msgq_dma);
  1662	        Ok(())
  1663	    }
  1664	}
  1665	
  1666	static mut GSP_SESSIONS: GspSessionPool = GspSessionPool::new();
  1667	
  1668	/// R595 boot memory that FSP / GSP-FMC may still address after a failed boot whose stop
  1669	/// could not be confirmed. Clearing bus mastering only stops new requests; it does not
  1670	/// prove earlier transactions drained, and the IOMMU mapping stays live. So the memory is
  1671	/// never freed here: it stays owned (reachable) until a verified reset, and the GPU is
  1672	/// latched "recovery required" so no later open re-enables mastering or boots again.
  1673	struct ParkedR595 {
  1674	    gpu_id: u32,
  1675	    active: bool,
  1676	    workspace: *mut GspWorkspace,
  1677	    dma: Option<LinuxDma>,
  1678	}
  1679	
  1680	const MAX_PARKED_R595: usize = 4;
  1681	static mut R595_PARKED: [ParkedR595; MAX_PARKED_R595] = [const {
  1682	    ParkedR595 {
  1683	        gpu_id: 0,
  1684	        active: false,
  1685	        workspace: ptr::null_mut(),
  1686	        dma: None,
  1687	    }
  1688	}; MAX_PARKED_R595];
  1689	
  1690	/// GPUs that need a reset before another R595 boot (`gpu_id + 1`; 0 = free slot). Kept
  1691	/// apart from the parking table so the latch survives even when no parking slot is left;
  1692	/// an overflow refuses every R595 boot.
  1693	static R595_RECOVERY: [core::sync::atomic::AtomicU32; 16] =
  1694	    [const { core::sync::atomic::AtomicU32::new(0) }; 16];
  1695	static R595_RECOVERY_OVERFLOW: core::sync::atomic::AtomicBool =
  1696	    core::sync::atomic::AtomicBool::new(false);
  1697	/// One R595 boot at a time, claimed before the firmware request: serialises the latch
  1698	/// check, the boot and `R595_PARKED` across GPUs and entry paths.
  1699	static R595_BOOT_BUSY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
  1700	
  1701	struct R595BootClaim;
  1702	
  1703	impl R595BootClaim {
  1704	    fn take() -> Option<Self> {
  1705	        use core::sync::atomic::Ordering;
  1706	        R595_BOOT_BUSY
  1707	            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
  1708	            .ok()
  1709	            .map(|_| Self)
  1710	    }
  1711	}
  1712	
  1713	impl Drop for R595BootClaim {
  1714	    fn drop(&mut self) {
  1715	        R595_BOOT_BUSY.store(false, core::sync::atomic::Ordering::Release);
  1716	    }
  1717	}
  1718	
  1719	/// Latches "reset required" for `gpu_id`.
  1720	fn r595_latch_recovery(gpu_id: u32) {
  1721	    use core::sync::atomic::Ordering;
  1722	    let key = gpu_id.wrapping_add(1);
  1723	    if R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key) {
  1724	        return;
  1725	    }
  1726	    for s in R595_RECOVERY.iter() {
  1727	        if s.compare_exchange(0, key, Ordering::AcqRel, Ordering::Acquire).is_ok() {
  1728	            return;
  1729	        }
  1730	    }
  1731	    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
  1732	}
  1733	
  1734	/// Whether `gpu_id` needs a reset before any new R595 boot.
  1735	fn r595_recovery_required(gpu_id: u32) -> bool {
  1736	    use core::sync::atomic::Ordering;
  1737	    let key = gpu_id.wrapping_add(1);
  1738	    R595_RECOVERY_OVERFLOW.load(Ordering::Acquire)
  1739	        || R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key)
  1740	}
  1741	
  1742	/// Keeps `ws` and `dma` alive for `gpu_id`. With no free slot they are leaked on purpose
  1743	/// (still never freed under a possibly live device).
  1744	#[inline(never)]
  1745	fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma) {
  1746	    r595_latch_recovery(gpu_id);
  1747	    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
  1748	    match parked.iter_mut().find(|p| !p.active) {
  1749	        Some(slot) => {
  1750	            slot.gpu_id = gpu_id;
  1751	            slot.active = true;
  1752	            slot.workspace = ws.into_raw();
  1753	            slot.dma = Some(dma);
  1754	        }
  1755	        None => {
  1756	            let _ = ws.into_raw();
  1757	            mem::forget(dma);
  1758	        }
  1759	    }
  1760	}
  1761	
  1762	/// Returns `true` if `gpu_id` (or any GPU when `gpu_id == 0`) has an active live GSP-RM RPC session.
  1763	pub fn has_active_session(gpu_id: u32) -> bool {
  1764	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_active(gpu_id) }
  1765	}
  1766	
  1767	/// Returns `true` if `gpu_id` (exact match, `0` included) has an active live GSP-RM
  1768	/// session. `nv_rs_gpu_first_open` uses it to reuse a session instead of booting GSP a
  1769	/// second time for a GPU that already owns one.
  1770	pub fn has_session_for(gpu_id: u32) -> bool {
  1771	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_session(gpu_id) }
  1772	}
  1773	
  1774	/// Returns `true` if any Turing–Blackwell GPU has an active live GSP-RM RPC session.
  1775	pub fn any_active_session() -> bool {

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2835,2940p;3020,3170p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2130,2380p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2835	    // it. Booting again would hand GSP a second set of payload addresses, and
  2836	    // `GspSessionPool::install` would then tear down (reset included) the session it had
  2837	    // just created, publishing a session whose engine is stopped.
  2838	    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
  2839	        return Ok(());
  2840	    }
  2841	
  2842	    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
  2843	    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
  2844	    if gsp_abi() == GspAbiVersion::R595
  2845	        && !r595_bootstrap_available(fw_family)
  2846	    {
  2847	        return Err(-95);
  2848	    }
  2849	    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
  2850	    // decided before the firmware request and held until the boot returns.
  2851	    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
  2852	        let claim = R595BootClaim::take().ok_or(-16)?;
  2853	        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
  2854	            return Err(-16);
  2855	        }
  2856	        Some(claim)
  2857	    } else {
  2858	        None
  2859	    };
  2860	
  2861	    // Request firmware in sleepable process context before locking registers.
  2862	    let loaded = match unsafe { LoadedGspFirmware::request(pci, fw_family) } {
  2863	        Ok(fw) => {
  2864	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
  2865	            fw
  2866	        }
  2867	        Err(err) => {
  2868	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
  2869	            return Err(err);
  2870	        }
  2871	    };
  2872	
  2873	    if gsp_abi() == GspAbiVersion::R595 {
  2874	        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
  2875	    }
  2876	
  2877	    let mut ws = HeapWorkspace::allocate()?;
  2878	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2879	    let wpr_dma = DmaBuffer::allocate(&mut dma, GSP_WPR_META_DMA_BYTES)?;
  2880	    let cmdq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
  2881	        Ok(b) => b,
  2882	        Err(e) => {
  2883	            wpr_dma.release(&mut dma);
  2884	            let _ = dma.close_in_place();
  2885	            return Err(e);
  2886	        }
  2887	    };
  2888	    let msgq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
  2889	        Ok(b) => b,
  2890	        Err(e) => {
  2891	            cmdq_dma.release(&mut dma);
  2892	            wpr_dma.release(&mut dma);
  2893	            let _ = dma.close_in_place();
  2894	            return Err(e);
  2895	        }
  2896	    };
  2897	
  2898	    // `kgspCreateRadix3` / `_kgspCreateSignatureMemdesc` / CrashCat each get their own
  2899	    // sysmem buffer; none of them may alias the command or message queue. The buffers are
  2900	    // owned by the heap workspace, which also keeps this frame small.
  2901	    if let Err(e) = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id) {
  2902	        msgq_dma.release(&mut dma);
  2903	        cmdq_dma.release(&mut dma);
  2904	        wpr_dma.release(&mut dma);
  2905	        let _ = dma.close_in_place();
  2906	        return Err(e);
  2907	    }
  2908	
  2909	    // Set once the register lease is held: from that point the boot may have handed GSP a
  2910	    // payload address, so the buffers can only be released after a confirmed reset.
  2911	    let mut bootstrap_begun = false;
  2912	    let outcome_res = (|| {
  2913	        let mut guard = unsafe { lease.lock_register_io() }?;
  2914	        bootstrap_begun = true;
  2915	        if unsafe { nv_rs_unlock_ada_tensor() } {
  2916	            use nv_rs_core::gpu::ada_tensor_unlock::{try_unlock_ada_tensor, AdaUnlockStatus};
  2917	            let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  2918	            match try_unlock_ada_tensor(&mut guard) {
  2919	                AdaUnlockStatus::Unlocked {
  2920	                    ss0_after,
  2921	                    ss1_after,
  2922	                    ..
  2923	                } => unsafe {
  2924	                    nv_rs_ada_tensor_unlock_log(gpu_id, 1, 0, ss0_after, ss1_after);
  2925	                },
  2926	                AdaUnlockStatus::AlreadyUnlocked => unsafe {
  2927	                    nv_rs_ada_tensor_unlock_log(gpu_id, 2, 0, 0, 0);
  2928	                },
  2929	                AdaUnlockStatus::PlmLocked { plm } => unsafe {
  2930	                    nv_rs_ada_tensor_unlock_log(gpu_id, 3, plm, 0, 0);
  2931	                },
  2932	                AdaUnlockStatus::UnsupportedArch { arch } => unsafe {
  2933	                    nv_rs_ada_tensor_unlock_log(gpu_id, 4, arch, 0, 0);
  2934	                },
  2935	                AdaUnlockStatus::BusError => unsafe {
  2936	                    nv_rs_ada_tensor_unlock_log(gpu_id, 5, 0, 0, 0);
  2937	                },
  2938	            }
  2939	        }
  2940	        let fb_mb = guard.read(REG_PFB_CSTATUS).unwrap_or(0) & 0x00ff_ffff;
  3020	            if let Some(session) = pool
  3021	                .sessions
  3022	                .iter_mut()
  3023	                .find(|s| s.active && s.gpu_id == gpu_id)
  3024	            {
  3025	                if !session.workspace.is_null() {
  3026	                    let ws = unsafe { &mut *session.workspace };
  3027	                    let reg_cfg = nv_rs_core::gpu::gsp_rpc::GspUnlockRegistryConfig {
  3028	                        enable_resizable_bar: true,
  3029	                        enable_dyn_bar1_p2p: unsafe { nv_rs_dyn_bar1_p2p() },
  3030	                        unpriv_profiling: unsafe { nv_rs_unpriv_profiling() },
  3031	                        disable_ecc: unsafe { nv_rs_disable_ecc() },
  3032	                    };
  3033	                    if let Ok(reg_len) = nv_rs_core::gpu::gsp_rpc::pack_unlock_registry(
  3034	                        reg_cfg,
  3035	                        &mut ws.tx_payload,
  3036	                    ) {
  3037	                        let queue = match (
  3038	                            session.dma.as_mut(),
  3039	                            session.cmdq_dma.as_ref(),
  3040	                            session.msgq_dma.as_ref(),
  3041	                        ) {
  3042	                            (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
  3043	                                dma,
  3044	                                cmdq,
  3045	                                msgq,
  3046	                            }),
  3047	                            _ => None,
  3048	                        };
  3049	                        let mut host = GspPciHost {
  3050	                            pci: session.pci,
  3051	                            reg_save_area: [0; 8],
  3052	                            queue,
  3053	                        };
  3054	                        let _ = session.engine.rpc_call(
  3055	                            &mut host,
  3056	                            &mut ws.cmdq,
  3057	                            &mut ws.msgq,
  3058	                            &mut ws.scratch,
  3059	                            func::SET_REGISTRY,
  3060	                            &ws.tx_payload[..reg_len],
  3061	                            &mut ws.rx_payload,
  3062	                            0,
  3063	                        );
  3064	                    }
  3065	                }
  3066	            }
  3067	            Ok(())
  3068	        }
  3069	        res => {
  3070	            // A GSP that failed to boot, or booted but will not be kept, may still be
  3071	            // running with the CrashCat/radix3/signature addresses in its registers.
  3072	            // Stop it before handing those pages back to the allocator, or the device
  3073	            // can write into memory the kernel has already reused. A failure that never
  3074	            // reached the register lease cannot have handed GSP anything, so it releases
  3075	            // without a reset instead of leaking when the lock has been lost for good.
  3076	            if !bootstrap_begun || stop_gsp_engine(lease, family) {
  3077	                let state = ws.as_mut();
  3078	                if let Some(b) = state.bootloader_dma.take() {
  3079	                    b.release(&mut dma);
  3080	                }
  3081	                if let Some(b) = state.crash_report_dma.take() {
  3082	                    b.release(&mut dma);
  3083	                }
  3084	                if let Some(b) = state.signature_dma.take() {
  3085	                    b.release(&mut dma);
  3086	                }
  3087	                if let Some(b) = state.radix3_dma.take() {
  3088	                    b.release(&mut dma);
  3089	                }
  3090	                release_radix3_data(&mut state.radix3_data, &mut dma);
  3091	                msgq_dma.release(&mut dma);
  3092	                cmdq_dma.release(&mut dma);
  3093	                wpr_dma.release(&mut dma);
  3094	                let _ = dma.close_in_place();
  3095	            }
  3096	            // With no confirmation that the engine stopped, every payload buffer stays
  3097	            // allocated: leaking them is preferable to a device writing into pages the
  3098	            // kernel has already reused.
  3099	            res.map(|_| ())
  3100	        }
  3101	    }
  3102	}
  3103	
  3104	#[cfg(test)]
  3105	mod tests {
  3106	    use super::*;
  3107	    use nv_rs_core::gpu::gsp_rpc::{
  3108	        cmdq_head_reg, msgq_head_reg, pack_message, unpack_message, AllocRootPayload,
  3109	        ContinuationSplitter, NV_PGSP_CMDQ_TAIL_0, NV_PGSP_MSGQ_TAIL_0,
  3110	    };
  3111	
  3112	    /// Pure mock BAR0 + sequencer host for unit-testing `GspRpcEngine` round-trips.
  3113	    struct MockGspHost {
  3114	        regs: [u32; 64],
  3115	    }
  3116	
  3117	    impl MockGspHost {
  3118	        fn new() -> Self {
  3119	            Self { regs: [0; 64] }
  3120	        }
  3121	
  3122	        fn idx(offset: u32) -> usize {
  3123	            ((offset >> 2) & 63) as usize
  3124	        }
  3125	
  3126	        fn set_reg(&mut self, offset: u32, val: u32) {
  3127	            self.regs[Self::idx(offset)] = val;
  3128	        }
  3129	    }
  3130	
  3131	    impl RegisterIo for MockGspHost {
  3132	        fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
  3133	            Ok(self.regs[Self::idx(offset)])
  3134	        }
  3135	
  3136	        fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
  3137	            self.regs[Self::idx(offset)] = value;
  3138	            Ok(())
  3139	        }
  3140	    }
  3141	
  3142	    impl SequencerHost for MockGspHost {
  3143	        fn delay_us(&mut self, _us: u32) {}
  3144	        fn store_reg(&mut self, _index: u32, _value: u32) -> Result<(), NvStatus> {
  3145	            Ok(())
  3146	        }
  3147	        fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
  3148	            Ok(())
  3149	        }
  3150	    }
  3151	
  3152	    fn push_gsp_reply(
  3153	        host: &mut MockGspHost,
  3154	        msgq: &mut [u8],
  3155	        msgq_head: &mut u32,
  3156	        func_id: u32,
  3157	        start_seq: u32,
  3158	        status: u32,
  3159	        payload: &[u8],
  3160	    ) {
  3161	        let mut split = ContinuationSplitter::new(
  3162	            func_id,
  3163	            payload,
  3164	            start_seq,
  3165	            0,
  3166	            GSP_PACKET_MAX_RPC_BYTES,
  3167	        )
  3168	        .unwrap();
  3169	        let mut frame = [0u8; MSG_PAGE_BYTES];
  3170	        let mut first = true;

 succeeded in 0ms:
  2130	}
  2131	
  2132	/// Releases every buffer the R595 boot allocated, payloads included. Returns `false` if
  2133	/// any buffer failed to release; those stay in their workspace slots (Codex J13), so the
  2134	/// caller must keep the workspace and its DMA context (`retire_r595`).
  2135	#[inline(never)]
  2136	fn release_r595(ws: &mut GspWorkspace, dma: &mut LinuxDma) -> bool {
  2137	    // One at a time: gathering the `Option<DmaBuffer>`s in an array costs a 1.2 KiB frame
  2138	    // and a `memcpy`.
  2139	    let mut ok = release_slot(&mut ws.r595_queue, dma);
  2140	    for slot in ws.r595_queue_pages.iter_mut() {
  2141	        ok &= release_slot(slot, dma);
  2142	    }
  2143	    ok &= release_slot(&mut ws.r595_libos, dma);
  2144	    ok &= release_slot(&mut ws.r595_rmargs, dma);
  2145	    ok &= release_slot(&mut ws.r595_state_monitor, dma);
  2146	    ok &= release_slot(&mut ws.r595_wpr, dma);
  2147	    ok &= release_slot(&mut ws.r595_fmc_image, dma);
  2148	    ok &= release_slot(&mut ws.r595_fmc_params, dma);
  2149	    ok &= release_slot(&mut ws.r595_notify, dma);
  2150	    ok &= release_slot(&mut ws.bootloader_dma, dma);
  2151	    ok &= release_slot(&mut ws.crash_report_dma, dma);
  2152	    ok &= release_slot(&mut ws.signature_dma, dma);
  2153	    ok &= release_slot(&mut ws.radix3_dma, dma);
  2154	    for slot in ws.r595_logs.iter_mut() {
  2155	        ok &= release_slot(slot, dma);
  2156	    }
  2157	    for slot in ws.radix3_data.iter_mut() {
  2158	        ok &= release_slot(slot, dma);
  2159	    }
  2160	    ok
  2161	}
  2162	
  2163	/// Frees an R595 boot's memory once nothing on the device can address it (COT never sent,
  2164	/// or GSP confirmed halted). Any buffer that fails to release, or a DMA context that fails
  2165	/// to close, keeps the whole workspace and context owned in the parking table (latching
  2166	/// recovery) instead of dropping descriptors or leaking an open context unowned.
  2167	/// Returns whether everything was freed.
  2168	#[inline(never)]
  2169	fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
  2170	    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
  2171	        drop(ws);
  2172	        return true;
  2173	    }
  2174	    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
  2175	    park_r595(gpu_id, ws, dma);
  2176	    false
  2177	}
  2178	
  2179	/// Allocates and fills the R595 boot memory (steps 1–2 of `gsp_boot_r595`): queue block,
  2180	/// LibOS init arguments, `RMARGS`, log buffers. Leaves the CPU queue state in
  2181	/// `ws.r595_q` and the bus addresses in `ws.r595_addrs`.
  2182	#[inline(never)]
  2183	fn prepare_r595_dma(
  2184	    ws: &mut GspWorkspace,
  2185	    dma: &mut LinuxDma,
  2186	    fw_family: GspFirmwareChipFamily,
  2187	    layout: &SharedQueueLayout,
  2188	) -> Result<(), i32> {
  2189	    let v = LibosVersion::for_family(fw_family).ok_or(-95)?;
  2190	    ws.r595_wpr = Some(DmaBuffer::allocate(dma, GSP_WPR_META_DMA_BYTES)?);
  2191	    if layout.total_bytes() != (R595_QUEUE_PAGES as u64) * 0x1000 {
  2192	        return Err(-22);
  2193	    }
  2194	    // Contiguous first; under DMA32 pressure fall back to single pages, as stock does.
  2195	    match DmaBuffer::allocate(dma, layout.total_bytes()) {
  2196	        Ok(b) => ws.r595_queue = Some(b),
  2197	        Err(_) => {
  2198	            for i in 0..R595_QUEUE_PAGES {
  2199	                ws.r595_queue_pages[i] = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2200	            }
  2201	        }
  2202	    }
  2203	    ws.r595_libos = Some(DmaBuffer::allocate(dma, LIBOS_INIT_ARGS_BYTES as u64)?);
  2204	    ws.r595_rmargs = Some(DmaBuffer::allocate(
  2205	        dma,
  2206	        nv_rs_core::gpu::gsp_boot_args::RMARGS_BYTES,
  2207	    )?);
  2208	    ws.r595_addrs.logs = [0; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
  2209	    for (i, r) in log_regions(v).enumerate() {
  2210	        // Owned by the workspace before anything can fail, so `release_r595` finds it.
  2211	        ws.r595_logs[i] = Some(DmaBuffer::allocate(dma, r.size)?);
  2212	        let Some(b) = ws.r595_logs[i].as_ref() else {
  2213	            return Err(-12);
  2214	        };
  2215	        // `_setupLogBufferBaremetal`: word 1 holds the buffer's own bus address.
  2216	        let mut head = [0u8; 16];
  2217	        head[8..16].copy_from_slice(&b.mapping.address.to_le_bytes());
  2218	        unsafe { dma.write_backing(&b.backing, 0, &head) }.map_err(|e| e.0)?;
  2219	        ws.r595_addrs.logs[i] = b.mapping.address;
  2220	    }
  2221	    // `kgspAllocRmStateMonitorBuffer`: one 4 KiB page, described in RMARGS. Stock only
  2222	    // logs an allocation failure and boots with (0, 0) in RMARGS; so does this.
  2223	    ws.r595_state_monitor = DmaBuffer::allocate(dma, 0x1000).ok();
  2224	    ws.r595_addrs.state_monitor = ws
  2225	        .r595_state_monitor
  2226	        .as_ref()
  2227	        .map_or(0, |b| b.mapping.address);
  2228	    let (Some(libos), Some(rmargs)) = (ws.r595_libos.as_ref(), ws.r595_rmargs.as_ref()) else {
  2229	        return Err(-12);
  2230	    };
  2231	    let queue = ws.r595_queue.as_ref();
  2232	    let page0 = match queue {
  2233	        Some(q) => q.mapping.address,
  2234	        None => ws.r595_queue_pages[0].as_ref().ok_or(-12)?.mapping.address,
  2235	    };
  2236	    ws.r595_addrs.queue_block = page0;
  2237	    ws.r595_addrs.libos_args = libos.mapping.address;
  2238	    ws.r595_addrs.rmargs = rmargs.mapping.address;
  2239	    {
  2240	        let pages = &ws.r595_queue_pages;
  2241	        let page_pa = |i: u64| match queue {
  2242	            Some(q) => q.mapping.address + i * 0x1000,
  2243	            None => pages
  2244	                .get(i as usize)
  2245	                .and_then(|p| p.as_ref())
  2246	                .map_or(0, |p| p.mapping.address),
  2247	        };
  2248	        let mut mem = DmaQueueMem {
  2249	            dma,
  2250	            buf: queue,
  2251	            pages,
  2252	            len: layout.total_bytes() as usize,
  2253	        };
  2254	        nv_rs_core::gpu::gsp_boot_r595::prepare_r595_boot_memory_paged(
  2255	            fw_family,
  2256	            layout,
  2257	            &ws.r595_addrs,
  2258	            0,
  2259	            &mut mem,
  2260	            &mut ws.r595_libos_page,
  2261	            &mut ws.r595_rmargs_page,
  2262	            &mut ws.r595_q,
  2263	            &page_pa,
  2264	        )
  2265	        .map_err(status_errno)?;
  2266	        mem.fence();
  2267	    }
  2268	    unsafe {
  2269	        dma.write_backing(&libos.backing, 0, &ws.r595_libos_page)
  2270	            .map_err(|e| e.0)?;
  2271	        dma.write_backing(&rmargs.backing, 0, &ws.r595_rmargs_page)
  2272	            .map_err(|e| e.0)?;
  2273	    }
  2274	    Ok(())
  2275	}
  2276	
  2277	/// The GB20x FSP chain-of-trust start (`gsp_boot_gb20x`) is wired end to end but stays
  2278	/// off until a hardware bring-up session (VFIO guest, explicit approval) turns it on.
  2279	/// Booter Load (TU10x–AD10x) and GH100/GB10x are not implemented for R595.
  2280	const R595_GB20X_FSP_BOOT_ENABLED: bool = false;
  2281	
  2282	/// R595 live session (level >= 9) is held back (Codex round 10): the forwarding layer it
  2283	/// plugs into needs a common session lock, a guarded session reference, the runtime-worker
  2284	/// success path, last-close/PCI-removal teardown, and the stock CONTROL/ALLOC contracts
  2285	/// first. Until then level >= 9 boots, unloads and returns `-EOPNOTSUPP` as before.
  2286	const R595_LIVE_SESSION_ENABLED: bool = false;
  2287	
  2288	/// The gate's value as a string in the built module, so the trial tooling can check the
  2289	/// binary itself (`strings nvidia_rs.ko | grep NV_RS_R595_GB20X_GATE=`), not the source.
  2290	#[used]
  2291	static R595_GATE_MARKER: [u8; 24] = if R595_GB20X_FSP_BOOT_ENABLED {
  2292	    *b"NV_RS_R595_GB20X_GATE=1\0"
  2293	} else {
  2294	    *b"NV_RS_R595_GB20X_GATE=0\0"
  2295	};
  2296	
  2297	/// Whether a real R595 bootstrap exists for `fw_family`. Until then the R595 path
  2298	/// allocates nothing and writes no register.
  2299	fn r595_bootstrap_available(fw_family: GspFirmwareChipFamily) -> bool {
  2300	    R595_GB20X_FSP_BOOT_ENABLED && fw_family == GspFirmwareChipFamily::Gb20x
  2301	}
  2302	
  2303	/// `struct nv_rs_host_pci_info` (`pci_adapter.c`).
  2304	#[repr(C)]
  2305	#[derive(Default)]
  2306	struct HostPciInfoFfi {
  2307	    bar0: u64,
  2308	    bar1: u64,
  2309	    bar2: u64,
  2310	    max_user_va: u64,
  2311	    page_size: u64,
  2312	    domain: u32,
  2313	    link_cap: u32,
  2314	    device_control2: u32,
  2315	    vendor: u16,
  2316	    device: u16,
  2317	    subsystem_vendor: u16,
  2318	    subsystem_device: u16,
  2319	    bus: u8,
  2320	    slot: u8,
  2321	    revision: u8,
  2322	    bar0_is_64bit: u8,
  2323	    flr_supported: u8,
  2324	    is_primary: u8,
  2325	    kvm_guest: u8,
  2326	    pad: u8,
  2327	}
  2328	
  2329	extern "C" {
  2330	    fn nv_rs_pci_host_info(pci: *mut core::ffi::c_void, out: *mut HostPciInfoFfi) -> i32;
  2331	    fn nv_rs_pci_bus_master(pci: *mut core::ffi::c_void, enabled: bool) -> i32;
  2332	}
  2333	
  2334	/// Containment only: stops new requests from the function.
  2335	unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
  2336	    unsafe { nv_rs_pci_bus_master(pci, false) }
  2337	}
  2338	
  2339	/// Builds the two init-RPC payloads into the workspace: `GspSystemInfo` from the PCI
  2340	/// function (`_kgspPrepareSystemInfo`) and the stock registry table
  2341	/// (`_kgspPrepareRegistry`, `nv-reg.h` defaults).
  2342	#[inline(never)]
  2343	fn prepare_r595_payloads(
  2344	    ws: &mut GspWorkspace,
  2345	    dma: &mut LinuxDma,
  2346	    pci: *mut core::ffi::c_void,
  2347	) -> Result<(), i32> {
  2348	    use nv_rs_core::gpu::{gsp_registry_595, gsp_sysinfo_595};
  2349	    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
  2350	    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2351	    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
  2352	    let mut f = HostPciInfoFfi::default();
  2353	    let rc = unsafe { nv_rs_pci_host_info(pci, &mut f) };
  2354	    if rc != 0 {
  2355	        return Err(rc);
  2356	    }
  2357	    let h = gsp_sysinfo_595::HostPciInfo {
  2358	        bar0: f.bar0,
  2359	        bar1: f.bar1,
  2360	        bar2: f.bar2,
  2361	        bar0_is_64bit: f.bar0_is_64bit != 0,
  2362	        domain: f.domain,
  2363	        bus: f.bus,
  2364	        slot: f.slot,
  2365	        vendor_id: f.vendor,
  2366	        device_id: f.device,
  2367	        subsystem_vendor_id: f.subsystem_vendor,
  2368	        subsystem_id: f.subsystem_device,
  2369	        revision_id: f.revision,
  2370	        link_cap: f.link_cap,
  2371	        device_control2: f.device_control2,
  2372	        flr_supported: f.flr_supported != 0,
  2373	        is_primary: f.is_primary != 0,
  2374	        kvm_passthrough_guest: f.kvm_guest != 0,
  2375	        max_user_va: f.max_user_va,
  2376	        host_page_size: f.page_size,
  2377	        preserve_video_memory_allocations: false,
  2378	    };
  2379	    let mut info = gsp_sysinfo_595::GspSystemInfo595::for_host(&h);
  2380	    info.notify_op_shared_surface_phys_addr = notify;

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1421,1500p;1650,1785p;2390,2455p;2825,2910p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1421	        if link.clock_boost {
  1422	            let _ = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  1423	                &mut host,
  1424	                unsafe { &mut (*ws).r595_fsp_pkt },
  1425	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  1426	            );
  1427	        }
  1428	        let note_val = match unloaded.status {
  1429	            Ok(()) => 0,
  1430	            Err(s) => 0x8000_0000 | s.0,
  1431	        };
  1432	        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1433	        let decision =
  1434	            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
  1435	        let owned = HeapWorkspace(unsafe { NonNull::new_unchecked(ws) });
  1436	        self.workspace = ptr::null_mut();
  1437	        self.engine.r595 = R595Link::NONE;
  1438	        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  1439	            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
  1440	        } else {
  1441	            if unsafe { nv_rs_bus_master_off(self.pci) } != 0 {
  1442	                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  1443	            }
  1444	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  1445	            park_r595(self.gpu_id, owned, dma);
  1446	        }
  1447	        self.active = false;
  1448	        self.gpu_id = 0;
  1449	        self.pci = ptr::null_mut();
  1450	    }
  1451	
  1452	    #[inline(never)]
  1453	    fn teardown(&mut self) {
  1454	        if self.active && !self.engine.r595.ws.is_null() && !self.pci.is_null() {
  1455	            self.teardown_r595();
  1456	            return;
  1457	        }
  1458	        if self.active && !self.pci.is_null() && !self.workspace.is_null() {
  1459	            let queue = match (
  1460	                self.dma.as_mut(),
  1461	                self.cmdq_dma.as_ref(),
  1462	                self.msgq_dma.as_ref(),
  1463	            ) {
  1464	                (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
  1465	                    dma,
  1466	                    cmdq,
  1467	                    msgq,
  1468	                }),
  1469	                _ => None,
  1470	            };
  1471	            let mut host = GspPciHost {
  1472	                pci: self.pci,
  1473	                reg_save_area: [0; 8],
  1474	                queue,
  1475	            };
  1476	            let ws = unsafe { &mut *self.workspace };
  1477	            let st = self.engine.unloading_guest_driver(
  1478	                &mut host,
  1479	                &mut ws.cmdq,
  1480	                &mut ws.msgq,
  1481	                &mut ws.scratch,
  1482	                &mut ws.tx_payload,
  1483	                &mut ws.rx_payload,
  1484	                false,
  1485	                false,
  1486	                0,
  1487	            );
  1488	            let note_val = match st {
  1489	                Ok(s) => s.0,
  1490	                Err(s) => 0x8000_0000 | s.0,
  1491	            };
  1492	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1493	        }
  1494	        // `kgspTeardown_TU102` resets the GSP before FWSEC-SB and Booter Unload, so the
  1495	        // engine can no longer write through the addresses it was handed before anything
  1496	        // it addressed is torn down. A failed `UNLOADING_GUEST_DRIVER` leaves GSP-RM
  1497	        // running, which is exactly when that ordering matters.
  1498	        let engine_stopped = if self.pci.is_null() || !reset_gsp_falcon_applies_to(self.family) {
  1499	            false
  1500	        } else {
  1650	            for (dst, src) in slot.radix3_data.iter_mut().zip(state.radix3_data.iter_mut()) {
  1651	                *dst = src.take();
  1652	            }
  1653	            slot.signature_dma = state.signature_dma.take();
  1654	            slot.crash_report_dma = state.crash_report_dma.take();
  1655	            slot.bootloader_dma = state.bootloader_dma.take();
  1656	        }
  1657	        slot.workspace = workspace.into_raw();
  1658	        slot.dma = Some(dma);
  1659	        slot.wpr_dma = Some(wpr_dma);
  1660	        slot.cmdq_dma = Some(cmdq_dma);
  1661	        slot.msgq_dma = Some(msgq_dma);
  1662	        Ok(())
  1663	    }
  1664	}
  1665	
  1666	static mut GSP_SESSIONS: GspSessionPool = GspSessionPool::new();
  1667	
  1668	/// R595 boot memory that FSP / GSP-FMC may still address after a failed boot whose stop
  1669	/// could not be confirmed. Clearing bus mastering only stops new requests; it does not
  1670	/// prove earlier transactions drained, and the IOMMU mapping stays live. So the memory is
  1671	/// never freed here: it stays owned (reachable) until a verified reset, and the GPU is
  1672	/// latched "recovery required" so no later open re-enables mastering or boots again.
  1673	struct ParkedR595 {
  1674	    gpu_id: u32,
  1675	    active: bool,
  1676	    workspace: *mut GspWorkspace,
  1677	    dma: Option<LinuxDma>,
  1678	}
  1679	
  1680	const MAX_PARKED_R595: usize = 4;
  1681	static mut R595_PARKED: [ParkedR595; MAX_PARKED_R595] = [const {
  1682	    ParkedR595 {
  1683	        gpu_id: 0,
  1684	        active: false,
  1685	        workspace: ptr::null_mut(),
  1686	        dma: None,
  1687	    }
  1688	}; MAX_PARKED_R595];
  1689	
  1690	/// GPUs that need a reset before another R595 boot (`gpu_id + 1`; 0 = free slot). Kept
  1691	/// apart from the parking table so the latch survives even when no parking slot is left;
  1692	/// an overflow refuses every R595 boot.
  1693	static R595_RECOVERY: [core::sync::atomic::AtomicU32; 16] =
  1694	    [const { core::sync::atomic::AtomicU32::new(0) }; 16];
  1695	static R595_RECOVERY_OVERFLOW: core::sync::atomic::AtomicBool =
  1696	    core::sync::atomic::AtomicBool::new(false);
  1697	/// One R595 boot at a time, claimed before the firmware request: serialises the latch
  1698	/// check, the boot and `R595_PARKED` across GPUs and entry paths.
  1699	static R595_BOOT_BUSY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
  1700	
  1701	struct R595BootClaim;
  1702	
  1703	impl R595BootClaim {
  1704	    fn take() -> Option<Self> {
  1705	        use core::sync::atomic::Ordering;
  1706	        R595_BOOT_BUSY
  1707	            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
  1708	            .ok()
  1709	            .map(|_| Self)
  1710	    }
  1711	}
  1712	
  1713	impl Drop for R595BootClaim {
  1714	    fn drop(&mut self) {
  1715	        R595_BOOT_BUSY.store(false, core::sync::atomic::Ordering::Release);
  1716	    }
  1717	}
  1718	
  1719	/// Latches "reset required" for `gpu_id`.
  1720	fn r595_latch_recovery(gpu_id: u32) {
  1721	    use core::sync::atomic::Ordering;
  1722	    let key = gpu_id.wrapping_add(1);
  1723	    if R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key) {
  1724	        return;
  1725	    }
  1726	    for s in R595_RECOVERY.iter() {
  1727	        if s.compare_exchange(0, key, Ordering::AcqRel, Ordering::Acquire).is_ok() {
  1728	            return;
  1729	        }
  1730	    }
  1731	    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
  1732	}
  1733	
  1734	/// Whether `gpu_id` needs a reset before any new R595 boot.
  1735	fn r595_recovery_required(gpu_id: u32) -> bool {
  1736	    use core::sync::atomic::Ordering;
  1737	    let key = gpu_id.wrapping_add(1);
  1738	    R595_RECOVERY_OVERFLOW.load(Ordering::Acquire)
  1739	        || R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key)
  1740	}
  1741	
  1742	/// Keeps `ws` and `dma` alive for `gpu_id`. With no free slot they are leaked on purpose
  1743	/// (still never freed under a possibly live device).
  1744	#[inline(never)]
  1745	fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma) {
  1746	    r595_latch_recovery(gpu_id);
  1747	    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
  1748	    match parked.iter_mut().find(|p| !p.active) {
  1749	        Some(slot) => {
  1750	            slot.gpu_id = gpu_id;
  1751	            slot.active = true;
  1752	            slot.workspace = ws.into_raw();
  1753	            slot.dma = Some(dma);
  1754	        }
  1755	        None => {
  1756	            let _ = ws.into_raw();
  1757	            mem::forget(dma);
  1758	        }
  1759	    }
  1760	}
  1761	
  1762	/// Returns `true` if `gpu_id` (or any GPU when `gpu_id == 0`) has an active live GSP-RM RPC session.
  1763	pub fn has_active_session(gpu_id: u32) -> bool {
  1764	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_active(gpu_id) }
  1765	}
  1766	
  1767	/// Returns `true` if `gpu_id` (exact match, `0` included) has an active live GSP-RM
  1768	/// session. `nv_rs_gpu_first_open` uses it to reuse a session instead of booting GSP a
  1769	/// second time for a GPU that already owns one.
  1770	pub fn has_session_for(gpu_id: u32) -> bool {
  1771	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_session(gpu_id) }
  1772	}
  1773	
  1774	/// Returns `true` if any Turing–Blackwell GPU has an active live GSP-RM RPC session.
  1775	pub fn any_active_session() -> bool {
  1776	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).any_active() }
  1777	}
  1778	
  1779	/// Sends `UNLOADING_GUEST_DRIVER` (`0x2f`) and tears down the live GSP-RM session for `gpu_id`.
  1780	#[inline(never)]
  1781	pub fn teardown_gsp_rm(gpu_id: u32) {
  1782	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1783	    if let Some(session) = pool.by_gpu_mut(gpu_id) {
  1784	        session.teardown();
  1785	    }
  2390	/// Logs a failed GB20x FSP start: stage, status, then the captured registers. A failure
  2391	/// after the secure-boot stage leaves the GPU needing a function-level reset.
  2392	#[inline(never)]
  2393	fn note_gb20x_diag(pci: *mut core::ffi::c_void, d: &nv_rs_core::gpu::gsp_boot_gb20x::Gb20xDiag) {
  2394	    let fields = [
  2395	        d.stage as u32,
  2396	        d.status,
  2397	        d.fsp_boot_scratch,
  2398	        d.fmc_error,
  2399	        d.mailbox0,
  2400	        d.mailbox1,
  2401	        d.hwcfg2,
  2402	        d.riscv_cpuctl,
  2403	    ];
  2404	    for (i, v) in fields.iter().enumerate() {
  2405	        unsafe { nv_rs_bringup_note(pci, NOTE_GB20X_DIAG + i as u32, *v) };
  2406	    }
  2407	}
  2408	
  2409	/// FSP start memory (`kgspPrepareForBootstrap_GH100`): the GSP-FMC image (mapped and
  2410	/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
  2411	/// page. No sysmem FRTS: `PF_KERNEL_ONLY` disables it. The params page points pointing at the WPR meta
  2412	/// (cached sysmem → coherent target) and the LibOS init args (uncached → non-coherent),
  2413	/// as `_kgspMemdescToDmaTarget` maps them. `regkeys` is 0: no CC, no NVLink encryption.
  2414	#[inline(never)]
  2415	fn prepare_r595_fsp_dma(
  2416	    ws: &mut GspWorkspace,
  2417	    dma: &mut LinuxDma,
  2418	    fw_family: GspFirmwareChipFamily,
  2419	) -> Result<(), i32> {
  2420	    use nv_rs_core::gpu::gsp_fsp::{GspDmaTarget, GspFmcBootParams};
  2421	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2422	    let image_alloc = (fmc.image.len() as u64).next_multiple_of(0x1000);
  2423	    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
  2424	    ws.r595_fmc_params = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2425	    let img = ws.r595_fmc_image.as_ref().ok_or(-12)?;
  2426	    unsafe { dma.write_backing(&img.backing, 0, fmc.image) }.map_err(|e| e.0)?;
  2427	    dma.flush_backing(&img.backing).map_err(|e| e.0)?;
  2428	    let wpr = ws.r595_wpr.as_ref().ok_or(-12)?.mapping.address;
  2429	    let libos = ws.r595_libos.as_ref().ok_or(-12)?.mapping.address;
  2430	    GspFmcBootParams {
  2431	        regkeys: 0,
  2432	        wpr_meta_target: GspDmaTarget::CoherentSystem,
  2433	        wpr_meta_size: 256, // sizeof(GspFwWprMeta)
  2434	        wpr_meta_offset: wpr,
  2435	        libos_args_target: GspDmaTarget::NoncoherentSystem,
  2436	        libos_args_offset: libos,
  2437	    }
  2438	    .encode(&mut ws.r595_fmc_params_page);
  2439	    let params = ws.r595_fmc_params.as_ref().ok_or(-12)?;
  2440	    unsafe { dma.write_backing(&params.backing, 0, &ws.r595_fmc_params_page) }.map_err(|e| e.0)?;
  2441	    dma.flush_backing(&params.backing).map_err(|e| e.0)?;
  2442	    Ok(())
  2443	}
  2444	
  2445	/// `gsp_abi=595` boot (`nv_rs_core::gpu::gsp_boot_r595`). Refused with `-EOPNOTSUPP`
  2446	/// before any allocation while no bootstrap exists for the chip
  2447	/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
  2448	/// because R595 has no live RPC session yet (level >= 9 then reports `-EOPNOTSUPP`). If
  2449	/// the engine cannot be confirmed stopped, the buffers are kept (a device may still DMA
  2450	/// into them) and `-EIO` is returned.
  2451	#[inline(never)]
  2452	fn boot_gsp_rm_r595(
  2453	    lease: &GpuLease,
  2454	    boot_id: BootId,
  2455	    fw_family: GspFirmwareChipFamily,
  2825	    unsafe {
  2826	        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
  2827	        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
  2828	    }
  2829	    // Preserve software-only no-write gate when bringup=0.
  2830	    if level == 0 {
  2831	        return Err(-95);
  2832	    }
  2833	
  2834	    // A live session already owns this GPU's GSP, so a second open of the node must reuse
  2835	    // it. Booting again would hand GSP a second set of payload addresses, and
  2836	    // `GspSessionPool::install` would then tear down (reset included) the session it had
  2837	    // just created, publishing a session whose engine is stopped.
  2838	    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
  2839	        return Ok(());
  2840	    }
  2841	
  2842	    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
  2843	    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
  2844	    if gsp_abi() == GspAbiVersion::R595
  2845	        && !r595_bootstrap_available(fw_family)
  2846	    {
  2847	        return Err(-95);
  2848	    }
  2849	    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
  2850	    // decided before the firmware request and held until the boot returns.
  2851	    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
  2852	        let claim = R595BootClaim::take().ok_or(-16)?;
  2853	        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
  2854	            return Err(-16);
  2855	        }
  2856	        Some(claim)
  2857	    } else {
  2858	        None
  2859	    };
  2860	
  2861	    // Request firmware in sleepable process context before locking registers.
  2862	    let loaded = match unsafe { LoadedGspFirmware::request(pci, fw_family) } {
  2863	        Ok(fw) => {
  2864	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
  2865	            fw
  2866	        }
  2867	        Err(err) => {
  2868	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
  2869	            return Err(err);
  2870	        }
  2871	    };
  2872	
  2873	    if gsp_abi() == GspAbiVersion::R595 {
  2874	        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
  2875	    }
  2876	
  2877	    let mut ws = HeapWorkspace::allocate()?;
  2878	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2879	    let wpr_dma = DmaBuffer::allocate(&mut dma, GSP_WPR_META_DMA_BYTES)?;
  2880	    let cmdq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
  2881	        Ok(b) => b,
  2882	        Err(e) => {
  2883	            wpr_dma.release(&mut dma);
  2884	            let _ = dma.close_in_place();
  2885	            return Err(e);
  2886	        }
  2887	    };
  2888	    let msgq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
  2889	        Ok(b) => b,
  2890	        Err(e) => {
  2891	            cmdq_dma.release(&mut dma);
  2892	            wpr_dma.release(&mut dma);
  2893	            let _ = dma.close_in_place();
  2894	            return Err(e);
  2895	        }
  2896	    };
  2897	
  2898	    // `kgspCreateRadix3` / `_kgspCreateSignatureMemdesc` / CrashCat each get their own
  2899	    // sysmem buffer; none of them may alias the command or message queue. The buffers are
  2900	    // owned by the heap workspace, which also keeps this frame small.
  2901	    if let Err(e) = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id) {
  2902	        msgq_dma.release(&mut dma);
  2903	        cmdq_dma.release(&mut dma);
  2904	        wpr_dma.release(&mut dma);
  2905	        let _ = dma.close_in_place();
  2906	        return Err(e);
  2907	    }
  2908	
  2909	    // Set once the register lease is held: from that point the boot may have handed GSP a
  2910	    // payload address, so the buffers can only be released after a confirmed reset.

exec
/bin/bash -lc "grep -nE 'cot_sent|touched|HALT|is_halted|r595_teardown' src/nvidia/src/gpu/gsp_boot_gb20x.rs src/nvidia/src/gpu/gsp_boot_r595.rs; grep -nE 'Teardown|UnloadRm|MarkDeviceForReset|Free.*Boot|Destroy.*Radix3' ~/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c; grep -R -nE 'kgspTeardown_GH100|_GspRmRpcGsp.*Shutdown|kgspWaitForGfwBoot' ~/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp | head -60; grep -nE 'nv_rs_pci_gpu_id|nv_rs_pci_bus_master' kernel-open/nvidia/pci_adapter.c" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/gpu/gsp_boot_gb20x.rs:78:    pub touched: bool,
src/nvidia/src/gpu/gsp_boot_gb20x.rs:83:    pub cot_sent: bool,
src/nvidia/src/gpu/gsp_boot_gb20x.rs:169:        self.touched = true;
src/nvidia/src/gpu/gsp_boot_gb20x.rs:198:        self.cot_sent = true;
src/nvidia/src/gpu/gsp_boot_r595.rs:452:/// GSP `NV_PRISCV_RISCV_CPUCTL` and its `HALTED` bit (4:4, ampere `dev_riscv_pri.h`).
src/nvidia/src/gpu/gsp_boot_r595.rs:454:const CPUCTL_HALTED: u32 = 1 << 4;
src/nvidia/src/gpu/gsp_boot_r595.rs:487:/// `CPUCTL.HALTED`). Stock logs the RPC failure but still waits; so does this.
src/nvidia/src/gpu/gsp_boot_r595.rs:488:/// `halted` reports whether `HALTED` was observed, independent of the RPC outcome: only
src/nvidia/src/gpu/gsp_boot_r595.rs:531:            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
src/nvidia/src/gpu/gsp_boot_r595.rs:556:    /// A valid `CPUCTL.HALTED` read was observed: the core no longer runs and DMA may be
src/nvidia/src/gpu/gsp_boot_r595.rs:595:    function == event::PMU_HALTED || function == event::FORCED_DRIVER_SHUTDOWN
src/nvidia/src/gpu/gsp_boot_r595.rs:803:pub const fn r595_teardown(cot_sent: bool, halted: bool, engine_reset: bool) -> R595Teardown {
src/nvidia/src/gpu/gsp_boot_r595.rs:804:    if !cot_sent || halted || engine_reset {
164:static void _kgspFreeBootBinaryImage(OBJGPU *pGpu, KernelGsp *pKernelGsp);
593: * RC error handling ("Channel Teardown sequence") is executed in GSP-RM.
1740:    gpuMarkDeviceForReset(pGpu);
2613:    gpuMarkDeviceForReset(pGpu);
2672:        gpuMarkDeviceForReset(pGpu);
4306:        kgspFreeBootArgs_HAL(pGpu, pKernelGsp);
5120:kgspUnloadRm_IMPL
5176:    // Teardown remaining GSP state
5177:    status = kgspTeardown_HAL(pGpu, pKernelGsp, unloadMode);
5220:    kgspFreeFlcnUcode(pKernelGsp->pBooterLoadUcode);
5223:    kgspFreeFlcnUcode(pKernelGsp->pBooterUnloadUcode);
5229:    kgspFreeBootArgs_HAL(pGpu, pKernelGsp);
5242:    _kgspFreeBootBinaryImage(pGpu, pKernelGsp);
5486:    _kgspFreeBootBinaryImage(pGpu, pKernelGsp);
5491:_kgspFreeBootBinaryImage
5511:        memdescFree(pKernelGsp->pGspRmBootUcodeMemdesc);
5906:        memdescDestroy(*ppMemdescRadix3);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:247:kgspWaitForGfwBootOk_GH100
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:1122:kgspTeardown_GH100
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:1167:kgspWaitForGfwBootOk_TU102
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4945:    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, kgspWaitForGfwBootOk_HAL(pGpu, pKernelGsp), done);
277:int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)

exec
/bin/bash -lc "nl -ba ~/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '2585,2620p;2652,2682p;5040,5260p'; nl -ba ~/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '1110,1220p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2585	        return GSP_RPC_TIMEOUT;
  2586	    }
  2587	
  2588	    // For now, each of the following conditions will emit a GSP_RPC_TIMEOUT
  2589	    else if (isLibosHeartbeatTimedOut)
  2590	    {
  2591	        NV_PRINTF(LEVEL_ERROR, "================ GSP core unresponsive ===============\n");
  2592	    }
  2593	    else if (isGspRmHeartbeatTimedOut)
  2594	    {
  2595	        NV_PRINTF(LEVEL_ERROR, "=============== GSP-RM unresponsive ==================\n");
  2596	    }
  2597	    else
  2598	    {
  2599	        NV_PRINTF(LEVEL_ERROR, "=================== GSP-RM is slow ===================\n");
  2600	    }
  2601	    
  2602	    return GSP_RPC_TIMEOUT;
  2603	}
  2604	
  2605	static void
  2606	_kgspHandleFatalTimeout(
  2607	    OBJGPU *pGpu,
  2608	    KernelGsp *pKernelGsp,
  2609	    NvU32 errorNum
  2610	)
  2611	{
  2612	    NV_ASSERT_FAILED("GPU marked for reset");
  2613	    gpuMarkDeviceForReset(pGpu);
  2614	    pKernelGsp->bFatalError = NV_TRUE;
  2615	
  2616	    // For Windows, if TDR is supported, trigger TDR to recover the system.
  2617	    if (pGpu->getProperty(pGpu, PDB_PROP_GPU_SUPPORTS_TDR_EVENT))
  2618	    {
  2619	        gpuNotifySubDeviceEvent(pGpu, NV2080_NOTIFIERS_UCODE_RESET, NULL, 0, 0, 0);
  2620	    }
  2652	_kgspCheckGspFatalHwError
  2653	(
  2654	    OBJGPU     *pGpu,
  2655	    KernelGsp  *pKernelGsp
  2656	)
  2657	{
  2658	    NvU32         intrStatus;
  2659	    KernelFalcon *pKernelFalcon = staticCast(pKernelGsp, KernelFalcon);
  2660	
  2661	    // Check if GSP has been poisoned. Mark device for reset if so.
  2662	    intrStatus = kflcnGetPendingHostInterrupts(pGpu, pKernelFalcon);
  2663	    if(kgspCheckGspPoisonError_HAL(pGpu, pKernelGsp, intrStatus))
  2664	    {
  2665	        //
  2666	        // gpuCheckEccCounts_HAL should be able to detect and log Xid 140 (UNRECOVERABLE_ECC_ERROR_ESCAPE)
  2667	        // but the functions it uses to get ecc error counts aren't wired to the right HAL for GB100+,
  2668	        // bug 5816620 will fix it. Revisit this function and remove nvErrorLog_va once bug 5816620 is fixed.
  2669	        //
  2670	        nvErrorLog_va(pGpu, UNRECOVERABLE_ECC_ERROR_ESCAPE, "Poison error in GSP.");
  2671	        gpuCheckEccCounts_HAL(pGpu);
  2672	        gpuMarkDeviceForReset(pGpu);
  2673	        return NV_TRUE;
  2674	    }
  2675	    return NV_FALSE;
  2676	}
  2677	
  2678	/*!
  2679	 * GSP client RM RPC poll routine
  2680	 */
  2681	static NV_STATUS
  2682	_kgspRpcRecvPoll
  5040	
  5041	            pGpuMgr->powerDisconnectedGpuBus[pGpuMgr->powerDisconnectedGpuCount++] = gpuGetBus(pGpu);
  5042	        }
  5043	
  5044	        if (pKernelGsp->bootAttempts >= maxGspBootAttempts)
  5045	        {
  5046	            NV_PRINTF(LEVEL_ERROR, "Max GSP-RM boot attempts exceeded: %u/%u\n",
  5047	                      pKernelGsp->bootAttempts, maxGspBootAttempts);
  5048	        }
  5049	
  5050	        //
  5051	        // Ignore return value - a crash report may have already been consumed,
  5052	        // this is just here as a last attempt to report boot issues that might
  5053	        // have escaped prior checks.
  5054	        //
  5055	        (void)kgspHealthCheck_HAL(pGpu, pKernelGsp);
  5056	        goto done;
  5057	    }
  5058	
  5059	    // at this point we should be able to exchange RPCs with RM offload task
  5060	    NV_RM_RPC_SET_GUEST_SYSTEM_INFO(pGpu, status);
  5061	    if (status != NV_OK)
  5062	    {
  5063	        NV_PRINTF(LEVEL_ERROR, "SET_GUEST_SYSTEM_INFO failed: 0x%x\n", status);
  5064	        goto done;
  5065	    }
  5066	
  5067	    NV_RM_RPC_GET_GSP_STATIC_INFO(pGpu, status);
  5068	    if (status != NV_OK)
  5069	    {
  5070	        NV_PRINTF(LEVEL_ERROR, "GET_GSP_STATIC_INFO failed: 0x%x\n", status);
  5071	        goto done;
  5072	    }
  5073	
  5074	    NV_ASSERT_OK_OR_GOTO(status, kgspInitGspTraceCrashBuffer(pGpu, pKernelGsp), done);
  5075	
  5076	    // Set PDB properties as per data from GSP.
  5077	    _kgspInitGpuProperties(pGpu);
  5078	
  5079	    // Set FW WPR layout offset as per data from GSP.
  5080	    _kgspSetFwWprLayoutOffset(pGpu);
  5081	
  5082	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, kgspStartLogPolling(pGpu, pKernelGsp), done);
  5083	
  5084	done:
  5085	    pKernelGsp->bInInit = NV_FALSE;
  5086	
  5087	    if (status != NV_OK)
  5088	    {
  5089	        KernelPmu *pKernelPmu = GPU_GET_KERNEL_PMU(pGpu);
  5090	
  5091	        // Force sync GSP logs
  5092	        kgspDumpGspLogs(pKernelGsp, NV_TRUE);
  5093	
  5094	        // Preserve any captured GSP-RM logs
  5095	        libosPreserveLogs(&pKernelGsp->logDecode,
  5096	                          /* bPreserveNoWrap = */ NV_TRUE,
  5097	                          /* bPreserveWrap = */   NV_FALSE);
  5098	
  5099	        if (pKernelPmu != NULL)
  5100	        {
  5101	            // If PMU init fails, kgsp init will also fail
  5102	            libosPreserveLogs(&pKernelPmu->logDecode,
  5103	                              /* bPreserveNoWrap = */ NV_TRUE,
  5104	                              /* bPreserveWrap = */   NV_FALSE);
  5105	        }
  5106	    }
  5107	
  5108	    if (gpusLockedMask != 0)
  5109	    {
  5110	        rmGpuGroupLockRelease(gpusLockedMask, GPUS_LOCK_FLAGS_NONE);
  5111	    }
  5112	
  5113	    return status;
  5114	}
  5115	
  5116	/*!
  5117	 * Unload GSP-RM
  5118	 */
  5119	NV_STATUS
  5120	kgspUnloadRm_IMPL
  5121	(
  5122	    OBJGPU *pGpu,
  5123	    KernelGsp *pKernelGsp,
  5124	    KernelGspUnloadMode unloadMode,
  5125	    NvU32 newPmLevel
  5126	)
  5127	{
  5128	    NV_STATUS rpcStatus = NV_OK;
  5129	    NV_STATUS status;
  5130	    NvBool bInPmTransition = (unloadMode != KGSP_UNLOAD_MODE_NORMAL);
  5131	    NvBool bGc6Entering = (unloadMode == KGSP_UNLOAD_MODE_GC6_ENTER);
  5132	
  5133	    if (pKernelGsp->bGspRmForceUnloaded)
  5134	    {
  5135	        NV_PRINTF(LEVEL_ERROR, "skipping attempt to unload GSP-RM after force unload\n");
  5136	        return NV_OK;
  5137	    }
  5138	
  5139	    NV_PRINTF(LEVEL_INFO, "unloading GSP-RM\n");
  5140	    NV_RM_RPC_UNLOADING_GUEST_DRIVER(pGpu, rpcStatus, bInPmTransition, bGc6Entering, newPmLevel);
  5141	
  5142	    if (gpuIsCCFeatureEnabled(pGpu))
  5143	    {
  5144	        // FIPS: If CC enabled, we need to confirm GSP-RM was able to teardown CC state.
  5145	        kgspCheckGspRmCcCleanup_HAL(pGpu, pKernelGsp);
  5146	    }
  5147	
  5148	    // Wait for GSP-RM processor to suspend
  5149	    kgspWaitForProcessorSuspend_HAL(pGpu, pKernelGsp);
  5150	
  5151	    // Disable heartbeat checking for GSP-RM and Libos
  5152	    _kgspHeartbeatDisable(pGpu, pKernelGsp);
  5153	
  5154	    // Dump GSP-RM logs and reset before proceeding with the rest of teardown
  5155	    kgspDumpGspLogs(pKernelGsp, (pKernelGsp->preserveLogs != NV_REG_STR_RM_GSP_PRESERVE_UNLOAD_LOGS_DISABLE));
  5156	
  5157	    // Without this call, NVLOG buffers don't persist across GPU destruct, so logs would be lost
  5158	    if (pKernelGsp->preserveLogs != NV_REG_STR_RM_GSP_PRESERVE_UNLOAD_LOGS_DISABLE)
  5159	    {
  5160	        //
  5161	        // Debug WAR for Bug 5312623
  5162	        // Wrap buffers preserved here during unload aren't re-used when NVLOG re-initializes during next load.
  5163	        // Instead, a new wrap buffer is allocated and used. If the driver unloads a second/nth time, the old
  5164	        // preserved wrap buffer is deleted and the working wrap buffer becomes preserved. Thus, only the
  5165	        // wrap buffer from the last unload with NV_REG_STR_RM_GSP_PRESERVE_UNLOAD_LOGS set will be preserved.
  5166	        //
  5167	        libosPreserveLogs(&pKernelGsp->logDecode,
  5168	                          ((pKernelGsp->preserveLogs & NV_REG_STR_RM_GSP_PRESERVE_UNLOAD_LOGS_ENABLE_NO_WRAP) != 0),
  5169	                          ((pKernelGsp->preserveLogs & NV_REG_STR_RM_GSP_PRESERVE_UNLOAD_LOGS_ENABLE_WRAP) != 0));
  5170	    }
  5171	
  5172	#if RMCFG_FEATURE_GSPRM_BULLSEYE || defined(GSPRM_BULLSEYE_ENABLE)
  5173	    kgspCollectGspInstrumentation(pGpu, pKernelGsp);
  5174	#endif
  5175	
  5176	    // Teardown remaining GSP state
  5177	    status = kgspTeardown_HAL(pGpu, pKernelGsp, unloadMode);
  5178	
  5179	    //
  5180	    // To fix boot issue after GPU reset on ESXi config:
  5181	    // We still do not have root cause but looks like some sanity is failing during boot after reset is done.
  5182	    // As temp WAR, add delay of 250 ms after gsp rm unload is done.
  5183	    // Limit this to [VGPU-GSP] supported configs only and when we are in GPU RESET path.
  5184	    //
  5185	    if (API_GPU_IN_RESET_SANITY_CHECK(pGpu) &&
  5186	        gpuIsSriovEnabled(pGpu) &&
  5187	        IS_VGPU_GSP_PLUGIN_OFFLOAD_ENABLED(pGpu))
  5188	    {
  5189	        osDelay(250);
  5190	    }
  5191	
  5192	    if (rpcStatus != NV_OK)
  5193	    {
  5194	        return rpcStatus;
  5195	    }
  5196	
  5197	    return status;
  5198	}
  5199	
  5200	/*!
  5201	 * Free RPC infrastructure and KernelGsp object
  5202	 */
  5203	void
  5204	kgspDestruct_IMPL
  5205	(
  5206	    KernelGsp *pKernelGsp
  5207	)
  5208	{
  5209	    OBJGPU *pGpu = ENG_GET_GPU(pKernelGsp);
  5210	
  5211	    if (!IS_GSP_CLIENT(pGpu))
  5212	        return;
  5213	
  5214	    // set VBIOS version string back to "unknown"
  5215	    portStringCopy(pKernelGsp->vbiosVersionStr, sizeof(pKernelGsp->vbiosVersionStr), "unknown", sizeof("unknown"));
  5216	
  5217	    kgspFreeFlcnUcode(pKernelGsp->pFwsecUcode);
  5218	    pKernelGsp->pFwsecUcode = NULL;
  5219	
  5220	    kgspFreeFlcnUcode(pKernelGsp->pBooterLoadUcode);
  5221	    pKernelGsp->pBooterLoadUcode = NULL;
  5222	
  5223	    kgspFreeFlcnUcode(pKernelGsp->pBooterUnloadUcode);
  5224	    pKernelGsp->pBooterUnloadUcode = NULL;
  5225	
  5226	    kgspFreeFlcnUcode(pKernelGsp->pScrubberUcode);
  5227	    pKernelGsp->pScrubberUcode = NULL;
  5228	
  5229	    kgspFreeBootArgs_HAL(pGpu, pKernelGsp);
  5230	
  5231	    portMemFree(pKernelGsp->pSystemInfo);
  5232	    pKernelGsp->pSystemInfo = NULL;
  5233	
  5234	    portMemFree(pKernelGsp->pRegTable);
  5235	    pKernelGsp->pRegTable = NULL;
  5236	
  5237	    _kgspFreeLibosLoggingStructures(pGpu, pKernelGsp);
  5238	#if RMCFG_FEATURE_GSPRM_BULLSEYE || defined(GSPRM_BULLSEYE_ENABLE)
  5239	    _kgspFreeTaskRmInstrumentationStructure(pGpu, pKernelGsp);
  5240	#endif
  5241	    _kgspFreeRpcInfrastructure(pGpu, pKernelGsp);
  5242	    _kgspFreeBootBinaryImage(pGpu, pKernelGsp);
  5243	    _kgspFreeSimAccessBuffer(pGpu, pKernelGsp);
  5244	    _kgspFreeNotifyOpSharedSurface(pGpu, pKernelGsp);
  5245	
  5246	    kgspFreeGspTraceCrashBuffer(pGpu, pKernelGsp);
  5247	
  5248	    kgspFreeRmStateMonitorBuffer(pGpu, pKernelGsp);
  5249	
  5250	    kgspFreeSuspendResumeData_HAL(pGpu, pKernelGsp);
  5251	}
  5252	
  5253	static void
  5254	_kgspDumpGspLogsUnlocked
  5255	(
  5256	    KernelGsp *pKernelGsp,
  5257	    NvBool bSyncNvLog
  5258	)
  5259	{
  5260	    libosExtractLogs(&pKernelGsp->logDecode, bSyncNvLog);
  1110	
  1111	    return status;
  1112	}
  1113	
  1114	/*!
  1115	 * Teardown remaining GSP state after GSP-RM unloads.
  1116	 *
  1117	 * @param[in]   pGpu            GPU object pointer
  1118	 * @param[in]   pKernelGsp      GSP object pointer
  1119	 * @param[in]   unloadMode      GSP unload mode
  1120	 */
  1121	NV_STATUS
  1122	kgspTeardown_GH100
  1123	(
  1124	    OBJGPU *pGpu,
  1125	    KernelGsp *pKernelGsp,
  1126	    KernelGspUnloadMode unloadMode
  1127	)
  1128	{
  1129	    // Wait for GSP to halt to allow ACR and GSP FMC to finish shutdown
  1130	    return kflcnWaitForHaltRiscv_HAL(pGpu, staticCast(pKernelGsp, KernelFalcon), GPU_TIMEOUT_DEFAULT, 0);
  1131	}
  1132	
  1133	void
  1134	kgspGetGspRmBootUcodeStorage_GH100
  1135	(
  1136	    OBJGPU *pGpu,
  1137	    KernelGsp *pKernelGsp,
  1138	    BINDATA_STORAGE **ppBinStorageImage,
  1139	    BINDATA_STORAGE **ppBinStorageDesc
  1140	)
  1141	{
  1142	
  1143	        ConfidentialCompute *pCC = GPU_GET_CONF_COMPUTE(pGpu);
  1144	        if (pCC != NULL && pCC->getProperty(pCC, PDB_PROP_CONFCOMPUTE_CC_FEATURE_ENABLED))
  1145	        {
  1146	            const BINDATA_ARCHIVE *pBinArchiveConcatenatedFMCDesc = kgspGetBinArchiveConcatenatedFMCDesc_HAL(pKernelGsp);
  1147	            const BINDATA_ARCHIVE *pBinArchiveConcatenatedFMC     = kgspGetBinArchiveConcatenatedFMC_HAL(pKernelGsp);
  1148	
  1149	            if (kgspIsDebugModeEnabled(pGpu, pKernelGsp))
  1150	            {
  1151	                *ppBinStorageImage = (BINDATA_STORAGE *)bindataArchiveGetStorage(pBinArchiveConcatenatedFMC, BINDATA_LABEL_UCODE_IMAGE_DBG);
  1152	                *ppBinStorageDesc  = (BINDATA_STORAGE *)bindataArchiveGetStorage(pBinArchiveConcatenatedFMCDesc, BINDATA_LABEL_UCODE_DESC_DBG);
  1153	            }
  1154	            else
  1155	            {
  1156	                *ppBinStorageImage = (BINDATA_STORAGE *)bindataArchiveGetStorage(pBinArchiveConcatenatedFMC, BINDATA_LABEL_UCODE_IMAGE_PROD);
  1157	                *ppBinStorageDesc  = (BINDATA_STORAGE *)bindataArchiveGetStorage(pBinArchiveConcatenatedFMCDesc, BINDATA_LABEL_UCODE_DESC_PROD);
  1158	            }
  1159	
  1160	            return;
  1161	        }
  1162	
  1163	    kgspGetGspRmBootUcodeStorage_GA102(pGpu, pKernelGsp, ppBinStorageImage, ppBinStorageDesc);
  1164	}
  1165	
  1166	NV_STATUS
  1167	kgspIssueNotifyOp_GH100
  1168	(
  1169	    OBJGPU *pGpu,
  1170	    KernelGsp *pKernelGsp,
  1171	    NvU32 opCode,
  1172	    NvU32 *pArgs,
  1173	    NvU32 argc
  1174	)
  1175	{
  1176	    NV_STATUS status = NV_OK;
  1177	    NotifyOpSharedSurface *pNotifyOpSharedSurface;
  1178	    PORT_ATOMIC NvU32 *pInUse;
  1179	    volatile NvU32 *pSeqAddr;
  1180	    volatile NvU32 *pStatusAddr;
  1181	    NvU32 *pOpCodeAddr;
  1182	    NvU32 *pArgsAddr;
  1183	    NvU32 *pArgcAddr;
  1184	
  1185	    NvU32 seqValue;
  1186	    NvU32 i;
  1187	    RMTIMEOUT timeout;
  1188	
  1189	    ct_assert(sizeof(PORT_ATOMIC NvU32) == sizeof(NvU32));
  1190	    ct_assert(NV_ALIGNOF(PORT_ATOMIC NvU32) == NV_ALIGNOF(NvU32));
  1191	
  1192	    // 1. Validate the arguments.
  1193	    NV_CHECK_OR_RETURN(LEVEL_ERROR, opCode < GSP_NOTIFY_OP_OPCODE_MAX, NV_ERR_INVALID_ARGUMENT);
  1194	    NV_CHECK_OR_RETURN(LEVEL_ERROR, argc <= GSP_NOTIFY_OP_MAX_ARGUMENT_COUNT, NV_ERR_INVALID_ARGUMENT);
  1195	    NV_CHECK_OR_RETURN(LEVEL_ERROR, (argc == 0 || pArgs != NULL), NV_ERR_INVALID_ARGUMENT);
  1196	
  1197	    // 2. Set up ptrs to the shared memory.
  1198	    NV_ASSERT_OR_RETURN(pKernelGsp->pNotifyOpSurf != NULL, NV_ERR_INVALID_STATE);
  1199	
  1200	    pNotifyOpSharedSurface = pKernelGsp->pNotifyOpSurf;
  1201	
  1202	    pInUse      = (PORT_ATOMIC NvU32 *) &(pNotifyOpSharedSurface->inUse);
  1203	    pSeqAddr    = (NvU32*) &(pNotifyOpSharedSurface->seqNum);
  1204	    pOpCodeAddr = (NvU32*) &(pNotifyOpSharedSurface->opCode);
  1205	    pStatusAddr = (NvU32*) &(pNotifyOpSharedSurface->status);
  1206	    pArgcAddr   = (NvU32*) &(pNotifyOpSharedSurface->argc);
  1207	    pArgsAddr   = (NvU32*) pNotifyOpSharedSurface->args;
  1208	
  1209	    while (!portAtomicCompareAndSwapU32(pInUse, 1U, 0U))
  1210	    {
  1211	        // We're not going to sleep, but safe to sleep also means safe to spin..
  1212	        NV_ASSERT_OR_RETURN(portSyncExSafeToSleep(), NV_ERR_INVALID_STATE);
  1213	        osSpinLoop();
  1214	    }
  1215	
  1216	    // 3. Read current sequence counter value.
  1217	    seqValue = *pSeqAddr;
  1218	
  1219	    // 4. Populate the opcode and arguments.
  1220	    *pOpCodeAddr = opCode;

exec
/bin/bash -lc "cat docs/PARITY_AND_UNLOCKS.md | head -45; grep -R -nE 'R595_PARKED|R595_RECOVERY|dead_000[34]|teardown_gsp_rm\\(' src/nvidia/kernel; grep -nE 'fn drop|struct CloseFailure' src/nvidia/kernel/dma.rs; grep -R -nE 'FORCED_DRIVER_SHUTDOWN|PMU_HALTED' ~/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c" in /mnt/6tb/nvdriver
 succeeded in 0ms:
# GPU Support Matrix, Verified Parity & Unlocked Restrictions

This document contains the full technical comparison tables for `nvdriver` (`nvidia_rs.ko`) against the stock closed-source NVIDIA **580.178.04** Linux kernel driver (and **620.70.06** GSP-RM for Turing–Blackwell–Rubin).

For the high-level overview and quick start, see [README.md](../README.md). For the full reverse-engineering report with disassembly and `.rodata` addresses, see [reports/nvidia-580-artificial-restrictions-rea.md](../reports/nvidia-580-artificial-restrictions-rea.md) and [docs/blog-nvidia-artificial-restrictions.md](blog-nvidia-artificial-restrictions.md).

---

## GPU Architecture Support Matrix

Comparison of all **43 discrete GPU chip tuples** in NVIDIA **580.178.04** (`src/nvidia/src/gpu/chip_arch.rs`) plus **Rubin (`GR100`)** against `nvidia_rs.ko`:

| Architecture Family | `PMC_BOOT_42` Arch | Representative GPUs (580.178.04 / 620.70.06) | Boot Path | MMU Format | Original NVIDIA Driver | `nvidia_rs.ko` Status |
|---|---|---|---|---|---|---|
| **Maxwell 1** | `0x11` | GM107, GM108 (GTX 750/750 Ti, Quadro K620/K2200) | Pre-GSP | V1 | Supported | **HAL + Unicorn-verified offline** *(untested on physical silicon)* |
| **Maxwell 2** | `0x12` | GM200, GM204, GM206 (GTX 960–980 Ti, Titan X, Tesla M40/M60) | Pre-GSP | V1 | Supported | **HAL + Unicorn-verified offline** *(untested on physical silicon)* |
| **Pascal** | `0x13` | GP100, GP102, GP104, GP106, GP107, GP108 (Tesla P100/P40/P4, GTX 1050–1080 Ti) | Pre-GSP | V2 | Supported | **HAL + Unicorn-verified offline** *(untested on physical silicon)* |
| **Volta** | `0x14` | **GV100 (Tesla V100 PCIe / SXM2 16GB & 32GB, Quadro GV100, Titan V)** | Pre-GSP | V2 | Supported | **LIVE PHYSICAL SILICON VERIFIED (0-diff)** on 8× V100-SXM2-32GB |
| **Turing** | `0x16` | TU102, TU104, TU106, TU116, TU117 (Tesla T4, RTX 2060–2080 Ti, GTX 1650–1660 Ti) | GSP-RM (`gsp_tu10x.bin`) | V2 | Supported | **GSP-RM loader + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Ampere** | `0x17` | GA100 (`gsp_tu10x.bin`), GA102–GA107 (`gsp_ga10x.bin`) (A100, A10/A30/A40, RTX 3050–3090 Ti) | GSP-RM | V2 | Supported | **GSP-RM loader + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Hopper** | `0x18` | GH100 (H100, H200) | GSP-RM (`gsp_ga10x.bin`) | V3 | Supported | **GSP-RM loader + MMU V3 + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Ada Lovelace** | `0x19` | AD102–AD107 (L4, L40/L40S, RTX 4060–4090, RTX 6000 Ada) | GSP-RM (`gsp_ga10x.bin`) | V2 | Supported | **GSP-RM loader + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Blackwell 1** | `0x1a` | GB100, GB102, GB10B (B100, B200, GB200) | GSP-RM (`gsp_ga10x.bin`) | V3 | Supported | **GSP-RM loader + MMU V3 + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Blackwell 2** | `0x1b` | GB202, GB203, GB205, GB206, GB207, GB20B (RTX 5070–5090, RTX PRO Blackwell) | GSP-RM (`620.70.06` MCTP/NVDM default, `580` compat) | V3 | Supported | **GSP-RM 620.70.06 loader + MMU V3 + HALs wired & verified offline** *(untested on physical silicon)* |
| **Rubin** | `0x1c` | GR100 | GSP-RM (`620.70.06` MCTP/NVDM) | V3 | Supported (620.x) | **Arch profile + GSP-RM 620.70.06 wired & verified offline** *(untested on physical silicon)* |
| **Tegra SoC** | `soc != 0` | T194 / T234 / T264 (Jetson Orin / Thor) | SoC | — | Tegra builds | **Not supported** (x86_64 discrete PCIe driver only) |

---

## Verified Workloads & Subsystem Parity (GV100 Tesla V100)

All live hardware workloads below were verified side-by-side against stock NVIDIA **580.178.04** on **8× physical Tesla V100-SXM2-32GB (256 GiB VRAM)** inside disposable VFIO QEMU/KVM VMs and bare-metal Linux:

| Subsystem / Workload | Verification Scope | Result vs. Stock 580.178.04 |
|---|---|---|
| **CUDA Parity Suite v19** (`tools/cuda_parity_suite.c`) | 77/77 keys: cuBLAS, cuBLASLt, cuFFT 1D/2D, cuRAND, cuSPARSE, cuSOLVER, NVRTC, VMM, Graphs, Streams, Events, IPC, Managed Memory, Multi-Process, Multi-Context | **0 diffs** (built-in UVM & stock `nvidia-uvm.ko`), `clean_unload: true` |
| **PyTorch 2.5.1+cu124 + cuDNN 9.1.0 + NCCL 2.21.5** (`tools/pytorch_nccl_cudnn_parity.py`) | 1-GPU, 4-GPU & **8-GPU (256 GiB VRAM)** FP32/FP16 GEMM, cuDNN Conv2d/BatchNorm fwd+bwd, Transformer autograd + AdamW, CUDA Graphs, NCCL AllReduce/Broadcast/AllGather/ReduceScatter + DDP | **0 diffs** on all single-GPU & NCCL collectives (`310.98 s` vs `320.75 s` stock; built-in UVM & stock `nvidia-uvm.ko`), `clean_unload: true` |
| **`llama.cpp` (CUDA 12.9.1 `sm_70`)** (`tools/llama_cpp_parity.py`) | 1-GPU, 4-GPU & **8-GPU (256 GiB VRAM)** `SmolLM2-135M-Instruct-Q4_K_M.gguf` greedy decoding (62 CUDA graphs reused) | **0 diffs** (`output_digest: 8b37b2fb5d2a89a6`, built-in UVM & stock `nvidia-uvm.ko`), `clean_unload: true` |
| **8-GPU DDP Transformer Training** (`tools/cuda_ddp_training_parity.c`) | All 8 V100-SXM2-32GB (256 GiB VRAM), FP16/FP32 Tensor Cores, Direct PCIe P2P Ring | **0 diffs** (`4.041173 -> 0.005082`, identical FP32 weights across all 8 GPUs), `clean_unload: true` |
| **Hardware PCIe P2P Mailbox** (`tools/cuda_p2p_cyclic_read_stress.c`) | `NV50_P2P` + `NV_MMU_VER2_PTE_APERTURE_PEER_MEMORY` 4-GPU simultaneous cyclic reads + 8×8 all-to-all P2P (56/56 directed pairs, up to `10.10 GB/s` same-switch Gen3 ×16 with ACS off) | **0 diffs**, `0` timeouts, `0` mismatches |
| **Hardware MMU Fault & GR Reset RC Recovery** (`tools/cuda_rc_recovery_parity.c`) | Illegal address (`CUDA_ERROR_ILLEGAL_ADDRESS = 700`), Xid 31, synchronous GR reset + ACR reload + post-fault recovery | **0 diffs**, `clean_unload: true` |
| **NVML / `nvidia-smi -q`** | Full telemetry, UUID, PCIe, clocks, power, temp, memory, ECC, processes | **0 gaps**, `clean_unload: true` |
| **Stock `nvidia-uvm.ko` Bridge** (`kernel-open/uvm_bridge/`) | `76/76` exact `CONFIG_MODVERSIONS` CRCs (`tools/check_uvm_symbol_conformance.py`) | **76/76 PASS**, runs PyTorch/NCCL/`llama.cpp`/Parity Suite live |
| **Stock `nvidia-modeset.ko` + `nvidia-drm.ko` Bridge** (`kernel-open/modeset_bridge/`) | `1/1` exact `CONFIG_MODVERSIONS` CRC (`nvidia_get_rm_ops: 0xfb08ecf0`) | **1/1 PASS**, loads unmodified and registers `/dev/nvidia-modeset`, `/dev/dri/card0`, `/dev/dri/renderD128` |
| **NVDEC / NVENC Bitstream Decode & Encode & NVLink** (`tools/cuda_nvdec_nvenc_bitstream_parity.c`) | Unmodified `libnvidia-encode.so.580.178.04` (H.264 & HEVC encode) + `libnvcuvid.so.580.178.04` (H.264 & HEVC decode to NV12) + 6-link NVLink telemetry | **0 diffs** — H.264 (`99a9bcff0644602a` / `6f6d951ec8669c51`) & HEVC (`eaa211769a4c85cf` / `87d6520c3070f9df`), `clean_unload: true` |
src/nvidia/kernel/rmapi_engine.rs:2017:                unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0003) };
src/nvidia/kernel/rmapi_engine.rs:2025:            unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0003) };
src/nvidia/kernel/rmapi_engine.rs:2035:            unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0004) };
src/nvidia/kernel/gsp_bringup.rs:1442:                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
src/nvidia/kernel/gsp_bringup.rs:1681:static mut R595_PARKED: [ParkedR595; MAX_PARKED_R595] = [const {
src/nvidia/kernel/gsp_bringup.rs:1693:static R595_RECOVERY: [core::sync::atomic::AtomicU32; 16] =
src/nvidia/kernel/gsp_bringup.rs:1695:static R595_RECOVERY_OVERFLOW: core::sync::atomic::AtomicBool =
src/nvidia/kernel/gsp_bringup.rs:1698:/// check, the boot and `R595_PARKED` across GPUs and entry paths.
src/nvidia/kernel/gsp_bringup.rs:1723:    if R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key) {
src/nvidia/kernel/gsp_bringup.rs:1726:    for s in R595_RECOVERY.iter() {
src/nvidia/kernel/gsp_bringup.rs:1731:    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
src/nvidia/kernel/gsp_bringup.rs:1738:    R595_RECOVERY_OVERFLOW.load(Ordering::Acquire)
src/nvidia/kernel/gsp_bringup.rs:1739:        || R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key)
src/nvidia/kernel/gsp_bringup.rs:1747:    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
src/nvidia/kernel/gsp_bringup.rs:1781:pub fn teardown_gsp_rm(gpu_id: u32) {
src/nvidia/kernel/gsp_bringup.rs:2174:    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
src/nvidia/kernel/gsp_bringup.rs:2752:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
src/nvidia/kernel/rmapi_node.rs:817:            crate::gsp_bringup::teardown_gsp_rm(gpu_id);
src/nvidia/kernel/rmapi_node.rs:1839:            crate::gsp_bringup::teardown_gsp_rm(gpu_id);
117:    fn drop(&mut self) {
123:pub struct CloseFailure {
1571:        case NV_VGPU_MSG_EVENT_PMU_HALTED:
1587:        case NV_VGPU_MSG_EVENT_FORCED_DRIVER_SHUTDOWN:

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '451,569p;585,635p;775,815p'; nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '145,242p'; nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '261,325p'; grep -R -n 'nv_rs_pci_gpu_id(' kernel-open/nvidia | head -25" in /mnt/6tb/nvdriver
 succeeded in 127ms:
   451	const PROCESSOR_SUSPENDED: u32 = 0x8000_0000;
   452	/// GSP `NV_PRISCV_RISCV_CPUCTL` and its `HALTED` bit (4:4, ampere `dev_riscv_pri.h`).
   453	const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
   454	const CPUCTL_HALTED: u32 = 1 << 4;
   455	
   456	/// A register value that is real data: not all ones (dead bus / surprise removal) and not
   457	/// a PRI error code (`0xbadXXXXX`, the family stock's checked reads flag).
   458	pub const fn valid_reg_read(v: u32) -> bool {
   459	    v != u32::MAX && (v & 0xfff0_0000) != 0xbad0_0000
   460	}
   461	
   462	/// Idle-poll budgets (10 µs each) for [`unload_gsp_rm_r595`].
   463	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   464	pub struct R595UnloadPolls {
   465	    pub send: u32,
   466	    pub reply: u32,
   467	    pub suspend: u32,
   468	    pub halt: u32,
   469	}
   470	
   471	impl R595UnloadPolls {
   472	    /// Reply: `_issueRpcAndWait` grants `defaultus + defaultus / 2` (6 s with the Linux
   473	    /// graphics default); suspend and halt: `GPU_TIMEOUT_DEFAULT` (4 s).
   474	    pub const SILICON: Self = Self {
   475	        send: 100_000,
   476	        reply: 600_000,
   477	        suspend: 400_000,
   478	        halt: 400_000,
   479	    };
   480	}
   481	
   482	/// `kgspUnloadRm` (normal unload) for GSP-RM booted by FSP: `UNLOADING_GUEST_DRIVER`
   483	/// (`rpc_unloading_guest_driver_v1F_07` = {bInPMTransition 0, bGc6Entering 0, newLevel 0})
   484	/// sent with `_issueRpcAndWait` (header sequence `sequence`, the RPC counter), wait for
   485	/// its reply (events in between are dropped), `kgspWaitForProcessorSuspend_TU102`
   486	/// (`MAILBOX0 & 0x8000_0000`), then `kgspTeardown_GH100` (`kflcnWaitForHaltRiscv_GA102`:
   487	/// `CPUCTL.HALTED`). Stock logs the RPC failure but still waits; so does this.
   488	/// `halted` reports whether `HALTED` was observed, independent of the RPC outcome: only
   489	/// a halted core lets the caller hand its DMA buffers back.
   490	#[inline(never)]
   491	#[allow(clippy::too_many_arguments)]
   492	pub fn unload_gsp_rm_r595<H: SequencerHost>(
   493	    host: &mut H,
   494	    q: &mut GspRpcQueue,
   495	    mem: &mut (impl QueueMem + ?Sized),
   496	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   497	    st: &mut R595Rpc,
   498	    polls: R595UnloadPolls,
   499	) -> R595Unload {
   500	    // bInPMTransition, bGc6Entering, pad, newLevel. `_issueRpcAndWait`: refused without a
   501	    // send once fatal (RESET_REQUIRED), stock result mapping, first matching reply wins.
   502	    let payload = [0u8; 8];
   503	    let rpc_status = issue_rpc_and_wait_r595(
   504	        host,
   505	        q,
   506	        mem,
   507	        elem,
   508	        st,
   509	        func::UNLOADING_GUEST_DRIVER,
   510	        &payload,
   511	        polls.send,
   512	        polls.reply,
   513	    )
   514	    .map(|_| ());
   515	    // An all-ones read is a dead bus or PRI error, never a valid flag.
   516	    let mut suspended = false;
   517	    for _ in 0..polls.suspend.max(1) {
   518	        match host.read32(NV_PGSP_FALCON_MAILBOX0) {
   519	            Ok(v) if valid_reg_read(v) && v & PROCESSOR_SUSPENDED != 0 => {
   520	                suspended = true;
   521	                break;
   522	            }
   523	            Ok(_) => host.delay_us(10),
   524	            Err(_) => break,
   525	        }
   526	    }
   527	    let mut halted = false;
   528	    let mut halt_status = Err(NV_ERR_TIMEOUT);
   529	    for _ in 0..polls.halt.max(1) {
   530	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
   531	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
   532	                halted = true;
   533	                halt_status = Ok(());
   534	                break;
   535	            }
   536	            Ok(_) => host.delay_us(10),
   537	            Err(e) => {
   538	                halt_status = Err(e);
   539	                break;
   540	            }
   541	        }
   542	    }
   543	    R595Unload {
   544	        // kgspUnloadRm returns the RPC status first, then the teardown status; the
   545	        // suspend wait's result is not part of it.
   546	        status: rpc_status.and(halt_status),
   547	        halted,
   548	        suspended,
   549	    }
   550	}
   551	
   552	/// Outcome of [`unload_gsp_rm_r595`].
   553	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   554	pub struct R595Unload {
   555	    pub status: Result<(), NvStatus>,
   556	    /// A valid `CPUCTL.HALTED` read was observed: the core no longer runs and DMA may be
   557	    /// released.
   558	    pub halted: bool,
   559	    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
   560	    pub suspended: bool,
   561	}
   562	
   563	/// `NV_ERR_GENERIC`, `NV_ERR_RESET_REQUIRED`.
   564	pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xffff);
   565	pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
   566	/// `NV_VGPU_MSG_RESULT_RPC_API_CONTROL_NOT_SUPPORTED` and the VMIOP result range base
   567	/// (`DRF_BASE(NV_VGPU_MSG_RESULT__VMIOP)`).
   568	const RPC_API_CONTROL_NOT_SUPPORTED: u32 = 0xff10_0009;
   569	const VMIOP_RESULT_BASE: u32 = 0xff00_0000;
   585	    if e == super::gsp_msgq::status::BUSY_RETRY {
   586	        NV_ERR_GENERIC
   587	    } else {
   588	        e
   589	    }
   590	}
   591	
   592	/// Events after which stock sets `bFatalError` and sends no further RPC
   593	/// (`_kgspRpcGspEventPmuHalted`, `_kgspRpcGspForcedDriverShutdown`).
   594	pub const fn is_fatal_event(function: u32) -> bool {
   595	    function == event::PMU_HALTED || function == event::FORCED_DRIVER_SHUTDOWN
   596	}
   597	
   598	/// Synchronous-RPC state of one GSP-RM instance: `pRpc->sequence` and `bFatalError`.
   599	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   600	pub struct R595Rpc {
   601	    pub sequence: u32,
   602	    pub fatal: bool,
   603	}
   604	
   605	/// `_issueRpcAndWait`: refuse when fatal (`_kgspRpcSanityCheck` → `RESET_REQUIRED`), send
   606	/// with the next counted sequence, wait for the reply with that function and sequence
   607	/// (fatal events end the wait), bounded final drain, stock result mapping. On success the
   608	/// reply payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`; returns `len`.
   609	#[inline(never)]
   610	#[allow(clippy::too_many_arguments)]
   611	pub fn issue_rpc_and_wait_r595<H: SequencerHost>(
   612	    host: &mut H,
   613	    q: &mut GspRpcQueue,
   614	    mem: &mut (impl QueueMem + ?Sized),
   615	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   616	    st: &mut R595Rpc,
   617	    function: u32,
   618	    payload: &[u8],
   619	    send_polls: u32,
   620	    reply_polls: u32,
   621	) -> Result<usize, NvStatus> {
   622	    if st.fatal {
   623	        return Err(NV_ERR_RESET_REQUIRED);
   624	    }
   625	    let seq = st.sequence;
   626	    st.sequence = st.sequence.wrapping_add(1);
   627	    send_rpc_r595(host, q, mem, elem, function, payload, seq, send_polls)
   628	        .map_err(map_send_error)?;
   629	    wait_reply_r595(host, q, mem, elem, st, function, seq, reply_polls)
   630	}
   631	
   632	/// `_issueRpcAndWaitLarge` with `bBidirectional` (`_issueRpcLarge`): `payload` goes out as
   633	/// one record or, when larger than one RPC, as a first record plus `CONTINUATION_RECORD`s,
   634	/// every record taking a counted sequence. The reply comes back the same way: the record
   635	/// for `(function, first sequence)`, then one `CONTINUATION_RECORD` per extra request
   775	                if expired {
   776	                    break;
   777	                }
   778	                if deadline.expired(host) {
   779	                    expired = true;
   780	                    continue;
   781	                }
   782	                host.delay_us(10);
   783	            }
   784	        }
   785	    }
   786	    Err(NV_ERR_TIMEOUT)
   787	}
   788	
   789	/// What may happen to the boot memory after an R595 attempt.
   790	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   791	pub enum R595Teardown {
   792	    /// Nothing points the device at the buffers (no COT handed to FSP), or GSP is
   793	    /// confirmed halted by a valid `CPUCTL` read: free them.
   794	    Release,
   795	    /// The COT may have been published and the halt is unconfirmed: contain (clear bus
   796	    /// mastering, whatever its result), keep every buffer owned, latch recovery.
   797	    Park,
   798	}
   799	
   800	/// The ownership decision `boot_gsp_rm_r595` applies after an attempt. `engine_reset`
   801	/// is a confirmed engine reset (never true on Blackwell: an FSP-started GSP cannot be
   802	/// falcon-reset). A failed bus-master clear does not change the decision.
   803	pub const fn r595_teardown(cot_sent: bool, halted: bool, engine_reset: bool) -> R595Teardown {
   804	    if !cot_sent || halted || engine_reset {
   805	        R595Teardown::Release
   806	    } else {
   807	        R595Teardown::Park
   808	    }
   809	}
   810	
   811	/// The architecture-specific part of the boot around the init RPCs.
   812	pub trait R595Bootstrap<H> {
   813	    /// Up to the point where 595 queues the init RPCs: TU10x–AD10x reset into RISC-V,
   814	    /// program the LibOS mailboxes and run Booter Load; GH100+ send the FSP boot commands
   815	    /// and wait for the GSP target mask.
   145	
   146	impl<H: SequencerHost> R595Bootstrap<H> for Gb20xFspBootstrap<'_> {
   147	    fn start(&mut self, h: &mut H) -> Result<(), NvStatus> {
   148	        let inp = self.inp;
   149	        // GB202 `cotPayloadSignatureSize` / `cotPayloadPublicKeySize` (generated FSP HAL)
   150	        // and the 384-bit hash: refuse short or empty signing material before any write.
   151	        if inp.fmc_hash384.len() != 48
   152	            || inp.fmc_signature.len() != 96
   153	            || inp.fmc_public_key.len() != 97
   154	        {
   155	            return Err(self.fail(
   156	                h,
   157	                Gb20xStage::SigningMaterial,
   158	                gsp_fsp::status::INVALID_ARGUMENT,
   159	            ));
   160	        }
   161	        // kfspPrepareBootCommands_GH100: FSP finished its own boot (second wait; the
   162	        // first is `gb20x_pre_boot_checks`), then the COT payload. The Linux open driver is
   163	        // the `PF_KERNEL_ONLY` RM variant, whose generated `PDB_PROP_KFSP_DISABLE_FRTS_SYSMEM`
   164	        // is true: no sysmem FRTS buffer, no `0x14f4..0x14fc` programming, and the COT's
   165	        // sysmem FRTS fields stay zero. Only the vidmem FRTS request is made.
   166	        if let Err(e) = wait_secure_boot_gb202(h, inp.polls.secure_boot) {
   167	            return Err(self.fail(h, Gb20xStage::SecureBoot, e));
   168	        }
   169	        self.touched = true;
   170	        if inp.clock_boost_supported {
   171	            // A failed enable fails boot-command preparation, as in stock.
   172	            if let Err(e) = send_and_read(
   173	                h,
   174	                &[FSP_CLOCK_BOOST_FEATURE_ENABLE],
   175	                NVDM_TYPE_CLOCK_BOOST,
   176	                self.pkt,
   177	                inp.polls.fsp,
   178	            ) {
   179	                return Err(self.fail(h, Gb20xStage::ClockBoost, e));
   180	            }
   181	        }
   182	        CotPayload {
   183	            version: 2, // cotPayloadVersion on GB10x/GB20x
   184	            gsp_fmc_sysmem_offset: inp.fmc_image_dma,
   185	            frts_sysmem_offset: 0,
   186	            frts_sysmem_size: 0,
   187	            frts_vidmem_offset: gsp_fsp::frts_vidmem_offset_gb20x(),
   188	            frts_vidmem_size: FRTS_BYTES as u32,
   189	            hash384: inp.fmc_hash384,
   190	            public_key: inp.fmc_public_key,
   191	            signature: inp.fmc_signature,
   192	            gsp_boot_args_sysmem_offset: inp.fmc_params_dma,
   193	        }
   194	        .encode(self.cot)?;
   195	        // kgspBootstrap_GH100: kgspFmcResetErrorCode, then kfspSendBootCommands (whose
   196	        // kfspResetGspFmcErrorCode_HAL binds to the generated no-op `_d44104` here).
   197	        h.write32(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR, 0)?;
   198	        self.cot_sent = true;
   199	        if let Err(e) = send_and_read(h, &self.cot[..], NVDM_TYPE_COT, self.pkt, inp.polls.fsp) {
   200	            return Err(self.fail(h, Gb20xStage::Cot, e));
   201	        }
   202	        for _ in 0..inp.polls.target_mask.max(1) {
   203	            if gsp_target_mask_released(h)? {
   204	                return Ok(());
   205	            }
   206	            h.delay_us(10);
   207	        }
   208	        // Final check at expiry (`gpuTimeoutCondWait`).
   209	        if gsp_target_mask_released(h)? {
   210	            return Ok(());
   211	        }
   212	        Err(self.fail(h, Gb20xStage::TargetMask, gsp_fsp::status::TIMEOUT))
   213	    }
   214	
   215	    fn confirm_running(&mut self, h: &mut H) -> Result<(), NvStatus> {
   216	        let inp = self.inp;
   217	        // _kgspLockdownReleasedOrFmcError, polled with a final check at expiry.
   218	        let mut released = false;
   219	        let budget = inp.polls.lockdown.max(1);
   220	        for i in 0..=budget {
   221	            if lockdown_released_or_fmc_error(h, inp.fmc_params_dma)? {
   222	                released = true;
   223	                break;
   224	            }
   225	            if i < budget {
   226	                h.delay_us(10);
   227	            }
   228	        }
   229	        if !released {
   230	            return Err(self.fail(h, Gb20xStage::Lockdown, gsp_fsp::status::TIMEOUT));
   231	        }
   232	        if h.read32(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR)? != 0 {
   233	            return Err(self.fail(h, Gb20xStage::FmcError, NOT_READY));
   234	        }
   235	        if h.read32(NV_PGSP_FALCON_MAILBOX0)? != 0 {
   236	            return Err(self.fail(h, Gb20xStage::Mailbox, NOT_READY));
   237	        }
   238	        h.write32(NV_PGSP_FALCON_OS, inp.app_version)?;
   239	        let cpuctl = h.read32(NV_PGSP_RISCV_CPUCTL)?;
   240	        if !super::gsp_boot_r595::valid_reg_read(cpuctl) || cpuctl & (1 << 7) == 0 {
   241	            // "Failed to boot GSP"
   242	            return Err(self.fail(h, Gb20xStage::RiscvInactive, NOT_READY));
   261	    else if (p->dma_users && p->dma_bits != bits) error = -EBUSY;
   262	    else {
   263	        if (p->dma_bits != bits)
   264	            error = dma_set_mask_and_coherent(&p->pdev->dev, DMA_BIT_MASK(bits));
   265	        if (!error) { p->dma_bits = bits; p->dma_users++; }
   266	    }
   267	    mutex_unlock(&p->access);
   268	    return error;
   269	}
   270	void nv_rs_pci_dma_release(struct nv_rs_pci *p)
   271	{
   272	    if (!p) return;
   273	    mutex_lock(&p->access);
   274	    if (!WARN_ON_ONCE(!p->dma_users)) p->dma_users--;
   275	    mutex_unlock(&p->access);
   276	}
   277	int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)
   278	{
   279	    int error = 0;
   280	    if (!p) return -EINVAL;
   281	    mutex_lock(&p->access);
   282	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
   283	    else {
   284	        u16 cmd = 0;
   285	        if (enable) pci_set_master(p->pdev);
   286	        else pci_clear_master(p->pdev);
   287	        /* Read the command register back: success means the device now reports the
   288	         * requested Bus Master Enable state (a dead device reads all ones). */
   289	        if (pci_read_config_word(p->pdev, PCI_COMMAND, &cmd) || cmd == 0xffff ||
   290	            !!(cmd & PCI_COMMAND_MASTER) != !!enable)
   291	            error = -EIO;
   292	    }
   293	    mutex_unlock(&p->access);
   294	    return error;
   295	}
   296	int nv_rs_pci_function_present(struct nv_rs_pci *p, u32 domain, u32 bus,
   297	                               u32 slot, u32 function, bool *present)
   298	{
   299	    struct pci_dev *target;
   300	    int error = 0;
   301	    if (!present) return -EINVAL;
   302	    *present = false;
   303	    /* Linux takes a signed int domain, an 8-bit bus and PCI_DEVFN(slot,fn).
   304	     * Validate before casts/macros: malformed addresses must never alias a BDF. */
   305	    if (!p || domain > INT_MAX || bus > 255 || slot > 31 || function > 7)
   306	        return -EINVAL;
   307	    mutex_lock(&p->access);
   308	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
   309	    else {
   310	        target = pci_get_domain_bus_and_slot((int)domain, bus,
   311	                                             PCI_DEVFN(slot, function));
   312	        if (target) {
   313	            *present = !pci_dev_is_disconnected(target);
   314	            pci_dev_put(target);
   315	        }
   316	    }
   317	    mutex_unlock(&p->access);
   318	    return error;
   319	}
   320	int nv_rs_pci_read_config32(struct nv_rs_pci *p, u32 domain, u32 bus,
   321	                           u32 slot, u32 function, u32 offset, u32 *value)
   322	{
   323	    struct pci_dev *target;
   324	    int error = 0;
   325	    u32 result = 0;
kernel-open/nvidia/gpu_owner.c:161:u32 nv_rs_pci_gpu_id(struct nv_rs_pci *pci)
kernel-open/nvidia/gpu_owner.h:47:u32 nv_rs_pci_gpu_id(struct nv_rs_pci *pci);

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '125,180p'; nl -ba src/nvidia/kernel/dma.rs | sed -n '108,161p'; grep -R -nE 'stage.?3|stage3|NOTE_GSP_STAGE' tools/blackwell tools/vm/build_initramfs.sh | head -45; grep -nE 'fn status_errno' -A22 src/nvidia/kernel/gsp_bringup.rs; grep -n 'fn r595_fmc_for' -A16 src/nvidia/src/gpu/gsp_ucode.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   125	{
   126	    pr_info("nvidia_rs: Ada Tensor unlock gpu=0x%08x status=%u plm=0x%08x ss0=0x%08x ss1=0x%08x\n",
   127	            gpu_id, status, plm, ss0, ss1);
   128	}
   129	static bool dyn_bar1_p2p = true;
   130	module_param(dyn_bar1_p2p, bool, 0444);
   131	MODULE_PARM_DESC(dyn_bar1_p2p, "Enable Dynamic BAR1 P2P (RMDynBar1P2PEnable=1 + RMDisableFeatureDisablement=1) in GSP-RM registry (default: 1)");
   132	bool nv_rs_dyn_bar1_p2p(void) { return dyn_bar1_p2p; }
   133	static bool disable_ecc;
   134	module_param(disable_ecc, bool, 0444);
   135	MODULE_PARM_DESC(disable_ecc, "Zero-reboot dynamic ECC disable toggle for RMAPI/UVM/GSP-RM without flashing InfoROM (default: 0)");
   136	bool nv_rs_disable_ecc(void) { return disable_ecc; }
   137	static bool unpriv_profiling = true;
   138	module_param(unpriv_profiling, bool, 0444);
   139	MODULE_PARM_DESC(unpriv_profiling, "Allow non-root userspace CUPTI/ncu/nsys hardware performance counters (RMRestrictProfilingToAdminUsers=0; default: 1)");
   140	bool nv_rs_unpriv_profiling(void) { return unpriv_profiling; }
   141	void nv_rs_nvlink_boot_log(u32 gpu_id, bool booted, u32 status, u32 dlcmd_mask, u32 safe_mask,
   142	                           u32 cmd0_pll, u32 cmd0_phy)
   143	{
   144	    pr_info("nvidia_rs: GV100 NVLink MINION gpu=0x%08x booted=%u status=0x%08x dlcmd_mask=0x%02x safe_mask=0x%02x pll0=0x%08x phy0=0x%08x\n",
   145	            gpu_id, booted ? 1u : 0u, status, dlcmd_mask, safe_mask, cmd0_pll, cmd0_phy);
   146	}
   147	void nv_rs_nvlink_link_log(u32 gpu_a, u32 link_a, u32 gpu_b, u32 link_b, u32 state_a, u32 state_b)
   148	{
   149	    pr_info("nvidia_rs: GV100 NVLink ACTIVE gpu=0x%08x:L%u <-> gpu=0x%08x:L%u (state=%u/%u)\n",
   150	            gpu_a, link_a, gpu_b, link_b, state_a, state_b);
   151	}
   152	void nv_rs_nvlink_hshub_log(u32 gpu_id, u32 peer_id, u32 link_mask, u32 cfg0, u32 cfg1, u32 cfg2)
   153	{
   154	    pr_info("nvidia_rs: GV100 NVLink HSHUB gpu=0x%08x peer=%u mask=0x%02x cfg0=0x%08x cfg1=0x%08x cfg2=0x%08x\n",
   155	            gpu_id, peer_id, link_mask, cfg0, cfg1, cfg2);
   156	}
   157	#define NV_RS_MAX_RUNTIME_OWNERS 32
   158	static DEFINE_MUTEX(runtime_owner_lock);
   159	static struct nv_rs_gpu_owner *nv_rs_runtime_owners[NV_RS_MAX_RUNTIME_OWNERS];
   160	
   161	u32 nv_rs_pci_gpu_id(struct nv_rs_pci *pci)
   162	{
   163	    struct device *device = pci ? nv_rs_pci_device(pci) : NULL;
   164	    struct pci_dev *pdev;
   165	    if (!device)
   166	        return U32_MAX;
   167	    pdev = to_pci_dev(device);
   168	    return (((u32)pci_domain_nr(pdev->bus) & 0xffffu) << 16) |
   169	           ((u32)pdev->bus->number << 8) |
   170	           (u32)PCI_SLOT(pdev->devfn);
   171	}
   172	
   173	static int runtime_kthread_fn(void *data)
   174	{
   175	    struct nv_rs_gpu_owner *owner = data;
   176	    int err = nv_rs_gpu_first_open(&owner->key);
   177	    int i;
   178	    if (!owner->runtime_parked) {
   179	        owner->runtime_error = err ? err : -EIO;
   180	        complete(&owner->runtime_ready);
   108	}
   109	/// Owns a C context holding its PCI lease. Use Manager::shutdown, then close.
   110	/// Dropping it open frees nothing: outstanding mappings must not be freed
   111	/// implicitly, because the device may still reach them. The drop reports the
   112	/// leak (allocations and the PCI reference stay) in the kernel log.
   113	pub struct LinuxDma {
   114	    context: Option<NonNull<c_void>>,
   115	}
   116	impl Drop for LinuxDma {
   117	    fn drop(&mut self) {
   118	        if let Some(context) = self.context.take() {
   119	            unsafe { nv_rs_dma_context_leaked(context.as_ptr()) };
   120	        }
   121	    }
   122	}
   123	pub struct CloseFailure {
   124	    pub error: BackendError,
   125	    pub backend: LinuxDma,
   126	}
   127	impl LinuxDma {
   128	    /// # Safety
   129	    /// `pci` must be a live driver-owned nv_rs_pci lease, with negotiated DMA mask,
   130	    /// serialized against concurrent removal/configuration. It is never a GPU
   131	    /// currently bound to another driver. C acquires its own lease reference.
   132	    /// The caller separately keeps this module's code alive until close (GPU
   133	    /// lease, active driver callback, or exit-joined owner); PCI krefs do not.
   134	    pub unsafe fn from_owned_pci(pci: *mut c_void, bits: u32) -> Result<Self, BackendError> {
   135	        if pci.is_null() {
   136	            return Err(BackendError(-22));
   137	        }
   138	        let mut raw = core::ptr::null_mut();
   139	        status(nv_rs_dma_context_create(pci, bits, &mut raw))?;
   140	        Ok(Self {
   141	            context: Some(NonNull::new(raw).ok_or(BackendError(-5))?),
   142	        })
   143	    }
   144	    /// # Safety
   145	    /// Caller must establish exclusive CPU ownership of the range or a verified
   146	    /// GPU-coherent protocol. No concurrent device writes may race this copy;
   147	    /// CPU/device barriers alone do not drain in-flight work.
   148	    pub unsafe fn read_backing(
   149	        &mut self,
   150	        b: &Backing,
   151	        offset: u64,
   152	        destination: &mut [u8],
   153	    ) -> Result<(), BackendError> {
   154	        status(nv_rs_dma_read(
   155	            self.context()?,
   156	            &backing(b),
   157	            offset,
   158	            destination.as_mut_ptr(),
   159	            destination.len() as u64,
   160	        ))
   161	    }
tools/blackwell/build_gb202_initramfs.sh:56:        # PASS needs a clean open AND the exact stage-3 note for this BDF.
tools/blackwell/vfio_gb202_plan.py:212:    stage3 = re.search(r"\S+ \d{4}:[0-9a-f]{2}:[0-9a-f]{2}\.\d: bringup note 47530001 00000003\b", fresh)
tools/blackwell/vfio_gb202_plan.py:213:    # Exactly one open (exit 0), exactly one verdict (PASS), the stage-3 note, QEMU exit 0.
tools/blackwell/vfio_gb202_plan.py:214:    ok = rc == "0" and opens == ["0"] and verdicts == ["PASS"] and stage3 is not None
1988:fn status_errno(status: NvStatus) -> i32 {
1989-    match status {
1990-        NvStatus::OK => 0,
1991-        NvStatus::NOT_SUPPORTED => -95,
1992-        NvStatus::INVALID_ARGUMENT => -22,
1993-        NvStatus(0x65) => -110, // ETIMEDOUT
1994-        _ => -5,
1995-    }
1996-}
1997-
1998-/// Returns `true` when `boot_id` identifies a Turing–Blackwell GSP-RM architecture.
1999-pub const fn is_gsp_rm_arch(boot_id: &BootId) -> bool {
2000-    match boot_id.arch_family() {
2001-        Some(family) => family.uses_gsp_rm(),
2002-        None => false,
2003-    }
2004-}
2005-
2006-/// The R595 shared queue block, reached word by word (`read/write_shared_word`) and entry
2007-/// by entry (`read/write_backing`): GSP writes other parts of the same coherent block
2008-/// concurrently, so it is never copied wholesale.
2009-struct DmaQueueMem<'a> {
2010-    dma: &'a mut LinuxDma,
94:pub const fn r595_fmc_for(family: GspFirmwareChipFamily) -> Option<GspFmcImage> {
95-    match family {
96-        GspFirmwareChipFamily::Gb20x => Some(GB20X_595_FMC),
97-        _ => None,
98-    }
99-}
100-
101-#[cfg(test)]
102-mod tests {
103-    use super::*;
104-
105-    #[test]
106-    fn gb202_595_images_match_their_descriptors() {
107-        let b = r595_bootloader_for(GspFirmwareChipFamily::Gb20x).unwrap();
108-        assert_eq!(b.image.len(), 290_816);
109-        // The descriptor blob carried next to the image, decoded field by field.
110-        let d = include_bytes!("ucode/gsp_rm_boot_gb202_prod_desc.bin");

exec
/bin/bash -lc "nl -ba ~/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '1710,1750p'; grep -R -n 'gpuMarkDeviceForReset' ~/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp | head -30; grep -n 'fn wait_secure_boot_gb202' -A35 src/nvidia/src/gpu/gsp_fsp.rs; grep -n 'st.fatal = true' src/nvidia/src/gpu/gsp_boot_r595.rs; grep -R -nE 'fn teardown_all|teardown_all\\(' src/nvidia/kernel/gsp_bringup.rs; grep -R -nE 'MAX_GPUS|GPU_SLOTS' kernel-open/nvidia/gpu_owner.c src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 exited 1 in 0ms:
  1710	        case GPU_RECOVERY_EVENT_TYPE_GPU_DRAIN_P2P:
  1711	            gpuSetRecoveryDrainP2P(pGpu, rpc_params->value);
  1712	            break;
  1713	        case GPU_RECOVERY_EVENT_TYPE_GPU_REBOOT:
  1714	            gpuSetRecoveryRebootRequired(pGpu, rpc_params->value, pGpu->bBlockNewWorkload);
  1715	            break;
  1716	        case GPU_RECOVERY_EVENT_TYPE_SYS_REBOOT:
  1717	            sysSetRecoveryRebootRequired(pSys, rpc_params->value);
  1718	            break;
  1719	
  1720	        default:
  1721	            status = NV_ERR_INVALID_PARAMETER;
  1722	            break;
  1723	    }
  1724	
  1725	    return status;
  1726	}
  1727	
  1728	static void
  1729	_kgspRpcGspForcedDriverShutdown(OBJGPU *pGpu)
  1730	{
  1731	    KernelGsp *pKernelGsp = GPU_GET_KERNEL_GSP(pGpu);
  1732	    //
  1733	    // We received a forced driver shutdown event from GSP-RM.
  1734	    // This means that GSP will be shutting down after a GSP RM error injection test.
  1735	    // Do not attempt sending RPCs to GSP after this point, and mark the GPU for reset.
  1736	    //
  1737	    NV_PRINTF(LEVEL_ERROR,
  1738	        "Forcing driver shutdown by error injection test, marking GPU%d for reset!\n",
  1739	        gpuGetInstance(pGpu));
  1740	    gpuMarkDeviceForReset(pGpu);
  1741	    pKernelGsp->bFatalError = NV_TRUE;
  1742	}
  1743	
  1744	static NV_STATUS
  1745	_kgspRpcGspTriggerBugcheck
  1746	(
  1747	    OBJGPU *pGpu,
  1748	    OBJRPC *pRpc
  1749	)
  1750	{
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:809:        NV_ASSERT_OK(gpuMarkDeviceForReset(pGpu));
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/blackwell/kern_fsp_gb100.c:99:        NV_ASSERT_OK(gpuMarkDeviceForReset(pGpu));
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/blackwell/kern_fsp_gb202.c:84:        NV_ASSERT_OK(gpuMarkDeviceForReset(pGpu));
385:pub fn wait_secure_boot_gb202(h: &mut impl SequencerHost, polls: u32) -> Result<(), NvStatus> {
386-    for _ in 0..polls.max(1) {
387-        if h.read32(NV_THERM_I2CS_SCRATCH_GB202)? == FSP_BOOT_COMPLETE_SUCCESS {
388-            return Ok(());
389-        }
390-        h.delay_us(10);
391-    }
392-    // `gpuTimeoutCondWait` tests the condition once more when the deadline has passed.
393-    if h.read32(NV_THERM_I2CS_SCRATCH_GB202)? == FSP_BOOT_COMPLETE_SUCCESS {
394-        return Ok(());
395-    }
396-    Err(status::TIMEOUT)
397-}
398-
399-/// `_kfspIsGspTargetMaskReleased`: GSP's `HWCFG2` reads non-zero and not `0xbadf41xx`.
400-pub fn gsp_target_mask_released(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
401-    let v = h.read32(NV_PGSP_FALCON_HWCFG2)?;
402-    Ok(v != 0 && (v & 0xffff_ff00) != 0xbadf_4100)
403-}
404-
405-/// FRTS ("firmware runtime security") size: `NV_PGC6_AON_FRTS_INPUT_WPR_SIZE_..._1MB_IN_4K
406-/// << 12`, used for both the sysmem and the vidmem copy.
407-pub const FRTS_BYTES: u64 = 0x100 << 12;
408-
409-/// `kpmuReservedMemorySizeGet` on a self-init PMU (GB100/GB102/GB11x/GB20x incl.
410-/// GB20B/GB20C): align128K(backing store 0x900000 + surfaces 0x1000000 + misc 4 KiB).
411-pub const PMU_RESERVED_SELF_INIT: u64 = (0x90_0000 + 0x100_0000 + 0x1000 + 0x1_ffff) & !0x1_ffff;
412-
413-/// `memmgrGetFBEndReserveSizeEstimate_GB100` (GB10x and GB20x).
414-pub const FB_END_RESERVE_ESTIMATE_GB100: u64 = 0x22_0000;
415-
416-/// `NVDM_PAYLOAD_COT.frtsVidmemOffset` for GB20x on a normal boot (no `RmGspWprEndMargin`
417-/// override, first attempt, so `kgspGetWprEndMargin` is 0; `kfspGetExtraReservedMemorySize`
418-/// is 0 on GB20x): offset of the vidmem FRTS from the end of FB, 128 KiB aligned.
419-pub const fn frts_vidmem_offset_gb20x() -> u64 {
420-    (FB_END_RESERVE_ESTIMATE_GB100 + PMU_RESERVED_SELF_INIT + 0x1_ffff) & !0x1_ffff
762:                    st.fatal = true;
1790:pub fn teardown_all_gsp_sessions() {

codex
The C adapter confirms that unmap and free are separate steps. I found a retry-state bug between them, and I’m checking how parking, recovery, and the returned errno behave when cleanup fails.
exec
/bin/bash -lc "nl -ba ~/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/blackwell/kern_fsp_gb202.c | sed -n '50,92p'; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1560,1628p;1781,1812p'; grep -nE 'fn read32|struct GspPciHost' src/nvidia/kernel/gsp_bringup.rs; grep -nE 'kgspRpcGspEventPmuHalted' ~/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    50	)
    51	{
    52	    //
    53	    // In GB202, Bootfsm triggers FSP execution out of chip reset.
    54	    // FSP writes 0xFF value in NV_THERM_I2CS_SCRATCH register after completion of boot
    55	    //
    56	    return GPU_FLD_TEST_DRF_DEF(pGpu, _THERM_I2CS_SCRATCH, _FSP_BOOT_COMPLETE, _STATUS, _SUCCESS);
    57	}
    58	
    59	NV_STATUS
    60	kfspWaitForSecureBoot_GB202
    61	(
    62	    OBJGPU    *pGpu,
    63	    KernelFsp *pKernelFsp
    64	)
    65	{
    66	    NV_STATUS status  = NV_OK;
    67	    RMTIMEOUT timeout;
    68	
    69	    //
    70	    // Polling for FSP boot complete
    71	    // FBFalcon training during devinit alone takes 2 seconds, up to 3 on HBM3,
    72	    // but the default threadstate timeout on windows is 1800 ms. Increase to 4 seconds
    73	    // for this wait to match MODS GetGFWBootTimeoutMs.
    74	    // For flags, we must not use the GPU TMR since it is inaccessible.
    75	    // Increase to 5 seconds for WS SKUs especially needed for SKU's with larger VRAM.
    76	    //
    77	    gpuSetTimeout(pGpu, NV_MAX(gpuScaleTimeout(pGpu, 5000000), pGpu->timeoutData.defaultus),
    78	                  &timeout, GPU_TIMEOUT_FLAGS_OSTIMER | GPU_TIMEOUT_FLAGS_BYPASS_THREAD_STATE);
    79	
    80	    status = gpuTimeoutCondWait(pGpu, _kfspWaitBootCond_GB202, NULL, &timeout);
    81	
    82	    if (status != NV_OK)
    83	    {
    84	        NV_ASSERT_OK(gpuMarkDeviceForReset(pGpu));
    85	        NV_ERROR_LOG((void*) pGpu, GPU_INIT_ERROR, "Error status 0x%x while polling for FSP boot complete, "
    86	                     "0x%x, 0x%x, 0x%x, 0x%x, 0x%x",
    87	                     status,
    88	                     GPU_REG_RD32(pGpu, NV_THERM_I2CS_SCRATCH_FSP_BOOT_COMPLETE),
    89	                     GPU_REG_RD32(pGpu, NV_PFSP_FALCON_COMMON_SCRATCH_GROUP_2(0)),
    90	                     GPU_REG_RD32(pGpu, NV_PFSP_FALCON_COMMON_SCRATCH_GROUP_2(1)),
    91	                     GPU_REG_RD32(pGpu, NV_PFSP_FALCON_COMMON_SCRATCH_GROUP_2(2)),
    92	                     GPU_REG_RD32(pGpu, NV_PFSP_FALCON_COMMON_SCRATCH_GROUP_2(3)));
  1560	        if gpu_id == 0 {
  1561	            self.sessions.iter_mut().find(|s| s.active)
  1562	        } else {
  1563	            self.sessions
  1564	                .iter_mut()
  1565	                .find(|s| s.active && s.gpu_id == gpu_id)
  1566	        }
  1567	    }
  1568	
  1569	    fn any_active(&self) -> bool {
  1570	        self.sessions.iter().any(|s| s.active)
  1571	    }
  1572	
  1573	    fn has_active(&self, gpu_id: u32) -> bool {
  1574	        self.sessions
  1575	            .iter()
  1576	            .any(|s| s.active && (gpu_id == 0 || s.gpu_id == gpu_id))
  1577	    }
  1578	
  1579	    /// Exact lookup: unlike [`Self::has_active`], `0` is a real GPU id and not a wildcard.
  1580	    fn has_session(&self, gpu_id: u32) -> bool {
  1581	        self.sessions.iter().any(|s| s.active && s.gpu_id == gpu_id)
  1582	    }
  1583	
  1584	    #[inline(never)]
  1585	    #[allow(clippy::too_many_arguments)]
  1586	    fn install(
  1587	        &mut self,
  1588	        gpu_id: u32,
  1589	        pci: *mut c_void,
  1590	        family: ArchFamily,
  1591	        indices: RingIndices,
  1592	        mut dma: LinuxDma,
  1593	        wpr_dma: DmaBuffer,
  1594	        cmdq_dma: DmaBuffer,
  1595	        msgq_dma: DmaBuffer,
  1596	        mut workspace: HeapWorkspace,
  1597	    ) -> Result<(), i32> {
  1598	        if let Some(existing) = self
  1599	            .sessions
  1600	            .iter_mut()
  1601	            .find(|s| s.active && s.gpu_id == gpu_id)
  1602	        {
  1603	            existing.teardown();
  1604	        }
  1605	        let Some(slot) = self.sessions.iter_mut().find(|s| !s.active) else {
  1606	            // No slot will take these buffers. The GPU has already booted, so its GSP is
  1607	            // running with these addresses: stop it first, exactly as the non-install path
  1608	            // does. `DmaBuffer` has no `Drop`, so whatever cannot be released safely is
  1609	            // leaked deliberately rather than freed under a live engine.
  1610	            let engine_stopped = if pci.is_null() || !reset_gsp_falcon_applies_to(family) {
  1611	                false
  1612	            } else {
  1613	                let mut host = GspPciHost {
  1614	                    pci,
  1615	                    reg_save_area: [0; 8],
  1616	                    queue: None,
  1617	                };
  1618	                reset_gsp_falcon(&mut host).is_ok()
  1619	            };
  1620	            if engine_stopped {
  1621	                let state = workspace.as_mut();
  1622	                if let Some(b) = state.bootloader_dma.take() {
  1623	                    b.release(&mut dma);
  1624	                }
  1625	                if let Some(b) = state.crash_report_dma.take() {
  1626	                    b.release(&mut dma);
  1627	                }
  1628	                if let Some(b) = state.signature_dma.take() {
  1781	pub fn teardown_gsp_rm(gpu_id: u32) {
  1782	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1783	    if let Some(session) = pool.by_gpu_mut(gpu_id) {
  1784	        session.teardown();
  1785	    }
  1786	}
  1787	
  1788	/// Tears down all live GSP-RM sessions (sending `UNLOADING_GUEST_DRIVER` on each) during shutdown.
  1789	#[inline(never)]
  1790	pub fn teardown_all_gsp_sessions() {
  1791	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1792	    for session in pool.sessions.iter_mut() {
  1793	        if session.active {
  1794	            session.teardown();
  1795	        }
  1796	    }
  1797	}
  1798	
  1799	/// Forwards an RM ioctl escape (`ALLOC` `0x2b`, `CONTROL` `0x2a`, `FREE` `0x29`,
  1800	/// `DUP_OBJECT` `0x34`, `MAP_MEMORY_DMA` `0x57`) over the live GSP-RM RPC command queue
  1801	/// for `gpu_id`.
  1802	///
  1803	/// Returns `Some(status)` when forwarded to GSP-RM (with `top` status word and `params`
  1804	/// updated in-place), or `None` when no GSP-RM session owns `gpu_id` or the escape is
  1805	/// handled locally.
  1806	#[inline(never)]
  1807	pub fn forward_escape(
  1808	    gpu_id: u32,
  1809	    escape: u32,
  1810	    top: &mut [u8],
  1811	    params: &mut [u8],
  1812	) -> Option<NvStatus> {
693:    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
766:struct GspPciHost<'a> {
773:    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
2104:    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
3132:        fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
186:static void _kgspRpcGspEventPmuHalted(OBJGPU *);
1572:            _kgspRpcGspEventPmuHalted(pGpu);
1678:_kgspRpcGspEventPmuHalted(OBJGPU *pGpu)

exec
/bin/bash -lc "grep -nE 'BME|parking|J13|cleanup' reports/codex-review-r595-round11.md | cut -c1-560 | head -28; grep -R -n 'teardown_all_gsp_sessions\\|nv_rs_rmapi_shutdown\\|nv_rs_rmapi_release_gpu' src/nvidia/kernel kernel-open/nvidia --include='*.rs' --include='*.c' | head -48; nl -ba src/nvidia/kernel/rmapi_node.rs | sed -n '800,827p;1824,1850p'; grep -R -n 'int nv_rs_gpu_first_open\\|nv_rs_gpu_first_open(' src/nvidia/kernel kernel-open/nvidia --include='*.rs' --include='*.c' | head -30; git -C ~/src/open-gpu-kernel-modules-595.99.02 describe --tags --exact-match HEAD" in /mnt/6tb/nvdriver
 succeeded in 0ms:
14:Adversarial review, round 11, narrow scope. Previous round 10 (reports/codex-review-r595-round10.md) raised 'Cleanup failures lose the retry owner' (J13). The fix is in src/nvidia/kernel/gsp_bringup.rs: DmaBuffer::try_release, release_slot, release_r595 now returning bool, retire_r595 (parks workspace+DMA context via park_r595 on any failure), and the call sites in boot_gsp_rm_r595 and the live-session teardown (notes 0xdead0003/0xdead0004). Review only that change against stock 595 behavior and kernel-safety: can any path still free memory the device
16:I’ll trace ownership through the R595 boot and teardown paths, then check the shared payload cleanup and the stock code available in the tree. I’ll keep the review read-only.
45:| **High** | **Session publication and lookup lack a common lock.** Ordinary ioctls serialize on `nv_rs_rmapi_lock`. Runtime first-open runs outside it, and the diagnostic node calls first-open directly. `install_r595_session` sets `active` before populating the engine, workspace and DMA owner. The boot claim covers neither forwarding nor teardown. Live teardown can also enter the static parking table outside the boot claim. [Install] · [Forward] · [Park] · [Open lock boundary] | [Send requires GPU lock] · [Poll and interrupt exclusion] | Reserve the 
47:| **High** | **Successful runtime boot reports `-EIO` and leaves a live session.** The GSP first-open branch returns immediately after install. The runtime worker interprets a return without `runtime_parked` as failure, including `err == 0`. The opening file fails, while the installed slot survives. [GSP return] · [Worker result] · [File-open result] | [595 initialization completion]. The worker contract is repository-specific. | Give the worker an explicit persistent-GSP success and stop path. Publish readiness only after install succeeds. Make insta
57:| **Medium** | **Cleanup failures lose the retry owner.** The normal confirmed-halt path takes every descriptor, ignores unmap/release errors, ignores `close_in_place()` failure, then drops the workspace. `LinuxDma::drop` deliberately leaves an open C context allocated. The leak is conditional and **unobserved**. [Descriptor release] · [Teardown close] · [DMA drop contract] | [595 resource destruction]. Retry ownership is repository-specific. | Return cleanup errors and retain failed descriptors and their DMA context until cleanup completes. Add an of
60:For an exclusively owned session, the normal unload core does preserve an important part of stock behavior: it sends the zeroed normal-unload payload, attempts the suspend and halt waits after an RPC error, and gives the RPC error precedence. The kernel releases on confirmed halt or otherwise attempts BME clear and parks the workspace and DMA context. The ownership defects above concern how the kernel reaches, publishes and retires that session. [Rust unload] · [595 unload] · [595 halt criterion]
62:**Verification boundary.** The archived gate-enabled module is a level-1 artifact predating the live-session source. A gate-enabled level-9 build, 30/30 validation for that build, kernel execution of the forwarding and parking paths, and physical GB202 behavior remain **unverified**. The retained native-compute gate log reports a missing `clc3c0qmd.h`. This review changed no files and accessed no GPU. [Archive level] · [Archived audit] · [Validation log]
365:  2133	/// any buffer failed to release; those stay in their workspace slots (Codex J13), so the
397:  2165	/// to close, keeps the whole workspace and context owned in the parking table (latching
975:  2743	        // A cleanup failure keeps everything owned (parked) and fails the attempt.
982:  2750	        // BME clear is noted; the memory stays owned either way.
1949:  1691	/// apart from the parking table so the latch survives even when no parking slot is left;
2862:  2743	        // A cleanup failure keeps everything owned (parked) and fails the attempt.
2869:  2750	        // BME clear is noted; the memory stays owned either way.
3113:  1691	/// apart from the parking table so the latch survives even when no parking slot is left;
3466:  2133	/// any buffer failed to release; those stay in their workspace slots (Codex J13), so the
3498:  2165	/// to close, keeps the whole workspace and context owned in the parking table (latching
3839:  1691	/// apart from the parking table so the latch survives even when no parking slot is left;
5226:The C adapter confirms that unmap and free are separate steps. I found a retry-state bug between them, and I’m checking how parking, recovery, and the returned errno behave when cleanup fails.
src/nvidia/kernel/gsp_bringup.rs:1790:pub fn teardown_all_gsp_sessions() {
src/nvidia/kernel/rmapi_node.rs:1644:            crate::gsp_bringup::teardown_all_gsp_sessions();
   800	            base: 0,
   801	            last: 0x3_dfff_ffff,
   802	        });
   803	    }
   804	    (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).activate_legacy(gpu_id, pci, profile, main_ctx_size);
   805	    crate::modeset_ffi::register_live_gpu(gpu_id);
   806	}
   807	
   808	/// Deactivates the live GV100/legacy/GSP-RM engine before teardown.
   809	#[cfg(not(nv_rs_edu_guest))]
   810	pub(crate) unsafe fn deactivate_runtime(pci: *mut core::ffi::c_void) {
   811	    extern "C" {
   812	        fn nv_rs_pci_gpu_id(pci: *mut core::ffi::c_void) -> u32;
   813	    }
   814	    let gpu_id = nv_rs_pci_gpu_id(pci);
   815	    if gpu_id != u32::MAX {
   816	        if crate::gsp_bringup::has_active_session(gpu_id) {
   817	            crate::gsp_bringup::teardown_gsp_rm(gpu_id);
   818	        }
   819	        (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).deactivate_gpu(gpu_id);
   820	        let node_ptr = RMAPI_NODE_PTR;
   821	        if !node_ptr.is_null() {
   822	            let node = &mut *node_ptr;
   823	            if let Some(facts) = node.gpus.facts_mut(gpu_id) {
   824	                facts.video = None;
   825	            }
   826	        }
   827	    }
  1824	
  1825	/// A file of the device node `minor` was released; with the last one the GPU is detached
  1826	/// and the devices bound to it are freed. Returns the number of devices freed.
  1827	///
  1828	/// # Safety
  1829	/// As for `nv_rs_rmapi_gpu_open`.
  1830	#[no_mangle]
  1831	pub unsafe extern "C" fn nv_rs_rmapi_gpu_release(node: *mut Node, minor: u32) -> i32 {
  1832	    if !valid(node) {
  1833	        return EINVAL;
  1834	    }
  1835	    let freed = (&mut *node).gpu_release_with(&mut KernelOs, minor) as i32;
  1836	    #[cfg(not(nv_rs_edu_guest))]
  1837	    if let Some(gpu_id) = (&*node).gpus.gpu_id_of_minor(minor) {
  1838	        if freed > 0 && crate::gsp_bringup::has_active_session(gpu_id) {
  1839	            crate::gsp_bringup::teardown_gsp_rm(gpu_id);
  1840	        }
  1841	    }
  1842	    freed
  1843	}
  1844	
  1845	/// The NV status of `NV_ESC_REGISTER_FD` for a calling file and the file its descriptor
  1846	/// names (`target_control`: it is a control file of this driver).
  1847	#[no_mangle]
  1848	pub extern "C" fn nv_rs_rmapi_register_fd(
  1849	    caller_registered: bool,
  1850	    target_control: bool,
src/nvidia/kernel/adapter_start.rs:1711:pub unsafe extern "C" fn nv_rs_gpu_first_open(key: *const gpu_registry::Key) -> i32 {
kernel-open/nvidia/gpu_owner.c:176:    int err = nv_rs_gpu_first_open(&owner->key);
kernel-open/nvidia/gpu_owner.c:561:    return nv_rs_gpu_first_open(&owner->key);
595.99.02

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/adapter_start.rs | sed -n '1710,1810p'; grep -nE 'boot_gsp_rm\\(|bus_master|set_master' src/nvidia/kernel/adapter_start.rs kernel-open/nvidia/gpu_owner.c kernel-open/nvidia/pci_adapter.c | head -70; grep -nE 'fn gb20x_pre_boot_checks' -A38 src/nvidia/src/gpu/gsp_boot_gb20x.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1710	#[no_mangle]
  1711	pub unsafe extern "C" fn nv_rs_gpu_first_open(key: *const gpu_registry::Key) -> i32 {
  1712	    if key.is_null() || !(key as usize).is_multiple_of(core::mem::align_of::<gpu_registry::Key>()) {
  1713	        return -22;
  1714	    }
  1715	    let result: Result<(), i32> = (|| {
  1716	        let lease = gpu_registry::acquire(key.read())?;
  1717	        lease.with_open_power(|| {
  1718	            // Detect architecture from (PMC_BOOT_0, PMC_BOOT_42):
  1719	            // - Turing / Ampere / Ada / Hopper / Blackwell -> GSP-RM firmware loader & live RPC session.
  1720	            // - Maxwell (GM107-GM206) / Pascal (GP100-GP108) -> pre-GSP legacy_hal bring-up & runtime.
  1721	            // - Volta (GV100) -> existing pre-GSP faithful first-open path (100% unchanged).
  1722	            let boot = lease.boot()?;
  1723	            let boot_id = nv_rs_core::gpu::chip_arch::BootId::from_pmc_boot(boot.boot0, boot.boot42);
  1724	            if crate::gsp_bringup::is_gsp_rm_arch(&boot_id) {
  1725	                let runtime = unsafe { nv_rs_runtime_engines() };
  1726	                let level = if runtime {
  1727	                    9
  1728	                } else {
  1729	                    unsafe { nv_rs_bringup_level() }
  1730	                };
  1731	                return crate::gsp_bringup::boot_gsp_rm(&lease, boot_id, level);
  1732	            }
  1733	            if let Some(legacy_profile) =
  1734	                nv_rs_core::gpu::legacy_hal::chip::profile_for_pmc_boot(boot.boot0, boot.boot42)
  1735	            {
  1736	                let runtime = unsafe { nv_rs_runtime_engines() };
  1737	                let level = if runtime {
  1738	                    9
  1739	                } else {
  1740	                    unsafe { nv_rs_bringup_level() }
  1741	                };
  1742	                return boot_maxwell_pascal_pre_gsp(&lease, legacy_profile, level, runtime);
  1743	            }
  1744	            let (pci_token, _irq) = {
  1745	                let mut guard = lease.lock_register_io()?;
  1746	                let pci_token = guard.pci_token();
  1747	                device_software::admit_cold_irq(&lease, &mut guard)?;
  1748	                let irq = ColdRegistration::register(&mut guard)?;
  1749	                #[cfg(nv_rs_edu_guest)]
  1750	                if vm_verify_open_irq(guard.pci_token(), irq.mode()) != 0 {
  1751	                    return Err(-5);
  1752	                }
  1753	                (pci_token, irq)
  1754	            };
  1755	            #[cfg(not(nv_rs_edu_guest))]
  1756	            struct ColdIrqPublish(*mut core::ffi::c_void);
  1757	            #[cfg(not(nv_rs_edu_guest))]
  1758	            impl Drop for ColdIrqPublish {
  1759	                fn drop(&mut self) {
  1760	                    crate::rmapi_engine::set_cold_irq_handle(self.0, core::ptr::null_mut());
  1761	                }
  1762	            }
  1763	            #[cfg(not(nv_rs_edu_guest))]
  1764	            crate::rmapi_engine::set_cold_irq_handle(pci_token, _irq.raw_ptr());
  1765	            #[cfg(not(nv_rs_edu_guest))]
  1766	            let _irq_pub = ColdIrqPublish(pci_token);
  1767	            runtime_threads::with(|registry| {
  1768	                let mut services = ThreadServices::new(UnavailableDiagnostics);
  1769	                let mut current = registry
  1770	                    .enter(
  1771	                        nv_rs_core::gpu::thread_timeout::NODE_DEVICE_INIT,
  1772	                        nv_rs_gpu_first_open as *const () as u64,
  1773	                        &mut services,
  1774	                    )
  1775	                    .map_err(status_errno)?
  1776	                    .ok_or(-95)?;
  1777	                let _api = ApiGuard::acquire();
  1778	                let mut guard = lease.lock_register_io()?;
  1779	                #[cfg(nv_rs_edu_guest)]
  1780	                let prepared = device_software::prepare_edu(&lease, &mut guard);
  1781	                #[cfg(not(nv_rs_edu_guest))]
  1782	                let prepared = device_software::prepare(&lease, &mut guard);
  1783	                prepared.map_err(|error| error.kernel)?;
  1784	                configure_timeout_with(&lease, &mut guard, |owner, view| {
  1785	                    if !core::ptr::eq(owner, current.registry()) {
  1786	                        return Err(-19);
  1787	                    }
  1788	                    initialize_timeout(view, &mut current, &mut services)
  1789	                })?;
  1790	                drop(guard);
  1791	                let inventory = unsafe { nv_rs_hardware_inventory() };
  1792	                let runtime = unsafe { nv_rs_runtime_engines() };
  1793	                let level = if runtime {
  1794	                    9
  1795	                } else {
  1796	                    unsafe { nv_rs_bringup_level() }
  1797	                };
  1798	                run_first_open_stages(&lease, inventory, runtime, level)
  1799	            })?
  1800	        })?
  1801	    })();
  1802	    result.map_or_else(|error| error, |()| 0)
  1803	}
  1804	
  1805	#[derive(Debug)]
  1806	pub(crate) enum PmuWaitError {
  1807	    Device(device_software::Error),
  1808	    TimeoutAssociation(timeout_runtime::Error),
  1809	    Service(NvStatus),
  1810	}
src/nvidia/kernel/adapter_start.rs:1731:                return crate::gsp_bringup::boot_gsp_rm(&lease, boot_id, level);
kernel-open/nvidia/pci_adapter.c:277:int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)
kernel-open/nvidia/pci_adapter.c:285:        if (enable) pci_set_master(p->pdev);
324:pub fn gb20x_pre_boot_checks(
325-    h: &mut impl SequencerHost,
326-    secure_boot_polls: u32,
327-) -> Result<(), NvStatus> {
328-    wait_secure_boot_gb202(h, secure_boot_polls)?;
329-    // An unreadable fuse (all ones / PRI error) must not pass as "production".
330-    let fuse = h.read32(NV_FUSE_OPT_SECURE_GSP_DEBUG_DIS)?;
331-    if !super::gsp_boot_r595::valid_reg_read(fuse) || fuse & 1 == 0 {
332-        return Err(NvStatus::NOT_SUPPORTED);
333-    }
334-    // `gpuIsCCEnabledInHw_GB100`: a board left in confidential-compute mode needs the CC
335-    // signature, SPDM and the CC FMC image, none of which this driver provides.
336-    let cc = h.read32(NV_PMC_ZB_SCRATCH_RESET_2_CC)?;
337-    if !super::gsp_boot_r595::valid_reg_read(cc) || cc & 1 != 0 {
338-        return Err(NvStatus::NOT_SUPPORTED);
339-    }
340-    Ok(())
341-}
342-
343-/// `_kgspBootGspRm`'s "fail early if WPR2 is up" (`kgspIsWpr2Up_GB100`; GB202 has no
344-/// `PREINITIALIZED_WPR_REGION`), run where stock runs it: after the clock-boost query and
345-/// payload preparation, right before the WPR meta is populated. Read-only.
346-pub fn gb20x_check_wpr2_down(h: &mut impl SequencerHost) -> Result<(), NvStatus> {
347-    let v = h.read32(NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI)?;
348-    // A dead bus or PRI error is not a WPR2 address; refuse it too.
349-    if !super::gsp_boot_r595::valid_reg_read(v) || (v >> 4) != 0 {
350-        return Err(INVALID_STATE);
351-    }
352-    Ok(())
353-}
354-#[cfg(test)]
355-mod tests;

exec
/bin/bash -lc "nl -ba ~/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '1677,1698p'; grep -nE 'retire_r595|park_r595|release_slot|try_release|dead_000[34]|r595_teardown' src/nvidia/kernel/gsp_bringup.rs src/nvidia/src/gpu/gsp_boot_r595/tests.rs | tail -48; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2092,2124p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1677	static void
  1678	_kgspRpcGspEventPmuHalted(OBJGPU *pGpu)
  1679	{
  1680	    KernelGsp *pKernelGsp = GPU_GET_KERNEL_GSP(pGpu);
  1681	    //
  1682	    // We received a PMU halted event from GSP-RM.
  1683	    // PMU cannot be recovered at this point and the GPU was marked for reset,
  1684	    // don't send any more RPCs to avoid future PMU and GSP errors.
  1685	    //
  1686	    NV_PRINTF(LEVEL_ERROR, "Received signal from GSP that PMU has halted.\n");
  1687	    pKernelGsp->bFatalError = NV_TRUE;
  1688	}
  1689	
  1690	/*!
  1691	 * Receive GPU recovery action notification from GSP
  1692	 *
  1693	 */
  1694	static NV_STATUS
  1695	_kgspRpcGspEventRecoveryAction
  1696	(
  1697	    OBJGPU *pGpu,
  1698	    OBJRPC *pRpc
src/nvidia/kernel/gsp_bringup.rs:374:        let _ = self.try_release(dma);
src/nvidia/kernel/gsp_bringup.rs:379:    fn try_release(self, dma: &mut LinuxDma) -> Result<(), Self> {
src/nvidia/kernel/gsp_bringup.rs:390:fn release_slot(slot: &mut Option<DmaBuffer>, dma: &mut LinuxDma) -> bool {
src/nvidia/kernel/gsp_bringup.rs:393:        Some(b) => match b.try_release(dma) {
src/nvidia/kernel/gsp_bringup.rs:1434:            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
src/nvidia/kernel/gsp_bringup.rs:1439:            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
src/nvidia/kernel/gsp_bringup.rs:1442:                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
src/nvidia/kernel/gsp_bringup.rs:1445:            park_r595(self.gpu_id, owned, dma);
src/nvidia/kernel/gsp_bringup.rs:1745:fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma) {
src/nvidia/kernel/gsp_bringup.rs:2134:/// caller must keep the workspace and its DMA context (`retire_r595`).
src/nvidia/kernel/gsp_bringup.rs:2139:    let mut ok = release_slot(&mut ws.r595_queue, dma);
src/nvidia/kernel/gsp_bringup.rs:2141:        ok &= release_slot(slot, dma);
src/nvidia/kernel/gsp_bringup.rs:2143:    ok &= release_slot(&mut ws.r595_libos, dma);
src/nvidia/kernel/gsp_bringup.rs:2144:    ok &= release_slot(&mut ws.r595_rmargs, dma);
src/nvidia/kernel/gsp_bringup.rs:2145:    ok &= release_slot(&mut ws.r595_state_monitor, dma);
src/nvidia/kernel/gsp_bringup.rs:2146:    ok &= release_slot(&mut ws.r595_wpr, dma);
src/nvidia/kernel/gsp_bringup.rs:2147:    ok &= release_slot(&mut ws.r595_fmc_image, dma);
src/nvidia/kernel/gsp_bringup.rs:2148:    ok &= release_slot(&mut ws.r595_fmc_params, dma);
src/nvidia/kernel/gsp_bringup.rs:2149:    ok &= release_slot(&mut ws.r595_notify, dma);
src/nvidia/kernel/gsp_bringup.rs:2150:    ok &= release_slot(&mut ws.bootloader_dma, dma);
src/nvidia/kernel/gsp_bringup.rs:2151:    ok &= release_slot(&mut ws.crash_report_dma, dma);
src/nvidia/kernel/gsp_bringup.rs:2152:    ok &= release_slot(&mut ws.signature_dma, dma);
src/nvidia/kernel/gsp_bringup.rs:2153:    ok &= release_slot(&mut ws.radix3_dma, dma);
src/nvidia/kernel/gsp_bringup.rs:2155:        ok &= release_slot(slot, dma);
src/nvidia/kernel/gsp_bringup.rs:2158:        ok &= release_slot(slot, dma);
src/nvidia/kernel/gsp_bringup.rs:2169:fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
src/nvidia/kernel/gsp_bringup.rs:2174:    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
src/nvidia/kernel/gsp_bringup.rs:2175:    park_r595(gpu_id, ws, dma);
src/nvidia/kernel/gsp_bringup.rs:2490:        let _ = retire_r595(gpu_id, pci, ws, dma);
src/nvidia/kernel/gsp_bringup.rs:2516:        let _ = retire_r595(gpu_id, pci, ws, dma);
src/nvidia/kernel/gsp_bringup.rs:2522:        let _ = retire_r595(gpu_id, pci, ws, dma);
src/nvidia/kernel/gsp_bringup.rs:2736:    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
src/nvidia/kernel/gsp_bringup.rs:2744:        if !retire_r595(gpu_id, pci, ws, dma) {
src/nvidia/kernel/gsp_bringup.rs:2752:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
src/nvidia/kernel/gsp_bringup.rs:2755:        park_r595(gpu_id, ws, dma);
src/nvidia/kernel/gsp_bringup.rs:2782:        park_r595(gpu_id, ws, dma);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:958:    assert_eq!(r595_teardown(false, false, false), Release); // COT never sent
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:959:    assert_eq!(r595_teardown(true, true, false), Release); // valid HALTED
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:960:    assert_eq!(r595_teardown(true, false, true), Release); // confirmed reset
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:961:    assert_eq!(r595_teardown(true, false, false), Park); // published, unknown
  2092	            }
  2093	        }
  2094	    }
  2095	}
  2096	
  2097	/// Register host for the R595 boot: no ring-copy hooks, the queues live in shared memory.
  2098	struct R595Host<'a> {
  2099	    regs: &'a mut LockedGpuRegisters,
  2100	    reg_save_area: [u32; 8],
  2101	}
  2102	
  2103	impl RegisterIo for R595Host<'_> {
  2104	    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
  2105	        self.regs.read32(offset)
  2106	    }
  2107	    fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
  2108	        self.regs.write32(offset, value)
  2109	    }
  2110	}
  2111	
  2112	impl SequencerHost for R595Host<'_> {
  2113	    fn delay_us(&mut self, us: u32) {
  2114	        unsafe { nv_rs_os_busy_us(us) };
  2115	    }
  2116	    fn store_reg(&mut self, index: u32, value: u32) -> Result<(), NvStatus> {
  2117	        let slot = self
  2118	            .reg_save_area
  2119	            .get_mut(index as usize)
  2120	            .ok_or(NvStatus::INVALID_ARGUMENT)?;
  2121	        *slot = value;
  2122	        Ok(())
  2123	    }
  2124	    fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {

exec
/bin/bash -lc "ls -a tests/dma-mock; grep -nE 'unmap|release|context_close|ENODEV' tests/dma-mock/fixture.c | head -60; grep -nE 'fn pre_boot_checks|fn wait_reply_r595' src/nvidia/src/gpu/gsp_boot_r595.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
.
..
bar2_tables_ffi.rs
clock_store.c
clock_store.rs
dma_mock.h
fault_backing_vectors.rs
fault_bar2_ffi.rs
fault_owner_ffi.rs
fault_ring_ffi.rs
ffi.c
ffi.rs
fixture.c
gpu_registry.c
gpu_registry.rs
linux
page_table_oracle.c
rom_capture.c
rom_capture.rs
shared_bar2_ffi.rs
small_vm_ffi.rs
system_memory_exports.rs
system_memory_ffi.c
system_memory_ffi.rs
system_memory_real_lease.rs
timer_event_ffi.rs
timer_init.c
timer_init.rs
vram_ffi.rs
vram_model.h
wpr_owner.rs
wpr_registry.c
9:static void lifecycle(void){struct nv_rs_dma_context*c=open_context();struct nv_rs_dma_backing b,forged;struct nv_rs_dma_mapping m;CHECK(device.refs==2&&device.dma_users==1);CHECK(nv_rs_dma_allocate(c,4096,4096,&b)==0);CHECK(b.coherent==1&&b.reserved==0&&b.cpu_token==b.token);for(size_t i=0;i<4096;i++)CHECK(((unsigned char*)c->slots[0].cpu)[i]==0);CHECK(nv_rs_dma_context_close(c)==-EBUSY);CHECK(nv_rs_dma_flush_sysmem(c,&b)==-EINVAL);CHECK(nv_rs_dma_map(c,&b,&m)==0);CHECK(nv_rs_dma_flush_sysmem(NULL,&b)==-EINVAL);CHECK(nv_rs_dma_flush_sysmem(c,&b)==0);CHECK(mock_full_barriers==1);CHECK(nv_rs_dma_map(c,&b,&m)==-EBUSY);CHECK(nv_rs_dma_release(c,&b)==-EBUSY);CHECK(nv_rs_dma_sync_device(c,&b,&m,0,4096)==0);CHECK(nv_rs_dma_sync_cpu(c,&b,&m,4095,1)==0);CHECK(mock_device_barriers==2&&mock_cpu_barriers==1);CHECK(nv_rs_dma_sync_cpu(c,&b,&m,4095,2)==-EINVAL);CHECK(nv_rs_dma_sync_device(c,&b,&m,U64_MAX,2)==-EINVAL);forged=b;forged.bytes++;CHECK(nv_rs_dma_flush_sysmem(c,&forged)==-EINVAL);CHECK(nv_rs_dma_release(c,&forged)==-EINVAL);CHECK(nv_rs_dma_unmap(c,&b,&m)==0);CHECK(nv_rs_dma_flush_sysmem(c,&b)==-EINVAL);CHECK(nv_rs_dma_unmap(c,&b,&m)==-EINVAL);CHECK(nv_rs_dma_release(c,&b)==0);CHECK(nv_rs_dma_release(c,&b)==-EINVAL);CHECK(nv_rs_dma_context_close(c)==0);CHECK(device.refs==1&&device.dma_users==0&&mock_live_allocations==0);}
10:static void failures(void){struct nv_rs_dma_context*c=open_context();struct nv_rs_dma_backing b;struct nv_rs_dma_mapping m;unsigned before=mock_live_allocations;CHECK(nv_rs_dma_allocate(c,0,4096,&b)==-EINVAL);CHECK(nv_rs_dma_allocate(c,4096,3,&b)==-EINVAL);mock_alloc_failure=true;CHECK(nv_rs_dma_allocate(c,4096,4096,&b)==-ENOMEM);mock_alloc_failure=false;mock_address=1;CHECK(nv_rs_dma_allocate(c,4096,4096,&b)==-ERANGE);mock_address=1ULL<<40;CHECK(nv_rs_dma_allocate(c,4096,4096,&b)==-ERANGE);mock_address=0;CHECK(mock_live_allocations==before);mock_remove_during_allocate=true;CHECK(nv_rs_dma_allocate(c,4096,4096,&b)==-ENODEV);CHECK(mock_live_allocations==before);mock_remove_during_allocate=false;device.removed=false;CHECK(nv_rs_dma_allocate(c,4096,4096,&b)==0);device.removed=true;CHECK(nv_rs_dma_map(c,&b,&m)==-ENODEV);CHECK(nv_rs_dma_allocate(c,4096,4096,&b)==-ENODEV);CHECK(nv_rs_dma_release(c,&b)==0);CHECK(nv_rs_dma_context_close(c)==0);device.removed=false;}
11:static void cpu_copy(void){struct nv_rs_dma_context*c=open_context();struct nv_rs_dma_backing b,bad;unsigned char input[4]={1,2,3,4},output[8];memset(output,0xff,sizeof output);CHECK(nv_rs_dma_allocate(c,4096,4096,&b)==0);CHECK(nv_rs_dma_write(c,&b,4092,input,4)==0);CHECK(nv_rs_dma_read(c,&b,4092,output+2,4)==0);CHECK(output[0]==0xff&&output[1]==0xff&&output[6]==0xff&&output[7]==0xff);CHECK(!memcmp(output+2,input,4));CHECK(nv_rs_dma_write(c,&b,4093,input,4)==-EINVAL);CHECK(nv_rs_dma_read(c,&b,U64_MAX,output,2)==-EINVAL);CHECK(nv_rs_dma_read(c,&b,0,NULL,1)==-EINVAL);CHECK(nv_rs_dma_write(c,&b,4096,NULL,0)==0);CHECK(nv_rs_dma_read(c,&b,4097,NULL,0)==-EINVAL);bad=b;bad.token++;CHECK(nv_rs_dma_read(c,&bad,0,output,1)==-EINVAL);CHECK(nv_rs_dma_release(c,&b)==0);CHECK(nv_rs_dma_context_close(c)==0);}
12:static void cross_context(void){struct nv_rs_dma_context*a=open_context(),*b=open_context();struct nv_rs_dma_backing x,y;struct nv_rs_dma_mapping map;CHECK(nv_rs_dma_allocate(a,4096,4096,&x)==0);CHECK(nv_rs_dma_allocate(b,4096,4096,&y)==0);CHECK(x.token!=y.token);CHECK(nv_rs_dma_map(b,&x,&map)==-EINVAL);CHECK(nv_rs_dma_release(a,&y)==-EINVAL);CHECK(nv_rs_dma_flush_sysmem(a,&y)==-EINVAL);CHECK(nv_rs_dma_release(a,&x)==0);CHECK(nv_rs_dma_release(b,&y)==0);CHECK(nv_rs_dma_context_close(a)==0);CHECK(nv_rs_dma_context_close(b)==0);}
35: CHECK(nv_rs_dma_read_word(a,&b,&m,0,&word)==-ENODEV);
36: CHECK(nv_rs_dma_write_word(a,&b,&m,0,0)==-ENODEV);
37: CHECK(nv_rs_dma_unmap(a,&b,&m)==0);
38: CHECK(nv_rs_dma_release(a,&b)==0);
39: CHECK(nv_rs_dma_context_close(a)==0);CHECK(nv_rs_dma_context_close(other)==0);
42:static void capacity_and_generation(void){struct nv_rs_dma_context*c=open_context();struct nv_rs_dma_backing b[NV_RS_DMA_SLOTS],other;struct nv_rs_dma_mapping m;for(unsigned i=0;i<NV_RS_DMA_SLOTS;i++)CHECK(nv_rs_dma_allocate(c,4096,4096,&b[i])==0);CHECK(nv_rs_dma_allocate(c,4096,4096,&other)==-ENOSPC);CHECK(nv_rs_dma_release(c,&b[0])==0);CHECK(nv_rs_dma_allocate(c,4096,4096,&other)==0);CHECK(other.token!=b[0].token);CHECK(nv_rs_dma_map(c,&b[0],&m)==-EINVAL);CHECK(nv_rs_dma_release(c,&other)==0);for(unsigned i=1;i<NV_RS_DMA_SLOTS;i++)CHECK(nv_rs_dma_release(c,&b[i])==0);atomic_store(&nv_rs_dma_next_token.value,S64_MAX);CHECK(nv_rs_dma_allocate(c,4096,4096,&other)==-ENOSPC);CHECK(nv_rs_dma_context_close(c)==0);}
43:static void forced_close(void){struct nv_rs_dma_context*c=open_context();struct nv_rs_dma_backing a,b;struct nv_rs_dma_mapping m;unsigned freed=99,before=mock_live_allocations;CHECK(nv_rs_dma_allocate(c,4096,4096,&a)==0);CHECK(nv_rs_dma_allocate(c,8192,4096,&b)==0);CHECK(nv_rs_dma_map(c,&b,&m)==0);CHECK(nv_rs_dma_context_live(c)==2);CHECK(nv_rs_dma_context_close(c)==-EBUSY);CHECK(device.refs==2&&device.dma_users==1);nv_rs_dma_context_leaked(c);CHECK(mock_leak_reports==1&&mock_leak_reported_allocations==2);CHECK(mock_live_allocations==before+2);CHECK(nv_rs_dma_context_force_close(NULL,&freed)==-EINVAL);CHECK(nv_rs_dma_context_force_close(c,&freed)==0);CHECK(freed==2);CHECK(mock_live_allocations==before);CHECK(device.refs==1&&device.dma_users==0);c=open_context();CHECK(nv_rs_dma_context_force_close(c,NULL)==0);CHECK(device.refs==1&&device.dma_users==0);CHECK(nv_rs_dma_context_live(NULL)==0);}
724:fn wait_reply_r595<H: SequencerHost>(

exec
/bin/bash -lc "find target -maxdepth 4 -type f -executable -name 'nv_rs_core-*' | head -20; sed -n '950,967p' src/nvidia/src/gpu/gsp_boot_r595/tests.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    );
    assert_eq!(u.status, Err(NV_ERR_TIMEOUT));
    assert!(u.halted);
}

#[test]
fn teardown_parks_only_published_unconfirmed_boots() {
    use R595Teardown::*;
    assert_eq!(r595_teardown(false, false, false), Release); // COT never sent
    assert_eq!(r595_teardown(true, true, false), Release); // valid HALTED
    assert_eq!(r595_teardown(true, false, true), Release); // confirmed reset
    assert_eq!(r595_teardown(true, false, false), Park); // published, unknown
}

#[test]
fn gsp_static_info_is_requested_with_the_counted_sequence_and_decoded() {
    use crate::gpu::gsp_static_info_595::*;
    let mut r = booted_rig();

codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| **Verdict** | **J13 is partially fixed.** With one exclusive owner, I found no path in the changed R595 cleanup that frees a published buffer after an unconfirmed halt, or frees a successful slot twice. The COT flag is set before submission. If halt is unconfirmed, both callers park even when clearing bus mastering fails (`0xdead0004`). Stock 595.99.02 also waits for RISC-V halt during normal teardown. This was a static review. Both R595 gates are disabled in this tree. | [COT publication](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:198), [slot removal](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:391), [boot disposition](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2736), [live disposition](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1433), [stock halt criterion](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:1129), [gates](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2280) | Preserve the halt gate. Exercise failed BME clear in an offline fixture and assert that every published allocation stays owned. |
| **High** | **Parking can lose the entire retry owner.** The fifth outstanding park discards the workspace pointer and forgets the open DMA context. The pages stay allocated, but their descriptors and PCI reference become unreachable. Even the first four entries have no reclaim path. If live sessions are enabled, teardown can also race a boot while both mutate the same static parking array. | [Four-slot table](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1680), [insertion and overflow](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1747), [boot-only claim](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2851), [live teardown entry](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1781), [shutdown visits only live sessions](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1790) | Reserve a synchronized per-device owner before allocating DMA. Carry it through live teardown. Refuse admission if capacity is exhausted, and provide a reclaim path gated on the recorded reason for parking. |
| **High** | **Confirmed halt can erase a real reset requirement.** A forced-shutdown event sets `rpc.fatal`. If halt and cleanup then succeed, both the probe and live teardown discard that state. A later boot can pass the recovery check. Stock explicitly marks the GPU for reset on this event. | [Fatal event handling](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:762), [probe result](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2695), [live teardown](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1428), [stock forced shutdown](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1740) | Persist the device reset requirement when the event is observed. A confirmed halt can still authorize buffer release. |
| **Medium** | **Shared payload rollback still drops descriptors.** Allocation and write/flush failures consume local buffers through `release()`, which discards `Err(self)`. Chunk cleanup takes its slots before doing the same. Map-failure rollback also ignores backing-release failure. On R595, a busy context can reach parking with the failed descriptor already gone. On R580, the caller ignores the busy close and drops the open context. These paths run before payload publication. | [Map rollback](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:363), [discarded release result](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:373), [chunk rollback](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:405), [allocation unwind](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:493), [flush unwind](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:545), [R580 caller](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2901), [open-context drop](/mnt/6tb/nvdriver/src/nvidia/kernel/dma.rs:116) | Put each backing into an owned slot immediately after allocation. Have both callers unwind through a common owner that retains failed slots and the context. |
| **Medium** | **A retained descriptor can have the wrong retry state.** If unmap succeeds and release fails, `try_release` restores the original descriptor. A retry calls unmap again. The C adapter has already cleared `mapped`, so it returns `-EINVAL` before release can be retried. With a valid exclusively owned backing, the current C free has no ordinary transient failure after unmap. This is a defect in the failure contract, with no double-free observed. | [Two-step release](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:379), [descriptor restoration](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:395), [C unmap](/mnt/6tb/nvdriver/kernel-open/nvidia/dma_adapter.c:239), [C release](/mnt/6tb/nvdriver/kernel-open/nvidia/dma_adapter.c:251) | Record the transition to an unmapped backing before attempting free, or provide one adapter operation with an unambiguous retry contract. Test a one-shot failure between the two steps. |
| **Medium** | **Host cleanup failure is recorded as a mandatory GPU reset.** `retire_r595` emits `0xdead0003` and calls the same reset-latching park even when preparation failed before COT, or halt was confirmed. A bookkeeping failure can therefore block that GPU for the module lifetime. Overflow of the separate 16-key recovery table blocks every R595 GPU. | [Preparation failure](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2489), [retirement failure](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2170), [unconditional latch](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1745), [global overflow](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1731) | Track `cleanup pending` independently from `reset required`. Block reuse while cleanup is pending and clear that condition after successful retirement. |
| **Medium** | **R580 can also lose an empty open context on ordinary allocation failure.** Immediately before the shared payload helper, the first WPR allocation uses `?` after context creation. An `-ENOMEM` there skips close entirely. `LinuxDma::drop` only logs the leak, leaving the C context and PCI reference allocated. | [R580 first allocation](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2878), [drop contract](/mnt/6tb/nvdriver/src/nvidia/kernel/dma.rs:116), [C close releases the PCI reference](/mnt/6tb/nvdriver/kernel-open/nvidia/dma_adapter.c:96) | Start the shared cleanup owner at context creation so the first allocation failure closes the empty context. |
| **Low** | **`-EIO` is appropriate when successful probe boot and unload are followed by failed cleanup.** The probe still owns unfinished work. The defect is error precedence when both operations fail. Late retirement failure overwrites an existing `res` such as `-ETIMEDOUT`, while early preparation and admission failures preserve their errno. Stock unload gives an existing RPC failure precedence over teardown status. | [Early error preservation](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2515), [late overwrite](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2744), [stock error precedence](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5192) | Keep `0xdead0003` for the secondary failure. Return the existing error when present and `-EIO` when cleanup is the sole failure. |
tokens used
88,420
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| **Verdict** | **J13 is partially fixed.** With one exclusive owner, I found no path in the changed R595 cleanup that frees a published buffer after an unconfirmed halt, or frees a successful slot twice. The COT flag is set before submission. If halt is unconfirmed, both callers park even when clearing bus mastering fails (`0xdead0004`). Stock 595.99.02 also waits for RISC-V halt during normal teardown. This was a static review. Both R595 gates are disabled in this tree. | [COT publication](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:198), [slot removal](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:391), [boot disposition](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2736), [live disposition](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1433), [stock halt criterion](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:1129), [gates](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2280) | Preserve the halt gate. Exercise failed BME clear in an offline fixture and assert that every published allocation stays owned. |
| **High** | **Parking can lose the entire retry owner.** The fifth outstanding park discards the workspace pointer and forgets the open DMA context. The pages stay allocated, but their descriptors and PCI reference become unreachable. Even the first four entries have no reclaim path. If live sessions are enabled, teardown can also race a boot while both mutate the same static parking array. | [Four-slot table](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1680), [insertion and overflow](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1747), [boot-only claim](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2851), [live teardown entry](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1781), [shutdown visits only live sessions](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1790) | Reserve a synchronized per-device owner before allocating DMA. Carry it through live teardown. Refuse admission if capacity is exhausted, and provide a reclaim path gated on the recorded reason for parking. |
| **High** | **Confirmed halt can erase a real reset requirement.** A forced-shutdown event sets `rpc.fatal`. If halt and cleanup then succeed, both the probe and live teardown discard that state. A later boot can pass the recovery check. Stock explicitly marks the GPU for reset on this event. | [Fatal event handling](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:762), [probe result](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2695), [live teardown](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1428), [stock forced shutdown](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1740) | Persist the device reset requirement when the event is observed. A confirmed halt can still authorize buffer release. |
| **Medium** | **Shared payload rollback still drops descriptors.** Allocation and write/flush failures consume local buffers through `release()`, which discards `Err(self)`. Chunk cleanup takes its slots before doing the same. Map-failure rollback also ignores backing-release failure. On R595, a busy context can reach parking with the failed descriptor already gone. On R580, the caller ignores the busy close and drops the open context. These paths run before payload publication. | [Map rollback](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:363), [discarded release result](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:373), [chunk rollback](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:405), [allocation unwind](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:493), [flush unwind](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:545), [R580 caller](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2901), [open-context drop](/mnt/6tb/nvdriver/src/nvidia/kernel/dma.rs:116) | Put each backing into an owned slot immediately after allocation. Have both callers unwind through a common owner that retains failed slots and the context. |
| **Medium** | **A retained descriptor can have the wrong retry state.** If unmap succeeds and release fails, `try_release` restores the original descriptor. A retry calls unmap again. The C adapter has already cleared `mapped`, so it returns `-EINVAL` before release can be retried. With a valid exclusively owned backing, the current C free has no ordinary transient failure after unmap. This is a defect in the failure contract, with no double-free observed. | [Two-step release](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:379), [descriptor restoration](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:395), [C unmap](/mnt/6tb/nvdriver/kernel-open/nvidia/dma_adapter.c:239), [C release](/mnt/6tb/nvdriver/kernel-open/nvidia/dma_adapter.c:251) | Record the transition to an unmapped backing before attempting free, or provide one adapter operation with an unambiguous retry contract. Test a one-shot failure between the two steps. |
| **Medium** | **Host cleanup failure is recorded as a mandatory GPU reset.** `retire_r595` emits `0xdead0003` and calls the same reset-latching park even when preparation failed before COT, or halt was confirmed. A bookkeeping failure can therefore block that GPU for the module lifetime. Overflow of the separate 16-key recovery table blocks every R595 GPU. | [Preparation failure](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2489), [retirement failure](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2170), [unconditional latch](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1745), [global overflow](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1731) | Track `cleanup pending` independently from `reset required`. Block reuse while cleanup is pending and clear that condition after successful retirement. |
| **Medium** | **R580 can also lose an empty open context on ordinary allocation failure.** Immediately before the shared payload helper, the first WPR allocation uses `?` after context creation. An `-ENOMEM` there skips close entirely. `LinuxDma::drop` only logs the leak, leaving the C context and PCI reference allocated. | [R580 first allocation](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2878), [drop contract](/mnt/6tb/nvdriver/src/nvidia/kernel/dma.rs:116), [C close releases the PCI reference](/mnt/6tb/nvdriver/kernel-open/nvidia/dma_adapter.c:96) | Start the shared cleanup owner at context creation so the first allocation failure closes the empty context. |
| **Low** | **`-EIO` is appropriate when successful probe boot and unload are followed by failed cleanup.** The probe still owns unfinished work. The defect is error precedence when both operations fail. Late retirement failure overwrites an existing `res` such as `-ETIMEDOUT`, while early preparation and admission failures preserve their errno. Stock unload gives an existing RPC failure precedence over teardown status. | [Early error preservation](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2515), [late overwrite](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2744), [stock error precedence](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5192) | Keep `0xdead0003` for the secondary failure. Return the existing error when present and `-EIO` when cleanup is the sole failure. |

exec
/bin/bash -lc 'git status --short -- src/nvidia/kernel/gsp_bringup.rs && git log -5 --oneline -- src/nvidia/kernel/gsp_bringup.rs' in /mnt/6tb/nvdriver
 succeeded in 0ms:
 M src/nvidia/kernel/gsp_bringup.rs
faf69d5 gsp: honor gsp_abi in boot/recovery RPCs, fix 6.12+ guest header, clarify driver_version
0986771 Merge pull request #30 from kubuntugamer/gsp-radix3-run-list
41ff4ff gsp: load 620.73.04 firmware as well as 620.70.06, and check `.fwversion` per ABI
4095aeb gsp: gate buffer release on the family reset and never re-boot a live session
f8b9de7 gsp: fail closed without a bundled bootloader image

exec
/bin/bash -lc "grep -nE 'r595_|park_r595|retire_r595|unmapped|rpc\\.fatal|boot_gsp_rm|struct DmaBuffer|BootClaim|BOOT_CLAIM' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
238:    // Boot payload buffers live on the heap so `boot_gsp_rm`'s frame stays under 1 KiB.
252:    // `gsp_abi=595` boot memory (`boot_gsp_rm_r595`). The `Option`s are set to `None` by
254:    r595_wpr: Option<DmaBuffer>,
255:    r595_queue: Option<DmaBuffer>,
258:    r595_queue_pages: [Option<DmaBuffer>; R595_QUEUE_PAGES],
259:    r595_libos: Option<DmaBuffer>,
260:    r595_rmargs: Option<DmaBuffer>,
261:    r595_state_monitor: Option<DmaBuffer>,
262:    r595_logs: [Option<DmaBuffer>; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS],
263:    r595_libos_page: [u8; LIBOS_INIT_ARGS_BYTES],
264:    r595_rmargs_page: [u8; LIBOS_INIT_ARGS_BYTES],
265:    r595_elem: [u8; ELEMENT_BUF_BYTES],
266:    r595_q: GspRpcQueue,
267:    r595_addrs: R595BootDma,
269:    r595_fmc_image: Option<DmaBuffer>,
270:    r595_fmc_params: Option<DmaBuffer>,
272:    r595_notify: Option<DmaBuffer>,
273:    r595_fsp_pkt: [u8; nv_rs_core::gpu::gsp_fsp::FSP_PACKET_BYTES],
274:    r595_cot: [u8; nv_rs_core::gpu::gsp_fsp::COT_PAYLOAD_BYTES],
275:    r595_fmc_params_page: [u8; nv_rs_core::gpu::gsp_fsp::GSP_FMC_BOOT_PARAMS_BYTES],
277:    r595_sysinfo: [u8; nv_rs_core::gpu::gsp_sysinfo_595::GSP_SYSTEM_INFO_595_BYTES],
278:    r595_registry: [u8; R595_REGISTRY_BYTES],
279:    r595_registry_len: usize,
281:    r595_guest_info: [u8; nv_rs_core::gpu::gsp_guest_info_595::SET_GUEST_SYSTEM_INFO_595_BYTES],
283:    r595_static_info: nv_rs_core::gpu::gsp_static_info_595::GspStaticInfo595,
332:        addr_of_mut!((*ws).r595_wpr).write(None);
333:        addr_of_mut!((*ws).r595_queue).write(None);
335:            addr_of_mut!((*ws).r595_queue_pages[i]).write(None);
337:        addr_of_mut!((*ws).r595_libos).write(None);
338:        addr_of_mut!((*ws).r595_rmargs).write(None);
339:        addr_of_mut!((*ws).r595_state_monitor).write(None);
341:            addr_of_mut!((*ws).r595_logs[i]).write(None);
343:        addr_of_mut!((*ws).r595_fmc_image).write(None);
344:        addr_of_mut!((*ws).r595_fmc_params).write(None);
345:        addr_of_mut!((*ws).r595_notify).write(None);
355:struct DmaBuffer {
360:    unmapped: bool,
376:            unmapped: false,
387:        if !self.unmapped {
391:            self.unmapped = true;
439:        nv_rs_core::gpu::gsp_ucode::r595_bootloader_for(fw_family)
603:/// `boot_gsp_rm`'s frame under its 1,024-byte budget.
860:/// address the session's own heap workspace (only its `r595_*` queue fields, disjoint from
941:        // workspace's `r595_*` fields are touched here, which no caller borrows.
946:                &mut (*ws).r595_q,
947:                &mut (*ws).r595_elem,
948:                (*ws).r595_queue.as_ref(),
949:                &(*ws).r595_queue_pages,
1410:                    &mut (*ws).r595_q,
1411:                    &mut (*ws).r595_elem,
1412:                    (*ws).r595_queue.as_ref(),
1413:                    &(*ws).r595_queue_pages,
1434:                unsafe { &mut (*ws).r595_fsp_pkt },
1438:        if rpc.fatal {
1439:            r595_latch_recovery(self.gpu_id);
1447:            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
1452:            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
1458:            park_r595(self.gpu_id, owned, dma, true);
1720:struct R595BootClaim;
1722:impl R595BootClaim {
1732:impl Drop for R595BootClaim {
1739:fn r595_latch_recovery(gpu_id: u32) {
1754:fn r595_recovery_required(gpu_id: u32) -> bool {
1759:        || r595_cleanup_pending(gpu_id)
1764:fn r595_cleanup_pending(gpu_id: u32) -> bool {
1768:/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
1769:fn r595_park_slot_free() -> bool {
1776:fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
1781:        r595_latch_recovery(gpu_id);
2170:/// caller must keep the workspace and its DMA context (`retire_r595`).
2175:    let mut ok = release_slot(&mut ws.r595_queue, dma);
2176:    for slot in ws.r595_queue_pages.iter_mut() {
2179:    ok &= release_slot(&mut ws.r595_libos, dma);
2180:    ok &= release_slot(&mut ws.r595_rmargs, dma);
2181:    ok &= release_slot(&mut ws.r595_state_monitor, dma);
2182:    ok &= release_slot(&mut ws.r595_wpr, dma);
2183:    ok &= release_slot(&mut ws.r595_fmc_image, dma);
2184:    ok &= release_slot(&mut ws.r595_fmc_params, dma);
2185:    ok &= release_slot(&mut ws.r595_notify, dma);
2190:    for slot in ws.r595_logs.iter_mut() {
2205:fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
2211:    park_r595(gpu_id, ws, dma, false);
2217:/// `ws.r595_q` and the bus addresses in `ws.r595_addrs`.
2219:fn prepare_r595_dma(
2226:    ws.r595_wpr = Some(DmaBuffer::allocate(dma, GSP_WPR_META_DMA_BYTES)?);
2232:        Ok(b) => ws.r595_queue = Some(b),
2235:                ws.r595_queue_pages[i] = Some(DmaBuffer::allocate(dma, 0x1000)?);
2239:    ws.r595_libos = Some(DmaBuffer::allocate(dma, LIBOS_INIT_ARGS_BYTES as u64)?);
2240:    ws.r595_rmargs = Some(DmaBuffer::allocate(
2244:    ws.r595_addrs.logs = [0; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
2247:        ws.r595_logs[i] = Some(DmaBuffer::allocate(dma, r.size)?);
2248:        let Some(b) = ws.r595_logs[i].as_ref() else {
2255:        ws.r595_addrs.logs[i] = b.mapping.address;
2259:    ws.r595_state_monitor = DmaBuffer::allocate(dma, 0x1000).ok();
2260:    ws.r595_addrs.state_monitor = ws
2261:        .r595_state_monitor
2264:    let (Some(libos), Some(rmargs)) = (ws.r595_libos.as_ref(), ws.r595_rmargs.as_ref()) else {
2267:    let queue = ws.r595_queue.as_ref();
2270:        None => ws.r595_queue_pages[0].as_ref().ok_or(-12)?.mapping.address,
2272:    ws.r595_addrs.queue_block = page0;
2273:    ws.r595_addrs.libos_args = libos.mapping.address;
2274:    ws.r595_addrs.rmargs = rmargs.mapping.address;
2276:        let pages = &ws.r595_queue_pages;
2290:        nv_rs_core::gpu::gsp_boot_r595::prepare_r595_boot_memory_paged(
2293:            &ws.r595_addrs,
2296:            &mut ws.r595_libos_page,
2297:            &mut ws.r595_rmargs_page,
2298:            &mut ws.r595_q,
2305:        dma.write_backing(&libos.backing, 0, &ws.r595_libos_page)
2307:        dma.write_backing(&rmargs.backing, 0, &ws.r595_rmargs_page)
2335:fn r595_bootstrap_available(fw_family: GspFirmwareChipFamily) -> bool {
2379:fn prepare_r595_payloads(
2386:    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
2387:    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
2417:    info.encode(&mut ws.r595_sysinfo).ok_or(-22)?;
2418:    ws.r595_registry_len = gsp_registry_595::encode_stock_registry_595(
2420:        &mut ws.r595_registry,
2451:fn prepare_r595_fsp_dma(
2457:    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
2459:    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
2460:    ws.r595_fmc_params = Some(DmaBuffer::allocate(dma, 0x1000)?);
2461:    let img = ws.r595_fmc_image.as_ref().ok_or(-12)?;
2464:    let wpr = ws.r595_wpr.as_ref().ok_or(-12)?.mapping.address;
2465:    let libos = ws.r595_libos.as_ref().ok_or(-12)?.mapping.address;
2474:    .encode(&mut ws.r595_fmc_params_page);
2475:    let params = ws.r595_fmc_params.as_ref().ok_or(-12)?;
2476:    unsafe { dma.write_backing(&params.backing, 0, &ws.r595_fmc_params_page) }.map_err(|e| e.0)?;
2483:/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
2488:fn boot_gsp_rm_r595(
2501:    if !r595_bootstrap_available(fw_family) {
2507:    if r595_recovery_required(gpu_id) {
2508:        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
2513:    if !r595_park_slot_free() {
2528:        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
2529:        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
2530:        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
2532:        let _ = retire_r595(gpu_id, pci, ws, dma);
2536:    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
2552:                r595_latch_recovery(gpu_id);
2558:        let _ = retire_r595(gpu_id, pci, ws, dma);
2564:        let _ = retire_r595(gpu_id, pci, ws, dma);
2584:                &mut st.r595_fsp_pkt,
2587:            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
2603:        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
2629:            buf: state.r595_queue.as_ref(),
2630:            pages: &state.r595_queue_pages,
2638:            system_info: &state.r595_sysinfo,
2639:            registry: &state.r595_registry[..state.r595_registry_len],
2642:            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
2646:            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
2654:            pkt: &mut state.r595_fsp_pkt,
2655:            cot: &mut state.r595_cot,
2664:            &mut state.r595_q,
2667:            &mut state.r595_elem,
2676:                r595_latch_recovery(gpu_id);
2691:            &mut state.r595_q,
2693:            &mut state.r595_elem,
2695:            &mut state.r595_guest_info,
2703:                &mut state.r595_q,
2705:                &mut state.r595_elem,
2709:                &mut state.r595_static_info,
2712:        let info = &state.r595_static_info;
2731:            &mut state.r595_q,
2733:            &mut state.r595_elem,
2740:        if rpc.fatal {
2741:            r595_latch_recovery(gpu_id);
2757:        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
2771:                &mut ws.as_mut().r595_fsp_pkt,
2783:    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
2792:        if !retire_r595(gpu_id, pci, ws, dma) {
2803:        park_r595(gpu_id, ws, dma, true);
2818:fn install_r595_session(
2830:        park_r595(gpu_id, ws, dma, true);
2863:pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
2893:        && !r595_bootstrap_available(fw_family)
2899:    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
2900:        let claim = R595BootClaim::take().ok_or(-16)?;
2901:        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
2922:        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);

exec
/bin/bash -lc "grep -nE 'fatal|unload|wait.*init|recovery' src/nvidia/src/gpu/gsp_boot_r595.rs" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "grep -nE 'K[1-6]|Round 11' reports/blackwell-rtxpro6000-codex-reviews.md | tail -16" in /mnt/6tb/nvdriver
 succeeded in 0ms:
335:/// What [`wait_for_rm_init_done_r595`] saw before `GSP_INIT_DONE`.
363:pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
462:/// Idle-poll budgets (10 µs each) for [`unload_gsp_rm_r595`].
482:/// `kgspUnloadRm` (normal unload) for GSP-RM booted by FSP: `UNLOADING_GUEST_DRIVER`
483:/// (`rpc_unloading_guest_driver_v1F_07` = {bInPMTransition 0, bGc6Entering 0, newLevel 0})
492:pub fn unload_gsp_rm_r595<H: SequencerHost>(
501:    // send once fatal (RESET_REQUIRED), stock result mapping, first matching reply wins.
552:/// Outcome of [`unload_gsp_rm_r595`].
594:pub const fn is_fatal_event(function: u32) -> bool {
602:    pub fatal: bool,
605:/// `_issueRpcAndWait`: refuse when fatal (`_kgspRpcSanityCheck` → `RESET_REQUIRED`), send
607:/// (fatal events end the wait), bounded final drain, stock result mapping. On success the
622:    if st.fatal {
652:    if st.fatal {
721:/// `rpcRecvPoll(function, sequence)`: the shared wait of the synchronous RPCs (fatal events
761:                if is_fatal_event(rpc.function) {
762:                    st.fatal = true;
796:    /// mastering, whatever its result), keep every buffer owned, latch recovery.
869:    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;

 succeeded in 0ms:
234:## Round 11 (J13 fix review, `reports/codex-review-r595-round11.md`)
240:| K1 | Confirmed halt erased a reset requirement after `PMU_HALTED`/`FORCED_DRIVER_SHUTDOWN` (`rpc.fatal`) | **fixed**: boot and live teardown latch recovery when `rpc.fatal`, independent of buffer release |
241:| K2 | Late cleanup failure overwrote an earlier boot/unload errno | **fixed**: the existing error keeps precedence; -EIO only when cleanup is the sole failure (`dead0003` still noted) |
242:| K3 | Park table overflow (5th park) forgets the workspace/context; no reclaim path; live teardown vs boot race on the table | **partly fixed**: an R595 boot is admitted only with a free parking slot (checked under the boot claim before any allocation), so a boot-path park never overflows. Open: reclaim path, and live teardown (level 9, gated) parking outside the boot claim |
243:| K4 | Shared (R580) payload rollback and the first R580 WPR allocation still drop descriptors / an open context on failure | **open** (pre-existing, pre-publication paths) |
244:| K5 | `try_release` restores an already-unmapped descriptor when free fails after unmap | **fixed**: `DmaBuffer.unmapped` is set once unmap succeeds; a retry only frees |
245:| K6 | Cleanup failure is recorded as "reset required" rather than "cleanup pending" | **fixed**: `park_r595(.., reset_required)`; cleanup failures park as cleanup-pending without touching `R595_RECOVERY` (no global overflow). A held park slot for the GPU blocks its boots either way. Unchanged when no slot is left (latches) |

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '290,426p;2165,2216p;2308,2347p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   290	/// Room for the stock registry table (`gsp_registry_595`, ~1.6 KiB).
   291	const R595_REGISTRY_BYTES: usize = 2048;
   292	
   293	struct HeapWorkspace(NonNull<GspWorkspace>);
   294	
   295	impl HeapWorkspace {
   296	    fn allocate() -> Result<Self, i32> {
   297	        let raw = unsafe { nv_rs_clock_store_alloc(mem::size_of::<GspWorkspace>()) }
   298	            .cast::<GspWorkspace>();
   299	        let ws = NonNull::new(raw).ok_or(-12)?;
   300	        // The allocator zero-fills, but an all-zero `Option<DmaBuffer>` is not `None` (the
   301	        // built object uses tag 2 for `None`). Write every `Option` before any reference
   302	        // to the workspace exists. Everything else in it is valid when zeroed (byte
   303	        // arrays, integers, `GspRpcQueue`, `R595BootDma`).
   304	        unsafe { init_workspace_options(ws.as_ptr()) };
   305	        Ok(Self(ws))
   306	    }
   307	
   308	    fn as_mut(&mut self) -> &mut GspWorkspace {
   309	        unsafe { self.0.as_mut() }
   310	    }
   311	
   312	    fn into_raw(self) -> *mut GspWorkspace {
   313	        let ptr = self.0.as_ptr();
   314	        mem::forget(self);
   315	        ptr
   316	    }
   317	}
   318	
   319	/// # Safety
   320	/// `ws` must point to a freshly allocated, writable `GspWorkspace`.
   321	#[inline(never)]
   322	unsafe fn init_workspace_options(ws: *mut GspWorkspace) {
   323	    use core::ptr::addr_of_mut;
   324	    unsafe {
   325	        addr_of_mut!((*ws).radix3_dma).write(None);
   326	        for i in 0..GSP_RADIX3_MAX_CHUNKS {
   327	            addr_of_mut!((*ws).radix3_data[i]).write(None);
   328	        }
   329	        addr_of_mut!((*ws).signature_dma).write(None);
   330	        addr_of_mut!((*ws).crash_report_dma).write(None);
   331	        addr_of_mut!((*ws).bootloader_dma).write(None);
   332	        addr_of_mut!((*ws).r595_wpr).write(None);
   333	        addr_of_mut!((*ws).r595_queue).write(None);
   334	        for i in 0..R595_QUEUE_PAGES {
   335	            addr_of_mut!((*ws).r595_queue_pages[i]).write(None);
   336	        }
   337	        addr_of_mut!((*ws).r595_libos).write(None);
   338	        addr_of_mut!((*ws).r595_rmargs).write(None);
   339	        addr_of_mut!((*ws).r595_state_monitor).write(None);
   340	        for i in 0..nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS {
   341	            addr_of_mut!((*ws).r595_logs[i]).write(None);
   342	        }
   343	        addr_of_mut!((*ws).r595_fmc_image).write(None);
   344	        addr_of_mut!((*ws).r595_fmc_params).write(None);
   345	        addr_of_mut!((*ws).r595_notify).write(None);
   346	    }
   347	}
   348	
   349	impl Drop for HeapWorkspace {
   350	    fn drop(&mut self) {
   351	        let _ = unsafe { nv_rs_clock_store_free(self.0.as_ptr().cast()) };
   352	    }
   353	}
   354	
   355	struct DmaBuffer {
   356	    backing: Backing,
   357	    mapping: DeviceMapping,
   358	    /// Set once `unmap` succeeded, so a buffer handed back after a failed free retries
   359	    /// only the free (the C adapter rejects a second unmap; Codex K5).
   360	    unmapped: bool,
   361	}
   362	
   363	impl DmaBuffer {
   364	    fn allocate(dma: &mut LinuxDma, bytes: u64) -> Result<Self, i32> {
   365	        let backing = dma.allocate(bytes, 0x1000).map_err(|e| e.0)?;
   366	        let mapping = match dma.map(&backing) {
   367	            Ok(m) => m,
   368	            Err(e) => {
   369	                let _ = dma.release(&backing);
   370	                return Err(e.0);
   371	            }
   372	        };
   373	        Ok(Self {
   374	            backing,
   375	            mapping,
   376	            unmapped: false,
   377	        })
   378	    }
   379	
   380	    fn release(self, dma: &mut LinuxDma) {
   381	        let _ = self.try_release(dma);
   382	    }
   383	
   384	    /// Unmaps and frees; on failure hands the buffer back so its owner keeps it (and the
   385	    /// DMA context it belongs to) instead of losing the descriptor.
   386	    fn try_release(mut self, dma: &mut LinuxDma) -> Result<(), Self> {
   387	        if !self.unmapped {
   388	            if dma.unmap(&self.backing, &self.mapping).is_err() {
   389	                return Err(self);
   390	            }
   391	            self.unmapped = true;
   392	        }
   393	        dma.release(&self.backing).map_err(|_| self)
   394	    }
   395	}
   396	
   397	/// Releases the buffer in `slot`, if any. A buffer that fails to release goes back into
   398	/// `slot`; returns whether the slot ended up empty.
   399	#[inline(never)]
   400	fn release_slot(slot: &mut Option<DmaBuffer>, dma: &mut LinuxDma) -> bool {
   401	    match slot.take() {
   402	        None => true,
   403	        Some(b) => match b.try_release(dma) {
   404	            Ok(()) => true,
   405	            Err(b) => {
   406	                *slot = Some(b);
   407	                false
   408	            }
   409	        },
   410	    }
   411	}
   412	
   413	/// Releases the scattered firmware-data pages.
   414	#[inline(never)]
   415	fn release_radix3_data(chunks: &mut [Option<DmaBuffer>], dma: &mut LinuxDma) {
   416	    for chunk in chunks.iter_mut() {
   417	        if let Some(b) = chunk.take() {
   418	            b.release(dma);
   419	        }
   420	    }
   421	}
   422	
   423	/// Allocates the radix3, signature, crash-report and bootloader buffers into the heap
   424	/// workspace and fills them (`kgspCreateRadix3`, `_kgspCreateSignatureMemdesc`, CrashCat
   425	/// queue, `kgspPrepareBootBinaryImage`).
   426	#[inline(never)]
  2165	    }
  2166	}
  2167	
  2168	/// Releases every buffer the R595 boot allocated, payloads included. Returns `false` if
  2169	/// any buffer failed to release; those stay in their workspace slots (Codex J13), so the
  2170	/// caller must keep the workspace and its DMA context (`retire_r595`).
  2171	#[inline(never)]
  2172	fn release_r595(ws: &mut GspWorkspace, dma: &mut LinuxDma) -> bool {
  2173	    // One at a time: gathering the `Option<DmaBuffer>`s in an array costs a 1.2 KiB frame
  2174	    // and a `memcpy`.
  2175	    let mut ok = release_slot(&mut ws.r595_queue, dma);
  2176	    for slot in ws.r595_queue_pages.iter_mut() {
  2177	        ok &= release_slot(slot, dma);
  2178	    }
  2179	    ok &= release_slot(&mut ws.r595_libos, dma);
  2180	    ok &= release_slot(&mut ws.r595_rmargs, dma);
  2181	    ok &= release_slot(&mut ws.r595_state_monitor, dma);
  2182	    ok &= release_slot(&mut ws.r595_wpr, dma);
  2183	    ok &= release_slot(&mut ws.r595_fmc_image, dma);
  2184	    ok &= release_slot(&mut ws.r595_fmc_params, dma);
  2185	    ok &= release_slot(&mut ws.r595_notify, dma);
  2186	    ok &= release_slot(&mut ws.bootloader_dma, dma);
  2187	    ok &= release_slot(&mut ws.crash_report_dma, dma);
  2188	    ok &= release_slot(&mut ws.signature_dma, dma);
  2189	    ok &= release_slot(&mut ws.radix3_dma, dma);
  2190	    for slot in ws.r595_logs.iter_mut() {
  2191	        ok &= release_slot(slot, dma);
  2192	    }
  2193	    for slot in ws.radix3_data.iter_mut() {
  2194	        ok &= release_slot(slot, dma);
  2195	    }
  2196	    ok
  2197	}
  2198	
  2199	/// Frees an R595 boot's memory once nothing on the device can address it (COT never sent,
  2200	/// or GSP confirmed halted). Any buffer that fails to release, or a DMA context that fails
  2201	/// to close, keeps the whole workspace and context owned in the parking table (as "cleanup
  2202	/// pending", which blocks a new boot of this GPU) instead of dropping descriptors or
  2203	/// leaking an open context unowned. Returns whether everything was freed.
  2204	#[inline(never)]
  2205	fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
  2206	    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
  2207	        drop(ws);
  2208	        return true;
  2209	    }
  2210	    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
  2211	    park_r595(gpu_id, ws, dma, false);
  2212	    false
  2213	}
  2214	
  2215	/// Allocates and fills the R595 boot memory (steps 1–2 of `gsp_boot_r595`): queue block,
  2216	/// LibOS init arguments, `RMARGS`, log buffers. Leaves the CPU queue state in
  2308	            .map_err(|e| e.0)?;
  2309	    }
  2310	    Ok(())
  2311	}
  2312	
  2313	/// The GB20x FSP chain-of-trust start (`gsp_boot_gb20x`) is wired end to end but stays
  2314	/// off until a hardware bring-up session (VFIO guest, explicit approval) turns it on.
  2315	/// Booter Load (TU10x–AD10x) and GH100/GB10x are not implemented for R595.
  2316	const R595_GB20X_FSP_BOOT_ENABLED: bool = false;
  2317	
  2318	/// R595 live session (level >= 9) is held back (Codex round 10): the forwarding layer it
  2319	/// plugs into needs a common session lock, a guarded session reference, the runtime-worker
  2320	/// success path, last-close/PCI-removal teardown, and the stock CONTROL/ALLOC contracts
  2321	/// first. Until then level >= 9 boots, unloads and returns `-EOPNOTSUPP` as before.
  2322	const R595_LIVE_SESSION_ENABLED: bool = false;
  2323	
  2324	/// The gate's value as a string in the built module, so the trial tooling can check the
  2325	/// binary itself (`strings nvidia_rs.ko | grep NV_RS_R595_GB20X_GATE=`), not the source.
  2326	#[used]
  2327	static R595_GATE_MARKER: [u8; 24] = if R595_GB20X_FSP_BOOT_ENABLED {
  2328	    *b"NV_RS_R595_GB20X_GATE=1\0"
  2329	} else {
  2330	    *b"NV_RS_R595_GB20X_GATE=0\0"
  2331	};
  2332	
  2333	/// Whether a real R595 bootstrap exists for `fw_family`. Until then the R595 path
  2334	/// allocates nothing and writes no register.
  2335	fn r595_bootstrap_available(fw_family: GspFirmwareChipFamily) -> bool {
  2336	    R595_GB20X_FSP_BOOT_ENABLED && fw_family == GspFirmwareChipFamily::Gb20x
  2337	}
  2338	
  2339	/// `struct nv_rs_host_pci_info` (`pci_adapter.c`).
  2340	#[repr(C)]
  2341	#[derive(Default)]
  2342	struct HostPciInfoFfi {
  2343	    bar0: u64,
  2344	    bar1: u64,
  2345	    bar2: u64,
  2346	    max_user_va: u64,
  2347	    page_size: u64,

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1350,1510p;1645,1855p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2480,2930p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1350	    gpu_id: u32,
  1351	    pci: *mut c_void,
  1352	    family: ArchFamily,
  1353	    engine: GspRpcEngine,
  1354	    workspace: *mut GspWorkspace,
  1355	    dma: Option<LinuxDma>,
  1356	    wpr_dma: Option<DmaBuffer>,
  1357	    cmdq_dma: Option<DmaBuffer>,
  1358	    msgq_dma: Option<DmaBuffer>,
  1359	    /// `kgspCreateRadix3` page tables; the `.fwimage` data pages are the chunks below.
  1360	    radix3_dma: Option<DmaBuffer>,
  1361	    /// `.fwimage` data pages, allocated as [`GSP_RADIX3_CHUNK_BYTES`] runs.
  1362	    radix3_data: [Option<DmaBuffer>; GSP_RADIX3_MAX_CHUNKS],
  1363	    /// `_kgspCreateSignatureMemdesc` buffer (`.fwsignature_<chip>`, 256-byte aligned).
  1364	    signature_dma: Option<DmaBuffer>,
  1365	    /// CrashCat sysmem queue handed to GSP-RM as `sysmemAddrOfCrashReportQueue`.
  1366	    crash_report_dma: Option<DmaBuffer>,
  1367	    bootloader_dma: Option<DmaBuffer>,
  1368	}
  1369	
  1370	impl LiveGspSession {
  1371	    const fn empty() -> Self {
  1372	        Self {
  1373	            active: false,
  1374	            gpu_id: 0,
  1375	            pci: ptr::null_mut(),
  1376	            family: ArchFamily::Turing,
  1377	            engine: GspRpcEngine::new(RingIndices::new(GSP_RING_PAGES), GSP_RPC_POLL_ITERS),
  1378	            workspace: ptr::null_mut(),
  1379	            dma: None,
  1380	            wpr_dma: None,
  1381	            cmdq_dma: None,
  1382	            msgq_dma: None,
  1383	            radix3_dma: None,
  1384	            radix3_data: [const { None }; GSP_RADIX3_MAX_CHUNKS],
  1385	            signature_dma: None,
  1386	            crash_report_dma: None,
  1387	            bootloader_dma: None,
  1388	        }
  1389	    }
  1390	
  1391	    /// R595 live session: `kgspUnloadRm` over `msgq` (no RPC once fatal), FSP clock-boost
  1392	    /// disable, then release on a valid halt or park otherwise (bus mastering cleared,
  1393	    /// recovery latched), exactly as the boot path decides.
  1394	    #[inline(never)]
  1395	    fn teardown_r595(&mut self) {
  1396	        let link = self.engine.r595;
  1397	        let ws = self.workspace;
  1398	        let Some(mut dma) = self.dma.take() else {
  1399	            return;
  1400	        };
  1401	        let mut host = GspPciHost {
  1402	            pci: self.pci,
  1403	            reg_save_area: [0; 8],
  1404	            queue: None,
  1405	        };
  1406	        let mut rpc = link.rpc;
  1407	        let unloaded = {
  1408	            let (q, elem, queue, pages) = unsafe {
  1409	                (
  1410	                    &mut (*ws).r595_q,
  1411	                    &mut (*ws).r595_elem,
  1412	                    (*ws).r595_queue.as_ref(),
  1413	                    &(*ws).r595_queue_pages,
  1414	                )
  1415	            };
  1416	            let mut mem = DmaQueueMem {
  1417	                dma: &mut dma,
  1418	                buf: queue,
  1419	                pages,
  1420	                len: (R595_QUEUE_PAGES as usize) * 0x1000,
  1421	            };
  1422	            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  1423	                &mut host,
  1424	                q,
  1425	                &mut mem,
  1426	                elem,
  1427	                &mut rpc,
  1428	                nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  1429	            )
  1430	        };
  1431	        if link.clock_boost {
  1432	            let _ = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  1433	                &mut host,
  1434	                unsafe { &mut (*ws).r595_fsp_pkt },
  1435	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  1436	            );
  1437	        }
  1438	        if rpc.fatal {
  1439	            r595_latch_recovery(self.gpu_id);
  1440	        }
  1441	        let note_val = match unloaded.status {
  1442	            Ok(()) => 0,
  1443	            Err(s) => 0x8000_0000 | s.0,
  1444	        };
  1445	        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1446	        let decision =
  1447	            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
  1448	        let owned = HeapWorkspace(unsafe { NonNull::new_unchecked(ws) });
  1449	        self.workspace = ptr::null_mut();
  1450	        self.engine.r595 = R595Link::NONE;
  1451	        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  1452	            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
  1453	        } else {
  1454	            if unsafe { nv_rs_bus_master_off(self.pci) } != 0 {
  1455	                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  1456	            }
  1457	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  1458	            park_r595(self.gpu_id, owned, dma, true);
  1459	        }
  1460	        self.active = false;
  1461	        self.gpu_id = 0;
  1462	        self.pci = ptr::null_mut();
  1463	    }
  1464	
  1465	    #[inline(never)]
  1466	    fn teardown(&mut self) {
  1467	        if self.active && !self.engine.r595.ws.is_null() && !self.pci.is_null() {
  1468	            self.teardown_r595();
  1469	            return;
  1470	        }
  1471	        if self.active && !self.pci.is_null() && !self.workspace.is_null() {
  1472	            let queue = match (
  1473	                self.dma.as_mut(),
  1474	                self.cmdq_dma.as_ref(),
  1475	                self.msgq_dma.as_ref(),
  1476	            ) {
  1477	                (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
  1478	                    dma,
  1479	                    cmdq,
  1480	                    msgq,
  1481	                }),
  1482	                _ => None,
  1483	            };
  1484	            let mut host = GspPciHost {
  1485	                pci: self.pci,
  1486	                reg_save_area: [0; 8],
  1487	                queue,
  1488	            };
  1489	            let ws = unsafe { &mut *self.workspace };
  1490	            let st = self.engine.unloading_guest_driver(
  1491	                &mut host,
  1492	                &mut ws.cmdq,
  1493	                &mut ws.msgq,
  1494	                &mut ws.scratch,
  1495	                &mut ws.tx_payload,
  1496	                &mut ws.rx_payload,
  1497	                false,
  1498	                false,
  1499	                0,
  1500	            );
  1501	            let note_val = match st {
  1502	                Ok(s) => s.0,
  1503	                Err(s) => 0x8000_0000 | s.0,
  1504	            };
  1505	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1506	        }
  1507	        // `kgspTeardown_TU102` resets the GSP before FWSEC-SB and Booter Unload, so the
  1508	        // engine can no longer write through the addresses it was handed before anything
  1509	        // it addressed is torn down. A failed `UNLOADING_GUEST_DRIVER` leaves GSP-RM
  1510	        // running, which is exactly when that ordering matters.
  1645	                    b.release(&mut dma);
  1646	                }
  1647	                release_radix3_data(&mut state.radix3_data, &mut dma);
  1648	                msgq_dma.release(&mut dma);
  1649	                cmdq_dma.release(&mut dma);
  1650	                wpr_dma.release(&mut dma);
  1651	                let _ = dma.close_in_place();
  1652	            }
  1653	            return Err(-12);
  1654	        };
  1655	        slot.active = true;
  1656	        slot.gpu_id = gpu_id;
  1657	        slot.pci = pci;
  1658	        slot.family = family;
  1659	        slot.engine = GspRpcEngine::new(indices, GSP_RPC_POLL_ITERS);
  1660	        {
  1661	            let state = workspace.as_mut();
  1662	            slot.radix3_dma = state.radix3_dma.take();
  1663	            for (dst, src) in slot.radix3_data.iter_mut().zip(state.radix3_data.iter_mut()) {
  1664	                *dst = src.take();
  1665	            }
  1666	            slot.signature_dma = state.signature_dma.take();
  1667	            slot.crash_report_dma = state.crash_report_dma.take();
  1668	            slot.bootloader_dma = state.bootloader_dma.take();
  1669	        }
  1670	        slot.workspace = workspace.into_raw();
  1671	        slot.dma = Some(dma);
  1672	        slot.wpr_dma = Some(wpr_dma);
  1673	        slot.cmdq_dma = Some(cmdq_dma);
  1674	        slot.msgq_dma = Some(msgq_dma);
  1675	        Ok(())
  1676	    }
  1677	}
  1678	
  1679	static mut GSP_SESSIONS: GspSessionPool = GspSessionPool::new();
  1680	
  1681	/// R595 boot memory that FSP / GSP-FMC may still address after a failed boot whose stop
  1682	/// could not be confirmed. Clearing bus mastering only stops new requests; it does not
  1683	/// prove earlier transactions drained, and the IOMMU mapping stays live. So the memory is
  1684	/// never freed here: it stays owned (reachable) until a verified reset, and the GPU is
  1685	/// latched "recovery required" so no later open re-enables mastering or boots again.
  1686	struct ParkedR595 {
  1687	    gpu_id: u32,
  1688	    active: bool,
  1689	    /// Why it is parked: `true` = the device may still address the memory (reset
  1690	    /// required, latched in `R595_RECOVERY`); `false` = host cleanup failed after the
  1691	    /// device was proven quiet (cleanup pending; Codex K6). Both block a new boot of
  1692	    /// this GPU while the slot is held.
  1693	    reset_required: bool,
  1694	    workspace: *mut GspWorkspace,
  1695	    dma: Option<LinuxDma>,
  1696	}
  1697	
  1698	const MAX_PARKED_R595: usize = 4;
  1699	static mut R595_PARKED: [ParkedR595; MAX_PARKED_R595] = [const {
  1700	    ParkedR595 {
  1701	        gpu_id: 0,
  1702	        active: false,
  1703	        reset_required: false,
  1704	        workspace: ptr::null_mut(),
  1705	        dma: None,
  1706	    }
  1707	}; MAX_PARKED_R595];
  1708	
  1709	/// GPUs that need a reset before another R595 boot (`gpu_id + 1`; 0 = free slot). Kept
  1710	/// apart from the parking table so the latch survives even when no parking slot is left;
  1711	/// an overflow refuses every R595 boot.
  1712	static R595_RECOVERY: [core::sync::atomic::AtomicU32; 16] =
  1713	    [const { core::sync::atomic::AtomicU32::new(0) }; 16];
  1714	static R595_RECOVERY_OVERFLOW: core::sync::atomic::AtomicBool =
  1715	    core::sync::atomic::AtomicBool::new(false);
  1716	/// One R595 boot at a time, claimed before the firmware request: serialises the latch
  1717	/// check, the boot and `R595_PARKED` across GPUs and entry paths.
  1718	static R595_BOOT_BUSY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
  1719	
  1720	struct R595BootClaim;
  1721	
  1722	impl R595BootClaim {
  1723	    fn take() -> Option<Self> {
  1724	        use core::sync::atomic::Ordering;
  1725	        R595_BOOT_BUSY
  1726	            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
  1727	            .ok()
  1728	            .map(|_| Self)
  1729	    }
  1730	}
  1731	
  1732	impl Drop for R595BootClaim {
  1733	    fn drop(&mut self) {
  1734	        R595_BOOT_BUSY.store(false, core::sync::atomic::Ordering::Release);
  1735	    }
  1736	}
  1737	
  1738	/// Latches "reset required" for `gpu_id`.
  1739	fn r595_latch_recovery(gpu_id: u32) {
  1740	    use core::sync::atomic::Ordering;
  1741	    let key = gpu_id.wrapping_add(1);
  1742	    if R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key) {
  1743	        return;
  1744	    }
  1745	    for s in R595_RECOVERY.iter() {
  1746	        if s.compare_exchange(0, key, Ordering::AcqRel, Ordering::Acquire).is_ok() {
  1747	            return;
  1748	        }
  1749	    }
  1750	    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
  1751	}
  1752	
  1753	/// Whether `gpu_id` needs a reset before any new R595 boot.
  1754	fn r595_recovery_required(gpu_id: u32) -> bool {
  1755	    use core::sync::atomic::Ordering;
  1756	    let key = gpu_id.wrapping_add(1);
  1757	    R595_RECOVERY_OVERFLOW.load(Ordering::Acquire)
  1758	        || R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key)
  1759	        || r595_cleanup_pending(gpu_id)
  1760	}
  1761	
  1762	/// Whether `gpu_id` still has parked R595 memory (either reason). Callers hold the R595
  1763	/// boot claim.
  1764	fn r595_cleanup_pending(gpu_id: u32) -> bool {
  1765	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| p.active && p.gpu_id == gpu_id) }
  1766	}
  1767	
  1768	/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
  1769	fn r595_park_slot_free() -> bool {
  1770	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| !p.active) }
  1771	}
  1772	
  1773	/// Keeps `ws` and `dma` alive for `gpu_id`. With no free slot they are leaked on purpose
  1774	/// (still never freed under a possibly live device).
  1775	#[inline(never)]
  1776	fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
  1777	    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
  1778	    let slot = parked.iter_mut().find(|p| !p.active);
  1779	    if reset_required || slot.is_none() {
  1780	        // With no slot left nothing else would block a new boot of this GPU.
  1781	        r595_latch_recovery(gpu_id);
  1782	    }
  1783	    match slot {
  1784	        Some(slot) => {
  1785	            slot.gpu_id = gpu_id;
  1786	            slot.active = true;
  1787	            slot.reset_required = reset_required;
  1788	            slot.workspace = ws.into_raw();
  1789	            slot.dma = Some(dma);
  1790	        }
  1791	        None => {
  1792	            let _ = ws.into_raw();
  1793	            mem::forget(dma);
  1794	        }
  1795	    }
  1796	}
  1797	
  1798	/// Returns `true` if `gpu_id` (or any GPU when `gpu_id == 0`) has an active live GSP-RM RPC session.
  1799	pub fn has_active_session(gpu_id: u32) -> bool {
  1800	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_active(gpu_id) }
  1801	}
  1802	
  1803	/// Returns `true` if `gpu_id` (exact match, `0` included) has an active live GSP-RM
  1804	/// session. `nv_rs_gpu_first_open` uses it to reuse a session instead of booting GSP a
  1805	/// second time for a GPU that already owns one.
  1806	pub fn has_session_for(gpu_id: u32) -> bool {
  1807	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_session(gpu_id) }
  1808	}
  1809	
  1810	/// Returns `true` if any Turing–Blackwell GPU has an active live GSP-RM RPC session.
  1811	pub fn any_active_session() -> bool {
  1812	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).any_active() }
  1813	}
  1814	
  1815	/// Sends `UNLOADING_GUEST_DRIVER` (`0x2f`) and tears down the live GSP-RM session for `gpu_id`.
  1816	#[inline(never)]
  1817	pub fn teardown_gsp_rm(gpu_id: u32) {
  1818	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1819	    if let Some(session) = pool.by_gpu_mut(gpu_id) {
  1820	        session.teardown();
  1821	    }
  1822	}
  1823	
  1824	/// Tears down all live GSP-RM sessions (sending `UNLOADING_GUEST_DRIVER` on each) during shutdown.
  1825	#[inline(never)]
  1826	pub fn teardown_all_gsp_sessions() {
  1827	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1828	    for session in pool.sessions.iter_mut() {
  1829	        if session.active {
  1830	            session.teardown();
  1831	        }
  1832	    }
  1833	}
  1834	
  1835	/// Forwards an RM ioctl escape (`ALLOC` `0x2b`, `CONTROL` `0x2a`, `FREE` `0x29`,
  1836	/// `DUP_OBJECT` `0x34`, `MAP_MEMORY_DMA` `0x57`) over the live GSP-RM RPC command queue
  1837	/// for `gpu_id`.
  1838	///
  1839	/// Returns `Some(status)` when forwarded to GSP-RM (with `top` status word and `params`
  1840	/// updated in-place), or `None` when no GSP-RM session owns `gpu_id` or the escape is
  1841	/// handled locally.
  1842	#[inline(never)]
  1843	pub fn forward_escape(
  1844	    gpu_id: u32,
  1845	    escape: u32,
  1846	    top: &mut [u8],
  1847	    params: &mut [u8],
  1848	) -> Option<NvStatus> {
  1849	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1850	    let session = pool.by_gpu_mut(gpu_id)?;
  1851	    if !session.active || session.pci.is_null() || session.workspace.is_null() {
  1852	        return None;
  1853	    }
  1854	    let queue = match (
  1855	        session.dma.as_mut(),

 succeeded in 0ms:
  2480	
  2481	/// `gsp_abi=595` boot (`nv_rs_core::gpu::gsp_boot_r595`). Refused with `-EOPNOTSUPP`
  2482	/// before any allocation while no bootstrap exists for the chip
  2483	/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
  2484	/// because R595 has no live RPC session yet (level >= 9 then reports `-EOPNOTSUPP`). If
  2485	/// the engine cannot be confirmed stopped, the buffers are kept (a device may still DMA
  2486	/// into them) and `-EIO` is returned.
  2487	#[inline(never)]
  2488	fn boot_gsp_rm_r595(
  2489	    lease: &GpuLease,
  2490	    boot_id: BootId,
  2491	    fw_family: GspFirmwareChipFamily,
  2492	    family: ArchFamily,
  2493	    loaded: &LoadedGspFirmware,
  2494	    level: u32,
  2495	) -> Result<(), i32> {
  2496	    let pci = lease.pci_token();
  2497	    let Some(class) = GspBootstrapClass::from_fw_family(fw_family) else {
  2498	        return Err(-95);
  2499	    };
  2500	    let _ = class;
  2501	    if !r595_bootstrap_available(fw_family) {
  2502	        return Err(-95);
  2503	    }
  2504	    // A previous boot left memory the device may still address: never re-enable mastering
  2505	    // or boot again until the GPU has been reset (stock marks it for recovery as well).
  2506	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  2507	    if r595_recovery_required(gpu_id) {
  2508	        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
  2509	    }
  2510	    // Every failure from here on may park the workspace and DMA context. Admit the boot
  2511	    // only if a parking slot is free, so a park never falls into the overflow path that
  2512	    // forgets its owner (Codex K3). The boot claim keeps it free until the boot returns.
  2513	    if !r595_park_slot_free() {
  2514	        return Err(-16);
  2515	    }
  2516	    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
  2517	    // anything is booted (the boot claim keeps it free until install).
  2518	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
  2519	        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
  2520	        if !pool.sessions.iter().any(|s| !s.active) {
  2521	            return Err(-12);
  2522	        }
  2523	    }
  2524	    let layout = SharedQueueLayout::silicon_default();
  2525	    let mut ws = HeapWorkspace::allocate()?;
  2526	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2527	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2528	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2529	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2530	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2531	    if let Err(e) = prepared {
  2532	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2533	        return Err(e);
  2534	    }
  2535	
  2536	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2537	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2538	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2539	    // (stock marks it so), so the latch is set even though nothing was published.
  2540	    let admitted = (|| {
  2541	        let mut guard = unsafe { lease.lock_register_io() }?;
  2542	        let mut probe = R595Host {
  2543	            regs: &mut guard,
  2544	            reg_save_area: [0; 8],
  2545	        };
  2546	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2547	            &mut probe,
  2548	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2549	        )
  2550	        .map_err(|e| {
  2551	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2552	                r595_latch_recovery(gpu_id);
  2553	            }
  2554	            status_errno(e)
  2555	        })
  2556	    })();
  2557	    if let Err(e) = admitted {
  2558	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2559	        return Err(e);
  2560	    }
  2561	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2562	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2563	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2564	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2565	        return Err(-5);
  2566	    }
  2567	    let mut touched = false;
  2568	    let mut cot_sent = false;
  2569	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2570	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  2571	    let mut halted = false;
  2572	    let mut clock_boost = false;
  2573	    let res = (|| {
  2574	        let mut guard = unsafe { lease.lock_register_io() }?;
  2575	        {
  2576	            let mut probe = R595Host {
  2577	                regs: &mut guard,
  2578	                reg_save_area: [0; 8],
  2579	            };
  2580	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  2581	            let st = ws.as_mut();
  2582	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  2583	                &mut probe,
  2584	                &mut st.r595_fsp_pkt,
  2585	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2586	            );
  2587	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  2588	                clock_boost as u8;
  2589	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  2590	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  2591	                .map_err(status_errno)?;
  2592	        }
  2593	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  2594	            // An unreadable FB-size register must not size the WPR heap.
  2595	            match guard.read(a) {
  2596	                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
  2597	                _ => Err(NvStatus(0x40)),
  2598	            }
  2599	        })
  2600	        .map_err(status_errno)?;
  2601	        let state = ws.as_mut();
  2602	        let payload = payload_boot_dma(state)?;
  2603	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  2604	        let cfg = GspBootConfig {
  2605	            boot_id,
  2606	            fb_size,
  2607	            wpr_meta_dma: wpr.mapping.address,
  2608	            radix3_elf_dma: payload.0,
  2609	            bootloader_dma: payload.3 .0,
  2610	            bootloader_size: payload.3 .1,
  2611	            signature_dma: payload.1,
  2612	            crash_report_dma: payload.2,
  2613	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
  2614	            ring_pages: GSP_RING_PAGES,
  2615	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  2616	            confidential_compute: false,
  2617	        };
  2618	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  2619	            .map_err(status_errno)?;
  2620	        state
  2621	            .wpr_meta
  2622	            .write_le_bytes(&mut state.wpr_bytes)
  2623	            .ok_or(-22)?;
  2624	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  2625	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  2626	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  2627	        let mut mem = DmaQueueMem {
  2628	            dma: &mut dma,
  2629	            buf: state.r595_queue.as_ref(),
  2630	            pages: &state.r595_queue_pages,
  2631	            len: layout.total_bytes() as usize,
  2632	        };
  2633	        let mut host = R595Host {
  2634	            regs: &mut guard,
  2635	            reg_save_area: [0; 8],
  2636	        };
  2637	        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
  2638	            system_info: &state.r595_sysinfo,
  2639	            registry: &state.r595_registry[..state.r595_registry_len],
  2640	        };
  2641	        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
  2642	            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
  2643	            fmc_hash384: fmc.hash384,
  2644	            fmc_signature: fmc.signature,
  2645	            fmc_public_key: fmc.public_key,
  2646	            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
  2647	            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
  2648	            app_version: 0,
  2649	            clock_boost_supported: clock_boost,
  2650	            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
  2651	        };
  2652	        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
  2653	            inp,
  2654	            pkt: &mut state.r595_fsp_pkt,
  2655	            cot: &mut state.r595_cot,
  2656	            touched: false,
  2657	            diag: Default::default(),
  2658	            cot_sent: false,
  2659	        };
  2660	        let ran = execute_gsp_boot_r595(
  2661	            &mut host,
  2662	            &mut bootstrap,
  2663	            rpcs,
  2664	            &mut state.r595_q,
  2665	            &mut mem,
  2666	            &layout,
  2667	            &mut state.r595_elem,
  2668	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  2669	        );
  2670	        touched = bootstrap.touched;
  2671	        cot_sent = bootstrap.cot_sent;
  2672	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  2673	            note_gb20x_diag(pci, &bootstrap.diag);
  2674	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  2675	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  2676	                r595_latch_recovery(gpu_id);
  2677	            }
  2678	        }
  2679	        let done = ran.map_err(status_errno)?;
  2680	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  2681	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  2682	        // rest, as stock does; the unload below runs either way.
  2683	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  2684	            sequence: done.next_rpc_sequence,
  2685	            fatal: false,
  2686	        };
  2687	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  2688	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  2689	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  2690	            &mut host,
  2691	            &mut state.r595_q,
  2692	            &mut mem,
  2693	            &mut state.r595_elem,
  2694	            &mut rpc,
  2695	            &mut state.r595_guest_info,
  2696	            send,
  2697	            reply,
  2698	        )
  2699	        .and_then(|(major, minor)| {
  2700	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  2701	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  2702	                &mut host,
  2703	                &mut state.r595_q,
  2704	                &mut mem,
  2705	                &mut state.r595_elem,
  2706	                &mut rpc,
  2707	                send,
  2708	                reply,
  2709	                &mut state.r595_static_info,
  2710	            )
  2711	        });
  2712	        let info = &state.r595_static_info;
  2713	        match &post_init {
  2714	            Ok(()) => unsafe {
  2715	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  2716	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  2717	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  2718	            },
  2719	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  2720	        }
  2721	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  2722	            keep = Some(rpc);
  2723	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  2724	            return Ok(());
  2725	        }
  2726	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  2727	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  2728	        // awaited. A clean halt lets the buffers go back.
  2729	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  2730	            &mut host,
  2731	            &mut state.r595_q,
  2732	            &mut mem,
  2733	            &mut state.r595_elem,
  2734	            &mut rpc,
  2735	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  2736	        );
  2737	        halted = unloaded.halted;
  2738	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  2739	        // halt still lets the buffers go, but the reset requirement must outlive them.
  2740	        if rpc.fatal {
  2741	            r595_latch_recovery(gpu_id);
  2742	        }
  2743	        unloaded.status.map_err(status_errno)?;
  2744	        post_init.map_err(status_errno)?;
  2745	        unsafe {
  2746	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  2747	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  2748	        }
  2749	        Ok(())
  2750	    })();
  2751	
  2752	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  2753	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  2754	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  2755	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  2756	    if let (Some(rpc), Ok(())) = (keep, &res) {
  2757	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  2758	        return Ok(());
  2759	    }
  2760	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  2761	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  2762	    // stock attempts it and only logs a failure.
  2763	    if clock_boost {
  2764	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  2765	            let mut host = R595Host {
  2766	                regs: &mut guard,
  2767	                reg_save_area: [0; 8],
  2768	            };
  2769	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  2770	                &mut host,
  2771	                &mut ws.as_mut().r595_fsp_pkt,
  2772	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2773	            )
  2774	            .is_err()
  2775	            {
  2776	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  2777	            }
  2778	        }
  2779	    }
  2780	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  2781	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  2782	    let _ = touched;
  2783	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  2784	        cot_sent,
  2785	        halted,
  2786	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  2787	        cot_sent && !halted && stop_gsp_engine(lease, family),
  2788	    );
  2789	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  2790	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  2791	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  2792	        if !retire_r595(gpu_id, pci, ws, dma) {
  2793	            return Err(res.err().unwrap_or(-5));
  2794	        }
  2795	    } else {
  2796	        // The COT may have been published and the halt is unconfirmed: contain (no new
  2797	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  2798	        // BME clear is noted; the memory stays owned either way.
  2799	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2800	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2801	        }
  2802	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  2803	        park_r595(gpu_id, ws, dma, true);
  2804	        return Err(-5);
  2805	    }
  2806	    match res {
  2807	        // Without a live R595 session the boot was torn down again.
  2808	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  2809	        other => other,
  2810	    }
  2811	}
  2812	
  2813	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  2814	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
  2815	/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
  2816	/// at boot entry under the R595 boot claim.
  2817	#[inline(never)]
  2818	fn install_r595_session(
  2819	    gpu_id: u32,
  2820	    pci: *mut c_void,
  2821	    family: ArchFamily,
  2822	    ws: HeapWorkspace,
  2823	    dma: LinuxDma,
  2824	    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
  2825	    clock_boost: bool,
  2826	) {
  2827	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  2828	    let Some(slot) = pool.sessions.iter_mut().find(|s| !s.active) else {
  2829	        // Unreachable: checked at entry. Never free memory a running GSP addresses.
  2830	        park_r595(gpu_id, ws, dma, true);
  2831	        return;
  2832	    };
  2833	    slot.active = true;
  2834	    slot.gpu_id = gpu_id;
  2835	    slot.pci = pci;
  2836	    slot.family = family;
  2837	    slot.engine = GspRpcEngine::new(RingIndices::new(GSP_RING_PAGES), GSP_RPC_POLL_ITERS);
  2838	    slot.workspace = ws.into_raw();
  2839	    slot.dma = Some(dma);
  2840	    let dma_ptr: *mut LinuxDma = match slot.dma.as_mut() {
  2841	        Some(d) => d,
  2842	        None => ptr::null_mut(),
  2843	    };
  2844	    slot.engine.r595 = R595Link {
  2845	        ws: slot.workspace,
  2846	        dma: dma_ptr,
  2847	        rpc,
  2848	        clock_boost,
  2849	    };
  2850	}
  2851	
  2852	/// Executes the Turing–Blackwell GSP-RM firmware loader and boot handshake pipeline:
  2853	/// 1. Resolves architecture family & firmware filename (`gsp_tu10x.bin` / `gsp_ga10x.bin`).
  2854	/// 2. Requests firmware via the Linux `request_firmware` C bridge (outside the register lock).
  2855	/// 3. Validates ELF64 sections & `"580.178.04"` `.fwversion`, computes `GspRadix3Layout`,
  2856	///    and builds architecture-exact 256-byte `GspFwWprMeta`.
  2857	/// 4. Allocates DMA-coherent WPR2 metadata and `cmdq`/`msgq` page rings.
  2858	/// 5. Writes `NV_PGSP_QUEUE_HEAD/TAIL` + `NV_PGSP_FALCON_MAILBOX0/1` and runs the
  2859	///    `GSP_RUN_CPU_SEQUENCER` (`0x1002`) + `GSP_INIT_DONE` (`0x1001`) RPC handshake loop.
  2860	/// 6. When `level >= 9` (runtime mode), installs a persistent live `GspRpcSession` so
  2861	///    RM ioctls forward over the GSP command queue until teardown sends `UNLOADING_GUEST_DRIVER`.
  2862	#[inline(never)]
  2863	pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
  2864	    let family = boot_id.arch_family().ok_or(-95)?;
  2865	    if !family.uses_gsp_rm() {
  2866	        return Err(-95);
  2867	    }
  2868	    let fw_family = GspFirmwareChipFamily::from_boot_id(&boot_id);
  2869	    if fw_family == GspFirmwareChipFamily::Null {
  2870	        return Err(-95);
  2871	    }
  2872	    let pci = lease.pci_token();
  2873	    unsafe {
  2874	        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
  2875	        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
  2876	    }
  2877	    // Preserve software-only no-write gate when bringup=0.
  2878	    if level == 0 {
  2879	        return Err(-95);
  2880	    }
  2881	
  2882	    // A live session already owns this GPU's GSP, so a second open of the node must reuse
  2883	    // it. Booting again would hand GSP a second set of payload addresses, and
  2884	    // `GspSessionPool::install` would then tear down (reset included) the session it had
  2885	    // just created, publishing a session whose engine is stopped.
  2886	    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
  2887	        return Ok(());
  2888	    }
  2889	
  2890	    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
  2891	    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
  2892	    if gsp_abi() == GspAbiVersion::R595
  2893	        && !r595_bootstrap_available(fw_family)
  2894	    {
  2895	        return Err(-95);
  2896	    }
  2897	    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
  2898	    // decided before the firmware request and held until the boot returns.
  2899	    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
  2900	        let claim = R595BootClaim::take().ok_or(-16)?;
  2901	        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
  2902	            return Err(-16);
  2903	        }
  2904	        Some(claim)
  2905	    } else {
  2906	        None
  2907	    };
  2908	
  2909	    // Request firmware in sleepable process context before locking registers.
  2910	    let loaded = match unsafe { LoadedGspFirmware::request(pci, fw_family) } {
  2911	        Ok(fw) => {
  2912	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
  2913	            fw
  2914	        }
  2915	        Err(err) => {
  2916	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
  2917	            return Err(err);
  2918	        }
  2919	    };
  2920	
  2921	    if gsp_abi() == GspAbiVersion::R595 {
  2922	        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
  2923	    }
  2924	
  2925	    let mut ws = HeapWorkspace::allocate()?;
  2926	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2927	    let wpr_dma = DmaBuffer::allocate(&mut dma, GSP_WPR_META_DMA_BYTES)?;
  2928	    let cmdq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
  2929	        Ok(b) => b,
  2930	        Err(e) => {

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '335,465p;480,557p;590,609p;718,798p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   335	/// What [`wait_for_rm_init_done_r595`] saw before `GSP_INIT_DONE`.
   336	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   337	pub struct R595InitDone {
   338	    /// `GSP_POST_NOCAT_RECORD` events (not decoded: the 595 record layout differs from
   339	    /// `GspPostNocatRecord`).
   340	    pub nocat_records_seen: u32,
   341	    /// Other events, including `GSP_RUN_CPU_SEQUENCER`, for which 595's
   342	    /// `_kgspProcessRpcEvent` has no handler, and an `INIT_DONE` with a nonzero sequence.
   343	    pub other_events: u32,
   344	    /// `rpc_init_done_v17_00.bIsD3Hot` (stock reports it for GC6 / RTD3 exit).
   345	    pub is_d3hot: bool,
   346	    /// Last `rpc_gsp_lockdown_notice_v17_00.bLockdownEngaging` (`pKernelGsp->bInLockdown`):
   347	    /// while set, some GSP registers (interrupt status/control) are not accessible.
   348	    pub in_lockdown: bool,
   349	    /// `PFM_REQ_HNDLR_STATE_SYNC_CALLBACK` events. Stock forwards platform state (e.g.
   350	    /// SMBPBI sensor limits) to the PFM handler; that handler does not exist here.
   351	    pub pfm_state_sync_events: u32,
   352	    /// `pRpc->sequence` after the init RPCs: the sequence the next `_issueRpcAndWait`
   353	    /// (e.g. `UNLOADING_GUEST_DRIVER`) uses. 0 unless the registry needed continuations.
   354	    pub next_rpc_sequence: u32,
   355	}
   356	
   357	/// `kgspWaitForRmInitDone` → `rpcRecvPoll(INIT_DONE, sequence 0)`: process events until
   358	/// `GSP_INIT_DONE` with sequence 0. The two host-service boot events
   359	/// (`GSP_LOAD_EXEC_GENERIC_BOOTLOADER`, `GSP_LOAD_EXEC_HS_BINARY`) need ucode loading
   360	/// this driver does not have; they end the wait with `NOT_SUPPORTED` instead of leaving
   361	/// GSP-RM waiting on a host that will never answer.
   362	#[inline(never)]
   363	pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
   364	    host: &mut H,
   365	    q: &mut GspRpcQueue,
   366	    mem: &mut (impl QueueMem + ?Sized),
   367	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   368	    idle_polls: u32,
   369	) -> Result<R595InitDone, NvStatus> {
   370	    let mut done = R595InitDone::default();
   371	    // `rpcRecvPoll` deadline: `defaultus + defaultus / 2` (6 s with the Linux graphics
   372	    // default) of wall time; without a host clock every iteration spends one poll.
   373	    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, idle_polls);
   374	    loop {
   375	        match recv_rpc_r595(q, mem, elem)? {
   376	            Some((rpc, plen)) => {
   377	                if let Some(r) = init_done_event(&mut done, rpc, plen, elem) {
   378	                    return r;
   379	                }
   380	            }
   381	            None => {
   382	                if deadline.expired(host) {
   383	                    break;
   384	                }
   385	                host.delay_us(10);
   386	                continue;
   387	            }
   388	        }
   389	        // An event: it spends budget too, so a GSP that only streams events times out.
   390	        if deadline.expired(host) {
   391	            break;
   392	        }
   393	    }
   394	    // Final drain: records already queued at the deadline (e.g. the vCPU was descheduled)
   395	    // are still processed, at most one queue's worth so new arrivals cannot extend it.
   396	    for _ in 0..FINAL_DRAIN_RECORDS {
   397	        match recv_rpc_r595(q, mem, elem)? {
   398	            Some((rpc, plen)) => {
   399	                if let Some(r) = init_done_event(&mut done, rpc, plen, elem) {
   400	                    return r;
   401	                }
   402	            }
   403	            None => break,
   404	        }
   405	    }
   406	    Err(NV_ERR_TIMEOUT)
   407	}
   408	
   409	/// Upper bound of the final drain: the status queue holds at most this many messages.
   410	pub(crate) const FINAL_DRAIN_RECORDS: u32 = 64;
   411	
   412	/// One event during the INIT_DONE wait; `Some` ends the wait.
   413	fn init_done_event(
   414	    done: &mut R595InitDone,
   415	    rpc: RpcHeader,
   416	    plen: usize,
   417	    elem: &[u8; ELEMENT_BUF_BYTES],
   418	) -> Option<Result<R595InitDone, NvStatus>> {
   419	    match rpc.function {
   420	        event::GSP_INIT_DONE if rpc.sequence == 0 => {
   421	            if rpc.rpc_result != 0 {
   422	                return Some(Err(NvStatus(rpc.rpc_result)));
   423	            }
   424	            // A real reply carries `rpc_init_done_v17_00`; stock reads it unchecked.
   425	            if plen < 1 {
   426	                return Some(Err(NvStatus(0x25))); // NV_ERR_INVALID_DATA
   427	            }
   428	            done.is_d3hot = elem[PAYLOAD_OFF] != 0;
   429	            return Some(Ok(*done));
   430	        }
   431	        event::GSP_LOCKDOWN_NOTICE if plen >= 1 => {
   432	            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
   433	        }
   434	        event::PFM_REQ_HNDLR_STATE_SYNC_CALLBACK => {
   435	            done.pfm_state_sync_events = done.pfm_state_sync_events.saturating_add(1);
   436	        }
   437	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   438	            return Some(Err(NvStatus::NOT_SUPPORTED));
   439	        }
   440	        event::GSP_POST_NOCAT_RECORD => {
   441	            done.nocat_records_seen = done.nocat_records_seen.saturating_add(1);
   442	        }
   443	        _ => done.other_events = done.other_events.saturating_add(1),
   444	    }
   445	    None
   446	}
   447	
   448	/// `NV_PFALCON_FALCON_MAILBOX0` of GSP and the LibOS "processor suspended" flag
   449	/// (`INTERRUPT_PROCESSOR_SUSPENDED_VALUE`, `kernel_gsp_tu102.c`).
   450	const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
   451	const PROCESSOR_SUSPENDED: u32 = 0x8000_0000;
   452	/// GSP `NV_PRISCV_RISCV_CPUCTL` and its `HALTED` bit (4:4, ampere `dev_riscv_pri.h`).
   453	const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
   454	const CPUCTL_HALTED: u32 = 1 << 4;
   455	
   456	/// A register value that is real data: not all ones (dead bus / surprise removal) and not
   457	/// a PRI error code (`0xbadXXXXX`, the family stock's checked reads flag).
   458	pub const fn valid_reg_read(v: u32) -> bool {
   459	    v != u32::MAX && (v & 0xfff0_0000) != 0xbad0_0000
   460	}
   461	
   462	/// Idle-poll budgets (10 µs each) for [`unload_gsp_rm_r595`].
   463	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   464	pub struct R595UnloadPolls {
   465	    pub send: u32,
   480	}
   481	
   482	/// `kgspUnloadRm` (normal unload) for GSP-RM booted by FSP: `UNLOADING_GUEST_DRIVER`
   483	/// (`rpc_unloading_guest_driver_v1F_07` = {bInPMTransition 0, bGc6Entering 0, newLevel 0})
   484	/// sent with `_issueRpcAndWait` (header sequence `sequence`, the RPC counter), wait for
   485	/// its reply (events in between are dropped), `kgspWaitForProcessorSuspend_TU102`
   486	/// (`MAILBOX0 & 0x8000_0000`), then `kgspTeardown_GH100` (`kflcnWaitForHaltRiscv_GA102`:
   487	/// `CPUCTL.HALTED`). Stock logs the RPC failure but still waits; so does this.
   488	/// `halted` reports whether `HALTED` was observed, independent of the RPC outcome: only
   489	/// a halted core lets the caller hand its DMA buffers back.
   490	#[inline(never)]
   491	#[allow(clippy::too_many_arguments)]
   492	pub fn unload_gsp_rm_r595<H: SequencerHost>(
   493	    host: &mut H,
   494	    q: &mut GspRpcQueue,
   495	    mem: &mut (impl QueueMem + ?Sized),
   496	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   497	    st: &mut R595Rpc,
   498	    polls: R595UnloadPolls,
   499	) -> R595Unload {
   500	    // bInPMTransition, bGc6Entering, pad, newLevel. `_issueRpcAndWait`: refused without a
   501	    // send once fatal (RESET_REQUIRED), stock result mapping, first matching reply wins.
   502	    let payload = [0u8; 8];
   503	    let rpc_status = issue_rpc_and_wait_r595(
   504	        host,
   505	        q,
   506	        mem,
   507	        elem,
   508	        st,
   509	        func::UNLOADING_GUEST_DRIVER,
   510	        &payload,
   511	        polls.send,
   512	        polls.reply,
   513	    )
   514	    .map(|_| ());
   515	    // An all-ones read is a dead bus or PRI error, never a valid flag.
   516	    let mut suspended = false;
   517	    for _ in 0..polls.suspend.max(1) {
   518	        match host.read32(NV_PGSP_FALCON_MAILBOX0) {
   519	            Ok(v) if valid_reg_read(v) && v & PROCESSOR_SUSPENDED != 0 => {
   520	                suspended = true;
   521	                break;
   522	            }
   523	            Ok(_) => host.delay_us(10),
   524	            Err(_) => break,
   525	        }
   526	    }
   527	    let mut halted = false;
   528	    let mut halt_status = Err(NV_ERR_TIMEOUT);
   529	    for _ in 0..polls.halt.max(1) {
   530	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
   531	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
   532	                halted = true;
   533	                halt_status = Ok(());
   534	                break;
   535	            }
   536	            Ok(_) => host.delay_us(10),
   537	            Err(e) => {
   538	                halt_status = Err(e);
   539	                break;
   540	            }
   541	        }
   542	    }
   543	    R595Unload {
   544	        // kgspUnloadRm returns the RPC status first, then the teardown status; the
   545	        // suspend wait's result is not part of it.
   546	        status: rpc_status.and(halt_status),
   547	        halted,
   548	        suspended,
   549	    }
   550	}
   551	
   552	/// Outcome of [`unload_gsp_rm_r595`].
   553	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   554	pub struct R595Unload {
   555	    pub status: Result<(), NvStatus>,
   556	    /// A valid `CPUCTL.HALTED` read was observed: the core no longer runs and DMA may be
   557	    /// released.
   590	}
   591	
   592	/// Events after which stock sets `bFatalError` and sends no further RPC
   593	/// (`_kgspRpcGspEventPmuHalted`, `_kgspRpcGspForcedDriverShutdown`).
   594	pub const fn is_fatal_event(function: u32) -> bool {
   595	    function == event::PMU_HALTED || function == event::FORCED_DRIVER_SHUTDOWN
   596	}
   597	
   598	/// Synchronous-RPC state of one GSP-RM instance: `pRpc->sequence` and `bFatalError`.
   599	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   600	pub struct R595Rpc {
   601	    pub sequence: u32,
   602	    pub fatal: bool,
   603	}
   604	
   605	/// `_issueRpcAndWait`: refuse when fatal (`_kgspRpcSanityCheck` → `RESET_REQUIRED`), send
   606	/// with the next counted sequence, wait for the reply with that function and sequence
   607	/// (fatal events end the wait), bounded final drain, stock result mapping. On success the
   608	/// reply payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`; returns `len`.
   609	#[inline(never)]
   718	    Ok(got)
   719	}
   720	
   721	/// `rpcRecvPoll(function, sequence)`: the shared wait of the synchronous RPCs (fatal events
   722	/// end it, bounded final drain, stock result mapping). The payload is left in `elem`.
   723	#[allow(clippy::too_many_arguments)]
   724	fn wait_reply_r595<H: SequencerHost>(
   725	    host: &mut H,
   726	    q: &mut GspRpcQueue,
   727	    mem: &mut (impl QueueMem + ?Sized),
   728	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   729	    st: &mut R595Rpc,
   730	    function: u32,
   731	    seq: u32,
   732	    reply_polls: u32,
   733	) -> Result<usize, NvStatus> {
   734	    let (plen, result) = wait_reply_raw_r595(host, q, mem, elem, st, function, seq, reply_polls)?;
   735	    map_rpc_result(result)?;
   736	    Ok(plen)
   737	}
   738	
   739	/// `rpcRecvPoll(function, sequence)` without evaluating the reply's `rpc_result`:
   740	/// returns the payload length and the raw result.
   741	#[allow(clippy::too_many_arguments)]
   742	fn wait_reply_raw_r595<H: SequencerHost>(
   743	    host: &mut H,
   744	    q: &mut GspRpcQueue,
   745	    mem: &mut (impl QueueMem + ?Sized),
   746	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   747	    st: &mut R595Rpc,
   748	    function: u32,
   749	    seq: u32,
   750	    reply_polls: u32,
   751	) -> Result<(usize, u32), NvStatus> {
   752	    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, reply_polls);
   753	    let mut drain = 0u32;
   754	    let mut expired = false;
   755	    loop {
   756	        match recv_rpc_r595(q, mem, elem)? {
   757	            Some((rpc, plen)) => {
   758	                if rpc.function == function && rpc.sequence == seq {
   759	                    return Ok((plen, rpc.rpc_result));
   760	                }
   761	                if is_fatal_event(rpc.function) {
   762	                    st.fatal = true;
   763	                    return Err(NV_ERR_RESET_REQUIRED);
   764	                }
   765	                if expired {
   766	                    drain += 1;
   767	                    if drain >= FINAL_DRAIN_RECORDS {
   768	                        break;
   769	                    }
   770	                } else {
   771	                    expired = deadline.expired(host);
   772	                }
   773	            }
   774	            None => {
   775	                if expired {
   776	                    break;
   777	                }
   778	                if deadline.expired(host) {
   779	                    expired = true;
   780	                    continue;
   781	                }
   782	                host.delay_us(10);
   783	            }
   784	        }
   785	    }
   786	    Err(NV_ERR_TIMEOUT)
   787	}
   788	
   789	/// What may happen to the boot memory after an R595 attempt.
   790	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   791	pub enum R595Teardown {
   792	    /// Nothing points the device at the buffers (no COT handed to FSP), or GSP is
   793	    /// confirmed halted by a valid `CPUCTL` read: free them.
   794	    Release,
   795	    /// The COT may have been published and the halt is unconfirmed: contain (clear bus
   796	    /// mastering, whatever its result), keep every buffer owned, latch recovery.
   797	    Park,
   798	}

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1698,1840p;2488,2574p;2658,2812p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1698	const MAX_PARKED_R595: usize = 4;
  1699	static mut R595_PARKED: [ParkedR595; MAX_PARKED_R595] = [const {
  1700	    ParkedR595 {
  1701	        gpu_id: 0,
  1702	        active: false,
  1703	        reset_required: false,
  1704	        workspace: ptr::null_mut(),
  1705	        dma: None,
  1706	    }
  1707	}; MAX_PARKED_R595];
  1708	
  1709	/// GPUs that need a reset before another R595 boot (`gpu_id + 1`; 0 = free slot). Kept
  1710	/// apart from the parking table so the latch survives even when no parking slot is left;
  1711	/// an overflow refuses every R595 boot.
  1712	static R595_RECOVERY: [core::sync::atomic::AtomicU32; 16] =
  1713	    [const { core::sync::atomic::AtomicU32::new(0) }; 16];
  1714	static R595_RECOVERY_OVERFLOW: core::sync::atomic::AtomicBool =
  1715	    core::sync::atomic::AtomicBool::new(false);
  1716	/// One R595 boot at a time, claimed before the firmware request: serialises the latch
  1717	/// check, the boot and `R595_PARKED` across GPUs and entry paths.
  1718	static R595_BOOT_BUSY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
  1719	
  1720	struct R595BootClaim;
  1721	
  1722	impl R595BootClaim {
  1723	    fn take() -> Option<Self> {
  1724	        use core::sync::atomic::Ordering;
  1725	        R595_BOOT_BUSY
  1726	            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
  1727	            .ok()
  1728	            .map(|_| Self)
  1729	    }
  1730	}
  1731	
  1732	impl Drop for R595BootClaim {
  1733	    fn drop(&mut self) {
  1734	        R595_BOOT_BUSY.store(false, core::sync::atomic::Ordering::Release);
  1735	    }
  1736	}
  1737	
  1738	/// Latches "reset required" for `gpu_id`.
  1739	fn r595_latch_recovery(gpu_id: u32) {
  1740	    use core::sync::atomic::Ordering;
  1741	    let key = gpu_id.wrapping_add(1);
  1742	    if R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key) {
  1743	        return;
  1744	    }
  1745	    for s in R595_RECOVERY.iter() {
  1746	        if s.compare_exchange(0, key, Ordering::AcqRel, Ordering::Acquire).is_ok() {
  1747	            return;
  1748	        }
  1749	    }
  1750	    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
  1751	}
  1752	
  1753	/// Whether `gpu_id` needs a reset before any new R595 boot.
  1754	fn r595_recovery_required(gpu_id: u32) -> bool {
  1755	    use core::sync::atomic::Ordering;
  1756	    let key = gpu_id.wrapping_add(1);
  1757	    R595_RECOVERY_OVERFLOW.load(Ordering::Acquire)
  1758	        || R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key)
  1759	        || r595_cleanup_pending(gpu_id)
  1760	}
  1761	
  1762	/// Whether `gpu_id` still has parked R595 memory (either reason). Callers hold the R595
  1763	/// boot claim.
  1764	fn r595_cleanup_pending(gpu_id: u32) -> bool {
  1765	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| p.active && p.gpu_id == gpu_id) }
  1766	}
  1767	
  1768	/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
  1769	fn r595_park_slot_free() -> bool {
  1770	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| !p.active) }
  1771	}
  1772	
  1773	/// Keeps `ws` and `dma` alive for `gpu_id`. With no free slot they are leaked on purpose
  1774	/// (still never freed under a possibly live device).
  1775	#[inline(never)]
  1776	fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
  1777	    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
  1778	    let slot = parked.iter_mut().find(|p| !p.active);
  1779	    if reset_required || slot.is_none() {
  1780	        // With no slot left nothing else would block a new boot of this GPU.
  1781	        r595_latch_recovery(gpu_id);
  1782	    }
  1783	    match slot {
  1784	        Some(slot) => {
  1785	            slot.gpu_id = gpu_id;
  1786	            slot.active = true;
  1787	            slot.reset_required = reset_required;
  1788	            slot.workspace = ws.into_raw();
  1789	            slot.dma = Some(dma);
  1790	        }
  1791	        None => {
  1792	            let _ = ws.into_raw();
  1793	            mem::forget(dma);
  1794	        }
  1795	    }
  1796	}
  1797	
  1798	/// Returns `true` if `gpu_id` (or any GPU when `gpu_id == 0`) has an active live GSP-RM RPC session.
  1799	pub fn has_active_session(gpu_id: u32) -> bool {
  1800	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_active(gpu_id) }
  1801	}
  1802	
  1803	/// Returns `true` if `gpu_id` (exact match, `0` included) has an active live GSP-RM
  1804	/// session. `nv_rs_gpu_first_open` uses it to reuse a session instead of booting GSP a
  1805	/// second time for a GPU that already owns one.
  1806	pub fn has_session_for(gpu_id: u32) -> bool {
  1807	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_session(gpu_id) }
  1808	}
  1809	
  1810	/// Returns `true` if any Turing–Blackwell GPU has an active live GSP-RM RPC session.
  1811	pub fn any_active_session() -> bool {
  1812	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).any_active() }
  1813	}
  1814	
  1815	/// Sends `UNLOADING_GUEST_DRIVER` (`0x2f`) and tears down the live GSP-RM session for `gpu_id`.
  1816	#[inline(never)]
  1817	pub fn teardown_gsp_rm(gpu_id: u32) {
  1818	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1819	    if let Some(session) = pool.by_gpu_mut(gpu_id) {
  1820	        session.teardown();
  1821	    }
  1822	}
  1823	
  1824	/// Tears down all live GSP-RM sessions (sending `UNLOADING_GUEST_DRIVER` on each) during shutdown.
  1825	#[inline(never)]
  1826	pub fn teardown_all_gsp_sessions() {
  1827	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1828	    for session in pool.sessions.iter_mut() {
  1829	        if session.active {
  1830	            session.teardown();
  1831	        }
  1832	    }
  1833	}
  1834	
  1835	/// Forwards an RM ioctl escape (`ALLOC` `0x2b`, `CONTROL` `0x2a`, `FREE` `0x29`,
  1836	/// `DUP_OBJECT` `0x34`, `MAP_MEMORY_DMA` `0x57`) over the live GSP-RM RPC command queue
  1837	/// for `gpu_id`.
  1838	///
  1839	/// Returns `Some(status)` when forwarded to GSP-RM (with `top` status word and `params`
  1840	/// updated in-place), or `None` when no GSP-RM session owns `gpu_id` or the escape is
  2488	fn boot_gsp_rm_r595(
  2489	    lease: &GpuLease,
  2490	    boot_id: BootId,
  2491	    fw_family: GspFirmwareChipFamily,
  2492	    family: ArchFamily,
  2493	    loaded: &LoadedGspFirmware,
  2494	    level: u32,
  2495	) -> Result<(), i32> {
  2496	    let pci = lease.pci_token();
  2497	    let Some(class) = GspBootstrapClass::from_fw_family(fw_family) else {
  2498	        return Err(-95);
  2499	    };
  2500	    let _ = class;
  2501	    if !r595_bootstrap_available(fw_family) {
  2502	        return Err(-95);
  2503	    }
  2504	    // A previous boot left memory the device may still address: never re-enable mastering
  2505	    // or boot again until the GPU has been reset (stock marks it for recovery as well).
  2506	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  2507	    if r595_recovery_required(gpu_id) {
  2508	        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
  2509	    }
  2510	    // Every failure from here on may park the workspace and DMA context. Admit the boot
  2511	    // only if a parking slot is free, so a park never falls into the overflow path that
  2512	    // forgets its owner (Codex K3). The boot claim keeps it free until the boot returns.
  2513	    if !r595_park_slot_free() {
  2514	        return Err(-16);
  2515	    }
  2516	    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
  2517	    // anything is booted (the boot claim keeps it free until install).
  2518	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
  2519	        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
  2520	        if !pool.sessions.iter().any(|s| !s.active) {
  2521	            return Err(-12);
  2522	        }
  2523	    }
  2524	    let layout = SharedQueueLayout::silicon_default();
  2525	    let mut ws = HeapWorkspace::allocate()?;
  2526	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2527	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2528	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2529	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2530	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2531	    if let Err(e) = prepared {
  2532	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2533	        return Err(e);
  2534	    }
  2535	
  2536	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2537	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2538	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2539	    // (stock marks it so), so the latch is set even though nothing was published.
  2540	    let admitted = (|| {
  2541	        let mut guard = unsafe { lease.lock_register_io() }?;
  2542	        let mut probe = R595Host {
  2543	            regs: &mut guard,
  2544	            reg_save_area: [0; 8],
  2545	        };
  2546	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2547	            &mut probe,
  2548	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2549	        )
  2550	        .map_err(|e| {
  2551	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2552	                r595_latch_recovery(gpu_id);
  2553	            }
  2554	            status_errno(e)
  2555	        })
  2556	    })();
  2557	    if let Err(e) = admitted {
  2558	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2559	        return Err(e);
  2560	    }
  2561	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2562	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2563	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2564	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2565	        return Err(-5);
  2566	    }
  2567	    let mut touched = false;
  2568	    let mut cot_sent = false;
  2569	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2570	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  2571	    let mut halted = false;
  2572	    let mut clock_boost = false;
  2573	    let res = (|| {
  2574	        let mut guard = unsafe { lease.lock_register_io() }?;
  2658	            cot_sent: false,
  2659	        };
  2660	        let ran = execute_gsp_boot_r595(
  2661	            &mut host,
  2662	            &mut bootstrap,
  2663	            rpcs,
  2664	            &mut state.r595_q,
  2665	            &mut mem,
  2666	            &layout,
  2667	            &mut state.r595_elem,
  2668	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  2669	        );
  2670	        touched = bootstrap.touched;
  2671	        cot_sent = bootstrap.cot_sent;
  2672	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  2673	            note_gb20x_diag(pci, &bootstrap.diag);
  2674	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  2675	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  2676	                r595_latch_recovery(gpu_id);
  2677	            }
  2678	        }
  2679	        let done = ran.map_err(status_errno)?;
  2680	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  2681	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  2682	        // rest, as stock does; the unload below runs either way.
  2683	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  2684	            sequence: done.next_rpc_sequence,
  2685	            fatal: false,
  2686	        };
  2687	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  2688	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  2689	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  2690	            &mut host,
  2691	            &mut state.r595_q,
  2692	            &mut mem,
  2693	            &mut state.r595_elem,
  2694	            &mut rpc,
  2695	            &mut state.r595_guest_info,
  2696	            send,
  2697	            reply,
  2698	        )
  2699	        .and_then(|(major, minor)| {
  2700	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  2701	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  2702	                &mut host,
  2703	                &mut state.r595_q,
  2704	                &mut mem,
  2705	                &mut state.r595_elem,
  2706	                &mut rpc,
  2707	                send,
  2708	                reply,
  2709	                &mut state.r595_static_info,
  2710	            )
  2711	        });
  2712	        let info = &state.r595_static_info;
  2713	        match &post_init {
  2714	            Ok(()) => unsafe {
  2715	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  2716	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  2717	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  2718	            },
  2719	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  2720	        }
  2721	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  2722	            keep = Some(rpc);
  2723	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  2724	            return Ok(());
  2725	        }
  2726	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  2727	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  2728	        // awaited. A clean halt lets the buffers go back.
  2729	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  2730	            &mut host,
  2731	            &mut state.r595_q,
  2732	            &mut mem,
  2733	            &mut state.r595_elem,
  2734	            &mut rpc,
  2735	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  2736	        );
  2737	        halted = unloaded.halted;
  2738	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  2739	        // halt still lets the buffers go, but the reset requirement must outlive them.
  2740	        if rpc.fatal {
  2741	            r595_latch_recovery(gpu_id);
  2742	        }
  2743	        unloaded.status.map_err(status_errno)?;
  2744	        post_init.map_err(status_errno)?;
  2745	        unsafe {
  2746	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  2747	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  2748	        }
  2749	        Ok(())
  2750	    })();
  2751	
  2752	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  2753	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  2754	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  2755	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  2756	    if let (Some(rpc), Ok(())) = (keep, &res) {
  2757	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  2758	        return Ok(());
  2759	    }
  2760	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  2761	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  2762	    // stock attempts it and only logs a failure.
  2763	    if clock_boost {
  2764	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  2765	            let mut host = R595Host {
  2766	                regs: &mut guard,
  2767	                reg_save_area: [0; 8],
  2768	            };
  2769	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  2770	                &mut host,
  2771	                &mut ws.as_mut().r595_fsp_pkt,
  2772	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2773	            )
  2774	            .is_err()
  2775	            {
  2776	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  2777	            }
  2778	        }
  2779	    }
  2780	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  2781	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  2782	    let _ = touched;
  2783	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  2784	        cot_sent,
  2785	        halted,
  2786	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  2787	        cot_sent && !halted && stop_gsp_engine(lease, family),
  2788	    );
  2789	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  2790	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  2791	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  2792	        if !retire_r595(gpu_id, pci, ws, dma) {
  2793	            return Err(res.err().unwrap_or(-5));
  2794	        }
  2795	    } else {
  2796	        // The COT may have been published and the halt is unconfirmed: contain (no new
  2797	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  2798	        // BME clear is noted; the memory stays owned either way.
  2799	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2800	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2801	        }
  2802	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  2803	        park_r595(gpu_id, ws, dma, true);
  2804	        return Err(-5);
  2805	    }
  2806	    match res {
  2807	        // Without a live R595 session the boot was torn down again.
  2808	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  2809	        other => other,
  2810	    }
  2811	}
  2812	

exec
/bin/bash -lc "sed -n '209,247p' reports/blackwell-rtxpro6000-codex-reviews.md" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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

exec
/bin/bash -lc "ls -d /home/darask/src/open-gpu*; f=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c; grep -nEi 'InitDone|ForcedDriverShutdown|PmuHalted|bFatalError|bInInit|bInUnload|_kgspProcessRpcEvent|pGpu->bIsRisky|mark.*reset|kgspUnloadRm_IMPL' \""'$f"' in /mnt/6tb/nvdriver
 succeeded in 0ms:
/home/darask/src/open-gpu-kernel-modules-580.178.04
/home/darask/src/open-gpu-kernel-modules-595.99.02
186:static void _kgspRpcGspEventPmuHalted(OBJGPU *);
196:static void _kgspRpcGspForcedDriverShutdown(OBJGPU *);
292:    if (pKernelGsp->bFatalError)
1411:_kgspProcessRpcEvent
1572:            _kgspRpcGspEventPmuHalted(pGpu);
1588:            _kgspRpcGspForcedDriverShutdown(pGpu);
1678:_kgspRpcGspEventPmuHalted(OBJGPU *pGpu)
1683:    // PMU cannot be recovered at this point and the GPU was marked for reset,
1687:    pKernelGsp->bFatalError = NV_TRUE;
1729:_kgspRpcGspForcedDriverShutdown(OBJGPU *pGpu)
1735:    // Do not attempt sending RPCs to GSP after this point, and mark the GPU for reset.
1738:        "Forcing driver shutdown by error injection test, marking GPU%d for reset!\n",
1740:    gpuMarkDeviceForReset(pGpu);
1741:    pKernelGsp->bFatalError = NV_TRUE;
1840:        _kgspProcessRpcEvent(pGpu, pRpc, rpcHandlerContext);
2612:    NV_ASSERT_FAILED("GPU marked for reset");
2613:    gpuMarkDeviceForReset(pGpu);
2614:    pKernelGsp->bFatalError = NV_TRUE;
2661:    // Check if GSP has been poisoned. Mark device for reset if so.
2672:        gpuMarkDeviceForReset(pGpu);
4812:    pKernelGsp->bInInit = NV_TRUE;
5085:    pKernelGsp->bInInit = NV_FALSE;
5120:kgspUnloadRm_IMPL
5287:        pKernelGsp->bInInit || pKernelGsp->pLogElf || bSyncNvLog ||
6088:kgspWaitForRmInitDone_IMPL

exec
/bin/bash -lc 'git diff -U4 -- src/nvidia/kernel/gsp_bringup.rs | head -250' in /mnt/6tb/nvdriver
exec
/bin/bash -lc "grep -RInE 'nv_rs_pci_gpu_id\\(|gsp_abi[),]|has_session_for\\(' kernel-open/nvidia src/nvidia/kernel | head -130" in /mnt/6tb/nvdriver
 succeeded in 0ms:
kernel-open/nvidia/gpu_owner.c:161:u32 nv_rs_pci_gpu_id(struct nv_rs_pci *pci)
kernel-open/nvidia/gpu_owner.h:47:u32 nv_rs_pci_gpu_id(struct nv_rs_pci *pci);
kernel-open/nvidia/rmapi_node.c:266:module_param(gsp_abi, uint, 0444);
kernel-open/nvidia/rmapi_node.c:267:MODULE_PARM_DESC(gsp_abi,
kernel-open/nvidia/rmapi_node.c:1884:        if (!nv_rs_rmapi_set_gsp_abi(gsp_abi))
kernel-open/nvidia/rmapi_node.c:1886:                    gsp_abi);
src/nvidia/kernel/pmu_bringup.rs:111:    fn nv_rs_pci_gpu_id(pci: *mut c_void) -> u32;
src/nvidia/kernel/pmu_bringup.rs:2265:    let gpu_id = unsafe { nv_rs_pci_gpu_id(regs.pci_token()) };
src/nvidia/kernel/pmu_bringup.rs:3270:    let gpu_id = unsafe { nv_rs_pci_gpu_id(regs.pci_token()) };
src/nvidia/kernel/pmu_bringup.rs:3314:    let gpu_id = unsafe { nv_rs_pci_gpu_id(io.registers.pci_token()) };
src/nvidia/kernel/pmu_bringup.rs:3391:    let gpu_id = unsafe { nv_rs_pci_gpu_id(io.registers.pci_token()) };
src/nvidia/kernel/gsp_bringup.rs:115:    fn nv_rs_pci_gpu_id(pci: *mut c_void) -> u32;
src/nvidia/kernel/gsp_bringup.rs:1806:pub fn has_session_for(gpu_id: u32) -> bool {
src/nvidia/kernel/gsp_bringup.rs:2506:    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
src/nvidia/kernel/gsp_bringup.rs:2886:    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
src/nvidia/kernel/gsp_bringup.rs:2901:        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
src/nvidia/kernel/gsp_bringup.rs:2965:            let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
src/nvidia/kernel/gsp_bringup.rs:3052:            let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
src/nvidia/kernel/rmapi_node.rs:561:        fn nv_rs_pci_gpu_id(pci: *mut core::ffi::c_void) -> u32;
src/nvidia/kernel/rmapi_node.rs:569:    let gpu_id = nv_rs_pci_gpu_id(pci);
src/nvidia/kernel/rmapi_node.rs:667:        fn nv_rs_pci_gpu_id(pci: *mut core::ffi::c_void) -> u32;
src/nvidia/kernel/rmapi_node.rs:677:    let gpu_id = nv_rs_pci_gpu_id(pci);
src/nvidia/kernel/rmapi_node.rs:787:        fn nv_rs_pci_gpu_id(pci: *mut core::ffi::c_void) -> u32;
src/nvidia/kernel/rmapi_node.rs:794:    let gpu_id = nv_rs_pci_gpu_id(pci);
src/nvidia/kernel/rmapi_node.rs:812:        fn nv_rs_pci_gpu_id(pci: *mut core::ffi::c_void) -> u32;
src/nvidia/kernel/rmapi_node.rs:814:    let gpu_id = nv_rs_pci_gpu_id(pci);

 succeeded in 0ms:
diff --git a/src/nvidia/kernel/gsp_bringup.rs b/src/nvidia/kernel/gsp_bringup.rs
index 00798b0..3bbc9e8 100644
--- a/src/nvidia/kernel/gsp_bringup.rs
+++ b/src/nvidia/kernel/gsp_bringup.rs
@@ -28,10 +28,10 @@ use nv_rs_core::{
     dma::{Backend, Backing, DeviceMapping},
     gpu::{
         chip_arch::{ArchFamily, BootId},
         gsp_boot::{
-            reset_gsp_falcon, reset_gsp_falcon_applies_to, GspFirmwareChipFamily, GspFwWprMeta,
-            GspRadix3Layout, PageRun,
+            reset_gsp_falcon, reset_gsp_falcon_applies_to, GspBootstrapClass,
+            GspFirmwareChipFamily, GspFwWprMeta, GspRadix3Layout, PageRun,
         },
         gsp_image,
         gsp_rpc::{
             event, func, ContinuationAssembler, DupObjectPayload, FreePayload, GspAbiVersion,
@@ -40,8 +40,12 @@ use nv_rs_core::{
             DUP_OBJECT_PAYLOAD_BYTES, FREE_PAYLOAD_BYTES, MAP_MEMORY_DMA_PAYLOAD_BYTES,
             MSG_ELEM_HEADER_BYTES, MSG_ELEM_HDR_620_NO_ENC, MSG_PAGE_BYTES, RM_ALLOC_HEADER_BYTES,
             RM_CONTROL_HEADER_BYTES, RPC_HEADER_BYTES, UNLOADING_GUEST_DRIVER_V1_BYTES,
         },
+        gsp_boot_args::{log_regions, LibosVersion, LIBOS_INIT_ARGS_BYTES},
+        gsp_boot_r595::{execute_gsp_boot_r595, R595BootDma},
+        gsp_msgq::{GspRpcQueue, QueueMem, ELEMENT_BUF_BYTES},
+        gsp_queues::SharedQueueLayout,
         gsp_sequencer::SequencerHost,
         gsp_transport::{self, GspBootConfig, RingIndices, PRIMARY_QUEUE_ID},
         registers::RegisterIo,
     },
@@ -60,10 +64,11 @@ const GSP_WPR_META_DMA_BYTES: u64 = 0x1000;
 /// `NV_MEMORY_NONCONTIGUOUS` and fills the level-2 entries from `memdescGetPhysAddrs`, so the
 /// run size is only an allocator choice: this keeps the ~30 MB `.fwimage` from ever needing a
 /// single contiguous allocation while staying far below the per-context DMA slot count.
 const GSP_RADIX3_CHUNK_BYTES: u64 = 0x20_0000;
-/// Runs needed to cover 64 MiB of firmware data at [`GSP_RADIX3_CHUNK_BYTES`].
-const GSP_RADIX3_MAX_CHUNKS: usize = 32;
+/// Runs of firmware data at [`GSP_RADIX3_CHUNK_BYTES`]: 80 MiB. 595.99.02's
+/// `gsp_ga10x.bin` carries a 72.8 MB `.fwimage` (35 runs), so the former 32 refused it.
+const GSP_RADIX3_MAX_CHUNKS: usize = 40;
 const GSP_DEFAULT_FB_SIZE: u64 = 16u64 << 30;
 const GSP_BOOT_POLL_ITERS: u32 = 100_000;
 const GSP_RPC_POLL_ITERS: u32 = 100_000;
 const REG_PFB_CSTATUS: u32 = 0x0010_0ce0;
@@ -73,8 +78,13 @@ const NOTE_GSP_STAGE: u32 = 0x4753_0001;
 const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
 const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
 const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
 const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
+/// Post-INIT_DONE RPCs: +0 FB MiB, +1 internal client handle, +2 failure status,
+/// +3 negotiated VGX version (major << 8 | minor).
+const NOTE_GSP_STATIC_INFO: u32 = 0x4753_0020;
+/// GB20x FSP start failure evidence (`Gb20xDiag`), one note per field.
+const NOTE_GB20X_DIAG: u32 = 0x4753_0010;
 
 static mut GSP_ABI: GspAbiVersion = DEFAULT_GSP_ABI;
 
 /// Sets the active GSP-RM wire protocol ABI (`620` -> `R620` MCTP+NVDM, `580` -> `R580` legacy).
@@ -238,17 +248,62 @@ pub(crate) struct GspWorkspace {
     /// `sizeOfBootloader`: the raw ucode image length, not the padded allocation.
     bootloader_bytes: u64,
     tx_payload: [u8; GSP_MAX_RPC_PAYLOAD],
     rx_payload: [u8; GSP_MAX_RPC_PAYLOAD],
+    // `gsp_abi=595` boot memory (`boot_gsp_rm_r595`). The `Option`s are set to `None` by
+    // `init_workspace_options`; the rest is valid zeroed.
+    r595_wpr: Option<DmaBuffer>,
+    r595_queue: Option<DmaBuffer>,
+    /// Fallback when the contiguous queue block cannot be allocated: one page each
+    /// (`GspMsgQueuesInit` accepts a non-contiguous `pQueueMemDesc`).
+    r595_queue_pages: [Option<DmaBuffer>; R595_QUEUE_PAGES],
+    r595_libos: Option<DmaBuffer>,
+    r595_rmargs: Option<DmaBuffer>,
+    r595_state_monitor: Option<DmaBuffer>,
+    r595_logs: [Option<DmaBuffer>; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS],
+    r595_libos_page: [u8; LIBOS_INIT_ARGS_BYTES],
+    r595_rmargs_page: [u8; LIBOS_INIT_ARGS_BYTES],
+    r595_elem: [u8; ELEMENT_BUF_BYTES],
+    r595_q: GspRpcQueue,
+    r595_addrs: R595BootDma,
+    // GB20x FSP chain-of-trust start (`gsp_boot_gb20x`).
+    r595_fmc_image: Option<DmaBuffer>,
+    r595_fmc_params: Option<DmaBuffer>,
+    /// `_kgspAllocNotifyOpSharedSurface`: one zeroed page GSP writes notify-op completions to.
+    r595_notify: Option<DmaBuffer>,
+    r595_fsp_pkt: [u8; nv_rs_core::gpu::gsp_fsp::FSP_PACKET_BYTES],
+    r595_cot: [u8; nv_rs_core::gpu::gsp_fsp::COT_PAYLOAD_BYTES],
+    r595_fmc_params_page: [u8; nv_rs_core::gpu::gsp_fsp::GSP_FMC_BOOT_PARAMS_BYTES],
+    // Init-RPC payloads (`GspSystemInfo`, packed registry).
+    r595_sysinfo: [u8; nv_rs_core::gpu::gsp_sysinfo_595::GSP_SYSTEM_INFO_595_BYTES],
+    r595_registry: [u8; R595_REGISTRY_BYTES],
+    r595_registry_len: usize,
+    /// `SET_GUEST_SYSTEM_INFO` payload scratch.
+    r595_guest_info: [u8; nv_rs_core::gpu::gsp_guest_info_595::SET_GUEST_SYSTEM_INFO_595_BYTES],
+    /// `GET_GSP_STATIC_INFO` result (valid when zeroed: integers, bools, byte arrays).
+    r595_static_info: nv_rs_core::gpu::gsp_static_info_595::GspStaticInfo595,
 }
 
+/// Pages of the shared queue block (`SharedQueueLayout::silicon_default`: page table,
+/// 256 KiB command queue, 256 KiB status queue).
+const R595_QUEUE_PAGES: usize = 129;
+
+/// Room for the stock registry table (`gsp_registry_595`, ~1.6 KiB).
+const R595_REGISTRY_BYTES: usize = 2048;
+
 struct HeapWorkspace(NonNull<GspWorkspace>);
 
 impl HeapWorkspace {
     fn allocate() -> Result<Self, i32> {
         let raw = unsafe { nv_rs_clock_store_alloc(mem::size_of::<GspWorkspace>()) }
             .cast::<GspWorkspace>();
-        NonNull::new(raw).map(Self).ok_or(-12)
+        let ws = NonNull::new(raw).ok_or(-12)?;
+        // The allocator zero-fills, but an all-zero `Option<DmaBuffer>` is not `None` (the
+        // built object uses tag 2 for `None`). Write every `Option` before any reference
+        // to the workspace exists. Everything else in it is valid when zeroed (byte
+        // arrays, integers, `GspRpcQueue`, `R595BootDma`).
+        unsafe { init_workspace_options(ws.as_ptr()) };
+        Ok(Self(ws))
     }
 
     fn as_mut(&mut self) -> &mut GspWorkspace {
         unsafe { self.0.as_mut() }
@@ -260,8 +315,38 @@ impl HeapWorkspace {
         ptr
     }
 }
 
+/// # Safety
+/// `ws` must point to a freshly allocated, writable `GspWorkspace`.
+#[inline(never)]
+unsafe fn init_workspace_options(ws: *mut GspWorkspace) {
+    use core::ptr::addr_of_mut;
+    unsafe {
+        addr_of_mut!((*ws).radix3_dma).write(None);
+        for i in 0..GSP_RADIX3_MAX_CHUNKS {
+            addr_of_mut!((*ws).radix3_data[i]).write(None);
+        }
+        addr_of_mut!((*ws).signature_dma).write(None);
+        addr_of_mut!((*ws).crash_report_dma).write(None);
+        addr_of_mut!((*ws).bootloader_dma).write(None);
+        addr_of_mut!((*ws).r595_wpr).write(None);
+        addr_of_mut!((*ws).r595_queue).write(None);
+        for i in 0..R595_QUEUE_PAGES {
+            addr_of_mut!((*ws).r595_queue_pages[i]).write(None);
+        }
+        addr_of_mut!((*ws).r595_libos).write(None);
+        addr_of_mut!((*ws).r595_rmargs).write(None);
+        addr_of_mut!((*ws).r595_state_monitor).write(None);
+        for i in 0..nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS {
+            addr_of_mut!((*ws).r595_logs[i]).write(None);
+        }
+        addr_of_mut!((*ws).r595_fmc_image).write(None);
+        addr_of_mut!((*ws).r595_fmc_params).write(None);
+        addr_of_mut!((*ws).r595_notify).write(None);
+    }
+}
+
 impl Drop for HeapWorkspace {
     fn drop(&mut self) {
         let _ = unsafe { nv_rs_clock_store_free(self.0.as_ptr().cast()) };
     }
@@ -269,8 +354,11 @@ impl Drop for HeapWorkspace {
 
 struct DmaBuffer {
     backing: Backing,
     mapping: DeviceMapping,
+    /// Set once `unmap` succeeded, so a buffer handed back after a failed free retries
+    /// only the free (the C adapter rejects a second unmap; Codex K5).
+    unmapped: bool,
 }
 
 impl DmaBuffer {
     fn allocate(dma: &mut LinuxDma, bytes: u64) -> Result<Self, i32> {
@@ -281,14 +369,45 @@ impl DmaBuffer {
                 let _ = dma.release(&backing);
                 return Err(e.0);
             }
         };
-        Ok(Self { backing, mapping })
+        Ok(Self {
+            backing,
+            mapping,
+            unmapped: false,
+        })
     }
 
     fn release(self, dma: &mut LinuxDma) {
-        let _ = dma.unmap(&self.backing, &self.mapping);
-        let _ = dma.release(&self.backing);
+        let _ = self.try_release(dma);
+    }
+
+    /// Unmaps and frees; on failure hands the buffer back so its owner keeps it (and the
+    /// DMA context it belongs to) instead of losing the descriptor.
+    fn try_release(mut self, dma: &mut LinuxDma) -> Result<(), Self> {
+        if !self.unmapped {
+            if dma.unmap(&self.backing, &self.mapping).is_err() {
+                return Err(self);
+            }
+            self.unmapped = true;
+        }
+        dma.release(&self.backing).map_err(|_| self)
+    }
+}
+
+/// Releases the buffer in `slot`, if any. A buffer that fails to release goes back into
+/// `slot`; returns whether the slot ended up empty.
+#[inline(never)]
+fn release_slot(slot: &mut Option<DmaBuffer>, dma: &mut LinuxDma) -> bool {
+    match slot.take() {
+        None => true,
+        Some(b) => match b.try_release(dma) {
+            Ok(()) => true,
+            Err(b) => {
+                *slot = Some(b);
+                false
+            }
+        },
     }
 }
 
 /// Releases the scattered firmware-data pages.
@@ -314,11 +433,15 @@ fn prepare_boot_payload_dma(
     // The bootloader is its own ucode image (`kgspPrepareBootBinaryImage_IMPL`). 580.178.04
     // always gets one from `kgspGetGspRmBootUcodeStorage_HAL`, and without it the RISC-V
     // core would execute whatever happens to be at the address we hand it, so a family with
     // no bundled image is refused here instead of booting with the command queue as ucode.
-    let Some(ucode) = nv_rs_core::gpu::gsp_ucode::bootloader_for(
-        nv_rs_core::gpu::gsp_boot::GspFirmwareChipFamily::from_boot_id(&boot_id),
-    ) else {
+    let fw_family = nv_rs_core::gpu::gsp_boot::GspFirmwareChipFamily::from_boot_id(&boot_id);
+    let ucode = if gsp_abi() == GspAbiVersion::R595 {
+        nv_rs_core::gpu::gsp_ucode::r595_bootloader_for(fw_family)
+    } else {
+        nv_rs_core::gpu::gsp_ucode::bootloader_for(fw_family)
+    };
+    let Some(ucode) = ucode else {
         return Err(-95);
     };
     let sizes = gsp_transport::boot_payload_sizes(fw_bytes, boot_id, false, gsp_abi())
         .map_err(status_errno)?;
@@ -709,8 +832,12 @@ impl SequencerHost for GspPciHost<'_> {
 
     fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
         Ok(())
     }
+    /// Wall-clock deadlines for the live-session waits, as for the boot host.
+    fn now_us(&mut self) -> Option<u64> {
+        Some(crate::clock::LinuxClock.monotonic_ns() / 1000)
+    }

exec
/bin/bash -lc "grep -n 'fn status_errno' src/nvidia/kernel/gsp_bringup.rs; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '920,978p;1560,1628p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
2024:fn status_errno(status: NvStatus) -> i32 {
   920	            gsp_abi(),
   921	        )
   922	    }
   923	
   924	    /// `_issueRpcAndWaitLarge(bBidirectional)` over the live session's `msgq`. A reply with
   925	    /// a failing RPC result or a transport failure is an `Err`, as the R580 callers treat
   926	    /// both alike (`unwrap_or_else(|e| e)`).
   927	    #[inline(never)]
   928	    fn rpc_call_r595<H: SequencerHost>(
   929	        &mut self,
   930	        host: &mut H,
   931	        function: u32,
   932	        tx_payload: &[u8],
   933	        rx_out: &mut [u8],
   934	        expected_rx_len: usize,
   935	    ) -> Result<(NvStatus, usize), NvStatus> {
   936	        let link = &mut self.r595;
   937	        if link.ws.is_null() || link.dma.is_null() {
   938	            return Err(NvStatus::NOT_SUPPORTED);
   939	        }
   940	        // SAFETY: both pointers belong to the live session that owns this engine; only the
   941	        // workspace's `r595_*` fields are touched here, which no caller borrows.
   942	        let (ws, dma) = unsafe { (link.ws, &mut *link.dma) };
   943	        let cap = expected_rx_len.min(rx_out.len());
   944	        let (q, elem, queue, pages) = unsafe {
   945	            (
   946	                &mut (*ws).r595_q,
   947	                &mut (*ws).r595_elem,
   948	                (*ws).r595_queue.as_ref(),
   949	                &(*ws).r595_queue_pages,
   950	            )
   951	        };
   952	        let mut mem = DmaQueueMem {
   953	            dma,
   954	            buf: queue,
   955	            pages,
   956	            len: (R595_QUEUE_PAGES as usize) * 0x1000,
   957	        };
   958	        let n = nv_rs_core::gpu::gsp_boot_r595::issue_rpc_and_wait_large_r595(
   959	            host,
   960	            q,
   961	            &mut mem,
   962	            elem,
   963	            &mut link.rpc,
   964	            function,
   965	            tx_payload,
   966	            &mut rx_out[..cap],
   967	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send,
   968	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply,
   969	        )?;
   970	        Ok((NvStatus::OK, n))
   971	    }
   972	
   973	    #[allow(clippy::too_many_arguments)]
   974	    pub fn rpc_call_with_abi<H: SequencerHost>(
   975	        &mut self,
   976	        host: &mut H,
   977	        cmdq: &mut [u8],
   978	        msgq: &mut [u8],
  1560	
  1561	struct GspSessionPool {
  1562	    sessions: [LiveGspSession; MAX_GSP_SESSIONS],
  1563	}
  1564	
  1565	impl GspSessionPool {
  1566	    const fn new() -> Self {
  1567	        Self {
  1568	            sessions: [const { LiveGspSession::empty() }; MAX_GSP_SESSIONS],
  1569	        }
  1570	    }
  1571	
  1572	    fn by_gpu_mut(&mut self, gpu_id: u32) -> Option<&mut LiveGspSession> {
  1573	        if gpu_id == 0 {
  1574	            self.sessions.iter_mut().find(|s| s.active)
  1575	        } else {
  1576	            self.sessions
  1577	                .iter_mut()
  1578	                .find(|s| s.active && s.gpu_id == gpu_id)
  1579	        }
  1580	    }
  1581	
  1582	    fn any_active(&self) -> bool {
  1583	        self.sessions.iter().any(|s| s.active)
  1584	    }
  1585	
  1586	    fn has_active(&self, gpu_id: u32) -> bool {
  1587	        self.sessions
  1588	            .iter()
  1589	            .any(|s| s.active && (gpu_id == 0 || s.gpu_id == gpu_id))
  1590	    }
  1591	
  1592	    /// Exact lookup: unlike [`Self::has_active`], `0` is a real GPU id and not a wildcard.
  1593	    fn has_session(&self, gpu_id: u32) -> bool {
  1594	        self.sessions.iter().any(|s| s.active && s.gpu_id == gpu_id)
  1595	    }
  1596	
  1597	    #[inline(never)]
  1598	    #[allow(clippy::too_many_arguments)]
  1599	    fn install(
  1600	        &mut self,
  1601	        gpu_id: u32,
  1602	        pci: *mut c_void,
  1603	        family: ArchFamily,
  1604	        indices: RingIndices,
  1605	        mut dma: LinuxDma,
  1606	        wpr_dma: DmaBuffer,
  1607	        cmdq_dma: DmaBuffer,
  1608	        msgq_dma: DmaBuffer,
  1609	        mut workspace: HeapWorkspace,
  1610	    ) -> Result<(), i32> {
  1611	        if let Some(existing) = self
  1612	            .sessions
  1613	            .iter_mut()
  1614	            .find(|s| s.active && s.gpu_id == gpu_id)
  1615	        {
  1616	            existing.teardown();
  1617	        }
  1618	        let Some(slot) = self.sessions.iter_mut().find(|s| !s.active) else {
  1619	            // No slot will take these buffers. The GPU has already booted, so its GSP is
  1620	            // running with these addresses: stop it first, exactly as the non-install path
  1621	            // does. `DmaBuffer` has no `Drop`, so whatever cannot be released safely is
  1622	            // leaked deliberately rather than freed under a live engine.
  1623	            let engine_stopped = if pci.is_null() || !reset_gsp_falcon_applies_to(family) {
  1624	                false
  1625	            } else {
  1626	                let mut host = GspPciHost {
  1627	                    pci,
  1628	                    reg_save_area: [0; 8],

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '110,185p'; grep -RInE 'gpu_id =|gpu_id:.*pci|gpu_instance ' kernel-open/nvidia/gpu_owner.c kernel-open/nvidia/pci_adapter.c | head -80" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   110	}
   111	void nv_rs_pmgr_power_log(u32 gpu_id, u32 load_st, u32 poll_st, u32 ch0_mw, u32 ch7_mw)
   112	{
   113	    pr_info("nvidia_rs: GV100 PMU PMGR gpu=0x%08x load=0x%x poll=0x%x ch0=%u mW ch7=%u mW\n",
   114	            gpu_id, load_st, poll_st, ch0_mw, ch7_mw);
   115	}
   116	static bool nvlink = true;
   117	module_param(nvlink, bool, 0444);
   118	MODULE_PARM_DESC(nvlink, "Automatically bring up GV100 NVLink 2.0 (MINION + AN0 discovery + ACTIVE + HSHUB) on all NVLink GPUs (default: 1)");
   119	bool nv_rs_nvlink_enabled(void) { return nvlink; }
   120	static bool unlock_ada_tensor;
   121	module_param(unlock_ada_tensor, bool, 0444);
   122	MODULE_PARM_DESC(unlock_ada_tensor, "Opt-in Ada Lovelace (RTX 40-series) pre-GSP SM speed-select FP32-accumulate Tensor Core unlock (SS0=0x88888888, SS1=0x8; default: 0)");
   123	bool nv_rs_unlock_ada_tensor(void) { return unlock_ada_tensor; }
   124	void nv_rs_ada_tensor_unlock_log(u32 gpu_id, u8 status, u32 plm, u32 ss0, u32 ss1)
   125	{
   126	    pr_info("nvidia_rs: Ada Tensor unlock gpu=0x%08x status=%u plm=0x%08x ss0=0x%08x ss1=0x%08x\n",
   127	            gpu_id, status, plm, ss0, ss1);
   128	}
   129	static bool dyn_bar1_p2p = true;
   130	module_param(dyn_bar1_p2p, bool, 0444);
   131	MODULE_PARM_DESC(dyn_bar1_p2p, "Enable Dynamic BAR1 P2P (RMDynBar1P2PEnable=1 + RMDisableFeatureDisablement=1) in GSP-RM registry (default: 1)");
   132	bool nv_rs_dyn_bar1_p2p(void) { return dyn_bar1_p2p; }
   133	static bool disable_ecc;
   134	module_param(disable_ecc, bool, 0444);
   135	MODULE_PARM_DESC(disable_ecc, "Zero-reboot dynamic ECC disable toggle for RMAPI/UVM/GSP-RM without flashing InfoROM (default: 0)");
   136	bool nv_rs_disable_ecc(void) { return disable_ecc; }
   137	static bool unpriv_profiling = true;
   138	module_param(unpriv_profiling, bool, 0444);
   139	MODULE_PARM_DESC(unpriv_profiling, "Allow non-root userspace CUPTI/ncu/nsys hardware performance counters (RMRestrictProfilingToAdminUsers=0; default: 1)");
   140	bool nv_rs_unpriv_profiling(void) { return unpriv_profiling; }
   141	void nv_rs_nvlink_boot_log(u32 gpu_id, bool booted, u32 status, u32 dlcmd_mask, u32 safe_mask,
   142	                           u32 cmd0_pll, u32 cmd0_phy)
   143	{
   144	    pr_info("nvidia_rs: GV100 NVLink MINION gpu=0x%08x booted=%u status=0x%08x dlcmd_mask=0x%02x safe_mask=0x%02x pll0=0x%08x phy0=0x%08x\n",
   145	            gpu_id, booted ? 1u : 0u, status, dlcmd_mask, safe_mask, cmd0_pll, cmd0_phy);
   146	}
   147	void nv_rs_nvlink_link_log(u32 gpu_a, u32 link_a, u32 gpu_b, u32 link_b, u32 state_a, u32 state_b)
   148	{
   149	    pr_info("nvidia_rs: GV100 NVLink ACTIVE gpu=0x%08x:L%u <-> gpu=0x%08x:L%u (state=%u/%u)\n",
   150	            gpu_a, link_a, gpu_b, link_b, state_a, state_b);
   151	}
   152	void nv_rs_nvlink_hshub_log(u32 gpu_id, u32 peer_id, u32 link_mask, u32 cfg0, u32 cfg1, u32 cfg2)
   153	{
   154	    pr_info("nvidia_rs: GV100 NVLink HSHUB gpu=0x%08x peer=%u mask=0x%02x cfg0=0x%08x cfg1=0x%08x cfg2=0x%08x\n",
   155	            gpu_id, peer_id, link_mask, cfg0, cfg1, cfg2);
   156	}
   157	#define NV_RS_MAX_RUNTIME_OWNERS 32
   158	static DEFINE_MUTEX(runtime_owner_lock);
   159	static struct nv_rs_gpu_owner *nv_rs_runtime_owners[NV_RS_MAX_RUNTIME_OWNERS];
   160	
   161	u32 nv_rs_pci_gpu_id(struct nv_rs_pci *pci)
   162	{
   163	    struct device *device = pci ? nv_rs_pci_device(pci) : NULL;
   164	    struct pci_dev *pdev;
   165	    if (!device)
   166	        return U32_MAX;
   167	    pdev = to_pci_dev(device);
   168	    return (((u32)pci_domain_nr(pdev->bus) & 0xffffu) << 16) |
   169	           ((u32)pdev->bus->number << 8) |
   170	           (u32)PCI_SLOT(pdev->devfn);
   171	}
   172	
   173	static int runtime_kthread_fn(void *data)
   174	{
   175	    struct nv_rs_gpu_owner *owner = data;
   176	    int err = nv_rs_gpu_first_open(&owner->key);
   177	    int i;
   178	    if (!owner->runtime_parked) {
   179	        owner->runtime_error = err ? err : -EIO;
   180	        complete(&owner->runtime_ready);
   181	    }
   182	    mutex_lock(&runtime_owner_lock);
   183	    for (i = 0; i < NV_RS_MAX_RUNTIME_OWNERS; i++) {
   184	        if (nv_rs_runtime_owners[i] == owner) {
   185	            nv_rs_runtime_owners[i] = NULL;

exec
/bin/bash -lc 'f=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c; nl -ba "$f" | sed -n '"'1408,1458p;1555,1595p;1677,1696p;1728,1745p;1798,1858p;5020,5098p;5160,5200p;6088,6120p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1408	 * GSP client process RPC events
  1409	 */
  1410	static void
  1411	_kgspProcessRpcEvent
  1412	(
  1413	    OBJGPU *pGpu,
  1414	    OBJRPC *pRpc,
  1415	    KernelGspRpcEventHandlerContext rpcHandlerContext
  1416	)
  1417	{
  1418	    rpc_message_header_v *pMsgHdr = RPC_HDR;
  1419	    NV_STATUS nvStatus = NV_OK;
  1420	    NvU32 event = pMsgHdr->function;
  1421	
  1422	    NV_PRINTF(LEVEL_INFO, "received event from GPU%d: 0x%x (%s) status: 0x%x size: %d\n",
  1423	              gpuGetInstance(pGpu), event, _getRpcName(event), pMsgHdr->rpc_result, pMsgHdr->length);
  1424	
  1425	    _kgspAddRpcHistoryEntry(pRpc, pRpc->rpcEventHistory, &pRpc->rpcEventHistoryCurrent);
  1426	
  1427	    /*
  1428	     * Shortlist of RPC's that have been manually screened to be safe without the API lock
  1429	     * that are called during GSP bootup
  1430	     */
  1431	    if ((rpcHandlerContext == KGSP_RPC_EVENT_HANDLER_CONTEXT_POLL_BOOTUP) &&
  1432	        (!rmapiLockIsOwner()))
  1433	    {
  1434	        switch(pMsgHdr->function)
  1435	        {
  1436	            case NV_VGPU_MSG_EVENT_UCODE_LIBOS_PRINT:
  1437	            case NV_VGPU_MSG_EVENT_GSP_LOCKDOWN_NOTICE:
  1438	            case NV_VGPU_MSG_EVENT_GSP_POST_NOCAT_RECORD:
  1439	            case NV_VGPU_MSG_EVENT_GSP_INIT_DONE:
  1440	            case NV_VGPU_MSG_EVENT_OS_ERROR_LOG:
  1441	            case NV_VGPU_MSG_EVENT_PFM_REQ_HNDLR_STATE_SYNC_CALLBACK:
  1442	            case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_GENERIC_BOOTLOADER:
  1443	            case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_HS_BINARY:
  1444	                break;
  1445	            default:
  1446	                NV_PRINTF(LEVEL_ERROR, "Attempted to process RPC event from GPU%d: 0x%x (%s) during bootup without API lock\n",
  1447	                        gpuGetInstance(pGpu), event, _getRpcName(event));
  1448	                NV_ASSERT(0);
  1449	                goto done;
  1450	        }
  1451	    }
  1452	
  1453	    switch(event)
  1454	    {
  1455	        case NV_VGPU_MSG_EVENT_POST_EVENT:
  1456	            nvStatus = _kgspRpcPostEvent(pGpu, pRpc);
  1457	            break;
  1458	
  1555	        case NV_VGPU_MSG_EVENT_GSP_LOCKDOWN_NOTICE:
  1556	            _kgspRpcGspLockdownNotice(pGpu, pRpc);
  1557	            break;
  1558	
  1559	        case NV_VGPU_MSG_EVENT_UPDATE_GSP_TRACE:
  1560	            _kgspRpcGspUpdateTrace(pGpu, pRpc);
  1561	            break;
  1562	
  1563	        case NV_VGPU_MSG_EVENT_GSP_POST_NOCAT_RECORD:
  1564	            _kgspRpcGspPostNocatRecord(pGpu, pRpc);
  1565	            break;
  1566	
  1567	        case NV_VGPU_MSG_EVENT_FECS_ERROR:
  1568	            nvStatus = _kgspRpcGspEventFecsError(pGpu, pRpc);
  1569	            break;
  1570	
  1571	        case NV_VGPU_MSG_EVENT_PMU_HALTED:
  1572	            _kgspRpcGspEventPmuHalted(pGpu);
  1573	            break;
  1574	
  1575	        case NV_VGPU_MSG_EVENT_RECOVERY_ACTION:
  1576	            nvStatus = _kgspRpcGspEventRecoveryAction(pGpu, pRpc);
  1577	            break;
  1578	
  1579	        case NV_VGPU_MSG_EVENT_TRIGGER_BUGCHECK:
  1580	            nvStatus = _kgspRpcGspTriggerBugcheck(pGpu, pRpc);
  1581	            break;
  1582	
  1583	        case NV_VGPU_MSG_EVENT_UPDATE_GRID_DISPLAYLESS_PARAMS:
  1584	            _kgspRpcGspUpdateGridDisplaylessParams(pGpu, pRpc);
  1585	            break;
  1586	
  1587	        case NV_VGPU_MSG_EVENT_FORCED_DRIVER_SHUTDOWN:
  1588	            _kgspRpcGspForcedDriverShutdown(pGpu);
  1589	            break;
  1590	
  1591	        case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_GENERIC_BOOTLOADER:
  1592	            nvStatus = _kgspRpcLoadAndExecuteGenericBootloader(pGpu, pRpc);
  1593	            break;
  1594	
  1595	        case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_HS_BINARY:
  1677	static void
  1678	_kgspRpcGspEventPmuHalted(OBJGPU *pGpu)
  1679	{
  1680	    KernelGsp *pKernelGsp = GPU_GET_KERNEL_GSP(pGpu);
  1681	    //
  1682	    // We received a PMU halted event from GSP-RM.
  1683	    // PMU cannot be recovered at this point and the GPU was marked for reset,
  1684	    // don't send any more RPCs to avoid future PMU and GSP errors.
  1685	    //
  1686	    NV_PRINTF(LEVEL_ERROR, "Received signal from GSP that PMU has halted.\n");
  1687	    pKernelGsp->bFatalError = NV_TRUE;
  1688	}
  1689	
  1690	/*!
  1691	 * Receive GPU recovery action notification from GSP
  1692	 *
  1693	 */
  1694	static NV_STATUS
  1695	_kgspRpcGspEventRecoveryAction
  1696	(
  1728	static void
  1729	_kgspRpcGspForcedDriverShutdown(OBJGPU *pGpu)
  1730	{
  1731	    KernelGsp *pKernelGsp = GPU_GET_KERNEL_GSP(pGpu);
  1732	    //
  1733	    // We received a forced driver shutdown event from GSP-RM.
  1734	    // This means that GSP will be shutting down after a GSP RM error injection test.
  1735	    // Do not attempt sending RPCs to GSP after this point, and mark the GPU for reset.
  1736	    //
  1737	    NV_PRINTF(LEVEL_ERROR,
  1738	        "Forcing driver shutdown by error injection test, marking GPU%d for reset!\n",
  1739	        gpuGetInstance(pGpu));
  1740	    gpuMarkDeviceForReset(pGpu);
  1741	    pKernelGsp->bFatalError = NV_TRUE;
  1742	}
  1743	
  1744	static NV_STATUS
  1745	_kgspRpcGspTriggerBugcheck
  1798	    fecsHandleFecsLoggingError(pGpu, pErrorReport->grIdx, pErrorReport->errorType);
  1799	}
  1800	
  1801	/*!
  1802	 * Handle a single RPC event from GSP unless the event is [an RPC return for] expectedFunc,
  1803	 * or there are no events available in the buffer.
  1804	 *
  1805	 * @return
  1806	 *   NV_OK                              if the event is successfully handled.
  1807	 *   NV_WARN_NOTHING_TO_DO              if there are no events available.
  1808	 *   NV_WARN_MORE_PROCESSING_REQUIRED   if the event is expectedFunc: it is unhandled and in the staging area.
  1809	 *   (Another status)                   if event reading fails.
  1810	 */
  1811	static NV_STATUS
  1812	_kgspRpcDrainOneEvent
  1813	(
  1814	    OBJGPU          *pGpu,
  1815	    OBJRPC          *pRpc,
  1816	    NvU32            expectedFunc,
  1817	    NvU32            expectedSequence,
  1818	    KernelGspRpcEventHandlerContext rpcHandlerContext
  1819	)
  1820	{
  1821	    NV_STATUS nvStatus;
  1822	
  1823	    // Issue a memory barrier to ensure we see any queue updates.
  1824	    // Note: Without the fence, the CPU may get stuck in an infinite loop
  1825	    //       waiting for a message that has already arrived.
  1826	    portAtomicMemoryFenceFull();
  1827	
  1828	    nvStatus = GspMsgQueueReceiveStatus(pRpc->pMessageQueueInfo, pGpu);
  1829	
  1830	    if (nvStatus == NV_OK)
  1831	    {
  1832	        rpc_message_header_v *pMsgHdr = RPC_HDR;
  1833	
  1834	        if (pMsgHdr->function == expectedFunc &&
  1835	            pMsgHdr->sequence == expectedSequence)
  1836	        {
  1837	            return NV_WARN_MORE_PROCESSING_REQUIRED;
  1838	        }
  1839	
  1840	        _kgspProcessRpcEvent(pGpu, pRpc, rpcHandlerContext);
  1841	    }
  1842	
  1843	    //
  1844	    // We don't expect NV_WARN_MORE_PROCESSING_REQUIRED here.
  1845	    // If we get it we need to suppress it to avoid confusing our caller, for whom it has special meaning.
  1846	    //
  1847	    NV_ASSERT_OR_ELSE(nvStatus != NV_WARN_MORE_PROCESSING_REQUIRED,
  1848	        nvStatus = NV_ERR_GENERIC);
  1849	
  1850	    return nvStatus;
  1851	}
  1852	
  1853	/*!
  1854	 * Handle RPC events from GSP until the event is [an RPC return for] expectedFunc,
  1855	 * or there are no events available in the buffer.
  1856	 *
  1857	 * Also dump GSP logs, and check for severe errors coming from GSP.
  1858	 *
  5020	
  5021	        //
  5022	        // _kgspBootGspRm() may temporarily release locks to facilitate parallel GSP bootstrap on
  5023	        // other GPUs. It is responsible for reacquiring them in the proper order. If there is a
  5024	        // failure to reacquire locks, it is unsafe to continue, regardless of the initialization
  5025	        // status - so we return immediately here, rather attempting cleanup.
  5026	        //
  5027	        // Note: _kgspBootGspRm() is structured such that gpusLockedMask will always be 0 (no GPU
  5028	        //       locks held) if the API lock is not held upon return.
  5029	        //
  5030	        NV_ASSERT_OR_RETURN(rmapiLockIsOwner() && (gpusLockedMask != 0),
  5031	                            NV_ERR_INVALID_LOCK_STATE);
  5032	    } while (bRetry && (pKernelGsp->bootAttempts < maxGspBootAttempts));
  5033	
  5034	    if (status != NV_OK)
  5035	    {
  5036	        if (status == NV_ERR_INSUFFICIENT_POWER)
  5037	        {
  5038	            OBJSYS *pSys = SYS_GET_INSTANCE();
  5039	            OBJGPUMGR *pGpuMgr = SYS_GET_GPUMGR(pSys);
  5040	
  5041	            pGpuMgr->powerDisconnectedGpuBus[pGpuMgr->powerDisconnectedGpuCount++] = gpuGetBus(pGpu);
  5042	        }
  5043	
  5044	        if (pKernelGsp->bootAttempts >= maxGspBootAttempts)
  5045	        {
  5046	            NV_PRINTF(LEVEL_ERROR, "Max GSP-RM boot attempts exceeded: %u/%u\n",
  5047	                      pKernelGsp->bootAttempts, maxGspBootAttempts);
  5048	        }
  5049	
  5050	        //
  5051	        // Ignore return value - a crash report may have already been consumed,
  5052	        // this is just here as a last attempt to report boot issues that might
  5053	        // have escaped prior checks.
  5054	        //
  5055	        (void)kgspHealthCheck_HAL(pGpu, pKernelGsp);
  5056	        goto done;
  5057	    }
  5058	
  5059	    // at this point we should be able to exchange RPCs with RM offload task
  5060	    NV_RM_RPC_SET_GUEST_SYSTEM_INFO(pGpu, status);
  5061	    if (status != NV_OK)
  5062	    {
  5063	        NV_PRINTF(LEVEL_ERROR, "SET_GUEST_SYSTEM_INFO failed: 0x%x\n", status);
  5064	        goto done;
  5065	    }
  5066	
  5067	    NV_RM_RPC_GET_GSP_STATIC_INFO(pGpu, status);
  5068	    if (status != NV_OK)
  5069	    {
  5070	        NV_PRINTF(LEVEL_ERROR, "GET_GSP_STATIC_INFO failed: 0x%x\n", status);
  5071	        goto done;
  5072	    }
  5073	
  5074	    NV_ASSERT_OK_OR_GOTO(status, kgspInitGspTraceCrashBuffer(pGpu, pKernelGsp), done);
  5075	
  5076	    // Set PDB properties as per data from GSP.
  5077	    _kgspInitGpuProperties(pGpu);
  5078	
  5079	    // Set FW WPR layout offset as per data from GSP.
  5080	    _kgspSetFwWprLayoutOffset(pGpu);
  5081	
  5082	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, kgspStartLogPolling(pGpu, pKernelGsp), done);
  5083	
  5084	done:
  5085	    pKernelGsp->bInInit = NV_FALSE;
  5086	
  5087	    if (status != NV_OK)
  5088	    {
  5089	        KernelPmu *pKernelPmu = GPU_GET_KERNEL_PMU(pGpu);
  5090	
  5091	        // Force sync GSP logs
  5092	        kgspDumpGspLogs(pKernelGsp, NV_TRUE);
  5093	
  5094	        // Preserve any captured GSP-RM logs
  5095	        libosPreserveLogs(&pKernelGsp->logDecode,
  5096	                          /* bPreserveNoWrap = */ NV_TRUE,
  5097	                          /* bPreserveWrap = */   NV_FALSE);
  5098	
  5160	        //
  5161	        // Debug WAR for Bug 5312623
  5162	        // Wrap buffers preserved here during unload aren't re-used when NVLOG re-initializes during next load.
  5163	        // Instead, a new wrap buffer is allocated and used. If the driver unloads a second/nth time, the old
  5164	        // preserved wrap buffer is deleted and the working wrap buffer becomes preserved. Thus, only the
  5165	        // wrap buffer from the last unload with NV_REG_STR_RM_GSP_PRESERVE_UNLOAD_LOGS set will be preserved.
  5166	        //
  5167	        libosPreserveLogs(&pKernelGsp->logDecode,
  5168	                          ((pKernelGsp->preserveLogs & NV_REG_STR_RM_GSP_PRESERVE_UNLOAD_LOGS_ENABLE_NO_WRAP) != 0),
  5169	                          ((pKernelGsp->preserveLogs & NV_REG_STR_RM_GSP_PRESERVE_UNLOAD_LOGS_ENABLE_WRAP) != 0));
  5170	    }
  5171	
  5172	#if RMCFG_FEATURE_GSPRM_BULLSEYE || defined(GSPRM_BULLSEYE_ENABLE)
  5173	    kgspCollectGspInstrumentation(pGpu, pKernelGsp);
  5174	#endif
  5175	
  5176	    // Teardown remaining GSP state
  5177	    status = kgspTeardown_HAL(pGpu, pKernelGsp, unloadMode);
  5178	
  5179	    //
  5180	    // To fix boot issue after GPU reset on ESXi config:
  5181	    // We still do not have root cause but looks like some sanity is failing during boot after reset is done.
  5182	    // As temp WAR, add delay of 250 ms after gsp rm unload is done.
  5183	    // Limit this to [VGPU-GSP] supported configs only and when we are in GPU RESET path.
  5184	    //
  5185	    if (API_GPU_IN_RESET_SANITY_CHECK(pGpu) &&
  5186	        gpuIsSriovEnabled(pGpu) &&
  5187	        IS_VGPU_GSP_PLUGIN_OFFLOAD_ENABLED(pGpu))
  5188	    {
  5189	        osDelay(250);
  5190	    }
  5191	
  5192	    if (rpcStatus != NV_OK)
  5193	    {
  5194	        return rpcStatus;
  5195	    }
  5196	
  5197	    return status;
  5198	}
  5199	
  5200	/*!
  6088	kgspWaitForRmInitDone_IMPL
  6089	(
  6090	    OBJGPU *pGpu,
  6091	    KernelGsp *pKernelGsp
  6092	)
  6093	{
  6094	    OBJRPC *pRpc = pKernelGsp->pRpc;
  6095	
  6096	    pGpu->bIsRTD3Gc6D3HotTransition   = NV_FALSE;
  6097	    pGpu->bIsRTD3GcoffD3HotTransition = NV_FALSE;
  6098	
  6099	    //
  6100	    // Kernel RM can timeout when GSP-RM has an error condition.  Give GSP-RM
  6101	    // a chance to report the error before we pull the rug out from under it.
  6102	    //
  6103	    threadStateResetTimeout(pGpu);
  6104	
  6105	    NV_CHECK_OK_OR_RETURN(LEVEL_ERROR,
  6106	        rpcRecvPoll(pGpu, pRpc, NV_VGPU_MSG_EVENT_GSP_INIT_DONE, 0));
  6107	
  6108	    //
  6109	    // Now check if RPC really succeeded (NV_VGPU_MSG_RESULT_* are defined to
  6110	    // equivalent NV_STATUS codes in RM).
  6111	    //
  6112	    NV_ASSERT_OK_OR_RETURN(RPC_HDR->rpc_result);
  6113	
  6114	    pGpu->gspRmInitialized = NV_TRUE;
  6115	
  6116	    // GSP starts sending heartbeat after rminit, treat heartbeat values as valid at this point
  6117	    if (kgspIsHeartbeatSupported(pGpu))
  6118	    {
  6119	       _kgspHeartbeatInit(pGpu, pKernelGsp);
  6120	    }

exec
/bin/bash -lc "grep -RInE 'boot_gsp_rm\\(|has_session_for\\(|teardown_gsp_rm\\(' --include='*.rs' src | head -90" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/gsp_bringup.rs:1806:pub fn has_session_for(gpu_id: u32) -> bool {
src/nvidia/kernel/gsp_bringup.rs:1817:pub fn teardown_gsp_rm(gpu_id: u32) {
src/nvidia/kernel/gsp_bringup.rs:2863:pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
src/nvidia/kernel/gsp_bringup.rs:2886:    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
src/nvidia/kernel/rmapi_node.rs:817:            crate::gsp_bringup::teardown_gsp_rm(gpu_id);
src/nvidia/kernel/rmapi_node.rs:1839:            crate::gsp_bringup::teardown_gsp_rm(gpu_id);
src/nvidia/kernel/adapter_start.rs:1731:                return crate::gsp_bringup::boot_gsp_rm(&lease, boot_id, level);
src/nvidia/src/gpu/gsp_transport.rs:1814:        let mut outcome = boot_gsp_rm(
src/nvidia/src/gpu/gsp_transport.rs:2021:            boot_gsp_rm(
src/nvidia/src/gpu/gsp_transport.rs:2040:            boot_gsp_rm(
src/nvidia/src/gpu/gsp_transport.rs:2055:            boot_gsp_rm(
src/nvidia/src/gpu/gsp_transport.rs:2200:        let outcome = boot_gsp_rm(

exec
/bin/bash -lc "grep -nE 'reset_required|park_slot|unmapped|DmaBuffer|gate|stack' reports/blackwell-rtxpro6000-codex-reviews.md | tail -13; grep -n 'dead_000' src/nvidia/kernel/gsp_bringup.rs; grep -nE 'dma_users|module_get|try_module_get|module_put' kernel-open/nvidia/pci_adapter.c" in /mnt/6tb/nvdriver
 succeeded in 0ms:
45:| B9 | Non-default queue sizes leave a page unmapped | such layouts refused |
55:Verdict: keep the GB202 VFIO gate closed (`R595_GB20X_FSP_BOOT_ENABLED = false`). Register
104:| E3 | PRI error `0xbadXXXXX` can satisfy HALTED | **fixed**: `valid_reg_read` (not all ones, not `0xbad`-prefixed) gates halt/suspend/WPR2/CC samples; tested with `0xbadf4110` |
128:| F5 | VFIO launcher (geodd/Volta oriented) | **prepared**: `tools/blackwell/vfio_gb202_plan.py` — read-only preflight (whole IOMMU group 01:00.0+01:00.1, BAR sizes → 512 GiB hole64, `.ko.zst` guest modules, kernel image version, gate state, firmware digest) and the exact operator steps (`gsp_abi=595 runtime_engines=0 bringup=1..8`, one first-open, success = note `47530001 00000003`). It never binds or starts QEMU |
151:| H1 | Gate-enabled binary not established | **fixed**: module carries `NV_RS_R595_GB20X_GATE=<0|1>`; archive builder refuses a gate-off module; preflight checks the marker in `kernel-open/nvidia_rs.ko` and the recorded gate of the archive |
157:End-to-end offline dry run (gate-enabled build → archive → preflight): the only remaining
158:problem is `target/vm/vmlinuz` (operator). The workspace module was rebuilt gate-off afterwards.
196:Offline dry run with a gate-enabled build: preflight READY (audit bound to the archived
197:module); the workspace module is gate-off again (preflight NOT READY), as intended until the
229:| J13 | Cleanup failures lose the retry owner | **fixed (kernel; unexercised)**: `DmaBuffer::try_release` hands a buffer back on unmap/free failure; `release_r595` leaves failed buffers in their slots and reports it; every R595 release path goes through `retire_r595`, which parks the workspace + DMA context (recovery latched, note `dead0003`) if any buffer or `close_in_place` failed, and the attempt fails with -EIO. A failed BME clear on the park path is noted (`dead0004`); memory stays owned regardless. Audit passes gate on/off. No offline kernel fixture yet (the kernel crate has no host harness for this path) |
242:| K3 | Park table overflow (5th park) forgets the workspace/context; no reclaim path; live teardown vs boot race on the table | **partly fixed**: an R595 boot is admitted only with a free parking slot (checked under the boot claim before any allocation), so a boot-path park never overflows. Open: reclaim path, and live teardown (level 9, gated) parking outside the boot claim |
244:| K5 | `try_release` restores an already-unmapped descriptor when free fails after unmap | **fixed**: `DmaBuffer.unmapped` is set once unmap succeeds; a retry only frees |
245:| K6 | Cleanup failure is recorded as "reset required" rather than "cleanup pending" | **fixed**: `park_r595(.., reset_required)`; cleanup failures park as cleanup-pending without touching `R595_RECOVERY` (no global overflow). A held park slot for the GPU blocks its boots either way. Unchanged when no slot is left (latches) |
1455:                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
1457:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
2210:    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
2776:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
2800:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
2802:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
43:    unsigned int dma_users;
246:    else if (p->dma_users && bits != p->dma_bits) error = -EBUSY;
260:    else if (p->dma_users == UINT_MAX) error = -EOVERFLOW;
261:    else if (p->dma_users && p->dma_bits != bits) error = -EBUSY;
265:        if (!error) { p->dma_bits = bits; p->dma_users++; }
274:    if (!WARN_ON_ONCE(!p->dma_users)) p->dma_users--;

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/dma_adapter.c | sed -n '23,116p;226,277p'; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2014,2041p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'f=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c; nl -ba "$f" | sed -n '"'1875,1945p;5098,5121p'; grep -n 'POLL_BOOTUP' \""'$f"' in /mnt/6tb/nvdriver
 succeeded in 0ms:
    23	 * `kgspCreateRadix3` page tables are a separate 69,632-byte allocation for the
    24	 * 580.178.04 TU10x container and the 30,469,792-byte `.fwimage` is requested in
    25	 * 2 MiB runs whose addresses fill the level-2 PTEs, so the largest single request
    26	 * on that path is one 2 MiB run. The cap is kept as a general upper sanity bound
    27	 * for every caller of this adapter; the real limits remain the device DMA mask and
    28	 * host fragmentation, which can still fail a request with -ENOMEM.
    29	 */
    30	#define NV_RS_DMA_MAX_BYTES (64UL * 1024 * 1024)
    31	struct nv_rs_dma_slot {
    32	    u64 token, bytes, alignment;
    33	    size_t allocated;
    34	    void *cpu;
    35	    dma_addr_t dma;
    36	    bool mapped;
    37	};
    38	struct nv_rs_dma_context {
    39	    struct device *device;
    40	    struct nv_rs_pci *pci;
    41	    struct mutex lock;
    42	    u64 mask;
    43	    struct nv_rs_dma_slot slots[NV_RS_DMA_SLOTS];
    44	};
    45	static atomic64_t nv_rs_dma_next_token = ATOMIC64_INIT(1);
    46	static u64 allocate_token(void)
    47	{
    48	    s64 old = atomic64_read(&nv_rs_dma_next_token);
    49	    for (;;) {
    50	        s64 previous;
    51	        if (old <= 0 || old == S64_MAX) return 0;
    52	        previous = atomic64_cmpxchg(&nv_rs_dma_next_token, old, old + 1);
    53	        if (previous == old) return (u64)old;
    54	        old = previous;
    55	    }
    56	}
    57	int nv_rs_dma_context_create(struct nv_rs_pci *pci, unsigned int bits,
    58	                            struct nv_rs_dma_context **result)
    59	{
    60	    struct nv_rs_dma_context *ctx;
    61	    struct device *dev;
    62	    u64 mask;
    63	    int error;
    64	    BUILD_BUG_ON(sizeof(struct nv_rs_dma_backing) != 40);
    65	    BUILD_BUG_ON(sizeof(struct nv_rs_dma_mapping) != 24);
    66	    if (!result) return -EINVAL;
    67	    *result = NULL;
    68	    if (!pci || !nv_rs_pci_get(pci)) return -ENODEV;
    69	    error = nv_rs_pci_dma_acquire(pci, bits);
    70	    if (error) { nv_rs_pci_put(pci); return error; }
    71	    dev = nv_rs_pci_device(pci);
    72	    if (!dev || !result || bits == 0 || bits > 64 || !dev->dma_mask)
    73	        { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -EINVAL; }
    74	    if (nv_rs_pci_is_removed(pci)) { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -ENODEV; }
    75	    mask = DMA_BIT_MASK(bits);
    76	    if (mask > *dev->dma_mask || mask > dev->coherent_dma_mask)
    77	        { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -ERANGE; }
    78	    ctx = kzalloc(sizeof(*ctx), GFP_KERNEL);
    79	    if (!ctx)
    80	        { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -ENOMEM; }
    81	    ctx->device = dev;
    82	    ctx->pci = pci;
    83	    mutex_init(&ctx->lock);
    84	    ctx->mask = mask;
    85	    *result = ctx;
    86	    return 0;
    87	}
    88	int nv_rs_dma_context_close(struct nv_rs_dma_context *ctx)
    89	{
    90	    unsigned int i;
    91	    if (!ctx) return -EINVAL;
    92	    mutex_lock(&ctx->lock);
    93	    for (i = 0; i < NV_RS_DMA_SLOTS; ++i)
    94	        if (ctx->slots[i].cpu) { mutex_unlock(&ctx->lock); return -EBUSY; }
    95	    mutex_unlock(&ctx->lock);
    96	    nv_rs_pci_dma_release(ctx->pci);
    97	    nv_rs_pci_put(ctx->pci);
    98	    kfree(ctx);
    99	    return 0;
   100	}
   101	int nv_rs_dma_context_force_close(struct nv_rs_dma_context *ctx, unsigned int *freed)
   102	{
   103	    unsigned int i, count = 0;
   104	    if (!ctx) return -EINVAL;
   105	    mutex_lock(&ctx->lock);
   106	    for (i = 0; i < NV_RS_DMA_SLOTS; ++i) {
   107	        struct nv_rs_dma_slot *s = &ctx->slots[i];
   108	        if (!s->cpu) continue;
   109	        dma_free_coherent(ctx->device, s->allocated, s->cpu, s->dma);
   110	        memset(s, 0, sizeof(*s));
   111	        ++count;
   112	    }
   113	    mutex_unlock(&ctx->lock);
   114	    if (freed) *freed = count;
   115	    nv_rs_pci_dma_release(ctx->pci);
   116	    nv_rs_pci_put(ctx->pci);
   226	}
   227	int nv_rs_dma_sync_device(struct nv_rs_dma_context *c, const struct nv_rs_dma_backing *b,
   228	                          const struct nv_rs_dma_mapping *m, u64 o, u64 n)
   229	{ return sync_range(c, b, m, o, n, true); }
   230	int nv_rs_dma_sync_cpu(struct nv_rs_dma_context *c, const struct nv_rs_dma_backing *b,
   231	                       const struct nv_rs_dma_mapping *m, u64 o, u64 n)
   232	{ return sync_range(c, b, m, o, n, false); }
   233	int nv_rs_dma_unmap(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   234	                    const struct nv_rs_dma_mapping *mapping)
   235	{
   236	    struct nv_rs_dma_slot *s;
   237	    if (!ctx) return -EINVAL;
   238	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   239	    if (!s || !s->mapped || !mapping_matches(s, mapping)) {
   240	        mutex_unlock(&ctx->lock); return -EINVAL;
   241	    }
   242	    /* Logical unmap only: coherent mapping exists until release. No GPU or IOMMU
   243	     * quiescence is implied. The owner must remove GPU PTEs and drain work first. */
   244	    s->mapped = false;
   245	    mutex_unlock(&ctx->lock); return 0;
   246	}
   247	int nv_rs_dma_release(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b)
   248	{
   249	    struct nv_rs_dma_slot *s;
   250	    if (!ctx) return -EINVAL;
   251	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   252	    if (!s || s->mapped) { mutex_unlock(&ctx->lock); return s ? -EBUSY : -EINVAL; }
   253	    dma_free_coherent(ctx->device, s->allocated, s->cpu, s->dma);
   254	    memset(s, 0, sizeof(*s)); mutex_unlock(&ctx->lock); return 0;
   255	}
   256	
   257	int nv_rs_dma_read(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   258	                    u64 offset, void *destination, u64 bytes)
   259	{
   260	    struct nv_rs_dma_slot *s;
   261	    u64 end;
   262	    if (!ctx || (!destination && bytes) || check_add_overflow(offset, bytes, &end))
   263	        return -EINVAL;
   264	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   265	    if (!s || end > s->bytes) { mutex_unlock(&ctx->lock); return -EINVAL; }
   266	    if (bytes) {
   267	#if defined(CONFIG_ARM64) && !defined(NV_RS_DMA_HOST_FIXTURE)
   268	        dma_sync_single_for_cpu(ctx->device, s->dma + offset, (size_t)bytes, DMA_FROM_DEVICE);
   269	#endif
   270	        dma_rmb();
   271	        memcpy(destination, (char *)s->cpu + offset, (size_t)bytes);
   272	    }
   273	    mutex_unlock(&ctx->lock); return 0;
   274	}
   275	int nv_rs_dma_write(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   276	                     u64 offset, const void *source, u64 bytes)
   277	{
  2014	                wr_u64_le(top, 0x30, payload.dma_offset);
  2015	            }
  2016	            wr_u32_le(top, 0x38, st.0);
  2017	            Some(st)
  2018	        }
  2019	        _ => None,
  2020	    };
  2021	    status
  2022	}
  2023	
  2024	fn status_errno(status: NvStatus) -> i32 {
  2025	    match status {
  2026	        NvStatus::OK => 0,
  2027	        NvStatus::NOT_SUPPORTED => -95,
  2028	        NvStatus::INVALID_ARGUMENT => -22,
  2029	        NvStatus(0x65) => -110, // ETIMEDOUT
  2030	        _ => -5,
  2031	    }
  2032	}
  2033	
  2034	/// Returns `true` when `boot_id` identifies a Turing–Blackwell GSP-RM architecture.
  2035	pub const fn is_gsp_rm_arch(boot_id: &BootId) -> bool {
  2036	    match boot_id.arch_family() {
  2037	        Some(family) => family.uses_gsp_rm(),
  2038	        None => false,
  2039	    }
  2040	}
  2041	

 succeeded in 0ms:
  1875	    NV_STATUS nvStatus = NV_OK;
  1876	    OBJRPC *pRpc = GPU_GET_RPC(pGpu);
  1877	
  1878	    while (nvStatus == NV_OK)
  1879	    {
  1880	        nvStatus = _kgspRpcDrainOneEvent(pGpu, pRpc, expectedFunc, expectedSequence, rpcHandlerContext);
  1881	        kgspDumpGspLogs(pKernelGsp, NV_FALSE);
  1882	    }
  1883	
  1884	    // If GSP-RM has died, the GPU will need to be reset
  1885	    if (!kgspHealthCheck_HAL(pGpu, pKernelGsp))
  1886	        return NV_ERR_RESET_REQUIRED;
  1887	
  1888	    if (nvStatus == NV_WARN_NOTHING_TO_DO)
  1889	        nvStatus = NV_OK;
  1890	
  1891	    return nvStatus;
  1892	}
  1893	
  1894	static NvU64
  1895	_tsDiffToDuration
  1896	(
  1897	    NvU64 duration,
  1898	    char *pDurationUnitsChar
  1899	)
  1900	{
  1901	    const NvU64 tsFreqUs = osGetTimestampFreq() / 1000000;
  1902	
  1903	    *pDurationUnitsChar = 'u';
  1904	
  1905	    NV_ASSERT_OR_RETURN(tsFreqUs > 0, 0);
  1906	
  1907	    duration /= tsFreqUs;
  1908	
  1909	    // 999999us then 1000ms
  1910	    if (duration >= 1000000)
  1911	    {
  1912	        duration /= 1000;
  1913	        *pDurationUnitsChar = 'm';
  1914	
  1915	        // 9999ms then 10s
  1916	        if (duration >= 10000)
  1917	        {
  1918	            duration /= 1000;
  1919	            *pDurationUnitsChar = ' '; // so caller can always just append 's'
  1920	        }
  1921	    }
  1922	
  1923	    return duration;
  1924	}
  1925	
  1926	static NvBool
  1927	_kgspIsTimestampDuringRecentRpc
  1928	(
  1929	    OBJRPC *pRpc,
  1930	    NvU64 timestamp,
  1931	    NvBool bCheckIncompleteRpcsOnly
  1932	)
  1933	{
  1934	    NvU32 historyIndex;
  1935	    NvU32 historyEntry;
  1936	
  1937	    for (historyIndex = 0; historyIndex < RPC_HISTORY_DEPTH; historyIndex++)
  1938	    {
  1939	        historyEntry = (pRpc->rpcHistoryCurrent + RPC_HISTORY_DEPTH - historyIndex) % RPC_HISTORY_DEPTH;
  1940	        if (pRpc->rpcHistory[historyEntry].function != 0)
  1941	        {
  1942	            if ((timestamp >= pRpc->rpcHistory[historyEntry].ts_start) &&
  1943	                ((pRpc->rpcHistory[historyEntry].ts_end == 0) ||
  1944	                 (!bCheckIncompleteRpcsOnly && (timestamp <= pRpc->rpcHistory[historyEntry].ts_end))))
  1945	            {
  5098	
  5099	        if (pKernelPmu != NULL)
  5100	        {
  5101	            // If PMU init fails, kgsp init will also fail
  5102	            libosPreserveLogs(&pKernelPmu->logDecode,
  5103	                              /* bPreserveNoWrap = */ NV_TRUE,
  5104	                              /* bPreserveWrap = */   NV_FALSE);
  5105	        }
  5106	    }
  5107	
  5108	    if (gpusLockedMask != 0)
  5109	    {
  5110	        rmGpuGroupLockRelease(gpusLockedMask, GPUS_LOCK_FLAGS_NONE);
  5111	    }
  5112	
  5113	    return status;
  5114	}
  5115	
  5116	/*!
  5117	 * Unload GSP-RM
  5118	 */
  5119	NV_STATUS
  5120	kgspUnloadRm_IMPL
  5121	(
1431:    if ((rpcHandlerContext == KGSP_RPC_EVENT_HANDLER_CONTEXT_POLL_BOOTUP) &&
2714:        rpcHandlerContext = KGSP_RPC_EVENT_HANDLER_CONTEXT_POLL_BOOTUP;

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/adapter_start.rs | sed -n '1670,1738p'; grep -nE 'bringup,|bringup_level|runtime_engines' kernel-open/nvidia/gpu_owner.c | head -50; grep -RInE 'nv_rs_gpu_first_open\\(' kernel-open/nvidia | head -50" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1670	        ) {
  1671	            let _ = exec_legacy_mmio_ops(&mut guard, &[op])?;
  1672	        }
  1673	    }
  1674	
  1675	    // 4. FECS golden context size discovery (`FECS_METHOD_DISCOVER_IMAGE_SIZE = 0x10`).
  1676	    let fecs_ops =
  1677	        pre_gsp_boot::fecs_method_push_mmio(pre_gsp_boot::FECS_METHOD_DISCOVER_IMAGE_SIZE, 0);
  1678	    let fecs_size = exec_legacy_mmio_ops(&mut guard, &fecs_ops)?;
  1679	    let main_ctx_size = if fecs_size >= 0x1000 && fecs_size != u32::MAX {
  1680	        u64::from(fecs_size)
  1681	    } else {
  1682	        0x18_0000
  1683	    };
  1684	    unsafe {
  1685	        nv_rs_bringup_note(pci, NOTE_LEGACY_FECS_SZ, main_ctx_size as u32);
  1686	        nv_rs_bringup_note(pci, NOTE_LEGACY_STAGE, 2);
  1687	    }
  1688	
  1689	    drop(guard);
  1690	
  1691	    #[cfg(not(nv_rs_edu_guest))]
  1692	    if runtime {
  1693	        unsafe {
  1694	            crate::rmapi_node::activate_legacy_runtime(pci, profile, main_ctx_size);
  1695	        }
  1696	        unsafe { nv_rs_bringup_note(pci, NOTE_LEGACY_STAGE, 3) };
  1697	        return Ok(());
  1698	    }
  1699	
  1700	    if runtime {
  1701	        Ok(())
  1702	    } else {
  1703	        Err(-95)
  1704	    }
  1705	}
  1706	
  1707	/// # Safety
  1708	/// A published owner serializes device-node access against destruction of
  1709	/// the key storage. This entry runs in sleepable VFS context.
  1710	#[no_mangle]
  1711	pub unsafe extern "C" fn nv_rs_gpu_first_open(key: *const gpu_registry::Key) -> i32 {
  1712	    if key.is_null() || !(key as usize).is_multiple_of(core::mem::align_of::<gpu_registry::Key>()) {
  1713	        return -22;
  1714	    }
  1715	    let result: Result<(), i32> = (|| {
  1716	        let lease = gpu_registry::acquire(key.read())?;
  1717	        lease.with_open_power(|| {
  1718	            // Detect architecture from (PMC_BOOT_0, PMC_BOOT_42):
  1719	            // - Turing / Ampere / Ada / Hopper / Blackwell -> GSP-RM firmware loader & live RPC session.
  1720	            // - Maxwell (GM107-GM206) / Pascal (GP100-GP108) -> pre-GSP legacy_hal bring-up & runtime.
  1721	            // - Volta (GV100) -> existing pre-GSP faithful first-open path (100% unchanged).
  1722	            let boot = lease.boot()?;
  1723	            let boot_id = nv_rs_core::gpu::chip_arch::BootId::from_pmc_boot(boot.boot0, boot.boot42);
  1724	            if crate::gsp_bringup::is_gsp_rm_arch(&boot_id) {
  1725	                let runtime = unsafe { nv_rs_runtime_engines() };
  1726	                let level = if runtime {
  1727	                    9
  1728	                } else {
  1729	                    unsafe { nv_rs_bringup_level() }
  1730	                };
  1731	                return crate::gsp_bringup::boot_gsp_rm(&lease, boot_id, level);
  1732	            }
  1733	            if let Some(legacy_profile) =
  1734	                nv_rs_core::gpu::legacy_hal::chip::profile_for_pmc_boot(boot.boot0, boot.boot42)
  1735	            {
  1736	                let runtime = unsafe { nv_rs_runtime_engines() };
  1737	                let level = if runtime {
  1738	                    9
56:module_param(bringup, uint, 0400);
57:MODULE_PARM_DESC(bringup, "Faithful first-open stage bring-up bound (stage::pre_init -> stage::init -> stage::load): 0 software-only gate (no register writes), 1 MC engine enable, 2 adds timer init, 3 pre-stage engine reset first, 4 adds BAR2 setup, 5 adds NVDEC HS Falcon run + reset, 6 adds PFIFO host load + unload, 7 adds Graphics InitLocked/StateLoad/StateUnload with BAR2 bound, 8 adds OBJACR Load/Unload on SEC2/PMU, 9 adds LS PMU/SEC2/FECS/GPCCS + golden GR context + reverse-order unload");
58:u32 nv_rs_bringup_level(void) { return bringup; }
63:static bool runtime_engines;
64:module_param(runtime_engines, bool, 0400);
65:MODULE_PARM_DESC(runtime_engines, "Run faithful first-open stages through Level 9 + BAR1 and keep engines live across RM API / UVM sessions; tears down on remove");
66:bool nv_rs_runtime_engines(void) { return runtime_engines; }
321:    if (!owner || !runtime_engines)
kernel-open/nvidia/gpu_owner.c:176:    int err = nv_rs_gpu_first_open(&owner->key);
kernel-open/nvidia/gpu_owner.c:561:    return nv_rs_gpu_first_open(&owner->key);
kernel-open/nvidia/gpu_bridge.h:15:int nv_rs_gpu_first_open(const struct nv_rs_gpu_key *);

exec
/bin/bash -lc "grep -nEi 'K1|K3|K5|K6|module (unload|reload)|park.*(reload|unload)' HANDOFF.md reports/blackwell-rtxpro6000-codex-reviews.md | tail -22" in /mnt/6tb/nvdriver
 succeeded in 0ms:
HANDOFF.md:49:    - Ported NVSwitch generations (`Willow`/`LimeRock`/`Laguna`/`Blackwell`), NVLink5/SHARP routing, Fabric Manager (`0x00000136`/`0x000f0101`/`0102`), IMEX (`0x00f8`..`0x00fd`), SR-IOV VF BAR/config enablement (`_nv030844rm`), and vGPU host lifecycle (`VgpuHostManager`, GFID `1..=64`) with all artificial GRID/CSP/CPUID/throttling restrictions **UNLOCKED**.
reports/blackwell-rtxpro6000-codex-reviews.md:240:| K1 | Confirmed halt erased a reset requirement after `PMU_HALTED`/`FORCED_DRIVER_SHUTDOWN` (`rpc.fatal`) | **fixed**: boot and live teardown latch recovery when `rpc.fatal`, independent of buffer release |
reports/blackwell-rtxpro6000-codex-reviews.md:242:| K3 | Park table overflow (5th park) forgets the workspace/context; no reclaim path; live teardown vs boot race on the table | **partly fixed**: an R595 boot is admitted only with a free parking slot (checked under the boot claim before any allocation), so a boot-path park never overflows. Open: reclaim path, and live teardown (level 9, gated) parking outside the boot claim |
reports/blackwell-rtxpro6000-codex-reviews.md:244:| K5 | `try_release` restores an already-unmapped descriptor when free fails after unmap | **fixed**: `DmaBuffer.unmapped` is set once unmap succeeds; a retry only frees |
reports/blackwell-rtxpro6000-codex-reviews.md:245:| K6 | Cleanup failure is recorded as "reset required" rather than "cleanup pending" | **fixed**: `park_r595(.., reset_required)`; cleanup failures park as cleanup-pending without touching `R595_RECOVERY` (no global overflow). A held park slot for the GPU blocks its boots either way. Unchanged when no slot is left (latches) |

exec
/bin/bash -lc "grep -nE 'fn .*shutdown|teardown_all_gsp_sessions|module_exit|nv_rs_pci_put\\(|pci_remove|nv_rs_pci_destroy|kref_put|pci_clear_master|pci_disable_device|pci_reset' src/nvidia/kernel/rmapi_node.rs kernel-open/nvidia/pci_adapter.c kernel-open/nvidia/gpu_owner.c kernel-open/nvidia/rmapi_node.c; nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '90,175p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/rmapi_node.rs:1644:            crate::gsp_bringup::teardown_all_gsp_sessions();
kernel-open/nvidia/pci_adapter.c:48:    pci_clear_master(p->pdev);
kernel-open/nvidia/pci_adapter.c:53:    pci_disable_device(p->pdev);
kernel-open/nvidia/pci_adapter.c:61:void nv_rs_pci_put(struct nv_rs_pci *p)
kernel-open/nvidia/pci_adapter.c:63:    if (p) kref_put(&p->refs, nv_rs_pci_release);
kernel-open/nvidia/pci_adapter.c:234:    pci_disable_device(pdev);
kernel-open/nvidia/pci_adapter.c:286:        else pci_clear_master(p->pdev);
kernel-open/nvidia/gpu_owner.c:469:    if (owner->owns_pci) nv_rs_pci_put(owner->pci);
kernel-open/nvidia/rmapi_node.c:544:        nv_rs_pci_put(pci);
    90	int nv_rs_pci_power_get(struct nv_rs_pci *p)
    91	{
    92	    struct device *dev;
    93	    int error = 0;
    94	
    95	    if (nv_rs_pci_is_removed(p))
    96	        return -ENODEV;
    97	    dev = &p->pdev->dev;
    98	    if (pm_runtime_enabled(dev)) {
    99	        error = pm_runtime_resume_and_get(dev);
   100	        if (error)
   101	            return error;
   102	    } else {
   103	        pm_runtime_get_noresume(dev);
   104	    }
   105	
   106	    mutex_lock(&p->access);
   107	    if (nv_rs_pci_is_removed(p))
   108	        error = -ENODEV;
   109	    else if (READ_ONCE(p->pdev->current_state) != PCI_D0)
   110	        error = -EIO;
   111	    mutex_unlock(&p->access);
   112	
   113	    if (error)
   114	        pm_runtime_put_noidle(dev);
   115	    return error;
   116	}
   117	
   118	void nv_rs_pci_power_put(struct nv_rs_pci *p)
   119	{
   120	    /* A synchronous operation must not invoke an idle callback while it holds
   121	     * the GPU operation mutex. The lifecycle owner controls idle scheduling. */
   122	    pm_runtime_put_noidle(&p->pdev->dev);
   123	}
   124	#endif
   125	
   126	void nv_rs_pci_mark_removed(struct nv_rs_pci *p)
   127	{
   128	    if (!p) return;
   129	    mutex_lock(&p->access);
   130	    WRITE_ONCE(p->removed, true);
   131	    mutex_unlock(&p->access);
   132	}
   133	int nv_rs_pci_open(struct pci_dev *pdev, struct nv_rs_pci **out)
   134	{
   135	    struct nv_rs_pci *p;
   136	    int error;
   137	    if (!out) return -EINVAL;
   138	    *out = NULL;
   139	    /* Refuse to steal hardware from another driver or open unclaimed BARs. */
   140	    if (!pdev || !pdev->driver || strcmp(pdev->driver->name, "nvidia_rs"))
   141	        return -EPERM;
   142	#ifdef NV_RS_PCI_TEST_EDU
   143	    /* Guest-test build only. Production never admits this emulated device. */
   144	    if (pdev->vendor != 0x1234 || pdev->device != 0x11e8) return -ENODEV;
   145	#else
   146	    if (pdev->vendor != 0x10de || (pdev->class >> 16) != PCI_BASE_CLASS_DISPLAY ||
   147	        (((pdev->class >> 8) & 0xff) != 0 && ((pdev->class >> 8) & 0xff) != 2))
   148	        return -ENODEV;
   149	#endif
   150	    if (!(pci_resource_flags(pdev, 0) & IORESOURCE_MEM) ||
   151	        !pci_resource_start(pdev, 0) || pci_resource_len(pdev, 0) < 0xa04)
   152	        return -ENXIO;
   153	#if !defined(NV_RS_PCI_HOST_FIXTURE) && !defined(NV_RS_PCI_TEST_EDU)
   154	    /* Unlock Resizable BAR1 automatically (enabled by default, no GeForce/product-tier gate).
   155	     * Mirrors Linux PCI ReBAR expansion before pci_enable_device_mem() / BAR1 mapping. */
   156	    if (enable_resizable_bar) {
   157	        const int bar1 = 1;
   158	        const int bar3 = 3;
   159	        unsigned long sizes = pci_rebar_get_possible_sizes(pdev, bar1);
   160	        if (sizes != 0) {
   161	            int requested = fls(sizes) - 1;
   162	            int old_size = pci_rebar_bytes_to_size(pci_resource_len(pdev, bar1));
   163	            struct pci_host_bridge *host = pci_find_host_bridge(pdev->bus);
   164	            if (requested > old_size && (!host || !host->preserve_config)) {
   165	                u16 cmd = 0;
   166	                int r;
   167	                pci_read_config_word(pdev, PCI_COMMAND, &cmd);
   168	                pci_write_config_word(pdev, PCI_COMMAND, cmd & ~PCI_COMMAND_MEMORY);
   169	                pci_release_resource(pdev, bar1);
   170	                pci_release_resource(pdev, bar3);
   171	                for (;;) {
   172	#if defined(NV_RS_PCI_RESIZE_EXCLUDE_BARS) || LINUX_VERSION_CODE >= KERNEL_VERSION(6, 19, 0) || defined(UTS_UBUNTU_RELEASE_ABI)
   173	                    r = pci_resize_resource(pdev, bar1, requested, 0);
   174	#else
   175	                    r = pci_resize_resource(pdev, bar1, requested);

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_guest_info_595.rs | sed -n '45,156p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '2697,2736p;4742,4766p'; grep -nE 'GSP_BOOT.*PARALLEL|b.*[Pp]arallel|kgspWaitForRmInitDone' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    45	    );
    46	    super::gsp_queues::copy_bytes_novec(&mut o[0x118..0x118 + GUEST_VERSION.len()], GUEST_VERSION);
    47	    super::gsp_queues::copy_bytes_novec(&mut o[0x218..0x218 + GUEST_TITLE.len()], GUEST_TITLE);
    48	    Some(SET_GUEST_SYSTEM_INFO_595_BYTES)
    49	}
    50	
    51	/// `rpcSetGuestSystemInfo_v03_00`. `scratch` holds the payload (0x318 bytes, out of the
    52	/// caller's stack). Returns the negotiated VGX version. A nonzero `rpc_result_private`
    53	/// whose reply carries a different version at least the minimum supported one is retried
    54	/// once with that version (a second counted RPC), as stock does; otherwise it is the error.
    55	#[allow(clippy::too_many_arguments)]
    56	pub fn set_guest_system_info_r595<H: SequencerHost>(
    57	    host: &mut H,
    58	    q: &mut GspRpcQueue,
    59	    mem: &mut (impl QueueMem + ?Sized),
    60	    elem: &mut [u8; ELEMENT_BUF_BYTES],
    61	    st: &mut R595Rpc,
    62	    scratch: &mut [u8; SET_GUEST_SYSTEM_INFO_595_BYTES],
    63	    send_polls: u32,
    64	    reply_polls: u32,
    65	) -> Result<(u32, u32), NvStatus> {
    66	    encode_guest_system_info(VGX_MAJOR, VGX_MINOR, scratch).ok_or(NvStatus::INVALID_ARGUMENT)?;
    67	    let reply = |elem: &[u8; ELEMENT_BUF_BYTES]| {
    68	        let at = |o: usize| u32::from_le_bytes([elem[o], elem[o + 1], elem[o + 2], elem[o + 3]]);
    69	        // rpc_result_private is header word 5 (RPC header at the element's RPC offset).
    70	        (
    71	            at(PAYLOAD_OFF_PUB),
    72	            at(PAYLOAD_OFF_PUB + 4),
    73	            at(PAYLOAD_OFF_PUB - 0x20 + 20),
    74	        )
    75	    };
    76	    issue_rpc_and_wait_r595(
    77	        host,
    78	        q,
    79	        mem,
    80	        elem,
    81	        st,
    82	        func::SET_GUEST_SYSTEM_INFO,
    83	        &scratch[..],
    84	        send_polls,
    85	        reply_polls,
    86	    )?;
    87	    let (mut major, mut minor, private) = reply(elem);
    88	    if private != 0 {
    89	        if (major, minor) != (VGX_MAJOR, VGX_MINOR)
    90	            && rpc_version(major, minor) >= rpc_version(MIN_MAJOR, MIN_MINOR)
    91	        {
    92	            // Retry with the version the host asked for.
    93	            encode_guest_system_info(major, minor, scratch).ok_or(NvStatus::INVALID_ARGUMENT)?;
    94	            issue_rpc_and_wait_r595(
    95	                host,
    96	                q,
    97	                mem,
    98	                elem,
    99	                st,
   100	                func::SET_GUEST_SYSTEM_INFO,
   101	                &scratch[..],
   102	                send_polls,
   103	                reply_polls,
   104	            )?;
   105	            let r = reply(elem);
   106	            (major, minor) = (r.0, r.1);
   107	        } else {
   108	            return Err(NvStatus(private));
   109	        }
   110	    }
   111	    Ok((major, minor))
   112	}

 succeeded in 0ms:
  2697	    NvBool     bSlowGspRpc = !IS_SILICON(pGpu);
  2698	    NvU32      gpuMaskUnused;
  2699	
  2700	#if defined(GSPRM_HWASAN_ENABLE)
  2701	    //
  2702	    // TODO HWASAN is SLOW. More investigation is required on where the
  2703	    // bottlenecks are and how to uncork them.
  2704	    //
  2705	    bSlowGspRpc = bSlowGspRpc
  2706	        || (expectedFunc == NV_VGPU_MSG_EVENT_GSP_INIT_DONE)
  2707	        || (expectedFunc == NV_VGPU_MSG_FUNCTION_UNLOADING_GUEST_DRIVER);
  2708	#endif
  2709	
  2710	    KernelGspRpcEventHandlerContext rpcHandlerContext = KGSP_RPC_EVENT_HANDLER_CONTEXT_POLL;
  2711	    if (expectedFunc == NV_VGPU_MSG_EVENT_GSP_INIT_DONE)
  2712	    {
  2713	        // special case for bootup path without API lock
  2714	        rpcHandlerContext = KGSP_RPC_EVENT_HANDLER_CONTEXT_POLL_BOOTUP;
  2715	    }
  2716	    //
  2717	    // We do not allow recursive polling. This can happen if e.g.
  2718	    //    1. CPU-RM issues RPC-A to GSP and polls waiting for it to finish
  2719	    //    2. While servicing RPC-A, GSP emits an async event back to CPU-RM
  2720	    //    3. CPU-RM services the async event and sends another synchronous RPC-B
  2721	    //    4. RPC-A response will come first, but CPU-RM is now waiting on RPC-B
  2722	    //
  2723	    // We don't have a good way to handle this and should just be deferring the
  2724	    // second RPC until the first one is done, via e.g. osQueueWorkItem().
  2725	    // This assert is meant to catch and loudly fail such cases.
  2726	    //
  2727	    NV_ASSERT_OR_RETURN(!pKernelGsp->bPollingForRpcResponse, NV_ERR_INVALID_STATE);
  2728	    pKernelGsp->bPollingForRpcResponse = NV_TRUE;
  2729	
  2730	    //
  2731	    // GSP-RM init in emulation/simulation environment is extremely slow,
  2732	    // so need to increment timeout.
  2733	    // Apply the timeout extension to other RPCs as well, mostly so that
  2734	    // we'll reset the thread state after each RPC, not just while waiting
  2735	    // for the INIT_DONE event.
  2736	    //
  4742	    if ((pKernelGsp->bootAttempts > 0) && bEccDisabled)
  4743	    {
  4744	        NvU32 bScanWprEndMargin;
  4745	        if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_SCAN_WPR_END_MARGIN, &bScanWprEndMargin) != NV_OK)
  4746	            bScanWprEndMargin = NV_REG_STR_RM_GSP_SCAN_WPR_END_MARGIN_DEFAULT;
  4747	
  4748	        if (bScanWprEndMargin)
  4749	            pKernelGsp->pWprMeta->flags |= GSP_FW_FLAGS_SCAN_RECOVERY_MARGIN;
  4750	    }
  4751	
  4752	    // Proceed with GSP boot
  4753	    status = kgspBootstrap_HAL(pGpu, pKernelGsp, KGSP_BOOT_MODE_NORMAL);
  4754	
  4755	    if (status != NV_OK && !pGpu->pGpuArch->bGpuArchIsZeroFb)
  4756	    {
  4757	        // Increment the bootAttempt counter only on failure to boot GSP
  4758	        pKernelGsp->bootAttempts++;
  4759	        if (gpuCheckEccCounts_HAL(pGpu) || bEccDisabled)
  4760	        {
  4761	            *pbRetry = NV_TRUE;
  4762	
  4763	            // Persistently track next attempt so that subsequent boots can pick up where it left off.
  4764	            if (bEccDisabled)
  4765	                osWriteRegistryDword(pGpu, NV_REG_STR_RM_GSP_BOOT_INITIAL_SHIFT, pKernelGsp->bootAttempts);
  4766	        }
4696:    // This will need to be revisited when parallel init is enabled on other platforms.
6088:kgspWaitForRmInitDone_IMPL

exec
/bin/bash -lc "grep -RInE 'gpuMarkDeviceForReset_IMPL|gpuMarkDeviceForReset\\(' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gpu.c | head -12; grep -nE 'fn release\\(|fn unmap\\(' src/nvidia/kernel/dma.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
6986:gpuMarkDeviceForReset_IMPL
297:    fn unmap(&mut self, b: &Backing, m: &DeviceMapping) -> Result<(), BackendError> {
300:    fn release(&mut self, b: &Backing) -> Result<(), BackendError> {

exec
/bin/bash -lc "head -30 docs/PARITY_AND_UNLOCKS.md; nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '4676,4730p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
# GPU Support Matrix, Verified Parity & Unlocked Restrictions

This document contains the full technical comparison tables for `nvdriver` (`nvidia_rs.ko`) against the stock closed-source NVIDIA **580.178.04** Linux kernel driver (and **620.70.06** GSP-RM for Turing–Blackwell–Rubin).

For the high-level overview and quick start, see [README.md](../README.md). For the full reverse-engineering report with disassembly and `.rodata` addresses, see [reports/nvidia-580-artificial-restrictions-rea.md](../reports/nvidia-580-artificial-restrictions-rea.md) and [docs/blog-nvidia-artificial-restrictions.md](blog-nvidia-artificial-restrictions.md).

---

## GPU Architecture Support Matrix

Comparison of all **43 discrete GPU chip tuples** in NVIDIA **580.178.04** (`src/nvidia/src/gpu/chip_arch.rs`) plus **Rubin (`GR100`)** against `nvidia_rs.ko`:

| Architecture Family | `PMC_BOOT_42` Arch | Representative GPUs (580.178.04 / 620.70.06) | Boot Path | MMU Format | Original NVIDIA Driver | `nvidia_rs.ko` Status |
|---|---|---|---|---|---|---|
| **Maxwell 1** | `0x11` | GM107, GM108 (GTX 750/750 Ti, Quadro K620/K2200) | Pre-GSP | V1 | Supported | **HAL + Unicorn-verified offline** *(untested on physical silicon)* |
| **Maxwell 2** | `0x12` | GM200, GM204, GM206 (GTX 960–980 Ti, Titan X, Tesla M40/M60) | Pre-GSP | V1 | Supported | **HAL + Unicorn-verified offline** *(untested on physical silicon)* |
| **Pascal** | `0x13` | GP100, GP102, GP104, GP106, GP107, GP108 (Tesla P100/P40/P4, GTX 1050–1080 Ti) | Pre-GSP | V2 | Supported | **HAL + Unicorn-verified offline** *(untested on physical silicon)* |
| **Volta** | `0x14` | **GV100 (Tesla V100 PCIe / SXM2 16GB & 32GB, Quadro GV100, Titan V)** | Pre-GSP | V2 | Supported | **LIVE PHYSICAL SILICON VERIFIED (0-diff)** on 8× V100-SXM2-32GB |
| **Turing** | `0x16` | TU102, TU104, TU106, TU116, TU117 (Tesla T4, RTX 2060–2080 Ti, GTX 1650–1660 Ti) | GSP-RM (`gsp_tu10x.bin`) | V2 | Supported | **GSP-RM loader + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Ampere** | `0x17` | GA100 (`gsp_tu10x.bin`), GA102–GA107 (`gsp_ga10x.bin`) (A100, A10/A30/A40, RTX 3050–3090 Ti) | GSP-RM | V2 | Supported | **GSP-RM loader + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Hopper** | `0x18` | GH100 (H100, H200) | GSP-RM (`gsp_ga10x.bin`) | V3 | Supported | **GSP-RM loader + MMU V3 + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Ada Lovelace** | `0x19` | AD102–AD107 (L4, L40/L40S, RTX 4060–4090, RTX 6000 Ada) | GSP-RM (`gsp_ga10x.bin`) | V2 | Supported | **GSP-RM loader + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Blackwell 1** | `0x1a` | GB100, GB102, GB10B (B100, B200, GB200) | GSP-RM (`gsp_ga10x.bin`) | V3 | Supported | **GSP-RM loader + MMU V3 + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Blackwell 2** | `0x1b` | GB202, GB203, GB205, GB206, GB207, GB20B (RTX 5070–5090, RTX PRO Blackwell) | GSP-RM (`620.70.06` MCTP/NVDM default, `580` compat) | V3 | Supported | **GSP-RM 620.70.06 loader + MMU V3 + HALs wired & verified offline** *(untested on physical silicon)* |
| **Rubin** | `0x1c` | GR100 | GSP-RM (`620.70.06` MCTP/NVDM) | V3 | Supported (620.x) | **Arch profile + GSP-RM 620.70.06 wired & verified offline** *(untested on physical silicon)* |
| **Tegra SoC** | `soc != 0` | T194 / T234 / T264 (Jetson Orin / Thor) | SoC | — | Tegra builds | **Not supported** (x86_64 discrete PCIe driver only) |

---

## Verified Workloads & Subsystem Parity (GV100 Tesla V100)
  4676	static NV_STATUS
  4677	_kgspBootReacquireLocks(OBJGPU *pGpu, KernelGsp *pKernelGsp, GPU_MASK *pGpusLockedMask)
  4678	{
  4679	    //
  4680	    // To follow lock order constraints, GPU lock needs to be released before acquiring API lock
  4681	    // As this path doesn't go through resource server, no client locks should be held at this point.
  4682	    // Note: we must not hold any client locks when re-acquiring the API per lock ordering
  4683	    //
  4684	    rmGpuGroupLockRelease(*pGpusLockedMask, GPUS_LOCK_FLAGS_NONE);
  4685	    *pGpusLockedMask = 0;
  4686	
  4687	    //
  4688	    // rmapiLockAcquire should never fail on Linux if the API lock and GPU locks are not held.
  4689	    // Failure to acquire the API lock means the cleanup sequence will skipped since it is
  4690	    // unsafe without the lock.
  4691	    //
  4692	    NV_ASSERT_OK_OR_RETURN(rmapiLockAcquire(API_LOCK_FLAGS_NONE, RM_LOCK_MODULES_INIT));
  4693	
  4694	    //
  4695	    // This should never fail on Linux due to locks in the Unix layer.
  4696	    // This will need to be revisited when parallel init is enabled on other platforms.
  4697	    //
  4698	    NV_ASSERT_OR_RETURN(gpumgrIsGpuPointerAttached(pGpu), NV_ERR_INVALID_DEVICE);
  4699	
  4700	    // Reqcquire the GPU lock released above.
  4701	    NV_ASSERT_OK_OR_RETURN(rmGpuGroupLockAcquire(pGpu->gpuInstance, GPU_LOCK_GRP_SUBDEVICE,
  4702	                                                 GPUS_LOCK_FLAGS_NONE, RM_LOCK_MODULES_INIT,
  4703	                                                 pGpusLockedMask));
  4704	
  4705	    return NV_OK;
  4706	}
  4707	
  4708	static NV_STATUS
  4709	_kgspBootGspRm(OBJGPU *pGpu, KernelGsp *pKernelGsp, GSP_FIRMWARE *pGspFw, GPU_MASK *pGpusLockedMask, NvU8 *pbRetry)
  4710	{
  4711	    NV_STATUS status;
  4712	    NvBool bEccDisabled = !kmemsysCheckReadoutEccEnablement(pGpu, GPU_GET_KERNEL_MEMORY_SYSTEM(pGpu));
  4713	
  4714	    NV_ASSERT_OR_RETURN(pbRetry != NULL, NV_ERR_INVALID_ARGUMENT);
  4715	    *pbRetry = NV_FALSE;
  4716	
  4717	    // Fail early if WPR2 is up
  4718	    if (kgspIsWpr2Up_HAL(pGpu, pKernelGsp) &&
  4719	        (!pGpu->getProperty(pGpu, PDB_PROP_GPU_PREINITIALIZED_WPR_REGION)))
  4720	    {
  4721	        NV_PRINTF(LEVEL_ERROR, "unexpected WPR2 already up, cannot proceed with booting GSP\n");
  4722	        NV_PRINTF(LEVEL_ERROR, "(the GPU is likely in a bad state and may need to be reset)\n");
  4723	        return NV_ERR_INVALID_STATE;
  4724	    }
  4725	
  4726	    // Populate WPR meta structure (requires knowing FB size on dGPU, which depends on GFW_BOOT)
  4727	    NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, kgspPopulateWprMeta_HAL(pGpu, pKernelGsp, pGspFw));
  4728	
  4729	    {
  4730	        // If the new FB layout requires a scrubber ucode to scrub additional space, prepare it now

exec
/bin/bash -lc "grep -RInE 'module_exit\\(|pci_unregister_driver\\(|\\.remove[[:space:]]*=' kernel-open/nvidia --include='*.c' | head -60; nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '41,73p;201,235p'; nl -ba src/nvidia/kernel/rmapi_node.rs | sed -n '1632,1655p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
kernel-open/nvidia/pci_driver.c:336:    .probe = nv_rs_probe, .remove = nv_rs_remove,
kernel-open/nvidia/pci_driver.c:352:    pci_unregister_driver(&nv_rs_driver);
kernel-open/nvidia/diagnostic.c:257:module_exit(nvidia_rs_exit);
    41	    bool removed;
    42	    unsigned int dma_bits;
    43	    unsigned int dma_users;
    44	};
    45	static void nv_rs_pci_release(struct kref *ref)
    46	{
    47	    struct nv_rs_pci *p = container_of(ref, struct nv_rs_pci, refs);
    48	    pci_clear_master(p->pdev);
    49	    if (p->bar2) pci_iounmap(p->pdev, p->bar2);
    50	    if (p->bar1) pci_iounmap(p->pdev, p->bar1);
    51	    pci_iounmap(p->pdev, p->bar0);
    52	    pci_release_region(p->pdev, 0);
    53	    pci_disable_device(p->pdev);
    54	    pci_dev_put(p->pdev);
    55	    kfree(p);
    56	}
    57	bool nv_rs_pci_get(struct nv_rs_pci *p)
    58	{
    59	    return p && kref_get_unless_zero(&p->refs);
    60	}
    61	void nv_rs_pci_put(struct nv_rs_pci *p)
    62	{
    63	    if (p) kref_put(&p->refs, nv_rs_pci_release);
    64	}
    65	struct device *nv_rs_pci_device(struct nv_rs_pci *p)
    66	{
    67	    return p ? &p->pdev->dev : NULL;
    68	}
    69	void *nv_rs_pci_pdev(struct nv_rs_pci *p)
    70	{
    71	    return p ? (void *)p->pdev : NULL;
    72	}
    73	bool nv_rs_pci_is_removed(struct nv_rs_pci *p)
   201	            }
   202	        }
   203	    }
   204	#endif
   205	    p = kzalloc(sizeof(*p), GFP_KERNEL);
   206	    if (!p) return -ENOMEM;
   207	    p->pdev = pci_dev_get(pdev);
   208	    error = pci_enable_device_mem(pdev);
   209	    if (error) goto fail_reference;
   210	    error = pci_request_region(pdev, 0, "nvidia_rs");
   211	    if (error) goto fail_enable;
   212	    p->length = pci_resource_len(pdev, 0);
   213	    p->bar0 = pci_iomap(pdev, 0, 0);
   214	    if (!p->bar0) { error = -ENOMEM; goto fail_region; }
   215	    /* Matches original probe's conservative initial addressability. A chip/HAL
   216	     * must request a proven wider mask before wider DMA addresses are used. */
   217	    error = dma_set_mask_and_coherent(&pdev->dev, DMA_BIT_MASK(32));
   218	    if (error) goto fail_mapping;
   219	    p->dma_bits = 32;
   220	    mutex_init(&p->access);
   221	    raw_spin_lock_init(&p->timer_irq);
   222	    raw_spin_lock_init(&p->fifo_irq);
   223	    raw_spin_lock_init(&p->fifo_context_irq);
   224	    raw_spin_lock_init(&p->pmu_mutex_irq);
   225	    raw_spin_lock_init(&p->pmu_dmem_irq);
   226	    kref_init(&p->refs);
   227	    *out = p;
   228	    return 0;
   229	fail_mapping:
   230	    pci_iounmap(pdev, p->bar0);
   231	fail_region:
   232	    pci_release_region(pdev, 0);
   233	fail_enable:
   234	    pci_disable_device(pdev);
   235	fail_reference:
  1632	/// The file identified by `owner` was released: its clients are freed.
  1633	///
  1634	/// # Safety
  1635	/// `node` was initialized; the caller holds the node mutex.
  1636	#[no_mangle]
  1637	pub unsafe extern "C" fn nv_rs_rmapi_close(node: *mut Node, owner: u64) -> i32 {
  1638	    if !valid(node) {
  1639	        return EINVAL;
  1640	    }
  1641	    if owner == CLOSE_SHUTDOWN_OWNER {
  1642	        #[cfg(not(nv_rs_edu_guest))]
  1643	        {
  1644	            crate::gsp_bringup::teardown_all_gsp_sessions();
  1645	            (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).clear_and_free();
  1646	            RMAPI_NODE_PTR = ptr::null_mut();
  1647	        }
  1648	        ptr::drop_in_place(node);
  1649	        return 0;
  1650	    }
  1651	    #[cfg(not(nv_rs_edu_guest))]
  1652	    {
  1653	        (&mut *node).close_full(&mut KernelOs, &mut *ptr::addr_of_mut!(LIVE_ENGINES), owner) as i32
  1654	    }
  1655	    #[cfg(nv_rs_edu_guest)]

exec
/bin/bash -lc "grep -nE 'fn map_rpc_result|NV_ERR_RESET_REQUIRED' src/nvidia/src/gpu/gsp_boot_r595.rs; grep -nE 'reset.required|RESET_REQUIRED|gpu.*reset|scratch' src/nvidia/src/gpu/gsp_boot_gb20x.rs | head -80; grep -nE 'fatal|recover' reports/blackwell-rtxpro6000-codex-reviews.md | head -35" in /mnt/6tb/nvdriver
 succeeded in 0ms:
563:/// `NV_ERR_GENERIC`, `NV_ERR_RESET_REQUIRED`.
565:pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
573:pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
623:        return Err(NV_ERR_RESET_REQUIRED);
653:        return Err(NV_ERR_RESET_REQUIRED);
763:                    return Err(NV_ERR_RESET_REQUIRED);
111:    pub fsp_boot_scratch: u32,
135:            fsp_boot_scratch: rd(gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202),
94:| D9 | State-monitor allocation should be non-fatal | **fixed**: failure → RMARGS (0, 0), as `kgspAllocRmStateMonitorBuffer` |
103:| E2 | A later open re-enables mastering before any check | **fixed**: `r595_recovery_required(gpu_id)` refuses (-EBUSY) before any allocation or master enable while memory is parked |
121:| F1 | Recovery lookup / park race across entry paths; `static mut` table unsynchronised | **fixed**: `R595BootClaim` (atomic) taken in `boot_gsp_rm` before the firmware request, with the recovery check, held until the boot returns; serialises all R595 boots and the parking table |
123:| F3 | DMA publication vs reset-required coupled | **partly fixed**: secure-boot timeout latches recovery (stock marks reset-required) while unpublished staging is freed; `cot_sent` stays conservative (set before the send) |
142:| G6 | Second secure-boot wait timeout not latched | **fixed**: `SecureBoot` diag stage latches recovery |
187:| I2 | Static-info wait drops fatal events | **fixed**: shared `issue_rpc_and_wait_r595` + `R595Rpc { sequence, fatal }`: `PMU_HALTED`/`FORCED_DRIVER_SHUTDOWN` set fatal and end the wait with RESET_REQUIRED; later RPCs (unload included) are refused without a send, the halt is still awaited |
205:`wait_reply_r595` (fatal events, final drain, stock result mapping). Tested with a 150 000-byte
215:Teardown (`teardown_r595`): unload RPC (none once fatal), clock-boost disable, then release on a
216:valid halt or park + recovery latch. Stage note 4 = live session.
228:| J11/J12 | Live event dispatch / recovery persistence; live host without monotonic clock | J12 **fixed**: `GspPciHost::now_us` (monotonic), so live R595 waits use wall-clock deadlines; R580 paths count polls and are unchanged. J11 **open** (level 9) |
229:| J13 | Cleanup failures lose the retry owner | **fixed (kernel; unexercised)**: `DmaBuffer::try_release` hands a buffer back on unmap/free failure; `release_r595` leaves failed buffers in their slots and reports it; every R595 release path goes through `retire_r595`, which parks the workspace + DMA context (recovery latched, note `dead0003`) if any buffer or `close_in_place` failed, and the attempt fails with -EIO. A failed BME clear on the park path is noted (`dead0004`); memory stays owned regardless. Audit passes gate on/off. No offline kernel fixture yet (the kernel crate has no host harness for this path) |
240:| K1 | Confirmed halt erased a reset requirement after `PMU_HALTED`/`FORCED_DRIVER_SHUTDOWN` (`rpc.fatal`) | **fixed**: boot and live teardown latch recovery when `rpc.fatal`, independent of buffer release |

exec
/bin/bash -lc "nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gpu.c | sed -n '6982,7025p'; nl -ba kernel-open/nvidia/pci_driver.c | sed -n '290,332p'; nl -ba kernel-open/nvidia/diagnostic.c | sed -n '233,257p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  6982	 *
  6983	 * @return                  NV_OK if successful
  6984	 */
  6985	NV_STATUS
  6986	gpuMarkDeviceForReset_IMPL
  6987	(
  6988	    OBJGPU *pGpu
  6989	)
  6990	{
  6991	    return _gpuSetResetRequiredState(pGpu, NV_TRUE);
  6992	}
  6993	
  6994	/**
  6995	 * @brief Interface which allows GPU to be unmarked for pending reset.
  6996	 *
  6997	 * This should be used only for debug or testing through
  6998	 * NV2080_CTRL_CMD_GPU_UNMARK_DEVICE_FOR_RESET and never called directly.
  6999	 *
  7000	 * @param[in] pGpu          OBJGPU pointer
  7001	 *
  7002	 * @return                  NV_OK if successful
  7003	 */
  7004	NV_STATUS
  7005	gpuUnmarkDeviceForReset_IMPL
  7006	(
  7007	    OBJGPU *pGpu
  7008	)
  7009	{
  7010	    return _gpuSetResetRequiredState(pGpu, NV_FALSE);
  7011	}
  7012	
  7013	/**
  7014	 * @brief Interface which returns if a GPU reset is needed.
  7015	 *
  7016	 * @param[in] pGpu                    OBJGPU pointer
  7017	 * @param[out] pbResetRequired        NvBool pointer indicating if the GPU needs a reset
  7018	 *
  7019	 * @return                            NV_OK if successful
  7020	 */
  7021	NV_STATUS
  7022	gpuIsDeviceMarkedForReset_IMPL
  7023	(
  7024	    OBJGPU *pGpu,
  7025	    NvBool *pbResetRequired
   290	    int decision, error;
   291	
   292	    if (!owner)
   293	        return 0;
   294	    gpu = nv_rs_gpu_owner_state(owner);
   295	    decision = nv_rs_gpu_pm_runtime_resume(gpu, &flags);
   296	    if (decision < 0)
   297	        return -EIO;
   298	    if (decision == 1) {
   299	        pci_set_power_state(pdev, PCI_D0);
   300	        pci_restore_state(pdev);
   301	        error = pci_enable_device_mem(pdev);
   302	        if (error)
   303	            return -EIO;
   304	        pci_set_master(pdev);
   305	        if (nv_rs_gpu_pm_verify_alive(gpu))
   306	            return -EIO;
   307	        if ((flags & NV_RS_PM_RESUME_RESTART_RUNTIME) && nv_rs_runtime_engines()) {
   308	            if (nv_rs_gpu_owner_runtime_start(owner))
   309	                return -EIO;
   310	        }
   311	    }
   312	    return 0;
   313	}
   314	
   315	static const struct dev_pm_ops nv_rs_pm_ops = {
   316	    .suspend         = nv_rs_pmops_suspend,
   317	    .resume          = nv_rs_pmops_resume,
   318	    .freeze          = nv_rs_pmops_freeze,
   319	    .thaw            = nv_rs_pmops_thaw,
   320	    .poweroff        = nv_rs_pmops_poweroff,
   321	    .restore         = nv_rs_pmops_restore,
   322	    .runtime_suspend = nv_rs_pmops_runtime_suspend,
   323	    .runtime_resume  = nv_rs_pmops_runtime_resume,
   324	};
   325	#endif /* CONFIG_PM */
   326	
   327	static const struct pci_device_id nv_rs_ids[] = {
   328	    { .vendor = 0x10de, .device = PCI_ANY_ID, .subvendor = PCI_ANY_ID,
   329	      .subdevice = PCI_ANY_ID, .class = PCI_BASE_CLASS_DISPLAY << 16,
   330	      .class_mask = 0xff0000 },
   331	    {0}
   332	};
   233	    pr_info("nvidia_rs: /dev/nvidia-rsctl protocol %u; GPU/CUDA unsupported\n", protocol_version);
   234	    return 0;
   235	fail_software_manager:
   236	    drain_software_manager();
   237	    nv_rs_event_workqueue_destroy();
   238	fail_queue:
   239	    nv_rs_file_cleanup_queue_destroy(&nv_rs_file_cleanup_queue);
   240	    kfree(nv_rs_device_state);
   241	    return status;
   242	}
   243	static void __exit nvidia_rs_exit(void)
   244	{
   245	    misc_deregister(&nv_rs_control);
   246	    nv_rs_pci_driver_unregister();
   247	    nv_rs_uvm_node_exit();
   248	    nv_rs_rmapi_node_exit();
   249	    nv_rs_event_workqueue_destroy();
   250	    /* No retained delayed item can coexist with module exit: each owns a pin.
   251	     * Join a last worker that has put its pin but has not returned yet. */
   252	    nv_rs_file_cleanup_queue_destroy(&nv_rs_file_cleanup_queue);
   253	    drain_software_manager();
   254	    kfree(nv_rs_device_state);
   255	}
   256	module_init(nvidia_rs_init);
   257	module_exit(nvidia_rs_exit);

exec
/bin/bash -lc 'f=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gpu.c; nl -ba "$f" | sed -n '"'6920,6983p;7022,7075p'; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '563,592p'; grep -nE 'fn gb20x_pre_boot_checks|fn gb20x_.*wpr|fn nv_rs_remove|void nv_rs_remove' src/nvidia/src/gpu/gsp_boot_gb20x.rs kernel-open/nvidia/pci_driver.c" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  6920	    const char         *isEnabledString;
  6921	
  6922	    // Get GR engine scheduler policy
  6923	    configSchedPolicy = gpuGetSchedulerPolicy(pGpu, RM_ENGINE_TYPE_GR(0));
  6924	    schedPolicyName   = gpuGetSchedulerPolicyName(pGpu, configSchedPolicy);
  6925	    isEnabledString   = _getEnabledString(configSchedPolicy != SCHED_POLICY_DEFAULT);
  6926	
  6927	    if ((RMCFG_FEATURE_PLATFORM_GSP && IS_VGPU_GSP_PLUGIN_OFFLOAD_ENABLED(pGpu)) || hypervisorIsVgxHyper())
  6928	    {
  6929	        portDbgPrintf("NVRM: GPU at %04x:%02x:%02x.0 has software scheduler %s with policy %s on GR\n",
  6930	                      domain, bus, device, isEnabledString, schedPolicyName);
  6931	    }
  6932	    else
  6933	    {
  6934	        // RM is not yet ready to print this message in release builds on baremetal.
  6935	        NV_PRINTF(LEVEL_INFO,
  6936	                  "GPU at %04x:%02x:%02x.0 has software scheduler %s with policy %s on GR\n",
  6937	                  domain, bus, device, isEnabledString, schedPolicyName);
  6938	    }
  6939	
  6940	    // SWRL is always enabled on GR engine on vGPU. Enabled SWRL Granular locking on vGPU.
  6941	    if ((RMCFG_FEATURE_PLATFORM_GSP && IS_VGPU_GSP_PLUGIN_OFFLOAD_ENABLED(pGpu)) || hypervisorIsVgxHyper())
  6942	    {
  6943	        pGpu->setProperty(pGpu, PDB_PROP_GPU_PVMRL_GRANULAR_LOCKING, NV_TRUE);
  6944	    }
  6945	}
  6946	
  6947	static NV_STATUS
  6948	_gpuSetResetRequiredState
  6949	(
  6950	    OBJGPU *pGpu,
  6951	    NvBool  newState
  6952	)
  6953	{
  6954	    NvBool      prevState;
  6955	    NV_STATUS   status;
  6956	
  6957	    status = gpuIsDeviceMarkedForReset(pGpu, &prevState);
  6958	    if (status != NV_OK)
  6959	    {
  6960	        goto _gpuSetResetRequiredState_exit;
  6961	    }
  6962	
  6963	    status = gpuSetResetScratchBit_HAL(pGpu, newState);
  6964	    if (status != NV_OK)
  6965	    {
  6966	        goto _gpuSetResetRequiredState_exit;
  6967	    }
  6968	
  6969	    if (prevState != newState)
  6970	    {
  6971	        status = gpuResetRequiredStateChanged_HAL(pGpu, newState);
  6972	    }
  6973	
  6974	_gpuSetResetRequiredState_exit:
  6975	    return status;
  6976	}
  6977	
  6978	/**
  6979	 * @brief Interface which allows GPU to be marked for pending reset.
  6980	 *
  6981	 * @param[in] pGpu          OBJGPU pointer
  6982	 *
  6983	 * @return                  NV_OK if successful
  7022	gpuIsDeviceMarkedForReset_IMPL
  7023	(
  7024	    OBJGPU *pGpu,
  7025	    NvBool *pbResetRequired
  7026	)
  7027	{
  7028	    return gpuGetResetScratchBit_HAL(pGpu, pbResetRequired);
  7029	}
  7030	
  7031	static NV_STATUS
  7032	_gpuSetDrainAndResetState
  7033	(
  7034	    OBJGPU *pGpu,
  7035	    NvBool  newState
  7036	)
  7037	{
  7038	    NvBool      prevState;
  7039	    NV_STATUS   status;
  7040	
  7041	    status = gpuIsDeviceMarkedForDrainAndReset(pGpu, &prevState);
  7042	    if (status != NV_OK)
  7043	    {
  7044	        goto _gpuSetDrainAndResetState_exit;
  7045	    }
  7046	
  7047	    status = gpuSetDrainAndResetScratchBit_HAL(pGpu, newState);
  7048	    if (status != NV_OK)
  7049	    {
  7050	        goto _gpuSetDrainAndResetState_exit;
  7051	    }
  7052	
  7053	    if (prevState != newState)
  7054	    {
  7055	        gpuRefreshRecoveryAction_HAL(pGpu, NV_FALSE);
  7056	    }
  7057	
  7058	_gpuSetDrainAndResetState_exit:
  7059	    return status;
  7060	}
  7061	
  7062	/*!
  7063	 * @brief Interface which allows GPU to be marked for pending drain and reset. This means,
  7064	 * applications should be drained from the GPU and the GPU reset to regain full operability.
  7065	 *
  7066	 * How is this state exposed:
  7067	 * - PMU SMBPBI mailbox will provide a query to expose this flag. So presumably a BMC queries
  7068	 *   this flag and resets GPU after all workload running on the GPU has completed.
  7069	 * - Ampere Error containment XID prints also exposes this state
  7070	 *
  7071	 * @param[in] pGpu  OBJGPU pointer
  7072	 *
  7073	 * @return NV_OK if successful
  7074	 */
  7075	NV_STATUS
   563	/// `NV_ERR_GENERIC`, `NV_ERR_RESET_REQUIRED`.
   564	pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xffff);
   565	pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
   566	/// `NV_VGPU_MSG_RESULT_RPC_API_CONTROL_NOT_SUPPORTED` and the VMIOP result range base
   567	/// (`DRF_BASE(NV_VGPU_MSG_RESULT__VMIOP)`).
   568	const RPC_API_CONTROL_NOT_SUPPORTED: u32 = 0xff10_0009;
   569	const VMIOP_RESULT_BASE: u32 = 0xff00_0000;
   570	
   571	/// `_issueRpcAndWait`'s reply mapping: success, the API-control "not supported" result
   572	/// as-is, NV status codes below the VMIOP range as-is, every VMIOP result as generic.
   573	pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
   574	    if r == 0 {
   575	        Ok(())
   576	    } else if r == RPC_API_CONTROL_NOT_SUPPORTED || r < VMIOP_RESULT_BASE {
   577	        Err(NvStatus(r))
   578	    } else {
   579	        Err(NV_ERR_GENERIC)
   580	    }
   581	}
   582	
   583	/// `_issueRpcAndWait`'s send mapping: an exhausted `BUSY_RETRY` becomes generic.
   584	pub fn map_send_error(e: NvStatus) -> NvStatus {
   585	    if e == super::gsp_msgq::status::BUSY_RETRY {
   586	        NV_ERR_GENERIC
   587	    } else {
   588	        e
   589	    }
   590	}
   591	
   592	/// Events after which stock sets `bFatalError` and sends no further RPC
src/nvidia/src/gpu/gsp_boot_gb20x.rs:324:pub fn gb20x_pre_boot_checks(
src/nvidia/src/gpu/gsp_boot_gb20x.rs:346:pub fn gb20x_check_wpr2_down(h: &mut impl SequencerHost) -> Result<(), NvStatus> {
kernel-open/nvidia/pci_driver.c:118:static void nv_rs_remove(struct pci_dev *pdev)

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && grep -RIn 'gpuSetResetScratchBit_' src/nvidia/src/kernel/gpu src/nvidia/generated/g_gpu_nvoc.* | head -35" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/kernel/gpu/arch/pascal/kern_gpu_gp100.c:313:gpuSetResetScratchBit_GP100
src/nvidia/src/kernel/gpu/gpu.c:6963:    status = gpuSetResetScratchBit_HAL(pGpu, newState);
src/nvidia/generated/g_gpu_nvoc.c:989:        pThis->__gpuSetResetScratchBit__ = &gpuSetResetScratchBit_395e98;
src/nvidia/generated/g_gpu_nvoc.c:995:            pThis->__gpuSetResetScratchBit__ = &gpuSetResetScratchBit_395e98;
src/nvidia/generated/g_gpu_nvoc.c:999:            pThis->__gpuSetResetScratchBit__ = &gpuSetResetScratchBit_GP100;
src/nvidia/generated/g_gpu_nvoc.h:997:    NV_STATUS (*__gpuSetResetScratchBit__)(struct OBJGPU * /*this*/, NvBool);  // halified (3 hals) body
src/nvidia/generated/g_gpu_nvoc.h:3460:#define gpuSetResetScratchBit_FNPTR(pGpu) pGpu->__gpuSetResetScratchBit__
src/nvidia/generated/g_gpu_nvoc.h:3461:#define gpuSetResetScratchBit(pGpu, bResetRequired) gpuSetResetScratchBit_DISPATCH(pGpu, bResetRequired)
src/nvidia/generated/g_gpu_nvoc.h:3462:#define gpuSetResetScratchBit_HAL(pGpu, bResetRequired) gpuSetResetScratchBit_DISPATCH(pGpu, bResetRequired)
src/nvidia/generated/g_gpu_nvoc.h:3855:static inline NV_STATUS gpuSetResetScratchBit_DISPATCH(struct OBJGPU *pGpu, NvBool bResetRequired) {
src/nvidia/generated/g_gpu_nvoc.h:3856:    return pGpu->__gpuSetResetScratchBit__(pGpu, bResetRequired);
src/nvidia/generated/g_gpu_nvoc.h:4372:NV_STATUS gpuSetResetScratchBit_GP100(struct OBJGPU *pGpu, NvBool bResetRequired);
src/nvidia/generated/g_gpu_nvoc.h:4933:static inline NV_STATUS gpuSetResetScratchBit_395e98(struct OBJGPU *pGpu, NvBool bResetRequired){

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '317,352p'; grep -RInE 'gpuIsDeviceMarkedForReset\\(' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu | head -25" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   317	pub const NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI: u32 = 0x0088_0000 + 0xa828;
   318	
   319	/// What `kgspInitRm` checks first: `kgspWaitForGfwBootOk_GH100` →
   320	/// `kfspWaitForSecureBoot_GB202` (the FB size register is only valid after GFW boot), and
   321	/// a production fuse: a debug-fused board (`kgspIsDebugModeEnabled_GB100`:
   322	/// `OPT_SECURE_GSP_DEBUG_DIS` = NO) needs the `_DBG` boot image and debug FMC signatures
   323	/// this tree does not carry. Read-only. Not reproduced: `tmrSetCurrentTime` after the wait.
   324	pub fn gb20x_pre_boot_checks(
   325	    h: &mut impl SequencerHost,
   326	    secure_boot_polls: u32,
   327	) -> Result<(), NvStatus> {
   328	    wait_secure_boot_gb202(h, secure_boot_polls)?;
   329	    // An unreadable fuse (all ones / PRI error) must not pass as "production".
   330	    let fuse = h.read32(NV_FUSE_OPT_SECURE_GSP_DEBUG_DIS)?;
   331	    if !super::gsp_boot_r595::valid_reg_read(fuse) || fuse & 1 == 0 {
   332	        return Err(NvStatus::NOT_SUPPORTED);
   333	    }
   334	    // `gpuIsCCEnabledInHw_GB100`: a board left in confidential-compute mode needs the CC
   335	    // signature, SPDM and the CC FMC image, none of which this driver provides.
   336	    let cc = h.read32(NV_PMC_ZB_SCRATCH_RESET_2_CC)?;
   337	    if !super::gsp_boot_r595::valid_reg_read(cc) || cc & 1 != 0 {
   338	        return Err(NvStatus::NOT_SUPPORTED);
   339	    }
   340	    Ok(())
   341	}
   342	
   343	/// `_kgspBootGspRm`'s "fail early if WPR2 is up" (`kgspIsWpr2Up_GB100`; GB202 has no
   344	/// `PREINITIALIZED_WPR_REGION`), run where stock runs it: after the clock-boost query and
   345	/// payload preparation, right before the WPR meta is populated. Read-only.
   346	pub fn gb20x_check_wpr2_down(h: &mut impl SequencerHost) -> Result<(), NvStatus> {
   347	    let v = h.read32(NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI)?;
   348	    // A dead bus or PRI error is not a WPR2 address; refuse it too.
   349	    if !super::gsp_boot_r595::valid_reg_read(v) || (v >> 4) != 0 {
   350	        return Err(INVALID_STATE);
   351	    }
   352	    Ok(())
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/rc/kernel_rc_callback.c:355:        status = gpuIsDeviceMarkedForReset(pGpu, &bResetRequired);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gpu.c:6957:    status = gpuIsDeviceMarkedForReset(pGpu, &prevState);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gpu.c:7216:        rmStatus = gpuIsDeviceMarkedForReset(pGpu, &bResetRequired);

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && nl -ba src/nvidia/generated/g_gpu_nvoc.c | sed -n '984,1006p' && nl -ba src/nvidia/src/kernel/gpu/arch/pascal/kern_gpu_gp100.c | sed -n '302,362p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   984	    }
   985	
   986	    // gpuSetResetScratchBit -- halified (3 hals) body
   987	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
   988	    {
   989	        pThis->__gpuSetResetScratchBit__ = &gpuSetResetScratchBit_395e98;
   990	    }
   991	    else
   992	    {
   993	        if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
   994	        {
   995	            pThis->__gpuSetResetScratchBit__ = &gpuSetResetScratchBit_395e98;
   996	        }
   997	        else
   998	        {
   999	            pThis->__gpuSetResetScratchBit__ = &gpuSetResetScratchBit_GP100;
  1000	        }
  1001	    }
  1002	
  1003	    // gpuGetResetScratchBit -- halified (3 hals) body
  1004	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
  1005	    {
  1006	        pThis->__gpuGetResetScratchBit__ = &gpuGetResetScratchBit_395e98;
   302	/*!
   303	 * @brief A bit is reserved in scratch 30 to indicate GPU Reset is pending.
   304	 * This is useful for CSPs monitoring whether a GPU needs to be reset through out of band.
   305	 * This function sets the bit to the requested value, indicating that a reset is pending or clearing the status.
   306	 *
   307	 * @param[in] pGpu              OBJGPU pointer
   308	 * @param[in] bResetRequired    The value to set
   309	 *
   310	 * @returns NV_OK if successful
   311	 */
   312	NV_STATUS
   313	gpuSetResetScratchBit_GP100
   314	(
   315	    OBJGPU *pGpu,
   316	    NvBool  bResetRequired
   317	)
   318	{
   319	    NvU32 scratchRegVal = gpuReadPBusScratch_HAL(pGpu, NV_PBUS_SW_RESET_BITS_SCRATCH_REG);
   320	
   321	    scratchRegVal = bResetRequired ?
   322	                    FLD_SET_DRF(_PBUS, _SW_SCRATCH30, _GPU_RESET_REQUIRED, _ON, scratchRegVal) :
   323	                    FLD_SET_DRF(_PBUS, _SW_SCRATCH30, _GPU_RESET_REQUIRED, _OFF, scratchRegVal);
   324	
   325	    gpuWritePBusScratch_HAL(pGpu, NV_PBUS_SW_RESET_BITS_SCRATCH_REG, scratchRegVal);
   326	
   327	    return NV_OK;
   328	}
   329	
   330	/*!
   331	 * @brief A bit is reserved in scratch 30 to indicate GPU Reset is pending.
   332	 * This is useful for CSPs monitoring whether a GPU needs to be reset through out of band.
   333	 * This function reads the value of the bit.
   334	 *
   335	 * @param[in]  pGpu             OBJGPU pointer
   336	 * @param[out] pbResetRequired  The value of the scratch bit
   337	 *
   338	 * @returns NV_OK if successful
   339	 */
   340	NV_STATUS
   341	gpuGetResetScratchBit_GP100
   342	(
   343	    OBJGPU *pGpu,
   344	    NvBool *pbResetRequired
   345	)
   346	{
   347	    NvU32 scratchRegVal = gpuReadPBusScratch_HAL(pGpu, NV_PBUS_SW_RESET_BITS_SCRATCH_REG);
   348	
   349	    *pbResetRequired = FLD_TEST_DRF(_PBUS, _SW_SCRATCH30, _GPU_RESET_REQUIRED, _ON, scratchRegVal);
   350	    return NV_OK;
   351	}

codex
Static review. Both the [R595 boot gate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2316) and the [live-session gate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2322) are disabled. The paths below were traced in source. No files were changed and no GPU was accessed.

| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **K1 can miss a reset within one module load.** A fatal event before `INIT_DONE` is counted as `other_events`, then post-init starts with `fatal = false`. A matching RPC reply carrying `NV_ERR_RESET_REQUIRED` also returns an error without setting `fatal`. If halt and retirement succeed, neither path leaves an admission block. | [Boot event fallback](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:443), [fresh RPC state](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2683), [matching reply](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:758), [latch predicate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2740) | Carry recovery state from the init wait onward. Preserve an explicit reset-required result before errno conversion. Match stock’s [boot-context lock rule](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1431) and [post-drain health check](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1884). |
| High | **K1’s latch lasts only until module unload.** After forced shutdown, confirmed halt, and successful retirement, a module reload starts with an empty recovery table. Another boot can pass admission without a verified reset. Stock 595 records forced shutdown in a device scratch bit. | [Recovery table](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1712), [admission](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1754), [stock forced shutdown](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1740), [stock scratch write](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/arch/pascal/kern_gpu_gp100.c:325) | Implement the stock reset marker for GB202 and consult it at admission. Keep host cleanup state separate. |
| High, live gate | **K3 permits boot-path overflow once live teardown is enabled.** The claim serializes boots. A live teardown can take the last free slot after a boot checks capacity and before that boot parks. The overflow branch loses both owner handles. Overlapping scans and writes also race on `static mut`. With probe boots alone, each admitted boot can park at most once, so the check suffices. | [Capacity check](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2513), [unclaimed teardown](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1817), [live park](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1458), [overflow](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1791) | Reserve a specific slot under a shared registry lock before allocating DMA. Transfer that reservation to any live session through teardown. |
| High, live gate | **Session reuse bypasses K1/K6 admission.** A live RPC can set the session’s fatal flag, yet another level-9 open returns `Ok(())` before checking recovery. Teardown also parks before clearing `active`. This path reports a usable session without starting a second boot. | [Live RPC state](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:963), [park then deactivate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1458), [early success](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2886), [later recovery check](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2901) | Latch fatal state when observed. Under the same lock, allow reuse only for a healthy session and withdraw it before teardown. |
| Medium | **K2 fixes retirement precedence, but two adjacent paths still lose the primary errno.** Failed retirement preserves `res`. An unconfirmed halt always returns `-EIO`, even for `-ETIMEDOUT`. If post-init and unload both fail, the unload error wins before `res` is formed. Stock preserves the post-init failure and gives the unload RPC error precedence over halt failure. | [Post-init ordering](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2743), [retirement](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2792), [park return](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2803), [stock init](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5060), [stock unload](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5192) | Always perform unload and containment. Return the first failed operation’s errno and record secondary failures in the unload note. |
| Medium | **K6 blocks the correct GPU while its slot is held, but four cleanup-only parks block every R595 GPU.** There is no reclaim path. The fifth GPU receives `-EBUSY` even if all four parked devices had confirmed halt. This is capacity exhaustion without recovery-table overflow. | [Four slots](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1698), [exact GPU lookup](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1765), [cleanup-only park](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2211), [global capacity check](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2513) | Retry host cleanup for cleanup-only slots and release each reservation once its DMA context closes. |
| Verified in source | **K5 preserves retry state.** Failed unmap leaves the descriptor mapped. Successful unmap followed by failed free restores it with `unmapped = true`, so retry goes straight to free. I found no R580 release-order or errno change from these round-12 fixes. | [Initial state](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:376), [release transition](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:386), [slot restoration](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:405), [C release contract](/mnt/6tb/nvdriver/kernel-open/nvidia/dma_adapter.c:252) | No code change identified for K5. |
tokens used
87,231
Static review. Both the [R595 boot gate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2316) and the [live-session gate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2322) are disabled. The paths below were traced in source. No files were changed and no GPU was accessed.

| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **K1 can miss a reset within one module load.** A fatal event before `INIT_DONE` is counted as `other_events`, then post-init starts with `fatal = false`. A matching RPC reply carrying `NV_ERR_RESET_REQUIRED` also returns an error without setting `fatal`. If halt and retirement succeed, neither path leaves an admission block. | [Boot event fallback](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:443), [fresh RPC state](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2683), [matching reply](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:758), [latch predicate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2740) | Carry recovery state from the init wait onward. Preserve an explicit reset-required result before errno conversion. Match stock’s [boot-context lock rule](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1431) and [post-drain health check](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1884). |
| High | **K1’s latch lasts only until module unload.** After forced shutdown, confirmed halt, and successful retirement, a module reload starts with an empty recovery table. Another boot can pass admission without a verified reset. Stock 595 records forced shutdown in a device scratch bit. | [Recovery table](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1712), [admission](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1754), [stock forced shutdown](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1740), [stock scratch write](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/arch/pascal/kern_gpu_gp100.c:325) | Implement the stock reset marker for GB202 and consult it at admission. Keep host cleanup state separate. |
| High, live gate | **K3 permits boot-path overflow once live teardown is enabled.** The claim serializes boots. A live teardown can take the last free slot after a boot checks capacity and before that boot parks. The overflow branch loses both owner handles. Overlapping scans and writes also race on `static mut`. With probe boots alone, each admitted boot can park at most once, so the check suffices. | [Capacity check](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2513), [unclaimed teardown](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1817), [live park](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1458), [overflow](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1791) | Reserve a specific slot under a shared registry lock before allocating DMA. Transfer that reservation to any live session through teardown. |
| High, live gate | **Session reuse bypasses K1/K6 admission.** A live RPC can set the session’s fatal flag, yet another level-9 open returns `Ok(())` before checking recovery. Teardown also parks before clearing `active`. This path reports a usable session without starting a second boot. | [Live RPC state](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:963), [park then deactivate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1458), [early success](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2886), [later recovery check](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2901) | Latch fatal state when observed. Under the same lock, allow reuse only for a healthy session and withdraw it before teardown. |
| Medium | **K2 fixes retirement precedence, but two adjacent paths still lose the primary errno.** Failed retirement preserves `res`. An unconfirmed halt always returns `-EIO`, even for `-ETIMEDOUT`. If post-init and unload both fail, the unload error wins before `res` is formed. Stock preserves the post-init failure and gives the unload RPC error precedence over halt failure. | [Post-init ordering](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2743), [retirement](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2792), [park return](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2803), [stock init](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5060), [stock unload](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5192) | Always perform unload and containment. Return the first failed operation’s errno and record secondary failures in the unload note. |
| Medium | **K6 blocks the correct GPU while its slot is held, but four cleanup-only parks block every R595 GPU.** There is no reclaim path. The fifth GPU receives `-EBUSY` even if all four parked devices had confirmed halt. This is capacity exhaustion without recovery-table overflow. | [Four slots](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1698), [exact GPU lookup](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1765), [cleanup-only park](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2211), [global capacity check](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2513) | Retry host cleanup for cleanup-only slots and release each reservation once its DMA context closes. |
| Verified in source | **K5 preserves retry state.** Failed unmap leaves the descriptor mapped. Successful unmap followed by failed free restores it with `unmapped = true`, so retry goes straight to free. I found no R580 release-order or errno change from these round-12 fixes. | [Initial state](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:376), [release transition](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:386), [slot restoration](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:405), [C release contract](/mnt/6tb/nvdriver/kernel-open/nvidia/dma_adapter.c:252) | No code change identified for K5. |
