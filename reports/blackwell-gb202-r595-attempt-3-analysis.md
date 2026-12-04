# GB202 R595 attempt 3: analysis (2026-12-04)

Run details:
- Approved at 13:24 JST. The operator ran `run-attempt.sh`.
- Module `a30dda73…`: the attempt-2 build plus the oracle-driven `GspSystemInfo` fixes
  (`reports/blackwell-gb202-oracle-analysis.md`).
- Same guest as before. QEMU rc 0.
- `vfio_gb202_plan.py --score`: **FAIL**.

Logs:
- This run: `reports/blackwell-gb202-r595-attempt-serial.log`
- Attempt 2: `reports/blackwell-gb202-r595-attempt-2-serial.log`

## Result: identical to attempt 2

| Evidence | Attempt 2 | Attempt 3 |
|---|---|---|
| Stages | 1, 2 | 1, 2 |
| FSP COT response | type 0x15, cmd 0x14, errorCode 0 | same |
| GSP-FMC / RISC-V | FMC_ERROR 0, MAILBOX0 0, CPUCTL 0x180 (active) | same |
| Status queue | 6 records: `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | same |
| INIT_DONE `rpc_result` | **0x40** (`NV_ERR_INVALID_STATE`) | **0x40** |
| Rejects / `OS_ERROR_LOG` / `LOAD_EXEC` | none | none |
| Exit | `47530007 00050005` (boot phase, −EIO), `dead0001` (parked) | same |

The `GspSystemInfo` fixes changed nothing observable. Those fields were real divergences from
stock, and they are now byte-identical with stock (927 of 944 bytes compared independently).
But they were not what GSP-RM rejected, or not the only thing.

## What is now known to be equal to stock in this guest

- **Every init RPC GSP-RM receives:**
  - `GSP_SET_SYSTEM_INFO` (oracle byte test)
  - `SET_REGISTRY` (1454 bytes identical, same order)
  - both element headers and RPC headers (version `0x03000000`, signature, `rpc_result` and
    `rpc_result_private` sentinel `0xffffffff`, seq 0 then 1, one element each)
- **`GspFwWprMeta`:** identical apart from the image-derived sizes, which match for the real
  firmware.
- **The guest itself:** stock initialises GSP-RM there (oracle `open_ok`, INIT_DONE 0).

## What is not yet compared (Codex round 27, R6)

These are inputs GSP-RM reads directly from memory rather than from queue messages. The oracle
patch did not capture them:

1. `GSP_ARGUMENTS_CACHED` (RMARGS): message-queue init args, SR args, `gpuInstance`,
   `bDmemStack`, profiler, sysmem heap and the RM state-monitor buffer. Our encoder follows
   `kgspPopulateGspRmInitArgs_IMPL`, but has never been compared against a live stock page.
2. The LibOS init-args array: memory regions, IDs, sizes and targets for the logs, RMARGS and
   so on.
3. `GSP_FMC_BOOT_PARAMS`, the page FSP and GSP-FMC consume: the WPR meta and boot-args targets,
   offsets and sizes.
4. The shared queue page table and the queue headers, as GSP-RM finds them before boot.
5. **GSP-RM's own LibOS log rings (`LOGINIT`, `LOGRM`).** We cannot print the format strings
   because no log ELF exists for Linux. Each record still carries a call-site ID
   (`meta_offset`) and its arguments. Stock and ours run the same firmware, so the first
   record where the two streams differ marks where GSP-RM's init diverges. Its arguments
   probably carry the failing value.
6. **The three `UCODE_LIBOS_PRINT` payloads** we receive just before INIT_DONE. We discard
   them today.

## Root cause found offline: the FB hub sysmem flush buffer

While reading what stock does before the GSP boot that we skip, one item matches the failure
exactly:

- **What stock does.** Kernel RM runs as a GSP client. In `kmemsysConstructEngine` it calls
  `kmemsysInitFlushSysmemBuffer_GA100`, which allocates one sysmem page. It then calls
  `kmemsysProgramSysmemFlushBuffer_GB10B` (GB202 binds the GB10B HAL), which writes that page's
  address to `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI/LO` (0x8a1d5c / 0x8a1d58). This happens
  long before GSP boots.
- **What GSP-RM does.** The stock comment in `kmemsysInitMemoryStateLocked` reads: *"RM
  offloaded to ucode won't program the register itself but will assert that its contents are
  valid"*. `kmemsysAssertSysmemFlushBufferValid_GB10B` returns **`NV_ERR_INVALID_STATE` when
  both registers are zero**.
- **What we did.** Our R595 path never programmed them. After the reset between runs they are
  zero, so GSP-RM's memory-system init fails with exactly the `0x40` that INIT_DONE carried in
  attempts 2 and 3. The `GspSystemInfo` fixes could not have changed that.

### Fix (offline)

- `gsp_boot_gb20x::gb20x_program_sysmem_flush` and `gb20x_restore_sysmem_flush`:
  - write HI then LO, as stock does
  - require 256-byte alignment (`kmemsysGetFlushSysmemBufferAddrShift_GB10B` = 8)
  - mask HI to 20 bits
  - return the previous values
  - unit-tested
- `gsp_bringup.rs`:
  - a 4 KiB workspace page `r595_flush`, allocated with the other R595 buffers; stock fails the
    attach without it, and so does this
  - programmed after bus mastering and before the FSP boot
  - on the Release teardown, the previous register values are restored before the page is
    freed; if the restore fails, everything is parked (`dead0006`)
  - on park, both the page and the register stay as they are

### If attempt 4 still fails: a paired capture

The instrumentation is built and stays in place:
- On a failure after the queues are linked, our module now dumps RMARGS, the LibOS args, the
  FMC params, the used part of each LibOS log ring, and the start of the status queue (the
  `UCODE_LIBOS_PRINT` payloads). Each is printed as `NVDUMP` lines.
- Oracle v2 dumps the same pages and log rings from stock at INIT_DONE. It also prints the
  flush registers stock programmed.

These allow a field-by-field and log-call-site comparison (Codex round 27, R6).

## GPU state

As in attempt 2: GSP-RM was left running, our buffers were parked (`dead0001`), and the guest is
gone. Keep the group on vfio-pci and run the reset procedure before any other use.

## Housekeeping

- The source gate is back to `R595_GB20X_FSP_BOOT_ENABLED = false`, and the module was rebuilt.
- `run-attempt.sh` still lacks `-no-reboot`; add it for future runs.
