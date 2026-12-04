#!/usr/bin/env python3
"""Read-only preflight and launch plan for the first R595 GSP boot of the RTX PRO 6000
Blackwell (GB202, 10de:2bb1) inside a disposable VFIO guest.

This tool never binds, unbinds, loads modules or starts QEMU. It checks what can be
checked without touching the GPU and prints the exact steps for the operator session,
which needs the user's and Muse's explicit go (the GPU drives the desktop).

Acceptance for the first attempt (Codex round 6): one bounded first-open at a bring-up
level < 9 with `runtime_engines=0`; success = bring-up note `47530001 00000003`
(INIT_DONE, unload RPC answered, valid HALTED). Any other outcome is a failed attempt and
the guest is disposed of; the GPU is not returned to the desktop driver before a
verified function-level reset.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GPU = "0000:01:00.0"
FW = Path("/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
# The whole IOMMU group as recorded on this workstation: GPU + its HDA function.
EXPECTED_GROUP = {"0000:01:00.0": "0x10de:0x2bb1", "0000:01:00.1": "0x10de:0x22e8"}
ARCHIVE = ROOT / "target/vm-gb202/initramfs.cpio.gz"


def sha256(p: Path) -> str | None:
    try:
        h = hashlib.sha256()
        with p.open("rb") as f:
            for chunk in iter(lambda: f.read(1 << 20), b""):
                h.update(chunk)
        return h.hexdigest()
    except OSError:
        return None


def rd(p: Path) -> str | None:
    try:
        return p.read_text().strip()
    except OSError:
        return None


def preflight(gpu: str) -> dict:
    dev = Path("/sys/bus/pci/devices") / gpu
    checks: dict[str, object] = {}
    problems: list[str] = []
    grp = dev / "iommu_group/devices"
    members = sorted(p.name for p in grp.iterdir()) if grp.exists() else []
    checks["iommu_group"] = members
    funcs = {}
    for m in members:
        d = Path("/sys/bus/pci/devices") / m
        drv = d / "driver"
        funcs[m] = {
            "id": f"{rd(d / 'vendor')}:{rd(d / 'device')}",
            "class": rd(d / "class"),
            "driver": drv.resolve().name if drv.exists() else None,
        }
    checks["functions"] = funcs
    if {m: f["id"] for m, f in funcs.items()} != EXPECTED_GROUP:
        problems.append(f"IOMMU group is not exactly {EXPECTED_GROUP}: {members}")
    # BAR sizes: the guest's 64-bit PCI hole must hold BAR1 (and BAR3).
    bars = []
    res = rd(dev / "resource") or ""
    for i, line in enumerate(res.splitlines()[:6]):
        start, end, flags = (int(x, 16) for x in line.split())
        if start:
            bars.append({"bar": i, "start": hex(start), "size": end - start + 1, "flags": hex(flags)})
    checks["bars"] = bars
    # BAR0: 32-bit non-prefetchable registers (>= 16 MiB); a distinct 64-bit prefetchable
    # FB BAR of >= 1 GiB (IORESOURCE_MEM 0x200, _PREFETCH 0x2000, _MEM_64 0x100000).
    by = {b["bar"]: b for b in bars}
    b0, b1 = by.get(0), by.get(1)
    # IORESOURCE_DISABLED 0x10000000, IORESOURCE_UNSET 0x20000000: not usable.
    bad = 0x30000000
    if (not b0 or b0["size"] < 16 << 20 or int(b0["flags"], 16) & 0x2000
            or not int(b0["flags"], 16) & 0x200 or int(b0["flags"], 16) & bad):  # IORESOURCE_MEM
        problems.append("BAR0 is not a >=16 MiB non-prefetchable memory BAR")
    if b1 and int(b1["flags"], 16) & bad:
        problems.append("BAR1 is disabled or unassigned")
    if not b1 or b1["size"] < 1 << 30 or (int(b1["flags"], 16) & 0x102200) != 0x102200:
        problems.append("BAR1 is not a >=1 GiB 64-bit prefetchable FB BAR")
    sub = f"{rd(dev / 'subsystem_vendor')}:{rd(dev / 'subsystem_device')}"
    checks["subsystem"] = sub
    if sub != "0x10de:0x204b":
        problems.append(f"subsystem {sub} is not the recorded 10de:204b")
    hole = 1 << 37  # 128 GiB
    need = sum(b["size"] for b in bars if int(b["flags"], 16) & 0x00100000)  # IORESOURCE_MEM_64
    while hole < 2 * need:
        hole <<= 1
    checks["pci_hole64_bytes"] = hole
    # Guest pieces.
    kver = os.uname().release
    vmlinuz = ROOT / "target/vm/vmlinuz"
    vm_ok = vmlinuz.is_file() and vmlinuz.stat().st_size > 0
    if vm_ok:
        out = subprocess.run(["file", "-b", str(vmlinuz)], capture_output=True, text=True).stdout
        vm_ok = f"version {kver} " in out
    checks["guest_kernel"] = {"path": str(vmlinuz), "ok": vm_ok}
    if not vm_ok:
        problems.append(f"target/vm/vmlinuz missing or not {kver}")
    # The guest archive (tools/blackwell/build_gb202_initramfs.sh) carries the module and
    # the firmware itself; no 9p mounts are used.
    built = rd(ROOT / "target/vm-gb202/module.sha256")
    checks["archive"] = {"path": str(ARCHIVE), "exists": ARCHIVE.is_file(),
                         "module_sha256": built, "level": rd(ROOT / "target/vm-gb202/level")}
    if not ARCHIVE.is_file() or not built:
        problems.append("GB202 guest archive missing (run tools/blackwell/build_gb202_initramfs.sh)")
    ko = ROOT / "kernel-open/nvidia_rs.ko"
    checks["module"] = {"path": str(ko), "sha256": sha256(ko)}
    if built and checks["module"]["sha256"] != built:
        problems.append("archive module differs from kernel-open/nvidia_rs.ko (rebuild the archive)")
    if ARCHIVE.is_file():
        # One immutable snapshot of the archive: every member is inspected from these bytes,
        # and their digest is what the READY stamp binds the launch to.
        snap = ARCHIVE.read_bytes()
        checks["archive"]["sha256"] = hashlib.sha256(snap).hexdigest()

        def member_bytes(name: str) -> bytes | None:
            r = subprocess.run(["bash", "-o", "pipefail", "-c",
                                f"gzip -dc | cpio -i --quiet --to-stdout '{name}'"],
                               input=snap, capture_output=True)
            return r.stdout if r.returncode == 0 and r.stdout else None

        def member(name: str) -> str | None:
            b = member_bytes(name)
            return hashlib.sha256(b).hexdigest() if b is not None else None
        if subprocess.run(["gzip", "-t"], input=snap, capture_output=True).returncode != 0:
            problems.append("archive is truncated or corrupt")
        inner_ko = member("nvidia_rs.ko")
        inner_fw = member("lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
        checks["archive"].update(inner_module=inner_ko, inner_firmware=inner_fw)
        if inner_ko != built:
            problems.append("module inside the archive differs from its recorded digest")
        if inner_fw != rd(ROOT / "target/vm-gb202/firmware.sha256"):
            problems.append("firmware inside the archive differs from its recorded digest")
        if rd(ROOT / "target/vm-gb202/gate") != "1":
            problems.append("archived module is not a gate-enabled build")
        try:
            report = json.loads(rd(ROOT / "target/vm-gb202/audit-report.json") or "{}")
        except ValueError:
            report = {}
        checks["archive"]["audited_module"] = report.get("module_sha256")
        # The audit must have passed for the very module inside the archive.
        if report.get("passed") is not True or not inner_ko or report.get("module_sha256") != inner_ko:
            problems.append("no passing tools/check_kernel_module.py audit of the archived module")
        init = member_bytes("init") or b""
        # The current guest protocol (single kernel-log snapshot, delimited replay, final
        # sweep, module digest); older /init archives would be scored by legacy rules.
        for needle in (b"GB202_R595_PROTOCOL=4", b"dmesg > /tmp/kmsg", b"GB202_R595_FINAL_OK",
                       b"GB202_R595_MODULE_SHA256", b"nvrs-attempt-boundary"):
            if needle not in init:
                problems.append(f"archived /init lacks the current guest protocol ({needle.decode()})")
        # The level on the insmod line itself (1..8, not a prefix of a longer number).
        m = re.search(rb"^elif insmod /nvidia_rs\.ko [^\n]*\bbringup=([1-8])(?![0-9])", init, re.M)
        checks["archive"]["init_level"] = m.group(1).decode() if m else None
    # The binary decides, not the source: the module carries NV_RS_R595_GB20X_GATE=<0|1>.
    marker = subprocess.run(f"strings '{ko}' | grep -ao 'NV_RS_R595_GB20X_GATE=[01]' | head -1",
                            shell=True, capture_output=True, text=True).stdout.strip()
    checks["gate_in_module"] = marker or None
    if marker != "NV_RS_R595_GB20X_GATE=1":
        problems.append("kernel-open/nvidia_rs.ko is not a gate-enabled build")
    checks["firmware"] = {"path": str(FW), "sha256": sha256(FW)}
    if checks["firmware"]["sha256"] is None:
        problems.append(f"{FW} missing")
    checks["host_iommu_pt"] = "iommu=pt" in (rd(Path("/proc/cmdline")) or "")
    return {"checks": checks, "problems": problems}


def plan(gpu: str, pf: dict, level: int) -> list[str]:
    if pf["problems"]:
        # No executable handoff or launch steps while anything is unresolved.
        return ["# NOT READY: resolve the problems above, rebuild the archive, rerun."]
    hole = pf["checks"]["pci_hole64_bytes"] >> 30
    fns = pf["checks"]["iommu_group"]
    return [
        "# Offline, before any handoff (no GPU access):",
        "#   build with R595_GB20X_FSP_BOOT_ENABLED = true; python3 tools/check_kernel_module.py",
        f"#   sh tools/blackwell/build_gb202_initramfs.sh kernel-open/nvidia_rs.ko {level}",
        "#   rerun this preflight: it must print READY.",
        "# 0. Operator + Muse: stop the desktop session on this GPU and every GPU job;",
        "#    confirm nothing holds /dev/nvidia*; keep SSH access to the host.",
        "# 1. Hand the whole IOMMU group to vfio-pci (both functions):",
        *[f"echo {f} | sudo tee /sys/bus/pci/devices/{f}/driver/unbind; "
          f"echo vfio-pci | sudo tee /sys/bus/pci/devices/{f}/driver_override; "
          f"echo {f} | sudo tee /sys/bus/pci/drivers/vfio-pci/bind" for f in fns],
        "# 2. One disposable guest, bounded from the host; serial, exit status and their",
        "#    manifest are kept. Required for scoring: sudo sh tools/blackwell/run_gb202_attempt.sh",
        "#    (checks the archive's guest protocol, adds -no-reboot, writes qemu.rc.manifest).",
        f"sudo sh tools/blackwell/run_gb202_attempt.sh {pf['checks'].get('archive', {}).get('sha256')} {level}",
        "#    For reference only, the QEMU command it runs:",
        f"#   timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
        f"-global q35-pcihost.pci-hole64-size={hole}G "
        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
        + " -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz "
          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
        "#    return it to the stock driver.",
    ]


NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL|REPLAY_BEGIN|REPLAY_END|"
                       r"FINAL_BEGIN|FINAL_END|FINAL_READ_FAIL|DMESG_READ_FAIL|"
                       r"CONSOLE_RESTORE_FAIL|FINAL_OK|PROTOCOL=[0-9]+)", re.ASCII)
# Legacy rules (no digest, no delimited replay) apply only to the recorded attempt-4 capture
# (sha256 of its CR/LF-normalised text); any other log must use the current protocol.
LEGACY_ATTEMPT4_SHA256 = "9314d7d4ab52ec48ad7e826134ccf6a27da185964e2a1ee4531211ff28730c07"


def score(log: Path, rc_file: Path) -> int:
    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.

    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
    record on the shared console; START, open result and PASS appear once each, in that
    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
    records on one BDF between START and PASS."""
    import hashlib
    # Read each input once; hash and score these same bytes (Codex round 41).
    try:
        raw_bytes = log.read_bytes()
        log_mtime = log.stat().st_mtime_ns
    except OSError:
        raw_bytes, log_mtime = b"", None
    try:
        rc_raw = rc_file.read_bytes().decode("ascii")
        rc_mtime = rc_file.stat().st_mtime_ns
    except (OSError, UnicodeDecodeError):
        rc_raw, rc_mtime = "", None
    rc = rc_raw.strip()
    norm = raw_bytes.decode("utf-8", "replace").replace("\r\n", "\n").replace("\r", "\n")
    lines = norm.split("\n")
    problems = []
    out: list[str] = []
    i = 0
    while i < len(lines):
        l = lines[i]
        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
            out.append(m.group(2))
            out.append(m.group(1) + lines[i + 1])
            i += 2
            continue
        out.append(l)
        i += 1
    for n, l in enumerate(out):
        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
                and not MARKER_RE.fullmatch(l):
            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
    # Fail closed on guest-side failure signs anywhere in the log (Codex round 38).
    for n, l in enumerate(out):
        if any(k in l for k in ("Kernel panic", "Oops", "BUG:", "Call Trace")):
            problems.append(f"line {n + 1}: guest kernel fault {l[:60]!r}")
        if "bringup note 4753" in l and not NOTE_RE.fullmatch(l):
            problems.append(f"line {n + 1}: unresolved bring-up note {l[:80]!r}")
        if l == "GB202_R595_CONFIG_READ_FAIL":
            problems.append("guest could not read config space after the open")
        if l in ("GB202_R595_DMESG_READ_FAIL", "GB202_R595_CONSOLE_RESTORE_FAIL"):
            problems.append(f"guest reported {l}")

    def where(prefix: str) -> list[int]:
        return [n for n, l in marks if l.startswith(prefix)]
    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
    # Branches of /init that end the attempt without a pass.
    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
        if where(term):
            problems.append(f"guest reported {term}")
    digests = where("GB202_R595_MODULE_SHA256=")
    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
    elif not starts[0] < opens[0] < passes[0]:
        problems.append("START, open result and PASS are not in that order")
    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
        problems.append(f"open result {out[opens[0]]!r}")
    digest_checked = False
    if digests:
        # The digest is checked against the run manifest below (not mutable build files).
        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
            problems.append("module digest marker missing order or repeated")
    # Stage evidence, by log position (Codex rounds 33-36). Windows: live = (START, OPEN_RC),
    # replay = (last CONFIG_END, PASS); OPEN_RC < last CONFIG_END < PASS keeps them disjoint.
    BND = re.compile(r"\[\s*([0-9]+\.[0-9]+)\] nvrs-attempt-boundary", re.ASCII)
    bnds = [n for n, l in enumerate(out) if BND.fullmatch(l)]
    if any("nvrs-attempt-boundary" in l and not BND.fullmatch(l) for l in out):
        problems.append("malformed attempt boundary record")
    # Archives that print the module digest also write the boundary: both or neither.
    if digests and not bnds:
        problems.append("newer archive (module digest present) without an attempt boundary")
    if bnds and len(digests) != 1:
        problems.append("attempt boundary present without exactly one module digest")
    ces, cbs = where("GB202_R595_CONFIG_END"), where("GB202_R595_CONFIG_BEGIN")
    # The GPU this guest enumerated as 10de:2bb1: stage evidence must name it.
    pre = "\n".join(out[:starts[0]] if len(starts) == 1 else [])
    enum = re.findall(r"^\[\s*[0-9.]+\] pci ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
                      r"\[([0-9a-f]{4}:[0-9a-f]{4})\] ", pre, re.M | re.ASCII)
    gpus = {b for b, i in enum if i == "10de:2bb1"}
    if any(b in gpus and i != "10de:2bb1" for b, i in enum):
        problems.append("conflicting device IDs for the GPU's BDF")
    if len(gpus) != 1:
        problems.append(f"guest enumerated {len(gpus)} 10de:2bb1 functions (expected 1)")
    gpu = next(iter(gpus)) if len(gpus) == 1 else None
    # The driver's own verdict: a teardown failure or a non-zero exit fails the attempt.
    for m in map(NOTE_RE.fullmatch, out):
        if m and m.group(2) == "47530005" and m.group(3).startswith("dead"):
            problems.append(f"teardown verdict {m.group(3)}")
        if m and m.group(2) == "47530007" and m.group(3) != "00000000":
            problems.append(f"boot exit {m.group(3)}")
    # Lower bound for this attempt's kernel records: when /init started.
    init_ts = [float(m.group(1)) for m in
               (re.fullmatch(r"\[\s*([0-9]+\.[0-9]+)\] Run /init as init process", l, re.ASCII)
                for l in out) if m]
    if len(init_ts) != 1:
        problems.append(f"{len(init_ts)} '/init' start records (expected 1)")
    t_init = init_ts[0] if len(init_ts) == 1 else float("inf")
    if len(starts) == 1 and len(opens) == 1 and len(passes) == 1:
        S0, O0, P0 = starts[0], opens[0], passes[0]
        if not (S0 < O0 < P0) or len(ces) != 1 or len(cbs) != 1 or \
                not O0 < cbs[0] < ces[0] < P0:
            problems.append("no single START < OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS order")
        else:
            C0 = ces[0]

            def ts(m):
                return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))

            def bdf_ok(b):
                dev, fn = b.split(":")[2].split(".")
                return int(dev, 16) < 32

            def stages(lo, hi):
                """(position, match) of the stage-2/3 nvidia_rs records strictly inside."""
                got = {}
                for n in range(lo + 1, hi):
                    m = NOTE_RE.fullmatch(out[n])
                    if m and m.group(2) == "47530001" and m.group(3) in ("00000002", "00000003"):
                        got.setdefault(m.group(3), []).append((n, m))
                return got

            def ordered(got, after_ts=None):
                """Exactly one stage 2 and one stage 3, same valid BDF, 2 before 3 by position
                and by timestamp (and after `after_ts`)."""
                s2, s3 = got.get("00000002", []), got.get("00000003", [])
                if len(s2) != 1 or len(s3) != 1:
                    return None
                (n2, m2), (n3, m3) = s2[0], s3[0]
                if not (n2 < n3 and ts(m2) < ts(m3) and m2.group(1) == m3.group(1)
                        and bdf_ok(m2.group(1)) and m2.group(1) == gpu):
                    return None
                if after_ts is not None and not ts(m2) > after_ts:
                    return None
                if not ts(m2) > t_init:
                    return None
                return (m2.group(0), m3.group(0))

            def key(r):
                m = NOTE_RE.fullmatch(r)
                return (ts(m), m.group(1), m.group(2), m.group(3))

            def success_after(lo, hi, n2, n3):
                """In (lo, hi): the GPU's unload status 0 and HALTED set after stage 2 (the
                driver emits them just before stage 3), exit 0 after stage 3, and no
                post-init error note anywhere in the window."""
                want = {"47530005": None, "47530006": None, "47530007": None}
                for n in range(lo + 1, hi):
                    m = NOTE_RE.fullmatch(out[n])
                    if not m or m.group(1) != gpu:
                        continue
                    if m.group(2) == "47530022":
                        return False
                    after = n > n3 if m.group(2) == "47530007" else n > n2
                    if after and m.group(2) in want:
                        want[m.group(2)] = int(m.group(3), 16)
                return (want["47530005"] == 0 and want["47530006"] is not None
                        and want["47530006"] & 1 == 1 and want["47530007"] == 0)
            rb2, re2 = where("GB202_R595_REPLAY_BEGIN"), where("GB202_R595_REPLAY_END")
            if digests and len(rb2) == 1 and len(re2) == 1 and C0 < rb2[0] < re2[0] < P0:
                # Current protocol: evidence strictly inside the delimited replay.
                C0, P0 = rb2[0], re2[0]
            replay = stages(C0, P0)
            if bnds:
                # Newer archives: exactly one boundary in the whole log, in the replay window,
                # and both stage records after it there.
                if len(bnds) != 1 or not C0 < bnds[0] < P0:
                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
                else:
                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
                    got = stages(bnds[0], P0)
                    if ordered(got, t0) is None:
                        problems.append("no stage 2 then stage 3 after the attempt boundary")
                    elif not t0 > t_init:
                        problems.append("attempt boundary older than /init")
                    elif not success_after(bnds[0], P0, got["00000002"][0][0],
                                           got["00000003"][0][0]):
                        problems.append("replay lacks unload 0, HALTED and exit 0 after stage 3 "
                                        "(or has a post-init error)")
            else:
                # Legacy (attempt 4): the identical ordered pair live and in the replay.
                live = ordered(stages(S0, O0))
                before = {key(l) for l in out[:S0] if NOTE_RE.fullmatch(l)}
                rep_pair = ordered(replay)
                if live is None or rep_pair is None or \
                        [key(r) for r in rep_pair] != [key(r) for r in live] or \
                        any(key(r) in before for r in live) or \
                        not success_after(C0, P0, replay["00000002"][0][0],
                                          replay["00000003"][0][0]):
                    problems.append("legacy log: stage 2/3 not both live and replayed identically, "
                                    "new to this attempt, and followed by unload 0, HALTED, exit 0")
    # One boot, cleanly powered off after the verdict (a cut log or a second boot fails).
    boots = sum(1 for l in out if re.search(r"\] Linux version ", l))
    if boots != 1:
        problems.append(f"{boots} guest boot banner(s) (expected 1)")
    offs = [n for n, l in enumerate(out) if re.fullmatch(r"\[\s*[0-9.]+\] reboot: Power down", l)]
    tail = [l for l in out if l.strip()]
    if not (len(passes) == 1 and offs and offs[-1] > passes[0] and tail and
            re.fullmatch(r"\[\s*[0-9.]+\] reboot: Power down", tail[-1])):
        problems.append("'reboot: Power down' is not the last record after the verdict")
    # The exit status belongs to this log: a manifest written by the runner after QEMU exits
    # (sha256 of the log and the rc) when present, else the rc must not predate the log.
    man = rc_file.with_name(rc_file.name + ".manifest")
    current = bool(digests)
    if current:
        # Current protocol (3): version, a final sweep that reported OK, a manifest, bus
        # mastering off after teardown, and the guest's output in its fixed order.
        if [out[n] for n in where("GB202_R595_PROTOCOL=")] != ["GB202_R595_PROTOCOL=4"]:
            problems.append("current-format log without exactly one GB202_R595_PROTOCOL=4")
        fo = where("GB202_R595_FINAL_OK")
        fe2 = where("GB202_R595_FINAL_END")
        if not (len(fo) == 1 and fe2 and fo[0] > fe2[0] and offs and fo[0] < offs[-1]):
            problems.append("no FINAL_OK after the final sweep")
        if len(cbs) == 1 and cbs[0] + 1 < len(out):
            r0 = re.fullmatch(r"00000000  ((?:[0-9a-f]{2} ){8}) ((?:[0-9a-f]{2} ){8}) \|.{16}\|",
                              out[cbs[0] + 1])
            if not r0:
                problems.append("config row 0 malformed")
            elif int(r0.group(1).split()[4], 16) & 0x04:
                problems.append("bus mastering still enabled after teardown (PCI Command bit 2)")
        # The run's own manifest (written by the runner from the snapshot it booted) names
        # the level and module; the guest must have run exactly those.
        try:
            mf = dict(l.split("=", 1) for l in man.read_text().split() if "=" in l)
        except (OSError, UnicodeDecodeError, ValueError):
            mf = {}
        st = [out[n] for n in starts]
        if not mf.get("level") or st != [f"GB202_R595_ATTEMPT_START level={mf['level']}"]:
            problems.append(f"guest level {st} differs from the run manifest's level {mf.get('level')}")
        if not mf.get("module_sha256") or [out[n] for n in digests] != \
                [f"GB202_R595_MODULE_SHA256={mf['module_sha256']}"]:
            problems.append("guest module digest differs from the run manifest")
        else:
            digest_checked = True
        rb3, re3 = where("GB202_R595_REPLAY_BEGIN"), where("GB202_R595_REPLAY_END")
        if not (len(ces) == 1 and len(rb3) == 1 and len(re3) == 1 and passes and
                ces[0] < rb3[0] < re3[0] < passes[0]):
            problems.append("current-format log not ordered CONFIG_END < REPLAY < PASS")
    man_missing = False
    try:
        man_text = man.read_bytes().decode("ascii")
    except FileNotFoundError:
        man_text, man_missing = None, True
    except (OSError, UnicodeDecodeError):
        # Present but unreadable or not text: invalid evidence, never "absent" (round 45).
        man_text = None
        problems.append("run manifest present but unreadable")
    if man_text is not None:
        want = dict(l.split("=", 1) for l in man_text.split() if "=" in l)
        if want.get("log_sha256") != hashlib.sha256(raw_bytes).hexdigest() or want.get("rc") != rc:
            problems.append("manifest does not match this log and exit status")
    elif current:
        problems.append("current-format log without a readable run manifest")
    elif man_missing and (rc_mtime is None or log_mtime is None or rc_mtime < log_mtime):
        problems.append("QEMU exit status missing or older than the serial log (no manifest)")
    legacy = hashlib.sha256(norm.encode()).hexdigest() == LEGACY_ATTEMPT4_SHA256
    if not digests and not legacy:
        problems.append("log does not use the current guest protocol (and is not the recorded "
                        "attempt-4 capture)")
    # Config dump: 16 complete rows of `hexdump -Cv` (0x00..0xf0, GPU ID first) then 0x100.
    if len(cbs) == 1 and len(ces) == 1 and cbs[0] < ces[0]:
        blk = out[cbs[0] + 1:ces[0]]
        row = re.compile(r"([0-9a-f]{8})  (?:[0-9a-f]{2} ){8} (?:[0-9a-f]{2} ){8} \|.{16}\|")
        rows = [row.fullmatch(l) for l in blk[:16]]
        if not (len(blk) == 17 and all(rows) and
                [int(m.group(1), 16) for m in rows] == list(range(0, 0x100, 16)) and
                blk[0].startswith("00000000  de 10 b1 2b") and blk[16] == "00000100"):
            # Legacy (attempt 4, `hexdump -C`): collapsed zero rows ("*") are allowed.
            legacy_ok = False
            if legacy and blk and blk[0].startswith("00000000  de 10 b1 2b") and blk[-1] == "00000100":
                # Consecutive offsets; a gap only where a "*" stands for repeated rows.
                legacy_ok, prev, star = True, None, False
                for l in blk[:-1]:
                    m = row.fullmatch(l)
                    if l == "*":
                        star = True
                        continue
                    if not m:
                        legacy_ok = False
                        break
                    off = int(m.group(1), 16)
                    if prev is not None and off != prev + 16 and not (star and off > prev + 16):
                        legacy_ok = False
                        break
                    prev, star = off, False
            if not legacy_ok:
                problems.append("config dump incomplete or damaged")
    # Newer archives: one ordered replay pair with only complete records inside, and one
    # empty, successful final sweep between the verdict and power-down.
    rb, re_ = where("GB202_R595_REPLAY_BEGIN"), where("GB202_R595_REPLAY_END")
    if digests and not (len(rb) == 1 and len(re_) == 1 and rb[0] < re_[0]):
        problems.append("newer archive without one ordered, delimited replay")
    for b, e in zip(rb, re_):
        for n in range(b + 1, e):
            if not (NOTE_RE.fullmatch(out[n]) or BND.fullmatch(out[n])):
                problems.append(f"line {n + 1}: unrecognized record inside the replay")
    fb, fe = where("GB202_R595_FINAL_BEGIN"), where("GB202_R595_FINAL_END")
    if digests:
        if not (len(fb) == 1 and len(fe) == 1 and passes and passes[0] < fb[0] < fe[0] and
                fe[0] == fb[0] + 1 and offs and fe[0] < offs[-1]):
            problems.append("newer archive without one empty final sweep before power-down")
    if where("GB202_R595_FINAL_READ_FAIL"):
        problems.append("guest could not read the kernel log for the final sweep")
    if rc != "0":
        problems.append(f"QEMU rc {rc}")
    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
                      "module_digest_checked": digest_checked, "problems": problems,
                      "notes": notes_all}, indent=2))
    return 1 if problems else 0


def main() -> int:
    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--gpu", default=GPU)
    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args()
    if not 1 <= a.level <= 8:
        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
    # Whatever READY stamp existed no longer counts once a new preflight starts.
    stamp = ROOT / "target/vm-gb202/preflight.sha256"
    stamp.unlink(missing_ok=True)
    pf = preflight(a.gpu)
    # The archived /init decides the level the guest will use.
    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
    # Bind the launch to what was checked: published atomically before READY is printed, for
    # the exact snapshot digest and level preflight inspected.
    if out["ready"]:
        tmp = stamp.with_suffix(".tmp")
        tmp.write_text(f"{pf['checks']['archive']['sha256']} level={a.level}\n")
        os.replace(tmp, stamp)
    if a.json:
        print(json.dumps(out, indent=2))
    else:
        print(json.dumps(pf, indent=2))
        print("\n".join(out["plan"]))
        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
    return 0 if out["ready"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
