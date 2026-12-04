# GB202 R595 attempt 4: analysis (2026-12-04) — PASS

This is the first time **our Rust driver brought GSP-RM 595.99.02 up on a real GB202** (RTX PRO 6000
Blackwell, 10de:2bb1) and unloaded it cleanly.

**Run:**
- Approved at 13:59 JST. The operator ran `run-attempt.sh`.
- Module `f06c3e79…`, gate 1, `bringup=1`: the attempt-3 build plus the FB hub sysmem-flush fix.
- Same VFIO q35 guest as before.

**Logs:**
- This run: `reports/blackwell-gb202-r595-attempt-4-serial.log`
- Attempts 1–3: `reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log`

**Verdict:** `vfio_gb202_plan.py --score` reports **PASS**: QEMU rc 0, `GB202_R595_OPEN_RC=0`, the
stage-3 note, and `GB202_R595_ATTEMPT_PASS`.

## Timeline (guest clock, decoded with `tools/blackwell/decode_r595_notes.py`)

| t (s) | Note | Meaning |
|---|---|---|
| 0.450 | `47530002 9`, `47530001 1` | GB20x family; R595 boot entered |
| 0.492 | `47530003 0457f7f0` | Firmware image byte count (72,875,504). It matches the archived 595.99.02 `gsp_ga10x.bin`, whose digest preflight checked |
| 3.657 | `47530008/09 0/0` | FB hub sysmem-flush pair at admission is the reset value, as required |
| 3.657 | `4753000a/0b 01148000/0` | Flush pair programmed. The single readback matches the flush page bus address `0x01148000` |
| 3.660 | `47530001 2` | Staging done, WPR meta written; FSP COT, GSP-FMC and GSP-RM start follow |
| 4.760 | `47530023 00002d03` | **INIT_DONE accepted** (result 0). `SET_GUEST_SYSTEM_INFO` answered, version 0x2d.03 |
| 4.763 | `47530020 00017e5f` | `GET_GSP_STATIC_INFO`: FB = 0x17e5f MiB = **97,887 MiB (96 GB)** |
| 4.763 | `47530021 c2000006` | GSP-RM internal client handle `0xc2000006` |
| 4.936 | `47530005 0` | Combined unload status: the `UNLOADING_GUEST_DRIVER` RPC succeeded **and** HALTED was observed |
| 4.936 | `47530006 3` | GSP suspended (bit 1) and **RISC-V halted (bit 0)** |
| 4.936 | `47530004 3` | Three other GSP events during the INIT_DONE wait (counted, not errors) |
| 4.936 | `47530001 3` | Stage 3: INIT_DONE, unload and HALTED |
| 4.936 | `47530007 0` | Boot exit: success, after retirement |

Other evidence:
- No `NVDUMP` failure dump was printed, which is correct for a pass.
- There was no park (`dead000x`).
- The buffers were released, after the flush pair was verifiably restored to 0/0.

## Root cause of attempts 2–3: the leading explanation, strongly supported

Attempts 2 and 3 reached GSP-RM, which answered INIT_DONE with `0x40` (`NV_ERR_INVALID_STATE`).
Attempt 1 most likely failed the same way: the strict header check it still had threw the reply
away.

- **Stock.** Kernel RM, as a GSP client, programs `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`
  (0x8a1d58/5c) in `kmemsysConstructEngine`, before GSP boots
  (`kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`).
- **GSP-RM.** It only asserts the pair, in `kmemsysStatePreLoad` →
  `kmemsysAssertSysmemFlushBufferValid_GB10B`. A zero/zero pair returns `NV_ERR_INVALID_STATE`.
- **Ours.** We never programmed it. Attempt 4 adds this, plus one extra page allocation that
  slightly changes the DMA layout, and the failure disappeared.

Codex round 31 confirmed the PASS but qualified the attribution. Attempts 2 and 3 never recorded
the flush pair or the failing firmware call site, so this is correlation backed by stock source,
not a firmware-side trace. A controlled run would prove causation: the same build with only the
flush programming disabled, with allocation and layout held fixed. Nothing else changed between
the failing and passing builds.

The earlier `GspSystemInfo` fixes from the oracle run were real divergences from stock and stay
in. They were not this failure.

## Scorer fix

The serial console is shared, so a kernel message landed in the middle of the guest's open-result
line:

    GB202_R595_OPEN_[    4.936387] nvidia_rs ...: bringup note 47530007 00000000
    RC=0

The first `--score` therefore said FAIL. `vfio_gb202_plan.py --score` now:
- normalises CR/LF;
- removes a kernel message that starts mid-line, which rejoins the guest line.

Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.

## Teardown hardening after the PASS (Codex round 31)

- **Scorer.** The rejoin is now limited to a line that starts with a guest marker fragment. Every
  marker is counted wherever it appears: exactly one START, open result, PASS, and no FAIL. The
  stage-3 note must come from `nvidia_rs` on the same BDF as the stage-2 note before it. Newer
  archives print the loaded module's digest, which is checked against the archived one.
  Adversarial fixtures (a FAIL behind a stray prefix, a second open result) now score FAIL.
- **DMA.** On every Release, the teardown now runs in this order:
  1. Clear bus mastering, verified by config readback. A failure parks (`dead0004`).
  2. Wait, against a monotonic 100 ms deadline, until Device Status Transactions Pending
     (GB20x config 0x68 bit 21) is clear. Otherwise park (`dead0007`).
  3. Restore the flush pair to 0/0, verified (`dead0006` on failure).
  4. Free the pages.

  What this establishes, and what it assumes (Codex rounds 33–34):
  - **Established.** The BME clear is confirmed by readback. Transactions Pending is observed
    clear before a monotonic deadline; non-posted requests are what it covers.
  - **Assumed, not yet evidenced on this setup.**
    - The GPU's posted writes use TC0, so the BME readback completion orders them.
    - The HDA function 01:00.1, which shares the VFIO group, issues no DMA to these buffers. It
      has no guest driver, but that alone is not isolation.
    - Physical ATS/PRI is disabled. The guest sees only 256 bytes of config space, which says
      nothing about the host-side endpoint state.

  These need endpoint and host evidence before the drain counts as proven.
  Bare metal and live sessions need these re-established. Attempt 4's own teardown predates
  this and left BME on (post-open command word `0x0107`); the capture shows no harm.
- **Console.** The guest now sets `dmesg -n 1`, so kernel messages no longer interleave with
  marker lines. Notes still reach the log through the dmesg replay. The guest also writes an
  `nvrs-attempt-boundary` record into the kernel log before `insmod` and replays it with the
  notes. The scorer counts only stage records after it, with later timestamps. Legacy logs
  without it, such as attempt 4, need each stage record live between START and the open
  result, and the identical record again in the replay after CONFIG_END. The scorer additionally:
  - rejects any split or partial marker;
  - treats `NO_GPU`, `NO_NODE` and `INSMOD_FAIL` as failures;
  - requires stage 2 before stage 3 by timestamp, on a valid BDF.

  `tools/blackwell/test_vfio_score.py` holds 17 adversarial fixtures.

## GPU state and safe return

GSP-RM was unloaded and halted, and every buffer was released after the flush pair was restored.
This is the cleanest end state of any run so far. Return the GPU by the usual procedure: reset
while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.

## What this does not yet cover (the driver is not complete)

- **The live R595 session (level 9).** On GSP GPUs, `bringup` 1–8 all mean "boot GSP-RM, then
  unload it" (`adapter_start.rs`: only 0, 1–8 and 9 differ), so attempt 4 covers the whole boot
  ladder. The live session is gated off: the forwarding layer, session lock and teardown need
  finishing, and so does the flush-pair handover for it (Codex round 28, S6).
- **Bare-metal parity:**
  - real ACPI data;
  - chipset tables;
  - the window-channel flag on display-less SKUs;
  - PCIe Device Control and LTR. The config dumps from both guests are available for comparison.
- **Repeatability:** one PASS is one sample.

## Housekeeping

- The source gate is back to `R595_GB20X_FSP_BOOT_ENABLED = false`, and the module is rebuilt.
- `run-attempt.sh` still lacks `-no-reboot`.
