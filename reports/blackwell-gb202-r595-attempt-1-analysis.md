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
