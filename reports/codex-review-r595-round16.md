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
session id: 01a23ee6-c51c-74a1-8a53-832a78b7f83b
--------
user
Adversarial review, round 16, pre-hardware. The gate-enabled build (R595_GB20X_FSP_BOOT_ENABLED=true at src/nvidia/kernel/gsp_bringup.rs:2318, module sha 8fb4246c) is about to boot GSP-RM 595.99.02 on a real GB202 (10de:2bb1) in a VFIO guest at bringup=1. Attempt 1 failed after stage 2 (notes 47530001 00000002 then 47530005 dead0001; analysis reports/blackwell-gb202-r595-attempt-1-analysis.md). Against stock /home/darask/src/open-gpu-kernel-modules-595.99.02, review what the gate-enabled path does on real hardware: (1) anything in the gated R595 path (gsp_bringup.rs R595 boot/teardown/park/retire, src/nvidia/src/gpu/gsp_boot_r595.rs, gsp_msgq.rs, gsp_fsp.rs) that can hang the host, corrupt host memory via DMA, or leave the GPU unrecoverable by FLR/bus reset beyond what attempt 1 already did; (2) any remaining divergence from stock that would make attempt 2 fail before INIT_DONE that is fixable offline now; (3) whether the failure notes (decoded by tools/blackwell/decode_r595_notes.py) will actually be emitted on every failure exit, including timeouts and teardown failures. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: GO or NO-GO for the single attempt.
codex
I’ll trace the enabled boot path and its failure exits against the local 595.99.02 stock source, then check what the note decoder can recover. I’ll keep the review read-only and offline.
exec
/bin/bash -lc "rg -n -i 'r595|gb20x' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "wc -l src/nvidia/src/gpu/{gsp_boot_r595,gsp_msgq,gsp_fsp}.rs tools/blackwell/decode_r595_notes.py; rg --files | rg 'r595|blackwell.*(round|attempt)|PARITY_AND_UNLOCKS'" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
 1129 src/nvidia/src/gpu/gsp_boot_r595.rs
  705 src/nvidia/src/gpu/gsp_msgq.rs
  554 src/nvidia/src/gpu/gsp_fsp.rs
  114 tools/blackwell/decode_r595_notes.py
 2502 total
/bin/bash: line 1: rg: command not found
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc 'pwd; ls -d /home/darask/src/open-gpu-kernel-modules-595.99.02; git status --short --branch; cat reports/blackwell-gb202-r595-attempt-1-analysis.md' in /mnt/6tb/nvdriver
 succeeded in 0ms:
/mnt/6tb/nvdriver
/home/darask/src/open-gpu-kernel-modules-595.99.02
## master...origin/master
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
?? reports/blackwell-gb202-r595-attempt-1-analysis.md
?? reports/blackwell-gb202-r595-attempt-1-serial.log
?? reports/blackwell-gb202-r595-attempt-serial.log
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
?? reports/codex-review-r595-round12.md
?? reports/codex-review-r595-round13.md
?? reports/codex-review-r595-round14.md
?? reports/codex-review-r595-round15.md
?? reports/codex-review-r595-round16.md
?? reports/codex-review-r595-round2.md
?? reports/codex-review-r595-round3.md
?? reports/codex-review-r595-round4.md
?? reports/codex-review-r595-round5.md
?? reports/codex-review-r595-round6.md
?? reports/codex-review-r595-round7.md
?? reports/codex-review-r595-round8.md
?? reports/codex-review-r595-round9.md
?? reports/oracle-gsp-595.json
?? run-attempt.sh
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
# GB202 R595 VFIO attempt 1: failure analysis (2026-12-04)

Analysis only. No further boot was attempted. Inputs:
- `reports/blackwell-gb202-r595-attempt-serial.log`
- `target/vm-gb202/qemu.rc` (0)
- the archived module (sha256 `35e39619…310e`, gate 1, level 1)

`vfio_gb202_plan.py --score` reports **FAIL**:
- QEMU exited 0 and the guest powered off normally. There was no host timeout.
- One open returned EIO (`GB202_R595_OPEN_RC=1`).
- The guest's verdict line was `GB202_R595_ATTEMPT_FAIL`.
- The stage-3 note never appeared.

## Timeline (guest clock)

Each note was printed twice: once on the console, then again by the init script's `dmesg` grep. There was one open.

| t (s) | note | meaning |
|---|---|---|
| 0.4188 | `47530002 00000009` | firmware family 9 (GB20x path) |
| 0.4188 | `47530001 00000001` | stage 1: R595 boot entered (claim, latch and park-slot admission passed) |
| 0.4632 | `47530003 0457f7f0` | `gsp_ga10x.bin` loaded, 72,875,504 bytes |
| 3.6391 | `47530001 00000002` | stage 2: all DMA staging done and the WPR meta written. Before this point the run also passed admission (GFW/secure boot, production fuse, CC off), bus mastering, the clock-boost CAPS query, WPR2-down and the FB-size read |
| 4.4465 | `47530005 dead0001` | teardown chose **Park**: COT was sent and HALTED was not observed. The open returned -EIO |

These notes are absent: `4753001x` (GB20x diagnostics), `4753002x` (static info) and `47530005 dead0002` (clock-boost disable failure).

## What this proves about the failure point

1. **COT was sent.** `dead0001` is only emitted when `r595_teardown(cot_sent = true, halted = false, …)` returns Park.
2. **FSP accepted the COT, and no diagnosed FSP/FMC stage failed.** Every staged failure records a `Gb20xStage` and prints `47530010..17`:
   - SigningMaterial, SecureBoot, ClockBoost, Cot (FSP response), TargetMask timeout
   - Lockdown timeout, FmcError, Mailbox, RiscvInactive

   None of those notes appeared.
3. **The post-INIT_DONE RPCs never ran.** Both `SET_GUEST_SYSTEM_INFO` and `GET_GSP_STATIC_INFO` print `4753002x` whether they succeed or fail. So `execute_gsp_boot_r595` itself returned an error, or a `?` before it did.
4. **The error was fast, not a timeout.** Only 0.81 s passes from stage 2 to teardown, and that includes the FSP COT exchange. Every timeout on this path is longer:

   | wait | budget |
   |---|---|
   | target mask | 4 s |
   | lockdown | 4 s |
   | RPC send (queue full) | 1 s |
   | status-queue link | 4 s |
   | INIT_DONE | 6 s (wall-clock deadline) |

   An expired wait in the FSP stages would also have printed a diagnostic note. So this was an immediate error.

### Remaining candidates

Each is an error returned through `?` without a diagnostic note, after the COT was accepted:

| # | Site | Fast error it can return |
|---|---|---|
| A | `wait_for_rm_init_done_r595`: `recv_rpc_r595` | Malformed or mismatched message-queue element (header, checksum, size or version disagreement between our 595 msgq layout and what GSP-RM wrote) |
| B | `init_done_event` | `GSP_INIT_DONE` carrying a nonzero `rpc_result` (GSP-RM init failed and reported it), or `GSP_LOAD_EXEC_*` (→ NOT_SUPPORTED), or a short INIT_DONE payload (→ INVALID_DATA) |
| C | `link_status_queue_r595` | A status-queue header written by GSP that our checks reject |
| D | `send_rpc_r595` (sysinfo / registry) | DMA write failure, or a queue state rejected before the doorbell |
| E | `confirm_running` / target-mask / lockdown reads | `read32` error from the locked BAR0 accessor (unlikely: the same accessor worked for every earlier read) |

A, B and C fit the 0.8 s window best: GSP-FMC and early GSP-RM come up in well under a second. Telling them apart is not possible from this log, for two reasons:

- **The original error code is discarded.** The park path returns a fixed -EIO (Codex round-12 finding L4, still open), and no note carries the `NvStatus` or the failing step.
- **No GSP state is captured on a post-COT failure** that does not go through `Gb20xFspBootstrap::fail`: no MAILBOX0/1, CPUCTL, FMC error scratch, or queue read/write pointers and first message header.

So the root cause is **not determined**. The attempt did not show any defect in the FSP/COT chain of trust; it localised the failure to the GSP-RM handshake after the COT was accepted.

## Device state after the attempt

- Both functions (01:00.0 and 01:00.1) are bound to `vfio-pci` (`driver_override=vfio-pci`), the guest is gone, and the GPU is in D3hot.
- `reset_method` is `flr bus`.
- GSP may have been left running or crashed: HALTED was never seen. The guest's DMA memory went away with the guest, and the host VFIO type1 mappings were torn down when QEMU exited.
- Per the plan, the GPU must not go back to the stock driver before a verified reset.

## Next step 1: safe return of the GPU (operator, root)

1. Keep the desktop stopped and nothing on `/dev/nvidia*`.
2. Verified function reset while still on vfio-pci:

   ```sh
   echo 1 | sudo tee /sys/bus/pci/devices/0000:01:00.0/reset
   ```

   It uses FLR, then bus reset. Check that it returns without error and that `dmesg` shows no AER or reset failure.
3. Read-only sanity check of the config space:

   ```sh
   sudo lspci -s 01:00.0 -vv
   ```

   Expect the vendor/device ID, no `<MAbort` and BARs assigned. Then:

   ```sh
   cat /sys/bus/pci/devices/0000:01:00.0/power_state
   ```
4. Give both functions back:

   ```sh
   for f in 0000:01:00.0 0000:01:00.1; do
     echo $f | sudo tee /sys/bus/pci/drivers/vfio-pci/unbind
     echo | sudo tee /sys/bus/pci/devices/$f/driver_override
   done
   echo 0000:01:00.0 | sudo tee /sys/bus/pci/drivers/nvidia/bind
   echo 0000:01:00.1 | sudo tee /sys/bus/pci/drivers/snd_hda_intel/bind
   ```
5. Confirm with `nvidia-smi` that the card is visible with no "GPU requires reset" or Xid errors. Only then restart the desktop and the GPU jobs.

**Fallback:** if the stock driver reports that the GPU needs a reset, or the probe fails, the reliable recovery is a full host reboot by the operator. FSP-booted GSP state is not always cleared by FLR. Do not retry the bind in a loop.

## Next step 2: before any second attempt (needs separate approval)

These are offline code changes so that a second attempt identifies the cause in one shot:

1. **Report the error, don't flatten it.** On every R595 failure path:
   - emit a note with the failing step id: start / send-sysinfo / send-registry / confirm / link / init-done / post-init / unload;
   - emit the raw `NvStatus`;
   - return the original errno instead of -EIO (closes L4).
2. **Post-COT state dump on any failure.** Emit the following read-only:
   - MAILBOX0/1, CPUCTL, HWCFG2, `SW_SCRATCH_GSP_FMC_ERROR`, `FALCON_OS`;
   - the command/status queue read and write pointers;
   - the header words of the first unread status-queue element (`function`, `rpc_result`, `length`, `sequence`).

   That tells A, B and C apart directly.
3. **On a received INIT_DONE with `rpc_result != 0`,** note the value. It is GSP-RM's own reason.
4. Re-check offline, against the 595.99.02 sources, every check in `recv_rpc_r595` and `link_status_queue_r595` that can reject a GSP-written header:
   - msgq element version and header size, checksum, `rxHdrOff`;
   - the status-queue `readPtr` / `writePtr` placement.

   Extend `tools/oracle_gsp_595.py` where a check is not yet oracle-backed.
5. Rebuild gate-enabled, audit, archive, preflight READY. Then a new, separately approved single attempt, ideally at a time when the GPU is idle.

## Addendum: offline follow-up and Codex round 13 (`reports/codex-review-r595-round13.md`)

**Correction:** candidate C (status-queue link) is excluded as a fast exit. `link_status_queue_r595` retries every `rx_link` error for 4 s, so it cannot fail in 0.8 s. Codex confirms the rest of the localisation:
- the error came after the COT exchange returned success;
- it came inside `execute_gsp_boot_r595`;
- it was a fast error, not a host wait expiring.

**Ranked root-cause candidates**, each a divergence from stock that our simulators could not show:

| # | Candidate | Status in tree |
|---|---|---|
| 1 | `GSP_LOAD_EXEC_HS_BINARY` (0x1027): GB202 stock runs `kgspLoadAndExecuteHsBinary_GA102` (suspend, falcon DMA + PKC, resume). We return NOT_SUPPORTED at once. `GENERIC_BOOTLOADER` (0x1026) is unsupported on GB202 in stock too, but stock logs and keeps polling, where we abort | **open**: needs the HS service (or log-and-continue for 0x1026) |
| 2 | Strict received RPC header check: the archived module rejects any GSP message whose `header_version` / `signature` differ from the outbound constants (Codex verified this in the archived binary). Stock never checks these on receive | **fixed in tree**: lenient receive decode (test `received_headers_are_not_rejected_on_version_or_signature`); length still bounded |
| 3 | Exact `elemCount` equality in `GspRpcQueue::receive`: stock trusts the advertised count and checksums the logical length | **open**: relax to the bounded form (enough slots, record fits) with an independent padded-record test |
| 4 | Genuine GSP-RM init failure (`INIT_DONE.rpc_result != 0`), e.g. from system-info fields left zero where stock supplies host values | instrumented (step 6, function 0x1001, result) |
| 5 | Untagged BAR/DMA access error | low |

**Instrumentation in tree** (gate-off by default; audit passes with the gate on and off):
- `execute_gsp_boot_r595_traced` and `R595Step` record the failing step.
- Notes `0x47530030..3d` carry the step, the raw `NvStatus`, MAILBOX0/1, CPUCTL, HWCFG2, the FMC error scratch, the FSP scratch, and the element `seqNum` / `elemCount` plus RPC `header_version` / `length` / `function` / `rpc_result`.
- The park path returns the original errno.

**Still missing for a one-shot diagnosis (Codex):**
- At the rejection site, before consumption: the failing predicate, both queues' pointers, and the offending slot header. The element buffer is shared TX/RX scratch, so it can be stale.
- A boot-event history with `OS_ERROR_LOG` / `UCODE_LIBOS_PRINT` payloads, plus the LOGINIT / LOGRM tails.
- The FSP COT response fields: task, echoed command, raw error.
- Distinct raw statuses for post-init and unload.

**Plan before attempt 2:**
1. Implement candidate 1's handling.
2. Relax candidate 3.
3. Add the missing evidence above.
4. Run a Codex review.
5. Rebuild gate-enabled, then audit, archive and preflight, and take a separately approved single attempt.

Candidate 2 alone may already be the cause: a GSP-sent header with a different version would have failed exactly like this.

## Addendum 2: further offline changes and Codex round 14 (`reports/codex-review-r595-round14.md`)

| Item | Change |
|---|---|
| Candidate 1 (`GSP_LOAD_EXEC_*`) | Recorded rather than aborting: the wait continues, as stock does after a failed handler. The count and last function are kept in `GspRpcQueue::rpc_diag`, which survives a timeout (snapshot word 24 / note `0x47530048`). The HS-binary service itself is **not implemented**. If GSP-RM on GB202 needs it, attempt 2 ends in the 6 s INIT_DONE timeout with this word set. That is a diagnosis, not a pass. |
| Candidate 3 (`elemCount`) | Accepts a padded count, bounded by the staging buffer. Records with fewer slots published wait without consuming and record INCOMPLETE. Tests: `padded_element_count_is_accepted_like_stock` and the updated `element_count_must_match_rpc_length`. |
| Queue diagnostics | `last_rx_reject` holds the reason, `elemCount` and `seqNum`. `rx_history` and `rx_records` hold the last 4 received functions and the count. `MsgqEndpoint::pointers` gives both queues' read and write pointers. |
| Snapshot | 25 words, notes `0x47530030..48`. Codex verified the index mapping. |

Codex round 14 found no livelock: a lying count or an event stream still reaches the 6 s deadline, and the final drain is capped at 64. R580 is unaffected because it uses a separate transport. Still open:
- the HS-binary service;
- treating a padded record that fails its checksum as a queue failure (stock shares that failure mode);
- the FSP COT response fields;
- OS_ERROR_LOG / LibOS log capture;
- distinct post-init and unload statuses.

## Addendum 3: evidence for attempt 2 and Codex round 15 (`reports/codex-review-r595-round15.md`)

| Item | Change |
|---|---|
| FSP verdict | `gsp_fsp::last_response_fields` reads the last FSP reply: NVDM type, taskId, commandNvdmType, errorCode. These are noted right after the snapshot (`0x47530049..4c`). A buffer that still holds the outgoing request reports `0xffffffff` instead of a fake verdict (Codex 15 finding) |
| Boot events | `GspRpcQueue::rpc_diag` (`gsp_boot_r595::diag`) holds the unserviced LOAD_EXEC requests and the first `OS_ERROR_LOG`: Xid (`exceptType`), the previous Xid, and up to 64 bytes of `errString` (up to its NUL). These survive a timeout. The first `GSP_LOAD_EXEC_HS_BINARY` request's 80-byte `GspLoadExecHsBinaryParams` is also kept, as the input a GB202 port of `kgspLoadAndExecuteHsBinary_GA102` would need (GB202 binds the real handler and the real `kgspExecuteCoreResume_TU102`). Noted at `0x47530050..77` |
| Unload | The boot path now notes the unload RPC status (`0x47530005`) and the suspend/HALTED state (`0x47530006`). The post-init error takes precedence over the unload error, as in stock `kgspInitRm` |
| Decoder | `tools/blackwell/decode_r595_notes.py LOG` turns the notes into named fields. It drops the guest's dmesg replay and shows the post-init failure (`0x47530022`) as the primary error. Missing words are reported as missing, not as 0 |
| Kernel gate | Two `memset` lowerings caught by the module audit were fixed with field-wise / `black_box` resets. The audit passes with the gate on and off; the largest frame is 1000 B |

exec
/bin/bash -lc "grep -nEi 'r595|gb20x' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
6://! Ada (`AD10x`), Hopper (`GH100`), and Blackwell (`GB10x`/`GB20x`) route here via
45:        gsp_boot_r595::{execute_gsp_boot_r595, R595BootDma},
82:/// R595 boot-path unload: bit 0 HALTED observed, bit 1 processor suspended.
87:/// GB20x FSP start failure evidence (`Gb20xDiag`), one note per field.
88:const NOTE_GB20X_DIAG: u32 = 0x4753_0010;
254:    // `gsp_abi=595` boot memory (`boot_gsp_rm_r595`). The `Option`s are set to `None` by
256:    r595_wpr: Option<DmaBuffer>,
257:    r595_queue: Option<DmaBuffer>,
260:    r595_queue_pages: [Option<DmaBuffer>; R595_QUEUE_PAGES],
261:    r595_libos: Option<DmaBuffer>,
262:    r595_rmargs: Option<DmaBuffer>,
263:    r595_state_monitor: Option<DmaBuffer>,
264:    r595_logs: [Option<DmaBuffer>; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS],
265:    r595_libos_page: [u8; LIBOS_INIT_ARGS_BYTES],
266:    r595_rmargs_page: [u8; LIBOS_INIT_ARGS_BYTES],
267:    r595_elem: [u8; ELEMENT_BUF_BYTES],
268:    r595_q: GspRpcQueue,
269:    r595_addrs: R595BootDma,
270:    // GB20x FSP chain-of-trust start (`gsp_boot_gb20x`).
271:    r595_fmc_image: Option<DmaBuffer>,
272:    r595_fmc_params: Option<DmaBuffer>,
274:    r595_notify: Option<DmaBuffer>,
275:    r595_fsp_pkt: [u8; nv_rs_core::gpu::gsp_fsp::FSP_PACKET_BYTES],
276:    r595_cot: [u8; nv_rs_core::gpu::gsp_fsp::COT_PAYLOAD_BYTES],
277:    r595_fmc_params_page: [u8; nv_rs_core::gpu::gsp_fsp::GSP_FMC_BOOT_PARAMS_BYTES],
279:    r595_sysinfo: [u8; nv_rs_core::gpu::gsp_sysinfo_595::GSP_SYSTEM_INFO_595_BYTES],
280:    r595_registry: [u8; R595_REGISTRY_BYTES],
281:    r595_registry_len: usize,
283:    r595_guest_info: [u8; nv_rs_core::gpu::gsp_guest_info_595::SET_GUEST_SYSTEM_INFO_595_BYTES],
285:    r595_static_info: nv_rs_core::gpu::gsp_static_info_595::GspStaticInfo595,
290:const R595_QUEUE_PAGES: usize = 129;
293:const R595_REGISTRY_BYTES: usize = 2048;
305:        // arrays, integers, `GspRpcQueue`, `R595BootDma`).
334:        addr_of_mut!((*ws).r595_wpr).write(None);
335:        addr_of_mut!((*ws).r595_queue).write(None);
336:        for i in 0..R595_QUEUE_PAGES {
337:            addr_of_mut!((*ws).r595_queue_pages[i]).write(None);
339:        addr_of_mut!((*ws).r595_libos).write(None);
340:        addr_of_mut!((*ws).r595_rmargs).write(None);
341:        addr_of_mut!((*ws).r595_state_monitor).write(None);
343:            addr_of_mut!((*ws).r595_logs[i]).write(None);
345:        addr_of_mut!((*ws).r595_fmc_image).write(None);
346:        addr_of_mut!((*ws).r595_fmc_params).write(None);
347:        addr_of_mut!((*ws).r595_notify).write(None);
440:    let ucode = if gsp_abi() == GspAbiVersion::R595 {
441:        nv_rs_core::gpu::gsp_ucode::r595_bootloader_for(fw_family)
854:    /// R595 transport of a live session (null workspace for the R580/R620 page rings).
855:    r595: R595Link,
861:/// What an R595 live session's engine needs to reach its `msgq` transport. The pointers
862:/// address the session's own heap workspace (only its `r595_*` queue fields, disjoint from
865:struct R595Link {
868:    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
872:impl R595Link {
876:        rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
889:            r595: R595Link::NONE,
930:    fn rpc_call_r595<H: SequencerHost>(
938:        let link = &mut self.r595;
943:        // workspace's `r595_*` fields are touched here, which no caller borrows.
948:                &mut (*ws).r595_q,
949:                &mut (*ws).r595_elem,
950:                (*ws).r595_queue.as_ref(),
951:                &(*ws).r595_queue_pages,
958:            len: (R595_QUEUE_PAGES as usize) * 0x1000,
960:        let n = nv_rs_core::gpu::gsp_boot_r595::issue_rpc_and_wait_large_r595(
969:            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send,
970:            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply,
988:        // R595 talks over `msgq` shared memory (`gsp_boot_r595`), not this page ring.
989:        if abi == GspAbiVersion::R595 {
991:            return self.rpc_call_r595(host, function, tx_payload, rx_out, expected_rx_len);
1005:            GspAbiVersion::R580 | GspAbiVersion::R595 => gsp_transport::send_rpc_fragmented(
1022:            GspAbiVersion::R580 | GspAbiVersion::R595 => MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES,
1034:                GspAbiVersion::R580 | GspAbiVersion::R595 => gsp_transport::recv_rpc(
1393:    /// R595 live session: `kgspUnloadRm` over `msgq` (no RPC once fatal), FSP clock-boost
1397:    fn teardown_r595(&mut self) {
1398:        let link = self.engine.r595;
1412:                    &mut (*ws).r595_q,
1413:                    &mut (*ws).r595_elem,
1414:                    (*ws).r595_queue.as_ref(),
1415:                    &(*ws).r595_queue_pages,
1422:                len: (R595_QUEUE_PAGES as usize) * 0x1000,
1424:            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
1430:                nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
1434:            let _ = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
1436:                unsafe { &mut (*ws).r595_fsp_pkt },
1437:                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
1441:            r595_latch_recovery(self.gpu_id);
1449:            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
1452:        self.engine.r595 = R595Link::NONE;
1453:        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
1454:            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
1460:            park_r595(self.gpu_id, owned, dma, true);
1469:        if self.active && !self.engine.r595.ws.is_null() && !self.pci.is_null() {
1470:            self.teardown_r595();
1683:/// R595 boot memory that FSP / GSP-FMC may still address after a failed boot whose stop
1688:struct ParkedR595 {
1692:    /// required, latched in `R595_RECOVERY`); `false` = host cleanup failed after the
1700:const MAX_PARKED_R595: usize = 4;
1701:static mut R595_PARKED: [ParkedR595; MAX_PARKED_R595] = [const {
1702:    ParkedR595 {
1709:}; MAX_PARKED_R595];
1711:/// GPUs that need a reset before another R595 boot (`gpu_id + 1`; 0 = free slot). Kept
1713:/// an overflow refuses every R595 boot.
1714:static R595_RECOVERY: [core::sync::atomic::AtomicU32; 16] =
1716:static R595_RECOVERY_OVERFLOW: core::sync::atomic::AtomicBool =
1718:/// One R595 boot at a time, claimed before the firmware request: serialises the latch
1719:/// check, the boot and `R595_PARKED` across GPUs and entry paths.
1720:static R595_BOOT_BUSY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
1722:struct R595BootClaim;
1724:impl R595BootClaim {
1727:        R595_BOOT_BUSY
1734:impl Drop for R595BootClaim {
1736:        R595_BOOT_BUSY.store(false, core::sync::atomic::Ordering::Release);
1741:fn r595_latch_recovery(gpu_id: u32) {
1744:    if R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key) {
1747:    for s in R595_RECOVERY.iter() {
1752:    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
1755:/// Whether `gpu_id` needs a reset before any new R595 boot.
1756:fn r595_recovery_required(gpu_id: u32) -> bool {
1759:    R595_RECOVERY_OVERFLOW.load(Ordering::Acquire)
1760:        || R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key)
1761:        || r595_cleanup_pending(gpu_id)
1764:/// Whether `gpu_id` still has parked R595 memory (either reason). Callers hold the R595
1766:fn r595_cleanup_pending(gpu_id: u32) -> bool {
1767:    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| p.active && p.gpu_id == gpu_id) }
1770:/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
1771:fn r595_park_slot_free() -> bool {
1772:    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| !p.active) }
1778:fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
1779:    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
1783:        r595_latch_recovery(gpu_id);
2044:/// The R595 shared queue block, reached word by word (`read/write_shared_word`) and entry
2135:/// Register host for the R595 boot: no ring-copy hooks, the queues live in shared memory.
2136:struct R595Host<'a> {
2141:impl RegisterIo for R595Host<'_> {
2150:impl SequencerHost for R595Host<'_> {
2170:/// Releases every buffer the R595 boot allocated, payloads included. Returns `false` if
2172:/// caller must keep the workspace and its DMA context (`retire_r595`).
2174:fn release_r595(ws: &mut GspWorkspace, dma: &mut LinuxDma) -> bool {
2177:    let mut ok = release_slot(&mut ws.r595_queue, dma);
2178:    for slot in ws.r595_queue_pages.iter_mut() {
2181:    ok &= release_slot(&mut ws.r595_libos, dma);
2182:    ok &= release_slot(&mut ws.r595_rmargs, dma);
2183:    ok &= release_slot(&mut ws.r595_state_monitor, dma);
2184:    ok &= release_slot(&mut ws.r595_wpr, dma);
2185:    ok &= release_slot(&mut ws.r595_fmc_image, dma);
2186:    ok &= release_slot(&mut ws.r595_fmc_params, dma);
2187:    ok &= release_slot(&mut ws.r595_notify, dma);
2192:    for slot in ws.r595_logs.iter_mut() {
2201:/// Frees an R595 boot's memory once nothing on the device can address it (COT never sent,
2207:fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
2208:    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
2213:    park_r595(gpu_id, ws, dma, false);
2217:/// Allocates and fills the R595 boot memory (steps 1–2 of `gsp_boot_r595`): queue block,
2219:/// `ws.r595_q` and the bus addresses in `ws.r595_addrs`.
2221:fn prepare_r595_dma(
2228:    ws.r595_wpr = Some(DmaBuffer::allocate(dma, GSP_WPR_META_DMA_BYTES)?);
2229:    if layout.total_bytes() != (R595_QUEUE_PAGES as u64) * 0x1000 {
2234:        Ok(b) => ws.r595_queue = Some(b),
2236:            for i in 0..R595_QUEUE_PAGES {
2237:                ws.r595_queue_pages[i] = Some(DmaBuffer::allocate(dma, 0x1000)?);
2241:    ws.r595_libos = Some(DmaBuffer::allocate(dma, LIBOS_INIT_ARGS_BYTES as u64)?);
2242:    ws.r595_rmargs = Some(DmaBuffer::allocate(
2246:    ws.r595_addrs.logs = [0; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
2248:        // Owned by the workspace before anything can fail, so `release_r595` finds it.
2249:        ws.r595_logs[i] = Some(DmaBuffer::allocate(dma, r.size)?);
2250:        let Some(b) = ws.r595_logs[i].as_ref() else {
2257:        ws.r595_addrs.logs[i] = b.mapping.address;
2261:    ws.r595_state_monitor = DmaBuffer::allocate(dma, 0x1000).ok();
2262:    ws.r595_addrs.state_monitor = ws
2263:        .r595_state_monitor
2266:    let (Some(libos), Some(rmargs)) = (ws.r595_libos.as_ref(), ws.r595_rmargs.as_ref()) else {
2269:    let queue = ws.r595_queue.as_ref();
2272:        None => ws.r595_queue_pages[0].as_ref().ok_or(-12)?.mapping.address,
2274:    ws.r595_addrs.queue_block = page0;
2275:    ws.r595_addrs.libos_args = libos.mapping.address;
2276:    ws.r595_addrs.rmargs = rmargs.mapping.address;
2278:        let pages = &ws.r595_queue_pages;
2292:        nv_rs_core::gpu::gsp_boot_r595::prepare_r595_boot_memory_paged(
2295:            &ws.r595_addrs,
2298:            &mut ws.r595_libos_page,
2299:            &mut ws.r595_rmargs_page,
2300:            &mut ws.r595_q,
2307:        dma.write_backing(&libos.backing, 0, &ws.r595_libos_page)
2309:        dma.write_backing(&rmargs.backing, 0, &ws.r595_rmargs_page)
2315:/// The GB20x FSP chain-of-trust start (`gsp_boot_gb20x`) is wired end to end but stays
2317:/// Booter Load (TU10x–AD10x) and GH100/GB10x are not implemented for R595.
2318:const R595_GB20X_FSP_BOOT_ENABLED: bool = true;
2320:/// R595 live session (level >= 9) is held back (Codex round 10): the forwarding layer it
2324:const R595_LIVE_SESSION_ENABLED: bool = false;
2327:/// binary itself (`strings nvidia_rs.ko | grep NV_RS_R595_GB20X_GATE=`), not the source.
2329:static R595_GATE_MARKER: [u8; 24] = if R595_GB20X_FSP_BOOT_ENABLED {
2330:    *b"NV_RS_R595_GB20X_GATE=1\0"
2332:    *b"NV_RS_R595_GB20X_GATE=0\0"
2335:/// Whether a real R595 bootstrap exists for `fw_family`. Until then the R595 path
2337:fn r595_bootstrap_available(fw_family: GspFirmwareChipFamily) -> bool {
2338:    R595_GB20X_FSP_BOOT_ENABLED && fw_family == GspFirmwareChipFamily::Gb20x
2381:fn prepare_r595_payloads(
2387:    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
2388:    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
2389:    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
2419:    info.encode(&mut ws.r595_sysinfo).ok_or(-22)?;
2420:    ws.r595_registry_len = gsp_registry_595::encode_stock_registry_595(
2422:        &mut ws.r595_registry,
2428:/// Logs a failed GB20x FSP start: stage, status, then the captured registers. A failure
2431:fn note_gb20x_diag(pci: *mut core::ffi::c_void, d: &nv_rs_core::gpu::gsp_boot_gb20x::Gb20xDiag) {
2443:        unsafe { nv_rs_bringup_note(pci, NOTE_GB20X_DIAG + i as u32, *v) };
2447:/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
2448:/// `r595_failure_snapshot` order.
2449:const NOTE_R595_FAILURE: u32 = 0x4753_0030;
2452:fn note_r595_failure(
2454:    host: &mut R595Host<'_>,
2455:    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
2462:        nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(host, step, status, elem, q);
2464:        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
2469:    let base = NOTE_R595_FAILURE + words.len() as u32;
2473:    // Boot-event evidence (`gsp_boot_r595::diag`): host-service requests and the first
2477:        unsafe { nv_rs_bringup_note(pci, NOTE_R595_BOOT_EVENTS + i as u32, *v) };
2481:const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
2489:fn prepare_r595_fsp_dma(
2495:    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
2497:    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
2498:    ws.r595_fmc_params = Some(DmaBuffer::allocate(dma, 0x1000)?);
2499:    let img = ws.r595_fmc_image.as_ref().ok_or(-12)?;
2502:    let wpr = ws.r595_wpr.as_ref().ok_or(-12)?.mapping.address;
2503:    let libos = ws.r595_libos.as_ref().ok_or(-12)?.mapping.address;
2512:    .encode(&mut ws.r595_fmc_params_page);
2513:    let params = ws.r595_fmc_params.as_ref().ok_or(-12)?;
2514:    unsafe { dma.write_backing(&params.backing, 0, &ws.r595_fmc_params_page) }.map_err(|e| e.0)?;
2519:/// `gsp_abi=595` boot (`nv_rs_core::gpu::gsp_boot_r595`). Refused with `-EOPNOTSUPP`
2521:/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
2522:/// because R595 has no live RPC session yet (level >= 9 then reports `-EOPNOTSUPP`). If
2526:fn boot_gsp_rm_r595(
2539:    if !r595_bootstrap_available(fw_family) {
2545:    if r595_recovery_required(gpu_id) {
2551:    if !r595_park_slot_free() {
2556:    if level >= 9 && R595_LIVE_SESSION_ENABLED {
2566:        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
2567:        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
2568:        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
2570:        let _ = retire_r595(gpu_id, pci, ws, dma);
2574:    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
2580:        let mut probe = R595Host {
2584:        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
2586:            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
2590:                r595_latch_recovery(gpu_id);
2596:        let _ = retire_r595(gpu_id, pci, ws, dma);
2602:        let _ = retire_r595(gpu_id, pci, ws, dma);
2608:    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
2614:            let mut probe = R595Host {
2620:            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
2622:                &mut st.r595_fsp_pkt,
2623:                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
2625:            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
2628:            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
2631:        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
2634:                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
2641:        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
2656:        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
2667:            buf: state.r595_queue.as_ref(),
2668:            pages: &state.r595_queue_pages,
2671:        let mut host = R595Host {
2675:        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
2676:            system_info: &state.r595_sysinfo,
2677:            registry: &state.r595_registry[..state.r595_registry_len],
2679:        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
2680:            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
2684:            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
2688:            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
2690:        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
2692:            pkt: &mut state.r595_fsp_pkt,
2693:            cot: &mut state.r595_cot,
2698:        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
2699:        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
2703:            &mut state.r595_q,
2706:            &mut state.r595_elem,
2707:            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
2713:            note_r595_failure(
2718:                &state.r595_elem,
2719:                &state.r595_q,
2725:        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
2726:            note_gb20x_diag(pci, &bootstrap.diag);
2728:            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
2729:                r595_latch_recovery(gpu_id);
2732:        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
2733:            r595_latch_recovery(gpu_id);
2738:            r595_latch_recovery(gpu_id);
2743:        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
2747:        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
2748:        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
2749:        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
2751:            &mut state.r595_q,
2753:            &mut state.r595_elem,
2755:            &mut state.r595_guest_info,
2761:            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
2763:                &mut state.r595_q,
2765:                &mut state.r595_elem,
2769:                &mut state.r595_static_info,
2772:        let info = &state.r595_static_info;
2781:        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
2786:        // No live R595 session yet: unload right away (`kgspUnloadRm` →
2789:        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
2791:            &mut state.r595_q,
2793:            &mut state.r595_elem,
2795:            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
2800:        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
2802:            r595_latch_recovery(gpu_id);
2832:    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
2837:        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
2845:            let mut host = R595Host {
2849:            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
2851:                &mut ws.as_mut().r595_fsp_pkt,
2852:                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
2863:    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
2869:    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
2872:        if !retire_r595(gpu_id, pci, ws, dma) {
2883:        park_r595(gpu_id, ws, dma, true);
2888:        // Without a live R595 session the boot was torn down again.
2889:        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
2894:/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
2896:/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
2897:/// at boot entry under the R595 boot claim.
2899:fn install_r595_session(
2905:    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
2911:        park_r595(gpu_id, ws, dma, true);
2925:    slot.engine.r595 = R595Link {
2971:    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
2973:    if gsp_abi() == GspAbiVersion::R595
2974:        && !r595_bootstrap_available(fw_family)
2978:    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
2980:    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
2981:        let claim = R595BootClaim::take().ok_or(-16)?;
2982:        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
3002:    if gsp_abi() == GspAbiVersion::R595 {
3003:        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);

exec
/bin/bash -lc "grep -nE '"'^pub|''^fn |''^impl | fn '"' src/nvidia/src/gpu/{gsp_boot_r595,gsp_boot_gb20x,gsp_msgq,gsp_fsp}.rs; ls src/nvidia/src/gpu/{gsp_boot_gb20x,gsp_boot_r595,gsp_msgq,gsp_fsp}" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/gpu/gsp_boot_r595.rs:38:pub const RPC_RECV_TIMEOUT_US: u64 = 6_000_000;
src/nvidia/src/gpu/gsp_boot_r595.rs:45:pub(crate) const PAYLOAD_OFF_PUB: usize = PAYLOAD_OFF;
src/nvidia/src/gpu/gsp_boot_r595.rs:49:pub struct R595BootDma {
src/nvidia/src/gpu/gsp_boot_r595.rs:71:pub fn prepare_r595_boot_memory(
src/nvidia/src/gpu/gsp_boot_r595.rs:100:pub fn prepare_r595_boot_memory_paged(
src/nvidia/src/gpu/gsp_boot_r595.rs:157:pub const NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE: u32 = 0x0010_0ce0;
src/nvidia/src/gpu/gsp_boot_r595.rs:160:pub const NV_USABLE_FB_SIZE_IN_MB: u32 = 0x0011_83a4;
src/nvidia/src/gpu/gsp_boot_r595.rs:166:pub fn usable_fb_size_595(
src/nvidia/src/gpu/gsp_boot_r595.rs:208:pub fn fw_heap_sizes_595(family: GspFirmwareChipFamily, fb_size: u64) -> Option<(u64, u64)> {
src/nvidia/src/gpu/gsp_boot_r595.rs:233:pub struct R595Polls {
src/nvidia/src/gpu/gsp_boot_r595.rs:244:impl R595Polls {
src/nvidia/src/gpu/gsp_boot_r595.rs:257:pub fn send_rpc_r595<H: SequencerHost>(
src/nvidia/src/gpu/gsp_boot_r595.rs:296:pub fn recv_rpc_r595(
src/nvidia/src/gpu/gsp_boot_r595.rs:328:pub fn link_status_queue_r595<H: SequencerHost>(
src/nvidia/src/gpu/gsp_boot_r595.rs:355:pub struct R595InitDone {
src/nvidia/src/gpu/gsp_boot_r595.rs:389:pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
src/nvidia/src/gpu/gsp_boot_r595.rs:440:pub mod diag {
src/nvidia/src/gpu/gsp_boot_r595.rs:464:fn note_boot_event(
src/nvidia/src/gpu/gsp_boot_r595.rs:522:pub(crate) const FINAL_DRAIN_RECORDS: u32 = 64;
src/nvidia/src/gpu/gsp_boot_r595.rs:525:fn init_done_event(
src/nvidia/src/gpu/gsp_boot_r595.rs:579:pub const fn valid_reg_read(v: u32) -> bool {
src/nvidia/src/gpu/gsp_boot_r595.rs:585:pub struct R595UnloadPolls {
src/nvidia/src/gpu/gsp_boot_r595.rs:592:impl R595UnloadPolls {
src/nvidia/src/gpu/gsp_boot_r595.rs:613:pub fn unload_gsp_rm_r595<H: SequencerHost>(
src/nvidia/src/gpu/gsp_boot_r595.rs:675:pub struct R595Unload {
src/nvidia/src/gpu/gsp_boot_r595.rs:685:pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xffff);
src/nvidia/src/gpu/gsp_boot_r595.rs:686:pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
src/nvidia/src/gpu/gsp_boot_r595.rs:694:pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
src/nvidia/src/gpu/gsp_boot_r595.rs:705:pub fn map_send_error(e: NvStatus) -> NvStatus {
src/nvidia/src/gpu/gsp_boot_r595.rs:715:pub const fn is_fatal_event(function: u32) -> bool {
src/nvidia/src/gpu/gsp_boot_r595.rs:721:pub struct R595Rpc {
src/nvidia/src/gpu/gsp_boot_r595.rs:732:pub fn issue_rpc_and_wait_r595<H: SequencerHost>(
src/nvidia/src/gpu/gsp_boot_r595.rs:761:pub fn issue_rpc_and_wait_large_r595<H: SequencerHost>(
src/nvidia/src/gpu/gsp_boot_r595.rs:845:fn wait_reply_r595<H: SequencerHost>(
src/nvidia/src/gpu/gsp_boot_r595.rs:863:fn wait_reply_raw_r595<H: SequencerHost>(
src/nvidia/src/gpu/gsp_boot_r595.rs:912:pub enum R595Teardown {
src/nvidia/src/gpu/gsp_boot_r595.rs:924:pub const fn r595_teardown(cot_sent: bool, halted: bool, engine_reset: bool) -> R595Teardown {
src/nvidia/src/gpu/gsp_boot_r595.rs:933:pub trait R595Bootstrap<H> {
src/nvidia/src/gpu/gsp_boot_r595.rs:937:    fn start(&mut self, host: &mut H) -> Result<(), NvStatus>;
src/nvidia/src/gpu/gsp_boot_r595.rs:940:    fn confirm_running(&mut self, host: &mut H) -> Result<(), NvStatus>;
src/nvidia/src/gpu/gsp_boot_r595.rs:945:pub struct R595InitRpcs<'a> {
src/nvidia/src/gpu/gsp_boot_r595.rs:953:pub fn execute_gsp_boot_r595<H: SequencerHost>(
src/nvidia/src/gpu/gsp_boot_r595.rs:972:pub enum R595Step {
src/nvidia/src/gpu/gsp_boot_r595.rs:987:pub fn execute_gsp_boot_r595_traced<H: SequencerHost>(
src/nvidia/src/gpu/gsp_boot_r595.rs:1038:pub const R595_SNAPSHOT_WORDS: usize = 25;
src/nvidia/src/gpu/gsp_boot_r595.rs:1049:pub fn r595_failure_snapshot<H: SequencerHost>(
src/nvidia/src/gpu/gsp_boot_r595.rs:1093:pub const MAX_RPC_BYTES: usize = ELEMENT_BUF_BYTES - RPC_OFF;
src/nvidia/src/gpu/gsp_boot_r595.rs:1102:pub fn send_rpc_large_r595<H: SequencerHost>(
src/nvidia/src/gpu/gsp_boot_gb20x.rs:23:pub const NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR: u32 = 0x1400 + 0x37 * 4;
src/nvidia/src/gpu/gsp_boot_gb20x.rs:25:pub const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
src/nvidia/src/gpu/gsp_boot_gb20x.rs:26:pub const NV_PGSP_FALCON_MAILBOX1: u32 = 0x0011_0044;
src/nvidia/src/gpu/gsp_boot_gb20x.rs:27:pub const NV_PGSP_FALCON_OS: u32 = 0x0011_0080;
src/nvidia/src/gpu/gsp_boot_gb20x.rs:30:pub const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
src/nvidia/src/gpu/gsp_boot_gb20x.rs:36:pub struct Gb20xFspInputs<'a> {
src/nvidia/src/gpu/gsp_boot_gb20x.rs:53:pub struct Gb20xPolls {
src/nvidia/src/gpu/gsp_boot_gb20x.rs:62:impl Gb20xPolls {
src/nvidia/src/gpu/gsp_boot_gb20x.rs:73:pub struct Gb20xFspBootstrap<'a> {
src/nvidia/src/gpu/gsp_boot_gb20x.rs:89:pub enum Gb20xStage {
src/nvidia/src/gpu/gsp_boot_gb20x.rs:108:pub struct Gb20xDiag {
src/nvidia/src/gpu/gsp_boot_gb20x.rs:119:impl Gb20xFspBootstrap<'_> {
src/nvidia/src/gpu/gsp_boot_gb20x.rs:120:    fn fail<H: SequencerHost>(&mut self, h: &mut H, stage: Gb20xStage, e: NvStatus) -> NvStatus {
src/nvidia/src/gpu/gsp_boot_gb20x.rs:147:    fn start(&mut self, h: &mut H) -> Result<(), NvStatus> {
src/nvidia/src/gpu/gsp_boot_gb20x.rs:215:    fn confirm_running(&mut self, h: &mut H) -> Result<(), NvStatus> {
src/nvidia/src/gpu/gsp_boot_gb20x.rs:253:fn lockdown_released_or_fmc_error(
src/nvidia/src/gpu/gsp_boot_gb20x.rs:268:pub const NVDM_TYPE_CAPS_QUERY: u8 = 0x16;
src/nvidia/src/gpu/gsp_boot_gb20x.rs:269:pub const NVDM_TYPE_CLOCK_BOOST: u8 = 0x20;
src/nvidia/src/gpu/gsp_boot_gb20x.rs:276:pub fn gb20x_query_clock_boost(
src/nvidia/src/gpu/gsp_boot_gb20x.rs:292:pub fn gb20x_disable_clock_boost(
src/nvidia/src/gpu/gsp_boot_gb20x.rs:308:pub const NV_FUSE_OPT_SECURE_GSP_DEBUG_DIS: u32 = 0x0082_0000 + 0x74c;
src/nvidia/src/gpu/gsp_boot_gb20x.rs:312:pub const NV_PMC_ZB_SCRATCH_RESET_2_CC: u32 = 0x580 + 4 * 4;
src/nvidia/src/gpu/gsp_boot_gb20x.rs:317:pub const NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI: u32 = 0x0088_0000 + 0xa828;
src/nvidia/src/gpu/gsp_boot_gb20x.rs:324:pub fn gb20x_pre_boot_checks(
src/nvidia/src/gpu/gsp_boot_gb20x.rs:346:pub fn gb20x_check_wpr2_down(h: &mut impl SequencerHost) -> Result<(), NvStatus> {
src/nvidia/src/gpu/gsp_msgq.rs:26:pub mod status {
src/nvidia/src/gpu/gsp_msgq.rs:40:fn rd32(buf: &[u8], off: usize) -> Option<u32> {
src/nvidia/src/gpu/gsp_msgq.rs:46:pub trait QueueMem {
src/nvidia/src/gpu/gsp_msgq.rs:48:    fn len(&self) -> usize;
src/nvidia/src/gpu/gsp_msgq.rs:50:    fn rd32(&mut self, off: usize) -> Option<u32>;
src/nvidia/src/gpu/gsp_msgq.rs:51:    fn wr32(&mut self, off: usize, v: u32) -> Option<()>;
src/nvidia/src/gpu/gsp_msgq.rs:53:    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()>;
src/nvidia/src/gpu/gsp_msgq.rs:54:    fn write(&mut self, off: usize, src: &[u8]) -> Option<()>;
src/nvidia/src/gpu/gsp_msgq.rs:56:    fn fence(&mut self) {}
src/nvidia/src/gpu/gsp_msgq.rs:57:    fn is_empty(&self) -> bool {
src/nvidia/src/gpu/gsp_msgq.rs:62:impl QueueMem for [u8] {
src/nvidia/src/gpu/gsp_msgq.rs:63:    fn len(&self) -> usize {
src/nvidia/src/gpu/gsp_msgq.rs:66:    fn rd32(&mut self, off: usize) -> Option<u32> {
src/nvidia/src/gpu/gsp_msgq.rs:69:    fn wr32(&mut self, off: usize, v: u32) -> Option<()> {
src/nvidia/src/gpu/gsp_msgq.rs:74:    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {
src/nvidia/src/gpu/gsp_msgq.rs:79:    fn write(&mut self, off: usize, src: &[u8]) -> Option<()> {
src/nvidia/src/gpu/gsp_msgq.rs:85:fn read_tx_header(mem: &mut (impl QueueMem + ?Sized), off: usize) -> Option<MsgqTxHeader> {
src/nvidia/src/gpu/gsp_msgq.rs:109:impl Linked {
src/nvidia/src/gpu/gsp_msgq.rs:123:    fn get(&self) -> Option<MsgqTxHeader> {
src/nvidia/src/gpu/gsp_msgq.rs:126:    fn set(&mut self, v: Option<MsgqTxHeader>) {
src/nvidia/src/gpu/gsp_msgq.rs:143:impl Loc {
src/nvidia/src/gpu/gsp_msgq.rs:145:    fn from(v: Option<usize>) -> Self {
src/nvidia/src/gpu/gsp_msgq.rs:148:    fn get(&self) -> Option<usize> {
src/nvidia/src/gpu/gsp_msgq.rs:156:pub struct MsgqEndpoint {
src/nvidia/src/gpu/gsp_msgq.rs:171:impl MsgqEndpoint {
src/nvidia/src/gpu/gsp_msgq.rs:172:    pub const fn new() -> Self {
src/nvidia/src/gpu/gsp_msgq.rs:190:    pub fn reset(&mut self) {
src/nvidia/src/gpu/gsp_msgq.rs:205:    fn our_rx_hdr(&self) -> Option<usize> {
src/nvidia/src/gpu/gsp_msgq.rs:209:    fn their_rx_hdr(&self) -> Option<usize> {
src/nvidia/src/gpu/gsp_msgq.rs:216:    pub fn tx_create(
src/nvidia/src/gpu/gsp_msgq.rs:261:    pub fn rx_link(
src/nvidia/src/gpu/gsp_msgq.rs:338:    pub fn tx_free_space(&mut self, mem: &mut (impl QueueMem + ?Sized)) -> u32 {
src/nvidia/src/gpu/gsp_msgq.rs:359:    pub fn tx_write_buffer(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Option<usize> {
src/nvidia/src/gpu/gsp_msgq.rs:372:    pub fn tx_submit(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Result<(), i32> {
src/nvidia/src/gpu/gsp_msgq.rs:393:    pub fn pointers(&self) -> [u32; 4] {
src/nvidia/src/gpu/gsp_msgq.rs:402:    pub fn rx_available(&mut self, mem: &mut (impl QueueMem + ?Sized)) -> u32 {
src/nvidia/src/gpu/gsp_msgq.rs:421:    pub fn rx_read_buffer(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Option<usize> {
src/nvidia/src/gpu/gsp_msgq.rs:434:    pub fn rx_mark_consumed(
src/nvidia/src/gpu/gsp_msgq.rs:469:pub const ELEMENT_BUF_BYTES: usize = QUEUE_ELEMENT_SIZE_MAX as usize;
src/nvidia/src/gpu/gsp_msgq.rs:472:fn checksum32(buf: &[u8], len: usize) -> u32 {
src/nvidia/src/gpu/gsp_msgq.rs:482:pub struct GspRpcQueue {
src/nvidia/src/gpu/gsp_msgq.rs:501:pub const RPC_DIAG_WORDS: usize = 40;
src/nvidia/src/gpu/gsp_msgq.rs:504:pub const RX_HISTORY: usize = 4;
src/nvidia/src/gpu/gsp_msgq.rs:507:pub mod rx_reject {
src/nvidia/src/gpu/gsp_msgq.rs:516:impl Default for GspRpcQueue {
src/nvidia/src/gpu/gsp_msgq.rs:517:    fn default() -> Self {
src/nvidia/src/gpu/gsp_msgq.rs:522:impl GspRpcQueue {
src/nvidia/src/gpu/gsp_msgq.rs:523:    pub const fn new() -> Self {
src/nvidia/src/gpu/gsp_msgq.rs:535:    fn note_reject(&mut self, reason: u32, elem: &[u8]) {
src/nvidia/src/gpu/gsp_msgq.rs:542:    pub fn reset(&mut self) {
src/nvidia/src/gpu/gsp_msgq.rs:565:    pub fn send(
src/nvidia/src/gpu/gsp_msgq.rs:604:    pub fn receive(
src/nvidia/src/gpu/gsp_fsp.rs:24:pub const NV_PFSP_EMEMC_RM: u32 = 0x008f_2ac0;
src/nvidia/src/gpu/gsp_fsp.rs:26:pub const NV_PFSP_EMEMD_RM: u32 = 0x008f_2ac4;
src/nvidia/src/gpu/gsp_fsp.rs:27:pub const NV_PFSP_QUEUE_HEAD_RM: u32 = 0x008f_2c00;
src/nvidia/src/gpu/gsp_fsp.rs:28:pub const NV_PFSP_QUEUE_TAIL_RM: u32 = 0x008f_2c04;
src/nvidia/src/gpu/gsp_fsp.rs:29:pub const NV_PFSP_MSGQ_HEAD_RM: u32 = 0x008f_2c80;
src/nvidia/src/gpu/gsp_fsp.rs:30:pub const NV_PFSP_MSGQ_TAIL_RM: u32 = 0x008f_2c84;
src/nvidia/src/gpu/gsp_fsp.rs:33:pub const NV_THERM_I2CS_SCRATCH_GB202: u32 = 0x00ad_00bc;
src/nvidia/src/gpu/gsp_fsp.rs:34:pub const FSP_BOOT_COMPLETE_SUCCESS: u32 = 0xff;
src/nvidia/src/gpu/gsp_fsp.rs:36:pub const NV_PGSP_FALCON_HWCFG2: u32 = 0x0011_00f4;
src/nvidia/src/gpu/gsp_fsp.rs:39:pub const FSP_PACKET_BYTES: usize = 1024;
src/nvidia/src/gpu/gsp_fsp.rs:44:pub const NVDM_TYPE_HULK: u8 = 0x11;
src/nvidia/src/gpu/gsp_fsp.rs:45:pub const NVDM_TYPE_COT: u8 = 0x14;
src/nvidia/src/gpu/gsp_fsp.rs:46:pub const NVDM_TYPE_FSP_RESPONSE: u8 = 0x15;
src/nvidia/src/gpu/gsp_fsp.rs:47:pub const NVDM_TYPE_INFOROM: u8 = 0x17;
src/nvidia/src/gpu/gsp_fsp.rs:48:pub const NVDM_TYPE_SMBPBI: u8 = 0x18;
src/nvidia/src/gpu/gsp_fsp.rs:55:pub mod status {
src/nvidia/src/gpu/gsp_fsp.rs:68:pub const fn mctp_header(som: bool, eom: bool, seid: u8, seq: u8) -> u32 {
src/nvidia/src/gpu/gsp_fsp.rs:73:pub const fn nvdm_header(nvdm_type: u8) -> u32 {
src/nvidia/src/gpu/gsp_fsp.rs:80:pub const fn nvdm_to_seid(nvdm_type: u8) -> u8 {
src/nvidia/src/gpu/gsp_fsp.rs:89:pub const fn fsp_error_to_status(code: u32) -> NvStatus {
src/nvidia/src/gpu/gsp_fsp.rs:101:pub enum PacketState {
src/nvidia/src/gpu/gsp_fsp.rs:110:pub struct FspPolls {
src/nvidia/src/gpu/gsp_fsp.rs:115:impl FspPolls {
src/nvidia/src/gpu/gsp_fsp.rs:122:fn ememc_offset(v: u32) -> u32 {
src/nvidia/src/gpu/gsp_fsp.rs:127:fn config_ememc(
src/nvidia/src/gpu/gsp_fsp.rs:145:fn le32(b: &[u8], i: usize) -> u32 {
src/nvidia/src/gpu/gsp_fsp.rs:152:pub fn can_send(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
src/nvidia/src/gpu/gsp_fsp.rs:161:pub fn response_available(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
src/nvidia/src/gpu/gsp_fsp.rs:168:pub fn send_packet(
src/nvidia/src/gpu/gsp_fsp.rs:219:pub fn read_packet(
src/nvidia/src/gpu/gsp_fsp.rs:246:pub fn packet_info(packet: &[u8]) -> Result<PacketState, NvStatus> {
src/nvidia/src/gpu/gsp_fsp.rs:275:pub fn send_message(
src/nvidia/src/gpu/gsp_fsp.rs:318:fn wait_response(h: &mut impl SequencerHost, polls: FspPolls) -> Result<(), NvStatus> {
src/nvidia/src/gpu/gsp_fsp.rs:335:pub fn read_response(
src/nvidia/src/gpu/gsp_fsp.rs:371:pub fn last_response_fields(pkt: &[u8; FSP_PACKET_BYTES]) -> [u32; 4] {
src/nvidia/src/gpu/gsp_fsp.rs:381:pub fn send_and_read(
src/nvidia/src/gpu/gsp_fsp.rs:399:pub fn wait_secure_boot_gb202(h: &mut impl SequencerHost, polls: u32) -> Result<(), NvStatus> {
src/nvidia/src/gpu/gsp_fsp.rs:414:pub fn gsp_target_mask_released(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
src/nvidia/src/gpu/gsp_fsp.rs:421:pub const FRTS_BYTES: u64 = 0x100 << 12;
src/nvidia/src/gpu/gsp_fsp.rs:425:pub const PMU_RESERVED_SELF_INIT: u64 = (0x90_0000 + 0x100_0000 + 0x1000 + 0x1_ffff) & !0x1_ffff;
src/nvidia/src/gpu/gsp_fsp.rs:428:pub const FB_END_RESERVE_ESTIMATE_GB100: u64 = 0x22_0000;
src/nvidia/src/gpu/gsp_fsp.rs:433:pub const fn frts_vidmem_offset_gb20x() -> u64 {
src/nvidia/src/gpu/gsp_fsp.rs:439:pub const NV_PBUS0_FRTS_INSECURE_ADDR_LO32: u32 = 0x1000 + 0x400 + 0x3d * 4;
src/nvidia/src/gpu/gsp_fsp.rs:440:pub const NV_PBUS0_FRTS_INSECURE_ADDR_HI32: u32 = 0x1000 + 0x400 + 0x3e * 4;
src/nvidia/src/gpu/gsp_fsp.rs:441:pub const NV_PBUS0_FRTS_INSECURE_CONFIG: u32 = 0x1000 + 0x400 + 0x3f * 4;
src/nvidia/src/gpu/gsp_fsp.rs:445:pub fn program_frts_sysmem_gb100(
src/nvidia/src/gpu/gsp_fsp.rs:461:pub struct CotPayload<'a> {
src/nvidia/src/gpu/gsp_fsp.rs:479:pub const COT_PAYLOAD_BYTES: usize = 2 + 2 + 8 + 8 + 4 + 8 + 4 + 48 + 384 + 384 + 8;
src/nvidia/src/gpu/gsp_fsp.rs:481:impl CotPayload<'_> {
src/nvidia/src/gpu/gsp_fsp.rs:482:    pub fn encode(&self, out: &mut [u8; COT_PAYLOAD_BYTES]) -> Result<(), NvStatus> {
src/nvidia/src/gpu/gsp_fsp.rs:510:pub enum GspDmaTarget {
src/nvidia/src/gpu/gsp_fsp.rs:517:pub const GSP_FMC_BOOT_PARAMS_BYTES: usize = 0x58;
src/nvidia/src/gpu/gsp_fsp.rs:522:pub struct GspFmcBootParams {
src/nvidia/src/gpu/gsp_fsp.rs:531:impl GspFmcBootParams {
src/nvidia/src/gpu/gsp_fsp.rs:536:    pub fn encode(&self, out: &mut [u8; GSP_FMC_BOOT_PARAMS_BYTES]) {
src/nvidia/src/gpu/gsp_fsp.rs:554:pub(crate) mod tests;
src/nvidia/src/gpu/gsp_boot_gb20x:
tests.rs

src/nvidia/src/gpu/gsp_boot_r595:
tests.rs

src/nvidia/src/gpu/gsp_fsp:
tests.rs

src/nvidia/src/gpu/gsp_msgq:
tests.rs

exec
/bin/bash -lc 'cat reports/codex-review-r595-round16.md; cat reports/codex-review-r595-round15.md; ls -l /home/darask/src/open-gpu-kernel-modules-595.99.02; cat tools/blackwell/decode_r595_notes.py; find . -name nvidia_rs.ko' in /mnt/6tb/nvdriver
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
session id: 01a23ee6-c51c-74a1-8a53-832a78b7f83b
--------
user
Adversarial review, round 16, pre-hardware. The gate-enabled build (R595_GB20X_FSP_BOOT_ENABLED=true at src/nvidia/kernel/gsp_bringup.rs:2318, module sha 8fb4246c) is about to boot GSP-RM 595.99.02 on a real GB202 (10de:2bb1) in a VFIO guest at bringup=1. Attempt 1 failed after stage 2 (notes 47530001 00000002 then 47530005 dead0001; analysis reports/blackwell-gb202-r595-attempt-1-analysis.md). Against stock /home/darask/src/open-gpu-kernel-modules-595.99.02, review what the gate-enabled path does on real hardware: (1) anything in the gated R595 path (gsp_bringup.rs R595 boot/teardown/park/retire, src/nvidia/src/gpu/gsp_boot_r595.rs, gsp_msgq.rs, gsp_fsp.rs) that can hang the host, corrupt host memory via DMA, or leave the GPU unrecoverable by FLR/bus reset beyond what attempt 1 already did; (2) any remaining divergence from stock that would make attempt 2 fail before INIT_DONE that is fixable offline now; (3) whether the failure notes (decoded by tools/blackwell/decode_r595_notes.py) will actually be emitted on every failure exit, including timeouts and teardown failures. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: GO or NO-GO for the single attempt.
codex
I’ll trace the enabled boot path and its failure exits against the local 595.99.02 stock source, then check what the note decoder can recover. I’ll keep the review read-only and offline.
exec
/bin/bash -lc "rg -n -i 'r595|gb20x' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "wc -l src/nvidia/src/gpu/{gsp_boot_r595,gsp_msgq,gsp_fsp}.rs tools/blackwell/decode_r595_notes.py; rg --files | rg 'r595|blackwell.*(round|attempt)|PARITY_AND_UNLOCKS'" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
 1129 src/nvidia/src/gpu/gsp_boot_r595.rs
  705 src/nvidia/src/gpu/gsp_msgq.rs
  554 src/nvidia/src/gpu/gsp_fsp.rs
  114 tools/blackwell/decode_r595_notes.py
 2502 total
/bin/bash: line 1: rg: command not found
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc 'pwd; ls -d /home/darask/src/open-gpu-kernel-modules-595.99.02; git status --short --branch; cat reports/blackwell-gb202-r595-attempt-1-analysis.md' in /mnt/6tb/nvdriver
 succeeded in 0ms:
/mnt/6tb/nvdriver
/home/darask/src/open-gpu-kernel-modules-595.99.02
## master...origin/master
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
?? reports/blackwell-gb202-r595-attempt-1-analysis.md
?? reports/blackwell-gb202-r595-attempt-1-serial.log
?? reports/blackwell-gb202-r595-attempt-serial.log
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
?? reports/codex-review-r595-round12.md
?? reports/codex-review-r595-round13.md
?? reports/codex-review-r595-round14.md
?? reports/codex-review-r595-round15.md
?? reports/codex-review-r595-round16.md
?? reports/codex-review-r595-round2.md
?? reports/codex-review-r595-round3.md
?? reports/codex-review-r595-round4.md
?? reports/codex-review-r595-round5.md
?? reports/codex-review-r595-round6.md
?? reports/codex-review-r595-round7.md
?? reports/codex-review-r595-round8.md
?? reports/codex-review-r595-round9.md
?? reports/oracle-gsp-595.json
?? run-attempt.sh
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
# GB202 R595 VFIO attempt 1: failure analysis (2026-12-04)

Analysis only. No further boot was attempted. Inputs:
- `reports/blackwell-gb202-r595-attempt-serial.log`
- `target/vm-gb202/qemu.rc` (0)
- the archived module (sha256 `35e39619…310e`, gate 1, level 1)

`vfio_gb202_plan.py --score` reports **FAIL**:
- QEMU exited 0 and the guest powered off normally. There was no host timeout.
- One open returned EIO (`GB202_R595_OPEN_RC=1`).
- The guest's verdict line was `GB202_R595_ATTEMPT_FAIL`.
- The stage-3 note never appeared.

## Timeline (guest clock)

Each note was printed twice: once on the console, then again by the init script's `dmesg` grep. There was one open.

| t (s) | note | meaning |
|---|---|---|
| 0.4188 | `47530002 00000009` | firmware family 9 (GB20x path) |
| 0.4188 | `47530001 00000001` | stage 1: R595 boot entered (claim, latch and park-slot admission passed) |
| 0.4632 | `47530003 0457f7f0` | `gsp_ga10x.bin` loaded, 72,875,504 bytes |
| 3.6391 | `47530001 00000002` | stage 2: all DMA staging done and the WPR meta written. Before this point the run also passed admission (GFW/secure boot, production fuse, CC off), bus mastering, the clock-boost CAPS query, WPR2-down and the FB-size read |
| 4.4465 | `47530005 dead0001` | teardown chose **Park**: COT was sent and HALTED was not observed. The open returned -EIO |

These notes are absent: `4753001x` (GB20x diagnostics), `4753002x` (static info) and `47530005 dead0002` (clock-boost disable failure).

## What this proves about the failure point

1. **COT was sent.** `dead0001` is only emitted when `r595_teardown(cot_sent = true, halted = false, …)` returns Park.
2. **FSP accepted the COT, and no diagnosed FSP/FMC stage failed.** Every staged failure records a `Gb20xStage` and prints `47530010..17`:
   - SigningMaterial, SecureBoot, ClockBoost, Cot (FSP response), TargetMask timeout
   - Lockdown timeout, FmcError, Mailbox, RiscvInactive

   None of those notes appeared.
3. **The post-INIT_DONE RPCs never ran.** Both `SET_GUEST_SYSTEM_INFO` and `GET_GSP_STATIC_INFO` print `4753002x` whether they succeed or fail. So `execute_gsp_boot_r595` itself returned an error, or a `?` before it did.
4. **The error was fast, not a timeout.** Only 0.81 s passes from stage 2 to teardown, and that includes the FSP COT exchange. Every timeout on this path is longer:

   | wait | budget |
   |---|---|
   | target mask | 4 s |
   | lockdown | 4 s |
   | RPC send (queue full) | 1 s |
   | status-queue link | 4 s |
   | INIT_DONE | 6 s (wall-clock deadline) |

   An expired wait in the FSP stages would also have printed a diagnostic note. So this was an immediate error.

### Remaining candidates

Each is an error returned through `?` without a diagnostic note, after the COT was accepted:

| # | Site | Fast error it can return |
|---|---|---|
| A | `wait_for_rm_init_done_r595`: `recv_rpc_r595` | Malformed or mismatched message-queue element (header, checksum, size or version disagreement between our 595 msgq layout and what GSP-RM wrote) |
| B | `init_done_event` | `GSP_INIT_DONE` carrying a nonzero `rpc_result` (GSP-RM init failed and reported it), or `GSP_LOAD_EXEC_*` (→ NOT_SUPPORTED), or a short INIT_DONE payload (→ INVALID_DATA) |
| C | `link_status_queue_r595` | A status-queue header written by GSP that our checks reject |
| D | `send_rpc_r595` (sysinfo / registry) | DMA write failure, or a queue state rejected before the doorbell |
| E | `confirm_running` / target-mask / lockdown reads | `read32` error from the locked BAR0 accessor (unlikely: the same accessor worked for every earlier read) |

A, B and C fit the 0.8 s window best: GSP-FMC and early GSP-RM come up in well under a second. Telling them apart is not possible from this log, for two reasons:

- **The original error code is discarded.** The park path returns a fixed -EIO (Codex round-12 finding L4, still open), and no note carries the `NvStatus` or the failing step.
- **No GSP state is captured on a post-COT failure** that does not go through `Gb20xFspBootstrap::fail`: no MAILBOX0/1, CPUCTL, FMC error scratch, or queue read/write pointers and first message header.

So the root cause is **not determined**. The attempt did not show any defect in the FSP/COT chain of trust; it localised the failure to the GSP-RM handshake after the COT was accepted.

## Device state after the attempt

- Both functions (01:00.0 and 01:00.1) are bound to `vfio-pci` (`driver_override=vfio-pci`), the guest is gone, and the GPU is in D3hot.
- `reset_method` is `flr bus`.
- GSP may have been left running or crashed: HALTED was never seen. The guest's DMA memory went away with the guest, and the host VFIO type1 mappings were torn down when QEMU exited.
- Per the plan, the GPU must not go back to the stock driver before a verified reset.

## Next step 1: safe return of the GPU (operator, root)

1. Keep the desktop stopped and nothing on `/dev/nvidia*`.
2. Verified function reset while still on vfio-pci:

   ```sh
   echo 1 | sudo tee /sys/bus/pci/devices/0000:01:00.0/reset
   ```

   It uses FLR, then bus reset. Check that it returns without error and that `dmesg` shows no AER or reset failure.
3. Read-only sanity check of the config space:

   ```sh
   sudo lspci -s 01:00.0 -vv
   ```

   Expect the vendor/device ID, no `<MAbort` and BARs assigned. Then:

   ```sh
   cat /sys/bus/pci/devices/0000:01:00.0/power_state
   ```
4. Give both functions back:

   ```sh
   for f in 0000:01:00.0 0000:01:00.1; do
     echo $f | sudo tee /sys/bus/pci/drivers/vfio-pci/unbind
     echo | sudo tee /sys/bus/pci/devices/$f/driver_override
   done
   echo 0000:01:00.0 | sudo tee /sys/bus/pci/drivers/nvidia/bind
   echo 0000:01:00.1 | sudo tee /sys/bus/pci/drivers/snd_hda_intel/bind
   ```
5. Confirm with `nvidia-smi` that the card is visible with no "GPU requires reset" or Xid errors. Only then restart the desktop and the GPU jobs.

**Fallback:** if the stock driver reports that the GPU needs a reset, or the probe fails, the reliable recovery is a full host reboot by the operator. FSP-booted GSP state is not always cleared by FLR. Do not retry the bind in a loop.

## Next step 2: before any second attempt (needs separate approval)

These are offline code changes so that a second attempt identifies the cause in one shot:

1. **Report the error, don't flatten it.** On every R595 failure path:
   - emit a note with the failing step id: start / send-sysinfo / send-registry / confirm / link / init-done / post-init / unload;
   - emit the raw `NvStatus`;
   - return the original errno instead of -EIO (closes L4).
2. **Post-COT state dump on any failure.** Emit the following read-only:
   - MAILBOX0/1, CPUCTL, HWCFG2, `SW_SCRATCH_GSP_FMC_ERROR`, `FALCON_OS`;
   - the command/status queue read and write pointers;
   - the header words of the first unread status-queue element (`function`, `rpc_result`, `length`, `sequence`).

   That tells A, B and C apart directly.
3. **On a received INIT_DONE with `rpc_result != 0`,** note the value. It is GSP-RM's own reason.
4. Re-check offline, against the 595.99.02 sources, every check in `recv_rpc_r595` and `link_status_queue_r595` that can reject a GSP-written header:
   - msgq element version and header size, checksum, `rxHdrOff`;
   - the status-queue `readPtr` / `writePtr` placement.

   Extend `tools/oracle_gsp_595.py` where a check is not yet oracle-backed.
5. Rebuild gate-enabled, audit, archive, preflight READY. Then a new, separately approved single attempt, ideally at a time when the GPU is idle.

## Addendum: offline follow-up and Codex round 13 (`reports/codex-review-r595-round13.md`)

**Correction:** candidate C (status-queue link) is excluded as a fast exit. `link_status_queue_r595` retries every `rx_link` error for 4 s, so it cannot fail in 0.8 s. Codex confirms the rest of the localisation:
- the error came after the COT exchange returned success;
- it came inside `execute_gsp_boot_r595`;
- it was a fast error, not a host wait expiring.

**Ranked root-cause candidates**, each a divergence from stock that our simulators could not show:

| # | Candidate | Status in tree |
|---|---|---|
| 1 | `GSP_LOAD_EXEC_HS_BINARY` (0x1027): GB202 stock runs `kgspLoadAndExecuteHsBinary_GA102` (suspend, falcon DMA + PKC, resume). We return NOT_SUPPORTED at once. `GENERIC_BOOTLOADER` (0x1026) is unsupported on GB202 in stock too, but stock logs and keeps polling, where we abort | **open**: needs the HS service (or log-and-continue for 0x1026) |
| 2 | Strict received RPC header check: the archived module rejects any GSP message whose `header_version` / `signature` differ from the outbound constants (Codex verified this in the archived binary). Stock never checks these on receive | **fixed in tree**: lenient receive decode (test `received_headers_are_not_rejected_on_version_or_signature`); length still bounded |
| 3 | Exact `elemCount` equality in `GspRpcQueue::receive`: stock trusts the advertised count and checksums the logical length | **open**: relax to the bounded form (enough slots, record fits) with an independent padded-record test |
| 4 | Genuine GSP-RM init failure (`INIT_DONE.rpc_result != 0`), e.g. from system-info fields left zero where stock supplies host values | instrumented (step 6, function 0x1001, result) |
| 5 | Untagged BAR/DMA access error | low |

**Instrumentation in tree** (gate-off by default; audit passes with the gate on and off):
- `execute_gsp_boot_r595_traced` and `R595Step` record the failing step.
- Notes `0x47530030..3d` carry the step, the raw `NvStatus`, MAILBOX0/1, CPUCTL, HWCFG2, the FMC error scratch, the FSP scratch, and the element `seqNum` / `elemCount` plus RPC `header_version` / `length` / `function` / `rpc_result`.
- The park path returns the original errno.

**Still missing for a one-shot diagnosis (Codex):**
- At the rejection site, before consumption: the failing predicate, both queues' pointers, and the offending slot header. The element buffer is shared TX/RX scratch, so it can be stale.
- A boot-event history with `OS_ERROR_LOG` / `UCODE_LIBOS_PRINT` payloads, plus the LOGINIT / LOGRM tails.
- The FSP COT response fields: task, echoed command, raw error.
- Distinct raw statuses for post-init and unload.

**Plan before attempt 2:**
1. Implement candidate 1's handling.
2. Relax candidate 3.
3. Add the missing evidence above.
4. Run a Codex review.
5. Rebuild gate-enabled, then audit, archive and preflight, and take a separately approved single attempt.

Candidate 2 alone may already be the cause: a GSP-sent header with a different version would have failed exactly like this.

## Addendum 2: further offline changes and Codex round 14 (`reports/codex-review-r595-round14.md`)

| Item | Change |
|---|---|
| Candidate 1 (`GSP_LOAD_EXEC_*`) | Recorded rather than aborting: the wait continues, as stock does after a failed handler. The count and last function are kept in `GspRpcQueue::rpc_diag`, which survives a timeout (snapshot word 24 / note `0x47530048`). The HS-binary service itself is **not implemented**. If GSP-RM on GB202 needs it, attempt 2 ends in the 6 s INIT_DONE timeout with this word set. That is a diagnosis, not a pass. |
| Candidate 3 (`elemCount`) | Accepts a padded count, bounded by the staging buffer. Records with fewer slots published wait without consuming and record INCOMPLETE. Tests: `padded_element_count_is_accepted_like_stock` and the updated `element_count_must_match_rpc_length`. |
| Queue diagnostics | `last_rx_reject` holds the reason, `elemCount` and `seqNum`. `rx_history` and `rx_records` hold the last 4 received functions and the count. `MsgqEndpoint::pointers` gives both queues' read and write pointers. |
| Snapshot | 25 words, notes `0x47530030..48`. Codex verified the index mapping. |

Codex round 14 found no livelock: a lying count or an event stream still reaches the 6 s deadline, and the final drain is capped at 64. R580 is unaffected because it uses a separate transport. Still open:
- the HS-binary service;
- treating a padded record that fails its checksum as a queue failure (stock shares that failure mode);
- the FSP COT response fields;
- OS_ERROR_LOG / LibOS log capture;
- distinct post-init and unload statuses.

## Addendum 3: evidence for attempt 2 and Codex round 15 (`reports/codex-review-r595-round15.md`)

| Item | Change |
|---|---|
| FSP verdict | `gsp_fsp::last_response_fields` reads the last FSP reply: NVDM type, taskId, commandNvdmType, errorCode. These are noted right after the snapshot (`0x47530049..4c`). A buffer that still holds the outgoing request reports `0xffffffff` instead of a fake verdict (Codex 15 finding) |
| Boot events | `GspRpcQueue::rpc_diag` (`gsp_boot_r595::diag`) holds the unserviced LOAD_EXEC requests and the first `OS_ERROR_LOG`: Xid (`exceptType`), the previous Xid, and up to 64 bytes of `errString` (up to its NUL). These survive a timeout. The first `GSP_LOAD_EXEC_HS_BINARY` request's 80-byte `GspLoadExecHsBinaryParams` is also kept, as the input a GB202 port of `kgspLoadAndExecuteHsBinary_GA102` would need (GB202 binds the real handler and the real `kgspExecuteCoreResume_TU102`). Noted at `0x47530050..77` |
| Unload | The boot path now notes the unload RPC status (`0x47530005`) and the suspend/HALTED state (`0x47530006`). The post-init error takes precedence over the unload error, as in stock `kgspInitRm` |
| Decoder | `tools/blackwell/decode_r595_notes.py LOG` turns the notes into named fields. It drops the guest's dmesg replay and shows the post-init failure (`0x47530022`) as the primary error. Missing words are reported as missing, not as 0 |
| Kernel gate | Two `memset` lowerings caught by the module audit were fixed with field-wise / `black_box` resets. The audit passes with the gate on and off; the largest frame is 1000 B |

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
session id: 01a23e9f-66f0-7ff1-bd5f-b7964d07e4d0
--------
user
Adversarial review, round 15, narrow. Review only these new changes, against stock 595.99.02 (/home/darask/src/open-gpu-kernel-modules-595.99.02) and kernel-module safety: (1) gsp_fsp.rs last_response_fields and its use in src/nvidia/kernel/gsp_bringup.rs note_r595_failure (notes after the 25-word snapshot, read via &*bootstrap.pkt) - is the packed NVDM_PAYLOAD_COMMAND_RESPONSE offset right (MCTP 7 bytes?), and is the buffer really the COT response at that point? (2) gsp_boot_r595.rs note_boot_event / diag layout capturing the first OS_ERROR_LOG (rpc_os_error_log_v17_00 offsets: exceptType 0, preemptiveRemovalPreviousXid 4, errString 16) into GspRpcQueue::rpc_diag[20], emitted as notes 0x47530050..63. (3) Boot-path unload: new NOTE_GSP_UNLOAD status + NOTE_GSP_UNLOAD_STATE (0x47530006) notes, and post-init error now taking precedence over the unload error (stock kgspInitRm ordering). (4) tools/blackwell/decode_r595_notes.py correctness vs the note layout (function IDs, indices). Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix.
codex
I’ll trace the four changes through the Rust code and the local 595.99.02 sources, including who last wrote the packet buffer and how the decoder indexes each note.
exec
/bin/bash -lc "rg -n 'last_response_fields|note_r595_failure|note_boot_event|rpc_diag|NOTE_GSP_UNLOAD|475300[056]|post_init' src tools/blackwell/decode_r595_notes.py" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "rg -n 'NVDM_PAYLOAD_COMMAND_RESPONSE|rpc_os_error_log_v17_00|kgspInitRm_IMPL|kgspInitRm\\(' /home/darask/src/open-gpu-kernel-modules-595.99.02 | head -130" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc 'git status --short' in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
?? reports/blackwell-gb202-r595-attempt-1-analysis.md
?? reports/blackwell-gb202-r595-attempt-serial.log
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
?? reports/codex-review-r595-round12.md
?? reports/codex-review-r595-round13.md
?? reports/codex-review-r595-round14.md
?? reports/codex-review-r595-round15.md
?? reports/codex-review-r595-round2.md
?? reports/codex-review-r595-round3.md
?? reports/codex-review-r595-round4.md
?? reports/codex-review-r595-round5.md
?? reports/codex-review-r595-round6.md
?? reports/codex-review-r595-round7.md
?? reports/codex-review-r595-round8.md
?? reports/codex-review-r595-round9.md
?? reports/oracle-gsp-595.json
?? run-attempt.sh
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
?? tools/.validate_nolive.sh
?? tools/blackwell/
?? tools/extract_bindata_595.py
?? tools/oracle_gsp_595.py

exec
/bin/bash -lc 'nl -ba tools/blackwell/decode_r595_notes.py' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	#!/usr/bin/env python3
     2	"""Decode the R595 bring-up notes (`bringup note 4753xxxx vvvvvvvv`) of a GB202 attempt log.
     3	
     4	    decode_r595_notes.py reports/blackwell-gb202-r595-attempt-serial.log
     5	
     6	Read-only. Each note appears twice in an attempt log (console + the guest's dmesg grep);
     7	the first occurrence of each id is used. Layout: src/nvidia/kernel/gsp_bringup.rs
     8	(NOTE_*), `gsp_boot_r595::r595_failure_snapshot`, `gsp_fsp::last_response_fields`,
     9	`gsp_boot_r595::diag`.
    10	"""
    11	from __future__ import annotations
    12	
    13	import re
    14	import sys
    15	
    16	STEPS = {1: "start (FSP/COT)", 2: "send GSP_SET_SYSTEM_INFO", 3: "send SET_REGISTRY",
    17	         4: "confirm running (lockdown/FMC/mailbox/CPUCTL)", 5: "link status queue",
    18	         6: "wait INIT_DONE", 7: "done"}
    19	SNAPSHOT = ["step", "status", "MAILBOX0", "MAILBOX1", "RISCV_CPUCTL", "HWCFG2",
    20	            "GSP_FMC_ERROR", "FSP_BOOT_SCRATCH", "elem.seqNum", "elem.elemCount",
    21	            "rpc.header_version", "rpc.length", "rpc.function", "rpc.rpc_result",
    22	            "last_rx_reject", "statq.read_ptr", "statq.write_ptr", "cmdq.write_ptr",
    23	            "cmdq.read_ptr(GSP)", "rx_records", "rx_hist[-4]", "rx_hist[-3]", "rx_hist[-2]",
    24	            "rx_hist[-1]", "load_exec", "fsp.nvdm_type", "fsp.taskId", "fsp.commandNvdmType",
    25	            "fsp.errorCode"]
    26	REJECT = {1: "element count", 2: "incomplete record", 3: "checksum", 4: "sequence",
    27	          5: "RPC length", 6: "consume"}
    28	FUNCS = {0x1001: "GSP_INIT_DONE", 0x1002: "GSP_RUN_CPU_SEQUENCER", 0x1006: "OS_ERROR_LOG",
    29	         0x100c: "UCODE_LIBOS_PRINT", 0x101c: "GSP_LOCKDOWN_NOTICE",
    30	         0x1020: "GSP_POST_NOCAT_RECORD", 0x1025: "FORCED_DRIVER_SHUTDOWN",
    31	         0x1026: "GSP_LOAD_EXEC_GENERIC_BOOTLOADER", 0x1027: "GSP_LOAD_EXEC_HS_BINARY",
    32	         0x1029: "PMU_HALTED", 0x41: "GET_GSP_STATIC_INFO", 0x48: "GSP_SET_SYSTEM_INFO",
    33	         0x49: "SET_REGISTRY", 0x47: "CONTINUATION_RECORD"}
    34	
    35	
    36	def main(path: str) -> int:
    37	    notes: dict[int, int] = {}
    38	    order: list[int] = []
    39	    unload: list[int] = []
    40	    for m in re.finditer(r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", open(path, errors="replace").read()):
    41	        k, v = int(m.group(1), 16), int(m.group(2), 16)
    42	        if k == 0x47530001:  # stages repeat legitimately; keep them in order
    43	            order.append(v)
    44	        if k == 0x47530005:  # unload status, then teardown verdict (dead000x)
    45	            unload.append(v)
    46	        notes.setdefault(k, v)
    47	    print("stages:", order)
    48	    print("unload/teardown notes:", " ".join(f"0x{v:08x}" for v in unload))
    49	    for k, label in [(0x47530002, "fw family"), (0x47530003, "fw size/err"),
    50	                     (0x47530006, "unload state (b0 halted, b1 suspended)")]:
    51	        if k in notes:
    52	            print(f"{label}: 0x{notes[k]:08x}")
    53	    snap = [notes.get(0x47530030 + i) for i in range(len(SNAPSHOT))]
    54	    if snap[0] is not None:
    55	        print("-- R595 failure snapshot --")
    56	        for name, v in zip(SNAPSHOT, snap):
    57	            if v is None:
    58	                continue
    59	            extra = ""
    60	            if name == "step":
    61	                extra = STEPS.get(v, "?")
    62	            elif name in ("rpc.function",) or name.startswith("rx_hist"):
    63	                extra = FUNCS.get(v, "")
    64	            elif name == "last_rx_reject" and v:
    65	                extra = f"{REJECT.get(v >> 24, '?')}, elemCount {(v >> 16) & 0xff}, seq {v & 0xffff}"
    66	            elif name == "load_exec" and v:
    67	                extra = f"{v >> 16} request(s), last {FUNCS.get(v & 0xffff, hex(v & 0xffff))}"
    68	            print(f"  {name:22} 0x{v:08x} {extra}")
    69	    ev = [notes.get(0x47530050 + i, 0) for i in range(20)]
    70	    if any(ev):
    71	        print("-- boot events --")
    72	        print(f"  OS_ERROR_LOG count {ev[1]}, exceptType/Xid {ev[2]}, prev Xid {ev[3]}")
    73	        text = b"".join(w.to_bytes(4, "little") for w in ev[4:20]).split(b"\0")[0]
    74	        print(f"  first error text: {text.decode(errors='replace')!r}")
    75	    diag = [notes.get(0x47530010 + i) for i in range(8)]
    76	    if diag[0] is not None:
    77	        print("-- GB20x FSP diag --", " ".join(f"{d:08x}" for d in diag if d is not None))
    78	    return 0
    79	
    80	
    81	if __name__ == "__main__":
    82	    sys.exit(main(sys.argv[1]))

exec
/bin/bash -lc "grep -RnE 'last_response_fields|note_r595_failure|note_boot_event|rpc_diag|NOTE_GSP_UNLOAD|475300[056]|post_init' src/nvidia tools/blackwell/decode_r595_notes.py" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/pci.rs:10:        pmu_deferred, pmu_dmem, pmu_init, pmu_irq, pmu_post_init, pmu_queue, pmu_reply,
src/nvidia/kernel/pci.rs:116:    boot: pmu_post_init::Boot,
src/nvidia/kernel/pci.rs:126:    pub(crate) fn boot_phase(&self) -> pmu_post_init::Phase {
src/nvidia/kernel/pci.rs:153:    pub(crate) post_init: &'a mut dyn pmu_post_init::Services,
src/nvidia/kernel/pci.rs:154:    pub(crate) power_route: pmu_post_init::PowerReady,
src/nvidia/kernel/pci.rs:304:fn command_state(boot: &mut pmu_post_init::Boot) -> Result<&mut pmu_init::Init, NvStatus> {
src/nvidia/kernel/pci.rs:310:        if let pmu_post_init::Phase::Failed(status) = self.poll.mailbox.boot_phase() {
src/nvidia/kernel/pci.rs:344:    boot: &'a mut pmu_post_init::Boot,
src/nvidia/kernel/pci.rs:346:    post_init: &'a mut dyn pmu_post_init::Services,
src/nvidia/kernel/pci.rs:347:    power_route: pmu_post_init::PowerReady,
src/nvidia/kernel/pci.rs:422:            .accept(init, self.power_route, self.post_init)
src/nvidia/kernel/pci.rs:516:            post_init: poll.post_init,
src/nvidia/kernel/gsp_bringup.rs:81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
src/nvidia/kernel/gsp_bringup.rs:83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
src/nvidia/kernel/gsp_bringup.rs:1447:        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
src/nvidia/kernel/gsp_bringup.rs:1457:                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
src/nvidia/kernel/gsp_bringup.rs:1459:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
src/nvidia/kernel/gsp_bringup.rs:1507:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
src/nvidia/kernel/gsp_bringup.rs:2212:    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
src/nvidia/kernel/gsp_bringup.rs:2452:fn note_r595_failure(
src/nvidia/kernel/gsp_bringup.rs:2468:    let fsp = nv_rs_core::gpu::gsp_fsp::last_response_fields(fsp_pkt);
src/nvidia/kernel/gsp_bringup.rs:2474:    // OS_ERROR_LOG with its text, at notes 0x47530050..63.
src/nvidia/kernel/gsp_bringup.rs:2475:    for (i, v) in q.rpc_diag.iter().enumerate() {
src/nvidia/kernel/gsp_bringup.rs:2712:            note_r595_failure(
src/nvidia/kernel/gsp_bringup.rs:2748:        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
src/nvidia/kernel/gsp_bringup.rs:2772:        match &post_init {
src/nvidia/kernel/gsp_bringup.rs:2780:        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
src/nvidia/kernel/gsp_bringup.rs:2800:        if rpc.fatal || post_init == reset || unloaded.status == reset {
src/nvidia/kernel/gsp_bringup.rs:2808:                NOTE_GSP_UNLOAD,
src/nvidia/kernel/gsp_bringup.rs:2816:                NOTE_GSP_UNLOAD_STATE,
src/nvidia/kernel/gsp_bringup.rs:2822:        post_init.map_err(status_errno)?;
src/nvidia/kernel/gsp_bringup.rs:2855:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
src/nvidia/kernel/gsp_bringup.rs:2879:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
src/nvidia/kernel/gsp_bringup.rs:2881:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
src/nvidia/src/gpu.rs:144:pub mod pmu_post_init;
src/nvidia/src/gpu/pmu_post_init_tests.rs:97:fn compare_original_pmu_post_init() {
src/nvidia/src/gpu/gsp_fsp/tests.rs:338:fn last_response_fields_expose_what_fsp_acknowledged() {
src/nvidia/src/gpu/gsp_fsp/tests.rs:343:        last_response_fields(&pkt),
src/nvidia/src/gpu/gsp_fsp/tests.rs:353:    assert_eq!(last_response_fields(&pkt)[3], 0xa1);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1127:fn post_init_sequence_is_guest_info_then_static_info_then_unload() {
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1503:    note_boot_event(&mut r.q, rpc, payload.len(), &elem);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1504:    note_boot_event(&mut r.q, rpc, 0, &elem); // a second one does not overwrite
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1505:    let d = r.q.rpc_diag;
src/nvidia/src/gpu/pmu_post_init.rs:138:#[path = "pmu_post_init_tests.rs"]
src/nvidia/src/gpu/gsp_msgq.rs:497:    pub rpc_diag: [u32; RPC_DIAG_WORDS],
src/nvidia/src/gpu/gsp_msgq.rs:500:/// Length of [`GspRpcQueue::rpc_diag`].
src/nvidia/src/gpu/gsp_msgq.rs:525:            rpc_diag: [0; RPC_DIAG_WORDS],
src/nvidia/src/gpu/gsp_msgq.rs:548:        for d in self.rpc_diag.iter_mut() {
src/nvidia/src/gpu/gsp_boot_r595.rs:404:                note_boot_event(q, rpc, plen, elem);
src/nvidia/src/gpu/gsp_boot_r595.rs:428:                note_boot_event(q, rpc, plen, elem);
src/nvidia/src/gpu/gsp_boot_r595.rs:439:/// Layout of [`GspRpcQueue::rpc_diag`] during the R595 boot wait.
src/nvidia/src/gpu/gsp_boot_r595.rs:457:fn note_boot_event(
src/nvidia/src/gpu/gsp_boot_r595.rs:463:    let d = &mut q.rpc_diag;
src/nvidia/src/gpu/gsp_boot_r595.rs:1057:        q.rpc_diag[diag::LOAD_EXEC],
src/nvidia/src/gpu/gsp_fsp.rs:369:pub fn last_response_fields(pkt: &[u8; FSP_PACKET_BYTES]) -> [u32; 4] {
tools/blackwell/decode_r595_notes.py:8:(NOTE_*), `gsp_boot_r595::r595_failure_snapshot`, `gsp_fsp::last_response_fields`,
tools/blackwell/decode_r595_notes.py:42:        if k == 0x47530001:  # stages repeat legitimately; keep them in order
tools/blackwell/decode_r595_notes.py:44:        if k == 0x47530005:  # unload status, then teardown verdict (dead000x)
tools/blackwell/decode_r595_notes.py:49:    for k, label in [(0x47530002, "fw family"), (0x47530003, "fw size/err"),
tools/blackwell/decode_r595_notes.py:50:                     (0x47530006, "unload state (b0 halted, b1 suspended)")]:
tools/blackwell/decode_r595_notes.py:69:    ev = [notes.get(0x47530050 + i, 0) for i in range(20)]

exec
/bin/bash -lc "grep -RnE 'NVDM_PAYLOAD_COMMAND_RESPONSE|rpc_os_error_log_v17_00|kgspInitRm_IMPL' /home/darask/src/open-gpu-kernel-modules-595.99.02 --include='*.[ch]' | head -100" in /mnt/6tb/nvdriver
 succeeded in 122ms:
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/fsp/fsp_caps_query_rpc.h:45:    NVDM_PAYLOAD_COMMAND_RESPONSE cmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/fsp/fsp_tnvl_rpc.h:52:    NVDM_PAYLOAD_COMMAND_RESPONSE cmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/fsp/fsp_tnvl_rpc.h:73:    NVDM_PAYLOAD_COMMAND_RESPONSE cmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/fsp/fsp_tnvl_rpc.h:102:    NVDM_PAYLOAD_COMMAND_RESPONSE cmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/fsp/fsp_tnvl_rpc.h:128:    NVDM_PAYLOAD_COMMAND_RESPONSE cmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/fsp/nvdm_payload_cmd_response.h:27: *        NVDM_PAYLOAD_COMMAND_RESPONSE structure, which
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/fsp/nvdm_payload_cmd_response.h:41:} NVDM_PAYLOAD_COMMAND_RESPONSE;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/sec2/nvdm_payload_cmd_response.h:27: *        NVDM_PAYLOAD_COMMAND_RESPONSE structure, which
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/sec2/nvdm_payload_cmd_response.h:41:} NVDM_PAYLOAD_COMMAND_RESPONSE;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:518:    NVDM_PAYLOAD_COMMAND_RESPONSE *pCmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:522:    if (size < (headerSize + sizeof(NVDM_PAYLOAD_COMMAND_RESPONSE)))
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:528:    pCmdResponse = (NVDM_PAYLOAD_COMMAND_RESPONSE *)&(pBuffer[1]);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4791:kgspInitRm_IMPL
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/sec2/arch/blackwell/kernel_sec2_gb20b.c:398:    NVDM_PAYLOAD_COMMAND_RESPONSE *pCmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/sec2/arch/blackwell/kernel_sec2_gb20b.c:402:    if (size < (headerSize + sizeof(NVDM_PAYLOAD_COMMAND_RESPONSE)))
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/sec2/arch/blackwell/kernel_sec2_gb20b.c:408:    pCmdResponse = (NVDM_PAYLOAD_COMMAND_RESPONSE *)&(pBuffer[1]);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h:682:NV_STATUS kgspInitRm_IMPL(struct OBJGPU *pGpu, struct KernelGsp *pKernelGsp, GSP_FIRMWARE *pGspFw);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h:689:#define kgspInitRm(pGpu, pKernelGsp, pGspFw) kgspInitRm_IMPL(pGpu, pKernelGsp, pGspFw)
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:1622:typedef struct rpc_os_error_log_v17_00
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:1629:} rpc_os_error_log_v17_00;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:1631:typedef rpc_os_error_log_v17_00 rpc_os_error_log_v;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9117:#ifndef SKIP_PRINT_rpc_os_error_log_v17_00
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9118:static vmiopd_fdesc_t vmiopd_fdesc_t_rpc_os_error_log_v17_00[] = {
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9121:        .offset               = NV_OFFSETOF(rpc_os_error_log_v17_00, exceptType),
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9128:        .offset               = NV_OFFSETOF(rpc_os_error_log_v17_00, preemptiveRemovalPreviousXid),
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9135:        .offset               = NV_OFFSETOF(rpc_os_error_log_v17_00, runlistId),
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9142:        .offset               = NV_OFFSETOF(rpc_os_error_log_v17_00, chid),
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9149:        .offset               = NV_OFFSETOF(rpc_os_error_log_v17_00, errString),
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9160:static vmiopd_mdesc_t vmiopd_mdesc_t_rpc_os_error_log_v17_00 = {
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9164:    .header_length = sizeof(rpc_os_error_log_v17_00),
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9165:    .fdesc = vmiopd_fdesc_t_rpc_os_error_log_v17_00
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:11982:#ifndef SKIP_PRINT_rpc_os_error_log_v17_00
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:11985:    return &vmiopd_mdesc_t_rpc_os_error_log_v17_00;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:12636:    rpc_os_error_log_v17_00 os_error_log_v17_00;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/nvswitch/kernel/ls10/fsprpc_ls10.c:374:    NVDM_PAYLOAD_COMMAND_RESPONSE *pCmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/nvswitch/kernel/ls10/fsprpc_ls10.c:378:    if (size < (headerSize + sizeof(NVDM_PAYLOAD_COMMAND_RESPONSE)))
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/nvswitch/kernel/ls10/fsprpc_ls10.c:384:    pCmdResponse = (NVDM_PAYLOAD_COMMAND_RESPONSE *)&(pBuffer[1]);

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_fsp.rs | sed -n '1,470p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	//! FSP (Foundation Security Processor) command channel and the GSP-FMC boot commands for
     2	//! GH100 and Blackwell, as bound for GB202 in 595.99.02.
     3	//!
     4	//! Source of truth: NVIDIA `open-gpu-kernel-modules` 595.99.02 —
     5	//! `src/nvidia/src/kernel/gpu/fsp/kern_fsp.c` (`kfspSendMessage`, `kfspReadMessage`,
     6	//! `kfspSendAndReadMessage_IMPL`), `fsp/arch/hopper/kern_fsp_gh100.c` (EMEM queue
     7	//! transport, MCTP/NVDM headers, response handling, GSP target-mask check),
     8	//! `fsp/arch/blackwell/kern_fsp_gb202.c` (`kfspWaitForSecureBoot_GB202`),
     9	//! `inc/kernel/gpu/fsp/kern_fsp_cot_payload.h`, `arch/nvalloc/common/inc/gsp/gspifpub.h`.
    10	//!
    11	//! GB202's HAL bindings (`g_kern_fsp_nvoc.c`): packet send/read and sizes are `_GB100`,
    12	//! which use the EMEM path below unless the `RmFspUseMnoc` registry key is set (it is not
    13	//! by default); headers, COT and responses are `_GH100`; secure-boot wait is `_GB202`.
    14	//! Register addresses therefore come from the GH100 headers the `_GH100` functions are
    15	//! compiled against, except `NV_THERM_I2CS_SCRATCH`, which is GB202's own.
    16	//! `tools/oracle_gsp_595.py` runs 595's own `kfspSendMessage` / `kfspReadMessage` (cut from
    17	//! the source) against the same simulated EMEM and compares the register traces.
    18	
    19	use super::gsp_queues::{copy_bytes_novec, zero_bytes_novec};
    20	use super::gsp_sequencer::SequencerHost;
    21	use nv_rs_abi::NvStatus;
    22	
    23	/// `NV_PFSP_EMEMC(FSP_EMEM_CHANNEL_RM)` (hopper/gh100 `dev_fsp_pri.h`).
    24	pub const NV_PFSP_EMEMC_RM: u32 = 0x008f_2ac0;
    25	/// `NV_PFSP_EMEMD(FSP_EMEM_CHANNEL_RM)`.
    26	pub const NV_PFSP_EMEMD_RM: u32 = 0x008f_2ac4;
    27	pub const NV_PFSP_QUEUE_HEAD_RM: u32 = 0x008f_2c00;
    28	pub const NV_PFSP_QUEUE_TAIL_RM: u32 = 0x008f_2c04;
    29	pub const NV_PFSP_MSGQ_HEAD_RM: u32 = 0x008f_2c80;
    30	pub const NV_PFSP_MSGQ_TAIL_RM: u32 = 0x008f_2c84;
    31	/// `NV_THERM_I2CS_SCRATCH` on GB202 (blackwell/gb202 `dev_therm.h`; GH100/GB100 use
    32	/// `0x200bc`). FSP writes `0xff` here when its boot is complete.
    33	pub const NV_THERM_I2CS_SCRATCH_GB202: u32 = 0x00ad_00bc;
    34	pub const FSP_BOOT_COMPLETE_SUCCESS: u32 = 0xff;
    35	/// `DRF_BASE(NV_PGSP) + NV_PFALCON_FALCON_HWCFG2`.
    36	pub const NV_PGSP_FALCON_HWCFG2: u32 = 0x0011_00f4;
    37	
    38	/// `FSP_EMEM_CHANNEL_RM_SIZE`: largest packet either way, bytes.
    39	pub const FSP_PACKET_BYTES: usize = 1024;
    40	const DWORDS_PER_EMEM_BLOCK: u32 = 64;
    41	const EMEMC_AINCW: u32 = 1 << 24;
    42	const EMEMC_AINCR: u32 = 1 << 25;
    43	
    44	pub const NVDM_TYPE_HULK: u8 = 0x11;
    45	pub const NVDM_TYPE_COT: u8 = 0x14;
    46	pub const NVDM_TYPE_FSP_RESPONSE: u8 = 0x15;
    47	pub const NVDM_TYPE_INFOROM: u8 = 0x17;
    48	pub const NVDM_TYPE_SMBPBI: u8 = 0x18;
    49	const MCTP_MSG_HEADER_TYPE_VENDOR_PCI: u32 = 0x7e;
    50	const MCTP_MSG_HEADER_VENDOR_ID_NV: u32 = 0x10de;
    51	/// `sizeof(MCTP_HEADER)` (packed: constBlob, msgType, vendorId).
    52	const MCTP_HEADER_BYTES: usize = 7;
    53	
    54	/// `nvstatuscodes.h` values used here.
    55	pub mod status {
    56	    use nv_rs_abi::NvStatus;
    57	    pub const GENERIC: NvStatus = NvStatus(0xffff);
    58	    pub const INSUFFICIENT_RESOURCES: NvStatus = NvStatus(0x1a);
    59	    pub const INVALID_ARGUMENT: NvStatus = NvStatus(0x1f);
    60	    pub const INVALID_DATA: NvStatus = NvStatus(0x25);
    61	    pub const INVALID_STATE: NvStatus = NvStatus(0x40);
    62	    pub const NOT_SUPPORTED: NvStatus = NvStatus(0x56);
    63	    pub const OBJECT_NOT_FOUND: NvStatus = NvStatus(0x57);
    64	    pub const TIMEOUT: NvStatus = NvStatus(0x65);
    65	}
    66	
    67	/// `kfspCreateMctpHeader_GH100`: SOM 31, EOM 30, SEQ 29:28, SEID 23:16.
    68	pub const fn mctp_header(som: bool, eom: bool, seid: u8, seq: u8) -> u32 {
    69	    ((som as u32) << 31) | ((eom as u32) << 30) | (((seq & 3) as u32) << 28) | ((seid as u32) << 16)
    70	}
    71	
    72	/// `kfspCreateNvdmHeader_GH100`: type 6:0, vendor 23:8, NVDM type 31:24.
    73	pub const fn nvdm_header(nvdm_type: u8) -> u32 {
    74	    MCTP_MSG_HEADER_TYPE_VENDOR_PCI
    75	        | (MCTP_MSG_HEADER_VENDOR_ID_NV << 8)
    76	        | ((nvdm_type as u32) << 24)
    77	}
    78	
    79	/// `kfspNvdmToSeid_GH100`.
    80	pub const fn nvdm_to_seid(nvdm_type: u8) -> u8 {
    81	    if nvdm_type == NVDM_TYPE_INFOROM {
    82	        1
    83	    } else {
    84	        0
    85	    }
    86	}
    87	
    88	/// `kfspErrorCode2NvStatusMap_GH100`.
    89	pub const fn fsp_error_to_status(code: u32) -> NvStatus {
    90	    match code {
    91	        0x00 => NvStatus::OK,
    92	        0x9f => status::OBJECT_NOT_FOUND,
    93	        0x9e | 0xa1 => status::INVALID_DATA,
    94	        0x1e3 => status::INVALID_ARGUMENT,
    95	        _ => status::GENERIC,
    96	    }
    97	}
    98	
    99	/// `MCTP_PACKET_STATE`.
   100	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   101	pub enum PacketState {
   102	    Start,
   103	    Intermediate,
   104	    End,
   105	    Single,
   106	}
   107	
   108	/// Poll budgets (each poll waits 10 µs). `GPU_TIMEOUT_DEFAULT` is 4 s on silicon.
   109	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   110	pub struct FspPolls {
   111	    pub can_send: u32,
   112	    pub response: u32,
   113	}
   114	
   115	impl FspPolls {
   116	    pub const SILICON: Self = Self {
   117	        can_send: 400_000,
   118	        response: 400_000,
   119	    };
   120	}
   121	
   122	fn ememc_offset(v: u32) -> u32 {
   123	    ((v >> 2) & 0x3f) + ((v >> 8) & 0xff) * DWORDS_PER_EMEM_BLOCK
   124	}
   125	
   126	/// `_kfspConfigEmemc_GH100` (offset in dwords).
   127	fn config_ememc(
   128	    h: &mut impl SequencerHost,
   129	    offset: u32,
   130	    aincw: bool,
   131	    aincr: bool,
   132	) -> Result<(), NvStatus> {
   133	    let blk = offset / DWORDS_PER_EMEM_BLOCK;
   134	    let offs = offset % DWORDS_PER_EMEM_BLOCK;
   135	    let mut v = ((offs & 0x3f) << 2) | ((blk & 0xff) << 8);
   136	    if aincw {
   137	        v |= EMEMC_AINCW;
   138	    }
   139	    if aincr {
   140	        v |= EMEMC_AINCR;
   141	    }
   142	    h.write32(NV_PFSP_EMEMC_RM, v)
   143	}
   144	
   145	fn le32(b: &[u8], i: usize) -> u32 {
   146	    let mut w = [0u8; 4];
   147	    copy_bytes_novec(&mut w, &b[i * 4..i * 4 + 4]);
   148	    u32::from_le_bytes(w)
   149	}
   150	
   151	/// `kfspCanSendPacket_GH100`: both channel-RM queues empty.
   152	pub fn can_send(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
   153	    let ch = h.read32(NV_PFSP_QUEUE_HEAD_RM)?;
   154	    let ct = h.read32(NV_PFSP_QUEUE_TAIL_RM)?;
   155	    let mh = h.read32(NV_PFSP_MSGQ_HEAD_RM)?;
   156	    let mt = h.read32(NV_PFSP_MSGQ_TAIL_RM)?;
   157	    Ok(ch == ct && mh == mt)
   158	}
   159	
   160	/// `kfspIsResponseAvailable_GH100`.
   161	pub fn response_available(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
   162	    let mh = h.read32(NV_PFSP_MSGQ_HEAD_RM)?;
   163	    let mt = h.read32(NV_PFSP_MSGQ_TAIL_RM)?;
   164	    Ok(mh != mt)
   165	}
   166	
   167	/// `kfspSendPacket_GH100` (with `kfspPollForCanSend`).
   168	pub fn send_packet(
   169	    h: &mut impl SequencerHost,
   170	    packet: &[u8],
   171	    polls: FspPolls,
   172	) -> Result<(), NvStatus> {
   173	    if packet.is_empty() || packet.len() > FSP_PACKET_BYTES {
   174	        return Err(status::INVALID_ARGUMENT);
   175	    }
   176	    let mut ok = false;
   177	    for _ in 0..polls.can_send.max(1) {
   178	        if can_send(h)? {
   179	            ok = true;
   180	            break;
   181	        }
   182	        h.delay_us(10);
   183	    }
   184	    // Final check at expiry, as `gpuTimeoutCondWait` in `kfspPollForCanSend`.
   185	    if !ok {
   186	        ok = can_send(h)?;
   187	    }
   188	    if !ok {
   189	        return Err(status::INSUFFICIENT_RESOURCES);
   190	    }
   191	    config_ememc(h, 0, true, false)?;
   192	    // `_kfspWriteToEmem_GH100`
   193	    let start = ememc_offset(h.read32(NV_PFSP_EMEMC_RM)?);
   194	    let words = packet.len() / 4;
   195	    for i in 0..words {
   196	        h.write32(NV_PFSP_EMEMD_RM, le32(packet, i))?;
   197	    }
   198	    let mut written = words as u32;
   199	    let left = packet.len() % 4;
   200	    if left != 0 {
   201	        let mut w = [0u8; 4];
   202	        copy_bytes_novec(&mut w[..left], &packet[packet.len() - left..]);
   203	        h.write32(NV_PFSP_EMEMD_RM, u32::from_le_bytes(w))?;
   204	        written += 1;
   205	    }
   206	    let end = ememc_offset(h.read32(NV_PFSP_EMEMC_RM)?);
   207	    if end.wrapping_sub(start) != written {
   208	        // The C asserts and returns NV_ERR_INVALID_STATE from the helper; its caller
   209	        // ignores that value and still publishes the packet. Kept: the queue update follows.
   210	    }
   211	    let padded = packet.len().div_ceil(4) * 4;
   212	    // `_kfspUpdateQueueHeadTail_GH100`: tail first, then head.
   213	    h.write32(NV_PFSP_QUEUE_TAIL_RM, (padded - 4) as u32)?;
   214	    h.write32(NV_PFSP_QUEUE_HEAD_RM, 0)?;
   215	    Ok(())
   216	}
   217	
   218	/// `kfspReadPacket_GH100`: one packet from the message queue into `buf`; returns its size.
   219	pub fn read_packet(
   220	    h: &mut impl SequencerHost,
   221	    buf: &mut [u8; FSP_PACKET_BYTES],
   222	) -> Result<usize, NvStatus> {
   223	    let head = h.read32(NV_PFSP_MSGQ_HEAD_RM)?;
   224	    let tail = h.read32(NV_PFSP_MSGQ_TAIL_RM)?;
   225	    let size = tail.wrapping_sub(head).wrapping_add(4) as usize;
   226	    if !(4..=FSP_PACKET_BYTES).contains(&size) {
   227	        return Err(status::INVALID_DATA);
   228	    }
   229	    config_ememc(h, 0, false, true)?;
   230	    for i in 0..size / 4 {
   231	        let v = h.read32(NV_PFSP_EMEMD_RM)?;
   232	        copy_bytes_novec(&mut buf[i * 4..i * 4 + 4], &v.to_le_bytes());
   233	    }
   234	    let end = ememc_offset(h.read32(NV_PFSP_EMEMC_RM)?);
   235	    // `_kfspUpdateMsgQueueHeadTail_GH100(head, head)`: tail first, then head.
   236	    h.write32(NV_PFSP_MSGQ_TAIL_RM, head)?;
   237	    h.write32(NV_PFSP_MSGQ_HEAD_RM, head)?;
   238	    if end != (size / 4) as u32 {
   239	        return Err(status::INVALID_STATE);
   240	    }
   241	    // The C rounds an unaligned size down when reading; the size it reports is unrounded.
   242	    Ok(size)
   243	}
   244	
   245	/// `kfspGetPacketInfo_GH100` + `kfspValidateMctpPayloadHeader_GH100`.
   246	pub fn packet_info(packet: &[u8]) -> Result<PacketState, NvStatus> {
   247	    if packet.len() < 4 {
   248	        return Err(status::INVALID_DATA);
   249	    }
   250	    let h = le32(packet, 0);
   251	    let state = match (h >> 31 & 1, h >> 30 & 1) {
   252	        (1, 0) => PacketState::Start,
   253	        (0, 1) => PacketState::End,
   254	        (1, 1) => PacketState::Single,
   255	        _ => PacketState::Intermediate,
   256	    };
   257	    if matches!(state, PacketState::Start | PacketState::Single) {
   258	        if packet.len() < 8 {
   259	            return Err(status::INVALID_DATA);
   260	        }
   261	        let p = le32(packet, 1);
   262	        if p & 0x7f != MCTP_MSG_HEADER_TYPE_VENDOR_PCI
   263	            || (p >> 8) & 0xffff != MCTP_MSG_HEADER_VENDOR_ID_NV
   264	        {
   265	            return Err(status::INVALID_DATA);
   266	        }
   267	        if packet.len() < MCTP_HEADER_BYTES + 1 {
   268	            return Err(status::INVALID_DATA);
   269	        }
   270	    }
   271	    Ok(state)
   272	}
   273	
   274	/// `kfspSendMessage`: `payload` as one or more packets of NVDM type `nvdm_type`.
   275	pub fn send_message(
   276	    h: &mut impl SequencerHost,
   277	    payload: &[u8],
   278	    nvdm_type: u8,
   279	    pkt: &mut [u8; FSP_PACKET_BYTES],
   280	    polls: FspPolls,
   281	) -> Result<(), NvStatus> {
   282	    let header = 8usize;
   283	    let packet_size = (payload.len() + header).min(FSP_PACKET_BYTES);
   284	    let cap = packet_size - header;
   285	    let single = payload.len() <= cap;
   286	    zero_bytes_novec(&mut pkt[..packet_size]);
   287	    let seid = nvdm_to_seid(nvdm_type);
   288	    let mut seq = 0u8;
   289	    copy_bytes_novec(
   290	        &mut pkt[0..4],
   291	        &mctp_header(true, single, seid, seq).to_le_bytes(),
   292	    );
   293	    copy_bytes_novec(&mut pkt[4..8], &nvdm_header(nvdm_type).to_le_bytes());
   294	    let first = payload.len().min(cap);
   295	    copy_bytes_novec(&mut pkt[header..header + first], &payload[..first]);
   296	    send_packet(h, &pkt[..first + header], polls)?;
   297	    if !single {
   298	        let mut sent = first;
   299	        let cap = FSP_PACKET_BYTES - 4;
   300	        while sent < payload.len() {
   301	            let left = payload.len() - sent;
   302	            let last = left <= cap;
   303	            let cur = if last { left } else { cap };
   304	            seq = seq.wrapping_add(1);
   305	            copy_bytes_novec(
   306	                &mut pkt[0..4],
   307	                &mctp_header(false, last, seid, seq % 4).to_le_bytes(),
   308	            );
   309	            copy_bytes_novec(&mut pkt[4..4 + cur], &payload[sent..sent + cur]);
   310	            send_packet(h, &pkt[..cur + 4], polls)?;
   311	            sent += cur;
   312	        }
   313	    }
   314	    Ok(())
   315	}
   316	
   317	/// `kfspWaitForResponse` after `kfspSetResponseTimeout`.
   318	fn wait_response(h: &mut impl SequencerHost, polls: FspPolls) -> Result<(), NvStatus> {
   319	    for _ in 0..polls.response.max(1) {
   320	        if response_available(h)? {
   321	            return Ok(());
   322	        }
   323	        h.delay_us(10);
   324	    }
   325	    if response_available(h)? {
   326	        Ok(())
   327	    } else {
   328	        Err(status::TIMEOUT)
   329	    }
   330	}
   331	
   332	/// `kfspReadMessage` + `kfspProcessNvdmMessage_GH100` with no caller buffer (the boot
   333	/// commands pass `NULL`): a single-packet `FSP_RESPONSE`/`SMBPBI` command response.
   334	/// Returns the status `kfspProcessCommandResponse_GH100` maps the FSP error code to.
   335	pub fn read_response(
   336	    h: &mut impl SequencerHost,
   337	    pkt: &mut [u8; FSP_PACKET_BYTES],
   338	    polls: FspPolls,
   339	) -> Result<NvStatus, NvStatus> {
   340	    if !response_available(h)? {
   341	        return Ok(NvStatus::OK);
   342	    }
   343	    wait_response(h, polls)?;
   344	    let size = read_packet(h, pkt)?;
   345	    let state = packet_info(&pkt[..size])?;
   346	    if state != PacketState::Single {
   347	        // A multi-packet response needs a caller buffer, which the boot path never gives.
   348	        return Err(status::INSUFFICIENT_RESOURCES);
   349	    }
   350	    let body = &pkt[MCTP_HEADER_BYTES..size];
   351	    // `kfspProcessNvdmMessage_GH100`: byte 0 is the NVDM type.
   352	    match body.first().copied() {
   353	        Some(NVDM_TYPE_FSP_RESPONSE | NVDM_TYPE_SMBPBI) => {
   354	            // `NVDM_PAYLOAD_COMMAND_RESPONSE` (packed): taskId, commandNvdmType, errorCode.
   355	            if body.len() < 1 + 12 {
   356	                return Err(status::INVALID_DATA);
   357	            }
   358	            let mut w = [0u8; 4];
   359	            copy_bytes_novec(&mut w, &body[9..13]);
   360	            Ok(fsp_error_to_status(u32::from_le_bytes(w)))
   361	        }
   362	        _ => Err(status::NOT_SUPPORTED),
   363	    }
   364	}
   365	
   366	/// Diagnostics: the fields of the last single-packet response left in `pkt` by
   367	/// [`read_response`]: NVDM type, `taskId`, `commandNvdmType`, `errorCode` (packed
   368	/// `NVDM_PAYLOAD_COMMAND_RESPONSE`). Stale or empty buffers read as whatever they hold.
   369	pub fn last_response_fields(pkt: &[u8; FSP_PACKET_BYTES]) -> [u32; 4] {
   370	    let b = &pkt[MCTP_HEADER_BYTES..];
   371	    let w = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
   372	    [u32::from(b[0]), w(1), w(5), w(9)]
   373	}
   374	
   375	/// `kfspSendAndReadMessage_IMPL(.., pResponsePayload = NULL, 0)` (not busy).
   376	pub fn send_and_read(
   377	    h: &mut impl SequencerHost,
   378	    payload: &[u8],
   379	    nvdm_type: u8,
   380	    pkt: &mut [u8; FSP_PACKET_BYTES],
   381	    polls: FspPolls,
   382	) -> Result<(), NvStatus> {
   383	    send_message(h, payload, nvdm_type, pkt, polls)?;
   384	    wait_response(h, polls)?;
   385	    let st = read_response(h, pkt, polls)?;
   386	    if st == NvStatus::OK {
   387	        Ok(())
   388	    } else {
   389	        Err(st)
   390	    }
   391	}
   392	
   393	/// `kfspWaitForSecureBoot_GB202`: FSP finished its own boot (`I2CS_SCRATCH == 0xff`).
   394	pub fn wait_secure_boot_gb202(h: &mut impl SequencerHost, polls: u32) -> Result<(), NvStatus> {
   395	    for _ in 0..polls.max(1) {
   396	        if h.read32(NV_THERM_I2CS_SCRATCH_GB202)? == FSP_BOOT_COMPLETE_SUCCESS {
   397	            return Ok(());
   398	        }
   399	        h.delay_us(10);
   400	    }
   401	    // `gpuTimeoutCondWait` tests the condition once more when the deadline has passed.
   402	    if h.read32(NV_THERM_I2CS_SCRATCH_GB202)? == FSP_BOOT_COMPLETE_SUCCESS {
   403	        return Ok(());
   404	    }
   405	    Err(status::TIMEOUT)
   406	}
   407	
   408	/// `_kfspIsGspTargetMaskReleased`: GSP's `HWCFG2` reads non-zero and not `0xbadf41xx`.
   409	pub fn gsp_target_mask_released(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
   410	    let v = h.read32(NV_PGSP_FALCON_HWCFG2)?;
   411	    Ok(v != 0 && (v & 0xffff_ff00) != 0xbadf_4100)
   412	}
   413	
   414	/// FRTS ("firmware runtime security") size: `NV_PGC6_AON_FRTS_INPUT_WPR_SIZE_..._1MB_IN_4K
   415	/// << 12`, used for both the sysmem and the vidmem copy.
   416	pub const FRTS_BYTES: u64 = 0x100 << 12;
   417	
   418	/// `kpmuReservedMemorySizeGet` on a self-init PMU (GB100/GB102/GB11x/GB20x incl.
   419	/// GB20B/GB20C): align128K(backing store 0x900000 + surfaces 0x1000000 + misc 4 KiB).
   420	pub const PMU_RESERVED_SELF_INIT: u64 = (0x90_0000 + 0x100_0000 + 0x1000 + 0x1_ffff) & !0x1_ffff;
   421	
   422	/// `memmgrGetFBEndReserveSizeEstimate_GB100` (GB10x and GB20x).
   423	pub const FB_END_RESERVE_ESTIMATE_GB100: u64 = 0x22_0000;
   424	
   425	/// `NVDM_PAYLOAD_COT.frtsVidmemOffset` for GB20x on a normal boot (no `RmGspWprEndMargin`
   426	/// override, first attempt, so `kgspGetWprEndMargin` is 0; `kfspGetExtraReservedMemorySize`
   427	/// is 0 on GB20x): offset of the vidmem FRTS from the end of FB, 128 KiB aligned.
   428	pub const fn frts_vidmem_offset_gb20x() -> u64 {
   429	    (FB_END_RESERVE_ESTIMATE_GB100 + PMU_RESERVED_SELF_INIT + 0x1_ffff) & !0x1_ffff
   430	}
   431	
   432	/// `NV_PBUS0_PRI_BASE + NV_PBUS_ZB_SW_FRTS_INSECURE_{ADDR_LO32,ADDR_HI32,CONFIG}`
   433	/// (blackwell/gb100 `dev_bus_zb_addendum.h`: SW_SCRATCH 0x3d..0x3f at 0x400).
   434	pub const NV_PBUS0_FRTS_INSECURE_ADDR_LO32: u32 = 0x1000 + 0x400 + 0x3d * 4;
   435	pub const NV_PBUS0_FRTS_INSECURE_ADDR_HI32: u32 = 0x1000 + 0x400 + 0x3e * 4;
   436	pub const NV_PBUS0_FRTS_INSECURE_CONFIG: u32 = 0x1000 + 0x400 + 0x3f * 4;
   437	
   438	/// `kfspFrtsSysmemLocationProgram_GB100`: point FSP at the sysmem FRTS buffer.
   439	/// CONFIG = MEDIA_TYPE_SYSMEM (bit 16) | SIZE_4K (15:0).
   440	pub fn program_frts_sysmem_gb100(
   441	    h: &mut impl SequencerHost,
   442	    addr: u64,
   443	    size: u64,
   444	) -> Result<(), NvStatus> {
   445	    let pages = size >> 12;
   446	    if pages == 0 || pages > 0xffff {
   447	        return Err(status::INVALID_ARGUMENT);
   448	    }
   449	    h.write32(NV_PBUS0_FRTS_INSECURE_ADDR_LO32, addr as u32)?;
   450	    h.write32(NV_PBUS0_FRTS_INSECURE_ADDR_HI32, (addr >> 32) as u32)?;
   451	    h.write32(NV_PBUS0_FRTS_INSECURE_CONFIG, (1 << 16) | pages as u32)
   452	}
   453	
   454	/// `NVDM_PAYLOAD_COT` (`#pragma pack(1)`), as `kfspPrepareBootCommands_GH100` fills it.
   455	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   456	pub struct CotPayload<'a> {
   457	    /// `pKernelFsp->cotPayloadVersion`: 2 on GB10x/GB20x, 1 on GH100.
   458	    pub version: u16,
   459	    pub gsp_fmc_sysmem_offset: u64,
   460	    pub frts_sysmem_offset: u64,
   461	    pub frts_sysmem_size: u32,
   462	    /// Offset from the end of FB.
   463	    pub frts_vidmem_offset: u64,
   464	    pub frts_vidmem_size: u32,
   465	    /// FMC image hash (48 bytes), public key and signature from the FMC bindata.
   466	    pub hash384: &'a [u8],
   467	    pub public_key: &'a [u8],
   468	    pub signature: &'a [u8],
   469	    /// `GSP_FMC_BOOT_PARAMS` bus address (`kfspGetGspBootArgs`, GSP-RM mode).
   470	    pub gsp_boot_args_sysmem_offset: u64,

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '270,545p;875,1070p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   270	    let rpc = RpcHeader::request(function, payload.len() as u32, sequence, 0);
   271	    // Stock gives every slot its own deadline; this retries the whole message, so the
   272	    // budget is per slot times the slots the message needs.
   273	    let slots = (PAYLOAD_OFF + payload.len()).div_ceil(QUEUE_ELEMENT_SIZE_MIN as usize) as u32;
   274	    let polls = polls.saturating_mul(slots.max(1));
   275	    let mut tries = 0u32;
   276	    loop {
   277	        zero_bytes_novec(&mut elem[..PAYLOAD_OFF]);
   278	        rpc.encode(&mut elem[RPC_OFF..PAYLOAD_OFF])
   279	            .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
   280	        copy_bytes_novec(&mut elem[PAYLOAD_OFF..PAYLOAD_OFF + payload.len()], payload);
   281	        match q.send(mem, elem) {
   282	            Ok(_) => break,
   283	            Err(e) if e == super::gsp_msgq::status::BUSY_RETRY && tries < polls => {
   284	                tries += 1;
   285	                host.delay_us(10);
   286	            }
   287	            Err(e) => return Err(e),
   288	        }
   289	    }
   290	    // `kgspSetCmdQueueHead_TU102(queueIdx 0, value 0)`: a doorbell, not an index.
   291	    host.write32(NV_PGSP_QUEUE_HEAD_0, 0)?;
   292	    Ok(())
   293	}
   294	
   295	/// Receives one RPC; payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`.
   296	pub fn recv_rpc_r595(
   297	    q: &mut GspRpcQueue,
   298	    mem: &mut (impl QueueMem + ?Sized),
   299	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   300	) -> Result<Option<(RpcHeader, usize)>, NvStatus> {
   301	    let Some(len) = q.receive(mem, elem)? else {
   302	        return Ok(None);
   303	    };
   304	    // Stock (`GspMsgQueueReceiveStatus`, `_kgspRpcDrainOneEvent`) validates only the element
   305	    // checksum and sequence; it never checks `header_version` or `signature` of what GSP
   306	    // sends. Neither does this: a strict decode would fail the boot on a header stock
   307	    // accepts. The length still bounds the payload.
   308	    let b = &elem[RPC_OFF..PAYLOAD_OFF];
   309	    let rd = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
   310	    let rpc = RpcHeader {
   311	        header_version: rd(0),
   312	        signature: rd(4),
   313	        length: rd(8),
   314	        function: rd(12),
   315	        rpc_result: rd(16),
   316	        rpc_result_private: rd(20),
   317	        sequence: rd(24),
   318	        cpu_rm_gfid: rd(28),
   319	    };
   320	    if (rpc.length as usize) < RPC_HEADER_BYTES {
   321	        return Err(NvStatus(0x25)); // NV_ERR_INVALID_DATA
   322	    }
   323	    Ok(Some((rpc, len.saturating_sub(PAYLOAD_OFF))))
   324	}
   325	
   326	/// `GspStatusQueueInit`: link the status queue once GSP-RM has created it, with a full
   327	/// fence before every attempt.
   328	pub fn link_status_queue_r595<H: SequencerHost>(
   329	    host: &mut H,
   330	    q: &mut GspRpcQueue,
   331	    mem: &mut (impl QueueMem + ?Sized),
   332	    layout: &SharedQueueLayout,
   333	    polls: u32,
   334	) -> Result<(), NvStatus> {
   335	    for _ in 0..polls.max(1) {
   336	        mem.fence();
   337	        if q.msgq
   338	            .rx_link(
   339	                mem,
   340	                layout.statq_offset() as usize,
   341	                layout.statq_size as u32,
   342	                QUEUE_ELEMENT_SIZE_MIN as u32,
   343	            )
   344	            .is_ok()
   345	        {
   346	            return Ok(());
   347	        }
   348	        host.delay_us(10);
   349	    }
   350	    Err(NV_ERR_TIMEOUT)
   351	}
   352	
   353	/// What [`wait_for_rm_init_done_r595`] saw before `GSP_INIT_DONE`.
   354	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   355	pub struct R595InitDone {
   356	    /// `GSP_POST_NOCAT_RECORD` events (not decoded: the 595 record layout differs from
   357	    /// `GspPostNocatRecord`).
   358	    pub nocat_records_seen: u32,
   359	    /// Other events, including `GSP_RUN_CPU_SEQUENCER`, for which 595's
   360	    /// `_kgspProcessRpcEvent` has no handler, and an `INIT_DONE` with a nonzero sequence.
   361	    pub other_events: u32,
   362	    /// `rpc_init_done_v17_00.bIsD3Hot` (stock reports it for GC6 / RTD3 exit).
   363	    pub is_d3hot: bool,
   364	    /// Last `rpc_gsp_lockdown_notice_v17_00.bLockdownEngaging` (`pKernelGsp->bInLockdown`):
   365	    /// while set, some GSP registers (interrupt status/control) are not accessible.
   366	    pub in_lockdown: bool,
   367	    /// `PFM_REQ_HNDLR_STATE_SYNC_CALLBACK` events. Stock forwards platform state (e.g.
   368	    /// SMBPBI sensor limits) to the PFM handler; that handler does not exist here.
   369	    pub pfm_state_sync_events: u32,
   370	    /// `pRpc->sequence` after the init RPCs: the sequence the next `_issueRpcAndWait`
   371	    /// (e.g. `UNLOADING_GUEST_DRIVER`) uses. 0 unless the registry needed continuations.
   372	    pub next_rpc_sequence: u32,
   373	    /// `PMU_HALTED` / `FORCED_DRIVER_SHUTDOWN` seen during the wait. Stock marks the GPU
   374	    /// for reset on these; the wait itself goes on (the caller must keep the reset
   375	    /// requirement even if the later unload halts GSP cleanly).
   376	    pub reset_required_events: u32,
   377	    /// `GSP_LOAD_EXEC_GENERIC_BOOTLOADER` / `GSP_LOAD_EXEC_HS_BINARY` requests seen (not
   378	    /// serviced), and the function of the last one.
   379	    pub load_exec_requests: u32,
   380	    pub last_load_exec: u32,
   381	}
   382	
   383	/// `kgspWaitForRmInitDone` → `rpcRecvPoll(INIT_DONE, sequence 0)`: process events until
   384	/// `GSP_INIT_DONE` with sequence 0. The two host-service boot events
   385	/// (`GSP_LOAD_EXEC_GENERIC_BOOTLOADER`, `GSP_LOAD_EXEC_HS_BINARY`) need ucode loading
   386	/// this driver does not have; they end the wait with `NOT_SUPPORTED` instead of leaving
   387	/// GSP-RM waiting on a host that will never answer.
   388	#[inline(never)]
   389	pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
   390	    host: &mut H,
   391	    q: &mut GspRpcQueue,
   392	    mem: &mut (impl QueueMem + ?Sized),
   393	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   394	    idle_polls: u32,
   395	) -> Result<R595InitDone, NvStatus> {
   396	    let mut done = R595InitDone::default();
   397	    // `rpcRecvPoll` deadline: `defaultus + defaultus / 2` (6 s with the Linux graphics
   398	    // default) of wall time; without a host clock every iteration spends one poll.
   399	    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, idle_polls);
   400	    loop {
   401	        match recv_rpc_r595(q, mem, elem)? {
   402	            Some((rpc, plen)) => {
   403	                let r = init_done_event(&mut done, rpc, plen, elem);
   404	                note_boot_event(q, rpc, plen, elem);
   405	                if let Some(r) = r {
   406	                    return r;
   407	                }
   408	            }
   409	            None => {
   410	                if deadline.expired(host) {
   411	                    break;
   412	                }
   413	                host.delay_us(10);
   414	                continue;
   415	            }
   416	        }
   417	        // An event: it spends budget too, so a GSP that only streams events times out.
   418	        if deadline.expired(host) {
   419	            break;
   420	        }
   421	    }
   422	    // Final drain: records already queued at the deadline (e.g. the vCPU was descheduled)
   423	    // are still processed, at most one queue's worth so new arrivals cannot extend it.
   424	    for _ in 0..FINAL_DRAIN_RECORDS {
   425	        match recv_rpc_r595(q, mem, elem)? {
   426	            Some((rpc, plen)) => {
   427	                let r = init_done_event(&mut done, rpc, plen, elem);
   428	                note_boot_event(q, rpc, plen, elem);
   429	                if let Some(r) = r {
   430	                    return r;
   431	                }
   432	            }
   433	            None => break,
   434	        }
   435	    }
   436	    Err(NV_ERR_TIMEOUT)
   437	}
   438	
   439	/// Layout of [`GspRpcQueue::rpc_diag`] during the R595 boot wait.
   440	pub mod diag {
   441	    /// Unserviced `GSP_LOAD_EXEC_*` requests: `count << 16 | last function & 0xffff`.
   442	    pub const LOAD_EXEC: usize = 0;
   443	    /// `OS_ERROR_LOG` events seen.
   444	    pub const OS_ERROR_COUNT: usize = 1;
   445	    /// The first one's `exceptType` and `preemptiveRemovalPreviousXid`.
   446	    pub const OS_ERROR_EXCEPT: usize = 2;
   447	    pub const OS_ERROR_PREV_XID: usize = 3;
   448	    /// The first one's `errString`, first 64 bytes (little-endian words).
   449	    pub const OS_ERROR_TEXT: usize = 4;
   450	    pub const OS_ERROR_TEXT_WORDS: usize = 16;
   451	}
   452	
   453	/// Keeps boot-time evidence in the queue's diagnostic words, where it outlives a
   454	/// timed-out wait: unserviced host-service requests, and the first `OS_ERROR_LOG`
   455	/// (`rpc_os_error_log_v17_00`: exceptType, preemptiveRemovalPreviousXid, runlistId, chid,
   456	/// errString[0x100]), which stock logs as the Xid and its text.
   457	fn note_boot_event(
   458	    q: &mut GspRpcQueue,
   459	    rpc: RpcHeader,
   460	    plen: usize,
   461	    elem: &[u8; ELEMENT_BUF_BYTES],
   462	) {
   463	    let d = &mut q.rpc_diag;
   464	    match rpc.function {
   465	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   466	            let n = ((d[diag::LOAD_EXEC] >> 16) + 1).min(0xffff);
   467	            d[diag::LOAD_EXEC] = n << 16 | (rpc.function & 0xffff);
   468	        }
   469	        event::OS_ERROR_LOG => {
   470	            d[diag::OS_ERROR_COUNT] = d[diag::OS_ERROR_COUNT].saturating_add(1);
   471	            if d[diag::OS_ERROR_COUNT] == 1 {
   472	                let p = &elem[PAYLOAD_OFF..];
   473	                let w = |o: usize| {
   474	                    if o + 4 <= plen {
   475	                        u32::from_le_bytes([p[o], p[o + 1], p[o + 2], p[o + 3]])
   476	                    } else {
   477	                        0
   478	                    }
   479	                };
   480	                d[diag::OS_ERROR_EXCEPT] = w(0);
   481	                d[diag::OS_ERROR_PREV_XID] = w(4);
   482	                for i in 0..diag::OS_ERROR_TEXT_WORDS {
   483	                    d[diag::OS_ERROR_TEXT + i] = w(16 + 4 * i);
   484	                }
   485	            }
   486	        }
   487	        _ => {}
   488	    }
   489	}
   490	
   491	/// Upper bound of the final drain: the status queue holds at most this many messages.
   492	pub(crate) const FINAL_DRAIN_RECORDS: u32 = 64;
   493	
   494	/// One event during the INIT_DONE wait; `Some` ends the wait.
   495	fn init_done_event(
   496	    done: &mut R595InitDone,
   497	    rpc: RpcHeader,
   498	    plen: usize,
   499	    elem: &[u8; ELEMENT_BUF_BYTES],
   500	) -> Option<Result<R595InitDone, NvStatus>> {
   501	    match rpc.function {
   502	        event::GSP_INIT_DONE if rpc.sequence == 0 => {
   503	            if rpc.rpc_result != 0 {
   504	                return Some(Err(NvStatus(rpc.rpc_result)));
   505	            }
   506	            // A real reply carries `rpc_init_done_v17_00`; stock reads it unchecked.
   507	            if plen < 1 {
   508	                return Some(Err(NvStatus(0x25))); // NV_ERR_INVALID_DATA
   509	            }
   510	            done.is_d3hot = elem[PAYLOAD_OFF] != 0;
   511	            return Some(Ok(*done));
   512	        }
   513	        event::GSP_LOCKDOWN_NOTICE if plen >= 1 => {
   514	            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
   515	        }
   516	        event::PFM_REQ_HNDLR_STATE_SYNC_CALLBACK => {
   517	            done.pfm_state_sync_events = done.pfm_state_sync_events.saturating_add(1);
   518	        }
   519	        // Host-service requests. Stock `_kgspProcessRpcEvent` logs a failed handler and keeps
   520	        // polling ("soldier on"); on GB202 the generic-bootloader handler itself is the
   521	        // unsupported stub. The HS-binary service (`kgspLoadAndExecuteHsBinary_GA102`) is
   522	        // not implemented here: the request is recorded (attempt-1 candidate) and the wait
   523	        // goes on, so a GSP that depends on it ends in the INIT_DONE timeout with evidence.
   524	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   525	            done.load_exec_requests = done.load_exec_requests.saturating_add(1);
   526	            done.last_load_exec = rpc.function;
   527	        }
   528	        event::GSP_POST_NOCAT_RECORD => {
   529	            done.nocat_records_seen = done.nocat_records_seen.saturating_add(1);
   530	        }
   531	        f if is_fatal_event(f) => {
   532	            done.reset_required_events = done.reset_required_events.saturating_add(1);
   533	        }
   534	        _ => done.other_events = done.other_events.saturating_add(1),
   535	    }
   536	    None
   537	}
   538	
   539	/// `NV_PFALCON_FALCON_MAILBOX0` of GSP and the LibOS "processor suspended" flag
   540	/// (`INTERRUPT_PROCESSOR_SUSPENDED_VALUE`, `kernel_gsp_tu102.c`).
   541	const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
   542	const PROCESSOR_SUSPENDED: u32 = 0x8000_0000;
   543	/// GSP `NV_PRISCV_RISCV_CPUCTL` and its `HALTED` bit (4:4, ampere `dev_riscv_pri.h`).
   544	const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
   545	const CPUCTL_HALTED: u32 = 1 << 4;
   875	        }
   876	    }
   877	    Err(NV_ERR_TIMEOUT)
   878	}
   879	
   880	/// What may happen to the boot memory after an R595 attempt.
   881	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   882	pub enum R595Teardown {
   883	    /// Nothing points the device at the buffers (no COT handed to FSP), or GSP is
   884	    /// confirmed halted by a valid `CPUCTL` read: free them.
   885	    Release,
   886	    /// The COT may have been published and the halt is unconfirmed: contain (clear bus
   887	    /// mastering, whatever its result), keep every buffer owned, latch recovery.
   888	    Park,
   889	}
   890	
   891	/// The ownership decision `boot_gsp_rm_r595` applies after an attempt. `engine_reset`
   892	/// is a confirmed engine reset (never true on Blackwell: an FSP-started GSP cannot be
   893	/// falcon-reset). A failed bus-master clear does not change the decision.
   894	pub const fn r595_teardown(cot_sent: bool, halted: bool, engine_reset: bool) -> R595Teardown {
   895	    if !cot_sent || halted || engine_reset {
   896	        R595Teardown::Release
   897	    } else {
   898	        R595Teardown::Park
   899	    }
   900	}
   901	
   902	/// The architecture-specific part of the boot around the init RPCs.
   903	pub trait R595Bootstrap<H> {
   904	    /// Up to the point where 595 queues the init RPCs: TU10x–AD10x reset into RISC-V,
   905	    /// program the LibOS mailboxes and run Booter Load; GH100+ send the FSP boot commands
   906	    /// and wait for the GSP target mask.
   907	    fn start(&mut self, host: &mut H) -> Result<(), NvStatus>;
   908	    /// After the init RPCs are queued: TU10x–AD10x program `FALCON_OS` and check the
   909	    /// RISC-V core is active; GH100+ wait for lockdown release and check FMC errors.
   910	    fn confirm_running(&mut self, host: &mut H) -> Result<(), NvStatus>;
   911	}
   912	
   913	/// Payloads of the two init RPCs (`GspSystemInfo`, packed registry table).
   914	#[derive(Clone, Copy, Debug)]
   915	pub struct R595InitRpcs<'a> {
   916	    pub system_info: &'a [u8],
   917	    pub registry: &'a [u8],
   918	}
   919	
   920	/// Steps 3–6, after [`prepare_r595_boot_memory`] and the WPR metadata are in place.
   921	#[inline(never)]
   922	#[allow(clippy::too_many_arguments)]
   923	pub fn execute_gsp_boot_r595<H: SequencerHost>(
   924	    host: &mut H,
   925	    bootstrap: &mut impl R595Bootstrap<H>,
   926	    init_rpcs: R595InitRpcs<'_>,
   927	    q: &mut GspRpcQueue,
   928	    mem: &mut (impl QueueMem + ?Sized),
   929	    layout: &SharedQueueLayout,
   930	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   931	    polls: R595Polls,
   932	) -> Result<R595InitDone, NvStatus> {
   933	    let mut step = R595Step::Start;
   934	    execute_gsp_boot_r595_traced(
   935	        host, bootstrap, init_rpcs, q, mem, layout, elem, polls, &mut step,
   936	    )
   937	}
   938	
   939	/// Where [`execute_gsp_boot_r595_traced`] was when it returned (the failing step on error).
   940	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   941	#[repr(u32)]
   942	pub enum R595Step {
   943	    #[default]
   944	    Start = 1,
   945	    SendSystemInfo = 2,
   946	    SendRegistry = 3,
   947	    ConfirmRunning = 4,
   948	    LinkStatusQueue = 5,
   949	    WaitInitDone = 6,
   950	    Done = 7,
   951	}
   952	
   953	/// [`execute_gsp_boot_r595`] that also reports the step it reached, so a failure can be
   954	/// attributed without a debugger (attempt-1 analysis).
   955	#[inline(never)]
   956	#[allow(clippy::too_many_arguments)]
   957	pub fn execute_gsp_boot_r595_traced<H: SequencerHost>(
   958	    host: &mut H,
   959	    bootstrap: &mut impl R595Bootstrap<H>,
   960	    init_rpcs: R595InitRpcs<'_>,
   961	    q: &mut GspRpcQueue,
   962	    mem: &mut (impl QueueMem + ?Sized),
   963	    layout: &SharedQueueLayout,
   964	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   965	    polls: R595Polls,
   966	    step: &mut R595Step,
   967	) -> Result<R595InitDone, NvStatus> {
   968	    *step = R595Step::Start;
   969	    bootstrap.start(host)?;
   970	    *step = R595Step::SendSystemInfo;
   971	    // `kgspSendInitRpcs`: both asynchronous, RPC sequence 0.
   972	    send_rpc_r595(
   973	        host,
   974	        q,
   975	        mem,
   976	        elem,
   977	        func::GSP_SET_SYSTEM_INFO,
   978	        init_rpcs.system_info,
   979	        0,
   980	        polls.send,
   981	    )?;
   982	    // `rpcSetRegistry_v17_00`: a table larger than one RPC goes out as
   983	    // `_issueRpcAsyncLarge` (first record + CONTINUATION_RECORDs, counted sequences).
   984	    let mut rpc_sequence = 0u32;
   985	    *step = R595Step::SendRegistry;
   986	    send_rpc_large_r595(
   987	        host,
   988	        q,
   989	        mem,
   990	        elem,
   991	        func::SET_REGISTRY,
   992	        init_rpcs.registry,
   993	        &mut rpc_sequence,
   994	        polls.send,
   995	    )?;
   996	    *step = R595Step::ConfirmRunning;
   997	    bootstrap.confirm_running(host)?;
   998	    *step = R595Step::LinkStatusQueue;
   999	    link_status_queue_r595(host, q, mem, layout, polls.link)?;
  1000	    *step = R595Step::WaitInitDone;
  1001	    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
  1002	    done.next_rpc_sequence = rpc_sequence;
  1003	    *step = R595Step::Done;
  1004	    Ok(done)
  1005	}
  1006	
  1007	/// Words of [`r595_failure_snapshot`].
  1008	pub const R595_SNAPSHOT_WORDS: usize = 25;
  1009	
  1010	/// Read-only evidence after a failed R595 boot step, in note order:
  1011	/// step, status, MAILBOX0, MAILBOX1, RISCV_CPUCTL, HWCFG2, GSP-FMC error scratch, FSP boot
  1012	/// scratch, then the queue element in `elem` (the last one sent or received): element
  1013	/// `seqNum`, `elemCount`, RPC `header_version`, `length`, `function`, `rpc_result`
  1014	/// (shared TX/RX scratch: it may be the last record sent, or one already consumed), then
  1015	/// the queue state: `last_rx_reject`, the four `MsgqEndpoint::pointers`, records received,
  1016	/// the last [`RX_HISTORY`] received RPC functions (oldest first), and the unserviced
  1017	/// host-service requests (`count << 16 | function`).
  1018	/// An unreadable register reads as 0xffff_ffff.
  1019	pub fn r595_failure_snapshot<H: SequencerHost>(
  1020	    h: &mut H,
  1021	    step: R595Step,
  1022	    status: NvStatus,
  1023	    elem: &[u8; ELEMENT_BUF_BYTES],
  1024	    q: &GspRpcQueue,
  1025	) -> [u32; R595_SNAPSHOT_WORDS] {
  1026	    use super::gsp_boot_gb20x::{NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR, NV_PGSP_FALCON_MAILBOX1};
  1027	    let mut rd = |a: u32| h.read32(a).unwrap_or(u32::MAX);
  1028	    let w = |o: usize| u32::from_le_bytes([elem[o], elem[o + 1], elem[o + 2], elem[o + 3]]);
  1029	    let ptr = q.msgq.pointers();
  1030	    // Ring slot of the i-th oldest of the last RX_HISTORY records.
  1031	    let hist = |i: usize| (q.rx_records as usize + i) % RX_HISTORY;
  1032	    [
  1033	        step as u32,
  1034	        status.0,
  1035	        rd(NV_PGSP_FALCON_MAILBOX0),
  1036	        rd(NV_PGSP_FALCON_MAILBOX1),
  1037	        rd(NV_PGSP_RISCV_CPUCTL),
  1038	        rd(super::gsp_fsp::NV_PGSP_FALCON_HWCFG2),
  1039	        rd(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR),
  1040	        rd(super::gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202),
  1041	        w(0x24),
  1042	        w(0x28),
  1043	        w(RPC_OFF),
  1044	        w(RPC_OFF + 8),
  1045	        w(RPC_OFF + 12),
  1046	        w(RPC_OFF + 16),
  1047	        q.last_rx_reject,
  1048	        ptr[0],
  1049	        ptr[1],
  1050	        ptr[2],
  1051	        ptr[3],
  1052	        q.rx_records,
  1053	        q.rx_history[hist(0)],
  1054	        q.rx_history[hist(1)],
  1055	        q.rx_history[hist(2)],
  1056	        q.rx_history[hist(3)],
  1057	        q.rpc_diag[diag::LOAD_EXEC],
  1058	    ]
  1059	}
  1060	
  1061	/// Largest RPC (header + payload) one queue message carries: `gspMsgQueueGetMaxRpcSize`
  1062	/// = `queueElementSizeMax - queueElementHdrSize`.
  1063	pub const MAX_RPC_BYTES: usize = ELEMENT_BUF_BYTES - RPC_OFF;
  1064	
  1065	/// `_issueRpcAsync` / `_issueRpcAsyncLarge`. A payload that fits one message is sent with
  1066	/// RPC sequence 0 (`rpcSendMessage(pSequence = NULL)`) and leaves `sequence` alone.
  1067	/// Otherwise the first record carries `function` and the first `MAX_RPC_BYTES - header`
  1068	/// payload bytes, then `CONTINUATION_RECORD` (71) messages carry the rest; every record
  1069	/// takes `*sequence` and increments it (`pRpc->sequence++`).
  1070	#[inline(never)]

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '65,105p;2420,2500p;2505,2905p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    65	/// run size is only an allocator choice: this keeps the ~30 MB `.fwimage` from ever needing a
    66	/// single contiguous allocation while staying far below the per-context DMA slot count.
    67	const GSP_RADIX3_CHUNK_BYTES: u64 = 0x20_0000;
    68	/// Runs of firmware data at [`GSP_RADIX3_CHUNK_BYTES`]: 80 MiB. 595.99.02's
    69	/// `gsp_ga10x.bin` carries a 72.8 MB `.fwimage` (35 runs), so the former 32 refused it.
    70	const GSP_RADIX3_MAX_CHUNKS: usize = 40;
    71	const GSP_DEFAULT_FB_SIZE: u64 = 16u64 << 30;
    72	const GSP_BOOT_POLL_ITERS: u32 = 100_000;
    73	const GSP_RPC_POLL_ITERS: u32 = 100_000;
    74	const REG_PFB_CSTATUS: u32 = 0x0010_0ce0;
    75	const MAX_GSP_SESSIONS: usize = 8;
    76	
    77	const NOTE_GSP_STAGE: u32 = 0x4753_0001;
    78	const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
    79	const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
    80	const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
    81	const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
    82	/// R595 boot-path unload: bit 0 HALTED observed, bit 1 processor suspended.
    83	const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
    84	/// Post-INIT_DONE RPCs: +0 FB MiB, +1 internal client handle, +2 failure status,
    85	/// +3 negotiated VGX version (major << 8 | minor).
    86	const NOTE_GSP_STATIC_INFO: u32 = 0x4753_0020;
    87	/// GB20x FSP start failure evidence (`Gb20xDiag`), one note per field.
    88	const NOTE_GB20X_DIAG: u32 = 0x4753_0010;
    89	
    90	static mut GSP_ABI: GspAbiVersion = DEFAULT_GSP_ABI;
    91	
    92	/// Sets the active GSP-RM wire protocol ABI (`620` -> `R620` MCTP+NVDM, `580` -> `R580` legacy).
    93	pub fn set_gsp_abi(abi: GspAbiVersion) {
    94	    unsafe {
    95	        *ptr::addr_of_mut!(GSP_ABI) = abi;
    96	    }
    97	}
    98	
    99	/// Returns the active GSP-RM wire protocol ABI (default: `GspAbiVersion::R620` = `620.70.06`).
   100	pub fn gsp_abi() -> GspAbiVersion {
   101	    unsafe { *ptr::addr_of!(GSP_ABI) }
   102	}
   103	
   104	extern "C" {
   105	    fn nv_rs_firmware_request(
  2420	    ws.r595_registry_len = gsp_registry_595::encode_stock_registry_595(
  2421	        &gsp_registry_595::NV_PARMS_595_DEFAULTS,
  2422	        &mut ws.r595_registry,
  2423	    )
  2424	    .ok_or(-22)?;
  2425	    Ok(())
  2426	}
  2427	
  2428	/// Logs a failed GB20x FSP start: stage, status, then the captured registers. A failure
  2429	/// after the secure-boot stage leaves the GPU needing a function-level reset.
  2430	#[inline(never)]
  2431	fn note_gb20x_diag(pci: *mut core::ffi::c_void, d: &nv_rs_core::gpu::gsp_boot_gb20x::Gb20xDiag) {
  2432	    let fields = [
  2433	        d.stage as u32,
  2434	        d.status,
  2435	        d.fsp_boot_scratch,
  2436	        d.fmc_error,
  2437	        d.mailbox0,
  2438	        d.mailbox1,
  2439	        d.hwcfg2,
  2440	        d.riscv_cpuctl,
  2441	    ];
  2442	    for (i, v) in fields.iter().enumerate() {
  2443	        unsafe { nv_rs_bringup_note(pci, NOTE_GB20X_DIAG + i as u32, *v) };
  2444	    }
  2445	}
  2446	
  2447	/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
  2448	/// `r595_failure_snapshot` order.
  2449	const NOTE_R595_FAILURE: u32 = 0x4753_0030;
  2450	
  2451	#[inline(never)]
  2452	fn note_r595_failure(
  2453	    pci: *mut core::ffi::c_void,
  2454	    host: &mut R595Host<'_>,
  2455	    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
  2456	    status: NvStatus,
  2457	    elem: &[u8; nv_rs_core::gpu::gsp_msgq::ELEMENT_BUF_BYTES],
  2458	    q: &GspRpcQueue,
  2459	    fsp_pkt: &[u8; nv_rs_core::gpu::gsp_fsp::FSP_PACKET_BYTES],
  2460	) {
  2461	    let words =
  2462	        nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(host, step, status, elem, q);
  2463	    for (i, v) in words.iter().enumerate() {
  2464	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
  2465	    }
  2466	    // What FSP last answered (after a successful COT exchange nothing else talks to FSP
  2467	    // before this point): NVDM type, taskId, commandNvdmType, errorCode.
  2468	    let fsp = nv_rs_core::gpu::gsp_fsp::last_response_fields(fsp_pkt);
  2469	    let base = NOTE_R595_FAILURE + words.len() as u32;
  2470	    for (i, v) in fsp.iter().enumerate() {
  2471	        unsafe { nv_rs_bringup_note(pci, base + i as u32, *v) };
  2472	    }
  2473	    // Boot-event evidence (`gsp_boot_r595::diag`): host-service requests and the first
  2474	    // OS_ERROR_LOG with its text, at notes 0x47530050..63.
  2475	    for (i, v) in q.rpc_diag.iter().enumerate() {
  2476	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_BOOT_EVENTS + i as u32, *v) };
  2477	    }
  2478	}
  2479	
  2480	const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
  2481	
  2482	/// FSP start memory (`kgspPrepareForBootstrap_GH100`): the GSP-FMC image (mapped and
  2483	/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
  2484	/// page. No sysmem FRTS: `PF_KERNEL_ONLY` disables it. The params page points pointing at the WPR meta
  2485	/// (cached sysmem → coherent target) and the LibOS init args (uncached → non-coherent),
  2486	/// as `_kgspMemdescToDmaTarget` maps them. `regkeys` is 0: no CC, no NVLink encryption.
  2487	#[inline(never)]
  2488	fn prepare_r595_fsp_dma(
  2489	    ws: &mut GspWorkspace,
  2490	    dma: &mut LinuxDma,
  2491	    fw_family: GspFirmwareChipFamily,
  2492	) -> Result<(), i32> {
  2493	    use nv_rs_core::gpu::gsp_fsp::{GspDmaTarget, GspFmcBootParams};
  2494	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2495	    let image_alloc = (fmc.image.len() as u64).next_multiple_of(0x1000);
  2496	    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
  2497	    ws.r595_fmc_params = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2498	    let img = ws.r595_fmc_image.as_ref().ok_or(-12)?;
  2499	    unsafe { dma.write_backing(&img.backing, 0, fmc.image) }.map_err(|e| e.0)?;
  2500	    dma.flush_backing(&img.backing).map_err(|e| e.0)?;
  2505	        wpr_meta_target: GspDmaTarget::CoherentSystem,
  2506	        wpr_meta_size: 256, // sizeof(GspFwWprMeta)
  2507	        wpr_meta_offset: wpr,
  2508	        libos_args_target: GspDmaTarget::NoncoherentSystem,
  2509	        libos_args_offset: libos,
  2510	    }
  2511	    .encode(&mut ws.r595_fmc_params_page);
  2512	    let params = ws.r595_fmc_params.as_ref().ok_or(-12)?;
  2513	    unsafe { dma.write_backing(&params.backing, 0, &ws.r595_fmc_params_page) }.map_err(|e| e.0)?;
  2514	    dma.flush_backing(&params.backing).map_err(|e| e.0)?;
  2515	    Ok(())
  2516	}
  2517	
  2518	/// `gsp_abi=595` boot (`nv_rs_core::gpu::gsp_boot_r595`). Refused with `-EOPNOTSUPP`
  2519	/// before any allocation while no bootstrap exists for the chip
  2520	/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
  2521	/// because R595 has no live RPC session yet (level >= 9 then reports `-EOPNOTSUPP`). If
  2522	/// the engine cannot be confirmed stopped, the buffers are kept (a device may still DMA
  2523	/// into them) and `-EIO` is returned.
  2524	#[inline(never)]
  2525	fn boot_gsp_rm_r595(
  2526	    lease: &GpuLease,
  2527	    boot_id: BootId,
  2528	    fw_family: GspFirmwareChipFamily,
  2529	    family: ArchFamily,
  2530	    loaded: &LoadedGspFirmware,
  2531	    level: u32,
  2532	) -> Result<(), i32> {
  2533	    let pci = lease.pci_token();
  2534	    let Some(class) = GspBootstrapClass::from_fw_family(fw_family) else {
  2535	        return Err(-95);
  2536	    };
  2537	    let _ = class;
  2538	    if !r595_bootstrap_available(fw_family) {
  2539	        return Err(-95);
  2540	    }
  2541	    // A previous boot left memory the device may still address: never re-enable mastering
  2542	    // or boot again until the GPU has been reset (stock marks it for recovery as well).
  2543	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  2544	    if r595_recovery_required(gpu_id) {
  2545	        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
  2546	    }
  2547	    // Every failure from here on may park the workspace and DMA context. Admit the boot
  2548	    // only if a parking slot is free, so a park never falls into the overflow path that
  2549	    // forgets its owner (Codex K3). The boot claim keeps it free until the boot returns.
  2550	    if !r595_park_slot_free() {
  2551	        return Err(-16);
  2552	    }
  2553	    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
  2554	    // anything is booted (the boot claim keeps it free until install).
  2555	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
  2556	        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
  2557	        if !pool.sessions.iter().any(|s| !s.active) {
  2558	            return Err(-12);
  2559	        }
  2560	    }
  2561	    let layout = SharedQueueLayout::silicon_default();
  2562	    let mut ws = HeapWorkspace::allocate()?;
  2563	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2564	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2565	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2566	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2567	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2568	    if let Err(e) = prepared {
  2569	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2570	        return Err(e);
  2571	    }
  2572	
  2573	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2574	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2575	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2576	    // (stock marks it so), so the latch is set even though nothing was published.
  2577	    let admitted = (|| {
  2578	        let mut guard = unsafe { lease.lock_register_io() }?;
  2579	        let mut probe = R595Host {
  2580	            regs: &mut guard,
  2581	            reg_save_area: [0; 8],
  2582	        };
  2583	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2584	            &mut probe,
  2585	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2586	        )
  2587	        .map_err(|e| {
  2588	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2589	                r595_latch_recovery(gpu_id);
  2590	            }
  2591	            status_errno(e)
  2592	        })
  2593	    })();
  2594	    if let Err(e) = admitted {
  2595	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2596	        return Err(e);
  2597	    }
  2598	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2599	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2600	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2601	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2602	        return Err(-5);
  2603	    }
  2604	    let mut touched = false;
  2605	    let mut cot_sent = false;
  2606	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2607	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  2608	    let mut halted = false;
  2609	    let mut clock_boost = false;
  2610	    let res = (|| {
  2611	        let mut guard = unsafe { lease.lock_register_io() }?;
  2612	        {
  2613	            let mut probe = R595Host {
  2614	                regs: &mut guard,
  2615	                reg_save_area: [0; 8],
  2616	            };
  2617	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  2618	            let st = ws.as_mut();
  2619	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  2620	                &mut probe,
  2621	                &mut st.r595_fsp_pkt,
  2622	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2623	            );
  2624	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  2625	                clock_boost as u8;
  2626	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  2627	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  2628	                .map_err(status_errno)?;
  2629	        }
  2630	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  2631	            // An unreadable FB-size register must not size the WPR heap.
  2632	            match guard.read(a) {
  2633	                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
  2634	                _ => Err(NvStatus(0x40)),
  2635	            }
  2636	        })
  2637	        .map_err(status_errno)?;
  2638	        let state = ws.as_mut();
  2639	        let payload = payload_boot_dma(state)?;
  2640	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  2641	        let cfg = GspBootConfig {
  2642	            boot_id,
  2643	            fb_size,
  2644	            wpr_meta_dma: wpr.mapping.address,
  2645	            radix3_elf_dma: payload.0,
  2646	            bootloader_dma: payload.3 .0,
  2647	            bootloader_size: payload.3 .1,
  2648	            signature_dma: payload.1,
  2649	            crash_report_dma: payload.2,
  2650	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
  2651	            ring_pages: GSP_RING_PAGES,
  2652	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  2653	            confidential_compute: false,
  2654	        };
  2655	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  2656	            .map_err(status_errno)?;
  2657	        state
  2658	            .wpr_meta
  2659	            .write_le_bytes(&mut state.wpr_bytes)
  2660	            .ok_or(-22)?;
  2661	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  2662	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  2663	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  2664	        let mut mem = DmaQueueMem {
  2665	            dma: &mut dma,
  2666	            buf: state.r595_queue.as_ref(),
  2667	            pages: &state.r595_queue_pages,
  2668	            len: layout.total_bytes() as usize,
  2669	        };
  2670	        let mut host = R595Host {
  2671	            regs: &mut guard,
  2672	            reg_save_area: [0; 8],
  2673	        };
  2674	        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
  2675	            system_info: &state.r595_sysinfo,
  2676	            registry: &state.r595_registry[..state.r595_registry_len],
  2677	        };
  2678	        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
  2679	            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
  2680	            fmc_hash384: fmc.hash384,
  2681	            fmc_signature: fmc.signature,
  2682	            fmc_public_key: fmc.public_key,
  2683	            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
  2684	            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
  2685	            app_version: 0,
  2686	            clock_boost_supported: clock_boost,
  2687	            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
  2688	        };
  2689	        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
  2690	            inp,
  2691	            pkt: &mut state.r595_fsp_pkt,
  2692	            cot: &mut state.r595_cot,
  2693	            touched: false,
  2694	            diag: Default::default(),
  2695	            cot_sent: false,
  2696	        };
  2697	        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
  2698	        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
  2699	            &mut host,
  2700	            &mut bootstrap,
  2701	            rpcs,
  2702	            &mut state.r595_q,
  2703	            &mut mem,
  2704	            &layout,
  2705	            &mut state.r595_elem,
  2706	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  2707	            &mut step,
  2708	        );
  2709	        if let Err(e) = ran {
  2710	            // Which step failed, its raw status, the GSP/FSP registers and the queue element
  2711	            // in hand (attempt-1 analysis: a post-COT failure left no other evidence).
  2712	            note_r595_failure(
  2713	                pci,
  2714	                &mut host,
  2715	                step,
  2716	                e,
  2717	                &state.r595_elem,
  2718	                &state.r595_q,
  2719	                &*bootstrap.pkt,
  2720	            );
  2721	        }
  2722	        touched = bootstrap.touched;
  2723	        cot_sent = bootstrap.cot_sent;
  2724	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  2725	            note_gb20x_diag(pci, &bootstrap.diag);
  2726	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  2727	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  2728	                r595_latch_recovery(gpu_id);
  2729	            }
  2730	        }
  2731	        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
  2732	            r595_latch_recovery(gpu_id);
  2733	        }
  2734	        let done = ran.map_err(status_errno)?;
  2735	        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
  2736	        if done.reset_required_events != 0 {
  2737	            r595_latch_recovery(gpu_id);
  2738	        }
  2739	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  2740	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  2741	        // rest, as stock does; the unload below runs either way.
  2742	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  2743	            sequence: done.next_rpc_sequence,
  2744	            fatal: false,
  2745	        };
  2746	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  2747	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  2748	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  2749	            &mut host,
  2750	            &mut state.r595_q,
  2751	            &mut mem,
  2752	            &mut state.r595_elem,
  2753	            &mut rpc,
  2754	            &mut state.r595_guest_info,
  2755	            send,
  2756	            reply,
  2757	        )
  2758	        .and_then(|(major, minor)| {
  2759	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  2760	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  2761	                &mut host,
  2762	                &mut state.r595_q,
  2763	                &mut mem,
  2764	                &mut state.r595_elem,
  2765	                &mut rpc,
  2766	                send,
  2767	                reply,
  2768	                &mut state.r595_static_info,
  2769	            )
  2770	        });
  2771	        let info = &state.r595_static_info;
  2772	        match &post_init {
  2773	            Ok(()) => unsafe {
  2774	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  2775	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  2776	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  2777	            },
  2778	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  2779	        }
  2780	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  2781	            keep = Some(rpc);
  2782	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  2783	            return Ok(());
  2784	        }
  2785	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  2786	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  2787	        // awaited. A clean halt lets the buffers go back.
  2788	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  2789	            &mut host,
  2790	            &mut state.r595_q,
  2791	            &mut mem,
  2792	            &mut state.r595_elem,
  2793	            &mut rpc,
  2794	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  2795	        );
  2796	        halted = unloaded.halted;
  2797	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  2798	        // halt still lets the buffers go, but the reset requirement must outlive them.
  2799	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  2800	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  2801	            r595_latch_recovery(gpu_id);
  2802	        }
  2803	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  2804	        // the suspend / HALTED observations (bit 1 / bit 0).
  2805	        unsafe {
  2806	            nv_rs_bringup_note(
  2807	                pci,
  2808	                NOTE_GSP_UNLOAD,
  2809	                match unloaded.status {
  2810	                    Ok(()) => 0,
  2811	                    Err(s) => 0x8000_0000 | s.0,
  2812	                },
  2813	            );
  2814	            nv_rs_bringup_note(
  2815	                pci,
  2816	                NOTE_GSP_UNLOAD_STATE,
  2817	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  2818	            );
  2819	        }
  2820	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  2821	        // follows does not replace it.
  2822	        post_init.map_err(status_errno)?;
  2823	        unloaded.status.map_err(status_errno)?;
  2824	        unsafe {
  2825	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  2826	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  2827	        }
  2828	        Ok(())
  2829	    })();
  2830	
  2831	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  2832	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  2833	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  2834	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  2835	    if let (Some(rpc), Ok(())) = (keep, &res) {
  2836	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  2837	        return Ok(());
  2838	    }
  2839	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  2840	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  2841	    // stock attempts it and only logs a failure.
  2842	    if clock_boost {
  2843	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  2844	            let mut host = R595Host {
  2845	                regs: &mut guard,
  2846	                reg_save_area: [0; 8],
  2847	            };
  2848	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  2849	                &mut host,
  2850	                &mut ws.as_mut().r595_fsp_pkt,
  2851	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2852	            )
  2853	            .is_err()
  2854	            {
  2855	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  2856	            }
  2857	        }
  2858	    }
  2859	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  2860	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  2861	    let _ = touched;
  2862	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  2863	        cot_sent,
  2864	        halted,
  2865	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  2866	        cot_sent && !halted && stop_gsp_engine(lease, family),
  2867	    );
  2868	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  2869	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  2870	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  2871	        if !retire_r595(gpu_id, pci, ws, dma) {
  2872	            return Err(res.err().unwrap_or(-5));
  2873	        }
  2874	    } else {
  2875	        // The COT may have been published and the halt is unconfirmed: contain (no new
  2876	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  2877	        // BME clear is noted; the memory stays owned either way.
  2878	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2879	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2880	        }
  2881	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  2882	        park_r595(gpu_id, ws, dma, true);
  2883	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  2884	        return Err(res.err().unwrap_or(-5));
  2885	    }
  2886	    match res {
  2887	        // Without a live R595 session the boot was torn down again.
  2888	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  2889	        other => other,
  2890	    }
  2891	}
  2892	
  2893	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  2894	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
  2895	/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
  2896	/// at boot entry under the R595 boot claim.
  2897	#[inline(never)]
  2898	fn install_r595_session(
  2899	    gpu_id: u32,
  2900	    pci: *mut c_void,
  2901	    family: ArchFamily,
  2902	    ws: HeapWorkspace,
  2903	    dma: LinuxDma,
  2904	    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
  2905	    clock_boost: bool,

exec
/bin/bash -lc 'S=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; nl -ba "$S/src/kernel/gpu/gsp/kernel_gsp.c" | sed -n '"'4791,5060p'; nl -ba \""'$S/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c" | sed -n '"'455,575p'; nl -ba \""'$S/arch/nvalloc/common/inc/fsp/nvdm_payload_cmd_response.h" | tail -23; nl -ba "$S/generated/g_rpc-structures.h" | sed -n '"'1620,1632p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  4791	kgspInitRm_IMPL
  4792	(
  4793	    OBJGPU       *pGpu,
  4794	    KernelGsp    *pKernelGsp,
  4795	    GSP_FIRMWARE *pGspFw
  4796	)
  4797	{
  4798	    NV_STATUS  status = NV_OK;
  4799	    OBJTMR    *pTmr = GPU_GET_TIMER(pGpu);
  4800	    GPU_MASK   gpusLockedMask = 0;
  4801	    KernelFsp *pKernelFsp = GPU_GET_KERNEL_FSP(pGpu);
  4802	
  4803	    if (!IS_GSP_CLIENT(pGpu))
  4804	        return NV_OK;
  4805	
  4806	    if ((pGspFw == NULL) || (pGspFw->pBuf == NULL) || (pGspFw->size == 0))
  4807	    {
  4808	        NV_PRINTF(LEVEL_ERROR, "need firmware to initialize GSP\n");
  4809	        return NV_ERR_INVALID_ARGUMENT;
  4810	    }
  4811	
  4812	    pKernelGsp->bInInit = NV_TRUE;
  4813	
  4814	    // Need to hold the GPU instance lock in order to write to the RPC queue
  4815	    NV_ASSERT_OK_OR_GOTO(status,
  4816	        rmGpuGroupLockAcquire(pGpu->gpuInstance, GPU_LOCK_GRP_SUBDEVICE,
  4817	                              GPUS_LOCK_FLAGS_NONE, RM_LOCK_MODULES_INIT, &gpusLockedMask),
  4818	        done);
  4819	
  4820	    /*
  4821	     * For GSP-RM boot, we must trigger FRTS (if it exists for the chip)
  4822	     * before loading GSP-RM so that FRTS data and GSP-RM code/data/heap can coexist
  4823	     * in WPR2. FRTS is triggered by running a VBIOS-provided ucode called FWSEC.
  4824	     *
  4825	     * Here, we extract a VBIOS image from ROM, and parse it for FWSEC.
  4826	     */
  4827	    if (pKernelGsp->pFwsecUcode == NULL)
  4828	    {
  4829	        KernelGspVbiosImg *pVbiosImg = NULL;
  4830	
  4831	        // Start VBIOS version string as "unknown"
  4832	        portStringCopy(pKernelGsp->vbiosVersionStr, sizeof(pKernelGsp->vbiosVersionStr), "unknown", sizeof("unknown"));
  4833	
  4834	        // Try and extract a VBIOS image.
  4835	        status = kgspExtractVbiosFromRom_HAL(pGpu, pKernelGsp, &pVbiosImg);
  4836	
  4837	        if (status == NV_OK)
  4838	        {
  4839	            NvU64 vbiosVersionCombined = 0;
  4840	
  4841	            // Got a VBIOS image, now parse it for FWSEC.
  4842	            status = kgspParseFwsecUcodeFromVbiosImg(pGpu, pKernelGsp, pVbiosImg,
  4843	                                                     &pKernelGsp->pFwsecUcode, &vbiosVersionCombined);
  4844	            kgspFreeVbiosImg(pVbiosImg);
  4845	
  4846	            if (vbiosVersionCombined > 0)
  4847	            {
  4848	                _kgspVbiosVersionToStr(vbiosVersionCombined, pKernelGsp->vbiosVersionStr, sizeof(pKernelGsp->vbiosVersionStr));
  4849	            }
  4850	
  4851	            if (status != NV_OK)
  4852	            {
  4853	                NV_PRINTF(LEVEL_ERROR, "failed to parse FWSEC ucode from VBIOS image (VBIOS version %s): 0x%x\n",
  4854	                          pKernelGsp->vbiosVersionStr, status);
  4855	                goto done;
  4856	            }
  4857	
  4858	            NV_PRINTF(LEVEL_INFO, "parsed VBIOS version %s\n", pKernelGsp->vbiosVersionStr);
  4859	        }
  4860	        else if (status == NV_ERR_NOT_SUPPORTED)
  4861	        {
  4862	            // Extracting VBIOS image from ROM is not supported.
  4863	            status = NV_OK;
  4864	        }
  4865	        else
  4866	        {
  4867	            NV_PRINTF(LEVEL_ERROR, "failed to extract VBIOS image from ROM: 0x%x\n",
  4868	                        status);
  4869	            goto done;
  4870	        }
  4871	
  4872	    }
  4873	
  4874	    /*
  4875	     * We use a set of Booter ucodes to boot GSP-RM as well as manage its lifecycle.
  4876	     *
  4877	     * Booter Load loads, verifies, and boots GSP-RM in WPR2.
  4878	     * Booter Unload tears down WPR2 for driver unload.
  4879	     *
  4880	     * Here we prepare the Booter ucode images in SYSMEM so they may be loaded onto
  4881	     * SEC2 (Load / Unload) and NVDEC0 (Unload).
  4882	     */
  4883	    if (pKernelGsp->bPartitionedFmc)
  4884	    {
  4885	        //
  4886	        // The secure boot ucode is included in the partitioned FMC, no need for
  4887	        // separate Booter ucodes.
  4888	        //
  4889	    }
  4890	    else
  4891	    {
  4892	        if (pKernelGsp->pBooterLoadUcode == NULL)
  4893	        {
  4894	            status = kgspAllocateBooterLoadUcodeImage(pGpu, pKernelGsp,
  4895	                                                      &pKernelGsp->pBooterLoadUcode);
  4896	            if (status != NV_OK)
  4897	            {
  4898	                NV_PRINTF(LEVEL_ERROR, "failed to allocate Booter Load ucode: 0x%x\n", status);
  4899	                goto done;
  4900	            }
  4901	        }
  4902	
  4903	        if (pKernelGsp->pBooterUnloadUcode == NULL)
  4904	        {
  4905	            status = kgspAllocateBooterUnloadUcodeImage(pGpu, pKernelGsp,
  4906	                                                        &pKernelGsp->pBooterUnloadUcode);
  4907	            if (status != NV_OK)
  4908	            {
  4909	                NV_PRINTF(LEVEL_ERROR, "failed to allocate Booter Unload ucode: 0x%x\n", status);
  4910	                goto done;
  4911	            }
  4912	        }
  4913	    }
  4914	
  4915	    // Prepare boot binary image.
  4916	    status = kgspPrepareBootBinaryImage(pGpu, pKernelGsp);
  4917	    if (status != NV_OK)
  4918	    {
  4919	        NV_PRINTF(LEVEL_ERROR, "Error preparing boot binary image\n");
  4920	        goto done;
  4921	    }
  4922	
  4923	    // Prepare GSP-RM image.
  4924	    status = _kgspPrepareGspRmBinaryImage(pGpu, pKernelGsp, pGspFw);
  4925	    if (status != NV_OK)
  4926	    {
  4927	        NV_PRINTF(LEVEL_ERROR, "Error preparing GSP-RM image\n");
  4928	        goto done;
  4929	    }
  4930	
  4931	    // Init logging memory used by GSP
  4932	    status = _kgspInitLibosLoggingStructures(pGpu, pKernelGsp);
  4933	    if (status != NV_OK)
  4934	    {
  4935	        NV_PRINTF(LEVEL_ERROR, "init libos logging structures failed: 0x%x\n", status);
  4936	        goto done;
  4937	    }
  4938	
  4939	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, _kgspInitLibosLogDecoder(pGpu, pKernelGsp, pGspFw), done);
  4940	
  4941	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, nvlogRegisterFlushCb(kgspNvlogFlushCb, pKernelGsp), done);
  4942	
  4943	    // Reset thread state timeout and wait for GFW_BOOT OK status
  4944	    threadStateResetTimeout(pGpu);
  4945	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, kgspWaitForGfwBootOk_HAL(pGpu, pKernelGsp), done);
  4946	
  4947	    //
  4948	    // Set the GPU time to the wall-clock time after GFW boot is complete
  4949	    // (to avoid PLM collisions) but before loading GSP-RM ucode (which
  4950	    // consumes the updated GPU time).
  4951	    //
  4952	    tmrSetCurrentTime_HAL(pGpu, pTmr);
  4953	
  4954	    libosLogUpdateTimerDelta(&pKernelGsp->logDecode, pTmr->sysTimerOffsetNs);
  4955	
  4956	    // Check if FSP has clock boost capability
  4957	    if (pKernelFsp != NULL)
  4958	    {
  4959	        kfspCheckForClockBoostCapability_HAL(pGpu, pKernelFsp);
  4960	    }
  4961	
  4962	    // Allocate rm dump buffer
  4963	    NV_CHECK_OK(status, LEVEL_ERROR, kgspAllocRmStateMonitorBuffer(pGpu, pKernelGsp));
  4964	
  4965	    // Initialize libos init args list
  4966	    kgspSetupLibosInitArgs(pGpu, pKernelGsp);
  4967	
  4968	    // Fill in the GSP-RM message queue init parameters
  4969	    kgspPopulateGspRmInitArgs(pGpu, pKernelGsp, NULL);
  4970	
  4971	    // The init calls are to be send right after gsp boots, which may not have rmapi lock due to
  4972	    // parallel GSP bootstrapping. The data of the init calls require global data structure
  4973	    // so the preparation of the data is done here while still having rmapi lock
  4974	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, _kgspPrepareRegistry(pGpu, pKernelGsp), done);
  4975	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, _kgspPrepareSystemInfo(pGpu, pKernelGsp), done);
  4976	
  4977	    //
  4978	    // Bring up ucode with RM offload task.
  4979	    // If an ECC error occurs which results in the failure of the bootstrap, try again.
  4980	    // Subsequent attempts will shift the GSP region in an attempt to avoid the
  4981	    // unstable memory.
  4982	    //
  4983	    NvU32 maxGspBootAttempts;
  4984	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_BOOT_RETRY_ATTEMPTS, &maxGspBootAttempts) != NV_OK)
  4985	    {
  4986	        maxGspBootAttempts = NV_REG_STR_RM_GSP_BOOT_RETRY_ATTEMPTS_DEFAULT;
  4987	
  4988	    }
  4989	
  4990	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_BOOT_INITIAL_SHIFT, &pKernelGsp->bootAttempts) != NV_OK)
  4991	    {
  4992	        pKernelGsp->bootAttempts = NV_REG_STR_RM_GSP_BOOT_INITIAL_SHIFT_DEFAULT;
  4993	    }
  4994	    else if (pKernelGsp->bootAttempts >= maxGspBootAttempts)
  4995	    {
  4996	        NV_PRINTF(LEVEL_ERROR, "Initial shift, %u, is larger than max allowed [0, %u]. Modulo applied\n",
  4997	                  pKernelGsp->bootAttempts, maxGspBootAttempts - 1);
  4998	        pKernelGsp->bootAttempts = pKernelGsp->bootAttempts % maxGspBootAttempts;
  4999	    }
  5000	
  5001	    NvBool bRetry = NV_FALSE;
  5002	    do
  5003	    {
  5004	        // Reset the thread state timeout after failed attempts to prevent premature timeouts.
  5005	        if (status != NV_OK)
  5006	            threadStateResetTimeout(pGpu);
  5007	
  5008	        if (pKernelGsp->bootAttempts > 0)
  5009	        {
  5010	            NV_PRINTF(LEVEL_WARNING, "GSP-RM boot attempt #%u of %u\n", pKernelGsp->bootAttempts, maxGspBootAttempts);
  5011	        }
  5012	
  5013	        //
  5014	        // _kgspBootGspRm() will set bRetry to NV_TRUE if an unhandled error
  5015	        // results in a failed GSP boot attempt and we are permitted to retry.
  5016	        // Depending on where and when the error occurred, subsequent boot
  5017	        // attempts may fail.
  5018	        //
  5019	        status = _kgspBootGspRm(pGpu, pKernelGsp, pGspFw, &gpusLockedMask, &bRetry);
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
   455	
   456	    return NV_OK;
   457	}
   458	
   459	/*!
   460	 * @brief Process NVDM payload
   461	 *
   462	 * @param[in] pGpu       OBJGPU pointer
   463	 * @param[in] pKernelFsp KernelFsp pointer
   464	 * @param[in] pBuffer    Buffer containing packet data
   465	 * @param[in] Size       Buffer size
   466	 *
   467	 * @return NV_OK or NV_ERR_NOT_SUPPORTED
   468	 */
   469	NV_STATUS
   470	kfspProcessNvdmMessage_GH100
   471	(
   472	    OBJGPU    *pGpu,
   473	    KernelFsp *pKernelFsp,
   474	    NvU8      *pBuffer,
   475	    NvU32      size
   476	)
   477	{
   478	    NvU8 nvdmType;
   479	    NV_STATUS status = NV_OK;
   480	
   481	    nvdmType = pBuffer[0];
   482	
   483	    switch (nvdmType)
   484	    {
   485	        case NVDM_TYPE_FSP_RESPONSE:
   486	        case NVDM_TYPE_SMBPBI:
   487	            status = kfspProcessCommandResponse_HAL(pGpu, pKernelFsp, pBuffer, size);
   488	            break;
   489	        default:
   490	            NV_PRINTF(LEVEL_ERROR, "Unknown or unsupported NVDM type received: 0x%0x\n",
   491	                      nvdmType);
   492	            status = NV_ERR_NOT_SUPPORTED;
   493	            break;
   494	    }
   495	
   496	    return status;
   497	}
   498	
   499	/*!
   500	 * @brief Process FSP command response
   501	 *
   502	 * @param[in] pGpu       OBJGPU pointer
   503	 * @param[in] pKernelFsp KernelFsp pointer
   504	 * @param[in] pBuffer    Buffer containing packet data
   505	 * @param[in] Size       Buffer size
   506	 *
   507	 * @return NV_OK or NV_ERR_INVALID_DATA
   508	 */
   509	NV_STATUS
   510	kfspProcessCommandResponse_GH100
   511	(
   512	    OBJGPU    *pGpu,
   513	    KernelFsp *pKernelFsp,
   514	    NvU8      *pBuffer,
   515	    NvU32      size
   516	)
   517	{
   518	    NVDM_PAYLOAD_COMMAND_RESPONSE *pCmdResponse;
   519	    NvU32 headerSize = sizeof(NvU8); // NVDM type
   520	    NV_STATUS status = NV_OK;
   521	
   522	    if (size < (headerSize + sizeof(NVDM_PAYLOAD_COMMAND_RESPONSE)))
   523	    {
   524	        NV_PRINTF(LEVEL_ERROR, "Expected FSP command response, but packet is not big enough for payload. Size: 0x%0x\n", size);
   525	        return NV_ERR_INVALID_DATA;
   526	    }
   527	
   528	    pCmdResponse = (NVDM_PAYLOAD_COMMAND_RESPONSE *)&(pBuffer[1]);
   529	    NV_PRINTF(LEVEL_INFO, "Received FSP command response. Task ID: 0x%0x Command type: 0x%0x Error code: 0x%0x\n",
   530	              pCmdResponse->taskId, pCmdResponse->commandNvdmType, pCmdResponse->errorCode);
   531	
   532	    status = kfspErrorCode2NvStatusMap_HAL(pGpu, pKernelFsp, pCmdResponse->errorCode);
   533	    if (status == NV_OK)
   534	    {
   535	        NV_PRINTF(LEVEL_INFO, "Last command was processed by FSP successfully!\n");
   536	    }
   537	    else if (status != NV_ERR_OBJECT_NOT_FOUND && status != NV_ERR_INVALID_ARGUMENT)
   538	    {
   539	        NV_PRINTF(LEVEL_ERROR, "FSP response reported error. Task ID: 0x%0x Command type: 0x%0x Error code: 0x%0x\n",
   540	                pCmdResponse->taskId, pCmdResponse->commandNvdmType, pCmdResponse->errorCode);
   541	        kfspDumpDebugState_HAL(pGpu, pKernelFsp);
   542	    }
   543	
   544	    return status;
   545	}
   546	
   547	/*!
   548	 * @brief Configure EMEMC for RM's queue in FSP EMEM
   549	 *
   550	 * @param[in] pGpu       OBJGPU pointer
   551	 * @param[in] pKernelFsp KernelFsp pointer
   552	 * @param[in] offset     Offset to write to EMEMC in DWORDS
   553	 * @param[in] bAincw     Flag to set auto-increment on writes
   554	 * @param[in] bAincr     Flag to set auto-increment on reads
   555	 *
   556	 * @return NV_OK
   557	 */
   558	static NV_STATUS
   559	_kfspConfigEmemc_GH100
   560	(
   561	    OBJGPU    *pGpu,
   562	    KernelFsp *pKernelFsp,
   563	    NvU32      offset,
   564	    NvBool     bAincw,
   565	    NvBool     bAincr
   566	)
   567	{
   568	    NvU32 offsetBlks;
   569	    NvU32 offsetDwords;
   570	    NvU32 reg32 = 0;
   571	
   572	    //
   573	    // EMEMC offset is encoded in terms of blocks and DWORD offset
   574	    // within a block, so calculate each.
   575	    //
    22	 */
    23	
    24	/*
    25	 * @file  nvdm_payload_cmd_response.h
    26	 * @brief Header file containing the definition for the
    27	 *        NVDM_PAYLOAD_COMMAND_RESPONSE structure, which
    28	 *        is required for SMBPBI-specific payloads and needs
    29	 *        to be visible by bothe the PMU and the driver sides.
    30	 */
    31	
    32	#ifndef _NVDM_PAYLOAD_CMD_RESPONSE_H
    33	#define _NVDM_PAYLOAD_CMD_RESPONSE_H
    34	
    35	#pragma pack(1)
    36	typedef struct
    37	{
    38	    NvU32 taskId;
    39	    NvU32 commandNvdmType;
    40	    NvU32 errorCode;
    41	} NVDM_PAYLOAD_COMMAND_RESPONSE;
    42	#pragma pack()
    43	
    44	#endif // _NVDM_PAYLOAD_CMD_RESPONSE_H
  1620	typedef rpc_rc_triggered_v17_02 rpc_rc_triggered_v;
  1621	
  1622	typedef struct rpc_os_error_log_v17_00
  1623	{
  1624	    NvU32      exceptType;
  1625	    NvU32      preemptiveRemovalPreviousXid;
  1626	    NvU32      runlistId;
  1627	    NvU32      chid;
  1628	    char       errString[0x100];
  1629	} rpc_os_error_log_v17_00;
  1630	
  1631	typedef rpc_os_error_log_v17_00 rpc_os_error_log_v;
  1632	

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2450,2483p;2645,2840p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2450	
  2451	#[inline(never)]
  2452	fn note_r595_failure(
  2453	    pci: *mut core::ffi::c_void,
  2454	    host: &mut R595Host<'_>,
  2455	    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
  2456	    status: NvStatus,
  2457	    elem: &[u8; nv_rs_core::gpu::gsp_msgq::ELEMENT_BUF_BYTES],
  2458	    q: &GspRpcQueue,
  2459	    fsp_pkt: &[u8; nv_rs_core::gpu::gsp_fsp::FSP_PACKET_BYTES],
  2460	) {
  2461	    let words =
  2462	        nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(host, step, status, elem, q);
  2463	    for (i, v) in words.iter().enumerate() {
  2464	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
  2465	    }
  2466	    // What FSP last answered (after a successful COT exchange nothing else talks to FSP
  2467	    // before this point): NVDM type, taskId, commandNvdmType, errorCode.
  2468	    let fsp = nv_rs_core::gpu::gsp_fsp::last_response_fields(fsp_pkt);
  2469	    let base = NOTE_R595_FAILURE + words.len() as u32;
  2470	    for (i, v) in fsp.iter().enumerate() {
  2471	        unsafe { nv_rs_bringup_note(pci, base + i as u32, *v) };
  2472	    }
  2473	    // Boot-event evidence (`gsp_boot_r595::diag`): host-service requests and the first
  2474	    // OS_ERROR_LOG with its text, at notes 0x47530050..63.
  2475	    for (i, v) in q.rpc_diag.iter().enumerate() {
  2476	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_BOOT_EVENTS + i as u32, *v) };
  2477	    }
  2478	}
  2479	
  2480	const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
  2481	
  2482	/// FSP start memory (`kgspPrepareForBootstrap_GH100`): the GSP-FMC image (mapped and
  2483	/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
  2645	            radix3_elf_dma: payload.0,
  2646	            bootloader_dma: payload.3 .0,
  2647	            bootloader_size: payload.3 .1,
  2648	            signature_dma: payload.1,
  2649	            crash_report_dma: payload.2,
  2650	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
  2651	            ring_pages: GSP_RING_PAGES,
  2652	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  2653	            confidential_compute: false,
  2654	        };
  2655	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  2656	            .map_err(status_errno)?;
  2657	        state
  2658	            .wpr_meta
  2659	            .write_le_bytes(&mut state.wpr_bytes)
  2660	            .ok_or(-22)?;
  2661	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  2662	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  2663	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  2664	        let mut mem = DmaQueueMem {
  2665	            dma: &mut dma,
  2666	            buf: state.r595_queue.as_ref(),
  2667	            pages: &state.r595_queue_pages,
  2668	            len: layout.total_bytes() as usize,
  2669	        };
  2670	        let mut host = R595Host {
  2671	            regs: &mut guard,
  2672	            reg_save_area: [0; 8],
  2673	        };
  2674	        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
  2675	            system_info: &state.r595_sysinfo,
  2676	            registry: &state.r595_registry[..state.r595_registry_len],
  2677	        };
  2678	        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
  2679	            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
  2680	            fmc_hash384: fmc.hash384,
  2681	            fmc_signature: fmc.signature,
  2682	            fmc_public_key: fmc.public_key,
  2683	            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
  2684	            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
  2685	            app_version: 0,
  2686	            clock_boost_supported: clock_boost,
  2687	            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
  2688	        };
  2689	        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
  2690	            inp,
  2691	            pkt: &mut state.r595_fsp_pkt,
  2692	            cot: &mut state.r595_cot,
  2693	            touched: false,
  2694	            diag: Default::default(),
  2695	            cot_sent: false,
  2696	        };
  2697	        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
  2698	        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
  2699	            &mut host,
  2700	            &mut bootstrap,
  2701	            rpcs,
  2702	            &mut state.r595_q,
  2703	            &mut mem,
  2704	            &layout,
  2705	            &mut state.r595_elem,
  2706	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  2707	            &mut step,
  2708	        );
  2709	        if let Err(e) = ran {
  2710	            // Which step failed, its raw status, the GSP/FSP registers and the queue element
  2711	            // in hand (attempt-1 analysis: a post-COT failure left no other evidence).
  2712	            note_r595_failure(
  2713	                pci,
  2714	                &mut host,
  2715	                step,
  2716	                e,
  2717	                &state.r595_elem,
  2718	                &state.r595_q,
  2719	                &*bootstrap.pkt,
  2720	            );
  2721	        }
  2722	        touched = bootstrap.touched;
  2723	        cot_sent = bootstrap.cot_sent;
  2724	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  2725	            note_gb20x_diag(pci, &bootstrap.diag);
  2726	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  2727	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  2728	                r595_latch_recovery(gpu_id);
  2729	            }
  2730	        }
  2731	        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
  2732	            r595_latch_recovery(gpu_id);
  2733	        }
  2734	        let done = ran.map_err(status_errno)?;
  2735	        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
  2736	        if done.reset_required_events != 0 {
  2737	            r595_latch_recovery(gpu_id);
  2738	        }
  2739	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  2740	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  2741	        // rest, as stock does; the unload below runs either way.
  2742	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  2743	            sequence: done.next_rpc_sequence,
  2744	            fatal: false,
  2745	        };
  2746	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  2747	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  2748	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  2749	            &mut host,
  2750	            &mut state.r595_q,
  2751	            &mut mem,
  2752	            &mut state.r595_elem,
  2753	            &mut rpc,
  2754	            &mut state.r595_guest_info,
  2755	            send,
  2756	            reply,
  2757	        )
  2758	        .and_then(|(major, minor)| {
  2759	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  2760	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  2761	                &mut host,
  2762	                &mut state.r595_q,
  2763	                &mut mem,
  2764	                &mut state.r595_elem,
  2765	                &mut rpc,
  2766	                send,
  2767	                reply,
  2768	                &mut state.r595_static_info,
  2769	            )
  2770	        });
  2771	        let info = &state.r595_static_info;
  2772	        match &post_init {
  2773	            Ok(()) => unsafe {
  2774	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  2775	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  2776	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  2777	            },
  2778	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  2779	        }
  2780	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  2781	            keep = Some(rpc);
  2782	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  2783	            return Ok(());
  2784	        }
  2785	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  2786	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  2787	        // awaited. A clean halt lets the buffers go back.
  2788	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  2789	            &mut host,
  2790	            &mut state.r595_q,
  2791	            &mut mem,
  2792	            &mut state.r595_elem,
  2793	            &mut rpc,
  2794	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  2795	        );
  2796	        halted = unloaded.halted;
  2797	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  2798	        // halt still lets the buffers go, but the reset requirement must outlive them.
  2799	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  2800	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  2801	            r595_latch_recovery(gpu_id);
  2802	        }
  2803	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  2804	        // the suspend / HALTED observations (bit 1 / bit 0).
  2805	        unsafe {
  2806	            nv_rs_bringup_note(
  2807	                pci,
  2808	                NOTE_GSP_UNLOAD,
  2809	                match unloaded.status {
  2810	                    Ok(()) => 0,
  2811	                    Err(s) => 0x8000_0000 | s.0,
  2812	                },
  2813	            );
  2814	            nv_rs_bringup_note(
  2815	                pci,
  2816	                NOTE_GSP_UNLOAD_STATE,
  2817	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  2818	            );
  2819	        }
  2820	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  2821	        // follows does not replace it.
  2822	        post_init.map_err(status_errno)?;
  2823	        unloaded.status.map_err(status_errno)?;
  2824	        unsafe {
  2825	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  2826	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  2827	        }
  2828	        Ok(())
  2829	    })();
  2830	
  2831	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  2832	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  2833	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  2834	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  2835	    if let (Some(rpc), Ok(())) = (keep, &res) {
  2836	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  2837	        return Ok(());
  2838	    }
  2839	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  2840	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '360,535p'; grep -nE 'note_boot_event|wait_for|pkt|diag' src/nvidia/src/gpu/gsp_boot_r595.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   360	    /// `_kgspProcessRpcEvent` has no handler, and an `INIT_DONE` with a nonzero sequence.
   361	    pub other_events: u32,
   362	    /// `rpc_init_done_v17_00.bIsD3Hot` (stock reports it for GC6 / RTD3 exit).
   363	    pub is_d3hot: bool,
   364	    /// Last `rpc_gsp_lockdown_notice_v17_00.bLockdownEngaging` (`pKernelGsp->bInLockdown`):
   365	    /// while set, some GSP registers (interrupt status/control) are not accessible.
   366	    pub in_lockdown: bool,
   367	    /// `PFM_REQ_HNDLR_STATE_SYNC_CALLBACK` events. Stock forwards platform state (e.g.
   368	    /// SMBPBI sensor limits) to the PFM handler; that handler does not exist here.
   369	    pub pfm_state_sync_events: u32,
   370	    /// `pRpc->sequence` after the init RPCs: the sequence the next `_issueRpcAndWait`
   371	    /// (e.g. `UNLOADING_GUEST_DRIVER`) uses. 0 unless the registry needed continuations.
   372	    pub next_rpc_sequence: u32,
   373	    /// `PMU_HALTED` / `FORCED_DRIVER_SHUTDOWN` seen during the wait. Stock marks the GPU
   374	    /// for reset on these; the wait itself goes on (the caller must keep the reset
   375	    /// requirement even if the later unload halts GSP cleanly).
   376	    pub reset_required_events: u32,
   377	    /// `GSP_LOAD_EXEC_GENERIC_BOOTLOADER` / `GSP_LOAD_EXEC_HS_BINARY` requests seen (not
   378	    /// serviced), and the function of the last one.
   379	    pub load_exec_requests: u32,
   380	    pub last_load_exec: u32,
   381	}
   382	
   383	/// `kgspWaitForRmInitDone` → `rpcRecvPoll(INIT_DONE, sequence 0)`: process events until
   384	/// `GSP_INIT_DONE` with sequence 0. The two host-service boot events
   385	/// (`GSP_LOAD_EXEC_GENERIC_BOOTLOADER`, `GSP_LOAD_EXEC_HS_BINARY`) need ucode loading
   386	/// this driver does not have; they end the wait with `NOT_SUPPORTED` instead of leaving
   387	/// GSP-RM waiting on a host that will never answer.
   388	#[inline(never)]
   389	pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
   390	    host: &mut H,
   391	    q: &mut GspRpcQueue,
   392	    mem: &mut (impl QueueMem + ?Sized),
   393	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   394	    idle_polls: u32,
   395	) -> Result<R595InitDone, NvStatus> {
   396	    let mut done = R595InitDone::default();
   397	    // `rpcRecvPoll` deadline: `defaultus + defaultus / 2` (6 s with the Linux graphics
   398	    // default) of wall time; without a host clock every iteration spends one poll.
   399	    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, idle_polls);
   400	    loop {
   401	        match recv_rpc_r595(q, mem, elem)? {
   402	            Some((rpc, plen)) => {
   403	                let r = init_done_event(&mut done, rpc, plen, elem);
   404	                note_boot_event(q, rpc, plen, elem);
   405	                if let Some(r) = r {
   406	                    return r;
   407	                }
   408	            }
   409	            None => {
   410	                if deadline.expired(host) {
   411	                    break;
   412	                }
   413	                host.delay_us(10);
   414	                continue;
   415	            }
   416	        }
   417	        // An event: it spends budget too, so a GSP that only streams events times out.
   418	        if deadline.expired(host) {
   419	            break;
   420	        }
   421	    }
   422	    // Final drain: records already queued at the deadline (e.g. the vCPU was descheduled)
   423	    // are still processed, at most one queue's worth so new arrivals cannot extend it.
   424	    for _ in 0..FINAL_DRAIN_RECORDS {
   425	        match recv_rpc_r595(q, mem, elem)? {
   426	            Some((rpc, plen)) => {
   427	                let r = init_done_event(&mut done, rpc, plen, elem);
   428	                note_boot_event(q, rpc, plen, elem);
   429	                if let Some(r) = r {
   430	                    return r;
   431	                }
   432	            }
   433	            None => break,
   434	        }
   435	    }
   436	    Err(NV_ERR_TIMEOUT)
   437	}
   438	
   439	/// Layout of [`GspRpcQueue::rpc_diag`] during the R595 boot wait.
   440	pub mod diag {
   441	    /// Unserviced `GSP_LOAD_EXEC_*` requests: `count << 16 | last function & 0xffff`.
   442	    pub const LOAD_EXEC: usize = 0;
   443	    /// `OS_ERROR_LOG` events seen.
   444	    pub const OS_ERROR_COUNT: usize = 1;
   445	    /// The first one's `exceptType` and `preemptiveRemovalPreviousXid`.
   446	    pub const OS_ERROR_EXCEPT: usize = 2;
   447	    pub const OS_ERROR_PREV_XID: usize = 3;
   448	    /// The first one's `errString`, first 64 bytes (little-endian words).
   449	    pub const OS_ERROR_TEXT: usize = 4;
   450	    pub const OS_ERROR_TEXT_WORDS: usize = 16;
   451	}
   452	
   453	/// Keeps boot-time evidence in the queue's diagnostic words, where it outlives a
   454	/// timed-out wait: unserviced host-service requests, and the first `OS_ERROR_LOG`
   455	/// (`rpc_os_error_log_v17_00`: exceptType, preemptiveRemovalPreviousXid, runlistId, chid,
   456	/// errString[0x100]), which stock logs as the Xid and its text.
   457	fn note_boot_event(
   458	    q: &mut GspRpcQueue,
   459	    rpc: RpcHeader,
   460	    plen: usize,
   461	    elem: &[u8; ELEMENT_BUF_BYTES],
   462	) {
   463	    let d = &mut q.rpc_diag;
   464	    match rpc.function {
   465	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   466	            let n = ((d[diag::LOAD_EXEC] >> 16) + 1).min(0xffff);
   467	            d[diag::LOAD_EXEC] = n << 16 | (rpc.function & 0xffff);
   468	        }
   469	        event::OS_ERROR_LOG => {
   470	            d[diag::OS_ERROR_COUNT] = d[diag::OS_ERROR_COUNT].saturating_add(1);
   471	            if d[diag::OS_ERROR_COUNT] == 1 {
   472	                let p = &elem[PAYLOAD_OFF..];
   473	                let w = |o: usize| {
   474	                    if o + 4 <= plen {
   475	                        u32::from_le_bytes([p[o], p[o + 1], p[o + 2], p[o + 3]])
   476	                    } else {
   477	                        0
   478	                    }
   479	                };
   480	                d[diag::OS_ERROR_EXCEPT] = w(0);
   481	                d[diag::OS_ERROR_PREV_XID] = w(4);
   482	                for i in 0..diag::OS_ERROR_TEXT_WORDS {
   483	                    d[diag::OS_ERROR_TEXT + i] = w(16 + 4 * i);
   484	                }
   485	            }
   486	        }
   487	        _ => {}
   488	    }
   489	}
   490	
   491	/// Upper bound of the final drain: the status queue holds at most this many messages.
   492	pub(crate) const FINAL_DRAIN_RECORDS: u32 = 64;
   493	
   494	/// One event during the INIT_DONE wait; `Some` ends the wait.
   495	fn init_done_event(
   496	    done: &mut R595InitDone,
   497	    rpc: RpcHeader,
   498	    plen: usize,
   499	    elem: &[u8; ELEMENT_BUF_BYTES],
   500	) -> Option<Result<R595InitDone, NvStatus>> {
   501	    match rpc.function {
   502	        event::GSP_INIT_DONE if rpc.sequence == 0 => {
   503	            if rpc.rpc_result != 0 {
   504	                return Some(Err(NvStatus(rpc.rpc_result)));
   505	            }
   506	            // A real reply carries `rpc_init_done_v17_00`; stock reads it unchecked.
   507	            if plen < 1 {
   508	                return Some(Err(NvStatus(0x25))); // NV_ERR_INVALID_DATA
   509	            }
   510	            done.is_d3hot = elem[PAYLOAD_OFF] != 0;
   511	            return Some(Ok(*done));
   512	        }
   513	        event::GSP_LOCKDOWN_NOTICE if plen >= 1 => {
   514	            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
   515	        }
   516	        event::PFM_REQ_HNDLR_STATE_SYNC_CALLBACK => {
   517	            done.pfm_state_sync_events = done.pfm_state_sync_events.saturating_add(1);
   518	        }
   519	        // Host-service requests. Stock `_kgspProcessRpcEvent` logs a failed handler and keeps
   520	        // polling ("soldier on"); on GB202 the generic-bootloader handler itself is the
   521	        // unsupported stub. The HS-binary service (`kgspLoadAndExecuteHsBinary_GA102`) is
   522	        // not implemented here: the request is recorded (attempt-1 candidate) and the wait
   523	        // goes on, so a GSP that depends on it ends in the INIT_DONE timeout with evidence.
   524	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   525	            done.load_exec_requests = done.load_exec_requests.saturating_add(1);
   526	            done.last_load_exec = rpc.function;
   527	        }
   528	        event::GSP_POST_NOCAT_RECORD => {
   529	            done.nocat_records_seen = done.nocat_records_seen.saturating_add(1);
   530	        }
   531	        f if is_fatal_event(f) => {
   532	            done.reset_required_events = done.reset_required_events.saturating_add(1);
   533	        }
   534	        _ => done.other_events = done.other_events.saturating_add(1),
   535	    }
353:/// What [`wait_for_rm_init_done_r595`] saw before `GSP_INIT_DONE`.
389:pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
404:                note_boot_event(q, rpc, plen, elem);
428:                note_boot_event(q, rpc, plen, elem);
439:/// Layout of [`GspRpcQueue::rpc_diag`] during the R595 boot wait.
440:pub mod diag {
453:/// Keeps boot-time evidence in the queue's diagnostic words, where it outlives a
457:fn note_boot_event(
463:    let d = &mut q.rpc_diag;
466:            let n = ((d[diag::LOAD_EXEC] >> 16) + 1).min(0xffff);
467:            d[diag::LOAD_EXEC] = n << 16 | (rpc.function & 0xffff);
470:            d[diag::OS_ERROR_COUNT] = d[diag::OS_ERROR_COUNT].saturating_add(1);
471:            if d[diag::OS_ERROR_COUNT] == 1 {
480:                d[diag::OS_ERROR_EXCEPT] = w(0);
481:                d[diag::OS_ERROR_PREV_XID] = w(4);
482:                for i in 0..diag::OS_ERROR_TEXT_WORDS {
483:                    d[diag::OS_ERROR_TEXT + i] = w(16 + 4 * i);
650:    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
1001:    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
1057:        q.rpc_diag[diag::LOAD_EXEC],

exec
/bin/bash -lc 'S=/home/darask/src/open-gpu-kernel-modules-595.99.02; nl -ba "$S/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c" | sed -n '"'5059,5114p'; grep -Rnl 'GSP_LOAD_EXEC_GENERIC_BOOTLOADER' \""'$S" --include='"'*.h' | head -25; grep -Rn 'MCTP_HEADER;' \""'$S/src/nvidia" | head; grep -nE '"'pkt|send_and_read|COT|cot' src/nvidia/src/gpu/gsp_boot_gb20x.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_global_enums.h
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/gpu/fsp/kern_fsp_cot_payload.h:33:} MCTP_HEADER;
6://! sysmem FRTS programming, COT fill) and `kgspBootstrap_GH100` (FMC error reset, COT send,
16:    self, gsp_target_mask_released, send_and_read, wait_secure_boot_gb202, CotPayload, FspPolls,
17:    COT_PAYLOAD_BYTES, FRTS_BYTES, FSP_PACKET_BYTES, NVDM_TYPE_COT,
71:/// The GB20x FSP start. `pkt` is the 1 KiB FSP packet buffer, `cot` the COT staging area
75:    pub pkt: &'a mut [u8; FSP_PACKET_BYTES],
76:    pub cot: &'a mut [u8; COT_PAYLOAD_BYTES],
81:    /// Set right before the COT is handed to FSP: from then on FSP/GSP-FMC may DMA from the
83:    pub cot_sent: bool,
149:        // GB202 `cotPayloadSignatureSize` / `cotPayloadPublicKeySize` (generated FSP HAL)
162:        // first is `gb20x_pre_boot_checks`), then the COT payload. The Linux open driver is
164:        // is true: no sysmem FRTS buffer, no `0x14f4..0x14fc` programming, and the COT's
172:            if let Err(e) = send_and_read(
176:                self.pkt,
183:            version: 2, // cotPayloadVersion on GB10x/GB20x
194:        .encode(self.cot)?;
198:        self.cot_sent = true;
199:        if let Err(e) = send_and_read(h, &self.cot[..], NVDM_TYPE_COT, self.pkt, inp.polls.fsp) {
278:    pkt: &mut [u8; FSP_PACKET_BYTES],
281:    send_and_read(
285:        pkt,
294:    pkt: &mut [u8; FSP_PACKET_BYTES],
297:    send_and_read(
301:        pkt,

exec
/bin/bash -lc "nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_global_enums.h | grep -E 'GSP_INIT_DONE|GSP_RUN_CPU_SEQUENCER|OS_ERROR_LOG|UCODE_LIBOS_PRINT|GSP_LOCKDOWN_NOTICE|GSP_POST_NOCAT_RECORD|FORCED_DRIVER_SHUTDOWN|GSP_LOAD_EXEC_|PMU_HALTED|GET_GSP_STATIC_INFO|GSP_SET_SYSTEM_INFO|SET_REGISTRY|CONTINUATION_RECORD|SET_GUEST_SYSTEM_INFO'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    11	    X(RM, SET_GUEST_SYSTEM_INFO,                                  1)
    74	    X(RM, SET_GUEST_SYSTEM_INFO_EXT,                              64)
    75	    X(GSP, GET_GSP_STATIC_INFO,                                   65)
    81	    X(RM, CONTINUATION_RECORD,                                    71)
    82	    X(RM, GSP_SET_SYSTEM_INFO,                                    72)
    83	    X(RM, SET_REGISTRY,                                           73)
   253	    E(GSP_INIT_DONE,                                          0x1001)
   254	    E(GSP_RUN_CPU_SEQUENCER,                                  0x1002)
   258	    E(OS_ERROR_LOG,                                           0x1006)
   264	    E(UCODE_LIBOS_PRINT,                                      0x100c)
   280	    E(GSP_LOCKDOWN_NOTICE,                                    0x101c)
   284	    E(GSP_POST_NOCAT_RECORD,                                  0x1020)
   289	    E(FORCED_DRIVER_SHUTDOWN,                                 0x1025)
   290	    E(GSP_LOAD_EXEC_GENERIC_BOOTLOADER,                       0x1026)
   291	    E(GSP_LOAD_EXEC_HS_BINARY,                                0x1027)
   293	    E(PMU_HALTED,                                             0x1029)

exec
/bin/bash -lc "nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/gpu/fsp/kern_fsp_cot_payload.h | sed -n '20,39p'; grep -nE 'sizeof\\(MCTP_HEADER\\)|[Gg]et[Nn]vdm[Pp]ayload|sizeof\\(.*[Hh]eader\\)' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/{kern_fsp.c,arch/hopper/kern_fsp_gh100.c}; nl -ba reports/codex-review-r595-round15.md | head -40" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '140,260p'; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '620,813p;876,1010p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   140	            riscv_cpuctl: rd(NV_PGSP_RISCV_CPUCTL),
   141	        };
   142	        e
   143	    }
   144	}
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
   243	        }
   244	        Ok(())
   245	    }
   246	}
   247	
   248	const NOT_READY: NvStatus = NvStatus(0x55);
   249	
   250	/// `_kgspLockdownReleasedOrFmcError`: GSP-FMC either released PRIV lockdown or logged an
   251	/// error in MAILBOX0. A MAILBOX0/1 pair that still echoes the boot-args address means the
   252	/// FMC has not consumed it yet (not an error code), so keep waiting.
   253	fn lockdown_released_or_fmc_error(
   254	    h: &mut impl SequencerHost,
   255	    fmc_params_dma: u64,
   256	) -> Result<bool, NvStatus> {
   257	    let mb0 = h.read32(NV_PGSP_FALCON_MAILBOX0)?;
   258	    if mb0 != 0
   259	        && mb0 == fmc_params_dma as u32
   260	        && h.read32(NV_PGSP_FALCON_MAILBOX1)? == (fmc_params_dma >> 32) as u32
   620	    for _ in 0..polls.halt.max(1) {
   621	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
   622	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
   623	                halted = true;
   624	                halt_status = Ok(());
   625	                break;
   626	            }
   627	            Ok(_) => host.delay_us(10),
   628	            Err(e) => {
   629	                halt_status = Err(e);
   630	                break;
   631	            }
   632	        }
   633	    }
   634	    R595Unload {
   635	        // kgspUnloadRm returns the RPC status first, then the teardown status; the
   636	        // suspend wait's result is not part of it.
   637	        status: rpc_status.and(halt_status),
   638	        halted,
   639	        suspended,
   640	    }
   641	}
   642	
   643	/// Outcome of [`unload_gsp_rm_r595`].
   644	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   645	pub struct R595Unload {
   646	    pub status: Result<(), NvStatus>,
   647	    /// A valid `CPUCTL.HALTED` read was observed: the core no longer runs and DMA may be
   648	    /// released.
   649	    pub halted: bool,
   650	    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
   651	    pub suspended: bool,
   652	}
   653	
   654	/// `NV_ERR_GENERIC`, `NV_ERR_RESET_REQUIRED`.
   655	pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xffff);
   656	pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
   657	/// `NV_VGPU_MSG_RESULT_RPC_API_CONTROL_NOT_SUPPORTED` and the VMIOP result range base
   658	/// (`DRF_BASE(NV_VGPU_MSG_RESULT__VMIOP)`).
   659	const RPC_API_CONTROL_NOT_SUPPORTED: u32 = 0xff10_0009;
   660	const VMIOP_RESULT_BASE: u32 = 0xff00_0000;
   661	
   662	/// `_issueRpcAndWait`'s reply mapping: success, the API-control "not supported" result
   663	/// as-is, NV status codes below the VMIOP range as-is, every VMIOP result as generic.
   664	pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
   665	    if r == 0 {
   666	        Ok(())
   667	    } else if r == RPC_API_CONTROL_NOT_SUPPORTED || r < VMIOP_RESULT_BASE {
   668	        Err(NvStatus(r))
   669	    } else {
   670	        Err(NV_ERR_GENERIC)
   671	    }
   672	}
   673	
   674	/// `_issueRpcAndWait`'s send mapping: an exhausted `BUSY_RETRY` becomes generic.
   675	pub fn map_send_error(e: NvStatus) -> NvStatus {
   676	    if e == super::gsp_msgq::status::BUSY_RETRY {
   677	        NV_ERR_GENERIC
   678	    } else {
   679	        e
   680	    }
   681	}
   682	
   683	/// Events after which stock sets `bFatalError` and sends no further RPC
   684	/// (`_kgspRpcGspEventPmuHalted`, `_kgspRpcGspForcedDriverShutdown`).
   685	pub const fn is_fatal_event(function: u32) -> bool {
   686	    function == event::PMU_HALTED || function == event::FORCED_DRIVER_SHUTDOWN
   687	}
   688	
   689	/// Synchronous-RPC state of one GSP-RM instance: `pRpc->sequence` and `bFatalError`.
   690	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   691	pub struct R595Rpc {
   692	    pub sequence: u32,
   693	    pub fatal: bool,
   694	}
   695	
   696	/// `_issueRpcAndWait`: refuse when fatal (`_kgspRpcSanityCheck` → `RESET_REQUIRED`), send
   697	/// with the next counted sequence, wait for the reply with that function and sequence
   698	/// (fatal events end the wait), bounded final drain, stock result mapping. On success the
   699	/// reply payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`; returns `len`.
   700	#[inline(never)]
   701	#[allow(clippy::too_many_arguments)]
   702	pub fn issue_rpc_and_wait_r595<H: SequencerHost>(
   703	    host: &mut H,
   704	    q: &mut GspRpcQueue,
   705	    mem: &mut (impl QueueMem + ?Sized),
   706	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   707	    st: &mut R595Rpc,
   708	    function: u32,
   709	    payload: &[u8],
   710	    send_polls: u32,
   711	    reply_polls: u32,
   712	) -> Result<usize, NvStatus> {
   713	    if st.fatal {
   714	        return Err(NV_ERR_RESET_REQUIRED);
   715	    }
   716	    let seq = st.sequence;
   717	    st.sequence = st.sequence.wrapping_add(1);
   718	    send_rpc_r595(host, q, mem, elem, function, payload, seq, send_polls)
   719	        .map_err(map_send_error)?;
   720	    wait_reply_r595(host, q, mem, elem, st, function, seq, reply_polls)
   721	}
   722	
   723	/// `_issueRpcAndWaitLarge` with `bBidirectional` (`_issueRpcLarge`): `payload` goes out as
   724	/// one record or, when larger than one RPC, as a first record plus `CONTINUATION_RECORD`s,
   725	/// every record taking a counted sequence. The reply comes back the same way: the record
   726	/// for `(function, first sequence)`, then one `CONTINUATION_RECORD` per extra request
   727	/// record at the following sequences; their payloads are concatenated into `rx_out`.
   728	/// Returns the reply byte count (at most `rx_out.len()`).
   729	#[inline(never)]
   730	#[allow(clippy::too_many_arguments)]
   731	pub fn issue_rpc_and_wait_large_r595<H: SequencerHost>(
   732	    host: &mut H,
   733	    q: &mut GspRpcQueue,
   734	    mem: &mut (impl QueueMem + ?Sized),
   735	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   736	    st: &mut R595Rpc,
   737	    function: u32,
   738	    payload: &[u8],
   739	    rx_out: &mut [u8],
   740	    send_polls: u32,
   741	    reply_polls: u32,
   742	) -> Result<usize, NvStatus> {
   743	    if st.fatal {
   744	        return Err(NV_ERR_RESET_REQUIRED);
   745	    }
   746	    let chunk = MAX_RPC_BYTES - RPC_HEADER_BYTES;
   747	    let first = st.sequence;
   748	    let mut records = 0u32;
   749	    let mut f = function;
   750	    let mut off = 0usize;
   751	    loop {
   752	        // An empty payload is still one record.
   753	        let end = (off + chunk).min(payload.len());
   754	        let seq = st.sequence;
   755	        st.sequence = st.sequence.wrapping_add(1);
   756	        send_rpc_r595(host, q, mem, elem, f, &payload[off..end], seq, send_polls)
   757	            .map_err(map_send_error)?;
   758	        records += 1;
   759	        f = func::CONTINUATION_RECORD;
   760	        off = end;
   761	        if off >= payload.len() {
   762	            break;
   763	        }
   764	    }
   765	    // Reply: the first record, then — after a fragmented request — continuation records
   766	    // while transaction bytes remain (`remainingSize` counts the original request bytes,
   767	    // independent of how much `rx_out` can hold). Per-record results are not evaluated;
   768	    // the status is the last received header's, mapped without the API-control exception.
   769	    let mut got = 0usize;
   770	    let (plen, mut last_result) =
   771	        wait_reply_raw_r595(host, q, mem, elem, st, function, first, reply_polls)?;
   772	    let take = |elem: &[u8; ELEMENT_BUF_BYTES], plen: usize, got: &mut usize, rx: &mut [u8]| {
   773	        let n = plen.min(rx.len() - *got);
   774	        copy_bytes_novec(&mut rx[*got..*got + n], &elem[PAYLOAD_OFF..PAYLOAD_OFF + n]);
   775	        *got += n;
   776	    };
   777	    take(elem, plen, &mut got, rx_out);
   778	    let mut remaining = payload.len().saturating_sub(plen);
   779	    let mut left = records - 1;
   780	    let mut seq = first.wrapping_add(1);
   781	    while remaining > 0 && left > 0 {
   782	        let (plen, result) = wait_reply_raw_r595(
   783	            host,
   784	            q,
   785	            mem,
   786	            elem,
   787	            st,
   788	            func::CONTINUATION_RECORD,
   789	            seq,
   790	            reply_polls,
   791	        )?;
   792	        let plen = plen.min(remaining);
   793	        if plen == 0 {
   794	            return Err(NvStatus(0x25)); // no progress: NV_ERR_INVALID_DATA
   795	        }
   796	        take(elem, plen, &mut got, rx_out);
   797	        remaining -= plen;
   798	        last_result = result;
   799	        left -= 1;
   800	        seq = seq.wrapping_add(1);
   801	    }
   802	    if last_result != 0 {
   803	        return Err(if last_result < VMIOP_RESULT_BASE {
   804	            NvStatus(last_result)
   805	        } else {
   806	            NV_ERR_GENERIC
   807	        });
   808	    }
   809	    Ok(got)
   810	}
   811	
   812	/// `rpcRecvPoll(function, sequence)`: the shared wait of the synchronous RPCs (fatal events
   813	/// end it, bounded final drain, stock result mapping). The payload is left in `elem`.
   876	    }
   877	    Err(NV_ERR_TIMEOUT)
   878	}
   879	
   880	/// What may happen to the boot memory after an R595 attempt.
   881	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   882	pub enum R595Teardown {
   883	    /// Nothing points the device at the buffers (no COT handed to FSP), or GSP is
   884	    /// confirmed halted by a valid `CPUCTL` read: free them.
   885	    Release,
   886	    /// The COT may have been published and the halt is unconfirmed: contain (clear bus
   887	    /// mastering, whatever its result), keep every buffer owned, latch recovery.
   888	    Park,
   889	}
   890	
   891	/// The ownership decision `boot_gsp_rm_r595` applies after an attempt. `engine_reset`
   892	/// is a confirmed engine reset (never true on Blackwell: an FSP-started GSP cannot be
   893	/// falcon-reset). A failed bus-master clear does not change the decision.
   894	pub const fn r595_teardown(cot_sent: bool, halted: bool, engine_reset: bool) -> R595Teardown {
   895	    if !cot_sent || halted || engine_reset {
   896	        R595Teardown::Release
   897	    } else {
   898	        R595Teardown::Park
   899	    }
   900	}
   901	
   902	/// The architecture-specific part of the boot around the init RPCs.
   903	pub trait R595Bootstrap<H> {
   904	    /// Up to the point where 595 queues the init RPCs: TU10x–AD10x reset into RISC-V,
   905	    /// program the LibOS mailboxes and run Booter Load; GH100+ send the FSP boot commands
   906	    /// and wait for the GSP target mask.
   907	    fn start(&mut self, host: &mut H) -> Result<(), NvStatus>;
   908	    /// After the init RPCs are queued: TU10x–AD10x program `FALCON_OS` and check the
   909	    /// RISC-V core is active; GH100+ wait for lockdown release and check FMC errors.
   910	    fn confirm_running(&mut self, host: &mut H) -> Result<(), NvStatus>;
   911	}
   912	
   913	/// Payloads of the two init RPCs (`GspSystemInfo`, packed registry table).
   914	#[derive(Clone, Copy, Debug)]
   915	pub struct R595InitRpcs<'a> {
   916	    pub system_info: &'a [u8],
   917	    pub registry: &'a [u8],
   918	}
   919	
   920	/// Steps 3–6, after [`prepare_r595_boot_memory`] and the WPR metadata are in place.
   921	#[inline(never)]
   922	#[allow(clippy::too_many_arguments)]
   923	pub fn execute_gsp_boot_r595<H: SequencerHost>(
   924	    host: &mut H,
   925	    bootstrap: &mut impl R595Bootstrap<H>,
   926	    init_rpcs: R595InitRpcs<'_>,
   927	    q: &mut GspRpcQueue,
   928	    mem: &mut (impl QueueMem + ?Sized),
   929	    layout: &SharedQueueLayout,
   930	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   931	    polls: R595Polls,
   932	) -> Result<R595InitDone, NvStatus> {
   933	    let mut step = R595Step::Start;
   934	    execute_gsp_boot_r595_traced(
   935	        host, bootstrap, init_rpcs, q, mem, layout, elem, polls, &mut step,
   936	    )
   937	}
   938	
   939	/// Where [`execute_gsp_boot_r595_traced`] was when it returned (the failing step on error).
   940	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   941	#[repr(u32)]
   942	pub enum R595Step {
   943	    #[default]
   944	    Start = 1,
   945	    SendSystemInfo = 2,
   946	    SendRegistry = 3,
   947	    ConfirmRunning = 4,
   948	    LinkStatusQueue = 5,
   949	    WaitInitDone = 6,
   950	    Done = 7,
   951	}
   952	
   953	/// [`execute_gsp_boot_r595`] that also reports the step it reached, so a failure can be
   954	/// attributed without a debugger (attempt-1 analysis).
   955	#[inline(never)]
   956	#[allow(clippy::too_many_arguments)]
   957	pub fn execute_gsp_boot_r595_traced<H: SequencerHost>(
   958	    host: &mut H,
   959	    bootstrap: &mut impl R595Bootstrap<H>,
   960	    init_rpcs: R595InitRpcs<'_>,
   961	    q: &mut GspRpcQueue,
   962	    mem: &mut (impl QueueMem + ?Sized),
   963	    layout: &SharedQueueLayout,
   964	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   965	    polls: R595Polls,
   966	    step: &mut R595Step,
   967	) -> Result<R595InitDone, NvStatus> {
   968	    *step = R595Step::Start;
   969	    bootstrap.start(host)?;
   970	    *step = R595Step::SendSystemInfo;
   971	    // `kgspSendInitRpcs`: both asynchronous, RPC sequence 0.
   972	    send_rpc_r595(
   973	        host,
   974	        q,
   975	        mem,
   976	        elem,
   977	        func::GSP_SET_SYSTEM_INFO,
   978	        init_rpcs.system_info,
   979	        0,
   980	        polls.send,
   981	    )?;
   982	    // `rpcSetRegistry_v17_00`: a table larger than one RPC goes out as
   983	    // `_issueRpcAsyncLarge` (first record + CONTINUATION_RECORDs, counted sequences).
   984	    let mut rpc_sequence = 0u32;
   985	    *step = R595Step::SendRegistry;
   986	    send_rpc_large_r595(
   987	        host,
   988	        q,
   989	        mem,
   990	        elem,
   991	        func::SET_REGISTRY,
   992	        init_rpcs.registry,
   993	        &mut rpc_sequence,
   994	        polls.send,
   995	    )?;
   996	    *step = R595Step::ConfirmRunning;
   997	    bootstrap.confirm_running(host)?;
   998	    *step = R595Step::LinkStatusQueue;
   999	    link_status_queue_r595(host, q, mem, layout, polls.link)?;
  1000	    *step = R595Step::WaitInitDone;
  1001	    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
  1002	    done.next_rpc_sequence = rpc_sequence;
  1003	    *step = R595Step::Done;
  1004	    Ok(done)
  1005	}
  1006	
  1007	/// Words of [`r595_failure_snapshot`].
  1008	pub const R595_SNAPSHOT_WORDS: usize = 25;
  1009	
  1010	/// Read-only evidence after a failed R595 boot step, in note order:

 succeeded in 0ms:
    20	 * FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    21	 * DEALINGS IN THE SOFTWARE.
    22	 */
    23	#pragma once
    24	#ifndef KERN_FSP_COT_PAYLOAD_H
    25	#define KERN_FSP_COT_PAYLOAD_H
    26	
    27	#pragma pack(1)
    28	typedef struct
    29	{
    30	    NvU32 constBlob;
    31	    NvU8 msgType;
    32	    NvU16 vendorId;
    33	} MCTP_HEADER;
    34	
    35	// Needed to remove unnecessary padding
    36	#pragma pack(1)
    37	typedef struct
    38	{
    39	    NvU16 version;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/kern_fsp.c:640:            curHeaderSize = sizeof(MCTP_HEADER);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/kern_fsp.c:671:    NvU8 *pMessagePayload = (pPayloadBuffer == NULL) ? (pPacketBuffer + sizeof(MCTP_HEADER)) : pPayloadBuffer;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:450:    if (size < (sizeof(MCTP_HEADER) + sizeof(NvU8)))
     1	Reading additional input from stdin...
     2	OpenAI Codex v0.171.0-alpha.13.2
     3	--------
     4	workdir: /mnt/6tb/nvdriver
     5	model: gpt-6.2-astra
     6	provider: openai
     7	approval: never
     8	sandbox: read-only
     9	reasoning effort: high
    10	reasoning summaries: none
    11	session id: 01a23e9f-66f0-7ff1-bd5f-b7964d07e4d0
    12	--------
    13	user
    14	Adversarial review, round 15, narrow. Review only these new changes, against stock 595.99.02 (/home/darask/src/open-gpu-kernel-modules-595.99.02) and kernel-module safety: (1) gsp_fsp.rs last_response_fields and its use in src/nvidia/kernel/gsp_bringup.rs note_r595_failure (notes after the 25-word snapshot, read via &*bootstrap.pkt) - is the packed NVDM_PAYLOAD_COMMAND_RESPONSE offset right (MCTP 7 bytes?), and is the buffer really the COT response at that point? (2) gsp_boot_r595.rs note_boot_event / diag layout capturing the first OS_ERROR_LOG (rpc_os_error_log_v17_00 offsets: exceptType 0, preemptiveRemovalPreviousXid 4, errString 16) into GspRpcQueue::rpc_diag[20], emitted as notes 0x47530050..63. (3) Boot-path unload: new NOTE_GSP_UNLOAD status + NOTE_GSP_UNLOAD_STATE (0x47530006) notes, and post-init error now taking precedence over the unload error (stock kgspInitRm ordering). (4) tools/blackwell/decode_r595_notes.py correctness vs the note layout (function IDs, indices). Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix.
    15	codex
    16	I’ll trace the four changes through the Rust code and the local 595.99.02 sources, including who last wrote the packet buffer and how the decoder indexes each note.
    17	exec
    18	/bin/bash -lc "rg -n 'last_response_fields|note_r595_failure|note_boot_event|rpc_diag|NOTE_GSP_UNLOAD|475300[056]|post_init' src tools/blackwell/decode_r595_notes.py" in /mnt/6tb/nvdriver
    19	 exited 127 in 0ms:
    20	/bin/bash: line 1: rg: command not found
    21	
    22	exec
    23	/bin/bash -lc "rg -n 'NVDM_PAYLOAD_COMMAND_RESPONSE|rpc_os_error_log_v17_00|kgspInitRm_IMPL|kgspInitRm\\(' /home/darask/src/open-gpu-kernel-modules-595.99.02 | head -130" in /mnt/6tb/nvdriver
    24	 succeeded in 0ms:
    25	/bin/bash: line 1: rg: command not found
    26	
    27	exec
    28	/bin/bash -lc 'git status --short' in /mnt/6tb/nvdriver
    29	 succeeded in 0ms:
    30	 M HANDOFF.md
    31	 M kernel-open/nvidia/dma_adapter.c
    32	 M kernel-open/nvidia/pci_adapter.c
    33	 M kernel-open/nvidia/pci_adapter.h
    34	 M kernel-open/nvidia/rmapi_node.c
    35	 M reports/kernel-module-codegen-validation.json
    36	 M reports/vm-adapter-iommu-serial.log
    37	 M reports/vm-adapter-iommu-validation.json
    38	 M reports/vm-adapter-serial.log
    39	 M reports/vm-adapter-validation.json
    40	 M reports/vm-rust-object-validation.json
nl: could not write output: Broken pipe

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '69,105p;1414,1467p;1482,1512p;2840,2894p'; grep -nE 'last_rx_reject|fn pointers|fn recv_rpc|PAYLOAD_OFF|RX_HISTORY|fn reset' src/nvidia/src/gpu/gsp_msgq.rs src/nvidia/src/gpu/gsp_boot_r595.rs; python3 -B tools/blackwell/decode_r595_notes.py reports/blackwell-gb202-r595-attempt-serial.log | head -50" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    69	/// `gsp_ga10x.bin` carries a 72.8 MB `.fwimage` (35 runs), so the former 32 refused it.
    70	const GSP_RADIX3_MAX_CHUNKS: usize = 40;
    71	const GSP_DEFAULT_FB_SIZE: u64 = 16u64 << 30;
    72	const GSP_BOOT_POLL_ITERS: u32 = 100_000;
    73	const GSP_RPC_POLL_ITERS: u32 = 100_000;
    74	const REG_PFB_CSTATUS: u32 = 0x0010_0ce0;
    75	const MAX_GSP_SESSIONS: usize = 8;
    76	
    77	const NOTE_GSP_STAGE: u32 = 0x4753_0001;
    78	const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
    79	const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
    80	const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
    81	const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
    82	/// R595 boot-path unload: bit 0 HALTED observed, bit 1 processor suspended.
    83	const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
    84	/// Post-INIT_DONE RPCs: +0 FB MiB, +1 internal client handle, +2 failure status,
    85	/// +3 negotiated VGX version (major << 8 | minor).
    86	const NOTE_GSP_STATIC_INFO: u32 = 0x4753_0020;
    87	/// GB20x FSP start failure evidence (`Gb20xDiag`), one note per field.
    88	const NOTE_GB20X_DIAG: u32 = 0x4753_0010;
    89	
    90	static mut GSP_ABI: GspAbiVersion = DEFAULT_GSP_ABI;
    91	
    92	/// Sets the active GSP-RM wire protocol ABI (`620` -> `R620` MCTP+NVDM, `580` -> `R580` legacy).
    93	pub fn set_gsp_abi(abi: GspAbiVersion) {
    94	    unsafe {
    95	        *ptr::addr_of_mut!(GSP_ABI) = abi;
    96	    }
    97	}
    98	
    99	/// Returns the active GSP-RM wire protocol ABI (default: `GspAbiVersion::R620` = `620.70.06`).
   100	pub fn gsp_abi() -> GspAbiVersion {
   101	    unsafe { *ptr::addr_of!(GSP_ABI) }
   102	}
   103	
   104	extern "C" {
   105	    fn nv_rs_firmware_request(
  1414	                    (*ws).r595_queue.as_ref(),
  1415	                    &(*ws).r595_queue_pages,
  1416	                )
  1417	            };
  1418	            let mut mem = DmaQueueMem {
  1419	                dma: &mut dma,
  1420	                buf: queue,
  1421	                pages,
  1422	                len: (R595_QUEUE_PAGES as usize) * 0x1000,
  1423	            };
  1424	            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  1425	                &mut host,
  1426	                q,
  1427	                &mut mem,
  1428	                elem,
  1429	                &mut rpc,
  1430	                nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  1431	            )
  1432	        };
  1433	        if link.clock_boost {
  1434	            let _ = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  1435	                &mut host,
  1436	                unsafe { &mut (*ws).r595_fsp_pkt },
  1437	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  1438	            );
  1439	        }
  1440	        if rpc.fatal {
  1441	            r595_latch_recovery(self.gpu_id);
  1442	        }
  1443	        let note_val = match unloaded.status {
  1444	            Ok(()) => 0,
  1445	            Err(s) => 0x8000_0000 | s.0,
  1446	        };
  1447	        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1448	        let decision =
  1449	            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
  1450	        let owned = HeapWorkspace(unsafe { NonNull::new_unchecked(ws) });
  1451	        self.workspace = ptr::null_mut();
  1452	        self.engine.r595 = R595Link::NONE;
  1453	        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  1454	            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
  1455	        } else {
  1456	            if unsafe { nv_rs_bus_master_off(self.pci) } != 0 {
  1457	                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  1458	            }
  1459	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  1460	            park_r595(self.gpu_id, owned, dma, true);
  1461	        }
  1462	        self.active = false;
  1463	        self.gpu_id = 0;
  1464	        self.pci = ptr::null_mut();
  1465	    }
  1466	
  1467	    #[inline(never)]
  1482	                    msgq,
  1483	                }),
  1484	                _ => None,
  1485	            };
  1486	            let mut host = GspPciHost {
  1487	                pci: self.pci,
  1488	                reg_save_area: [0; 8],
  1489	                queue,
  1490	            };
  1491	            let ws = unsafe { &mut *self.workspace };
  1492	            let st = self.engine.unloading_guest_driver(
  1493	                &mut host,
  1494	                &mut ws.cmdq,
  1495	                &mut ws.msgq,
  1496	                &mut ws.scratch,
  1497	                &mut ws.tx_payload,
  1498	                &mut ws.rx_payload,
  1499	                false,
  1500	                false,
  1501	                0,
  1502	            );
  1503	            let note_val = match st {
  1504	                Ok(s) => s.0,
  1505	                Err(s) => 0x8000_0000 | s.0,
  1506	            };
  1507	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1508	        }
  1509	        // `kgspTeardown_TU102` resets the GSP before FWSEC-SB and Booter Unload, so the
  1510	        // engine can no longer write through the addresses it was handed before anything
  1511	        // it addressed is torn down. A failed `UNLOADING_GUEST_DRIVER` leaves GSP-RM
  1512	        // running, which is exactly when that ordering matters.
  2840	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  2841	    // stock attempts it and only logs a failure.
  2842	    if clock_boost {
  2843	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  2844	            let mut host = R595Host {
  2845	                regs: &mut guard,
  2846	                reg_save_area: [0; 8],
  2847	            };
  2848	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  2849	                &mut host,
  2850	                &mut ws.as_mut().r595_fsp_pkt,
  2851	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2852	            )
  2853	            .is_err()
  2854	            {
  2855	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  2856	            }
  2857	        }
  2858	    }
  2859	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  2860	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  2861	    let _ = touched;
  2862	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  2863	        cot_sent,
  2864	        halted,
  2865	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  2866	        cot_sent && !halted && stop_gsp_engine(lease, family),
  2867	    );
  2868	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  2869	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  2870	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  2871	        if !retire_r595(gpu_id, pci, ws, dma) {
  2872	            return Err(res.err().unwrap_or(-5));
  2873	        }
  2874	    } else {
  2875	        // The COT may have been published and the halt is unconfirmed: contain (no new
  2876	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  2877	        // BME clear is noted; the memory stays owned either way.
  2878	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2879	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2880	        }
  2881	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  2882	        park_r595(gpu_id, ws, dma, true);
  2883	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  2884	        return Err(res.err().unwrap_or(-5));
  2885	    }
  2886	    match res {
  2887	        // Without a live R595 session the boot was torn down again.
  2888	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  2889	        other => other,
  2890	    }
  2891	}
  2892	
  2893	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  2894	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
src/nvidia/src/gpu/gsp_msgq.rs:190:    pub fn reset(&mut self) {
src/nvidia/src/gpu/gsp_msgq.rs:393:    pub fn pointers(&self) -> [u32; 4] {
src/nvidia/src/gpu/gsp_msgq.rs:490:    pub last_rx_reject: u32,
src/nvidia/src/gpu/gsp_msgq.rs:491:    /// RPC functions of the last [`RX_HISTORY`] records received (ring, newest at
src/nvidia/src/gpu/gsp_msgq.rs:493:    pub rx_history: [u32; RX_HISTORY],
src/nvidia/src/gpu/gsp_msgq.rs:504:pub const RX_HISTORY: usize = 4;
src/nvidia/src/gpu/gsp_msgq.rs:506:/// Reasons recorded in [`GspRpcQueue::last_rx_reject`].
src/nvidia/src/gpu/gsp_msgq.rs:522:            last_rx_reject: 0,
src/nvidia/src/gpu/gsp_msgq.rs:523:            rx_history: [0; RX_HISTORY],
src/nvidia/src/gpu/gsp_msgq.rs:532:        self.last_rx_reject = reason << 24 | count << 16 | seq;
src/nvidia/src/gpu/gsp_msgq.rs:536:    pub fn reset(&mut self) {
src/nvidia/src/gpu/gsp_msgq.rs:542:        self.last_rx_reject = 0;
src/nvidia/src/gpu/gsp_msgq.rs:691:            self.rx_history[self.rx_records as usize % RX_HISTORY] = f;
src/nvidia/src/gpu/gsp_boot_r595.rs:27:use super::gsp_msgq::{GspRpcQueue, QueueMem, ELEMENT_BUF_BYTES, RX_HISTORY};
src/nvidia/src/gpu/gsp_boot_r595.rs:43:const PAYLOAD_OFF: usize = RPC_OFF + RPC_HEADER_BYTES;
src/nvidia/src/gpu/gsp_boot_r595.rs:45:pub(crate) const PAYLOAD_OFF_PUB: usize = PAYLOAD_OFF;
src/nvidia/src/gpu/gsp_boot_r595.rs:267:    if PAYLOAD_OFF + payload.len() > ELEMENT_BUF_BYTES {
src/nvidia/src/gpu/gsp_boot_r595.rs:273:    let slots = (PAYLOAD_OFF + payload.len()).div_ceil(QUEUE_ELEMENT_SIZE_MIN as usize) as u32;
src/nvidia/src/gpu/gsp_boot_r595.rs:277:        zero_bytes_novec(&mut elem[..PAYLOAD_OFF]);
src/nvidia/src/gpu/gsp_boot_r595.rs:278:        rpc.encode(&mut elem[RPC_OFF..PAYLOAD_OFF])
src/nvidia/src/gpu/gsp_boot_r595.rs:280:        copy_bytes_novec(&mut elem[PAYLOAD_OFF..PAYLOAD_OFF + payload.len()], payload);
src/nvidia/src/gpu/gsp_boot_r595.rs:295:/// Receives one RPC; payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`.
src/nvidia/src/gpu/gsp_boot_r595.rs:296:pub fn recv_rpc_r595(
src/nvidia/src/gpu/gsp_boot_r595.rs:308:    let b = &elem[RPC_OFF..PAYLOAD_OFF];
src/nvidia/src/gpu/gsp_boot_r595.rs:323:    Ok(Some((rpc, len.saturating_sub(PAYLOAD_OFF))))
src/nvidia/src/gpu/gsp_boot_r595.rs:472:                let p = &elem[PAYLOAD_OFF..];
src/nvidia/src/gpu/gsp_boot_r595.rs:510:            done.is_d3hot = elem[PAYLOAD_OFF] != 0;
src/nvidia/src/gpu/gsp_boot_r595.rs:514:            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
src/nvidia/src/gpu/gsp_boot_r595.rs:699:/// reply payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`; returns `len`.
src/nvidia/src/gpu/gsp_boot_r595.rs:774:        copy_bytes_novec(&mut rx[*got..*got + n], &elem[PAYLOAD_OFF..PAYLOAD_OFF + n]);
src/nvidia/src/gpu/gsp_boot_r595.rs:1015:/// the queue state: `last_rx_reject`, the four `MsgqEndpoint::pointers`, records received,
src/nvidia/src/gpu/gsp_boot_r595.rs:1016:/// the last [`RX_HISTORY`] received RPC functions (oldest first), and the unserviced
src/nvidia/src/gpu/gsp_boot_r595.rs:1030:    // Ring slot of the i-th oldest of the last RX_HISTORY records.
src/nvidia/src/gpu/gsp_boot_r595.rs:1031:    let hist = |i: usize| (q.rx_records as usize + i) % RX_HISTORY;
src/nvidia/src/gpu/gsp_boot_r595.rs:1047:        q.last_rx_reject,
stages: [1, 2, 1, 2]
unload/teardown notes: 0xdead0001 0xdead0001
fw family: 0x00000009
fw size/err: 0x0457f7f0

exec
/bin/bash -lc "grep -n -A27 'fn note_gb20x_diag' src/nvidia/kernel/gsp_bringup.rs; nl -ba src/nvidia/src/gpu/gsp_msgq.rs | sed -n '388,412p;480,554p;633,702p'; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '295,325p;539,623p;825,874p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
2431:fn note_gb20x_diag(pci: *mut core::ffi::c_void, d: &nv_rs_core::gpu::gsp_boot_gb20x::Gb20xDiag) {
2432-    let fields = [
2433-        d.stage as u32,
2434-        d.status,
2435-        d.fsp_boot_scratch,
2436-        d.fmc_error,
2437-        d.mailbox0,
2438-        d.mailbox1,
2439-        d.hwcfg2,
2440-        d.riscv_cpuctl,
2441-    ];
2442-    for (i, v) in fields.iter().enumerate() {
2443-        unsafe { nv_rs_bringup_note(pci, NOTE_GB20X_DIAG + i as u32, *v) };
2444-    }
2445-}
2446-
2447-/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
2448-/// `r595_failure_snapshot` order.
2449-const NOTE_R595_FAILURE: u32 = 0x4753_0030;
2450-
2451-#[inline(never)]
2452-fn note_r595_failure(
2453-    pci: *mut core::ffi::c_void,
2454-    host: &mut R595Host<'_>,
2455-    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
2456-    status: NvStatus,
2457-    elem: &[u8; nv_rs_core::gpu::gsp_msgq::ELEMENT_BUF_BYTES],
2458-    q: &GspRpcQueue,
   388	    }
   389	
   390	    /// `msgqRxGetReadAvailable`.
   391	    /// Diagnostics: (our status-queue read pointer, its last observed write pointer, our
   392	    /// command-queue write pointer, GSP's last observed read pointer of it). 0 if unlinked.
   393	    pub fn pointers(&self) -> [u32; 4] {
   394	        [
   395	            self.rx_read_ptr,
   396	            self.rx.get().map_or(0, |h| h.write_ptr),
   397	            self.tx.get().map_or(0, |h| h.write_ptr),
   398	            self.tx_read_ptr,
   399	        ]
   400	    }
   401	
   402	    pub fn rx_available(&mut self, mem: &mut (impl QueueMem + ?Sized)) -> u32 {
   403	        let (Some(mut rx), Some(wi)) = (self.rx.get(), self.write_incoming.get()) else {
   404	            return 0;
   405	        };
   406	        let Some(wp) = mem.rd32(wi) else { return 0 };
   407	        rx.write_ptr = wp;
   408	        self.rx.set(Some(rx));
   409	        if wp >= rx.msg_count {
   410	            return 0;
   411	        }
   412	        let mut avail = wp + rx.msg_count - self.rx_read_ptr;
   480	/// CPU side of the RM RPC queue pair (`MESSAGE_QUEUE_INFO` + its msgq handle).
   481	#[derive(Clone, Copy, Debug, Default)]
   482	pub struct GspRpcQueue {
   483	    pub msgq: MsgqEndpoint,
   484	    pub tx_seq: u32,
   485	    pub rx_seq: u32,
   486	    /// Diagnostics only. Why the last `receive` rejected a record:
   487	    /// `reason << 24 | elemCount << 16 | (seqNum & 0xffff)`, reason 1 = element count,
   488	    /// 2 = incomplete record, 3 = checksum, 4 = sequence, 5 = RPC length, 6 = consume.
   489	    /// 0 = no rejection yet.
   490	    pub last_rx_reject: u32,
   491	    /// RPC functions of the last [`RX_HISTORY`] records received (ring, newest at
   492	    /// `rx_records - 1`), and the count of records received.
   493	    pub rx_history: [u32; RX_HISTORY],
   494	    pub rx_records: u32,
   495	    /// Diagnostic words owned by the RPC layer above (R595: `gsp_boot_r595::diag`); they
   496	    /// survive a timed-out wait.
   497	    pub rpc_diag: [u32; RPC_DIAG_WORDS],
   498	}
   499	
   500	/// Length of [`GspRpcQueue::rpc_diag`].
   501	pub const RPC_DIAG_WORDS: usize = 20;
   502	
   503	/// Depth of [`GspRpcQueue::rx_history`].
   504	pub const RX_HISTORY: usize = 4;
   505	
   506	/// Reasons recorded in [`GspRpcQueue::last_rx_reject`].
   507	pub mod rx_reject {
   508	    pub const COUNT: u32 = 1;
   509	    pub const INCOMPLETE: u32 = 2;
   510	    pub const CHECKSUM: u32 = 3;
   511	    pub const SEQUENCE: u32 = 4;
   512	    pub const LENGTH: u32 = 5;
   513	    pub const CONSUME: u32 = 6;
   514	}
   515	
   516	impl GspRpcQueue {
   517	    pub const fn new() -> Self {
   518	        Self {
   519	            msgq: MsgqEndpoint::new(),
   520	            tx_seq: 0,
   521	            rx_seq: 0,
   522	            last_rx_reject: 0,
   523	            rx_history: [0; RX_HISTORY],
   524	            rx_records: 0,
   525	            rpc_diag: [0; RPC_DIAG_WORDS],
   526	        }
   527	    }
   528	
   529	    fn note_reject(&mut self, reason: u32, elem: &[u8]) {
   530	        let count = rd32(elem, ELEM_COUNT).unwrap_or(0) & 0xff;
   531	        let seq = rd32(elem, ELEM_SEQ).unwrap_or(0) & 0xffff;
   532	        self.last_rx_reject = reason << 24 | count << 16 | seq;
   533	    }
   534	
   535	    /// Back to the `new()` state in place.
   536	    pub fn reset(&mut self) {
   537	        // Field by field: a whole-struct assignment lowers to `memset`, which the kernel
   538	        // module gate rejects.
   539	        self.msgq.reset();
   540	        self.tx_seq = 0;
   541	        self.rx_seq = 0;
   542	        self.last_rx_reject = 0;
   543	        // `black_box` keeps these loops from being lowered to `memset` too.
   544	        for h in self.rx_history.iter_mut() {
   545	            *h = core::hint::black_box(0);
   546	        }
   547	        self.rx_records = 0;
   548	        for d in self.rpc_diag.iter_mut() {
   549	            *d = core::hint::black_box(0);
   550	        }
   551	    }
   552	
   553	    /// `GspMsgQueueSendCommand` (non-CC). `elem` holds the element: bytes `0x30..` are
   554	    /// the RPC (header + payload) the caller wrote; the element header is filled here.
   633	                    // the next one.
   634	                    let rpc_len = u64::from(rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0));
   635	                    let need = (QUEUE_ELEMENT_HDR_SIZE + rpc_len).div_ceil(PAGE as u64);
   636	                    if n_elements == 0
   637	                        || u64::from(n_elements) < need
   638	                        || n_elements as usize * PAGE > ELEMENT_BUF_BYTES
   639	                    {
   640	                        self.note_reject(rx_reject::COUNT, elem);
   641	                        return Err(status::INVALID_DATA);
   642	                    }
   643	                    if self.msgq.rx_available(mem) < n_elements {
   644	                        self.note_reject(rx_reject::INCOMPLETE, elem);
   645	                        return Ok(None);
   646	                    }
   647	                }
   648	                i += 1;
   649	            }
   650	            if status.is_ok() {
   651	                let len = QUEUE_ELEMENT_HDR_SIZE as usize
   652	                    + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
   653	                if len > ELEMENT_BUF_BYTES || checksum32(elem, len) != 0 {
   654	                    self.note_reject(rx_reject::CHECKSUM, elem);
   655	                    status = Err(status::INVALID_DATA);
   656	                } else {
   657	                    let seq = rd32(elem, ELEM_SEQ).unwrap_or(0);
   658	                    if seq != self.rx_seq {
   659	                        if seq < self.rx_seq && self.rx_seq - seq < seq_mismatch_diff {
   660	                            seq_mismatch_diff = self.rx_seq - seq;
   661	                            let _ = self.msgq.rx_mark_consumed(mem, n_elements);
   662	                            max_retries += 1;
   663	                        }
   664	                        self.note_reject(rx_reject::SEQUENCE, elem);
   665	                        status = Err(status::INVALID_DATA);
   666	                    } else {
   667	                        break;
   668	                    }
   669	                }
   670	            }
   671	            retries += 1;
   672	        }
   673	        let mut result = status.map(|_| 0usize);
   674	        if retries == 0 || status.is_ok() {
   675	            let msg_len =
   676	                QUEUE_ELEMENT_HDR_SIZE as usize + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
   677	            result = if !(ELEM_MIN_LEN..=ELEMENT_BUF_BYTES).contains(&msg_len) {
   678	                self.note_reject(rx_reject::LENGTH, elem);
   679	                Err(status::INVALID_PARAM_STRUCT)
   680	            } else {
   681	                Ok(msg_len)
   682	            };
   683	        }
   684	        self.rx_seq = self.rx_seq.wrapping_add(1);
   685	        if self.msgq.rx_mark_consumed(mem, n_elements).is_err() {
   686	            self.note_reject(rx_reject::CONSUME, elem);
   687	            result = Err(status::GENERIC);
   688	        }
   689	        if result.is_ok() {
   690	            let f = rd32(elem, QUEUE_ELEMENT_HDR_SIZE as usize + 12).unwrap_or(0);
   691	            self.rx_history[self.rx_records as usize % RX_HISTORY] = f;
   692	            self.rx_records = self.rx_records.wrapping_add(1);
   693	        }
   694	        result.map(Some)
   695	    }
   696	}
   697	
   698	#[cfg(test)]
   699	mod tests;
   295	/// Receives one RPC; payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`.
   296	pub fn recv_rpc_r595(
   297	    q: &mut GspRpcQueue,
   298	    mem: &mut (impl QueueMem + ?Sized),
   299	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   300	) -> Result<Option<(RpcHeader, usize)>, NvStatus> {
   301	    let Some(len) = q.receive(mem, elem)? else {
   302	        return Ok(None);
   303	    };
   304	    // Stock (`GspMsgQueueReceiveStatus`, `_kgspRpcDrainOneEvent`) validates only the element
   305	    // checksum and sequence; it never checks `header_version` or `signature` of what GSP
   306	    // sends. Neither does this: a strict decode would fail the boot on a header stock
   307	    // accepts. The length still bounds the payload.
   308	    let b = &elem[RPC_OFF..PAYLOAD_OFF];
   309	    let rd = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
   310	    let rpc = RpcHeader {
   311	        header_version: rd(0),
   312	        signature: rd(4),
   313	        length: rd(8),
   314	        function: rd(12),
   315	        rpc_result: rd(16),
   316	        rpc_result_private: rd(20),
   317	        sequence: rd(24),
   318	        cpu_rm_gfid: rd(28),
   319	    };
   320	    if (rpc.length as usize) < RPC_HEADER_BYTES {
   321	        return Err(NvStatus(0x25)); // NV_ERR_INVALID_DATA
   322	    }
   323	    Ok(Some((rpc, len.saturating_sub(PAYLOAD_OFF))))
   324	}
   325	
   539	/// `NV_PFALCON_FALCON_MAILBOX0` of GSP and the LibOS "processor suspended" flag
   540	/// (`INTERRUPT_PROCESSOR_SUSPENDED_VALUE`, `kernel_gsp_tu102.c`).
   541	const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
   542	const PROCESSOR_SUSPENDED: u32 = 0x8000_0000;
   543	/// GSP `NV_PRISCV_RISCV_CPUCTL` and its `HALTED` bit (4:4, ampere `dev_riscv_pri.h`).
   544	const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
   545	const CPUCTL_HALTED: u32 = 1 << 4;
   546	
   547	/// A register value that is real data: not all ones (dead bus / surprise removal) and not
   548	/// a PRI error code (`0xbadXXXXX`, the family stock's checked reads flag).
   549	pub const fn valid_reg_read(v: u32) -> bool {
   550	    v != u32::MAX && (v & 0xfff0_0000) != 0xbad0_0000
   551	}
   552	
   553	/// Idle-poll budgets (10 µs each) for [`unload_gsp_rm_r595`].
   554	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   555	pub struct R595UnloadPolls {
   556	    pub send: u32,
   557	    pub reply: u32,
   558	    pub suspend: u32,
   559	    pub halt: u32,
   560	}
   561	
   562	impl R595UnloadPolls {
   563	    /// Reply: `_issueRpcAndWait` grants `defaultus + defaultus / 2` (6 s with the Linux
   564	    /// graphics default); suspend and halt: `GPU_TIMEOUT_DEFAULT` (4 s).
   565	    pub const SILICON: Self = Self {
   566	        send: 100_000,
   567	        reply: 600_000,
   568	        suspend: 400_000,
   569	        halt: 400_000,
   570	    };
   571	}
   572	
   573	/// `kgspUnloadRm` (normal unload) for GSP-RM booted by FSP: `UNLOADING_GUEST_DRIVER`
   574	/// (`rpc_unloading_guest_driver_v1F_07` = {bInPMTransition 0, bGc6Entering 0, newLevel 0})
   575	/// sent with `_issueRpcAndWait` (header sequence `sequence`, the RPC counter), wait for
   576	/// its reply (events in between are dropped), `kgspWaitForProcessorSuspend_TU102`
   577	/// (`MAILBOX0 & 0x8000_0000`), then `kgspTeardown_GH100` (`kflcnWaitForHaltRiscv_GA102`:
   578	/// `CPUCTL.HALTED`). Stock logs the RPC failure but still waits; so does this.
   579	/// `halted` reports whether `HALTED` was observed, independent of the RPC outcome: only
   580	/// a halted core lets the caller hand its DMA buffers back.
   581	#[inline(never)]
   582	#[allow(clippy::too_many_arguments)]
   583	pub fn unload_gsp_rm_r595<H: SequencerHost>(
   584	    host: &mut H,
   585	    q: &mut GspRpcQueue,
   586	    mem: &mut (impl QueueMem + ?Sized),
   587	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   588	    st: &mut R595Rpc,
   589	    polls: R595UnloadPolls,
   590	) -> R595Unload {
   591	    // bInPMTransition, bGc6Entering, pad, newLevel. `_issueRpcAndWait`: refused without a
   592	    // send once fatal (RESET_REQUIRED), stock result mapping, first matching reply wins.
   593	    let payload = [0u8; 8];
   594	    let rpc_status = issue_rpc_and_wait_r595(
   595	        host,
   596	        q,
   597	        mem,
   598	        elem,
   599	        st,
   600	        func::UNLOADING_GUEST_DRIVER,
   601	        &payload,
   602	        polls.send,
   603	        polls.reply,
   604	    )
   605	    .map(|_| ());
   606	    // An all-ones read is a dead bus or PRI error, never a valid flag.
   607	    let mut suspended = false;
   608	    for _ in 0..polls.suspend.max(1) {
   609	        match host.read32(NV_PGSP_FALCON_MAILBOX0) {
   610	            Ok(v) if valid_reg_read(v) && v & PROCESSOR_SUSPENDED != 0 => {
   611	                suspended = true;
   612	                break;
   613	            }
   614	            Ok(_) => host.delay_us(10),
   615	            Err(_) => break,
   616	        }
   617	    }
   618	    let mut halted = false;
   619	    let mut halt_status = Err(NV_ERR_TIMEOUT);
   620	    for _ in 0..polls.halt.max(1) {
   621	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
   622	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
   623	                halted = true;
   825	    let (plen, result) = wait_reply_raw_r595(host, q, mem, elem, st, function, seq, reply_polls)?;
   826	    map_rpc_result(result)?;
   827	    Ok(plen)
   828	}
   829	
   830	/// `rpcRecvPoll(function, sequence)` without evaluating the reply's `rpc_result`:
   831	/// returns the payload length and the raw result.
   832	#[allow(clippy::too_many_arguments)]
   833	fn wait_reply_raw_r595<H: SequencerHost>(
   834	    host: &mut H,
   835	    q: &mut GspRpcQueue,
   836	    mem: &mut (impl QueueMem + ?Sized),
   837	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   838	    st: &mut R595Rpc,
   839	    function: u32,
   840	    seq: u32,
   841	    reply_polls: u32,
   842	) -> Result<(usize, u32), NvStatus> {
   843	    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, reply_polls);
   844	    let mut drain = 0u32;
   845	    let mut expired = false;
   846	    loop {
   847	        match recv_rpc_r595(q, mem, elem)? {
   848	            Some((rpc, plen)) => {
   849	                if rpc.function == function && rpc.sequence == seq {
   850	                    return Ok((plen, rpc.rpc_result));
   851	                }
   852	                if is_fatal_event(rpc.function) {
   853	                    st.fatal = true;
   854	                    return Err(NV_ERR_RESET_REQUIRED);
   855	                }
   856	                if expired {
   857	                    drain += 1;
   858	                    if drain >= FINAL_DRAIN_RECORDS {
   859	                        break;
   860	                    }
   861	                } else {
   862	                    expired = deadline.expired(host);
   863	                }
   864	            }
   865	            None => {
   866	                if expired {
   867	                    break;
   868	                }
   869	                if deadline.expired(host) {
   870	                    expired = true;
   871	                    continue;
   872	                }
   873	                host.delay_us(10);
   874	            }

exec
/bin/bash -lc "grep -nE 'bringup note 4753000[15]|dmesg' reports/blackwell-gb202-r595-attempt-serial.log | tail -40; nl -ba src/nvidia/src/gpu/gsp_fsp.rs | sed -n '453,540p'; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2560,2645p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
445:[    0.418788] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
447:[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
448:sh: can't open /[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
452:[    0.418788] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
454:[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
455:[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
   453	
   454	/// `NVDM_PAYLOAD_COT` (`#pragma pack(1)`), as `kfspPrepareBootCommands_GH100` fills it.
   455	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   456	pub struct CotPayload<'a> {
   457	    /// `pKernelFsp->cotPayloadVersion`: 2 on GB10x/GB20x, 1 on GH100.
   458	    pub version: u16,
   459	    pub gsp_fmc_sysmem_offset: u64,
   460	    pub frts_sysmem_offset: u64,
   461	    pub frts_sysmem_size: u32,
   462	    /// Offset from the end of FB.
   463	    pub frts_vidmem_offset: u64,
   464	    pub frts_vidmem_size: u32,
   465	    /// FMC image hash (48 bytes), public key and signature from the FMC bindata.
   466	    pub hash384: &'a [u8],
   467	    pub public_key: &'a [u8],
   468	    pub signature: &'a [u8],
   469	    /// `GSP_FMC_BOOT_PARAMS` bus address (`kfspGetGspBootArgs`, GSP-RM mode).
   470	    pub gsp_boot_args_sysmem_offset: u64,
   471	}
   472	
   473	/// `sizeof(NVDM_PAYLOAD_COT)`.
   474	pub const COT_PAYLOAD_BYTES: usize = 2 + 2 + 8 + 8 + 4 + 8 + 4 + 48 + 384 + 384 + 8;
   475	
   476	impl CotPayload<'_> {
   477	    pub fn encode(&self, out: &mut [u8; COT_PAYLOAD_BYTES]) -> Result<(), NvStatus> {
   478	        if self.hash384.len() != 48 || self.public_key.len() > 384 || self.signature.len() > 384 {
   479	            return Err(status::INVALID_ARGUMENT);
   480	        }
   481	        zero_bytes_novec(out);
   482	        let mut o = 0usize;
   483	        let mut put = |b: &[u8], len: usize| {
   484	            copy_bytes_novec(&mut out[o..o + b.len()], b);
   485	            o += len;
   486	        };
   487	        put(&self.version.to_le_bytes(), 2);
   488	        put(&(COT_PAYLOAD_BYTES as u16).to_le_bytes(), 2);
   489	        put(&self.gsp_fmc_sysmem_offset.to_le_bytes(), 8);
   490	        put(&self.frts_sysmem_offset.to_le_bytes(), 8);
   491	        put(&self.frts_sysmem_size.to_le_bytes(), 4);
   492	        put(&self.frts_vidmem_offset.to_le_bytes(), 8);
   493	        put(&self.frts_vidmem_size.to_le_bytes(), 4);
   494	        put(self.hash384, 48);
   495	        put(self.public_key, 384);
   496	        put(self.signature, 384);
   497	        put(&self.gsp_boot_args_sysmem_offset.to_le_bytes(), 8);
   498	        Ok(())
   499	    }
   500	}
   501	
   502	/// `GSP_DMA_TARGET`.
   503	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   504	#[repr(u32)]
   505	pub enum GspDmaTarget {
   506	    LocalFb = 0,
   507	    CoherentSystem = 1,
   508	    NoncoherentSystem = 2,
   509	}
   510	
   511	/// `sizeof(GSP_FMC_BOOT_PARAMS)` (natural alignment; checked by the oracle).
   512	pub const GSP_FMC_BOOT_PARAMS_BYTES: usize = 0x58;
   513	
   514	/// `GSP_FMC_BOOT_PARAMS` as `kgspSetupGspFmcArgs_GH100` fills it for a normal boot with no
   515	/// Confidential Computing, no NVLink proxy keys and no SPDM.
   516	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   517	pub struct GspFmcBootParams {
   518	    pub regkeys: u32,
   519	    pub wpr_meta_target: GspDmaTarget,
   520	    pub wpr_meta_size: u32,
   521	    pub wpr_meta_offset: u64,
   522	    pub libos_args_target: GspDmaTarget,
   523	    pub libos_args_offset: u64,
   524	}
   525	
   526	impl GspFmcBootParams {
   527	    /// Layout (595 `gspifpub.h`, verified by `tools/oracle_gsp_595.py`): initParams 0x00;
   528	    /// bootGspRmParams 0x08 {target, gspRmDescSize 0x0c, gspRmDescOffset 0x10,
   529	    /// wprCarveoutOffset 0x18, wprCarveoutSize 0x20, bIsGspRmBoot 0x24, bInstInSysMode 0x25};
   530	    /// gspRmParams 0x28 {target, bootArgsOffset 0x30}; gspSpdmParams 0x38; gspRmMemParams 0x4c.
   531	    pub fn encode(&self, out: &mut [u8; GSP_FMC_BOOT_PARAMS_BYTES]) {
   532	        zero_bytes_novec(out);
   533	        let mut put = |o: usize, b: &[u8]| copy_bytes_novec(&mut out[o..o + b.len()], b);
   534	        // initParams.regkeys
   535	        put(0x00, &self.regkeys.to_le_bytes());
   536	        // bootGspRmParams: target, gspRmDescSize, gspRmDescOffset, wprCarveoutOffset,
   537	        // wprCarveoutSize, bIsGspRmBoot, bInstInSysMode
   538	        put(0x08, &(self.wpr_meta_target as u32).to_le_bytes());
   539	        put(0x0c, &self.wpr_meta_size.to_le_bytes());
   540	        put(0x10, &self.wpr_meta_offset.to_le_bytes());
  2560	    }
  2561	    let layout = SharedQueueLayout::silicon_default();
  2562	    let mut ws = HeapWorkspace::allocate()?;
  2563	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2564	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2565	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2566	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2567	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2568	    if let Err(e) = prepared {
  2569	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2570	        return Err(e);
  2571	    }
  2572	
  2573	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2574	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2575	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2576	    // (stock marks it so), so the latch is set even though nothing was published.
  2577	    let admitted = (|| {
  2578	        let mut guard = unsafe { lease.lock_register_io() }?;
  2579	        let mut probe = R595Host {
  2580	            regs: &mut guard,
  2581	            reg_save_area: [0; 8],
  2582	        };
  2583	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2584	            &mut probe,
  2585	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2586	        )
  2587	        .map_err(|e| {
  2588	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2589	                r595_latch_recovery(gpu_id);
  2590	            }
  2591	            status_errno(e)
  2592	        })
  2593	    })();
  2594	    if let Err(e) = admitted {
  2595	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2596	        return Err(e);
  2597	    }
  2598	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2599	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2600	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2601	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2602	        return Err(-5);
  2603	    }
  2604	    let mut touched = false;
  2605	    let mut cot_sent = false;
  2606	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2607	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  2608	    let mut halted = false;
  2609	    let mut clock_boost = false;
  2610	    let res = (|| {
  2611	        let mut guard = unsafe { lease.lock_register_io() }?;
  2612	        {
  2613	            let mut probe = R595Host {
  2614	                regs: &mut guard,
  2615	                reg_save_area: [0; 8],
  2616	            };
  2617	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  2618	            let st = ws.as_mut();
  2619	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  2620	                &mut probe,
  2621	                &mut st.r595_fsp_pkt,
  2622	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2623	            );
  2624	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  2625	                clock_boost as u8;
  2626	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  2627	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  2628	                .map_err(status_errno)?;
  2629	        }
  2630	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  2631	            // An unreadable FB-size register must not size the WPR heap.
  2632	            match guard.read(a) {
  2633	                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
  2634	                _ => Err(NvStatus(0x40)),
  2635	            }
  2636	        })
  2637	        .map_err(status_errno)?;
  2638	        let state = ws.as_mut();
  2639	        let payload = payload_boot_dma(state)?;
  2640	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  2641	        let cfg = GspBootConfig {
  2642	            boot_id,
  2643	            fb_size,
  2644	            wpr_meta_dma: wpr.mapping.address,
  2645	            radix3_elf_dma: payload.0,

exec
/bin/bash -lc "S=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c; grep -nE 'OsErrorLog|OS_ERROR_LOG|preemptiveRemovalPreviousXid|kgspUnloadRm_IMPL' \""'$S"; nl -ba src/nvidia/src/gpu/gsp_boot_r595/tests.rs | sed -n '"'1477,1523p'; grep -Rn 'nv_rs_bringup_note(' kernel-open/nvidia --include='*.c' | head -18; ls -l reports/kernel-module-codegen-validation.json; head -c 1200 reports/kernel-module-codegen-validation.json" in /mnt/6tb/nvdriver
 succeeded in 0ms:
736:_kgspRpcOsErrorLog
763:            .preemptiveRemovalPreviousXid =
764:                rpc_params->preemptiveRemovalPreviousXid
1440:            case NV_VGPU_MSG_EVENT_OS_ERROR_LOG:
1475:        case NV_VGPU_MSG_EVENT_OS_ERROR_LOG:
1476:            _kgspRpcOsErrorLog(pGpu, pRpc);
5120:kgspUnloadRm_IMPL
  1477	        RPCS,
  1478	        &mut r.q,
  1479	        &mut r.cpu,
  1480	        &r.layout,
  1481	        &mut r.elem,
  1482	        POLLS,
  1483	        &mut step,
  1484	    );
  1485	    assert_eq!(res, Err(NvStatus(0x65)));
  1486	    assert_eq!(step, R595Step::WaitInitDone);
  1487	    let snap = r595_failure_snapshot(&mut r.host, step, NvStatus(0x65), &r.elem, &r.q);
  1488	    assert_eq!(snap[24], 1 << 16 | event::GSP_LOAD_EXEC_HS_BINARY);
  1489	    // The request itself has left the 4-deep history.
  1490	    assert!(!snap[20..24].contains(&event::GSP_LOAD_EXEC_HS_BINARY));
  1491	}
  1492	
  1493	#[test]
  1494	fn first_os_error_log_is_kept_for_the_failure_notes() {
  1495	    let mut r = rig(GspFirmwareChipFamily::Tu10x, 0, vec![]);
  1496	    let mut payload = vec![0u8; 16 + 0x100];
  1497	    payload[0..4].copy_from_slice(&79u32.to_le_bytes()); // exceptType (Xid)
  1498	    payload[16..16 + 11].copy_from_slice(b"GSP failure");
  1499	    let mut elem = Box::new([0u8; ELEMENT_BUF_BYTES]);
  1500	    let rpc = RpcHeader::request(event::OS_ERROR_LOG, payload.len() as u32, 0, 0);
  1501	    rpc.encode(&mut elem[RPC_OFF..PAYLOAD_OFF]).unwrap();
  1502	    elem[PAYLOAD_OFF..PAYLOAD_OFF + payload.len()].copy_from_slice(&payload);
  1503	    note_boot_event(&mut r.q, rpc, payload.len(), &elem);
  1504	    note_boot_event(&mut r.q, rpc, 0, &elem); // a second one does not overwrite
  1505	    let d = r.q.rpc_diag;
  1506	    assert_eq!(d[diag::OS_ERROR_COUNT], 2);
  1507	    assert_eq!(d[diag::OS_ERROR_EXCEPT], 79);
  1508	    let text: Vec<u8> = d[diag::OS_ERROR_TEXT..diag::OS_ERROR_TEXT + 3]
  1509	        .iter()
  1510	        .flat_map(|w| w.to_le_bytes())
  1511	        .collect();
  1512	    assert_eq!(&text[..11], b"GSP failure");
  1513	}
kernel-open/nvidia/gpu_owner.c:392:void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)
-rw-rw-r-- 1 darask darask 10126 Dec  4 09:59 reports/kernel-module-codegen-validation.json
{
  "passed": false,
  "checks": {
    "no_unresolved_private_or_Rust_runtime_symbols": true,
    "no_unsupported_GOT_relocations": false,
    "no_SIMD_x87_registers": true,
    "no_Rust_unwind_sections": true,
    "bounded_fixed_function_stack": true,
    "no_dynamic_RSP_subtraction": true,
    "no_RSP_redzone_reference": true,
    "endbr64_at_data_relocation_targets": true,
    "protocol_exports_present": true,
    "distinct_diagnostic_module_name": true,
    "no_PCI_aliases": true
  },
  "largest_conservative_function_stack_bytes": 1016,
  "ibt_gate_enforced": false,
  "functions_without_endbr": 1788,
  "endbr64_at_every_function_entry_informational": false,
  "data_relocations_to_code": 11028,
  "data_relocation_targets_without_endbr": 11028,
  "data_relocations_pointing_inside_a_function": 10772,
  "elf_machine": "Advanced Micro Devices X86-64",
  "object_sha256": "6429bfa635927b03c51745a87e0a4861708ffac22e777d8ac283df430a3d67b1",
  "module_sha256": "6a7c4f85be1b9280404cc4c5932c30cb25ae7dc7ba58e9f077dcd71c8efc4688",
  "undefined_kernel_symbols": [
    "                 U BUG_func",
    "                 U __SCT__might_resched",
    "                 U __SCT__preempt_schedule",
exec
/bin/bash -lc 'S=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; nl -ba "$S/src/kernel/gpu/gsp/kernel_gsp.c" | sed -n '"'736,788p;1420,1452p;5120,5235p'; grep -RnE 'bringup note.*\\||dmesg.*grep.*bringup' tools/vm run-attempt.sh tools/blackwell | head -40; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '38,95p'; grep -Rne '4753_00' src/nvidia/kernel | head -80" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "grep -inE 'got|memcpy|memset|memmove|panic|last_response|note_r595|boot_event' reports/kernel-module-codegen-validation.json; find . -name '*.ko' -o -name 'nv_rs_kernel.o' | head -60; nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '388,409p'; ls -la tools/blackwell | head -60" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   736	_kgspRpcOsErrorLog
   737	(
   738	    OBJGPU *pGpu,
   739	    OBJRPC *pRpc
   740	)
   741	{
   742	    RPC_PARAMS(os_error_log, _v17_00);
   743	
   744	    KernelRc      *pKernelRc = GPU_GET_KERNEL_RC(pGpu);
   745	    KernelChannel *pKernelChannel = NULL;
   746	    KernelFifo    *pKernelFifo = GPU_GET_KERNEL_FIFO(pGpu);
   747	    CHID_MGR      *pChidMgr;
   748	
   749	    if (rpc_params->chid != INVALID_CHID)
   750	    {
   751	        pChidMgr = kfifoGetChidMgr(pGpu, pKernelFifo, rpc_params->runlistId);
   752	        if (pChidMgr != NULL)
   753	        {
   754	            pKernelChannel = kfifoChidMgrGetKernelChannel(pGpu, pKernelFifo,
   755	                                                          pChidMgr,
   756	                                                          rpc_params->chid);
   757	        }
   758	    }
   759	
   760	    XidContext context = {
   761	        .xid       = rpc_params->exceptType,
   762	        .rootCause = {
   763	            .preemptiveRemovalPreviousXid =
   764	                rpc_params->preemptiveRemovalPreviousXid
   765	        }
   766	    };
   767	    pKernelRc->pPreviousChannelInError = pKernelChannel;
   768	    // Since this is an XID message passed from GSP-RM, don't send the message
   769	    // to OOB again as the GSP has done so already.
   770	    nvErrorLog2_va(pGpu, context, /* oobLogging */ NV_FALSE, "%s", rpc_params->errString);
   771	    pKernelRc->pPreviousChannelInError = NULL;
   772	}
   773	
   774	/*!
   775	 * Receives RPC events containing periodic perfmon utilization samples, passing them
   776	 * to GPUACCT for processing.
   777	 */
   778	static void
   779	_kgspRpcGpuacctPerfmonUtilSamples
   780	(
   781	    OBJGPU *pGpu,
   782	    OBJRPC *pRpc
   783	)
   784	{
   785	    OBJSYS *pSys = SYS_GET_INSTANCE();
   786	    GpuAccounting *pGpuAcct = SYS_GET_GPUACCT(pSys);
   787	    GPUACCT_GPU_INSTANCE_INFO *pGpuInstanceInfo = &pGpuAcct->gpuInstanceInfo[pGpu->gpuInstance];
   788	    RPC_PARAMS(gpuacct_perfmon_util_samples, _v1F_0E);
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
tools/blackwell/build_gb202_initramfs.sh:55:        dmesg | grep "bringup note 4753" || true
tools/blackwell/build_gb202_initramfs.sh:58:        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
tools/blackwell/build_gb202_initramfs.sh:63:        dmesg | grep "bringup note 4753" || true
    38	pub const RPC_RECV_TIMEOUT_US: u64 = 6_000_000;
    39	use nv_rs_abi::NvStatus;
    40	
    41	const NV_ERR_TIMEOUT: NvStatus = NvStatus(0x65);
    42	const RPC_OFF: usize = QUEUE_ELEMENT_HDR_SIZE as usize;
    43	const PAYLOAD_OFF: usize = RPC_OFF + RPC_HEADER_BYTES;
    44	/// Offset of an RPC payload in a received element.
    45	pub(crate) const PAYLOAD_OFF_PUB: usize = PAYLOAD_OFF;
    46	
    47	/// Bus addresses of the boot memory (all coherent sysmem).
    48	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    49	pub struct R595BootDma {
    50	    /// Bus address of the shared queue block's first page (`sharedMemPA` in RMARGS: the page
    51	    /// table GSP reads). With [`prepare_r595_boot_memory`] the block is contiguous; with
    52	    /// [`prepare_r595_boot_memory_paged`] each page has its own address.
    53	    pub queue_block: u64,
    54	    /// LibOS init-argument page (`LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX`).
    55	    pub libos_args: u64,
    56	    /// `RMARGS` page (`GSP_ARGUMENTS_CACHED`, 0x1000).
    57	    pub rmargs: u64,
    58	    /// Log buffers in `gsp_boot_args::log_regions` order; unused slots ignored.
    59	    pub logs: [u64; MAX_LOG_REGIONS],
    60	    /// 4 KiB RM state-monitor page (`kgspAllocRmStateMonitorBuffer`), 0 if none.
    61	    pub state_monitor: u64,
    62	}
    63	
    64	/// Fills the boot memory GSP-RM reaches through LibOS and sets up `q`, the CPU queue state
    65	/// (an out-parameter so the kernel can keep it in its heap workspace).
    66	/// `queue` is the zeroed shared block; `libos_page` / `rmargs_page` are the CPU images of
    67	/// those two pages for the caller to place at `dma.libos_args` / `dma.rmargs`. The log
    68	/// buffers are prepared separately with `gsp_boot_args::init_log_buffer`.
    69	#[inline(never)]
    70	#[allow(clippy::too_many_arguments)]
    71	pub fn prepare_r595_boot_memory(
    72	    family: GspFirmwareChipFamily,
    73	    layout: &SharedQueueLayout,
    74	    dma: &R595BootDma,
    75	    gpu_instance: u32,
    76	    queue: &mut (impl QueueMem + ?Sized),
    77	    libos_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
    78	    rmargs_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
    79	    q: &mut GspRpcQueue,
    80	) -> Result<(), NvStatus> {
    81	    let base = dma.queue_block;
    82	    prepare_r595_boot_memory_paged(
    83	        family,
    84	        layout,
    85	        dma,
    86	        gpu_instance,
    87	        queue,
    88	        libos_page,
    89	        rmargs_page,
    90	        q,
    91	        &|i| base + i * RM_PAGE_SIZE,
    92	    )
    93	}
    94	
    95	/// [`prepare_r595_boot_memory`] for a queue block whose pages are not contiguous
src/nvidia/kernel/gsp_bringup.rs:77:const NOTE_GSP_STAGE: u32 = 0x4753_0001;
src/nvidia/kernel/gsp_bringup.rs:78:const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
src/nvidia/kernel/gsp_bringup.rs:79:const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
src/nvidia/kernel/gsp_bringup.rs:80:const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
src/nvidia/kernel/gsp_bringup.rs:81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
src/nvidia/kernel/gsp_bringup.rs:83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
src/nvidia/kernel/gsp_bringup.rs:86:const NOTE_GSP_STATIC_INFO: u32 = 0x4753_0020;
src/nvidia/kernel/gsp_bringup.rs:88:const NOTE_GB20X_DIAG: u32 = 0x4753_0010;
src/nvidia/kernel/gsp_bringup.rs:2449:const NOTE_R595_FAILURE: u32 = 0x4753_0030;
src/nvidia/kernel/gsp_bringup.rs:2480:const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;

 succeeded in 0ms:
5:    "no_unsupported_GOT_relocations": false,
40:    "                 U __fortify_panic",
133:    "                 U memcpy",
./target/vm-module/nv_rs_edu_test.ko
./target/vm-gb202/root/nvidia_rs.ko
./target/vm/root/test.ko
./kernel-open/nvidia_rs.ko
./kernel-open/nvidia_rs_drm.ko
./kernel-open/nvidia_rs_peermem.ko
./kernel-open/nvidia_rs_modeset.ko
   388	        owner->runtime_parked = false;
   389	    }
   390	    mutex_unlock(&owner->runtime_lock);
   391	}
   392	void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)
   393	{
   394	    dev_info(nv_rs_pci_device(pci), "bringup note %08x %08x\n", code, value);
   395	}
   396	void nv_rs_hardware_inventory_log(struct nv_rs_pci *pci, u32 offset, u32 value)
   397	{
   398	    dev_info(nv_rs_pci_device(pci), "inventory %06x %08x\n", offset, value);
   399	}
   400	void nv_rs_hardware_inventory_firmware(struct nv_rs_pci *pci, int error, u32 records, u32 bytes)
   401	{
   402	    if (error)
   403	        dev_info(nv_rs_pci_device(pci), "inventory firmware container unavailable: %d\n", error);
   404	    else
   405	        dev_info(nv_rs_pci_device(pci), "inventory firmware container: %u records, %u bytes\n",
   406	                 records, bytes);
   407	}
   408	/* Process context. The loader owns the buffer until the matching release. */
   409	int nv_rs_firmware_request(struct nv_rs_pci *pci, const char *name, const u8 **data,
total 132
drwxrwxr-x 2 darask darask  4096 Dec  4 10:13 .
drwxrwxr-x 4 darask darask 36864 Dec  4 10:16 ..
-rw-rw-r-- 1 darask darask   774 Dec  3 05:59 build.sh
-rw-rw-r-- 1 darask darask  5047 Dec  4 06:22 build_gb202_initramfs.sh
-rw-rw-r-- 1 darask darask  3589 Dec  3 16:49 compare.py
-rw-rw-r-- 1 darask darask  4136 Dec  4 10:13 decode_r595_notes.py
-rw-rw-r-- 1 darask darask  1865 Dec  3 06:02 gpu_busy.c
-rw-rw-r-- 1 darask darask  5581 Dec  3 05:59 h2d_sweep.c
-rw-rw-r-- 1 darask darask  2691 Dec  2 11:50 hymt3_bench.py
-rw-rw-r-- 1 darask darask  2513 Dec  3 17:10 link_watch.sh
-rw-rw-r-- 1 darask darask 14139 Dec  2 10:56 llm_driver_bench.c
-rw-rw-r-- 1 darask darask   790 Dec  2 10:55 llm_kernels.cu
-rw-rw-r-- 1 darask darask  5185 Dec  3 17:11 rerun_after_iommu_pt.sh
-rw-rw-r-- 1 darask darask 12886 Dec  4 06:22 vfio_gb202_plan.py

exec
/bin/bash -lc "nm -C kernel-open/nvidia_rs.ko | grep -E 'note_r595_failure|last_response_fields|note_boot_event' | head -35; nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_global_enums.h | grep -E 'PFM_REQ_HNDLR_STATE_SYNC_CALLBACK|UNLOADING_GUEST_DRIVER' " in /mnt/6tb/nvdriver
 succeeded in 0ms:
    57	    X(RM, UNLOADING_GUEST_DRIVER,                                 47)
   278	    E(PFM_REQ_HNDLR_STATE_SYNC_CALLBACK,                      0x101a)

exec
/bin/bash -lc "stat -c '%y %n' kernel-open/nvidia_rs.ko src/nvidia/kernel/gsp_bringup.rs src/nvidia/src/gpu/gsp_boot_r595.rs src/nvidia/src/gpu/gsp_fsp.rs; ls -l kernel-open/nvidia/*rust*; find target -name '*rust*.o' | head -50; grep -nE 'GOT|memcpy|no_unsupported|--object|--report|default=' tools/check_kernel_module.py | tail -45" in /mnt/6tb/nvdriver
 succeeded in 0ms:
2026-12-04 10:15:45.685198819 +0900 kernel-open/nvidia_rs.ko
2026-12-04 10:15:35.369098019 +0900 src/nvidia/kernel/gsp_bringup.rs
2026-12-04 10:12:51.519366939 +0900 src/nvidia/src/gpu/gsp_boot_r595.rs
2026-12-04 10:11:53.859825688 +0900 src/nvidia/src/gpu/gsp_fsp.rs
-rw-rw-r-- 1 darask darask 12722896 Dec  4 10:15 kernel-open/nvidia/nv-rust.o_binary
-rw-rw-r-- 1 darask darask  3690224 Dec  4 10:15 kernel-open/nvidia/rust-core.o
target/vm-module/rust_backing.o
42:checks={'no_unresolved_private_or_Rust_runtime_symbols':not re.search(r'\b(?:nv_rs_|_RNv|_ZN|__rust_|rust_eh_personality)',undefined),'no_unsupported_GOT_relocations':'GOT'not in relocs,'no_SIMD_x87_registers':not re.search(r'%(?:[xyz]mm\d+|mm\d+|st(?:\(|\b))',assembly),'no_Rust_unwind_sections':not re.search(r'\.eh_frame|\.gcc_except_table',sections),'bounded_fixed_function_stack':max(frames.values(),default=0)<=1024,'no_dynamic_RSP_subtraction':not re.search(r'\bsub\s+%[^,]+,%rsp',assembly),'no_RSP_redzone_reference':not re.search(r'-0x[\da-f]+\(%rsp\)',assembly),'endbr64_at_data_relocation_targets':True if not ibt_enforced else all(i=='endbr64' and a==0 for _,a,i in data_relocs),'protocol_exports_present':all('nv_rs_'+s in symbols for s in ['protocol_version','gpu_capabilities','event_selftest','gpu_prepare_owned','gpu_set_probe_identity','gpu_registry_publish','gpu_registry_retire','sysmem_prepare','sysmem_close']),'distinct_diagnostic_module_name':run('modinfo','-F','name',str(module)).strip()=='nvidia_rs','no_PCI_aliases':not run('modinfo','-F','alias',str(module)).strip()}
43:report={'passed':all(checks.values()),'checks':checks,'largest_conservative_function_stack_bytes':max(frames.values(),default=0),'ibt_gate_enforced':ibt_enforced,'functions_without_endbr':sum(1 for v in first_instr.values() if v!='endbr64'),'endbr64_at_every_function_entry_informational':bool(first_instr) and all(v=='endbr64' for v in first_instr.values()),'data_relocations_to_code':len(data_relocs),'data_relocation_targets_without_endbr':sum(1 for _,a,i in data_relocs if i!='endbr64'),'data_relocations_pointing_inside_a_function':sum(1 for _,a,_ in data_relocs if a!=0),'elf_machine':re.search(r'Machine:\s+(.*)',machine).group(1).strip(),'object_sha256':hashlib.sha256(obj.read_bytes()).hexdigest(),'module_sha256':hashlib.sha256(module.read_bytes()).hexdigest(),'undefined_kernel_symbols':undefined.splitlines(),'scope':'Static codegen/export checks for the current diagnostic module only. Per-function stack accounting is not a full call-chain proof; this does not prove GPU initialization, CUDA, hardware ownership or parity.'}

exec
/bin/bash -lc "nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '43,66p'; ls -l kernel-open/nvidia_rs.ko; grep -n 'fn status_errno' -A30 src/nvidia/kernel/gsp_bringup.rs; grep -n 'COT' src/nvidia/src/gpu/gsp_fsp/tests.rs | tail -15" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    43	bdf=""
    44	for d in /sys/bus/pci/devices/*; do
    45	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
    46	done
    47	if [ -z "\$bdf" ]; then
    48	    echo GB202_R595_NO_GPU
    49	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
    50	    node=/dev/nvidia-rs-\$bdf
    51	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
    52	    if [ -c \$node ]; then
    53	        # The single first-open; its result is reported, never retried.
    54	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
    55	        dmesg | grep "bringup note 4753" || true
    56	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    57	        # Literal match (-F): the BDF's dots are not wildcards.
    58	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
    59	            verdict=PASS
    60	        fi
    61	    else
    62	        echo GB202_R595_NO_NODE
    63	        dmesg | grep "bringup note 4753" || true
    64	    fi
    65	else
    66	    echo GB202_R595_INSMOD_FAIL
-rw-rw-r-- 1 darask darask 8160256 Dec  4 10:15 kernel-open/nvidia_rs.ko
2026:fn status_errno(status: NvStatus) -> i32 {
2027-    match status {
2028-        NvStatus::OK => 0,
2029-        NvStatus::NOT_SUPPORTED => -95,
2030-        NvStatus::INVALID_ARGUMENT => -22,
2031-        NvStatus(0x65) => -110, // ETIMEDOUT
2032-        _ => -5,
2033-    }
2034-}
2035-
2036-/// Returns `true` when `boot_id` identifies a Turing–Blackwell GSP-RM architecture.
2037-pub const fn is_gsp_rm_arch(boot_id: &BootId) -> bool {
2038-    match boot_id.arch_family() {
2039-        Some(family) => family.uses_gsp_rm(),
2040-        None => false,
2041-    }
2042-}
2043-
2044-/// The R595 shared queue block, reached word by word (`read/write_shared_word`) and entry
2045-/// by entry (`read/write_backing`): GSP writes other parts of the same coherent block
2046-/// concurrently, so it is never copied wholesale.
2047-struct DmaQueueMem<'a> {
2048-    dma: &'a mut LinuxDma,
2049-    /// The contiguous block, or `None` when the block is `pages`.
2050-    buf: Option<&'a DmaBuffer>,
2051-    pages: &'a [Option<DmaBuffer>],
2052-    len: usize,
2053-}
2054-
2055-impl DmaQueueMem<'_> {
2056-    /// The buffer holding byte `off` and the offset inside it.
174:pub(crate) fn sample_cot() -> [u8; COT_PAYLOAD_BYTES] {
190:    let mut out = [0u8; COT_PAYLOAD_BYTES];
199:    assert_eq!(nvdm_header(NVDM_TYPE_COT), 0x1410_de7e);
201:    assert_eq!(nvdm_to_seid(NVDM_TYPE_COT), 0);
202:    assert_eq!(COT_PAYLOAD_BYTES, 860);
210:    send_and_read(&mut fsp, &cot, NVDM_TYPE_COT, &mut pkt, POLLS).unwrap();
211:    assert_eq!(fsp.nvdm_type, NVDM_TYPE_COT);
213:    assert_eq!(&fsp.msg[..COT_PAYLOAD_BYTES], &cot[..]);
240:            send_and_read(&mut fsp, &[1, 2, 3], NVDM_TYPE_COT, &mut pkt, POLLS),
252:        send_message(&mut fsp, &[0; 16], NVDM_TYPE_COT, &mut pkt, POLLS),
281:            NVDM_TYPE_COT
301:    let mut cot = [0u8; COT_PAYLOAD_BYTES];
341:    send_and_read(&mut fsp, &[1, 2, 3], NVDM_TYPE_COT, &mut pkt, POLLS).unwrap();
347:            u32::from(NVDM_TYPE_COT),
352:    let _ = send_and_read(&mut fsp, &[1], NVDM_TYPE_COT, &mut pkt, POLLS);

exec
/bin/bash -lc "cat tools/check_kernel_module.py | head -52; nm kernel-open/nvidia/nv-rust.o_binary | grep -E 'note_r595_failure|last_response_fields|note_boot_event' | head -30; readelf -Wr kernel-open/nvidia/nv-rust.o_binary | grep -Em 12 'GOT| (memset|memmove|memcpy) '" in /mnt/6tb/nvdriver
 exited 1 in 0ms:
#!/usr/bin/env python3
"""Check the built diagnostic module before any load; no hardware access."""
import hashlib,json,os,re,subprocess
from pathlib import Path
root=Path(__file__).resolve().parents[1]
obj=root/'kernel-open/nvidia/nv-rust.o_binary';module=root/'kernel-open/nvidia_rs.ko'
def run(*args):return subprocess.check_output(args,text=True,env={**os.environ,'LC_ALL':'C'})  # binutils output is localized otherwise
assembly=run('objdump','-dr',str(obj));relocs=run('readelf','-rW',str(module));sections=run('readelf','-SW',str(obj));symbols=run('nm','--defined-only',str(obj));undefined=run('nm','-u',str(module));frames={};fn='';first_instr={};instr_at={};fn_entries=set();cur='';entry=False;machine=run('readelf','-h',str(obj));x86_64='X86-64' in machine
for line in assembly.splitlines():
 m=re.match(r'^Disassembly of section (\S+):',line)
 if m:cur=m[1]
 m=re.search(r'^([0-9a-f]+) <(.+)>:$',line)
 if m:fn=m[2];entry=True
 m=re.match(r'^\s+([0-9a-f]+):\t',line)
 if m:instr=line.split('\t')[-1].strip().split()[0];instr_at[(cur,m[1])]=instr
 if entry and m:first_instr[fn]=instr;fn_entries.add((cur,m[1]));entry=False
 m=re.search(r'\bsub\s+\$0x([0-9a-f]+),%rsp',line)
 if m:frames[fn]=frames.get(fn,0)+int(m[1],16)
 if re.search(r'\bpush\s',line):frames[fn]=frames.get(fn,0)+8
data_sections=set();code_sections=set()
for line in sections.splitlines():
 m=re.match(r'\s+\[\s*(\d+)\]\s+(\S+)\s+\S+\s+([0-9a-f]+)\s+([0-9a-f]+)\s+([0-9a-f]+)\s+\S+\s+(\S+)\s',line)
 if m and 'A' in m.group(6):(data_sections if 'X' not in m.group(6) else code_sections).add(m.group(2))
data_relocs=[];sec=''
for line in run('readelf','-rW',str(obj)).splitlines():
 m=re.search(r"Relocation section '([^']+)'",line)
 if m:sec=m[1];continue
 p=line.split()
 if not sec or not re.match(r'^[0-9a-f]{12,16}$',p[0] if p else ''):continue
 base='.'+sec[len('.rela.'):]
 if base not in data_sections or len(p)<5:continue
 name=p[4].split('+')[0];off=int(p[4].split('+')[1],16) if '+' in p[4] else int(p[-1],16) if len(p)>6 else 0
 key=(name,format(off,'x')) if name in code_sections else None
 if key and key in instr_at:
  data_relocs.append((key,0 if key in fn_entries else 1,instr_at[key]))
 else:
  target=name if name in first_instr else (name[len('.text.'):] if name.startswith('.text.') and name[len('.text.'):] in first_instr else None)
  if target:data_relocs.append((target,off,first_instr[target]))
kcfg=Path(os.environ.get('KERNEL_OUTPUT',f"/lib/modules/{os.uname().release}/build"))/'.config'
ibt_cfg=os.environ.get('NV_RS_KERNEL_IBT')=='1' or (kcfg.exists() and 'CONFIG_X86_KERNEL_IBT=y' in kcfg.read_text(errors='ignore'))
ibt_enforced=x86_64 and (ibt_cfg or any(v=='endbr64' for v in first_instr.values()))
checks={'no_unresolved_private_or_Rust_runtime_symbols':not re.search(r'\b(?:nv_rs_|_RNv|_ZN|__rust_|rust_eh_personality)',undefined),'no_unsupported_GOT_relocations':'GOT'not in relocs,'no_SIMD_x87_registers':not re.search(r'%(?:[xyz]mm\d+|mm\d+|st(?:\(|\b))',assembly),'no_Rust_unwind_sections':not re.search(r'\.eh_frame|\.gcc_except_table',sections),'bounded_fixed_function_stack':max(frames.values(),default=0)<=1024,'no_dynamic_RSP_subtraction':not re.search(r'\bsub\s+%[^,]+,%rsp',assembly),'no_RSP_redzone_reference':not re.search(r'-0x[\da-f]+\(%rsp\)',assembly),'endbr64_at_data_relocation_targets':True if not ibt_enforced else all(i=='endbr64' and a==0 for _,a,i in data_relocs),'protocol_exports_present':all('nv_rs_'+s in symbols for s in ['protocol_version','gpu_capabilities','event_selftest','gpu_prepare_owned','gpu_set_probe_identity','gpu_registry_publish','gpu_registry_retire','sysmem_prepare','sysmem_close']),'distinct_diagnostic_module_name':run('modinfo','-F','name',str(module)).strip()=='nvidia_rs','no_PCI_aliases':not run('modinfo','-F','alias',str(module)).strip()}
report={'passed':all(checks.values()),'checks':checks,'largest_conservative_function_stack_bytes':max(frames.values(),default=0),'ibt_gate_enforced':ibt_enforced,'functions_without_endbr':sum(1 for v in first_instr.values() if v!='endbr64'),'endbr64_at_every_function_entry_informational':bool(first_instr) and all(v=='endbr64' for v in first_instr.values()),'data_relocations_to_code':len(data_relocs),'data_relocation_targets_without_endbr':sum(1 for _,a,i in data_relocs if i!='endbr64'),'data_relocations_pointing_inside_a_function':sum(1 for _,a,_ in data_relocs if a!=0),'elf_machine':re.search(r'Machine:\s+(.*)',machine).group(1).strip(),'object_sha256':hashlib.sha256(obj.read_bytes()).hexdigest(),'module_sha256':hashlib.sha256(module.read_bytes()).hexdigest(),'undefined_kernel_symbols':undefined.splitlines(),'scope':'Static codegen/export checks for the current diagnostic module only. Per-function stack accounting is not a full call-chain proof; this does not prove GPU initialization, CUDA, hardware ownership or parity.'}
(root/'reports/kernel-module-codegen-validation.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps({'passed':report['passed'],'checks':checks,'largest_stack':report['largest_conservative_function_stack_bytes'],'functions_without_endbr':report['functions_without_endbr'],'data_relocations_to_code':report['data_relocations_to_code'],'data_relocation_targets_without_endbr':report['data_relocation_targets_without_endbr'],'data_relocations_pointing_inside_a_function':report['data_relocations_pointing_inside_a_function']}));raise SystemExit(0 if report['passed']else 1)

exec
/bin/bash -lc "python3 -B tools/blackwell/decode_r595_notes.py /dev/stdin <<'EOF'
bringup note 47530022 00000025
bringup note 47530005 80000065
bringup note 47530006 00000002
EOF
python3 -B tools/blackwell/decode_r595_notes.py /dev/stdin <<'EOF'
bringup note 47530051 00000001
bringup note 47530054 44434241
bringup note 47530056 4c4b4a49
EOF" in /mnt/6tb/nvdriver
 succeeded in 0ms:
stages: []
unload/teardown notes: 0x80000065
unload state (b0 halted, b1 suspended): 0x00000002
stages: []
unload/teardown notes: 
-- boot events --
  OS_ERROR_LOG count 1, exceptType/Xid 0, prev Xid 0
  first error text: 'ABCD'

exec
/bin/bash -lc "readelf -rW kernel-open/nvidia_rs.ko | grep -m 4 GOT; nm -u kernel-open/nvidia/nv-rust.o_binary | grep -E ' (memcpy|memset|memmove)"'$'"'; nm kernel-open/nvidia/nv-rust.o_binary | head -30; grep -n '0x101a\\|PFM_REQ_HNDLR_STATE_SYNC_CALLBACK' src/nvidia/src/gpu/gsp_rpc.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
0000000000000000 t _RINvMNtCsasxyZCYDw83_12nv_rs_kernel11pf_softwareNtB3_10PfSoftware10with_imageNtNtNtCs4wok82BDgti_10nv_rs_core3gpu5stage6SanityNCNCNvXse_NtB5_13adapter_startNtB2a_10StageOwnerNtB1f_8Services6sanity00EB5_
0000000000000000 t _RINvMNtCsasxyZCYDw83_12nv_rs_kernel11pf_softwareNtB3_10PfSoftware10with_imageNtNtNtNtCs4wok82BDgti_10nv_rs_core3gpu5timer4init9SelectionNCNCNvNtB5_13adapter_start17timer_init_locked00EB5_
0000000000000000 t _RINvMNtCsasxyZCYDw83_12nv_rs_kernel11pf_softwareNtB3_10PfSoftware10with_imageTbbbbmmmENCNCNvMsd_NtB5_13adapter_startNtB1w_10StageOwner12run_pre_init00EB5_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu14thread_timeoutNtB3_4Node10initializeINtNtCsasxyZCYDw83_12nv_rs_kernel10scheduling14ThreadServicesNtNtB1i_13adapter_start22UnavailableDiagnosticsEEB1i_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space10drop_levelNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB1b_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space10invalidateNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB1b_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space10levels_forNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB1b_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space10map_systemNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB1b_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space10unmap_keptNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB1b_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space19instance_block_initNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB1k_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space5levelNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB15_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space5unmapNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB15_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space7entriesNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB17_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space8bar2_mapNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB18_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3mmu6praminNtB3_6Window6selectINtNtB5_10bar2_setup4Bar0NtNtCsasxyZCYDw83_12nv_rs_kernel13adapter_start6Bar2IoEEB1u_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3mmu6praminNtB3_6Window7currentINtNtB5_10bar2_setup4Bar0NtNtCsasxyZCYDw83_12nv_rs_kernel13adapter_start6Bar2IoEEB1v_
0000000000000000 t _RINvMs0_NtCsasxyZCYDw83_12nv_rs_kernel15timeout_runtimeINtB6_9OperationNtNtB8_15device_software14PinnedIdentityE9with_datamNCNCNvNtB8_13adapter_start12bar2_bringups_00EB8_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core3gpu17gv100_irq_serviceNtB6_20StormGuardedServicer14thread_serviceNtNtCsasxyZCYDw83_12nv_rs_kernel12rmapi_engine10LiveEngineEB1I_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core3mmu12engine_cacheINtB6_11EngineCacheKj16_E8discoverNtNtCsasxyZCYDw83_12nv_rs_kernel3gpu18LockedGpuRegistersEB1u_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core5rmapi6clientNtB6_9ShareList13set_inheritedNCINvMs0_NtB8_6serverINtB1q_6ServerKj0_KB1R_NtNtNtCsasxyZCYDw83_12nv_rs_kernel10rmapi_node12kernel_alloc11KernelAllocE7controlINtNtB8_3gpu5BoundKB1R_B1Z_ENtNtB8_4node8NoSystemE0EB25_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core5rmapi6serverINtB6_6ServerKj0_KB11_NtNtNtCsasxyZCYDw83_12nv_rs_kernel10rmapi_node12kernel_alloc11KernelAllocE11free_clientINtNtB8_3gpu5BoundKB11_B19_EEB1f_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core5rmapi6serverINtB6_6ServerKj0_KB11_NtNtNtCsasxyZCYDw83_12nv_rs_kernel10rmapi_node12kernel_alloc11KernelAllocE14destroy_listedINtNtB8_3gpu5BoundKB11_B19_EEB1f_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core5rmapi6serverINtB6_6ServerKj0_KB11_NtNtNtCsasxyZCYDw83_12nv_rs_kernel10rmapi_node12kernel_alloc11KernelAllocE14update_pendingINtNtB8_3gpu5BoundKB11_B19_EEB1f_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core5rmapi6serverINtB6_6ServerKj0_KB11_NtNtNtCsasxyZCYDw83_12nv_rs_kernel10rmapi_node12kernel_alloc11KernelAllocE16build_free_orderINtNtB8_3gpu5BoundKB11_B19_EEB1f_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core5rmapi6serverINtB6_6ServerKj0_KB11_NtNtNtCsasxyZCYDw83_12nv_rs_kernel10rmapi_node12kernel_alloc11KernelAllocE4freeINtNtB8_3gpu5BoundKB11_B19_EEB1f_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core5rmapi6serverINtB6_6ServerKj0_KB11_NtNtNtCsasxyZCYDw83_12nv_rs_kernel10rmapi_node12kernel_alloc11KernelAllocE5allocINtNtB8_3gpu5BoundKB11_B19_EEB1f_
0000000000000000 t _RINvMs1_NtCsasxyZCYDw83_12nv_rs_kernel12thread_stateNtB6_8Registry5enterINtNtB8_10scheduling14ThreadServicesNtNtB8_13adapter_start22UnavailableDiagnosticsEEB8_
0000000000000000 t _RINvMs1_NtNtCs4wok82BDgti_10nv_rs_core3gpu8gsp_msgqNtB6_12MsgqEndpoint16rx_mark_consumedNtNtCsasxyZCYDw83_12nv_rs_kernel11gsp_bringup11DmaQueueMemEB1s_
0000000000000000 t _RINvMs1_NtNtCs4wok82BDgti_10nv_rs_core3mmu10bar1_setupNtB6_5Space10invalidateNtNtCsasxyZCYDw83_12nv_rs_kernel12bar1_bringup6Bar1IoEB1h_
0000000000000000 t _RINvMs1_NtNtCs4wok82BDgti_10nv_rs_core3mmu10bar1_setupNtB6_5Space12block_offsetNtNtCsasxyZCYDw83_12nv_rs_kernel12bar1_bringup6Bar1IoEB1j_
206:    pub const PFM_REQ_HNDLR_STATE_SYNC_CALLBACK: u32 = 0x101a;

codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| Medium | The FSP offsets are correct. The packed MCTP header is 7 bytes, the NVDM type is at byte 7, and the three `u32` fields start at 8, 12 and 16. `&*bootstrap.pkt` safely borrows the buffer. A validated COT reply stays there until the snapshot, but a COT receive timeout leaves the **outgoing request** there. The notes then print the FMC DMA address as `commandNvdmType` and `errorCode`. An earlier failure can leave a clock-boost packet. | [Stock MCTP header:27](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/gpu/fsp/kern_fsp_cot_payload.h:27), [stock response parser:528](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:528), [send/wait/read:383](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_fsp.rs:383), [COT address:489](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_fsp.rs:489), [note emission:2468](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2468) | Capture the fields inside `read_response` after type and length validation, before mapping `errorCode`. Emit COT notes only for a captured reply identifying COT. This preserves genuine FSP error replies. |
| Medium | The decoder hides the primary boot error when post-init and unload both fail. The kernel correctly preserves the post-init status in `0x47530022` and returns it first, consistent with stock. The decoder prints only the unload outcome. Its state bits are correct. `0x47530005` carries the combined unload result and can report a halt failure after a successful RPC. | [Post-init status:2778](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2778), [state and precedence:2816](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2816), [combined result:637](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:637), [decoder:49](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:49), [stock init:5060](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5060) | Decode `0x47530022` as the primary post-init failure and label `0x47530005` as the unload result. Keep the kernel return ordering. |
| Low | The `OS_ERROR_LOG` offsets **0, 4, 16** and the 20-word note range **`0x47530050`–`0x47530063`** match. The copy is bounded, but it logs bytes past the first NUL, while stock prints `errString` with `%s`. A short payload also loses its final 1–3 text bytes because the reader requires a complete word. | [Stock layout:1622](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:1622), [stock logging:770](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:770), [text capture:473](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:473), [note emission:2475](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2475) | Pack available bytes up to the first NUL or 64 bytes, zero-padding the remaining note bytes. |
| Low | The decoder double-counts real log output. On the supplied attempt it prints stages `[1, 2, 1, 2]` and two `dead0001` verdicts. The second pair has the same kernel timestamps as the first. | [Decoder:40](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:40), [console records:445](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:445), [dmesg replay:452](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:452) | Deduplicate replayed records by kernel timestamp, BDF, note ID and value. Preserve genuine repeated stages. |
| Low | The listed function IDs and snapshot indices match. On partial logs, however, the decoder substitutes zero for missing event words, which can fabricate Xid `0` or terminate the text early. It also omits the boot event `PFM_REQ_HNDLR_STATE_SYNC_CALLBACK` (`0x101a`) from its name map. | [Decoder IDs:28](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:28), [missing-word handling:69](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:69), [snapshot order:1032](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:1032), [stock event ID:278](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_global_enums.h:278) | Keep missing words distinct from zero, mark incomplete text at the first gap, and add the `0x101a` label. |
tokens used
88,267
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| Medium | The FSP offsets are correct. The packed MCTP header is 7 bytes, the NVDM type is at byte 7, and the three `u32` fields start at 8, 12 and 16. `&*bootstrap.pkt` safely borrows the buffer. A validated COT reply stays there until the snapshot, but a COT receive timeout leaves the **outgoing request** there. The notes then print the FMC DMA address as `commandNvdmType` and `errorCode`. An earlier failure can leave a clock-boost packet. | [Stock MCTP header:27](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/gpu/fsp/kern_fsp_cot_payload.h:27), [stock response parser:528](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:528), [send/wait/read:383](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_fsp.rs:383), [COT address:489](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_fsp.rs:489), [note emission:2468](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2468) | Capture the fields inside `read_response` after type and length validation, before mapping `errorCode`. Emit COT notes only for a captured reply identifying COT. This preserves genuine FSP error replies. |
| Medium | The decoder hides the primary boot error when post-init and unload both fail. The kernel correctly preserves the post-init status in `0x47530022` and returns it first, consistent with stock. The decoder prints only the unload outcome. Its state bits are correct. `0x47530005` carries the combined unload result and can report a halt failure after a successful RPC. | [Post-init status:2778](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2778), [state and precedence:2816](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2816), [combined result:637](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:637), [decoder:49](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:49), [stock init:5060](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5060) | Decode `0x47530022` as the primary post-init failure and label `0x47530005` as the unload result. Keep the kernel return ordering. |
| Low | The `OS_ERROR_LOG` offsets **0, 4, 16** and the 20-word note range **`0x47530050`–`0x47530063`** match. The copy is bounded, but it logs bytes past the first NUL, while stock prints `errString` with `%s`. A short payload also loses its final 1–3 text bytes because the reader requires a complete word. | [Stock layout:1622](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:1622), [stock logging:770](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:770), [text capture:473](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:473), [note emission:2475](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2475) | Pack available bytes up to the first NUL or 64 bytes, zero-padding the remaining note bytes. |
| Low | The decoder double-counts real log output. On the supplied attempt it prints stages `[1, 2, 1, 2]` and two `dead0001` verdicts. The second pair has the same kernel timestamps as the first. | [Decoder:40](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:40), [console records:445](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:445), [dmesg replay:452](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:452) | Deduplicate replayed records by kernel timestamp, BDF, note ID and value. Preserve genuine repeated stages. |
| Low | The listed function IDs and snapshot indices match. On partial logs, however, the decoder substitutes zero for missing event words, which can fabricate Xid `0` or terminate the text early. It also omits the boot event `PFM_REQ_HNDLR_STATE_SYNC_CALLBACK` (`0x101a`) from its name map. | [Decoder IDs:28](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:28), [missing-word handling:69](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:69), [snapshot order:1032](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:1032), [stock event ID:278](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_global_enums.h:278) | Keep missing words distinct from zero, mark incomplete text at the first gap, and add the `0x101a` label. |
total 156
-rw-rw-r-- 1 darask darask  6091 Dec  2 10:56 CODE_OF_CONDUCT.md
-rw-rw-r-- 1 darask darask  1007 Dec  2 10:56 CONTRIBUTING.md
-rw-rw-r-- 1 darask darask 19391 Dec  2 10:56 COPYING
-rw-rw-r-- 1 darask darask  2909 Dec  2 10:56 Makefile
-rw-rw-r-- 1 darask darask 71016 Dec  2 10:56 README.md
-rw-rw-r-- 1 darask darask  1015 Dec  2 10:56 SECURITY.md
drwxrwxr-x 8 darask darask  4096 Dec  2 10:56 kernel-open
drwxrwxr-x 2 darask darask  4096 Dec  2 10:56 nouveau
-rwxrwxr-x 1 darask darask  2577 Dec  2 10:56 nv-compiler.sh
drwxrwxr-x 5 darask darask  4096 Dec  2 10:56 src
-rw-rw-r-- 1 darask darask 22512 Dec  2 10:56 utils.mk
-rw-rw-r-- 1 darask darask   317 Dec  2 10:56 version.mk
#!/usr/bin/env python3
"""Decode the R595 bring-up notes (`bringup note 4753xxxx vvvvvvvv`) of a GB202 attempt log.

    decode_r595_notes.py reports/blackwell-gb202-r595-attempt-serial.log

Read-only. Each note appears twice in an attempt log (console + the guest's dmesg grep);
the first occurrence of each id is used. Layout: src/nvidia/kernel/gsp_bringup.rs
(NOTE_*), `gsp_boot_r595::r595_failure_snapshot`, `gsp_fsp::last_response_fields`,
`gsp_boot_r595::diag`.
"""
from __future__ import annotations

import re
import sys

STEPS = {1: "start (FSP/COT)", 2: "send GSP_SET_SYSTEM_INFO", 3: "send SET_REGISTRY",
         4: "confirm running (lockdown/FMC/mailbox/CPUCTL)", 5: "link status queue",
         6: "wait INIT_DONE", 7: "done"}
SNAPSHOT = ["step", "status", "MAILBOX0", "MAILBOX1", "RISCV_CPUCTL", "HWCFG2",
            "GSP_FMC_ERROR", "FSP_BOOT_SCRATCH", "elem.seqNum", "elem.elemCount",
            "rpc.header_version", "rpc.length", "rpc.function", "rpc.rpc_result",
            "last_rx_reject", "statq.read_ptr", "statq.write_ptr", "cmdq.write_ptr",
            "cmdq.read_ptr(GSP)", "rx_records", "rx_hist[-4]", "rx_hist[-3]", "rx_hist[-2]",
            "rx_hist[-1]", "load_exec", "fsp.nvdm_type", "fsp.taskId", "fsp.commandNvdmType",
            "fsp.errorCode"]
REJECT = {1: "element count", 2: "incomplete record", 3: "checksum", 4: "sequence",
          5: "RPC length", 6: "consume"}
FUNCS = {0x1001: "GSP_INIT_DONE", 0x1002: "GSP_RUN_CPU_SEQUENCER", 0x1006: "OS_ERROR_LOG",
         0x100c: "UCODE_LIBOS_PRINT", 0x101c: "GSP_LOCKDOWN_NOTICE",
         0x1020: "GSP_POST_NOCAT_RECORD", 0x1025: "FORCED_DRIVER_SHUTDOWN",
         0x1026: "GSP_LOAD_EXEC_GENERIC_BOOTLOADER", 0x1027: "GSP_LOAD_EXEC_HS_BINARY",
         0x1029: "PMU_HALTED", 0x101a: "PFM_REQ_HNDLR_STATE_SYNC_CALLBACK", 0x41: "GET_GSP_STATIC_INFO", 0x48: "GSP_SET_SYSTEM_INFO",
         0x49: "SET_REGISTRY", 0x47: "CONTINUATION_RECORD"}


def main(path: str) -> int:
    notes: dict[int, int] = {}
    order: list[int] = []
    unload: list[int] = []
    seen: set[tuple[str, str, int, int]] = set()
    pat = r"\[\s*([0-9.]+)\] \S+ (\S+): bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})"
    for m in re.finditer(pat, open(path, errors="replace").read()):
        k, v = int(m.group(3), 16), int(m.group(4), 16)
        # The guest replays dmesg after the open: same timestamp, BDF, id and value.
        rec = (m.group(1), m.group(2), k, v)
        if rec in seen:
            continue
        seen.add(rec)
        if k == 0x47530001:  # stages repeat legitimately; keep them in order
            order.append(v)
        if k == 0x47530005:  # unload status, then teardown verdict (dead000x)
            unload.append(v)
        notes.setdefault(k, v)
    print("stages:", order)
    print("unload result / teardown verdict notes (0x47530005):",
          " ".join(f"0x{v:08x}" for v in unload))
    for k, label in [(0x47530002, "fw family"), (0x47530003, "fw size/err"),
                     (0x47530023, "guest-info version (major<<8|minor)"),
                     (0x47530020, "static info: FB MiB"),
                     (0x47530021, "static info: hInternalClient"),
                     (0x47530022, "POST-INIT FAILURE status (primary boot error)"),
                     (0x47530006, "unload state (b0 halted, b1 suspended)")]:
        if k in notes:
            print(f"{label}: 0x{notes[k]:08x}")
    snap = [notes.get(0x47530030 + i) for i in range(len(SNAPSHOT))]
    if snap[0] is not None:
        print("-- R595 failure snapshot --")
        for name, v in zip(SNAPSHOT, snap):
            if v is None:
                continue
            extra = ""
            if name == "step":
                extra = STEPS.get(v, "?")
            elif name in ("rpc.function",) or name.startswith("rx_hist"):
                extra = FUNCS.get(v, "")
            elif name == "last_rx_reject" and v:
                extra = f"{REJECT.get(v >> 24, '?')}, elemCount {(v >> 16) & 0xff}, seq {v & 0xffff}"
            elif name == "load_exec" and v:
                extra = f"{v >> 16} request(s), last {FUNCS.get(v & 0xffff, hex(v & 0xffff))}"
            print(f"  {name:22} 0x{v:08x} {extra}")
    ev = [notes.get(0x47530050 + i) for i in range(40)]
    if any(w is not None for w in ev):
        print("-- boot events --")
        fmt = lambda w: "missing" if w is None else str(w)
        print(f"  load_exec 0x{ev[0] or 0:08x}, OS_ERROR_LOG count {fmt(ev[1])}, "
              f"exceptType/Xid {fmt(ev[2])}, prev Xid {fmt(ev[3])}")
        text = b""
        complete = True
        for w in ev[4:20]:
            if w is None:
                complete = False
                break
            text += w.to_bytes(4, "little")
        text = text.split(b"\0")[0]
        tail = "" if complete else " [incomplete: words missing]"
        print(f"  first error text: {text.decode(errors='replace')!r}{tail}")
        hs = ev[20:40]
        if any(hs):
            names = ["imemPhysAddr.lo", "imemPhysAddr.hi", "dmemPhysAddr.lo", "dmemPhysAddr.hi",
                     "reserved64", "reserved64", "reserved64", "reserved64", "ucodeImemVA",
                     "ucodeImemPA", "ucodeImemSize", "ucodeDmemVA", "ucodeDmemPA",
                     "ucodeDmemSize", "hsSigDmemAddr", "engineIdMask", "ucodeId",
                     "reserved32", "reserved32", "reserved32"]
            print("  first GSP_LOAD_EXEC_HS_BINARY params:")
            for n, w in zip(names, hs):
                print(f"    {n:16} {'missing' if w is None else f'0x{w:08x}'}")
    diag = [notes.get(0x47530010 + i) for i in range(8)]
    if diag[0] is not None:
        print("-- GB20x FSP diag --", " ".join(f"{d:08x}" for d in diag if d is not None))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
./target/vm-gb202/root/nvidia_rs.ko
./kernel-open/nvidia_rs.ko

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '125,765p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '60,590p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   125	    q.reset();
   126	    q.msgq
   127	        .tx_create(
   128	            queue,
   129	            layout.cmdq_offset() as usize,
   130	            layout.cmdq_size as u32,
   131	            QUEUE_ELEMENT_SIZE_MIN as u32,
   132	            QUEUE_HEADER_ALIGN_LOG2,
   133	            QUEUE_ELEMENT_ALIGN_LOG2,
   134	            MSGQ_FLAGS_SWAP_RX,
   135	        )
   136	        .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
   137	    zero_bytes_novec(rmargs_page);
   138	    // `gpu_instance` is RM's enumeration index (`pGpu->gpuInstance`), 0 for the first GPU.
   139	    let args = GspArgumentsCached595::normal_boot(
   140	        layout,
   141	        dma.queue_block,
   142	        gpu_instance,
   143	        dma.state_monitor,
   144	    )
   145	    .encode();
   146	    copy_bytes_novec(rmargs_page, &args);
   147	    write_init_args(
   148	        libos_page,
   149	        v,
   150	        |i| dma.logs.get(i).copied().unwrap_or(0),
   151	        dma.rmargs,
   152	    );
   153	    Ok(())
   154	}
   155	
   156	/// `NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE` (pascal/gp102 `dev_fb.h`).
   157	pub const NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE: u32 = 0x0010_0ce0;
   158	/// `NV_USABLE_FB_SIZE_IN_MB` = `NV_PGC6_AON_SECURE_SCRATCH_GROUP_42` (ampere/ga102), MiB
   159	/// published by VBIOS devinit.
   160	pub const NV_USABLE_FB_SIZE_IN_MB: u32 = 0x0011_83a4;
   161	
   162	/// `kmemsysReadUsableFbSize_HAL` as 595 binds it: `_GP102` on TU10x/TU11x/GA100
   163	/// (`LOWER_MAG << (LOWER_SCALE + 20)`, 15/16 with ECC), `_GA102` on GA102 and later,
   164	/// including GB202 (`NV_USABLE_FB_SIZE_IN_MB << 20`). A zero size is an error rather than
   165	/// a guess: the WPR layout is computed from it.
   166	pub fn usable_fb_size_595(
   167	    family: GspFirmwareChipFamily,
   168	    read32: &mut impl FnMut(u32) -> Result<u32, NvStatus>,
   169	) -> Result<u64, NvStatus> {
   170	    let size = match family {
   171	        GspFirmwareChipFamily::Tu10x
   172	        | GspFirmwareChipFamily::Tu11x
   173	        | GspFirmwareChipFamily::Ga100 => {
   174	            let v = read32(NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE)?;
   175	            let scale = v & 0xf;
   176	            let mag = u64::from((v >> 4) & 0x3f);
   177	            let size = mag << (scale + 20);
   178	            if (v >> 30) & 1 == 1 {
   179	                size / 16 * 15
   180	            } else {
   181	                size
   182	            }
   183	        }
   184	        GspFirmwareChipFamily::Null => return Err(NvStatus::NOT_SUPPORTED),
   185	        _ => u64::from(read32(NV_USABLE_FB_SIZE_IN_MB)?) << 20,
   186	    };
   187	    if size == 0 {
   188	        return Err(NvStatus(0x40)); // NV_ERR_INVALID_STATE
   189	    }
   190	    Ok(size)
   191	}
   192	
   193	/// `(gspFwHeapSize, nonWprHeapSize)` as 595 computes them on bare metal with no
   194	/// `RmGspFirmwareHeapSizeMB` override (`kgspGetFwHeapSize_IMPL` →
   195	/// `_kgspCalculateFwHeapSize`, `gsp_fw_heap.h`, per-chip HALs):
   196	///
   197	/// heap = OS carveout + base + align1M(96 KiB × ceil(fb GiB)) + align1M(48 KiB × 2048),
   198	/// at least the LibOS minimum. The LibOS maximum is only applied to an override; the only
   199	/// default-path upper bound is the pre-scrubbed FB limit, which applies when the scrubber
   200	/// ucode is not supported — not modelled here (assumed unlimited).
   201	///
   202	/// | chips | OS carveout | base | min | non-WPR |
   203	/// |---|---|---|---|---|
   204	/// | TU10x, TU11x, GA100 (LibOS 2) | 0 | 8 MiB | 64 MiB | 1 MiB |
   205	/// | GA10x, AD10x (LibOS 3) | 22 MiB | 8 MiB | 88 MiB | 1 MiB |
   206	/// | GH100, GB10x/GB10B | 22 MiB | 14 MiB | 88 MiB | 2 MiB |
   207	/// | GB20x incl. GB20B/GB20C | 22 MiB | 14 MiB | 88 MiB | 3 MiB |
   208	pub fn fw_heap_sizes_595(family: GspFirmwareChipFamily, fb_size: u64) -> Option<(u64, u64)> {
   209	    const MIB: u64 = 1 << 20;
   210	    let (os, base, min, non_wpr) = match family {
   211	        GspFirmwareChipFamily::Tu10x
   212	        | GspFirmwareChipFamily::Tu11x
   213	        | GspFirmwareChipFamily::Ga100 => (0, 8 * MIB, 64 * MIB, MIB),
   214	        GspFirmwareChipFamily::Ga10x | GspFirmwareChipFamily::Ad10x => {
   215	            (22 * MIB, 8 * MIB, 88 * MIB, MIB)
   216	        }
   217	        GspFirmwareChipFamily::Gh100
   218	        | GspFirmwareChipFamily::Gb10x
   219	        | GspFirmwareChipFamily::Gb10y => (22 * MIB, 14 * MIB, 88 * MIB, 2 * MIB),
   220	        GspFirmwareChipFamily::Gb20x | GspFirmwareChipFamily::Gb20y => {
   221	            (22 * MIB, 14 * MIB, 88 * MIB, 3 * MIB)
   222	        }
   223	        GspFirmwareChipFamily::Null => return None,
   224	    };
   225	    let gb = fb_size.div_ceil(1 << 30);
   226	    let per_gb = (96 * 1024 * gb).div_ceil(MIB) * MIB;
   227	    let client = (48 * 1024 * 2048u64).div_ceil(MIB) * MIB;
   228	    Some(((os + base + per_gb + client).max(min), non_wpr))
   229	}
   230	
   231	/// Idle-poll budgets; each idle poll waits 10 µs.
   232	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   233	pub struct R595Polls {
   234	    /// Command queue full: `GspMsgQueueSendCommand` waits up to 1 s per slot (applied per
   235	    /// slot of the message being sent).
   236	    pub send: u32,
   237	    /// `GspStatusQueueInit`: 4 s on silicon.
   238	    pub link: u32,
   239	    /// Empty status queue while waiting for `GSP_INIT_DONE`. Messages that do arrive
   240	    /// do not use up this budget.
   241	    pub init_done: u32,
   242	}
   243	
   244	impl R595Polls {
   245	    pub const SILICON: Self = Self {
   246	        send: 100_000,
   247	        link: 400_000,
   248	        init_done: 400_000,
   249	    };
   250	}
   251	
   252	/// Builds one RPC in `elem`, queues it, and rings the doorbell. `sequence` is the RPC
   253	/// header sequence: 0 for the asynchronous boot RPCs (`_issueRpcAsync` →
   254	/// `_kgspRpcSendMessage(pSequence = NULL)`). A full queue is retried for `polls` × 10 µs.
   255	#[inline(never)]
   256	#[allow(clippy::too_many_arguments)]
   257	pub fn send_rpc_r595<H: SequencerHost>(
   258	    host: &mut H,
   259	    q: &mut GspRpcQueue,
   260	    mem: &mut (impl QueueMem + ?Sized),
   261	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   262	    function: u32,
   263	    payload: &[u8],
   264	    sequence: u32,
   265	    polls: u32,
   266	) -> Result<(), NvStatus> {
   267	    if PAYLOAD_OFF + payload.len() > ELEMENT_BUF_BYTES {
   268	        return Err(NvStatus::INVALID_ARGUMENT); // CONTINUATION_RECORD not implemented
   269	    }
   270	    let rpc = RpcHeader::request(function, payload.len() as u32, sequence, 0);
   271	    // Stock gives every slot its own deadline; this retries the whole message, so the
   272	    // budget is per slot times the slots the message needs.
   273	    let slots = (PAYLOAD_OFF + payload.len()).div_ceil(QUEUE_ELEMENT_SIZE_MIN as usize) as u32;
   274	    let polls = polls.saturating_mul(slots.max(1));
   275	    let mut tries = 0u32;
   276	    loop {
   277	        zero_bytes_novec(&mut elem[..PAYLOAD_OFF]);
   278	        rpc.encode(&mut elem[RPC_OFF..PAYLOAD_OFF])
   279	            .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
   280	        copy_bytes_novec(&mut elem[PAYLOAD_OFF..PAYLOAD_OFF + payload.len()], payload);
   281	        match q.send(mem, elem) {
   282	            Ok(_) => break,
   283	            Err(e) if e == super::gsp_msgq::status::BUSY_RETRY && tries < polls => {
   284	                tries += 1;
   285	                host.delay_us(10);
   286	            }
   287	            Err(e) => return Err(e),
   288	        }
   289	    }
   290	    // `kgspSetCmdQueueHead_TU102(queueIdx 0, value 0)`: a doorbell, not an index.
   291	    host.write32(NV_PGSP_QUEUE_HEAD_0, 0)?;
   292	    Ok(())
   293	}
   294	
   295	/// Receives one RPC; payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`.
   296	pub fn recv_rpc_r595(
   297	    q: &mut GspRpcQueue,
   298	    mem: &mut (impl QueueMem + ?Sized),
   299	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   300	) -> Result<Option<(RpcHeader, usize)>, NvStatus> {
   301	    let Some(len) = q.receive(mem, elem)? else {
   302	        return Ok(None);
   303	    };
   304	    // Stock (`GspMsgQueueReceiveStatus`, `_kgspRpcDrainOneEvent`) validates only the element
   305	    // checksum and sequence; it never checks `header_version` or `signature` of what GSP
   306	    // sends. Neither does this: a strict decode would fail the boot on a header stock
   307	    // accepts. The length still bounds the payload.
   308	    let b = &elem[RPC_OFF..PAYLOAD_OFF];
   309	    let rd = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
   310	    let rpc = RpcHeader {
   311	        header_version: rd(0),
   312	        signature: rd(4),
   313	        length: rd(8),
   314	        function: rd(12),
   315	        rpc_result: rd(16),
   316	        rpc_result_private: rd(20),
   317	        sequence: rd(24),
   318	        cpu_rm_gfid: rd(28),
   319	    };
   320	    if (rpc.length as usize) < RPC_HEADER_BYTES {
   321	        return Err(NvStatus(0x25)); // NV_ERR_INVALID_DATA
   322	    }
   323	    Ok(Some((rpc, len.saturating_sub(PAYLOAD_OFF))))
   324	}
   325	
   326	/// `GspStatusQueueInit`: link the status queue once GSP-RM has created it, with a full
   327	/// fence before every attempt.
   328	pub fn link_status_queue_r595<H: SequencerHost>(
   329	    host: &mut H,
   330	    q: &mut GspRpcQueue,
   331	    mem: &mut (impl QueueMem + ?Sized),
   332	    layout: &SharedQueueLayout,
   333	    polls: u32,
   334	) -> Result<(), NvStatus> {
   335	    for _ in 0..polls.max(1) {
   336	        mem.fence();
   337	        if q.msgq
   338	            .rx_link(
   339	                mem,
   340	                layout.statq_offset() as usize,
   341	                layout.statq_size as u32,
   342	                QUEUE_ELEMENT_SIZE_MIN as u32,
   343	            )
   344	            .is_ok()
   345	        {
   346	            return Ok(());
   347	        }
   348	        host.delay_us(10);
   349	    }
   350	    Err(NV_ERR_TIMEOUT)
   351	}
   352	
   353	/// What [`wait_for_rm_init_done_r595`] saw before `GSP_INIT_DONE`.
   354	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   355	pub struct R595InitDone {
   356	    /// `GSP_POST_NOCAT_RECORD` events (not decoded: the 595 record layout differs from
   357	    /// `GspPostNocatRecord`).
   358	    pub nocat_records_seen: u32,
   359	    /// Other events, including `GSP_RUN_CPU_SEQUENCER`, for which 595's
   360	    /// `_kgspProcessRpcEvent` has no handler, and an `INIT_DONE` with a nonzero sequence.
   361	    pub other_events: u32,
   362	    /// `rpc_init_done_v17_00.bIsD3Hot` (stock reports it for GC6 / RTD3 exit).
   363	    pub is_d3hot: bool,
   364	    /// Last `rpc_gsp_lockdown_notice_v17_00.bLockdownEngaging` (`pKernelGsp->bInLockdown`):
   365	    /// while set, some GSP registers (interrupt status/control) are not accessible.
   366	    pub in_lockdown: bool,
   367	    /// `PFM_REQ_HNDLR_STATE_SYNC_CALLBACK` events. Stock forwards platform state (e.g.
   368	    /// SMBPBI sensor limits) to the PFM handler; that handler does not exist here.
   369	    pub pfm_state_sync_events: u32,
   370	    /// `pRpc->sequence` after the init RPCs: the sequence the next `_issueRpcAndWait`
   371	    /// (e.g. `UNLOADING_GUEST_DRIVER`) uses. 0 unless the registry needed continuations.
   372	    pub next_rpc_sequence: u32,
   373	    /// `PMU_HALTED` / `FORCED_DRIVER_SHUTDOWN` seen during the wait. Stock marks the GPU
   374	    /// for reset on these; the wait itself goes on (the caller must keep the reset
   375	    /// requirement even if the later unload halts GSP cleanly).
   376	    pub reset_required_events: u32,
   377	    /// `GSP_LOAD_EXEC_GENERIC_BOOTLOADER` / `GSP_LOAD_EXEC_HS_BINARY` requests seen (not
   378	    /// serviced), and the function of the last one.
   379	    pub load_exec_requests: u32,
   380	    pub last_load_exec: u32,
   381	}
   382	
   383	/// `kgspWaitForRmInitDone` → `rpcRecvPoll(INIT_DONE, sequence 0)`: process events until
   384	/// `GSP_INIT_DONE` with sequence 0. The two host-service boot events
   385	/// (`GSP_LOAD_EXEC_GENERIC_BOOTLOADER`, `GSP_LOAD_EXEC_HS_BINARY`) need ucode loading
   386	/// this driver does not have; they end the wait with `NOT_SUPPORTED` instead of leaving
   387	/// GSP-RM waiting on a host that will never answer.
   388	#[inline(never)]
   389	pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
   390	    host: &mut H,
   391	    q: &mut GspRpcQueue,
   392	    mem: &mut (impl QueueMem + ?Sized),
   393	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   394	    idle_polls: u32,
   395	) -> Result<R595InitDone, NvStatus> {
   396	    let mut done = R595InitDone::default();
   397	    // `rpcRecvPoll` deadline: `defaultus + defaultus / 2` (6 s with the Linux graphics
   398	    // default) of wall time; without a host clock every iteration spends one poll.
   399	    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, idle_polls);
   400	    loop {
   401	        match recv_rpc_r595(q, mem, elem)? {
   402	            Some((rpc, plen)) => {
   403	                let r = init_done_event(&mut done, rpc, plen, elem);
   404	                note_boot_event(q, rpc, plen, elem);
   405	                if let Some(r) = r {
   406	                    return r;
   407	                }
   408	            }
   409	            None => {
   410	                if deadline.expired(host) {
   411	                    break;
   412	                }
   413	                host.delay_us(10);
   414	                continue;
   415	            }
   416	        }
   417	        // An event: it spends budget too, so a GSP that only streams events times out.
   418	        if deadline.expired(host) {
   419	            break;
   420	        }
   421	    }
   422	    // Final drain: records already queued at the deadline (e.g. the vCPU was descheduled)
   423	    // are still processed, at most one queue's worth so new arrivals cannot extend it.
   424	    for _ in 0..FINAL_DRAIN_RECORDS {
   425	        match recv_rpc_r595(q, mem, elem)? {
   426	            Some((rpc, plen)) => {
   427	                let r = init_done_event(&mut done, rpc, plen, elem);
   428	                note_boot_event(q, rpc, plen, elem);
   429	                if let Some(r) = r {
   430	                    return r;
   431	                }
   432	            }
   433	            None => break,
   434	        }
   435	    }
   436	    Err(NV_ERR_TIMEOUT)
   437	}
   438	
   439	/// Layout of [`GspRpcQueue::rpc_diag`] during the R595 boot wait.
   440	pub mod diag {
   441	    /// Unserviced `GSP_LOAD_EXEC_*` requests: `count << 16 | last function & 0xffff`.
   442	    pub const LOAD_EXEC: usize = 0;
   443	    /// `OS_ERROR_LOG` events seen.
   444	    pub const OS_ERROR_COUNT: usize = 1;
   445	    /// The first one's `exceptType` and `preemptiveRemovalPreviousXid`.
   446	    pub const OS_ERROR_EXCEPT: usize = 2;
   447	    pub const OS_ERROR_PREV_XID: usize = 3;
   448	    /// The first one's `errString`, first 64 bytes (little-endian words).
   449	    pub const OS_ERROR_TEXT: usize = 4;
   450	    pub const OS_ERROR_TEXT_WORDS: usize = 16;
   451	    /// The first `GSP_LOAD_EXEC_HS_BINARY` request's `GspLoadExecHsBinaryParams`
   452	    /// (`rmgspseq.h`, 80 bytes: imemPhysAddr, dmemPhysAddr, reserved64[2], ucodeImemVA/PA/
   453	    /// Size, ucodeDmemVA/PA/Size, hsSigDmemAddr, engineIdMask, ucodeId, reserved32[3]),
   454	    /// as little-endian words: what a GB202 port of `kgspLoadAndExecuteHsBinary_GA102`
   455	    /// would have to execute.
   456	    pub const HS_PARAMS: usize = 20;
   457	    pub const HS_PARAMS_WORDS: usize = 20;
   458	}
   459	
   460	/// Keeps boot-time evidence in the queue's diagnostic words, where it outlives a
   461	/// timed-out wait: unserviced host-service requests, and the first `OS_ERROR_LOG`
   462	/// (`rpc_os_error_log_v17_00`: exceptType, preemptiveRemovalPreviousXid, runlistId, chid,
   463	/// errString[0x100]), which stock logs as the Xid and its text.
   464	fn note_boot_event(
   465	    q: &mut GspRpcQueue,
   466	    rpc: RpcHeader,
   467	    plen: usize,
   468	    elem: &[u8; ELEMENT_BUF_BYTES],
   469	) {
   470	    let d = &mut q.rpc_diag;
   471	    match rpc.function {
   472	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   473	            let first_hs = rpc.function == event::GSP_LOAD_EXEC_HS_BINARY
   474	                && d[diag::HS_PARAMS..diag::HS_PARAMS + diag::HS_PARAMS_WORDS]
   475	                    .iter()
   476	                    .all(|&w| w == 0);
   477	            let n = ((d[diag::LOAD_EXEC] >> 16) + 1).min(0xffff);
   478	            d[diag::LOAD_EXEC] = n << 16 | (rpc.function & 0xffff);
   479	            if first_hs {
   480	                let p = &elem[PAYLOAD_OFF..];
   481	                for i in 0..diag::HS_PARAMS_WORDS {
   482	                    let o = 4 * i;
   483	                    d[diag::HS_PARAMS + i] = if o + 4 <= plen {
   484	                        u32::from_le_bytes([p[o], p[o + 1], p[o + 2], p[o + 3]])
   485	                    } else {
   486	                        0
   487	                    };
   488	                }
   489	            }
   490	        }
   491	        event::OS_ERROR_LOG => {
   492	            d[diag::OS_ERROR_COUNT] = d[diag::OS_ERROR_COUNT].saturating_add(1);
   493	            if d[diag::OS_ERROR_COUNT] == 1 {
   494	                let p = &elem[PAYLOAD_OFF..];
   495	                let w = |o: usize| {
   496	                    if o + 4 <= plen {
   497	                        u32::from_le_bytes([p[o], p[o + 1], p[o + 2], p[o + 3]])
   498	                    } else {
   499	                        0
   500	                    }
   501	                };
   502	                d[diag::OS_ERROR_EXCEPT] = w(0);
   503	                d[diag::OS_ERROR_PREV_XID] = w(4);
   504	                // errString up to its NUL (stock prints it with %s), the bytes present,
   505	                // and at most 64; the rest of the words stay zero.
   506	                let max = plen.saturating_sub(16).min(4 * diag::OS_ERROR_TEXT_WORDS);
   507	                for i in 0..diag::OS_ERROR_TEXT_WORDS {
   508	                    d[diag::OS_ERROR_TEXT + i] = 0;
   509	                }
   510	                let mut i = 0;
   511	                while i < max && p[16 + i] != 0 {
   512	                    d[diag::OS_ERROR_TEXT + i / 4] |= u32::from(p[16 + i]) << (8 * (i % 4));
   513	                    i += 1;
   514	                }
   515	            }
   516	        }
   517	        _ => {}
   518	    }
   519	}
   520	
   521	/// Upper bound of the final drain: the status queue holds at most this many messages.
   522	pub(crate) const FINAL_DRAIN_RECORDS: u32 = 64;
   523	
   524	/// One event during the INIT_DONE wait; `Some` ends the wait.
   525	fn init_done_event(
   526	    done: &mut R595InitDone,
   527	    rpc: RpcHeader,
   528	    plen: usize,
   529	    elem: &[u8; ELEMENT_BUF_BYTES],
   530	) -> Option<Result<R595InitDone, NvStatus>> {
   531	    match rpc.function {
   532	        event::GSP_INIT_DONE if rpc.sequence == 0 => {
   533	            if rpc.rpc_result != 0 {
   534	                return Some(Err(NvStatus(rpc.rpc_result)));
   535	            }
   536	            // A real reply carries `rpc_init_done_v17_00`; stock reads it unchecked.
   537	            if plen < 1 {
   538	                return Some(Err(NvStatus(0x25))); // NV_ERR_INVALID_DATA
   539	            }
   540	            done.is_d3hot = elem[PAYLOAD_OFF] != 0;
   541	            return Some(Ok(*done));
   542	        }
   543	        event::GSP_LOCKDOWN_NOTICE if plen >= 1 => {
   544	            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
   545	        }
   546	        event::PFM_REQ_HNDLR_STATE_SYNC_CALLBACK => {
   547	            done.pfm_state_sync_events = done.pfm_state_sync_events.saturating_add(1);
   548	        }
   549	        // Host-service requests. Stock `_kgspProcessRpcEvent` logs a failed handler and keeps
   550	        // polling ("soldier on"); on GB202 the generic-bootloader handler itself is the
   551	        // unsupported stub. The HS-binary service (`kgspLoadAndExecuteHsBinary_GA102`) is
   552	        // not implemented here: the request is recorded (attempt-1 candidate) and the wait
   553	        // goes on, so a GSP that depends on it ends in the INIT_DONE timeout with evidence.
   554	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   555	            done.load_exec_requests = done.load_exec_requests.saturating_add(1);
   556	            done.last_load_exec = rpc.function;
   557	        }
   558	        event::GSP_POST_NOCAT_RECORD => {
   559	            done.nocat_records_seen = done.nocat_records_seen.saturating_add(1);
   560	        }
   561	        f if is_fatal_event(f) => {
   562	            done.reset_required_events = done.reset_required_events.saturating_add(1);
   563	        }
   564	        _ => done.other_events = done.other_events.saturating_add(1),
   565	    }
   566	    None
   567	}
   568	
   569	/// `NV_PFALCON_FALCON_MAILBOX0` of GSP and the LibOS "processor suspended" flag
   570	/// (`INTERRUPT_PROCESSOR_SUSPENDED_VALUE`, `kernel_gsp_tu102.c`).
   571	const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
   572	const PROCESSOR_SUSPENDED: u32 = 0x8000_0000;
   573	/// GSP `NV_PRISCV_RISCV_CPUCTL` and its `HALTED` bit (4:4, ampere `dev_riscv_pri.h`).
   574	const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
   575	const CPUCTL_HALTED: u32 = 1 << 4;
   576	
   577	/// A register value that is real data: not all ones (dead bus / surprise removal) and not
   578	/// a PRI error code (`0xbadXXXXX`, the family stock's checked reads flag).
   579	pub const fn valid_reg_read(v: u32) -> bool {
   580	    v != u32::MAX && (v & 0xfff0_0000) != 0xbad0_0000
   581	}
   582	
   583	/// Idle-poll budgets (10 µs each) for [`unload_gsp_rm_r595`].
   584	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   585	pub struct R595UnloadPolls {
   586	    pub send: u32,
   587	    pub reply: u32,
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
   606	/// its reply (events in between are dropped), `kgspWaitForProcessorSuspend_TU102`
   607	/// (`MAILBOX0 & 0x8000_0000`), then `kgspTeardown_GH100` (`kflcnWaitForHaltRiscv_GA102`:
   608	/// `CPUCTL.HALTED`). Stock logs the RPC failure but still waits; so does this.
   609	/// `halted` reports whether `HALTED` was observed, independent of the RPC outcome: only
   610	/// a halted core lets the caller hand its DMA buffers back.
   611	#[inline(never)]
   612	#[allow(clippy::too_many_arguments)]
   613	pub fn unload_gsp_rm_r595<H: SequencerHost>(
   614	    host: &mut H,
   615	    q: &mut GspRpcQueue,
   616	    mem: &mut (impl QueueMem + ?Sized),
   617	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   618	    st: &mut R595Rpc,
   619	    polls: R595UnloadPolls,
   620	) -> R595Unload {
   621	    // bInPMTransition, bGc6Entering, pad, newLevel. `_issueRpcAndWait`: refused without a
   622	    // send once fatal (RESET_REQUIRED), stock result mapping, first matching reply wins.
   623	    let payload = [0u8; 8];
   624	    let rpc_status = issue_rpc_and_wait_r595(
   625	        host,
   626	        q,
   627	        mem,
   628	        elem,
   629	        st,
   630	        func::UNLOADING_GUEST_DRIVER,
   631	        &payload,
   632	        polls.send,
   633	        polls.reply,
   634	    )
   635	    .map(|_| ());
   636	    // An all-ones read is a dead bus or PRI error, never a valid flag.
   637	    let mut suspended = false;
   638	    for _ in 0..polls.suspend.max(1) {
   639	        match host.read32(NV_PGSP_FALCON_MAILBOX0) {
   640	            Ok(v) if valid_reg_read(v) && v & PROCESSOR_SUSPENDED != 0 => {
   641	                suspended = true;
   642	                break;
   643	            }
   644	            Ok(_) => host.delay_us(10),
   645	            Err(_) => break,
   646	        }
   647	    }
   648	    let mut halted = false;
   649	    let mut halt_status = Err(NV_ERR_TIMEOUT);
   650	    for _ in 0..polls.halt.max(1) {
   651	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
   652	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
   653	                halted = true;
   654	                halt_status = Ok(());
   655	                break;
   656	            }
   657	            Ok(_) => host.delay_us(10),
   658	            Err(e) => {
   659	                halt_status = Err(e);
   660	                break;
   661	            }
   662	        }
   663	    }
   664	    R595Unload {
   665	        // kgspUnloadRm returns the RPC status first, then the teardown status; the
   666	        // suspend wait's result is not part of it.
   667	        status: rpc_status.and(halt_status),
   668	        halted,
   669	        suspended,
   670	    }
   671	}
   672	
   673	/// Outcome of [`unload_gsp_rm_r595`].
   674	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   675	pub struct R595Unload {
   676	    pub status: Result<(), NvStatus>,
   677	    /// A valid `CPUCTL.HALTED` read was observed: the core no longer runs and DMA may be
   678	    /// released.
   679	    pub halted: bool,
   680	    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
   681	    pub suspended: bool,
   682	}
   683	
   684	/// `NV_ERR_GENERIC`, `NV_ERR_RESET_REQUIRED`.
   685	pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xffff);
   686	pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
   687	/// `NV_VGPU_MSG_RESULT_RPC_API_CONTROL_NOT_SUPPORTED` and the VMIOP result range base
   688	/// (`DRF_BASE(NV_VGPU_MSG_RESULT__VMIOP)`).
   689	const RPC_API_CONTROL_NOT_SUPPORTED: u32 = 0xff10_0009;
   690	const VMIOP_RESULT_BASE: u32 = 0xff00_0000;
   691	
   692	/// `_issueRpcAndWait`'s reply mapping: success, the API-control "not supported" result
   693	/// as-is, NV status codes below the VMIOP range as-is, every VMIOP result as generic.
   694	pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
   695	    if r == 0 {
   696	        Ok(())
   697	    } else if r == RPC_API_CONTROL_NOT_SUPPORTED || r < VMIOP_RESULT_BASE {
   698	        Err(NvStatus(r))
   699	    } else {
   700	        Err(NV_ERR_GENERIC)
   701	    }
   702	}
   703	
   704	/// `_issueRpcAndWait`'s send mapping: an exhausted `BUSY_RETRY` becomes generic.
   705	pub fn map_send_error(e: NvStatus) -> NvStatus {
   706	    if e == super::gsp_msgq::status::BUSY_RETRY {
   707	        NV_ERR_GENERIC
   708	    } else {
   709	        e
   710	    }
   711	}
   712	
   713	/// Events after which stock sets `bFatalError` and sends no further RPC
   714	/// (`_kgspRpcGspEventPmuHalted`, `_kgspRpcGspForcedDriverShutdown`).
   715	pub const fn is_fatal_event(function: u32) -> bool {
   716	    function == event::PMU_HALTED || function == event::FORCED_DRIVER_SHUTDOWN
   717	}
   718	
   719	/// Synchronous-RPC state of one GSP-RM instance: `pRpc->sequence` and `bFatalError`.
   720	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   721	pub struct R595Rpc {
   722	    pub sequence: u32,
   723	    pub fatal: bool,
   724	}
   725	
   726	/// `_issueRpcAndWait`: refuse when fatal (`_kgspRpcSanityCheck` → `RESET_REQUIRED`), send
   727	/// with the next counted sequence, wait for the reply with that function and sequence
   728	/// (fatal events end the wait), bounded final drain, stock result mapping. On success the
   729	/// reply payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`; returns `len`.
   730	#[inline(never)]
   731	#[allow(clippy::too_many_arguments)]
   732	pub fn issue_rpc_and_wait_r595<H: SequencerHost>(
   733	    host: &mut H,
   734	    q: &mut GspRpcQueue,
   735	    mem: &mut (impl QueueMem + ?Sized),
   736	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   737	    st: &mut R595Rpc,
   738	    function: u32,
   739	    payload: &[u8],
   740	    send_polls: u32,
   741	    reply_polls: u32,
   742	) -> Result<usize, NvStatus> {
   743	    if st.fatal {
   744	        return Err(NV_ERR_RESET_REQUIRED);
   745	    }
   746	    let seq = st.sequence;
   747	    st.sequence = st.sequence.wrapping_add(1);
   748	    send_rpc_r595(host, q, mem, elem, function, payload, seq, send_polls)
   749	        .map_err(map_send_error)?;
   750	    wait_reply_r595(host, q, mem, elem, st, function, seq, reply_polls)
   751	}
   752	
   753	/// `_issueRpcAndWaitLarge` with `bBidirectional` (`_issueRpcLarge`): `payload` goes out as
   754	/// one record or, when larger than one RPC, as a first record plus `CONTINUATION_RECORD`s,
   755	/// every record taking a counted sequence. The reply comes back the same way: the record
   756	/// for `(function, first sequence)`, then one `CONTINUATION_RECORD` per extra request
   757	/// record at the following sequences; their payloads are concatenated into `rx_out`.
   758	/// Returns the reply byte count (at most `rx_out.len()`).
   759	#[inline(never)]
   760	#[allow(clippy::too_many_arguments)]
   761	pub fn issue_rpc_and_wait_large_r595<H: SequencerHost>(
   762	    host: &mut H,
   763	    q: &mut GspRpcQueue,
   764	    mem: &mut (impl QueueMem + ?Sized),
   765	    elem: &mut [u8; ELEMENT_BUF_BYTES],

 succeeded in 0ms:
    60	}
    61	
    62	impl Gb20xPolls {
    63	    pub const SILICON: Self = Self {
    64	        secure_boot: 500_000,
    65	        fsp: FspPolls::SILICON,
    66	        target_mask: 400_000,
    67	        lockdown: 400_000,
    68	    };
    69	}
    70	
    71	/// The GB20x FSP start. `pkt` is the 1 KiB FSP packet buffer, `cot` the COT staging area
    72	/// (kept out of the caller's stack frame).
    73	pub struct Gb20xFspBootstrap<'a> {
    74	    pub inp: Gb20xFspInputs<'a>,
    75	    pub pkt: &'a mut [u8; FSP_PACKET_BYTES],
    76	    pub cot: &'a mut [u8; COT_PAYLOAD_BYTES],
    77	    /// Set before the first register write, for the caller's teardown decision.
    78	    pub touched: bool,
    79	    /// Where and how the FSP start failed (zero while nothing failed).
    80	    pub diag: Gb20xDiag,
    81	    /// Set right before the COT is handed to FSP: from then on FSP/GSP-FMC may DMA from the
    82	    /// staged buffers, so they must not be freed without a confirmed halt or a reset.
    83	    pub cot_sent: bool,
    84	}
    85	
    86	/// The step that failed, for [`Gb20xDiag::stage`].
    87	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    88	#[repr(u8)]
    89	pub enum Gb20xStage {
    90	    #[default]
    91	    None = 0,
    92	    SigningMaterial = 1,
    93	    SecureBoot = 2,
    94	    ClockBoost = 3,
    95	    Cot = 4,
    96	    TargetMask = 5,
    97	    Lockdown = 6,
    98	    FmcError = 7,
    99	    Mailbox = 8,
   100	    RiscvInactive = 9,
   101	}
   102	
   103	/// Evidence stock prints on these failures (`kfspDumpDebugState_GB100`,
   104	/// `kgspFmcReportErrorCode_GH100`, the lockdown-timeout mailbox dump), captured read-only
   105	/// before the caller cleans up. After any failure past `SecureBoot` the GPU needs a
   106	/// function-level reset before GSP can be started again (stock marks it for recovery).
   107	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   108	pub struct Gb20xDiag {
   109	    pub stage: Gb20xStage,
   110	    pub status: u32,
   111	    pub fsp_boot_scratch: u32,
   112	    pub fmc_error: u32,
   113	    pub mailbox0: u32,
   114	    pub mailbox1: u32,
   115	    pub hwcfg2: u32,
   116	    pub riscv_cpuctl: u32,
   117	}
   118	
   119	impl Gb20xFspBootstrap<'_> {
   120	    fn fail<H: SequencerHost>(&mut self, h: &mut H, stage: Gb20xStage, e: NvStatus) -> NvStatus {
   121	        if stage == Gb20xStage::SigningMaterial {
   122	            // Refused before touching the GPU at all.
   123	            self.diag = Gb20xDiag {
   124	                stage,
   125	                status: e.0,
   126	                ..Gb20xDiag::default()
   127	            };
   128	            return e;
   129	        }
   130	        // Best effort: a register that cannot be read stays 0.
   131	        let mut rd = |a: u32| h.read32(a).unwrap_or(0);
   132	        self.diag = Gb20xDiag {
   133	            stage,
   134	            status: e.0,
   135	            fsp_boot_scratch: rd(gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202),
   136	            fmc_error: rd(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR),
   137	            mailbox0: rd(NV_PGSP_FALCON_MAILBOX0),
   138	            mailbox1: rd(NV_PGSP_FALCON_MAILBOX1),
   139	            hwcfg2: rd(gsp_fsp::NV_PGSP_FALCON_HWCFG2),
   140	            riscv_cpuctl: rd(NV_PGSP_RISCV_CPUCTL),
   141	        };
   142	        e
   143	    }
   144	}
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
   243	        }
   244	        Ok(())
   245	    }
   246	}
   247	
   248	const NOT_READY: NvStatus = NvStatus(0x55);
   249	
   250	/// `_kgspLockdownReleasedOrFmcError`: GSP-FMC either released PRIV lockdown or logged an
   251	/// error in MAILBOX0. A MAILBOX0/1 pair that still echoes the boot-args address means the
   252	/// FMC has not consumed it yet (not an error code), so keep waiting.
   253	fn lockdown_released_or_fmc_error(
   254	    h: &mut impl SequencerHost,
   255	    fmc_params_dma: u64,
   256	) -> Result<bool, NvStatus> {
   257	    let mb0 = h.read32(NV_PGSP_FALCON_MAILBOX0)?;
   258	    if mb0 != 0
   259	        && mb0 == fmc_params_dma as u32
   260	        && h.read32(NV_PGSP_FALCON_MAILBOX1)? == (fmc_params_dma >> 32) as u32
   261	    {
   262	        return Ok(false);
   263	    }
   264	    let hwcfg2 = h.read32(gsp_fsp::NV_PGSP_FALCON_HWCFG2)?;
   265	    Ok(hwcfg2 & HWCFG2_RISCV_BR_PRIV_LOCKDOWN == 0 || mb0 != 0)
   266	}
   267	/// `fsp_nvdm_format.h` / `fsp_clock_boost_rpc.h`.
   268	pub const NVDM_TYPE_CAPS_QUERY: u8 = 0x16;
   269	pub const NVDM_TYPE_CLOCK_BOOST: u8 = 0x20;
   270	const FSP_CLOCK_BOOST_FEATURE_DISABLE: u8 = 0;
   271	const FSP_CLOCK_BOOST_FEATURE_ENABLE: u8 = 1;
   272	
   273	/// `kfspCheckForClockBoostCapability_GB100`: `CAPS_QUERY` with sub-message
   274	/// `NVDM_TYPE_CLOCK_BOOST`; supported iff FSP answers success. Any failure means "not
   275	/// supported" (stock only logs it).
   276	pub fn gb20x_query_clock_boost(
   277	    h: &mut impl SequencerHost,
   278	    pkt: &mut [u8; FSP_PACKET_BYTES],
   279	    polls: FspPolls,
   280	) -> bool {
   281	    send_and_read(
   282	        h,
   283	        &[NVDM_TYPE_CLOCK_BOOST],
   284	        NVDM_TYPE_CAPS_QUERY,
   285	        pkt,
   286	        polls,
   287	    )
   288	    .is_ok()
   289	}
   290	
   291	/// FSP state destroy (`kern_fsp.c`): disable clock boost again when it was supported.
   292	pub fn gb20x_disable_clock_boost(
   293	    h: &mut impl SequencerHost,
   294	    pkt: &mut [u8; FSP_PACKET_BYTES],
   295	    polls: FspPolls,
   296	) -> Result<(), NvStatus> {
   297	    send_and_read(
   298	        h,
   299	        &[FSP_CLOCK_BOOST_FEATURE_DISABLE],
   300	        NVDM_TYPE_CLOCK_BOOST,
   301	        pkt,
   302	        polls,
   303	    )
   304	}
   305	
   306	/// `NV_FUSE0_PRI_BASE` (0x820000, `gpuGetPrimaryFuseBaseAddr_GH100`) +
   307	/// `NV_FUSE_ZB_OPT_SECURE_GSP_DEBUG_DIS` (0x74c); `_DATA` bit 0, 1 = debug disabled (prod).
   308	pub const NV_FUSE_OPT_SECURE_GSP_DEBUG_DIS: u32 = 0x0082_0000 + 0x74c;
   309	
   310	/// `NV_PMC0_PRI_BASE` (0) + `NV_PMC_ZB_SCRATCH_RESET_2(4)` (gb100 `dev_boot_zb.h`);
   311	/// `_CC_MODE_ENABLED` is bit 0.
   312	pub const NV_PMC_ZB_SCRATCH_RESET_2_CC: u32 = 0x580 + 4 * 4;
   313	
   314	/// `NV_ERR_INVALID_STATE`.
   315	const INVALID_STATE: NvStatus = NvStatus(0x40);
   316	/// `NV_HUBMMU0_PRI_BASE` + `NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI` (gb202), `_VAL` = 31:4.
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
   353	}
   354	#[cfg(test)]
   355	mod tests;

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2519,2885p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2519	/// `gsp_abi=595` boot (`nv_rs_core::gpu::gsp_boot_r595`). Refused with `-EOPNOTSUPP`
  2520	/// before any allocation while no bootstrap exists for the chip
  2521	/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
  2522	/// because R595 has no live RPC session yet (level >= 9 then reports `-EOPNOTSUPP`). If
  2523	/// the engine cannot be confirmed stopped, the buffers are kept (a device may still DMA
  2524	/// into them) and `-EIO` is returned.
  2525	#[inline(never)]
  2526	fn boot_gsp_rm_r595(
  2527	    lease: &GpuLease,
  2528	    boot_id: BootId,
  2529	    fw_family: GspFirmwareChipFamily,
  2530	    family: ArchFamily,
  2531	    loaded: &LoadedGspFirmware,
  2532	    level: u32,
  2533	) -> Result<(), i32> {
  2534	    let pci = lease.pci_token();
  2535	    let Some(class) = GspBootstrapClass::from_fw_family(fw_family) else {
  2536	        return Err(-95);
  2537	    };
  2538	    let _ = class;
  2539	    if !r595_bootstrap_available(fw_family) {
  2540	        return Err(-95);
  2541	    }
  2542	    // A previous boot left memory the device may still address: never re-enable mastering
  2543	    // or boot again until the GPU has been reset (stock marks it for recovery as well).
  2544	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  2545	    if r595_recovery_required(gpu_id) {
  2546	        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
  2547	    }
  2548	    // Every failure from here on may park the workspace and DMA context. Admit the boot
  2549	    // only if a parking slot is free, so a park never falls into the overflow path that
  2550	    // forgets its owner (Codex K3). The boot claim keeps it free until the boot returns.
  2551	    if !r595_park_slot_free() {
  2552	        return Err(-16);
  2553	    }
  2554	    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
  2555	    // anything is booted (the boot claim keeps it free until install).
  2556	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
  2557	        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
  2558	        if !pool.sessions.iter().any(|s| !s.active) {
  2559	            return Err(-12);
  2560	        }
  2561	    }
  2562	    let layout = SharedQueueLayout::silicon_default();
  2563	    let mut ws = HeapWorkspace::allocate()?;
  2564	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2565	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2566	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2567	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2568	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2569	    if let Err(e) = prepared {
  2570	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2571	        return Err(e);
  2572	    }
  2573	
  2574	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2575	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2576	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2577	    // (stock marks it so), so the latch is set even though nothing was published.
  2578	    let admitted = (|| {
  2579	        let mut guard = unsafe { lease.lock_register_io() }?;
  2580	        let mut probe = R595Host {
  2581	            regs: &mut guard,
  2582	            reg_save_area: [0; 8],
  2583	        };
  2584	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2585	            &mut probe,
  2586	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2587	        )
  2588	        .map_err(|e| {
  2589	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2590	                r595_latch_recovery(gpu_id);
  2591	            }
  2592	            status_errno(e)
  2593	        })
  2594	    })();
  2595	    if let Err(e) = admitted {
  2596	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2597	        return Err(e);
  2598	    }
  2599	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2600	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2601	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2602	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2603	        return Err(-5);
  2604	    }
  2605	    let mut touched = false;
  2606	    let mut cot_sent = false;
  2607	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2608	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  2609	    let mut halted = false;
  2610	    let mut clock_boost = false;
  2611	    let res = (|| {
  2612	        let mut guard = unsafe { lease.lock_register_io() }?;
  2613	        {
  2614	            let mut probe = R595Host {
  2615	                regs: &mut guard,
  2616	                reg_save_area: [0; 8],
  2617	            };
  2618	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  2619	            let st = ws.as_mut();
  2620	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  2621	                &mut probe,
  2622	                &mut st.r595_fsp_pkt,
  2623	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2624	            );
  2625	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  2626	                clock_boost as u8;
  2627	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  2628	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  2629	                .map_err(status_errno)?;
  2630	        }
  2631	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  2632	            // An unreadable FB-size register must not size the WPR heap.
  2633	            match guard.read(a) {
  2634	                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
  2635	                _ => Err(NvStatus(0x40)),
  2636	            }
  2637	        })
  2638	        .map_err(status_errno)?;
  2639	        let state = ws.as_mut();
  2640	        let payload = payload_boot_dma(state)?;
  2641	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  2642	        let cfg = GspBootConfig {
  2643	            boot_id,
  2644	            fb_size,
  2645	            wpr_meta_dma: wpr.mapping.address,
  2646	            radix3_elf_dma: payload.0,
  2647	            bootloader_dma: payload.3 .0,
  2648	            bootloader_size: payload.3 .1,
  2649	            signature_dma: payload.1,
  2650	            crash_report_dma: payload.2,
  2651	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
  2652	            ring_pages: GSP_RING_PAGES,
  2653	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  2654	            confidential_compute: false,
  2655	        };
  2656	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  2657	            .map_err(status_errno)?;
  2658	        state
  2659	            .wpr_meta
  2660	            .write_le_bytes(&mut state.wpr_bytes)
  2661	            .ok_or(-22)?;
  2662	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  2663	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  2664	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  2665	        let mut mem = DmaQueueMem {
  2666	            dma: &mut dma,
  2667	            buf: state.r595_queue.as_ref(),
  2668	            pages: &state.r595_queue_pages,
  2669	            len: layout.total_bytes() as usize,
  2670	        };
  2671	        let mut host = R595Host {
  2672	            regs: &mut guard,
  2673	            reg_save_area: [0; 8],
  2674	        };
  2675	        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
  2676	            system_info: &state.r595_sysinfo,
  2677	            registry: &state.r595_registry[..state.r595_registry_len],
  2678	        };
  2679	        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
  2680	            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
  2681	            fmc_hash384: fmc.hash384,
  2682	            fmc_signature: fmc.signature,
  2683	            fmc_public_key: fmc.public_key,
  2684	            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
  2685	            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
  2686	            app_version: 0,
  2687	            clock_boost_supported: clock_boost,
  2688	            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
  2689	        };
  2690	        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
  2691	            inp,
  2692	            pkt: &mut state.r595_fsp_pkt,
  2693	            cot: &mut state.r595_cot,
  2694	            touched: false,
  2695	            diag: Default::default(),
  2696	            cot_sent: false,
  2697	        };
  2698	        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
  2699	        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
  2700	            &mut host,
  2701	            &mut bootstrap,
  2702	            rpcs,
  2703	            &mut state.r595_q,
  2704	            &mut mem,
  2705	            &layout,
  2706	            &mut state.r595_elem,
  2707	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  2708	            &mut step,
  2709	        );
  2710	        if let Err(e) = ran {
  2711	            // Which step failed, its raw status, the GSP/FSP registers and the queue element
  2712	            // in hand (attempt-1 analysis: a post-COT failure left no other evidence).
  2713	            note_r595_failure(
  2714	                pci,
  2715	                &mut host,
  2716	                step,
  2717	                e,
  2718	                &state.r595_elem,
  2719	                &state.r595_q,
  2720	                &*bootstrap.pkt,
  2721	            );
  2722	        }
  2723	        touched = bootstrap.touched;
  2724	        cot_sent = bootstrap.cot_sent;
  2725	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  2726	            note_gb20x_diag(pci, &bootstrap.diag);
  2727	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  2728	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  2729	                r595_latch_recovery(gpu_id);
  2730	            }
  2731	        }
  2732	        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
  2733	            r595_latch_recovery(gpu_id);
  2734	        }
  2735	        let done = ran.map_err(status_errno)?;
  2736	        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
  2737	        if done.reset_required_events != 0 {
  2738	            r595_latch_recovery(gpu_id);
  2739	        }
  2740	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  2741	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  2742	        // rest, as stock does; the unload below runs either way.
  2743	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  2744	            sequence: done.next_rpc_sequence,
  2745	            fatal: false,
  2746	        };
  2747	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  2748	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  2749	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  2750	            &mut host,
  2751	            &mut state.r595_q,
  2752	            &mut mem,
  2753	            &mut state.r595_elem,
  2754	            &mut rpc,
  2755	            &mut state.r595_guest_info,
  2756	            send,
  2757	            reply,
  2758	        )
  2759	        .and_then(|(major, minor)| {
  2760	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  2761	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  2762	                &mut host,
  2763	                &mut state.r595_q,
  2764	                &mut mem,
  2765	                &mut state.r595_elem,
  2766	                &mut rpc,
  2767	                send,
  2768	                reply,
  2769	                &mut state.r595_static_info,
  2770	            )
  2771	        });
  2772	        let info = &state.r595_static_info;
  2773	        match &post_init {
  2774	            Ok(()) => unsafe {
  2775	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  2776	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  2777	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  2778	            },
  2779	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  2780	        }
  2781	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  2782	            keep = Some(rpc);
  2783	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  2784	            return Ok(());
  2785	        }
  2786	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  2787	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  2788	        // awaited. A clean halt lets the buffers go back.
  2789	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  2790	            &mut host,
  2791	            &mut state.r595_q,
  2792	            &mut mem,
  2793	            &mut state.r595_elem,
  2794	            &mut rpc,
  2795	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  2796	        );
  2797	        halted = unloaded.halted;
  2798	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  2799	        // halt still lets the buffers go, but the reset requirement must outlive them.
  2800	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  2801	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  2802	            r595_latch_recovery(gpu_id);
  2803	        }
  2804	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  2805	        // the suspend / HALTED observations (bit 1 / bit 0).
  2806	        unsafe {
  2807	            nv_rs_bringup_note(
  2808	                pci,
  2809	                NOTE_GSP_UNLOAD,
  2810	                match unloaded.status {
  2811	                    Ok(()) => 0,
  2812	                    Err(s) => 0x8000_0000 | s.0,
  2813	                },
  2814	            );
  2815	            nv_rs_bringup_note(
  2816	                pci,
  2817	                NOTE_GSP_UNLOAD_STATE,
  2818	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  2819	            );
  2820	        }
  2821	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  2822	        // follows does not replace it.
  2823	        post_init.map_err(status_errno)?;
  2824	        unloaded.status.map_err(status_errno)?;
  2825	        unsafe {
  2826	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  2827	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  2828	        }
  2829	        Ok(())
  2830	    })();
  2831	
  2832	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  2833	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  2834	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  2835	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  2836	    if let (Some(rpc), Ok(())) = (keep, &res) {
  2837	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  2838	        return Ok(());
  2839	    }
  2840	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  2841	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  2842	    // stock attempts it and only logs a failure.
  2843	    if clock_boost {
  2844	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  2845	            let mut host = R595Host {
  2846	                regs: &mut guard,
  2847	                reg_save_area: [0; 8],
  2848	            };
  2849	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  2850	                &mut host,
  2851	                &mut ws.as_mut().r595_fsp_pkt,
  2852	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2853	            )
  2854	            .is_err()
  2855	            {
  2856	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  2857	            }
  2858	        }
  2859	    }
  2860	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  2861	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  2862	    let _ = touched;
  2863	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  2864	        cot_sent,
  2865	        halted,
  2866	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  2867	        cot_sent && !halted && stop_gsp_engine(lease, family),
  2868	    );
  2869	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  2870	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  2871	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  2872	        if !retire_r595(gpu_id, pci, ws, dma) {
  2873	            return Err(res.err().unwrap_or(-5));
  2874	        }
  2875	    } else {
  2876	        // The COT may have been published and the halt is unconfirmed: contain (no new
  2877	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  2878	        // BME clear is noted; the memory stays owned either way.
  2879	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2880	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2881	        }
  2882	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  2883	        park_r595(gpu_id, ws, dma, true);
  2884	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  2885	        return Err(res.err().unwrap_or(-5));

exec
/bin/bash -lc 'sha256sum target/vm-gb202/root/nvidia_rs.ko kernel-open/nvidia_rs.ko; ls -l reports/codex-review-r595-round16.md; head -c 700 reports/codex-review-r595-round16.md; cat run-attempt.sh' in /mnt/6tb/nvdriver
 succeeded in 0ms:
8fb4246c3c35980219c8fe65130a777ba3b3e3a22062384edfd3c536615d7f81  target/vm-gb202/root/nvidia_rs.ko
8fb4246c3c35980219c8fe65130a777ba3b3e3a22062384edfd3c536615d7f81  kernel-open/nvidia_rs.ko
-rw-rw-r-- 1 darask darask 334231 Dec  4 11:34 reports/codex-review-r595-round16.md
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
session id: 01a23ee6-c51c-74a1-8a53-832a78b7f83b
--------
user
Adversarial review, round 16, pre-hardware. The gate-enabled build (R595_GB20X_FSP_BOOT_ENABLED=true at src/nvidia/kernel/gsp_bringup.rs:2318, module sha 8fb4246c) is about to boot GSP-RM 595.99.02 on a real GB202 (10de:2bb1) in a VFIO guest at bringup=1. Attempt 1 failed after stage 2 (notes 47530001 00000002 then 47530005 dead0001; analysis reports/blackwell-gb202-r595-attempt-1-analysis.md). Against s#!/bin/bash
cd /mnt/6tb/nvdriver
timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
echo $? > target/vm-gb202/qemu.rc

exec
/bin/bash -lc "tail -c 8500 reports/codex-review-r595-round16.md; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '524,660p;1000,1129p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
 2759	        .and_then(|(major, minor)| {
  2760	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  2761	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  2762	                &mut host,
  2763	                &mut state.r595_q,
  2764	                &mut mem,
  2765	                &mut state.r595_elem,
  2766	                &mut rpc,
  2767	                send,
  2768	                reply,
  2769	                &mut state.r595_static_info,
  2770	            )
  2771	        });
  2772	        let info = &state.r595_static_info;
  2773	        match &post_init {
  2774	            Ok(()) => unsafe {
  2775	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  2776	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  2777	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  2778	            },
  2779	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  2780	        }
  2781	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  2782	            keep = Some(rpc);
  2783	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  2784	            return Ok(());
  2785	        }
  2786	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  2787	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  2788	        // awaited. A clean halt lets the buffers go back.
  2789	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  2790	            &mut host,
  2791	            &mut state.r595_q,
  2792	            &mut mem,
  2793	            &mut state.r595_elem,
  2794	            &mut rpc,
  2795	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  2796	        );
  2797	        halted = unloaded.halted;
  2798	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  2799	        // halt still lets the buffers go, but the reset requirement must outlive them.
  2800	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  2801	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  2802	            r595_latch_recovery(gpu_id);
  2803	        }
  2804	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  2805	        // the suspend / HALTED observations (bit 1 / bit 0).
  2806	        unsafe {
  2807	            nv_rs_bringup_note(
  2808	                pci,
  2809	                NOTE_GSP_UNLOAD,
  2810	                match unloaded.status {
  2811	                    Ok(()) => 0,
  2812	                    Err(s) => 0x8000_0000 | s.0,
  2813	                },
  2814	            );
  2815	            nv_rs_bringup_note(
  2816	                pci,
  2817	                NOTE_GSP_UNLOAD_STATE,
  2818	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  2819	            );
  2820	        }
  2821	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  2822	        // follows does not replace it.
  2823	        post_init.map_err(status_errno)?;
  2824	        unloaded.status.map_err(status_errno)?;
  2825	        unsafe {
  2826	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  2827	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  2828	        }
  2829	        Ok(())
  2830	    })();
  2831	
  2832	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  2833	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  2834	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  2835	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  2836	    if let (Some(rpc), Ok(())) = (keep, &res) {
  2837	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  2838	        return Ok(());
  2839	    }
  2840	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  2841	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  2842	    // stock attempts it and only logs a failure.
  2843	    if clock_boost {
  2844	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  2845	            let mut host = R595Host {
  2846	                regs: &mut guard,
  2847	                reg_save_area: [0; 8],
  2848	            };
  2849	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  2850	                &mut host,
  2851	                &mut ws.as_mut().r595_fsp_pkt,
  2852	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2853	            )
  2854	            .is_err()
  2855	            {
  2856	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  2857	            }
  2858	        }
  2859	    }
  2860	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  2861	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  2862	    let _ = touched;
  2863	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  2864	        cot_sent,
  2865	        halted,
  2866	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  2867	        cot_sent && !halted && stop_gsp_engine(lease, family),
  2868	    );
  2869	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  2870	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  2871	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  2872	        if !retire_r595(gpu_id, pci, ws, dma) {
  2873	            return Err(res.err().unwrap_or(-5));
  2874	        }
  2875	    } else {
  2876	        // The COT may have been published and the halt is unconfirmed: contain (no new
  2877	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  2878	        // BME clear is noted; the memory stays owned either way.
  2879	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2880	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2881	        }
  2882	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  2883	        park_r595(gpu_id, ws, dma, true);
  2884	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  2885	        return Err(res.err().unwrap_or(-5));

exec
/bin/bash -lc 'sha256sum target/vm-gb202/root/nvidia_rs.ko kernel-open/nvidia_rs.ko; ls -l reports/codex-review-r595-round16.md; head -c 700 reports/codex-review-r595-round16.md; cat run-attempt.sh' in /mnt/6tb/nvdriver
 succeeded in 0ms:
8fb4246c3c35980219c8fe65130a777ba3b3e3a22062384edfd3c536615d7f81  target/vm-gb202/root/nvidia_rs.ko
8fb4246c3c35980219c8fe65130a777ba3b3e3a22062384edfd3c536615d7f81  kernel-open/nvidia_rs.ko
-rw-rw-r-- 1 darask darask 334231 Dec  4 11:34 reports/codex-review-r595-round16.md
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
session id: 01a23ee6-c51c-74a1-8a53-832a78b7f83b
--------
user
Adversarial review, round 16, pre-hardware. The gate-enabled build (R595_GB20X_FSP_BOOT_ENABLED=true at src/nvidia/kernel/gsp_bringup.rs:2318, module sha 8fb4246c) is about to boot GSP-RM 595.99.02 on a real GB202 (10de:2bb1) in a VFIO guest at bringup=1. Attempt 1 failed after stage 2 (notes 47530001 00000002 then 47530005 dead0001; analysis reports/blackwell-gb202-r595-attempt-1-analysis.md). Against s#!/bin/bash
cd /mnt/6tb/nvdriver
timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
echo $? > target/vm-gb202/qemu.rc

   524	/// One event during the INIT_DONE wait; `Some` ends the wait.
   525	fn init_done_event(
   526	    done: &mut R595InitDone,
   527	    rpc: RpcHeader,
   528	    plen: usize,
   529	    elem: &[u8; ELEMENT_BUF_BYTES],
   530	) -> Option<Result<R595InitDone, NvStatus>> {
   531	    match rpc.function {
   532	        event::GSP_INIT_DONE if rpc.sequence == 0 => {
   533	            if rpc.rpc_result != 0 {
   534	                return Some(Err(NvStatus(rpc.rpc_result)));
   535	            }
   536	            // A real reply carries `rpc_init_done_v17_00`; stock reads it unchecked.
   537	            if plen < 1 {
   538	                return Some(Err(NvStatus(0x25))); // NV_ERR_INVALID_DATA
   539	            }
   540	            done.is_d3hot = elem[PAYLOAD_OFF] != 0;
   541	            return Some(Ok(*done));
   542	        }
   543	        event::GSP_LOCKDOWN_NOTICE if plen >= 1 => {
   544	            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
   545	        }
   546	        event::PFM_REQ_HNDLR_STATE_SYNC_CALLBACK => {
   547	            done.pfm_state_sync_events = done.pfm_state_sync_events.saturating_add(1);
   548	        }
   549	        // Host-service requests. Stock `_kgspProcessRpcEvent` logs a failed handler and keeps
   550	        // polling ("soldier on"); on GB202 the generic-bootloader handler itself is the
   551	        // unsupported stub. The HS-binary service (`kgspLoadAndExecuteHsBinary_GA102`) is
   552	        // not implemented here: the request is recorded (attempt-1 candidate) and the wait
   553	        // goes on, so a GSP that depends on it ends in the INIT_DONE timeout with evidence.
   554	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   555	            done.load_exec_requests = done.load_exec_requests.saturating_add(1);
   556	            done.last_load_exec = rpc.function;
   557	        }
   558	        event::GSP_POST_NOCAT_RECORD => {
   559	            done.nocat_records_seen = done.nocat_records_seen.saturating_add(1);
   560	        }
   561	        f if is_fatal_event(f) => {
   562	            done.reset_required_events = done.reset_required_events.saturating_add(1);
   563	        }
   564	        _ => done.other_events = done.other_events.saturating_add(1),
   565	    }
   566	    None
   567	}
   568	
   569	/// `NV_PFALCON_FALCON_MAILBOX0` of GSP and the LibOS "processor suspended" flag
   570	/// (`INTERRUPT_PROCESSOR_SUSPENDED_VALUE`, `kernel_gsp_tu102.c`).
   571	const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
   572	const PROCESSOR_SUSPENDED: u32 = 0x8000_0000;
   573	/// GSP `NV_PRISCV_RISCV_CPUCTL` and its `HALTED` bit (4:4, ampere `dev_riscv_pri.h`).
   574	const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
   575	const CPUCTL_HALTED: u32 = 1 << 4;
   576	
   577	/// A register value that is real data: not all ones (dead bus / surprise removal) and not
   578	/// a PRI error code (`0xbadXXXXX`, the family stock's checked reads flag).
   579	pub const fn valid_reg_read(v: u32) -> bool {
   580	    v != u32::MAX && (v & 0xfff0_0000) != 0xbad0_0000
   581	}
   582	
   583	/// Idle-poll budgets (10 µs each) for [`unload_gsp_rm_r595`].
   584	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   585	pub struct R595UnloadPolls {
   586	    pub send: u32,
   587	    pub reply: u32,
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
   606	/// its reply (events in between are dropped), `kgspWaitForProcessorSuspend_TU102`
   607	/// (`MAILBOX0 & 0x8000_0000`), then `kgspTeardown_GH100` (`kflcnWaitForHaltRiscv_GA102`:
   608	/// `CPUCTL.HALTED`). Stock logs the RPC failure but still waits; so does this.
   609	/// `halted` reports whether `HALTED` was observed, independent of the RPC outcome: only
   610	/// a halted core lets the caller hand its DMA buffers back.
   611	#[inline(never)]
   612	#[allow(clippy::too_many_arguments)]
   613	pub fn unload_gsp_rm_r595<H: SequencerHost>(
   614	    host: &mut H,
   615	    q: &mut GspRpcQueue,
   616	    mem: &mut (impl QueueMem + ?Sized),
   617	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   618	    st: &mut R595Rpc,
   619	    polls: R595UnloadPolls,
   620	) -> R595Unload {
   621	    // bInPMTransition, bGc6Entering, pad, newLevel. `_issueRpcAndWait`: refused without a
   622	    // send once fatal (RESET_REQUIRED), stock result mapping, first matching reply wins.
   623	    let payload = [0u8; 8];
   624	    let rpc_status = issue_rpc_and_wait_r595(
   625	        host,
   626	        q,
   627	        mem,
   628	        elem,
   629	        st,
   630	        func::UNLOADING_GUEST_DRIVER,
   631	        &payload,
   632	        polls.send,
   633	        polls.reply,
   634	    )
   635	    .map(|_| ());
   636	    // An all-ones read is a dead bus or PRI error, never a valid flag.
   637	    let mut suspended = false;
   638	    for _ in 0..polls.suspend.max(1) {
   639	        match host.read32(NV_PGSP_FALCON_MAILBOX0) {
   640	            Ok(v) if valid_reg_read(v) && v & PROCESSOR_SUSPENDED != 0 => {
   641	                suspended = true;
   642	                break;
   643	            }
   644	            Ok(_) => host.delay_us(10),
   645	            Err(_) => break,
   646	        }
   647	    }
   648	    let mut halted = false;
   649	    let mut halt_status = Err(NV_ERR_TIMEOUT);
   650	    for _ in 0..polls.halt.max(1) {
   651	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
   652	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
   653	                halted = true;
   654	                halt_status = Ok(());
   655	                break;
   656	            }
   657	            Ok(_) => host.delay_us(10),
   658	            Err(e) => {
   659	                halt_status = Err(e);
   660	                break;
  1000	    *step = R595Step::SendSystemInfo;
  1001	    // `kgspSendInitRpcs`: both asynchronous, RPC sequence 0.
  1002	    send_rpc_r595(
  1003	        host,
  1004	        q,
  1005	        mem,
  1006	        elem,
  1007	        func::GSP_SET_SYSTEM_INFO,
  1008	        init_rpcs.system_info,
  1009	        0,
  1010	        polls.send,
  1011	    )?;
  1012	    // `rpcSetRegistry_v17_00`: a table larger than one RPC goes out as
  1013	    // `_issueRpcAsyncLarge` (first record + CONTINUATION_RECORDs, counted sequences).
  1014	    let mut rpc_sequence = 0u32;
  1015	    *step = R595Step::SendRegistry;
  1016	    send_rpc_large_r595(
  1017	        host,
  1018	        q,
  1019	        mem,
  1020	        elem,
  1021	        func::SET_REGISTRY,
  1022	        init_rpcs.registry,
  1023	        &mut rpc_sequence,
  1024	        polls.send,
  1025	    )?;
  1026	    *step = R595Step::ConfirmRunning;
  1027	    bootstrap.confirm_running(host)?;
  1028	    *step = R595Step::LinkStatusQueue;
  1029	    link_status_queue_r595(host, q, mem, layout, polls.link)?;
  1030	    *step = R595Step::WaitInitDone;
  1031	    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
  1032	    done.next_rpc_sequence = rpc_sequence;
  1033	    *step = R595Step::Done;
  1034	    Ok(done)
  1035	}
  1036	
  1037	/// Words of [`r595_failure_snapshot`].
  1038	pub const R595_SNAPSHOT_WORDS: usize = 25;
  1039	
  1040	/// Read-only evidence after a failed R595 boot step, in note order:
  1041	/// step, status, MAILBOX0, MAILBOX1, RISCV_CPUCTL, HWCFG2, GSP-FMC error scratch, FSP boot
  1042	/// scratch, then the queue element in `elem` (the last one sent or received): element
  1043	/// `seqNum`, `elemCount`, RPC `header_version`, `length`, `function`, `rpc_result`
  1044	/// (shared TX/RX scratch: it may be the last record sent, or one already consumed), then
  1045	/// the queue state: `last_rx_reject`, the four `MsgqEndpoint::pointers`, records received,
  1046	/// the last [`RX_HISTORY`] received RPC functions (oldest first), and the unserviced
  1047	/// host-service requests (`count << 16 | function`).
  1048	/// An unreadable register reads as 0xffff_ffff.
  1049	pub fn r595_failure_snapshot<H: SequencerHost>(
  1050	    h: &mut H,
  1051	    step: R595Step,
  1052	    status: NvStatus,
  1053	    elem: &[u8; ELEMENT_BUF_BYTES],
  1054	    q: &GspRpcQueue,
  1055	) -> [u32; R595_SNAPSHOT_WORDS] {
  1056	    use super::gsp_boot_gb20x::{NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR, NV_PGSP_FALCON_MAILBOX1};
  1057	    let mut rd = |a: u32| h.read32(a).unwrap_or(u32::MAX);
  1058	    let w = |o: usize| u32::from_le_bytes([elem[o], elem[o + 1], elem[o + 2], elem[o + 3]]);
  1059	    let ptr = q.msgq.pointers();
  1060	    // Ring slot of the i-th oldest of the last RX_HISTORY records.
  1061	    let hist = |i: usize| (q.rx_records as usize + i) % RX_HISTORY;
  1062	    [
  1063	        step as u32,
  1064	        status.0,
  1065	        rd(NV_PGSP_FALCON_MAILBOX0),
  1066	        rd(NV_PGSP_FALCON_MAILBOX1),
  1067	        rd(NV_PGSP_RISCV_CPUCTL),
  1068	        rd(super::gsp_fsp::NV_PGSP_FALCON_HWCFG2),
  1069	        rd(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR),
  1070	        rd(super::gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202),
  1071	        w(0x24),
  1072	        w(0x28),
  1073	        w(RPC_OFF),
  1074	        w(RPC_OFF + 8),
  1075	        w(RPC_OFF + 12),
  1076	        w(RPC_OFF + 16),
  1077	        q.last_rx_reject,
  1078	        ptr[0],
  1079	        ptr[1],
  1080	        ptr[2],
  1081	        ptr[3],
  1082	        q.rx_records,
  1083	        q.rx_history[hist(0)],
  1084	        q.rx_history[hist(1)],
  1085	        q.rx_history[hist(2)],
  1086	        q.rx_history[hist(3)],
  1087	        q.rpc_diag[diag::LOAD_EXEC],
  1088	    ]
  1089	}
  1090	
  1091	/// Largest RPC (header + payload) one queue message carries: `gspMsgQueueGetMaxRpcSize`
  1092	/// = `queueElementSizeMax - queueElementHdrSize`.
  1093	pub const MAX_RPC_BYTES: usize = ELEMENT_BUF_BYTES - RPC_OFF;
  1094	
  1095	/// `_issueRpcAsync` / `_issueRpcAsyncLarge`. A payload that fits one message is sent with
  1096	/// RPC sequence 0 (`rpcSendMessage(pSequence = NULL)`) and leaves `sequence` alone.
  1097	/// Otherwise the first record carries `function` and the first `MAX_RPC_BYTES - header`
  1098	/// payload bytes, then `CONTINUATION_RECORD` (71) messages carry the rest; every record
  1099	/// takes `*sequence` and increments it (`pRpc->sequence++`).
  1100	#[inline(never)]
  1101	#[allow(clippy::too_many_arguments)]
  1102	pub fn send_rpc_large_r595<H: SequencerHost>(
  1103	    host: &mut H,
  1104	    q: &mut GspRpcQueue,
  1105	    mem: &mut (impl QueueMem + ?Sized),
  1106	    elem: &mut [u8; ELEMENT_BUF_BYTES],
  1107	    function: u32,
  1108	    payload: &[u8],
  1109	    sequence: &mut u32,
  1110	    polls: u32,
  1111	) -> Result<(), NvStatus> {
  1112	    let chunk = MAX_RPC_BYTES - RPC_HEADER_BYTES;
  1113	    if payload.len() <= chunk {
  1114	        return send_rpc_r595(host, q, mem, elem, function, payload, 0, polls);
  1115	    }
  1116	    let mut f = function;
  1117	    for part in payload.chunks(chunk) {
  1118	        // `_kgspRpcSendMessage` takes `pRpc->sequence++` before it sends, so a failed
  1119	        // record still consumes its sequence.
  1120	        let seq = *sequence;
  1121	        *sequence = sequence.wrapping_add(1);
  1122	        send_rpc_r595(host, q, mem, elem, f, part, seq, polls)?;
  1123	        f = func::CONTINUATION_RECORD;
  1124	    }
  1125	    Ok(())
  1126	}
  1127	
  1128	#[cfg(test)]
  1129	mod tests;

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_fsp.rs | sed -n '80,430p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '90,490p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    80	pub const fn nvdm_to_seid(nvdm_type: u8) -> u8 {
    81	    if nvdm_type == NVDM_TYPE_INFOROM {
    82	        1
    83	    } else {
    84	        0
    85	    }
    86	}
    87	
    88	/// `kfspErrorCode2NvStatusMap_GH100`.
    89	pub const fn fsp_error_to_status(code: u32) -> NvStatus {
    90	    match code {
    91	        0x00 => NvStatus::OK,
    92	        0x9f => status::OBJECT_NOT_FOUND,
    93	        0x9e | 0xa1 => status::INVALID_DATA,
    94	        0x1e3 => status::INVALID_ARGUMENT,
    95	        _ => status::GENERIC,
    96	    }
    97	}
    98	
    99	/// `MCTP_PACKET_STATE`.
   100	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   101	pub enum PacketState {
   102	    Start,
   103	    Intermediate,
   104	    End,
   105	    Single,
   106	}
   107	
   108	/// Poll budgets (each poll waits 10 µs). `GPU_TIMEOUT_DEFAULT` is 4 s on silicon.
   109	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   110	pub struct FspPolls {
   111	    pub can_send: u32,
   112	    pub response: u32,
   113	}
   114	
   115	impl FspPolls {
   116	    pub const SILICON: Self = Self {
   117	        can_send: 400_000,
   118	        response: 400_000,
   119	    };
   120	}
   121	
   122	fn ememc_offset(v: u32) -> u32 {
   123	    ((v >> 2) & 0x3f) + ((v >> 8) & 0xff) * DWORDS_PER_EMEM_BLOCK
   124	}
   125	
   126	/// `_kfspConfigEmemc_GH100` (offset in dwords).
   127	fn config_ememc(
   128	    h: &mut impl SequencerHost,
   129	    offset: u32,
   130	    aincw: bool,
   131	    aincr: bool,
   132	) -> Result<(), NvStatus> {
   133	    let blk = offset / DWORDS_PER_EMEM_BLOCK;
   134	    let offs = offset % DWORDS_PER_EMEM_BLOCK;
   135	    let mut v = ((offs & 0x3f) << 2) | ((blk & 0xff) << 8);
   136	    if aincw {
   137	        v |= EMEMC_AINCW;
   138	    }
   139	    if aincr {
   140	        v |= EMEMC_AINCR;
   141	    }
   142	    h.write32(NV_PFSP_EMEMC_RM, v)
   143	}
   144	
   145	fn le32(b: &[u8], i: usize) -> u32 {
   146	    let mut w = [0u8; 4];
   147	    copy_bytes_novec(&mut w, &b[i * 4..i * 4 + 4]);
   148	    u32::from_le_bytes(w)
   149	}
   150	
   151	/// `kfspCanSendPacket_GH100`: both channel-RM queues empty.
   152	pub fn can_send(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
   153	    let ch = h.read32(NV_PFSP_QUEUE_HEAD_RM)?;
   154	    let ct = h.read32(NV_PFSP_QUEUE_TAIL_RM)?;
   155	    let mh = h.read32(NV_PFSP_MSGQ_HEAD_RM)?;
   156	    let mt = h.read32(NV_PFSP_MSGQ_TAIL_RM)?;
   157	    Ok(ch == ct && mh == mt)
   158	}
   159	
   160	/// `kfspIsResponseAvailable_GH100`.
   161	pub fn response_available(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
   162	    let mh = h.read32(NV_PFSP_MSGQ_HEAD_RM)?;
   163	    let mt = h.read32(NV_PFSP_MSGQ_TAIL_RM)?;
   164	    Ok(mh != mt)
   165	}
   166	
   167	/// `kfspSendPacket_GH100` (with `kfspPollForCanSend`).
   168	pub fn send_packet(
   169	    h: &mut impl SequencerHost,
   170	    packet: &[u8],
   171	    polls: FspPolls,
   172	) -> Result<(), NvStatus> {
   173	    if packet.is_empty() || packet.len() > FSP_PACKET_BYTES {
   174	        return Err(status::INVALID_ARGUMENT);
   175	    }
   176	    let mut ok = false;
   177	    for _ in 0..polls.can_send.max(1) {
   178	        if can_send(h)? {
   179	            ok = true;
   180	            break;
   181	        }
   182	        h.delay_us(10);
   183	    }
   184	    // Final check at expiry, as `gpuTimeoutCondWait` in `kfspPollForCanSend`.
   185	    if !ok {
   186	        ok = can_send(h)?;
   187	    }
   188	    if !ok {
   189	        return Err(status::INSUFFICIENT_RESOURCES);
   190	    }
   191	    config_ememc(h, 0, true, false)?;
   192	    // `_kfspWriteToEmem_GH100`
   193	    let start = ememc_offset(h.read32(NV_PFSP_EMEMC_RM)?);
   194	    let words = packet.len() / 4;
   195	    for i in 0..words {
   196	        h.write32(NV_PFSP_EMEMD_RM, le32(packet, i))?;
   197	    }
   198	    let mut written = words as u32;
   199	    let left = packet.len() % 4;
   200	    if left != 0 {
   201	        let mut w = [0u8; 4];
   202	        copy_bytes_novec(&mut w[..left], &packet[packet.len() - left..]);
   203	        h.write32(NV_PFSP_EMEMD_RM, u32::from_le_bytes(w))?;
   204	        written += 1;
   205	    }
   206	    let end = ememc_offset(h.read32(NV_PFSP_EMEMC_RM)?);
   207	    if end.wrapping_sub(start) != written {
   208	        // The C asserts and returns NV_ERR_INVALID_STATE from the helper; its caller
   209	        // ignores that value and still publishes the packet. Kept: the queue update follows.
   210	    }
   211	    let padded = packet.len().div_ceil(4) * 4;
   212	    // `_kfspUpdateQueueHeadTail_GH100`: tail first, then head.
   213	    h.write32(NV_PFSP_QUEUE_TAIL_RM, (padded - 4) as u32)?;
   214	    h.write32(NV_PFSP_QUEUE_HEAD_RM, 0)?;
   215	    Ok(())
   216	}
   217	
   218	/// `kfspReadPacket_GH100`: one packet from the message queue into `buf`; returns its size.
   219	pub fn read_packet(
   220	    h: &mut impl SequencerHost,
   221	    buf: &mut [u8; FSP_PACKET_BYTES],
   222	) -> Result<usize, NvStatus> {
   223	    let head = h.read32(NV_PFSP_MSGQ_HEAD_RM)?;
   224	    let tail = h.read32(NV_PFSP_MSGQ_TAIL_RM)?;
   225	    let size = tail.wrapping_sub(head).wrapping_add(4) as usize;
   226	    if !(4..=FSP_PACKET_BYTES).contains(&size) {
   227	        return Err(status::INVALID_DATA);
   228	    }
   229	    config_ememc(h, 0, false, true)?;
   230	    for i in 0..size / 4 {
   231	        let v = h.read32(NV_PFSP_EMEMD_RM)?;
   232	        copy_bytes_novec(&mut buf[i * 4..i * 4 + 4], &v.to_le_bytes());
   233	    }
   234	    let end = ememc_offset(h.read32(NV_PFSP_EMEMC_RM)?);
   235	    // `_kfspUpdateMsgQueueHeadTail_GH100(head, head)`: tail first, then head.
   236	    h.write32(NV_PFSP_MSGQ_TAIL_RM, head)?;
   237	    h.write32(NV_PFSP_MSGQ_HEAD_RM, head)?;
   238	    if end != (size / 4) as u32 {
   239	        return Err(status::INVALID_STATE);
   240	    }
   241	    // The C rounds an unaligned size down when reading; the size it reports is unrounded.
   242	    Ok(size)
   243	}
   244	
   245	/// `kfspGetPacketInfo_GH100` + `kfspValidateMctpPayloadHeader_GH100`.
   246	pub fn packet_info(packet: &[u8]) -> Result<PacketState, NvStatus> {
   247	    if packet.len() < 4 {
   248	        return Err(status::INVALID_DATA);
   249	    }
   250	    let h = le32(packet, 0);
   251	    let state = match (h >> 31 & 1, h >> 30 & 1) {
   252	        (1, 0) => PacketState::Start,
   253	        (0, 1) => PacketState::End,
   254	        (1, 1) => PacketState::Single,
   255	        _ => PacketState::Intermediate,
   256	    };
   257	    if matches!(state, PacketState::Start | PacketState::Single) {
   258	        if packet.len() < 8 {
   259	            return Err(status::INVALID_DATA);
   260	        }
   261	        let p = le32(packet, 1);
   262	        if p & 0x7f != MCTP_MSG_HEADER_TYPE_VENDOR_PCI
   263	            || (p >> 8) & 0xffff != MCTP_MSG_HEADER_VENDOR_ID_NV
   264	        {
   265	            return Err(status::INVALID_DATA);
   266	        }
   267	        if packet.len() < MCTP_HEADER_BYTES + 1 {
   268	            return Err(status::INVALID_DATA);
   269	        }
   270	    }
   271	    Ok(state)
   272	}
   273	
   274	/// `kfspSendMessage`: `payload` as one or more packets of NVDM type `nvdm_type`.
   275	pub fn send_message(
   276	    h: &mut impl SequencerHost,
   277	    payload: &[u8],
   278	    nvdm_type: u8,
   279	    pkt: &mut [u8; FSP_PACKET_BYTES],
   280	    polls: FspPolls,
   281	) -> Result<(), NvStatus> {
   282	    let header = 8usize;
   283	    let packet_size = (payload.len() + header).min(FSP_PACKET_BYTES);
   284	    let cap = packet_size - header;
   285	    let single = payload.len() <= cap;
   286	    zero_bytes_novec(&mut pkt[..packet_size]);
   287	    let seid = nvdm_to_seid(nvdm_type);
   288	    let mut seq = 0u8;
   289	    copy_bytes_novec(
   290	        &mut pkt[0..4],
   291	        &mctp_header(true, single, seid, seq).to_le_bytes(),
   292	    );
   293	    copy_bytes_novec(&mut pkt[4..8], &nvdm_header(nvdm_type).to_le_bytes());
   294	    let first = payload.len().min(cap);
   295	    copy_bytes_novec(&mut pkt[header..header + first], &payload[..first]);
   296	    send_packet(h, &pkt[..first + header], polls)?;
   297	    if !single {
   298	        let mut sent = first;
   299	        let cap = FSP_PACKET_BYTES - 4;
   300	        while sent < payload.len() {
   301	            let left = payload.len() - sent;
   302	            let last = left <= cap;
   303	            let cur = if last { left } else { cap };
   304	            seq = seq.wrapping_add(1);
   305	            copy_bytes_novec(
   306	                &mut pkt[0..4],
   307	                &mctp_header(false, last, seid, seq % 4).to_le_bytes(),
   308	            );
   309	            copy_bytes_novec(&mut pkt[4..4 + cur], &payload[sent..sent + cur]);
   310	            send_packet(h, &pkt[..cur + 4], polls)?;
   311	            sent += cur;
   312	        }
   313	    }
   314	    Ok(())
   315	}
   316	
   317	/// `kfspWaitForResponse` after `kfspSetResponseTimeout`.
   318	fn wait_response(h: &mut impl SequencerHost, polls: FspPolls) -> Result<(), NvStatus> {
   319	    for _ in 0..polls.response.max(1) {
   320	        if response_available(h)? {
   321	            return Ok(());
   322	        }
   323	        h.delay_us(10);
   324	    }
   325	    if response_available(h)? {
   326	        Ok(())
   327	    } else {
   328	        Err(status::TIMEOUT)
   329	    }
   330	}
   331	
   332	/// `kfspReadMessage` + `kfspProcessNvdmMessage_GH100` with no caller buffer (the boot
   333	/// commands pass `NULL`): a single-packet `FSP_RESPONSE`/`SMBPBI` command response.
   334	/// Returns the status `kfspProcessCommandResponse_GH100` maps the FSP error code to.
   335	pub fn read_response(
   336	    h: &mut impl SequencerHost,
   337	    pkt: &mut [u8; FSP_PACKET_BYTES],
   338	    polls: FspPolls,
   339	) -> Result<NvStatus, NvStatus> {
   340	    if !response_available(h)? {
   341	        return Ok(NvStatus::OK);
   342	    }
   343	    wait_response(h, polls)?;
   344	    let size = read_packet(h, pkt)?;
   345	    let state = packet_info(&pkt[..size])?;
   346	    if state != PacketState::Single {
   347	        // A multi-packet response needs a caller buffer, which the boot path never gives.
   348	        return Err(status::INSUFFICIENT_RESOURCES);
   349	    }
   350	    let body = &pkt[MCTP_HEADER_BYTES..size];
   351	    // `kfspProcessNvdmMessage_GH100`: byte 0 is the NVDM type.
   352	    match body.first().copied() {
   353	        Some(NVDM_TYPE_FSP_RESPONSE | NVDM_TYPE_SMBPBI) => {
   354	            // `NVDM_PAYLOAD_COMMAND_RESPONSE` (packed): taskId, commandNvdmType, errorCode.
   355	            if body.len() < 1 + 12 {
   356	                return Err(status::INVALID_DATA);
   357	            }
   358	            let mut w = [0u8; 4];
   359	            copy_bytes_novec(&mut w, &body[9..13]);
   360	            Ok(fsp_error_to_status(u32::from_le_bytes(w)))
   361	        }
   362	        _ => Err(status::NOT_SUPPORTED),
   363	    }
   364	}
   365	
   366	/// Diagnostics: the fields of the last single-packet response left in `pkt` by
   367	/// [`read_response`]: NVDM type, `taskId`, `commandNvdmType`, `errorCode` (packed
   368	/// `NVDM_PAYLOAD_COMMAND_RESPONSE`). If `pkt` does not hold a response (e.g. a receive
   369	/// timed out and the outgoing request is still there), the NVDM type is reported and the
   370	/// other three words are `u32::MAX`, so a request is never read as an FSP verdict.
   371	pub fn last_response_fields(pkt: &[u8; FSP_PACKET_BYTES]) -> [u32; 4] {
   372	    let b = &pkt[MCTP_HEADER_BYTES..];
   373	    let w = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
   374	    match b[0] {
   375	        NVDM_TYPE_FSP_RESPONSE | NVDM_TYPE_SMBPBI => [u32::from(b[0]), w(1), w(5), w(9)],
   376	        t => [u32::from(t), u32::MAX, u32::MAX, u32::MAX],
   377	    }
   378	}
   379	
   380	/// `kfspSendAndReadMessage_IMPL(.., pResponsePayload = NULL, 0)` (not busy).
   381	pub fn send_and_read(
   382	    h: &mut impl SequencerHost,
   383	    payload: &[u8],
   384	    nvdm_type: u8,
   385	    pkt: &mut [u8; FSP_PACKET_BYTES],
   386	    polls: FspPolls,
   387	) -> Result<(), NvStatus> {
   388	    send_message(h, payload, nvdm_type, pkt, polls)?;
   389	    wait_response(h, polls)?;
   390	    let st = read_response(h, pkt, polls)?;
   391	    if st == NvStatus::OK {
   392	        Ok(())
   393	    } else {
   394	        Err(st)
   395	    }
   396	}
   397	
   398	/// `kfspWaitForSecureBoot_GB202`: FSP finished its own boot (`I2CS_SCRATCH == 0xff`).
   399	pub fn wait_secure_boot_gb202(h: &mut impl SequencerHost, polls: u32) -> Result<(), NvStatus> {
   400	    for _ in 0..polls.max(1) {
   401	        if h.read32(NV_THERM_I2CS_SCRATCH_GB202)? == FSP_BOOT_COMPLETE_SUCCESS {
   402	            return Ok(());
   403	        }
   404	        h.delay_us(10);
   405	    }
   406	    // `gpuTimeoutCondWait` tests the condition once more when the deadline has passed.
   407	    if h.read32(NV_THERM_I2CS_SCRATCH_GB202)? == FSP_BOOT_COMPLETE_SUCCESS {
   408	        return Ok(());
   409	    }
   410	    Err(status::TIMEOUT)
   411	}
   412	
   413	/// `_kfspIsGspTargetMaskReleased`: GSP's `HWCFG2` reads non-zero and not `0xbadf41xx`.
   414	pub fn gsp_target_mask_released(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
   415	    let v = h.read32(NV_PGSP_FALCON_HWCFG2)?;
   416	    Ok(v != 0 && (v & 0xffff_ff00) != 0xbadf_4100)
   417	}
   418	
   419	/// FRTS ("firmware runtime security") size: `NV_PGC6_AON_FRTS_INPUT_WPR_SIZE_..._1MB_IN_4K
   420	/// << 12`, used for both the sysmem and the vidmem copy.
   421	pub const FRTS_BYTES: u64 = 0x100 << 12;
   422	
   423	/// `kpmuReservedMemorySizeGet` on a self-init PMU (GB100/GB102/GB11x/GB20x incl.
   424	/// GB20B/GB20C): align128K(backing store 0x900000 + surfaces 0x1000000 + misc 4 KiB).
   425	pub const PMU_RESERVED_SELF_INIT: u64 = (0x90_0000 + 0x100_0000 + 0x1000 + 0x1_ffff) & !0x1_ffff;
   426	
   427	/// `memmgrGetFBEndReserveSizeEstimate_GB100` (GB10x and GB20x).
   428	pub const FB_END_RESERVE_ESTIMATE_GB100: u64 = 0x22_0000;
   429	
   430	/// `NVDM_PAYLOAD_COT.frtsVidmemOffset` for GB20x on a normal boot (no `RmGspWprEndMargin`

 succeeded in 0ms:
    90	    #[default]
    91	    None = 0,
    92	    SigningMaterial = 1,
    93	    SecureBoot = 2,
    94	    ClockBoost = 3,
    95	    Cot = 4,
    96	    TargetMask = 5,
    97	    Lockdown = 6,
    98	    FmcError = 7,
    99	    Mailbox = 8,
   100	    RiscvInactive = 9,
   101	}
   102	
   103	/// Evidence stock prints on these failures (`kfspDumpDebugState_GB100`,
   104	/// `kgspFmcReportErrorCode_GH100`, the lockdown-timeout mailbox dump), captured read-only
   105	/// before the caller cleans up. After any failure past `SecureBoot` the GPU needs a
   106	/// function-level reset before GSP can be started again (stock marks it for recovery).
   107	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   108	pub struct Gb20xDiag {
   109	    pub stage: Gb20xStage,
   110	    pub status: u32,
   111	    pub fsp_boot_scratch: u32,
   112	    pub fmc_error: u32,
   113	    pub mailbox0: u32,
   114	    pub mailbox1: u32,
   115	    pub hwcfg2: u32,
   116	    pub riscv_cpuctl: u32,
   117	}
   118	
   119	impl Gb20xFspBootstrap<'_> {
   120	    fn fail<H: SequencerHost>(&mut self, h: &mut H, stage: Gb20xStage, e: NvStatus) -> NvStatus {
   121	        if stage == Gb20xStage::SigningMaterial {
   122	            // Refused before touching the GPU at all.
   123	            self.diag = Gb20xDiag {
   124	                stage,
   125	                status: e.0,
   126	                ..Gb20xDiag::default()
   127	            };
   128	            return e;
   129	        }
   130	        // Best effort: a register that cannot be read stays 0.
   131	        let mut rd = |a: u32| h.read32(a).unwrap_or(0);
   132	        self.diag = Gb20xDiag {
   133	            stage,
   134	            status: e.0,
   135	            fsp_boot_scratch: rd(gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202),
   136	            fmc_error: rd(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR),
   137	            mailbox0: rd(NV_PGSP_FALCON_MAILBOX0),
   138	            mailbox1: rd(NV_PGSP_FALCON_MAILBOX1),
   139	            hwcfg2: rd(gsp_fsp::NV_PGSP_FALCON_HWCFG2),
   140	            riscv_cpuctl: rd(NV_PGSP_RISCV_CPUCTL),
   141	        };
   142	        e
   143	    }
   144	}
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
   243	        }
   244	        Ok(())
   245	    }
   246	}
   247	
   248	const NOT_READY: NvStatus = NvStatus(0x55);
   249	
   250	/// `_kgspLockdownReleasedOrFmcError`: GSP-FMC either released PRIV lockdown or logged an
   251	/// error in MAILBOX0. A MAILBOX0/1 pair that still echoes the boot-args address means the
   252	/// FMC has not consumed it yet (not an error code), so keep waiting.
   253	fn lockdown_released_or_fmc_error(
   254	    h: &mut impl SequencerHost,
   255	    fmc_params_dma: u64,
   256	) -> Result<bool, NvStatus> {
   257	    let mb0 = h.read32(NV_PGSP_FALCON_MAILBOX0)?;
   258	    if mb0 != 0
   259	        && mb0 == fmc_params_dma as u32
   260	        && h.read32(NV_PGSP_FALCON_MAILBOX1)? == (fmc_params_dma >> 32) as u32
   261	    {
   262	        return Ok(false);
   263	    }
   264	    let hwcfg2 = h.read32(gsp_fsp::NV_PGSP_FALCON_HWCFG2)?;
   265	    Ok(hwcfg2 & HWCFG2_RISCV_BR_PRIV_LOCKDOWN == 0 || mb0 != 0)
   266	}
   267	/// `fsp_nvdm_format.h` / `fsp_clock_boost_rpc.h`.
   268	pub const NVDM_TYPE_CAPS_QUERY: u8 = 0x16;
   269	pub const NVDM_TYPE_CLOCK_BOOST: u8 = 0x20;
   270	const FSP_CLOCK_BOOST_FEATURE_DISABLE: u8 = 0;
   271	const FSP_CLOCK_BOOST_FEATURE_ENABLE: u8 = 1;
   272	
   273	/// `kfspCheckForClockBoostCapability_GB100`: `CAPS_QUERY` with sub-message
   274	/// `NVDM_TYPE_CLOCK_BOOST`; supported iff FSP answers success. Any failure means "not
   275	/// supported" (stock only logs it).
   276	pub fn gb20x_query_clock_boost(
   277	    h: &mut impl SequencerHost,
   278	    pkt: &mut [u8; FSP_PACKET_BYTES],
   279	    polls: FspPolls,
   280	) -> bool {
   281	    send_and_read(
   282	        h,
   283	        &[NVDM_TYPE_CLOCK_BOOST],
   284	        NVDM_TYPE_CAPS_QUERY,
   285	        pkt,
   286	        polls,
   287	    )
   288	    .is_ok()
   289	}
   290	
   291	/// FSP state destroy (`kern_fsp.c`): disable clock boost again when it was supported.
   292	pub fn gb20x_disable_clock_boost(
   293	    h: &mut impl SequencerHost,
   294	    pkt: &mut [u8; FSP_PACKET_BYTES],
   295	    polls: FspPolls,
   296	) -> Result<(), NvStatus> {
   297	    send_and_read(
   298	        h,
   299	        &[FSP_CLOCK_BOOST_FEATURE_DISABLE],
   300	        NVDM_TYPE_CLOCK_BOOST,
   301	        pkt,
   302	        polls,
   303	    )
   304	}
   305	
   306	/// `NV_FUSE0_PRI_BASE` (0x820000, `gpuGetPrimaryFuseBaseAddr_GH100`) +
   307	/// `NV_FUSE_ZB_OPT_SECURE_GSP_DEBUG_DIS` (0x74c); `_DATA` bit 0, 1 = debug disabled (prod).
   308	pub const NV_FUSE_OPT_SECURE_GSP_DEBUG_DIS: u32 = 0x0082_0000 + 0x74c;
   309	
   310	/// `NV_PMC0_PRI_BASE` (0) + `NV_PMC_ZB_SCRATCH_RESET_2(4)` (gb100 `dev_boot_zb.h`);
   311	/// `_CC_MODE_ENABLED` is bit 0.
   312	pub const NV_PMC_ZB_SCRATCH_RESET_2_CC: u32 = 0x580 + 4 * 4;
   313	
   314	/// `NV_ERR_INVALID_STATE`.
   315	const INVALID_STATE: NvStatus = NvStatus(0x40);
   316	/// `NV_HUBMMU0_PRI_BASE` + `NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI` (gb202), `_VAL` = 31:4.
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
   353	}
   354	#[cfg(test)]
   355	mod tests;

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1690,1810p;2044,2220p;2370,2482p'; grep -nE 'parked|retire_r595|R595_PARKED|stop_gsp_engine|boot_gsp_rm\\(' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1690	    active: bool,
  1691	    /// Why it is parked: `true` = the device may still address the memory (reset
  1692	    /// required, latched in `R595_RECOVERY`); `false` = host cleanup failed after the
  1693	    /// device was proven quiet (cleanup pending; Codex K6). Both block a new boot of
  1694	    /// this GPU while the slot is held.
  1695	    reset_required: bool,
  1696	    workspace: *mut GspWorkspace,
  1697	    dma: Option<LinuxDma>,
  1698	}
  1699	
  1700	const MAX_PARKED_R595: usize = 4;
  1701	static mut R595_PARKED: [ParkedR595; MAX_PARKED_R595] = [const {
  1702	    ParkedR595 {
  1703	        gpu_id: 0,
  1704	        active: false,
  1705	        reset_required: false,
  1706	        workspace: ptr::null_mut(),
  1707	        dma: None,
  1708	    }
  1709	}; MAX_PARKED_R595];
  1710	
  1711	/// GPUs that need a reset before another R595 boot (`gpu_id + 1`; 0 = free slot). Kept
  1712	/// apart from the parking table so the latch survives even when no parking slot is left;
  1713	/// an overflow refuses every R595 boot.
  1714	static R595_RECOVERY: [core::sync::atomic::AtomicU32; 16] =
  1715	    [const { core::sync::atomic::AtomicU32::new(0) }; 16];
  1716	static R595_RECOVERY_OVERFLOW: core::sync::atomic::AtomicBool =
  1717	    core::sync::atomic::AtomicBool::new(false);
  1718	/// One R595 boot at a time, claimed before the firmware request: serialises the latch
  1719	/// check, the boot and `R595_PARKED` across GPUs and entry paths.
  1720	static R595_BOOT_BUSY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
  1721	
  1722	struct R595BootClaim;
  1723	
  1724	impl R595BootClaim {
  1725	    fn take() -> Option<Self> {
  1726	        use core::sync::atomic::Ordering;
  1727	        R595_BOOT_BUSY
  1728	            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
  1729	            .ok()
  1730	            .map(|_| Self)
  1731	    }
  1732	}
  1733	
  1734	impl Drop for R595BootClaim {
  1735	    fn drop(&mut self) {
  1736	        R595_BOOT_BUSY.store(false, core::sync::atomic::Ordering::Release);
  1737	    }
  1738	}
  1739	
  1740	/// Latches "reset required" for `gpu_id`.
  1741	fn r595_latch_recovery(gpu_id: u32) {
  1742	    use core::sync::atomic::Ordering;
  1743	    let key = gpu_id.wrapping_add(1);
  1744	    if R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key) {
  1745	        return;
  1746	    }
  1747	    for s in R595_RECOVERY.iter() {
  1748	        if s.compare_exchange(0, key, Ordering::AcqRel, Ordering::Acquire).is_ok() {
  1749	            return;
  1750	        }
  1751	    }
  1752	    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
  1753	}
  1754	
  1755	/// Whether `gpu_id` needs a reset before any new R595 boot.
  1756	fn r595_recovery_required(gpu_id: u32) -> bool {
  1757	    use core::sync::atomic::Ordering;
  1758	    let key = gpu_id.wrapping_add(1);
  1759	    R595_RECOVERY_OVERFLOW.load(Ordering::Acquire)
  1760	        || R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key)
  1761	        || r595_cleanup_pending(gpu_id)
  1762	}
  1763	
  1764	/// Whether `gpu_id` still has parked R595 memory (either reason). Callers hold the R595
  1765	/// boot claim.
  1766	fn r595_cleanup_pending(gpu_id: u32) -> bool {
  1767	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| p.active && p.gpu_id == gpu_id) }
  1768	}
  1769	
  1770	/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
  1771	fn r595_park_slot_free() -> bool {
  1772	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| !p.active) }
  1773	}
  1774	
  1775	/// Keeps `ws` and `dma` alive for `gpu_id`. With no free slot they are leaked on purpose
  1776	/// (still never freed under a possibly live device).
  1777	#[inline(never)]
  1778	fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
  1779	    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
  1780	    let slot = parked.iter_mut().find(|p| !p.active);
  1781	    if reset_required || slot.is_none() {
  1782	        // With no slot left nothing else would block a new boot of this GPU.
  1783	        r595_latch_recovery(gpu_id);
  1784	    }
  1785	    match slot {
  1786	        Some(slot) => {
  1787	            slot.gpu_id = gpu_id;
  1788	            slot.active = true;
  1789	            slot.reset_required = reset_required;
  1790	            slot.workspace = ws.into_raw();
  1791	            slot.dma = Some(dma);
  1792	        }
  1793	        None => {
  1794	            let _ = ws.into_raw();
  1795	            mem::forget(dma);
  1796	        }
  1797	    }
  1798	}
  1799	
  1800	/// Returns `true` if `gpu_id` (or any GPU when `gpu_id == 0`) has an active live GSP-RM RPC session.
  1801	pub fn has_active_session(gpu_id: u32) -> bool {
  1802	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_active(gpu_id) }
  1803	}
  1804	
  1805	/// Returns `true` if `gpu_id` (exact match, `0` included) has an active live GSP-RM
  1806	/// session. `nv_rs_gpu_first_open` uses it to reuse a session instead of booting GSP a
  1807	/// second time for a GPU that already owns one.
  1808	pub fn has_session_for(gpu_id: u32) -> bool {
  1809	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_session(gpu_id) }
  1810	}
  2044	/// The R595 shared queue block, reached word by word (`read/write_shared_word`) and entry
  2045	/// by entry (`read/write_backing`): GSP writes other parts of the same coherent block
  2046	/// concurrently, so it is never copied wholesale.
  2047	struct DmaQueueMem<'a> {
  2048	    dma: &'a mut LinuxDma,
  2049	    /// The contiguous block, or `None` when the block is `pages`.
  2050	    buf: Option<&'a DmaBuffer>,
  2051	    pages: &'a [Option<DmaBuffer>],
  2052	    len: usize,
  2053	}
  2054	
  2055	impl DmaQueueMem<'_> {
  2056	    /// The buffer holding byte `off` and the offset inside it.
  2057	    fn at(&self, off: usize) -> Option<(&DmaBuffer, usize)> {
  2058	        match self.buf {
  2059	            Some(b) => Some((b, off)),
  2060	            None => Some((self.pages.get(off / 0x1000)?.as_ref()?, off % 0x1000)),
  2061	        }
  2062	    }
  2063	    /// Bytes from `off` to the end of its buffer.
  2064	    fn run(&self, off: usize) -> usize {
  2065	        match self.buf {
  2066	            Some(_) => self.len - off,
  2067	            None => 0x1000 - off % 0x1000,
  2068	        }
  2069	    }
  2070	}
  2071	
  2072	impl QueueMem for DmaQueueMem<'_> {
  2073	    fn len(&self) -> usize {
  2074	        self.len
  2075	    }
  2076	    fn rd32(&mut self, off: usize) -> Option<u32> {
  2077	        if off + 4 > self.len || off % 4 != 0 {
  2078	            return None;
  2079	        }
  2080	        let (b, o) = self.at(off)?;
  2081	        let (backing, mapping) = (b.backing, b.mapping);
  2082	        unsafe { self.dma.read_shared_word(&backing, &mapping, o as u64) }.ok()
  2083	    }
  2084	    fn wr32(&mut self, off: usize, v: u32) -> Option<()> {
  2085	        if off + 4 > self.len || off % 4 != 0 {
  2086	            return None;
  2087	        }
  2088	        let (b, o) = self.at(off)?;
  2089	        let (backing, mapping) = (b.backing, b.mapping);
  2090	        unsafe { self.dma.write_shared_word(&backing, &mapping, o as u64, v) }.ok()
  2091	    }
  2092	    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {
  2093	        if off + dst.len() > self.len {
  2094	            return None;
  2095	        }
  2096	        let mut done = 0;
  2097	        while done < dst.len() {
  2098	            let n = self.run(off + done).min(dst.len() - done);
  2099	            let (b, o) = self.at(off + done)?;
  2100	            let backing = b.backing;
  2101	            unsafe { self.dma.read_backing(&backing, o as u64, &mut dst[done..done + n]) }.ok()?;
  2102	            done += n;
  2103	        }
  2104	        Some(())
  2105	    }
  2106	    fn write(&mut self, off: usize, src: &[u8]) -> Option<()> {
  2107	        if off + src.len() > self.len {
  2108	            return None;
  2109	        }
  2110	        let mut done = 0;
  2111	        while done < src.len() {
  2112	            let n = self.run(off + done).min(src.len() - done);
  2113	            let (b, o) = self.at(off + done)?;
  2114	            let backing = b.backing;
  2115	            unsafe { self.dma.write_backing(&backing, o as u64, &src[done..done + n]) }.ok()?;
  2116	            done += n;
  2117	        }
  2118	        Some(())
  2119	    }
  2120	    fn fence(&mut self) {
  2121	        match self.buf {
  2122	            Some(b) => {
  2123	                let _ = self.dma.flush_backing(&b.backing);
  2124	            }
  2125	            // Every page: non-coherent ARM64 needs each one cleaned.
  2126	            None => {
  2127	                for b in self.pages.iter().flatten() {
  2128	                    let _ = self.dma.flush_backing(&b.backing);
  2129	                }
  2130	            }
  2131	        }
  2132	    }
  2133	}
  2134	
  2135	/// Register host for the R595 boot: no ring-copy hooks, the queues live in shared memory.
  2136	struct R595Host<'a> {
  2137	    regs: &'a mut LockedGpuRegisters,
  2138	    reg_save_area: [u32; 8],
  2139	}
  2140	
  2141	impl RegisterIo for R595Host<'_> {
  2142	    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
  2143	        self.regs.read32(offset)
  2144	    }
  2145	    fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
  2146	        self.regs.write32(offset, value)
  2147	    }
  2148	}
  2149	
  2150	impl SequencerHost for R595Host<'_> {
  2151	    fn delay_us(&mut self, us: u32) {
  2152	        unsafe { nv_rs_os_busy_us(us) };
  2153	    }
  2154	    fn store_reg(&mut self, index: u32, value: u32) -> Result<(), NvStatus> {
  2155	        let slot = self
  2156	            .reg_save_area
  2157	            .get_mut(index as usize)
  2158	            .ok_or(NvStatus::INVALID_ARGUMENT)?;
  2159	        *slot = value;
  2160	        Ok(())
  2161	    }
  2162	    fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
  2163	        Ok(())
  2164	    }
  2165	    fn now_us(&mut self) -> Option<u64> {
  2166	        Some(crate::clock::LinuxClock.monotonic_ns() / 1000)
  2167	    }
  2168	}
  2169	
  2170	/// Releases every buffer the R595 boot allocated, payloads included. Returns `false` if
  2171	/// any buffer failed to release; those stay in their workspace slots (Codex J13), so the
  2172	/// caller must keep the workspace and its DMA context (`retire_r595`).
  2173	#[inline(never)]
  2174	fn release_r595(ws: &mut GspWorkspace, dma: &mut LinuxDma) -> bool {
  2175	    // One at a time: gathering the `Option<DmaBuffer>`s in an array costs a 1.2 KiB frame
  2176	    // and a `memcpy`.
  2177	    let mut ok = release_slot(&mut ws.r595_queue, dma);
  2178	    for slot in ws.r595_queue_pages.iter_mut() {
  2179	        ok &= release_slot(slot, dma);
  2180	    }
  2181	    ok &= release_slot(&mut ws.r595_libos, dma);
  2182	    ok &= release_slot(&mut ws.r595_rmargs, dma);
  2183	    ok &= release_slot(&mut ws.r595_state_monitor, dma);
  2184	    ok &= release_slot(&mut ws.r595_wpr, dma);
  2185	    ok &= release_slot(&mut ws.r595_fmc_image, dma);
  2186	    ok &= release_slot(&mut ws.r595_fmc_params, dma);
  2187	    ok &= release_slot(&mut ws.r595_notify, dma);
  2188	    ok &= release_slot(&mut ws.bootloader_dma, dma);
  2189	    ok &= release_slot(&mut ws.crash_report_dma, dma);
  2190	    ok &= release_slot(&mut ws.signature_dma, dma);
  2191	    ok &= release_slot(&mut ws.radix3_dma, dma);
  2192	    for slot in ws.r595_logs.iter_mut() {
  2193	        ok &= release_slot(slot, dma);
  2194	    }
  2195	    for slot in ws.radix3_data.iter_mut() {
  2196	        ok &= release_slot(slot, dma);
  2197	    }
  2198	    ok
  2199	}
  2200	
  2201	/// Frees an R595 boot's memory once nothing on the device can address it (COT never sent,
  2202	/// or GSP confirmed halted). Any buffer that fails to release, or a DMA context that fails
  2203	/// to close, keeps the whole workspace and context owned in the parking table (as "cleanup
  2204	/// pending", which blocks a new boot of this GPU) instead of dropping descriptors or
  2205	/// leaking an open context unowned. Returns whether everything was freed.
  2206	#[inline(never)]
  2207	fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
  2208	    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
  2209	        drop(ws);
  2210	        return true;
  2211	    }
  2212	    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
  2213	    park_r595(gpu_id, ws, dma, false);
  2214	    false
  2215	}
  2216	
  2217	/// Allocates and fills the R595 boot memory (steps 1–2 of `gsp_boot_r595`): queue block,
  2218	/// LibOS init arguments, `RMARGS`, log buffers. Leaves the CPU queue state in
  2219	/// `ws.r595_q` and the bus addresses in `ws.r595_addrs`.
  2220	#[inline(never)]
  2370	}
  2371	
  2372	/// Containment only: stops new requests from the function.
  2373	unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
  2374	    unsafe { nv_rs_pci_bus_master(pci, false) }
  2375	}
  2376	
  2377	/// Builds the two init-RPC payloads into the workspace: `GspSystemInfo` from the PCI
  2378	/// function (`_kgspPrepareSystemInfo`) and the stock registry table
  2379	/// (`_kgspPrepareRegistry`, `nv-reg.h` defaults).
  2380	#[inline(never)]
  2381	fn prepare_r595_payloads(
  2382	    ws: &mut GspWorkspace,
  2383	    dma: &mut LinuxDma,
  2384	    pci: *mut core::ffi::c_void,
  2385	) -> Result<(), i32> {
  2386	    use nv_rs_core::gpu::{gsp_registry_595, gsp_sysinfo_595};
  2387	    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
  2388	    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2389	    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
  2390	    let mut f = HostPciInfoFfi::default();
  2391	    let rc = unsafe { nv_rs_pci_host_info(pci, &mut f) };
  2392	    if rc != 0 {
  2393	        return Err(rc);
  2394	    }
  2395	    let h = gsp_sysinfo_595::HostPciInfo {
  2396	        bar0: f.bar0,
  2397	        bar1: f.bar1,
  2398	        bar2: f.bar2,
  2399	        bar0_is_64bit: f.bar0_is_64bit != 0,
  2400	        domain: f.domain,
  2401	        bus: f.bus,
  2402	        slot: f.slot,
  2403	        vendor_id: f.vendor,
  2404	        device_id: f.device,
  2405	        subsystem_vendor_id: f.subsystem_vendor,
  2406	        subsystem_id: f.subsystem_device,
  2407	        revision_id: f.revision,
  2408	        link_cap: f.link_cap,
  2409	        device_control2: f.device_control2,
  2410	        flr_supported: f.flr_supported != 0,
  2411	        is_primary: f.is_primary != 0,
  2412	        kvm_passthrough_guest: f.kvm_guest != 0,
  2413	        max_user_va: f.max_user_va,
  2414	        host_page_size: f.page_size,
  2415	        preserve_video_memory_allocations: false,
  2416	    };
  2417	    let mut info = gsp_sysinfo_595::GspSystemInfo595::for_host(&h);
  2418	    info.notify_op_shared_surface_phys_addr = notify;
  2419	    info.encode(&mut ws.r595_sysinfo).ok_or(-22)?;
  2420	    ws.r595_registry_len = gsp_registry_595::encode_stock_registry_595(
  2421	        &gsp_registry_595::NV_PARMS_595_DEFAULTS,
  2422	        &mut ws.r595_registry,
  2423	    )
  2424	    .ok_or(-22)?;
  2425	    Ok(())
  2426	}
  2427	
  2428	/// Logs a failed GB20x FSP start: stage, status, then the captured registers. A failure
  2429	/// after the secure-boot stage leaves the GPU needing a function-level reset.
  2430	#[inline(never)]
  2431	fn note_gb20x_diag(pci: *mut core::ffi::c_void, d: &nv_rs_core::gpu::gsp_boot_gb20x::Gb20xDiag) {
  2432	    let fields = [
  2433	        d.stage as u32,
  2434	        d.status,
  2435	        d.fsp_boot_scratch,
  2436	        d.fmc_error,
  2437	        d.mailbox0,
  2438	        d.mailbox1,
  2439	        d.hwcfg2,
  2440	        d.riscv_cpuctl,
  2441	    ];
  2442	    for (i, v) in fields.iter().enumerate() {
  2443	        unsafe { nv_rs_bringup_note(pci, NOTE_GB20X_DIAG + i as u32, *v) };
  2444	    }
  2445	}
  2446	
  2447	/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
  2448	/// `r595_failure_snapshot` order.
  2449	const NOTE_R595_FAILURE: u32 = 0x4753_0030;
  2450	
  2451	#[inline(never)]
  2452	fn note_r595_failure(
  2453	    pci: *mut core::ffi::c_void,
  2454	    host: &mut R595Host<'_>,
  2455	    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
  2456	    status: NvStatus,
  2457	    elem: &[u8; nv_rs_core::gpu::gsp_msgq::ELEMENT_BUF_BYTES],
  2458	    q: &GspRpcQueue,
  2459	    fsp_pkt: &[u8; nv_rs_core::gpu::gsp_fsp::FSP_PACKET_BYTES],
  2460	) {
  2461	    let words =
  2462	        nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(host, step, status, elem, q);
  2463	    for (i, v) in words.iter().enumerate() {
  2464	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
  2465	    }
  2466	    // What FSP last answered (after a successful COT exchange nothing else talks to FSP
  2467	    // before this point): NVDM type, taskId, commandNvdmType, errorCode.
  2468	    let fsp = nv_rs_core::gpu::gsp_fsp::last_response_fields(fsp_pkt);
  2469	    let base = NOTE_R595_FAILURE + words.len() as u32;
  2470	    for (i, v) in fsp.iter().enumerate() {
  2471	        unsafe { nv_rs_bringup_note(pci, base + i as u32, *v) };
  2472	    }
  2473	    // Boot-event evidence (`gsp_boot_r595::diag`): host-service requests and the first
  2474	    // OS_ERROR_LOG with its text, and the first HS-binary request's parameters, at notes
  2475	    // 0x47530050..77.
  2476	    for (i, v) in q.rpc_diag.iter().enumerate() {
  2477	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_BOOT_EVENTS + i as u32, *v) };
  2478	    }
  2479	}
  2480	
  2481	const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
  2482	
612:fn stop_gsp_engine(lease: &GpuLease, family: ArchFamily) -> bool {
1454:            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
1691:    /// Why it is parked: `true` = the device may still address the memory (reset
1701:static mut R595_PARKED: [ParkedR595; MAX_PARKED_R595] = [const {
1719:/// check, the boot and `R595_PARKED` across GPUs and entry paths.
1764:/// Whether `gpu_id` still has parked R595 memory (either reason). Callers hold the R595
1767:    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| p.active && p.gpu_id == gpu_id) }
1772:    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| !p.active) }
1779:    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
1780:    let slot = parked.iter_mut().find(|p| !p.active);
2172:/// caller must keep the workspace and its DMA context (`retire_r595`).
2207:fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
2570:        let _ = retire_r595(gpu_id, pci, ws, dma);
2596:        let _ = retire_r595(gpu_id, pci, ws, dma);
2602:        let _ = retire_r595(gpu_id, pci, ws, dma);
2834:    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
2867:        cot_sent && !halted && stop_gsp_engine(lease, family),
2870:        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
2872:        if !retire_r595(gpu_id, pci, ws, dma) {
2944:pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
3205:            if !bootstrap_begun || stop_gsp_engine(lease, family) {

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_msgq.rs | sed -n '138,345p;480,705p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   138	/// (`Option<NonZeroUsize>`). Real locations are never 0: they are header words at
   139	/// offset >= 0x10 inside a queue that itself starts after the page table.
   140	#[derive(Clone, Copy, Debug, Default)]
   141	struct Loc(Option<core::num::NonZeroUsize>);
   142	
   143	impl Loc {
   144	    const NONE: Self = Self(None);
   145	    fn from(v: Option<usize>) -> Self {
   146	        Self(v.and_then(core::num::NonZeroUsize::new))
   147	    }
   148	    fn get(&self) -> Option<usize> {
   149	        self.0.map(core::num::NonZeroUsize::get)
   150	    }
   151	}
   152	
   153	/// One end of a `msgq` pair (`msgqMetadata`): our TX queue plus the peer's TX queue we
   154	/// receive from. `Option<usize>` locations stand in for the C pointers, `None` = NULL.
   155	#[derive(Clone, Copy, Debug, Default)]
   156	pub struct MsgqEndpoint {
   157	    tx: Linked,
   158	    our_tx: usize,
   159	    tx_read_ptr: u32,
   160	    tx_free: u32,
   161	    rx: Linked,
   162	    their_tx: usize,
   163	    rx_read_ptr: u32,
   164	    rx_avail: u32,
   165	    rx_swapped: bool,
   166	    read_incoming: Loc,
   167	    write_incoming: Loc,
   168	    read_outgoing: Loc,
   169	}
   170	
   171	impl MsgqEndpoint {
   172	    pub const fn new() -> Self {
   173	        Self {
   174	            tx: Linked::NONE,
   175	            our_tx: 0,
   176	            tx_read_ptr: 0,
   177	            tx_free: 0,
   178	            rx: Linked::NONE,
   179	            their_tx: 0,
   180	            rx_read_ptr: 0,
   181	            rx_avail: 0,
   182	            rx_swapped: false,
   183	            read_incoming: Loc::NONE,
   184	            write_incoming: Loc::NONE,
   185	            read_outgoing: Loc::NONE,
   186	        }
   187	    }
   188	
   189	    /// Back to the `new()` state, field by field (no bulk store for the kernel gate).
   190	    pub fn reset(&mut self) {
   191	        self.tx.set(None);
   192	        self.our_tx = 0;
   193	        self.tx_read_ptr = 0;
   194	        self.tx_free = 0;
   195	        self.rx.set(None);
   196	        self.their_tx = 0;
   197	        self.rx_read_ptr = 0;
   198	        self.rx_avail = 0;
   199	        self.rx_swapped = false;
   200	        self.read_incoming = Loc::from(None);
   201	        self.write_incoming = Loc::from(None);
   202	        self.read_outgoing = Loc::from(None);
   203	    }
   204	
   205	    fn our_rx_hdr(&self) -> Option<usize> {
   206	        self.tx.get().map(|t| self.our_tx + t.rx_hdr_off as usize)
   207	    }
   208	
   209	    fn their_rx_hdr(&self) -> Option<usize> {
   210	        self.rx.get().map(|r| self.their_tx + r.rx_hdr_off as usize)
   211	    }
   212	
   213	    /// `msgqTxCreate`: our TX queue at `mem[off..off + size]`. `Err` carries the C status.
   214	    /// Arguments follow the C signature one for one.
   215	    #[allow(clippy::too_many_arguments)]
   216	    pub fn tx_create(
   217	        &mut self,
   218	        mem: &mut (impl QueueMem + ?Sized),
   219	        off: usize,
   220	        size: u32,
   221	        msg_size: u32,
   222	        hdr_align: u32,
   223	        entry_align: u32,
   224	        flags: u32,
   225	    ) -> Result<(), i32> {
   226	        if self.tx.get().is_some() {
   227	            return Err(-1);
   228	        }
   229	        if (off as u64) & ((1u64 << hdr_align.min(63)) - 1) != 0 {
   230	            return Err(-1);
   231	        }
   232	        let tx = MsgqTxHeader::create(size, msg_size, hdr_align, entry_align, flags).ok_or(-1)?;
   233	        if QueueMem::len(mem) < off + size as usize {
   234	            return Err(-1);
   235	        }
   236	        // Publish the header first; commit local state only once that worked, so a failed
   237	        // attempt can be retried on the same endpoint.
   238	        mem.write(off, &tx.encode()).ok_or(-1)?;
   239	        self.tx.set(Some(tx));
   240	        self.our_tx = off;
   241	        self.rx_avail = 0;
   242	        self.tx_free = tx.msg_count - 1;
   243	        self.rx_swapped = (flags & MSGQ_FLAGS_SWAP_RX != 0)
   244	            && self
   245	                .rx
   246	                .get()
   247	                .is_some_and(|r| r.flags & MSGQ_FLAGS_SWAP_RX != 0);
   248	        if self.rx_swapped {
   249	            self.read_outgoing = Loc::from(self.our_rx_hdr());
   250	            self.read_incoming = Loc::from(self.their_rx_hdr());
   251	        } else {
   252	            self.read_incoming = Loc::from(self.our_rx_hdr());
   253	            if self.rx.get().is_some() {
   254	                self.read_outgoing = Loc::from(self.their_rx_hdr());
   255	            }
   256	        }
   257	        Ok(())
   258	    }
   259	
   260	    /// `msgqRxLink`: the peer's TX queue at `mem[off..off + size]`.
   261	    pub fn rx_link(
   262	        &mut self,
   263	        mem: &mut (impl QueueMem + ?Sized),
   264	        off: usize,
   265	        size: u32,
   266	        msg_size: u32,
   267	    ) -> Result<(), i32> {
   268	        if self.rx.get().is_some() {
   269	            return Err(-1);
   270	        }
   271	        if msg_size < MSGQ_MSG_SIZE_MIN {
   272	            return Err(-2);
   273	        }
   274	        if msg_size > size {
   275	            return Err(-3);
   276	        }
   277	        let rx = read_tx_header(mem, off).ok_or(-5)?;
   278	        if (size as u64) < rx.entry_off as u64 + msg_size as u64 {
   279	            return Err(-6);
   280	        }
   281	        if rx.size != size {
   282	            return Err(-7);
   283	        }
   284	        if rx.msg_size != msg_size {
   285	            return Err(-8);
   286	        }
   287	        if rx.version != MSGQ_VERSION {
   288	            return Err(-9);
   289	        }
   290	        // Note: like the C, the entryOff bound uses *our* tx.rxHdrOff.
   291	        let our_rx_hdr_off = self.tx.get().map_or(0, |t| t.rx_hdr_off);
   292	        if (rx.rx_hdr_off as usize) < MSGQ_TX_HEADER_BYTES
   293	            || (rx.entry_off as u64) < our_rx_hdr_off as u64 + MSGQ_RX_HEADER_BYTES as u64
   294	            || rx.msg_count != (size - rx.entry_off) / msg_size
   295	        {
   296	            return Err(-10);
   297	        }
   298	        // Not in the C: the peer's read-pointer word must be aligned and lie between its
   299	        // header and its first entry, so a corrupt status-queue header cannot point our
   300	        // pointer reads/writes into message data.
   301	        if rx.rx_hdr_off % 4 != 0
   302	            || u64::from(rx.rx_hdr_off) + u64::from(MSGQ_RX_HEADER_BYTES) > u64::from(rx.entry_off)
   303	        {
   304	            return Err(-10);
   305	        }
   306	        let swapped = self
   307	            .tx
   308	            .get()
   309	            .is_some_and(|t| t.flags & MSGQ_FLAGS_SWAP_RX != 0)
   310	            && (rx.flags & MSGQ_FLAGS_SWAP_RX != 0);
   311	        let their_rx_hdr = off + rx.rx_hdr_off as usize;
   312	        let (read_outgoing, read_incoming) = if swapped {
   313	            (self.our_rx_hdr(), Some(their_rx_hdr))
   314	        } else {
   315	            (
   316	                Some(their_rx_hdr),
   317	                if self.tx.get().is_some() {
   318	                    self.our_rx_hdr()
   319	                } else {
   320	                    self.read_incoming.get()
   321	                },
   322	            )
   323	        };
   324	        // Publish our zero read pointer first; commit the link only if that worked, so a
   325	        // failed attempt can be retried (the C would report "already linked" forever).
   326	        mem.wr32(read_outgoing.ok_or(-12)?, 0).ok_or(-12)?;
   327	        self.rx.set(Some(rx));
   328	        self.their_tx = off;
   329	        self.rx_swapped = swapped;
   330	        self.write_incoming = Loc::from(Some(off + TX_WRITE_PTR));
   331	        self.read_outgoing = Loc::from(read_outgoing);
   332	        self.read_incoming = Loc::from(read_incoming);
   333	        self.rx_read_ptr = 0;
   334	        Ok(())
   335	    }
   336	
   337	    /// `msgqTxGetFreeSpace`.
   338	    pub fn tx_free_space(&mut self, mem: &mut (impl QueueMem + ?Sized)) -> u32 {
   339	        let (Some(tx), Some(ri)) = (self.tx.get(), self.read_incoming.get()) else {
   340	            return 0;
   341	        };
   342	        let Some(rp) = mem.rd32(ri) else { return 0 };
   343	        self.tx_read_ptr = rp;
   344	        if rp >= tx.msg_count {
   345	            return 0;
   480	/// CPU side of the RM RPC queue pair (`MESSAGE_QUEUE_INFO` + its msgq handle).
   481	#[derive(Clone, Copy, Debug)]
   482	pub struct GspRpcQueue {
   483	    pub msgq: MsgqEndpoint,
   484	    pub tx_seq: u32,
   485	    pub rx_seq: u32,
   486	    /// Diagnostics only. Why the last `receive` rejected a record:
   487	    /// `reason << 24 | elemCount << 16 | (seqNum & 0xffff)`, reason 1 = element count,
   488	    /// 2 = incomplete record, 3 = checksum, 4 = sequence, 5 = RPC length, 6 = consume.
   489	    /// 0 = no rejection yet.
   490	    pub last_rx_reject: u32,
   491	    /// RPC functions of the last [`RX_HISTORY`] records received (ring, newest at
   492	    /// `rx_records - 1`), and the count of records received.
   493	    pub rx_history: [u32; RX_HISTORY],
   494	    pub rx_records: u32,
   495	    /// Diagnostic words owned by the RPC layer above (R595: `gsp_boot_r595::diag`); they
   496	    /// survive a timed-out wait.
   497	    pub rpc_diag: [u32; RPC_DIAG_WORDS],
   498	}
   499	
   500	/// Length of [`GspRpcQueue::rpc_diag`].
   501	pub const RPC_DIAG_WORDS: usize = 40;
   502	
   503	/// Depth of [`GspRpcQueue::rx_history`].
   504	pub const RX_HISTORY: usize = 4;
   505	
   506	/// Reasons recorded in [`GspRpcQueue::last_rx_reject`].
   507	pub mod rx_reject {
   508	    pub const COUNT: u32 = 1;
   509	    pub const INCOMPLETE: u32 = 2;
   510	    pub const CHECKSUM: u32 = 3;
   511	    pub const SEQUENCE: u32 = 4;
   512	    pub const LENGTH: u32 = 5;
   513	    pub const CONSUME: u32 = 6;
   514	}
   515	
   516	impl Default for GspRpcQueue {
   517	    fn default() -> Self {
   518	        Self::new()
   519	    }
   520	}
   521	
   522	impl GspRpcQueue {
   523	    pub const fn new() -> Self {
   524	        Self {
   525	            msgq: MsgqEndpoint::new(),
   526	            tx_seq: 0,
   527	            rx_seq: 0,
   528	            last_rx_reject: 0,
   529	            rx_history: [0; RX_HISTORY],
   530	            rx_records: 0,
   531	            rpc_diag: [0; RPC_DIAG_WORDS],
   532	        }
   533	    }
   534	
   535	    fn note_reject(&mut self, reason: u32, elem: &[u8]) {
   536	        let count = rd32(elem, ELEM_COUNT).unwrap_or(0) & 0xff;
   537	        let seq = rd32(elem, ELEM_SEQ).unwrap_or(0) & 0xffff;
   538	        self.last_rx_reject = reason << 24 | count << 16 | seq;
   539	    }
   540	
   541	    /// Back to the `new()` state in place.
   542	    pub fn reset(&mut self) {
   543	        // Field by field: a whole-struct assignment lowers to `memset`, which the kernel
   544	        // module gate rejects.
   545	        self.msgq.reset();
   546	        self.tx_seq = 0;
   547	        self.rx_seq = 0;
   548	        self.last_rx_reject = 0;
   549	        // `black_box` keeps these loops from being lowered to `memset` too.
   550	        for h in self.rx_history.iter_mut() {
   551	            *h = core::hint::black_box(0);
   552	        }
   553	        self.rx_records = 0;
   554	        for d in self.rpc_diag.iter_mut() {
   555	            *d = core::hint::black_box(0);
   556	        }
   557	    }
   558	
   559	    /// `GspMsgQueueSendCommand` (non-CC). `elem` holds the element: bytes `0x30..` are
   560	    /// the RPC (header + payload) the caller wrote; the element header is filled here.
   561	    /// Bytes past the 8-byte-padded message are zeroed (the C leaves the work buffer's
   562	    /// stale contents there; GSP ignores them). After `Ok`, ring the doorbell:
   563	    /// `NV_PGSP_QUEUE_HEAD(0) = 0` (`kgspSetCmdQueueHead_TU102`).
   564	    /// `BUSY_RETRY` = not enough free entries; nothing was submitted, retry later.
   565	    pub fn send(
   566	        &mut self,
   567	        mem: &mut (impl QueueMem + ?Sized),
   568	        elem: &mut [u8; ELEMENT_BUF_BYTES],
   569	    ) -> Result<u32, NvStatus> {
   570	        let rpc_len = rd32(elem, ELEM_RPC_LENGTH).ok_or(status::INVALID_PARAM_STRUCT)? as usize;
   571	        let msg_len = QUEUE_ELEMENT_HDR_SIZE as usize + rpc_len;
   572	        if !(ELEM_MIN_LEN..=ELEMENT_BUF_BYTES).contains(&msg_len) {
   573	            return Err(status::INVALID_PARAM_STRUCT);
   574	        }
   575	        let count = msg_len.div_ceil(PAGE);
   576	        zero_bytes_novec(&mut elem[msg_len..count * PAGE]);
   577	        elem[ELEM_SEQ..ELEM_SEQ + 4].copy_from_slice(&self.tx_seq.to_le_bytes());
   578	        elem[ELEM_COUNT..ELEM_COUNT + 4].copy_from_slice(&(count as u32).to_le_bytes());
   579	        elem[ELEM_CHECKSUM..ELEM_CHECKSUM + 4].copy_from_slice(&0u32.to_le_bytes());
   580	        let sum = checksum32(elem, msg_len);
   581	        elem[ELEM_CHECKSUM..ELEM_CHECKSUM + 4].copy_from_slice(&sum.to_le_bytes());
   582	        // Like the C, copy element by element as slots turn out free; the C spins with a
   583	        // 1 s timeout per slot, this returns at once. On `BUSY_RETRY` the copied slots are
   584	        // not submitted, so GSP never sees them.
   585	        for i in 0..count {
   586	            let dst = self
   587	                .msgq
   588	                .tx_write_buffer(mem, i as u32)
   589	                .ok_or(status::BUSY_RETRY)?;
   590	            mem.write(dst, &elem[i * PAGE..(i + 1) * PAGE])
   591	                .ok_or(status::INVALID_STATE)?;
   592	        }
   593	        // Entries must be visible before the write pointer publishes them.
   594	        mem.fence();
   595	        self.msgq
   596	            .tx_submit(mem, count as u32)
   597	            .map_err(|_| status::INVALID_STATE)?;
   598	        self.tx_seq = self.tx_seq.wrapping_add(1);
   599	        Ok(count as u32)
   600	    }
   601	
   602	    /// `GspMsgQueueReceiveStatus` (non-CC). On `Ok(Some(len))`, `elem[..len]` is the
   603	    /// element (header + RPC). `Ok(None)` = `NV_WARN_NOTHING_TO_DO`.
   604	    pub fn receive(
   605	        &mut self,
   606	        mem: &mut (impl QueueMem + ?Sized),
   607	        elem: &mut [u8; ELEMENT_BUF_BYTES],
   608	    ) -> Result<Option<usize>, NvStatus> {
   609	        let mut max_retries = 3u32;
   610	        let mut retries = 0u32;
   611	        let mut n_elements = 1u32;
   612	        let mut status = Ok(());
   613	        let mut seq_mismatch_diff = u32::MAX;
   614	        while retries < max_retries {
   615	            status = Ok(());
   616	            n_elements = 1;
   617	            let mut i = 0u32;
   618	            while i < n_elements {
   619	                let Some(src) = self.msgq.rx_read_buffer(mem, i) else {
   620	                    if i == 0 {
   621	                        return Ok(None);
   622	                    }
   623	                    self.note_reject(rx_reject::INCOMPLETE, elem);
   624	                    status = Err(status::NOT_READY);
   625	                    break;
   626	                };
   627	                let o = i as usize * PAGE;
   628	                mem.read(src, &mut elem[o..o + PAGE])
   629	                    .ok_or(status::INVALID_STATE)?;
   630	                if i == 0 {
   631	                    n_elements = rd32(elem, ELEM_COUNT).unwrap_or(0);
   632	                    // The C trusts `elemCount` and checksums the logical length. Here it
   633	                    // must at least cover the advertised RPC (else the checksum and decoder
   634	                    // would read bytes left from an earlier message) and fit the staging
   635	                    // buffer, and must not be 0 (no progress); refuse those without
   636	                    // consuming. A padded count (more slots than the RPC needs) is accepted
   637	                    // as in the C, but only once all its slots are published: otherwise it
   638	                    // is a record still in flight, and consuming it would swallow slots of
   639	                    // the next one.
   640	                    let rpc_len = u64::from(rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0));
   641	                    let need = (QUEUE_ELEMENT_HDR_SIZE + rpc_len).div_ceil(PAGE as u64);
   642	                    if n_elements == 0
   643	                        || u64::from(n_elements) < need
   644	                        || n_elements as usize * PAGE > ELEMENT_BUF_BYTES
   645	                    {
   646	                        self.note_reject(rx_reject::COUNT, elem);
   647	                        return Err(status::INVALID_DATA);
   648	                    }
   649	                    if self.msgq.rx_available(mem) < n_elements {
   650	                        self.note_reject(rx_reject::INCOMPLETE, elem);
   651	                        return Ok(None);
   652	                    }
   653	                }
   654	                i += 1;
   655	            }
   656	            if status.is_ok() {
   657	                let len = QUEUE_ELEMENT_HDR_SIZE as usize
   658	                    + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
   659	                if len > ELEMENT_BUF_BYTES || checksum32(elem, len) != 0 {
   660	                    self.note_reject(rx_reject::CHECKSUM, elem);
   661	                    status = Err(status::INVALID_DATA);
   662	                } else {
   663	                    let seq = rd32(elem, ELEM_SEQ).unwrap_or(0);
   664	                    if seq != self.rx_seq {
   665	                        if seq < self.rx_seq && self.rx_seq - seq < seq_mismatch_diff {
   666	                            seq_mismatch_diff = self.rx_seq - seq;
   667	                            let _ = self.msgq.rx_mark_consumed(mem, n_elements);
   668	                            max_retries += 1;
   669	                        }
   670	                        self.note_reject(rx_reject::SEQUENCE, elem);
   671	                        status = Err(status::INVALID_DATA);
   672	                    } else {
   673	                        break;
   674	                    }
   675	                }
   676	            }
   677	            retries += 1;
   678	        }
   679	        let mut result = status.map(|_| 0usize);
   680	        if retries == 0 || status.is_ok() {
   681	            let msg_len =
   682	                QUEUE_ELEMENT_HDR_SIZE as usize + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
   683	            result = if !(ELEM_MIN_LEN..=ELEMENT_BUF_BYTES).contains(&msg_len) {
   684	                self.note_reject(rx_reject::LENGTH, elem);
   685	                Err(status::INVALID_PARAM_STRUCT)
   686	            } else {
   687	                Ok(msg_len)
   688	            };
   689	        }
   690	        self.rx_seq = self.rx_seq.wrapping_add(1);
   691	        if self.msgq.rx_mark_consumed(mem, n_elements).is_err() {
   692	            self.note_reject(rx_reject::CONSUME, elem);
   693	            result = Err(status::GENERIC);
   694	        }
   695	        if result.is_ok() {
   696	            let f = rd32(elem, QUEUE_ELEMENT_HDR_SIZE as usize + 12).unwrap_or(0);
   697	            self.rx_history[self.rx_records as usize % RX_HISTORY] = f;
   698	            self.rx_records = self.rx_records.wrapping_add(1);
   699	        }
   700	        result.map(Some)
   701	    }
   702	}
   703	
   704	#[cfg(test)]
   705	mod tests;

exec
/bin/bash -lc "s=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; grep -nE 'kgspTeardown_GH100|kgspFmc|WaitForHalt|BootGsp|WPR2' \""'$s/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c"; grep -nE '"'kgspUnloadRm|_kgspBootGspRm|kgspInitRm_IMPL|kgspWaitForRmInitDone|kgspSendInitRpcs|kgspTeardown_HAL|LoadAndExecuteHsBinary|kgspWaitForProcessorSuspend|SetGpuResetRequired' \""'$s/src/kernel/gpu/gsp/kernel_gsp.c"; grep -RnE '"'kgspLoadAndExecuteHsBinary_GA102|kgspExecuteCoreResume_TU102' \""'$s/src/kernel/gpu/gsp" "$s/generated/g_kernel_gsp_nvoc.c" | head -25' in /mnt/6tb/nvdriver
 succeeded in 0ms:
237:        // Due to BAR0 decoupler, we may not be able to read WPR2 MMU regs.
238:        // Assume WPR2 is down.
292: *   ---------------------------- <- WPR2 Start
322:    // The actual offsets get filled in by ACR ucode when it sets up WPR2.
831:void kgspFmcResetErrorCode_GH100
840:NvBool kgspFmcCheckForErrorCode_GH100
855:void kgspFmcReportErrorCode_GH100
949:    kgspFmcResetErrorCode_HAL(pGpu, pKernelGsp);
961:        // For GC6, FRTS will stay alive in WPR2. So, instruct FSP to skip
993:            kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
1013:            kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
1056:        kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
1068:    else if (kgspFmcCheckForErrorCode_HAL(pGpu, pKernelGsp) == NV_TRUE)
1070:        kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
1092:        kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
1122:kgspTeardown_GH100
1130:    return kflcnWaitForHaltRiscv_HAL(pGpu, staticCast(pKernelGsp, KernelFalcon), GPU_TIMEOUT_DEFAULT, 0);
458:_kgspRpcLoadAndExecuteHsBinary
469:    return kgspLoadAndExecuteHsBinary_HAL(pGpu, pKernelGsp, pParams);
1596:            nvStatus = _kgspRpcLoadAndExecuteHsBinary(pGpu, pRpc);
4599:kgspSendInitRpcs_IMPL
4709:_kgspBootGspRm(OBJGPU *pGpu, KernelGsp *pKernelGsp, GSP_FIRMWARE *pGspFw, GPU_MASK *pGpusLockedMask, NvU8 *pbRetry)
4791:kgspInitRm_IMPL
5014:        // _kgspBootGspRm() will set bRetry to NV_TRUE if an unhandled error
5019:        status = _kgspBootGspRm(pGpu, pKernelGsp, pGspFw, &gpusLockedMask, &bRetry);
5022:        // _kgspBootGspRm() may temporarily release locks to facilitate parallel GSP bootstrap on
5027:        // Note: _kgspBootGspRm() is structured such that gpusLockedMask will always be 0 (no GPU
5120:kgspUnloadRm_IMPL
5149:    kgspWaitForProcessorSuspend_HAL(pGpu, pKernelGsp);
5177:    status = kgspTeardown_HAL(pGpu, pKernelGsp, unloadMode);
6088:kgspWaitForRmInitDone_IMPL
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_falcon_ga102.c:311:kgspLoadAndExecuteHsBinary_GA102
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_falcon_tu102.c:457:kgspExecuteCoreResume_TU102(OBJGPU *pGpu, KernelGsp *pKernelGsp)
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.c:2005:            pThis->__kgspExecuteCoreResume__ = &kgspExecuteCoreResume_TU102;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.c:2061:            pThis->__kgspLoadAndExecuteHsBinary__ = &kgspLoadAndExecuteHsBinary_GA102;

exec
/bin/bash -lc "ls -l target/vm-gb202; nl -ba target/vm-gb202/root/init | tail -120; nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '191,370p'; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '645,688p'; grep -nE 'bringup_note|bus_master\\(' kernel-open/nvidia/pci_adapter.c" in /mnt/6tb/nvdriver
 succeeded in 0ms:
total 65124
-rw-rw-r-- 1 darask darask    10157 Dec  4 11:30 audit-report.json
-rw-rw-r-- 1 darask darask      632 Dec  4 11:30 audit.json
-rw-rw-r-- 1 darask darask      632 Dec  4 11:30 audit.txt
-rw-rw-r-- 1 darask darask       65 Dec  4 11:30 firmware.sha256
-rw-rw-r-- 1 darask darask        2 Dec  4 11:30 gate
-rw-rw-r-- 1 darask darask 66637458 Dec  4 11:30 initramfs.cpio.gz
-rw-rw-r-- 1 darask darask        2 Dec  4 11:30 level
-rw-rw-r-- 1 darask darask       65 Dec  4 11:30 module.sha256
-rw-rw-r-- 1 darask darask        2 Dec  4 09:42 qemu.rc
drwxrwxr-x 8 darask darask     4096 Dec  4 11:30 root
     1	#!/bin/busybox sh
     2	/bin/busybox --install -s /bin
     3	mount -t proc proc /proc
     4	mount -t sysfs sysfs /sys
     5	mount -t devtmpfs devtmpfs /dev
     6	echo GB202_R595_ATTEMPT_START level=1
     7	verdict=FAIL
     8	bdf=""
     9	for d in /sys/bus/pci/devices/*; do
    10	    [ "$(cat $d/vendor):$(cat $d/device)" = "0x10de:0x2bb1" ] && bdf=$(basename $d) && break
    11	done
    12	if [ -z "$bdf" ]; then
    13	    echo GB202_R595_NO_GPU
    14	elif insmod /nvidia_rs.ko pci_target=$bdf gsp_abi=595 runtime_engines=0 bringup=1; then
    15	    node=/dev/nvidia-rs-$bdf
    16	    i=0; while [ ! -e $node ] && [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done
    17	    if [ -c $node ]; then
    18	        # The single first-open; its result is reported, never retried.
    19	        timeout 120 sh -c "exec 3<$node; exec 3<&-"; rc=$?; echo GB202_R595_OPEN_RC=$rc
    20	        dmesg | grep "bringup note 4753" || true
    21	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    22	        # Literal match (-F): the BDF's dots are not wildcards.
    23	        if [ $rc -eq 0 ] && dmesg | grep -qF "$bdf: bringup note 47530001 00000003"; then
    24	            verdict=PASS
    25	        fi
    26	    else
    27	        echo GB202_R595_NO_NODE
    28	        dmesg | grep "bringup note 4753" || true
    29	    fi
    30	else
    31	    echo GB202_R595_INSMOD_FAIL
    32	fi
    33	echo GB202_R595_ATTEMPT_$verdict
    34	sync
    35	poweroff -f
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
   243	        }
   244	        Ok(())
   245	    }
   246	}
   247	
   248	const NOT_READY: NvStatus = NvStatus(0x55);
   249	
   250	/// `_kgspLockdownReleasedOrFmcError`: GSP-FMC either released PRIV lockdown or logged an
   251	/// error in MAILBOX0. A MAILBOX0/1 pair that still echoes the boot-args address means the
   252	/// FMC has not consumed it yet (not an error code), so keep waiting.
   253	fn lockdown_released_or_fmc_error(
   254	    h: &mut impl SequencerHost,
   255	    fmc_params_dma: u64,
   256	) -> Result<bool, NvStatus> {
   257	    let mb0 = h.read32(NV_PGSP_FALCON_MAILBOX0)?;
   258	    if mb0 != 0
   259	        && mb0 == fmc_params_dma as u32
   260	        && h.read32(NV_PGSP_FALCON_MAILBOX1)? == (fmc_params_dma >> 32) as u32
   261	    {
   262	        return Ok(false);
   263	    }
   264	    let hwcfg2 = h.read32(gsp_fsp::NV_PGSP_FALCON_HWCFG2)?;
   265	    Ok(hwcfg2 & HWCFG2_RISCV_BR_PRIV_LOCKDOWN == 0 || mb0 != 0)
   266	}
   267	/// `fsp_nvdm_format.h` / `fsp_clock_boost_rpc.h`.
   268	pub const NVDM_TYPE_CAPS_QUERY: u8 = 0x16;
   269	pub const NVDM_TYPE_CLOCK_BOOST: u8 = 0x20;
   270	const FSP_CLOCK_BOOST_FEATURE_DISABLE: u8 = 0;
   271	const FSP_CLOCK_BOOST_FEATURE_ENABLE: u8 = 1;
   272	
   273	/// `kfspCheckForClockBoostCapability_GB100`: `CAPS_QUERY` with sub-message
   274	/// `NVDM_TYPE_CLOCK_BOOST`; supported iff FSP answers success. Any failure means "not
   275	/// supported" (stock only logs it).
   276	pub fn gb20x_query_clock_boost(
   277	    h: &mut impl SequencerHost,
   278	    pkt: &mut [u8; FSP_PACKET_BYTES],
   279	    polls: FspPolls,
   280	) -> bool {
   281	    send_and_read(
   282	        h,
   283	        &[NVDM_TYPE_CLOCK_BOOST],
   284	        NVDM_TYPE_CAPS_QUERY,
   285	        pkt,
   286	        polls,
   287	    )
   288	    .is_ok()
   289	}
   290	
   291	/// FSP state destroy (`kern_fsp.c`): disable clock boost again when it was supported.
   292	pub fn gb20x_disable_clock_boost(
   293	    h: &mut impl SequencerHost,
   294	    pkt: &mut [u8; FSP_PACKET_BYTES],
   295	    polls: FspPolls,
   296	) -> Result<(), NvStatus> {
   297	    send_and_read(
   298	        h,
   299	        &[FSP_CLOCK_BOOST_FEATURE_DISABLE],
   300	        NVDM_TYPE_CLOCK_BOOST,
   301	        pkt,
   302	        polls,
   303	    )
   304	}
   305	
   306	/// `NV_FUSE0_PRI_BASE` (0x820000, `gpuGetPrimaryFuseBaseAddr_GH100`) +
   307	/// `NV_FUSE_ZB_OPT_SECURE_GSP_DEBUG_DIS` (0x74c); `_DATA` bit 0, 1 = debug disabled (prod).
   308	pub const NV_FUSE_OPT_SECURE_GSP_DEBUG_DIS: u32 = 0x0082_0000 + 0x74c;
   309	
   310	/// `NV_PMC0_PRI_BASE` (0) + `NV_PMC_ZB_SCRATCH_RESET_2(4)` (gb100 `dev_boot_zb.h`);
   311	/// `_CC_MODE_ENABLED` is bit 0.
   312	pub const NV_PMC_ZB_SCRATCH_RESET_2_CC: u32 = 0x580 + 4 * 4;
   313	
   314	/// `NV_ERR_INVALID_STATE`.
   315	const INVALID_STATE: NvStatus = NvStatus(0x40);
   316	/// `NV_HUBMMU0_PRI_BASE` + `NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI` (gb202), `_VAL` = 31:4.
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
   353	}
   354	#[cfg(test)]
   355	mod tests;
   645	            Err(_) => break,
   646	        }
   647	    }
   648	    let mut halted = false;
   649	    let mut halt_status = Err(NV_ERR_TIMEOUT);
   650	    for _ in 0..polls.halt.max(1) {
   651	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
   652	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
   653	                halted = true;
   654	                halt_status = Ok(());
   655	                break;
   656	            }
   657	            Ok(_) => host.delay_us(10),
   658	            Err(e) => {
   659	                halt_status = Err(e);
   660	                break;
   661	            }
   662	        }
   663	    }
   664	    R595Unload {
   665	        // kgspUnloadRm returns the RPC status first, then the teardown status; the
   666	        // suspend wait's result is not part of it.
   667	        status: rpc_status.and(halt_status),
   668	        halted,
   669	        suspended,
   670	    }
   671	}
   672	
   673	/// Outcome of [`unload_gsp_rm_r595`].
   674	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   675	pub struct R595Unload {
   676	    pub status: Result<(), NvStatus>,
   677	    /// A valid `CPUCTL.HALTED` read was observed: the core no longer runs and DMA may be
   678	    /// released.
   679	    pub halted: bool,
   680	    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
   681	    pub suspended: bool,
   682	}
   683	
   684	/// `NV_ERR_GENERIC`, `NV_ERR_RESET_REQUIRED`.
   685	pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xffff);
   686	pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
   687	/// `NV_VGPU_MSG_RESULT_RPC_API_CONTROL_NOT_SUPPORTED` and the VMIOP result range base
   688	/// (`DRF_BASE(NV_VGPU_MSG_RESULT__VMIOP)`).
277:int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)

exec
/bin/bash -lc 's=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp; nl -ba "$s/arch/hopper/kernel_gsp_gh100.c" | sed -n '"'935,1133p'; nl -ba \""'$s/kernel_gsp.c" | sed -n '"'4713,4788p;4800,4890p;5118,5198p;6088,6140p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   935	kgspBootstrap_GH100
   936	(
   937	    OBJGPU         *pGpu,
   938	    KernelGsp      *pKernelGsp,
   939	    KernelGspBootMode bootMode
   940	)
   941	{
   942	    KernelFalcon *pKernelFalcon = staticCast(pKernelGsp, KernelFalcon);
   943	    KernelFsp    *pKernelFsp = GPU_GET_KERNEL_FSP(pGpu);
   944	    KernelSec2   *pKernelSec2 = GPU_GET_KERNEL_SEC2(pGpu);
   945	    NV_STATUS     status = NV_OK;
   946	    NvU32         mailbox0;
   947	
   948	    // Reset the GSP-FMC error code register to prevent reporting stale data
   949	    kgspFmcResetErrorCode_HAL(pGpu, pKernelGsp);
   950	
   951	    //
   952	    // Hopper+ GSP always boots in RISC-V mode. The GSP-FMC blocks RISCV_BCR_CTRL reads via PLM,
   953	    // so override the setting here so KernelFalcon doesn't try to read it from HW.
   954	    //
   955	    kflcnSetRiscvMode(pKernelFalcon, NV_TRUE);
   956	
   957	    if (pKernelFsp != NULL && !pKernelFsp->getProperty(pKernelFsp, PDB_PROP_KFSP_DISABLE_GSPFMC))
   958	    {
   959	        //
   960	        // For resume, ACR will restore FRTS based on what was saved during suspend.
   961	        // For GC6, FRTS will stay alive in WPR2. So, instruct FSP to skip
   962	        // vidmem FRTS for boot modes other than normal boot.
   963	        //
   964	        if (bootMode != KGSP_BOOT_MODE_NORMAL)
   965	        {
   966	            pKernelFsp->pCotPayload->frtsVidmemOffset = 0;
   967	            pKernelFsp->pCotPayload->frtsVidmemSize = 0;
   968	        }
   969	
   970	        NV_PRINTF(LEVEL_NOTICE, "Starting to boot GSP via FSP.\n");
   971	        NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, kfspSendBootCommands_HAL(pGpu, pKernelFsp));
   972	    }
   973	    else if (pKernelSec2 != NULL && pKernelSec2->getProperty(pKernelSec2, PDB_PROP_KSEC2_BOOT_GSPFMC))
   974	    {
   975	        NV_PRINTF(LEVEL_INFO, "Starting to boot GSP via SEC2.\n");
   976	        NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, ksec2SendBootCommands_HAL(pGpu, pKernelSec2));
   977	    }
   978	    else
   979	    {
   980	        NV_ASSERT_OK_OR_RETURN(_kgspBootstrapGspFmc_GH100(pGpu, pKernelGsp));
   981	    }
   982	
   983	    // Wait for target mask to be released.
   984	    if (pKernelFsp != NULL)
   985	    {
   986	        status = kfspWaitForGspTargetMaskReleased_HAL(pGpu, pKernelFsp);
   987	        if (status != NV_OK)
   988	        {
   989	            NV_PRINTF(LEVEL_ERROR, "Timeout waiting for GSP target mask release. "
   990	                      "This error may be caused by several reasons: Bootrom may have failed, "
   991	                      "GSP init code may have failed or ACR failed to release target mask. "
   992	                      "RM does not have access to information on which of those conditions happened.\n");
   993	            kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
   994	            if (pKernelFsp->getProperty(pKernelFsp, PDB_PROP_KFSP_GSP_MODE_GSPRM))
   995	            {
   996	                kfspDumpDebugState_HAL(pGpu, pKernelFsp);
   997	            }
   998	
   999	            return status;
  1000	        }
  1001	    }
  1002	    else if (pKernelSec2 != NULL &&
  1003	             pKernelSec2->getProperty(pKernelSec2, PDB_PROP_KSEC2_BOOT_GSPFMC) &&
  1004	             pKernelSec2->getProperty(pKernelSec2, PDB_PROP_KSEC2_GSP_MODE_GSPRM))
  1005	    {
  1006	        status = ksec2WaitForGspTargetMaskReleased_HAL(pGpu, pKernelSec2);
  1007	        if (status != NV_OK)
  1008	        {
  1009	            NV_PRINTF(LEVEL_ERROR, "SEC2 GSP Boot:Timeout waiting for GSP target mask release. "
  1010	                      "This error may be caused by several reasons: Bootrom may have failed, "
  1011	                      "GSP init code may have failed or ACR failed to release target mask. "
  1012	                      "RM does not have access to information on which of those conditions happened.\n");
  1013	            kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
  1014	            return status;
  1015	        }
  1016	    }
  1017	
  1018	    //
  1019	    // When enabled, SPDM session will be established before GSP-RM boots.
  1020	    // Wait until after target mask is released by ACR to minimize busy wait time.
  1021	    // NOTE: This is incompatible with parallel initialization. See function
  1022	    // description for more details.
  1023	    //
  1024	    Spdm *pSpdm = GPU_GET_SPDM(pGpu);
  1025	
  1026	    if (pSpdm != NULL && pSpdm->getProperty(pSpdm, PDB_PROP_SPDM_ENABLED))
  1027	    {
  1028	        NV_ASSERT_OR_RETURN(rmapiLockIsOwner(), NV_ERR_INVALID_LOCK_STATE);
  1029	        NV_ASSERT_OK_OR_RETURN(_kgspEstablishSpdmSession(pGpu, pKernelGsp));
  1030	    }
  1031	
  1032	    //
  1033	    // Send init RPCs necessary for GSP-RM booting, before creating OBJGPU.
  1034	    // This can only be performed after TARGET_MASK is released by FSP. If SPDM is
  1035	    // enabled, the init RPCs will also be encrypted since the session is established.
  1036	    // GSP-RM will keep polling until the last message is successfully sent.
  1037	    // This is not necessary for suspend/resume as GSP saves/restores context
  1038	    if (bootMode == KGSP_BOOT_MODE_NORMAL)
  1039	    {
  1040	        status = kgspSendInitRpcs(pGpu, pKernelGsp);
  1041	        if (status != NV_OK)
  1042	        {
  1043	            NV_PRINTF(LEVEL_ERROR, "kgspSendInitRpcs failed 0x%x!\n", status);
  1044	            return status;
  1045	        }
  1046	    }
  1047	
  1048	
  1049	    // Wait for lockdown to be released or the FMC to report an error
  1050	    status = gpuTimeoutCondWait(pGpu, _kgspLockdownReleasedOrFmcError, pKernelGsp, NULL);
  1051	    if (status != NV_OK)
  1052	    {
  1053	        NV_PRINTF(LEVEL_ERROR, "Timeout waiting for lockdown release. It's also "
  1054	                "possible that bootrom may have failed. RM may not have access to "
  1055	                "the BR status to be able to say for sure what failed.\n");
  1056	        kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
  1057	        if (pKernelFsp != NULL && pKernelFsp->getProperty(pKernelFsp, PDB_PROP_KFSP_GSP_MODE_GSPRM))
  1058	        {
  1059	            kfspDumpDebugState_HAL(pGpu, pKernelFsp);
  1060	        }
  1061	
  1062	        NV_PRINTF(LEVEL_ERROR, "NV_PGSP_FALCON_MAILBOX0 = 0x%x\n",
  1063	                  kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX0));
  1064	        NV_PRINTF(LEVEL_ERROR, "NV_PGSP_FALCON_MAILBOX1 = 0x%x\n",
  1065	                  kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX1));
  1066	        return status;
  1067	    }
  1068	    else if (kgspFmcCheckForErrorCode_HAL(pGpu, pKernelGsp) == NV_TRUE)
  1069	    {
  1070	        kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
  1071	        return NV_ERR_NOT_READY;
  1072	    }
  1073	    else if ((mailbox0 = kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX0)) != 0)
  1074	    {
  1075	        NV_PRINTF(LEVEL_ERROR, "GSP-FMC reported an error while attempting to boot GSP: 0x%x\n",
  1076	            mailbox0);
  1077	        return NV_ERR_NOT_READY;
  1078	    }
  1079	
  1080	    // Program FALCON_OS
  1081	    RM_RISCV_UCODE_DESC *pRiscvDesc = pKernelGsp->pGspRmBootUcodeDesc;
  1082	    kflcnRegWrite_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_OS, pRiscvDesc->appVersion);
  1083	
  1084	    // Ensure the CPU is started
  1085	    if (kflcnIsRiscvActive_HAL(pGpu, pKernelFalcon))
  1086	    {
  1087	        NV_PRINTF(LEVEL_INFO, "GSP ucode loaded and RISCV started.\n");
  1088	    }
  1089	    else
  1090	    {
  1091	        NV_ASSERT_FAILED("Failed to boot GSP");
  1092	        kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
  1093	        return NV_ERR_NOT_READY;
  1094	    }
  1095	
  1096	    NV_PRINTF(LEVEL_INFO, "Waiting for GSP fw RM to be ready...\n");
  1097	
  1098	    //
  1099	    // For normal boot, link the status queue.
  1100	    // Note: for resume or GC6 exit, GSP-RM will restore queue state.
  1101	    //
  1102	    if (bootMode == KGSP_BOOT_MODE_NORMAL)
  1103	    {
  1104	        NV_ASSERT_OK_OR_RETURN(GspStatusQueueInit(pGpu, &pKernelGsp->pRpc->pMessageQueueInfo));
  1105	    }
  1106	
  1107	    NV_ASSERT_OK_OR_RETURN(kgspWaitForRmInitDone(pGpu, pKernelGsp));
  1108	
  1109	    NV_PRINTF(LEVEL_INFO, "GSP FW RM ready.\n");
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
  4731	        NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, _kgspPrepareScrubberImageIfNeeded(pGpu, pKernelGsp));
  4732	    }
  4733	
  4734	    // Setup arguments for bootstrapping GSP
  4735	    NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, kgspPrepareForBootstrap_HAL(pGpu, pKernelGsp, KGSP_BOOT_MODE_NORMAL));
  4736	
  4737	    // Release the API lock if relaxed locking for parallel init is enabled
  4738	    NvBool bRelaxedLocking = _kgspShouldRelaxGspInitLocking(pGpu);
  4739	    if (bRelaxedLocking)
  4740	        rmapiLockRelease();
  4741	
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
  4767	    }
  4768	
  4769	    //
  4770	    // The caller will check that both the API lock and the GPU lock will be held upon return from
  4771	    // this function, regardless of whether GSP bootstrap succeeded.
  4772	    //
  4773	    if (bRelaxedLocking)
  4774	        NV_CHECK_OK_OR_RETURN(LEVEL_ERROR,
  4775	                              _kgspBootReacquireLocks(pGpu, pKernelGsp, pGpusLockedMask));
  4776	
  4777	    return status;
  4778	}
  4779	
  4780	/*!
  4781	 * Initialize GSP-RM
  4782	 *
  4783	 * @param[in]      pGpu          GPU object pointer
  4784	 * @param[in]      pKernelGsp    KernelGsp object pointer
  4785	 * @param[in]      pGspFw        GSP firmware structure pointer
  4786	 *
  4787	 * @return NV_OK if GSP fw RM offload successfully initialized.
  4788	 *         Appropriate NV_ERR_xxx value otherwise.
  4800	    GPU_MASK   gpusLockedMask = 0;
  4801	    KernelFsp *pKernelFsp = GPU_GET_KERNEL_FSP(pGpu);
  4802	
  4803	    if (!IS_GSP_CLIENT(pGpu))
  4804	        return NV_OK;
  4805	
  4806	    if ((pGspFw == NULL) || (pGspFw->pBuf == NULL) || (pGspFw->size == 0))
  4807	    {
  4808	        NV_PRINTF(LEVEL_ERROR, "need firmware to initialize GSP\n");
  4809	        return NV_ERR_INVALID_ARGUMENT;
  4810	    }
  4811	
  4812	    pKernelGsp->bInInit = NV_TRUE;
  4813	
  4814	    // Need to hold the GPU instance lock in order to write to the RPC queue
  4815	    NV_ASSERT_OK_OR_GOTO(status,
  4816	        rmGpuGroupLockAcquire(pGpu->gpuInstance, GPU_LOCK_GRP_SUBDEVICE,
  4817	                              GPUS_LOCK_FLAGS_NONE, RM_LOCK_MODULES_INIT, &gpusLockedMask),
  4818	        done);
  4819	
  4820	    /*
  4821	     * For GSP-RM boot, we must trigger FRTS (if it exists for the chip)
  4822	     * before loading GSP-RM so that FRTS data and GSP-RM code/data/heap can coexist
  4823	     * in WPR2. FRTS is triggered by running a VBIOS-provided ucode called FWSEC.
  4824	     *
  4825	     * Here, we extract a VBIOS image from ROM, and parse it for FWSEC.
  4826	     */
  4827	    if (pKernelGsp->pFwsecUcode == NULL)
  4828	    {
  4829	        KernelGspVbiosImg *pVbiosImg = NULL;
  4830	
  4831	        // Start VBIOS version string as "unknown"
  4832	        portStringCopy(pKernelGsp->vbiosVersionStr, sizeof(pKernelGsp->vbiosVersionStr), "unknown", sizeof("unknown"));
  4833	
  4834	        // Try and extract a VBIOS image.
  4835	        status = kgspExtractVbiosFromRom_HAL(pGpu, pKernelGsp, &pVbiosImg);
  4836	
  4837	        if (status == NV_OK)
  4838	        {
  4839	            NvU64 vbiosVersionCombined = 0;
  4840	
  4841	            // Got a VBIOS image, now parse it for FWSEC.
  4842	            status = kgspParseFwsecUcodeFromVbiosImg(pGpu, pKernelGsp, pVbiosImg,
  4843	                                                     &pKernelGsp->pFwsecUcode, &vbiosVersionCombined);
  4844	            kgspFreeVbiosImg(pVbiosImg);
  4845	
  4846	            if (vbiosVersionCombined > 0)
  4847	            {
  4848	                _kgspVbiosVersionToStr(vbiosVersionCombined, pKernelGsp->vbiosVersionStr, sizeof(pKernelGsp->vbiosVersionStr));
  4849	            }
  4850	
  4851	            if (status != NV_OK)
  4852	            {
  4853	                NV_PRINTF(LEVEL_ERROR, "failed to parse FWSEC ucode from VBIOS image (VBIOS version %s): 0x%x\n",
  4854	                          pKernelGsp->vbiosVersionStr, status);
  4855	                goto done;
  4856	            }
  4857	
  4858	            NV_PRINTF(LEVEL_INFO, "parsed VBIOS version %s\n", pKernelGsp->vbiosVersionStr);
  4859	        }
  4860	        else if (status == NV_ERR_NOT_SUPPORTED)
  4861	        {
  4862	            // Extracting VBIOS image from ROM is not supported.
  4863	            status = NV_OK;
  4864	        }
  4865	        else
  4866	        {
  4867	            NV_PRINTF(LEVEL_ERROR, "failed to extract VBIOS image from ROM: 0x%x\n",
  4868	                        status);
  4869	            goto done;
  4870	        }
  4871	
  4872	    }
  4873	
  4874	    /*
  4875	     * We use a set of Booter ucodes to boot GSP-RM as well as manage its lifecycle.
  4876	     *
  4877	     * Booter Load loads, verifies, and boots GSP-RM in WPR2.
  4878	     * Booter Unload tears down WPR2 for driver unload.
  4879	     *
  4880	     * Here we prepare the Booter ucode images in SYSMEM so they may be loaded onto
  4881	     * SEC2 (Load / Unload) and NVDEC0 (Unload).
  4882	     */
  4883	    if (pKernelGsp->bPartitionedFmc)
  4884	    {
  4885	        //
  4886	        // The secure boot ucode is included in the partitioned FMC, no need for
  4887	        // separate Booter ucodes.
  4888	        //
  4889	    }
  4890	    else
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
  6121	
  6122	    // Set D3Hot info let Kernel-RM reports it to KMD
  6123	    RPC_PARAMS(init_done, _v17_00);
  6124	    NV_PRINTF(LEVEL_INFO, "GSP-RM reports bIsD3Hot = 0x%08x\n", rpc_params->bIsD3Hot);
  6125	
  6126	    if (IS_GPU_GC6_STATE_EXITING(pGpu))
  6127	    {
  6128	        // Kernel-RM reports this info in _gpuGc6ExitStateLoad
  6129	        pGpu->bIsRTD3Gc6D3HotTransition = rpc_params->bIsD3Hot;
  6130	    }
  6131	    else
  6132	    {
  6133	        // Kernel-RM reports this info in RmSetPowerStateEx
  6134	        pGpu->bIsRTD3GcoffD3HotTransition = rpc_params->bIsD3Hot;
  6135	    }
  6136	
  6137	    return NV_OK;
  6138	}
  6139	
  6140	#if LIBOS_LOG_DECODE_ENABLE

exec
/bin/bash -lc "grep -nE 'retir|teardown|clear_master|pending_transaction|unbind|release.*park|shutdown|->remove|\\.remove' kernel-open/nvidia/{pci_adapter,rmapi_node,dma_adapter}.c; grep -nE 'BME|DMA|host|reset|type1' tools/blackwell/vfio_gb202_plan.py | tail -70; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '700,980p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "grep -RnE 'void nv_rs_bringup_note|nv_rs_pci_lock.*register|nv_rs_os_busy_us|nv_rs_pci_bus_master\\(' kernel-open/nvidia --include='*.c'; nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '235,310p'; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '598,650p;2942,3005p'; grep -nEi 'unsupported|unmodel|zero|TODO|stock|identity' src/nvidia/src/gpu/gsp_sysinfo_595.rs | tail -90" in /mnt/6tb/nvdriver
 succeeded in 0ms:
kernel-open/nvidia/pci_adapter.c:48:    pci_clear_master(p->pdev);
kernel-open/nvidia/pci_adapter.c:75:    return !p || READ_ONCE(p->removed) || pci_dev_is_disconnected(p->pdev);
kernel-open/nvidia/pci_adapter.c:130:    WRITE_ONCE(p->removed, true);
kernel-open/nvidia/pci_adapter.c:286:        else pci_clear_master(p->pdev);
kernel-open/nvidia/rmapi_node.c:1148:    /* Return pooled system pages to the OS after client teardown (both control-fd
13:verified function-level reset.
164:    checks["host_iommu_pt"] = "iommu=pt" in (rd(Path("/proc/cmdline")) or "")
180:        "#    confirm nothing holds /dev/nvidia*; keep SSH access to the host.",
185:        "# 2. One disposable guest, bounded from the host; serial and exit status are kept:",
186:        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
187:        f"-global q35-pcihost.pci-hole64-size={hole}G "
188:        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
196:        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
198:        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
   700	        Err(NV_ERR_GENERIC)
   701	    }
   702	}
   703	
   704	/// `_issueRpcAndWait`'s send mapping: an exhausted `BUSY_RETRY` becomes generic.
   705	pub fn map_send_error(e: NvStatus) -> NvStatus {
   706	    if e == super::gsp_msgq::status::BUSY_RETRY {
   707	        NV_ERR_GENERIC
   708	    } else {
   709	        e
   710	    }
   711	}
   712	
   713	/// Events after which stock sets `bFatalError` and sends no further RPC
   714	/// (`_kgspRpcGspEventPmuHalted`, `_kgspRpcGspForcedDriverShutdown`).
   715	pub const fn is_fatal_event(function: u32) -> bool {
   716	    function == event::PMU_HALTED || function == event::FORCED_DRIVER_SHUTDOWN
   717	}
   718	
   719	/// Synchronous-RPC state of one GSP-RM instance: `pRpc->sequence` and `bFatalError`.
   720	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   721	pub struct R595Rpc {
   722	    pub sequence: u32,
   723	    pub fatal: bool,
   724	}
   725	
   726	/// `_issueRpcAndWait`: refuse when fatal (`_kgspRpcSanityCheck` → `RESET_REQUIRED`), send
   727	/// with the next counted sequence, wait for the reply with that function and sequence
   728	/// (fatal events end the wait), bounded final drain, stock result mapping. On success the
   729	/// reply payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`; returns `len`.
   730	#[inline(never)]
   731	#[allow(clippy::too_many_arguments)]
   732	pub fn issue_rpc_and_wait_r595<H: SequencerHost>(
   733	    host: &mut H,
   734	    q: &mut GspRpcQueue,
   735	    mem: &mut (impl QueueMem + ?Sized),
   736	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   737	    st: &mut R595Rpc,
   738	    function: u32,
   739	    payload: &[u8],
   740	    send_polls: u32,
   741	    reply_polls: u32,
   742	) -> Result<usize, NvStatus> {
   743	    if st.fatal {
   744	        return Err(NV_ERR_RESET_REQUIRED);
   745	    }
   746	    let seq = st.sequence;
   747	    st.sequence = st.sequence.wrapping_add(1);
   748	    send_rpc_r595(host, q, mem, elem, function, payload, seq, send_polls)
   749	        .map_err(map_send_error)?;
   750	    wait_reply_r595(host, q, mem, elem, st, function, seq, reply_polls)
   751	}
   752	
   753	/// `_issueRpcAndWaitLarge` with `bBidirectional` (`_issueRpcLarge`): `payload` goes out as
   754	/// one record or, when larger than one RPC, as a first record plus `CONTINUATION_RECORD`s,
   755	/// every record taking a counted sequence. The reply comes back the same way: the record
   756	/// for `(function, first sequence)`, then one `CONTINUATION_RECORD` per extra request
   757	/// record at the following sequences; their payloads are concatenated into `rx_out`.
   758	/// Returns the reply byte count (at most `rx_out.len()`).
   759	#[inline(never)]
   760	#[allow(clippy::too_many_arguments)]
   761	pub fn issue_rpc_and_wait_large_r595<H: SequencerHost>(
   762	    host: &mut H,
   763	    q: &mut GspRpcQueue,
   764	    mem: &mut (impl QueueMem + ?Sized),
   765	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   766	    st: &mut R595Rpc,
   767	    function: u32,
   768	    payload: &[u8],
   769	    rx_out: &mut [u8],
   770	    send_polls: u32,
   771	    reply_polls: u32,
   772	) -> Result<usize, NvStatus> {
   773	    if st.fatal {
   774	        return Err(NV_ERR_RESET_REQUIRED);
   775	    }
   776	    let chunk = MAX_RPC_BYTES - RPC_HEADER_BYTES;
   777	    let first = st.sequence;
   778	    let mut records = 0u32;
   779	    let mut f = function;
   780	    let mut off = 0usize;
   781	    loop {
   782	        // An empty payload is still one record.
   783	        let end = (off + chunk).min(payload.len());
   784	        let seq = st.sequence;
   785	        st.sequence = st.sequence.wrapping_add(1);
   786	        send_rpc_r595(host, q, mem, elem, f, &payload[off..end], seq, send_polls)
   787	            .map_err(map_send_error)?;
   788	        records += 1;
   789	        f = func::CONTINUATION_RECORD;
   790	        off = end;
   791	        if off >= payload.len() {
   792	            break;
   793	        }
   794	    }
   795	    // Reply: the first record, then — after a fragmented request — continuation records
   796	    // while transaction bytes remain (`remainingSize` counts the original request bytes,
   797	    // independent of how much `rx_out` can hold). Per-record results are not evaluated;
   798	    // the status is the last received header's, mapped without the API-control exception.
   799	    let mut got = 0usize;
   800	    let (plen, mut last_result) =
   801	        wait_reply_raw_r595(host, q, mem, elem, st, function, first, reply_polls)?;
   802	    let take = |elem: &[u8; ELEMENT_BUF_BYTES], plen: usize, got: &mut usize, rx: &mut [u8]| {
   803	        let n = plen.min(rx.len() - *got);
   804	        copy_bytes_novec(&mut rx[*got..*got + n], &elem[PAYLOAD_OFF..PAYLOAD_OFF + n]);
   805	        *got += n;
   806	    };
   807	    take(elem, plen, &mut got, rx_out);
   808	    let mut remaining = payload.len().saturating_sub(plen);
   809	    let mut left = records - 1;
   810	    let mut seq = first.wrapping_add(1);
   811	    while remaining > 0 && left > 0 {
   812	        let (plen, result) = wait_reply_raw_r595(
   813	            host,
   814	            q,
   815	            mem,
   816	            elem,
   817	            st,
   818	            func::CONTINUATION_RECORD,
   819	            seq,
   820	            reply_polls,
   821	        )?;
   822	        let plen = plen.min(remaining);
   823	        if plen == 0 {
   824	            return Err(NvStatus(0x25)); // no progress: NV_ERR_INVALID_DATA
   825	        }
   826	        take(elem, plen, &mut got, rx_out);
   827	        remaining -= plen;
   828	        last_result = result;
   829	        left -= 1;
   830	        seq = seq.wrapping_add(1);
   831	    }
   832	    if last_result != 0 {
   833	        return Err(if last_result < VMIOP_RESULT_BASE {
   834	            NvStatus(last_result)
   835	        } else {
   836	            NV_ERR_GENERIC
   837	        });
   838	    }
   839	    Ok(got)
   840	}
   841	
   842	/// `rpcRecvPoll(function, sequence)`: the shared wait of the synchronous RPCs (fatal events
   843	/// end it, bounded final drain, stock result mapping). The payload is left in `elem`.
   844	#[allow(clippy::too_many_arguments)]
   845	fn wait_reply_r595<H: SequencerHost>(
   846	    host: &mut H,
   847	    q: &mut GspRpcQueue,
   848	    mem: &mut (impl QueueMem + ?Sized),
   849	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   850	    st: &mut R595Rpc,
   851	    function: u32,
   852	    seq: u32,
   853	    reply_polls: u32,
   854	) -> Result<usize, NvStatus> {
   855	    let (plen, result) = wait_reply_raw_r595(host, q, mem, elem, st, function, seq, reply_polls)?;
   856	    map_rpc_result(result)?;
   857	    Ok(plen)
   858	}
   859	
   860	/// `rpcRecvPoll(function, sequence)` without evaluating the reply's `rpc_result`:
   861	/// returns the payload length and the raw result.
   862	#[allow(clippy::too_many_arguments)]
   863	fn wait_reply_raw_r595<H: SequencerHost>(
   864	    host: &mut H,
   865	    q: &mut GspRpcQueue,
   866	    mem: &mut (impl QueueMem + ?Sized),
   867	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   868	    st: &mut R595Rpc,
   869	    function: u32,
   870	    seq: u32,
   871	    reply_polls: u32,
   872	) -> Result<(usize, u32), NvStatus> {
   873	    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, reply_polls);
   874	    let mut drain = 0u32;
   875	    let mut expired = false;
   876	    loop {
   877	        match recv_rpc_r595(q, mem, elem)? {
   878	            Some((rpc, plen)) => {
   879	                if rpc.function == function && rpc.sequence == seq {
   880	                    return Ok((plen, rpc.rpc_result));
   881	                }
   882	                if is_fatal_event(rpc.function) {
   883	                    st.fatal = true;
   884	                    return Err(NV_ERR_RESET_REQUIRED);
   885	                }
   886	                if expired {
   887	                    drain += 1;
   888	                    if drain >= FINAL_DRAIN_RECORDS {
   889	                        break;
   890	                    }
   891	                } else {
   892	                    expired = deadline.expired(host);
   893	                }
   894	            }
   895	            None => {
   896	                if expired {
   897	                    break;
   898	                }
   899	                if deadline.expired(host) {
   900	                    expired = true;
   901	                    continue;
   902	                }
   903	                host.delay_us(10);
   904	            }
   905	        }
   906	    }
   907	    Err(NV_ERR_TIMEOUT)
   908	}
   909	
   910	/// What may happen to the boot memory after an R595 attempt.
   911	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   912	pub enum R595Teardown {
   913	    /// Nothing points the device at the buffers (no COT handed to FSP), or GSP is
   914	    /// confirmed halted by a valid `CPUCTL` read: free them.
   915	    Release,
   916	    /// The COT may have been published and the halt is unconfirmed: contain (clear bus
   917	    /// mastering, whatever its result), keep every buffer owned, latch recovery.
   918	    Park,
   919	}
   920	
   921	/// The ownership decision `boot_gsp_rm_r595` applies after an attempt. `engine_reset`
   922	/// is a confirmed engine reset (never true on Blackwell: an FSP-started GSP cannot be
   923	/// falcon-reset). A failed bus-master clear does not change the decision.
   924	pub const fn r595_teardown(cot_sent: bool, halted: bool, engine_reset: bool) -> R595Teardown {
   925	    if !cot_sent || halted || engine_reset {
   926	        R595Teardown::Release
   927	    } else {
   928	        R595Teardown::Park
   929	    }
   930	}
   931	
   932	/// The architecture-specific part of the boot around the init RPCs.
   933	pub trait R595Bootstrap<H> {
   934	    /// Up to the point where 595 queues the init RPCs: TU10x–AD10x reset into RISC-V,
   935	    /// program the LibOS mailboxes and run Booter Load; GH100+ send the FSP boot commands
   936	    /// and wait for the GSP target mask.
   937	    fn start(&mut self, host: &mut H) -> Result<(), NvStatus>;
   938	    /// After the init RPCs are queued: TU10x–AD10x program `FALCON_OS` and check the
   939	    /// RISC-V core is active; GH100+ wait for lockdown release and check FMC errors.
   940	    fn confirm_running(&mut self, host: &mut H) -> Result<(), NvStatus>;
   941	}
   942	
   943	/// Payloads of the two init RPCs (`GspSystemInfo`, packed registry table).
   944	#[derive(Clone, Copy, Debug)]
   945	pub struct R595InitRpcs<'a> {
   946	    pub system_info: &'a [u8],
   947	    pub registry: &'a [u8],
   948	}
   949	
   950	/// Steps 3–6, after [`prepare_r595_boot_memory`] and the WPR metadata are in place.
   951	#[inline(never)]
   952	#[allow(clippy::too_many_arguments)]
   953	pub fn execute_gsp_boot_r595<H: SequencerHost>(
   954	    host: &mut H,
   955	    bootstrap: &mut impl R595Bootstrap<H>,
   956	    init_rpcs: R595InitRpcs<'_>,
   957	    q: &mut GspRpcQueue,
   958	    mem: &mut (impl QueueMem + ?Sized),
   959	    layout: &SharedQueueLayout,
   960	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   961	    polls: R595Polls,
   962	) -> Result<R595InitDone, NvStatus> {
   963	    let mut step = R595Step::Start;
   964	    execute_gsp_boot_r595_traced(
   965	        host, bootstrap, init_rpcs, q, mem, layout, elem, polls, &mut step,
   966	    )
   967	}
   968	
   969	/// Where [`execute_gsp_boot_r595_traced`] was when it returned (the failing step on error).
   970	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   971	#[repr(u32)]
   972	pub enum R595Step {
   973	    #[default]
   974	    Start = 1,
   975	    SendSystemInfo = 2,
   976	    SendRegistry = 3,
   977	    ConfirmRunning = 4,
   978	    LinkStatusQueue = 5,
   979	    WaitInitDone = 6,
   980	    Done = 7,

 succeeded in 0ms:
kernel-open/nvidia/pci_adapter.c:277:int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)
kernel-open/nvidia/gpu_owner.c:392:void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)
kernel-open/nvidia/scheduling_adapter.c:15:void nv_rs_os_busy_us(u32 us) { udelay(us); }
   235	fail_reference:
   236	    pci_dev_put(p->pdev);
   237	    kfree(p);
   238	    return error;
   239	}
   240	int nv_rs_pci_negotiate_dma(struct nv_rs_pci *p, unsigned int bits)
   241	{
   242	    int error;
   243	    if (!p || bits < 32 || bits > 64) return -EINVAL;
   244	    mutex_lock(&p->access);
   245	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
   246	    else if (p->dma_users && bits != p->dma_bits) error = -EBUSY;
   247	    else {
   248	        error = dma_set_mask_and_coherent(&p->pdev->dev, DMA_BIT_MASK(bits));
   249	        if (!error) p->dma_bits = bits;
   250	    }
   251	    mutex_unlock(&p->access);
   252	    return error;
   253	}
   254	int nv_rs_pci_dma_acquire(struct nv_rs_pci *p, unsigned int bits)
   255	{
   256	    int error = 0;
   257	    if (!p || bits < 32 || bits > 64) return -EINVAL;
   258	    mutex_lock(&p->access);
   259	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
   260	    else if (p->dma_users == UINT_MAX) error = -EOVERFLOW;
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
   598	/// Stops the GSP RISC-V core before its boot payload DMA goes back to the allocator.
   599	///
   600	/// `reset_gsp_falcon` is `kflcnReset_TU102`, the sequence `kgspTeardown_TU102` reaches
   601	/// through `kflcnReset_HAL` (`kflcnPreResetWait_GA102`, `kgspResetHw_TU102` then
   602	/// `kflcnWaitForResetToFinish_TU102`), so `true` means the pre-reset handshake, the
   603	/// `ENGINE.RESET` toggle and the IMEM/DMEM scrubbers all completed before the caller
   604	/// frees these buffers. Keeping the register lease and its `Result` out of line leaves
   605	/// `boot_gsp_rm`'s frame under its 1,024-byte budget.
   606	///
   607	/// Families whose `kflcnResetHw` we have not implemented (`kgspResetHw_GH100`,
   608	/// `kgspResetHw_GB100` wait on `ENGINE.RESET_STATUS` instead of just the propagation
   609	/// reads) report `false`, so their buffers stay allocated rather than being freed on a
   610	/// reset that does not prove the engine stopped.
   611	#[inline(never)]
   612	fn stop_gsp_engine(lease: &GpuLease, family: ArchFamily) -> bool {
   613	    if !reset_gsp_falcon_applies_to(family) {
   614	        return false;
   615	    }
   616	    unsafe { lease.lock_register_io() }
   617	        .map(|mut guard| reset_gsp_falcon(&mut guard).is_ok())
   618	        .unwrap_or(false)
   619	}
   620	
   621	/// Streams the GSP boot payloads into their own DMA buffers, one page at a time.
   622	struct KernelPayloadSink<'a> {
   623	    dma: &'a mut LinuxDma,
   624	    radix3: &'a DmaBuffer,
   625	    radix3_chunks: &'a [Option<DmaBuffer>],
   626	    radix3_runs: &'a [PageRun],
   627	    signature: &'a DmaBuffer,
   628	    crash_report: &'a DmaBuffer,
   629	    bootloader: &'a DmaBuffer,
   630	}
   631	
   632	impl gsp_transport::GspPayloadSink for KernelPayloadSink<'_> {
   633	    fn write(
   634	        &mut self,
   635	        buffer: gsp_transport::GspPayloadBuffer,
   636	        offset: u64,
   637	        bytes: &[u8],
   638	    ) -> Result<(), NvStatus> {
   639	        let target = match buffer {
   640	            gsp_transport::GspPayloadBuffer::Radix3 => self.radix3,
   641	            gsp_transport::GspPayloadBuffer::Radix3Data => {
   642	                return self.write_radix3_data(offset, bytes)
   643	            }
   644	            gsp_transport::GspPayloadBuffer::Signature => self.signature,
   645	            gsp_transport::GspPayloadBuffer::CrashReport => self.crash_report,
   646	            gsp_transport::GspPayloadBuffer::Bootloader => self.bootloader,
   647	        };
   648	        unsafe {
   649	            self.dma
   650	                .write_backing(&target.backing, offset, bytes)
  2942	///    RM ioctls forward over the GSP command queue until teardown sends `UNLOADING_GUEST_DRIVER`.
  2943	#[inline(never)]
  2944	pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
  2945	    let family = boot_id.arch_family().ok_or(-95)?;
  2946	    if !family.uses_gsp_rm() {
  2947	        return Err(-95);
  2948	    }
  2949	    let fw_family = GspFirmwareChipFamily::from_boot_id(&boot_id);
  2950	    if fw_family == GspFirmwareChipFamily::Null {
  2951	        return Err(-95);
  2952	    }
  2953	    let pci = lease.pci_token();
  2954	    unsafe {
  2955	        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
  2956	        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
  2957	    }
  2958	    // Preserve software-only no-write gate when bringup=0.
  2959	    if level == 0 {
  2960	        return Err(-95);
  2961	    }
  2962	
  2963	    // A live session already owns this GPU's GSP, so a second open of the node must reuse
  2964	    // it. Booting again would hand GSP a second set of payload addresses, and
  2965	    // `GspSessionPool::install` would then tear down (reset included) the session it had
  2966	    // just created, publishing a session whose engine is stopped.
  2967	    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
  2968	        return Ok(());
  2969	    }
  2970	
  2971	    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
  2972	    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
  2973	    if gsp_abi() == GspAbiVersion::R595
  2974	        && !r595_bootstrap_available(fw_family)
  2975	    {
  2976	        return Err(-95);
  2977	    }
  2978	    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
  2979	    // decided before the firmware request and held until the boot returns.
  2980	    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
  2981	        let claim = R595BootClaim::take().ok_or(-16)?;
  2982	        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
  2983	            return Err(-16);
  2984	        }
  2985	        Some(claim)
  2986	    } else {
  2987	        None
  2988	    };
  2989	
  2990	    // Request firmware in sleepable process context before locking registers.
  2991	    let loaded = match unsafe { LoadedGspFirmware::request(pci, fw_family) } {
  2992	        Ok(fw) => {
  2993	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
  2994	            fw
  2995	        }
  2996	        Err(err) => {
  2997	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
  2998	            return Err(err);
  2999	        }
  3000	    };
  3001	
  3002	    if gsp_abi() == GspAbiVersion::R595 {
  3003	        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
  3004	    }
  3005	
5://! `clSyncWithGsp_IMPL` in 595 (what stock fills). The 580 encoder in `gsp_rpc` has a
8://! `acpiMethodData` (0xa0..0x344) is left zero, i.e. `bValid = NV_FALSE`: this driver does
24:/// `GSP_VF_INFO` (SR-IOV), all zero when SR-IOV is off.
38:/// x86 desktop host can set; the rest stay zero).
44:    pub const UNSUPPORTED_CHIPSET: u32 = 30;
48:/// Every scalar `GspSystemInfo` field stock 595 fills; anything not listed is zero.
75:    pub upstream_l0s_unsupported: bool,               // 0x84
76:    pub upstream_l1_unsupported: bool,                // 0x85
127:    /// Writes the whole 0x3b0-byte structure (padding and ACPI data zeroed). Returns the
131:        crate::gpu::gsp_queues::zero_bytes_novec(o);
156:        o[0x84] = self.upstream_l0s_unsupported as u8;
157:        o[0x85] = self.upstream_l1_unsupported as u8;
205:/// What the host knows about the GPU's PCI function, as stock reads it at attach time.
245:    /// directly. Left at zero, unlike stock, because they need RM's chipset/BIF/ACPI

exec
/bin/bash -lc "nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '4565,4650p;4930,5068p'; nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '860,928p'; nl -ba src/nvidia/src/gpu/gsp_msgq.rs | sed -n '350,467p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  4565	
  4566	    NV_ASSERT_OR_RETURN(rmapiLockIsOwner(), NV_ERR_INVALID_LOCK_STATE);
  4567	
  4568	    // Compute size of registry table
  4569	    status = osPackageRegistry(pGpu, NULL, &pKernelGsp->regTableSize);
  4570	    if (status != NV_OK)
  4571	        return status;
  4572	
  4573	    pKernelGsp->pRegTable = portMemAllocPaged(pKernelGsp->regTableSize);
  4574	    if (pKernelGsp->pRegTable == NULL)
  4575	        return NV_ERR_NO_MEMORY;
  4576	
  4577	    status = osPackageRegistry(pGpu, pKernelGsp->pRegTable, &pKernelGsp->regTableSize);
  4578	    if (status != NV_OK)
  4579	    {
  4580	        portMemFree(pKernelGsp->pRegTable);
  4581	        pKernelGsp->pRegTable = NULL;
  4582	        return status;
  4583	    }
  4584	
  4585	    return status;
  4586	}
  4587	
  4588	/*!
  4589	 * Send init RPCs necessary for GSP-RM early boot before OBJGPU is created.
  4590	 * GSP-RM will keep polling until these messages are sent.
  4591	 *
  4592	 * @param[in] pGpu        GPU object pointer
  4593	 * @param[in] pKernelGsp  KernelGsp object pointer
  4594	 *
  4595	 * @return NV_OK if RPCs queued successfully.
  4596	 *         Appropriate NV_ERR_xxx value otherwise.
  4597	 */
  4598	NV_STATUS
  4599	kgspSendInitRpcs_IMPL
  4600	(
  4601	    OBJGPU    *pGpu,
  4602	    KernelGsp *pKernelGsp
  4603	)
  4604	{
  4605	    NV_STATUS status = NV_OK;
  4606	
  4607	    NV_RM_RPC_GSP_SET_SYSTEM_INFO(pGpu, status);
  4608	    if (status != NV_OK)
  4609	    {
  4610	        NV_ASSERT_OK_FAILED("NV_RM_RPC_GSP_SET_SYSTEM_INFO", status);
  4611	        return status;
  4612	    }
  4613	
  4614	    NV_RM_RPC_SET_REGISTRY(pGpu, status);
  4615	    if (status != NV_OK)
  4616	    {
  4617	        NV_ASSERT_OK_FAILED("NV_RM_RPC_SET_REGISTRY", status);
  4618	        return status;
  4619	    }
  4620	
  4621	    return NV_OK;
  4622	}
  4623	
  4624	static void
  4625	_kgspSetFwWprLayoutOffset
  4626	(
  4627	    OBJGPU *pGpu
  4628	)
  4629	{
  4630	    if (!pGpu->getProperty(pGpu, PDB_PROP_GPU_FW_WPR_OFFSET_SET_BY_ACR))
  4631	    {
  4632	        return;
  4633	    }
  4634	
  4635	    GspStaticConfigInfo *pGSCI = GPU_GET_GSP_STATIC_INFO(pGpu);
  4636	    KernelGsp      *pKernelGsp = GPU_GET_KERNEL_GSP(pGpu);
  4637	    GspFwWprMeta     *pWprMeta = pKernelGsp->pWprMeta;
  4638	
  4639	    pWprMeta->nonWprHeapOffset   = pGSCI->fwWprLayoutOffset.nonWprHeapOffset;
  4640	    pWprMeta->frtsOffset         = pGSCI->fwWprLayoutOffset.frtsOffset;
  4641	}
  4642	
  4643	static NvBool
  4644	_kgspShouldRelaxGspInitLocking
  4645	(
  4646	    OBJGPU *pGpu
  4647	)
  4648	{
  4649	    NvU32 relaxGspInitLockingReg;
  4650	
  4930	
  4931	    // Init logging memory used by GSP
  4932	    status = _kgspInitLibosLoggingStructures(pGpu, pKernelGsp);
  4933	    if (status != NV_OK)
  4934	    {
  4935	        NV_PRINTF(LEVEL_ERROR, "init libos logging structures failed: 0x%x\n", status);
  4936	        goto done;
  4937	    }
  4938	
  4939	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, _kgspInitLibosLogDecoder(pGpu, pKernelGsp, pGspFw), done);
  4940	
  4941	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, nvlogRegisterFlushCb(kgspNvlogFlushCb, pKernelGsp), done);
  4942	
  4943	    // Reset thread state timeout and wait for GFW_BOOT OK status
  4944	    threadStateResetTimeout(pGpu);
  4945	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, kgspWaitForGfwBootOk_HAL(pGpu, pKernelGsp), done);
  4946	
  4947	    //
  4948	    // Set the GPU time to the wall-clock time after GFW boot is complete
  4949	    // (to avoid PLM collisions) but before loading GSP-RM ucode (which
  4950	    // consumes the updated GPU time).
  4951	    //
  4952	    tmrSetCurrentTime_HAL(pGpu, pTmr);
  4953	
  4954	    libosLogUpdateTimerDelta(&pKernelGsp->logDecode, pTmr->sysTimerOffsetNs);
  4955	
  4956	    // Check if FSP has clock boost capability
  4957	    if (pKernelFsp != NULL)
  4958	    {
  4959	        kfspCheckForClockBoostCapability_HAL(pGpu, pKernelFsp);
  4960	    }
  4961	
  4962	    // Allocate rm dump buffer
  4963	    NV_CHECK_OK(status, LEVEL_ERROR, kgspAllocRmStateMonitorBuffer(pGpu, pKernelGsp));
  4964	
  4965	    // Initialize libos init args list
  4966	    kgspSetupLibosInitArgs(pGpu, pKernelGsp);
  4967	
  4968	    // Fill in the GSP-RM message queue init parameters
  4969	    kgspPopulateGspRmInitArgs(pGpu, pKernelGsp, NULL);
  4970	
  4971	    // The init calls are to be send right after gsp boots, which may not have rmapi lock due to
  4972	    // parallel GSP bootstrapping. The data of the init calls require global data structure
  4973	    // so the preparation of the data is done here while still having rmapi lock
  4974	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, _kgspPrepareRegistry(pGpu, pKernelGsp), done);
  4975	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, _kgspPrepareSystemInfo(pGpu, pKernelGsp), done);
  4976	
  4977	    //
  4978	    // Bring up ucode with RM offload task.
  4979	    // If an ECC error occurs which results in the failure of the bootstrap, try again.
  4980	    // Subsequent attempts will shift the GSP region in an attempt to avoid the
  4981	    // unstable memory.
  4982	    //
  4983	    NvU32 maxGspBootAttempts;
  4984	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_BOOT_RETRY_ATTEMPTS, &maxGspBootAttempts) != NV_OK)
  4985	    {
  4986	        maxGspBootAttempts = NV_REG_STR_RM_GSP_BOOT_RETRY_ATTEMPTS_DEFAULT;
  4987	
  4988	    }
  4989	
  4990	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_BOOT_INITIAL_SHIFT, &pKernelGsp->bootAttempts) != NV_OK)
  4991	    {
  4992	        pKernelGsp->bootAttempts = NV_REG_STR_RM_GSP_BOOT_INITIAL_SHIFT_DEFAULT;
  4993	    }
  4994	    else if (pKernelGsp->bootAttempts >= maxGspBootAttempts)
  4995	    {
  4996	        NV_PRINTF(LEVEL_ERROR, "Initial shift, %u, is larger than max allowed [0, %u]. Modulo applied\n",
  4997	                  pKernelGsp->bootAttempts, maxGspBootAttempts - 1);
  4998	        pKernelGsp->bootAttempts = pKernelGsp->bootAttempts % maxGspBootAttempts;
  4999	    }
  5000	
  5001	    NvBool bRetry = NV_FALSE;
  5002	    do
  5003	    {
  5004	        // Reset the thread state timeout after failed attempts to prevent premature timeouts.
  5005	        if (status != NV_OK)
  5006	            threadStateResetTimeout(pGpu);
  5007	
  5008	        if (pKernelGsp->bootAttempts > 0)
  5009	        {
  5010	            NV_PRINTF(LEVEL_WARNING, "GSP-RM boot attempt #%u of %u\n", pKernelGsp->bootAttempts, maxGspBootAttempts);
  5011	        }
  5012	
  5013	        //
  5014	        // _kgspBootGspRm() will set bRetry to NV_TRUE if an unhandled error
  5015	        // results in a failed GSP boot attempt and we are permitted to retry.
  5016	        // Depending on where and when the error occurred, subsequent boot
  5017	        // attempts may fail.
  5018	        //
  5019	        status = _kgspBootGspRm(pGpu, pKernelGsp, pGspFw, &gpusLockedMask, &bRetry);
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
   860	{
   861	    NvU32 errorCode = GPU_REG_RD32(pGpu, NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR);
   862	    if (errorCode == 0)
   863	    {
   864	        return;
   865	    }
   866	
   867	    // Decode the formatted error code
   868	    NvU32 version = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _VARIANT, errorCode);
   869	    NvU32 encodedPartitionID = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _PARTITION, errorCode);
   870	
   871	    if (encodedPartitionID > GSP_FMC_ERROR_CODES_LATEST_IMPL_PART_ID)
   872	    {
   873	        return;
   874	    }
   875	
   876	    // Reverse the transformation to get the original partition ID
   877	    NvU32 partitionID = (encodedPartitionID - 1) & GSP_FMC_PARTITION_ID_MASK;
   878	
   879	    switch (version)
   880	    {
   881	        case GSP_FMC_ERROR_VARIANT_SK:
   882	        {
   883	            // Extract subdivided fields directly from the full error code.
   884	            NvU32 sk_phase = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _SK_PHASE, errorCode);
   885	            NvU32 sk_error = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _SK_ERROR, errorCode);
   886	
   887	            {
   888	            NV_PRINTF(LEVEL_ERROR,
   889	                      "Fatal GSP-FMC Error: SK error code =0x%x, phase 0x%x\n",
   890	                      sk_error, sk_phase);
   891	            }
   892	            break;
   893	        }
   894	        case GSP_FMC_ERROR_VARIANT_GENERIC:
   895	        {
   896	            NvU32 err  = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _GENERIC_ERROR_CODE, errorCode);
   897	            NvU32 info = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _GENERIC_ADDITIONAL_INFO, errorCode);
   898	
   899	            {
   900	                NV_PRINTF(LEVEL_ERROR,
   901	                          "Fatal GSP-FMC Error: version=0x%x, partition=0x%x, error code=0x%x, additional info=0x%x\n",
   902	                          version, partitionID, err, info);
   903	            }
   904	            break;
   905	        }
   906	        default:
   907	        {
   908	            NV_PRINTF(LEVEL_ERROR,
   909	                      "Fatal GSP-FMC Error: Unknown version (0x%x). Full error code: 0x%x\n",
   910	                      version, errorCode);
   911	            break;
   912	        }
   913	    }
   914	}
   915	/*!
   916	 * Boot GSP-RM.
   917	 *
   918	 * This routine handles the following:
   919	 *   - sends FSP or SEC2 boot commands
   920	 *   - waits for GSP-RM to complete initialization
   921	 *
   922	 * Note that this routine is based on flcnBootstrapRiscvOS_GA102().
   923	 *
   924	 * Note that this routine can be called without the API lock for
   925	 * parllel initialization.
   926	 *
   927	 * @param[in]   pGpu            GPU object pointer
   928	 * @param[in]   pKernelGsp      GSP object pointer
   350	            .wrapping_sub(1);
   351	        if free >= tx.msg_count {
   352	            free -= tx.msg_count;
   353	        }
   354	        self.tx_free = free;
   355	        free
   356	    }
   357	
   358	    /// `msgqTxGetWriteBuffer`: offset of the `n`-th free entry.
   359	    pub fn tx_write_buffer(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Option<usize> {
   360	        let tx = self.tx.get()?;
   361	        if n >= self.tx_free && n >= self.tx_free_space(mem) {
   362	            return None;
   363	        }
   364	        let mut wp = tx.write_ptr + n;
   365	        if wp >= tx.msg_count {
   366	            wp -= tx.msg_count;
   367	        }
   368	        Some(self.our_tx + tx.entry_off as usize + (wp * tx.msg_size) as usize)
   369	    }
   370	
   371	    /// `msgqTxSubmitBuffers`.
   372	    pub fn tx_submit(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Result<(), i32> {
   373	        let Some(mut tx) = self.tx.get() else {
   374	            return Err(-1);
   375	        };
   376	        if n > self.tx_free && n > self.tx_free_space(mem) {
   377	            return Err(-1);
   378	        }
   379	        tx.write_ptr += n;
   380	        if tx.write_ptr >= tx.msg_count {
   381	            tx.write_ptr -= tx.msg_count;
   382	        }
   383	        mem.wr32(self.our_tx + TX_WRITE_PTR, tx.write_ptr)
   384	            .ok_or(-2)?;
   385	        self.tx.set(Some(tx));
   386	        self.tx_free -= n;
   387	        Ok(())
   388	    }
   389	
   390	    /// `msgqRxGetReadAvailable`.
   391	    /// Diagnostics: (our status-queue read pointer, its last observed write pointer, our
   392	    /// command-queue write pointer, GSP's last observed read pointer of it). 0 if unlinked.
   393	    pub fn pointers(&self) -> [u32; 4] {
   394	        [
   395	            self.rx_read_ptr,
   396	            self.rx.get().map_or(0, |h| h.write_ptr),
   397	            self.tx.get().map_or(0, |h| h.write_ptr),
   398	            self.tx_read_ptr,
   399	        ]
   400	    }
   401	
   402	    pub fn rx_available(&mut self, mem: &mut (impl QueueMem + ?Sized)) -> u32 {
   403	        let (Some(mut rx), Some(wi)) = (self.rx.get(), self.write_incoming.get()) else {
   404	            return 0;
   405	        };
   406	        let Some(wp) = mem.rd32(wi) else { return 0 };
   407	        rx.write_ptr = wp;
   408	        self.rx.set(Some(rx));
   409	        if wp >= rx.msg_count {
   410	            return 0;
   411	        }
   412	        let mut avail = wp + rx.msg_count - self.rx_read_ptr;
   413	        if avail >= rx.msg_count {
   414	            avail -= rx.msg_count;
   415	        }
   416	        self.rx_avail = avail;
   417	        avail
   418	    }
   419	
   420	    /// `msgqRxGetReadBuffer`: offset of the `n`-th unread entry.
   421	    pub fn rx_read_buffer(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Option<usize> {
   422	        let rx = self.rx.get()?;
   423	        if n >= self.rx_avail && n >= self.rx_available(mem) {
   424	            return None;
   425	        }
   426	        let mut rp = self.rx_read_ptr + n;
   427	        if rp >= rx.msg_count {
   428	            rp -= rx.msg_count;
   429	        }
   430	        Some(self.their_tx + rx.entry_off as usize + (rp * rx.msg_size) as usize)
   431	    }
   432	
   433	    /// `msgqRxMarkConsumed`.
   434	    pub fn rx_mark_consumed(
   435	        &mut self,
   436	        mem: &mut (impl QueueMem + ?Sized),
   437	        n: u32,
   438	    ) -> Result<(), i32> {
   439	        let Some(rx) = self.rx.get() else {
   440	            return Err(-1);
   441	        };
   442	        if n > self.rx_avail && n > self.rx_available(mem) {
   443	            return Err(-1);
   444	        }
   445	        let mut rp = self.rx_read_ptr + n;
   446	        if rp >= rx.msg_count {
   447	            rp -= rx.msg_count;
   448	        }
   449	        // Our reads of the consumed entries must complete before GSP may reuse them.
   450	        mem.fence();
   451	        mem.wr32(self.read_outgoing.get().ok_or(-2)?, rp)
   452	            .ok_or(-2)?;
   453	        self.rx_read_ptr = rp;
   454	        self.rx_avail -= n;
   455	        Ok(())
   456	    }
   457	}
   458	
   459	/// `GSP_MSG_QUEUE_ELEMENT` field offsets.
   460	const ELEM_CHECKSUM: usize = 0x20;
   461	const ELEM_SEQ: usize = 0x24;
   462	const ELEM_COUNT: usize = 0x28;
   463	/// `offsetof(rpc_message_header_v, length)` within the element.
   464	const ELEM_RPC_LENGTH: usize = QUEUE_ELEMENT_HDR_SIZE as usize + 8;
   465	/// `sizeof(GSP_MSG_QUEUE_ELEMENT)`: element header + 32-byte RPC header.
   466	const ELEM_MIN_LEN: usize = QUEUE_ELEMENT_HDR_SIZE as usize + 0x20;
   467	const PAGE: usize = QUEUE_ELEMENT_SIZE_MIN as usize;

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '367,412p'; nl -ba src/nvidia/src/gpu/gsp_sysinfo_595.rs | sed -n '236,325p'; s=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; grep -nE 'tmrSetCurrentTime|gspRmInitialized|bGpuInBadState|bGpuIsLost|bInLockdown|FATAL|bFatal|Sequence|TIMEOUT' \""'$s/src/kernel/gpu/gsp/kernel_gsp.c" | grep -E '"'"'^[12][0-9]{3}:|''^49|''^50|''^61'"' | head -170; grep -RnE 'tmrSetCurrentTime|nv_rs.*timer|PTIMER_TIME' src/nvidia/kernel | head -70" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
   396	void nv_rs_hardware_inventory_log(struct nv_rs_pci *pci, u32 offset, u32 value)
   397	{
   398	    dev_info(nv_rs_pci_device(pci), "inventory %06x %08x\n", offset, value);
   399	}
   400	void nv_rs_hardware_inventory_firmware(struct nv_rs_pci *pci, int error, u32 records, u32 bytes)
   401	{
   402	    if (error)
   403	        dev_info(nv_rs_pci_device(pci), "inventory firmware container unavailable: %d\n", error);
   404	    else
   405	        dev_info(nv_rs_pci_device(pci), "inventory firmware container: %u records, %u bytes\n",
   406	                 records, bytes);
   407	}
   408	/* Process context. The loader owns the buffer until the matching release. */
   409	int nv_rs_firmware_request(struct nv_rs_pci *pci, const char *name, const u8 **data,
   410	                           size_t *size, void **handle)
   411	{
   412	    const struct firmware *firmware;
   236	
   237	/// `OOR_ARCH_X86_64` (`g_gpu_nvoc.h`).
   238	pub const OOR_ARCH_X86_64: u8 = 0;
   239	/// `HYPERVISOR_TYPE` (`nv-hypervisor.h`).
   240	pub const OS_HYPERVISOR_KVM: u32 = 3;
   241	pub const OS_HYPERVISOR_UNKNOWN: u32 = 4;
   242	
   243	impl GspSystemInfo595 {
   244	    /// `_kgspPrepareSystemInfo` for an x86-64 Linux host, from what the host can read
   245	    /// directly. Left at zero, unlike stock, because they need RM's chipset/BIF/ACPI
   246	    /// tables: `clPdbProperties` beyond `PCIE_CONFIG_ACCESSIBLE`, `Chipset`, `FHBBusInfo`,
   247	    /// `chipsetIDInfo`, `chipsetL1ssEnable`, the upstream-port ASPM flags,
   248	    /// `pcieAtomicsOpMask`/`CplDeviceCapMask`, `pciePowerControl*`, `acpiMethodData`,
   249	    /// `consoleMemSize`, `sysTimerOffsetNs`, `bEnableDynamicGranularityPageArrays`,
   250	    /// `bTdrEventSupported`. Blackwell has no PCI config mirror (`kbifGetPciConfigSpacePriMirror`
   251	    /// returns `NV_ERR_NO_SUCH_DOMAIN`), SR-IOV and simulation are off.
   252	    pub fn for_host(h: &HostPciInfo) -> Self {
   253	        Self {
   254	            gpu_phys_addr: h.bar0,
   255	            gpu_phys_fb_addr: h.bar1,
   256	            // gpumgrAttachGpu: no IMEM BAR → the BAR0 PRAMIN window.
   257	            gpu_phys_inst_addr: if h.bar2 != 0 {
   258	                h.bar2
   259	            } else {
   260	                h.bar0 + 0x70_0000
   261	            },
   262	            nv_domain_bus_device_func: encode_domain_bus_device(h.domain, h.bus, h.slot),
   263	            max_user_va: h.max_user_va,
   264	            pci_device_id: (u32::from(h.device_id) << 16) | u32::from(h.vendor_id),
   265	            pci_sub_device_id: (u32::from(h.subsystem_id) << 16) | u32::from(h.subsystem_vendor_id),
   266	            pci_revision_id: h.revision_id.into(),
   267	            oor_arch: OOR_ARCH_X86_64,
   268	            cl_pdb_properties: 1 << cl_pdb::PCIE_CONFIG_ACCESSIBLE,
   269	            flr_supported: h.flr_supported,
   270	            b64b_bar0_supported: h.bar0_is_64bit,
   271	            hypervisor_type: if h.kvm_passthrough_guest {
   272	                OS_HYPERVISOR_KVM
   273	            } else {
   274	                OS_HYPERVISOR_UNKNOWN
   275	            },
   276	            is_passthru: h.kvm_passthrough_guest,
   277	            is_primary: h.is_primary,
   278	            pcie_link_cap: h.link_cap,
   279	            preserve_video_memory_allocations: h.preserve_video_memory_allocations,
   280	            host_page_size: h.host_page_size,
   281	            pf0_device_control2_reg: h.device_control2,
   282	            ..Self::default()
   283	        }
   284	    }
   285	}
   286	
   287	/// Byte offset of `bClockBoostSupported`, for setting it after the FSP capability query
   288	/// (which runs once registers are reachable, after the payload was built).
   289	pub const CLOCK_BOOST_SUPPORTED_OFFSET: usize = 0x390;
   290	
   291	#[cfg(test)]
   292	mod tests;
1001:    NV2080_CTRL_NVLINK_FATAL_ERROR_RECOVERY_PARAMS_v17_00 *pDest = &rpc_params->params;
1372:    pKernelGsp->bInLockdown = rpc_params->bLockdownEngaging;
1375:              pKernelGsp->bInLockdown ? "engaged" : "disengaged");
1523:        case NV_VGPU_MSG_EVENT_NVLINK_FATAL_ERROR_RECOVERY:
1687:    pKernelGsp->bFatalError = NV_TRUE;
1741:    pKernelGsp->bFatalError = NV_TRUE;
1817:    NvU32            expectedSequence,
1835:            pMsgHdr->sequence == expectedSequence)
1871:    NvU32      expectedSequence,
1880:        nvStatus = _kgspRpcDrainOneEvent(pGpu, pRpc, expectedFunc, expectedSequence, rpcHandlerContext);
2351:    return (pKernelGsp->gspTimeoutClassification == NV_REG_STR_RM_GSP_TIMEOUT_CLASSIFICATION_ENABLE &&
2364:    NvU32 expectedSequence,
2399:                 expectedSequence,
2424:    kgspInitNocatData(pGpu, pKernelGsp, GSP_NOCAT_GSP_RPC_TIMEOUT);
2443:    NvU32 expectedSequence
2456:              expectedSequence,
2460:    kgspLogRpcDebugInfo(pGpu, pRpc, GSP_RPC_TIMEOUT, NV_TRUE/*bPollingForRpcResponse*/);
2476:        (RPC_TIMEOUT_PRINT_RATE_SKIP > 0))
2486:                RPC_TIMEOUT_PRINT_RATE_SKIP + 1);
2490:                  RPC_TIMEOUT_PRINT_RATE_SKIP + 1);
2494:                          ((pRpc->timeoutCount % (RPC_TIMEOUT_PRINT_RATE_SKIP + 1)) != 0));
2506:    NvU32   expectedSequence
2553: *                       | GSP_RPC_TIMEOUT | YES |              | NO
2560: *                                       | errorNum =      |  | GSP_RPC_TIMEOUT |
2561: *                                       | GSP_RPC_TIMEOUT |  +-----------------+
2572:    NvU32   expectedSequence,
2577:    if (_kgspCheckIfMemsysError(pGpu, pRpc, expectedFunc, expectedSequence) == NV_ERR_MEMORY_ERROR)
2585:        return GSP_RPC_TIMEOUT;
2588:    // For now, each of the following conditions will emit a GSP_RPC_TIMEOUT
2602:    return GSP_RPC_TIMEOUT;
2614:    pKernelGsp->bFatalError = NV_TRUE;
2629: * Determine if the timeout is fatal based on the value of NV_REG_STR_RM_GSP_TIMEOUT_CLASSIFICATION
2645:    return errorNum != GSP_RPC_TIMEOUT;
2687:    NvU32   expectedSequence
2694:    RMTIMEOUT  timeout;
2742:        NV_ASSERT(portSafeMulU32(GSP_SCALE_TIMEOUT_EMU_SIM, 1500000, &timeoutResult));
2790:    timeoutFlags = GPU_TIMEOUT_FLAGS_BYPASS_THREAD_STATE;
2792:        timeoutFlags |= GPU_TIMEOUT_FLAGS_BYPASS_JOURNAL_LOG;
2804:        rpcStatus = _kgspRpcDrainEvents(pGpu, pKernelGsp, expectedFunc, expectedSequence, rpcHandlerContext);
2828:                _kgspLogRpcSanityCheckFailure(pGpu, pRpc, rpcStatus, expectedFunc, expectedSequence);
2838:        if (timeoutStatus == NV_ERR_TIMEOUT)
2862:                                               expectedSequence, 
2877:                    expectedSequence,
4952:    tmrSetCurrentTime_HAL(pGpu, pTmr);
6114:    pGpu->gspRmInitialized = NV_TRUE;
src/nvidia/kernel/codegen_audit.rs:54:) -> Result<bool, nv_rs_abi::NvStatus> = crate::timer::service_interrupt::<fn()>;
src/nvidia/kernel/nano_timer.rs:23:    fn nv_rs_nano_start(timer: *mut c_void, ns: u64) -> i32;
src/nvidia/kernel/nano_timer.rs:24:    fn nv_rs_nano_cancel(timer: *mut c_void, was_active: *mut u32) -> i32;
src/nvidia/kernel/nano_timer.rs:25:    fn nv_rs_nano_destroy(timer: *mut c_void) -> i32;
src/nvidia/kernel/nano_timer.rs:141:        let code = unsafe { nv_rs_nano_start(self.timer.ok_or(-19)?.as_ptr(), ns) };
src/nvidia/kernel/nano_timer.rs:152:        let code = unsafe { nv_rs_nano_cancel(self.timer.ok_or(-19)?.as_ptr(), &mut active) };
src/nvidia/kernel/nano_timer.rs:162:        let code = unsafe { nv_rs_nano_destroy(timer.as_ptr()) };
src/nvidia/kernel/pci.rs:35:    fn nv_rs_pci_timer_irq_lock(pci: *mut c_void) -> usize;
src/nvidia/kernel/pci.rs:36:    fn nv_rs_pci_timer_irq_unlock(pci: *mut c_void, flags: usize);
src/nvidia/kernel/pci.rs:102:            flags: unsafe { nv_rs_pci_timer_irq_lock(pci.raw.as_ptr()) },
src/nvidia/kernel/pci.rs:103:            unlock: nv_rs_pci_timer_irq_unlock,
src/nvidia/kernel/timer.rs:284:        kind: nv_rs_core::gpu::timer::interrupt::Kind,
src/nvidia/kernel/timer.rs:286:        nv_rs_core::gpu::timer::interrupt::pending(self, kind)
src/nvidia/kernel/timer.rs:292:        state: &mut nv_rs_core::gpu::timer::interrupt::State,
src/nvidia/kernel/timer.rs:293:        kind: nv_rs_core::gpu::timer::interrupt::Kind,
src/nvidia/kernel/timer.rs:295:        nv_rs_core::gpu::timer::interrupt::enable(self, state, kind)
src/nvidia/kernel/pci-fixtures.c:19: unsigned long first_flags=nv_rs_pci_timer_irq_lock(lease);
src/nvidia/kernel/pci-fixtures.c:25: unsigned long second_flags=nv_rs_pci_timer_irq_lock(second_lease);
src/nvidia/kernel/pci-fixtures.c:26: nv_rs_pci_timer_irq_unlock(lease,first_flags);
src/nvidia/kernel/pci-fixtures.c:28: nv_rs_pci_timer_irq_unlock(second_lease,second_flags);
src/nvidia/kernel/clock.rs:10:    pub fn system_time(&mut self) -> nv_rs_core::gpu::timer::init::SystemTime {
src/nvidia/kernel/clock.rs:11:        let mut result = nv_rs_core::gpu::timer::init::SystemTime {

exec
/bin/bash -lc "ls reports/*valid* | tail -50; cat target/vm-gb202/audit.txt; sed -n '1,70p' docs/PARITY_AND_UNLOCKS.md; s=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; nl -ba \""'$s/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_falcon_ga102.c" | sed -n '"'305,414p'; grep -nE 'clock|fatal|timeout' src/nvidia/src/gpu/gsp_boot_r595.rs | head -45; grep -n '30/30\\|validate_all\\|8fb4246c' HANDOFF.md | head -20" in /mnt/6tb/nvdriver
 succeeded in 0ms:
reports/native-gr-load-validation.json
reports/native-memory-vm-validation.json
reports/native-path-codegen-validation.json
reports/native-program-object-validation.json
reports/null-control-validation.json
reports/pci-adapter-host-validation.json
reports/pci-rust-preparation-validation.json
reports/physical-rom-validation.json
reports/rmapi-slice1-validation.json
reports/rmapi-slice2-validation.json
reports/rmapi-slice3-validation.json
reports/rmapi-slice4-validation.json
reports/rmapi-slice5-validation.json
reports/rom-fw-linux-validation.json
reports/rom-fw-linux-validation.txt
reports/rom-oracle-check-validation.json
reports/runtime-hypervisor-validation.json
reports/runtime-threads-validation.json
reports/software-control-parity-validation.json
reports/supplied-fault-integration-validation.json
reports/thread-state-validation.json
reports/timeout-config-validation.json
reports/timeout-registry-runtime-integration-validation.json
reports/timer-alarm-context-validation.json
reports/timer-alarm-validation.json
reports/timer-init-validation.json
reports/timer-interrupt-validation.json
reports/timer-os-event-integration-validation.json
reports/timer-state-load-validation.json
reports/timer-timeout-record-validation.json
reports/timer-timeout-runtime-validation.json
reports/timer-timeout-vgx-validation.json
reports/transport-validation.json
reports/uvm-slice1-validation.json
reports/uvm-slice2-validation.json
reports/vm-adapter-iommu-validation.json
reports/vm-adapter-validation.json
reports/vm-rust-object-validation.json

reports/channel-invalidate-rea:
_nv006171rm.rea.json
_nv006246rm.rea.json
_nv028339rm.rea.json
index.json
rea-close-binary.json
rea-evidence-bundle.json
rea-open-binary.json
rea-reset.json
rea-server-identity.json
rea-stderr.log
{"passed": true, "checks": {"no_unresolved_private_or_Rust_runtime_symbols": true, "no_unsupported_GOT_relocations": true, "no_SIMD_x87_registers": true, "no_Rust_unwind_sections": true, "bounded_fixed_function_stack": true, "no_dynamic_RSP_subtraction": true, "no_RSP_redzone_reference": true, "endbr64_at_data_relocation_targets": true, "protocol_exports_present": true, "distinct_diagnostic_module_name": true, "no_PCI_aliases": true}, "largest_stack": 1000, "functions_without_endbr": 1792, "data_relocations_to_code": 11028, "data_relocation_targets_without_endbr": 11028, "data_relocations_pointing_inside_a_function": 10772}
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
| **Unbounded Dynamic RM & UVM Kernel Storage** (`tools/cuda_rm_dynamic_scale_stress.c`) | 3,200 simultaneous 2 MiB VRAM allocations (6.4 GiB), 72 contexts, 3,456 streams, 13,824 events | **0 diffs** (`0xf6b741e847e6f028`), `0` slab leaks, `clean_unload: true` |
| **S3/S4 PM, RTD3, SIGKILL & Xid 31 Soak (1, 4 & 8 GPUs)** (`tools/cuda_soak_fault_lifecycle_test.c`) | Full `dev_pm_ops` suspend/resume/RTD3 + 1/4/8-GPU multi-process soak + mid-kernel `SIGKILL` + Xid 31 fault recovery + 3× `insmod`/`rmmod` reload cycles | **0 diffs** (`gpu_count: 8`, `sigkill_recovered: true`, `xid31_recovered: true`, `digest: 0xbb65933d`), `clean_unload: true` |
| **RM Control Table** (`src/nvidia/src/rmapi/`) | **`2,096 / 2,096` (100.0%)** 580.178.04 controls registered & multi-state Unicorn binary-oracle verified (`6,288` multi-state cases, `0` diffs) | **119/119** `mock_gv100_diff.py` PASS + **19/19** `oracle_gsp_620.py` PASS |
| **GV100 First-Open Engine Coverage** (`reports/first-open-coverage.json`) | Faithful `pre_init` → `init` → `load` pass callbacks | **184 / 192 (95.8%)** connected & verified |

---

## Head-to-Head Performance Benchmark (GV100 Tesla V100-SXM2-32GB)

Measured on the exact same physical Tesla V100-SXM2-32GB (`0000:b3:00.0`) inside identical disposable VFIO VMs using [tools/perf_bench.py](../tools/perf_bench.py):

| Benchmark | Proprietary `580.178.04` (`877.5 MHz` HBM2) | `nvdriver` P0 (`877.5 MHz` HBM2) | **`nvdriver` Default** (`1425 MHz` GPC + `1380 MHz` XBAR + `1410 MHz` SYS + **`1107 MHz` HBM2**) | `nvdriver` Default vs. Proprietary |
|---|---:|---:|---:|---:|
| **PyTorch STREAM Triad** (768 MiB) | `821.85 GB/s` | `831.78 GB/s` | **`1,040.75 GB/s`** | **+26.6% (>1 TB/s!)** |
| **HBM2 D2D Copy** (512 MiB) | `819.01 GB/s` | `817.51 GB/s` | **`1,018.28 GB/s`** | **+24.3% (>1 TB/s!)** |
| **FP16 Tensor Core GEMM** (8192³) | `97.69 TFLOPS` | `103.39 TFLOPS` | **`106.82 TFLOPS`** | **+9.3% faster** |
| **Memory-Bound LayerNorm + GELU** | `2.612 ms` | `2.636 ms` | **`2.130 ms`** | **1.23× faster (-18.5%)** |
| **`llama.cpp` Prompt Eval (`pp512`)** | `31,067 tok/s` | `32,886 tok/s` | **`35,162 tok/s`** | **+13.2% faster** |
| **Transformer Layer Fwd + Bwd** | `13.245 ms` | `14.174 ms` | **`12.789 ms`** | **+3.6% faster** |
| **FP32 GEMM** (8192³) | `14.45 TFLOPS` | `13.91 TFLOPS` | **`14.30 TFLOPS`** | **99.0% parity** |
| **PCIe Pinned H2D / D2H** (256 MiB) | `12.39 / 13.16 GB/s` | `12.37 / 13.16 GB/s` | **`12.36 / 13.16 GB/s`** | **100% parity** |
| **`llama.cpp` Token Gen (`tg128`, 135M)** | `516.84 tok/s` | `461.38 tok/s` | **`498.70 tok/s`** | **96.5% parity** *(+BAR1 WC `196b9e5`: eager `7.07 µs`, graph `80.20 µs`)* |
| **2-GPU NVLink 2.0 NV2 P2P** (64 MiB) | `47.80 / 48.14 GB/s` | — | **`40.05 GB/s` unidir / `79.40 GB/s` bidir** | **+10.5% unidir / +10.0% bidir (`03a3e5d`, `INITPLL=0x20` + MINION eq + MIF credits)** |

---
   305	 * @param[in]      pKernelGsp       KernelGsp object pointer
   306	 * @param[in]      pParams          Parameters for loading and executing an HS binary
   307	 *
   308	 * @return NV_OK if the HS binary has been loaded and executed successfully
   309	 */
   310	NV_STATUS
   311	kgspLoadAndExecuteHsBinary_GA102
   312	(
   313	    OBJGPU    *pGpu,
   314	    KernelGsp *pKernelGsp,
   315	    GspLoadExecHsBinaryParams *pParams
   316	)
   317	{
   318	    NvU32               dmaCmd = 0;
   319	    NvU32               memOff = 0;
   320	    NvU32               data = 0;
   321	    NV_STATUS           status;
   322	    KernelFalcon        *pKernelFlcn = staticCast(pKernelGsp, KernelFalcon);
   323	
   324	    // Wait for the GSP processor suspend to complete.
   325	    status = kgspWaitForProcessorSuspend_HAL(pGpu, pKernelGsp);
   326	    if (status != NV_OK)
   327	    {
   328	        NvU32 mailbox0 = kflcnRegRead_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_MAILBOX0);
   329	        NV_PRINTF(LEVEL_ERROR, "Timeout waiting for falcon to suspend. mailbox0: 0x%x\n", mailbox0);
   330	        return status;
   331	    }
   332	
   333	    // Perform core reset.
   334	    NV_ASSERT_OK_OR_RETURN(kflcnReset_HAL(pGpu, pKernelFlcn));
   335	
   336	    kflcnDisableCtxReq_HAL(pGpu, pKernelFlcn);
   337	
   338	    // Program Transcfg to fetch the DMA data
   339	    data = GPU_REG_RD32(pGpu, pKernelFlcn->fbifBase + NV_PFALCON_FBIF_TRANSCFG(0 /* ctxDma */));
   340	    data = FLD_SET_DRF(_PFALCON, _FBIF_TRANSCFG, _TARGET, _LOCAL_FB, data);
   341	    data = FLD_SET_DRF(_PFALCON, _FBIF_TRANSCFG, _MEM_TYPE, _PHYSICAL, data);
   342	    data = FLD_SET_DRF(_PFALCON, _FBIF_TRANSCFG, _ENGINE_ID_FLAG, _BAR2_FN0, data);
   343	    GPU_REG_WR32(pGpu, pKernelFlcn->fbifBase + NV_PFALCON_FBIF_TRANSCFG(0 /* ctxDma */), data);
   344	
   345	    // Prepare DMA command
   346	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _WRITE, _FALSE, dmaCmd);
   347	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _SIZE, _256B, dmaCmd);
   348	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _CTXDMA, 0, dmaCmd);
   349	
   350	    // Prepare DMA command for IMEM
   351	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _IMEM, _TRUE, dmaCmd);
   352	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _SEC, 0x1, dmaCmd);
   353	
   354	    // Perform DMA for IMEM
   355	    NV_ASSERT_OK_OR_RETURN(
   356	        s_dmaTransfer_GA102(pGpu, pKernelFlcn,
   357	                            pParams->ucodeImemPA,    // dest
   358	                            pParams->ucodeImemVA,    // memOff
   359	                            pParams->imemPhysAddr,   // srcPhysAddr
   360	                            pParams->ucodeImemSize,  // sizeInBytes
   361	                            dmaCmd));
   362	
   363	    // Prepare DMA command for DMEM
   364	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _IMEM, _FALSE, dmaCmd);
   365	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _SEC, 0x0, dmaCmd);
   366	
   367	    if (pParams->ucodeDmemVA != FLCN_DMEM_VA_INVALID)
   368	    {
   369	        dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _SET_DMTAG, _TRUE, dmaCmd);
   370	        memOff = pParams->ucodeDmemVA;
   371	    }
   372	
   373	    NV_ASSERT_OK_OR_RETURN(
   374	        s_dmaTransfer_GA102(pGpu, pKernelFlcn,
   375	                            pParams->ucodeDmemPA,    // dest
   376	                            memOff,                  // memOff
   377	                            pParams->dmemPhysAddr,   // srcPhysAddr
   378	                            pParams->ucodeDmemSize,  // sizeInBytes
   379	                            dmaCmd));
   380	
   381	    // Program BootRom registers for PKC signature validation.
   382	    _kgspSetupPkcParams(pGpu, pKernelFlcn, pParams->hsSigDmemAddr,
   383	                        pParams->engineIdMask, pParams->ucodeId);
   384	
   385	    //
   386	    // Write FLCN_ERR_BINARY_NOT_STARTED in falcon mailbox register
   387	    // For binaries like ACR, which reads MAILBOX0 register to propagate error code, 0 is considered as success
   388	    // If binary fails to start, ACR thinks it has succeeded even it is not. Writing NOT_STARTED help to identify
   389	    // such cases.
   390	    kflcnRegWrite_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_MAILBOX0, FLCN_ERR_BINARY_NOT_STARTED);
   391	
   392	    // Set BOOTVEC to start of secure code.
   393	    kflcnRegWrite_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_BOOTVEC, pParams->ucodeImemVA);
   394	
   395	    // Start CPU now
   396	    kflcnStartCpu_HAL(pGpu, pKernelFlcn);
   397	
   398	    NV_ASSERT_OK_OR_RETURN(kflcnWaitForHalt_HAL(pGpu, pKernelFlcn, GPU_TIMEOUT_DEFAULT, 0));
   399	
   400	    // Resume RISC-V
   401	    return kgspExecuteCoreResume_HAL(pGpu, pKernelGsp);
   402	}
36:/// `rpcRecvPoll` timeout on silicon: `defaultus + defaultus / 2` with the Linux graphics
398:    // default) of wall time; without a host clock every iteration spends one poll.
553:        // goes on, so a GSP that depends on it ends in the INIT_DONE timeout with evidence.
561:        f if is_fatal_event(f) => {
622:    // send once fatal (RESET_REQUIRED), stock result mapping, first matching reply wins.
715:pub const fn is_fatal_event(function: u32) -> bool {
723:    pub fatal: bool,
726:/// `_issueRpcAndWait`: refuse when fatal (`_kgspRpcSanityCheck` → `RESET_REQUIRED`), send
728:/// (fatal events end the wait), bounded final drain, stock result mapping. On success the
743:    if st.fatal {
773:    if st.fatal {
842:/// `rpcRecvPoll(function, sequence)`: the shared wait of the synchronous RPCs (fatal events
882:                if is_fatal_event(rpc.function) {
883:                    st.fatal = true;
13:  or stop GPU jobs there without the user's explicit yes; skip `validate_all.sh`'s `live` step.
24:- **BUMPED `nvdriver`'S TURING–BLACKWELL–RUBIN GSP-RM PATH TO NVIDIA `620.70.06` (`nvidia_rs.ko` SHA-256 `eb330d03fd3e77f5d681986cde00c6c5520f50ab0e11d7381aabb7e43f708d6f`): `19/19` 620.70.06 C-HEADER PARITY ORACLE + `30/30 validate_all.sh` (`863` TESTS) + `119/119 mock_gv100_diff.py` (`0` DIFFS) + `76/76` UVM + `1/1` MODESET + `10/10` KERNEL ABI (`largest_stack: 1000`)!**
32:- **PORTED 5 IMPROVEMENTS FROM `open-gpu-kernel-modules` FORK (`620.70.06`) INTO `nvdriver` & VERIFIED ON `nvidia_rs.ko` (`2ea47187ba1ab37c05a88d4918ffe2ddea61fbe80c4338d34b0f336734f4672e`): `30/30 validate_all.sh` (`862` TESTS) + `119/119 mock_gv100_diff.py` (`0` DIFFS) + `76/76` UVM + `1/1` MODESET + `10/10` KERNEL ABI (`largest_stack: 1000`) + LIVE V100 VFIO CUDA PARITY SUITE v19 (`passed: true, clean_unload: true`)!**
41:- **END-TO-END LIVE KERNEL RUNTIME WIRING (GSP-RM, MAXWELL/PASCAL, DISPLAY/KMS, MIG, PMU) + LONG-TAIL ENTERPRISE/LEGACY SUBSYSTEMS COMPLETE & VERIFIED ON FINAL UNIFIED `nvidia_rs.ko` (`35c25b0e19754ccb0a3073929c004777a49af896ade2ce7b5bf9e5d74051f46e`): `119 / 119` UNICORN + E2E ORACLES (`0` DIFFS) + `30/30 validate_all.sh` (`860` TESTS) + `76/76` UVM + `1/1` MODESET + `10/10` KERNEL ABI (`largest_stack: 1000`) + 5/5 PARALLEL LIVE V100 VFIO ZERO-REGRESSION VMs PASS (`clean_unload: true`)!**
55:    - Offline & Conformance: **`30/30` `tools/validate_all.sh` PASS** (`860` tests passed, `0` failed), **`119/119` `tools/mock_gv100_diff.py` PASS**, **`76/76` UVM CRCs PASS**, **`1/1` Modeset CRC PASS (`0xfb08ecf0`)**, **`10/10` `check_kernel_module.py` PASS** (`largest_stack: 1000`, `0` GOT, `0` SIMD, `0` `memcpy`/`memset`/`memmove`).
60:- **100% BINARY-LEVEL REA PARITY PORT ACROSS ALL REMAINING SUBSYSTEMS COMPLETE & VERIFIED ON FINAL UNIFIED `nvidia_rs.ko` (`7cd10c422f33034dbad8746aa5b5ed01fd6ca6229e99d3d6ddfbee5c5359cd7a`): `82 / 82` UNICORN BINARY ORACLES (`0` DIFFS) + `6,288` MULTI-STATE RM CONTROL CASES (`2,096 / 2,096`) + `30/30 validate_all.sh` (`845` TESTS) + `76/76` UVM + `1/1` MODESET + `10/10` KERNEL ABI (`largest_stack: 984`) + 5/5 PARALLEL LIVE V100 VFIO REGRESSION VMs PASS (`clean_unload: true`)!**
77:    - Offline & Conformance: **`30/30` `tools/validate_all.sh` PASS** (`845` tests passed, `0` failed), **`82/82` `tools/mock_gv100_diff.py` PASS**, **`76/76` UVM CRCs PASS**, **`1/1` Modeset CRC PASS**, **`10/10` `check_kernel_module.py` PASS** (`largest_stack: 984`, `0` GOT, `0` SIMD, `0` `memcpy`/`memset`/`memmove`).
82:- **ALL 7 UNBLOCKED PARITY PILLARS + ARTIFICIAL-RESTRICTION AUDIT & UNLOCKS VERIFIED ON FINAL UNIFIED `nvidia_rs.ko` (`4484fe7fc58cbf592b5a4e439abfcace722e1e848bb59a90e2bb5ed4ae99ef80`): `2,096 / 2,096` (100.0%, `3,212` UNICORN CASES, `0` DIFFS) RM CONTROLS + 8-GPU (256 GiB VRAM) UNMODIFIED PYTORCH/CUDNN/NCCL/DDP & `llama.cpp` (0 DIFFS) + LIVE GV100 NVDEC/NVENC H.264 BITSTREAM PARITY (0 DIFFS) + UNBOUNDED DYNAMIC `Slab` RM STORAGE + FULL S3/S4/RTD3 PM + 3× RELOAD CYCLES + RESIZABLE BAR1 UNLOCK + `48/48 mock_gv100_diff.py` + `30/30 validate_all.sh`!**
101:    - **`30/30` `tools/validate_all.sh` PASS** (`828` tests passed, `0` failed), **`48/48` `tools/mock_gv100_diff.py` PASS** (`2,096/2,096` RM controls), **`76/76` `tools/check_uvm_symbol_conformance.py` PASS**, **`1/1` `tools/check_modeset_symbol_conformance.py` PASS**, **`10/10` `tools/check_kernel_module.py` PASS** (`largest_stack: 1000`, `0` GOT, `0` SIMD, `0` `memcpy`/`memset`/`memmove`).
105:- **ALL 7 GOAL CRITERIA ACHIEVED & VERIFIED ON FINAL UNIFIED `nvidia_rs.ko` (`f31ec7d2...`): `2,096 / 2,096` (100.0%) RM CONTROLS (`1,116` UNICORN CASES) + REAL `nvcc` 4-GPU LLAMA LLM ENGINE (0 DIFFS ON BUILT-IN & STOCK `nvidia-uvm.ko`) + DYNAMIC `KernelVec<T>` STORAGE + LIVE STOCK `nvidia-modeset.ko` & `nvidia-drm.ko` + LIVE `libnvcuvid`/`libnvidia-encode` NVDEC/NVENC + LIVE TURING–BLACKWELL GSP-RM LOADER + `30/30 validate_all.sh` + 4/4 PARALLEL LIVE VFIO VMs PASS (`clean_unload: true`)!**
113:    - Offline & Conformance: **`30/30` `tools/validate_all.sh` PASS** (`828` tests passed, `0` failed; `target/vm-module/nv_rs_edu_test.ko` SHA-256 `f90e1b2b914fca8a3830c123cd8b8a526f826cbccf9bc6b616685af91fe1c3b8`), **`44/44` `tools/mock_gv100_diff.py` PASS**, **`76/76` `tools/check_uvm_symbol_conformance.py` PASS**, **`1/1` `tools/check_modeset_symbol_conformance.py` PASS**, **`10/10` `tools/check_kernel_module.py` PASS** (`largest_stack: 1000`, `0` GOT, `0` SIMD), **`184/192` (`95.8%`) `tools/first_open_coverage.py --check` PASS**.
116:- **ALL 5 BITWISE-PARITY PILLARS UNIFIED & VERIFIED: 470/2096 RM CONTROLS (266/266 UNICORN CASES) + STOCK `nvidia-uvm.ko` FULL PARITY SUITE v19 (77/77, 0 DIFFS) & 4-GPU DDP (0 DIFFS) + HARDWARE GV100 PCIe P2P MAILBOX (`PEER_MEMORY`, 0 CYCLIC TIMEOUTS) + 44/44 `mock_gv100_diff.py` (24/24 UNICORN ORACLES) + `direct_bringup` RETIRED INTO FAITHFUL FIRST-OPEN (`30/30 validate_all.sh`)!**
128:  - **Unified Validation Gate:** **`30 / 30` `tools/validate_all.sh` PASS** (`822` tests passed, `0` failed; `kernel-open/nvidia_rs.ko` SHA-256 `dd171eb585a2141b2f696eea6166b325cd49778c0fb34481e22868f85e66405f`, `target/vm-module/nv_rs_edu_test.ko` SHA-256 `2418b0b648e7c82cb5742806dc4e1014b3f26d358b86902439fed80300c0eba0`), **`76 / 76` `check_uvm_symbol_conformance.py` PASS**, **`184 / 192` (`95.8%`) `first_open_coverage.py --check` PASS**.
147:- **30/30 `tools/validate_all.sh` PASS + 35/35 `tools/mock_gv100_diff.py` (15/15 UNICORN ORACLES 0-DIFF) + 76/76 STOCK `nvidia-uvm.ko` CRC CONFORMANCE + HARDWARE MMU FAULT & GR RESET RC RECOVERY + 167/192 (87.0%) FIRST-OPEN COVERAGE + ALL 8 V100s IN ONE VM!**
156:  - **Validation Gate (`tools/validate_all.sh`):** **30/30 PASS** (`814` tests passed, `0` failed; `kernel-open/nvidia_rs.ko` SHA-256 `7fbce9d5ae1e8c94c220466667e81c004ce9d48cb9358f27a3fa8115db85e1e3`, `target/vm-module/nv_rs_edu_test.ko` SHA-256 `07adf1b9c55e6584733b1186a2316e82cc3cad7436db8162986374821f353da9`).
238:- **Validation:** 30/30 `tools/validate_all.sh` PASS prior to reboot-needed hang (`779 passed, 0 failed`), plus subsequent zero-GPU-touch additions verified via `cargo fmt`/`clippy`/`test` (**`797 passed, 0 failed`**), `make modules` (SHA-256 `42d800aeef156144457cfe422a559d16a0d687ae515319fdbf13f504d080cfe1`), `audit-codegen`/`check_native_codegen.py` (0 GOT, 0 SIMD, max stack 856 B; module max stack 1000 B <= 1024 B), QEMU `guest` + `guest_iommu` (`intel_iommu=on iommu.strict=1`) + `result_gate` PASS, `tools/mock_gv100_diff.py` (**0 diffs across all 26 checks**: MMU V1 6/6 vs `gm107/dev_mmu.h`, MMU V2 7/7 vs `gp100/dev_mmu.h`, MMU V3 10/10 vs `gh100/dev_mmu.h`, `uvm_interface_abi_c_parity` 18/18 structs, `nv_uvm_export_symbol_parity` **76/76 `EXPORT_SYMBOL(nvUvmInterface*)`**, `uvm_fault_and_access_counter_c_parity` 26/26 fields vs `clc369.h` & `clc365.h`, `uvm_pushbuffer_and_ce_method_c_parity` 7/7 vs `cla06fsubch.h`/`clb06f.h`/`clc3b5.h`/`clc46f.h`, `uvm_ioctl_abi_c_parity` **45/45 ioctls** vs `uvm_ioctl.h` & `uvm_linux_ioctl.h`, `nv_rm_status_and_ioctl_c_parity` **40/40 symbols** [29 `NV_STATUS` + 11 `NV_ESC_*`] vs `nvstatus.h` & `nv-ioctl-numbers.h`, `nv_rm_ioctl_struct_abi_c_parity` **11/11 `nv_ioctl_*` structs** vs `nv-ioctl.h`, `nv_modeset_and_gpu_info_c_parity` **8/8 fields + 5/5 FFI exports** vs `nv-gpu-info.h` & `nv-modeset-interface.h`, `gsp_firmware_family_c_parity` **11/11 Turing–Blackwell chip families** vs `nv-firmware.h`, `nv_hypervisor_and_chardev_c_parity` **12/12 symbols** vs `nv-hypervisor.h` & `nv-chardev-numbers.h`, `nv_limits_and_mig_c_parity` **7/7 limits/MIG constants** vs `nvlimits.h` & `nv_mig_types.h`, `nv_numa_and_uuid_c_parity` **7/7 NUMA/UUID symbols** vs `nv-ioctl-numa.h` & `nvCpuUuid.h`, `rm_implemented_controls_vs_580_table` **160/160** vs 580.178.04 `control_table.rs`, `rm_controls_unicorn_oracle` **65/65 real x86_64 Unicorn RM control executions** (covering both `0x0080xxxx` Device and `0x2080xxxx` Subdevice handlers, including `_nv058425rm` utilization domain mapping & 100% clamp and stateful `_nv058629rm`/`_nv057761rm` RC clean error history), `chip_arch_and_gpfifo_unicorn_oracle` **10 Maxwell–Blackwell `_nv030823rm` BootId decodes + 14 `_nv000100rm` GPFIFO class checks in Unicorn**, `gr_class_and_gsp_rpc_unicorn_oracle` **28 Maxwell–Blackwell `_nv041172rm` GR class checks + 3 `_nv054965rm` GSP-RM 32-byte RPC headers in Unicorn**, `gsp_queue_bar0_unicorn_oracle` **9 `_nv041429rm` + `_nv034199rm` GSP BAR0 doorbell checks in Unicorn**, `gsp_wpr_meta_gh100_unicorn_oracle` **256/256 bytes of `_nv041391rm` GH100/Blackwell `GspFwWprMeta` in Unicorn**, `gsp_wpr_meta_tu102_unicorn_oracle` **256/256 bytes of `_nv041392rm` TU102/Ampere/Ada top-down `GspFwWprMeta` in Unicorn**, `multi_arch_class_and_gpfifo_c_parity` **18/18 Maxwell–Blackwell GPFIFO & CE classes**, `b3_trace_tlb_invalidate`, `gr_global_cb_vs_b3_trace`, `pgraph_sw_methods`), `tools/check_gpu_engine_live_binary.py` (`live_callbacks: 146`), `tools/first_open_coverage.py --check` (`connected: 146 / 192` — **76.0%**, `verified-blocked: 5`, `part: 6`, `none: 35`, `ranked_missing_bodies: 37`):
288:- **The working tree validates (30/30) and passed a Level 7 hardware regression** on `0000:b3:00.0`
350:On 2026-11-23 `tools/validate_all.sh` failed five steps because two agents had been interrupted
561:- `tools/validate_all.sh`: the full list (fmt, clippy, workspace tests, 18 host fixture scripts,
604:  `check_uvm_*_binary.py`), `validate_all.sh`, `post_reboot.sh`, `run_hardware_first_open.py`,

exec
/bin/bash -lc 's=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c; nl -ba "$s" | sed -n '"'1550,1625p;1806,1917p;2700,2765p;2798,2851p;6111,6140p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1550	
  1551	        case NV_VGPU_MSG_EVENT_MIG_CI_CONFIG_UPDATE:
  1552	            nvStatus = _kgspRpcMigCiConfigUpdate(pGpu, pRpc);
  1553	            break;
  1554	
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
  1596	            nvStatus = _kgspRpcLoadAndExecuteHsBinary(pGpu, pRpc);
  1597	            break;
  1598	
  1599	        case NV_VGPU_MSG_EVENT_GSP_INIT_DONE:   // Handled by _kgspRpcRecvPoll.
  1600	        default:
  1601	            //
  1602	            // Log, but otherwise ignore unexpected events.
  1603	            //
  1604	            // We will get here if the previous RPC timed out.  The response
  1605	            // eventually comes in as an unexpected event.  The error handling
  1606	            // for the timeout should have already happened.
  1607	            //
  1608	            NV_PRINTF(LEVEL_ERROR, "Unexpected RPC event from GPU%d: 0x%x (%s), sequence: %u\n",
  1609	                      gpuGetInstance(pGpu), event, _getRpcName(event), pMsgHdr->sequence);
  1610	            break;
  1611	    }
  1612	
  1613	    if (nvStatus != NV_OK)
  1614	    {
  1615	        //
  1616	        // Failing to properly handle a specific event does not mean we should stop
  1617	        // processing events/RPCs, so print the error and soldier on.
  1618	        //
  1619	        NV_PRINTF(LEVEL_ERROR,
  1620	                  "Failed to process received event 0x%x (%s) from GPU%d: status=0x%x\n",
  1621	                  event, _getRpcName(event), gpuGetInstance(pGpu), nvStatus);
  1622	    }
  1623	
  1624	done:
  1625	    _kgspCompleteRpcHistoryEntry(pRpc->rpcEventHistory, pRpc->rpcEventHistoryCurrent);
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
  1859	 * @return
  1860	 *   NV_OK                              if one or more events are handled and there are none left.
  1861	 *   NV_WARN_MORE_PROCESSING_REQUIRED   if an expectedFunc event is found: it is unhandled and in the staging area.
  1862	 *                                        (Zero or more preceding events were successfully handled.)
  1863	 *   (Another status)                   if event reading or processing fails.
  1864	 */
  1865	static NV_STATUS
  1866	_kgspRpcDrainEvents
  1867	(
  1868	    OBJGPU    *pGpu,
  1869	    KernelGsp *pKernelGsp,
  1870	    NvU32      expectedFunc,
  1871	    NvU32      expectedSequence,
  1872	    KernelGspRpcEventHandlerContext rpcHandlerContext
  1873	)
  1874	{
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
  2737	    if (bSlowGspRpc)
  2738	    {
  2739	        NvU32 timeoutResult;
  2740	
  2741	        // On slow Apollo emulators, GSP-RM init could take more than an hour
  2742	        NV_ASSERT(portSafeMulU32(GSP_SCALE_TIMEOUT_EMU_SIM, 1500000, &timeoutResult));
  2743	        timeoutUs = timeoutResult;
  2744	    }
  2745	    else
  2746	    {
  2747	        NvU32 defaultus = pGpu->timeoutData.defaultus;
  2748	
  2749	        if (IS_VGPU_GSP_PLUGIN_OFFLOAD_ENABLED(pGpu))
  2750	        {
  2751	            // Ensure at least 3.1s for vGPU-GSP before adding leeway (Bug 3928607)
  2752	            timeoutUs = NV_MAX(3100 * 1000, defaultus) + (defaultus / 2);
  2753	        }
  2754	        else
  2755	        {
  2756	            //
  2757	            // We should only ever timeout this when GSP is in really bad state, so if it just
  2758	            // happens to timeout on default timeout it should be OK for us to give it a little
  2759	            // more time - make this timeout 1.5 of the default to allow some leeway.
  2760	            //
  2761	            timeoutUs = defaultus + defaultus / 2;
  2762	        }
  2763	    }
  2764	    
  2765	#if RMCFG_FEATURE_GSPRM_BULLSEYE || defined(GSPRM_BULLSEYE_ENABLE)
  2798	        //
  2799	        // Check for GPU timeout, save that information, and then verify if the RPC is completed.
  2800	        // Otherwise if the CPU thread goes to sleep immediately after the RPC check, it may result in hitting a timeout.
  2801	        //
  2802	        timeoutStatus = gpuCheckTimeout(pGpu, &timeout);
  2803	
  2804	        rpcStatus = _kgspRpcDrainEvents(pGpu, pKernelGsp, expectedFunc, expectedSequence, rpcHandlerContext);
  2805	
  2806	        switch (rpcStatus) {
  2807	            case NV_WARN_MORE_PROCESSING_REQUIRED:
  2808	                // The synchronous RPC response we were waiting for is here
  2809	                _kgspCompleteRpcHistoryEntry(pRpc->rpcHistory, pRpc->rpcHistoryCurrent);
  2810	                if (!bSlowGspRpc)
  2811	                {
  2812	                    _kgspCheckSlowRpc(pGpu, pRpc);
  2813	                }
  2814	                rpcStatus = NV_OK;
  2815	                goto done;
  2816	            case NV_OK:
  2817	                // Check timeout and continue outer loop.
  2818	                break;
  2819	            default:
  2820	                goto done;
  2821	        }
  2822	
  2823	        rpcStatus = _kgspRpcSanityCheck(pGpu, pKernelGsp, pRpc);
  2824	        if (rpcStatus != NV_OK)
  2825	        {
  2826	            if (!pRpc->bQuietPrints)
  2827	            {
  2828	                _kgspLogRpcSanityCheckFailure(pGpu, pRpc, rpcStatus, expectedFunc, expectedSequence);
  2829	                pRpc->bQuietPrints = NV_TRUE;
  2830	            }
  2831	            goto done;
  2832	        }
  2833	
  2834	        // 
  2835	        // Today, we will soldier on if GSP times out. This can cause future issues if the action
  2836	        // requested never actually occurs.
  2837	        // 
  2838	        if (timeoutStatus == NV_ERR_TIMEOUT)
  2839	        {
  2840	            NvU32 errorNum;
  2841	            NvBool bIsFatalTimeout;
  2842	            NvBool isGspRmHeartbeatTimedOut;
  2843	            NvBool isLibosHeartbeatTimedOut;
  2844	
  2845	            rpcStatus = timeoutStatus;
  2846	
  2847	            _kgspRpcIncrementTimeoutCountAndRateLimitPrints(pGpu, pRpc);
  2848	
  2849	            if(_kgspCheckGspFatalHwError(pGpu, pKernelGsp))
  2850	            {
  2851					// We don't have to classify timeouts since we know for sure it is a fatal HW error.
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
  6121	
  6122	    // Set D3Hot info let Kernel-RM reports it to KMD
  6123	    RPC_PARAMS(init_done, _v17_00);
  6124	    NV_PRINTF(LEVEL_INFO, "GSP-RM reports bIsD3Hot = 0x%08x\n", rpc_params->bIsD3Hot);
  6125	
  6126	    if (IS_GPU_GC6_STATE_EXITING(pGpu))
  6127	    {
  6128	        // Kernel-RM reports this info in _gpuGc6ExitStateLoad
  6129	        pGpu->bIsRTD3Gc6D3HotTransition = rpc_params->bIsD3Hot;
  6130	    }
  6131	    else
  6132	    {
  6133	        // Kernel-RM reports this info in RmSetPowerStateEx
  6134	        pGpu->bIsRTD3GcoffD3HotTransition = rpc_params->bIsD3Hot;
  6135	    }
  6136	
  6137	    return NV_OK;
  6138	}
  6139	
  6140	#if LIBOS_LOG_DECODE_ENABLE

exec
/bin/bash -lc 's=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; nl -ba "$s/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_falcon_ga102.c" | sed -n '"'306,414p'; grep -nE 'tmrSetCurrentTime|tmrSetCurrentTime_' \""'$s/generated/g_timer_nvoc.c"; grep -Rnl '"'tmrSetCurrentTime_.*(' \""'$s/src/kernel/gpu/timer"; grep -nE '"'LockdownReleasedOrFmcError|FmcCheckForError' \""'$s/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c"; grep -Rn '"'kgspWaitForGfwBootOk_GH100' \""'$s/src/kernel/gpu/gsp"' in /mnt/6tb/nvdriver
 succeeded in 0ms:
   306	 * @param[in]      pParams          Parameters for loading and executing an HS binary
   307	 *
   308	 * @return NV_OK if the HS binary has been loaded and executed successfully
   309	 */
   310	NV_STATUS
   311	kgspLoadAndExecuteHsBinary_GA102
   312	(
   313	    OBJGPU    *pGpu,
   314	    KernelGsp *pKernelGsp,
   315	    GspLoadExecHsBinaryParams *pParams
   316	)
   317	{
   318	    NvU32               dmaCmd = 0;
   319	    NvU32               memOff = 0;
   320	    NvU32               data = 0;
   321	    NV_STATUS           status;
   322	    KernelFalcon        *pKernelFlcn = staticCast(pKernelGsp, KernelFalcon);
   323	
   324	    // Wait for the GSP processor suspend to complete.
   325	    status = kgspWaitForProcessorSuspend_HAL(pGpu, pKernelGsp);
   326	    if (status != NV_OK)
   327	    {
   328	        NvU32 mailbox0 = kflcnRegRead_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_MAILBOX0);
   329	        NV_PRINTF(LEVEL_ERROR, "Timeout waiting for falcon to suspend. mailbox0: 0x%x\n", mailbox0);
   330	        return status;
   331	    }
   332	
   333	    // Perform core reset.
   334	    NV_ASSERT_OK_OR_RETURN(kflcnReset_HAL(pGpu, pKernelFlcn));
   335	
   336	    kflcnDisableCtxReq_HAL(pGpu, pKernelFlcn);
   337	
   338	    // Program Transcfg to fetch the DMA data
   339	    data = GPU_REG_RD32(pGpu, pKernelFlcn->fbifBase + NV_PFALCON_FBIF_TRANSCFG(0 /* ctxDma */));
   340	    data = FLD_SET_DRF(_PFALCON, _FBIF_TRANSCFG, _TARGET, _LOCAL_FB, data);
   341	    data = FLD_SET_DRF(_PFALCON, _FBIF_TRANSCFG, _MEM_TYPE, _PHYSICAL, data);
   342	    data = FLD_SET_DRF(_PFALCON, _FBIF_TRANSCFG, _ENGINE_ID_FLAG, _BAR2_FN0, data);
   343	    GPU_REG_WR32(pGpu, pKernelFlcn->fbifBase + NV_PFALCON_FBIF_TRANSCFG(0 /* ctxDma */), data);
   344	
   345	    // Prepare DMA command
   346	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _WRITE, _FALSE, dmaCmd);
   347	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _SIZE, _256B, dmaCmd);
   348	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _CTXDMA, 0, dmaCmd);
   349	
   350	    // Prepare DMA command for IMEM
   351	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _IMEM, _TRUE, dmaCmd);
   352	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _SEC, 0x1, dmaCmd);
   353	
   354	    // Perform DMA for IMEM
   355	    NV_ASSERT_OK_OR_RETURN(
   356	        s_dmaTransfer_GA102(pGpu, pKernelFlcn,
   357	                            pParams->ucodeImemPA,    // dest
   358	                            pParams->ucodeImemVA,    // memOff
   359	                            pParams->imemPhysAddr,   // srcPhysAddr
   360	                            pParams->ucodeImemSize,  // sizeInBytes
   361	                            dmaCmd));
   362	
   363	    // Prepare DMA command for DMEM
   364	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _IMEM, _FALSE, dmaCmd);
   365	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _SEC, 0x0, dmaCmd);
   366	
   367	    if (pParams->ucodeDmemVA != FLCN_DMEM_VA_INVALID)
   368	    {
   369	        dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _SET_DMTAG, _TRUE, dmaCmd);
   370	        memOff = pParams->ucodeDmemVA;
   371	    }
   372	
   373	    NV_ASSERT_OK_OR_RETURN(
   374	        s_dmaTransfer_GA102(pGpu, pKernelFlcn,
   375	                            pParams->ucodeDmemPA,    // dest
   376	                            memOff,                  // memOff
   377	                            pParams->dmemPhysAddr,   // srcPhysAddr
   378	                            pParams->ucodeDmemSize,  // sizeInBytes
   379	                            dmaCmd));
   380	
   381	    // Program BootRom registers for PKC signature validation.
   382	    _kgspSetupPkcParams(pGpu, pKernelFlcn, pParams->hsSigDmemAddr,
   383	                        pParams->engineIdMask, pParams->ucodeId);
   384	
   385	    //
   386	    // Write FLCN_ERR_BINARY_NOT_STARTED in falcon mailbox register
   387	    // For binaries like ACR, which reads MAILBOX0 register to propagate error code, 0 is considered as success
   388	    // If binary fails to start, ACR thinks it has succeeded even it is not. Writing NOT_STARTED help to identify
   389	    // such cases.
   390	    kflcnRegWrite_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_MAILBOX0, FLCN_ERR_BINARY_NOT_STARTED);
   391	
   392	    // Set BOOTVEC to start of secure code.
   393	    kflcnRegWrite_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_BOOTVEC, pParams->ucodeImemVA);
   394	
   395	    // Start CPU now
   396	    kflcnStartCpu_HAL(pGpu, pKernelFlcn);
   397	
   398	    NV_ASSERT_OK_OR_RETURN(kflcnWaitForHalt_HAL(pGpu, pKernelFlcn, GPU_TIMEOUT_DEFAULT, 0));
   399	
   400	    // Resume RISC-V
   401	    return kgspExecuteCoreResume_HAL(pGpu, pKernelGsp);
   402	}
grep: /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_timer_nvoc.c: No such file or directory
499:_kgspLockdownReleasedOrFmcError
840:NvBool kgspFmcCheckForErrorCode_GH100
1050:    status = gpuTimeoutCondWait(pGpu, _kgspLockdownReleasedOrFmcError, pKernelGsp, NULL);
1068:    else if (kgspFmcCheckForErrorCode_HAL(pGpu, pKernelGsp) == NV_TRUE)
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:247:kgspWaitForGfwBootOk_GH100

exec
/bin/bash -lc "ls tools/blackwell; ls reports | grep -E 'validation-all|validate-all|validate_all|offline-validation'; head -20 HANDOFF.md | cut -c1-240; nl -ba tools/blackwell/vfio_gb202_plan.py | grep -Ei 'iommu|noiommu|reset|timeout|audit|30/30' | head -90; cat target/vm-gb202/module.sha256; command -v cpio; ls target | grep -Ei 'valid|black|gb202'; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2220,2314p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
build.sh
build_gb202_initramfs.sh
compare.py
decode_r595_notes.py
gpu_busy.c
h2d_sweep.c
hymt3_bench.py
link_watch.sh
llm_driver_bench.c
llm_kernels.cu
rerun_after_iommu_pt.sh
vfio_gb202_plan.py
# Rust NVIDIA driver reconstruction: handoff

Written 2026-11-23 UTC for an agent taking over; updated **2026-11-24 07:00 UTC** below. The previous handoff, with the full dated history
of every step, is preserved unchanged as `reports/HANDOFF-history-through-2026-11-20.md`. This
file is the current entry point; go to the history file for detail on any item.

## 0. Latest status

### 2026-12-02 — RTX PRO 6000 Blackwell workstation (`darask-N7-Z690`, not geodd03)

- This checkout now also runs on a desktop whose **only** GPU is an RTX PRO 6000
  Blackwell (GB202) driving the display on stock **595.99.02**. Do not `insmod`, rebind,
  or stop GPU jobs there without the user's explicit yes; skip `validate_all.sh`'s `live` step.
- Goal: faster LLM inference. Environment, the Blackwell gaps (no 595 GSP ABI, no FSP
  COT boot path, no GH100/GB GSP reset), the new `tools/blackwell/llm_driver_bench`,
  and the phased plan: `reports/blackwell-rtxpro6000-phase0.md`.
- Host now boots with `iommu=pt` (two operator reboots done 2026-12-02/03). PCIe once
  trained only Gen1 on one boot (root-port target 2.5 GT/s); check the link under load
  after every boot. Current state, R595 GSP work, Codex review rounds and next steps:
  `reports/blackwell-rtxpro6000-resume.md`.
    13	verified function-level reset.
    28	# The whole IOMMU group as recorded on this workstation: GPU + its HDA function.
    55	    grp = dev / "iommu_group/devices"
    57	    checks["iommu_group"] = members
    69	        problems.append(f"IOMMU group is not exactly {EXPECTED_GROUP}: {members}")
   144	            report = json.loads(rd(ROOT / "target/vm-gb202/audit-report.json") or "{}")
   147	        checks["archive"]["audited_module"] = report.get("module_sha256")
   148	        # The audit must have passed for the very module inside the archive.
   150	            problems.append("no passing tools/check_kernel_module.py audit of the archived module")
   164	    checks["host_iommu_pt"] = "iommu=pt" in (rd(Path("/proc/cmdline")) or "")
   173	    fns = pf["checks"]["iommu_group"]
   181	        "# 1. Hand the whole IOMMU group to vfio-pci (both functions):",
   186	        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
8fb4246c3c35980219c8fe65130a777ba3b3e3a22062384edfd3c536615d7f81
/usr/bin/cpio
blackwell
validate-logs
vm-gb202
  2220	#[inline(never)]
  2221	fn prepare_r595_dma(
  2222	    ws: &mut GspWorkspace,
  2223	    dma: &mut LinuxDma,
  2224	    fw_family: GspFirmwareChipFamily,
  2225	    layout: &SharedQueueLayout,
  2226	) -> Result<(), i32> {
  2227	    let v = LibosVersion::for_family(fw_family).ok_or(-95)?;
  2228	    ws.r595_wpr = Some(DmaBuffer::allocate(dma, GSP_WPR_META_DMA_BYTES)?);
  2229	    if layout.total_bytes() != (R595_QUEUE_PAGES as u64) * 0x1000 {
  2230	        return Err(-22);
  2231	    }
  2232	    // Contiguous first; under DMA32 pressure fall back to single pages, as stock does.
  2233	    match DmaBuffer::allocate(dma, layout.total_bytes()) {
  2234	        Ok(b) => ws.r595_queue = Some(b),
  2235	        Err(_) => {
  2236	            for i in 0..R595_QUEUE_PAGES {
  2237	                ws.r595_queue_pages[i] = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2238	            }
  2239	        }
  2240	    }
  2241	    ws.r595_libos = Some(DmaBuffer::allocate(dma, LIBOS_INIT_ARGS_BYTES as u64)?);
  2242	    ws.r595_rmargs = Some(DmaBuffer::allocate(
  2243	        dma,
  2244	        nv_rs_core::gpu::gsp_boot_args::RMARGS_BYTES,
  2245	    )?);
  2246	    ws.r595_addrs.logs = [0; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
  2247	    for (i, r) in log_regions(v).enumerate() {
  2248	        // Owned by the workspace before anything can fail, so `release_r595` finds it.
  2249	        ws.r595_logs[i] = Some(DmaBuffer::allocate(dma, r.size)?);
  2250	        let Some(b) = ws.r595_logs[i].as_ref() else {
  2251	            return Err(-12);
  2252	        };
  2253	        // `_setupLogBufferBaremetal`: word 1 holds the buffer's own bus address.
  2254	        let mut head = [0u8; 16];
  2255	        head[8..16].copy_from_slice(&b.mapping.address.to_le_bytes());
  2256	        unsafe { dma.write_backing(&b.backing, 0, &head) }.map_err(|e| e.0)?;
  2257	        ws.r595_addrs.logs[i] = b.mapping.address;
  2258	    }
  2259	    // `kgspAllocRmStateMonitorBuffer`: one 4 KiB page, described in RMARGS. Stock only
  2260	    // logs an allocation failure and boots with (0, 0) in RMARGS; so does this.
  2261	    ws.r595_state_monitor = DmaBuffer::allocate(dma, 0x1000).ok();
  2262	    ws.r595_addrs.state_monitor = ws
  2263	        .r595_state_monitor
  2264	        .as_ref()
  2265	        .map_or(0, |b| b.mapping.address);
  2266	    let (Some(libos), Some(rmargs)) = (ws.r595_libos.as_ref(), ws.r595_rmargs.as_ref()) else {
  2267	        return Err(-12);
  2268	    };
  2269	    let queue = ws.r595_queue.as_ref();
  2270	    let page0 = match queue {
  2271	        Some(q) => q.mapping.address,
  2272	        None => ws.r595_queue_pages[0].as_ref().ok_or(-12)?.mapping.address,
  2273	    };
  2274	    ws.r595_addrs.queue_block = page0;
  2275	    ws.r595_addrs.libos_args = libos.mapping.address;
  2276	    ws.r595_addrs.rmargs = rmargs.mapping.address;
  2277	    {
  2278	        let pages = &ws.r595_queue_pages;
  2279	        let page_pa = |i: u64| match queue {
  2280	            Some(q) => q.mapping.address + i * 0x1000,
  2281	            None => pages
  2282	                .get(i as usize)
  2283	                .and_then(|p| p.as_ref())
  2284	                .map_or(0, |p| p.mapping.address),
  2285	        };
  2286	        let mut mem = DmaQueueMem {
  2287	            dma,
  2288	            buf: queue,
  2289	            pages,
  2290	            len: layout.total_bytes() as usize,
  2291	        };
  2292	        nv_rs_core::gpu::gsp_boot_r595::prepare_r595_boot_memory_paged(
  2293	            fw_family,
  2294	            layout,
  2295	            &ws.r595_addrs,
  2296	            0,
  2297	            &mut mem,
  2298	            &mut ws.r595_libos_page,
  2299	            &mut ws.r595_rmargs_page,
  2300	            &mut ws.r595_q,
  2301	            &page_pa,
  2302	        )
  2303	        .map_err(status_errno)?;
  2304	        mem.fence();
  2305	    }
  2306	    unsafe {
  2307	        dma.write_backing(&libos.backing, 0, &ws.r595_libos_page)
  2308	            .map_err(|e| e.0)?;
  2309	        dma.write_backing(&rmargs.backing, 0, &ws.r595_rmargs_page)
  2310	            .map_err(|e| e.0)?;
  2311	    }
  2312	    Ok(())
  2313	}
  2314	

exec
/bin/bash -lc "grep -nE 'flush|read_shared_word|read_backing|write_shared_word|mutex_lock|dma_rmb' kernel-open/nvidia/dma_adapter.c; grep -nE 'locked|register_io|lock_register' kernel-open/nvidia/{gpu_owner,pci_adapter}.c | head -80; grep -nE 'pKernelGsp->bFatalError|_kgspRpcSanityCheck|_kgspRpcGspEventPmuHalted|_kgspRpcGspForcedDriverShutdown' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c" in /mnt/6tb/nvdriver
 succeeded in 0ms:
92:    mutex_lock(&ctx->lock);
105:    mutex_lock(&ctx->lock);
124:    mutex_lock(&ctx->lock);
169:    mutex_lock(&ctx->lock);
201:    mutex_lock(&ctx->lock);
218:    mutex_lock(&ctx->lock); s = lookup(ctx, b);
224:    if (for_device) dma_wmb(); else dma_rmb();
238:    mutex_lock(&ctx->lock); s = lookup(ctx, b);
251:    mutex_lock(&ctx->lock); s = lookup(ctx, b);
264:    mutex_lock(&ctx->lock); s = lookup(ctx, b);
270:        dma_rmb();
282:    mutex_lock(&ctx->lock); s = lookup(ctx, b);
304:    mutex_lock(&ctx->lock);
321:int nv_rs_dma_flush_sysmem(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b)
325:    mutex_lock(&ctx->lock); s = lookup(ctx, b);
kernel-open/nvidia/gpu_owner.c:77:    pr_info("nvidia_rs: GV100 HBM2 clock unlocked: %u.%u MHz -> %u.%u MHz (NDIV %u -> %u, locked in %u us)\n",
186:static void _kgspRpcGspEventPmuHalted(OBJGPU *);
196:static void _kgspRpcGspForcedDriverShutdown(OBJGPU *);
290:_kgspRpcSanityCheck(OBJGPU *pGpu, KernelGsp *pKernelGsp, OBJRPC *pRpc)
292:    if (pKernelGsp->bFatalError)
420:    NV_CHECK_OK_OR_RETURN(LEVEL_SILENT, _kgspRpcSanityCheck(pGpu, pKernelGsp, pRpc));
1572:            _kgspRpcGspEventPmuHalted(pGpu);
1588:            _kgspRpcGspForcedDriverShutdown(pGpu);
1678:_kgspRpcGspEventPmuHalted(OBJGPU *pGpu)
1687:    pKernelGsp->bFatalError = NV_TRUE;
1729:_kgspRpcGspForcedDriverShutdown(OBJGPU *pGpu)
1741:    pKernelGsp->bFatalError = NV_TRUE;
2614:    pKernelGsp->bFatalError = NV_TRUE;
2823:        rpcStatus = _kgspRpcSanityCheck(pGpu, pKernelGsp, pRpc);

exec
/bin/bash -lc "s=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; grep -Rnl 'tmrSetCurrentTime_' \""'$s/src" | head -15; grep -Rn '"'kgspHealthCheck_.*(' \""'$s/src/kernel/gpu/gsp" | head; nl -ba "$s/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c" | sed -n '"'495,538p;835,856p'; ls -lt target/validate-logs | head -55; nl -ba reports/blackwell-rtxpro6000-resume.md | grep -Ei 'attempt 2|30/30|8fb424|gate|validation' | tail -35; ls -l --time-style=long-iso target/vm-gb202/*sha*; nl -ba AGENTS.md | grep -n '30/30'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gpu_suspend.c
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/timer/arch/volta/timer_gv100.c
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/timer/arch/hopper/timer_gh100.c
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/timer/arch/blackwell/timer_gb10b.c
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/timer/arch/maxwell/timer_gm107.c
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:1080:        (void)kgspHealthCheck_HAL(pGpu, pKernelGsp);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1885:    if (!kgspHealthCheck_HAL(pGpu, pKernelGsp))
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5055:        (void)kgspHealthCheck_HAL(pGpu, pKernelGsp);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:382:        if (!kgspHealthCheck_HAL(pGpu, pKernelGsp))
   495	/*!
   496	 * Determine if PRIV lockdown is released or the FMC has encountered an error.
   497	 */
   498	static NvBool
   499	_kgspLockdownReleasedOrFmcError
   500	(
   501	    OBJGPU  *pGpu,
   502	    void    *pVoid
   503	)
   504	{
   505	    KernelGsp *pKernelGsp = reinterpretCast(pVoid, KernelGsp *);
   506	    KernelFalcon *pKernelFalcon = staticCast(pKernelGsp, KernelFalcon);
   507	    NvU32 hwcfg2, mailbox0;
   508	
   509	    //
   510	    // If lockdown has not been released, check NV_PGSP_FALCON_MAILBOX0, where the GSP-FMC
   511	    // (namely ACR) logs error codes during boot. GSP-FMC reported errors are always fatal,
   512	    // so there's no reason to continue polling for lockdown release. This register can be
   513	    // accessed when GSP PRIV is locked down, but not when the GSP PRIV target mask is locked
   514	    // to FSP - so this shouldn't be called until the latter has been lifted.
   515	    //
   516	    // Generally, this mailbox check could fail if the PRIV target mask is *never* locked to FSP,
   517	    // e.g., this isn't a Chain-of-Trust (COT) boot, because we'd be able to read the original
   518	    // boot args addresses stuffed in the mailboxes (before the GSP-FMC has read and cleared
   519	    // them during bootstrap, while the PRIV target mask is typically locked in COT). To avoid
   520	    // premature failure in this case, if NV_PGSP_FALCON_MAILBOX0 is non-zero, check whether the
   521	    // boot args address is still in the mailboxes, and continue to wait, if so.
   522	    //
   523	    mailbox0 = kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX0);
   524	    if (mailbox0 != 0)
   525	    {
   526	        //
   527	        // Collision of a real error code with the boot args address should never happen:
   528	        // - the boot args phys address is page-allocated, so at least 4K-aligned, if not more
   529	        // - the GSP-FMC error codes stashed in NV_PGSP_FALCON_MAILBOX0 are effectively 8-bit
   530	        //   and value 0 means "no error"
   531	        //
   532	        NvU64 physAddr = memdescGetPhysAddr(pKernelGsp->pGspFmcArgumentsDescriptor, AT_GPU, 0);
   533	        if ((NvU64_LO32(physAddr) == mailbox0) &&
   534	            (NvU64_HI32(physAddr) == kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX1)))
   535	            return NV_FALSE;
   536	    }
   537	
   538	    hwcfg2 = kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_HWCFG2);
   835	)
   836	{
   837	    GPU_REG_WR32(pGpu, NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR, 0);
   838	}
   839	
   840	NvBool kgspFmcCheckForErrorCode_GH100
   841	(
   842	    OBJGPU *pGpu,
   843	    KernelGsp *pKernelGsp
   844	)
   845	{
   846	    NvU32 errorCode = GPU_REG_RD32(pGpu, NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR);
   847	    if (errorCode == 0)
   848	    {
   849	        return NV_FALSE;
   850	    }
   851	    return NV_TRUE;
   852	}
   853	
   854	
   855	void kgspFmcReportErrorCode_GH100
   856	(
total 488
-rw-rw-r-- 1 darask darask    322 Dec  4 11:33 test_native_compute.log
-rw-rw-r-- 1 darask darask     98 Dec  4 11:33 result_gate.log
-rw-rw-r-- 1 darask darask   3133 Dec  4 11:33 guest_iommu.log
-rw-rw-r-- 1 darask darask   3042 Dec  4 11:32 guest.log
-rw-rw-r-- 1 darask darask     13 Dec  4 11:32 initramfs.log
-rw-rw-r-- 1 darask darask 270383 Dec  4 11:32 guest_build.log
-rw-rw-r-- 1 darask darask    572 Dec  4 11:32 native_codegen.log
-rw-rw-r-- 1 darask darask   5723 Dec  4 11:32 audit.log
-rw-rw-r-- 1 darask darask   1612 Dec  4 11:32 modules.log
-rw-rw-r-- 1 darask darask   1335 Dec  4 11:32 test_lsf_image_owner.log
-rw-rw-r-- 1 darask darask    928 Dec  4 11:32 test_gpu_firmware_owner.log
-rw-rw-r-- 1 darask darask    189 Dec  4 11:31 test_wpr_shadow_owner.log
-rw-rw-r-- 1 darask darask    495 Dec  4 11:31 test_thread_state_bridge.log
-rw-rw-r-- 1 darask darask   1304 Dec  4 11:31 test_system_memory_bridge.log
-rw-rw-r-- 1 darask darask   1155 Dec  4 11:31 test_rom_capture_bridge.log
-rw-rw-r-- 1 darask darask    832 Dec  4 11:31 test_registry_bridge.log
-rw-rw-r-- 1 darask darask    254 Dec  4 11:31 test_pci_bridge.log
-rw-rw-r-- 1 darask darask    731 Dec  4 11:31 test_gpu_registry.log
-rw-rw-r-- 1 darask darask   2650 Dec  4 11:31 test_gpu_arch_codegen.log
-rw-rw-r-- 1 darask darask    115 Dec  4 11:31 test_file_cleanup.log
-rw-rw-r-- 1 darask darask    480 Dec  4 11:31 test_clock_store.log
-rw-rw-r-- 1 darask darask   5728 Dec  4 11:31 test_dma_bridge.log
-rw-rw-r-- 1 darask darask    628 Dec  4 11:30 test_pf_software.log
-rw-rw-r-- 1 darask darask    806 Dec  4 11:30 test_timeout_runtime.log
-rw-rw-r-- 1 darask darask    775 Dec  4 11:30 test_software_manager.log
-rw-rw-r-- 1 darask darask    961 Dec  4 11:30 test_device_software.log
-rw-rw-r-- 1 darask darask 107758 Dec  4 11:30 test.log
-rw-rw-r-- 1 darask darask     72 Dec  4 11:30 clippy.log
-rw-rw-r-- 1 darask darask      0 Dec  4 11:30 fmt.log
     3	## Status 2026-12-04 — VM validation unblocked
     6	  kernel). Guest boots with `kho=off`; `guest`, `guest_iommu`, `result_gate` pass. Gate 28/29
     8	- GB202 preflight: only the gate-enabled build is missing, by design. The hardware attempt
    17	  READY apart from the gate; then build with `R595_GB20X_FSP_BOOT_ENABLED = true` only for
    28	- Gate (no `live`): 24/29 pass. Remaining 5 need the operator: target/vm/vmlinuz (root-only
    34	## Status 2026-12-03 ~19:00 local — R595 GB202 boot path wired (gate off)
   100	    `_getMsgQueueParams`). Offline gate: fmt, clippy, 950/950 tests, `make modules`
   115	    caught (failing, not hanging). Gate: 959/959 tests, `make modules` 10/10, stack 1000.
   116	  - Done 2026-12-03: **R595 boot protocol in core, kernel gated off** (offline only):
   128	      gate builds (8 log buffers, state-monitor page, `Option`s initialised via raw
-rw-rw-r-- 1 darask darask 65 2026-12-04 11:30 target/vm-gb202/firmware.sha256
-rw-rw-r-- 1 darask darask 65 2026-12-04 11:30 target/vm-gb202/module.sha256
46:    46	   - Always pass 30/30 `tools/validate_all.sh` (including `check_kernel_module.py`: 0 GOT relocations, 0 `memcpy`/`memset`/`memmove`, stack <= 1,024 bytes, no SIMD) on a quiet tree before any hardware run.

exec
/bin/bash -lc "set -o pipefail; gzip -dc target/vm-gb202/initramfs.cpio.gz | cpio -i --to-stdout nvidia_rs.ko 2>/dev/null | sha256sum; python3 -B tools/blackwell/decode_r595_notes.py reports/blackwell-gb202-r595-attempt-1-serial.log; cat tools/blackwell/build_gb202_initramfs.sh | head -85; grep -nEi 'memcpy|memset|gate|module_sha' target/vm-gb202/audit-report.json | cut -c1-200 | head" in /mnt/6tb/nvdriver
 succeeded in 80ms:
8fb4246c3c35980219c8fe65130a777ba3b3e3a22062384edfd3c536615d7f81  -
stages: [1, 2]
unload result / teardown verdict notes (0x47530005): 0xdead0001
fw family: 0x00000009
fw size/err: 0x0457f7f0
#!/bin/sh
# Builds the disposable-guest initramfs for ONE R595 GSP boot attempt on GB202
# (tools/blackwell/vfio_gb202_plan.py). Offline: touches no GPU, binds nothing.
#
#   build_gb202_initramfs.sh <gate-enabled nvidia_rs.ko> [bringup level 1..8]
#
# The guest loads the module for the single 10de:2bb1 function it sees, opens its node
# exactly once, prints every 4753xxxx bring-up note and one verdict line, and powers off:
#   GB202_R595_ATTEMPT_PASS   only for note 47530001 00000003 (INIT_DONE, unload, HALTED)
#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
KO=${1:?usage: $0 <gate-enabled nvidia_rs.ko> [level]}
LEVEL=${2:-1}
case "$LEVEL" in [1-8]) ;; *) echo "ERROR: level must be 1..8" >&2; exit 1 ;; esac
OUT="$ROOT/target/vm-gb202"
FS="$OUT/root"
FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
KREL=$(uname -r)
[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
    exit 1
fi
rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
cp /usr/bin/busybox "$FS/bin/busybox"
cp "$KO" "$FS/nvidia_rs.ko"
cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
cat > "$FS/init" <<INIT
#!/bin/busybox sh
/bin/busybox --install -s /bin
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs devtmpfs /dev
echo GB202_R595_ATTEMPT_START level=$LEVEL
verdict=FAIL
bdf=""
for d in /sys/bus/pci/devices/*; do
    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
done
if [ -z "\$bdf" ]; then
    echo GB202_R595_NO_GPU
elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
    node=/dev/nvidia-rs-\$bdf
    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
    if [ -c \$node ]; then
        # The single first-open; its result is reported, never retried.
        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
        dmesg | grep "bringup note 4753" || true
        # PASS needs a clean open AND the exact stage-3 note for this BDF.
        # Literal match (-F): the BDF's dots are not wildcards.
        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
            verdict=PASS
        fi
    else
        echo GB202_R595_NO_NODE
        dmesg | grep "bringup note 4753" || true
    fi
else
    echo GB202_R595_INSMOD_FAIL
fi
echo GB202_R595_ATTEMPT_\$verdict
sync
poweroff -f
INIT
chmod +x "$FS/init"
(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
gzip -t "$OUT/initramfs.cpio.gz.tmp"
mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
echo "${GATE:-0}" > "$OUT/gate"
echo "$LEVEL" > "$OUT/level"
# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
# Keep the auditor's full report: it records `module_sha256` of the audited object. The
# tracked copy in reports/ is restored afterwards (the gate owns that file).
17:  "ibt_gate_enforced": false,
25:  "module_sha256": "8fb4246c3c35980219c8fe65130a777ba3b3e3a22062384edfd3c536615d7f81",
133:    "                 U memcpy",
134:    "                 U memset",

codex
I verified that the module inside the initramfs has SHA-256 prefix `8fb4246c`. The traced boot wait records an ordinary `INIT_DONE` timeout, but the earlier secure-boot timeout bypasses that instrumentation. I’m checking the stock event handlers and the DMA release condition before the verdict.
exec
/bin/bash -lc "s=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; grep -nE 'GspSystemInfo|[sS]ysTimerOffsetNs|notifyOpSharedSurfacePhysAddr|bIsPrimary|bIsPassthru' \""'$s/src/kernel/gpu/gsp/kernel_gsp.c" | tail -50; grep -nE '"'GetCurrentTime|SetCurrentTime|time' \""'$s/src/kernel/gpu/timer/arch/hopper/timer_gh100.c" | head -45; grep -RnE '"'PTIMER.*(TIME|OFFSET)|set_current_time' src/nvidia/src/gpu/timer | head -50; grep -nE 'rpcGspSetSystemInfo|rpcSetRegistry_v17_00' \""'$s/src/kernel/vgpu/rpc.c"; nl -ba reports/blackwell-gb202-r595-attempt-1-analysis.md | sed -n '"'69,82p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
2297:        currentTimeNs += pTmr->sysTimerOffsetNs;
2305:    heartbeatWithOffsetMs = (NvU32)(heartbeat + (pTmr->sysTimerOffsetNs / 1000000));
3341:    libosLogUpdateTimerDelta(&pKernelGsp->logDecodeVgpuPartition[gfid - 1], pTmr->sysTimerOffsetNs);
4398:    GspSystemInfo *rpcInfo = portMemAllocPaged(sizeof(GspSystemInfo));
4403:    portMemSet(rpcInfo, 0, sizeof(GspSystemInfo));
4460:        rpcInfo->notifyOpSharedSurfacePhysAddr = memdescGetPhysAddr(pKernelGsp->pNotifyOpSurfMemDesc, AT_GPU, 0);
4464:        rpcInfo->notifyOpSharedSurfacePhysAddr = 0ULL;
4496:    rpcInfo->bIsPassthru              = pGpu->bIsPassthru;
4509:    rpcInfo->sysTimerOffsetNs = pTmr->sysTimerOffsetNs;
4511:    rpcInfo->bIsPrimary = pGpu->getProperty(pGpu, PDB_PROP_GPU_PRIMARY_DEVICE);
4954:    libosLogUpdateTimerDelta(&pKernelGsp->logDecode, pTmr->sysTimerOffsetNs);
31:#include "gpu/timer/objtmr.h"
34:#include "published/hopper/gh100/dev_timer.h"
42: * @brief Sets the GPU time to the current wall-clock time.
49:NV_STATUS tmrSetCurrentTime_GH100
70:    // Get the current secure timer value to calculate the offset to apply
88:        // We can only safely program the timer offset if FSP includes the fix
97:    // PTIMER (the system timer) may need to be manually adjusted by the offset
98:    // everywhere it is supposed to match the host timestamp (for cases where
112:    NvU32              time,
119:    GPU_VREG_WR32_EX(pGpu, NV_VIRTUAL_FUNCTION_PRIV_TIMER(tmrId), time, pThreadState);
156:            // On previous chips we would attempt to reinitialize the timer at this point
157:            // On Hopper+ RM only handles setting the initial value of the timer at boot
158:            // and is not allowed to reinitialize the timer afterwards
10769:NV_STATUS rpcGspSetSystemInfo_v17_00
10814:NV_STATUS rpcSetRegistry_v17_00
    69	
    70	- Both functions (01:00.0 and 01:00.1) are bound to `vfio-pci` (`driver_override=vfio-pci`), the guest is gone, and the GPU is in D3hot.
    71	- `reset_method` is `flr bus`.
    72	- GSP may have been left running or crashed: HALTED was never seen. The guest's DMA memory went away with the guest, and the host VFIO type1 mappings were torn down when QEMU exited.
    73	- Per the plan, the GPU must not go back to the stock driver before a verified reset.
    74	
    75	## Next step 1: safe return of the GPU (operator, root)
    76	
    77	1. Keep the desktop stopped and nothing on `/dev/nvidia*`.
    78	2. Verified function reset while still on vfio-pci:
    79	
    80	   ```sh
    81	   echo 1 | sudo tee /sys/bus/pci/devices/0000:01:00.0/reset
    82	   ```

exec
/bin/bash -lc "cat target/validate-logs/test_native_compute.log; cat target/validate-logs/result_gate.log; grep -nE 'live|SKIP|29|30|native_compute' tools/validate_all.sh | tail -60; grep -nE 'timeout|WaitFor|cond_resched' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c | head -65; nl -ba kernel-open/nvidia/dma_adapter.c | sed -n '235,346p'; grep -nE 'release|reap|R595_PARKED' src/nvidia/kernel/gsp_bringup.rs | tail -22; grep -nE 'dma_users|pci_clear_master|\\.remove|shutdown' kernel-open/nvidia/{pci_adapter,rmapi_node,gpu_owner}.c | tail -52" in /mnt/6tb/nvdriver
 succeeded in 0ms:

running 3 tests
test pushbuffer_targets_pcas_signaling_instead_of_legacy_delta_method ... ok
test validates_page_namespaces_and_does_not_truncate_addresses ... ok
test payload_matches_independent_vendor_header_packing ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

.
----------------------------------------------------------------------
Ran 1 test in 0.015s

OK
12:for t in device_software software_manager timeout_runtime pf_software dma_bridge clock_store file_cleanup gpu_arch_codegen gpu_registry native_compute pci_bridge registry_bridge rom_capture_bridge system_memory_bridge thread_state_bridge wpr_shadow_owner; do step test_$t sh tools/test_$t.sh; done
22:step live sudo -n python3 tools/run_live_control.py
327:    RMTIMEOUT  timeout;
328:    NvU32      timeoutUs = 4000000;
329:    NvU32      timeoutFlags = GPU_TIMEOUT_FLAGS_DEFAULT;
336:        // Scaling timeoutUs by GSP_SCALE_TIMEOUT_EMU_SIM overflows 32 bits,
339:        timeoutUs = NV_U32_MAX;
343:        // status queue is longer than the thread state timeout, so bypass
344:        // the thread state so our longer timeout applies.
346:        timeoutFlags |= GPU_TIMEOUT_FLAGS_BYPASS_THREAD_STATE;
349:    gpuSetTimeout(pGpu, timeoutUs, &timeout, timeoutFlags);
351:    // Wait other end of the queue to run msgqInit.  Retry until the timeout.
365:            // If we've bypassed the thread state timeout check for slower
367:            // the next timeout check doesn't fail immediately.
369:            if (timeoutFlags & GPU_TIMEOUT_FLAGS_BYPASS_THREAD_STATE)
377:        nvStatus = gpuCheckTimeout(pGpu, &timeout);
468:    RMTIMEOUT  timeout;
535:        NvU32 timeoutFlags = 0;
538:            timeoutFlags |= GPU_TIMEOUT_FLAGS_BYPASS_JOURNAL_LOG;
540:        // Set a timeout of 1 sec
541:        gpuSetTimeout(pGpu, 1000000, &timeout, timeoutFlags);
552:            if (gpuCheckTimeout(pGpu, &timeout) != NV_OK)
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
   291	    mutex_unlock(&ctx->lock); return 0;
   292	}
   293	
   294	/* No implicit DMA ordering here: the owner must order valid/payload/GET using
   295	 * sync_cpu/sync_device at the protocol boundaries, not before header reads. */
   296	static int shared_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   297	                       const struct nv_rs_dma_mapping *mapping, u64 offset,
   298	                       u32 *value, bool write)
   299	{
   300	    struct nv_rs_dma_slot *s;
   301	    u64 end;
   302	    if (!ctx || !value || (offset & 3) || check_add_overflow(offset, 4ULL, &end))
   303	        return -EINVAL;
   304	    mutex_lock(&ctx->lock);
   305	    if (nv_rs_pci_is_removed(ctx->pci)) { mutex_unlock(&ctx->lock); return -ENODEV; }
   306	    s = lookup(ctx, b);
   307	    if (!s || !s->mapped || !mapping_matches(s, mapping) || end > s->bytes) {
   308	        mutex_unlock(&ctx->lock); return -EINVAL;
   309	    }
   310	    if (write) WRITE_ONCE(*(u32 *)((char *)s->cpu + offset), *value);
   311	    else *value = READ_ONCE(*(u32 *)((char *)s->cpu + offset));
   312	    mutex_unlock(&ctx->lock); return 0;
   313	}
   314	int nv_rs_dma_read_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   315	                        const struct nv_rs_dma_mapping *m, u64 offset, u32 *value)
   316	{ return shared_word(ctx, b, m, offset, value, false); }
   317	int nv_rs_dma_write_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   318	                         const struct nv_rs_dma_mapping *m, u64 offset, u32 value)
   319	{ return shared_word(ctx, b, m, offset, &value, true); }
   320	
   321	int nv_rs_dma_flush_sysmem(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b)
   322	{
   323	    struct nv_rs_dma_slot *s;
   324	    if (!ctx) return -EINVAL;
   325	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   326	    if (!s || !s->mapped) { mutex_unlock(&ctx->lock); return -EINVAL; }
   327	    /* Exact580 SYSTEM_MEMORY kbusFlushSingle path: full CPU fence, plus explicit
   328	     * cache clean on non-coherent ARM64 SBCs (e.g. RK3588). */
   329	    mb();
   330	#if defined(CONFIG_ARM64) && !defined(NV_RS_DMA_HOST_FIXTURE)
   331	    dma_sync_single_for_device(ctx->device, s->dma, (size_t)s->bytes, DMA_BIDIRECTIONAL);
   332	#endif
   333	    mutex_unlock(&ctx->lock); return 0;
   334	}
2196:        ok &= release_slot(slot, dma);
2202:/// or GSP confirmed halted). Any buffer that fails to release, or a DMA context that fails
2208:    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
2248:        // Owned by the workspace before anything can fail, so `release_r595` finds it.
2387:    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
2832:    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
3012:            wpr_dma.release(&mut dma);
3020:            cmdq_dma.release(&mut dma);
3021:            wpr_dma.release(&mut dma);
3031:        msgq_dma.release(&mut dma);
3032:        cmdq_dma.release(&mut dma);
3033:        wpr_dma.release(&mut dma);
3039:    // payload address, so the buffers can only be released after a confirmed reset.
3203:            // reached the register lease cannot have handed GSP anything, so it releases
3208:                    b.release(&mut dma);
3211:                    b.release(&mut dma);
3214:                    b.release(&mut dma);
3217:                    b.release(&mut dma);
3219:                release_radix3_data(&mut state.radix3_data, &mut dma);
3220:                msgq_dma.release(&mut dma);
3221:                cmdq_dma.release(&mut dma);
3222:                wpr_dma.release(&mut dma);
kernel-open/nvidia/pci_adapter.c:43:    unsigned int dma_users;
kernel-open/nvidia/pci_adapter.c:48:    pci_clear_master(p->pdev);
kernel-open/nvidia/pci_adapter.c:246:    else if (p->dma_users && bits != p->dma_bits) error = -EBUSY;
kernel-open/nvidia/pci_adapter.c:260:    else if (p->dma_users == UINT_MAX) error = -EOVERFLOW;
kernel-open/nvidia/pci_adapter.c:261:    else if (p->dma_users && p->dma_bits != bits) error = -EBUSY;
kernel-open/nvidia/pci_adapter.c:265:        if (!error) { p->dma_bits = bits; p->dma_users++; }
kernel-open/nvidia/pci_adapter.c:274:    if (!WARN_ON_ONCE(!p->dma_users)) p->dma_users--;
kernel-open/nvidia/pci_adapter.c:286:        else pci_clear_master(p->pdev);

exec
/bin/bash -lc 's=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; nl -ba "$s/src/kernel/gpu/gsp/kernel_gsp.c" | sed -n '"'288,314p;1378,1465p;1674,1758p'; grep -Rnl 'kflcnWaitForHaltRiscv_GA102' \""'$s/src"; nl -ba "$s/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c" | sed -n '"'240,266p'; grep -nEi 'FSP_MODE|GSP_FMC|mailbox|timer|phys' src/nvidia/src/gpu/gsp_boot_args.rs | head -70" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   288	
   289	static NV_STATUS
   290	_kgspRpcSanityCheck(OBJGPU *pGpu, KernelGsp *pKernelGsp, OBJRPC *pRpc)
   291	{
   292	    if (pKernelGsp->bFatalError)
   293	    {
   294	        NV_PRINTF(LEVEL_INFO, "GSP crashed, skipping RPC\n");
   295	        //
   296	        // In case of a fatal GSP error, if there was an outstanding RPC at the
   297	        // time, we should have already printed the error for that, so this is a
   298	        // new RPC call...from now on don't bother printing RPC errors anymore,
   299	        // as it can be too noisy and overrun logs.
   300	        //
   301	        pRpc->bQuietPrints = NV_TRUE;
   302	        return NV_ERR_RESET_REQUIRED;
   303	    }
   304	    if (API_GPU_IN_RESET_SANITY_CHECK(pGpu))
   305	    {
   306	        NV_PRINTF(LEVEL_INFO, "GPU in reset, skipping RPC\n");
   307	        //
   308	        // Skipping RPCs leads to numerous asserts and error messages.
   309	        //
   310	        pRpc->bQuietPrints = NV_TRUE;
   311	        return NV_ERR_GPU_IN_FULLCHIP_RESET;
   312	    }
   313	    if (!API_GPU_ATTACHED_SANITY_CHECK(pGpu) ||
   314	        pGpu->getProperty(pGpu, PDB_PROP_GPU_IS_LOST))
  1378	static
  1379	const char *_getRpcName
  1380	(
  1381	    NvU32 id
  1382	)
  1383	{
  1384	    static const char *rpcName[] =
  1385	        {
  1386	            #define X(UNIT, a, VAL) #a,
  1387	            #define E(a, VAL) #a,
  1388	            #undef _RPC_GLOBAL_ENUMS_H_
  1389	            #include "vgpu/rpc_global_enums.h"
  1390	            #undef X
  1391	            #undef E
  1392	        };
  1393	
  1394	    if (id < NV_VGPU_MSG_FUNCTION_NUM_FUNCTIONS)
  1395	    {
  1396	        return rpcName[id];
  1397	    }
  1398	    else if ((id > NV_VGPU_MSG_EVENT_FIRST_EVENT) && (id < NV_VGPU_MSG_EVENT_NUM_EVENTS))
  1399	    {
  1400	        NvU32 index = id - (NV_VGPU_MSG_EVENT_FIRST_EVENT - NV_VGPU_MSG_FUNCTION_NUM_FUNCTIONS) + 1;
  1401	        return rpcName[index];
  1402	    }
  1403	
  1404	    return "Unknown";
  1405	}
  1406	
  1407	/*!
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
  1459	        case NV_VGPU_MSG_EVENT_RC_TRIGGERED:
  1460	            nvStatus = _kgspRpcRCTriggered(pGpu, pRpc);
  1461	            break;
  1462	
  1463	        case NV_VGPU_MSG_EVENT_MMU_FAULT_QUEUED:
  1464	            nvStatus = _kgspRpcMMUFaultQueued(pGpu, pRpc);
  1465	            break;
  1674	    return status;
  1675	}
  1676	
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
  1699	)
  1700	{
  1701	    NV_STATUS status = NV_OK;
  1702	    OBJSYS *pSys = SYS_GET_INSTANCE();
  1703	    RPC_PARAMS(recovery_action, _v28_01);
  1704	
  1705	    switch (rpc_params->type)
  1706	    {
  1707	        case GPU_RECOVERY_EVENT_TYPE_REFRESH:
  1708	            gpuRefreshRecoveryAction(pGpu, NV_FALSE);
  1709	            break;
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
  1751	    NV_STATUS status = NV_OK;
  1752	    RPC_PARAMS(trigger_bugcheck, _v01_00);
  1753	    NV_PRINTF(LEVEL_ERROR,
  1754	              "Received signal from GSP to trigger bugcheck! BugCode=0x%x\n",
  1755	              rpc_params->bugCode);
  1756	
  1757	    osBugCheck(rpc_params->bugCode);
  1758	    return status;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/falcon/arch/ampere/kernel_falcon_ga102.c
   240	        return NV_FALSE;
   241	    }
   242	
   243	    return kgspIsWpr2Up_TU102(pGpu, pKernelGsp);
   244	}
   245	
   246	NV_STATUS
   247	kgspWaitForGfwBootOk_GH100
   248	(
   249	    OBJGPU *pGpu,
   250	    KernelGsp *pKernelGsp
   251	)
   252	{
   253	    KernelFsp *pKernelFsp = GPU_GET_KERNEL_FSP(pGpu);
   254	
   255	    if (pKernelFsp != NULL)
   256	    {
   257	        return kfspWaitForSecureBoot_HAL(pGpu, pKernelFsp);
   258	    }
   259	
   260	    return NV_OK;
   261	}
   262	
   263	/*!
   264	 * Populate WPR meta structure. On Hopper, this consists of determining the
   265	 * minimum sizes of various regions that Client RM provides as inputs.
   266	 * The actual offsets are determined by secure ACR ucode and patched
11://! Its bus address goes to GSP as `GSP_FMC_BOOT_PARAMS.gspRmParams.bootArgsOffset`
12://! (GH100+) or `NV_PGSP_FALCON_MAILBOX0/1` (TU10x–AD10x). Entries, in order: one

exec
/bin/bash -lc "nl -ba tools/validate_all.sh | cat; nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/vgpu/rpc.c | sed -n '10767,10887p'; grep -nE 'status|pci' src/nvidia/kernel/gsp_bringup.rs | grep -E '"'^28[89]|''^289'"'; grep -R -nE 'nvidia_rs.*shutdown|nv_rs_pci_dma_release|dma_users' kernel-open/nvidia/pci_adapter.c; grep -nE 'keep|FORCED|fatal|health' src/nvidia/src/gpu/gsp_boot_r595/tests.rs | tail -35" in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	#!/bin/bash
     2	# The handoff's full validation list. Prints one PASS/FAIL line per step; logs go
     3	# to target/validate-logs/. Exit status is nonzero if any step failed.
     4	cd "$(dirname "$0")/.." || exit 2
     5	export LC_ALL=C  # tools parse binutils/cargo output; localized messages break the regexes
     6	export PATH=$HOME/.cargo/bin:$HOME/.codex/packages/standalone/releases/0.169.0-x86_64-unknown-linux-musl/codex-path:$PATH
     7	LOGS=target/validate-logs; mkdir -p "$LOGS"; rc=0
     8	step() { n=$1; shift; if "$@" >"$LOGS/$n.log" 2>&1; then echo "PASS $n"; else echo "FAIL $n (see $LOGS/$n.log)"; rc=1; fi; }
     9	step fmt cargo fmt --all -- --check
    10	step clippy cargo clippy --workspace --all-targets -- -D warnings
    11	step test cargo test --workspace
    12	for t in device_software software_manager timeout_runtime pf_software dma_bridge clock_store file_cleanup gpu_arch_codegen gpu_registry native_compute pci_bridge registry_bridge rom_capture_bridge system_memory_bridge thread_state_bridge wpr_shadow_owner; do step test_$t sh tools/test_$t.sh; done
    13	for t in gpu_firmware_owner lsf_image_owner; do step test_$t bash tools/test_$t.sh; done
    14	step modules make modules
    15	step audit make -C src/nvidia audit-codegen
    16	step native_codegen python3 tools/check_native_codegen.py
    17	step guest_build sh tools/vm/build_guest_test.sh
    18	step initramfs sh tools/vm/build_initramfs.sh
    19	step guest python3 tools/vm/run_guest.py
    20	step guest_iommu python3 tools/vm/run_guest.py --iommu
    21	step result_gate python3 tests/vm/test_result_gate.py
    22	step live sudo -n python3 tools/run_live_control.py
    23	grep -h "test result" "$LOGS/test.log" | awk '{p+=$4; f+=$6} END{print "tests passed",p,"failed",f}'
    24	modinfo -F vermagic kernel-open/nvidia_rs.ko
    25	sha256sum kernel-open/nvidia_rs.ko target/vm-module/nv_rs_edu_test.ko
    26	exit $rc
 10767	 * This is an init RPC for GSP-RM early boot.
 10768	 */
 10769	NV_STATUS rpcGspSetSystemInfo_v17_00
 10770	(
 10771	    OBJGPU                *pGpu,
 10772	    OBJRPC                *pRpc
 10773	)
 10774	{
 10775	    NV_STATUS status = NV_ERR_NOT_SUPPORTED;
 10776	
 10777	    if (IS_GSP_CLIENT(pGpu))
 10778	    {
 10779	        KernelGsp *pKernelGsp = GPU_GET_KERNEL_GSP(pGpu);
 10780	        GspSystemInfo *rpcInfo = (GspSystemInfo *)&rpc_message->gsp_set_system_info_v17_00.data;
 10781	        const NvU32 messageLength = sizeof(rpc_message_header_v) + sizeof(*rpcInfo);
 10782	
 10783	        if (messageLength > pRpc->maxRpcSize)
 10784	        {
 10785	            NV_PRINTF(LEVEL_ERROR,
 10786	                      "GSP_SET_SYSTEM_INFO parameters size (0x%x) exceed message_buffer size (0x%x)\n",
 10787	                      messageLength, pRpc->maxRpcSize);
 10788	
 10789	            NV_ASSERT(0);
 10790	            return NV_ERR_INSUFFICIENT_RESOURCES;
 10791	        }
 10792	
 10793	        NV_ASSERT_OR_RETURN(pKernelGsp->pSystemInfo != NULL, NV_ERR_INVALID_STATE);
 10794	
 10795	        status = rpcWriteCommonHeader(pGpu, pRpc,
 10796	                                    NV_VGPU_MSG_FUNCTION_GSP_SET_SYSTEM_INFO,
 10797	                                    sizeof(GspSystemInfo));
 10798	        if (status != NV_OK)
 10799	            return status;
 10800	
 10801	        portMemCopy(rpcInfo, sizeof(*rpcInfo), pKernelGsp->pSystemInfo, sizeof(GspSystemInfo));
 10802	
 10803	        status = _issueRpcAsync(pGpu, pRpc);
 10804	    }
 10805	
 10806	    return status;
 10807	}
 10808	
 10809	/*
 10810	 * Transfers registry entries from CPU-RM to GSP-RM during init.
 10811	 *
 10812	 * This is an init RPC for GSP-RM early boot.
 10813	 */
 10814	NV_STATUS rpcSetRegistry_v17_00
 10815	(
 10816	    OBJGPU                *pGpu,
 10817	    OBJRPC                *pRpc
 10818	)
 10819	{
 10820	    NV_STATUS status = NV_ERR_NOT_SUPPORTED;
 10821	
 10822	    if (IS_GSP_CLIENT(pGpu))
 10823	    {
 10824	        KernelGsp *pKernelGsp = GPU_GET_KERNEL_GSP(pGpu);
 10825	        NvU32 regTableSize = pKernelGsp->regTableSize;
 10826	        NvU32 totalSize;
 10827	        NvU32 remainingMessageSize;
 10828	        PACKED_REGISTRY_TABLE *pRegTable;
 10829	        rpc_message_header_v *largeRpcBuffer = NULL;
 10830	
 10831	        NV_ASSERT_OR_RETURN(pKernelGsp->pRegTable != NULL, NV_ERR_INVALID_STATE);
 10832	
 10833	        status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_SET_REGISTRY, 0);
 10834	        if (status != NV_OK)
 10835	            return status;
 10836	
 10837	        remainingMessageSize = pRpc->maxRpcSize - sizeof(rpc_message_header_v);
 10838	
 10839	        //
 10840	        // SET_REGISTRY is async RPC. If registry table exceeds size of
 10841	        // message queue, we won't be able to send complete data and it's
 10842	        // time to evaluate alternate implementations. Some ways to resolve
 10843	        // this issue are use bigger queue, use sync RPC or allocate dedicated
 10844	        // memory for sharing regkey table with GSP-RM.
 10845	        //
 10846	        totalSize = sizeof(rpc_message_header_v) + regTableSize;
 10847	        NV_ASSERT(totalSize < pRpc->pMessageQueueInfo->commandQueueSize);
 10848	
 10849	        // Find out if we need to issue large RPC
 10850	        if (regTableSize > remainingMessageSize)
 10851	        {
 10852	            largeRpcBuffer = portMemAllocNonPaged(totalSize);
 10853	            if (largeRpcBuffer == NULL)
 10854	                return NV_ERR_NO_MEMORY;
 10855	
 10856	            portMemCopy(largeRpcBuffer, totalSize,
 10857	                        vgpu_rpc_message_header_v, sizeof(rpc_message_header_v));
 10858	
 10859	            pRegTable = (PACKED_REGISTRY_TABLE *)(&largeRpcBuffer->rpc_message_data);
 10860	        }
 10861	        else
 10862	        {
 10863	            pRegTable = (PACKED_REGISTRY_TABLE *)&rpc_message;
 10864	        }
 10865	
 10866	        portMemCopy(pRegTable, regTableSize, pKernelGsp->pRegTable, regTableSize);
 10867	
 10868	        if (largeRpcBuffer != NULL)
 10869	        {
 10870	            status = _issueRpcAsyncLarge(pGpu, pRpc, totalSize, largeRpcBuffer);
 10871	        }
 10872	        else
 10873	        {
 10874	            vgpu_rpc_message_header_v->length = totalSize;
 10875	            status = _issueRpcAsync(pGpu, pRpc);
 10876	        }
 10877	
 10878	        portMemFree(largeRpcBuffer);
 10879	    }
 10880	
 10881	    return status;
 10882	}
 10883	
 10884	NV_STATUS rpcDumpProtobufComponent_v18_12
 10885	(
 10886	    OBJGPU                *pGpu,
 10887	    OBJRPC                *pRpc,
289:/// 256 KiB command queue, 256 KiB status queue).
2880:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
2882:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
43:    unsigned int dma_users;
246:    else if (p->dma_users && bits != p->dma_bits) error = -EBUSY;
260:    else if (p->dma_users == UINT_MAX) error = -EOVERFLOW;
261:    else if (p->dma_users && p->dma_bits != bits) error = -EBUSY;
265:        if (!error) { p->dma_bits = bits; p->dma_users++; }
270:void nv_rs_pci_dma_release(struct nv_rs_pci *p)
274:    if (!WARN_ON_ONCE(!p->dma_users)) p->dma_users--;
499:    // Stock logs a failed event handler and keeps polling.
1237:fn fatal_event_stops_rpcs_and_unload_still_waits_for_halt() {
1256:    assert!(st.fatal);
1267:    // No UNLOADING_GUEST_DRIVER went out after the fatal event.
1293:        fatal: false,
1400:fn fatal_events_before_init_done_are_reported_as_reset_required() {
1402:        (event::FORCED_DRIVER_SHUTDOWN, 0, 0),
1516:fn os_error_text_stops_at_nul_and_keeps_a_short_tail() {

exec
/bin/bash -lc "nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c | sed -n '349,387p;648,789p'; nl -ba src/nvidia/src/gpu/gsp_boot_args.rs | head -200; ls -a /tmp | grep -Ei 'validate|gb202|round16|r595' | head -80" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   349	    gpuSetTimeout(pGpu, timeoutUs, &timeout, timeoutFlags);
   350	
   351	    // Wait other end of the queue to run msgqInit.  Retry until the timeout.
   352	    for (nRetries = 0; ; nRetries++)
   353	    {
   354	        // Link in status queue
   355	        portAtomicMemoryFenceFull();
   356	
   357	        nRet = msgqRxLink((*ppMQI)->hQueue, (*ppMQI)->pStatusQueue,
   358	                          (*ppMQI)->statusQueueSize, (*ppMQI)->queueElementSizeMin);
   359	
   360	        if (nRet == 0)
   361	        {
   362	            NV_PRINTF(LEVEL_INFO, "Status queue linked to command queue.\n");
   363	
   364	            //
   365	            // If we've bypassed the thread state timeout check for slower
   366	            // environments, it will have lapsed by now, so reset it so that
   367	            // the next timeout check doesn't fail immediately.
   368	            //
   369	            if (timeoutFlags & GPU_TIMEOUT_FLAGS_BYPASS_THREAD_STATE)
   370	                threadStateResetTimeout(pGpu);
   371	
   372	            return NV_OK;
   373	        }
   374	
   375	        osSpinLoop();
   376	
   377	        nvStatus = gpuCheckTimeout(pGpu, &timeout);
   378	        if (nvStatus != NV_OK)
   379	            break;
   380	
   381	        kgspDumpGspLogs(pKernelGsp, NV_FALSE);
   382	        if (!kgspHealthCheck_HAL(pGpu, pKernelGsp))
   383	        {
   384	            nvStatus = NV_ERR_RESET_REQUIRED;
   385	            break;
   386	        }
   387	    }
   648	
   649	                //
   650	                // We already successfully read part of the record, so we are here
   651	                // because the data is in flight (no fence) or the length was wrong.
   652	                //
   653	                NV_PRINTF(LEVEL_ERROR, "Incomplete read.\n");
   654	                nvStatus = NV_ERR_NOT_READY;
   655	                break;
   656	            }
   657	
   658	            // Copy the next element to our staging area.
   659	            portMemCopy(pTgt, pMQI->queueElementSizeMin,
   660	                        pNextElement, pMQI->queueElementSizeMin);
   661	            pTgt += pMQI->queueElementSizeMin;
   662	
   663	            if (i == 0)
   664	            {
   665	                //
   666	                // Special processing for first element of the record.
   667	                // Pull out the element count. This adjusts the loop condition.
   668	                //
   669	                nElements = pMQI->pCmdQueueElement->elemCount;
   670	            }
   671	        }
   672	
   673	        // Retry if there was an error.
   674	        if (nvStatus != NV_OK)
   675	            continue;
   676	
   677	        // Retry if checksum fails.
   678	        if (gpuIsCCFeatureEnabled(pGpu))
   679	        {
   680	            //
   681	            // In the Confidential Compute scenario, the actual message length
   682	            // is inside the encrypted payload, and we can't access it before
   683	            // decryption, therefore the checksum encompasses the whole element
   684	            // range. This makes checksum verification significantly slower
   685	            // because messages are typically much smaller than element size.
   686	            //
   687	            checkSum = _checkSum32(pMQI->pCmdQueueElement,
   688	                                   (nElements * pMQI->queueElementSizeMin));
   689	        } else
   690	        {
   691	            checkSum = _checkSum32(pMQI->pCmdQueueElement,
   692	                                   (pMQI->queueElementHdrSize +
   693	                                    pMQI->pCmdQueueElement->rpc.length));
   694	        }
   695	
   696	        if (checkSum != 0)
   697	        {
   698	            NV_PRINTF(LEVEL_ERROR, "Bad checksum.\n");
   699	            nvStatus = NV_ERR_INVALID_DATA;
   700	            continue;
   701	        }
   702	
   703	        // Retry if sequence number is wrong.
   704	        if (pMQI->pCmdQueueElement->seqNum != pMQI->rxSeqNum)
   705	        {
   706	            NV_PRINTF(LEVEL_ERROR, "Bad sequence number.  Expected %u got %u. Possible memory corruption.\n",
   707	                pMQI->rxSeqNum, pMQI->pCmdQueueElement->seqNum);
   708	
   709	            // If we read an old piece of data, try to ignore it and move on..
   710	            if (pMQI->pCmdQueueElement->seqNum < pMQI->rxSeqNum)
   711	            {
   712	                // Make sure we're converging to the desired pMQI->rxSeqNum
   713	                if ((pMQI->rxSeqNum - pMQI->pCmdQueueElement->seqNum) < seqMismatchDiff)
   714	                {
   715	                    NV_PRINTF(LEVEL_ERROR, "Attempting recovery: ignoring old package with seqNum=%u of %u elements.\n",
   716	                        pMQI->pCmdQueueElement->seqNum, nElements);
   717	
   718	                    seqMismatchDiff = pMQI->rxSeqNum - pMQI->pCmdQueueElement->seqNum;
   719	                    nRet = msgqRxMarkConsumed(pMQI->hQueue, nElements);
   720	                    if (nRet < 0)
   721	                    {
   722	                        NV_PRINTF(LEVEL_ERROR, "msgqRxMarkConsumed failed: %d\n", nRet);
   723	                    }
   724	                    nMaxRetries++;
   725	                }
   726	            }
   727	
   728	            nvStatus = NV_ERR_INVALID_DATA;
   729	            continue;
   730	        }
   731	
   732	        // We have the whole record, so break out of the retry loop.
   733	        break;
   734	    }
   735	
   736	    if (nRetries > 0)
   737	    {
   738	        if (nvStatus == NV_OK)
   739	        {
   740	            NV_PRINTF(LEVEL_ERROR, "Read succeeded with %d retries.\n", nRetries);
   741	        }
   742	        else
   743	        {
   744	            NV_PRINTF(LEVEL_ERROR, "Read failed after %d retries.\n", nRetries);
   745	            goto exit;
   746	        }
   747	    }
   748	
   749	    if (gpuIsCCFeatureEnabled(pGpu))
   750	    {
   751	        ConfidentialCompute *pCC = GPU_GET_CONF_COMPUTE(pGpu);
   752	        nvStatus = ccslDecryptWithRotationChecks(pCC->pRpcCcslCtx,
   753	                               (nElements * pMQI->queueElementSizeMin) - pMQI->queueElementHdrSize,
   754	                               ((NvU8*)pMQI->pCmdQueueElement) + pMQI->queueElementHdrSize,
   755	                               NULL,
   756	                               (NvU8*)pMQI->pCmdQueueElement->aadBuffer,
   757	                               sizeof(pMQI->pCmdQueueElement->aadBuffer),
   758	                               ((NvU8*)pMQI->pCmdQueueElement) + pMQI->queueElementHdrSize,
   759	                               ((NvU8*)pMQI->pCmdQueueElement->authTagBuffer));
   760	
   761	        if (nvStatus != NV_OK)
   762	        {
   763	            // Do not re-try if decryption failed. Decryption failure is considered fatal.
   764	            NV_PRINTF(LEVEL_ERROR, "Fatal error detected in RPC decrypt: 0x%x!\n", nvStatus);
   765	            confComputeSetErrorState(pGpu, pCC);
   766	            return nvStatus;
   767	        }
   768	    }
   769	
   770	    // Sanity check for the given RPC length
   771	    msgLen = pMQI->queueElementHdrSize + pMQI->pCmdQueueElement->rpc.length;
   772	
   773	    if ((msgLen < sizeof(GSP_MSG_QUEUE_ELEMENT)) ||
   774	        (msgLen > pMQI->queueElementSizeMax))
   775	    {
   776	        // The length is not valid.  If we are running without a fence,
   777	        // this could mean that the data is still in flight from the CPU.
   778	        NV_PRINTF(LEVEL_ERROR, "Incorrect message length %u\n",
   779	            pMQI->pCmdQueueElement->rpc.length);
   780	        nvStatus = NV_ERR_INVALID_PARAM_STRUCT;
   781	    }
   782	
   783	exit:
   784	    pMQI->rxSeqNum++;
   785	
   786	    nRet = msgqRxMarkConsumed(pMQI->hQueue, nElements);
   787	    if (nRet < 0)
   788	    {
   789	        NV_PRINTF(LEVEL_ERROR, "msgqRxMarkConsumed failed: %d\n", nRet);
     1	//! LibOS init-argument array for GSP-RM boot (595.99.02).
     2	//!
     3	//! Source of truth: NVIDIA `open-gpu-kernel-modules` 595.99.02 —
     4	//! `kernel_gsp.c` `_kgspInitLibosLoggingStructures` / `_setupLogBufferBaremetal` /
     5	//! `kgspSetupLibosInitArgs_IMPL` / `_kgspGenerateInitArgId`,
     6	//! `nv-firmware-chip-family-select.h` `nv_firmware_get_task_log_infos`,
     7	//! `kernel_gsp_tu102.c` `kgspAllocBootArgs_TU102`, `nvrm_registry.h` (release defaults),
     8	//! `libos_init_args.h`. Checked byte-for-byte by `tools/oracle_gsp_595.py`.
     9	//!
    10	//! The array lives in its own 4 KiB sysmem page (`LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX`).
    11	//! Its bus address goes to GSP as `GSP_FMC_BOOT_PARAMS.gspRmParams.bootArgsOffset`
    12	//! (GH100+) or `NV_PGSP_FALCON_MAILBOX0/1` (TU10x–AD10x). Entries, in order: one
    13	//! contiguous sysmem log buffer per LibOS task the firmware's LibOS version runs, on
    14	//! LibOS 3 the 64 KiB kernel log `LOGKRNL` (`kgspHasLibosKernelLogging_HAL` is true for
    15	//! exactly the LibOS 3 chips, and every one of them has a `.fwlogging_kernel_*` section),
    16	//! then `RMARGS` (the page holding `GSP_ARGUMENTS_CACHED`, see `gsp_queues`).
    17	
    18	use super::gsp_boot::{
    19	    encode_libos_id8, GspFirmwareChipFamily, LibosMemoryRegionInitArgument, LibosMemoryRegionKind,
    20	    LibosMemoryRegionLoc,
    21	};
    22	
    23	/// `LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX`: bytes in the init-argument page.
    24	pub const LIBOS_INIT_ARGS_BYTES: usize = 4096;
    25	/// Size of the `RMARGS` allocation (`kgspAllocBootArgs_TU102`: 0x1000).
    26	pub const RMARGS_BYTES: u64 = 0x1000;
    27	
    28	/// `kgspGetLibosVersion_HAL`.
    29	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    30	pub enum LibosVersion {
    31	    /// TU10x, TU11x, GA100.
    32	    V2,
    33	    /// GA10x, AD10x, GH100, GB10x, GB20x (incl. GB202).
    34	    V3,
    35	}
    36	
    37	impl LibosVersion {
    38	    pub const fn for_family(family: GspFirmwareChipFamily) -> Option<Self> {
    39	        match family {
    40	            GspFirmwareChipFamily::Tu10x
    41	            | GspFirmwareChipFamily::Tu11x
    42	            | GspFirmwareChipFamily::Ga100 => Some(Self::V2),
    43	            GspFirmwareChipFamily::Ga10x
    44	            | GspFirmwareChipFamily::Ad10x
    45	            | GspFirmwareChipFamily::Gh100
    46	            | GspFirmwareChipFamily::Gb10x
    47	            | GspFirmwareChipFamily::Gb20x
    48	            | GspFirmwareChipFamily::Gb10y
    49	            | GspFirmwareChipFamily::Gb20y => Some(Self::V3),
    50	            GspFirmwareChipFamily::Null => None,
    51	        }
    52	    }
    53	}
    54	
    55	/// One LibOS task log buffer.
    56	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    57	pub struct LogRegion {
    58	    /// `memory_id`, the init-argument tag.
    59	    pub tag: &'static [u8],
    60	    /// Buffer bytes (release-build registry defaults).
    61	    pub size: u64,
    62	    libos2: bool,
    63	    libos3: bool,
    64	}
    65	
    66	/// `logInitValues[]` in `_kgspInitLibosLoggingStructures` order, joined with
    67	/// `nv_firmware_get_task_log_infos` for tags and LibOS support.
    68	pub const LOG_REGIONS: [LogRegion; 7] = [
    69	    LogRegion {
    70	        tag: b"LOGINIT",
    71	        size: 0x1_0000,
    72	        libos2: true,
    73	        libos3: true,
    74	    },
    75	    LogRegion {
    76	        tag: b"LOGINTR",
    77	        size: 0x1_0000,
    78	        libos2: false,
    79	        libos3: true,
    80	    },
    81	    LogRegion {
    82	        tag: b"LOGRM",
    83	        size: 0x1_0000,
    84	        libos2: true,
    85	        libos3: true,
    86	    },
    87	    LogRegion {
    88	        tag: b"LOGMNOC",
    89	        size: 0x1_0000,
    90	        libos2: false,
    91	        libos3: true,
    92	    },
    93	    LogRegion {
    94	        tag: b"LOGDBG",
    95	        size: 0x1_0000,
    96	        libos2: false,
    97	        libos3: true,
    98	    },
    99	    LogRegion {
   100	        tag: b"LOGROOT",
   101	        size: 0x1000,
   102	        libos2: false,
   103	        libos3: true,
   104	    },
   105	    LogRegion {
   106	        tag: b"LOGRMON",
   107	        size: 0x1000,
   108	        libos2: false,
   109	        libos3: true,
   110	    },
   111	];
   112	
   113	/// `NV_FIRMWARE_KERNEL_LOG_MEMORY_ID`, appended after the task logs on LibOS 3.
   114	pub const KERNEL_LOG: LogRegion = LogRegion {
   115	    tag: b"LOGKRNL",
   116	    size: 0x1_0000,
   117	    libos2: false,
   118	    libos3: true,
   119	};
   120	
   121	/// Most log buffers any LibOS version registers (7 task logs + `LOGKRNL`).
   122	pub const MAX_LOG_REGIONS: usize = 8;
   123	
   124	impl LogRegion {
   125	    pub const fn used_by(&self, v: LibosVersion) -> bool {
   126	        match v {
   127	            LibosVersion::V2 => self.libos2,
   128	            LibosVersion::V3 => self.libos3,
   129	        }
   130	    }
   131	
   132	    /// `_kgspGenerateInitArgId(memory_id)`.
   133	    pub const fn id8(&self) -> u64 {
   134	        encode_libos_id8(self.tag)
   135	    }
   136	}
   137	
   138	/// The log buffers `v` registers, in init-argument order (`registeredIdx`): the task
   139	/// logs, then `LOGKRNL` on LibOS 3.
   140	pub fn log_regions(v: LibosVersion) -> impl Iterator<Item = &'static LogRegion> {
   141	    LOG_REGIONS
   142	        .iter()
   143	        .chain(core::iter::once(&KERNEL_LOG))
   144	        .filter(move |r| r.used_by(v))
   145	}
   146	
   147	/// Number of init arguments: the log buffers plus `RMARGS`.
   148	pub fn init_arg_count(v: LibosVersion) -> usize {
   149	    log_regions(v).count() + 1
   150	}
   151	
   152	/// Prepares a freshly allocated, zeroed log buffer the way `_setupLogBufferBaremetal`
   153	/// does: the second `u64` (after the put pointer) holds the buffer's own bus address.
   154	pub fn init_log_buffer(buf: &mut [u8], bus_addr: u64) -> Option<()> {
   155	    buf.get_mut(8..16)?.copy_from_slice(&bus_addr.to_le_bytes());
   156	    Some(())
   157	}
   158	
   159	/// Fills the 4 KiB init-argument page (`kgspSetupLibosInitArgs_IMPL`).
   160	/// `log_pa(i)` is the bus address of the `i`-th log buffer of `log_regions(v)`.
   161	/// Returns the number of entries written.
   162	pub fn write_init_args(
   163	    page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
   164	    v: LibosVersion,
   165	    mut log_pa: impl FnMut(usize) -> u64,
   166	    rmargs_pa: u64,
   167	) -> usize {
   168	    super::gsp_queues::zero_bytes_novec(page);
   169	    let mut idx = 0usize;
   170	    let put =
   171	        |page: &mut [u8; LIBOS_INIT_ARGS_BYTES], idx: usize, a: LibosMemoryRegionInitArgument| {
   172	            let o = idx * 32;
   173	            page[o..o + 8].copy_from_slice(&a.id8.to_le_bytes());
   174	            page[o + 8..o + 16].copy_from_slice(&a.pa.to_le_bytes());
   175	            page[o + 16..o + 24].copy_from_slice(&a.size.to_le_bytes());
   176	            page[o + 24] = a.kind;
   177	            page[o + 25] = a.loc;
   178	        };
   179	    for r in log_regions(v) {
   180	        let mut a = LibosMemoryRegionInitArgument::new(
   181	            [0; 8],
   182	            log_pa(idx),
   183	            r.size,
   184	            LibosMemoryRegionKind::Contiguous,
   185	            LibosMemoryRegionLoc::Sysmem,
   186	        );
   187	        a.id8 = r.id8();
   188	        put(page, idx, a);
   189	        idx += 1;
   190	    }
   191	    let rmargs = LibosMemoryRegionInitArgument::new(
   192	        *b"RMARGS\0\0",
   193	        rmargs_pa,
   194	        RMARGS_BYTES,
   195	        LibosMemoryRegionKind::Contiguous,
   196	        LibosMemoryRegionLoc::Sysmem,
   197	    );
   198	    put(page, idx, rmargs);
   199	    idx + 1
   200	}

exec
/bin/bash -lc 's=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; nl -ba "$s/src/kernel/gpu/gsp/kernel_gsp.c" | sed -n '"'4396,4557p'; grep -Rn 'pNotifyOpSurfMemDesc' \""'$s/src" | head -55; nl -ba "$s/src/kernel/gpu/timer/arch/hopper/timer_gh100.c" | sed -n '"'45,107p'; grep -rn 'tmrSetCurrentTime_GH100' \""'$s/generated" | head -10' in /mnt/6tb/nvdriver
 succeeded in 0ms:
  4396	    OBJSYS *pSys = SYS_GET_INSTANCE();
  4397	    OBJHYPERVISOR *pHypervisor = SYS_GET_HYPERVISOR(pSys);
  4398	    GspSystemInfo *rpcInfo = portMemAllocPaged(sizeof(GspSystemInfo));
  4399	
  4400	    if (rpcInfo == NULL)
  4401	        return NV_ERR_NO_MEMORY;
  4402	
  4403	    portMemSet(rpcInfo, 0, sizeof(GspSystemInfo));
  4404	
  4405	    rpcInfo->gpuPhysAddr           = pGpu->busInfo.gpuPhysAddr;
  4406	    rpcInfo->gpuPhysFbAddr         = pGpu->busInfo.gpuPhysFbAddr;
  4407	    rpcInfo->gpuPhysInstAddr       = pGpu->busInfo.gpuPhysInstAddr;
  4408	    rpcInfo->gpuPhysIoAddr         = pGpu->busInfo.gpuPhysIoAddr;
  4409	    rpcInfo->nvDomainBusDeviceFunc = pGpu->busInfo.nvDomainBusDeviceFunc;
  4410	    rpcInfo->oorArch               = (NvU8)pGpu->busInfo.oorArch;
  4411	
  4412	    // Cache GPU SSID info
  4413	    rpcInfo->PCIDeviceID           = pGpu->idInfo.PCIDeviceID;
  4414	    rpcInfo->PCISubDeviceID        = pGpu->idInfo.PCISubDeviceID;
  4415	    rpcInfo->PCIRevisionID         = pGpu->idInfo.PCIRevisionID;
  4416	
  4417	    KernelBif *pKernelBif = GPU_GET_KERNEL_BIF(pGpu);
  4418	    if (pKernelBif != NULL)
  4419	    {
  4420	        status = kbifGetPciConfigSpacePriMirror_HAL(pGpu, pKernelBif,
  4421	                                                    &rpcInfo->pciConfigMirrorBase,
  4422	                                                    &rpcInfo->pciConfigMirrorSize);
  4423	
  4424	        // PCIe config space mirror is removed on Blackwell+ chips, so NV_ERR_NO_SUCH_DOMAIN is expected.
  4425	        NV_ASSERT(status == NV_OK ||
  4426	                  status == NV_ERR_NO_SUCH_DOMAIN);
  4427	
  4428	        // Cache MNOC interface support
  4429	        rpcInfo->bMnocAvailable = pKernelBif->bMnocAvailable;
  4430	
  4431	        // Cache L1SS enablement from chipset side
  4432	        rpcInfo->chipsetL1ssEnable = pKernelBif->chipsetL1ssEnable;
  4433	
  4434	        // Cache Pcie Power Control Info
  4435	        rpcInfo->pciePowerControlValue    = pKernelBif->pciePowerControlInfo.pciePowerControlValue;
  4436	        rpcInfo->bPciePowerControlPresent = pKernelBif->pciePowerControlInfo.bPciePowerControlPresent;
  4437	
  4438	        // Cache the NV_PF0_DEVICE_CONTROL_2 register
  4439	        rpcInfo->pf0DeviceControl2Reg = pKernelBif->pf0DeviceControl2Reg;
  4440	
  4441	        // Cache FLR and 64b Bar0 support
  4442	        rpcInfo->bFlrSupported     = pKernelBif->getProperty(pKernelBif, PDB_PROP_KBIF_FLR_SUPPORTED);
  4443	        rpcInfo->b64bBar0Supported = pKernelBif->getProperty(pKernelBif, PDB_PROP_KBIF_64BIT_BAR0_SUPPORTED);
  4444	
  4445	        // Cache pcie link capabilities from config space
  4446	        rpcInfo->pcieConfigReg.linkCap = pKernelBif->pcieConfigReg.linkCap;
  4447	    }
  4448	
  4449	    if (IS_SIMULATION(pGpu))
  4450	    {
  4451	        rpcInfo->simAccessBufPhysAddr = memdescGetPhysAddr(pKernelGsp->pMemDesc_simAccessBuf, AT_GPU, 0);
  4452	    }
  4453	    else
  4454	    {
  4455	        rpcInfo->simAccessBufPhysAddr = 0ULL;
  4456	    }
  4457	
  4458	    if (pKernelGsp->pNotifyOpSurfMemDesc != NULL)
  4459	    {
  4460	        rpcInfo->notifyOpSharedSurfacePhysAddr = memdescGetPhysAddr(pKernelGsp->pNotifyOpSurfMemDesc, AT_GPU, 0);
  4461	    }
  4462	    else
  4463	    {
  4464	        rpcInfo->notifyOpSharedSurfacePhysAddr = 0ULL;
  4465	    }
  4466	    rpcInfo->pcieAtomicsOpMask = GPU_GET_KERNEL_BIF(pGpu) ?
  4467	        GPU_GET_KERNEL_BIF(pGpu)->osPcieAtomicsOpMask : 0U;
  4468	    rpcInfo->pcieAtomicsCplDeviceCapMask = GPU_GET_KERNEL_BIF(pGpu) ?
  4469	        GPU_GET_KERNEL_BIF(pGpu)->pcieAtomicsCplDeviceCapMask : 0U;
  4470	    rpcInfo->consoleMemSize = GPU_GET_MEMORY_MANAGER(pGpu)->Ram.ReservedConsoleDispMemSize;
  4471	    rpcInfo->maxUserVa      = osGetMaxUserVa();
  4472	    rpcInfo->bEnableDynamicGranularityPageArrays = pSys->bEnableDynamicGranularityPageArrays;
  4473	
  4474	    OBJCL *pCl = SYS_GET_CL(SYS_GET_INSTANCE());
  4475	    if (pCl != NULL)
  4476	    {
  4477	        clSyncWithGsp(pCl, rpcInfo);
  4478	    }
  4479	
  4480	    rpcInfo->hostPageSize = osGetPageSize();
  4481	
  4482	    // Fill in the cached ACPI method data
  4483	    rpcInfo->acpiMethodData = pGpu->acpiMethodData;
  4484	    rpcInfo->bSystemHasMux = pGpu->bSystemHasMux;
  4485	
  4486	    // Fill in ASPM related GPU flags
  4487	    rpcInfo->bGpuBehindBridge         = pGpu->getProperty(pGpu, PDB_PROP_GPU_BEHIND_BRIDGE);
  4488	    rpcInfo->bUpstreamL0sUnsupported  = pGpu->getProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L0S_UNSUPPORTED);
  4489	    rpcInfo->bUpstreamL1Unsupported   = pGpu->getProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_UNSUPPORTED);
  4490	    rpcInfo->bUpstreamL1PorSupported  = pGpu->getProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_POR_SUPPORTED);
  4491	    rpcInfo->bUpstreamL1PorMobileOnly = pGpu->getProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_POR_MOBILE_ONLY);
  4492	    rpcInfo->upstreamAddressValid     = pGpu->gpuClData.upstreamPort.addr.valid;
  4493	
  4494	    rpcInfo->hypervisorType           = hypervisorGetHypervisorType(pHypervisor);
  4495	    rpcInfo->virtualConfigBits        = pGpu->virtualConfigBits;
  4496	    rpcInfo->bIsPassthru              = pGpu->bIsPassthru;
  4497	
  4498	    // Fill in VF related GPU flags
  4499	    rpcInfo->gspVFInfo.totalVFs           = pGpu->sriovState.totalVFs;
  4500	    rpcInfo->gspVFInfo.firstVFOffset      = pGpu->sriovState.firstVFOffset;
  4501	    rpcInfo->gspVFInfo.FirstVFBar0Address = pGpu->sriovState.firstVFBarAddress[0];
  4502	    rpcInfo->gspVFInfo.FirstVFBar1Address = pGpu->sriovState.firstVFBarAddress[1];
  4503	    rpcInfo->gspVFInfo.FirstVFBar2Address = pGpu->sriovState.firstVFBarAddress[2];
  4504	    rpcInfo->gspVFInfo.b64bitBar0         = pGpu->sriovState.b64bitVFBar0;
  4505	    rpcInfo->gspVFInfo.b64bitBar1         = pGpu->sriovState.b64bitVFBar1;
  4506	    rpcInfo->gspVFInfo.b64bitBar2         = pGpu->sriovState.b64bitVFBar2;
  4507	
  4508	    OBJTMR *pTmr = GPU_GET_TIMER(pGpu);
  4509	    rpcInfo->sysTimerOffsetNs = pTmr->sysTimerOffsetNs;
  4510	
  4511	    rpcInfo->bIsPrimary = pGpu->getProperty(pGpu, PDB_PROP_GPU_PRIMARY_DEVICE);
  4512	
  4513	    rpcInfo->bIsUnixHdmiFrlComplianceEnabled =
  4514	        pGpu->getProperty(pGpu, PDB_PROP_GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED);
  4515	
  4516	    rpcInfo->bS0ixSupport = pSys->getProperty(pSys, PDB_PROP_SYS_SUPPORTS_S0IX);
  4517	#if defined(NV_UNIX) && !RMCFG_FEATURE_MODS_FEATURES
  4518	    rpcInfo->isGridBuild = os_is_grid_supported();
  4519	#endif
  4520	    rpcInfo->gridBuildCsp = osGetGridCspSupport();
  4521	    rpcInfo->bPreserveVideoMemoryAllocations = GPU_GET_KERNEL_MEMORY_SYSTEM(pGpu)->bPreserveComptagBackingStoreOnSuspend;
  4522	
  4523	    // Indicate whether the driver supports NV2080_NOTIFIERS_UCODE_RESET event.
  4524	    rpcInfo->bTdrEventSupported = pGpu->getProperty(pGpu, PDB_PROP_GPU_SUPPORTS_TDR_EVENT);
  4525	
  4526	    KernelDisplay *pKernelDisplay = GPU_GET_KERNEL_DISPLAY(pGpu);
  4527	    if (pKernelDisplay != NULL)
  4528	    {
  4529	        rpcInfo->bFeatureStretchVblankCapable = pKernelDisplay->getProperty(pKernelDisplay, PDB_PROP_KDISP_FEATURE_STRETCH_VBLANK_CAPABLE);
  4530	        rpcInfo->bWindowChannelAlwaysMapped = pKernelDisplay->getProperty(pKernelDisplay, PDB_PROP_KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED);
  4531	    }
  4532	
  4533	    KernelFsp *pKernelFsp = GPU_GET_KERNEL_FSP(pGpu);
  4534	    if (pKernelFsp != NULL)
  4535	    {
  4536	        rpcInfo->bClockBoostSupported = pKernelFsp->bClockBoostSupported;
  4537	    }
  4538	
  4539	    if (RMCFG_FEATURE_PLATFORM_WINDOWS)
  4540	    {
  4541	        rpcInfo->bGspNocatEnabled = NV_TRUE;
  4542	    }
  4543	
  4544	    pKernelGsp->pSystemInfo = rpcInfo;
  4545	
  4546	    return NV_OK;
  4547	}
  4548	
  4549	/*!
  4550	 * Prepare data for the init RPC SetRegistry
  4551	 *
  4552	 * @param[in] pGpu        GPU object pointer
  4553	 * @param[in] pKernelGsp  KernelGsp object pointer
  4554	 *
  4555	 * @return NV_OK if successful
  4556	 */
  4557	static NV_STATUS
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4072:        memdescCreate(&pKernelGsp->pNotifyOpSurfMemDesc,
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4081:                NV_FB_ALLOC_RM_INTERNAL_OWNER_GSP_NOTIFY_OP_SURFACE, pKernelGsp->pNotifyOpSurfMemDesc);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4085:        memdescMap(pKernelGsp->pNotifyOpSurfMemDesc, 0,
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4086:                   memdescGetSize(pKernelGsp->pNotifyOpSurfMemDesc),
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4094:    portMemSet(pKernelGsp->pNotifyOpSurf, 0, memdescGetSize(pKernelGsp->pNotifyOpSurfMemDesc));
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4106:    if (pKernelGsp->pNotifyOpSurfMemDesc != NULL)
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4108:        memdescUnmap(pKernelGsp->pNotifyOpSurfMemDesc,
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4112:        memdescFree(pKernelGsp->pNotifyOpSurfMemDesc);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4113:        memdescDestroy(pKernelGsp->pNotifyOpSurfMemDesc);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4116:    pKernelGsp->pNotifyOpSurfMemDesc = NULL;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4458:    if (pKernelGsp->pNotifyOpSurfMemDesc != NULL)
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4460:        rpcInfo->notifyOpSharedSurfacePhysAddr = memdescGetPhysAddr(pKernelGsp->pNotifyOpSurfMemDesc, AT_GPU, 0);
    45	 *  @param[in] pTmr- Timer Object pointer
    46	 *
    47	 *  @return NV_OK
    48	 */
    49	NV_STATUS tmrSetCurrentTime_GH100
    50	(
    51	    OBJGPU *pGpu,
    52	    OBJTMR *pTmr
    53	)
    54	{
    55	    KernelFsp *pKernelFsp = GPU_GET_KERNEL_FSP(pGpu);
    56	    NvU64 osTimeNs, secTimerNs, sysTimerOffsetNs;
    57	    NvU32 secTimerLo, secTimerHi, secTimerHi2;
    58	    NvU32 seconds;
    59	    NvU32 useconds;
    60	
    61	    osGetSystemTime(&seconds, &useconds);
    62	
    63	    NV_PRINTF(LEVEL_INFO,
    64	        "osGetSystemTime returns 0x%x seconds, 0x%x useconds\n",
    65	        seconds, useconds);
    66	
    67	    osTimeNs = ((NvU64)seconds * 1000000 + useconds) * 1000;
    68	
    69	    //
    70	    // Get the current secure timer value to calculate the offset to apply
    71	    // Use hi-lo-hi reading to ensure a consistent value.
    72	    //
    73	    secTimerHi2 = GPU_REG_RD32(pGpu, NV_PGC6_SCI_SEC_TIMER_TIME_1);
    74	    do
    75	    {
    76	        secTimerHi  = secTimerHi2;
    77	        secTimerLo  = GPU_REG_RD32(pGpu, NV_PGC6_SCI_SEC_TIMER_TIME_0);
    78	        secTimerHi2 = GPU_REG_RD32(pGpu, NV_PGC6_SCI_SEC_TIMER_TIME_1);
    79	    } while (secTimerHi != secTimerHi2);
    80	    secTimerNs = secTimerLo | (((NvU64)secTimerHi) << 32);
    81	
    82	    NV_ASSERT_OR_RETURN(secTimerNs < osTimeNs, NV_ERR_INVALID_STATE);
    83	    sysTimerOffsetNs = osTimeNs - secTimerNs;
    84	
    85	    if ((pKernelFsp == NULL) || !kfspRequiresBug3957833WAR_HAL(pGpu, pKernelFsp))
    86	    {
    87	        //
    88	        // We can only safely program the timer offset if FSP includes the fix
    89	        // for bug 3957833.
    90	        //
    91	        GPU_REG_WR32(pGpu, NV_PGC6_SCI_SYS_TIMER_OFFSET_1, NvU64_HI32(sysTimerOffsetNs));
    92	        GPU_REG_WR32(pGpu, NV_PGC6_SCI_SYS_TIMER_OFFSET_0, NvU64_LO32(sysTimerOffsetNs) |
    93	                     DRF_DEF(_PGC6, _SCI_SYS_TIMER_OFFSET_0, _UPDATE, _TRIGGER));
    94	    }
    95	
    96	    //
    97	    // PTIMER (the system timer) may need to be manually adjusted by the offset
    98	    // everywhere it is supposed to match the host timestamp (for cases where
    99	    // the above writes didn't stick, or where the calling code doesn't have
   100	    // ready access to NV_PTIMER_TIME).
   101	    //
   102	    pTmr->sysTimerOffsetNs = sysTimerOffsetNs;
   103	
   104	    return NV_OK;
   105	}
   106	
   107	NV_STATUS
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_objtmr_nvoc.h:1029:NV_STATUS tmrSetCurrentTime_GH100(OBJGPU *pGpu, struct OBJTMR *pTmr);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_objtmr_nvoc.c:440:            pThis->__tmrSetCurrentTime__ = &tmrSetCurrentTime_GH100;

exec
/bin/bash -lc 's=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; nl -ba "$s/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c" | sed -n '"'300,443p'; grep -nEi 'r595|595' src/nvidia/src/gpu/{gsp_transport,gsp_image,gsp_boot}.rs; nl -ba \""'$s/generated/g_objtmr_nvoc.c" | sed -n '"'435,449p'; nl -ba \""'$s/src/kernel/gpu/gsp/kernel_gsp.c" | sed -n '"'4063,4083p;4725,4757p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   300	 */
   301	NV_STATUS
   302	kgspPopulateWprMeta_GH100
   303	(
   304	    OBJGPU         *pGpu,
   305	    KernelGsp      *pKernelGsp,
   306	    GSP_FIRMWARE   *pGspFw
   307	)
   308	{
   309	    GspFwWprMeta        *pWprMeta = pKernelGsp->pWprMeta;
   310	    RM_RISCV_UCODE_DESC *pRiscvDesc = pKernelGsp->pGspRmBootUcodeDesc;
   311	
   312	    ct_assert(sizeof(*pWprMeta) == 256);
   313	
   314	    NV_ASSERT_OR_RETURN(IS_GSP_CLIENT(pGpu), NV_ERR_NOT_SUPPORTED);
   315	
   316	    NV_ASSERT_OR_RETURN(pKernelGsp->pGspRmBootUcodeImage != NULL, NV_ERR_INVALID_STATE);
   317	    NV_ASSERT_OR_RETURN(pKernelGsp->gspRmBootUcodeSize != 0, NV_ERR_INVALID_STATE);
   318	    NV_ASSERT_OR_RETURN(pRiscvDesc != NULL, NV_ERR_INVALID_STATE);
   319	
   320	    //
   321	    // We send these to FSP as the size to reserve above FRTS.
   322	    // The actual offsets get filled in by ACR ucode when it sets up WPR2.
   323	    //
   324	    pWprMeta->vgaWorkspaceSize = 128 * 1024;
   325	    pWprMeta->pmuReservedSize = kpmuReservedMemorySizeGet(GPU_GET_KERNEL_PMU(pGpu));
   326	
   327	    // Physical address and size of GSP-FMC ucode in system memory
   328	    pWprMeta->sizeOfBootloader = pKernelGsp->gspRmBootUcodeSize;
   329	    pWprMeta->sysmemAddrOfBootloader =
   330	        memdescGetPhysAddr(pKernelGsp->pGspRmBootUcodeMemdesc, AT_GPU, 0);
   331	
   332	    // Physical address and size of GSP-RM firmware in system memory
   333	    pWprMeta->sizeOfRadix3Elf = pGspFw->imageSize;
   334	    pWprMeta->sysmemAddrOfRadix3Elf =
   335	        memdescGetPhysAddr(pKernelGsp->pGspUCodeRadix3Descriptor, AT_GPU, 0);
   336	
   337	    // Set necessary info from the GSP-FMC desc
   338	    pWprMeta->bootloaderCodeOffset = pRiscvDesc->monitorCodeOffset;
   339	    pWprMeta->bootloaderDataOffset = pRiscvDesc->monitorDataOffset;
   340	    pWprMeta->bootloaderManifestOffset = pRiscvDesc->manifestOffset;
   341	
   342	    if (pKernelGsp->pSignatureMemdesc != NULL)
   343	    {
   344	        pWprMeta->sysmemAddrOfSignature = memdescGetPhysAddr(pKernelGsp->pSignatureMemdesc, AT_GPU, 0);
   345	        pWprMeta->sizeOfSignature = memdescGetSize(pKernelGsp->pSignatureMemdesc);
   346	    }
   347	
   348	    // The non-WPR heap lives in front of the WPR region
   349	    pWprMeta->nonWprHeapSize = kgspGetNonWprHeapSize(pGpu, pKernelGsp);
   350	
   351	    //
   352	    // The WPR heap size (gspFwHeapSize) is variable to also get any padding needed
   353	    // in the carveout to align the WPR start. This is a minimum size request to
   354	    // the GSP-FMC.
   355	    //
   356	    // We won't know the exact size of everything that comes after the heap until
   357	    // after the GSP-FMC lays it all out during boot. At any rate, this value isn't
   358	    // needed on Hopper+, since the GSP-FMC can scrub/unlock anything we would need
   359	    // before GSP-RM boots, so we pass 0 to allow the heap to extend outside the
   360	    // pre-scrubbed area at the end of FB, if needed.
   361	    //
   362	    pWprMeta->gspFwHeapSize = kgspGetFwHeapSize(pGpu, pKernelGsp, 0, 0);
   363	
   364	    // Fill in the FRTS size
   365	    pWprMeta->frtsSize = kgspGetFrtsSize_HAL(pGpu, pKernelGsp);
   366	
   367	    // Number of VF partitions allocating sub-heaps from the WPR heap
   368	    pWprMeta->gspFwHeapVfPartitionCount =
   369	        pGpu->bVgpuGspPluginOffloadEnabled ? kgspVgpuNumVgpuPartitions_HAL(pGpu, pKernelGsp) : 0;
   370	
   371	    // CrashCat queue (if allocated in sysmem)
   372	    KernelCrashCatEngine *pKernelCrashCatEng = staticCast(pKernelGsp, KernelCrashCatEngine);
   373	    MEMORY_DESCRIPTOR *pCrashCatQueueMemDesc = kcrashcatEngineGetQueueMemDesc(pKernelCrashCatEng);
   374	    if (pCrashCatQueueMemDesc != NULL)
   375	    {
   376	        NV_ASSERT_CHECKED(memdescGetAddressSpace(pCrashCatQueueMemDesc) == ADDR_SYSMEM);
   377	        pWprMeta->sysmemAddrOfCrashReportQueue = memdescGetPhysAddr(pCrashCatQueueMemDesc, AT_GPU, 0);
   378	        pWprMeta->sizeOfCrashReportQueue = (NvU32)memdescGetSize(pCrashCatQueueMemDesc);
   379	    }
   380	
   381	    // Fill in the meta-metadata
   382	    pWprMeta->revision = GSP_FW_WPR_META_REVISION;
   383	    pWprMeta->magic = GSP_FW_WPR_META_MAGIC;
   384	
   385	    if (gpuIsCCMultiGpuProtectedPcieModeEnabled(pGpu))
   386	    {
   387	        pWprMeta->flags |= GSP_FW_FLAGS_PPCIE_ENABLED;
   388	    }
   389	    else
   390	    {
   391	        pWprMeta->flags &= ~GSP_FW_FLAGS_PPCIE_ENABLED;
   392	    }
   393	
   394	    return NV_OK;
   395	}
   396	
   397	static GSP_DMA_TARGET _kgspMemdescToDmaTarget
   398	(
   399	    MEMORY_DESCRIPTOR *pMemDesc
   400	)
   401	{
   402	    switch (memdescGetAddressSpace(pMemDesc))
   403	    {
   404	        case ADDR_SYSMEM:
   405	            return (NV_MEMORY_CACHED == memdescGetCpuCacheAttrib(pMemDesc)) ? GSP_DMA_TARGET_COHERENT_SYSTEM
   406	                                                                            : GSP_DMA_TARGET_NONCOHERENT_SYSTEM;
   407	        case ADDR_FBMEM:
   408	            return GSP_DMA_TARGET_LOCAL_FB;
   409	        default:
   410	            return GSP_DMA_TARGET_COUNT;
   411	    }
   412	}
   413	
   414	/*!
   415	 * @brief Creates and populates the GSP-FMC/ACR arguments for booting GSP-RM.
   416	 */
   417	NV_STATUS
   418	kgspSetupGspFmcArgs_GH100
   419	(
   420	    OBJGPU *pGpu,
   421	    KernelGsp *pKernelGsp,
   422	    KernelGspBootMode bootMode
   423	)
   424	{
   425	    NV_ASSERT_OR_RETURN(IS_GSP_CLIENT(pGpu), NV_ERR_NOT_SUPPORTED);
   426	    NV_ASSERT_OR_RETURN(pKernelGsp->pGspFmcArgumentsCached != NULL, NV_ERR_INVALID_STATE);
   427	
   428	    GSP_FMC_BOOT_PARAMS *pGspFmcBootParams = pKernelGsp->pGspFmcArgumentsCached;
   429	
   430	    ConfidentialCompute *pCC = GPU_GET_CONF_COMPUTE(pGpu);
   431	    if (pCC != NULL)
   432	    {
   433	        pGspFmcBootParams->initParams.regkeys = pCC->gspProxyRegkeys;
   434	        pGspFmcBootParams->gspRmMemParams.flushSysmemAddrValLo = 0;
   435	        pGspFmcBootParams->gspRmMemParams.flushSysmemAddrValHi = 0;
   436	
   437	        if (pCC->getProperty(pConfCompute, PDB_PROP_CONFCOMPUTE_WAR_5107790_SYSMEM_FLUSH_ADDR))
   438	        {
   439	            KernelMemorySystem *pKernelMemorySystem = GPU_GET_KERNEL_MEMORY_SYSTEM(pGpu);
   440	
   441	            pGspFmcBootParams->gspRmMemParams.flushSysmemAddrValLo = NvU64_LO32(pKernelMemorySystem->sysmemFlushBuffer);
   442	            pGspFmcBootParams->gspRmMemParams.flushSysmemAddrValHi = NvU64_HI32(pKernelMemorySystem->sysmemFlushBuffer);
   443	        }
src/nvidia/src/gpu/gsp_transport.rs:469:    if abi == GspAbiVersion::R595 {
src/nvidia/src/gpu/gsp_transport.rs:470:        // R595 uses `msgq` shared memory: `gsp_boot_r595::wait_for_rm_init_done_r595`.
src/nvidia/src/gpu/gsp_transport.rs:479:        GspAbiVersion::R580 | GspAbiVersion::R595 => MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES,
src/nvidia/src/gpu/gsp_transport.rs:485:            GspAbiVersion::R580 | GspAbiVersion::R595 => {
src/nvidia/src/gpu/gsp_transport.rs:579:    if abi == GspAbiVersion::R595 && profile.family == ArchFamily::Rubin {
src/nvidia/src/gpu/gsp_transport.rs:580:        // 595's `nv_firmware_get_chip_family` has no Rubin case.
src/nvidia/src/gpu/gsp_transport.rs:767:    if abi == GspAbiVersion::R595 && profile.family == ArchFamily::Rubin {
src/nvidia/src/gpu/gsp_transport.rs:768:        return Err(NvStatus::NOT_SUPPORTED); // no Rubin in 595
src/nvidia/src/gpu/gsp_transport.rs:774:    let bootloader = if abi == GspAbiVersion::R595 {
src/nvidia/src/gpu/gsp_transport.rs:775:        crate::gpu::gsp_ucode::r595_bootloader_for(fw_family)
src/nvidia/src/gpu/gsp_transport.rs:779:    // R595: `kgspPrepareBootBinaryImage` requires the image and its descriptor, and the
src/nvidia/src/gpu/gsp_transport.rs:782:    if abi == GspAbiVersion::R595 {
src/nvidia/src/gpu/gsp_transport.rs:799:    // R595 `kgspGetFrtsSize_HAL`: `_b2b553` (0) on GA100, GB10B, GB20B and GB20C,
src/nvidia/src/gpu/gsp_transport.rs:801:    let frts_size: u64 = if abi == GspAbiVersion::R595
src/nvidia/src/gpu/gsp_transport.rs:811:    // R595 sizes the firmware heaps with 595's formula and per-chip HALs; the other ABIs
src/nvidia/src/gpu/gsp_transport.rs:813:    let (gsp_fw_heap_size, non_wpr_heap_size) = if abi == GspAbiVersion::R595 {
src/nvidia/src/gpu/gsp_transport.rs:814:        crate::gpu::gsp_boot_r595::fw_heap_sizes_595(fw_family, cfg.fb_size)
src/nvidia/src/gpu/gsp_transport.rs:853:            // R595: `kpmuReservedMemorySizeGet` — self-init PMU on GB100/GB102/GB11x and all
src/nvidia/src/gpu/gsp_transport.rs:855:            let pmu_reserved_size = if abi == GspAbiVersion::R595 {
src/nvidia/src/gpu/gsp_transport.rs:868:            // R595: `memdescGetSize(pSignatureMemdesc)`, the 256-byte aligned allocation.
src/nvidia/src/gpu/gsp_transport.rs:869:            let size_of_signature = if abi == GspAbiVersion::R595 {
src/nvidia/src/gpu/gsp_transport.rs:954:    if abi == GspAbiVersion::R595 {
src/nvidia/src/gpu/gsp_transport.rs:955:        // R595 uses `msgq` shared memory: `gsp_boot_r595::execute_gsp_boot_r595`.
src/nvidia/src/gpu/gsp_transport.rs:1001:            GspAbiVersion::R580 | GspAbiVersion::R595 => send_rpc(
src/nvidia/src/gpu/gsp_transport.rs:1942:        // Signature: `nv_firmware_get_chip_family` maps GB2XX impl >= GB20B to gb20y (580 and 595).
src/nvidia/src/gpu/gsp_transport.rs:1954:    fn r595_gb202_wpr_meta_uses_595_sizes() {
src/nvidia/src/gpu/gsp_transport.rs:1955:        // GB202 (arch 0x1b, impl 0x2), 96 GiB, 595.99.02 container.
src/nvidia/src/gpu/gsp_transport.rs:1957:        let elf = build_sim_gsp_elf(b"595.99.02\0", ".fwsignature_gb20x", 0x1_0000);
src/nvidia/src/gpu/gsp_transport.rs:1973:        prepare_gsp_boot(&elf, &cfg, &mut m, GspAbiVersion::R595).unwrap();
src/nvidia/src/gpu/gsp_transport.rs:1984:        // A truncated bootloader size is refused for R595.
src/nvidia/src/gpu/gsp_transport.rs:1987:            prepare_gsp_boot(&elf, &cfg, &mut GspFwWprMeta::zeroed(), GspAbiVersion::R595),
src/nvidia/src/gpu/gsp_image.rs:16:/// Expected `.fwversion` string embedded in NVIDIA 595.99.02 GSP-RM ELF containers.
src/nvidia/src/gpu/gsp_image.rs:17:pub const EXPECTED_FW_VERSION_595: &str = "595.99.02";
src/nvidia/src/gpu/gsp_image.rs:26:    V595_99_02,
src/nvidia/src/gpu/gsp_image.rs:36:            Self::V595_99_02 => EXPECTED_FW_VERSION_595,
src/nvidia/src/gpu/gsp_image.rs:46:            Self::V595_99_02 => "595.99.02",
src/nvidia/src/gpu/gsp_image.rs:58:        GspAbiVersion::R595 => &[GspFwRelease::V595_99_02],
src/nvidia/src/gpu/gsp_image.rs:67:        GspAbiVersion::R595 => &[EXPECTED_FW_VERSION_595],
src/nvidia/src/gpu/gsp_image.rs:76:        GspAbiVersion::R595 => EXPECTED_FW_VERSION_595,
src/nvidia/src/gpu/gsp_image.rs:102:            GspAbiVersion::R595,
src/nvidia/src/gpu/gsp_image.rs:103:        ) => Some("nvidia/595.99.02/gsp_tu10x.bin"),
src/nvidia/src/gpu/gsp_image.rs:132:            GspAbiVersion::R595,
src/nvidia/src/gpu/gsp_image.rs:133:        ) => Some("nvidia/595.99.02/gsp_ga10x.bin"),
src/nvidia/src/gpu/gsp_image.rs:160:            GspAbiVersion::R595,
src/nvidia/src/gpu/gsp_image.rs:161:        ) => Some(b"nvidia/595.99.02/gsp_tu10x.bin\0"),
src/nvidia/src/gpu/gsp_image.rs:190:            GspAbiVersion::R595,
src/nvidia/src/gpu/gsp_image.rs:191:        ) => Some(b"nvidia/595.99.02/gsp_ga10x.bin\0"),
src/nvidia/src/gpu/gsp_image.rs:224:            GspFwRelease::V595_99_02,
src/nvidia/src/gpu/gsp_image.rs:225:        ) => Some("nvidia/595.99.02/gsp_tu10x.bin"),
src/nvidia/src/gpu/gsp_image.rs:264:            GspFwRelease::V595_99_02,
src/nvidia/src/gpu/gsp_image.rs:265:        ) => Some("nvidia/595.99.02/gsp_ga10x.bin"),
src/nvidia/src/gpu/gsp_image.rs:298:            GspFwRelease::V595_99_02,
src/nvidia/src/gpu/gsp_image.rs:299:        ) => Some(b"nvidia/595.99.02/gsp_tu10x.bin\0"),
src/nvidia/src/gpu/gsp_image.rs:338:            GspFwRelease::V595_99_02,
src/nvidia/src/gpu/gsp_image.rs:339:        ) => Some(b"nvidia/595.99.02/gsp_ga10x.bin\0"),
src/nvidia/src/gpu/gsp_image.rs:646:    /// `NV_RS_GSP_CONTAINER=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin`. Skipped when unset.
src/nvidia/src/gpu/gsp_image.rs:663:            GspAbiVersion::R595,
src/nvidia/src/gpu/gsp_image.rs:717:    fn r595_sessions_load_only_595_99_02() {
src/nvidia/src/gpu/gsp_image.rs:721:            GspAbiVersion, GspFirmwareChipFamily, GspFwRelease, EXPECTED_FW_VERSION_595,
src/nvidia/src/gpu/gsp_image.rs:724:            releases_for_abi(GspAbiVersion::R595),
src/nvidia/src/gpu/gsp_image.rs:725:            &[GspFwRelease::V595_99_02]
src/nvidia/src/gpu/gsp_image.rs:727:        assert_eq!(accepted_fw_versions(GspAbiVersion::R595), &["595.99.02"]);
src/nvidia/src/gpu/gsp_image.rs:729:            expected_fw_version(GspAbiVersion::R595),
src/nvidia/src/gpu/gsp_image.rs:730:            EXPECTED_FW_VERSION_595
src/nvidia/src/gpu/gsp_image.rs:732:        assert_eq!(GspFwRelease::V595_99_02.dir(), "595.99.02");
src/nvidia/src/gpu/gsp_image.rs:733:        // GB202 (RTX PRO 6000 Blackwell) loads the container its stock 595 install ships.
src/nvidia/src/gpu/gsp_image.rs:735:            firmware_filename_for_abi(GspFirmwareChipFamily::Gb20x, GspAbiVersion::R595),
src/nvidia/src/gpu/gsp_image.rs:736:            Some("nvidia/595.99.02/gsp_ga10x.bin")
src/nvidia/src/gpu/gsp_image.rs:739:            firmware_filename_cstr_for_abi(GspFirmwareChipFamily::Gb20x, GspAbiVersion::R595),
src/nvidia/src/gpu/gsp_image.rs:740:            Some(&b"nvidia/595.99.02/gsp_ga10x.bin\0"[..])
src/nvidia/src/gpu/gsp_image.rs:743:            firmware_filename_for_abi(GspFirmwareChipFamily::Tu10x, GspAbiVersion::R595),
src/nvidia/src/gpu/gsp_image.rs:744:            Some("nvidia/595.99.02/gsp_tu10x.bin")
src/nvidia/src/gpu/gsp_image.rs:747:            firmware_filename_for_release(GspFirmwareChipFamily::Gb20x, GspFwRelease::V595_99_02),
src/nvidia/src/gpu/gsp_image.rs:748:            Some("nvidia/595.99.02/gsp_ga10x.bin")
src/nvidia/src/gpu/gsp_image.rs:752:            assert!(!accepted_fw_versions(other).contains(&EXPECTED_FW_VERSION_595));
   435	        {
   436	            pThis->__tmrSetCurrentTime__ = &tmrSetCurrentTime_GV100;
   437	        }
   438	        else
   439	        {
   440	            pThis->__tmrSetCurrentTime__ = &tmrSetCurrentTime_GH100;
   441	        }
   442	    }
   443	
   444	    // tmrGetTimeLo -- halified (2 hals) body
   445	    if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
   446	    {
   447	        pThis->__tmrGetTimeLo__ = &tmrGetTimeLo_OSTIMER;
   448	    }
   449	    else
  4063	
  4064	    //
  4065	    // On systems with SEV enabled, the fault buffer flush sequence memory should be allocated
  4066	    // in unprotected sysmem as GSP will be writing to this location to let the guest
  4067	    // know a the issued notify op has finished as well as the status of the operation.
  4068	    //
  4069	    flags |= MEMDESC_FLAGS_ALLOC_IN_UNPROTECTED_MEMORY;
  4070	
  4071	    NV_ASSERT_OK_OR_GOTO(nvStatus,
  4072	        memdescCreate(&pKernelGsp->pNotifyOpSurfMemDesc,
  4073	                      pGpu,
  4074	                      sizeof(NotifyOpSharedSurface),
  4075	                      RM_PAGE_SIZE,
  4076	                      NV_FALSE, ADDR_SYSMEM, NV_MEMORY_UNCACHED,
  4077	                      flags),
  4078	        error_cleanup);
  4079	
  4080	        memdescTagAlloc(nvStatus,
  4081	                NV_FB_ALLOC_RM_INTERNAL_OWNER_GSP_NOTIFY_OP_SURFACE, pKernelGsp->pNotifyOpSurfMemDesc);
  4082	        NV_ASSERT_OK_OR_GOTO(nvStatus, nvStatus, error_cleanup);
  4083	
  4725	
  4726	    // Populate WPR meta structure (requires knowing FB size on dGPU, which depends on GFW_BOOT)
  4727	    NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, kgspPopulateWprMeta_HAL(pGpu, pKernelGsp, pGspFw));
  4728	
  4729	    {
  4730	        // If the new FB layout requires a scrubber ucode to scrub additional space, prepare it now
  4731	        NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, _kgspPrepareScrubberImageIfNeeded(pGpu, pKernelGsp));
  4732	    }
  4733	
  4734	    // Setup arguments for bootstrapping GSP
  4735	    NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, kgspPrepareForBootstrap_HAL(pGpu, pKernelGsp, KGSP_BOOT_MODE_NORMAL));
  4736	
  4737	    // Release the API lock if relaxed locking for parallel init is enabled
  4738	    NvBool bRelaxedLocking = _kgspShouldRelaxGspInitLocking(pGpu);
  4739	    if (bRelaxedLocking)
  4740	        rmapiLockRelease();
  4741	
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

exec
/bin/bash -lc "ls -d /tmp/*gb202* /tmp/*valid* /tmp/*595* 2>/dev/null | head -70; nl -ba kernel-open/nvidia/dma_adapter.c | sed -n '35,87p'; grep -nE 'blocked|skipped|park|power cycle|reset|attempt 1' reports/blackwell-rtxpro6000-resume.md | head -20; grep -n 'kgspHealthCheck' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.c; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2530,2548p'; grep -n 'flush\\|cpu_rmb' src/nvidia/src/gpu/gsp_msgq.rs" in /mnt/6tb/nvdriver
 exited 1 in 0ms:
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
3:## Status 2026-12-04 — VM validation unblocked
23:  valid halt (park + recovery latch, -EBUSY on re-open); PRI/all-ones reads never count as
93:- Phase 1 (offline R595 / FSP / GSP-reset work) — progress 2026-12-02 (after the reboot):
1162:    // kgspHealthCheck -- halified (3 hals) body
1165:        pThis->__kgspHealthCheck__ = &kgspHealthCheck_86b752;
1171:            pThis->__kgspHealthCheck__ = &kgspHealthCheck_86b752;
1175:            pThis->__kgspHealthCheck__ = &kgspHealthCheck_TU102;
  2530	    family: ArchFamily,
  2531	    loaded: &LoadedGspFirmware,
  2532	    level: u32,
  2533	) -> Result<(), i32> {
  2534	    let pci = lease.pci_token();
  2535	    let Some(class) = GspBootstrapClass::from_fw_family(fw_family) else {
  2536	        return Err(-95);
  2537	    };
  2538	    let _ = class;
  2539	    if !r595_bootstrap_available(fw_family) {
  2540	        return Err(-95);
  2541	    }
  2542	    // A previous boot left memory the device may still address: never re-enable mastering
  2543	    // or boot again until the GPU has been reset (stock marks it for recovery as well).
  2544	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  2545	    if r595_recovery_required(gpu_id) {
  2546	        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
  2547	    }
  2548	    // Every failure from here on may park the workspace and DMA context. Admit the boot

exec
/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '38,171p'; nl -ba reports/blackwell-gb202-r595-attempt-1-analysis.md | grep -Ei 'reset|reboot|back to|recovered' | tail -25; grep -niE 'attempt 1|attempt 2|before attempt|verified reset|8fb4246c' HANDOFF.md reports/blackwell-rtxpro6000-resume.md | cut -c1-200 | head -30; nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '153,235p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    38	                h.update(chunk)
    39	        return h.hexdigest()
    40	    except OSError:
    41	        return None
    42	
    43	
    44	def rd(p: Path) -> str | None:
    45	    try:
    46	        return p.read_text().strip()
    47	    except OSError:
    48	        return None
    49	
    50	
    51	def preflight(gpu: str) -> dict:
    52	    dev = Path("/sys/bus/pci/devices") / gpu
    53	    checks: dict[str, object] = {}
    54	    problems: list[str] = []
    55	    grp = dev / "iommu_group/devices"
    56	    members = sorted(p.name for p in grp.iterdir()) if grp.exists() else []
    57	    checks["iommu_group"] = members
    58	    funcs = {}
    59	    for m in members:
    60	        d = Path("/sys/bus/pci/devices") / m
    61	        drv = d / "driver"
    62	        funcs[m] = {
    63	            "id": f"{rd(d / 'vendor')}:{rd(d / 'device')}",
    64	            "class": rd(d / "class"),
    65	            "driver": drv.resolve().name if drv.exists() else None,
    66	        }
    67	    checks["functions"] = funcs
    68	    if {m: f["id"] for m, f in funcs.items()} != EXPECTED_GROUP:
    69	        problems.append(f"IOMMU group is not exactly {EXPECTED_GROUP}: {members}")
    70	    # BAR sizes: the guest's 64-bit PCI hole must hold BAR1 (and BAR3).
    71	    bars = []
    72	    res = rd(dev / "resource") or ""
    73	    for i, line in enumerate(res.splitlines()[:6]):
    74	        start, end, flags = (int(x, 16) for x in line.split())
    75	        if start:
    76	            bars.append({"bar": i, "start": hex(start), "size": end - start + 1, "flags": hex(flags)})
    77	    checks["bars"] = bars
    78	    # BAR0: 32-bit non-prefetchable registers (>= 16 MiB); a distinct 64-bit prefetchable
    79	    # FB BAR of >= 1 GiB (IORESOURCE_MEM 0x200, _PREFETCH 0x2000, _MEM_64 0x100000).
    80	    by = {b["bar"]: b for b in bars}
    81	    b0, b1 = by.get(0), by.get(1)
    82	    # IORESOURCE_DISABLED 0x10000000, IORESOURCE_UNSET 0x20000000: not usable.
    83	    bad = 0x30000000
    84	    if (not b0 or b0["size"] < 16 << 20 or int(b0["flags"], 16) & 0x2000
    85	            or not int(b0["flags"], 16) & 0x200 or int(b0["flags"], 16) & bad):  # IORESOURCE_MEM
    86	        problems.append("BAR0 is not a >=16 MiB non-prefetchable memory BAR")
    87	    if b1 and int(b1["flags"], 16) & bad:
    88	        problems.append("BAR1 is disabled or unassigned")
    89	    if not b1 or b1["size"] < 1 << 30 or (int(b1["flags"], 16) & 0x102200) != 0x102200:
    90	        problems.append("BAR1 is not a >=1 GiB 64-bit prefetchable FB BAR")
    91	    sub = f"{rd(dev / 'subsystem_vendor')}:{rd(dev / 'subsystem_device')}"
    92	    checks["subsystem"] = sub
    93	    if sub != "0x10de:0x204b":
    94	        problems.append(f"subsystem {sub} is not the recorded 10de:204b")
    95	    hole = 1 << 37  # 128 GiB
    96	    need = sum(b["size"] for b in bars if int(b["flags"], 16) & 0x00100000)  # IORESOURCE_MEM_64
    97	    while hole < 2 * need:
    98	        hole <<= 1
    99	    checks["pci_hole64_bytes"] = hole
   100	    # Guest pieces.
   101	    kver = os.uname().release
   102	    vmlinuz = ROOT / "target/vm/vmlinuz"
   103	    vm_ok = vmlinuz.is_file() and vmlinuz.stat().st_size > 0
   104	    if vm_ok:
   105	        out = subprocess.run(["file", "-b", str(vmlinuz)], capture_output=True, text=True).stdout
   106	        vm_ok = f"version {kver} " in out
   107	    checks["guest_kernel"] = {"path": str(vmlinuz), "ok": vm_ok}
   108	    if not vm_ok:
   109	        problems.append(f"target/vm/vmlinuz missing or not {kver}")
   110	    # The guest archive (tools/blackwell/build_gb202_initramfs.sh) carries the module and
   111	    # the firmware itself; no 9p mounts are used.
   112	    built = rd(ROOT / "target/vm-gb202/module.sha256")
   113	    checks["archive"] = {"path": str(ARCHIVE), "exists": ARCHIVE.is_file(),
   114	                         "module_sha256": built, "level": rd(ROOT / "target/vm-gb202/level")}
   115	    if not ARCHIVE.is_file() or not built:
   116	        problems.append("GB202 guest archive missing (run tools/blackwell/build_gb202_initramfs.sh)")
   117	    ko = ROOT / "kernel-open/nvidia_rs.ko"
   118	    checks["module"] = {"path": str(ko), "sha256": sha256(ko)}
   119	    if built and checks["module"]["sha256"] != built:
   120	        problems.append("archive module differs from kernel-open/nvidia_rs.ko (rebuild the archive)")
   121	    if ARCHIVE.is_file():
   122	        # What the guest will really load: hash the members inside the compressed archive.
   123	        def member_bytes(name: str) -> bytes | None:
   124	            r = subprocess.run(["bash", "-o", "pipefail", "-c",
   125	                                f"gzip -dc '{ARCHIVE}' | cpio -i --quiet --to-stdout '{name}'"],
   126	                               capture_output=True)
   127	            return r.stdout if r.returncode == 0 and r.stdout else None
   128	
   129	        def member(name: str) -> str | None:
   130	            b = member_bytes(name)
   131	            return hashlib.sha256(b).hexdigest() if b is not None else None
   132	        if subprocess.run(["gzip", "-t", str(ARCHIVE)]).returncode != 0:
   133	            problems.append("archive is truncated or corrupt")
   134	        inner_ko = member("nvidia_rs.ko")
   135	        inner_fw = member("lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
   136	        checks["archive"].update(inner_module=inner_ko, inner_firmware=inner_fw)
   137	        if inner_ko != built:
   138	            problems.append("module inside the archive differs from its recorded digest")
   139	        if inner_fw != rd(ROOT / "target/vm-gb202/firmware.sha256"):
   140	            problems.append("firmware inside the archive differs from its recorded digest")
   141	        if rd(ROOT / "target/vm-gb202/gate") != "1":
   142	            problems.append("archived module is not a gate-enabled build")
   143	        try:
   144	            report = json.loads(rd(ROOT / "target/vm-gb202/audit-report.json") or "{}")
   145	        except ValueError:
   146	            report = {}
   147	        checks["archive"]["audited_module"] = report.get("module_sha256")
   148	        # The audit must have passed for the very module inside the archive.
   149	        if report.get("passed") is not True or not inner_ko or report.get("module_sha256") != inner_ko:
   150	            problems.append("no passing tools/check_kernel_module.py audit of the archived module")
   151	        init = member_bytes("init") or b""
   152	        # The level on the insmod line itself (1..8, not a prefix of a longer number).
   153	        m = re.search(rb"^elif insmod /nvidia_rs\.ko [^\n]*\bbringup=([1-8])(?![0-9])", init, re.M)
   154	        checks["archive"]["init_level"] = m.group(1).decode() if m else None
   155	    # The binary decides, not the source: the module carries NV_RS_R595_GB20X_GATE=<0|1>.
   156	    marker = subprocess.run(f"strings '{ko}' | grep -ao 'NV_RS_R595_GB20X_GATE=[01]' | head -1",
   157	                            shell=True, capture_output=True, text=True).stdout.strip()
   158	    checks["gate_in_module"] = marker or None
   159	    if marker != "NV_RS_R595_GB20X_GATE=1":
   160	        problems.append("kernel-open/nvidia_rs.ko is not a gate-enabled build")
   161	    checks["firmware"] = {"path": str(FW), "sha256": sha256(FW)}
   162	    if checks["firmware"]["sha256"] is None:
   163	        problems.append(f"{FW} missing")
   164	    checks["host_iommu_pt"] = "iommu=pt" in (rd(Path("/proc/cmdline")) or "")
   165	    return {"checks": checks, "problems": problems}
   166	
   167	
   168	def plan(gpu: str, pf: dict, level: int) -> list[str]:
   169	    if pf["problems"]:
   170	        # No executable handoff or launch steps while anything is unresolved.
   171	        return ["# NOT READY: resolve the problems above, rebuild the archive, rerun."]
    32	   - SigningMaterial, SecureBoot, ClockBoost, Cot (FSP response), TargetMask timeout
    71	- `reset_method` is `flr bus`.
    73	- Per the plan, the GPU must not go back to the stock driver before a verified reset.
    78	2. Verified function reset while still on vfio-pci:
    81	   echo 1 | sudo tee /sys/bus/pci/devices/0000:01:00.0/reset
    84	   It uses FLR, then bus reset. Check that it returns without error and that `dmesg` shows no AER or reset failure.
   106	5. Confirm with `nvidia-smi` that the card is visible with no "GPU requires reset" or Xid errors. Only then restart the desktop and the GPU jobs.
   108	**Fallback:** if the stock driver reports that the GPU needs a reset, or the probe fails, the reliable recovery is a full host reboot by the operator. FSP-booted GSP state is not always cleared by FLR. Do not retry the bind in a loop.
   193	| Kernel gate | Two `memset` lowerings caught by the module audit were fixed with field-wise / `black_box` resets. The audit passes with the gate on and off; the largest frame is 1000 B |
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
   176	#endif
   177	                    if (r == 0)
   178	                        break;
   179	                    if (r == -ENOSPC && requested > old_size) {
   180	                        clear_bit(requested, &sizes);
   181	                        if (sizes == 0)
   182	                            break;
   183	                        requested = fls(sizes) - 1;
   184	                        continue;
   185	                    }
   186	                    break;
   187	                }
   188	                pci_assign_unassigned_bus_resources(pdev->bus);
   189	                if ((pci_resource_flags(pdev, bar1) & IORESOURCE_UNSET) ||
   190	                    (pci_resource_flags(pdev, bar3) & IORESOURCE_UNSET)) {
   191	                    if (requested != old_size) {
   192	#if defined(NV_RS_PCI_RESIZE_EXCLUDE_BARS) || LINUX_VERSION_CODE >= KERNEL_VERSION(6, 19, 0) || defined(UTS_UBUNTU_RELEASE_ABI)
   193	                        (void)pci_resize_resource(pdev, bar1, old_size, 0);
   194	#else
   195	                        (void)pci_resize_resource(pdev, bar1, old_size);
   196	#endif
   197	                        pci_assign_unassigned_bus_resources(pdev->bus);
   198	                    }
   199	                }
   200	                pci_write_config_word(pdev, PCI_COMMAND, cmd);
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

exec
/bin/bash -lc 's=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; nl -ba "$s/generated/g_kernel_gsp_nvoc.c" | sed -n '"'1160,1179p;2051,2065p'; grep -n 'kgspHealthCheck_TU102' \""'$s/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c"; grep -nE '"'SetCurrentTime|sys_timer' src/nvidia/kernel/timer.rs | head -45; nl -ba src/nvidia/src/gpu/gsp_boot_r595/tests.rs | sed -n '1396,1418p'; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '732,754p'; nl -ba reports/blackwell-rtxpro6000-resume.md | sed -n '1,22p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1160	    }
  1161	
  1162	    // kgspHealthCheck -- halified (3 hals) body
  1163	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
  1164	    {
  1165	        pThis->__kgspHealthCheck__ = &kgspHealthCheck_86b752;
  1166	    }
  1167	    else
  1168	    {
  1169	        if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
  1170	        {
  1171	            pThis->__kgspHealthCheck__ = &kgspHealthCheck_86b752;
  1172	        }
  1173	        else
  1174	        {
  1175	            pThis->__kgspHealthCheck__ = &kgspHealthCheck_TU102;
  1176	        }
  1177	    }
  1178	
  1179	    // kgspDumpMailbox -- halified (3 hals) body
  2051	    }
  2052	    else
  2053	    {
  2054	        if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000007e0UL) ) ||
  2055	            ( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | T234D | T264D */ 
  2056	        {
  2057	            pThis->__kgspLoadAndExecuteHsBinary__ = &kgspLoadAndExecuteHsBinary_5baef9;
  2058	        }
  2059	        else
  2060	        {
  2061	            pThis->__kgspLoadAndExecuteHsBinary__ = &kgspLoadAndExecuteHsBinary_GA102;
  2062	        }
  2063	    }
  2064	
  2065	    // kgspRegRead -- virtual halified (3 hals) inherited (kflcn) base (kflcn) body
944:kgspHealthCheck_TU102
  1396	    }
  1397	}
  1398	
  1399	#[test]
  1400	fn fatal_events_before_init_done_are_reported_as_reset_required() {
  1401	    let script = vec![
  1402	        (event::FORCED_DRIVER_SHUTDOWN, 0, 0),
  1403	        (event::PMU_HALTED, 0, 0),
  1404	        (event::GSP_INIT_DONE, 0, 0),
  1405	    ];
  1406	    let mut r = rig(GspFirmwareChipFamily::Tu10x, 5, script);
  1407	    let mut b = SimBootstrap::default();
  1408	    let done = boot(&mut r, &mut b).unwrap();
  1409	    assert_eq!(done.reset_required_events, 2);
  1410	    assert_eq!(done.other_events, 0);
  1411	}
  1412	
  1413	#[test]
  1414	fn received_headers_are_not_rejected_on_version_or_signature() {
  1415	    // Stock never checks either field on receive; only the length bounds the payload.
  1416	    let mut r = booted_rig();
  1417	    let n = r
  1418	        .host
   732	pub fn issue_rpc_and_wait_r595<H: SequencerHost>(
   733	    host: &mut H,
   734	    q: &mut GspRpcQueue,
   735	    mem: &mut (impl QueueMem + ?Sized),
   736	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   737	    st: &mut R595Rpc,
   738	    function: u32,
   739	    payload: &[u8],
   740	    send_polls: u32,
   741	    reply_polls: u32,
   742	) -> Result<usize, NvStatus> {
   743	    if st.fatal {
   744	        return Err(NV_ERR_RESET_REQUIRED);
   745	    }
   746	    let seq = st.sequence;
   747	    st.sequence = st.sequence.wrapping_add(1);
   748	    send_rpc_r595(host, q, mem, elem, function, payload, seq, send_polls)
   749	        .map_err(map_send_error)?;
   750	    wait_reply_r595(host, q, mem, elem, st, function, seq, reply_polls)
   751	}
   752	
   753	/// `_issueRpcAndWaitLarge` with `bBidirectional` (`_issueRpcLarge`): `payload` goes out as
   754	/// one record or, when larger than one RPC, as a first record plus `CONTINUATION_RECORD`s,
     1	# RTX PRO 6000 Blackwell work — paused for the `iommu=pt` reboot (2026-12-02)
     2	
     3	## Status 2026-12-04 — VM validation unblocked
     4	
     5	- `target/vm/vmlinuz` supplied by the operator (verified: size, sha256, build string = running
     6	  kernel). Guest boots with `kho=off`; `guest`, `guest_iommu`, `result_gate` pass. Gate 28/29
     7	  (`test_native_compute` waits for an open-gpu-doc checkout).
     8	- GB202 preflight: only the gate-enabled build is missing, by design. The hardware attempt
     9	  needs its own approval (user + Muse, desktop handoff).
    10	
    11	## Status 2026-12-03 ~22:00 local — Codex round 6 addressed
    12	
    13	- Boot claim + separate recovery latch (checked before the firmware request), GFW/fuse/CC
    14	  admission before bus mastering, BME readback, validity checks on fuse/FB/CPUCTL, final
    15	  drain in reply waits, single clock-boost cleanup point, stricter VM tooling.
    16	- First hardware attempt: `python3 tools/blackwell/vfio_gb202_plan.py` (read-only) must say
    17	  READY apart from the gate; then build with `R595_GB20X_FSP_BOOT_ENABLED = true` only for
    18	  the approved session and follow its printed steps.
    19	
    20	## Status 2026-12-03 ~21:00 local — Codex rounds 4–5 addressed, round 6 running
    21	
    22	- Fixed since round 3: bus mastering before COT; never free after a possible COT without a

exec
/bin/bash -lc "s=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; grep -A63 -n '"'^kflcnWaitForHaltRiscv_GA102'"' \""'$s/src/kernel/gpu/falcon/arch/ampere/kernel_falcon_ga102.c"; nl -ba "$s/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c" | sed -n '"'942,1028p'; grep -R -n 'GspStatusQueueInit\\|GSP_QUEUE_ELEMENT_SIZE_MAX' src/nvidia/src/gpu/gsp_queues.rs | head; nl -ba \""'$s/generated/g_objtmr_nvoc.c" | sed -n '"'409,442p'; grep -A10 -n 'fn valid_reg_read' src/nvidia/src/gpu/gsp_boot_r595.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
277:kflcnWaitForHaltRiscv_GA102
278-(
279-    OBJGPU *pGpu,
280-    KernelFalcon *pKernelFlcn,
281-    NvU32 timeoutUs,
282-    NvU32 flags
283-)
284-{
285-    NV_STATUS status = NV_OK;
286-    RMTIMEOUT timeout;
287-
288-    gpuSetTimeout(pGpu, timeoutUs, &timeout, flags);
289-
290-    while (!FLD_TEST_DRF_NUM(_PRISCV, _RISCV, _CPUCTL_HALTED, 0x1,
291-                             kflcnRiscvRegRead_HAL(pGpu, pKernelFlcn, NV_PRISCV_RISCV_CPUCTL)))
292-    {
293-        status = gpuCheckTimeout(pGpu, &timeout);
294-        if (status == NV_ERR_TIMEOUT)
295-        {
296-            NV_PRINTF(LEVEL_ERROR, "Timeout waiting for RISC-V to halt\n");
297-            DBG_BREAKPOINT();
298-            break;
299-        }
300-        osSpinLoop();
301-    }
302-
303-    return status;
304-}
305-
306-/*!
307- * Read the IRQ status of the Falcon in RISC-V mode.
308- *
309- * @return IRQ status mask
310- */
311-NvU32
312-kflcnRiscvReadIntrStatus_GA102
313-(
314-    OBJGPU *pGpu,
315-    KernelFalcon *pKernelFlcn
316-)
317-{
318-    return (kflcnRegRead_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_IRQSTAT) &
319-            kflcnRiscvRegRead_HAL(pGpu, pKernelFlcn, NV_PRISCV_RISCV_IRQMASK) &
320-            kflcnRiscvRegRead_HAL(pGpu, pKernelFlcn, NV_PRISCV_RISCV_IRQDEST));
321-}
322-
323-/*!
324- * Function to read the ICD_CMD register.
325- */
326-NvU32 kflcnIcdReadCmdReg_GA102
327-(
328-    OBJGPU *pGpu,
329-    KernelFalcon *pKernelFlcn
330-)
331-{
332-    return kflcnRiscvRegRead_HAL(pGpu, pKernelFlcn, NV_PRISCV_RISCV_ICD_CMD);
333-}
334-
335-/*!
336- * Function to read the ICD_RDATA register pair.
337- */
338-NvU64 kflcnRiscvIcdReadRdata_GA102
339-(
340-    OBJGPU *pGpu,
   942	
   943	NvBool
   944	kgspHealthCheck_TU102
   945	(
   946	    OBJGPU *pGpu,
   947	    KernelGsp *pKernelGsp
   948	)
   949	{
   950	    KernelRc *pKernelRc = GPU_GET_KERNEL_RC(pGpu);
   951	    NvBool    bHealthy  = NV_TRUE;
   952	
   953	    // CrashCat is the primary reporting interface for GSP issues
   954	    KernelCrashCatEngine *pKernelCrashCatEng = staticCast(pKernelGsp, KernelCrashCatEngine);
   955	    if (kcrashcatEngineConfigured(pKernelCrashCatEng))
   956	    {
   957	        CrashCatEngine *pCrashCatEng = staticCast(pKernelCrashCatEng, CrashCatEngine);
   958	        CrashCatReport *pReport;
   959	
   960	        while ((pReport = crashcatEngineGetNextCrashReport(pCrashCatEng)) != NULL)
   961	        {
   962	            NvU64 errorId = 0;
   963	
   964	            // Watchdog timeouts do not have an XID associated with them
   965	            // as they are not considered as errors
   966	            if (crashcatReportIsWatchdog_HAL(pReport))
   967	            {
   968	                errorId = 0; 
   969	                pKernelGsp->bWatchdogReported = NV_TRUE;
   970	            }
   971	            else
   972	                errorId = GSP_ERROR;
   973	            
   974	            // only errors impact GSP-RM health. Timeouts are not considered as errors
   975	            if (kgspCrashCatReportImpactsGspRm(pReport) && !crashcatReportIsWatchdog_HAL(pReport))
   976	                bHealthy = NV_FALSE;
   977	
   978	            NV_PRINTF(LEVEL_ERROR,
   979	                "****************************** GSP-CrashCat Report *******************************\n");
   980	
   981	            kgspPrintGspBinBuildId(pGpu, pKernelGsp);
   982	
   983	            crashcatReportLog(pReport);
   984	
   985	            kgspPostCrashcatReportToNocat(pGpu, pKernelGsp, pReport, errorId);
   986	
   987	            objDelete(pReport);
   988	        }
   989	    }
   990	
   991	    if (!bHealthy)
   992	    {
   993	        NvBool bFirstFatal = !pKernelGsp->bFatalError;
   994	
   995	        pKernelGsp->bFatalError = NV_TRUE;
   996	
   997	        if (pKernelGsp->pRpc)
   998	        {
   999	            // Ideally we could have crashcat report and RPC history in the same NOCAT event. But for each NOCAT event
  1000	            // there is a size limit of 1k per event, and crashcat data/ rpc history each takes up like 700 bytes, so we have to create 2 events.
  1001	            // Technically both event are associated with the xid 120 report
  1002	            // Since any non-terminating NOCAT event after the first terminating event will be dropped,
  1003	            // we need to set a earlier time here than the Crashcat Nocat event for RPC history to be preserved in NOCAT
  1004	            kgspInitNocatData(pGpu, pKernelGsp, GSP_NOCAT_GSP_RPC_HISTORY);
  1005	            prbEncAddUInt32(&pKernelGsp->nocatData.nocatBuffer, GSP_XIDREPORT_XID, 120);
  1006	            kgspLogRpcDebugInfoToProtobuf(pGpu, pKernelGsp->pRpc, pKernelGsp, &pKernelGsp->nocatData.nocatBuffer);
  1007	            kgspPostNocatData(pGpu, pKernelGsp, pKernelGsp->pRpc->rpcHistory[pKernelGsp->pRpc->rpcHistoryCurrent].ts_start);
  1008	
  1009	            kgspLogRpcDebugInfo(pGpu, pKernelGsp->pRpc, GSP_ERROR, pKernelGsp->bPollingForRpcResponse);
  1010	        }
  1011	
  1012	        if (bFirstFatal)
  1013	        {
  1014	            if (pKernelRc != NULL)
  1015	            {
  1016	                krcRcAndNotifyAllChannels(pGpu, pKernelRc, GSP_ERROR, NV_TRUE);
  1017	            }
  1018	
  1019	            gpuMarkDeviceForReset(pGpu);
  1020	        }
  1021	
  1022	        gpuCheckEccCounts_HAL(pGpu);
  1023	
  1024	        NV_PRINTF(LEVEL_ERROR,
  1025	                  "**********************************************************************************\n");
  1026	
  1027	        if (pGpu->getProperty(pGpu, PDB_PROP_GPU_SUPPORTS_TDR_EVENT))
  1028	        {
   409	        {
   410	            pThis->__tmrServiceInterrupt__ = &tmrServiceInterrupt_GA100;
   411	        }
   412	    }
   413	    else
   414	    {
   415	        pThis->__tmrServiceInterrupt__ = &tmrServiceInterrupt_ac1694;
   416	    }
   417	
   418	    // tmrSetCurrentTime -- halified (5 hals) body
   419	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
   420	    {
   421	        pThis->__tmrSetCurrentTime__ = &tmrSetCurrentTime_ac1694;
   422	    }
   423	    else
   424	    {
   425	        if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
   426	        {
   427	            pThis->__tmrSetCurrentTime__ = &tmrSetCurrentTime_395e98;
   428	        }
   429	        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x20000000UL) ) ||
   430	                 ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000300UL) )) /* ChipHal: GB10B | GB20B | GB20C */ 
   431	        {
   432	            pThis->__tmrSetCurrentTime__ = &tmrSetCurrentTime_GB10B;
   433	        }
   434	        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x01f0ffe0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 */ 
   435	        {
   436	            pThis->__tmrSetCurrentTime__ = &tmrSetCurrentTime_GV100;
   437	        }
   438	        else
   439	        {
   440	            pThis->__tmrSetCurrentTime__ = &tmrSetCurrentTime_GH100;
   441	        }
   442	    }
579:pub const fn valid_reg_read(v: u32) -> bool {
580-    v != u32::MAX && (v & 0xfff0_0000) != 0xbad0_0000
581-}
582-
583-/// Idle-poll budgets (10 µs each) for [`unload_gsp_rm_r595`].
584-#[derive(Clone, Copy, Debug, PartialEq, Eq)]
585-pub struct R595UnloadPolls {
586-    pub send: u32,
587-    pub reply: u32,
588-    pub suspend: u32,
589-    pub halt: u32,

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_transport.rs | grep -E 'R595|non_wpr|frts_size|bootloader_code_offset|pmu_reserved_size'; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2484,2518p'; grep -R -n 'struct NotifyOpSharedSurface\\|} NotifyOpSharedSurface' /home/darask/src/open-gpu-kernel-modules-595.99.02/src | head; grep -nE 'physInst|gpuPhysInst|PRAMIN' kernel-open/nvidia/pci_adapter.c; grep -nE 'live|archived' target/vm-gb202/audit-report.json | cut -c1-80 | head; cat target/vm-gb202/level target/vm-gb202/gate" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   469	    if abi == GspAbiVersion::R595 {
   470	        // R595 uses `msgq` shared memory: `gsp_boot_r595::wait_for_rm_init_done_r595`.
   479	        GspAbiVersion::R580 | GspAbiVersion::R595 => MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES,
   485	            GspAbiVersion::R580 | GspAbiVersion::R595 => {
   579	    if abi == GspAbiVersion::R595 && profile.family == ArchFamily::Rubin {
   767	    if abi == GspAbiVersion::R595 && profile.family == ArchFamily::Rubin {
   774	    let bootloader = if abi == GspAbiVersion::R595 {
   779	    // R595: `kgspPrepareBootBinaryImage` requires the image and its descriptor, and the
   782	    if abi == GspAbiVersion::R595 {
   799	    // R595 `kgspGetFrtsSize_HAL`: `_b2b553` (0) on GA100, GB10B, GB20B and GB20C,
   801	    let frts_size: u64 = if abi == GspAbiVersion::R595
   811	    // R595 sizes the firmware heaps with 595's formula and per-chip HALs; the other ABIs
   813	    let (gsp_fw_heap_size, non_wpr_heap_size) = if abi == GspAbiVersion::R595 {
   830	                frts_size,
   835	                bootloader_code_offset: bootloader.map_or(0, |u| u64::from(u.code_offset)),
   840	                non_wpr_heap_size,
   853	            // R595: `kpmuReservedMemorySizeGet` — self-init PMU on GB100/GB102/GB11x and all
   855	            let pmu_reserved_size = if abi == GspAbiVersion::R595 {
   868	            // R595: `memdescGetSize(pSignatureMemdesc)`, the 256-byte aligned allocation.
   869	            let size_of_signature = if abi == GspAbiVersion::R595 {
   875	                pmu_reserved_size,
   880	                bootloader_code_offset: bootloader.map_or(0, |u| u64::from(u.code_offset)),
   885	                non_wpr_heap_size,
   887	                frts_size,
   954	    if abi == GspAbiVersion::R595 {
   955	        // R595 uses `msgq` shared memory: `gsp_boot_r595::execute_gsp_boot_r595`.
   975	        bootloader_code_offset: bootloader.map_or(0, |u| u.code_offset),
  1001	            GspAbiVersion::R580 | GspAbiVersion::R595 => send_rpc(
  1973	        prepare_gsp_boot(&elf, &cfg, &mut m, GspAbiVersion::R595).unwrap();
  1975	        assert_eq!(m.non_wpr_heap_size, 3 << 20);
  1976	        assert_eq!(m.pmu_reserved_size, 0x192_0000);
  1978	        assert_eq!(m.frts_size, 0x10_0000);
  1982	        assert_eq!(m.bootloader_code_offset, 61_952);
  1984	        // A truncated bootloader size is refused for R595.
  1987	            prepare_gsp_boot(&elf, &cfg, &mut GspFwWprMeta::zeroed(), GspAbiVersion::R595),
  1992	        assert_eq!(m580.pmu_reserved_size, 0x40_0000);
  2484	/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
  2485	/// page. No sysmem FRTS: `PF_KERNEL_ONLY` disables it. The params page points pointing at the WPR meta
  2486	/// (cached sysmem → coherent target) and the LibOS init args (uncached → non-coherent),
  2487	/// as `_kgspMemdescToDmaTarget` maps them. `regkeys` is 0: no CC, no NVLink encryption.
  2488	#[inline(never)]
  2489	fn prepare_r595_fsp_dma(
  2490	    ws: &mut GspWorkspace,
  2491	    dma: &mut LinuxDma,
  2492	    fw_family: GspFirmwareChipFamily,
  2493	) -> Result<(), i32> {
  2494	    use nv_rs_core::gpu::gsp_fsp::{GspDmaTarget, GspFmcBootParams};
  2495	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2496	    let image_alloc = (fmc.image.len() as u64).next_multiple_of(0x1000);
  2497	    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
  2498	    ws.r595_fmc_params = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2499	    let img = ws.r595_fmc_image.as_ref().ok_or(-12)?;
  2500	    unsafe { dma.write_backing(&img.backing, 0, fmc.image) }.map_err(|e| e.0)?;
  2501	    dma.flush_backing(&img.backing).map_err(|e| e.0)?;
  2502	    let wpr = ws.r595_wpr.as_ref().ok_or(-12)?.mapping.address;
  2503	    let libos = ws.r595_libos.as_ref().ok_or(-12)?.mapping.address;
  2504	    GspFmcBootParams {
  2505	        regkeys: 0,
  2506	        wpr_meta_target: GspDmaTarget::CoherentSystem,
  2507	        wpr_meta_size: 256, // sizeof(GspFwWprMeta)
  2508	        wpr_meta_offset: wpr,
  2509	        libos_args_target: GspDmaTarget::NoncoherentSystem,
  2510	        libos_args_offset: libos,
  2511	    }
  2512	    .encode(&mut ws.r595_fmc_params_page);
  2513	    let params = ws.r595_fmc_params.as_ref().ok_or(-12)?;
  2514	    unsafe { dma.write_backing(&params.backing, 0, &ws.r595_fmc_params_page) }.map_err(|e| e.0)?;
  2515	    dma.flush_backing(&params.backing).map_err(|e| e.0)?;
  2516	    Ok(())
  2517	}
  2518	
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h:294:typedef struct NotifyOpSharedSurface
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h:308:} NotifyOpSharedSurface;
1
1

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/dma_adapter.c | sed -n '105,168p'; grep -RnE 'void nv_rs_pci_device|struct device \\*nv_rs_pci_device|nv_rs_pci_is_removed\\(' kernel-open/nvidia/pci_adapter.c | tail -9; grep -nE 'R595|gsp_boot|confirmed reset' reports/blackwell-gb202-r595-attempt-1-analysis.md | tail -6; nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '4643,4696p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "grep -n 'ok\\|lock\\|spin' src/nvidia/kernel/gpu.rs | grep -n 'lock_register' | head; nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c | sed -n '520,558p'; nl -ba src/nvidia/src/gpu/gsp_fsp.rs | head -74; nl -ba src/nvidia/src/gpu/gsp_fsp.rs | sed -n '441,507p'; nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '49,89p'; grep -nEi 'timeout\\(|deadline|_GSP_BLOCK|secure' tools/blackwell/decode_r595_notes.py" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
332:    if (nv_rs_pci_is_removed(p)) { error = -ENODEV; goto unlock; }
349:    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
367:    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
395:    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
421:    if (nv_rs_pci_is_removed(p)) return -ENODEV;
436:    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
465:    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
502:    if (nv_rs_pci_is_removed(p)) return -ENODEV;
609:    if (nv_rs_pci_is_removed(p)) return -ENODEV;
21:| 0.4188 | `47530001 00000001` | stage 1: R595 boot entered (claim, latch and park-slot admission passed) |
36:3. **The post-INIT_DONE RPCs never ran.** Both `SET_GUEST_SYSTEM_INFO` and `GET_GSP_STATIC_INFO` print `4753002x` whether they succeed or fail. So `execute_gsp_boot_r595` itself returned an error, or a `?` before it did.
114:1. **Report the error, don't flatten it.** On every R595 failure path:
136:- it came inside `execute_gsp_boot_r595`;
150:- `execute_gsp_boot_r595_traced` and `R595Step` record the failing step.
190:| Boot events | `GspRpcQueue::rpc_diag` (`gsp_boot_r595::diag`) holds the unserviced LOAD_EXEC requests and the first `OS_ERROR_LOG`: Xid (`exceptType`), the previous Xid, and up to 64 bytes of `errString` (up to its NUL). These survive a timeout. The first `GSP_LOAD_EXEC_HS_BINARY` request's 80-byte `GspLoadExecHsBinaryParams` is also kept, as the input a GB202 port of `kgspLoadAndExecuteHsBinary_GA102` would need (GB202 binds the real handler and the real `kgspExecuteCoreResume_TU102`). Noted at `0x47530050..77` |
  4643	static NvBool
  4644	_kgspShouldRelaxGspInitLocking
  4645	(
  4646	    OBJGPU *pGpu
  4647	)
  4648	{
  4649	    NvU32 relaxGspInitLockingReg;
  4650	
  4651	    if (!RMCFG_FEATURE_PLATFORM_UNIX)
  4652	    {
  4653	        return NV_FALSE;
  4654	    }
  4655	
  4656	    Spdm *pSpdm = GPU_GET_SPDM(pGpu);
  4657	    if (pSpdm != NULL && pSpdm->getProperty(pSpdm, PDB_PROP_SPDM_ENABLED))
  4658	    {
  4659	        return NV_FALSE;
  4660	    }
  4661	
  4662	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_RELAXED_GSP_INIT_LOCKING, &relaxGspInitLockingReg) != NV_OK)
  4663	    {
  4664	        relaxGspInitLockingReg = NV_REG_STR_RM_RELAXED_GSP_INIT_LOCKING_DEFAULT;
  4665	    }
  4666	
  4667	    if ((relaxGspInitLockingReg == NV_REG_STR_RM_RELAXED_GSP_INIT_LOCKING_DEFAULT) ||
  4668	        (relaxGspInitLockingReg == NV_REG_STR_RM_RELAXED_GSP_INIT_LOCKING_ENABLE))
  4669	    {
  4670	        return NV_TRUE;
  4671	    }
  4672	
  4673	    return NV_FALSE;
  4674	}
  4675	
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

 exited 1 in 0ms:
18:507:    pub unsafe fn lock_register_io(&self) -> Result<LockedGpuRegisters, i32> {
   520	    NV_STATUS status = NV_OK;
   521	
   522	    if (size < (headerSize + sizeof(NVDM_PAYLOAD_COMMAND_RESPONSE)))
   523	    {
   524	        NV_PRINTF(LEVEL_ERROR, "Expected FSP command response, but packet is not big enough for payload. Size: 0x%0x\n", size);
   525	        return NV_ERR_INVALID_DATA;
   526	    }
   527	
   528	    pCmdResponse = (NVDM_PAYLOAD_COMMAND_RESPONSE *)&(pBuffer[1]);
   529	    NV_PRINTF(LEVEL_INFO, "Received FSP command response. Task ID: 0x%0x Command type: 0x%0x Error code: 0x%0x\n",
   530	              pCmdResponse->taskId, pCmdResponse->commandNvdmType, pCmdResponse->errorCode);
   531	
   532	    status = kfspErrorCode2NvStatusMap_HAL(pGpu, pKernelFsp, pCmdResponse->errorCode);
   533	    if (status == NV_OK)
   534	    {
   535	        NV_PRINTF(LEVEL_INFO, "Last command was processed by FSP successfully!\n");
   536	    }
   537	    else if (status != NV_ERR_OBJECT_NOT_FOUND && status != NV_ERR_INVALID_ARGUMENT)
   538	    {
   539	        NV_PRINTF(LEVEL_ERROR, "FSP response reported error. Task ID: 0x%0x Command type: 0x%0x Error code: 0x%0x\n",
   540	                pCmdResponse->taskId, pCmdResponse->commandNvdmType, pCmdResponse->errorCode);
   541	        kfspDumpDebugState_HAL(pGpu, pKernelFsp);
   542	    }
   543	
   544	    return status;
   545	}
   546	
   547	/*!
   548	 * @brief Configure EMEMC for RM's queue in FSP EMEM
   549	 *
   550	 * @param[in] pGpu       OBJGPU pointer
   551	 * @param[in] pKernelFsp KernelFsp pointer
   552	 * @param[in] offset     Offset to write to EMEMC in DWORDS
   553	 * @param[in] bAincw     Flag to set auto-increment on writes
   554	 * @param[in] bAincr     Flag to set auto-increment on reads
   555	 *
   556	 * @return NV_OK
   557	 */
   558	static NV_STATUS
     1	//! FSP (Foundation Security Processor) command channel and the GSP-FMC boot commands for
     2	//! GH100 and Blackwell, as bound for GB202 in 595.99.02.
     3	//!
     4	//! Source of truth: NVIDIA `open-gpu-kernel-modules` 595.99.02 —
     5	//! `src/nvidia/src/kernel/gpu/fsp/kern_fsp.c` (`kfspSendMessage`, `kfspReadMessage`,
     6	//! `kfspSendAndReadMessage_IMPL`), `fsp/arch/hopper/kern_fsp_gh100.c` (EMEM queue
     7	//! transport, MCTP/NVDM headers, response handling, GSP target-mask check),
     8	//! `fsp/arch/blackwell/kern_fsp_gb202.c` (`kfspWaitForSecureBoot_GB202`),
     9	//! `inc/kernel/gpu/fsp/kern_fsp_cot_payload.h`, `arch/nvalloc/common/inc/gsp/gspifpub.h`.
    10	//!
    11	//! GB202's HAL bindings (`g_kern_fsp_nvoc.c`): packet send/read and sizes are `_GB100`,
    12	//! which use the EMEM path below unless the `RmFspUseMnoc` registry key is set (it is not
    13	//! by default); headers, COT and responses are `_GH100`; secure-boot wait is `_GB202`.
    14	//! Register addresses therefore come from the GH100 headers the `_GH100` functions are
    15	//! compiled against, except `NV_THERM_I2CS_SCRATCH`, which is GB202's own.
    16	//! `tools/oracle_gsp_595.py` runs 595's own `kfspSendMessage` / `kfspReadMessage` (cut from
    17	//! the source) against the same simulated EMEM and compares the register traces.
    18	
    19	use super::gsp_queues::{copy_bytes_novec, zero_bytes_novec};
    20	use super::gsp_sequencer::SequencerHost;
    21	use nv_rs_abi::NvStatus;
    22	
    23	/// `NV_PFSP_EMEMC(FSP_EMEM_CHANNEL_RM)` (hopper/gh100 `dev_fsp_pri.h`).
    24	pub const NV_PFSP_EMEMC_RM: u32 = 0x008f_2ac0;
    25	/// `NV_PFSP_EMEMD(FSP_EMEM_CHANNEL_RM)`.
    26	pub const NV_PFSP_EMEMD_RM: u32 = 0x008f_2ac4;
    27	pub const NV_PFSP_QUEUE_HEAD_RM: u32 = 0x008f_2c00;
    28	pub const NV_PFSP_QUEUE_TAIL_RM: u32 = 0x008f_2c04;
    29	pub const NV_PFSP_MSGQ_HEAD_RM: u32 = 0x008f_2c80;
    30	pub const NV_PFSP_MSGQ_TAIL_RM: u32 = 0x008f_2c84;
    31	/// `NV_THERM_I2CS_SCRATCH` on GB202 (blackwell/gb202 `dev_therm.h`; GH100/GB100 use
    32	/// `0x200bc`). FSP writes `0xff` here when its boot is complete.
    33	pub const NV_THERM_I2CS_SCRATCH_GB202: u32 = 0x00ad_00bc;
    34	pub const FSP_BOOT_COMPLETE_SUCCESS: u32 = 0xff;
    35	/// `DRF_BASE(NV_PGSP) + NV_PFALCON_FALCON_HWCFG2`.
    36	pub const NV_PGSP_FALCON_HWCFG2: u32 = 0x0011_00f4;
    37	
    38	/// `FSP_EMEM_CHANNEL_RM_SIZE`: largest packet either way, bytes.
    39	pub const FSP_PACKET_BYTES: usize = 1024;
    40	const DWORDS_PER_EMEM_BLOCK: u32 = 64;
    41	const EMEMC_AINCW: u32 = 1 << 24;
    42	const EMEMC_AINCR: u32 = 1 << 25;
    43	
    44	pub const NVDM_TYPE_HULK: u8 = 0x11;
    45	pub const NVDM_TYPE_COT: u8 = 0x14;
    46	pub const NVDM_TYPE_FSP_RESPONSE: u8 = 0x15;
    47	pub const NVDM_TYPE_INFOROM: u8 = 0x17;
    48	pub const NVDM_TYPE_SMBPBI: u8 = 0x18;
    49	const MCTP_MSG_HEADER_TYPE_VENDOR_PCI: u32 = 0x7e;
    50	const MCTP_MSG_HEADER_VENDOR_ID_NV: u32 = 0x10de;
    51	/// `sizeof(MCTP_HEADER)` (packed: constBlob, msgType, vendorId).
    52	const MCTP_HEADER_BYTES: usize = 7;
    53	
    54	/// `nvstatuscodes.h` values used here.
    55	pub mod status {
    56	    use nv_rs_abi::NvStatus;
    57	    pub const GENERIC: NvStatus = NvStatus(0xffff);
    58	    pub const INSUFFICIENT_RESOURCES: NvStatus = NvStatus(0x1a);
    59	    pub const INVALID_ARGUMENT: NvStatus = NvStatus(0x1f);
    60	    pub const INVALID_DATA: NvStatus = NvStatus(0x25);
    61	    pub const INVALID_STATE: NvStatus = NvStatus(0x40);
    62	    pub const NOT_SUPPORTED: NvStatus = NvStatus(0x56);
    63	    pub const OBJECT_NOT_FOUND: NvStatus = NvStatus(0x57);
    64	    pub const TIMEOUT: NvStatus = NvStatus(0x65);
    65	}
    66	
    67	/// `kfspCreateMctpHeader_GH100`: SOM 31, EOM 30, SEQ 29:28, SEID 23:16.
    68	pub const fn mctp_header(som: bool, eom: bool, seid: u8, seq: u8) -> u32 {
    69	    ((som as u32) << 31) | ((eom as u32) << 30) | (((seq & 3) as u32) << 28) | ((seid as u32) << 16)
    70	}
    71	
    72	/// `kfspCreateNvdmHeader_GH100`: type 6:0, vendor 23:8, NVDM type 31:24.
    73	pub const fn nvdm_header(nvdm_type: u8) -> u32 {
    74	    MCTP_MSG_HEADER_TYPE_VENDOR_PCI
   441	pub const NV_PBUS0_FRTS_INSECURE_CONFIG: u32 = 0x1000 + 0x400 + 0x3f * 4;
   442	
   443	/// `kfspFrtsSysmemLocationProgram_GB100`: point FSP at the sysmem FRTS buffer.
   444	/// CONFIG = MEDIA_TYPE_SYSMEM (bit 16) | SIZE_4K (15:0).
   445	pub fn program_frts_sysmem_gb100(
   446	    h: &mut impl SequencerHost,
   447	    addr: u64,
   448	    size: u64,
   449	) -> Result<(), NvStatus> {
   450	    let pages = size >> 12;
   451	    if pages == 0 || pages > 0xffff {
   452	        return Err(status::INVALID_ARGUMENT);
   453	    }
   454	    h.write32(NV_PBUS0_FRTS_INSECURE_ADDR_LO32, addr as u32)?;
   455	    h.write32(NV_PBUS0_FRTS_INSECURE_ADDR_HI32, (addr >> 32) as u32)?;
   456	    h.write32(NV_PBUS0_FRTS_INSECURE_CONFIG, (1 << 16) | pages as u32)
   457	}
   458	
   459	/// `NVDM_PAYLOAD_COT` (`#pragma pack(1)`), as `kfspPrepareBootCommands_GH100` fills it.
   460	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   461	pub struct CotPayload<'a> {
   462	    /// `pKernelFsp->cotPayloadVersion`: 2 on GB10x/GB20x, 1 on GH100.
   463	    pub version: u16,
   464	    pub gsp_fmc_sysmem_offset: u64,
   465	    pub frts_sysmem_offset: u64,
   466	    pub frts_sysmem_size: u32,
   467	    /// Offset from the end of FB.
   468	    pub frts_vidmem_offset: u64,
   469	    pub frts_vidmem_size: u32,
   470	    /// FMC image hash (48 bytes), public key and signature from the FMC bindata.
   471	    pub hash384: &'a [u8],
   472	    pub public_key: &'a [u8],
   473	    pub signature: &'a [u8],
   474	    /// `GSP_FMC_BOOT_PARAMS` bus address (`kfspGetGspBootArgs`, GSP-RM mode).
   475	    pub gsp_boot_args_sysmem_offset: u64,
   476	}
   477	
   478	/// `sizeof(NVDM_PAYLOAD_COT)`.
   479	pub const COT_PAYLOAD_BYTES: usize = 2 + 2 + 8 + 8 + 4 + 8 + 4 + 48 + 384 + 384 + 8;
   480	
   481	impl CotPayload<'_> {
   482	    pub fn encode(&self, out: &mut [u8; COT_PAYLOAD_BYTES]) -> Result<(), NvStatus> {
   483	        if self.hash384.len() != 48 || self.public_key.len() > 384 || self.signature.len() > 384 {
   484	            return Err(status::INVALID_ARGUMENT);
   485	        }
   486	        zero_bytes_novec(out);
   487	        let mut o = 0usize;
   488	        let mut put = |b: &[u8], len: usize| {
   489	            copy_bytes_novec(&mut out[o..o + b.len()], b);
   490	            o += len;
   491	        };
   492	        put(&self.version.to_le_bytes(), 2);
   493	        put(&(COT_PAYLOAD_BYTES as u16).to_le_bytes(), 2);
   494	        put(&self.gsp_fmc_sysmem_offset.to_le_bytes(), 8);
   495	        put(&self.frts_sysmem_offset.to_le_bytes(), 8);
   496	        put(&self.frts_sysmem_size.to_le_bytes(), 4);
   497	        put(&self.frts_vidmem_offset.to_le_bytes(), 8);
   498	        put(&self.frts_vidmem_size.to_le_bytes(), 4);
   499	        put(self.hash384, 48);
   500	        put(self.public_key, 384);
   501	        put(self.signature, 384);
   502	        put(&self.gsp_boot_args_sysmem_offset.to_le_bytes(), 8);
   503	        Ok(())
   504	    }
   505	}
   506	
   507	/// `GSP_DMA_TARGET`.
    49	}
    50	
    51	/// Idle-poll budgets (10 µs each).
    52	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    53	pub struct Gb20xPolls {
    54	    /// `kfspWaitForSecureBoot_GB202`: 5 s.
    55	    pub secure_boot: u32,
    56	    pub fsp: FspPolls,
    57	    /// `kfspWaitForGspTargetMaskReleased_GH100` / lockdown release (`GPU_TIMEOUT_DEFAULT`).
    58	    pub target_mask: u32,
    59	    pub lockdown: u32,
    60	}
    61	
    62	impl Gb20xPolls {
    63	    pub const SILICON: Self = Self {
    64	        secure_boot: 500_000,
    65	        fsp: FspPolls::SILICON,
    66	        target_mask: 400_000,
    67	        lockdown: 400_000,
    68	    };
    69	}
    70	
    71	/// The GB20x FSP start. `pkt` is the 1 KiB FSP packet buffer, `cot` the COT staging area
    72	/// (kept out of the caller's stack frame).
    73	pub struct Gb20xFspBootstrap<'a> {
    74	    pub inp: Gb20xFspInputs<'a>,
    75	    pub pkt: &'a mut [u8; FSP_PACKET_BYTES],
    76	    pub cot: &'a mut [u8; COT_PAYLOAD_BYTES],
    77	    /// Set before the first register write, for the caller's teardown decision.
    78	    pub touched: bool,
    79	    /// Where and how the FSP start failed (zero while nothing failed).
    80	    pub diag: Gb20xDiag,
    81	    /// Set right before the COT is handed to FSP: from then on FSP/GSP-FMC may DMA from the
    82	    /// staged buffers, so they must not be freed without a confirmed halt or a reset.
    83	    pub cot_sent: bool,
    84	}
    85	
    86	/// The step that failed, for [`Gb20xDiag::stage`].
    87	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    88	#[repr(u8)]
    89	pub enum Gb20xStage {

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '296,349p'
nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '67,129p'
grep -nE 'GetMaxRpcSize|queueElementSizeMax|queueElementHdrSize' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c | head -25
grep -nE 'get.*Size|flags|init.*|sysTimer' src/nvidia/src/gpu/gsp_queues.rs | grep -E '595|state_monitor|normal_boot|GspArguments|queue_args' | head -35
nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '38,70p'
nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '5018,5068p'
ls -l target/validate-logs/live.log" in /mnt/6tb/nvdriver
 exited 2 in 0ms:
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
   326	    if (!value) return -EINVAL;
   327	    *value = 0;
   328	    if (!p || domain > INT_MAX || bus > 255 || slot > 31 || function > 7 ||
   329	        (offset & 3)) return -EINVAL;
   330	    if (offset > 0xffc) return -ERANGE;
   331	    mutex_lock(&p->access);
   332	    if (nv_rs_pci_is_removed(p)) { error = -ENODEV; goto unlock; }
   333	    target = pci_get_domain_bus_and_slot((int)domain, bus, PCI_DEVFN(slot, function));
   334	    if (!target) { error = -ENOENT; goto unlock; }
   335	    if (pci_dev_is_disconnected(target)) error = -ENODEV;
   336	    else if (pci_read_config_dword(target, offset, &result) != PCIBIOS_SUCCESSFUL)
   337	        error = -EIO;
   338	    else *value = result;
   339	    pci_dev_put(target);
   340	unlock:
   341	    mutex_unlock(&p->access);
   342	    return error;
   343	}
   344	static int nv_rs_pci_access(struct nv_rs_pci *p, u64 offset, u32 *value, bool write)
   345	{
   346	    int error = 0;
   347	    if (!p || !value || (offset & 3)) return -EINVAL;
   348	    mutex_lock(&p->access);
   349	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
    67	/// those two pages for the caller to place at `dma.libos_args` / `dma.rmargs`. The log
    68	/// buffers are prepared separately with `gsp_boot_args::init_log_buffer`.
    69	#[inline(never)]
    70	#[allow(clippy::too_many_arguments)]
    71	pub fn prepare_r595_boot_memory(
    72	    family: GspFirmwareChipFamily,
    73	    layout: &SharedQueueLayout,
    74	    dma: &R595BootDma,
    75	    gpu_instance: u32,
    76	    queue: &mut (impl QueueMem + ?Sized),
    77	    libos_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
    78	    rmargs_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
    79	    q: &mut GspRpcQueue,
    80	) -> Result<(), NvStatus> {
    81	    let base = dma.queue_block;
    82	    prepare_r595_boot_memory_paged(
    83	        family,
    84	        layout,
    85	        dma,
    86	        gpu_instance,
    87	        queue,
    88	        libos_page,
    89	        rmargs_page,
    90	        q,
    91	        &|i| base + i * RM_PAGE_SIZE,
    92	    )
    93	}
    94	
    95	/// [`prepare_r595_boot_memory`] for a queue block whose pages are not contiguous
    96	/// (`GspMsgQueuesInit` allows a non-contiguous `pQueueMemDesc`): `page_pa(i)` is the bus
    97	/// address of page `i`, and `dma.queue_block` must equal `page_pa(0)`.
    98	#[inline(never)]
    99	#[allow(clippy::too_many_arguments)]
   100	pub fn prepare_r595_boot_memory_paged(
   101	    family: GspFirmwareChipFamily,
   102	    layout: &SharedQueueLayout,
   103	    dma: &R595BootDma,
   104	    gpu_instance: u32,
   105	    queue: &mut (impl QueueMem + ?Sized),
   106	    libos_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
   107	    rmargs_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
   108	    q: &mut GspRpcQueue,
   109	    page_pa: &dyn Fn(u64) -> u64,
   110	) -> Result<(), NvStatus> {
   111	    let v = LibosVersion::for_family(family).ok_or(NvStatus::NOT_SUPPORTED)?;
   112	    if page_pa(0) != dma.queue_block {
   113	        return Err(NvStatus::INVALID_ARGUMENT);
   114	    }
   115	    if (queue.len() as u64) < layout.total_bytes() {
   116	        return Err(NvStatus::INVALID_ARGUMENT);
   117	    }
   118	    // Page table: one bus address per 4 KiB page, `pageTableEntryCount` entries.
   119	    for i in 0..u64::from(layout.page_table_entry_count) {
   120	        let pa = page_pa(i);
   121	        queue
   122	            .write((i * 8) as usize, &pa.to_le_bytes())
   123	            .ok_or(NvStatus::INVALID_ARGUMENT)?;
   124	    }
   125	    q.reset();
   126	    q.msgq
   127	        .tx_create(
   128	            queue,
   129	            layout.cmdq_offset() as usize,
73:    pRmQueueInfo->queueElementHdrSize = NV_OFFSETOF(GSP_MSG_QUEUE_ELEMENT, rpc);
75:    pRmQueueInfo->queueElementSizeMax = RM_PAGE_SIZE * 16;
97:        regStatusQueueSize = NV_MAX(pRmQueueInfo->queueElementSizeMax, regStatusQueueSize);
138:                   pMQI->queueElementSizeMax + msgqGetMetaSize();
150:    pMQI->pMetaData = (void *)((NvUPtr)pMQI->pCmdQueueElement + pMQI->queueElementSizeMax);
470:    NvU32      msgLen           = pMQI->queueElementHdrSize +
474:        (msgLen > pMQI->queueElementSizeMax))
499:                               (pCQE->elemCount * pMQI->queueElementSizeMin) - pMQI->queueElementHdrSize,
500:                               pSrc + pMQI->queueElementHdrSize,
503:                               pSrc + pMQI->queueElementHdrSize,
692:                                   (pMQI->queueElementHdrSize +
753:                               (nElements * pMQI->queueElementSizeMin) - pMQI->queueElementHdrSize,
754:                               ((NvU8*)pMQI->pCmdQueueElement) + pMQI->queueElementHdrSize,
758:                               ((NvU8*)pMQI->pCmdQueueElement) + pMQI->queueElementHdrSize,
771:    msgLen = pMQI->queueElementHdrSize + pMQI->pCmdQueueElement->rpc.length;
774:        (msgLen > pMQI->queueElementSizeMax))
    38	pub const RPC_RECV_TIMEOUT_US: u64 = 6_000_000;
    39	use nv_rs_abi::NvStatus;
    40	
    41	const NV_ERR_TIMEOUT: NvStatus = NvStatus(0x65);
    42	const RPC_OFF: usize = QUEUE_ELEMENT_HDR_SIZE as usize;
    43	const PAYLOAD_OFF: usize = RPC_OFF + RPC_HEADER_BYTES;
    44	/// Offset of an RPC payload in a received element.
    45	pub(crate) const PAYLOAD_OFF_PUB: usize = PAYLOAD_OFF;
    46	
    47	/// Bus addresses of the boot memory (all coherent sysmem).
    48	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    49	pub struct R595BootDma {
    50	    /// Bus address of the shared queue block's first page (`sharedMemPA` in RMARGS: the page
    51	    /// table GSP reads). With [`prepare_r595_boot_memory`] the block is contiguous; with
    52	    /// [`prepare_r595_boot_memory_paged`] each page has its own address.
    53	    pub queue_block: u64,
    54	    /// LibOS init-argument page (`LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX`).
    55	    pub libos_args: u64,
    56	    /// `RMARGS` page (`GSP_ARGUMENTS_CACHED`, 0x1000).
    57	    pub rmargs: u64,
    58	    /// Log buffers in `gsp_boot_args::log_regions` order; unused slots ignored.
    59	    pub logs: [u64; MAX_LOG_REGIONS],
    60	    /// 4 KiB RM state-monitor page (`kgspAllocRmStateMonitorBuffer`), 0 if none.
    61	    pub state_monitor: u64,
    62	}
    63	
    64	/// Fills the boot memory GSP-RM reaches through LibOS and sets up `q`, the CPU queue state
    65	/// (an out-parameter so the kernel can keep it in its heap workspace).
    66	/// `queue` is the zeroed shared block; `libos_page` / `rmargs_page` are the CPU images of
    67	/// those two pages for the caller to place at `dma.libos_args` / `dma.rmargs`. The log
    68	/// buffers are prepared separately with `gsp_boot_args::init_log_buffer`.
    69	#[inline(never)]
    70	#[allow(clippy::too_many_arguments)]
  5018	        //
  5019	        status = _kgspBootGspRm(pGpu, pKernelGsp, pGspFw, &gpusLockedMask, &bRetry);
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
ls: cannot access 'target/validate-logs/live.log': No such file or directory

exec
/bin/bash -lc "grep -n -A30 'pub fn request\\|pub const fn request' src/nvidia/src/gpu/gsp_rpc.rs | head -50
nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c | sed -n '470,532p;771,806p'
grep -n 'fn checksum32' src/nvidia/src/gpu/gsp_msgq.rs -A13
grep -n 'nv_rs_pci_host_info' kernel-open/nvidia/*.c
grep -n 'is_fatal_event' src/nvidia/src/gpu/gsp_boot_r595.rs -A3
grep -nE 'guest|kvm|Deadline|header' reports/codex-review-r595-round13.md | tail -7 | cut -c1-500" in /mnt/6tb/nvdriver
 succeeded in 0ms:
293:    pub const fn request(function: u32, payload_bytes: u32, sequence: u32, gfid: u32) -> Self {
294-        Self {
295-            header_version: RPC_HEADER_VERSION,
296-            signature: RPC_SIGNATURE,
297-            length: payload_bytes.saturating_add(RPC_HEADER_BYTES as u32),
298-            function,
299-            rpc_result: RPC_RESULT_SENTINEL,
300-            rpc_result_private: RPC_RESULT_SENTINEL,
301-            sequence,
302-            cpu_rm_gfid: gfid,
303-        }
304-    }
305-
306-    pub fn encode(&self, out: &mut [u8]) -> Result<(), Error> {
307-        if out.len() < RPC_HEADER_BYTES {
308-            return Err(Error::BufferTooSmall);
309-        }
310-        out[0..4].copy_from_slice(&self.header_version.to_le_bytes());
311-        out[4..8].copy_from_slice(&self.signature.to_le_bytes());
312-        out[8..12].copy_from_slice(&self.length.to_le_bytes());
313-        out[12..16].copy_from_slice(&self.function.to_le_bytes());
314-        out[16..20].copy_from_slice(&self.rpc_result.to_le_bytes());
315-        out[20..24].copy_from_slice(&self.rpc_result_private.to_le_bytes());
316-        out[24..28].copy_from_slice(&self.sequence.to_le_bytes());
317-        out[28..32].copy_from_slice(&self.cpu_rm_gfid.to_le_bytes());
318-        Ok(())
319-    }
320-
321-    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
322-        if bytes.len() < RPC_HEADER_BYTES {
323-            return Err(Error::BufferTooSmall);
--
459:    pub const fn request(command: u32, size: u32, sequence: u64, max_response_size: u32) -> Self {
460-        Self {
461-            command: command & GMCAPI_HEADER_COMMAND_ID_MASK,
462-            size,
463-            sequence,
464-            param: max_response_size,
465-        }
466-    }
467-
468-    pub const fn response(command: u32, size: u32, sequence: u64, status: u32) -> Self {
469-        Self {
470-            command: (command & GMCAPI_HEADER_COMMAND_ID_MASK)
471-                | GMCAPI_HEADER_COMMAND_FLAGS_RESPONSE,
472-            size,
473-            sequence,
474-            param: status,
475-        }
476-    }
   470	    NvU32      msgLen           = pMQI->queueElementHdrSize +
   471	                                  pMQI->pCmdQueueElement->rpc.length;
   472	
   473	    if ((msgLen < sizeof(GSP_MSG_QUEUE_ELEMENT)) ||
   474	        (msgLen > pMQI->queueElementSizeMax))
   475	    {
   476	        NV_PRINTF(LEVEL_ERROR, "Incorrect message length %u\n",
   477	            pMQI->pCmdQueueElement->rpc.length);
   478	        nvStatus = NV_ERR_INVALID_PARAM_STRUCT;
   479	        goto done;
   480	    }
   481	
   482	    // Make sure the queue element in our working space is zero padded for checksum.
   483	    if ((msgLen & 7) != 0)
   484	        portMemSet(pSrc + msgLen, 0, 8 - (msgLen & 7));
   485	
   486	    pCQE->seqNum    = pMQI->txSeqNum;
   487	    pCQE->elemCount = gspMsgQueueBytesToElements(msgLen, pMQI->queueElementSizeMin);
   488	    pCQE->checkSum  = 0; // The checkSum field is included in the checksum calculation, so zero it.
   489	
   490	    if (gpuIsCCFeatureEnabled(pGpu))
   491	    {
   492	        ConfidentialCompute *pCC = GPU_GET_CONF_COMPUTE(pGpu);
   493	
   494	        // Use sequence number as AAD.
   495	        portMemCopy((NvU8*)pCQE->aadBuffer, sizeof(pCQE->aadBuffer), (NvU8 *)&pCQE->seqNum, sizeof(pCQE->seqNum));
   496	
   497	        // We need to encrypt the full queue elements to obscure the data.
   498	        nvStatus = ccslEncryptWithRotationChecks(pCC->pRpcCcslCtx,
   499	                               (pCQE->elemCount * pMQI->queueElementSizeMin) - pMQI->queueElementHdrSize,
   500	                               pSrc + pMQI->queueElementHdrSize,
   501	                               (NvU8*)pCQE->aadBuffer,
   502	                               sizeof(pCQE->aadBuffer),
   503	                               pSrc + pMQI->queueElementHdrSize,
   504	                               pCQE->authTagBuffer);
   505	
   506	        if (nvStatus != NV_OK)
   507	        {
   508	            // Do not re-try if encryption fails.
   509	            NV_PRINTF(LEVEL_ERROR, "Encryption failed with status = 0x%x.\n", nvStatus);
   510	            if (nvStatus == NV_ERR_INSUFFICIENT_RESOURCES)
   511	            {
   512	                // We hit potential IV overflow, this is fatal.
   513	                NV_PRINTF(LEVEL_ERROR, "Fatal error detected in RPC encrypt: IV overflow!\n");
   514	                confComputeSetErrorState(pGpu, pCC);
   515	            }
   516	            return nvStatus;
   517	        }
   518	
   519	        // Now that encryption covers elements completely, include them in checksum.
   520	        pCQE->checkSum = _checkSum32(pSrc, pCQE->elemCount * pMQI->queueElementSizeMin);
   521	    }
   522	    else
   523	    {
   524	        pCQE->checkSum = _checkSum32(pSrc, msgLen);
   525	    }
   526	
   527	    if (pMQI->bErrorInjectionEnabled)
   528	    {
   529	        NvU32 *pData = (NvU32 *)pSrc;
   530	        *pData = 0xFFFFFFFF;
   531	    }
   532	
   771	    msgLen = pMQI->queueElementHdrSize + pMQI->pCmdQueueElement->rpc.length;
   772	
   773	    if ((msgLen < sizeof(GSP_MSG_QUEUE_ELEMENT)) ||
   774	        (msgLen > pMQI->queueElementSizeMax))
   775	    {
   776	        // The length is not valid.  If we are running without a fence,
   777	        // this could mean that the data is still in flight from the CPU.
   778	        NV_PRINTF(LEVEL_ERROR, "Incorrect message length %u\n",
   779	            pMQI->pCmdQueueElement->rpc.length);
   780	        nvStatus = NV_ERR_INVALID_PARAM_STRUCT;
   781	    }
   782	
   783	exit:
   784	    pMQI->rxSeqNum++;
   785	
   786	    nRet = msgqRxMarkConsumed(pMQI->hQueue, nElements);
   787	    if (nRet < 0)
   788	    {
   789	        NV_PRINTF(LEVEL_ERROR, "msgqRxMarkConsumed failed: %d\n", nRet);
   790	        nvStatus = NV_ERR_GENERIC;
   791	    }
   792	
   793	    return nvStatus;
   794	}
472:fn checksum32(buf: &[u8], len: usize) -> u32 {
473-    let mut x = 0u64;
474-    for w in buf[..len.div_ceil(8) * 8].as_chunks::<8>().0 {
475-        x ^= u64::from_le_bytes(*w);
476-    }
477-    ((x >> 32) as u32) ^ (x as u32)
478-}
479-
480-/// CPU side of the RM RPC queue pair (`MESSAGE_QUEUE_INFO` + its msgq handle).
481-#[derive(Clone, Copy, Debug)]
482-pub struct GspRpcQueue {
483-    pub msgq: MsgqEndpoint,
484-    pub tx_seq: u32,
485-    pub rx_seq: u32,
kernel-open/nvidia/pci_adapter.c:604:int nv_rs_pci_host_info(struct nv_rs_pci *p, struct nv_rs_host_pci_info *out)
kernel-open/nvidia/pci_adapter.c:661:int nv_rs_pci_host_info(struct nv_rs_pci *p, struct nv_rs_host_pci_info *out)
561:        f if is_fatal_event(f) => {
562-            done.reset_required_events = done.reset_required_events.saturating_add(1);
563-        }
564-        _ => done.other_events = done.other_events.saturating_add(1),
--
715:pub const fn is_fatal_event(function: u32) -> bool {
716-    function == event::PMU_HALTED || function == event::FORCED_DRIVER_SHUTDOWN
717-}
718-
--
882:                if is_fatal_event(rpc.function) {
883-                    st.fatal = true;
884-                    return Err(NV_ERR_RESET_REQUIRED);
885-                }
6954:| Instrumentation · Medium | **Park errno precedence is fixed for the executor failure.** `res.err().unwrap_or(-5)` preserves the mapped errno, although most `NvStatus` values still map to `EIO`. The raw-status note covers only an error returned by the traced executor. Post-init and unload fall outside `R595Step`, and unload failure takes precedence over an earlier post-init error in `res`. | [Snapshot call site](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2690) · [Errno mapping](/mn
6957:**Attempt 1 localizes to `execute_gsp_boot_r595` after the COT exchange returned success and before the post-init RPCs.** Stage 2 to Park was **0.807388 s** on the guest clock, including teardown. That rules out expiry of the configured host waits. It does allow firmware to return an error immediately, including a timeout status of its own. Park means halt was unconfirmed. It gives no evidence that the CPU reached the status queue. [Serial log, lines 447–456](/mnt/6tb/nvdriver/reports/black
6964:| 2 · High for attempt 1 | **The archived binary really did reject RPC version and signature.** I verified its SHA-256 against the attempt manifest and found the comparisons at `.text+0x98ae8` and `+0x98afb`. They use the stock *outbound* constants. Stock’s receive path checks the element and matches function/sequence without testing either constant. The new decoder removes a credible immediate rejection, but a successful second boot would leave that explanation unconfirmed. | [Archived mod
6966:| 4 · Medium | **A genuine GSP-RM initialization failure fits equally well in time.** Stock also propagates nonzero `INIT_DONE.rpc_result`. Rust adds a one-byte payload minimum for successful INIT_DONE. One concrete upstream difference is the boot system-info payload: several PCIe, chipset and platform fields are fixed at zero where stock supplies host values. The log does not implicate any particular field. | [Rust INIT_DONE](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:442) · [Ru
6968:| Excluded as a fast exit | **Report candidate C is incorrect.** `link_status_queue_r595` swallows *every* `rx_link` error and retries for 400,000 × 10 µs. The extra alignment/range guard can cause a later link timeout. It cannot directly return a malformed-header error in 0.807 s. Stock also retries, but logs the final link reason and checks GSP health between attempts. | [Rust retry loop](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:335) · [Extra bounds check](/mnt/6tb/nvdriver/s
6970:| Instrumentation · High | **Notes `0x47530030..3d` identify the executor step and raw status, but the header is shared TX/RX scratch.** At link failure or an empty receive it can still contain `SET_REGISTRY`. After earlier events it can contain an already-consumed record. `0x38` is the **element** sequence. RPC sequence, signature, expected RX sequence, computed checksum, queue pointers and `FALCON_OS` are absent. Separate failures collapse to `INVALID_DATA`. | [Snapshot layout](/mnt/6tb/n
6972:| Instrumentation · Medium | **Park errno precedence is fixed for the executor failure.** `res.err().unwrap_or(-5)` preserves the mapped errno, although most `NvStatus` values still map to `EIO`. The raw-status note covers only an error returned by the traced executor. Post-init and unload fall outside `R595Step`, and unload failure takes precedence over an earlier post-init error in `res`. | [Snapshot call site](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2690) · [Errno mapping](/mn

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '600,664p'
nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h | sed -n '288,310p'
grep -n -E 'phys|dma|offset|RMARGS' src/nvidia/src/gpu/gsp_boot_args.rs | tail -26
ls -la target/blackwell | head -25
nl -ba tools/blackwell/decode_r595_notes.py | sed -n '49,91p'
nl -ba reports/blackwell-gb202-r595-attempt-1-analysis.md | sed -n '13,29p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   600	#include <linux/vgaarb.h>
   601	#ifdef CONFIG_X86
   602	#include <asm/hypervisor.h>
   603	#endif
   604	int nv_rs_pci_host_info(struct nv_rs_pci *p, struct nv_rs_host_pci_info *out)
   605	{
   606	    struct pci_dev *d;
   607	    u32 v = 0;
   608	    if (!p || !out) return -EINVAL;
   609	    if (nv_rs_pci_is_removed(p)) return -ENODEV;
   610	    d = p->pdev;
   611	    memset(out, 0, sizeof(*out));
   612	    /* nv->bars[NV_GPU_BAR_INDEX_{REGS,FB,IMEM}].cpu_address as nv_pci_probe fills them:
   613	     * REGS is the first valid memory BAR; FB and IMEM are the following valid memory BARs
   614	     * from OS BAR 1 on (a 64-bit BAR's upper half is empty, hence invalid, and skipped;
   615	     * I/O BARs are skipped). NV_PCI_RESOURCE_VALID: non-zero start and size. */
   616	    {
   617	        u64 *dst[3] = { &out->bar0, &out->bar1, &out->bar2 };
   618	        unsigned int i, j = 0;
   619	#define NV_RS_BAR_OK(n) (pci_resource_start(d, n) != 0 && pci_resource_len(d, n) != 0 && \
   620	                         (pci_resource_flags(d, n) & PCI_BASE_ADDRESS_SPACE) == \
   621	                             PCI_BASE_ADDRESS_SPACE_MEMORY)
   622	        for (i = 0; i < PCI_STD_NUM_BARS; i++) {
   623	            if (NV_RS_BAR_OK(i)) {
   624	                out->bar0 = pci_resource_start(d, i);
   625	                break;
   626	            }
   627	        }
   628	        for (i = 0, j = 0; i < PCI_STD_NUM_BARS && j < 3; i++) {
   629	            if (j == 0) { j++; continue; } /* REGS slot, as in nv_pci_probe */
   630	            if (NV_RS_BAR_OK(i))
   631	                *dst[j++] = pci_resource_start(d, i);
   632	        }
   633	#undef NV_RS_BAR_OK
   634	    }
   635	    out->bar0_is_64bit = !!(pci_resource_flags(d, 0) & PCI_BASE_ADDRESS_MEM_TYPE_64);
   636	    out->max_user_va = TASK_SIZE;
   637	    out->page_size = PAGE_SIZE;
   638	    out->domain = pci_domain_nr(d->bus);
   639	    out->bus = d->bus->number;
   640	    out->slot = PCI_SLOT(d->devfn);
   641	    out->vendor = d->vendor;
   642	    out->device = d->device;
   643	    out->subsystem_vendor = d->subsystem_vendor;
   644	    out->subsystem_device = d->subsystem_device;
   645	    out->revision = d->revision;
   646	    if (pcie_capability_read_dword(d, PCI_EXP_LNKCAP, &v) == 0) out->link_cap = v;
   647	    v = 0;
   648	    /* NV_PF0_DEVICE_CONTROL_2 is the DEVCTL2/DEVSTA2 dword. */
   649	    if (pcie_capability_read_dword(d, PCI_EXP_DEVCTL2, &v) == 0) out->device_control2 = v;
   650	    v = 0;
   651	    /* pcie_has_flr() is not exported; its core test is DEVCAP.FLR. */
   652	    if (pcie_capability_read_dword(d, PCI_EXP_DEVCAP, &v) == 0)
   653	        out->flr_supported = !!(v & PCI_EXP_DEVCAP_FLR);
   654	    out->is_primary = (vga_default_device() == d);
   655	#ifdef CONFIG_X86
   656	    out->kvm_guest = hypervisor_is_type(X86_HYPER_KVM);
   657	#endif
   658	    return 0;
   659	}
   660	#else
   661	int nv_rs_pci_host_info(struct nv_rs_pci *p, struct nv_rs_host_pci_info *out)
   662	{
   663	    (void)p; (void)out;
   664	    return -ENODEV;
   288	#define GSP_NOTIFY_OP_TOGGLE_FAULT_ON_PREFETCH_VALID_ARGC             1
   289	#define GSP_NOTIFY_OP_TOGGLE_FAULT_ON_PREFETCH_EN_ARGIDX              0
   290	// Always keep this as the last defined value
   291	#define GSP_NOTIFY_OP_OPCODE_MAX                                      3
   292	#define GSP_NOTIFY_OP_NO_ARGUMENTS                                    0
   293	#define GSP_NOTIFY_OP_MAX_ARGUMENT_COUNT                              1
   294	typedef struct NotifyOpSharedSurface
   295	{
   296	    NvU32 inUse;                                    // 0 - signals free, 1 - signals busy
   297	                                                    // An atomic swap is issued in a loop over this field from the
   298	                                                    // KernelRM side to synchronize access to the shared notify op resource.
   299	                                                    // Once the operation finishes the exiting thread flips the value back to 0.
   300	    NvU32 seqNum;                                   // Read by KernelRM; Written by GSP. Provides synchronization so the
   301	                                                    // requester knows when the operation is finished by GSP.
   302	    NvU32 opCode;                                   // Written by KernelRM; Read by GSP. Specifies the operation to be performed.
   303	    NvU32 status;                                   // Read by KernelRM; Written by GSP. Specifies the status of the operation.
   304	                                                    // Becomes valid for the current operation after seqNum is incremented.
   305	    NvU32 argc;                                     // Written by KernelRM; Read by GSP. Specifies the number of arguments.
   306	    NvU32 args[GSP_NOTIFY_OP_MAX_ARGUMENT_COUNT];   // Written by KernelRM; Read by GSP. Contains a list of NvU32 args used
   307	                                                    // by the operation.
   308	} NotifyOpSharedSurface;
   309	
   310	/*!
16://! then `RMARGS` (the page holding `GSP_ARGUMENTS_CACHED`, see `gsp_queues`).
25:/// Size of the `RMARGS` allocation (`kgspAllocBootArgs_TU102`: 0x1000).
26:pub const RMARGS_BYTES: u64 = 0x1000;
147:/// Number of init arguments: the log buffers plus `RMARGS`.
192:        *b"RMARGS\0\0",
194:        RMARGS_BYTES,
239:        assert_eq!(u64_at(8 * 32), encode_libos_id8(b"RMARGS"));
241:        assert_eq!(u64_at(8 * 32 + 16), RMARGS_BYTES);
total 96
drwxrwxr-x  2 darask darask  4096 Dec  3 06:02 .
drwxrwxr-x 29 darask darask  4096 Dec  4 07:47 ..
-rwxrwxr-x  1 darask darask 16840 Dec  3 06:02 gpu_busy
-rwxrwxr-x  1 darask darask 21648 Dec  3 05:59 h2d_sweep
-rwxrwxr-x  1 darask darask 39592 Dec  2 10:56 llm_driver_bench
-rw-rw-r--  1 darask darask  1500 Dec  2 10:56 llm_kernels.ptx
    49	        if k == 0x47530001:  # stages repeat legitimately; keep them in order
    50	            order.append(v)
    51	        if k == 0x47530005:  # unload status, then teardown verdict (dead000x)
    52	            unload.append(v)
    53	        notes.setdefault(k, v)
    54	    print("stages:", order)
    55	    print("unload result / teardown verdict notes (0x47530005):",
    56	          " ".join(f"0x{v:08x}" for v in unload))
    57	    for k, label in [(0x47530002, "fw family"), (0x47530003, "fw size/err"),
    58	                     (0x47530023, "guest-info version (major<<8|minor)"),
    59	                     (0x47530020, "static info: FB MiB"),
    60	                     (0x47530021, "static info: hInternalClient"),
    61	                     (0x47530022, "POST-INIT FAILURE status (primary boot error)"),
    62	                     (0x47530006, "unload state (b0 halted, b1 suspended)")]:
    63	        if k in notes:
    64	            print(f"{label}: 0x{notes[k]:08x}")
    65	    snap = [notes.get(0x47530030 + i) for i in range(len(SNAPSHOT))]
    66	    if snap[0] is not None:
    67	        print("-- R595 failure snapshot --")
    68	        for name, v in zip(SNAPSHOT, snap):
    69	            if v is None:
    70	                continue
    71	            extra = ""
    72	            if name == "step":
    73	                extra = STEPS.get(v, "?")
    74	            elif name in ("rpc.function",) or name.startswith("rx_hist"):
    75	                extra = FUNCS.get(v, "")
    76	            elif name == "last_rx_reject" and v:
    77	                extra = f"{REJECT.get(v >> 24, '?')}, elemCount {(v >> 16) & 0xff}, seq {v & 0xffff}"
    78	            elif name == "load_exec" and v:
    79	                extra = f"{v >> 16} request(s), last {FUNCS.get(v & 0xffff, hex(v & 0xffff))}"
    80	            print(f"  {name:22} 0x{v:08x} {extra}")
    81	    ev = [notes.get(0x47530050 + i) for i in range(40)]
    82	    if any(w is not None for w in ev):
    83	        print("-- boot events --")
    84	        fmt = lambda w: "missing" if w is None else str(w)
    85	        print(f"  load_exec 0x{ev[0] or 0:08x}, OS_ERROR_LOG count {fmt(ev[1])}, "
    86	              f"exceptType/Xid {fmt(ev[2])}, prev Xid {fmt(ev[3])}")
    87	        text = b""
    88	        complete = True
    89	        for w in ev[4:20]:
    90	            if w is None:
    91	                complete = False
    13	
    14	## Timeline (guest clock)
    15	
    16	Each note was printed twice: once on the console, then again by the init script's `dmesg` grep. There was one open.
    17	
    18	| t (s) | note | meaning |
    19	|---|---|---|
    20	| 0.4188 | `47530002 00000009` | firmware family 9 (GB20x path) |
    21	| 0.4188 | `47530001 00000001` | stage 1: R595 boot entered (claim, latch and park-slot admission passed) |
    22	| 0.4632 | `47530003 0457f7f0` | `gsp_ga10x.bin` loaded, 72,875,504 bytes |
    23	| 3.6391 | `47530001 00000002` | stage 2: all DMA staging done and the WPR meta written. Before this point the run also passed admission (GFW/secure boot, production fuse, CC off), bus mastering, the clock-boost CAPS query, WPR2-down and the FB-size read |
    24	| 4.4465 | `47530005 dead0001` | teardown chose **Park**: COT was sent and HALTED was not observed. The open returned -EIO |
    25	
    26	These notes are absent: `4753001x` (GB20x diagnostics), `4753002x` (static info) and `47530005 dead0002` (clock-boost disable failure).
    27	
    28	## What this proves about the failure point
    29	

codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **Attempt 2 can re-enable stale DMA.** Attempt 1 parked the buffers without observing HALTED. A fresh guest loses that recovery latch and enables PCI bus mastering before checking WPR2. If GSP survived the guest boundary, it could DMA into reused guest pages. With the recorded VFIO type1 isolation, I found no path to arbitrary host RAM and no evidence of a host hang or permanent reset failure. `flr bus` lists available methods; it does not establish recovery. | [Attempt 1 state:70](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-1-analysis.md:70), [guest-local latch:1714](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1714), [BME enable:2601](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2601), [WPR2 check:2628](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2628) | Require verified recovery from attempt 1 before reassignment. Move the read-only WPR2 check ahead of BME and restore BME on pre-COT errors. |
| High | **`GSP_LOAD_EXEC_HS_BINARY` can block `INIT_DONE`.** GB202 stock services the request and resumes RISC-V. Rust records its parameters and keeps polling. If firmware requests that service, the six-second wait can expire with GSP still suspended. Attempt 1’s notes do not establish whether it requested it. | [Rust handler:549](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:549), [stock HAL binding:2061](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.c:2061), [stock service:324](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_falcon_ga102.c:324) | Implement the stock HS service and verify the request-through-resume sequence offline. |
| High | **Failure reporting can itself access a masked GSP.** A COT or target-mask failure triggers mailbox and CPUCTL reads. The outer snapshot repeats those reads before printing even the step and status. Stock explicitly warns that MAILBOX0 is inaccessible while FSP owns the target mask. A stalled BAR read can therefore suppress the primary diagnosis. | [Failure capture:131](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:131), [snapshot reads:1065](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:1065), [note ordering:2461](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2461), [stock access constraint:510](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:510) | Emit step and status first. Until target-mask release is confirmed, capture FSP-accessible evidence and mark GSP registers unavailable. |
| Medium | **Firmware health is lost across the boot wait.** Stock checks GSP health while linking and draining. Rust can turn a firmware crash into a generic timeout. If a fatal event is followed by successful `INIT_DONE`, Rust latches recovery but initializes `rpc.fatal` to `false`, permitting post-init and unload RPCs. | [Stock link check:382](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:382), [stock drain check:1884](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1884), [Rust link retry:335](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:335), [fatal-state handoff:2737](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2737) | Preserve fatal state across `INIT_DONE`, suppress further sends once fatal, and surface the stock health verdict during queue waits. |
| Medium | **A pre-boot input still differs from stock.** Stock synchronizes GPU time after GFW boot and passes `sysTimerOffsetNs` to GSP-RM. Rust skips synchronization and sends zero. This is an offline-fixable difference consumed during boot. Its role in attempt 1 is unproven. | [Stock initialization:4948](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4948), [stock payload:4509](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4509), [Rust payload:245](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:245) | Port the GB202 timer initialization, including its FSP workaround condition, and verify the encoded offset against stock. |
| Medium | **Failure notes do not cover every exit.** Returned executor errors, including link and `INIT_DONE` timeouts, reach the snapshot. Allocation, the **first** secure-boot timeout, BME failure and WPR preparation bypass it. Post-init errors have `0x47530022`; unload has a combined result and two state bits. A failed clock-cleanup lock emits nothing, and stage 3 precedes final retirement, which can still fail with `dead0003`. | [Preparation:2563](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2563), [admission timeout:2588](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2588), [snapshot boundary:2710](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2710), [unload result:667](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:667), [stage 3:2827](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2827), [cleanup lock:2844](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2844), [retire failure:2212](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2212) | Emit a terminal phase and raw status for every returned failure. Record unload RPC, suspend, halt and cleanup outcomes separately. Emit final success after retirement. |
| Low | **The decoder can report stale FSP fields.** The parser rejects a short response, but the diagnostic helper later trusts the type byte in the reused packet buffer. A short or partial response can therefore acquire a plausible task, command or error from the preceding request. | [Length check:355](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_fsp.rs:355), [diagnostic extraction:371](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_fsp.rs:371), [stock parser:522](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:522) | Capture the response fields after validating packet type and length. Emit an explicit unavailable value on transport or parse failure. |

**NO-GO for the single attempt with `8fb4246c`.**
tokens used
171,269
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **Attempt 2 can re-enable stale DMA.** Attempt 1 parked the buffers without observing HALTED. A fresh guest loses that recovery latch and enables PCI bus mastering before checking WPR2. If GSP survived the guest boundary, it could DMA into reused guest pages. With the recorded VFIO type1 isolation, I found no path to arbitrary host RAM and no evidence of a host hang or permanent reset failure. `flr bus` lists available methods; it does not establish recovery. | [Attempt 1 state:70](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-1-analysis.md:70), [guest-local latch:1714](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1714), [BME enable:2601](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2601), [WPR2 check:2628](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2628) | Require verified recovery from attempt 1 before reassignment. Move the read-only WPR2 check ahead of BME and restore BME on pre-COT errors. |
| High | **`GSP_LOAD_EXEC_HS_BINARY` can block `INIT_DONE`.** GB202 stock services the request and resumes RISC-V. Rust records its parameters and keeps polling. If firmware requests that service, the six-second wait can expire with GSP still suspended. Attempt 1’s notes do not establish whether it requested it. | [Rust handler:549](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:549), [stock HAL binding:2061](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.c:2061), [stock service:324](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_falcon_ga102.c:324) | Implement the stock HS service and verify the request-through-resume sequence offline. |
| High | **Failure reporting can itself access a masked GSP.** A COT or target-mask failure triggers mailbox and CPUCTL reads. The outer snapshot repeats those reads before printing even the step and status. Stock explicitly warns that MAILBOX0 is inaccessible while FSP owns the target mask. A stalled BAR read can therefore suppress the primary diagnosis. | [Failure capture:131](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:131), [snapshot reads:1065](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:1065), [note ordering:2461](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2461), [stock access constraint:510](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:510) | Emit step and status first. Until target-mask release is confirmed, capture FSP-accessible evidence and mark GSP registers unavailable. |
| Medium | **Firmware health is lost across the boot wait.** Stock checks GSP health while linking and draining. Rust can turn a firmware crash into a generic timeout. If a fatal event is followed by successful `INIT_DONE`, Rust latches recovery but initializes `rpc.fatal` to `false`, permitting post-init and unload RPCs. | [Stock link check:382](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:382), [stock drain check:1884](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1884), [Rust link retry:335](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:335), [fatal-state handoff:2737](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2737) | Preserve fatal state across `INIT_DONE`, suppress further sends once fatal, and surface the stock health verdict during queue waits. |
| Medium | **A pre-boot input still differs from stock.** Stock synchronizes GPU time after GFW boot and passes `sysTimerOffsetNs` to GSP-RM. Rust skips synchronization and sends zero. This is an offline-fixable difference consumed during boot. Its role in attempt 1 is unproven. | [Stock initialization:4948](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4948), [stock payload:4509](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4509), [Rust payload:245](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:245) | Port the GB202 timer initialization, including its FSP workaround condition, and verify the encoded offset against stock. |
| Medium | **Failure notes do not cover every exit.** Returned executor errors, including link and `INIT_DONE` timeouts, reach the snapshot. Allocation, the **first** secure-boot timeout, BME failure and WPR preparation bypass it. Post-init errors have `0x47530022`; unload has a combined result and two state bits. A failed clock-cleanup lock emits nothing, and stage 3 precedes final retirement, which can still fail with `dead0003`. | [Preparation:2563](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2563), [admission timeout:2588](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2588), [snapshot boundary:2710](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2710), [unload result:667](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:667), [stage 3:2827](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2827), [cleanup lock:2844](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2844), [retire failure:2212](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2212) | Emit a terminal phase and raw status for every returned failure. Record unload RPC, suspend, halt and cleanup outcomes separately. Emit final success after retirement. |
| Low | **The decoder can report stale FSP fields.** The parser rejects a short response, but the diagnostic helper later trusts the type byte in the reused packet buffer. A short or partial response can therefore acquire a plausible task, command or error from the preceding request. | [Length check:355](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_fsp.rs:355), [diagnostic extraction:371](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_fsp.rs:371), [stock parser:522](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:522) | Capture the response fields after validating packet type and length. Emit an explicit unavailable value on transport or parse failure. |

**NO-GO for the single attempt with `8fb4246c`.**
