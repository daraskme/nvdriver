#!/usr/bin/env python3
"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).

    python3 tools/blackwell/test_vfio_score.py

Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
"""
from __future__ import annotations

import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"


def verdict(text: str, rc: str = "0", manifest: str | None = None) -> str:
    with tempfile.TemporaryDirectory() as d:
        log, rcf = Path(d) / "log", Path(d) / "rc"
        log.write_text(text)
        rcf.write_text(rc + "\n")
        if manifest is None and "GB202_R595_PROTOCOL=4" in text:
            # Current-protocol fixtures come with the runner's manifest for these bytes (level
            # 1, the digest the fixture's guest printed), so each case fails or passes for its
            # own reason.
            import hashlib
            import re as _re
            mod = _re.search(r"^GB202_R595_MODULE_SHA256=([0-9a-f]{64})$", text, _re.M)
            manifest = (f"log_sha256={hashlib.sha256(text.encode()).hexdigest()}\nrc={rc}\n"
                        f"level=1\nmodule_sha256={mod.group(1) if mod else ''}\n")
        if manifest is not None:
            (Path(d) / "rc.manifest").write_bytes(manifest.encode("utf-8", "surrogateescape"))
        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
                             capture_output=True, text=True).stdout
        return json.loads(out)["verdict"]


def stale_stages(base: str) -> str:
    """Moves the live console copies of the stage-2/3 records to before START."""
    lines = base.split("\n")
    start = lines.index("GB202_R595_ATTEMPT_START level=1")
    moved = []
    for stage in ("00000002", "00000003"):
        for k in range(start + 1, len(lines)):
            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
                moved.append(lines.pop(k))
                break
    return "\n".join(lines[:start] + moved + lines[start:])


def dup_replay(base: str) -> str:
    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
    moved = stale_stages(base)
    lines = moved.split("\n")
    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])


def boundary_case(base: str, stage2_before: bool) -> str:
    """A newer-archive log: the boundary record in the replay, stages around it."""
    lines = base.split("\n")
    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
    bnd = "[    0.445000] nvrs-attempt-boundary"
    # Newer archives print the loaded module's digest right after START.
    digest = (ROOT / "target/vm-gb202/module.sha256").read_text().strip()
    k = lines.index("GB202_R595_ATTEMPT_START level=1")
    lines.insert(k + 1, "GB202_R595_PROTOCOL=4")
    lines.insert(k + 2, "GB202_R595_MODULE_SHA256=" + digest)
    ce += 1
    ce += 1
    if stage2_before:
        # Stage 2 replayed before the boundary (and with an older timestamp).
        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
        lines.insert(ce + 2, bnd)
    else:
        lines.insert(ce + 1, bnd)
    # Newer archives delimit the replay ...
    lines.insert(ce + 1, "GB202_R595_REPLAY_BEGIN")
    p = lines.index("GB202_R595_ATTEMPT_PASS")
    lines.insert(p, "GB202_R595_REPLAY_END")
    # ... run an empty final sweep after the verdict ...
    p = lines.index("GB202_R595_ATTEMPT_PASS")
    lines[p + 1:p + 1] = ["GB202_R595_FINAL_BEGIN", "GB202_R595_FINAL_END", "GB202_R595_FINAL_OK"]
    # ... and dump config space uncollapsed (`hexdump -Cv`).
    cb = lines.index("GB202_R595_CONFIG_BEGIN")
    ce2 = lines.index("GB202_R595_CONFIG_END")
    rows, expanded = lines[cb + 1:ce2 - 1], []
    for r in rows:
        if r == "*":
            last = int(expanded[-1][:8], 16)
            nxt = int(rows[rows.index(r) + 1][:8], 16) if rows.index(r) + 1 < len(rows) else 0x100
            for off in range(last + 16, nxt, 16):
                expanded.append(f"{off:08x}  " + "00 " * 8 + " " + "00 " * 8 + " |................|")
        else:
            expanded.append(r)
    lines[cb + 1:ce2 - 1] = expanded
    # Current teardown clears bus mastering: PCI Command 0x0107 -> 0x0103 after the open.
    lines[cb + 1] = lines[cb + 1].replace("de 10 b1 2b 07 01", "de 10 b1 2b 03 01", 1)
    return "\n".join(lines)


def _drop_config_body(lines):
    cb = lines.index("GB202_R595_CONFIG_BEGIN")
    ce = lines.index("GB202_R595_CONFIG_END")
    return lines[:cb + 1] + lines[ce:]


def _empty_replay(text: str) -> str:
    lines = text.split("\n")
    lines.remove("GB202_R595_REPLAY_END")
    k = lines.index("GB202_R595_REPLAY_BEGIN")
    lines.insert(k + 1, "GB202_R595_REPLAY_END")
    return "\n".join(lines)


def _ce(lines):
    return max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")


def boundary_live_only(base: str) -> str:
    lines = base.split("\n")
    ce = _ce(lines)
    lines = [l for k, l in enumerate(lines)
             if not (k > ce and l.endswith(("47530001 00000002", "47530001 00000003")))]
    start = lines.index("GB202_R595_ATTEMPT_START level=1")
    lines.insert(start + 1, "[    0.440000] nvrs-attempt-boundary")
    return "\n".join(lines)


def legacy_single_copy(base: str) -> str:
    lines = base.split("\n")
    ce = _ce(lines)
    cb = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_BEGIN")
    block = lines[cb:ce + 1]
    rest = lines[:cb] + lines[ce + 1:]
    rest = [l for k, l in enumerate(rest)
            if not (k >= cb and l.endswith(("47530001 00000002", "47530001 00000003")))]
    start = rest.index("GB202_R595_ATTEMPT_START level=1")
    return "\n".join(rest[:start + 1] + block + rest[start + 1:])


def reverse_replay(base: str) -> str:
    lines = base.split("\n")
    ce = _ce(lines)
    k2 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000002"))
    k3 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000003"))
    lines[k2], lines[k3] = lines[k3], lines[k2]
    return "\n".join(lines)


def main() -> int:
    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
    assert base.count(SPLIT) == 1
    cases = {
        "attempt 4 as captured": (base, "PASS"),
        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
        "FAIL appended to the splitting printk": (
            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
        "FAIL behind a stray prefix": (
            base.replace("GB202_R595_ATTEMPT_PASS\n",
                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
            "FAIL"),
        "second open result split after GB202_": (
            base.replace("GB202_R595_ATTEMPT_PASS\n",
                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
        "open and PASS before START": (
            base.replace("GB202_R595_ATTEMPT_START level=1",
                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
        "stage notes quoted by another driver": (
            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
            "FAIL"),
        "contradictory module digests": (
            base.replace("GB202_R595_ATTEMPT_START level=1",
                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
        "FAIL split after G": (
            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
        "FAIL split after GB20": (
            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
        "stage records moved before START (replay only after)": (
            stale_stages(base), "FAIL"),
        "full-width domain digits in the BDF": (
            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
        "live stages before START, replay duplicated after CONFIG_END": (
            dup_replay(base), "FAIL"),
        "boundary-mode: stage 2 before the kernel-log boundary": (
            boundary_case(base, stage2_before=True), "FAIL"),
        "boundary-mode: both stages after the kernel-log boundary": (
            boundary_case(base, stage2_before=False), "PASS"),
        "boundary-mode: boundary and stages only before OPEN_RC": (
            boundary_live_only(base), "FAIL"),
        "legacy: config moved before the live stages, replay deleted": (
            legacy_single_copy(base), "FAIL"),
        "boundary-mode: second boundary before START": (
            "[    0.100000] nvrs-attempt-boundary\n" + boundary_case(base, stage2_before=False), "FAIL"),
        "legacy: replay reversed (stage 3 before stage 2)": (reverse_replay(base), "FAIL"),
        "teardown -EIO in the exit note": (
            base.replace("bringup note 47530007 00000000", "bringup note 47530007 00060005"), "FAIL"),
        "stages attributed to the audio function": (
            base.replace("0000:00:03.0: bringup note 47530001", "0000:00:04.0: bringup note 47530001"),
            "FAIL"),
        "malformed boundary selects legacy": (
            boundary_case(base, stage2_before=False).replace(
                "nvrs-attempt-boundary", "nvrs-attempt-boundary [truncated]"), "FAIL"),
        "legacy pair already present before START": (
            base.replace("GB202_R595_ATTEMPT_START level=1",
                         "[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002\n"
                         "GB202_R595_ATTEMPT_START level=1", 1), "FAIL"),
        "stray CONFIG_END before the real config block": (
            base.replace("GB202_R595_CONFIG_BEGIN", "GB202_R595_CONFIG_END\nGB202_R595_CONFIG_BEGIN", 1),
            "FAIL"),
        "unload status non-zero": (
            base.replace("bringup note 47530005 00000000", "bringup note 47530005 80000040"), "FAIL"),
        "HALTED clear": (
            base.replace("bringup note 47530006 00000003", "bringup note 47530006 00000002"), "FAIL"),
        "post-init error note present": (
            base.replace("bringup note 47530021 c2000006",
                         "bringup note 47530021 c2000006\n[    4.762720] nvidia_rs 0000:00:03.0: "
                         "bringup note 47530022 00000040"), "FAIL"),
        "interleaved park note from attempt 1": (
            base.replace("GB202_R595_ATTEMPT_PASS\n", "nvidia-rs-0000:00:03.0: Input/output error"
                         "vidia_rs 0000:00:03.0: bringup note 47530005 dead0001\n"
                         "GB202_R595_ATTEMPT_PASS\n"), "FAIL"),
        "guest kernel panic after PASS": (
            base + "\n[    5.000000] Kernel panic - not syncing: test\n", "FAIL"),
        "config read failure": (
            base.replace("GB202_R595_CONFIG_BEGIN\n", "GB202_R595_CONFIG_BEGIN\nGB202_R595_CONFIG_READ_FAIL\n"),
            "FAIL"),
        "boundary-mode: module digest deleted": (
            "\n".join(l for l in boundary_case(base, stage2_before=False).split("\n")
                      if not l.startswith("GB202_R595_MODULE_SHA256=")), "FAIL"),
        "GPU BDF enumerated as the audio function before START": (
            base.replace("pci 0000:00:03.0: [10de:2bb1]", "pci 0000:00:03.0: [10de:22e8]", 1), "FAIL"),
        "log cut right after PASS": (
            base[:base.index("GB202_R595_ATTEMPT_PASS") + len("GB202_R595_ATTEMPT_PASS\n")], "FAIL"),
        "second boot appended": (
            base + "\n[    0.000000] Linux version 7.0.0-44-generic (test)\n", "FAIL"),
        "kernel Oops after PASS": (
            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\n[    4.94] Oops: 0000 [#1]\n"),
            "FAIL"),
        "empty config block": (
            "\n".join(_drop_config_body(base.split("\n"))), "FAIL"),
        "boundary-mode: split note inside the delimited replay": (
            boundary_case(base, stage2_before=False).replace(
                "GB202_R595_REPLAY_BEGIN", "GB202_R595_REPLAY_BEGIN\n[    4.0] nvidia_rs 0000:00:03.0: bringup", 1),
            "FAIL"),
        "boundary-mode: final sweep missing": (
            boundary_case(base, stage2_before=False).replace(
                "GB202_R595_FINAL_BEGIN\nGB202_R595_FINAL_END\n", ""), "FAIL"),
        "boundary-mode: final sweep could not read dmesg": (
            boundary_case(base, stage2_before=False).replace(
                "GB202_R595_FINAL_BEGIN\n", "GB202_R595_FINAL_BEGIN\nGB202_R595_FINAL_READ_FAIL\n"), "FAIL"),
        "boundary-mode: 0x60 config row missing": (
            "\n".join(l for l in boundary_case(base, stage2_before=False).split("\n")
                      if not l.startswith("00000060  ")), "FAIL"),
        "partial second boot after power-down": (base + "\n[    0.000000] Linux ver", "FAIL"),
        "manifest for a different log": (base, "FAIL", "0", "log_sha256=" + "0" * 64 + "\nrc=0\n"),
        "manifest matching the log": (base, "PASS", "0",
                                      "log_sha256=" + __import__("hashlib").sha256(base.encode()).hexdigest()
                                      + "\nrc=0\n"),
        "legacy: 0x60 config row deleted": (
            "\n".join(l for l in base.split("\n") if not l.startswith("00000060  ")), "FAIL"),
        "boundary-mode: kernel-log read failed": (
            boundary_case(base, stage2_before=False).replace(
                "GB202_R595_REPLAY_BEGIN", "GB202_R595_DMESG_READ_FAIL\nGB202_R595_REPLAY_BEGIN"), "FAIL"),
        "boundary-mode: console restore failed": (
            boundary_case(base, stage2_before=False).replace(
                "GB202_R595_FINAL_BEGIN", "GB202_R595_CONSOLE_RESTORE_FAIL\nGB202_R595_FINAL_BEGIN"), "FAIL"),
        "non-legacy log without the current protocol": (
            base.replace("GB202_R595_CONFIG_END", "GB202_R595_CONFIG_END\n", 1), "FAIL"),
        "boundary-mode: evidence outside an empty replay pair": (
            _empty_replay(boundary_case(base, stage2_before=False)), "FAIL"),
        "current: bus mastering left on after teardown": (
            boundary_case(base, stage2_before=False).replace("de 10 b1 2b 03 01", "de 10 b1 2b 07 01"),
            "FAIL"),
        "current: FINAL_OK missing": (
            boundary_case(base, stage2_before=False).replace("GB202_R595_FINAL_OK\n", ""), "FAIL"),
        "current: no manifest": (boundary_case(base, stage2_before=False), "FAIL", "0", ""),
        "current: wrong protocol version": (
            boundary_case(base, stage2_before=False).replace("PROTOCOL=4", "PROTOCOL=3"), "FAIL"),
        "current: guest ran a different level": (
            boundary_case(base, stage2_before=False).replace(
                "ATTEMPT_START level=1", "ATTEMPT_START level=2"), "FAIL"),
        "current: config row 0 damaged by a serial dropout": (
            boundary_case(base, stage2_before=False).replace(
                "00000000  de 10 b1 2b 03 01", "00000000  de 10 b1 2b |...+"), "FAIL"),
        "current: run manifest names another level": (
            boundary_case(base, stage2_before=False), "FAIL", "0", None, "level=2"),
        "current: manifest is not text": (
            boundary_case(base, stage2_before=False), "FAIL", "0", "\udcff"),
        "legacy: undecodable manifest is not 'absent'": (base, "FAIL", "0", "\udcff"),
    }
    bad = 0
    for name, case in cases.items():
        text, want = case[0], case[1]
        man = case[3] if len(case) > 3 else None
        if len(case) > 4:  # rewrite one manifest field of the auto-generated manifest
            import hashlib
            import re as _re
            mod = _re.search(r"^GB202_R595_MODULE_SHA256=([0-9a-f]{64})$", text, _re.M).group(1)
            man = (f"log_sha256={hashlib.sha256(text.encode()).hexdigest()}\nrc=0\n"
                   f"{case[4]}\nmodule_sha256={mod}\n")
        got = verdict(text, case[2] if len(case) > 2 else "0", man)
        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
        bad += got != want
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
