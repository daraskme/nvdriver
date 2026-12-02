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

0. ~~**No matching firmware on a 595-only host.**~~ *Fixed on this branch* by `gsp_abi=595`
   (item 6). The bring-up path requests `nvidia/<release>/gsp_ga10x.bin` for a release its ABI
   knows, before it locks registers. With only 580/620 known, a 595-only host stopped there.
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
6. ~~**No 595 ABI.**~~ *Added on this branch* as `gsp_abi=595` (`GspAbiVersion::R595`). This
   selects the **595 GSP wire format only**. The userspace side (ioctl and RM control
   parameter layouts, which `libcuda.so` talks to) is still modelled on 580, and between 580
   and 595 `nvos.h` and 58 RM control headers changed. So `driver_version=595.99.02` alone
   does not make 595 userspace work, and that combination has not been validated. 595 keeps
   the 580-style legacy message-queue framing: element header 0x30, RPC header 0x20, XOR
   checksum, 4 KiB elements, at most 16 per message. 595's `message_queue_cpu.c` now sets these
   at runtime, so `R595` shares the R580 framing code. What it covers:
   - **Firmware and framing:** the `gsp_abi=595` module parameter, `GspFwRelease::V595_99_02`
     (`nvidia/595.99.02/gsp_{tu10x,ga10x}.bin`, `.fwversion` `595.99.02` only), and legacy
     framing on the boot and RPC paths. The real 595 containers on this host parse and are
     accepted only by R595.
   - **Events (`classify_gsp_event`):** 595 no longer runs `GSP_RUN_CPU_SEQUENCER`; its event
     dispatcher logs it as unexpected. Instead it handles `GSP_LOAD_EXEC_GENERIC_BOOTLOADER`
     and `GSP_LOAD_EXEC_HS_BINARY` (`_kgspRpcLoadAndExecute*`), which nvdriver has **not**
     ported. Under R595 the sequencer event is therefore ignored, the two `LOAD_EXEC` events
     stop the boot or RPC with `NOT_SUPPORTED`, and `PMU_HALTED` / `FORCED_DRIVER_SHUTDOWN`
     mark the session fatal. As with 595's `bFatalError`, every later RPC then gets
     `NV_ERR_RESET_REQUIRED`. Events that arrive while no RPC is in flight are drained
     (`drain_pending_gsp_events`) before the next RPC is sent, so a fatal one stops it before
     it goes out. If the session turns fatal during the post-boot `SET_REGISTRY`, it is torn
     down and the boot reports the error instead of success. Under R595, `GSP_INIT_DONE`
     completes the boot only with RPC sequence 0, as 595's `rpcRecvPoll(INIT_DONE, 0)` does,
     and its `bIsD3Hot` payload is reported (`InitDoneSummary::d3_hot` / `GspBootOutcome::d3_hot`).
     It is not stored in any power-transition state, because nvdriver has no GC6/GCOFF state
     yet. A session that turned fatal is not silently reused when the node is opened again;
     that open fails until the session is torn down. Tests:
     `gsp_events_are_classified_per_abi`,
     `r595_boot_fails_closed_on_unported_or_fatal_events`,
     `pending_events_are_drained_before_the_next_rpc`,
     `r595_init_done_needs_sequence_0_and_reports_d3_hot`, and
     `full_gsp_boot_r595_uses_legacy_framing`, which checks that the sequencer stream is
     consumed but not run. The event tables are `event::r580` / `event::r595` /
     `event::num_events(abi)`. The old top-level `TRIGGER_BUGCHECK = 0x1023` was labelled as a
     580 value, but in 580 0x1023 is `NVLINK_ABM_FABRIC_HEALTH_MASK_UPDATE`.
   - **RPC versions:** 595 negotiates VGX 0x2D03 (580: 0x2B13). `tools/oracle_gsp_595.py`
     evaluates every `IsIPVersionInRange` selection in `g_rpc_private.h` for both versions:
     exactly six RPC encoders change. The ones a GSP client uses are `MAP_MEMORY_DMA` and
     `UNMAP_MEMORY_DMA`, both moving to `v2C_05`. `MapMemoryDmaPayload::encode_for(R595)` now
     sends v2C_05 (`kindOverride` in the old padding at `+0x24`). The kind is resolved the way
     `virtmemMapTo` resolves it. `PAGE_KIND_OVERRIDE` sends `kindOverride`, and neither flag
     sends 0. Setting both `PAGE_KIND_OVERRIDE` and `PAGE_KIND_VIRTUAL` is `INVALID_ARGUMENT`
     in every ABI. `PAGE_KIND_VIRTUAL` needs the virtual memory's own kind, which nvdriver does
     not track, so under R595 it is `NOT_SUPPORTED`. Not ported: the per-GPU
     `FB_IS_KIND_SUPPORTED` check on an explicit override, and the kind conversion 595 applies
     for `ENABLE_FORCE_COMPRESSED_MAP`. nvdriver does not send
     `UNMAP_MEMORY_DMA` yet; when it does, 595's v2C_05 adds a `size` field. The other four
     (`rpcRmApiControl`, `rpcAllocObject`, `rpcGetStaticData`, `rpcCtrlGetNvlinkStatus`) are
     vGPU-guest paths. GSP clients go through `rpcRmApiControl_GSP` / `rpcRmApiAlloc_GSP`.
   - **Payload layouts:** `GspSetSystemInfo::encode_for(R595)` (0x3b0),
     `GspArgumentsCached::encode_for(R580|R595)` (0x58 / 0x88, with
     `MessageQueueInitArguments::with_595_queue_params`), and `GspStaticInfoHandles::decode_for`
     (`hInternalClient` at 0x6c0 / 0x600). They are checked byte for byte against C-built
     goldens for both releases (`testdata/gsp_{system_info,arguments_cached}_{580,595}.golden`),
     and every offset constant is checked by `tools/oracle_gsp_595.py`. They are library code
     until roadmap step 5 wires them in.
7. ~~**`NV_ESC_RM_MAP_MEMORY_DMA` read the wrong field.**~~ *Fixed on this branch.* This affected
   every ABI, because `NVOS46_PARAMETERS` is identical in 580 and 595. The ioctl handler read
   and wrote `dmaOffset` at `+0x28`, which is `kindOverride`; `flags2` is at `+0x24` and
   `dmaOffset` at `+0x30`. It also ignored `flags2` and `kindOverride`. `Nvos46Params` now
   decodes the ioctl, and the oracle checks its offsets. Test:
   `nvos46_ioctl_reads_dma_offset_at_0x30_not_kind_override`.
8. **Firmware-data DMA budget.** The kernel sized the radix3 firmware-data runs for 64 MiB.
   595.99.02 `gsp_ga10x.bin` (the container GB20x loads) has a 72,830,976-byte `.fwimage`, so
   once item 1 is solved it would fail with `-ENOMEM`. (Today GB202 stops earlier, at item 1.)
   The budget is now `GSP_RADIX3_DATA_MAX_BYTES` (112 MiB). It has to fit in the boot path's
   single 64-slot DMA context next to 7 fixed buffers, and a compile-time assertion in
   `gsp_bringup.rs` checks that. `real_container_parses_and_sizes` checks a real container
   against the budget, for example with
   `NV_RS_GSP_CONTAINER=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin`.

### GSP transport: now NVIDIA's shared-memory msgq (R580/R595)

The kernel boot and RPC path for the legacy framing (R580, R595) now runs over a port of NVIDIA's
`msgq` shared-memory queues (`src/nvidia/src/gpu/gsp_msgq.rs`, `gsp_msgq_rpc.rs`) and libos
boot arguments (`gsp_libos.rs`). That fixes three gaps the R595 review found in the old transport.
None of the three was new in 595; the old transport had them in both releases:

- ~~**Queue doorbell.**~~ The command and status queues live in one shared buffer laid out as
  page table + 256 KiB + 256 KiB (`GspQueueLayout`, `_getMsgQueueParams`). Positions are the
  `writePtr`/`readPtr` words in the shared `msgqTxHeader`/`msgqRxHeader`, with
  `MSGQ_FLAGS_SWAP_RX` placement. `NV_PGSP_QUEUE_HEAD` is only written with `0` as a doorbell.
- ~~**Sequence numbers.**~~ Element `seqNum` (`txSeqNum`/`rxSeqNum`) and the RPC header
  `sequence` are separate:
  - On receive, `seqNum` is checked, stale messages are skipped with extra retries, and
    `rxSeqNum` advances on every path (`GspMsgQueueReceiveStatus`).
  - Synchronous RPCs get `pRpc->sequence++`, and so does each `CONTINUATION_RECORD` of
    `_issueRpcLarge` (fragments up to `maxRpcSize`, 64 KiB − 0x30). Asynchronous RPCs get 0.
  - `GSP_INIT_DONE` must carry sequence 0 under both R580 and R595.
- ~~**libos arguments.**~~ MAILBOX0/1 now point at a `LibosMemoryRegionInitArgument[]` page:
  per-task log buffers (libos2: `LOGINIT`, `LOGRM`; libos3 adds the rest plus `LOGKRNL`), then
  `RMARGS` → `GSP_ARGUMENTS_CACHED`, whose `messageQueueInitArguments` gives GSP-RM the queue
  location. `GSP_SET_SYSTEM_INFO` and the packed `SET_REGISTRY` are queued before GSP starts,
  and `SET_REGISTRY` is no longer repeated after boot. NVIDIA queues them after Booter load on
  Turing; nvdriver has no Booter step (see below).

R620 boot is refused (`-EOPNOTSUPP`). Its MCTP framing has not been ported to the msgq
transport, and the old BAR0-indexed ring did not match NVIDIA's protocol in any release.

### Remaining gaps (R580/R595)

- **Boot completion (partial).** After `GSP_INIT_DONE` the kernel boot runs
  `complete_gsp_boot`, the physical-GPU part of `kgspInitRm`: `SET_GUEST_SYSTEM_INFO` (580: VGX
  0x2B.0x13, 595: 0x2D.0x03, with the release's driver, branch and title strings), then a
  synchronous full-size `GET_GSP_STATIC_INFO` (0x700 / 0x638). `SET_GUEST_SYSTEM_INFO_EXT` is
  vGPU-only (`GPU_GET_VGPU_RPC` is NULL on a physical GPU) and is not sent. Reply results are
  mapped as `_issueRpcAndWait` maps them (VMIOP-range results become `NV_ERR_GENERIC`). If GSP-RM
  asks for another VGX version at or above 0x25.0x0E, the reply buffer is sent back unchanged
  as NVIDIA does; because nvdriver only has the release's RPC encoders (NVIDIA would switch
  them with `rpcSetIpVersion`), a negotiated version other than the release's is then refused
  with `NOT_SUPPORTED`. Not reproduced: the three `LOG` RPCs NVIDIA sends when the host VGX is
  too old, and the retry's header result fields (nvdriver sends fresh ones). Any failure stops
  GSP; the session is published only after both RPCs succeed. Only the internal client, device
  and subdevice handles are kept from the static info: the rest of `GspStaticConfigInfo` (FB
  layout, engine and GR info, BAR sizes) is not applied to any GPU state yet.
- **`GSP_SET_SYSTEM_INFO` contents.** It is the full-size structure, but every field is zero
  (no BAR addresses, PCI IDs, `maxUserVa`, `hostPageSize`).
- **Turing cold boot (blocking).** NVIDIA's `kgspBootstrap_TU102` order is: FRTS (when
  needed), RISC-V reset, the libos MAILBOX address, SEC2 Booter Load, the initial RPCs, then
  `FALCON_OS = appVersion`, then a start check. nvdriver queues the RPCs, writes the MAILBOX and
  `FALCON_OS = 0`, and waits. Without Booter, GSP never starts on real hardware, and the boot
  times out waiting for the status queue (4 s, without NVIDIA's `kgspHealthCheck`).
- **Hopper/Blackwell boot arguments.** The `Gh100Blackwell` bootstrap writes the WPR-meta address
  to the MAILBOX. NVIDIA builds FMC boot parameters, puts the libos address in their
  `bootArgsOffset`, and writes the FMC-parameter address to the MAILBOX. (Not reachable yet:
  those families have no bundled bootloader, so boot stops earlier.)
- **Session locking (coarse).** One kernel mutex (`nv_rs_gsp_sessions_lock`) guards the
  session pool. A runtime boot claims its slot under it: a live session is reused, a fatal one
  is refused with `RESET_REQUIRED`, a concurrent boot of the same GPU gets `-EBUSY`, and a GPU
  whose failed boot left a GSP that could not be confirmed stopped stays claimed (`stuck`) and is
  refused with `RESET_REQUIRED`. The lock is dropped for the boot itself and retaken to publish
  the slot, with `active` set after every other field. After `teardown_all_gsp_sessions`
  (shutdown) nothing is published; a boot that finishes later stops its GSP. Lookup,
  `forward_escape` (for the whole RPC) and teardown hold the lock. Lock order: RM API / rmapi
  node mutex, then the session mutex. It is one lock for all GPUs, so RPCs to different GPUs
  are serialized. A teardown that cannot confirm the GSP stopped (today: every family but
  Turing, whose `kflcnReset` is the only one ported) also leaves the GPU `stuck`, so it needs a
  reset or driver reload before the next boot. Boots below runtime level (`bringup` 1..8) take
  no slot and so record no `stuck` state.
- **Runtime first-open.** With `runtime_engines=1` the first open runs in the owner's runtime
  thread, which must park (as the pre-GSP runtimes do) or the open fails with `-EIO`. After
  publishing, that thread now takes the RM API lock and parks in `nv_rs_runtime_park`; on a stop
  request it tears its session down. GR-reset and HSHUB requests are answered with `-ENOSYS`.
  The session's lifetime follows the runtime owner (`gpu_owner.c`):
  - The session lives as long as the runtime, like the pre-GSP runtimes' engines: from the
    first open until PCI remove or system suspend, across files and clients. The last GPU
    file's release no longer tears it down in runtime mode (that left the owner "started"
    with no session). Without runtime engines, a GPU file release that frees the GPU's last
    RM device objects still tears it down (a session published through the diagnostic node
    alone is not). A parked runtime holds a module reference (`GpuLease`), so with a GSP
    session up the module unloads only after the GPU is unbound, as with pre-GSP runtimes.
  - The owner is reference-counted (`kref`): the driver, the RM API node, diagnostic-node
    files, and any caller that starts the runtime outside `nv_rs_rmapi_lock` hold a
    reference, so `runtime_lock` stays valid for an open racing a PCI remove.
  - An open of a running runtime whose GSP-RM session saw a fatal event fails (`-EIO`)
    until a reset, like a fresh boot (`nv_rs_gsp_session_fatal`).
  - The pool has a slot per registry GPU (32): in runtime mode a slot is freed only when the
    runtime stops (remove or system suspend) and the GSP is confirmed stopped; otherwise it
    stays `stuck`.
  - Every runtime-mode first open runs on the owner's thread, which parks whether it
    published the GSP session or found one; the diagnostic node starts the runtime instead of
    calling first open itself. Maxwell/Pascal runtimes now park too (they returned and so
    failed with `-EIO`), with the RM API lock taken before their activation, and fail with
    `-ENOSPC` when no live-engine slot is free (checked before any register write) instead of
    parking without an engine.
  - PCI remove (and node exit) retires the owner under `runtime_lock`: a racing open either
    started first and is stopped, or fails with `-ENODEV`. Opens recheck the node generation.
  - System suspend stops a running runtime and refuses starts (kernel clients are not
    frozen) until resume, which restarts only a runtime the suspend stopped and keeps a
    failed restart pending. A suspend that finds the GPU lost still refuses starts, even of a
    runtime still marked started. Hibernation `thaw` does nothing, as in NVIDIA's driver, so
    an aborted hibernation leaves the GPU suspended (and refusing starts) until restore. Runtime PM never starts or stops the runtime: a parked runtime
    holds a runtime-PM reference, so runtime suspend refuses with `-EBUSY` while it runs.
  - Session lookups by GPU id are exact; `0` is a wildcard only in `forward_escape`.
  Still open:
  - Root clients forwarded to GSP-RM are recorded with the RM API file (effective owner,
    so `REGISTER_FD` and `dup`/`fork` follow NVIDIA) that created them, up to 4096 per
    session (more fail with `NV_ERR_INSUFFICIENT_RESOURCES`). Closing that file sends
    `RM_FREE` for each, as NVIDIA's `RmFreeUnusedClients` does. A client counts as gone when
    GSP-RM answers `NV_OK`, `NV_ERR_INVALID_OBJECT_HANDLE` or `NV_ERR_OBJECT_NOT_FOUND`;
    otherwise it is left orphaned (no request may use it, nor duplicate from it) and retried
    at later closes, starting where the last transport failure stopped so no orphan is
    starved. After a transport failure (such as a timeout) the rest of that close's clients are
    orphaned without another RPC, so a close waits for at most one timeout per session; it
    still sends one synchronous `RM_FREE` per client under the RM API lock.
  - Root allocations follow escape.c and the stock resserv (`RS_COMPATABILITY_MODE=1`):
    on a GPU file the ioctl fails with `-EINVAL` (control node only); the three root classes
    are forced to `NV01_ROOT_CLIENT`; the requested handle is `hRoot`, `0` being generated by
    resserv's bucket search from `RS_CLIENT_HANDLE_BASE`; a handle in use fails with
    `NV_ERR_INSERT_DUPLICATE_NAME`, a parent other than `0` or the client itself with
    `NV_ERR_OBJECT_NOT_FOUND`; the handle is returned in `hObjectNew` and the parameters'
    first word. (`0` used to reach GSP-RM as is.)
  - A forwarded escape naming another file's (or an orphaned) tracked client fails with
    `NV_ERR_INVALID_CLIENT` before any RPC; handles nvdriver does not track (GSP-RM's
    internal ones) pass through.
  - Not covered: objects duplicated into another file's client (`DUP_OBJECT`) follow their
    client, not the file; system suspend tears the session down and resume boots a new one,
    so handles held by open files do not survive it.
  - Pre-existing, outside GSP: a parked GV100 runtime holds the GPU operation mutex, which
    system suspend takes (`verify_alive`) before asking it to stop; pre-GSP runtime start and
    stop change `LIVE_ENGINES` under the RM API lock while ioctls read it under the RM API
    node lock; a removed GPU's minor can be reused by a concurrent probe before
    `misc_deregister`; an open in the window before the probe sets the node's owner does not
    start the runtime; a kernel (modeset) close looks its GPU up again by BDF, so after a
    re-probe it can release the new GPU's open, and a modeset open that fails after the RM
    open does not undo it; a failed runtime restart on resume returns before
    `nv_rs_gpu_pm_resume_finish`, leaving the Rust PM state suspended.
- **Multi-GPU routing.** The RM ioctl path does not resolve an escape's GPU and calls
  `forward_escape` with GPU 0, meaning "the only session". With one GSP session (this
  workstation's single RTX PRO 6000) and no other runtime GPU, that is exact. With several
  sessions, forwardable escapes now fail with `NV_ERR_INVALID_STATE` instead of going to the
  first session (which, with sessions now kept for the runtime's lifetime, would misroute
  even sequential use of different GPUs) or to the local RM (which holds none of GSP-RM's
  handles). With one GSP GPU next to a pre-GSP runtime GPU, the pre-GSP GPU's escapes are
  still forwarded to the GSP one. Routing by the escape's client/device objects is still to do.
- **GSP instance.** `GSP_ARGUMENTS_CACHED.gpuInstance` is 0; NVIDIA uses the RM GPU instance.
- **Event delivery.** NVIDIA handles GSP events in its interrupt bottom half. nvdriver sees them
  only while a boot or RPC is polling and in the pre-send drain. A fatal event that arrives
  while idle is found at the next RPC.
- **Runtime verification.** The new transport is checked by core-crate tests against a simulated
  GSP endpoint and by the kernel build and ABI audit. It has never run against real GSP-RM.
  The `#[cfg(test)]` code in `src/nvidia/kernel/gsp_bringup.rs` is not built by `cargo test` or
  `tools/validate_all.sh` and is stale (it still uses the old ring transport).

## 580.178.04 → 595.99.02 GSP deltas (compiler-exact)

`tools/oracle_gsp_595.py` measures these structures plus `GSP_MSG_QUEUE_ELEMENT` and
`ACPI_METHOD_DATA`. It needs shallow checkouts of both tags, checks each checkout's `version.mk`,
compares every layout constant in `gsp_rpc.rs` with the measured value, and builds the golden
images (`--golden-write DIR` / `--golden-check DIR`). Everything in this table was confirmed either by that tool or by diffing the two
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
3. ~~Add `GspAbiVersion::R595` and `GspFwRelease::V595_99_02`.~~ Done for the GSP wire format
   (status item 6). The payload encoders exist but are not wired in yet; that is step 5.
4. Add GB20x boot ucode and port the FSP Chain-of-Trust boot (GH100 base plus GB100/GB202
   overrides), with mock-BAR0 tests in the style of `tools/mock_gv100_diff.py`.
5. Add a per-session lock over send, receive and teardown, publish a session only after its
   boot completes, and process GSP events from the interrupt path. Then close the remaining
   gaps above. The msgq transport, `seqNum` checks and libos arguments are done. Still to do:
   the real `GspSystemInfo` contents, `SET_GUEST_SYSTEM_INFO` (+ `_EXT`), a checked
   `GET_GSP_STATIC_INFO` reply (`GspStaticInfoHandles`), the Turing Booter/FRTS step, and,
   for R595, `GSP_LOAD_EXEC_GENERIC_BOOTLOADER` / `GSP_LOAD_EXEC_HS_BINARY`.
6. Model the 595 userspace ABI (`nvos.h`, RM control parameter changes) before pairing
   `gsp_abi=595` with 595 userspace.
7. Run live tests only where a GB202 failure cannot take the host's console or management
   access with it. That means an independent management path (serial, BMC or SSH from another
   machine) and, preferably, a VFIO guest, following the safety rules in `AGENTS.md`.
