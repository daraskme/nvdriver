# GB202 R595 attempt 2: analysis (2026-12-04)

The operator ran attempt 2 at 12:19 JST. Inputs:
- module `e431b9bf…`, gate 1, `bringup=1`
- Codex round 19 GO
- QEMU exit 0, guest powered off

Verdict: **FAIL** (`GB202_R595_ATTEMPT_FAIL`, `OPEN_RC=1`). The run got much further than
attempt 1.

- Log: `reports/blackwell-gb202-r595-attempt-serial.log`
- Attempt 1 log: `reports/blackwell-gb202-r595-attempt-1-serial.log`
- Decoded with `tools/blackwell/decode_r595_notes.py`.

## What happened

| t (s) | Evidence | Meaning |
|---|---|---|
| 0.438 | `47530002 9`, `47530001 1` | GB20x family, R595 boot entered |
| 0.481 | `47530003 0457f7f0` | Firmware loaded (72,875,504 bytes) |
| 3.593 | `47530001 2` | Staging done, WPR meta written |
| ≈3.6–4.4 | FSP fields: type 0x15 (`FSP_RESPONSE`), command 0x14 (COT), errorCode 0 | **FSP accepted the chain of trust** |
| | `FSP_BOOT_SCRATCH 0xff`, `GSP_FMC_ERROR 0`, `MAILBOX0 0`, `RISCV_CPUCTL 0x180` (active) | GSP-FMC started GSP-RM without an error. The lockdown and mailbox checks passed |
| | `rx_records 6` (statq `read_ptr` = `write_ptr` = 6): history `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | **GSP-RM ran, linked the queues and sent messages** |
| | INIT_DONE record: `header_version 0x03000000`, `length 0x21`, **`rpc_result 0x40`** | **GSP-RM reports its own init failed: `NV_ERR_INVALID_STATE`** |
| | Snapshot step 6 (wait INIT_DONE), status 0x40, no reject (`last_rx_reject 0`), no `LOAD_EXEC` request, no `OS_ERROR_LOG` | Not a transport, queue or host-service problem |
| 4.403 | `47530005 dead0001`, `47530007 00050005` | Boot phase failed with −EIO; parked (COT sent, HALTED not observed) |

`cmdq.read_ptr(GSP) 0` is not evidence. That field is refreshed only when the host next checks for
send space, which never happened after boot.

## Conclusions

1. **The chain of trust works.** The FSP COT, GSP-FMC, WPR2, GSP-RM start, queue linking and the
   R595 message transport all ran on real GB202 hardware.
2. **Attempt 1 was most likely the same failure.** Attempt 1 failed the same way about 0.8 s after
   stage 2. Its strict header-version check (since removed) rejected the INIT_DONE record before its
   result could be read.
3. **GSP-RM's initialisation fails internally with `NV_ERR_INVALID_STATE`.** Stock handles this the
   same way: `kgspWaitForRmInitDone_IMPL` returns `rpc_result` through `NV_ASSERT_OK_OR_RETURN`. The
   host side behaved correctly. GSP-RM rejected something it was given or found.
4. **Ruled out:** `GSP_LOAD_EXEC_HS_BINARY` (never requested), queue or header strictness (no
   rejects), and an `OS_ERROR_LOG` crash (none). **Not ruled out:** the GSP-RM inputs.
   - **Most likely:** `GspSystemInfo` fields left at zero, unlike stock. These are the chipset IDs,
     `FHBBusInfo`, the ASPM and PCIe atomics masks, `acpiMethodData` and `consoleMemSize`.
   - **Also possible:** the registry content, or `GspFwWprMeta` and heap sizing.
5. **The cause cannot be determined from the host side.** GSP-RM writes the reason into its LibOS
   log buffers (`LOGINIT`, `LOGRM`), which we allocate but never read. The three
   `UCODE_LIBOS_PRINT` records are also discarded.

## GPU state and safe return

GSP-RM is still running (`CPUCTL` active) and was not unloaded, so the buffers were parked as
designed. The guest is gone. Keep the group on vfio-pci until the function-level reset has been
verified. The operator procedure in `reports/blackwell-gb202-r595-attempt-1-analysis.md` applies
unchanged:
1. Reset 01:00.0 through sysfs while it is on vfio-pci, and check with lspci.
2. Unbind both functions and clear `driver_override`.
3. Bind 01:00.0 to `nvidia` and 01:00.1 to `snd_hda_intel`, then check `nvidia-smi`.
4. If that fails, the operator reboots.

## Next step: an oracle run with the stock driver (needs separate approval)

The stock driver cannot decode GSP-RM's log on Linux: `pLogElf` is NULL and the format strings
are not in `.fwimage`. So the decisive next step is to run **stock** 595.99.02 in the **same**
VFIO guest and capture the exact inputs it gives GSP-RM. This is prepared offline:

- `target/ext/ogkm-oracle`: a copy of the stock open source. Only one thing is added: an
  `NVORACLE` hex dump of the first six command-queue elements as sent
  (`message_queue_cpu.c`) and of `GspFwWprMeta` (`kernel_gsp.c`). The build gives
  `nvidia.ko`, 595.99.02, the same vermagic as the guest kernel, no dependencies.
- `tools/blackwell/build_gb202_oracle_initramfs.sh` → `target/vm-gb202-oracle/initramfs.cpio.gz`.
  The guest loads `nvidia.ko` and opens `/dev/nvidia0` once (stock `RmInitAdapter`: FSP/COT,
  GSP-RM, INIT_DONE). It then closes the device, which makes stock unload GSP-RM. Finally it
  prints the dumps and `GB202_ORACLE_OPEN_OK` or `_FAIL`, and powers off.
- `tools/blackwell/oracle_diff.py <log>` diffs the stock `GspSystemInfo`, registry and WPR meta
  against ours, and flags every field that stock sets and we leave at 0.

The run answers two questions at once:
- **Stock fails the same way:** the guest topology is the problem. The GPU sits on the q35 root
  bus without a PCIe root port, so the next attempt should put it behind
  `-device pcie-root-port`.
- **Stock succeeds:** the diff names the inputs to fix.

It is lower risk than our attempts, because stock tears GSP-RM down cleanly on close.

Operator procedure: steps 0–1 are the same as `vfio_gb202_plan.py`. Start from a GPU reset and
the group bound to vfio-pci. Then:

    timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 \
      -global q35-pcihost.pci-hole64-size=512G \
      -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 \
      -kernel target/vm/vmlinuz -initrd target/vm-gb202-oracle/initramfs.cpio.gz \
      -append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio \
      > reports/blackwell-gb202-oracle-serial.log 2>&1; echo $? > target/vm-gb202-oracle/qemu.rc

Then run `python3 tools/blackwell/oracle_diff.py reports/blackwell-gb202-oracle-serial.log`.
Fix the inputs, run a Codex review, build gate-on, archive, reach READY, and only then make an
approved attempt 3.

The source gate is back to `R595_GB20X_FSP_BOOT_ENABLED = false`, as planned (module marker
`GATE=0`, audit passed).
