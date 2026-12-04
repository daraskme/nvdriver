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
session id: 01a23fa1-4539-7200-871a-6eb50f6590a0
--------
user
Adversarial review, round 46: GB202 R595 live-session lifecycle (level 9), against Codex round 10 J1-J4 and J2 (reports/codex-review-r595-round10.md). Changes: (J1) kernel-open/nvidia/rmapi_node.c exports nv_rs_rmapi_session_lock/unlock (nv_rs_rmapi_lock); src/nvidia/kernel/gsp_bringup.rs SessionPublishGuard wraps both install sites (install_r595_session sets active last; R580 pool.install) and teardown in run_gsp_live_session; (J3/J4) src/nvidia/kernel/adapter_start.rs: after a successful level>=9 GSP boot the first-open thread calls run_gsp_live_session, which takes the RM API lock, parks in nv_rs_runtime_park_wait (kernel-open/nvidia/gpu_owner.c) until a stop request (last close / PCI removal / suspend via nv_rs_gpu_owner_runtime_stop), then tears the session down under nv_rs_rmapi_lock and drops the RM API lock; (J2) teardown_r595 clears the R595 link before taking the DMA context, and forward_escape no longer borrows session.dma for R595 sessions. R595_LIVE_SESSION_ENABLED stays false. Check: lock ordering and deadlocks (rm_api vs nv_rs_rmapi_lock across ioctl, open, release, removal, suspend/resume, modeset/UVM FFI), whether the runtime worker now reports success, whether every stop path reaches teardown, races between teardown and forwarding, and anything that breaks the R580 or GV100 paths. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: J1-J4 CLOSED or OPEN.
codex
I’ll trace the lock and stop paths against the round 10 findings, including the R580 and GV100 branches. I’ll keep the review read-only.
exec
/bin/bash -lc "rg -n 'nv_rs_rmapi_(session_|lock)|run_gsp_live_session|SessionPublishGuard|teardown_r595|forward_escape|runtime_park_wait|gpu_owner_runtime_stop|install_r595_session'" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc 'cat reports/codex-review-r595-round10.md' in /mnt/6tb/nvdriver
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

exec
/bin/bash -lc 'git status --short --branch' in /mnt/6tb/nvdriver
 succeeded in 0ms:
## gb202-r595-bringup
 M kernel-open/nvidia/rmapi_node.c
 M reports/kernel-module-codegen-validation.json
 M src/nvidia/kernel/adapter_start.rs
 M src/nvidia/kernel/gsp_bringup.rs
?? ATTEMPT2_RESULT.md
?? ATTEMPT3_APPROVED.md
?? ATTEMPT4_APPROVED.md
?? ORACLE_RUN_APPROVED.md
?? reports/codex-review-r595-round46.md
?? run-attempt.sh
?? run-oracle.sh

exec
/bin/bash -lc "grep -nE 'rm_api|rmapi_lock|first_open|runtime_(start|stop|park)|mutex_|release\\(|open\\(' kernel-open/nvidia/{gpu_owner,rmapi_node}.c" in /mnt/6tb/nvdriver
 succeeded in 0ms:
kernel-open/nvidia/gpu_owner.c:33:    struct completion runtime_stop;
kernel-open/nvidia/gpu_owner.c:34:    struct completion runtime_stopped;
kernel-open/nvidia/gpu_owner.c:38:    bool runtime_started;
kernel-open/nvidia/gpu_owner.c:39:    bool runtime_parked;
kernel-open/nvidia/gpu_owner.c:40:    bool runtime_stop_req;
kernel-open/nvidia/gpu_owner.c:49:static DEFINE_MUTEX(rm_api);
kernel-open/nvidia/gpu_owner.c:176:    int err = nv_rs_gpu_first_open(&owner->key);
kernel-open/nvidia/gpu_owner.c:178:    if (!owner->runtime_parked) {
kernel-open/nvidia/gpu_owner.c:182:    mutex_lock(&runtime_owner_lock);
kernel-open/nvidia/gpu_owner.c:189:    mutex_unlock(&runtime_owner_lock);
kernel-open/nvidia/gpu_owner.c:190:    complete(&owner->runtime_stopped);
kernel-open/nvidia/gpu_owner.c:198:    mutex_lock(&runtime_owner_lock);
kernel-open/nvidia/gpu_owner.c:205:    mutex_unlock(&runtime_owner_lock);
kernel-open/nvidia/gpu_owner.c:209:int nv_rs_runtime_park_wait(struct nv_rs_pci *pci)
kernel-open/nvidia/gpu_owner.c:214:    if (!owner->runtime_parked) {
kernel-open/nvidia/gpu_owner.c:215:        owner->runtime_parked = true;
kernel-open/nvidia/gpu_owner.c:219:        nv_rs_rm_api_unlock();
kernel-open/nvidia/gpu_owner.c:223:                       READ_ONCE(owner->runtime_stop_req) ||
kernel-open/nvidia/gpu_owner.c:227:    if (READ_ONCE(owner->runtime_gr_reset_req) && !READ_ONCE(owner->runtime_stop_req)) {
kernel-open/nvidia/gpu_owner.c:231:    if (READ_ONCE(owner->runtime_hshub_req) && !READ_ONCE(owner->runtime_stop_req)) {
kernel-open/nvidia/gpu_owner.c:235:    if (!READ_ONCE(owner->runtime_stop_req))
kernel-open/nvidia/gpu_owner.c:237:    nv_rs_rm_api_lock();
kernel-open/nvidia/gpu_owner.c:241:void nv_rs_runtime_park(struct nv_rs_pci *pci)
kernel-open/nvidia/gpu_owner.c:244:    while ((ev = nv_rs_runtime_park_wait(pci)) != 0) {
kernel-open/nvidia/gpu_owner.c:276:    if (!owner || !owner->runtime_parked || READ_ONCE(owner->runtime_stop_req))
kernel-open/nvidia/gpu_owner.c:305:    if (!owner || !owner->runtime_parked || READ_ONCE(owner->runtime_stop_req))
kernel-open/nvidia/gpu_owner.c:317:int nv_rs_gpu_owner_runtime_start(struct nv_rs_gpu_owner *owner)
kernel-open/nvidia/gpu_owner.c:323:    mutex_lock(&owner->runtime_lock);
kernel-open/nvidia/gpu_owner.c:324:    if (owner->runtime_started) {
kernel-open/nvidia/gpu_owner.c:326:        mutex_unlock(&owner->runtime_lock);
kernel-open/nvidia/gpu_owner.c:330:    init_completion(&owner->runtime_stop);
kernel-open/nvidia/gpu_owner.c:331:    init_completion(&owner->runtime_stopped);
kernel-open/nvidia/gpu_owner.c:335:    owner->runtime_parked = false;
kernel-open/nvidia/gpu_owner.c:336:    owner->runtime_stop_req = false;
kernel-open/nvidia/gpu_owner.c:340:    mutex_lock(&runtime_owner_lock);
kernel-open/nvidia/gpu_owner.c:350:        mutex_unlock(&runtime_owner_lock);
kernel-open/nvidia/gpu_owner.c:351:        mutex_unlock(&owner->runtime_lock);
kernel-open/nvidia/gpu_owner.c:355:    mutex_unlock(&runtime_owner_lock);
kernel-open/nvidia/gpu_owner.c:358:        mutex_lock(&runtime_owner_lock);
kernel-open/nvidia/gpu_owner.c:361:        mutex_unlock(&runtime_owner_lock);
kernel-open/nvidia/gpu_owner.c:363:        mutex_unlock(&owner->runtime_lock);
kernel-open/nvidia/gpu_owner.c:369:        wait_for_completion(&owner->runtime_stopped);
kernel-open/nvidia/gpu_owner.c:371:        owner->runtime_started = true;
kernel-open/nvidia/gpu_owner.c:373:    mutex_unlock(&owner->runtime_lock);
kernel-open/nvidia/gpu_owner.c:377:void nv_rs_gpu_owner_runtime_stop(struct nv_rs_gpu_owner *owner)
kernel-open/nvidia/gpu_owner.c:381:    mutex_lock(&owner->runtime_lock);
kernel-open/nvidia/gpu_owner.c:382:    if (owner->runtime_started) {
kernel-open/nvidia/gpu_owner.c:383:        WRITE_ONCE(owner->runtime_stop_req, true);
kernel-open/nvidia/gpu_owner.c:385:        complete(&owner->runtime_stop);
kernel-open/nvidia/gpu_owner.c:386:        wait_for_completion(&owner->runtime_stopped);
kernel-open/nvidia/gpu_owner.c:387:        owner->runtime_started = false;
kernel-open/nvidia/gpu_owner.c:388:        owner->runtime_parked = false;
kernel-open/nvidia/gpu_owner.c:390:    mutex_unlock(&owner->runtime_lock);
kernel-open/nvidia/gpu_owner.c:432:void nv_rs_firmware_release(void *handle)
kernel-open/nvidia/gpu_owner.c:436:void nv_rs_rm_api_lock(void) { mutex_lock(&rm_api); }
kernel-open/nvidia/gpu_owner.c:437:void nv_rs_rm_api_unlock(void) { mutex_unlock(&rm_api); }
kernel-open/nvidia/gpu_owner.c:454:    mutex_lock(&owner->operation);
kernel-open/nvidia/gpu_owner.c:467:    mutex_unlock(&owner->operation);
kernel-open/nvidia/gpu_owner.c:526:    mutex_init(&owner->operation);
kernel-open/nvidia/gpu_owner.c:527:    mutex_init(&owner->runtime_lock);
kernel-open/nvidia/gpu_owner.c:568:    return nv_rs_gpu_first_open(&owner->key);
kernel-open/nvidia/gpu_owner.c:577:int nv_rs_gpu_owner_register_open(struct nv_rs_gpu_owner *owner)
kernel-open/nvidia/rmapi_node.c:63:extern int nv_rs_rmapi_gpu_open(void *node, u32 minor);
kernel-open/nvidia/rmapi_node.c:72:extern int nv_rs_rmapi_gpu_release(void *node, u32 minor);
kernel-open/nvidia/rmapi_node.c:85:static DEFINE_MUTEX(nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:110:     * once under nv_rs_rmapi_lock and published through `valid`; it then stays for the
kernel-open/nvidia/rmapi_node.c:143:/* Indexed by the minor number the Rust table gave the GPU; guarded by nv_rs_rmapi_lock. */
kernel-open/nvidia/rmapi_node.c:163: * nv_rs_rmapi_lock, from an ioctl or a release of one of this driver's RM API nodes; none
kernel-open/nvidia/rmapi_node.c:388:    mutex_lock(&nv_rs_sysmem_pool_lock);
kernel-open/nvidia/rmapi_node.c:394:    mutex_unlock(&nv_rs_sysmem_pool_lock);
kernel-open/nvidia/rmapi_node.c:402:    mutex_lock(&nv_rs_sysmem_pool_lock);
kernel-open/nvidia/rmapi_node.c:405:    mutex_unlock(&nv_rs_sysmem_pool_lock);
kernel-open/nvidia/rmapi_node.c:410: * Runs outside nv_rs_rmapi_lock in a sleepable context.
kernel-open/nvidia/rmapi_node.c:417:    mutex_lock(&nv_rs_sysmem_pool_lock);
kernel-open/nvidia/rmapi_node.c:423:    mutex_unlock(&nv_rs_sysmem_pool_lock);
kernel-open/nvidia/rmapi_node.c:432: * Called on both control-fd and per-GPU device-fd close after nv_rs_rmapi_lock
kernel-open/nvidia/rmapi_node.c:451: * forward through it: the session pool is read under nv_rs_rmapi_lock. Taken by the GPU's
kernel-open/nvidia/rmapi_node.c:453: * never take the RM API lock, so the order is rm_api -> nv_rs_rmapi_lock. */
kernel-open/nvidia/rmapi_node.c:456:void nv_rs_rmapi_session_lock(void) { mutex_lock(&nv_rs_rmapi_lock); }
kernel-open/nvidia/rmapi_node.c:457:void nv_rs_rmapi_session_unlock(void) { mutex_unlock(&nv_rs_rmapi_lock); }
kernel-open/nvidia/rmapi_node.c:584:    mutex_lock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:600:    mutex_unlock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:697:    mutex_lock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:699:    mutex_unlock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:707:    mutex_lock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:711:    mutex_unlock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:757:    mutex_lock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:759:    mutex_unlock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:768:    mutex_lock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:772:    mutex_unlock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:825:    mutex_lock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:831:    mutex_unlock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:850:    mutex_lock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:853:        mutex_unlock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:860:        mutex_unlock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:864:        mutex_unlock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:879:            mutex_unlock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:899:    mutex_unlock(&nv_rs_rmapi_alloc_lock);
kernel-open/nvidia/rmapi_node.c:930: * here; fput of a user task defers the final release, which takes nv_rs_rmapi_lock. */
kernel-open/nvidia/rmapi_node.c:951:        smp_store_release(&context->mapping.valid, 1);
kernel-open/nvidia/rmapi_node.c:990:            smp_store_release(&context->mapping.valid, 1);
kernel-open/nvidia/rmapi_node.c:1036:            smp_store_release(&context->mapping.valid, 1);
kernel-open/nvidia/rmapi_node.c:1053: * Caller holds nv_rs_rmapi_lock, preventing concurrent release of that owner. */
kernel-open/nvidia/rmapi_node.c:1071:static int nv_rs_rmapi_open(struct inode *inode, struct file *file)
kernel-open/nvidia/rmapi_node.c:1077:    return nonseekable_open(inode, file);
kernel-open/nvidia/rmapi_node.c:1085: * holds nv_rs_rmapi_lock, which also keeps the GPU from being removed meanwhile. */
kernel-open/nvidia/rmapi_node.c:1115:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1118:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1120:        result = nv_rs_gpu_owner_runtime_start(owner);
kernel-open/nvidia/rmapi_node.c:1126:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1127:    result = node->live ? nv_rs_rmapi_gpu_open(nv_rs_rmapi_state, gpu) : -ENODEV;
kernel-open/nvidia/rmapi_node.c:1131:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1137:    return nonseekable_open(inode, file);
kernel-open/nvidia/rmapi_node.c:1140:static int nv_rs_rmapi_release(struct inode *inode, struct file *file)
kernel-open/nvidia/rmapi_node.c:1144:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1148:        nv_rs_rmapi_gpu_release(nv_rs_rmapi_state, context->gpu);
kernel-open/nvidia/rmapi_node.c:1152:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1157:     * and per-GPU device-fd closes run through here), outside nv_rs_rmapi_lock. */
kernel-open/nvidia/rmapi_node.c:1183: * nv_rs_rmapi_lock held. */
kernel-open/nvidia/rmapi_node.c:1208:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1216:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1231:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1237:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1254:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1258:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1291:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1305:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1371:    if (mutex_lock_interruptible(&nv_rs_rmapi_lock)) {
kernel-open/nvidia/rmapi_node.c:1387:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1420:    if (mutex_lock_interruptible(&nv_rs_rmapi_lock)) {
kernel-open/nvidia/rmapi_node.c:1443:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1574: * Caller must hold `nv_rs_rmapi_lock` so the file context stays alive. */
kernel-open/nvidia/rmapi_node.c:1636:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1642:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1653:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1671:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1674:        mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1677:        mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1707:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1718:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1727:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1739:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1754:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1776:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1778:        nv_rs_gpu_owner_runtime_stop(owner);
kernel-open/nvidia/rmapi_node.c:1793:        release(cookie);
kernel-open/nvidia/rmapi_node.c:1807:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1813:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1817:        result = nv_rs_gpu_owner_runtime_start(owner);
kernel-open/nvidia/rmapi_node.c:1821:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1823:    result = node->live ? nv_rs_rmapi_gpu_open(nv_rs_rmapi_state, (u32)minor) : -ENODEV;
kernel-open/nvidia/rmapi_node.c:1826:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1839:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1842:        nv_rs_rmapi_gpu_release(nv_rs_rmapi_state, (u32)minor);
kernel-open/nvidia/rmapi_node.c:1843:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1858:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1860:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1924:                    nv_rs_rmapi_gpu_nodes[gpu].release(nv_rs_rmapi_gpu_nodes[gpu].cookie);

exec
/bin/bash -lc 'git diff -- kernel-open/nvidia/rmapi_node.c src/nvidia/kernel/adapter_start.rs src/nvidia/kernel/gsp_bringup.rs' in /mnt/6tb/nvdriver
 succeeded in 0ms:
diff --git a/kernel-open/nvidia/rmapi_node.c b/kernel-open/nvidia/rmapi_node.c
index b757416..7bf0a26 100644
--- a/kernel-open/nvidia/rmapi_node.c
+++ b/kernel-open/nvidia/rmapi_node.c
@@ -447,6 +447,14 @@ static void nv_rs_rmapi_trim_page_pools_on_client_close(void)
 
 void *nv_rs_rmapi_kvzalloc(size_t size);
 void nv_rs_rmapi_kvfree(void *ptr);
+/* Serializes a live GSP-RM session's publication and withdrawal with the ioctls that
+ * forward through it: the session pool is read under nv_rs_rmapi_lock. Taken by the GPU's
+ * runtime first-open thread, which never holds it while waiting for anything; ioctl paths
+ * never take the RM API lock, so the order is rm_api -> nv_rs_rmapi_lock. */
+void nv_rs_rmapi_session_lock(void);
+void nv_rs_rmapi_session_unlock(void);
+void nv_rs_rmapi_session_lock(void) { mutex_lock(&nv_rs_rmapi_lock); }
+void nv_rs_rmapi_session_unlock(void) { mutex_unlock(&nv_rs_rmapi_lock); }
 
 void *nv_rs_rmapi_kvzalloc(size_t size)
 {
diff --git a/src/nvidia/kernel/adapter_start.rs b/src/nvidia/kernel/adapter_start.rs
index c827741..4f8d434 100644
--- a/src/nvidia/kernel/adapter_start.rs
+++ b/src/nvidia/kernel/adapter_start.rs
@@ -1728,7 +1728,12 @@ pub unsafe extern "C" fn nv_rs_gpu_first_open(key: *const gpu_registry::Key) ->
                 } else {
                     unsafe { nv_rs_bringup_level() }
                 };
-                return crate::gsp_bringup::boot_gsp_rm(&lease, boot_id, level);
+                let booted = crate::gsp_bringup::boot_gsp_rm(&lease, boot_id, level);
+                // A kept live session parks this thread until the runtime owner stops it.
+                if booted.is_ok() && level >= 9 {
+                    crate::gsp_bringup::run_gsp_live_session(lease.pci_token());
+                }
+                return booted;
             }
             if let Some(legacy_profile) =
                 nv_rs_core::gpu::legacy_hal::chip::profile_for_pmc_boot(boot.boot0, boot.boot42)
diff --git a/src/nvidia/kernel/gsp_bringup.rs b/src/nvidia/kernel/gsp_bringup.rs
index 2b8a839..ec9d2d5 100644
--- a/src/nvidia/kernel/gsp_bringup.rs
+++ b/src/nvidia/kernel/gsp_bringup.rs
@@ -42,7 +42,7 @@ use nv_rs_core::{
             RM_CONTROL_HEADER_BYTES, RPC_HEADER_BYTES, UNLOADING_GUEST_DRIVER_V1_BYTES,
         },
         gsp_boot_args::{log_regions, LibosVersion, LIBOS_INIT_ARGS_BYTES},
-        gsp_boot_r595::{execute_gsp_boot_r595, R595BootDma},
+        gsp_boot_r595::R595BootDma,
         gsp_msgq::{GspRpcQueue, QueueMem, ELEMENT_BUF_BYTES},
         gsp_queues::SharedQueueLayout,
         gsp_sequencer::SequencerHost,
@@ -1399,7 +1399,10 @@ impl LiveGspSession {
     /// recovery latched), exactly as the boot path decides.
     #[inline(never)]
     fn teardown_r595(&mut self) {
+        // Withdraw the link before the DMA context it points into moves out of the slot
+        // (Codex round 10, J2): from here only the local `dma` is used.
         let link = self.engine.r595;
+        self.engine.r595 = R595Link::NONE;
         let ws = self.workspace;
         let Some(mut dma) = self.dma.take() else {
             return;
@@ -1822,11 +1825,43 @@ pub fn any_active_session() -> bool {
 #[inline(never)]
 pub fn teardown_gsp_rm(gpu_id: u32) {
     let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
+    // Callers that may run beside ioctl forwarding take `SessionPublishGuard` first
+    // (`run_gsp_live_session`); the GV100 deactivate path keeps its existing contract.
     if let Some(session) = pool.by_gpu_mut(gpu_id) {
         session.teardown();
     }
 }
 
+/// Keeps a live GSP-RM session (`bringup=9` / `runtime_engines=1`) for as long as the GPU's
+/// runtime owner runs (Codex round 10, J3/J4): the first-open thread parks the way the GV100
+/// runtime does, so the opening file succeeds instead of reading `-EIO`; a stop request (last
+/// close, PCI removal, suspend) wakes it, and the session is withdrawn and torn down under
+/// the forwarding lock. Returns when the session is gone.
+pub fn run_gsp_live_session(pci: *mut c_void) {
+    extern "C" {
+        fn nv_rs_runtime_park_wait(pci: *mut c_void) -> i32;
+        fn nv_rs_rm_api_lock();
+        fn nv_rs_rm_api_unlock();
+    }
+    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
+    if !has_active_session(gpu_id) {
+        return;
+    }
+    // `nv_rs_runtime_park_wait` expects the RM API lock held: it drops it on the first park
+    // (so other GPUs can initialize) and takes it back when stop is requested. Without a
+    // runtime owner it returns 0 at once and leaves the lock alone.
+    unsafe { nv_rs_rm_api_lock() };
+    // 0: stop requested (lock re-acquired); 1/3: GV100 GR reset / HSHUB requests, which
+    // have no GSP meaning here; 2: tick.
+    while unsafe { nv_rs_runtime_park_wait(pci) } != 0 {}
+    {
+        // Lock order rm_api -> nv_rs_rmapi_lock, as everywhere else.
+        let _publish = SessionPublishGuard::acquire();
+        teardown_gsp_rm(gpu_id);
+    }
+    unsafe { nv_rs_rm_api_unlock() };
+}
+
 /// Tears down all live GSP-RM sessions (sending `UNLOADING_GUEST_DRIVER` on each) during shutdown.
 #[inline(never)]
 pub fn teardown_all_gsp_sessions() {
@@ -1857,17 +1892,24 @@ pub fn forward_escape(
     if !session.active || session.pci.is_null() || session.workspace.is_null() {
         return None;
     }
-    let queue = match (
-        session.dma.as_mut(),
-        session.cmdq_dma.as_ref(),
-        session.msgq_dma.as_ref(),
-    ) {
-        (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
-            dma,
-            cmdq,
-            msgq,
-        }),
-        _ => None,
+    // An R595 session reaches its DMA context only through its link (one exclusive
+    // `&mut LinuxDma` per call, under `nv_rs_rmapi_lock`); the R580 page-ring queue is built
+    // only for R580 sessions, so the two never borrow the same context (Codex round 10, J2).
+    let queue = if !session.engine.r595.dma.is_null() {
+        None
+    } else {
+        match (
+            session.dma.as_mut(),
+            session.cmdq_dma.as_ref(),
+            session.msgq_dma.as_ref(),
+        ) {
+            (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
+                dma,
+                cmdq,
+                msgq,
+            }),
+            _ => None,
+        }
     };
     let mut host = GspPciHost {
         pci: session.pci,
@@ -2376,6 +2418,26 @@ extern "C" {
     fn nv_rs_pci_host_info(pci: *mut core::ffi::c_void, out: *mut HostPciInfoFfi) -> i32;
     fn nv_rs_pci_bus_master(pci: *mut core::ffi::c_void, enabled: bool) -> i32;
     fn nv_rs_pci_wait_no_pending(pci: *mut core::ffi::c_void, timeout_us: u32) -> i32;
+    fn nv_rs_rmapi_session_lock();
+    fn nv_rs_rmapi_session_unlock();
+}
+
+/// Holds `nv_rs_rmapi_lock` (the lock RM ioctl forwarding reads the session pool under)
+/// while a live session is published or withdrawn (Codex round 10, J1). Only taken by the
+/// GPU's first-open thread, which never waits on anything while holding it.
+pub(crate) struct SessionPublishGuard;
+
+impl SessionPublishGuard {
+    pub(crate) fn acquire() -> Self {
+        unsafe { nv_rs_rmapi_session_lock() };
+        SessionPublishGuard
+    }
+}
+
+impl Drop for SessionPublishGuard {
+    fn drop(&mut self) {
+        unsafe { nv_rs_rmapi_session_unlock() };
+    }
 }
 
 /// Containment only: stops new requests from the function.
@@ -3195,13 +3257,14 @@ fn install_r595_session(
     rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
     clock_boost: bool,
 ) {
+    // Published under the forwarding lock, with `active` set only once the slot is complete.
+    let _publish = SessionPublishGuard::acquire();
     let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
     let Some(slot) = pool.sessions.iter_mut().find(|s| !s.active) else {
         // Unreachable: checked at entry. Never free memory a running GSP addresses.
         park_r595(gpu_id, ws, dma, true);
         return;
     };
-    slot.active = true;
     slot.gpu_id = gpu_id;
     slot.pci = pci;
     slot.family = family;
@@ -3218,6 +3281,7 @@ fn install_r595_session(
         rpc,
         clock_boost,
     };
+    slot.active = true;
 }
 
 /// Executes the Turing–Blackwell GSP-RM firmware loader and boot handshake pipeline:
@@ -3429,6 +3493,7 @@ pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(),
     match outcome_res {
         Ok(outcome) if level >= 9 => {
             let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
+            let _publish = SessionPublishGuard::acquire();
             let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
             if let Err(e) = pool.install(
                 gpu_id,

exec
/bin/bash -lc "git grep -nE 'run_gsp_live_session|teardown_live_session|nv_rs_gpu_owner_runtime_(stop|start)|nv_rs_runtime_park_wait' -- '*.c' '*.rs' '*.h'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
kernel-open/nvidia/gpu_owner.c:209:int nv_rs_runtime_park_wait(struct nv_rs_pci *pci)
kernel-open/nvidia/gpu_owner.c:244:    while ((ev = nv_rs_runtime_park_wait(pci)) != 0) {
kernel-open/nvidia/gpu_owner.c:317:int nv_rs_gpu_owner_runtime_start(struct nv_rs_gpu_owner *owner)
kernel-open/nvidia/gpu_owner.c:377:void nv_rs_gpu_owner_runtime_stop(struct nv_rs_gpu_owner *owner)
kernel-open/nvidia/gpu_owner.h:38:int nv_rs_gpu_owner_runtime_start(struct nv_rs_gpu_owner *owner);
kernel-open/nvidia/gpu_owner.h:39:void nv_rs_gpu_owner_runtime_stop(struct nv_rs_gpu_owner *owner);
kernel-open/nvidia/gpu_owner.h:41:int nv_rs_runtime_park_wait(struct nv_rs_pci *pci);
kernel-open/nvidia/pci_driver.c:159:        nv_rs_gpu_owner_runtime_stop(owner);
kernel-open/nvidia/pci_driver.c:202:        error = nv_rs_gpu_owner_runtime_start(owner);
kernel-open/nvidia/pci_driver.c:276:        nv_rs_gpu_owner_runtime_stop(owner);
kernel-open/nvidia/pci_driver.c:308:            if (nv_rs_gpu_owner_runtime_start(owner))
kernel-open/nvidia/rmapi_node.c:1120:        result = nv_rs_gpu_owner_runtime_start(owner);
kernel-open/nvidia/rmapi_node.c:1778:        nv_rs_gpu_owner_runtime_stop(owner);
kernel-open/nvidia/rmapi_node.c:1817:        result = nv_rs_gpu_owner_runtime_start(owner);
src/nvidia/kernel/adapter_start.rs:1734:                    crate::gsp_bringup::run_gsp_live_session(lease.pci_token());
src/nvidia/kernel/bar1_bringup.rs:64:    fn nv_rs_runtime_park_wait(pci: *mut c_void) -> i32;
src/nvidia/kernel/bar1_bringup.rs:740:                match nv_rs_runtime_park_wait(pci) {
src/nvidia/kernel/gsp_bringup.rs:1829:    // (`run_gsp_live_session`); the GV100 deactivate path keeps its existing contract.
src/nvidia/kernel/gsp_bringup.rs:1840:pub fn run_gsp_live_session(pci: *mut c_void) {
src/nvidia/kernel/gsp_bringup.rs:1842:        fn nv_rs_runtime_park_wait(pci: *mut c_void) -> i32;
src/nvidia/kernel/gsp_bringup.rs:1850:    // `nv_rs_runtime_park_wait` expects the RM API lock held: it drops it on the first park
src/nvidia/kernel/gsp_bringup.rs:1856:    while unsafe { nv_rs_runtime_park_wait(pci) } != 0 {}

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/rmapi_node.c | sed -n '1065,1161p;1350,1452p;1695,1938p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1065	            owner = context->owner;
  1066	        fput(target);
  1067	    }
  1068	    return owner;
  1069	}
  1070	
  1071	static int nv_rs_rmapi_open(struct inode *inode, struct file *file)
  1072	{
  1073	    struct nv_rs_rmapi_file *context = nv_rs_rmapi_context(-1);
  1074	    if (!context)
  1075	        return -ENOMEM;
  1076	    file->private_data = context;
  1077	    return nonseekable_open(inode, file);
  1078	}
  1079	
  1080	/* The registers the original's attach and copy-engine load read for the controls this node
  1081	 * answers (the Rust side lists them: the fuse and Jtag status words and the eleven PCE-LCE
  1082	 * mapping words of the copy engines). Read once per GPU, at the first
  1083	 * open of its device node, through the reader the PCI driver registered. Nothing is
  1084	 * written. A failed or missing read leaves the dependent control unavailable. Caller
  1085	 * holds nv_rs_rmapi_lock, which also keeps the GPU from being removed meanwhile. */
  1086	static void nv_rs_rmapi_read_attach_registers(struct nv_rs_rmapi_gpu_node *node, int gpu)
  1087	{
  1088	    u32 values[NV_RS_RMAPI_ATTACH_REGISTERS];
  1089	    u32 count = nv_rs_rmapi_attach_register_count(), index;
  1090	    if (!node->read32 || count > NV_RS_RMAPI_ATTACH_REGISTERS ||
  1091	        !nv_rs_rmapi_gpu_needs_registers(nv_rs_rmapi_state, gpu))
  1092	        return;
  1093	    for (index = 0; index < count; index++) {
  1094	        if (node->read32(node->cookie, nv_rs_rmapi_attach_register(index), &values[index]))
  1095	            return;
  1096	    }
  1097	    nv_rs_rmapi_gpu_attach_registers(nv_rs_rmapi_state, gpu, values, count);
  1098	}
  1099	
  1100	/* Device node. The open succeeds without engine initialization and attaches the GPU: it is
  1101	 * then listed as attached and device objects can be made on it, but only the controls that
  1102	 * need no engine state answer (see the implementation notes). The original runs the whole
  1103	 * adapter initialization here and fails the open without it. */
  1104	static int nv_rs_rmapi_gpu_open_file(struct inode *inode, struct file *file)
  1105	{
  1106	    /* misc_open left the miscdevice in private_data. */
  1107	    struct nv_rs_rmapi_gpu_node *node =
  1108	        container_of(file->private_data, struct nv_rs_rmapi_gpu_node, misc);
  1109	    int gpu = (int)(node - nv_rs_rmapi_gpu_nodes);
  1110	    struct nv_rs_rmapi_file *context = nv_rs_rmapi_context(gpu);
  1111	    struct nv_rs_gpu_owner *owner = NULL;
  1112	    int result;
  1113	    if (!context)
  1114	        return -ENOMEM;
  1115	    mutex_lock(&nv_rs_rmapi_lock);
  1116	    if (node->live)
  1117	        owner = node->owner;
  1118	    mutex_unlock(&nv_rs_rmapi_lock);
  1119	    if (owner && nv_rs_runtime_engines()) {
  1120	        result = nv_rs_gpu_owner_runtime_start(owner);
  1121	        if (result) {
  1122	            kfree(context);
  1123	            return result;
  1124	        }
  1125	    }
  1126	    mutex_lock(&nv_rs_rmapi_lock);
  1127	    result = node->live ? nv_rs_rmapi_gpu_open(nv_rs_rmapi_state, gpu) : -ENODEV;
  1128	    context->generation = node->generation;
  1129	    if (!result)
  1130	        nv_rs_rmapi_read_attach_registers(node, gpu);
  1131	    mutex_unlock(&nv_rs_rmapi_lock);
  1132	    if (result) {
  1133	        kfree(context);
  1134	        return result;
  1135	    }
  1136	    file->private_data = context;
  1137	    return nonseekable_open(inode, file);
  1138	}
  1139	
  1140	static int nv_rs_rmapi_release(struct inode *inode, struct file *file)
  1141	{
  1142	    struct nv_rs_rmapi_file *context = file->private_data;
  1143	    (void)inode;
  1144	    mutex_lock(&nv_rs_rmapi_lock);
  1145	    nv_rs_rmapi_close(nv_rs_rmapi_state, context->owner);
  1146	    if (context->gpu >= 0 && nv_rs_rmapi_gpu_nodes[context->gpu].live &&
  1147	        nv_rs_rmapi_gpu_nodes[context->gpu].generation == context->generation)
  1148	        nv_rs_rmapi_gpu_release(nv_rs_rmapi_state, context->gpu);
  1149	    /* No mapping of this file is left (a mapping holds the file): its context goes. */
  1150	    if (context->mapping.valid && !context->mapping.is_io && context->mapping.alloc)
  1151	        nv_rs_rmapi_alloc_put(context->mapping.alloc);
  1152	    mutex_unlock(&nv_rs_rmapi_lock);
  1153	    if (context->control)
  1154	        fput(context->control);
  1155	    kfree(context);
  1156	    /* Return pooled system pages to the OS after client teardown (both control-fd
  1157	     * and per-GPU device-fd closes run through here), outside nv_rs_rmapi_lock. */
  1158	    nv_rs_rmapi_trim_page_pools_on_client_close();
  1159	    return 0;
  1160	}
  1161	
  1350	    if (copy_from_user(top, user, request.size)) {
  1351	        kfree(top);
  1352	        return -EFAULT;
  1353	    }
  1354	    if (request.command == NV_RS_ESC_REGISTER_FD) {
  1355	        result = nv_rs_rmapi_register(file, top, request.size);
  1356	        goto copy_top;
  1357	    }
  1358	    if (request.command == NV_RS_ESC_QUERY_DEVICE_INTR) {
  1359	        result = nv_rs_rmapi_query_device_intr(file, top, request.size);
  1360	        goto copy_top;
  1361	    }
  1362	    if (request.command == NV_RS_ESC_SET_NUMA_STATUS) {
  1363	        result = nv_rs_rmapi_set_numa_status(file, top, request.size);
  1364	        goto copy_top;
  1365	    }
  1366	    if (request.command == NV_RS_ESC_EXPORT_TO_DMABUF_FD) {
  1367	        result = nv_rs_rmapi_export_dmabuf(file, top, request.size);
  1368	        goto copy_top;
  1369	    }
  1370	    iterate_fd(current->files, 0, nv_rs_rmapi_match_gpu, &access);
  1371	    if (mutex_lock_interruptible(&nv_rs_rmapi_lock)) {
  1372	        kfree(top);
  1373	        return -ERESTARTSYS;
  1374	    }
  1375	    /* A file that registered a control file acts for it (RmIoctl: clientOSInfo is
  1376	     * nvfp->ctl_nvfp when set), so that an event object can be made through a device file
  1377	     * under a client of the control file. The association is written once under this lock
  1378	     * and the control file is held until release. The OS event escapes are handled in
  1379	     * front of that (rm_ioctl) and record the calling file itself. */
  1380	    if (context->control && request.command != NV_RS_ESC_ALLOC_OS_EVENT &&
  1381	        request.command != NV_RS_ESC_FREE_OS_EVENT)
  1382	        owner = ((struct nv_rs_rmapi_file *)context->control->private_data)->owner;
  1383	    gpu_access = nv_rs_rmapi_gpu_access(&access);
  1384	    step = nv_rs_rmapi_prepare(nv_rs_rmapi_state, owner, admin, control_node,
  1385	                               gpu_access, request.command, top, request.size, &address,
  1386	                               &length, &result);
  1387	    mutex_unlock(&nv_rs_rmapi_lock);
  1388	    if (step < 0) {
  1389	        result = step;
  1390	        goto out;
  1391	    }
  1392	    if (step == 1)
  1393	        goto copy_top;
  1394	    if (length) {
  1395	        params = kvmalloc(length, GFP_KERNEL);
  1396	        if (!params) {
  1397	            result = -ENOMEM;
  1398	            goto out;
  1399	        }
  1400	        if (copy_from_user(params, u64_to_user_ptr(address), length)) {
  1401	            result = nv_rs_rmapi_copy_fault(request.command, top, request.size, false);
  1402	            length = 0;
  1403	            goto copy_top;
  1404	        }
  1405	        if (nv_rs_rmapi_nested_plan(top, request.size, params, length, &nested_in, &nested_out,
  1406	                                    &nested_len) == 1 && nested_len) {
  1407	            nested = kvmalloc(nested_len, GFP_KERNEL);
  1408	            if (!nested) {
  1409	                result = -ENOMEM;
  1410	                goto out;
  1411	            }
  1412	            if (copy_from_user(nested, u64_to_user_ptr(nested_in), nested_len)) {
  1413	                result = nv_rs_rmapi_copy_fault(request.command, top, request.size, false);
  1414	                length = 0;
  1415	                nested_len = 0;
  1416	                goto copy_top;
  1417	            }
  1418	        }
  1419	    }
  1420	    if (mutex_lock_interruptible(&nv_rs_rmapi_lock)) {
  1421	        result = -ERESTARTSYS;
  1422	        goto out;
  1423	    }
  1424	    /* The lock was dropped for the user copy: a GPU may have left meanwhile. */
  1425	    if (!admin && nv_rs_unpriv_profiling()) {
  1426	        if (request.command == 0x2a && request.size >= 12) {
  1427	            u32 ctrl_cmd = *(u32 *)(top + 8);
  1428	            u32 cls = ctrl_cmd >> 16;
  1429	            u32 cat = ctrl_cmd >> 8;
  1430	            if (cat == 0x208020u || cat == 0x208030u ||
  1431	                cls == 0xb0ccu || cls == 0xb1ccu || cls == 0xb2ccu)
  1432	                admin = true;
  1433	        } else if (request.command == 0x2b && request.size >= 16) {
  1434	            u32 hclass = *(u32 *)(top + 12);
  1435	            if (hclass == 0xb0ccu || hclass == 0xb1ccu || hclass == 0xb2ccu)
  1436	                admin = true;
  1437	        }
  1438	    }
  1439	    gpu_access = nv_rs_rmapi_gpu_access(&access);
  1440	    result = nv_rs_rmapi_execute(nv_rs_rmapi_state, owner, admin, control_node,
  1441	                                 gpu_access, request.command, top, request.size, params, length,
  1442	                                 nested, nested_len, writes, &write_count);
  1443	    mutex_unlock(&nv_rs_rmapi_lock);
  1444	    if (nv_rs_runtime_engines() && result != 0)
  1445	        pr_info_ratelimited("nvidia_rs: rt RM_ESC cmd=0x%x size=0x%x rc=%d\n",
  1446	                            request.command, request.size, result);
  1447	    if (nv_rs_runtime_engines() && result == 0) {
  1448	        if (request.command == 0x2b && request.size >= 0x20) {
  1449	            u32 hclass = *(u32 *)(top + 12);
  1450	            u32 st = request.size >= 0x30 ? *(u32 *)(top + 40) : *(u32 *)(top + 28);
  1451	            if (st != 0)
  1452	                pr_info_ratelimited("nvidia_rs: rt RM_ALLOC class=0x%x status=0x%x\n", hclass, st);
  1695	    }
  1696	#endif
  1697	    return minor;
  1698	}
  1699	
  1700	int nv_rs_rmapi_node_gpu_reader(struct pci_dev *pdev,
  1701	                                int (*read32)(void *cookie, u64 offset, u32 *value),
  1702	                                void (*release)(void *cookie), void *cookie)
  1703	{
  1704	    int minor;
  1705	    if (!nv_rs_rmapi_state)
  1706	        return -ENODEV;
  1707	    mutex_lock(&nv_rs_rmapi_lock);
  1708	    minor = nv_rs_rmapi_gpu_minor(nv_rs_rmapi_state, pci_domain_nr(pdev->bus),
  1709	                                  pdev->bus->number, PCI_SLOT(pdev->devfn));
  1710	    if (minor >= 0 && minor < NV_RS_RMAPI_MAX_GPUS && nv_rs_rmapi_gpu_nodes[minor].live) {
  1711	        nv_rs_rmapi_gpu_nodes[minor].read32 = read32;
  1712	        nv_rs_rmapi_gpu_nodes[minor].release = release;
  1713	        nv_rs_rmapi_gpu_nodes[minor].cookie = cookie;
  1714	        minor = 0;
  1715	    } else {
  1716	        minor = -ENOENT;
  1717	    }
  1718	    mutex_unlock(&nv_rs_rmapi_lock);
  1719	    return minor;
  1720	}
  1721	
  1722	int nv_rs_rmapi_node_gpu_runtime(struct pci_dev *pdev, struct nv_rs_gpu_owner *owner)
  1723	{
  1724	    int minor;
  1725	    if (!nv_rs_rmapi_state)
  1726	        return -ENODEV;
  1727	    mutex_lock(&nv_rs_rmapi_lock);
  1728	    minor = nv_rs_rmapi_gpu_minor(nv_rs_rmapi_state, pci_domain_nr(pdev->bus),
  1729	                                  pdev->bus->number, PCI_SLOT(pdev->devfn));
  1730	    if (minor >= 0 && minor < NV_RS_RMAPI_MAX_GPUS && nv_rs_rmapi_gpu_nodes[minor].live) {
  1731	        unsigned long flags;
  1732	        spin_lock_irqsave(&nv_rs_rmapi_gpu_dev_lock, flags);
  1733	        nv_rs_rmapi_gpu_nodes[minor].owner = owner;
  1734	        spin_unlock_irqrestore(&nv_rs_rmapi_gpu_dev_lock, flags);
  1735	        minor = 0;
  1736	    } else {
  1737	        minor = -ENOENT;
  1738	    }
  1739	    mutex_unlock(&nv_rs_rmapi_lock);
  1740	    return minor;
  1741	}
  1742	
  1743	/* The PCI function is leaving. Files of its device node may still be open: they keep
  1744	 * working as files (their clients are freed at release), but the GPU is gone from the
  1745	 * table, its devices are freed here and new opens fail. */
  1746	void nv_rs_rmapi_node_gpu_remove(struct pci_dev *pdev)
  1747	{
  1748	    void (*release)(void *cookie) = NULL;
  1749	    void *cookie = NULL;
  1750	    struct nv_rs_gpu_owner *owner = NULL;
  1751	    int minor;
  1752	    if (!nv_rs_rmapi_state)
  1753	        return;
  1754	    mutex_lock(&nv_rs_rmapi_lock);
  1755	    minor = nv_rs_rmapi_gpu_minor(nv_rs_rmapi_state, pci_domain_nr(pdev->bus),
  1756	                                  pdev->bus->number, PCI_SLOT(pdev->devfn));
  1757	    nv_rs_rmapi_gpu_remove(nv_rs_rmapi_state, pci_domain_nr(pdev->bus), pdev->bus->number,
  1758	                           PCI_SLOT(pdev->devfn));
  1759	    if (minor >= 0 && minor < NV_RS_RMAPI_MAX_GPUS && nv_rs_rmapi_gpu_nodes[minor].live) {
  1760	        unsigned long flags;
  1761	        spin_lock_irqsave(&nv_rs_rmapi_gpu_dev_lock, flags);
  1762	        nv_rs_rmapi_gpu_nodes[minor].live = false;
  1763	        nv_rs_rmapi_gpu_nodes[minor].pdev = NULL;
  1764	        owner = nv_rs_rmapi_gpu_nodes[minor].owner;
  1765	        nv_rs_rmapi_gpu_nodes[minor].owner = NULL;
  1766	        spin_unlock_irqrestore(&nv_rs_rmapi_gpu_dev_lock, flags);
  1767	        nv_rs_rmapi_gpu_nodes[minor].generation++;
  1768	        release = nv_rs_rmapi_gpu_nodes[minor].release;
  1769	        cookie = nv_rs_rmapi_gpu_nodes[minor].cookie;
  1770	        nv_rs_rmapi_gpu_nodes[minor].read32 = NULL;
  1771	        nv_rs_rmapi_gpu_nodes[minor].release = NULL;
  1772	        nv_rs_rmapi_gpu_nodes[minor].cookie = NULL;
  1773	    } else {
  1774	        minor = -1;
  1775	    }
  1776	    mutex_unlock(&nv_rs_rmapi_lock);
  1777	    if (owner)
  1778	        nv_rs_gpu_owner_runtime_stop(owner);
  1779	    nv_rs_rmapi_allocs_unmap_dev(&pdev->dev);
  1780	    nv_rs_uvm_unmap_gpu_dev(&pdev->dev);
  1781	    if (minor >= 0) {
  1782	#ifdef CONFIG_PROC_FS
  1783	        if (nv_rs_rmapi_gpu_nodes[minor].proc_dir) {
  1784	            proc_remove(nv_rs_rmapi_gpu_nodes[minor].proc_dir);
  1785	            nv_rs_rmapi_gpu_nodes[minor].proc_dir = NULL;
  1786	        }
  1787	#endif
  1788	        misc_deregister(&nv_rs_rmapi_gpu_nodes[minor].misc);
  1789	    }
  1790	    nv_rs_modeset_unregister_gpu((((u32)pci_domain_nr(pdev->bus) & 0xffffU) << 16) |
  1791	                                 ((u32)pdev->bus->number << 8) | (u32)PCI_SLOT(pdev->devfn));
  1792	    if (release)
  1793	        release(cookie);
  1794	}
  1795	
  1796	int nv_rs_rmapi_kernel_open_gpu(u32 gpu_id)
  1797	{
  1798	    u32 domain = (gpu_id >> 16) & 0xffffU;
  1799	    u8 bus = (u8)((gpu_id >> 8) & 0xffU);
  1800	    u8 slot = (u8)(gpu_id & 0xffU);
  1801	    struct nv_rs_gpu_owner *owner = NULL;
  1802	    struct nv_rs_rmapi_gpu_node *node;
  1803	    int minor, result;
  1804	
  1805	    if (!nv_rs_rmapi_state)
  1806	        return -ENODEV;
  1807	    mutex_lock(&nv_rs_rmapi_lock);
  1808	    minor = nv_rs_rmapi_gpu_minor(nv_rs_rmapi_state, domain, bus, slot);
  1809	    if (minor >= 0 && minor < NV_RS_RMAPI_MAX_GPUS && nv_rs_rmapi_gpu_nodes[minor].live)
  1810	        owner = nv_rs_rmapi_gpu_nodes[minor].owner;
  1811	    else
  1812	        minor = -ENODEV;
  1813	    mutex_unlock(&nv_rs_rmapi_lock);
  1814	    if (minor < 0)
  1815	        return minor;
  1816	    if (owner && nv_rs_runtime_engines()) {
  1817	        result = nv_rs_gpu_owner_runtime_start(owner);
  1818	        if (result)
  1819	            return result;
  1820	    }
  1821	    mutex_lock(&nv_rs_rmapi_lock);
  1822	    node = &nv_rs_rmapi_gpu_nodes[minor];
  1823	    result = node->live ? nv_rs_rmapi_gpu_open(nv_rs_rmapi_state, (u32)minor) : -ENODEV;
  1824	    if (!result)
  1825	        nv_rs_rmapi_read_attach_registers(node, (u32)minor);
  1826	    mutex_unlock(&nv_rs_rmapi_lock);
  1827	    return result;
  1828	}
  1829	
  1830	void nv_rs_rmapi_kernel_close_gpu(u32 gpu_id)
  1831	{
  1832	    u32 domain = (gpu_id >> 16) & 0xffffU;
  1833	    u8 bus = (u8)((gpu_id >> 8) & 0xffU);
  1834	    u8 slot = (u8)(gpu_id & 0xffU);
  1835	    int minor;
  1836	
  1837	    if (!nv_rs_rmapi_state)
  1838	        return;
  1839	    mutex_lock(&nv_rs_rmapi_lock);
  1840	    minor = nv_rs_rmapi_gpu_minor(nv_rs_rmapi_state, domain, bus, slot);
  1841	    if (minor >= 0 && minor < NV_RS_RMAPI_MAX_GPUS)
  1842	        nv_rs_rmapi_gpu_release(nv_rs_rmapi_state, (u32)minor);
  1843	    mutex_unlock(&nv_rs_rmapi_lock);
  1844	}
  1845	
  1846	u32 nv_rs_rmapi_handle_rc_fault(u32 gpu_id, u64 inst_ptr, u64 fault_va, u32 xid_code)
  1847	{
  1848	    u32 chid = 0;
  1849	    u32 tsg_id = 0;
  1850	    u32 diag[3] = {0, 0, 0};
  1851	    u32 notified = 0;
  1852	    char bdf[32];
  1853	
  1854	    if (!nv_rs_rmapi_state || !inst_ptr)
  1855	        return 0;
  1856	    snprintf(bdf, sizeof(bdf), "%04x:%02x:%02x.0",
  1857	             (gpu_id >> 16) & 0xffffu, (gpu_id >> 8) & 0xffu, gpu_id & 0xffu);
  1858	    mutex_lock(&nv_rs_rmapi_lock);
  1859	    notified = nv_rs_rmapi_rc_recover_fault(gpu_id, inst_ptr, xid_code, &chid, &tsg_id, diag);
  1860	    mutex_unlock(&nv_rs_rmapi_lock);
  1861	    pr_err("NVRM: Xid (PCI:%s): %u, pid=%d, name=%s, Channel %08x, TSG %u, FaultVA 0x%llx (inst=0x%llx notified=%u gr_st=0x%x ctx=0x%x eng=0x%x)\n",
  1862	           bdf, xid_code, task_pid_nr(current), current->comm,
  1863	           chid, tsg_id, (unsigned long long)fault_va,
  1864	           (unsigned long long)inst_ptr, notified, diag[0], diag[1], diag[2]);
  1865	    return notified;
  1866	}
  1867	
  1868	int nv_rs_rmapi_node_init(void)
  1869	{
  1870	    void *state;
  1871	    int result;
  1872	    if (nv_rs_rmapi_state_align() > ARCH_KMALLOC_MINALIGN ||
  1873	        nv_rs_rmapi_state_size() > 8 * 1024 * 1024)
  1874	        return -EINVAL;
  1875	    state = kvzalloc(nv_rs_rmapi_state_size(), GFP_KERNEL);
  1876	    if (!state)
  1877	        return -ENOMEM;
  1878	    result = nv_rs_rmapi_init(state);
  1879	    if (result) {
  1880	        kvfree(state);
  1881	        return result;
  1882	    }
  1883	    {
  1884	        /* The chipset input of the host capabilities: the first host bridge the PCI core
  1885	         * lists (configuration ids only; nothing of a GPU is touched). */
  1886	        struct pci_dev *bridge = pci_get_class(PCI_CLASS_BRIDGE_HOST << 8, NULL);
  1887	        if (bridge) {
  1888	            nv_rs_rmapi_set_host_bridge(state, bridge->vendor, bridge->device);
  1889	            pci_dev_put(bridge);
  1890	        }
  1891	        nv_rs_rmapi_set_force_p2p(state, force_p2p);
  1892	        if (!nv_rs_rmapi_set_gsp_abi(gsp_abi))
  1893	            pr_warn("nvidia_rs: gsp_abi=%u is not 580, 595 or 620, keeping the default GSP-RM ABI\n",
  1894	                    gsp_abi);
  1895	        if (driver_version && *driver_version)
  1896	            nv_rs_rmapi_set_driver_version(driver_version, strlen(driver_version));
  1897	    }
  1898	    nv_rs_rmapi_state = state;
  1899	    result = misc_register(&nv_rs_rmapi_device);
  1900	    if (result) {
  1901	        nv_rs_rmapi_state = NULL;
  1902	        kvfree(state);
  1903	    } else {
  1904	        nv_rs_proc_init();
  1905	    }
  1906	    return result;
  1907	}
  1908	
  1909	void nv_rs_rmapi_node_exit(void)
  1910	{
  1911	    if (!nv_rs_rmapi_state)
  1912	        return;
  1913	    /* Deregistration waits for no one: open files pin the module, so none exist here. The
  1914	     * PCI driver removes its GPUs' device nodes before this runs; a node that is still
  1915	     * live is removed here. */
  1916	    {
  1917	        int gpu;
  1918	        for (gpu = 0; gpu < NV_RS_RMAPI_MAX_GPUS; gpu++) {
  1919	            if (nv_rs_rmapi_gpu_nodes[gpu].live) {
  1920	                nv_rs_rmapi_gpu_nodes[gpu].live = false;
  1921	                nv_rs_rmapi_gpu_nodes[gpu].generation++;
  1922	                misc_deregister(&nv_rs_rmapi_gpu_nodes[gpu].misc);
  1923	                if (nv_rs_rmapi_gpu_nodes[gpu].release)
  1924	                    nv_rs_rmapi_gpu_nodes[gpu].release(nv_rs_rmapi_gpu_nodes[gpu].cookie);
  1925	                nv_rs_rmapi_gpu_nodes[gpu].read32 = NULL;
  1926	                nv_rs_rmapi_gpu_nodes[gpu].release = NULL;
  1927	            }
  1928	        }
  1929	    }
  1930	    nv_rs_proc_exit();
  1931	    misc_deregister(&nv_rs_rmapi_device);
  1932	    /* Every file is released by now, and with it every client and its memory objects: the
  1933	     * list is empty and no record exists. Anything else is a leak: it is reported, and
  1934	     * what is still on the list is freed. */
  1935	    if (nv_rs_rmapi_alloc_total)
  1936	        pr_err("nvidia_rs: rmapi memory: %llu pages still allocated at node exit\n",
  1937	               nv_rs_rmapi_alloc_total);
  1938	    while (!list_empty(&nv_rs_rmapi_allocs)) {

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/pci_driver.c | sed -n '100,355p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   100	    error = nv_rs_rmapi_node_gpu_add(pdev, info.boot0);
   101	    if (error < 0)
   102	        dev_warn(&pdev->dev, "not listed on the RM API control node (%d)\n", error);
   103	    else {
   104	        if (nv_rs_pci_get(lease) &&
   105	            nv_rs_rmapi_node_gpu_reader(pdev, nv_rs_rmapi_read32, nv_rs_rmapi_release, lease))
   106	            nv_rs_pci_put(lease);
   107	        nv_rs_rmapi_node_gpu_runtime(pdev, owner);
   108	    }
   109	    if (nv_rs_hwmon_register(pdev) < 0)
   110	        dev_warn(&pdev->dev, "failed to register /sys/class/hwmon sensor node\n");
   111	    dev_info(&pdev->dev, "Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable\n");
   112	    return 0;
   113	fail_lease:
   114	    nv_rs_pci_mark_removed(lease);
   115	    nv_rs_pci_put(lease);
   116	    return error;
   117	}
   118	static void nv_rs_remove(struct pci_dev *pdev)
   119	{
   120	    struct nv_rs_gpu_owner *owner = pci_get_drvdata(pdev);
   121	    if (!owner) return;
   122	    /* No engines/IRQs are active during current preparation. Future runtime
   123	     * must quiesce them before this final driver-reference handoff. */
   124	    nv_rs_hwmon_unregister(pdev);
   125	    nv_rs_rmapi_node_gpu_remove(pdev);
   126	    pci_set_drvdata(pdev, NULL);
   127	    nv_rs_gpu_owner_remove(owner);
   128	}
   129	
   130	#ifdef CONFIG_PM
   131	/* Faithful 580.178.04 S3/S4 & RTD3 power-management lifecycle matching
   132	 * nvidia/nv.c (nv_pmops_*, nvidia_suspend/resume, nvidia_transition_dynamic_power)
   133	 * and nv-kernel.o_binary (rm_power_management @ 0x6ee4bd0,
   134	 * rm_transition_dynamic_power @ 0x6ee4ee0). */
   135	static int nv_rs_pm_do_suspend(struct device *dev, u32 action)
   136	{
   137	    struct pci_dev *pdev = to_pci_dev(dev);
   138	    struct nv_rs_gpu_owner *owner = pci_get_drvdata(pdev);
   139	    void *gpu;
   140	    u32 gpu_id = 0;
   141	    int decision;
   142	
   143	    if (!owner)
   144	        return 0;
   145	    gpu = nv_rs_gpu_owner_state(owner);
   146	    decision = nv_rs_gpu_pm_suspend_begin(gpu, action,
   147	                                          nv_rs_runtime_engines(), &gpu_id);
   148	    if (decision < 0)
   149	        return -EIO;
   150	    if (decision == 0) {
   151	        if (action == NV_RS_PM_ACTION_STANDBY)
   152	            pci_save_state(pdev);
   153	        return 0;
   154	    }
   155	
   156	    /* Notify modeset first (nv.c:4527), then quiesce runtime engines/channels. */
   157	    nv_rs_modeset_notify_suspend(gpu_id);
   158	    if (nv_rs_gpu_pm_verify_alive(gpu) == 0)
   159	        nv_rs_gpu_owner_runtime_stop(owner);
   160	    else
   161	        dev_warn(dev, "GPU appears lost during PM suspend; skipping engine teardown\n");
   162	
   163	    pci_save_state(pdev);
   164	    pci_disable_device(pdev);
   165	    pci_set_power_state(pdev, PCI_D3hot);
   166	    return 0;
   167	}
   168	
   169	static int nv_rs_pm_do_resume(struct device *dev)
   170	{
   171	    struct pci_dev *pdev = to_pci_dev(dev);
   172	    struct nv_rs_gpu_owner *owner = pci_get_drvdata(pdev);
   173	    void *gpu;
   174	    u32 flags = 0;
   175	    u32 gpu_id = 0;
   176	    int decision, error;
   177	
   178	    if (!owner)
   179	        return 0;
   180	    gpu = nv_rs_gpu_owner_state(owner);
   181	    decision = nv_rs_gpu_pm_resume_begin(gpu, &flags, &gpu_id);
   182	    if (decision < 0)
   183	        return -EIO;
   184	    if (decision == 0)
   185	        return 0;
   186	
   187	    pci_set_power_state(pdev, PCI_D0);
   188	    pci_restore_state(pdev);
   189	    error = pci_enable_device_mem(pdev);
   190	    if (error) {
   191	        dev_err(dev, "pci_enable_device_mem failed on PM resume (%d)\n", error);
   192	        return -EIO;
   193	    }
   194	    pci_set_master(pdev);
   195	
   196	    error = nv_rs_gpu_pm_verify_alive(gpu);
   197	    if (error) {
   198	        dev_err(dev, "GPU BAR0 PMC_BOOT_0 verification failed on PM resume (%d)\n", error);
   199	        return -EIO;
   200	    }
   201	    if ((flags & NV_RS_PM_RESUME_RESTART_RUNTIME) && nv_rs_runtime_engines()) {
   202	        error = nv_rs_gpu_owner_runtime_start(owner);
   203	        if (error) {
   204	            dev_err(dev, "runtime engine bring-up failed on PM resume (%d)\n", error);
   205	            return -EIO;
   206	        }
   207	    }
   208	
   209	    nv_rs_gpu_pm_resume_finish(gpu);
   210	    /* Notify modeset after GPU and runtime engines are restored (nv.c:4590). */
   211	    nv_rs_modeset_notify_resume(gpu_id);
   212	    return 0;
   213	}
   214	
   215	static int nv_rs_pmops_suspend(struct device *dev)
   216	{
   217	    int error = nv_rs_pm_do_suspend(dev, NV_RS_PM_ACTION_STANDBY);
   218	    if (error) {
   219	        struct nv_rs_gpu_owner *owner = pci_get_drvdata(to_pci_dev(dev));
   220	        if (owner)
   221	            nv_rs_gpu_pm_suspend_rollback(nv_rs_gpu_owner_state(owner));
   222	        nv_rs_pm_do_resume(dev);
   223	    }
   224	    return error ? -EIO : 0;
   225	}
   226	
   227	static int nv_rs_pmops_resume(struct device *dev)
   228	{
   229	    return nv_rs_pm_do_resume(dev) ? -EIO : 0;
   230	}
   231	
   232	static int nv_rs_pmops_freeze(struct device *dev)
   233	{
   234	    int error = nv_rs_pm_do_suspend(dev, NV_RS_PM_ACTION_HIBERNATE);
   235	    if (error) {
   236	        struct nv_rs_gpu_owner *owner = pci_get_drvdata(to_pci_dev(dev));
   237	        if (owner)
   238	            nv_rs_gpu_pm_suspend_rollback(nv_rs_gpu_owner_state(owner));
   239	        nv_rs_pm_do_resume(dev);
   240	    }
   241	    return error ? -EIO : 0;
   242	}
   243	
   244	static int nv_rs_pmops_thaw(struct device *dev)
   245	{
   246	    (void)dev;
   247	    return 0;
   248	}
   249	
   250	static int nv_rs_pmops_poweroff(struct device *dev)
   251	{
   252	    (void)dev;
   253	    return 0;
   254	}
   255	
   256	static int nv_rs_pmops_restore(struct device *dev)
   257	{
   258	    return nv_rs_pm_do_resume(dev) ? -EIO : 0;
   259	}
   260	
   261	static int nv_rs_pmops_runtime_suspend(struct device *dev)
   262	{
   263	    struct pci_dev *pdev = to_pci_dev(dev);
   264	    struct nv_rs_gpu_owner *owner = pci_get_drvdata(pdev);
   265	    int decision;
   266	
   267	    if (!owner)
   268	        return 0;
   269	    decision = nv_rs_gpu_pm_runtime_suspend(nv_rs_gpu_owner_state(owner),
   270	                                            nv_rs_runtime_engines());
   271	    if (decision == -EAGAIN)
   272	        return -EAGAIN;
   273	    if (decision < 0)
   274	        return -EIO;
   275	    if (decision == 1) {
   276	        nv_rs_gpu_owner_runtime_stop(owner);
   277	        pci_save_state(pdev);
   278	        pci_disable_device(pdev);
   279	        pci_set_power_state(pdev, PCI_D3hot);
   280	    }
   281	    return 0;
   282	}
   283	
   284	static int nv_rs_pmops_runtime_resume(struct device *dev)
   285	{
   286	    struct pci_dev *pdev = to_pci_dev(dev);
   287	    struct nv_rs_gpu_owner *owner = pci_get_drvdata(pdev);
   288	    void *gpu;
   289	    u32 flags = 0;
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
   333	/* No MODULE_DEVICE_TABLE: do not autoload/compete for devices by product list. */
   334	static struct pci_driver nv_rs_driver = {
   335	    .name = "nvidia_rs", .id_table = nv_rs_ids,
   336	    .probe = nv_rs_probe, .remove = nv_rs_remove,
   337	#ifdef CONFIG_PM
   338	    .driver.pm = &nv_rs_pm_ops,
   339	#endif
   340	};
   341	int nv_rs_pci_driver_register(void)
   342	{
   343	    int error;
   344	    error = nv_rs_gpu_owner_queue_init();
   345	    if (error) return error;
   346	    error = pci_register_driver(&nv_rs_driver);
   347	    if (error) nv_rs_gpu_owner_queue_destroy();
   348	    return error;
   349	}
   350	void nv_rs_pci_driver_unregister(void)
   351	{
   352	    pci_unregister_driver(&nv_rs_driver);
   353	    /* External GPU leases pin the module. Base-only removal may queue cleanup
   354	     * during exit; the owner queue waits for every pending timer/worker owner. */
   355	    nv_rs_gpu_owner_queue_destroy();

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '156,399p;436,593p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
   186	            break;
   187	        }
   188	    }
   189	    mutex_unlock(&runtime_owner_lock);
   190	    complete(&owner->runtime_stopped);
   191	    return 0;
   192	}
   193	
   194	static struct nv_rs_gpu_owner *find_runtime_owner(struct nv_rs_pci *pci)
   195	{
   196	    struct nv_rs_gpu_owner *owner = NULL;
   197	    int i;
   198	    mutex_lock(&runtime_owner_lock);
   199	    for (i = 0; i < NV_RS_MAX_RUNTIME_OWNERS; i++) {
   200	        if (nv_rs_runtime_owners[i] && nv_rs_runtime_owners[i]->pci == pci) {
   201	            owner = nv_rs_runtime_owners[i];
   202	            break;
   203	        }
   204	    }
   205	    mutex_unlock(&runtime_owner_lock);
   206	    return owner;
   207	}
   208	
   209	int nv_rs_runtime_park_wait(struct nv_rs_pci *pci)
   210	{
   211	    struct nv_rs_gpu_owner *owner = find_runtime_owner(pci);
   212	    if (!owner)
   213	        return 0;
   214	    if (!owner->runtime_parked) {
   215	        owner->runtime_parked = true;
   216	        owner->runtime_error = 0;
   217	        /* Release the global RM API lock while parked so additional GPUs can initialize
   218	         * and run concurrently; re-acquire before teardown so ApiGuard stays balanced. */
   219	        nv_rs_rm_api_unlock();
   220	        complete(&owner->runtime_ready);
   221	    }
   222	    wait_event_timeout(owner->runtime_wq,
   223	                       READ_ONCE(owner->runtime_stop_req) ||
   224	                           READ_ONCE(owner->runtime_gr_reset_req) ||
   225	                           READ_ONCE(owner->runtime_hshub_req),
   226	                       msecs_to_jiffies(1000));
   227	    if (READ_ONCE(owner->runtime_gr_reset_req) && !READ_ONCE(owner->runtime_stop_req)) {
   228	        WRITE_ONCE(owner->runtime_gr_reset_req, false);
   229	        return 1;
   230	    }
   231	    if (READ_ONCE(owner->runtime_hshub_req) && !READ_ONCE(owner->runtime_stop_req)) {
   232	        WRITE_ONCE(owner->runtime_hshub_req, false);
   233	        return 3;
   234	    }
   235	    if (!READ_ONCE(owner->runtime_stop_req))
   236	        return 2;
   237	    nv_rs_rm_api_lock();
   238	    return 0;
   239	}
   240	
   241	void nv_rs_runtime_park(struct nv_rs_pci *pci)
   242	{
   243	    int ev;
   244	    while ((ev = nv_rs_runtime_park_wait(pci)) != 0) {
   245	        if (ev == 1)
   246	            nv_rs_runtime_gr_reset_complete(pci, -ENOSYS);
   247	        else if (ev == 3)
   248	            nv_rs_runtime_hshub_complete(pci, -ENOSYS);
   249	    }
   250	}
   251	
   252	void nv_rs_runtime_hshub_get_args(struct nv_rs_pci *pci, u32 *out_cfg4)
   253	{
   254	    struct nv_rs_gpu_owner *owner = find_runtime_owner(pci);
   255	    if (!owner || !out_cfg4)
   256	        return;
   257	    out_cfg4[0] = owner->runtime_hshub_cfg[0];
   258	    out_cfg4[1] = owner->runtime_hshub_cfg[1];
   259	    out_cfg4[2] = owner->runtime_hshub_cfg[2];
   260	    out_cfg4[3] = owner->runtime_hshub_cfg[3];
   261	}
   262	
   263	void nv_rs_runtime_hshub_complete(struct nv_rs_pci *pci, int rc)
   264	{
   265	    struct nv_rs_gpu_owner *owner = find_runtime_owner(pci);
   266	    if (!owner)
   267	        return;
   268	    owner->runtime_hshub_rc = rc;
   269	    complete(&owner->runtime_hshub_done);
   270	}
   271	
   272	int nv_rs_runtime_request_hshub_update(struct nv_rs_pci *pci, u32 cfg0, u32 cfg1, u32 cfg2, u32 cfg6)
   273	{
   274	    struct nv_rs_gpu_owner *owner = find_runtime_owner(pci);
   275	    unsigned long left;
   276	    if (!owner || !owner->runtime_parked || READ_ONCE(owner->runtime_stop_req))
   277	        return -ENODEV;
   278	    reinit_completion(&owner->runtime_hshub_done);
   279	    owner->runtime_hshub_cfg[0] = cfg0;
   280	    owner->runtime_hshub_cfg[1] = cfg1;
   281	    owner->runtime_hshub_cfg[2] = cfg2;
   282	    owner->runtime_hshub_cfg[3] = cfg6;
   283	    owner->runtime_hshub_rc = -EIO;
   284	    WRITE_ONCE(owner->runtime_hshub_req, true);
   285	    wake_up(&owner->runtime_wq);
   286	    left = wait_for_completion_timeout(&owner->runtime_hshub_done, msecs_to_jiffies(5000));
   287	    if (left == 0)
   288	        return -ETIMEDOUT;
   289	    return owner->runtime_hshub_rc;
   290	}
   291	
   292	void nv_rs_runtime_gr_reset_complete(struct nv_rs_pci *pci, int rc)
   293	{
   294	    struct nv_rs_gpu_owner *owner = find_runtime_owner(pci);
   295	    if (!owner)
   296	        return;
   297	    owner->runtime_gr_reset_rc = rc;
   298	    complete(&owner->runtime_gr_reset_done);
   299	}
   300	
   301	int nv_rs_runtime_request_gr_reset(struct nv_rs_pci *pci)
   302	{
   303	    struct nv_rs_gpu_owner *owner = find_runtime_owner(pci);
   304	    unsigned long left;
   305	    if (!owner || !owner->runtime_parked || READ_ONCE(owner->runtime_stop_req))
   306	        return -ENODEV;
   307	    reinit_completion(&owner->runtime_gr_reset_done);
   308	    owner->runtime_gr_reset_rc = -EIO;
   309	    WRITE_ONCE(owner->runtime_gr_reset_req, true);
   310	    wake_up(&owner->runtime_wq);
   311	    left = wait_for_completion_timeout(&owner->runtime_gr_reset_done, msecs_to_jiffies(5000));
   312	    if (left == 0)
   313	        return -ETIMEDOUT;
   314	    return owner->runtime_gr_reset_rc;
   315	}
   316	
   317	int nv_rs_gpu_owner_runtime_start(struct nv_rs_gpu_owner *owner)
   318	{
   319	    struct task_struct *task;
   320	    int err, slot = -1, i;
   321	    if (!owner || !runtime_engines)
   322	        return 0;
   323	    mutex_lock(&owner->runtime_lock);
   324	    if (owner->runtime_started) {
   325	        err = owner->runtime_error;
   326	        mutex_unlock(&owner->runtime_lock);
   327	        return err;
   328	    }
   329	    init_completion(&owner->runtime_ready);
   330	    init_completion(&owner->runtime_stop);
   331	    init_completion(&owner->runtime_stopped);
   332	    init_completion(&owner->runtime_gr_reset_done);
   333	    init_completion(&owner->runtime_hshub_done);
   334	    init_waitqueue_head(&owner->runtime_wq);
   335	    owner->runtime_parked = false;
   336	    owner->runtime_stop_req = false;
   337	    owner->runtime_gr_reset_req = false;
   338	    owner->runtime_gr_reset_rc = 0;
   339	    owner->runtime_error = 0;
   340	    mutex_lock(&runtime_owner_lock);
   341	    for (i = 0; i < NV_RS_MAX_RUNTIME_OWNERS; i++) {
   342	        if (nv_rs_runtime_owners[i] == owner) {
   343	            slot = i;
   344	            break;
   345	        }
   346	        if (slot < 0 && !nv_rs_runtime_owners[i])
   347	            slot = i;
   348	    }
   349	    if (slot < 0) {
   350	        mutex_unlock(&runtime_owner_lock);
   351	        mutex_unlock(&owner->runtime_lock);
   352	        return -ENOSPC;
   353	    }
   354	    nv_rs_runtime_owners[slot] = owner;
   355	    mutex_unlock(&runtime_owner_lock);
   356	    task = kthread_run(runtime_kthread_fn, owner, "nvidia_rs_rt%d", slot);
   357	    if (IS_ERR(task)) {
   358	        mutex_lock(&runtime_owner_lock);
   359	        if (nv_rs_runtime_owners[slot] == owner)
   360	            nv_rs_runtime_owners[slot] = NULL;
   361	        mutex_unlock(&runtime_owner_lock);
   362	        err = PTR_ERR(task);
   363	        mutex_unlock(&owner->runtime_lock);
   364	        return err;
   365	    }
   366	    wait_for_completion(&owner->runtime_ready);
   367	    err = owner->runtime_error;
   368	    if (err) {
   369	        wait_for_completion(&owner->runtime_stopped);
   370	    } else {
   371	        owner->runtime_started = true;
   372	    }
   373	    mutex_unlock(&owner->runtime_lock);
   374	    return err;
   375	}
   376	
   377	void nv_rs_gpu_owner_runtime_stop(struct nv_rs_gpu_owner *owner)
   378	{
   379	    if (!owner)
   380	        return;
   381	    mutex_lock(&owner->runtime_lock);
   382	    if (owner->runtime_started) {
   383	        WRITE_ONCE(owner->runtime_stop_req, true);
   384	        wake_up(&owner->runtime_wq);
   385	        complete(&owner->runtime_stop);
   386	        wait_for_completion(&owner->runtime_stopped);
   387	        owner->runtime_started = false;
   388	        owner->runtime_parked = false;
   389	    }
   390	    mutex_unlock(&owner->runtime_lock);
   391	}
   392	void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)
   393	{
   394	    dev_info(nv_rs_pci_device(pci), "bringup note %08x %08x\n", code, value);
   395	}
   396	/* One 32-byte line of a bring-up memory dump: "NVDUMP <tag> <offset> <64 hex>". */
   397	void nv_rs_bringup_dump(struct nv_rs_pci *pci, const char *tag, u32 tag_len, u32 offset,
   398	                        const u8 *line)
   399	{
   436	void nv_rs_rm_api_lock(void) { mutex_lock(&rm_api); }
   437	void nv_rs_rm_api_unlock(void) { mutex_unlock(&rm_api); }
   438	unsigned long nv_rs_gpu_registry_lock(void)
   439	{ unsigned long flags;spin_lock_irqsave(&registry_lock,flags);return flags; }
   440	void nv_rs_gpu_registry_unlock(unsigned long flags)
   441	{ spin_unlock_irqrestore(&registry_lock,flags); }
   442	static struct workqueue_struct *cleanup_queue;
   443	static atomic_t pending_owners = ATOMIC_INIT(0);
   444	static atomic_t cleanup_retries = ATOMIC_INIT(0);
   445	static DECLARE_WAIT_QUEUE_HEAD(owner_wait);
   446	bool nv_rs_gpu_module_get(void) { return try_module_get(THIS_MODULE); }
   447	void nv_rs_gpu_module_put(void) { module_put(THIS_MODULE); }
   448	unsigned int nv_rs_gpu_owner_pending(void) { return atomic_read(&pending_owners); }
   449	unsigned int nv_rs_gpu_owner_retries(void) { return atomic_read(&cleanup_retries); }
   450	unsigned int nv_rs_gpu_owner_waiters(struct nv_rs_gpu_owner *owner) { return atomic_read(&owner->operation_waiters); }
   451	static void wait_operation(struct nv_rs_gpu_owner *owner)
   452	{
   453	    atomic_inc(&owner->operation_waiters);
   454	    mutex_lock(&owner->operation);
   455	    atomic_dec(&owner->operation_waiters);
   456	}
   457	static int lock_operation(void *opaque)
   458	{
   459	    struct nv_rs_gpu_owner *owner=opaque;
   460	    if (in_interrupt() || irqs_disabled() || in_atomic()) return -EWOULDBLOCK;
   461	    wait_operation(owner);
   462	    return 0;
   463	}
   464	static void unlock_operation(void *opaque)
   465	{
   466	    struct nv_rs_gpu_owner *owner=opaque;
   467	    mutex_unlock(&owner->operation);
   468	}
   469	static void destroy_owner(void *opaque)
   470	{
   471	    struct nv_rs_gpu_owner *owner = opaque;
   472	    kfree(owner->gpu);
   473	    kfree(owner->open_device.name);
   474	    /* Probe failures do not consume the caller's PCI lease. The DMA context
   475	     * has its own retained PCI reference through any delayed cleanup. */
   476	    if (owner->owns_pci) nv_rs_pci_put(owner->pci);
   477	    if (atomic_dec_and_test(&pending_owners)) wake_up_all(&owner_wait);
   478	    kfree(owner);
   479	}
   480	static void schedule_retry(void *opaque)
   481	{
   482	    struct nv_rs_gpu_owner *owner = opaque;
   483	    atomic_inc(&cleanup_retries);
   484	    pr_warn_ratelimited("nvidia_rs: retaining removed GPU for cleanup retry\n");
   485	    queue_delayed_work(cleanup_queue, &owner->retry, msecs_to_jiffies(100));
   486	}
   487	static void retry_worker(struct work_struct *work)
   488	{
   489	    struct nv_rs_gpu_owner *owner = container_of(to_delayed_work(work), struct nv_rs_gpu_owner, retry);
   490	    /* This call may destroy owner and work; no access after handoff. */
   491	    nv_rs_gpu_retry_cleanup(owner->gpu);
   492	}
   493	int nv_rs_gpu_owner_queue_init(void)
   494	{
   495	    cleanup_queue = alloc_ordered_workqueue("nvidia_rs_cleanup", WQ_MEM_RECLAIM);
   496	    return cleanup_queue ? 0 : -ENOMEM;
   497	}
   498	void nv_rs_gpu_owner_queue_destroy(void)
   499	{
   500	    /* External GPU leases pin this module, but the driver's base reference
   501	     * must not: idle bound devices still need to reach PCI remove at unload.
   502	     * PCI unregister has stopped new owners before this call. Retained base
   503	     * cleanup can still have a delayed timer during MODULE_STATE_GOING, so
   504	     * wait for owners before destroying the queue; destroy_workqueue alone
   505	     * cannot drain delayed work whose timer has not yet queued the work.
   506	     * The final destroy also joins a worker finishing after the zero wakeup. */
   507	    if (cleanup_queue) {
   508	        wait_event(owner_wait, atomic_read(&pending_owners) == 0);
   509	        destroy_workqueue(cleanup_queue);
   510	        cleanup_queue = NULL;
   511	    }
   512	}
   513	int nv_rs_gpu_owner_create(struct nv_rs_pci *pci, const struct nv_rs_probe_info *info,
   514	        struct nv_rs_gpu_owner **result)
   515	{
   516	    struct nv_rs_gpu_owner *owner;
   517	    struct device *device;
   518	    struct pci_dev *pdev;
   519	    int error;
   520	    if (!result || !pci || !info || !cleanup_queue) return -EINVAL;
   521	    *result = NULL;
   522	    if (nv_rs_gpu_state_align() > ARCH_KMALLOC_MINALIGN || nv_rs_gpu_state_size() > 65536) return -EINVAL;
   523	    owner = kzalloc(sizeof(*owner), GFP_KERNEL);
   524	    if (!owner) return -ENOMEM;
   525	    owner->pci = pci;
   526	    mutex_init(&owner->operation);
   527	    mutex_init(&owner->runtime_lock);
   528	    atomic_set(&owner->operation_waiters,0);
   529	    INIT_DELAYED_WORK(&owner->retry, retry_worker);
   530	    owner->gpu = kzalloc(nv_rs_gpu_state_size(), GFP_KERNEL);
   531	    if (!owner->gpu) { kfree(owner); return -ENOMEM; }
   532	    error = nv_rs_gpu_prepare_owned(pci, info, owner->gpu, owner, destroy_owner, schedule_retry, lock_operation, unlock_operation);
   533	    if (error) { kfree(owner->gpu); kfree(owner); return error; }
   534	    atomic_inc(&pending_owners);
   535	    device=nv_rs_pci_device(pci);
   536	    if (!device) error=-ENODEV;
   537	    else {
   538	        pdev=to_pci_dev(device);
   539	        error=nv_rs_gpu_set_probe_identity(owner->gpu,(u32)pci_domain_nr(pdev->bus),
   540	                pdev->bus->number,PCI_SLOT(pdev->devfn),PCI_FUNC(pdev->devfn),pdev->is_virtfn?1:0);
   541	    }
   542	    if (!error) error=nv_rs_gpu_registry_publish(owner->gpu,pci,&owner->key);
   543	    if (error) {
   544	        /* No registry publication on failure. Retain partial cleanup as usual,
   545	         * while leaving the incoming PCI reference owned by the caller. */
   546	        nv_rs_gpu_release_driver(owner->gpu);
   547	        return error;
   548	    }
   549	    owner->registered=true;owner->owns_pci=true;
   550	    *result = owner;
   551	    return 0;
   552	}
   553	void *nv_rs_gpu_owner_state(struct nv_rs_gpu_owner *owner) { return owner->gpu; }
   554	struct nv_rs_pci *nv_rs_gpu_owner_pci_get(struct nv_rs_gpu_owner *owner)
   555	{
   556	    if (!owner || !owner->pci)
   557	        return NULL;
   558	    return nv_rs_pci_get(owner->pci) ? owner->pci : NULL;
   559	}
   560	
   561	static int open_gpu(struct inode *inode, struct file *file)
   562	{
   563	    struct miscdevice *device = file->private_data;
   564	    struct nv_rs_gpu_owner *owner = container_of(device, struct nv_rs_gpu_owner, open_device);
   565	
   566	    /* misc_open holds its registration lock through this callback.
   567	     * Remove joins the callback before retiring and freeing the owner. */
   568	    return nv_rs_gpu_first_open(&owner->key);
   569	}
   570	
   571	static const struct file_operations gpu_open_operations = {
   572	    .owner = THIS_MODULE,
   573	    .open = open_gpu,
   574	    /* Match stock 580.178.04 nvidia_fops: omit .llseek (NULL -> -ESPIPE on all kernels). */
   575	};
   576	
   577	int nv_rs_gpu_owner_register_open(struct nv_rs_gpu_owner *owner)
   578	{
   579	    struct device *device = nv_rs_pci_device(owner->pci);
   580	    int error;
   581	
   582	    if (!device)
   583	        return -ENODEV;
   584	    if (!owner->registered || owner->open_device.name)
   585	        return -EINVAL;
   586	    owner->open_device.name = kasprintf(GFP_KERNEL, "nvidia-rs-%s", dev_name(device));
   587	    if (!owner->open_device.name)
   588	        return -ENOMEM;
   589	    owner->open_device.parent = device;
   590	    owner->open_device.minor = MISC_DYNAMIC_MINOR;
   591	    owner->open_device.mode = 0600;
   592	    owner->open_device.fops = &gpu_open_operations;
   593	    error = misc_register(&owner->open_device);

exec
/bin/bash -lc "git grep -nE 'has_active_session|any_active_session|teardown_(all_gsp_sessions|gsp_rm)|GSP_SESSIONS|park_r595\\(|nv_rs_rm_api_lock\\(|nv_rs_gpu_first_open\\(' -- '*.rs' '*.c'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
kernel-open/nvidia/gpu_owner.c:176:    int err = nv_rs_gpu_first_open(&owner->key);
kernel-open/nvidia/gpu_owner.c:237:    nv_rs_rm_api_lock();
kernel-open/nvidia/gpu_owner.c:436:void nv_rs_rm_api_lock(void) { mutex_lock(&rm_api); }
kernel-open/nvidia/gpu_owner.c:568:    return nv_rs_gpu_first_open(&owner->key);
src/nvidia/kernel/adapter_start.rs:27:    fn nv_rs_rm_api_lock();
src/nvidia/kernel/adapter_start.rs:54:        nv_rs_rm_api_lock();
src/nvidia/kernel/adapter_start.rs:1711:pub unsafe extern "C" fn nv_rs_gpu_first_open(key: *const gpu_registry::Key) -> i32 {
src/nvidia/kernel/gsp_bringup.rs:75:const MAX_GSP_SESSIONS: usize = 8;
src/nvidia/kernel/gsp_bringup.rs:1467:            park_r595(self.gpu_id, owned, dma, true);
src/nvidia/kernel/gsp_bringup.rs:1571:    sessions: [LiveGspSession; MAX_GSP_SESSIONS],
src/nvidia/kernel/gsp_bringup.rs:1577:            sessions: [const { LiveGspSession::empty() }; MAX_GSP_SESSIONS],
src/nvidia/kernel/gsp_bringup.rs:1688:static mut GSP_SESSIONS: GspSessionPool = GspSessionPool::new();
src/nvidia/kernel/gsp_bringup.rs:1785:fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
src/nvidia/kernel/gsp_bringup.rs:1808:pub fn has_active_session(gpu_id: u32) -> bool {
src/nvidia/kernel/gsp_bringup.rs:1809:    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_active(gpu_id) }
src/nvidia/kernel/gsp_bringup.rs:1816:    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_session(gpu_id) }
src/nvidia/kernel/gsp_bringup.rs:1820:pub fn any_active_session() -> bool {
src/nvidia/kernel/gsp_bringup.rs:1821:    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).any_active() }
src/nvidia/kernel/gsp_bringup.rs:1826:pub fn teardown_gsp_rm(gpu_id: u32) {
src/nvidia/kernel/gsp_bringup.rs:1827:    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
src/nvidia/kernel/gsp_bringup.rs:1843:        fn nv_rs_rm_api_lock();
src/nvidia/kernel/gsp_bringup.rs:1847:    if !has_active_session(gpu_id) {
src/nvidia/kernel/gsp_bringup.rs:1853:    unsafe { nv_rs_rm_api_lock() };
src/nvidia/kernel/gsp_bringup.rs:1860:        teardown_gsp_rm(gpu_id);
src/nvidia/kernel/gsp_bringup.rs:1867:pub fn teardown_all_gsp_sessions() {
src/nvidia/kernel/gsp_bringup.rs:1868:    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
src/nvidia/kernel/gsp_bringup.rs:1890:    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
src/nvidia/kernel/gsp_bringup.rs:2260:    park_r595(gpu_id, ws, dma, false);
src/nvidia/kernel/gsp_bringup.rs:2785:        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
src/nvidia/kernel/gsp_bringup.rs:3188:            park_r595(gpu_id, ws, dma, true);
src/nvidia/kernel/gsp_bringup.rs:3196:            park_r595(gpu_id, ws, dma, true);
src/nvidia/kernel/gsp_bringup.rs:3218:                park_r595(gpu_id, ws, dma, true);
src/nvidia/kernel/gsp_bringup.rs:3235:        park_r595(gpu_id, ws, dma, true);
src/nvidia/kernel/gsp_bringup.rs:3262:    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
src/nvidia/kernel/gsp_bringup.rs:3265:        park_r595(gpu_id, ws, dma, true);
src/nvidia/kernel/gsp_bringup.rs:3497:            let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
src/nvidia/kernel/modeset_ffi.rs:19:    fn nv_rs_rm_api_lock();
src/nvidia/kernel/modeset_ffi.rs:35:        nv_rs_rm_api_lock();
src/nvidia/kernel/rmapi_node.rs:816:        if crate::gsp_bringup::has_active_session(gpu_id) {
src/nvidia/kernel/rmapi_node.rs:817:            crate::gsp_bringup::teardown_gsp_rm(gpu_id);
src/nvidia/kernel/rmapi_node.rs:1536:        if crate::gsp_bringup::any_active_session()
src/nvidia/kernel/rmapi_node.rs:1644:            crate::gsp_bringup::teardown_all_gsp_sessions();
src/nvidia/kernel/rmapi_node.rs:1838:        if freed > 0 && crate::gsp_bringup::has_active_session(gpu_id) {
src/nvidia/kernel/rmapi_node.rs:1839:            crate::gsp_bringup::teardown_gsp_rm(gpu_id);
src/nvidia/kernel/uvm_interface_ffi.rs:27:    fn nv_rs_rm_api_lock();
src/nvidia/kernel/uvm_interface_ffi.rs:42:        nv_rs_rm_api_lock();
src/nvidia/kernel/uvm_interface_ffi.rs:1633:/// Scratch buffer in `.bss` (guarded by `nv_rs_rm_api_lock()`) to keep every kernel

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/rmapi_node.rs | sed -n '784,836p;1515,1565p;1618,1661p;1803,1853p'
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1396,1496p;1580,1689p;1700,1824p;2756,2804p;3128,3180p;3270,3287p;3488,3526p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   784	    main_ctx_size: u64,
   785	) {
   786	    extern "C" {
   787	        fn nv_rs_pci_gpu_id(pci: *mut core::ffi::c_void) -> u32;
   788	    }
   789	    let node_ptr = RMAPI_NODE_PTR;
   790	    if node_ptr.is_null() {
   791	        return;
   792	    }
   793	    let node = &mut *node_ptr;
   794	    let gpu_id = nv_rs_pci_gpu_id(pci);
   795	    if gpu_id == u32::MAX {
   796	        return;
   797	    }
   798	    if let Some(facts) = node.gpus.facts_mut(gpu_id) {
   799	        facts.video = Some(nv_rs_core::rmapi::memory::VideoRegion {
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
   828	}
   829	
   830	/// Issues an exact GV100 GPU MMU TLB invalidate (`0x100cb8/0x100cec/0x100cbc`) + FB flush
   831	/// on `gpu_id` (or all active GPUs if `gpu_id == 0`).
   832	#[cfg(not(nv_rs_edu_guest))]
   833	pub(crate) unsafe fn flush_gpu_tlb(gpu_id: u32, pdb_phys: u64) {
   834	    (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).flush_gpu_tlb(gpu_id, pdb_phys);
   835	}
   836	
  1515	        || (params.is_null() && params_length != 0)
  1516	        || (nested.is_null() && nested_length != 0)
  1517	        || writes.is_null()
  1518	        || write_count.is_null()
  1519	    {
  1520	        return EINVAL;
  1521	    }
  1522	    ptr::write(write_count, 0);
  1523	    let top = block(top, top_length);
  1524	    if escape == ESC_CHECK_VERSION_STR {
  1525	        // rm_perform_version_check; nv.c accepts it on the control node only.
  1526	        return if control_node {
  1527	            protocol::version_check(top)
  1528	        } else {
  1529	            EINVAL
  1530	        };
  1531	    }
  1532	    #[cfg(not(nv_rs_edu_guest))]
  1533	    {
  1534	        let params_slice = block(params, params_length);
  1535	        // Turing–Blackwell live GSP-RM RPC forwarding (`ALLOC`/`CONTROL`/`FREE`/`DUP_OBJECT`/`MAP_MEMORY_DMA`).
  1536	        if crate::gsp_bringup::any_active_session()
  1537	            && matches!(escape, 0x29 | 0x2a | 0x2b | 0x34 | 0x57)
  1538	            && crate::gsp_bringup::forward_escape(0, escape, top, params_slice).is_some()
  1539	        {
  1540	            return 0;
  1541	        }
  1542	        if escape == 0x2a && top.len() >= 32 {
  1543	            let cmd = u32::from_le_bytes([top[8], top[9], top[10], top[11]]);
  1544	            if cmd == 0x2080_1702 {
  1545	                (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).service_all_interrupts();
  1546	            } else if let Some(st) =
  1547	                (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).handle_pmu_mig_control(0, cmd, params_slice)
  1548	            {
  1549	                let b = st.0.to_le_bytes();
  1550	                top[28] = b[0];
  1551	                top[29] = b[1];
  1552	                top[30] = b[2];
  1553	                top[31] = b[3];
  1554	                return 0;
  1555	            }
  1556	        }
  1557	    }
  1558	    let call = Call {
  1559	        caller: Caller {
  1560	            owner,
  1561	            pid: 0,
  1562	            admin,
  1563	            gpu_access,
  1564	            pinned: false,
  1565	        },
  1618	/// `top` holds `top_length` bytes.
  1619	#[no_mangle]
  1620	pub unsafe extern "C" fn nv_rs_rmapi_copy_fault(
  1621	    escape: u32,
  1622	    top: *mut u8,
  1623	    top_length: usize,
  1624	    output: bool,
  1625	) -> i32 {
  1626	    if top.is_null() || top_length > TOP_MAX {
  1627	        return EINVAL;
  1628	    }
  1629	    Node::copy_fault(escape, block(top, top_length), output)
  1630	}
  1631	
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
  1656	    {
  1657	        (&mut *node).close_with(&mut KernelOs, owner) as i32
  1658	    }
  1659	}
  1660	
  1661	/// A file of the device node `minor` was opened; the first one attaches the GPU.
  1803	/// Returns `false` when `gsp_abi_ver` is neither `580` nor `620`; the active ABI is
  1804	/// then left unchanged, so an out-of-range `gsp_abi` module parameter keeps the
  1805	/// default framing instead of silently selecting the 620 wire protocol.
  1806	#[no_mangle]
  1807	pub extern "C" fn nv_rs_rmapi_set_gsp_abi(gsp_abi_ver: u32) -> bool {
  1808	    #[cfg(not(nv_rs_edu_guest))]
  1809	    {
  1810	        match nv_rs_core::gpu::gsp_rpc::GspAbiVersion::from_module_param(gsp_abi_ver) {
  1811	            Some(abi) => {
  1812	                crate::gsp_bringup::set_gsp_abi(abi);
  1813	                true
  1814	            }
  1815	            None => false,
  1816	        }
  1817	    }
  1818	    #[cfg(nv_rs_edu_guest)]
  1819	    {
  1820	        let _ = gsp_abi_ver;
  1821	        true
  1822	    }
  1823	}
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
  1851	    target_registered: bool,
  1852	    same_file: bool,
  1853	) -> u32 {
  1396	
  1397	    /// R595 live session: `kgspUnloadRm` over `msgq` (no RPC once fatal), FSP clock-boost
  1398	    /// disable, then release on a valid halt or park otherwise (bus mastering cleared,
  1399	    /// recovery latched), exactly as the boot path decides.
  1400	    #[inline(never)]
  1401	    fn teardown_r595(&mut self) {
  1402	        // Withdraw the link before the DMA context it points into moves out of the slot
  1403	        // (Codex round 10, J2): from here only the local `dma` is used.
  1404	        let link = self.engine.r595;
  1405	        self.engine.r595 = R595Link::NONE;
  1406	        let ws = self.workspace;
  1407	        let Some(mut dma) = self.dma.take() else {
  1408	            return;
  1409	        };
  1410	        let mut host = GspPciHost {
  1411	            pci: self.pci,
  1412	            reg_save_area: [0; 8],
  1413	            queue: None,
  1414	        };
  1415	        let mut rpc = link.rpc;
  1416	        let unloaded = {
  1417	            let (q, elem, queue, pages) = unsafe {
  1418	                (
  1419	                    &mut (*ws).r595_q,
  1420	                    &mut (*ws).r595_elem,
  1421	                    (*ws).r595_queue.as_ref(),
  1422	                    &(*ws).r595_queue_pages,
  1423	                )
  1424	            };
  1425	            let mut mem = DmaQueueMem {
  1426	                dma: &mut dma,
  1427	                buf: queue,
  1428	                pages,
  1429	                len: (R595_QUEUE_PAGES as usize) * 0x1000,
  1430	            };
  1431	            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  1432	                &mut host,
  1433	                q,
  1434	                &mut mem,
  1435	                elem,
  1436	                &mut rpc,
  1437	                nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  1438	            )
  1439	        };
  1440	        if link.clock_boost {
  1441	            let _ = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  1442	                &mut host,
  1443	                unsafe { &mut (*ws).r595_fsp_pkt },
  1444	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  1445	            );
  1446	        }
  1447	        if rpc.fatal {
  1448	            r595_latch_recovery(self.gpu_id);
  1449	        }
  1450	        let note_val = match unloaded.status {
  1451	            Ok(()) => 0,
  1452	            Err(s) => 0x8000_0000 | s.0,
  1453	        };
  1454	        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1455	        let decision =
  1456	            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
  1457	        let owned = HeapWorkspace(unsafe { NonNull::new_unchecked(ws) });
  1458	        self.workspace = ptr::null_mut();
  1459	        self.engine.r595 = R595Link::NONE;
  1460	        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  1461	            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
  1462	        } else {
  1463	            if unsafe { nv_rs_bus_master_off(self.pci) } != 0 {
  1464	                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  1465	            }
  1466	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  1467	            park_r595(self.gpu_id, owned, dma, true);
  1468	        }
  1469	        self.active = false;
  1470	        self.gpu_id = 0;
  1471	        self.pci = ptr::null_mut();
  1472	    }
  1473	
  1474	    #[inline(never)]
  1475	    fn teardown(&mut self) {
  1476	        if self.active && !self.engine.r595.ws.is_null() && !self.pci.is_null() {
  1477	            self.teardown_r595();
  1478	            return;
  1479	        }
  1480	        if self.active && !self.pci.is_null() && !self.workspace.is_null() {
  1481	            let queue = match (
  1482	                self.dma.as_mut(),
  1483	                self.cmdq_dma.as_ref(),
  1484	                self.msgq_dma.as_ref(),
  1485	            ) {
  1486	                (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
  1487	                    dma,
  1488	                    cmdq,
  1489	                    msgq,
  1490	                }),
  1491	                _ => None,
  1492	            };
  1493	            let mut host = GspPciHost {
  1494	                pci: self.pci,
  1495	                reg_save_area: [0; 8],
  1496	                queue,
  1580	
  1581	    fn by_gpu_mut(&mut self, gpu_id: u32) -> Option<&mut LiveGspSession> {
  1582	        if gpu_id == 0 {
  1583	            self.sessions.iter_mut().find(|s| s.active)
  1584	        } else {
  1585	            self.sessions
  1586	                .iter_mut()
  1587	                .find(|s| s.active && s.gpu_id == gpu_id)
  1588	        }
  1589	    }
  1590	
  1591	    fn any_active(&self) -> bool {
  1592	        self.sessions.iter().any(|s| s.active)
  1593	    }
  1594	
  1595	    fn has_active(&self, gpu_id: u32) -> bool {
  1596	        self.sessions
  1597	            .iter()
  1598	            .any(|s| s.active && (gpu_id == 0 || s.gpu_id == gpu_id))
  1599	    }
  1600	
  1601	    /// Exact lookup: unlike [`Self::has_active`], `0` is a real GPU id and not a wildcard.
  1602	    fn has_session(&self, gpu_id: u32) -> bool {
  1603	        self.sessions.iter().any(|s| s.active && s.gpu_id == gpu_id)
  1604	    }
  1605	
  1606	    #[inline(never)]
  1607	    #[allow(clippy::too_many_arguments)]
  1608	    fn install(
  1609	        &mut self,
  1610	        gpu_id: u32,
  1611	        pci: *mut c_void,
  1612	        family: ArchFamily,
  1613	        indices: RingIndices,
  1614	        mut dma: LinuxDma,
  1615	        wpr_dma: DmaBuffer,
  1616	        cmdq_dma: DmaBuffer,
  1617	        msgq_dma: DmaBuffer,
  1618	        mut workspace: HeapWorkspace,
  1619	    ) -> Result<(), i32> {
  1620	        if let Some(existing) = self
  1621	            .sessions
  1622	            .iter_mut()
  1623	            .find(|s| s.active && s.gpu_id == gpu_id)
  1624	        {
  1625	            existing.teardown();
  1626	        }
  1627	        let Some(slot) = self.sessions.iter_mut().find(|s| !s.active) else {
  1628	            // No slot will take these buffers. The GPU has already booted, so its GSP is
  1629	            // running with these addresses: stop it first, exactly as the non-install path
  1630	            // does. `DmaBuffer` has no `Drop`, so whatever cannot be released safely is
  1631	            // leaked deliberately rather than freed under a live engine.
  1632	            let engine_stopped = if pci.is_null() || !reset_gsp_falcon_applies_to(family) {
  1633	                false
  1634	            } else {
  1635	                let mut host = GspPciHost {
  1636	                    pci,
  1637	                    reg_save_area: [0; 8],
  1638	                    queue: None,
  1639	                };
  1640	                reset_gsp_falcon(&mut host).is_ok()
  1641	            };
  1642	            if engine_stopped {
  1643	                let state = workspace.as_mut();
  1644	                if let Some(b) = state.bootloader_dma.take() {
  1645	                    b.release(&mut dma);
  1646	                }
  1647	                if let Some(b) = state.crash_report_dma.take() {
  1648	                    b.release(&mut dma);
  1649	                }
  1650	                if let Some(b) = state.signature_dma.take() {
  1651	                    b.release(&mut dma);
  1652	                }
  1653	                if let Some(b) = state.radix3_dma.take() {
  1654	                    b.release(&mut dma);
  1655	                }
  1656	                release_radix3_data(&mut state.radix3_data, &mut dma);
  1657	                msgq_dma.release(&mut dma);
  1658	                cmdq_dma.release(&mut dma);
  1659	                wpr_dma.release(&mut dma);
  1660	                let _ = dma.close_in_place();
  1661	            }
  1662	            return Err(-12);
  1663	        };
  1664	        slot.active = true;
  1665	        slot.gpu_id = gpu_id;
  1666	        slot.pci = pci;
  1667	        slot.family = family;
  1668	        slot.engine = GspRpcEngine::new(indices, GSP_RPC_POLL_ITERS);
  1669	        {
  1670	            let state = workspace.as_mut();
  1671	            slot.radix3_dma = state.radix3_dma.take();
  1672	            for (dst, src) in slot.radix3_data.iter_mut().zip(state.radix3_data.iter_mut()) {
  1673	                *dst = src.take();
  1674	            }
  1675	            slot.signature_dma = state.signature_dma.take();
  1676	            slot.crash_report_dma = state.crash_report_dma.take();
  1677	            slot.bootloader_dma = state.bootloader_dma.take();
  1678	        }
  1679	        slot.workspace = workspace.into_raw();
  1680	        slot.dma = Some(dma);
  1681	        slot.wpr_dma = Some(wpr_dma);
  1682	        slot.cmdq_dma = Some(cmdq_dma);
  1683	        slot.msgq_dma = Some(msgq_dma);
  1684	        Ok(())
  1685	    }
  1686	}
  1687	
  1688	static mut GSP_SESSIONS: GspSessionPool = GspSessionPool::new();
  1689	
  1700	    /// device was proven quiet (cleanup pending; Codex K6). Both block a new boot of
  1701	    /// this GPU while the slot is held.
  1702	    reset_required: bool,
  1703	    workspace: *mut GspWorkspace,
  1704	    dma: Option<LinuxDma>,
  1705	}
  1706	
  1707	const MAX_PARKED_R595: usize = 4;
  1708	static mut R595_PARKED: [ParkedR595; MAX_PARKED_R595] = [const {
  1709	    ParkedR595 {
  1710	        gpu_id: 0,
  1711	        active: false,
  1712	        reset_required: false,
  1713	        workspace: ptr::null_mut(),
  1714	        dma: None,
  1715	    }
  1716	}; MAX_PARKED_R595];
  1717	
  1718	/// GPUs that need a reset before another R595 boot (`gpu_id + 1`; 0 = free slot). Kept
  1719	/// apart from the parking table so the latch survives even when no parking slot is left;
  1720	/// an overflow refuses every R595 boot.
  1721	static R595_RECOVERY: [core::sync::atomic::AtomicU32; 16] =
  1722	    [const { core::sync::atomic::AtomicU32::new(0) }; 16];
  1723	static R595_RECOVERY_OVERFLOW: core::sync::atomic::AtomicBool =
  1724	    core::sync::atomic::AtomicBool::new(false);
  1725	/// One R595 boot at a time, claimed before the firmware request: serialises the latch
  1726	/// check, the boot and `R595_PARKED` across GPUs and entry paths.
  1727	static R595_BOOT_BUSY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
  1728	
  1729	struct R595BootClaim;
  1730	
  1731	impl R595BootClaim {
  1732	    fn take() -> Option<Self> {
  1733	        use core::sync::atomic::Ordering;
  1734	        R595_BOOT_BUSY
  1735	            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
  1736	            .ok()
  1737	            .map(|_| Self)
  1738	    }
  1739	}
  1740	
  1741	impl Drop for R595BootClaim {
  1742	    fn drop(&mut self) {
  1743	        R595_BOOT_BUSY.store(false, core::sync::atomic::Ordering::Release);
  1744	    }
  1745	}
  1746	
  1747	/// Latches "reset required" for `gpu_id`.
  1748	fn r595_latch_recovery(gpu_id: u32) {
  1749	    use core::sync::atomic::Ordering;
  1750	    let key = gpu_id.wrapping_add(1);
  1751	    if R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key) {
  1752	        return;
  1753	    }
  1754	    for s in R595_RECOVERY.iter() {
  1755	        if s.compare_exchange(0, key, Ordering::AcqRel, Ordering::Acquire).is_ok() {
  1756	            return;
  1757	        }
  1758	    }
  1759	    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
  1760	}
  1761	
  1762	/// Whether `gpu_id` needs a reset before any new R595 boot.
  1763	fn r595_recovery_required(gpu_id: u32) -> bool {
  1764	    use core::sync::atomic::Ordering;
  1765	    let key = gpu_id.wrapping_add(1);
  1766	    R595_RECOVERY_OVERFLOW.load(Ordering::Acquire)
  1767	        || R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key)
  1768	        || r595_cleanup_pending(gpu_id)
  1769	}
  1770	
  1771	/// Whether `gpu_id` still has parked R595 memory (either reason). Callers hold the R595
  1772	/// boot claim.
  1773	fn r595_cleanup_pending(gpu_id: u32) -> bool {
  1774	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| p.active && p.gpu_id == gpu_id) }
  1775	}
  1776	
  1777	/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
  1778	fn r595_park_slot_free() -> bool {
  1779	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| !p.active) }
  1780	}
  1781	
  1782	/// Keeps `ws` and `dma` alive for `gpu_id`. With no free slot they are leaked on purpose
  1783	/// (still never freed under a possibly live device).
  1784	#[inline(never)]
  1785	fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
  1786	    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
  1787	    let slot = parked.iter_mut().find(|p| !p.active);
  1788	    if reset_required || slot.is_none() {
  1789	        // With no slot left nothing else would block a new boot of this GPU.
  1790	        r595_latch_recovery(gpu_id);
  1791	    }
  1792	    match slot {
  1793	        Some(slot) => {
  1794	            slot.gpu_id = gpu_id;
  1795	            slot.active = true;
  1796	            slot.reset_required = reset_required;
  1797	            slot.workspace = ws.into_raw();
  1798	            slot.dma = Some(dma);
  1799	        }
  1800	        None => {
  1801	            let _ = ws.into_raw();
  1802	            mem::forget(dma);
  1803	        }
  1804	    }
  1805	}
  1806	
  1807	/// Returns `true` if `gpu_id` (or any GPU when `gpu_id == 0`) has an active live GSP-RM RPC session.
  1808	pub fn has_active_session(gpu_id: u32) -> bool {
  1809	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_active(gpu_id) }
  1810	}
  1811	
  1812	/// Returns `true` if `gpu_id` (exact match, `0` included) has an active live GSP-RM
  1813	/// session. `nv_rs_gpu_first_open` uses it to reuse a session instead of booting GSP a
  1814	/// second time for a GPU that already owns one.
  1815	pub fn has_session_for(gpu_id: u32) -> bool {
  1816	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_session(gpu_id) }
  1817	}
  1818	
  1819	/// Returns `true` if any Turing–Blackwell GPU has an active live GSP-RM RPC session.
  1820	pub fn any_active_session() -> bool {
  1821	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).any_active() }
  1822	}
  1823	
  1824	/// Sends `UNLOADING_GUEST_DRIVER` (`0x2f`) and tears down the live GSP-RM session for `gpu_id`.
  2756	    fw_family: GspFirmwareChipFamily,
  2757	    family: ArchFamily,
  2758	    loaded: &LoadedGspFirmware,
  2759	    level: u32,
  2760	    phase: &mut R595Phase,
  2761	) -> Result<(), i32> {
  2762	    let pci = lease.pci_token();
  2763	    let Some(class) = GspBootstrapClass::from_fw_family(fw_family) else {
  2764	        return Err(-95);
  2765	    };
  2766	    let _ = class;
  2767	    if !r595_bootstrap_available(fw_family) {
  2768	        return Err(-95);
  2769	    }
  2770	    // A previous boot left memory the device may still address: never re-enable mastering
  2771	    // or boot again until the GPU has been reset (stock marks it for recovery as well).
  2772	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  2773	    if r595_recovery_required(gpu_id) {
  2774	        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
  2775	    }
  2776	    // Every failure from here on may park the workspace and DMA context. Admit the boot
  2777	    // only if a parking slot is free, so a park never falls into the overflow path that
  2778	    // forgets its owner (Codex K3). The boot claim keeps it free until the boot returns.
  2779	    if !r595_park_slot_free() {
  2780	        return Err(-16);
  2781	    }
  2782	    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
  2783	    // anything is booted (the boot claim keeps it free until install).
  2784	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
  2785	        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
  2786	        if !pool.sessions.iter().any(|s| !s.active) {
  2787	            return Err(-12);
  2788	        }
  2789	    }
  2790	    let layout = SharedQueueLayout::silicon_default();
  2791	    *phase = R595Phase::Prepare;
  2792	    let mut ws = HeapWorkspace::allocate()?;
  2793	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2794	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2795	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2796	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2797	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2798	    if let Err(e) = prepared {
  2799	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2800	        return Err(e);
  2801	    }
  2802	
  2803	    *phase = R595Phase::PreBootChecks;
  2804	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  3128	        unloaded.status.map_err(status_errno)?;
  3129	        unsafe {
  3130	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  3131	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  3132	        }
  3133	        Ok(())
  3134	    })();
  3135	
  3136	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  3137	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  3138	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  3139	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  3140	    if let (Some(rpc), Ok(())) = (keep, &res) {
  3141	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  3142	        return Ok(());
  3143	    }
  3144	    if res.is_ok() {
  3145	        *phase = R595Phase::Teardown;
  3146	    }
  3147	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  3148	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  3149	    // stock attempts it and only logs a failure.
  3150	    if clock_boost {
  3151	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  3152	            let mut host = R595Host {
  3153	                regs: &mut guard,
  3154	                reg_save_area: [0; 8],
  3155	            };
  3156	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  3157	                &mut host,
  3158	                &mut ws.as_mut().r595_fsp_pkt,
  3159	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  3160	            )
  3161	            .is_err()
  3162	            {
  3163	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  3164	            }
  3165	        } else {
  3166	            // The register lock was not available: clock boost was left enabled.
  3167	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  3168	        }
  3169	    }
  3170	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  3171	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  3172	    let _ = touched;
  3173	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  3174	        cot_sent,
  3175	        halted,
  3176	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  3177	        cot_sent && !halted && stop_gsp_engine(lease, family),
  3178	    );
  3179	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  3180	        // Before anything the device might address is freed or retargeted, the function
  3270	    slot.family = family;
  3271	    slot.engine = GspRpcEngine::new(RingIndices::new(GSP_RING_PAGES), GSP_RPC_POLL_ITERS);
  3272	    slot.workspace = ws.into_raw();
  3273	    slot.dma = Some(dma);
  3274	    let dma_ptr: *mut LinuxDma = match slot.dma.as_mut() {
  3275	        Some(d) => d,
  3276	        None => ptr::null_mut(),
  3277	    };
  3278	    slot.engine.r595 = R595Link {
  3279	        ws: slot.workspace,
  3280	        dma: dma_ptr,
  3281	        rpc,
  3282	        clock_boost,
  3283	    };
  3284	    slot.active = true;
  3285	}
  3286	
  3287	/// Executes the Turing–Blackwell GSP-RM firmware loader and boot handshake pipeline:
  3488	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  3489	        }
  3490	        Ok(outcome)
  3491	    })();
  3492	
  3493	    match outcome_res {
  3494	        Ok(outcome) if level >= 9 => {
  3495	            let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  3496	            let _publish = SessionPublishGuard::acquire();
  3497	            let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  3498	            if let Err(e) = pool.install(
  3499	                gpu_id,
  3500	                pci,
  3501	                family,
  3502	                outcome.indices,
  3503	                dma,
  3504	                wpr_dma,
  3505	                cmdq_dma,
  3506	                msgq_dma,
  3507	                ws,
  3508	            ) {
  3509	                return Err(e);
  3510	            }
  3511	            // Push Dynamic BAR1 P2P + unprivileged profiling + optional ECC disable registry table.
  3512	            if let Some(session) = pool
  3513	                .sessions
  3514	                .iter_mut()
  3515	                .find(|s| s.active && s.gpu_id == gpu_id)
  3516	            {
  3517	                if !session.workspace.is_null() {
  3518	                    let ws = unsafe { &mut *session.workspace };
  3519	                    let reg_cfg = nv_rs_core::gpu::gsp_rpc::GspUnlockRegistryConfig {
  3520	                        enable_resizable_bar: true,
  3521	                        enable_dyn_bar1_p2p: unsafe { nv_rs_dyn_bar1_p2p() },
  3522	                        unpriv_profiling: unsafe { nv_rs_unpriv_profiling() },
  3523	                        disable_ecc: unsafe { nv_rs_disable_ecc() },
  3524	                    };
  3525	                    if let Ok(reg_len) = nv_rs_core::gpu::gsp_rpc::pack_unlock_registry(
  3526	                        reg_cfg,

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/pci_driver.c | sed -n '138,331p'
nl -ba kernel-open/nvidia/rmapi_node.c | sed -n '1098,1164p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba src/nvidia/kernel/adapter_start.rs | sed -n '44,69p;1690,1795p'
nl -ba src/nvidia/kernel/modeset_ffi.rs | sed -n '14,170p'
grep -nE 'api_lock|ApiGuard|kernel_open|kernel_close|rmapi_' src/nvidia/kernel/{modeset_ffi,uvm_interface_ffi}.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   138	    struct nv_rs_gpu_owner *owner = pci_get_drvdata(pdev);
   139	    void *gpu;
   140	    u32 gpu_id = 0;
   141	    int decision;
   142	
   143	    if (!owner)
   144	        return 0;
   145	    gpu = nv_rs_gpu_owner_state(owner);
   146	    decision = nv_rs_gpu_pm_suspend_begin(gpu, action,
   147	                                          nv_rs_runtime_engines(), &gpu_id);
   148	    if (decision < 0)
   149	        return -EIO;
   150	    if (decision == 0) {
   151	        if (action == NV_RS_PM_ACTION_STANDBY)
   152	            pci_save_state(pdev);
   153	        return 0;
   154	    }
   155	
   156	    /* Notify modeset first (nv.c:4527), then quiesce runtime engines/channels. */
   157	    nv_rs_modeset_notify_suspend(gpu_id);
   158	    if (nv_rs_gpu_pm_verify_alive(gpu) == 0)
   159	        nv_rs_gpu_owner_runtime_stop(owner);
   160	    else
   161	        dev_warn(dev, "GPU appears lost during PM suspend; skipping engine teardown\n");
   162	
   163	    pci_save_state(pdev);
   164	    pci_disable_device(pdev);
   165	    pci_set_power_state(pdev, PCI_D3hot);
   166	    return 0;
   167	}
   168	
   169	static int nv_rs_pm_do_resume(struct device *dev)
   170	{
   171	    struct pci_dev *pdev = to_pci_dev(dev);
   172	    struct nv_rs_gpu_owner *owner = pci_get_drvdata(pdev);
   173	    void *gpu;
   174	    u32 flags = 0;
   175	    u32 gpu_id = 0;
   176	    int decision, error;
   177	
   178	    if (!owner)
   179	        return 0;
   180	    gpu = nv_rs_gpu_owner_state(owner);
   181	    decision = nv_rs_gpu_pm_resume_begin(gpu, &flags, &gpu_id);
   182	    if (decision < 0)
   183	        return -EIO;
   184	    if (decision == 0)
   185	        return 0;
   186	
   187	    pci_set_power_state(pdev, PCI_D0);
   188	    pci_restore_state(pdev);
   189	    error = pci_enable_device_mem(pdev);
   190	    if (error) {
   191	        dev_err(dev, "pci_enable_device_mem failed on PM resume (%d)\n", error);
   192	        return -EIO;
   193	    }
   194	    pci_set_master(pdev);
   195	
   196	    error = nv_rs_gpu_pm_verify_alive(gpu);
   197	    if (error) {
   198	        dev_err(dev, "GPU BAR0 PMC_BOOT_0 verification failed on PM resume (%d)\n", error);
   199	        return -EIO;
   200	    }
   201	    if ((flags & NV_RS_PM_RESUME_RESTART_RUNTIME) && nv_rs_runtime_engines()) {
   202	        error = nv_rs_gpu_owner_runtime_start(owner);
   203	        if (error) {
   204	            dev_err(dev, "runtime engine bring-up failed on PM resume (%d)\n", error);
   205	            return -EIO;
   206	        }
   207	    }
   208	
   209	    nv_rs_gpu_pm_resume_finish(gpu);
   210	    /* Notify modeset after GPU and runtime engines are restored (nv.c:4590). */
   211	    nv_rs_modeset_notify_resume(gpu_id);
   212	    return 0;
   213	}
   214	
   215	static int nv_rs_pmops_suspend(struct device *dev)
   216	{
   217	    int error = nv_rs_pm_do_suspend(dev, NV_RS_PM_ACTION_STANDBY);
   218	    if (error) {
   219	        struct nv_rs_gpu_owner *owner = pci_get_drvdata(to_pci_dev(dev));
   220	        if (owner)
   221	            nv_rs_gpu_pm_suspend_rollback(nv_rs_gpu_owner_state(owner));
   222	        nv_rs_pm_do_resume(dev);
   223	    }
   224	    return error ? -EIO : 0;
   225	}
   226	
   227	static int nv_rs_pmops_resume(struct device *dev)
   228	{
   229	    return nv_rs_pm_do_resume(dev) ? -EIO : 0;
   230	}
   231	
   232	static int nv_rs_pmops_freeze(struct device *dev)
   233	{
   234	    int error = nv_rs_pm_do_suspend(dev, NV_RS_PM_ACTION_HIBERNATE);
   235	    if (error) {
   236	        struct nv_rs_gpu_owner *owner = pci_get_drvdata(to_pci_dev(dev));
   237	        if (owner)
   238	            nv_rs_gpu_pm_suspend_rollback(nv_rs_gpu_owner_state(owner));
   239	        nv_rs_pm_do_resume(dev);
   240	    }
   241	    return error ? -EIO : 0;
   242	}
   243	
   244	static int nv_rs_pmops_thaw(struct device *dev)
   245	{
   246	    (void)dev;
   247	    return 0;
   248	}
   249	
   250	static int nv_rs_pmops_poweroff(struct device *dev)
   251	{
   252	    (void)dev;
   253	    return 0;
   254	}
   255	
   256	static int nv_rs_pmops_restore(struct device *dev)
   257	{
   258	    return nv_rs_pm_do_resume(dev) ? -EIO : 0;
   259	}
   260	
   261	static int nv_rs_pmops_runtime_suspend(struct device *dev)
   262	{
   263	    struct pci_dev *pdev = to_pci_dev(dev);
   264	    struct nv_rs_gpu_owner *owner = pci_get_drvdata(pdev);
   265	    int decision;
   266	
   267	    if (!owner)
   268	        return 0;
   269	    decision = nv_rs_gpu_pm_runtime_suspend(nv_rs_gpu_owner_state(owner),
   270	                                            nv_rs_runtime_engines());
   271	    if (decision == -EAGAIN)
   272	        return -EAGAIN;
   273	    if (decision < 0)
   274	        return -EIO;
   275	    if (decision == 1) {
   276	        nv_rs_gpu_owner_runtime_stop(owner);
   277	        pci_save_state(pdev);
   278	        pci_disable_device(pdev);
   279	        pci_set_power_state(pdev, PCI_D3hot);
   280	    }
   281	    return 0;
   282	}
   283	
   284	static int nv_rs_pmops_runtime_resume(struct device *dev)
   285	{
   286	    struct pci_dev *pdev = to_pci_dev(dev);
   287	    struct nv_rs_gpu_owner *owner = pci_get_drvdata(pdev);
   288	    void *gpu;
   289	    u32 flags = 0;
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
  1098	}
  1099	
  1100	/* Device node. The open succeeds without engine initialization and attaches the GPU: it is
  1101	 * then listed as attached and device objects can be made on it, but only the controls that
  1102	 * need no engine state answer (see the implementation notes). The original runs the whole
  1103	 * adapter initialization here and fails the open without it. */
  1104	static int nv_rs_rmapi_gpu_open_file(struct inode *inode, struct file *file)
  1105	{
  1106	    /* misc_open left the miscdevice in private_data. */
  1107	    struct nv_rs_rmapi_gpu_node *node =
  1108	        container_of(file->private_data, struct nv_rs_rmapi_gpu_node, misc);
  1109	    int gpu = (int)(node - nv_rs_rmapi_gpu_nodes);
  1110	    struct nv_rs_rmapi_file *context = nv_rs_rmapi_context(gpu);
  1111	    struct nv_rs_gpu_owner *owner = NULL;
  1112	    int result;
  1113	    if (!context)
  1114	        return -ENOMEM;
  1115	    mutex_lock(&nv_rs_rmapi_lock);
  1116	    if (node->live)
  1117	        owner = node->owner;
  1118	    mutex_unlock(&nv_rs_rmapi_lock);
  1119	    if (owner && nv_rs_runtime_engines()) {
  1120	        result = nv_rs_gpu_owner_runtime_start(owner);
  1121	        if (result) {
  1122	            kfree(context);
  1123	            return result;
  1124	        }
  1125	    }
  1126	    mutex_lock(&nv_rs_rmapi_lock);
  1127	    result = node->live ? nv_rs_rmapi_gpu_open(nv_rs_rmapi_state, gpu) : -ENODEV;
  1128	    context->generation = node->generation;
  1129	    if (!result)
  1130	        nv_rs_rmapi_read_attach_registers(node, gpu);
  1131	    mutex_unlock(&nv_rs_rmapi_lock);
  1132	    if (result) {
  1133	        kfree(context);
  1134	        return result;
  1135	    }
  1136	    file->private_data = context;
  1137	    return nonseekable_open(inode, file);
  1138	}
  1139	
  1140	static int nv_rs_rmapi_release(struct inode *inode, struct file *file)
  1141	{
  1142	    struct nv_rs_rmapi_file *context = file->private_data;
  1143	    (void)inode;
  1144	    mutex_lock(&nv_rs_rmapi_lock);
  1145	    nv_rs_rmapi_close(nv_rs_rmapi_state, context->owner);
  1146	    if (context->gpu >= 0 && nv_rs_rmapi_gpu_nodes[context->gpu].live &&
  1147	        nv_rs_rmapi_gpu_nodes[context->gpu].generation == context->generation)
  1148	        nv_rs_rmapi_gpu_release(nv_rs_rmapi_state, context->gpu);
  1149	    /* No mapping of this file is left (a mapping holds the file): its context goes. */
  1150	    if (context->mapping.valid && !context->mapping.is_io && context->mapping.alloc)
  1151	        nv_rs_rmapi_alloc_put(context->mapping.alloc);
  1152	    mutex_unlock(&nv_rs_rmapi_lock);
  1153	    if (context->control)
  1154	        fput(context->control);
  1155	    kfree(context);
  1156	    /* Return pooled system pages to the OS after client teardown (both control-fd
  1157	     * and per-GPU device-fd closes run through here), outside nv_rs_rmapi_lock. */
  1158	    nv_rs_rmapi_trim_page_pools_on_client_close();
  1159	    return 0;
  1160	}
  1161	
  1162	/* nv_is_gpu_accessible of the original's open layer: the device nodes the calling process
  1163	 * holds open. Runs under the files lock (no sleeping), so it only collects the files'
  1164	 * (minor, generation) pairs; nv_rs_rmapi_gpu_access checks them under the node lock. */

 succeeded in 0ms:
    44	        bytes: u32,
    45	    );
    46	    #[cfg(nv_rs_edu_guest)]
    47	    fn vm_verify_open_irq(pci: *mut core::ffi::c_void, mode: u32) -> i32;
    48	}
    49	
    50	struct ApiGuard;
    51	
    52	impl ApiGuard {
    53	    unsafe fn acquire() -> Self {
    54	        nv_rs_rm_api_lock();
    55	        Self
    56	    }
    57	}
    58	
    59	impl Drop for ApiGuard {
    60	    fn drop(&mut self) {
    61	        unsafe { nv_rs_rm_api_unlock() };
    62	    }
    63	}
    64	
    65	// The ordinary startup path has no diagnostic callbacks. If configuration
    66	// requests one, return the service error rather than claiming it executed.
    67	struct UnavailableDiagnostics;
    68	impl Diagnostics for UnavailableDiagnostics {
    69	    fn print_node(&mut self, _: &Node) -> Result<(), NvStatus> {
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
  1731	                let booted = crate::gsp_bringup::boot_gsp_rm(&lease, boot_id, level);
  1732	                // A kept live session parks this thread until the runtime owner stops it.
  1733	                if booted.is_ok() && level >= 9 {
  1734	                    crate::gsp_bringup::run_gsp_live_session(lease.pci_token());
  1735	                }
  1736	                return booted;
  1737	            }
  1738	            if let Some(legacy_profile) =
  1739	                nv_rs_core::gpu::legacy_hal::chip::profile_for_pmc_boot(boot.boot0, boot.boot42)
  1740	            {
  1741	                let runtime = unsafe { nv_rs_runtime_engines() };
  1742	                let level = if runtime {
  1743	                    9
  1744	                } else {
  1745	                    unsafe { nv_rs_bringup_level() }
  1746	                };
  1747	                return boot_maxwell_pascal_pre_gsp(&lease, legacy_profile, level, runtime);
  1748	            }
  1749	            let (pci_token, _irq) = {
  1750	                let mut guard = lease.lock_register_io()?;
  1751	                let pci_token = guard.pci_token();
  1752	                device_software::admit_cold_irq(&lease, &mut guard)?;
  1753	                let irq = ColdRegistration::register(&mut guard)?;
  1754	                #[cfg(nv_rs_edu_guest)]
  1755	                if vm_verify_open_irq(guard.pci_token(), irq.mode()) != 0 {
  1756	                    return Err(-5);
  1757	                }
  1758	                (pci_token, irq)
  1759	            };
  1760	            #[cfg(not(nv_rs_edu_guest))]
  1761	            struct ColdIrqPublish(*mut core::ffi::c_void);
  1762	            #[cfg(not(nv_rs_edu_guest))]
  1763	            impl Drop for ColdIrqPublish {
  1764	                fn drop(&mut self) {
  1765	                    crate::rmapi_engine::set_cold_irq_handle(self.0, core::ptr::null_mut());
  1766	                }
  1767	            }
  1768	            #[cfg(not(nv_rs_edu_guest))]
  1769	            crate::rmapi_engine::set_cold_irq_handle(pci_token, _irq.raw_ptr());
  1770	            #[cfg(not(nv_rs_edu_guest))]
  1771	            let _irq_pub = ColdIrqPublish(pci_token);
  1772	            runtime_threads::with(|registry| {
  1773	                let mut services = ThreadServices::new(UnavailableDiagnostics);
  1774	                let mut current = registry
  1775	                    .enter(
  1776	                        nv_rs_core::gpu::thread_timeout::NODE_DEVICE_INIT,
  1777	                        nv_rs_gpu_first_open as *const () as u64,
  1778	                        &mut services,
  1779	                    )
  1780	                    .map_err(status_errno)?
  1781	                    .ok_or(-95)?;
  1782	                let _api = ApiGuard::acquire();
  1783	                let mut guard = lease.lock_register_io()?;
  1784	                #[cfg(nv_rs_edu_guest)]
  1785	                let prepared = device_software::prepare_edu(&lease, &mut guard);
  1786	                #[cfg(not(nv_rs_edu_guest))]
  1787	                let prepared = device_software::prepare(&lease, &mut guard);
  1788	                prepared.map_err(|error| error.kernel)?;
  1789	                configure_timeout_with(&lease, &mut guard, |owner, view| {
  1790	                    if !core::ptr::eq(owner, current.registry()) {
  1791	                        return Err(-19);
  1792	                    }
  1793	                    initialize_timeout(view, &mut current, &mut services)
  1794	                })?;
  1795	                drop(guard);
    14	    DisplayProfile, ModesetRegistry, NvGpuInfo, NvGpuPciInfo, NvModesetCallbacks, NvModesetRmOps,
    15	    NvModesetSystemInfo, NV_MAX_GPUS, NV_MODESET_VERSION_STRING,
    16	};
    17	
    18	extern "C" {
    19	    fn nv_rs_rm_api_lock();
    20	    fn nv_rs_rm_api_unlock();
    21	    fn nv_rs_rmapi_kernel_open_gpu(gpu_id: u32) -> i32;
    22	    fn nv_rs_rmapi_kernel_close_gpu(gpu_id: u32);
    23	}
    24	
    25	static mut MODESET_REG: ModesetRegistry = ModesetRegistry::new();
    26	static mut DISP_IRQS: DispIrqRegistry = DispIrqRegistry::new();
    27	static mut DISP_ENGINE: DisplayEngineState = DisplayEngineState::new_headless();
    28	static VERSION_CSTR: &[u8] = b"580.178.04\0";
    29	
    30	struct LockGuard;
    31	
    32	impl LockGuard {
    33	    #[inline(always)]
    34	    unsafe fn acquire() -> Self {
    35	        nv_rs_rm_api_lock();
    36	        Self
    37	    }
    38	}
    39	
    40	impl Drop for LockGuard {
    41	    #[inline(always)]
    42	    fn drop(&mut self) {
    43	        unsafe { nv_rs_rm_api_unlock() };
    44	    }
    45	}
    46	
    47	#[inline(always)]
    48	unsafe fn reg_mut() -> &'static mut ModesetRegistry {
    49	    &mut *ptr::addr_of_mut!(MODESET_REG)
    50	}
    51	
    52	#[inline(always)]
    53	unsafe fn irqs_mut() -> &'static mut DispIrqRegistry {
    54	    &mut *ptr::addr_of_mut!(DISP_IRQS)
    55	}
    56	
    57	#[inline(always)]
    58	unsafe fn disp_mut() -> &'static mut DisplayEngineState {
    59	    &mut *ptr::addr_of_mut!(DISP_ENGINE)
    60	}
    61	
    62	/// Registers a live probed GPU in the `nvidia-modeset` RM registry.
    63	///
    64	/// # Safety
    65	/// Must be called while `nv_rs_rm_api_lock` is already held (e.g., from `activate_runtime`
    66	/// on `nvidia_rs_rt` while the opener thread holds `nv_rs_rm_api_lock`). Re-acquiring the
    67	/// lock here would self-deadlock.
    68	#[inline(never)]
    69	pub(crate) unsafe fn register_live_gpu(gpu_id: u32) {
    70	    let info = NvGpuInfo {
    71	        gpu_id,
    72	        pci_info: NvGpuPciInfo {
    73	            domain: (gpu_id >> 16) & 0xffff,
    74	            bus: ((gpu_id >> 8) & 0xff) as u8,
    75	            slot: (gpu_id & 0xff) as u8,
    76	            function: 0,
    77	        },
    78	        needs_numa_setup: 0,
    79	        os_device_ptr: 0,
    80	    };
    81	    let _ = reg_mut().register_gpu(info);
    82	}
    83	
    84	#[no_mangle]
    85	pub unsafe extern "C" fn nv_rs_modeset_register_gpu(
    86	    gpu_id: u32,
    87	    domain: u32,
    88	    bus: u8,
    89	    slot: u8,
    90	    function: u8,
    91	    os_device_ptr: *mut core::ffi::c_void,
    92	) -> bool {
    93	    let info = NvGpuInfo {
    94	        gpu_id,
    95	        pci_info: NvGpuPciInfo {
    96	            domain,
    97	            bus,
    98	            slot,
    99	            function,
   100	        },
   101	        needs_numa_setup: 0,
   102	        os_device_ptr: os_device_ptr as usize,
   103	    };
   104	    let (ok, probe_fn) = {
   105	        let _guard = LockGuard::acquire();
   106	        let existed = reg_mut().gpu_info(gpu_id).is_some();
   107	        let ok = reg_mut().register_gpu(info);
   108	        let probe_fn = if ok && !existed {
   109	            reg_mut().callbacks().map_or(0, |cb| cb.probe)
   110	        } else {
   111	            0
   112	        };
   113	        (ok, probe_fn)
   114	    };
   115	    if probe_fn != 0 {
   116	        let cb: extern "C" fn(*const NvGpuInfo) = core::mem::transmute(probe_fn);
   117	        cb(&info);
   118	    }
   119	    ok
   120	}
   121	
   122	#[no_mangle]
   123	pub unsafe extern "C" fn nv_rs_modeset_unregister_gpu(gpu_id: u32) -> bool {
   124	    let (removed, remove_fn) = {
   125	        let _guard = LockGuard::acquire();
   126	        let removed = reg_mut().unregister_gpu(gpu_id);
   127	        let remove_fn = if removed {
   128	            reg_mut().callbacks().map_or(0, |cb| cb.remove)
   129	        } else {
   130	            0
   131	        };
   132	        (removed, remove_fn)
   133	    };
   134	    if remove_fn != 0 {
   135	        let cb: extern "C" fn(u32) = core::mem::transmute(remove_fn);
   136	        cb(gpu_id);
   137	    }
   138	    removed
   139	}
   140	
   141	/// Dispatches `nvidia_modeset_callbacks_t::suspend` matching `nv-modeset-interface.c`
   142	/// and marks the GPU suspended in `DISP_IRQS`.
   143	#[no_mangle]
   144	pub unsafe extern "C" fn nv_rs_modeset_notify_suspend(gpu_id: u32) {
   145	    let suspend_fn = {
   146	        let _guard = LockGuard::acquire();
   147	        irqs_mut().set_gpu_suspended(gpu_id & 0x1f, true);
   148	        reg_mut().callbacks().map_or(0, |cb| cb.suspend)
   149	    };
   150	    if suspend_fn != 0 {
   151	        let cb: extern "C" fn(u32) = core::mem::transmute(suspend_fn);
   152	        cb(gpu_id);
   153	    }
   154	}
   155	
   156	/// Dispatches `nvidia_modeset_callbacks_t::resume` matching `nv-modeset-interface.c`
   157	/// and clears the GPU suspended flag in `DISP_IRQS`.
   158	#[no_mangle]
   159	pub unsafe extern "C" fn nv_rs_modeset_notify_resume(gpu_id: u32) {
   160	    let resume_fn = {
   161	        let _guard = LockGuard::acquire();
   162	        irqs_mut().set_gpu_suspended(gpu_id & 0x1f, false);
   163	        reg_mut().callbacks().map_or(0, |cb| cb.resume)
   164	    };
   165	    if resume_fn != 0 {
   166	        let cb: extern "C" fn(u32) = core::mem::transmute(resume_fn);
   167	        cb(gpu_id);
   168	    }
   169	}
   170	
src/nvidia/kernel/modeset_ffi.rs:4://! synchronized via `nv_rs_rm_api_lock`/`unlock`. Prefixed `nv_rs_modeset_*` so `nvidia_rs.ko`
src/nvidia/kernel/modeset_ffi.rs:19:    fn nv_rs_rm_api_lock();
src/nvidia/kernel/modeset_ffi.rs:21:    fn nv_rs_rmapi_kernel_open_gpu(gpu_id: u32) -> i32;
src/nvidia/kernel/modeset_ffi.rs:22:    fn nv_rs_rmapi_kernel_close_gpu(gpu_id: u32);
src/nvidia/kernel/modeset_ffi.rs:35:        nv_rs_rm_api_lock();
src/nvidia/kernel/modeset_ffi.rs:65:/// Must be called while `nv_rs_rm_api_lock` is already held (e.g., from `activate_runtime`
src/nvidia/kernel/modeset_ffi.rs:66:/// on `nvidia_rs_rt` while the opener thread holds `nv_rs_rm_api_lock`). Re-acquiring the
src/nvidia/kernel/modeset_ffi.rs:202:/// without holding `nv_rs_rm_api_lock` during callback invocation.
src/nvidia/kernel/modeset_ffi.rs:263:    let rc = nv_rs_rmapi_kernel_open_gpu(gpu_id);
src/nvidia/kernel/modeset_ffi.rs:280:    nv_rs_rmapi_kernel_close_gpu(gpu_id);
src/nvidia/kernel/modeset_ffi.rs:365:    crate::rmapi_node::execute_kernel_rmapi_op(ops_cmd);
src/nvidia/kernel/uvm_interface_ffi.rs:27:    fn nv_rs_rm_api_lock();
src/nvidia/kernel/uvm_interface_ffi.rs:31:    fn nv_rs_rmapi_os_page_dma(gpu_id: u32, token: u64, page_index: u64, dma_out: *mut u64) -> u32;
src/nvidia/kernel/uvm_interface_ffi.rs:42:        nv_rs_rm_api_lock();
src/nvidia/kernel/uvm_interface_ffi.rs:62:/// Must be called while `nv_rs_rm_api_lock` is already held (e.g., from `activate_runtime`
src/nvidia/kernel/uvm_interface_ffi.rs:63:/// on `nvidia_rs_rt` while the opener thread holds `nv_rs_rm_api_lock`). Re-acquiring the
src/nvidia/kernel/uvm_interface_ffi.rs:350:                            crate::rmapi_node::uvm_hw_map_pages(gpu_id, pde3, pde0, va, pages);
src/nvidia/kernel/uvm_interface_ffi.rs:405:                    if let Some((pde3, pde0)) = crate::rmapi_node::uvm_hw_create_vas(gpu_id) {
src/nvidia/kernel/uvm_interface_ffi.rs:452:                let _ = crate::rmapi_node::set_vaspace_page_directory_full(
src/nvidia/kernel/uvm_interface_ffi.rs:465:                        crate::rmapi_node::flush_gpu_tlb(gpu_id, phys_address);
src/nvidia/kernel/uvm_interface_ffi.rs:472:                    crate::rmapi_node::uvm_hw_set_page_directory(
src/nvidia/kernel/uvm_interface_ffi.rs:497:        let _ = crate::rmapi_node::set_vaspace_page_directory_full(
src/nvidia/kernel/uvm_interface_ffi.rs:525:        if crate::rmapi_node::setup_p2p_mailbox_pair(g1, g2).is_none() {
src/nvidia/kernel/uvm_interface_ffi.rs:536:                crate::rmapi_node::teardown_p2p_mailbox_pair(g1, g2);
src/nvidia/kernel/uvm_interface_ffi.rs:553:                crate::rmapi_node::teardown_p2p_mailbox_pair(g1, g2);
src/nvidia/kernel/uvm_interface_ffi.rs:625:                            let _ = crate::rmapi_node::uvm_hw_map_range(
src/nvidia/kernel/uvm_interface_ffi.rs:634:                            if let Some(inst_phys) = crate::rmapi_node::uvm_hw_bind_ce_channel(
src/nvidia/kernel/uvm_interface_ffi.rs:647:                                crate::rmapi_node::uvm_hw_submit_ce_runlist(
src/nvidia/kernel/uvm_interface_ffi.rs:677:        crate::rmapi_node::uvm_hw_disable_preempt_ce_channel(
src/nvidia/kernel/uvm_interface_ffi.rs:687:        crate::rmapi_node::uvm_hw_submit_ce_runlist(gpu_id, runlist, &scratch[..n]);
src/nvidia/kernel/uvm_interface_ffi.rs:688:        crate::rmapi_node::uvm_hw_finish_unbind_ce_channel(gpu_id, u32::from(hw_chid));
src/nvidia/kernel/uvm_interface_ffi.rs:874:    let mem_lookup = crate::rmapi_node::lookup_memory(user_client, user_memory);
src/nvidia/kernel/uvm_interface_ffi.rs:993:            let ch_lookup = match crate::rmapi_node::lookup_channel(user_client, user_channel) {
src/nvidia/kernel/uvm_interface_ffi.rs:1071:            crate::rmapi_node::bind_channel_context(user_client, user_channel, &res_pairs[..n]);
src/nvidia/kernel/uvm_interface_ffi.rs:1078:                    crate::rmapi_node::uvm_hw_map_global_ctx_in_pde3(gpu_id, pde3);
src/nvidia/kernel/uvm_interface_ffi.rs:1098:        crate::rmapi_node::stop_channel_context(user_client, user_channel);
src/nvidia/kernel/uvm_interface_ffi.rs:1301:                crate::rmapi_node::lookup_memory(user_client, user_obj)
src/nvidia/kernel/uvm_interface_ffi.rs:1306:                    let Some(pid) = crate::rmapi_node::ensure_p2p_peer_id(vas_gpu_id, mem_gpu_id)
src/nvidia/kernel/uvm_interface_ffi.rs:1324:                    let has_nvlink = crate::rmapi_node::nvlink_link_count(vas_gpu_id, mem_gpu_id)
src/nvidia/kernel/uvm_interface_ffi.rs:1326:                        && crate::rmapi_node::nvlink_link_count(mem_gpu_id, vas_gpu_id) > 0;
src/nvidia/kernel/uvm_interface_ffi.rs:1342:                        if nv_rs_rmapi_os_page_dma(vas_gpu_id, token_or_vram, byte_off / 4096, &mut p) != 0 {
src/nvidia/kernel/uvm_interface_ffi.rs:1400:                crate::rmapi_node::lookup_memory(user_client, user_obj)
src/nvidia/kernel/uvm_interface_ffi.rs:1408:                        if nv_rs_rmapi_os_page_dma(vas_gpu_id, token_or_vram, byte_off / 4096, &mut p) != 0 {
src/nvidia/kernel/uvm_interface_ffi.rs:1633:/// Scratch buffer in `.bss` (guarded by `nv_rs_rm_api_lock()`) to keep every kernel
src/nvidia/kernel/uvm_interface_ffi.rs:2527:            let nvl = crate::rmapi_node::nvlink_link_count(g_a, g_b);
src/nvidia/kernel/uvm_interface_ffi.rs:2528:            match crate::rmapi_node::p2p_peer_ids(g_a, g_b) {

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/rmapi_node.rs | sed -n '770,841p;1515,1570p;1615,1652p;1796,1852p'
nl -ba src/nvidia/kernel/modeset_ffi.rs | sed -n '248,287p;346,372p'
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3288,3357p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba kernel-open/nvidia/pci_driver.c | sed -n '246,328p'
nl -ba kernel-open/nvidia/rmapi_node.c | sed -n '1100,1165p'
git grep -nE 'with_open_power|has_session_for\\(|pm_suspend_begin\\(|fn execute_kernel_rmapi_op|deactivate_runtime\\(' -- '*.rs'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   246	    (void)dev;
   247	    return 0;
   248	}
   249	
   250	static int nv_rs_pmops_poweroff(struct device *dev)
   251	{
   252	    (void)dev;
   253	    return 0;
   254	}
   255	
   256	static int nv_rs_pmops_restore(struct device *dev)
   257	{
   258	    return nv_rs_pm_do_resume(dev) ? -EIO : 0;
   259	}
   260	
   261	static int nv_rs_pmops_runtime_suspend(struct device *dev)
   262	{
   263	    struct pci_dev *pdev = to_pci_dev(dev);
   264	    struct nv_rs_gpu_owner *owner = pci_get_drvdata(pdev);
   265	    int decision;
   266	
   267	    if (!owner)
   268	        return 0;
   269	    decision = nv_rs_gpu_pm_runtime_suspend(nv_rs_gpu_owner_state(owner),
   270	                                            nv_rs_runtime_engines());
   271	    if (decision == -EAGAIN)
   272	        return -EAGAIN;
   273	    if (decision < 0)
   274	        return -EIO;
   275	    if (decision == 1) {
   276	        nv_rs_gpu_owner_runtime_stop(owner);
   277	        pci_save_state(pdev);
   278	        pci_disable_device(pdev);
   279	        pci_set_power_state(pdev, PCI_D3hot);
   280	    }
   281	    return 0;
   282	}
   283	
   284	static int nv_rs_pmops_runtime_resume(struct device *dev)
   285	{
   286	    struct pci_dev *pdev = to_pci_dev(dev);
   287	    struct nv_rs_gpu_owner *owner = pci_get_drvdata(pdev);
   288	    void *gpu;
   289	    u32 flags = 0;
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
  1100	/* Device node. The open succeeds without engine initialization and attaches the GPU: it is
  1101	 * then listed as attached and device objects can be made on it, but only the controls that
  1102	 * need no engine state answer (see the implementation notes). The original runs the whole
  1103	 * adapter initialization here and fails the open without it. */
  1104	static int nv_rs_rmapi_gpu_open_file(struct inode *inode, struct file *file)
  1105	{
  1106	    /* misc_open left the miscdevice in private_data. */
  1107	    struct nv_rs_rmapi_gpu_node *node =
  1108	        container_of(file->private_data, struct nv_rs_rmapi_gpu_node, misc);
  1109	    int gpu = (int)(node - nv_rs_rmapi_gpu_nodes);
  1110	    struct nv_rs_rmapi_file *context = nv_rs_rmapi_context(gpu);
  1111	    struct nv_rs_gpu_owner *owner = NULL;
  1112	    int result;
  1113	    if (!context)
  1114	        return -ENOMEM;
  1115	    mutex_lock(&nv_rs_rmapi_lock);
  1116	    if (node->live)
  1117	        owner = node->owner;
  1118	    mutex_unlock(&nv_rs_rmapi_lock);
  1119	    if (owner && nv_rs_runtime_engines()) {
  1120	        result = nv_rs_gpu_owner_runtime_start(owner);
  1121	        if (result) {
  1122	            kfree(context);
  1123	            return result;
  1124	        }
  1125	    }
  1126	    mutex_lock(&nv_rs_rmapi_lock);
  1127	    result = node->live ? nv_rs_rmapi_gpu_open(nv_rs_rmapi_state, gpu) : -ENODEV;
  1128	    context->generation = node->generation;
  1129	    if (!result)
  1130	        nv_rs_rmapi_read_attach_registers(node, gpu);
  1131	    mutex_unlock(&nv_rs_rmapi_lock);
  1132	    if (result) {
  1133	        kfree(context);
  1134	        return result;
  1135	    }
  1136	    file->private_data = context;
  1137	    return nonseekable_open(inode, file);
  1138	}
  1139	
  1140	static int nv_rs_rmapi_release(struct inode *inode, struct file *file)
  1141	{
  1142	    struct nv_rs_rmapi_file *context = file->private_data;
  1143	    (void)inode;
  1144	    mutex_lock(&nv_rs_rmapi_lock);
  1145	    nv_rs_rmapi_close(nv_rs_rmapi_state, context->owner);
  1146	    if (context->gpu >= 0 && nv_rs_rmapi_gpu_nodes[context->gpu].live &&
  1147	        nv_rs_rmapi_gpu_nodes[context->gpu].generation == context->generation)
  1148	        nv_rs_rmapi_gpu_release(nv_rs_rmapi_state, context->gpu);
  1149	    /* No mapping of this file is left (a mapping holds the file): its context goes. */
  1150	    if (context->mapping.valid && !context->mapping.is_io && context->mapping.alloc)
  1151	        nv_rs_rmapi_alloc_put(context->mapping.alloc);
  1152	    mutex_unlock(&nv_rs_rmapi_lock);
  1153	    if (context->control)
  1154	        fput(context->control);
  1155	    kfree(context);
  1156	    /* Return pooled system pages to the OS after client teardown (both control-fd
  1157	     * and per-GPU device-fd closes run through here), outside nv_rs_rmapi_lock. */
  1158	    nv_rs_rmapi_trim_page_pools_on_client_close();
  1159	    return 0;
  1160	}
  1161	
  1162	/* nv_is_gpu_accessible of the original's open layer: the device nodes the calling process
  1163	 * holds open. Runs under the files lock (no sleeping), so it only collects the files'
  1164	 * (minor, generation) pairs; nv_rs_rmapi_gpu_access checks them under the node lock. */
  1165	struct nv_rs_rmapi_access { u32 seen; unsigned int generation[NV_RS_RMAPI_MAX_GPUS]; };
src/nvidia/kernel/adapter_start.rs:1717:        lease.with_open_power(|| {
src/nvidia/kernel/bar1_bringup.rs:757:            crate::rmapi_node::deactivate_runtime(pci);
src/nvidia/kernel/gpu.rs:456:    pub(crate) unsafe fn with_open_power<R>(&self, body: impl FnOnce() -> R) -> Result<R, i32> {
src/nvidia/kernel/gpu.rs:984:pub unsafe extern "C" fn nv_rs_gpu_pm_suspend_begin(
src/nvidia/kernel/gsp_bringup.rs:1815:pub fn has_session_for(gpu_id: u32) -> bool {
src/nvidia/kernel/gsp_bringup.rs:3321:    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
src/nvidia/kernel/rmapi_node.rs:810:pub(crate) unsafe fn deactivate_runtime(pci: *mut core::ffi::c_void) {
src/nvidia/kernel/rmapi_node.rs:1407:pub(crate) unsafe fn execute_kernel_rmapi_op(ops_cmd: *mut core::ffi::c_void) {

 succeeded in 0ms:
   770	            f.live_volt_uv,
   771	            f.live_gpc_khz / 1000,
   772	            f.live_mclk_khz / 1000,
   773	            f.live_gpu_util_pct,
   774	            f.live_mem_util_pct,
   775	        );
   776	    }
   777	}
   778	
   779	/// Activates a Maxwell (`GM107`–`GM206`) or Pascal (`GP100`–`GP108`) pre-GSP live engine.
   780	#[cfg(not(nv_rs_edu_guest))]
   781	pub(crate) unsafe fn activate_legacy_runtime(
   782	    pci: *mut core::ffi::c_void,
   783	    profile: &'static nv_rs_core::gpu::legacy_hal::chip::ChipProfile,
   784	    main_ctx_size: u64,
   785	) {
   786	    extern "C" {
   787	        fn nv_rs_pci_gpu_id(pci: *mut core::ffi::c_void) -> u32;
   788	    }
   789	    let node_ptr = RMAPI_NODE_PTR;
   790	    if node_ptr.is_null() {
   791	        return;
   792	    }
   793	    let node = &mut *node_ptr;
   794	    let gpu_id = nv_rs_pci_gpu_id(pci);
   795	    if gpu_id == u32::MAX {
   796	        return;
   797	    }
   798	    if let Some(facts) = node.gpus.facts_mut(gpu_id) {
   799	        facts.video = Some(nv_rs_core::rmapi::memory::VideoRegion {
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
   828	}
   829	
   830	/// Issues an exact GV100 GPU MMU TLB invalidate (`0x100cb8/0x100cec/0x100cbc`) + FB flush
   831	/// on `gpu_id` (or all active GPUs if `gpu_id == 0`).
   832	#[cfg(not(nv_rs_edu_guest))]
   833	pub(crate) unsafe fn flush_gpu_tlb(gpu_id: u32, pdb_phys: u64) {
   834	    (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).flush_gpu_tlb(gpu_id, pdb_phys);
   835	}
   836	
   837	#[cfg(not(nv_rs_edu_guest))]
   838	pub(crate) unsafe fn uvm_hw_create_vas(gpu_id: u32) -> Option<(u64, u64)> {
   839	    (&mut *ptr::addr_of_mut!(LIVE_ENGINES))
   840	        .by_gpu_mut(gpu_id)?
   841	        .uvm_create_vas()
  1515	        || (params.is_null() && params_length != 0)
  1516	        || (nested.is_null() && nested_length != 0)
  1517	        || writes.is_null()
  1518	        || write_count.is_null()
  1519	    {
  1520	        return EINVAL;
  1521	    }
  1522	    ptr::write(write_count, 0);
  1523	    let top = block(top, top_length);
  1524	    if escape == ESC_CHECK_VERSION_STR {
  1525	        // rm_perform_version_check; nv.c accepts it on the control node only.
  1526	        return if control_node {
  1527	            protocol::version_check(top)
  1528	        } else {
  1529	            EINVAL
  1530	        };
  1531	    }
  1532	    #[cfg(not(nv_rs_edu_guest))]
  1533	    {
  1534	        let params_slice = block(params, params_length);
  1535	        // Turing–Blackwell live GSP-RM RPC forwarding (`ALLOC`/`CONTROL`/`FREE`/`DUP_OBJECT`/`MAP_MEMORY_DMA`).
  1536	        if crate::gsp_bringup::any_active_session()
  1537	            && matches!(escape, 0x29 | 0x2a | 0x2b | 0x34 | 0x57)
  1538	            && crate::gsp_bringup::forward_escape(0, escape, top, params_slice).is_some()
  1539	        {
  1540	            return 0;
  1541	        }
  1542	        if escape == 0x2a && top.len() >= 32 {
  1543	            let cmd = u32::from_le_bytes([top[8], top[9], top[10], top[11]]);
  1544	            if cmd == 0x2080_1702 {
  1545	                (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).service_all_interrupts();
  1546	            } else if let Some(st) =
  1547	                (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).handle_pmu_mig_control(0, cmd, params_slice)
  1548	            {
  1549	                let b = st.0.to_le_bytes();
  1550	                top[28] = b[0];
  1551	                top[29] = b[1];
  1552	                top[30] = b[2];
  1553	                top[31] = b[3];
  1554	                return 0;
  1555	            }
  1556	        }
  1557	    }
  1558	    let call = Call {
  1559	        caller: Caller {
  1560	            owner,
  1561	            pid: 0,
  1562	            admin,
  1563	            gpu_access,
  1564	            pinned: false,
  1565	        },
  1566	        escape,
  1567	        control_node,
  1568	    };
  1569	    let mut pending = UserWrites::default();
  1570	    #[cfg(not(nv_rs_edu_guest))]
  1615	/// A parameter or string copy faulted; see `ControlNode::copy_fault`.
  1616	///
  1617	/// # Safety
  1618	/// `top` holds `top_length` bytes.
  1619	#[no_mangle]
  1620	pub unsafe extern "C" fn nv_rs_rmapi_copy_fault(
  1621	    escape: u32,
  1622	    top: *mut u8,
  1623	    top_length: usize,
  1624	    output: bool,
  1625	) -> i32 {
  1626	    if top.is_null() || top_length > TOP_MAX {
  1627	        return EINVAL;
  1628	    }
  1629	    Node::copy_fault(escape, block(top, top_length), output)
  1630	}
  1631	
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
  1796	    }
  1797	    DRIVER_VERSION_Z_LEN = out_len;
  1798	}
  1799	
  1800	/// Sets the GSP-RM wire protocol ABI version (`620` = 620.70.06 MCTP+NVDM default,
  1801	/// `580` = 580.178.04 legacy).
  1802	///
  1803	/// Returns `false` when `gsp_abi_ver` is neither `580` nor `620`; the active ABI is
  1804	/// then left unchanged, so an out-of-range `gsp_abi` module parameter keeps the
  1805	/// default framing instead of silently selecting the 620 wire protocol.
  1806	#[no_mangle]
  1807	pub extern "C" fn nv_rs_rmapi_set_gsp_abi(gsp_abi_ver: u32) -> bool {
  1808	    #[cfg(not(nv_rs_edu_guest))]
  1809	    {
  1810	        match nv_rs_core::gpu::gsp_rpc::GspAbiVersion::from_module_param(gsp_abi_ver) {
  1811	            Some(abi) => {
  1812	                crate::gsp_bringup::set_gsp_abi(abi);
  1813	                true
  1814	            }
  1815	            None => false,
  1816	        }
  1817	    }
  1818	    #[cfg(nv_rs_edu_guest)]
  1819	    {
  1820	        let _ = gsp_abi_ver;
  1821	        true
  1822	    }
  1823	}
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
  1851	    target_registered: bool,
  1852	    same_file: bool,
   248	#[no_mangle]
   249	pub unsafe extern "C" fn nv_rs_modeset_free_stack(_sp: *mut core::ffi::c_void) {}
   250	
   251	#[no_mangle]
   252	pub unsafe extern "C" fn nv_rs_modeset_enumerate_gpus(gpu_info: *mut NvGpuInfo) -> u32 {
   253	    if gpu_info.is_null() {
   254	        return 0;
   255	    }
   256	    let _guard = LockGuard::acquire();
   257	    let out = slice::from_raw_parts_mut(gpu_info, NV_MAX_GPUS);
   258	    reg_mut().enumerate_gpus(out)
   259	}
   260	
   261	#[no_mangle]
   262	pub unsafe extern "C" fn nv_rs_modeset_open_gpu(gpu_id: u32, _sp: *mut core::ffi::c_void) -> i32 {
   263	    let rc = nv_rs_rmapi_kernel_open_gpu(gpu_id);
   264	    if rc != 0 {
   265	        return rc;
   266	    }
   267	    let _guard = LockGuard::acquire();
   268	    match reg_mut().open_gpu(gpu_id) {
   269	        Ok(_) => 0,
   270	        Err(errno) => errno,
   271	    }
   272	}
   273	
   274	#[no_mangle]
   275	pub unsafe extern "C" fn nv_rs_modeset_close_gpu(gpu_id: u32, _sp: *mut core::ffi::c_void) {
   276	    {
   277	        let _guard = LockGuard::acquire();
   278	        let _ = reg_mut().close_gpu(gpu_id);
   279	    }
   280	    nv_rs_rmapi_kernel_close_gpu(gpu_id);
   281	}
   282	
   283	/// Handles `NV0073` (`DispCommon`) RM control commands directly when invoked via
   284	/// `nv_rs_modeset_op` (`RM_CONTROL` = `0x36`), returning `Some(status)` if handled.
   285	#[inline(never)]
   286	unsafe fn try_handle_disp_ctrl(cmd: u32, params_ptr: *mut u8, params_size: u32) -> Option<u32> {
   287	    if (cmd >> 16) != 0x0073 {
   346	        Some(RmKernelOp::Alloc) => {
   347	            let nvos21 = (ops_cmd as *mut u8).add(8);
   348	            if let Some(status) = try_handle_disp_alloc(nvos21) {
   349	                *(nvos21.add(0x18) as *mut u32) = status;
   350	                return;
   351	            }
   352	        }
   353	        Some(RmKernelOp::Free) => {
   354	            // NVOS00_PARAMETERS at ops_cmd + 8:
   355	            // +0x00 hRoot, +0x04 hObjectParent, +0x08 hObjectOld, +0x0c status
   356	            let nvos00 = (ops_cmd as *mut u8).add(8);
   357	            let h_object_old = *(nvos00.add(0x08) as *const u32);
   358	            if disp_mut().free_object(h_object_old) {
   359	                *(nvos00.add(0x0c) as *mut u32) = NV_OK;
   360	                return;
   361	            }
   362	        }
   363	        _ => {}
   364	    }
   365	    crate::rmapi_node::execute_kernel_rmapi_op(ops_cmd);
   366	}
   367	
   368	#[no_mangle]
   369	pub unsafe extern "C" fn nv_rs_modeset_set_callbacks(cb: *const NvModesetCallbacks) -> i32 {
   370	    let _guard = LockGuard::acquire();
   371	    let val = if cb.is_null() { None } else { Some(*cb) };
   372	    reg_mut().set_callbacks(val)
  3288	/// 1. Resolves architecture family & firmware filename (`gsp_tu10x.bin` / `gsp_ga10x.bin`).
  3289	/// 2. Requests firmware via the Linux `request_firmware` C bridge (outside the register lock).
  3290	/// 3. Validates ELF64 sections & `"580.178.04"` `.fwversion`, computes `GspRadix3Layout`,
  3291	///    and builds architecture-exact 256-byte `GspFwWprMeta`.
  3292	/// 4. Allocates DMA-coherent WPR2 metadata and `cmdq`/`msgq` page rings.
  3293	/// 5. Writes `NV_PGSP_QUEUE_HEAD/TAIL` + `NV_PGSP_FALCON_MAILBOX0/1` and runs the
  3294	///    `GSP_RUN_CPU_SEQUENCER` (`0x1002`) + `GSP_INIT_DONE` (`0x1001`) RPC handshake loop.
  3295	/// 6. When `level >= 9` (runtime mode), installs a persistent live `GspRpcSession` so
  3296	///    RM ioctls forward over the GSP command queue until teardown sends `UNLOADING_GUEST_DRIVER`.
  3297	#[inline(never)]
  3298	pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
  3299	    let family = boot_id.arch_family().ok_or(-95)?;
  3300	    if !family.uses_gsp_rm() {
  3301	        return Err(-95);
  3302	    }
  3303	    let fw_family = GspFirmwareChipFamily::from_boot_id(&boot_id);
  3304	    if fw_family == GspFirmwareChipFamily::Null {
  3305	        return Err(-95);
  3306	    }
  3307	    let pci = lease.pci_token();
  3308	    unsafe {
  3309	        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
  3310	        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
  3311	    }
  3312	    // Preserve software-only no-write gate when bringup=0.
  3313	    if level == 0 {
  3314	        return Err(-95);
  3315	    }
  3316	
  3317	    // A live session already owns this GPU's GSP, so a second open of the node must reuse
  3318	    // it. Booting again would hand GSP a second set of payload addresses, and
  3319	    // `GspSessionPool::install` would then tear down (reset included) the session it had
  3320	    // just created, publishing a session whose engine is stopped.
  3321	    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3322	        return Ok(());
  3323	    }
  3324	
  3325	    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
  3326	    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
  3327	    if gsp_abi() == GspAbiVersion::R595
  3328	        && !r595_bootstrap_available(fw_family)
  3329	    {
  3330	        note_r595_exit(pci, 0, Err(-95));
  3331	        return Err(-95);
  3332	    }
  3333	    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
  3334	    // decided before the firmware request and held until the boot returns.
  3335	    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
  3336	        let Some(claim) = R595BootClaim::take() else {
  3337	            note_r595_exit(pci, 0, Err(-16));
  3338	            return Err(-16);
  3339	        };
  3340	        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3341	            note_r595_exit(pci, 0, Err(-16));
  3342	            return Err(-16);
  3343	        }
  3344	        Some(claim)
  3345	    } else {
  3346	        None
  3347	    };
  3348	
  3349	    // Request firmware in sleepable process context before locking registers.
  3350	    let loaded = match unsafe { LoadedGspFirmware::request(pci, fw_family) } {
  3351	        Ok(fw) => {
  3352	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
  3353	            fw
  3354	        }
  3355	        Err(err) => {
  3356	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
  3357	            if gsp_abi() == GspAbiVersion::R595 {

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gpu.rs | sed -n '448,503p;956,1168p'
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1388,1454p;1886,1950p'
grep -nE 'R595_LIVE_SESSION_ENABLED|r595.dma|&mut \\*link.dma|NOTE_GSP_STAGE, 4|struct R595Link' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   448	    }
   449	    pub(crate) fn matches_storage(&self, storage: *mut KernelGpu) -> bool {
   450	        self.raw.as_ptr() == storage
   451	    }
   452	    /// Acquire adapter power before entering the RM thread and API phases.
   453	    /// # Safety
   454	    /// The caller holds the device-open gate. Removal joins that gate before
   455	    /// disabling PCI access. The lease pins the PCI owner through power put.
   456	    pub(crate) unsafe fn with_open_power<R>(&self, body: impl FnOnce() -> R) -> Result<R, i32> {
   457	        self.identity()?;
   458	        let _power = PowerReference::acquire((*self.raw.as_ptr()).pci)?;
   459	        self.identity()?;
   460	        Ok(body())
   461	    }
   462	    /// Immutable boot-derived architecture/implementation admitted at probe.
   463	    /// GV100 uses raw0x14, not RM control-architecture0x140. This does not prove
   464	    /// PF/VF runtime selection, actual HAL factory construction, or readiness.
   465	    pub fn identity(&self) -> Result<(u32, u32), i32> {
   466	        if self.removed() {
   467	            return Err(-19);
   468	        }
   469	        unsafe {
   470	            let gpu = self.raw.as_ptr();
   471	            Ok(((*gpu).architecture, (*gpu).implementation))
   472	        }
   473	    }
   474	    fn removed(&self) -> bool {
   475	        unsafe {
   476	            (&*ptr::addr_of!((*self.raw.as_ptr()).lifetime)).load(Ordering::Acquire)
   477	                & (REMOVED | CLOSED)
   478	                != 0
   479	        }
   480	    }
   481	    /// Acquire an owned process-context register backend. The GPU cleanup
   482	    /// owner retains its PCI lease until this cloned GPU/module lease drains.
   483	    /// This does not establish engine readiness or acquire a HAL operation lock.
   484	    ///
   485	    /// # Safety
   486	    /// Caller selects the actual physical HAL and holds its operation/access
   487	    /// policy lock for subsequent register sequences. Register writes must be
   488	    /// valid for actual GPU initialization/mapping/IRQ state; this guard grants
   489	    /// lifetime only. Removal must quiesce engines/IRQs before owner teardown.
   490	    /// Preserve an active module execution context through final guard Drop,
   491	    /// exactly as required for the underlying GpuLease.
   492	    pub unsafe fn register_io(&self) -> Result<GpuRegisters, i32> {
   493	        let gpu = self.try_clone()?;
   494	        Ok(GpuRegisters { gpu })
   495	    }
   496	    /// Acquire this owner's process-context sequence mutex and an owned GPU
   497	    /// lease. Removal blocks new acquisitions, then drains this mutex before
   498	    /// marking PCI removed. Recursive acquisition on the same task is forbidden.
   499	    ///
   500	    /// # Safety
   501	    /// Same actual HAL/access-policy and module-context requirements as
   502	    /// register_io. The mutex serializes this owner's operations only; it is
   503	    /// not the original RM global/multi-GPU lock hierarchy or a readiness token.
   956	}
   957	/// # Safety
   958	/// Driver still owns its base reference. Blocks new acquisitions/readiness.
   959	#[no_mangle]
   960	pub unsafe extern "C" fn nv_rs_gpu_mark_removed(storage: *mut KernelGpu) {
   961	    (&*ptr::addr_of!((*storage).lifetime)).fetch_or(REMOVED, Ordering::AcqRel);
   962	}
   963	/// # Safety
   964	/// PCI/IRQ access has been quiesced/marked removed. Consume the driver base
   965	/// reference exactly once, as the caller's LAST access to its cleanup context.
   966	#[no_mangle]
   967	pub unsafe extern "C" fn nv_rs_gpu_release_driver(storage: *mut KernelGpu) {
   968	    nv_rs_gpu_mark_removed(storage);
   969	    release(storage);
   970	}
   971	/// # Safety
   972	/// Called by the serialized cleanup worker holding the retained retry reference.
   973	#[no_mangle]
   974	pub unsafe extern "C" fn nv_rs_gpu_retry_cleanup(storage: *mut KernelGpu) {
   975	    release(storage);
   976	}
   977	
   978	/// Begin S3 (`action = 1`, Standby) or S4 (`action = 0`, Hibernate) suspend.
   979	/// Returns `1` when caller must perform hardware/modeset suspend, `0` when
   980	/// already suspended (nested refcount incremented), or negative errno.
   981	/// # Safety
   982	/// `storage` is a live `KernelGpu` owned by the PCI driver.
   983	#[no_mangle]
   984	pub unsafe extern "C" fn nv_rs_gpu_pm_suspend_begin(
   985	    storage: *mut KernelGpu,
   986	    action: u32,
   987	    runtime_was_active: bool,
   988	    out_gpu_id: *mut u32,
   989	) -> i32 {
   990	    if !valid(storage) {
   991	        return -22;
   992	    }
   993	    let Some(pm_action) = PmAction::from_u32(action) else {
   994	        return -22;
   995	    };
   996	    let state = (&*ptr::addr_of!((*storage).lifetime)).load(Ordering::Acquire);
   997	    if state & (REMOVED | CLOSED) != 0 {
   998	        return -19;
   999	    }
  1000	    if !out_gpu_id.is_null() {
  1001	        let gpu_id = (*storage).pci_identity.map_or(0, PciIdentity::gpu_id);
  1002	        ptr::write(out_gpu_id, gpu_id);
  1003	    }
  1004	    match (&*ptr::addr_of!((*storage).pm)).begin_suspend(pm_action, runtime_was_active) {
  1005	        Ok(SuspendDecision::Nested) => 0,
  1006	        Ok(SuspendDecision::Perform) => 1,
  1007	        Err(errno) => errno,
  1008	    }
  1009	}
  1010	
  1011	/// Roll back a failed suspend transition.
  1012	/// # Safety
  1013	/// `storage` is a live `KernelGpu` owned by the PCI driver.
  1014	#[no_mangle]
  1015	pub unsafe extern "C" fn nv_rs_gpu_pm_suspend_rollback(storage: *mut KernelGpu) {
  1016	    if !valid(storage) {
  1017	        return;
  1018	    }
  1019	    (&*ptr::addr_of!((*storage).pm)).rollback_suspend();
  1020	}
  1021	
  1022	/// Begin S3/S4 resume. Returns `1` when caller must restore PCI/hardware and
  1023	/// call `nv_rs_gpu_pm_resume_finish`, `0` for no-op / nested remaining, or `< 0`.
  1024	/// # Safety
  1025	/// `storage` is a live `KernelGpu` owned by the PCI driver.
  1026	#[no_mangle]
  1027	pub unsafe extern "C" fn nv_rs_gpu_pm_resume_begin(
  1028	    storage: *mut KernelGpu,
  1029	    out_flags: *mut u32,
  1030	    out_gpu_id: *mut u32,
  1031	) -> i32 {
  1032	    if !valid(storage) {
  1033	        return -22;
  1034	    }
  1035	    let state = (&*ptr::addr_of!((*storage).lifetime)).load(Ordering::Acquire);
  1036	    if state & (REMOVED | CLOSED) != 0 {
  1037	        return -19;
  1038	    }
  1039	    if !out_gpu_id.is_null() {
  1040	        let gpu_id = (*storage).pci_identity.map_or(0, PciIdentity::gpu_id);
  1041	        ptr::write(out_gpu_id, gpu_id);
  1042	    }
  1043	    match (&*ptr::addr_of!((*storage).pm)).begin_resume() {
  1044	        ResumeDecision::AlreadyRunning | ResumeDecision::NestedRemaining => {
  1045	            if !out_flags.is_null() {
  1046	                ptr::write(out_flags, 0);
  1047	            }
  1048	            0
  1049	        }
  1050	        ResumeDecision::Perform {
  1051	            from_hibernate,
  1052	            restart_runtime,
  1053	        } => {
  1054	            if !out_flags.is_null() {
  1055	                let mut flags = 0u32;
  1056	                if from_hibernate {
  1057	                    flags |= PM_RESUME_FLAG_FROM_HIBERNATE;
  1058	                }
  1059	                if restart_runtime {
  1060	                    flags |= PM_RESUME_FLAG_RESTART_RUNTIME;
  1061	                }
  1062	                ptr::write(out_flags, flags);
  1063	            }
  1064	            1
  1065	        }
  1066	    }
  1067	}
  1068	
  1069	/// Complete S3/S4 resume after hardware & runtime engines are back online.
  1070	/// # Safety
  1071	/// `storage` is a live `KernelGpu` owned by the PCI driver.
  1072	#[no_mangle]
  1073	pub unsafe extern "C" fn nv_rs_gpu_pm_resume_finish(storage: *mut KernelGpu) {
  1074	    if !valid(storage) {
  1075	        return;
  1076	    }
  1077	    (&*ptr::addr_of!((*storage).pm)).finish_resume();
  1078	}
  1079	
  1080	/// RTD3 dynamic runtime suspend (`nv_pmops_runtime_suspend` -> `rm_transition_dynamic_power`).
  1081	/// Returns `1` to perform D3hot transition, `0` for no-op, `-11` (`-EAGAIN`) if
  1082	/// active leases hold the GPU, or negative errno.
  1083	/// # Safety
  1084	/// `storage` is a live `KernelGpu` owned by the PCI driver.
  1085	#[no_mangle]
  1086	pub unsafe extern "C" fn nv_rs_gpu_pm_runtime_suspend(
  1087	    storage: *mut KernelGpu,
  1088	    runtime_was_active: bool,
  1089	) -> i32 {
  1090	    if !valid(storage) {
  1091	        return -22;
  1092	    }
  1093	    let state = (&*ptr::addr_of!((*storage).lifetime)).load(Ordering::Acquire);
  1094	    if state & (REMOVED | CLOSED) != 0 {
  1095	        return -19;
  1096	    }
  1097	    let refs = state & REFERENCES;
  1098	    match (&*ptr::addr_of!((*storage).pm)).runtime_suspend(refs, runtime_was_active) {
  1099	        Ok(RuntimeSuspendDecision::Noop) => 0,
  1100	        Ok(RuntimeSuspendDecision::Perform) => 1,
  1101	        Err(errno) => errno,
  1102	    }
  1103	}
  1104	
  1105	/// RTD3 dynamic runtime resume (`nv_pmops_runtime_resume`).
  1106	/// Returns `1` when caller must restore D0 and restart runtime engines if
  1107	/// `out_flags & PM_RESUME_FLAG_RESTART_RUNTIME`, `0` for no-op, or `< 0`.
  1108	/// # Safety
  1109	/// `storage` is a live `KernelGpu` owned by the PCI driver.
  1110	#[no_mangle]
  1111	pub unsafe extern "C" fn nv_rs_gpu_pm_runtime_resume(
  1112	    storage: *mut KernelGpu,
  1113	    out_flags: *mut u32,
  1114	) -> i32 {
  1115	    if !valid(storage) {
  1116	        return -22;
  1117	    }
  1118	    let state = (&*ptr::addr_of!((*storage).lifetime)).load(Ordering::Acquire);
  1119	    if state & (REMOVED | CLOSED) != 0 {
  1120	        return -19;
  1121	    }
  1122	    match (&*ptr::addr_of!((*storage).pm)).runtime_resume() {
  1123	        RuntimeResumeDecision::Noop => {
  1124	            if !out_flags.is_null() {
  1125	                ptr::write(out_flags, 0);
  1126	            }
  1127	            0
  1128	        }
  1129	        RuntimeResumeDecision::Perform { restart_runtime } => {
  1130	            if !out_flags.is_null() {
  1131	                let flags = if restart_runtime {
  1132	                    PM_RESUME_FLAG_RESTART_RUNTIME
  1133	                } else {
  1134	                    0
  1135	                };
  1136	                ptr::write(out_flags, flags);
  1137	            }
  1138	            1
  1139	        }
  1140	    }
  1141	}
  1142	
  1143	/// Query whether the GPU is currently in system S3/S4 suspend.
  1144	/// # Safety
  1145	/// `storage` is a live `KernelGpu` or null.
  1146	#[no_mangle]
  1147	pub unsafe extern "C" fn nv_rs_gpu_pm_is_suspended(storage: *const KernelGpu) -> bool {
  1148	    if !valid(storage) {
  1149	        return false;
  1150	    }
  1151	    (&*ptr::addr_of!((*storage).pm)).is_suspended()
  1152	}
  1153	
  1154	const _: () = assert!(mem::size_of::<ProbeInfo>() == 20);
  1155	
  1156	#[cfg(test)]
  1157	mod pm_tests {
  1158	    use super::*;
  1159	
  1160	    #[test]
  1161	    fn s3_standby_resume_and_nested_count() {
  1162	        let pm = PmState::new();
  1163	        assert!(!pm.is_suspended());
  1164	        assert_eq!(pm.begin_resume(), ResumeDecision::AlreadyRunning);
  1165	        assert_eq!(pm.begin_suspend(PmAction::Resume, false), Err(-22));
  1166	
  1167	        assert_eq!(
  1168	            pm.begin_suspend(PmAction::Standby, true),
  1388	            msgq_dma: None,
  1389	            radix3_dma: None,
  1390	            radix3_data: [const { None }; GSP_RADIX3_MAX_CHUNKS],
  1391	            signature_dma: None,
  1392	            crash_report_dma: None,
  1393	            bootloader_dma: None,
  1394	        }
  1395	    }
  1396	
  1397	    /// R595 live session: `kgspUnloadRm` over `msgq` (no RPC once fatal), FSP clock-boost
  1398	    /// disable, then release on a valid halt or park otherwise (bus mastering cleared,
  1399	    /// recovery latched), exactly as the boot path decides.
  1400	    #[inline(never)]
  1401	    fn teardown_r595(&mut self) {
  1402	        // Withdraw the link before the DMA context it points into moves out of the slot
  1403	        // (Codex round 10, J2): from here only the local `dma` is used.
  1404	        let link = self.engine.r595;
  1405	        self.engine.r595 = R595Link::NONE;
  1406	        let ws = self.workspace;
  1407	        let Some(mut dma) = self.dma.take() else {
  1408	            return;
  1409	        };
  1410	        let mut host = GspPciHost {
  1411	            pci: self.pci,
  1412	            reg_save_area: [0; 8],
  1413	            queue: None,
  1414	        };
  1415	        let mut rpc = link.rpc;
  1416	        let unloaded = {
  1417	            let (q, elem, queue, pages) = unsafe {
  1418	                (
  1419	                    &mut (*ws).r595_q,
  1420	                    &mut (*ws).r595_elem,
  1421	                    (*ws).r595_queue.as_ref(),
  1422	                    &(*ws).r595_queue_pages,
  1423	                )
  1424	            };
  1425	            let mut mem = DmaQueueMem {
  1426	                dma: &mut dma,
  1427	                buf: queue,
  1428	                pages,
  1429	                len: (R595_QUEUE_PAGES as usize) * 0x1000,
  1430	            };
  1431	            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  1432	                &mut host,
  1433	                q,
  1434	                &mut mem,
  1435	                elem,
  1436	                &mut rpc,
  1437	                nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  1438	            )
  1439	        };
  1440	        if link.clock_boost {
  1441	            let _ = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  1442	                &mut host,
  1443	                unsafe { &mut (*ws).r595_fsp_pkt },
  1444	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  1445	            );
  1446	        }
  1447	        if rpc.fatal {
  1448	            r595_latch_recovery(self.gpu_id);
  1449	        }
  1450	        let note_val = match unloaded.status {
  1451	            Ok(()) => 0,
  1452	            Err(s) => 0x8000_0000 | s.0,
  1453	        };
  1454	        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1886	    escape: u32,
  1887	    top: &mut [u8],
  1888	    params: &mut [u8],
  1889	) -> Option<NvStatus> {
  1890	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1891	    let session = pool.by_gpu_mut(gpu_id)?;
  1892	    if !session.active || session.pci.is_null() || session.workspace.is_null() {
  1893	        return None;
  1894	    }
  1895	    // An R595 session reaches its DMA context only through its link (one exclusive
  1896	    // `&mut LinuxDma` per call, under `nv_rs_rmapi_lock`); the R580 page-ring queue is built
  1897	    // only for R580 sessions, so the two never borrow the same context (Codex round 10, J2).
  1898	    let queue = if !session.engine.r595.dma.is_null() {
  1899	        None
  1900	    } else {
  1901	        match (
  1902	            session.dma.as_mut(),
  1903	            session.cmdq_dma.as_ref(),
  1904	            session.msgq_dma.as_ref(),
  1905	        ) {
  1906	            (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
  1907	                dma,
  1908	                cmdq,
  1909	                msgq,
  1910	            }),
  1911	            _ => None,
  1912	        }
  1913	    };
  1914	    let mut host = GspPciHost {
  1915	        pci: session.pci,
  1916	        reg_save_area: [0; 8],
  1917	        queue,
  1918	    };
  1919	    let ws = unsafe { &mut *session.workspace };
  1920	    let status = match escape {
  1921	        // NV_ESC_RM_FREE (0x29, 0x10 bytes: hRoot, hObjectParent, hObjectOld, status)
  1922	        0x29 if top.len() >= 0x10 => {
  1923	            let client = rd_u32_le(top, 0);
  1924	            let object = rd_u32_le(top, 8);
  1925	            let st = session
  1926	                .engine
  1927	                .rm_free(
  1928	                    &mut host,
  1929	                    &mut ws.cmdq,
  1930	                    &mut ws.msgq,
  1931	                    &mut ws.scratch,
  1932	                    &mut ws.tx_payload,
  1933	                    &mut ws.rx_payload,
  1934	                    client,
  1935	                    object,
  1936	                )
  1937	                .unwrap_or_else(|e| e);
  1938	            wr_u32_le(top, 12, st.0);
  1939	            Some(st)
  1940	        }
  1941	        // NV_ESC_RM_CONTROL (0x2a, 0x20 bytes: hClient, hObject, cmd, flags, params_ptr, params_size, status)
  1942	        0x2a if top.len() >= 0x20 => {
  1943	            let client = rd_u32_le(top, 0);
  1944	            let object = rd_u32_le(top, 4);
  1945	            let cmd = rd_u32_le(top, 8);
  1946	            let st = session
  1947	                .engine
  1948	                .rm_control(
  1949	                    &mut host,
  1950	                    &mut ws.cmdq,
869:struct R595Link {
948:        let (ws, dma) = unsafe { (link.ws, &mut *link.dma) };
1898:    let queue = if !session.engine.r595.dma.is_null() {
2268:fn prepare_r595_dma(
2374:const R595_LIVE_SESSION_ENABLED: bool = false;
2784:    if level >= 9 && R595_LIVE_SESSION_ENABLED {
2795:        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
3085:        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
3087:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
3241:        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/rmapi_node.rs | sed -n '1385,1490p'
git grep -nE 'uvm_interface_ffi::|modeset_ffi::' -- 'src/nvidia/kernel/rmapi*.rs'
nl -ba kernel-open/nvidia/rmapi_node.c | sed -n '1620,1697p'
git grep -nE '(pm_runtime_(get|resume|put)|nv_rs_pci_power)' -- 'kernel-open/nvidia/*.c' | head -100" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1385	    } else {
  1386	        slice::from_raw_parts(params, params_length)
  1387	    };
  1388	    match Node::nested_plan(top_slice, params_slice) {
  1389	        Some(plan) => {
  1390	            ptr::write(input, plan.input);
  1391	            ptr::write(output, plan.output);
  1392	            ptr::write(length, plan.len);
  1393	            1
  1394	        }
  1395	        None => 0,
  1396	    }
  1397	}
  1398	
  1399	/// Executes a kernel-mode `rm_kernel_rmapi_op` command from `nvidia-modeset.ko`
  1400	/// against the live `ControlNode` (caller holds `nv_rs_rmapi_lock`).
  1401	///
  1402	/// `ops_cmd` layout (`nv-kernel.o_binary` `rm_kernel_rmapi_op`):
  1403	/// - `+0x00`: `u32` NVOS opcode (`0x00`=NVOS00/RM_FREE, `0x15`=NVOS21/RM_ALLOC,
  1404	///   `0x36`=NVOS54/RM_CONTROL, `0x37`=NVOS55/RM_DUP_OBJECT)
  1405	/// - `+0x08`: `NVOSxx_PARAMETERS` struct (with kernel virtual pointers for nested params)
  1406	#[inline(never)]
  1407	pub(crate) unsafe fn execute_kernel_rmapi_op(ops_cmd: *mut core::ffi::c_void) {
  1408	    if ops_cmd.is_null() {
  1409	        return;
  1410	    }
  1411	    #[cfg(not(nv_rs_edu_guest))]
  1412	    let node = RMAPI_NODE_PTR;
  1413	    #[cfg(nv_rs_edu_guest)]
  1414	    let node: *mut Node = ptr::null_mut();
  1415	    if !valid(node) {
  1416	        return;
  1417	    }
  1418	    let op = *(ops_cmd as *const u32);
  1419	    let (escape, top_len) = match op {
  1420	        0x00 => (0x29u32, 0x10usize), // NVOS00 -> NV_ESC_RM_FREE
  1421	        0x15 => (0x2bu32, 0x20usize), // NVOS21 -> NV_ESC_RM_ALLOC
  1422	        0x36 => (0x2au32, 0x20usize), // NVOS54 -> NV_ESC_RM_CONTROL
  1423	        0x37 => (0x34u32, 0x1cusize), // NVOS55 -> NV_ESC_RM_DUP_OBJECT
  1424	        _ => return,
  1425	    };
  1426	    let top = slice::from_raw_parts_mut((ops_cmd as *mut u8).add(8), top_len);
  1427	    let call = Call {
  1428	        caller: Caller {
  1429	            owner: 0x4d4f_4445_5345_5400, // "MODESET\0"
  1430	            pid: 0,
  1431	            admin: true,
  1432	            gpu_access: u32::MAX,
  1433	            pinned: false,
  1434	        },
  1435	        escape,
  1436	        control_node: true,
  1437	    };
  1438	    let (params_ptr, params_len) = match (&mut *node).prepare(&call, top) {
  1439	        Step::Finish(_) => return,
  1440	        Step::Copy { address, len } => (address as *mut u8, len),
  1441	    };
  1442	    let params = if !params_ptr.is_null() && params_len != 0 {
  1443	        slice::from_raw_parts_mut(params_ptr, params_len)
  1444	    } else {
  1445	        &mut []
  1446	    };
  1447	    let nested = match Node::nested_plan(top, params) {
  1448	        Some(plan) if plan.input != 0 && plan.len != 0 => {
  1449	            slice::from_raw_parts_mut(plan.input as *mut u8, plan.len)
  1450	        }
  1451	        _ => &mut [],
  1452	    };
  1453	    let mut pending = UserWrites::default();
  1454	    #[cfg(not(nv_rs_edu_guest))]
  1455	    let _ = (&mut *node).execute_full(
  1456	        &mut KernelOs,
  1457	        &mut *ptr::addr_of_mut!(LIVE_ENGINES),
  1458	        &call,
  1459	        top,
  1460	        params,
  1461	        nested,
  1462	        &mut pending,
  1463	    );
  1464	    #[cfg(nv_rs_edu_guest)]
  1465	    let _ = (&mut *node).execute_full(
  1466	        &mut KernelOs,
  1467	        &mut nv_rs_core::rmapi::channel::NoEngine,
  1468	        &call,
  1469	        top,
  1470	        params,
  1471	        nested,
  1472	        &mut pending,
  1473	    );
  1474	    for write in &pending.writes[..pending.count] {
  1475	        let dst = write.address as *mut u8;
  1476	        let src = write.text.as_ptr();
  1477	        let len = write.text.len();
  1478	        if !dst.is_null() && len != 0 && (dst as usize) != (src as usize) {
  1479	            let mut i = 0;
  1480	            while i < len {
  1481	                ptr::write_volatile(dst.add(i), *src.add(i));
  1482	                i += 1;
  1483	            }
  1484	        }
  1485	    }
  1486	}
  1487	
  1488	/// Runs the escape and returns the ioctl result. `writes` receives up to three buffers to
  1489	/// copy to user memory and `write_count` their number.
  1490	///
src/nvidia/kernel/rmapi_node.rs:641:        crate::uvm_interface_ffi::register_live_gv100(
src/nvidia/kernel/rmapi_node.rs:651:        crate::modeset_ffi::register_live_gpu(gpu_id);
src/nvidia/kernel/rmapi_node.rs:805:    crate::modeset_ffi::register_live_gpu(gpu_id);
  1620	int nv_rs_rmapi_node_gpu_add(struct pci_dev *pdev, u32 boot0)
  1621	{
  1622	    struct nv_rs_rmapi_gpu gpu = {
  1623	        .domain = pci_domain_nr(pdev->bus), .bus = pdev->bus->number,
  1624	        .slot = PCI_SLOT(pdev->devfn), .function = PCI_FUNC(pdev->devfn),
  1625	        .vendor = pdev->vendor, .device = pdev->device, .irq = pdev->irq,
  1626	        .bar0 = pci_resource_start(pdev, 0), .bar0_size = pci_resource_len(pdev, 0),
  1627	        .bar1 = pci_resource_start(pdev, 1), .bar1_size = pci_resource_len(pdev, 1),
  1628	        .bar2 = pci_resource_start(pdev, 3), .bar2_size = pci_resource_len(pdev, 3),
  1629	        .subsystem_vendor = pdev->subsystem_vendor, .subsystem = pdev->subsystem_device,
  1630	        .revision = pdev->revision, .boot0 = boot0,
  1631	    };
  1632	    struct nv_rs_rmapi_gpu_node *node;
  1633	    int minor, result;
  1634	    if (!nv_rs_rmapi_state)
  1635	        return -ENODEV;
  1636	    mutex_lock(&nv_rs_rmapi_lock);
  1637	    minor = nv_rs_rmapi_gpu_add(nv_rs_rmapi_state, &gpu);
  1638	    if (minor >= NV_RS_RMAPI_MAX_GPUS || (minor >= 0 && nv_rs_rmapi_gpu_nodes[minor].live)) {
  1639	        nv_rs_rmapi_gpu_remove(nv_rs_rmapi_state, gpu.domain, gpu.bus, gpu.slot);
  1640	        minor = -ENOSPC;
  1641	    }
  1642	    mutex_unlock(&nv_rs_rmapi_lock);
  1643	    if (minor < 0)
  1644	        return minor;
  1645	    /* Registered outside the lock: an open may arrive at once and takes the lock. */
  1646	    node = &nv_rs_rmapi_gpu_nodes[minor];
  1647	    memset(&node->misc, 0, sizeof(node->misc));
  1648	    snprintf(node->name, sizeof(node->name), "nvidia-rs-rmapi-gpu%d", minor);
  1649	    node->misc.minor = MISC_DYNAMIC_MINOR;
  1650	    node->misc.name = node->name;
  1651	    node->misc.fops = &nv_rs_rmapi_gpu_operations;
  1652	    node->misc.mode = 0666;
  1653	    mutex_lock(&nv_rs_rmapi_lock);
  1654	    node->bar0 = gpu.bar0;
  1655	    node->bar0_size = gpu.bar0_size;
  1656	    node->bar1 = gpu.bar1;
  1657	    node->bar1_size = gpu.bar1_size;
  1658	    node->read32 = NULL;
  1659	    node->release = NULL;
  1660	    node->cookie = NULL;
  1661	    node->numa_status = 0;
  1662	    node->minor_index = minor;
  1663	    {
  1664	        unsigned long flags;
  1665	        spin_lock_irqsave(&nv_rs_rmapi_gpu_dev_lock, flags);
  1666	        node->pdev = pdev;
  1667	        node->gpu_id = (((u32)gpu.domain & 0xffffU) << 16) | ((u32)gpu.bus << 8) | (u32)gpu.slot;
  1668	        node->live = true;
  1669	        spin_unlock_irqrestore(&nv_rs_rmapi_gpu_dev_lock, flags);
  1670	    }
  1671	    mutex_unlock(&nv_rs_rmapi_lock);
  1672	    result = misc_register(&node->misc);
  1673	    if (result) {
  1674	        mutex_lock(&nv_rs_rmapi_lock);
  1675	        node->live = false;
  1676	        nv_rs_rmapi_gpu_remove(nv_rs_rmapi_state, gpu.domain, gpu.bus, gpu.slot);
  1677	        mutex_unlock(&nv_rs_rmapi_lock);
  1678	        return result;
  1679	    }
  1680	    nv_rs_modeset_register_gpu(((gpu.domain & 0xffffU) << 16) | ((u32)gpu.bus << 8) | (u32)gpu.slot,
  1681	                               gpu.domain, gpu.bus, gpu.slot, gpu.function, &pdev->dev);
  1682	#ifdef CONFIG_PROC_FS
  1683	    if (nv_rs_proc_gpus) {
  1684	        snprintf(node->bdf, sizeof(node->bdf), "%04x:%02x:%02x.%u",
  1685	                 gpu.domain, gpu.bus, gpu.slot, gpu.function);
  1686	        node->proc_dir = proc_mkdir(node->bdf, nv_rs_proc_gpus);
  1687	        if (node->proc_dir) {
  1688	            proc_create_single_data("information", 0444, node->proc_dir,
  1689	                                    nv_rs_proc_gpu_info_show, node);
  1690	            proc_create_single_data("power", 0444, node->proc_dir,
  1691	                                    nv_rs_proc_gpu_power_show, node);
  1692	            proc_create_single_data("registry", 0444, node->proc_dir,
  1693	                                    nv_rs_proc_gpu_registry_show, node);
  1694	        }
  1695	    }
  1696	#endif
  1697	    return minor;
kernel-open/nvidia/pci_adapter.c:92:int nv_rs_pci_power_get(struct nv_rs_pci *p)
kernel-open/nvidia/pci_adapter.c:101:        error = pm_runtime_resume_and_get(dev);
kernel-open/nvidia/pci_adapter.c:105:        pm_runtime_get_noresume(dev);
kernel-open/nvidia/pci_adapter.c:116:        pm_runtime_put_noidle(dev);
kernel-open/nvidia/pci_adapter.c:120:void nv_rs_pci_power_put(struct nv_rs_pci *p)
kernel-open/nvidia/pci_adapter.c:124:    pm_runtime_put_noidle(&p->pdev->dev);
kernel-open/nvidia/pci_driver.c:23:extern int nv_rs_gpu_pm_runtime_resume(void *storage, u32 *out_flags);
kernel-open/nvidia/pci_driver.c:295:    decision = nv_rs_gpu_pm_runtime_resume(gpu, &flags);

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '82,131p'
grep -nE 'LockGuard::acquire|nv_rs_modeset_op' src/nvidia/kernel/modeset_ffi.rs | tail -20
git grep -nE '(uvm_event|uvm_.*callback|modeset_.*(callback|notify)|handle_rc_fault)' -- 'src/nvidia/kernel/*.rs' 'kernel-open/nvidia/*.c' | head -140" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    82	    if (nv_rs_pci_is_removed(p)) return -ENODEV;
    83	    *mapped=(u64)(unsigned long)p->bar0;
    84	    *physical=pci_resource_start(p->pdev,0);
    85	    *bytes=p->length;
    86	    return 0;
    87	}
    88	#ifndef NV_RS_PCI_HOST_FIXTURE
    89	/* Temporary access reference for a sleepable adapter operation. The caller
    90	 * pins this PCI owner and drains its operation before removal. A PCI resume
    91	 * may sleep, so it runs outside the BAR-access mutex. */
    92	int nv_rs_pci_power_get(struct nv_rs_pci *p)
    93	{
    94	    struct device *dev;
    95	    int error = 0;
    96	
    97	    if (nv_rs_pci_is_removed(p))
    98	        return -ENODEV;
    99	    dev = &p->pdev->dev;
   100	    if (pm_runtime_enabled(dev)) {
   101	        error = pm_runtime_resume_and_get(dev);
   102	        if (error)
   103	            return error;
   104	    } else {
   105	        pm_runtime_get_noresume(dev);
   106	    }
   107	
   108	    mutex_lock(&p->access);
   109	    if (nv_rs_pci_is_removed(p))
   110	        error = -ENODEV;
   111	    else if (READ_ONCE(p->pdev->current_state) != PCI_D0)
   112	        error = -EIO;
   113	    mutex_unlock(&p->access);
   114	
   115	    if (error)
   116	        pm_runtime_put_noidle(dev);
   117	    return error;
   118	}
   119	
   120	void nv_rs_pci_power_put(struct nv_rs_pci *p)
   121	{
   122	    /* A synchronous operation must not invoke an idle callback while it holds
   123	     * the GPU operation mutex. The lifecycle owner controls idle scheduling. */
   124	    pm_runtime_put_noidle(&p->pdev->dev);
   125	}
   126	#endif
   127	
   128	void nv_rs_pci_mark_removed(struct nv_rs_pci *p)
   129	{
   130	    if (!p) return;
   131	    mutex_lock(&p->access);
105:        let _guard = LockGuard::acquire();
125:        let _guard = LockGuard::acquire();
146:        let _guard = LockGuard::acquire();
161:        let _guard = LockGuard::acquire();
187:    let _guard = LockGuard::acquire();
197:    let _guard = LockGuard::acquire();
219:        let _guard = LockGuard::acquire();
256:    let _guard = LockGuard::acquire();
262:pub unsafe extern "C" fn nv_rs_modeset_open_gpu(gpu_id: u32, _sp: *mut core::ffi::c_void) -> i32 {
267:    let _guard = LockGuard::acquire();
277:        let _guard = LockGuard::acquire();
284:/// `nv_rs_modeset_op` (`RM_CONTROL` = `0x36`), returning `Some(status)` if handled.
298:/// Cursor/Overlay channels) via `nv_rs_modeset_op` (`RM_ALLOC` = `0x15`).
323:pub unsafe extern "C" fn nv_rs_modeset_op(
330:    let _guard = LockGuard::acquire();
370:    let _guard = LockGuard::acquire();
405:    (*rm_ops).open_gpu = nv_rs_modeset_open_gpu as *const () as usize;
407:    (*rm_ops).op = nv_rs_modeset_op as *const () as usize;
kernel-open/nvidia/modeset_iface_exports.c:19:extern int nv_rs_modeset_set_callbacks(const void *cb);
kernel-open/nvidia/modeset_iface_exports.c:28:EXPORT_SYMBOL(nv_rs_modeset_set_callbacks);
kernel-open/nvidia/pci_driver.c:25:extern void nv_rs_modeset_notify_suspend(u32 gpu_id);
kernel-open/nvidia/pci_driver.c:26:extern void nv_rs_modeset_notify_resume(u32 gpu_id);
kernel-open/nvidia/pci_driver.c:157:    nv_rs_modeset_notify_suspend(gpu_id);
kernel-open/nvidia/pci_driver.c:211:    nv_rs_modeset_notify_resume(gpu_id);
kernel-open/nvidia/rmapi_node.c:1846:u32 nv_rs_rmapi_handle_rc_fault(u32 gpu_id, u64 inst_ptr, u64 fault_va, u32 xid_code)
kernel-open/nvidia/uvm_iface_exports.c:12:extern u32 nv_rs_uvm_iface_register_uvm_callbacks(size_t ops_cookie);
kernel-open/nvidia/uvm_iface_exports.c:67:extern u32 nv_rs_uvm_iface_pma_register_eviction_callbacks(size_t cookie);
kernel-open/nvidia/uvm_iface_exports.c:68:extern void nv_rs_uvm_iface_pma_unregister_eviction_callbacks(void);
kernel-open/nvidia/uvm_iface_exports.c:89:EXPORT_SYMBOL(nv_rs_uvm_iface_register_uvm_callbacks);
kernel-open/nvidia/uvm_iface_exports.c:144:EXPORT_SYMBOL(nv_rs_uvm_iface_pma_register_eviction_callbacks);
kernel-open/nvidia/uvm_iface_exports.c:145:EXPORT_SYMBOL(nv_rs_uvm_iface_pma_unregister_eviction_callbacks);
kernel-open/nvidia/uvm_node.c:95:            nv_rs_rmapi_handle_rc_fault(cancelled_gpu_id, cancelled_inst_ptr,
src/nvidia/kernel/modeset_ffi.rs:141:/// Dispatches `nvidia_modeset_callbacks_t::suspend` matching `nv-modeset-interface.c`
src/nvidia/kernel/modeset_ffi.rs:144:pub unsafe extern "C" fn nv_rs_modeset_notify_suspend(gpu_id: u32) {
src/nvidia/kernel/modeset_ffi.rs:156:/// Dispatches `nvidia_modeset_callbacks_t::resume` matching `nv-modeset-interface.c`
src/nvidia/kernel/modeset_ffi.rs:159:pub unsafe extern "C" fn nv_rs_modeset_notify_resume(gpu_id: u32) {
src/nvidia/kernel/modeset_ffi.rs:173:pub unsafe extern "C" fn nv_rs_modeset_register_irq_callback(
src/nvidia/kernel/modeset_ffi.rs:196:pub unsafe extern "C" fn nv_rs_modeset_unregister_irq_callback(slot: u32) -> bool {
src/nvidia/kernel/modeset_ffi.rs:369:pub unsafe extern "C" fn nv_rs_modeset_set_callbacks(cb: *const NvModesetCallbacks) -> i32 {
src/nvidia/kernel/modeset_ffi.rs:408:    (*rm_ops).set_callbacks = nv_rs_modeset_set_callbacks as *const () as usize;
src/nvidia/kernel/uvm_interface_ffi.rs:91:pub unsafe extern "C" fn nv_rs_uvm_iface_register_uvm_callbacks(ops_cookie: usize) -> u32 {
src/nvidia/kernel/uvm_interface_ffi.rs:93:    iface_mut().register_uvm_callbacks(ops_cookie).0
src/nvidia/kernel/uvm_interface_ffi.rs:1204:pub unsafe extern "C" fn nv_rs_uvm_iface_pma_register_eviction_callbacks(cookie: usize) -> u32 {
src/nvidia/kernel/uvm_interface_ffi.rs:1211:pub unsafe extern "C" fn nv_rs_uvm_iface_pma_unregister_eviction_callbacks() {

exec
/bin/bash -lc "cat reports/codex-review-r595-round46.md | head -50
nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '590,635p'
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '928,979p;3078,3097p;3234,3246p'
git grep -nE 'fn gpu_release_with|nv_rs_gpu_pm_is_suspended' -- '*.rs' '*.c'" in /mnt/6tb/nvdriver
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
session id: 01a23fa1-4539-7200-871a-6eb50f6590a0
--------
user
Adversarial review, round 46: GB202 R595 live-session lifecycle (level 9), against Codex round 10 J1-J4 and J2 (reports/codex-review-r595-round10.md). Changes: (J1) kernel-open/nvidia/rmapi_node.c exports nv_rs_rmapi_session_lock/unlock (nv_rs_rmapi_lock); src/nvidia/kernel/gsp_bringup.rs SessionPublishGuard wraps both install sites (install_r595_session sets active last; R580 pool.install) and teardown in run_gsp_live_session; (J3/J4) src/nvidia/kernel/adapter_start.rs: after a successful level>=9 GSP boot the first-open thread calls run_gsp_live_session, which takes the RM API lock, parks in nv_rs_runtime_park_wait (kernel-open/nvidia/gpu_owner.c) until a stop request (last close / PCI removal / suspend via nv_rs_gpu_owner_runtime_stop), then tears the session down under nv_rs_rmapi_lock and drops the RM API lock; (J2) teardown_r595 clears the R595 link before taking the DMA context, and forward_escape no longer borrows session.dma for R595 sessions. R595_LIVE_SESSION_ENABLED stays false. Check: lock ordering and deadlocks (rm_api vs nv_rs_rmapi_lock across ioctl, open, release, removal, suspend/resume, modeset/UVM FFI), whether the runtime worker now reports success, whether every stop path reaches teardown, races between teardown and forwarding, and anything that breaks the R580 or GV100 paths. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: J1-J4 CLOSED or OPEN.
codex
I’ll trace the lock and stop paths against the round 10 findings, including the R580 and GV100 branches. I’ll keep the review read-only.
exec
/bin/bash -lc "rg -n 'nv_rs_rmapi_(session_|lock)|run_gsp_live_session|SessionPublishGuard|teardown_r595|forward_escape|runtime_park_wait|gpu_owner_runtime_stop|install_r595_session'" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc 'cat reports/codex-review-r595-round10.md' in /mnt/6tb/nvdriver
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
   590	    owner->open_device.minor = MISC_DYNAMIC_MINOR;
   591	    owner->open_device.mode = 0600;
   592	    owner->open_device.fops = &gpu_open_operations;
   593	    error = misc_register(&owner->open_device);
   594	    if (!error)
   595	        owner->open_registered = true;
   596	    return error;
   597	}
   598	
   599	void nv_rs_gpu_owner_remove(struct nv_rs_gpu_owner *owner)
   600	{
   601	    nv_rs_gpu_mark_removed(owner->gpu);
   602	    if (owner->open_registered) {
   603	        misc_deregister(&owner->open_device);
   604	        owner->open_registered = false;
   605	    }
   606	    if (owner->registered) {
   607	        int error=nv_rs_gpu_registry_retire(owner->gpu,&owner->key);
   608	        if (error) {
   609	            /* A live slot may still reference this storage. Preserve its
   610	             * driver base rather than releasing an inconsistent registration. */
   611	            pr_err("nvidia_rs: retaining GPU after registry retirement error %d\n",error);
   612	            return;
   613	        }
   614	        owner->registered=false;
   615	    }
   616	    /* Registry entries have been unpublished. Abort new Rust operations and
   617	     * drain an existing sequence before PCI removal; no registry lock needed
   618	     * by a running sequence may be held here. Hardware quiescence is a separate
   619	     * prerequisite, not a consequence of this process-context mutex. */
   620	    wait_operation(owner);
   621	    nv_rs_pci_mark_removed(owner->pci);
   622	    unlock_operation(owner);
   623	    nv_rs_gpu_release_driver(owner->gpu);
   624	}
   928	    }
   929	
   930	    /// `_issueRpcAndWaitLarge(bBidirectional)` over the live session's `msgq`. A reply with
   931	    /// a failing RPC result or a transport failure is an `Err`, as the R580 callers treat
   932	    /// both alike (`unwrap_or_else(|e| e)`).
   933	    #[inline(never)]
   934	    fn rpc_call_r595<H: SequencerHost>(
   935	        &mut self,
   936	        host: &mut H,
   937	        function: u32,
   938	        tx_payload: &[u8],
   939	        rx_out: &mut [u8],
   940	        expected_rx_len: usize,
   941	    ) -> Result<(NvStatus, usize), NvStatus> {
   942	        let link = &mut self.r595;
   943	        if link.ws.is_null() || link.dma.is_null() {
   944	            return Err(NvStatus::NOT_SUPPORTED);
   945	        }
   946	        // SAFETY: both pointers belong to the live session that owns this engine; only the
   947	        // workspace's `r595_*` fields are touched here, which no caller borrows.
   948	        let (ws, dma) = unsafe { (link.ws, &mut *link.dma) };
   949	        let cap = expected_rx_len.min(rx_out.len());
   950	        let (q, elem, queue, pages) = unsafe {
   951	            (
   952	                &mut (*ws).r595_q,
   953	                &mut (*ws).r595_elem,
   954	                (*ws).r595_queue.as_ref(),
   955	                &(*ws).r595_queue_pages,
   956	            )
   957	        };
   958	        let mut mem = DmaQueueMem {
   959	            dma,
   960	            buf: queue,
   961	            pages,
   962	            len: (R595_QUEUE_PAGES as usize) * 0x1000,
   963	        };
   964	        let n = nv_rs_core::gpu::gsp_boot_r595::issue_rpc_and_wait_large_r595(
   965	            host,
   966	            q,
   967	            &mut mem,
   968	            elem,
   969	            &mut link.rpc,
   970	            function,
   971	            tx_payload,
   972	            &mut rx_out[..cap],
   973	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send,
   974	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply,
   975	        )?;
   976	        Ok((NvStatus::OK, n))
   977	    }
   978	
   979	    #[allow(clippy::too_many_arguments)]
  3078	            Ok(()) => unsafe {
  3079	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  3080	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  3081	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  3082	            },
  3083	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  3084	        }
  3085	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  3086	            keep = Some(rpc);
  3087	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  3088	            return Ok(());
  3089	        }
  3090	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  3091	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  3092	        // awaited. A clean halt lets the buffers go back.
  3093	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  3094	            &mut host,
  3095	            &mut state.r595_q,
  3096	            &mut mem,
  3097	            &mut state.r595_elem,
  3234	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  3235	        park_r595(gpu_id, ws, dma, true);
  3236	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  3237	        return Err(res.err().unwrap_or(-5));
  3238	    }
  3239	    match res {
  3240	        // Without a live R595 session the boot was torn down again.
  3241	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  3242	        other => other,
  3243	    }
  3244	}
  3245	
  3246	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
src/nvidia/kernel/gpu.rs:1147:pub unsafe extern "C" fn nv_rs_gpu_pm_is_suspended(storage: *const KernelGpu) -> bool {
src/nvidia/src/rmapi/node.rs:1787:    pub fn gpu_release_with(&mut self, os: &mut dyn OsMemory, minor: u32) -> usize {

exec
/bin/bash -lc "git grep -nE 'dispatch.*(isr|interrupt|irq)|modeset_ffi::|uvm_interface_ffi::' -- 'src/nvidia/kernel/' | head -180
nl -ba src/nvidia/kernel/bar1_bringup.rs | sed -n '724,762p'
nl -ba src/nvidia/src/rmapi/node.rs | sed -n '1777,1818p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/modeset_ffi.rs:205:pub unsafe extern "C" fn nv_rs_modeset_dispatch_irq(
src/nvidia/kernel/pci.rs:355:    fn dispatch(&mut self) -> Result<(), pmu_irq::Error> {
src/nvidia/kernel/rmapi_node.rs:641:        crate::uvm_interface_ffi::register_live_gv100(
src/nvidia/kernel/rmapi_node.rs:651:        crate::modeset_ffi::register_live_gpu(gpu_id);
src/nvidia/kernel/rmapi_node.rs:805:    crate::modeset_ffi::register_live_gpu(gpu_id);
   724	            .ok()
   725	            .and_then(Result::ok);
   726	        io.note(
   727	            NOTE_MAP,
   728	            mapped.map_or(u32::MAX, |va| (va >> 12) as u32),
   729	        );
   730	        unsafe {
   731	            crate::rmapi_node::activate_runtime(
   732	                pci,
   733	                main_ctx_size,
   734	                mapped.unwrap_or(0),
   735	                computed.usable,
   736	                nvlink_ready,
   737	                golden,
   738	            );
   739	            loop {
   740	                match nv_rs_runtime_park_wait(pci) {
   741	                    0 => break,
   742	                    1 => {
   743	                        let ok = on_gr_reset(io.registers);
   744	                        nv_rs_runtime_gr_reset_complete(pci, if ok { 0 } else { -5 });
   745	                    }
   746	                    3 => {
   747	                        let mut cfg = [0u32; 4];
   748	                        nv_rs_runtime_hshub_get_args(pci, cfg.as_mut_ptr());
   749	                        let ok = on_hshub_update(io.registers, cfg[0], cfg[1], cfg[2], cfg[3]);
   750	                        nv_rs_runtime_hshub_complete(pci, if ok { 0 } else { -5 });
   751	                    }
   752	                    _ => {
   753	                        on_tick(io.registers);
   754	                    }
   755	                }
   756	            }
   757	            crate::rmapi_node::deactivate_runtime(pci);
   758	        }
   759	        mapped
   760	    } else {
   761	        None
   762	    };
  1777	
  1778	    /// A file of the device node was released. With the last one the GPU is detached and
  1779	    /// every device bound to it is freed, whichever client owns it (the public
  1780	    /// `RmShutdownAdapter` deletes the devices of all clients before detaching the GPU).
  1781	    /// Returns the number of devices freed.
  1782	    pub fn gpu_release(&mut self, minor: u32) -> usize {
  1783	        self.gpu_release_with(&mut NoOs, minor)
  1784	    }
  1785	
  1786	    /// [`Self::gpu_release`] with the operating-system side of memory objects.
  1787	    pub fn gpu_release_with(&mut self, os: &mut dyn OsMemory, minor: u32) -> usize {
  1788	        self.gpu_release_full(os, &mut NoEngine, minor)
  1789	    }
  1790	
  1791	    /// [`Self::gpu_release_with`] with the hardware side of the channel classes.
  1792	    pub fn gpu_release_full(
  1793	        &mut self,
  1794	        os: &mut dyn OsMemory,
  1795	        engine: &mut dyn Engine,
  1796	        minor: u32,
  1797	    ) -> usize {
  1798	        let instance = self
  1799	            .gpus
  1800	            .gpu_id_of_minor(minor)
  1801	            .and_then(|gpu_id| self.gpus.instance_of(gpu_id));
  1802	        let Some(gpu_id) = self.gpus.release(minor) else {
  1803	            return 0;
  1804	        };
  1805	        // The original's shutdown ends in gpuStateDestroy, which empties the control cache
  1806	        // of the GPU instance.
  1807	        if let Some(instance) = instance {
  1808	            self.cache.flush(instance as u8);
  1809	        }
  1810	        self.detach_full(os, engine, gpu_id)
  1811	    }
  1812	
  1813	    /// Frees the devices bound to `gpu_id` (the GPU is going away).
  1814	    pub fn detach(&mut self, gpu_id: u32) -> usize {
  1815	        self.detach_with(&mut NoOs, gpu_id)
  1816	    }
  1817	
  1818	    /// [`Self::detach`] with the operating-system side of memory objects.

exec
/bin/bash -lc "git grep -nE 'irq.*modeset|modeset.*irq|nv_rs_uvm_iface_' -- 'kernel-open/nvidia/*.c' | grep -vE 'exports.c' | head -120
git grep -nE 'register.*(evict|uvm)|fn lookup_memory\\(' -- 'src/nvidia/kernel/rmapi_node.rs' 'src/nvidia/kernel/uvm_interface_ffi.rs' | head -50
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3362,3417p;3510,3569p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/rmapi_node.rs:363:pub(crate) unsafe fn lookup_memory(client: u32, handle: u32) -> Option<(bool, u32, u64, u64, u8)> {
src/nvidia/kernel/uvm_interface_ffi.rs:91:pub unsafe extern "C" fn nv_rs_uvm_iface_register_uvm_callbacks(ops_cookie: usize) -> u32 {
src/nvidia/kernel/uvm_interface_ffi.rs:93:    iface_mut().register_uvm_callbacks(ops_cookie).0
src/nvidia/kernel/uvm_interface_ffi.rs:98:pub unsafe extern "C" fn nv_rs_uvm_iface_deregister_uvm_ops() {
src/nvidia/kernel/uvm_interface_ffi.rs:100:    iface_mut().deregister_uvm_ops();
src/nvidia/kernel/uvm_interface_ffi.rs:1204:pub unsafe extern "C" fn nv_rs_uvm_iface_pma_register_eviction_callbacks(cookie: usize) -> u32 {
src/nvidia/kernel/uvm_interface_ffi.rs:1206:    iface_mut().pma_register_eviction_callbacks(cookie).0
src/nvidia/kernel/uvm_interface_ffi.rs:1211:pub unsafe extern "C" fn nv_rs_uvm_iface_pma_unregister_eviction_callbacks() {
src/nvidia/kernel/uvm_interface_ffi.rs:1213:    iface_mut().pma_unregister_eviction_callbacks();
  3362	    };
  3363	
  3364	    if gsp_abi() == GspAbiVersion::R595 {
  3365	        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
  3366	    }
  3367	
  3368	    let mut ws = HeapWorkspace::allocate()?;
  3369	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  3370	    let wpr_dma = DmaBuffer::allocate(&mut dma, GSP_WPR_META_DMA_BYTES)?;
  3371	    let cmdq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
  3372	        Ok(b) => b,
  3373	        Err(e) => {
  3374	            wpr_dma.release(&mut dma);
  3375	            let _ = dma.close_in_place();
  3376	            return Err(e);
  3377	        }
  3378	    };
  3379	    let msgq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
  3380	        Ok(b) => b,
  3381	        Err(e) => {
  3382	            cmdq_dma.release(&mut dma);
  3383	            wpr_dma.release(&mut dma);
  3384	            let _ = dma.close_in_place();
  3385	            return Err(e);
  3386	        }
  3387	    };
  3388	
  3389	    // `kgspCreateRadix3` / `_kgspCreateSignatureMemdesc` / CrashCat each get their own
  3390	    // sysmem buffer; none of them may alias the command or message queue. The buffers are
  3391	    // owned by the heap workspace, which also keeps this frame small.
  3392	    if let Err(e) = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id) {
  3393	        msgq_dma.release(&mut dma);
  3394	        cmdq_dma.release(&mut dma);
  3395	        wpr_dma.release(&mut dma);
  3396	        let _ = dma.close_in_place();
  3397	        return Err(e);
  3398	    }
  3399	
  3400	    // Set once the register lease is held: from that point the boot may have handed GSP a
  3401	    // payload address, so the buffers can only be released after a confirmed reset.
  3402	    let mut bootstrap_begun = false;
  3403	    let outcome_res = (|| {
  3404	        let mut guard = unsafe { lease.lock_register_io() }?;
  3405	        bootstrap_begun = true;
  3406	        if unsafe { nv_rs_unlock_ada_tensor() } {
  3407	            use nv_rs_core::gpu::ada_tensor_unlock::{try_unlock_ada_tensor, AdaUnlockStatus};
  3408	            let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  3409	            match try_unlock_ada_tensor(&mut guard) {
  3410	                AdaUnlockStatus::Unlocked {
  3411	                    ss0_after,
  3412	                    ss1_after,
  3413	                    ..
  3414	                } => unsafe {
  3415	                    nv_rs_ada_tensor_unlock_log(gpu_id, 1, 0, ss0_after, ss1_after);
  3416	                },
  3417	                AdaUnlockStatus::AlreadyUnlocked => unsafe {
  3510	            }
  3511	            // Push Dynamic BAR1 P2P + unprivileged profiling + optional ECC disable registry table.
  3512	            if let Some(session) = pool
  3513	                .sessions
  3514	                .iter_mut()
  3515	                .find(|s| s.active && s.gpu_id == gpu_id)
  3516	            {
  3517	                if !session.workspace.is_null() {
  3518	                    let ws = unsafe { &mut *session.workspace };
  3519	                    let reg_cfg = nv_rs_core::gpu::gsp_rpc::GspUnlockRegistryConfig {
  3520	                        enable_resizable_bar: true,
  3521	                        enable_dyn_bar1_p2p: unsafe { nv_rs_dyn_bar1_p2p() },
  3522	                        unpriv_profiling: unsafe { nv_rs_unpriv_profiling() },
  3523	                        disable_ecc: unsafe { nv_rs_disable_ecc() },
  3524	                    };
  3525	                    if let Ok(reg_len) = nv_rs_core::gpu::gsp_rpc::pack_unlock_registry(
  3526	                        reg_cfg,
  3527	                        &mut ws.tx_payload,
  3528	                    ) {
  3529	                        let queue = match (
  3530	                            session.dma.as_mut(),
  3531	                            session.cmdq_dma.as_ref(),
  3532	                            session.msgq_dma.as_ref(),
  3533	                        ) {
  3534	                            (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
  3535	                                dma,
  3536	                                cmdq,
  3537	                                msgq,
  3538	                            }),
  3539	                            _ => None,
  3540	                        };
  3541	                        let mut host = GspPciHost {
  3542	                            pci: session.pci,
  3543	                            reg_save_area: [0; 8],
  3544	                            queue,
  3545	                        };
  3546	                        let _ = session.engine.rpc_call(
  3547	                            &mut host,
  3548	                            &mut ws.cmdq,
  3549	                            &mut ws.msgq,
  3550	                            &mut ws.scratch,
  3551	                            func::SET_REGISTRY,
  3552	                            &ws.tx_payload[..reg_len],
  3553	                            &mut ws.rx_payload,
  3554	                            0,
  3555	                        );
  3556	                    }
  3557	                }
  3558	            }
  3559	            Ok(())
  3560	        }
  3561	        res => {
  3562	            // A GSP that failed to boot, or booted but will not be kept, may still be
  3563	            // running with the CrashCat/radix3/signature addresses in its registers.
  3564	            // Stop it before handing those pages back to the allocator, or the device
  3565	            // can write into memory the kernel has already reused. A failure that never
  3566	            // reached the register lease cannot have handed GSP anything, so it releases
  3567	            // without a reset instead of leaking when the lock has been lost for good.
  3568	            if !bootstrap_begun || stop_gsp_engine(lease, family) {
  3569	                let state = ws.as_mut();

exec
/bin/bash -lc "git grep -nE 'R595UnloadPolls|R595Polls' -- '*gsp_boot_r595.rs' | head -30
git grep -n 'lock_register_io\\|nv_rs_rmapi_session_lock' -- 'src/nvidia/kernel/rmapi_engine*.rs' | head -30
git grep -nE 'pm_runtime_(allow|enable|set_active)|pm_runtime_forbid' -- 'kernel-open/nvidia/*.c'
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1837,1875p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/gpu/gsp_boot_r595.rs:233:pub struct R595Polls {
src/nvidia/src/gpu/gsp_boot_r595.rs:244:impl R595Polls {
src/nvidia/src/gpu/gsp_boot_r595.rs:585:pub struct R595UnloadPolls {
src/nvidia/src/gpu/gsp_boot_r595.rs:592:impl R595UnloadPolls {
src/nvidia/src/gpu/gsp_boot_r595.rs:619:    polls: R595UnloadPolls,
src/nvidia/src/gpu/gsp_boot_r595.rs:961:    polls: R595Polls,
src/nvidia/src/gpu/gsp_boot_r595.rs:995:    polls: R595Polls,
kernel-open/nvidia/pci_adapter.c:100:    if (pm_runtime_enabled(dev)) {
  1837	/// runtime does, so the opening file succeeds instead of reading `-EIO`; a stop request (last
  1838	/// close, PCI removal, suspend) wakes it, and the session is withdrawn and torn down under
  1839	/// the forwarding lock. Returns when the session is gone.
  1840	pub fn run_gsp_live_session(pci: *mut c_void) {
  1841	    extern "C" {
  1842	        fn nv_rs_runtime_park_wait(pci: *mut c_void) -> i32;
  1843	        fn nv_rs_rm_api_lock();
  1844	        fn nv_rs_rm_api_unlock();
  1845	    }
  1846	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  1847	    if !has_active_session(gpu_id) {
  1848	        return;
  1849	    }
  1850	    // `nv_rs_runtime_park_wait` expects the RM API lock held: it drops it on the first park
  1851	    // (so other GPUs can initialize) and takes it back when stop is requested. Without a
  1852	    // runtime owner it returns 0 at once and leaves the lock alone.
  1853	    unsafe { nv_rs_rm_api_lock() };
  1854	    // 0: stop requested (lock re-acquired); 1/3: GV100 GR reset / HSHUB requests, which
  1855	    // have no GSP meaning here; 2: tick.
  1856	    while unsafe { nv_rs_runtime_park_wait(pci) } != 0 {}
  1857	    {
  1858	        // Lock order rm_api -> nv_rs_rmapi_lock, as everywhere else.
  1859	        let _publish = SessionPublishGuard::acquire();
  1860	        teardown_gsp_rm(gpu_id);
  1861	    }
  1862	    unsafe { nv_rs_rm_api_unlock() };
  1863	}
  1864	
  1865	/// Tears down all live GSP-RM sessions (sending `UNLOADING_GUEST_DRIVER` on each) during shutdown.
  1866	#[inline(never)]
  1867	pub fn teardown_all_gsp_sessions() {
  1868	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1869	    for session in pool.sessions.iter_mut() {
  1870	        if session.active {
  1871	            session.teardown();
  1872	        }
  1873	    }
  1874	}
  1875	

exec
/bin/bash -lc "grep -nE 'execute_gsp_boot_r595|R595_LIVE_SESSION_ENABLED' src/nvidia/kernel/gsp_bringup.rs
nl -ba src/nvidia/kernel/uvm_interface_ffi.rs | sed -n '850,885p'
nl -ba src/nvidia/kernel/rmapi_node.rs | sed -n '352,383p'
git grep -n 'fn runtime_suspend(' -- '*.rs'
git grep -nE 'nv_rs_runtime_request_(hshub_update|gr_reset)\\(' -- '*.rs' '*.c'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
2374:const R595_LIVE_SESSION_ENABLED: bool = false;
2784:    if level >= 9 && R595_LIVE_SESSION_ENABLED {
2977:        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
3085:        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
3241:        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
   850	}
   851	
   852	#[no_mangle]
   853	#[inline(never)]
   854	pub unsafe extern "C" fn nv_rs_uvm_iface_dup_memory(
   855	    device: u64,
   856	    user_client: u32,
   857	    user_memory: u32,
   858	    duped_handle_out: *mut u32,
   859	    kind_out: *mut u32,
   860	    sysmem_out: *mut u8,
   861	    dev_desc_out: *mut u8,
   862	    contig_out: *mut u8,
   863	    page_size_out: *mut u64,
   864	    phys_addr_out: *mut u64,
   865	    size_out: *mut u64,
   866	    uuid_out: *mut u8,
   867	) -> u32 {
   868	    if duped_handle_out.is_null() {
   869	        return NvStatus::INVALID_ARGUMENT.0;
   870	    }
   871	    let _guard = LockGuard::acquire();
   872	    let iface = iface_mut();
   873	    #[cfg(not(nv_rs_edu_guest))]
   874	    let mem_lookup = crate::rmapi_node::lookup_memory(user_client, user_memory);
   875	    #[cfg(nv_rs_edu_guest)]
   876	    let mem_lookup: Option<(bool, u32, u64, u64, u8)> = None;
   877	
   878	    match iface.dup_memory(device, user_client, user_memory) {
   879	        Ok(h) => {
   880	            *duped_handle_out = h;
   881	            let (kind, sysmem, dev_desc, contig, page_size, phys_addr, size, uuid) =
   882	                if let Some((is_video, mem_gpu_id, token_or_vram, sz, pte_kind)) = mem_lookup {
   883	                    let uuid = iface
   884	                        .gpu_uuid_by_id(mem_gpu_id)
   885	                        .or_else(|| iface.device_uuid(device))
   352	pub(crate) unsafe fn gpu_id_of_minor(minor: u8) -> Option<u32> {
   353	    let ptr = RMAPI_NODE_PTR;
   354	    if ptr.is_null() {
   355	        return None;
   356	    }
   357	    (&*ptr).gpus.gpu_id_of_minor(u32::from(minor))
   358	}
   359	
   360	/// Cross-node lookup of a `0x3e` sysmem or `0x40` video memory object for `/dev/nvidia-rs-uvm`.
   361	/// Returns `(is_video, mem_gpu_id, token_or_vram_offset, size, pte_kind)`.
   362	#[cfg(not(nv_rs_edu_guest))]
   363	pub(crate) unsafe fn lookup_memory(client: u32, handle: u32) -> Option<(bool, u32, u64, u64, u8)> {
   364	    let ptr = RMAPI_NODE_PTR;
   365	    if ptr.is_null() {
   366	        return None;
   367	    }
   368	    let obj = (&*ptr).classes.memory.find(client, handle)?;
   369	    match obj.backing {
   370	        nv_rs_core::rmapi::memory::Backing::System { pages, .. }
   371	        | nv_rs_core::rmapi::memory::Backing::UserPages { pages, .. } => {
   372	            Some((false, obj.gpu, pages, obj.size, 0))
   373	        }
   374	        nv_rs_core::rmapi::memory::Backing::Video {
   375	            offset, pte_kind, ..
   376	        } => Some((true, obj.gpu, offset, obj.size, pte_kind)),
   377	        _ => None,
   378	    }
   379	}
   380	
   381	/// Commits or revokes the UVM page directory on an externally owned `0x90f1` VA space.
   382	#[cfg(not(nv_rs_edu_guest))]
   383	pub(crate) unsafe fn set_vaspace_page_directory(
src/nvidia/kernel/gpu.rs:239:    pub fn runtime_suspend(
kernel-open/nvidia/gpu_owner.c:272:int nv_rs_runtime_request_hshub_update(struct nv_rs_pci *pci, u32 cfg0, u32 cfg1, u32 cfg2, u32 cfg6)
kernel-open/nvidia/gpu_owner.c:301:int nv_rs_runtime_request_gr_reset(struct nv_rs_pci *pci)
src/nvidia/kernel/rmapi_engine.rs:62:    fn nv_rs_runtime_request_gr_reset(pci: *mut c_void) -> i32;
src/nvidia/kernel/rmapi_engine.rs:63:    fn nv_rs_runtime_request_hshub_update(
src/nvidia/kernel/rmapi_engine.rs:2874:            let reset_rc = unsafe { nv_rs_runtime_request_gr_reset(self.pci) };
src/nvidia/kernel/rmapi_engine.rs:4382:                let rc = unsafe { nv_rs_runtime_request_hshub_update(eng.pci, c0, c1, c2, c6) };
src/nvidia/kernel/rmapi_engine.rs:4486:                    let rc = unsafe { nv_rs_runtime_request_hshub_update(eng.pci, c0, c1, c2, c6) };

codex
The first park does signal success to the normal worker. I found two paths that break that contract afterward: last close never requests worker stop, and a diagnostic open can enter the same park loop as the worker. I’m checking the PM and FFI paths for related lock dependencies.
exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gpu.rs | sed -n '228,276p'
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2238,2265p;2710,2753p'
git grep -nE 'pm_verify_alive\\(|power_get\\(' -- 'src/nvidia/kernel/*.rs'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   228	            restart_runtime: cur & PM_FLAG_RUNTIME_ENGINES_SAVED != 0,
   229	        }
   230	    }
   231	
   232	    pub fn finish_resume(&self) {
   233	        self.flags.store(0, Ordering::Release);
   234	        self.transitions.fetch_add(1, Ordering::AcqRel);
   235	    }
   236	
   237	    /// Mirrors 580.178.04 `rm_transition_dynamic_power(enter=true)` (`0x6ee4ee0`)
   238	    /// and `_nv000768rm`: returns `-EAGAIN` (`-11`) when active leases hold the GPU.
   239	    pub fn runtime_suspend(
   240	        &self,
   241	        active_refs: u32,
   242	        runtime_was_active: bool,
   243	    ) -> Result<RuntimeSuspendDecision, i32> {
   244	        let cur = self.flags.load(Ordering::Acquire);
   245	        if cur & (PM_FLAG_SUSPENDED | PM_FLAG_RUNTIME_SUSPENDED) != 0 {
   246	            return Ok(RuntimeSuspendDecision::Noop);
   247	        }
   248	        if active_refs > 1 {
   249	            return Err(-11);
   250	        }
   251	        let mut next = cur | PM_FLAG_RUNTIME_SUSPENDED;
   252	        if runtime_was_active {
   253	            next |= PM_FLAG_RUNTIME_ENGINES_SAVED;
   254	        }
   255	        self.flags.store(next, Ordering::Release);
   256	        Ok(RuntimeSuspendDecision::Perform)
   257	    }
   258	
   259	    /// Mirrors 580.178.04 `rm_transition_dynamic_power(enter=false)` (`0x6ee4ee0`).
   260	    pub fn runtime_resume(&self) -> RuntimeResumeDecision {
   261	        let cur = self.flags.load(Ordering::Acquire);
   262	        if cur & PM_FLAG_SUSPENDED != 0 || cur & PM_FLAG_RUNTIME_SUSPENDED == 0 {
   263	            return RuntimeResumeDecision::Noop;
   264	        }
   265	        let restart_runtime = cur & PM_FLAG_RUNTIME_ENGINES_SAVED != 0;
   266	        self.flags.store(0, Ordering::Release);
   267	        self.transitions.fetch_add(1, Ordering::AcqRel);
   268	        RuntimeResumeDecision::Perform { restart_runtime }
   269	    }
   270	}
   271	/// Linear private per-device CPU graph. Finish releases the instance only AFTER
   272	/// graph children and DMA have closed; failed phases retain the exact owner.
   273	pub(crate) struct SoftwareOwner {
   274	    pub allocation: NonNull<c_void>,
   275	    pub operations: &'static SoftwareOperations,
   276	}
  2238	    ok &= release_slot(&mut ws.radix3_dma, dma);
  2239	    for slot in ws.r595_logs.iter_mut() {
  2240	        ok &= release_slot(slot, dma);
  2241	    }
  2242	    for slot in ws.radix3_data.iter_mut() {
  2243	        ok &= release_slot(slot, dma);
  2244	    }
  2245	    ok
  2246	}
  2247	
  2248	/// Frees an R595 boot's memory once nothing on the device can address it (COT never sent,
  2249	/// or GSP confirmed halted). Any buffer that fails to release, or a DMA context that fails
  2250	/// to close, keeps the whole workspace and context owned in the parking table (as "cleanup
  2251	/// pending", which blocks a new boot of this GPU) instead of dropping descriptors or
  2252	/// leaking an open context unowned. Returns whether everything was freed.
  2253	#[inline(never)]
  2254	fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
  2255	    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
  2256	        drop(ws);
  2257	        return true;
  2258	    }
  2259	    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
  2260	    park_r595(gpu_id, ws, dma, false);
  2261	    false
  2262	}
  2263	
  2264	/// Allocates and fills the R595 boot memory (steps 1–2 of `gsp_boot_r595`): queue block,
  2265	/// LibOS init arguments, `RMARGS`, log buffers. Leaves the CPU queue state in
  2710	    let mut phase = R595Phase::Admission;
  2711	    let r = boot_gsp_rm_r595_phased(lease, boot_id, fw_family, family, loaded, level, &mut phase);
  2712	    // Terminal note for every exit, after retirement or parking (Codex round 16): 0 on
  2713	    // success, else phase << 16 | -errno.
  2714	    note_r595_exit(lease.pci_token(), phase as u32, r);
  2715	    r
  2716	}
  2717	
  2718	/// `NOTE_R595_EXIT`: 0 on success, else `phase << 16 | -errno`. Phase 0 is the R595 entry
  2719	/// before `boot_gsp_rm_r595` (bootstrap availability, boot claim, recovery latch,
  2720	/// firmware request).
  2721	fn note_r595_exit(pci: *mut c_void, phase: u32, r: Result<(), i32>) {
  2722	    let v = match r {
  2723	        Ok(()) => 0,
  2724	        Err(e) => (phase << 16) | (e.unsigned_abs() & 0xffff),
  2725	    };
  2726	    unsafe { nv_rs_bringup_note(pci, NOTE_R595_EXIT, v) };
  2727	}
  2728	
  2729	/// Where a `gsp_abi=595` boot was when it returned (`NOTE_R595_EXIT` bits 16..).
  2730	#[derive(Clone, Copy)]
  2731	#[repr(u32)]
  2732	enum R595Phase {
  2733	    /// Bootstrap availability, recovery latch, park/live-slot admission.
  2734	    Admission = 1,
  2735	    /// Workspace/DMA allocation and staging (`prepare_r595_*`).
  2736	    Prepare = 2,
  2737	    /// Read-only pre-boot checks (GFW boot, fuse, CC).
  2738	    PreBootChecks = 3,
  2739	    /// `pci_set_master`.
  2740	    BusMaster = 4,
  2741	    /// Clock boost, WPR2, FB size, FSP/COT, INIT_DONE, post-init RPCs and unload.
  2742	    Boot = 5,
  2743	    /// Teardown: clock-boost disable, release or park.
  2744	    Teardown = 6,
  2745	}
  2746	
  2747	const NOTE_R595_EXIT: u32 = 0x4753_0007;
  2748	/// FB hub sysmem flush: the pair at admission (0x08 LO, 0x09 HI, must be 0/0) and the
  2749	/// readback after programming (0x0a LO, 0x0b HI).
  2750	const NOTE_R595_FLUSH: u32 = 0x4753_0008;
  2751	
  2752	#[inline(never)]
  2753	fn boot_gsp_rm_r595_phased(
src/nvidia/kernel/adapter_start.rs:1904:pub unsafe extern "C" fn nv_rs_gpu_pm_verify_alive(storage: *mut crate::gpu::KernelGpu) -> i32 {
src/nvidia/kernel/gpu.rs:12:    fn nv_rs_pci_power_get(pci: *mut c_void) -> i32;
src/nvidia/kernel/gpu.rs:536:        let status = nv_rs_pci_power_get(pci.as_ptr());

exec
/bin/bash -lc "git grep -nE 'nv_rs_rmapi_.*lock|nv_rs_rm_api_lock|notify_suspend' -- 'kernel-open/nvidia/uvm_node.c' 'kernel-open/nvidia/uvm_*.c' 'kernel-open/nvidia/rmapi*.c' | grep -v 'rmapi_node.c' | head -100
nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '588,605p'
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '336,356p'
git grep -n 'fn is_gsp_rm_arch' -- '*.rs'
nl -ba kernel-open/nvidia/pci_driver.c | sed -n '56,102p'
git grep -nE 'execute_kernel_rmapi_op|nv_rs_rm_api_lock' -- '*.c' | head -100" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   588	    pub suspend: u32,
   589	    pub halt: u32,
   590	}
   591	
   592	impl R595UnloadPolls {
   593	    /// Reply: `_issueRpcAndWait` grants `defaultus + defaultus / 2` (6 s with the Linux
   594	    /// graphics default); suspend and halt: `GPU_TIMEOUT_DEFAULT` (4 s).
   595	    pub const SILICON: Self = Self {
   596	        send: 100_000,
   597	        reply: 600_000,
   598	        suspend: 400_000,
   599	        halt: 400_000,
   600	    };
   601	}
   602	
   603	/// `kgspUnloadRm` (normal unload) for GSP-RM booted by FSP: `UNLOADING_GUEST_DRIVER`
   604	/// (`rpc_unloading_guest_driver_v1F_07` = {bInPMTransition 0, bGc6Entering 0, newLevel 0})
   605	/// sent with `_issueRpcAndWait` (header sequence `sequence`, the RPC counter), wait for
   336	        addr_of_mut!((*ws).bootloader_dma).write(None);
   337	        addr_of_mut!((*ws).r595_wpr).write(None);
   338	        addr_of_mut!((*ws).r595_queue).write(None);
   339	        for i in 0..R595_QUEUE_PAGES {
   340	            addr_of_mut!((*ws).r595_queue_pages[i]).write(None);
   341	        }
   342	        addr_of_mut!((*ws).r595_libos).write(None);
   343	        addr_of_mut!((*ws).r595_rmargs).write(None);
   344	        addr_of_mut!((*ws).r595_state_monitor).write(None);
   345	        addr_of_mut!((*ws).r595_flush).write(None);
   346	        for i in 0..nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS {
   347	            addr_of_mut!((*ws).r595_logs[i]).write(None);
   348	        }
   349	        addr_of_mut!((*ws).r595_fmc_image).write(None);
   350	        addr_of_mut!((*ws).r595_fmc_params).write(None);
   351	        addr_of_mut!((*ws).r595_notify).write(None);
   352	    }
   353	}
   354	
   355	impl Drop for HeapWorkspace {
   356	    fn drop(&mut self) {
src/nvidia/kernel/gsp_bringup.rs:2083:pub const fn is_gsp_rm_arch(boot_id: &BootId) -> bool {
    56	}
    57	/* Register reads for the RM API device node: the locked BAR0 read of the PCI lease. The
    58	 * node only reads (rmapi_node.h); the lease reference taken at probe is dropped by it. */
    59	static int nv_rs_rmapi_read32(void *cookie, u64 offset, u32 *value)
    60	{
    61	    return nv_rs_pci_read32(cookie, offset, value);
    62	}
    63	static void nv_rs_rmapi_release(void *cookie)
    64	{
    65	    nv_rs_pci_put(cookie);
    66	}
    67	static int nv_rs_probe(struct pci_dev *pdev, const struct pci_device_id *id)
    68	{
    69	    struct nv_rs_gpu_owner *owner;
    70	    struct nv_rs_pci *lease;
    71	    struct nv_rs_probe_info info;
    72	    int error;
    73	    (void)id;
    74	    if (!nv_rs_pci_target_matches(pci_target, pci_name(pdev))) return -ENODEV;
    75	    if (!nv_rs_pci_admitted((pdev->class >> 16) & 0xff,
    76	            (pdev->class >> 8) & 0xff, pdev->vendor, pdev->device,
    77	            pdev->subsystem_vendor, pdev->subsystem_device)) return -ENODEV;
    78	    error = nv_rs_pci_open(pdev, &lease);
    79	    if (error) return error;
    80	    error = nv_rs_pci_read32(lease, 0, &info.boot0);
    81	    if (error) goto fail_lease;
    82	    error = nv_rs_pci_read32(lease, 4, &info.boot1);
    83	    if (error) goto fail_lease;
    84	    error = nv_rs_pci_read32(lease, 0xa00, &info.boot42);
    85	    if (error) goto fail_lease;
    86	    if ((info.boot0 & info.boot42) == U32_MAX) {
    87	        error = -ENODEV; goto fail_lease;
    88	    }
    89	    info.vendor = pdev->vendor; info.device = pdev->device;
    90	    info.subvendor = pdev->subsystem_vendor; info.subdevice = pdev->subsystem_device;
    91	    error = nv_rs_gpu_owner_create(lease, &info, &owner);
    92	    if (error) goto fail_lease;
    93	    error = nv_rs_gpu_owner_register_open(owner);
    94	    if (error) {
    95	        nv_rs_gpu_owner_remove(owner);
    96	        return error;
    97	    }
    98	    pci_set_drvdata(pdev, owner);
    99	    /* RM API inventory (NV_ESC_CARD_INFO, probed ids). Failure only hides the GPU there. */
   100	    error = nv_rs_rmapi_node_gpu_add(pdev, info.boot0);
   101	    if (error < 0)
   102	        dev_warn(&pdev->dev, "not listed on the RM API control node (%d)\n", error);
kernel-open/nvidia/gpu_owner.c:237:    nv_rs_rm_api_lock();
kernel-open/nvidia/gpu_owner.c:436:void nv_rs_rm_api_lock(void) { mutex_lock(&rm_api); }

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/adapter_start.rs | sed -n '1896,1938p'
git grep -nE 'runtime_engines|gsp_abi' kernel-open/nvidia/gpu_owner.c kernel-open/nvidia/rmapi_node.c | head -28
git grep -nE 'nv_rs_uvm_.*(has|device|bind|unmap)|nv_rs_modeset' -- kernel-open/nvidia/rmapi_node.c | head -80
git grep -nE '\\.shutdown\\s*=|fn shutdown' -- 'kernel-open/nvidia/pci_driver.c'
git grep -nE 'retire\\(|fn release\\(' -- '*gpu_registry.rs' | head -40" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1896	    }
  1897	}
  1898	
  1899	/// Verify BAR0 `PMC_BOOT_0` is reachable and matches the probed chip across
  1900	/// S3/S4 suspend/resume and RTD3 runtime resume.
  1901	/// # Safety
  1902	/// `storage` is a live `KernelGpu` owned by the PCI driver.
  1903	#[no_mangle]
  1904	pub unsafe extern "C" fn nv_rs_gpu_pm_verify_alive(storage: *mut crate::gpu::KernelGpu) -> i32 {
  1905	    let lease = match GpuLease::acquire_pinned(storage) {
  1906	        Ok(lease) => lease,
  1907	        Err(err) => return err,
  1908	    };
  1909	    let expected = match lease.boot() {
  1910	        Ok(boot) => boot.boot0,
  1911	        Err(err) => return err,
  1912	    };
  1913	    let mut guard = match lease.lock_register_io() {
  1914	        Ok(guard) => guard,
  1915	        Err(err) => return err,
  1916	    };
  1917	    let observed = match guard.read(0x0000_0000) {
  1918	        Ok(val) => val,
  1919	        Err(err) => return err,
  1920	    };
  1921	    match verify_boot0_alive(expected, observed) {
  1922	        Ok(()) => {
  1923	            nv_rs_bringup_note(guard.pci_token(), NOTE_PM_ALIVE, observed);
  1924	            0
  1925	        }
  1926	        Err(err) => {
  1927	            nv_rs_bringup_note(guard.pci_token(), NOTE_PM_LOST, observed);
  1928	            err
  1929	        }
  1930	    }
  1931	}
  1932	
  1933	#[cfg(test)]
  1934	mod pm_verify_tests {
  1935	    use super::verify_boot0_alive;
  1936	
  1937	    #[test]
  1938	    fn boot0_alive_accepts_exact_match_and_rejects_lost_gpu() {
kernel-open/nvidia/gpu_owner.c:63:static bool runtime_engines;
kernel-open/nvidia/gpu_owner.c:64:module_param(runtime_engines, bool, 0400);
kernel-open/nvidia/gpu_owner.c:65:MODULE_PARM_DESC(runtime_engines, "Run faithful first-open stages through Level 9 + BAR1 and keep engines live across RM API / UVM sessions; tears down on remove");
kernel-open/nvidia/gpu_owner.c:66:bool nv_rs_runtime_engines(void) { return runtime_engines; }
kernel-open/nvidia/gpu_owner.c:321:    if (!owner || !runtime_engines)
kernel-open/nvidia/rmapi_node.c:70:extern bool nv_rs_rmapi_set_gsp_abi(u32 gsp_abi_ver);
kernel-open/nvidia/rmapi_node.c:185:    if (nv_rs_runtime_engines()) {
kernel-open/nvidia/rmapi_node.c:265:static unsigned int gsp_abi = 620;
kernel-open/nvidia/rmapi_node.c:266:module_param(gsp_abi, uint, 0444);
kernel-open/nvidia/rmapi_node.c:267:MODULE_PARM_DESC(gsp_abi,
kernel-open/nvidia/rmapi_node.c:273:                 "Reported NVIDIA userspace driver version string for NVML/libcuda matching (default 580.178.04, independent of gsp_abi; set e.g. 620.73.04 or 595.99.02 to match the installed userspace)");
kernel-open/nvidia/rmapi_node.c:340:               nv_rs_runtime_engines() ? 1u : 0u,
kernel-open/nvidia/rmapi_node.c:351:    if (!nv_rs_runtime_engines())
kernel-open/nvidia/rmapi_node.c:1119:    if (owner && nv_rs_runtime_engines()) {
kernel-open/nvidia/rmapi_node.c:1444:    if (nv_rs_runtime_engines() && result != 0)
kernel-open/nvidia/rmapi_node.c:1447:    if (nv_rs_runtime_engines() && result == 0) {
kernel-open/nvidia/rmapi_node.c:1816:    if (owner && nv_rs_runtime_engines()) {
kernel-open/nvidia/rmapi_node.c:1892:        if (!nv_rs_rmapi_set_gsp_abi(gsp_abi))
kernel-open/nvidia/rmapi_node.c:1893:            pr_warn("nvidia_rs: gsp_abi=%u is not 580, 595 or 620, keeping the default GSP-RM ABI\n",
kernel-open/nvidia/rmapi_node.c:1894:                    gsp_abi);
kernel-open/nvidia/rmapi_node.c:79:extern bool nv_rs_modeset_register_gpu(u32 gpu_id, u32 domain, u8 bus, u8 slot, u8 function,
kernel-open/nvidia/rmapi_node.c:81:extern bool nv_rs_modeset_unregister_gpu(u32 gpu_id);
kernel-open/nvidia/rmapi_node.c:1680:    nv_rs_modeset_register_gpu(((gpu.domain & 0xffffU) << 16) | ((u32)gpu.bus << 8) | (u32)gpu.slot,
kernel-open/nvidia/rmapi_node.c:1780:    nv_rs_uvm_unmap_gpu_dev(&pdev->dev);
kernel-open/nvidia/rmapi_node.c:1790:    nv_rs_modeset_unregister_gpu((((u32)pci_domain_nr(pdev->bus) & 0xffffU) << 16) |
reports/checkpoints/gpu-registry-aec4c8d28c39/src/nvidia/kernel/gpu_registry.rs:202:pub unsafe extern "C" fn nv_rs_gpu_registry_retire(gpu: *mut KernelGpu, key: *const Key) -> i32 {
reports/checkpoints/gpu-registry-aec4c8d28c39/tests/dma-mock/gpu_registry.rs:96:                    unsafe { registry::nv_rs_gpu_registry_retire(self.raw, &self.key) },
reports/checkpoints/gpu-registry-aec4c8d28c39/tests/dma-mock/gpu_registry.rs:146:        unsafe { registry::nv_rs_gpu_registry_retire(next.raw, &old) },
src/nvidia/kernel/gpu_registry.rs:202:pub unsafe extern "C" fn nv_rs_gpu_registry_retire(gpu: *mut KernelGpu, key: *const Key) -> i32 {
tests/dma-mock/gpu_registry.rs:100:                    unsafe { registry::nv_rs_gpu_registry_retire(self.raw, &self.key) },
tests/dma-mock/gpu_registry.rs:166:        unsafe { registry::nv_rs_gpu_registry_retire(next.raw, &old) },

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/adapter_start.rs | sed -n '1790,1870p'
grep -nE 'bar1_bringup|lock_register_io|level9' src/nvidia/kernel/adapter_start.rs | tail -40
nl -ba kernel-open/nvidia/pci_driver.c | sed -n '328,354p'
git grep -nE 'nv_rs_gpu_module_get\\(' src/nvidia/kernel/gpu.rs
nl -ba kernel-open/nvidia/uvm_node.c | sed -n '70,105p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1790	                    if !core::ptr::eq(owner, current.registry()) {
  1791	                        return Err(-19);
  1792	                    }
  1793	                    initialize_timeout(view, &mut current, &mut services)
  1794	                })?;
  1795	                drop(guard);
  1796	                let inventory = unsafe { nv_rs_hardware_inventory() };
  1797	                let runtime = unsafe { nv_rs_runtime_engines() };
  1798	                let level = if runtime {
  1799	                    9
  1800	                } else {
  1801	                    unsafe { nv_rs_bringup_level() }
  1802	                };
  1803	                run_first_open_stages(&lease, inventory, runtime, level)
  1804	            })?
  1805	        })?
  1806	    })();
  1807	    result.map_or_else(|error| error, |()| 0)
  1808	}
  1809	
  1810	#[derive(Debug)]
  1811	pub(crate) enum PmuWaitError {
  1812	    Device(device_software::Error),
  1813	    TimeoutAssociation(timeout_runtime::Error),
  1814	    Service(NvStatus),
  1815	}
  1816	
  1817	/// Drive PMU readiness with the actual timeout record for this locked GPU.
  1818	/// # Safety
  1819	/// The caller owns the startup phase, same-GPU PMU lifecycle, IRQ dispatcher
  1820	/// and any firmware storage. Providers must not reacquire the operation lock.
  1821	pub(crate) unsafe fn wait_pmu_ready(
  1822	    lease: &GpuLease,
  1823	    guard: &mut LockedGpuRegisters,
  1824	    services: &mut dyn pmu_wait::Services,
  1825	    io: &mut dyn timeout::Io,
  1826	    mode: pmu_wait::Mode,
  1827	) -> Result<ExecutedStatus, PmuWaitError> {
  1828	    let data = pmu_timeout_data(lease, guard)?;
  1829	    pmu_wait::wait(services, io, &data, mode).map_err(PmuWaitError::Service)
  1830	}
  1831	
  1832	unsafe fn pmu_timeout_data(
  1833	    lease: &GpuLease,
  1834	    guard: &mut LockedGpuRegisters,
  1835	) -> Result<timeout::Data, PmuWaitError> {
  1836	    device_software::with(lease, guard, |mut view| {
  1837	        view.with_timeout_data(|data| timeout::Data {
  1838	            default_us: data.default_us,
  1839	            default_flags: data.default_flags,
  1840	            gpu: data.gpu,
  1841	        })
  1842	    })
  1843	    .map_err(PmuWaitError::Device)?
  1844	    .map_err(PmuWaitError::TimeoutAssociation)
  1845	}
  1846	
  1847	/// # Safety
  1848	/// The supplied startup owns the serialized services for this GPU for the
  1849	/// duration of the wait. Its callbacks must not reacquire the GPU operation lock.
  1850	pub(crate) unsafe fn wait_pmu_startup<O: PmuStartupOwner + ?Sized>(
  1851	    lease: &GpuLease,
  1852	    guard: &mut LockedGpuRegisters,
  1853	    startup: &mut PmuStartup<'_, '_, '_, O>,
  1854	    io: &mut dyn timeout::Io,
  1855	    mode: pmu_wait::Mode,
  1856	) -> Result<ExecutedStatus, PmuWaitError> {
  1857	    if !lease.matches_pci(startup.pci_token()) {
  1858	        return Err(PmuWaitError::Service(NvStatus(0x40)));
  1859	    }
  1860	    wait_pmu_ready(lease, guard, startup, io, mode)
  1861	}
  1862	
  1863	/// # Safety
  1864	/// Same GPU and serialization contract as the startup wait. The completion
  1865	/// receiver must remain valid if the command remains in flight after an error.
  1866	pub(crate) unsafe fn submit_pmu_sync<O: PmuStartupOwner + ?Sized>(
  1867	    lease: &GpuLease,
  1868	    guard: &mut LockedGpuRegisters,
  1869	    startup: &mut PmuStartup<'_, '_, '_, O>,
  1870	    io: &mut dyn timeout::Io,
3:    acr_bringup, bar1_bringup, device_software, fifo_bringup,
177:    let mut guard = unsafe { lease.lock_register_io() }?;
843:/// (`bar1_bringup::run`) follows while the space is still bound, and its
973:            Ok(()) => bar1_bringup::run(guard, &plan, &computed, default_us),
975:                bar1_bringup::not_run(pci);
1024:///   `bar1_bringup` (when `bringup_bar1=1` or persistent `run_runtime_hold`
1276:                bar1_bringup::not_run(pci);
1345:        let restored = match unsafe { self.lease.lock_register_io() }
1346:            .or_else(|_| unsafe { self.lease.lock_register_io() })
1438:        let guard = unsafe { self.lease.lock_register_io() };
1564:        let pci = unsafe { lease.lock_register_io() }?.pci_token();
1641:    let mut guard = unsafe { lease.lock_register_io() }?;
1750:                let mut guard = lease.lock_register_io()?;
1783:                let mut guard = lease.lock_register_io()?;
1913:    let mut guard = match lease.lock_register_io() {
   328	    { .vendor = 0x10de, .device = PCI_ANY_ID, .subvendor = PCI_ANY_ID,
   329	      .subdevice = PCI_ANY_ID, .class = PCI_BASE_CLASS_DISPLAY << 16,
   330	      .class_mask = 0xff0000 },
   331	    {0}
   332	};
   333	/* No MODULE_DEVICE_TABLE: do not autoload/compete for devices by product list. */
   334	static struct pci_driver nv_rs_driver = {
   335	    .name = "nvidia_rs", .id_table = nv_rs_ids,
   336	    .probe = nv_rs_probe, .remove = nv_rs_remove,
   337	#ifdef CONFIG_PM
   338	    .driver.pm = &nv_rs_pm_ops,
   339	#endif
   340	};
   341	int nv_rs_pci_driver_register(void)
   342	{
   343	    int error;
   344	    error = nv_rs_gpu_owner_queue_init();
   345	    if (error) return error;
   346	    error = pci_register_driver(&nv_rs_driver);
   347	    if (error) nv_rs_gpu_owner_queue_destroy();
   348	    return error;
   349	}
   350	void nv_rs_pci_driver_unregister(void)
   351	{
   352	    pci_unregister_driver(&nv_rs_driver);
   353	    /* External GPU leases pin the module. Base-only removal may queue cleanup
   354	     * during exit; the owner queue waits for every pending timer/worker owner. */
src/nvidia/kernel/gpu.rs:14:    fn nv_rs_gpu_module_get() -> bool;
src/nvidia/kernel/gpu.rs:400:        if !nv_rs_gpu_module_get() {
    70	void *nv_rs_uvm_kvzalloc(size_t size);
    71	void nv_rs_uvm_kvfree(void *ptr);
    72	
    73	static void nv_rs_uvm_fault_work_fn(struct work_struct *work)
    74	{
    75	    u32 mapped = 0;
    76	    u32 replays = 0;
    77	    u32 raw = 0;
    78	    u32 cancelled_gpu_id = 0;
    79	    u64 cancelled_inst_ptr = 0;
    80	    u64 cancelled_va = 0;
    81	    (void)work;
    82	    if (!atomic_read(&nv_rs_uvm_fault_poll_active))
    83	        return;
    84	    if (mutex_trylock(&nv_rs_uvm_lock)) {
    85	        raw = nv_rs_uvm_service_replayable_faults(&mapped, &replays,
    86	                                                  &cancelled_gpu_id,
    87	                                                  &cancelled_inst_ptr,
    88	                                                  &cancelled_va);
    89	        mutex_unlock(&nv_rs_uvm_lock);
    90	        if (raw > 0) {
    91	            pr_info("nvidia_rs: UVM replayable fault batch serviced: raw=%u mapped=%u replays=%u\n",
    92	                    raw, mapped, replays);
    93	        }
    94	        if (cancelled_inst_ptr != 0) {
    95	            nv_rs_rmapi_handle_rc_fault(cancelled_gpu_id, cancelled_inst_ptr,
    96	                                        cancelled_va, 31);
    97	        }
    98	    }
    99	    if (atomic_read(&nv_rs_uvm_fault_poll_active))
   100	        schedule_delayed_work(&nv_rs_uvm_fault_work, 1);
   101	}
   102	
   103	void nv_rs_uvm_fault_poll_start(void)
   104	{
   105	    atomic_set(&nv_rs_uvm_fault_poll_active, 1);

exec
/bin/bash -lc "grep -nE 'nv_rs_rmapi_(os_alloc|gpu_dev|gpu_pci|gpu_owner|owner.*get|gpu_get)|mutex_lock\\(&nv_rs_rmapi_lock' kernel-open/nvidia/rmapi_node.c | head -100
nl -ba src/nvidia/kernel/adapter_start.rs | sed -n '1400,1468p;1550,1602p'
grep -nE 'run_runtime_hold|fn run\\(' src/nvidia/kernel/bar1_bringup.rs
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2348,2377p;1475,1559p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
145:static DEFINE_SPINLOCK(nv_rs_rmapi_gpu_dev_lock);
456:void nv_rs_rmapi_session_lock(void) { mutex_lock(&nv_rs_rmapi_lock); }
475:u32 nv_rs_rmapi_os_alloc_pages(u64 count, u64 page, bool contiguous, u32 cache, u64 *token);
493:struct device *nv_rs_rmapi_gpu_device_get(u32 gpu_id)
499:    spin_lock_irqsave(&nv_rs_rmapi_gpu_dev_lock, flags);
508:    spin_unlock_irqrestore(&nv_rs_rmapi_gpu_dev_lock, flags);
512:static bool nv_rs_rmapi_gpu_device_live(u32 gpu_id, struct device *dev)
518:    spin_lock_irqsave(&nv_rs_rmapi_gpu_dev_lock, flags);
528:    spin_unlock_irqrestore(&nv_rs_rmapi_gpu_dev_lock, flags);
540:    spin_lock_irqsave(&nv_rs_rmapi_gpu_dev_lock, flags);
549:    spin_unlock_irqrestore(&nv_rs_rmapi_gpu_dev_lock, flags);
719:u32 nv_rs_rmapi_os_alloc_pages(u64 count, u64 page, bool contiguous, u32 cache, u64 *token)
846:    dev = nv_rs_rmapi_gpu_device_get(gpu_id);
863:    if (!nv_rs_rmapi_gpu_device_live(gpu_id, dev)) {
1115:    mutex_lock(&nv_rs_rmapi_lock);
1126:    mutex_lock(&nv_rs_rmapi_lock);
1144:    mutex_lock(&nv_rs_rmapi_lock);
1208:    mutex_lock(&nv_rs_rmapi_lock);
1231:    mutex_lock(&nv_rs_rmapi_lock);
1254:    mutex_lock(&nv_rs_rmapi_lock);
1291:    mutex_lock(&nv_rs_rmapi_lock);
1636:    mutex_lock(&nv_rs_rmapi_lock);
1653:    mutex_lock(&nv_rs_rmapi_lock);
1665:        spin_lock_irqsave(&nv_rs_rmapi_gpu_dev_lock, flags);
1669:        spin_unlock_irqrestore(&nv_rs_rmapi_gpu_dev_lock, flags);
1674:        mutex_lock(&nv_rs_rmapi_lock);
1707:    mutex_lock(&nv_rs_rmapi_lock);
1727:    mutex_lock(&nv_rs_rmapi_lock);
1732:        spin_lock_irqsave(&nv_rs_rmapi_gpu_dev_lock, flags);
1734:        spin_unlock_irqrestore(&nv_rs_rmapi_gpu_dev_lock, flags);
1754:    mutex_lock(&nv_rs_rmapi_lock);
1761:        spin_lock_irqsave(&nv_rs_rmapi_gpu_dev_lock, flags);
1766:        spin_unlock_irqrestore(&nv_rs_rmapi_gpu_dev_lock, flags);
1807:    mutex_lock(&nv_rs_rmapi_lock);
1821:    mutex_lock(&nv_rs_rmapi_lock);
1839:    mutex_lock(&nv_rs_rmapi_lock);
1858:    mutex_lock(&nv_rs_rmapi_lock);
  1400	        self.bar2_result
  1401	            .map_or(Ok(()), |result| result.map(|_| ()))?;
  1402	        self.nvdec_result.unwrap_or(Ok(()))?;
  1403	        self.fifo_result.unwrap_or(Ok(()))?;
  1404	        self.graphics_result.unwrap_or(Ok(()))?;
  1405	        self.acr_result.unwrap_or(Ok(()))?;
  1406	        self.pmu_result.unwrap_or(Ok(()))?;
  1407	        self.bar1_result.unwrap_or(Ok(()))?;
  1408	        let pre_status = pre_init_outcome.map_err(status_errno)?;
  1409	        if pre_status != NvStatus::OK {
  1410	            return Err(status_errno(pre_status));
  1411	        }
  1412	        if let Some(outcome) = init_outcome {
  1413	            let status = outcome.map_err(status_errno)?;
  1414	            if status != NvStatus::OK {
  1415	                return Err(status_errno(status));
  1416	            }
  1417	        }
  1418	        if let Some(outcome) = load_outcome {
  1419	            let status = outcome.map_err(status_errno)?;
  1420	            if status != NvStatus::OK {
  1421	                return Err(status_errno(status));
  1422	            }
  1423	        }
  1424	        if self.runtime {
  1425	            Ok(())
  1426	        } else {
  1427	            Err(-95)
  1428	        }
  1429	    }
  1430	}
  1431	
  1432	impl stage::Services for StageOwner<'_> {
  1433	    fn acquire_gpu_locks(&mut self) -> Result<ExecutedStatus, NvStatus> {
  1434	        if self.guard.is_some() {
  1435	            return Err(NvStatus::INVALID_LOCK_STATE);
  1436	        }
  1437	        // First open runs on one sleepable task, which also drops the guard.
  1438	        let guard = unsafe { self.lease.lock_register_io() };
  1439	        self.guard = Some(guard.map_err(|_| NvStatus(0x40))?);
  1440	        Ok(ExecutedStatus::completed(NvStatus::OK))
  1441	    }
  1442	    fn release_gpu_locks(&mut self) {
  1443	        self.guard = None;
  1444	    }
  1445	    fn sanity(&mut self) -> Result<Sanity, NvStatus> {
  1446	        let guard = self.guard.as_mut().ok_or(NvStatus::INVALID_LOCK_STATE)?;
  1447	        unsafe {
  1448	            device_software::with(self.lease, guard, |view| {
  1449	                view.parent.with_image(|image| Sanity {
  1450	                    gpu_908: u32::from_le_bytes([
  1451	                        image[0x908],
  1452	                        image[0x909],
  1453	                        image[0x90a],
  1454	                        image[0x90b],
  1455	                    ]),
  1456	                    connected_915: image[0x915] != 0,
  1457	                    gpu_917: image[0x917] != 0,
  1458	                    gpu_918: u16::from_le_bytes([image[0x918], image[0x919]]),
  1459	                    gpu_91d: image[0x91d] != 0,
  1460	                })
  1461	            })
  1462	        }
  1463	        .map_err(|_| NvStatus(0x40))?
  1464	        .map_err(|_| NvStatus(0x40))
  1465	    }
  1466	    fn state_pre_init(&mut self) -> Result<ExecutedStatus, NvStatus> {
  1467	        if self.level == 0 {
  1468	            return Err(NvStatus::NOT_SUPPORTED);
  1550	
  1551	#[inline(never)]
  1552	fn run_first_open_stages(
  1553	    lease: &GpuLease,
  1554	    inventory: bool,
  1555	    runtime: bool,
  1556	    level: u32,
  1557	) -> Result<(), i32> {
  1558	    if inventory {
  1559	        log_inventory(lease)?;
  1560	    }
  1561	    // Level 5+ needs the firmware container. Request it while the register lock
  1562	    // is not held (`request_firmware` may sleep).
  1563	    let firmware = if level >= 5 {
  1564	        let pci = unsafe { lease.lock_register_io() }?.pci_token();
  1565	        Some(unsafe { LoadedPack::request_gv100(pci) })
  1566	    } else {
  1567	        None
  1568	    };
  1569	    let bar1_option = unsafe { nv_rs_bringup_bar1() };
  1570	    let mut stages = StageOwner::new(lease, firmware, level, runtime, inventory, bar1_option);
  1571	    let pre_init_outcome = stage::pre_init(&mut stages);
  1572	    let mut init_outcome = None;
  1573	    let mut load_outcome = None;
  1574	    if level >= 1 && pre_init_outcome == Ok(NvStatus::OK) {
  1575	        let init = stage::init(&mut stages);
  1576	        init_outcome = Some(init);
  1577	        if init == Ok(NvStatus::OK) {
  1578	            load_outcome = Some(stage::load(&mut stages, 0));
  1579	        }
  1580	    }
  1581	    stages.finish_result(pre_init_outcome, init_outcome, load_outcome)
  1582	}
  1583	
  1584	/// Note codes for Maxwell (`GM107`–`GM206`) & Pascal (`GP100`–`GP108`) pre-GSP bring-up.
  1585	const NOTE_LEGACY_CHIP: u32 = 0x4c47_0001;
  1586	const NOTE_LEGACY_STAGE: u32 = 0x4c47_0002;
  1587	const NOTE_LEGACY_ACR: u32 = 0x4c47_0003;
  1588	const NOTE_LEGACY_FECS_SZ: u32 = 0x4c47_0004;
  1589	
  1590	/// Executes a slice of `legacy_hal::MmioOp` against a locked BAR0 register guard,
  1591	/// returning the last read value (if any).
  1592	#[inline(never)]
  1593	fn exec_legacy_mmio_ops(
  1594	    guard: &mut LockedGpuRegisters,
  1595	    ops: &[nv_rs_core::gpu::legacy_hal::MmioOp],
  1596	) -> Result<u32, i32> {
  1597	    use nv_rs_core::gpu::legacy_hal::MmioOp;
  1598	    let mut last_read = 0u32;
  1599	    for &op in ops {
  1600	        match op {
  1601	            MmioOp::Write32 { reg, val } => guard.write(reg, val)?,
  1602	            MmioOp::Read32 { reg } => last_read = guard.read(reg)?,
367:pub(crate) fn run(
663:pub(crate) fn run_runtime_hold(
  1475	    fn teardown(&mut self) {
  1476	        if self.active && !self.engine.r595.ws.is_null() && !self.pci.is_null() {
  1477	            self.teardown_r595();
  1478	            return;
  1479	        }
  1480	        if self.active && !self.pci.is_null() && !self.workspace.is_null() {
  1481	            let queue = match (
  1482	                self.dma.as_mut(),
  1483	                self.cmdq_dma.as_ref(),
  1484	                self.msgq_dma.as_ref(),
  1485	            ) {
  1486	                (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
  1487	                    dma,
  1488	                    cmdq,
  1489	                    msgq,
  1490	                }),
  1491	                _ => None,
  1492	            };
  1493	            let mut host = GspPciHost {
  1494	                pci: self.pci,
  1495	                reg_save_area: [0; 8],
  1496	                queue,
  1497	            };
  1498	            let ws = unsafe { &mut *self.workspace };
  1499	            let st = self.engine.unloading_guest_driver(
  1500	                &mut host,
  1501	                &mut ws.cmdq,
  1502	                &mut ws.msgq,
  1503	                &mut ws.scratch,
  1504	                &mut ws.tx_payload,
  1505	                &mut ws.rx_payload,
  1506	                false,
  1507	                false,
  1508	                0,
  1509	            );
  1510	            let note_val = match st {
  1511	                Ok(s) => s.0,
  1512	                Err(s) => 0x8000_0000 | s.0,
  1513	            };
  1514	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1515	        }
  1516	        // `kgspTeardown_TU102` resets the GSP before FWSEC-SB and Booter Unload, so the
  1517	        // engine can no longer write through the addresses it was handed before anything
  1518	        // it addressed is torn down. A failed `UNLOADING_GUEST_DRIVER` leaves GSP-RM
  1519	        // running, which is exactly when that ordering matters.
  1520	        let engine_stopped = if self.pci.is_null() || !reset_gsp_falcon_applies_to(self.family) {
  1521	            false
  1522	        } else {
  1523	            let mut host = GspPciHost {
  1524	                pci: self.pci,
  1525	                reg_save_area: [0; 8],
  1526	                queue: None,
  1527	            };
  1528	            reset_gsp_falcon(&mut host).is_ok()
  1529	        };
  1530	        if let Some(mut dma) = self.dma.take() {
  1531	            if engine_stopped {
  1532	                if let Some(b) = self.bootloader_dma.take() {
  1533	                    b.release(&mut dma);
  1534	                }
  1535	                if let Some(b) = self.crash_report_dma.take() {
  1536	                    b.release(&mut dma);
  1537	                }
  1538	                if let Some(b) = self.signature_dma.take() {
  1539	                    b.release(&mut dma);
  1540	                }
  1541	                if let Some(b) = self.radix3_dma.take() {
  1542	                    b.release(&mut dma);
  1543	                }
  1544	                release_radix3_data(&mut self.radix3_data, &mut dma);
  1545	                if let Some(b) = self.msgq_dma.take() {
  1546	                    b.release(&mut dma);
  1547	                }
  1548	                if let Some(b) = self.cmdq_dma.take() {
  1549	                    b.release(&mut dma);
  1550	                }
  1551	                if let Some(b) = self.wpr_dma.take() {
  1552	                    b.release(&mut dma);
  1553	                }
  1554	                let _ = dma.close_in_place();
  1555	            }
  1556	            // If the engine could not be stopped, everything it can address stays
  1557	            // allocated: only the host-side descriptors are dropped.
  1558	        }
  1559	        if !self.workspace.is_null() {
  2348	            &mut ws.r595_libos_page,
  2349	            &mut ws.r595_rmargs_page,
  2350	            &mut ws.r595_q,
  2351	            &page_pa,
  2352	        )
  2353	        .map_err(status_errno)?;
  2354	        mem.fence();
  2355	    }
  2356	    unsafe {
  2357	        dma.write_backing(&libos.backing, 0, &ws.r595_libos_page)
  2358	            .map_err(|e| e.0)?;
  2359	        dma.write_backing(&rmargs.backing, 0, &ws.r595_rmargs_page)
  2360	            .map_err(|e| e.0)?;
  2361	    }
  2362	    Ok(())
  2363	}
  2364	
  2365	/// The GB20x FSP chain-of-trust start (`gsp_boot_gb20x`) is wired end to end but stays
  2366	/// off until a hardware bring-up session (VFIO guest, explicit approval) turns it on.
  2367	/// Booter Load (TU10x–AD10x) and GH100/GB10x are not implemented for R595.
  2368	const R595_GB20X_FSP_BOOT_ENABLED: bool = false;
  2369	
  2370	/// R595 live session (level >= 9) is held back (Codex round 10): the forwarding layer it
  2371	/// plugs into needs a common session lock, a guarded session reference, the runtime-worker
  2372	/// success path, last-close/PCI-removal teardown, and the stock CONTROL/ALLOC contracts
  2373	/// first. Until then level >= 9 boots, unloads and returns `-EOPNOTSUPP` as before.
  2374	const R595_LIVE_SESSION_ENABLED: bool = false;
  2375	
  2376	/// The gate's value as a string in the built module, so the trial tooling can check the
  2377	/// binary itself (`strings nvidia_rs.ko | grep NV_RS_R595_GB20X_GATE=`), not the source.

exec
/bin/bash -lc "git grep -n 'run_runtime_hold(' -- 'src/nvidia/kernel/*.rs'
nl -ba src/nvidia/kernel/bar1_bringup.rs | sed -n '658,693p'
nl -ba src/nvidia/kernel/adapter_start.rs | sed -n '1234,1281p'
git grep -n 'LockGuard::acquire' -- 'src/nvidia/kernel/rmapi_engine.rs'
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1854,1864p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/bar1_bringup.rs:663:pub(crate) fn run_runtime_hold(
src/nvidia/kernel/pmu_bringup.rs:2817:                                crate::bar1_bringup::run_runtime_hold(
   658	/// Uses BAR2 offsets starting at `0x10_0000` (1 MiB) so PMU's low BAR2 mappings
   659	/// remain untouched. Maps a 128 MiB 1:1 identity window (`0..0x0800_0000`) with
   660	/// 2 MiB huge pages so CPU `mmap` of `0x40` VRAM allocations works directly.
   661	#[cfg(not(nv_rs_edu_guest))]
   662	#[inline(never)]
   663	pub(crate) fn run_runtime_hold(
   664	    guard: &mut LockedGpuRegisters,
   665	    plan: &bar2_setup::Plan,
   666	    computed: &placement::Placement,
   667	    default_us: u32,
   668	    main_ctx_size: u64,
   669	    nvlink_ready: bool,
   670	    golden: &nv_rs_core::gpu::gr_golden::GoldenRegions<'_>,
   671	    on_gr_reset: &mut dyn FnMut(&mut LockedGpuRegisters) -> bool,
   672	    on_tick: &mut dyn FnMut(&mut LockedGpuRegisters),
   673	    on_hshub_update: &mut dyn FnMut(&mut LockedGpuRegisters, u32, u32, u32, u32) -> bool,
   674	) {
   675	    const BAR2_BASE_RUNTIME: u32 = 0x10_0000;
   676	    const IDENTITY_BYTES: u64 = 0x7fe0_0000; // 2 GiB - 2 MiB (4 PDE0s starting at VA 0x20_0000)
   677	    let pci = guard.pci_token();
   678	    let mut aperture = 0u64;
   679	    if unsafe { nv_rs_pci_bar1_bytes(pci, &mut aperture) } != 0 || aperture == 0 {
   680	        return;
   681	    }
   682	    let Some(pages) = pool(computed) else {
   683	        return;
   684	    };
   685	    let mut io = Bar1Io {
   686	        registers: guard,
   687	        default_us,
   688	        deadline_ns: 0,
   689	        pool: pages,
   690	        used: [false; POOL],
   691	        placed: 0,
   692	        bar2_base: BAR2_BASE_RUNTIME,
   693	    };
  1234	            );
  1235	            self.timer_status = Some(timer);
  1236	        }
  1237	        Ok(ExecutedStatus::completed(NvStatus::OK))
  1238	    }
  1239	
  1240	    #[inline(never)]
  1241	    fn run_load(&mut self) -> Result<ExecutedStatus, NvStatus> {
  1242	        let guard = self.guard.as_mut().ok_or(NvStatus::INVALID_LOCK_STATE)?;
  1243	        let pci = self.pci_token;
  1244	        let outcome = self.mc_load_status.unwrap_or(Err(NvStatus::NOT_SUPPORTED));
  1245	        // Levels 7 to 9 keep BAR2 bound until their own end, so levels 5 and
  1246	        // up run inside the BAR2 step (`upper_levels`); otherwise they follow it.
  1247	        let mut upper = Upper {
  1248	            firmware: self.firmware.as_ref(),
  1249	            level: self.level,
  1250	            ran: false,
  1251	            nvdec: None,
  1252	            fifo: None,
  1253	            graphics: None,
  1254	            acr: None,
  1255	            pmu: None,
  1256	        };
  1257	        let mut bar1: Option<Result<(), i32>> = None;
  1258	        let bar2 = if self.level >= 4 && outcome == Ok(NvStatus::OK) {
  1259	            Some(bar2_bringup(
  1260	                self.lease,
  1261	                guard,
  1262	                if self.level >= 7 {
  1263	                    Some(&mut upper)
  1264	                } else {
  1265	                    None
  1266	                },
  1267	                if self.bar1_option {
  1268	                    Some(&mut bar1)
  1269	                } else {
  1270	                    None
  1271	                },
  1272	            ))
  1273	        } else {
  1274	            if self.bar1_option {
  1275	                // The option needs the bound BAR2 space of level 4.
  1276	                bar1_bringup::not_run(pci);
  1277	                bar1 = Some(Err(-95));
  1278	            }
  1279	            None
  1280	        };
  1281	        let ran = upper.ran;
  1854	    // 0: stop requested (lock re-acquired); 1/3: GV100 GR reset / HSHUB requests, which
  1855	    // have no GSP meaning here; 2: tick.
  1856	    while unsafe { nv_rs_runtime_park_wait(pci) } != 0 {}
  1857	    {
  1858	        // Lock order rm_api -> nv_rs_rmapi_lock, as everywhere else.
  1859	        let _publish = SessionPublishGuard::acquire();
  1860	        teardown_gsp_rm(gpu_id);
  1861	    }
  1862	    unsafe { nv_rs_rm_api_unlock() };
  1863	}
  1864	

codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **J3/J4 · A diagnostic open can deadlock `rm_api`.** It calls first-open directly and can reuse an already parked R580 session. The second caller acquires `rm_api`, skips the first-park unlock because `runtime_parked` is already true, then tries to acquire the same mutex on stop. With no runtime owner, diagnostic level 9 instead tears down immediately and returns success. | [gpu_owner.c:568](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:568), [gsp_bringup.rs:3321](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3321), [gsp_bringup.rs:1853](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1853), [gpu_owner.c:209](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:209) | Give the runtime kthread sole ownership of park and teardown. Return an explicit result for a reused session and define the diagnostic open’s lifetime separately. |
| High | **J4 · Neither file close nor modeset close stops the worker.** With zero local devices freed, the session and its power reference survive last close. With `freed > 0`, release destroys the session directly and leaves the worker parked. The next open can return cached success with no session. | [rmapi_node.c:1144](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1144), [rmapi_node.c:1839](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1839), [rmapi_node.rs:1835](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:1835), [gpu_owner.c:324](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:324) | Track the last attachment independently of object destruction. Mark the owner stopping under the node lock, then drop that lock before waking and joining the worker. |
| High | **J4 · Removal can miss a new worker.** Removal drops the node lock before joining, which lets teardown acquire it. But an opener can already have copied `owner` and still be about to call `runtime_start`. Removal can stop an idle owner first. The delayed open can then start a worker after the stop, or, on the modeset path, access a retired owner. | [rmapi_node.c:1115](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1115), [rmapi_node.c:1776](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1776), [rmapi_node.c:1807](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1807), [gpu_owner.c:623](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:623) | Pin the owner when admitting an open. Close admission before removal, drain admitted starts, then join the worker and release the owner. |
| High | **J1 · The session and parking tables still have unlocked users.** Boot and pre-park checks read the session pool outside the publication lock. GV100 deactivation also reads it and can tear down the first active GSP session when its own GPU ID is zero. R595 boot and live teardown access the parking table under different locks. | [gsp_bringup.rs:3321](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3321), [gsp_bringup.rs:1847](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1847), [rmapi_node.rs:816](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:816), [gsp_bringup.rs:1582](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1582), [gsp_bringup.rs:1773](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1773), [gsp_bringup.rs:1467](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1467) | Reserve and withdraw sessions by exact GPU identity under one registry lock. Protect every parking-table access with a common lock. |
| High | **J2 · DMA exclusivity remains unproven.** Clearing the link before `take()` and skipping the legacy queue borrow fix the two reported operations. Forwarding still obtains a fresh `&mut LiveGspSession` and dereferences a pointer saved from an earlier mutable borrow of its inline DMA field. | [gsp_bringup.rs:3274](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3274), [gsp_bringup.rs:1891](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1891), [gsp_bringup.rs:948](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:948), [gsp_bringup.rs:1404](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1404) | Remove the stored DMA pointer. Pass disjoint, call-scoped borrows of DMA, queue storage and RPC state from the locked session. |
| High | **J4 · System suspend can leave a session published across D3hot.** A failed alive check skips stop and still powers down. Resume can then accept the worker’s cached success. On GV100 there is also an existing deadlock before stop: the alive check waits for the register lock held by the parked worker. | [pci_driver.c:158](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_driver.c:158), [pci_driver.c:202](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_driver.c:202), [adapter_start.rs:1913](/mnt/6tb/nvdriver/src/nvidia/kernel/adapter_start.rs:1913), [bar1_bringup.rs:664](/mnt/6tb/nvdriver/src/nvidia/kernel/bar1_bringup.rs:664), [bar1_bringup.rs:740](/mnt/6tb/nvdriver/src/nvidia/kernel/bar1_bringup.rs:740) | Withdraw forwarding and signal the worker before waiting on its register lock. Give lost devices a software-only stop path that retains DMA until safe. |
| High | **J4 · Runtime resume can wait on itself.** With runtime PM enabled and restart requested, the resume callback waits synchronously for worker readiness. First-open in that worker calls `pm_runtime_resume_and_get()` on the device whose resume is still in progress. Suspend records the global runtime setting, so even an idle owner can request this restart. | [pci_driver.c:269](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_driver.c:269), [pci_driver.c:308](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_driver.c:308), [gpu_owner.c:366](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:366), [gpu.rs:458](/mnt/6tb/nvdriver/src/nvidia/kernel/gpu.rs:458), [pci_adapter.c:101](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:101) | Save the owner’s actual running state. Restart after the PM callback completes or pass an already-powered context to the worker. |
| High | **Modeset/UVM · Shared RM state still has two lock domains.** Modeset executes against `ControlNode` under `rm_api`, and UVM reads its memory table under that lock. Ordinary ioctl execution and release mutate the same state under `nv_rs_rmapi_lock`. The new publication guard does not serialize these accesses. | [modeset_ffi.rs:330](/mnt/6tb/nvdriver/src/nvidia/kernel/modeset_ffi.rs:330), [rmapi_node.rs:1455](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:1455), [uvm_interface_ffi.rs:871](/mnt/6tb/nvdriver/src/nvidia/kernel/uvm_interface_ffi.rs:871), [rmapi_node.c:1440](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1440) | Guard shared node access at the FFI boundary with the node mutex. Keep callbacks and worker joins outside it. |
| Medium | **J3 · Worker success is conditional.** The first park of an installed, worker-owned session sets `runtime_error = 0` and completes readiness. R595 live mode remains gated and clean level 9 returns `-EOPNOTSUPP`. In the gated-on code, stage 4 precedes installation and the no-slot fallback returns apparent boot success. This is a source review only. | [gpu_owner.c:214](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:214), [gsp_bringup.rs:3241](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3241), [gsp_bringup.rs:3087](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3087), [gsp_bringup.rs:3263](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3263) | Return an installed-session handle or error. Emit stage 4 after successful publication and use that handle to signal readiness. |
| Medium | The GSP park loop consumes GR-reset and HSHUB requests without completing them. Any such requester waits for its five-second timeout. The existing generic park helper already completes unsupported requests. | [gsp_bringup.rs:1856](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1856), [gpu_owner.c:241](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:241), [gpu_owner.c:286](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:286), [gpu_owner.c:311](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:311) | Use `nv_rs_runtime_park()` for the sole GSP worker or explicitly complete both unsupported events. |

J1-J4 OPEN
tokens used
85,498
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **J3/J4 · A diagnostic open can deadlock `rm_api`.** It calls first-open directly and can reuse an already parked R580 session. The second caller acquires `rm_api`, skips the first-park unlock because `runtime_parked` is already true, then tries to acquire the same mutex on stop. With no runtime owner, diagnostic level 9 instead tears down immediately and returns success. | [gpu_owner.c:568](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:568), [gsp_bringup.rs:3321](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3321), [gsp_bringup.rs:1853](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1853), [gpu_owner.c:209](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:209) | Give the runtime kthread sole ownership of park and teardown. Return an explicit result for a reused session and define the diagnostic open’s lifetime separately. |
| High | **J4 · Neither file close nor modeset close stops the worker.** With zero local devices freed, the session and its power reference survive last close. With `freed > 0`, release destroys the session directly and leaves the worker parked. The next open can return cached success with no session. | [rmapi_node.c:1144](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1144), [rmapi_node.c:1839](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1839), [rmapi_node.rs:1835](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:1835), [gpu_owner.c:324](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:324) | Track the last attachment independently of object destruction. Mark the owner stopping under the node lock, then drop that lock before waking and joining the worker. |
| High | **J4 · Removal can miss a new worker.** Removal drops the node lock before joining, which lets teardown acquire it. But an opener can already have copied `owner` and still be about to call `runtime_start`. Removal can stop an idle owner first. The delayed open can then start a worker after the stop, or, on the modeset path, access a retired owner. | [rmapi_node.c:1115](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1115), [rmapi_node.c:1776](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1776), [rmapi_node.c:1807](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1807), [gpu_owner.c:623](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:623) | Pin the owner when admitting an open. Close admission before removal, drain admitted starts, then join the worker and release the owner. |
| High | **J1 · The session and parking tables still have unlocked users.** Boot and pre-park checks read the session pool outside the publication lock. GV100 deactivation also reads it and can tear down the first active GSP session when its own GPU ID is zero. R595 boot and live teardown access the parking table under different locks. | [gsp_bringup.rs:3321](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3321), [gsp_bringup.rs:1847](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1847), [rmapi_node.rs:816](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:816), [gsp_bringup.rs:1582](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1582), [gsp_bringup.rs:1773](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1773), [gsp_bringup.rs:1467](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1467) | Reserve and withdraw sessions by exact GPU identity under one registry lock. Protect every parking-table access with a common lock. |
| High | **J2 · DMA exclusivity remains unproven.** Clearing the link before `take()` and skipping the legacy queue borrow fix the two reported operations. Forwarding still obtains a fresh `&mut LiveGspSession` and dereferences a pointer saved from an earlier mutable borrow of its inline DMA field. | [gsp_bringup.rs:3274](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3274), [gsp_bringup.rs:1891](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1891), [gsp_bringup.rs:948](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:948), [gsp_bringup.rs:1404](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1404) | Remove the stored DMA pointer. Pass disjoint, call-scoped borrows of DMA, queue storage and RPC state from the locked session. |
| High | **J4 · System suspend can leave a session published across D3hot.** A failed alive check skips stop and still powers down. Resume can then accept the worker’s cached success. On GV100 there is also an existing deadlock before stop: the alive check waits for the register lock held by the parked worker. | [pci_driver.c:158](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_driver.c:158), [pci_driver.c:202](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_driver.c:202), [adapter_start.rs:1913](/mnt/6tb/nvdriver/src/nvidia/kernel/adapter_start.rs:1913), [bar1_bringup.rs:664](/mnt/6tb/nvdriver/src/nvidia/kernel/bar1_bringup.rs:664), [bar1_bringup.rs:740](/mnt/6tb/nvdriver/src/nvidia/kernel/bar1_bringup.rs:740) | Withdraw forwarding and signal the worker before waiting on its register lock. Give lost devices a software-only stop path that retains DMA until safe. |
| High | **J4 · Runtime resume can wait on itself.** With runtime PM enabled and restart requested, the resume callback waits synchronously for worker readiness. First-open in that worker calls `pm_runtime_resume_and_get()` on the device whose resume is still in progress. Suspend records the global runtime setting, so even an idle owner can request this restart. | [pci_driver.c:269](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_driver.c:269), [pci_driver.c:308](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_driver.c:308), [gpu_owner.c:366](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:366), [gpu.rs:458](/mnt/6tb/nvdriver/src/nvidia/kernel/gpu.rs:458), [pci_adapter.c:101](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:101) | Save the owner’s actual running state. Restart after the PM callback completes or pass an already-powered context to the worker. |
| High | **Modeset/UVM · Shared RM state still has two lock domains.** Modeset executes against `ControlNode` under `rm_api`, and UVM reads its memory table under that lock. Ordinary ioctl execution and release mutate the same state under `nv_rs_rmapi_lock`. The new publication guard does not serialize these accesses. | [modeset_ffi.rs:330](/mnt/6tb/nvdriver/src/nvidia/kernel/modeset_ffi.rs:330), [rmapi_node.rs:1455](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:1455), [uvm_interface_ffi.rs:871](/mnt/6tb/nvdriver/src/nvidia/kernel/uvm_interface_ffi.rs:871), [rmapi_node.c:1440](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1440) | Guard shared node access at the FFI boundary with the node mutex. Keep callbacks and worker joins outside it. |
| Medium | **J3 · Worker success is conditional.** The first park of an installed, worker-owned session sets `runtime_error = 0` and completes readiness. R595 live mode remains gated and clean level 9 returns `-EOPNOTSUPP`. In the gated-on code, stage 4 precedes installation and the no-slot fallback returns apparent boot success. This is a source review only. | [gpu_owner.c:214](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:214), [gsp_bringup.rs:3241](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3241), [gsp_bringup.rs:3087](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3087), [gsp_bringup.rs:3263](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3263) | Return an installed-session handle or error. Emit stage 4 after successful publication and use that handle to signal readiness. |
| Medium | The GSP park loop consumes GR-reset and HSHUB requests without completing them. Any such requester waits for its five-second timeout. The existing generic park helper already completes unsupported requests. | [gsp_bringup.rs:1856](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1856), [gpu_owner.c:241](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:241), [gpu_owner.c:286](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:286), [gpu_owner.c:311](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:311) | Use `nv_rs_runtime_park()` for the sole GSP worker or explicitly complete both unsupported events. |

J1-J4 OPEN
