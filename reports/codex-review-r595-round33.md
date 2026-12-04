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
session id: 01a23f75-aecf-7a03-b44a-cf11c1247fd9
--------
user
Adversarial review, round 33, narrow. Round 32 (reports/codex-review-r595-round32.md) was OPEN. Verify only: (1) tools/blackwell/vfio_gb202_plan.py score() is now a strict sequential parser (exact marker lines via MARKER_RE; only repair = marker prefix + one complete nvidia_rs note record + marker rest; any other GB202 text fails; START < OPEN_RC=0 < PASS exactly once each, zero FAIL; optional digest exactly once between START and OPEN_RC and equal to target/vm-gb202/module.sha256; stage-2 then stage-3 complete nvidia_rs records on one BDF between START and PASS). tools/blackwell/test_vfio_score.py holds your round-32 fixtures. Try to construct new FAIL logs that score PASS. (2) DMA drain: kernel-open/nvidia/pci_adapter.c nv_rs_pci_wait_no_pending polls GB20x config 0x68 bit 21 (Device Status Transactions Pending) after the readback-verified BME clear; gsp_bringup.rs parks with dead0007 if not idle within 100 ms, before the flush restore and retirement. Argument: PCIe ordering forbids a completion passing a posted request, so the BME readback completion orders all earlier device posted writes; TP covers non-posted. Is this a sound drain guarantee for this function (consider relaxed ordering, the HDA function 01:00.1, ATS/PRI, the VFIO/QEMU virtualized config space where config reads are emulated by QEMU rather than reaching the device)? Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
codex
I’ll check the scorer against the round-32 fixtures and trace the drain sequence through the driver and VFIO/QEMU config path. I’ll keep the review read-only and offline from the GPU.
exec
/bin/bash -lc "nl -ba tools/blackwell/test_vfio_score.py; rg -n 'nv_rs_pci_wait_no_pending|dead0007|nv_rs_pci_.*master|wait_no_pending' kernel-open --glob '*.c' --glob '*.rs'" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
     1	#!/usr/bin/env python3
     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
     3	
     4	    python3 tools/blackwell/test_vfio_score.py
     5	
     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
     7	"""
     8	from __future__ import annotations
     9	
    10	import json
    11	import subprocess
    12	import sys
    13	import tempfile
    14	from pathlib import Path
    15	
    16	ROOT = Path(__file__).resolve().parents[2]
    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
    20	
    21	
    22	def verdict(text: str, rc: str = "0") -> str:
    23	    with tempfile.TemporaryDirectory() as d:
    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
    25	        log.write_text(text)
    26	        rcf.write_text(rc + "\n")
    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
    28	                             capture_output=True, text=True).stdout
    29	        return json.loads(out)["verdict"]
    30	
    31	
    32	def main() -> int:
    33	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
    34	    assert base.count(SPLIT) == 1
    35	    cases = {
    36	        "attempt 4 as captured": (base, "PASS"),
    37	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
    38	        "FAIL appended to the splitting printk": (
    39	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
    40	        "FAIL behind a stray prefix": (
    41	            base.replace("GB202_R595_ATTEMPT_PASS\n",
    42	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
    43	            "FAIL"),
    44	        "second open result split after GB202_": (
    45	            base.replace("GB202_R595_ATTEMPT_PASS\n",
    46	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
    47	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
    48	        "open and PASS before START": (
    49	            base.replace("GB202_R595_ATTEMPT_START level=1",
    50	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
    51	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
    52	        "stage notes quoted by another driver": (
    53	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
    54	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
    55	            "FAIL"),
    56	        "contradictory module digests": (
    57	            base.replace("GB202_R595_ATTEMPT_START level=1",
    58	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
    59	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
    60	    }
    61	    bad = 0
    62	    for name, case in cases.items():
    63	        text, want = case[0], case[1]
    64	        got = verdict(text, case[2] if len(case) > 2 else "0")
    65	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
    66	        bad += got != want
    67	    return 1 if bad else 0
    68	
    69	
    70	if __name__ == "__main__":
    71	    sys.exit(main())
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "rg -n 'dead0007|nv_rs_pci_wait_no_pending|vfio_gb202_plan|Device Status Transactions Pending' --glob '"'!*.json'"' --glob '"'!*.lock'"' | head -140" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "pwd; rg -n 'MARKER_RE|def score|def .*record|sha256|stage' tools/blackwell/vfio_gb202_plan.py; cat reports/codex-review-r595-round32.md" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/bin/bash: line 1: rg: command not found

 succeeded in 0ms:
/mnt/6tb/nvdriver
/bin/bash: line 1: rg: command not found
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
session id: 01a23f72-5694-7b72-a979-7733238c14de
--------
user
Adversarial review, round 32, narrow. Round 31 (reports/codex-review-r595-round31.md) confirmed the attempt-4 PASS with two High findings. Verify only the fixes: (1) tools/blackwell/vfio_gb202_plan.py score(): rejoin only a line starting with a guest marker fragment followed by one complete printk; every marker counted anywhere (exactly one START, OPEN_RC=, PASS; zero FAIL); stage-3 note must be nvidia_rs on the same BDF as a preceding stage-2 note after START; optional GB202_R595_MODULE_SHA256 check against target/vm-gb202/module.sha256 (tools/blackwell/build_gb202_initramfs.sh now prints it). Try to construct a FAIL log that still scores PASS. (2) src/nvidia/kernel/gsp_bringup.rs Release teardown: verified BME clear first on every Release (park + dead0004 on failure), 1 ms drain, verified flush restore to 0/0, then retire. Any remaining unsafe ordering? (3) reports/blackwell-gb202-r595-attempt-4-analysis.md wording now qualifies the root cause. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
codex
I’ll check the three fixes against round 31, exercise the scorer with synthetic logs in memory, and trace the Release paths in source.
exec
/bin/bash -lc "rg -n 'Release|dead0004|drain|restore|retire|master|BME|park|flush' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc 'nl -ba tools/blackwell/vfio_gb202_plan.py
nl -ba tools/blackwell/build_gb202_initramfs.sh' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba reports/codex-review-r595-round31.md
nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	#!/usr/bin/env python3
     2	"""Read-only preflight and launch plan for the first R595 GSP boot of the RTX PRO 6000
     3	Blackwell (GB202, 10de:2bb1) inside a disposable VFIO guest.
     4	
     5	This tool never binds, unbinds, loads modules or starts QEMU. It checks what can be
     6	checked without touching the GPU and prints the exact steps for the operator session,
     7	which needs the user's and Muse's explicit go (the GPU drives the desktop).
     8	
     9	Acceptance for the first attempt (Codex round 6): one bounded first-open at a bring-up
    10	level < 9 with `runtime_engines=0`; success = bring-up note `47530001 00000003`
    11	(INIT_DONE, unload RPC answered, valid HALTED). Any other outcome is a failed attempt and
    12	the guest is disposed of; the GPU is not returned to the desktop driver before a
    13	verified function-level reset.
    14	"""
    15	from __future__ import annotations
    16	
    17	import argparse
    18	import hashlib
    19	import json
    20	import os
    21	import re
    22	import subprocess
    23	from pathlib import Path
    24	
    25	ROOT = Path(__file__).resolve().parents[2]
    26	GPU = "0000:01:00.0"
    27	FW = Path("/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
    28	# The whole IOMMU group as recorded on this workstation: GPU + its HDA function.
    29	EXPECTED_GROUP = {"0000:01:00.0": "0x10de:0x2bb1", "0000:01:00.1": "0x10de:0x22e8"}
    30	ARCHIVE = ROOT / "target/vm-gb202/initramfs.cpio.gz"
    31	
    32	
    33	def sha256(p: Path) -> str | None:
    34	    try:
    35	        h = hashlib.sha256()
    36	        with p.open("rb") as f:
    37	            for chunk in iter(lambda: f.read(1 << 20), b""):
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
   172	    hole = pf["checks"]["pci_hole64_bytes"] >> 30
   173	    fns = pf["checks"]["iommu_group"]
   174	    return [
   175	        "# Offline, before any handoff (no GPU access):",
   176	        "#   build with R595_GB20X_FSP_BOOT_ENABLED = true; python3 tools/check_kernel_module.py",
   177	        f"#   sh tools/blackwell/build_gb202_initramfs.sh kernel-open/nvidia_rs.ko {level}",
   178	        "#   rerun this preflight: it must print READY.",
   179	        "# 0. Operator + Muse: stop the desktop session on this GPU and every GPU job;",
   180	        "#    confirm nothing holds /dev/nvidia*; keep SSH access to the host.",
   181	        "# 1. Hand the whole IOMMU group to vfio-pci (both functions):",
   182	        *[f"echo {f} | sudo tee /sys/bus/pci/devices/{f}/driver/unbind; "
   183	          f"echo vfio-pci | sudo tee /sys/bus/pci/devices/{f}/driver_override; "
   184	          f"echo {f} | sudo tee /sys/bus/pci/drivers/vfio-pci/bind" for f in fns],
   185	        "# 2. One disposable guest, bounded from the host; serial and exit status are kept:",
   186	        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
   187	        f"-global q35-pcihost.pci-hole64-size={hole}G "
   188	        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
   189	        + " -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz "
   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
   199	        "#    return it to the stock driver.",
   200	    ]
   201	
   202	
   203	def score(log: Path, rc_file: Path) -> int:
   204	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict."""
   205	    raw = log.read_text(errors="replace") if log.is_file() else ""
   206	    raw = raw.replace("\r\n", "\n").replace("\r", "\n")
   207	    # The serial console is shared: a kernel message can land inside a guest marker line
   208	    # ("GB202_R595_OPEN_" + "[ 4.93] nvidia_rs ...\n" + "RC=0", attempt 4). Repair only
   209	    # that shape: a line that starts with a guest marker fragment and continues with one
   210	    # complete printk. Anything else stays as it is.
   211	    text = re.sub(r"^(GB202_R595_[A-Z0-9_]*)\[\s*\d+\.\d+\] [^\n]*\n", r"\1", raw,
   212	                  flags=re.M)
   213	    rc = rd(rc_file)
   214	    problems = []
   215	    # Every marker occurrence counts, wherever it sits (Codex r31: a stray prefix must not
   216	    # hide a FAIL or a second open).
   217	    for marker in ("GB202_R595_ATTEMPT_START", "GB202_R595_OPEN_RC=", "GB202_R595_ATTEMPT_PASS",
   218	                   "GB202_R595_ATTEMPT_FAIL"):
   219	        n = text.count(marker)
   220	        want = 0 if marker.endswith("FAIL") else 1
   221	        if n != want:
   222	            problems.append(f"{marker}: {n} occurrence(s), expected {want}")
   223	    opens = re.findall(r"^GB202_R595_OPEN_RC=(\d+)\s*$", text, re.M)
   224	    verdicts = re.findall(r"^GB202_R595_ATTEMPT_(PASS|FAIL)\s*$", text, re.M)
   225	    if opens != ["0"]:
   226	        problems.append(f"open results {opens}, expected ['0']")
   227	    if verdicts != ["PASS"]:
   228	        problems.append(f"verdicts {verdicts}, expected ['PASS']")
   229	    # Only what the guest printed after it started this attempt counts, and only from our
   230	    # module: the stage-3 note of nvidia_rs, after the stage-2 note, on the same BDF.
   231	    start = text.find("GB202_R595_ATTEMPT_START")
   232	    fresh = text[start:] if start >= 0 else ""
   233	    s3 = re.search(r"\] nvidia_rs (\d{4}:[0-9a-f]{2}:[0-9a-f]{2}\.\d): bringup note 47530001 00000003\b",
   234	                   fresh)
   235	    s2 = s3 and re.search(r"\] nvidia_rs " + re.escape(s3.group(1)) +
   236	                          r": bringup note 47530001 00000002\b", fresh[:s3.start()])
   237	    if not (s3 and s2):
   238	        problems.append("no stage-2 then stage-3 note from nvidia_rs on one BDF after START")
   239	    # Run binding: the guest prints the digests of what it loaded (newer archives).
   240	    m = re.search(r"^GB202_R595_MODULE_SHA256=([0-9a-f]{64})\s*$", text, re.M)
   241	    want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
   242	    if m and want_ko and m.group(1) != want_ko:
   243	        problems.append("guest loaded a module other than the archived one")
   244	    if rc != "0":
   245	        problems.append(f"QEMU rc {rc}")
   246	    ok = not problems
   247	    notes = re.findall(r"bringup note (4753\w{4} \w{8})", text)
   248	    print(json.dumps({"verdict": "PASS" if ok else "FAIL", "qemu_rc": rc,
   249	                      "module_digest_checked": bool(m), "problems": problems, "notes": notes},
   250	                     indent=2))
   251	    return 0 if ok else 1
   252	
   253	
   254	def main() -> int:
   255	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   256	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   257	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   258	    ap.add_argument("--gpu", default=GPU)
   259	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   260	    ap.add_argument("--json", action="store_true")
   261	    a = ap.parse_args()
   262	    if not 1 <= a.level <= 8:
   263	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   264	    pf = preflight(a.gpu)
   265	    # The archived /init decides the level the guest will use.
   266	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   267	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   268	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   269	    if a.json:
   270	        print(json.dumps(out, indent=2))
   271	    else:
   272	        print(json.dumps(pf, indent=2))
   273	        print("\n".join(out["plan"]))
   274	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   275	    return 0 if out["ready"] else 1
   276	
   277	
   278	if __name__ == "__main__":
   279	    raise SystemExit(main())
     1	#!/bin/sh
     2	# Builds the disposable-guest initramfs for ONE R595 GSP boot attempt on GB202
     3	# (tools/blackwell/vfio_gb202_plan.py). Offline: touches no GPU, binds nothing.
     4	#
     5	#   build_gb202_initramfs.sh <gate-enabled nvidia_rs.ko> [bringup level 1..8]
     6	#
     7	# The guest loads the module for the single 10de:2bb1 function it sees, opens its node
     8	# exactly once, prints every 4753xxxx bring-up note and one verdict line, and powers off:
     9	#   GB202_R595_ATTEMPT_PASS   only for note 47530001 00000003 (INIT_DONE, unload, HALTED)
    10	#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
    11	set -eu
    12	ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
    13	KO=${1:?usage: $0 <gate-enabled nvidia_rs.ko> [level]}
    14	LEVEL=${2:-1}
    15	case "$LEVEL" in [1-8]) ;; *) echo "ERROR: level must be 1..8" >&2; exit 1 ;; esac
    16	OUT="$ROOT/target/vm-gb202"
    17	FS="$OUT/root"
    18	FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
    19	KREL=$(uname -r)
    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
    28	    exit 1
    29	fi
    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
    32	cp /usr/bin/busybox "$FS/bin/busybox"
    33	cp "$KO" "$FS/nvidia_rs.ko"
    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
    35	cat > "$FS/init" <<INIT
    36	#!/bin/busybox sh
    37	/bin/busybox --install -s /bin
    38	mount -t proc proc /proc
    39	mount -t sysfs sysfs /sys
    40	mount -t devtmpfs devtmpfs /dev
    41	echo GB202_R595_ATTEMPT_START level=$LEVEL
    42	# Run binding: the digest of the module this guest loads (checked by --score).
    43	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
    44	verdict=FAIL
    45	bdf=""
    46	for d in /sys/bus/pci/devices/*; do
    47	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
    48	done
    49	if [ -z "\$bdf" ]; then
    50	    echo GB202_R595_NO_GPU
    51	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
    52	    node=/dev/nvidia-rs-\$bdf
    53	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
    54	    if [ -c \$node ]; then
    55	        # The single first-open; its result is reported, never retried.
    56	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
    57	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
    58	        echo GB202_R595_CONFIG_BEGIN
    59	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
    60	        else echo GB202_R595_CONFIG_READ_FAIL; fi
    61	        echo GB202_R595_CONFIG_END
    62	        dmesg | grep "bringup note 4753" || true
    63	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    64	        # Literal match (-F): the BDF's dots are not wildcards.
    65	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
    66	            verdict=PASS
    67	        fi
    68	    else
    69	        echo GB202_R595_NO_NODE
    70	        dmesg | grep "bringup note 4753" || true
    71	    fi
    72	else
    73	    echo GB202_R595_INSMOD_FAIL
    74	fi
    75	echo GB202_R595_ATTEMPT_\$verdict
    76	sync
    77	poweroff -f
    78	INIT
    79	chmod +x "$FS/init"
    80	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
    81	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
    82	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
    83	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
    84	gzip -t "$OUT/initramfs.cpio.gz.tmp"
    85	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
    86	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
    87	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
    88	echo "${GATE:-0}" > "$OUT/gate"
    89	echo "$LEVEL" > "$OUT/level"
    90	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
    91	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
    92	# tracked copy in reports/ is restored afterwards (the gate owns that file).
    93	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
    94	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
    95	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
    96	    # there (committed or locally edited) and put it back afterwards.
    97	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
    98	    SAVED="$OUT/report.saved"
    99	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
   100	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
   101	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
   102	        cp "$REPORT" "$OUT/audit-report.json"
   103	    fi
   104	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
   105	fi
   106	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
   107	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"

 succeeded in 0ms:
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
    11	session id: 01a23f6e-5235-78c2-83d6-b0b85b3415dd
    12	--------
    13	user
    14	Adversarial review, round 31. Attempt 4 is scored PASS (reports/blackwell-gb202-r595-attempt-4-analysis.md, log reports/blackwell-gb202-r595-attempt-4-serial.log). Challenge that claim: (1) does the log actually prove GSP-RM INIT_DONE result 0, the post-INIT_DONE RPCs, unload status 0 and RISC-V halted, from our driver, for this attempt only (not replayed from an earlier run)? Check every note against src/nvidia/kernel/gsp_bringup.rs (NOTE_* emission conditions) and tools/blackwell/decode_r595_notes.py. (2) The scorer change in tools/blackwell/vfio_gb202_plan.py score(): it removes kernel console messages that start mid-line to rejoin a split guest line. Can it turn a FAIL into a false PASS (e.g. remove a real FAIL marker, join unrelated lines, or accept a second open)? (3) Is the root-cause attribution (FB hub sysmem flush, attempts 2/3 vs 4) sound given the evidence, and what remains unproven? (4) Anything in the clean teardown (flush restore to 0/0, buffer release with BME on) that is unsafe now that GSP really runs and halts. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: PASS CONFIRMED or PASS NOT CONFIRMED.
    15	codex
    16	I’ll trace the serial output through the note emitters, decoder, and scorer, then check the flush and teardown claims against the code. I’ll keep the review read-only.
    17	exec
    18	/bin/bash -lc "pwd
    19	wc -l reports/blackwell-gb202-r595-attempt-4* src/nvidia/kernel/gsp_bringup.rs tools/blackwell/{decode_r595_notes.py,vfio_gb202_plan.py}
    20	rg -n 'def score|NOTE_|fn .*teardown|flush|BME' tools/blackwell/decode_r595_notes.py src/nvidia/kernel/gsp_bringup.rs tools/blackwell/vfio_gb202_plan.py" in /mnt/6tb/nvdriver
    21	 exited 127 in 0ms:
    22	/mnt/6tb/nvdriver
    23	    93 reports/blackwell-gb202-r595-attempt-4-analysis.md
    24	   495 reports/blackwell-gb202-r595-attempt-4-serial.log
    25	  3756 src/nvidia/kernel/gsp_bringup.rs
    26	   149 tools/blackwell/decode_r595_notes.py
    27	   250 tools/blackwell/vfio_gb202_plan.py
    28	  4743 total
    29	/bin/bash: line 3: rg: command not found
    30	
    31	exec
    32	/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md
    33	nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | tail -180' in /mnt/6tb/nvdriver
    34	 succeeded in 0ms:
    35	     1	# GB202 R595 attempt 4: analysis (2026-12-04) — PASS
    36	     2	
    37	     3	This is the first time **our Rust driver brought GSP-RM 595.99.02 up on a real GB202** (RTX PRO 6000
    38	     4	Blackwell, 10de:2bb1) and unloaded it cleanly.
    39	     5	
    40	     6	**Run:**
    41	     7	- Approved at 13:59 JST. The operator ran `run-attempt.sh`.
    42	     8	- Module `f06c3e79…`, gate 1, `bringup=1`: the attempt-3 build plus the FB hub sysmem-flush fix.
    43	     9	- Same VFIO q35 guest as before.
    44	    10	
    45	    11	**Logs:**
    46	    12	- This run: `reports/blackwell-gb202-r595-attempt-4-serial.log`
    47	    13	- Attempts 1–3: `reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log`
    48	    14	
    49	    15	**Verdict:** `vfio_gb202_plan.py --score` reports **PASS**: QEMU rc 0, `GB202_R595_OPEN_RC=0`, the
    50	    16	stage-3 note, and `GB202_R595_ATTEMPT_PASS`.
    51	    17	
    52	    18	## Timeline (guest clock, decoded with `tools/blackwell/decode_r595_notes.py`)
    53	    19	
    54	    20	| t (s) | Note | Meaning |
    55	    21	|---|---|---|
    56	    22	| 0.450 | `47530002 9`, `47530001 1` | GB20x family; R595 boot entered |
    57	    23	| 0.492 | `47530003 0457f7f0` | `gsp_ga10x.bin` 595.99.02 loaded |
    58	    24	| 3.657 | `47530008/09 0/0` | FB hub sysmem-flush pair at admission is the reset value, as required |
    59	    25	| 3.657 | `4753000a/0b 01148000/0` | Flush pair programmed. The single readback matches the flush page bus address `0x01148000` |
    60	    26	| 3.660 | `47530001 2` | Staging done, WPR meta written; FSP COT, GSP-FMC and GSP-RM start follow |
    61	    27	| 4.760 | `47530023 00002d03` | **INIT_DONE accepted** (result 0). `SET_GUEST_SYSTEM_INFO` answered, version 0x2d.03 |
    62	    28	| 4.763 | `47530020 00017e5f` | `GET_GSP_STATIC_INFO`: FB = 0x17e5f MiB = **97,887 MiB (96 GB)** |
    63	    29	| 4.763 | `47530021 c2000006` | GSP-RM internal client handle `0xc2000006` |
    64	    30	| 4.936 | `47530005 0` | Unload RPC (`UNLOADING_GUEST_DRIVER`) status 0 |
    65	    31	| 4.936 | `47530006 3` | GSP suspended (bit 1) and **RISC-V halted (bit 0)** |
    66	    32	| 4.936 | `47530004 3`, `47530001 3` | Stage 3: INIT_DONE, unload and HALTED |
    67	    33	| 4.936 | `47530007 0` | Boot exit: success, after retirement |
    68	    34	
    69	    35	Other evidence:
    70	    36	- No `NVDUMP` failure dump was printed, which is correct for a pass.
    71	    37	- There was no park (`dead000x`).
    72	    38	- The buffers were released, after the flush pair was verifiably restored to 0/0.
    73	    39	
    74	    40	## Root cause of attempts 1–3, confirmed
    75	    41	
    76	    42	Attempts 2 and 3 reached GSP-RM, which answered INIT_DONE with `0x40` (`NV_ERR_INVALID_STATE`).
    77	    43	Attempt 1 most likely failed the same way: the strict header check it still had threw the reply
    78	    44	away.
    79	    45	
    80	    46	- **Stock.** Kernel RM, as a GSP client, programs `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`
    81	    47	  (0x8a1d58/5c) in `kmemsysConstructEngine`, before GSP boots
    82	    48	  (`kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`).
    83	    49	- **GSP-RM.** It only asserts the pair, in `kmemsysStatePreLoad` →
    84	    50	  `kmemsysAssertSysmemFlushBufferValid_GB10B`. A zero/zero pair returns `NV_ERR_INVALID_STATE`.
    85	    51	- **Ours.** We never programmed it. Attempt 4 differs from attempt 3 only in this, and the
    86	    52	  failure disappeared.
    87	    53	
    88	    54	The earlier `GspSystemInfo` fixes from the oracle run were real divergences from stock and stay
    89	    55	in. They were not this failure.
    90	    56	
    91	    57	## Scorer fix
    92	    58	
    93	    59	The serial console is shared, so a kernel message landed in the middle of the guest's open-result
    94	    60	line:
    95	    61	
    96	    62	    GB202_R595_OPEN_[    4.936387] nvidia_rs ...: bringup note 47530007 00000000
    97	    63	    RC=0
    98	    64	
    99	    65	The first `--score` therefore said FAIL. `vfio_gb202_plan.py --score` now:
   100	    66	- normalises CR/LF;
   101	    67	- removes a kernel message that starts mid-line, which rejoins the guest line.
   102	    68	
   103	    69	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
   104	    70	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
   105	    71	
   106	    72	## GPU state and safe return
   107	    73	
   108	    74	GSP-RM was unloaded and halted, and every buffer was released after the flush pair was restored.
   109	    75	This is the cleanest end state of any run so far. Return the GPU by the usual procedure: reset
   110	    76	while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
   111	    77	
   112	    78	## What this does not yet cover (the driver is not complete)
   113	    79	
   114	    80	- **Bring-up levels 2–8 on GB202 R595,** and the live R595 session (level ≥ 9). The live session
   115	    81	  is gated off: the forwarding layer, session lock and teardown need finishing, and so does the
   116	    82	  flush-pair handover for it (Codex round 28, S6).
   117	    83	- **Bare-metal parity:**
   118	    84	  - real ACPI data;
   119	    85	  - chipset tables;
   120	    86	  - the window-channel flag on display-less SKUs;
   121	    87	  - PCIe Device Control and LTR. The config dumps from both guests are available for comparison.
   122	    88	- **Repeatability:** one PASS is one sample.
   123	    89	
   124	    90	## Housekeeping
   125	    91	
   126	    92	- The source gate is back to `R595_GB20X_FSP_BOOT_ENABLED = false`, and the module is rebuilt.
   127	    93	- `run-attempt.sh` still lacks `-no-reboot`.
   128	   316	[    0.285381] VFS: Dquot-cache hash table entries: 512 (order 0, 4096 bytes)
   129	   317	[    0.286842] AppArmor: AppArmor Filesystem Enabled
   130	   318	[    0.286867] acpi PNP0C01:00: Reserved [mem 0xb0000000-0xbfffffff]
   131	   319	[    0.286887] pnp: PnP ACPI init
   132	   320	[    0.287397] pnp: PnP ACPI: found 4 devices
   133	   321	[    0.293512] clocksource: acpi_pm: mask: 0xffffff max_cycles: 0xffffff, max_idle_ns: 2085701024 ns
   134	   322	[    0.293575] NET: Registered PF_INET protocol family
   135	   323	[    0.293666] IP idents hash table entries: 131072 (order: 8, 1048576 bytes, linear)
   136	   324	[    0.303041] tcp_listen_portaddr_hash hash table entries: 4096 (order: 4, 65536 bytes, linear)
   137	   325	[    0.303063] Table-perturb hash table entries: 65536 (order: 6, 262144 bytes, linear)
   138	   326	[    0.303094] TCP established hash table entries: 65536 (order: 7, 524288 bytes, linear)
   139	   327	[    0.303180] TCP bind hash table entries: 65536 (order: 9, 2097152 bytes, linear)
   140	   328	[    0.303254] TCP: Hash tables configured (established 65536 bind 65536)
   141	   329	[    0.303304] MPTCP token hash table entries: 8192 (order: 6, 196608 bytes, linear)
   142	   330	[    0.303332] UDP hash table entries: 4096 (order: 6, 262144 bytes, linear)
   143	   331	[    0.303361] UDP-Lite hash table entries: 4096 (order: 6, 262144 bytes, linear)
   144	   332	[    0.303404] NET: Registered PF_UNIX/PF_LOCAL protocol family
   145	   333	[    0.303413] NET: Registered PF_XDP protocol family
   146	   334	[    0.303422] pci_bus 0000:00: resource 4 [io  0x0000-0x0cf7 window]
   147	   335	[    0.303424] pci_bus 0000:00: resource 5 [io  0x0d00-0xffff window]
   148	   336	[    0.303425] pci_bus 0000:00: resource 6 [mem 0x000a0000-0x000bffff window]
   149	   337	[    0.303426] pci_bus 0000:00: resource 7 [mem 0x80000000-0xafffffff window]
   150	   338	[    0.303426] pci_bus 0000:00: resource 8 [mem 0xc0000000-0xfebfffff window]
   151	   339	[    0.303427] pci_bus 0000:00: resource 9 [mem 0xe0000000000-0xe7fffffffff window]
   152	   340	[    0.303502] pci 0000:00:04.0: extending delay after power-on from D3hot to 20 msec
   153	   341	[    0.303549] PCI: CLS 64 bytes, default 64
   154	   342	[    0.303575] PCI-DMA: Using software bounce buffering for IO (SWIOTLB)
   155	   343	[    0.303575] software IO TLB: mapped [mem 0x0000000078042000-0x000000007c042000] (64MB)
   156	   344	[    0.303595] clocksource: tsc: mask: 0xffffffffffffffff max_cycles: 0x3143404a908, max_idle_ns: 440795209397 ns
   157	   345	[    0.303650] Trying to unpack rootfs image as initramfs...
   158	   346	[    0.304087] Initialise system trusted keyrings
   159	   347	[    0.304096] Key type blacklist registered
   160	   348	[    0.305042] workingset: timestamp_bits=36 max_order=21 bucket_order=0
   161	   349	[    0.305295] squashfs: version 4.0 (2009/01/31) Phillip Lougher
   162	   350	[    0.305391] fuse: init (API version 7.45)
   163	   351	[    0.310376] integrity: Platform Keyring initialized
   164	   352	[    0.310383] integrity: Machine keyring initialized
   165	   353	[    0.316694] Key type asymmetric registered
   166	   354	[    0.316696] Asymmetric key parser 'x509' registered
   167	   355	[    0.316725] Block layer SCSI generic (bsg) driver version 0.4 loaded (major 242)
   168	   356	[    0.316843] io scheduler mq-deadline registered
   169	   357	[    0.319011] ledtrig-cpu: registered to indicate activity on CPUs
   170	   358	[    0.319107] input: Power Button as /devices/platform/LNXPWRBN:00/input/input0
   171	   359	[    0.319148] ACPI: button: Power Button [PWRF]
   172	   360	[    0.321236] Serial: 8250/16550 driver, 32 ports, IRQ sharing enabled
   173	   361	[    0.342893] 00:03: ttyS0 at I/O 0x3f8 (irq = 4, base_baud = 115200) is a 16550A
   174	   362	[    0.344639] Linux agpgart interface v0.103
   175	   363	[    0.345886] loop: module loaded
   176	   364	[    0.345994] ACPI: bus type drm_connector registered
   177	   365	[    0.346084] tun: Universal TUN/TAP device driver, 1.6
   178	   366	[    0.346103] PPP generic driver version 2.4.2
   179	   367	[    0.346158] i8042: PNP: PS/2 Controller [PNP0303:KBD,PNP0f13:MOU] at 0x60,0x64 irq 1,12
   180	   368	[    0.346865] serio: i8042 KBD port at 0x60,0x64 irq 1
   181	   369	[    0.346870] serio: i8042 AUX port at 0x60,0x64 irq 12
   182	   370	[    0.346922] mousedev: PS/2 mouse device common for all mice
   183	   371	[    0.347004] rtc_cmos PNP0B00:00: RTC can wake from S4
   184	   372	[    0.347378] rtc_cmos PNP0B00:00: registered as rtc0
   185	   373	[    0.347449] rtc_cmos PNP0B00:00: setting system clock to 2026-12-04T05:00:20 UTC (1796360420)
   186	   374	[    0.347487] rtc_cmos PNP0B00:00: alarms up to one day, y3k, 242 bytes nvram, hpet irqs
   187	   375	[    0.347491] i2c_dev: i2c /dev entries driver
   188	   376	[    0.347500] device-mapper: core: CONFIG_IMA_DISABLE_HTABLE is disabled. Duplicate IMA measurements will not be recorded in the IMA log.
   189	   377	[    0.347509] device-mapper: uevent: version 1.0.3
   190	   378	[    0.347532] device-mapper: ioctl: 4.50.0-ioctl (2025-04-28) initialised: dm-devel@lists.linux.dev
   191	   379	[    0.347535] intel_pstate: CPU model not supported
   192	   380	[    0.347569] drop_monitor: Initializing network drop monitor service
   193	   381	[    0.347630] NET: Registered PF_INET6 protocol family
   194	   382	[    0.347799] Segment Routing with IPv6
   195	   383	[    0.347803] In-situ OAM (IOAM) with IPv6
   196	   384	[    0.347814] NET: Registered PF_PACKET protocol family
   197	   385	[    0.347839] Key type dns_resolver registered
   198	   386	[    0.349189] input: AT Translated Set 2 keyboard as /devices/platform/i8042/serio0/input/input1
   199	   387	[    0.349230] IPI shorthand broadcast: enabled
   200	   388	[    0.350054] sched_clock: Marking stable (289001210, 60943709)->(354319988, -4375069)
   201	   389	[    0.352703] registered taskstats version 1
   202	   390	[    0.355075] Loading compiled-in X.509 certificates
   203	   391	[    0.355342] Loaded X.509 cert 'Build time autogenerated kernel key: bc1de7c2f3460e237ee5eab5e5f0f3a3509765a0'
   204	   392	[    0.355543] Loaded X.509 cert 'Canonical Ltd. Live Patch Signing 2025 Kmod: d541cef61dc7e793b7eb7e899970a2eef0b5dc8c'
   205	   393	[    0.355746] Loaded X.509 cert 'Canonical Ltd. Live Patch Signing: 14df34d1a87cf37625abec039ef2bf521249b969'
   206	   394	[    0.355956] Loaded X.509 cert 'Canonical Ltd. Kernel Module Signing 2025 Kmod: 4627603d2357a2a3f81006370894c221175893e9'
   207	   395	[    0.356170] Loaded X.509 cert 'Canonical Ltd. Kernel Module Signing: 88f752e560a1e0737e31163a466ad7b70a850c19'
   208	   396	[    0.356171] blacklist: Loading compiled-in revocation X.509 certificates
   209	   397	[    0.356190] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing: 61482aa2830d0ab2ad5af10b7250da9033ddcef0'
   210	   398	[    0.356208] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2017): 242ade75ac4a15e50d50c84b0d45ff3eae707a03'
   211	   399	[    0.356223] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (ESM 2018): 365188c1d374d6b07c3c8f240f8ef722433d6a8b'
   212	   400	[    0.356228] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2019): c0746fd6c5da3ae827864651ad66ae47fe24b3e8'
   213	   401	[    0.356234] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v1): a8d54bbb3825cfb94fa13c9f8a594a195c107b8d'
   214	   402	[    0.356238] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v2): 4cf046892d6fd3c9a5b03f98d845f90851dc6a8c'
   215	   403	[    0.356245] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v3): 100437bb6de6e469b581e61cd66bce3ef4ed53af'
   216	   404	[    0.356249] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (Ubuntu Core 2019): c1d57b8f6b743f23ee41f4f7ee292f06eecadfb9'
   217	   405	[    0.358184] Demotion targets for Node 0: null
   218	   406	[    0.358246] Key type .fscrypt registered
   219	   407	[    0.358247] Key type fscrypt-provisioning registered
   220	   408	[    0.358278] Key type big_key registered
   221	   409	[    0.426714] Freeing initrd memory: 65080K
   222	   410	[    0.427302] Key type encrypted registered
   223	   411	[    0.427304] AppArmor: AppArmor sha256 policy hashing enabled
   224	   412	[    0.427306] ima: No TPM chip found, activating TPM-bypass!
   225	   413	[    0.427309] Loading compiled-in module X.509 certificates
   226	   414	[    0.427539] Loaded X.509 cert 'Build time autogenerated kernel key: bc1de7c2f3460e237ee5eab5e5f0f3a3509765a0'
   227	   415	[    0.427540] ima: Allocated hash algorithm: sha256
   228	   416	[    0.427550] ima: No architecture policies found
   229	   417	[    0.427560] evm: Initialising EVM extended attributes:
   230	   418	[    0.427560] evm: security.selinux
   231	   419	[    0.427561] evm: security.SMACK64
   232	   420	[    0.427561] evm: security.SMACK64EXEC
   233	   421	[    0.427561] evm: security.SMACK64TRANSMUTE
   234	   422	[    0.427561] evm: security.SMACK64MMAP
   235	   423	[    0.427561] evm: security.apparmor
   236	   424	[    0.427562] evm: security.ima
   237	   425	[    0.427562] evm: security.capability
   238	   426	[    0.427562] evm: HMAC attrs: 0x1
   239	   427	[    0.427722] PM:   Magic number: 6:825:10
   240	   428	[    0.427750] memory memory54: hash matches
   241	   429	[    0.427858] RAS: Correctable Errors collector initialized.
   242	   430	[    0.427954] clk: Disabling unused clocks
   243	   431	[    0.427955] PM: genpd: Disabling unused power domains
   244	   432	[    0.434892] Freeing unused decrypted memory: 2028K
   245	   433	[    0.435403] Freeing unused kernel image (initmem) memory: 5316K
   246	   434	[    0.435421] Write protecting the kernel read-only data: 43008k
   247	   435	[    0.435609] Freeing unused kernel image (text/rodata gap) memory: 648K
   248	   436	[    0.435860] Freeing unused kernel image (rodata/data gap) memory: 1712K
   249	   437	[    0.441195] x86/mm: Checked W+X mappings: passed, no W+X pages found.
   250	   438	[    0.441200] Run /init as init process
   251	   439	GB202_R595_ATTEMPT_START level=1
   252	   440	[    0.446800] nvidia_rs: loading out-of-tree module taints kernel.
   253	   441	[    0.446807] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
   254	   442	[    0.449488] ACPI: \_SB_.GSIH: Enabled at IRQ 23
   255	   443	[    0.449570] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
   256	   444	[    0.449594] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
   257	   445	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
   258	   446	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
   259	   447	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
   260	   448	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
   261	   449	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
   262	   450	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
   263	   451	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
   264	   452	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
   265	   453	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
   266	   454	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
   267	   455	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
   268	   456	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
   269	   457	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
   270	   458	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
   271	   459	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
   272	   460	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
   273	   461	RC=0
   274	   462	GB202_R595_CONFIG_BEGIN
   275	   463	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
   276	   464	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
   277	   465	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
   278	   466	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
   279	   467	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
   280	   468	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
   281	   469	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
   282	   470	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
   283	   471	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
   284	   472	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
   285	   473	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
   286	   474	*
   287	   475	00000100
   288	   476	GB202_R595_CONFIG_END
   289	   477	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
   290	   478	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
   291	   479	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
   292	   480	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
   293	   481	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
   294	   482	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
   295	   483	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
   296	   484	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
   297	   485	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
   298	   486	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
   299	   487	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
   300	   488	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
   301	   489	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
   302	   490	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
   303	   491	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
   304	   492	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
   305	   493	GB202_R595_ATTEMPT_PASS
   306	   494	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
   307	   495	[    4.950887] reboot: Power down
   308	
   309	exec
   310	/bin/bash -lc "grep -nE 'NOTE_|flush_|halted|retire|suspend|INIT_DONE|fn .*boot' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
   311	 succeeded in 0ms:
   312	13://! - `_nv041450rm`: `kgspWaitForRmInitDone` (`GSP_INIT_DONE` `0x1001`, `GSP_RUN_CPU_SEQUENCER` `0x1002`, `GSP_POST_NOCAT_RECORD` `0x1020`)
   313	77:const NOTE_GSP_STAGE: u32 = 0x4753_0001;
   314	78:const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
   315	79:const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
   316	80:const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
   317	81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
   318	82:/// R595 boot-path unload: bit 0 HALTED observed, bit 1 processor suspended.
   319	83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
   320	84:/// Post-INIT_DONE RPCs: +0 FB MiB, +1 internal client handle, +2 failure status,
   321	86:const NOTE_GSP_STATIC_INFO: u32 = 0x4753_0020;
   322	88:const NOTE_GB20X_DIAG: u32 = 0x4753_0010;
   323	433:fn prepare_boot_payload_dma(
   324	538:    .and_then(|_| dma.flush_backing(&radix3.backing).map_err(|e| e.0))
   325	539:    .and_then(|_| dma.flush_backing(&signature.backing).map_err(|e| e.0))
   326	540:    .and_then(|_| dma.flush_backing(&crash_report.backing).map_err(|e| e.0));
   327	546:            if let Err(e) = dma.flush_backing(&chunk.backing) {
   328	557:        Ok(()) => dma.flush_backing(&bootloader.backing).map_err(|e| e.0),
   329	585:fn payload_boot_dma(ws: &mut GspWorkspace) -> Result<(u64, u64, u64, (u64, u64)), i32> {
   330	723:            .flush_backing(&self.cmdq_dma.backing)
   331	768:            .flush_backing(&self.cmdq.backing)
   332	1451:        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
   333	1453:            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
   334	1458:            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
   335	1461:                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
   336	1463:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
   337	1511:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
   338	2041:pub const fn is_gsp_rm_arch(boot_id: &BootId) -> bool {
   339	2127:                let _ = self.dma.flush_backing(&b.backing);
   340	2132:                    let _ = self.dma.flush_backing(&b.backing);
   341	2176:/// caller must keep the workspace and its DMA context (`retire_r595`).
   342	2207:/// or GSP confirmed halted). Any buffer that fails to release, or a DMA context that fails
   343	2212:fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
   344	2217:    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
   345	2345:fn r595_bootstrap_available(fw_family: GspFirmwareChipFamily) -> bool {
   346	2439:fn note_gb20x_diag(pci: *mut core::ffi::c_void, d: &nv_rs_core::gpu::gsp_boot_gb20x::Gb20xDiag) {
   347	2451:        unsafe { nv_rs_bringup_note(pci, NOTE_GB20X_DIAG + i as u32, *v) };
   348	2457:const NOTE_R595_FAILURE: u32 = 0x4753_0030;
   349	2475:        nv_rs_bringup_note(pci, NOTE_R595_FAILURE, step as u32);
   350	2476:        nv_rs_bringup_note(pci, NOTE_R595_FAILURE + 1, status.0);
   351	2480:    let base = NOTE_R595_FAILURE + nv_rs_core::gpu::gsp_boot_r595::R595_SNAPSHOT_WORDS as u32;
   352	2487:        unsafe { nv_rs_bringup_note(pci, NOTE_R595_BOOT_EVENTS + i as u32, *v) };
   353	2499:        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
   354	2503:const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
   355	2614:    dma.flush_backing(&img.backing).map_err(|e| e.0)?;
   356	2628:    dma.flush_backing(&params.backing).map_err(|e| e.0)?;
   357	2634:/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
   358	2639:fn boot_gsp_rm_r595(
   359	2649:    // Terminal note for every exit, after retirement or parking (Codex round 16): 0 on
   360	2655:/// `NOTE_R595_EXIT`: 0 on success, else `phase << 16 | -errno`. Phase 0 is the R595 entry
   361	2663:    unsafe { nv_rs_bringup_note(pci, NOTE_R595_EXIT, v) };
   362	2666:/// Where a `gsp_abi=595` boot was when it returned (`NOTE_R595_EXIT` bits 16..).
   363	2678:    /// Clock boost, WPR2, FB size, FSP/COT, INIT_DONE, post-init RPCs and unload.
   364	2684:const NOTE_R595_EXIT: u32 = 0x4753_0007;
   365	2687:const NOTE_R595_FLUSH: u32 = 0x4753_0008;
   366	2690:fn boot_gsp_rm_r595_phased(
   367	2736:        let _ = retire_r595(gpu_id, pci, ws, dma);
   368	2769:            nv_rs_bringup_note(pci, NOTE_R595_FLUSH, flush.0);
   369	2770:            nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 1, flush.1);
   370	2778:        let _ = retire_r595(gpu_id, pci, ws, dma);
   371	2785:        let _ = retire_r595(gpu_id, pci, ws, dma);
   372	2790:    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
   373	2792:    let mut halted = false;
   374	2796:    let mut flush_touched = false;
   375	2817:            // before GSP-RM starts, which only asserts it (attempts 2 and 3: INIT_DONE
   376	2819:            let flush_pa = st.r595_flush.as_ref().ok_or(-12)?.mapping.address;
   377	2820:            let words = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_sysmem_flush_words(flush_pa)
   378	2822:            flush_touched = true;
   379	2827:                nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 2, rb.0);
   380	2828:                nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 3, rb.1);
   381	2877:        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
   382	2878:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
   383	2975:        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
   384	2984:            // `pRpc->bFatalError` is not cleared by INIT_DONE: a fatal event during the wait
   385	3001:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
   386	3017:                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
   387	3018:                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
   388	3020:            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
   389	3024:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
   390	3038:        halted = unloaded.halted;
   391	3046:        // the suspend / HALTED observations (bit 1 / bit 0).
   392	3050:                NOTE_GSP_UNLOAD,
   393	3058:                NOTE_GSP_UNLOAD_STATE,
   394	3059:                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
   395	3067:            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
   396	3068:            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
   397	3100:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
   398	3104:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
   399	3108:    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
   400	3112:        halted,
   401	3114:        cot_sent && !halted && stop_gsp_engine(lease, family),
   402	3122:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
   403	3128:        if flush_touched {
   404	3139:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
   405	3141:                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
   406	3149:        if !retire_r595(gpu_id, pci, ws, dma) {
   407	3157:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
   408	3159:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
   409	3217:///    `GSP_RUN_CPU_SEQUENCER` (`0x1002`) + `GSP_INIT_DONE` (`0x1001`) RPC handshake loop.
   410	3221:pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
   411	3232:        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
   412	3233:        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
   413	3275:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
   414	3279:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
   415	3389:        dma.flush_backing(&wpr_dma.backing).map_err(|e| e.0)?;
   416	3390:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
   417	3410:            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, outcome.sequencer_cmds_executed);
   418	3411:            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
   419	
   420	exec
   421	/bin/bash -lc 'nl -ba tools/blackwell/decode_r595_notes.py
   422	nl -ba tools/blackwell/vfio_gb202_plan.py' in /mnt/6tb/nvdriver
   423	 succeeded in 0ms:
   424	     1	#!/usr/bin/env python3
   425	     2	"""Decode the R595 bring-up notes (`bringup note 4753xxxx vvvvvvvv`) of a GB202 attempt log.
   426	     3	
   427	     4	    decode_r595_notes.py reports/blackwell-gb202-r595-attempt-serial.log
   428	     5	
   429	     6	Read-only. Each note appears twice in an attempt log (console + the guest's dmesg grep);
   430	     7	the first occurrence of each id is used. Layout: src/nvidia/kernel/gsp_bringup.rs
   431	     8	(NOTE_*), `gsp_boot_r595::r595_failure_snapshot`, `gsp_fsp::last_response_fields`,
   432	     9	`gsp_boot_r595::diag`.
   433	    10	"""
   434	    11	from __future__ import annotations
   435	    12	
   436	    13	import re
   437	    14	import sys
   438	    15	
   439	    16	STEPS = {1: "start (FSP/COT)", 2: "send GSP_SET_SYSTEM_INFO", 3: "send SET_REGISTRY",
   440	    17	         4: "confirm running (lockdown/FMC/mailbox/CPUCTL)", 5: "link status queue",
   441	    18	         6: "wait INIT_DONE", 7: "done"}
   442	    19	SNAPSHOT = ["step", "status", "MAILBOX0", "MAILBOX1", "RISCV_CPUCTL", "HWCFG2",
   443	    20	            "GSP_FMC_ERROR", "FSP_BOOT_SCRATCH", "elem.seqNum", "elem.elemCount",
   444	    21	            "rpc.header_version", "rpc.length", "rpc.function", "rpc.rpc_result",
   445	    22	            "last_rx_reject", "statq.read_ptr", "statq.write_ptr", "cmdq.write_ptr",
   446	    23	            "cmdq.read_ptr(GSP)", "rx_records", "rx_hist[-4]", "rx_hist[-3]", "rx_hist[-2]",
   447	    24	            "rx_hist[-1]", "load_exec", "fsp.nvdm_type", "fsp.taskId", "fsp.commandNvdmType",
   448	    25	            "fsp.errorCode"]
   449	    26	REJECT = {1: "element count", 2: "incomplete record", 3: "checksum", 4: "sequence",
   450	    27	          5: "RPC length", 6: "consume"}
   451	    28	FUNCS = {0x1001: "GSP_INIT_DONE", 0x1002: "GSP_RUN_CPU_SEQUENCER", 0x1006: "OS_ERROR_LOG",
   452	    29	         0x100c: "UCODE_LIBOS_PRINT", 0x101c: "GSP_LOCKDOWN_NOTICE",
   453	    30	         0x1020: "GSP_POST_NOCAT_RECORD", 0x1025: "FORCED_DRIVER_SHUTDOWN",
   454	    31	         0x1026: "GSP_LOAD_EXEC_GENERIC_BOOTLOADER", 0x1027: "GSP_LOAD_EXEC_HS_BINARY",
   455	    32	         0x1029: "PMU_HALTED", 0x101a: "PFM_REQ_HNDLR_STATE_SYNC_CALLBACK", 0x41: "GET_GSP_STATIC_INFO", 0x48: "GSP_SET_SYSTEM_INFO",
   456	    33	         0x49: "SET_REGISTRY", 0x47: "CONTINUATION_RECORD"}
   457	    34	
   458	    35	
   459	    36	def main(path: str) -> int:
   460	    37	    notes: dict[int, int] = {}
   461	    38	    order: list[int] = []
   462	    39	    unload: list[int] = []
   463	    40	    seen: set[tuple[str, str, int, int]] = set()
   464	    41	    pat = r"\[\s*([0-9.]+)\] \S+ (\S+): bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})"
   465	    42	    for m in re.finditer(pat, open(path, errors="replace").read()):
   466	    43	        k, v = int(m.group(3), 16), int(m.group(4), 16)
   467	    44	        # The guest replays dmesg after the open: same timestamp, BDF, id and value.
   468	    45	        rec = (m.group(1), m.group(2), k, v)
   469	    46	        if rec in seen:
   470	    47	            continue
   471	    48	        seen.add(rec)
   472	    49	        if k == 0x47530001:  # stages repeat legitimately; keep them in order
   473	    50	            order.append(v)
   474	    51	        if k == 0x47530005:  # unload status, then teardown verdict (dead000x)
   475	    52	            unload.append(v)
   476	    53	        notes.setdefault(k, v)
   477	    54	    print("stages:", order)
   478	    55	    print("unload result / teardown verdict notes (0x47530005):",
   479	    56	          " ".join(f"0x{v:08x}" for v in unload))
   480	    57	    for k, label in [(0x47530002, "fw family"), (0x47530003, "fw size/err"),
   481	    58	                     (0x47530023, "guest-info version (major<<8|minor)"),
   482	    59	                     (0x47530020, "static info: FB MiB"),
   483	    60	                     (0x47530021, "static info: hInternalClient"),
   484	    61	                     (0x47530022, "POST-INIT FAILURE status (primary boot error)"),
   485	    62	                     (0x47530006, "unload state (b0 halted, b1 suspended)")]:
   486	    63	        if k in notes:
   487	    64	            print(f"{label}: 0x{notes[k]:08x}")
   488	    65	    if 0x47530007 in notes:
   489	    66	        v = notes[0x47530007]
   490	    67	        phases = {0: "entry (bootstrap/claim/recovery latch/firmware)", 1: "admission", 2: "prepare (alloc/staging)", 3: "pre-boot checks",
   491	    68	                  4: "bus master", 5: "boot (FSP/COT .. unload)", 6: "teardown"}
   492	    69	        print("boot exit (0x47530007):", "success" if v == 0 else
   493	    70	              f"phase {v >> 16} {phases.get(v >> 16, '?')}, errno -{v & 0xffff}")
   494	    71	    else:
   495	    72	        print("boot exit (0x47530007): missing (the boot never returned, or an older module)")
   496	    73	    fl = [notes.get(0x47530008 + i) for i in range(4)]
   497	    74	    if any(v is not None for v in fl):
   498	    75	        f = lambda v: "missing" if v is None else f"0x{v:08x}"
   499	    76	        print(f"FB hub sysmem flush: at admission LO {f(fl[0])} HI {f(fl[1])} (must be 0/0); "
   500	    77	              f"programmed readback LO {f(fl[2])} HI {f(fl[3])}")
   501	    78	    verdicts = {0xdead0001: "parked: COT sent, HALTED not seen", 0xdead0002: "clock-boost disable failed",
   502	    79	                0xdead0003: "buffer release failed (parked)", 0xdead0004: "bus-master clear failed",
   503	    80	                0xdead0005: "clock-boost disable skipped: register lock unavailable",
   504	    81	                0xdead0006: "sysmem-flush registers not restored (parked)"}
   505	    82	    for v in unload:
   506	    83	        if v in verdicts:
   507	    84	            print(f"  0x{v:08x}: {verdicts[v]}")
   508	    85	    snap = [notes.get(0x47530030 + i) for i in range(len(SNAPSHOT))]
   509	    86	    if snap[0] is not None:
   510	    87	        print("-- R595 failure snapshot --")
   511	    88	        for name, v in zip(SNAPSHOT, snap):
   512	    89	            if v is None:
   513	    90	                continue
   514	    91	            extra = ""
   515	    92	            if v == 0xfffffffe and name in ("MAILBOX0", "MAILBOX1", "RISCV_CPUCTL"):
   516	    93	                extra = "not read (GSP target mask still held by FSP)"
   517	    94	            elif name == "step":
   518	    95	                extra = STEPS.get(v, "?")
   519	    96	            elif name in ("rpc.function",) or name.startswith("rx_hist"):
   520	    97	                extra = FUNCS.get(v, "")
   521	    98	            elif name == "last_rx_reject" and v:
   522	    99	                extra = f"{REJECT.get(v >> 24, '?')}, elemCount {(v >> 16) & 0xff}, seq {v & 0xffff}"
   523	   100	            elif name == "fsp.nvdm_type" and v == 0xff:
   524	   101	                extra = "response unavailable (none received, or unparsable)"
   525	   102	            elif name == "load_exec" and v:
   526	   103	                extra = f"{v >> 16} request(s), last {FUNCS.get(v & 0xffff, hex(v & 0xffff))}"
   527	   104	            print(f"  {name:22} 0x{v:08x} {extra}")
   528	   105	    ev = [notes.get(0x47530050 + i) for i in range(40)]
   529	   106	    if any(w is not None for w in ev):
   530	   107	        print("-- boot events --")
   531	   108	        fmt = lambda w: "missing" if w is None else str(w)
   532	   109	        print(f"  load_exec 0x{ev[0] or 0:08x}, OS_ERROR_LOG count {fmt(ev[1])}, "
   533	   110	              f"exceptType/Xid {fmt(ev[2])}, prev Xid {fmt(ev[3])}")
   534	   111	        text = b""
   535	   112	        complete = True
   536	   113	        for w in ev[4:20]:
   537	   114	            if w is None:
   538	   115	                complete = False
   539	   116	                break
   540	   117	            text += w.to_bytes(4, "little")
   541	   118	        text = text.split(b"\0")[0]
   542	   119	        tail = "" if complete else " [incomplete: words missing]"
   543	   120	        print(f"  first error text: {text.decode(errors='replace')!r}{tail}")
   544	   121	        hs = ev[20:40]
   545	   122	        if any(hs):
   546	   123	            names = ["imemPhysAddr.lo", "imemPhysAddr.hi", "dmemPhysAddr.lo", "dmemPhysAddr.hi",
   547	   124	                     "reserved64", "reserved64", "reserved64", "reserved64", "ucodeImemVA",
   548	   125	                     "ucodeImemPA", "ucodeImemSize", "ucodeDmemVA", "ucodeDmemPA",
   549	   126	                     "ucodeDmemSize", "hsSigDmemAddr", "engineIdMask", "ucodeId",
   550	   127	                     "reserved32", "reserved32", "reserved32"]
   551	   128	            print("  first GSP_LOAD_EXEC_HS_BINARY params:")
   552	   129	            for n, w in zip(names, hs):
   553	   130	                print(f"    {n:16} {'missing' if w is None else f'0x{w:08x}'}")
   554	   131	    diag = [notes.get(0x47530010 + i) for i in range(8)]
   555	   132	    if diag[0] is not None:
   556	   133	        names = ["stage", "status", "FSP_BOOT_SCRATCH", "GSP_FMC_ERROR", "MAILBOX0", "MAILBOX1",
   557	   134	                 "HWCFG2", "RISCV_CPUCTL"]
   558	   135	        print("-- GB20x FSP diag --")
   559	   136	        for n, d in zip(names, diag):
   560	   137	            if d is None:
   561	   138	                print(f"  {n:16} missing")
   562	   139	            elif d == 0xfffffffe and (n in ("MAILBOX0", "MAILBOX1", "RISCV_CPUCTL")
   563	   140	                                      or diag[0] == 1):  # SigningMaterial: nothing captured
   564	   141	                print(f"  {n:16} not read" + (" (GSP target mask still held by FSP)"
   565	   142	                                               if diag[0] != 1 else " (refused before GPU access)"))
   566	   143	            else:
   567	   144	                print(f"  {n:16} 0x{d:08x}")
   568	   145	    return 0
   569	   146	
   570	   147	
   571	   148	if __name__ == "__main__":
   572	   149	    sys.exit(main(sys.argv[1]))
   573	     1	#!/usr/bin/env python3
   574	     2	"""Read-only preflight and launch plan for the first R595 GSP boot of the RTX PRO 6000
   575	     3	Blackwell (GB202, 10de:2bb1) inside a disposable VFIO guest.
   576	     4	
   577	     5	This tool never binds, unbinds, loads modules or starts QEMU. It checks what can be
   578	     6	checked without touching the GPU and prints the exact steps for the operator session,
   579	     7	which needs the user's and Muse's explicit go (the GPU drives the desktop).
   580	     8	
   581	     9	Acceptance for the first attempt (Codex round 6): one bounded first-open at a bring-up
   582	    10	level < 9 with `runtime_engines=0`; success = bring-up note `47530001 00000003`
   583	    11	(INIT_DONE, unload RPC answered, valid HALTED). Any other outcome is a failed attempt and
   584	    12	the guest is disposed of; the GPU is not returned to the desktop driver before a
   585	    13	verified function-level reset.
   586	    14	"""
   587	    15	from __future__ import annotations
   588	    16	
   589	    17	import argparse
   590	    18	import hashlib
   591	    19	import json
   592	    20	import os
   593	    21	import re
   594	    22	import subprocess
   595	    23	from pathlib import Path
   596	    24	
   597	    25	ROOT = Path(__file__).resolve().parents[2]
   598	    26	GPU = "0000:01:00.0"
   599	    27	FW = Path("/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
   600	    28	# The whole IOMMU group as recorded on this workstation: GPU + its HDA function.
   601	    29	EXPECTED_GROUP = {"0000:01:00.0": "0x10de:0x2bb1", "0000:01:00.1": "0x10de:0x22e8"}
   602	    30	ARCHIVE = ROOT / "target/vm-gb202/initramfs.cpio.gz"
   603	    31	
   604	    32	
   605	    33	def sha256(p: Path) -> str | None:
   606	    34	    try:
   607	    35	        h = hashlib.sha256()
   608	    36	        with p.open("rb") as f:
   609	    37	            for chunk in iter(lambda: f.read(1 << 20), b""):
   610	    38	                h.update(chunk)
   611	    39	        return h.hexdigest()
   612	    40	    except OSError:
   613	    41	        return None
   614	    42	
   615	    43	
   616	    44	def rd(p: Path) -> str | None:
   617	    45	    try:
   618	    46	        return p.read_text().strip()
   619	    47	    except OSError:
   620	    48	        return None
   621	    49	
   622	    50	
   623	    51	def preflight(gpu: str) -> dict:
   624	    52	    dev = Path("/sys/bus/pci/devices") / gpu
   625	    53	    checks: dict[str, object] = {}
   626	    54	    problems: list[str] = []
   627	    55	    grp = dev / "iommu_group/devices"
   628	    56	    members = sorted(p.name for p in grp.iterdir()) if grp.exists() else []
   629	    57	    checks["iommu_group"] = members
   630	    58	    funcs = {}
   631	    59	    for m in members:
   632	    60	        d = Path("/sys/bus/pci/devices") / m
   633	    61	        drv = d / "driver"
   634	    62	        funcs[m] = {
   635	    63	            "id": f"{rd(d / 'vendor')}:{rd(d / 'device')}",
   636	    64	            "class": rd(d / "class"),
   637	    65	            "driver": drv.resolve().name if drv.exists() else None,
   638	    66	        }
   639	    67	    checks["functions"] = funcs
   640	    68	    if {m: f["id"] for m, f in funcs.items()} != EXPECTED_GROUP:
   641	    69	        problems.append(f"IOMMU group is not exactly {EXPECTED_GROUP}: {members}")
   642	    70	    # BAR sizes: the guest's 64-bit PCI hole must hold BAR1 (and BAR3).
   643	    71	    bars = []
   644	    72	    res = rd(dev / "resource") or ""
   645	    73	    for i, line in enumerate(res.splitlines()[:6]):
   646	    74	        start, end, flags = (int(x, 16) for x in line.split())
   647	    75	        if start:
   648	    76	            bars.append({"bar": i, "start": hex(start), "size": end - start + 1, "flags": hex(flags)})
   649	    77	    checks["bars"] = bars
   650	    78	    # BAR0: 32-bit non-prefetchable registers (>= 16 MiB); a distinct 64-bit prefetchable
   651	    79	    # FB BAR of >= 1 GiB (IORESOURCE_MEM 0x200, _PREFETCH 0x2000, _MEM_64 0x100000).
   652	    80	    by = {b["bar"]: b for b in bars}
   653	    81	    b0, b1 = by.get(0), by.get(1)
   654	    82	    # IORESOURCE_DISABLED 0x10000000, IORESOURCE_UNSET 0x20000000: not usable.
   655	    83	    bad = 0x30000000
   656	    84	    if (not b0 or b0["size"] < 16 << 20 or int(b0["flags"], 16) & 0x2000
   657	    85	            or not int(b0["flags"], 16) & 0x200 or int(b0["flags"], 16) & bad):  # IORESOURCE_MEM
   658	    86	        problems.append("BAR0 is not a >=16 MiB non-prefetchable memory BAR")
   659	    87	    if b1 and int(b1["flags"], 16) & bad:
   660	    88	        problems.append("BAR1 is disabled or unassigned")
   661	    89	    if not b1 or b1["size"] < 1 << 30 or (int(b1["flags"], 16) & 0x102200) != 0x102200:
   662	    90	        problems.append("BAR1 is not a >=1 GiB 64-bit prefetchable FB BAR")
   663	    91	    sub = f"{rd(dev / 'subsystem_vendor')}:{rd(dev / 'subsystem_device')}"
   664	    92	    checks["subsystem"] = sub
   665	    93	    if sub != "0x10de:0x204b":
   666	    94	        problems.append(f"subsystem {sub} is not the recorded 10de:204b")
   667	    95	    hole = 1 << 37  # 128 GiB
   668	    96	    need = sum(b["size"] for b in bars if int(b["flags"], 16) & 0x00100000)  # IORESOURCE_MEM_64
   669	    97	    while hole < 2 * need:
   670	    98	        hole <<= 1
   671	    99	    checks["pci_hole64_bytes"] = hole
   672	   100	    # Guest pieces.
   673	   101	    kver = os.uname().release
   674	   102	    vmlinuz = ROOT / "target/vm/vmlinuz"
   675	   103	    vm_ok = vmlinuz.is_file() and vmlinuz.stat().st_size > 0
   676	   104	    if vm_ok:
   677	   105	        out = subprocess.run(["file", "-b", str(vmlinuz)], capture_output=True, text=True).stdout
   678	   106	        vm_ok = f"version {kver} " in out
   679	   107	    checks["guest_kernel"] = {"path": str(vmlinuz), "ok": vm_ok}
   680	   108	    if not vm_ok:
   681	   109	        problems.append(f"target/vm/vmlinuz missing or not {kver}")
   682	   110	    # The guest archive (tools/blackwell/build_gb202_initramfs.sh) carries the module and
   683	   111	    # the firmware itself; no 9p mounts are used.
   684	   112	    built = rd(ROOT / "target/vm-gb202/module.sha256")
   685	   113	    checks["archive"] = {"path": str(ARCHIVE), "exists": ARCHIVE.is_file(),
   686	   114	                         "module_sha256": built, "level": rd(ROOT / "target/vm-gb202/level")}
   687	   115	    if not ARCHIVE.is_file() or not built:
   688	   116	        problems.append("GB202 guest archive missing (run tools/blackwell/build_gb202_initramfs.sh)")
   689	   117	    ko = ROOT / "kernel-open/nvidia_rs.ko"
   690	   118	    checks["module"] = {"path": str(ko), "sha256": sha256(ko)}
   691	   119	    if built and checks["module"]["sha256"] != built:
   692	   120	        problems.append("archive module differs from kernel-open/nvidia_rs.ko (rebuild the archive)")
   693	   121	    if ARCHIVE.is_file():
   694	   122	        # What the guest will really load: hash the members inside the compressed archive.
   695	   123	        def member_bytes(name: str) -> bytes | None:
   696	   124	            r = subprocess.run(["bash", "-o", "pipefail", "-c",
   697	   125	                                f"gzip -dc '{ARCHIVE}' | cpio -i --quiet --to-stdout '{name}'"],
   698	   126	                               capture_output=True)
   699	   127	            return r.stdout if r.returncode == 0 and r.stdout else None
   700	   128	
   701	   129	        def member(name: str) -> str | None:
   702	   130	            b = member_bytes(name)
   703	   131	            return hashlib.sha256(b).hexdigest() if b is not None else None
   704	   132	        if subprocess.run(["gzip", "-t", str(ARCHIVE)]).returncode != 0:
   705	   133	            problems.append("archive is truncated or corrupt")
   706	   134	        inner_ko = member("nvidia_rs.ko")
   707	   135	        inner_fw = member("lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
   708	   136	        checks["archive"].update(inner_module=inner_ko, inner_firmware=inner_fw)
   709	   137	        if inner_ko != built:
   710	   138	            problems.append("module inside the archive differs from its recorded digest")
   711	   139	        if inner_fw != rd(ROOT / "target/vm-gb202/firmware.sha256"):
   712	   140	            problems.append("firmware inside the archive differs from its recorded digest")
   713	   141	        if rd(ROOT / "target/vm-gb202/gate") != "1":
   714	   142	            problems.append("archived module is not a gate-enabled build")
   715	   143	        try:
   716	   144	            report = json.loads(rd(ROOT / "target/vm-gb202/audit-report.json") or "{}")
   717	   145	        except ValueError:
   718	   146	            report = {}
   719	   147	        checks["archive"]["audited_module"] = report.get("module_sha256")
   720	   148	        # The audit must have passed for the very module inside the archive.
   721	   149	        if report.get("passed") is not True or not inner_ko or report.get("module_sha256") != inner_ko:
   722	   150	            problems.append("no passing tools/check_kernel_module.py audit of the archived module")
   723	   151	        init = member_bytes("init") or b""
   724	   152	        # The level on the insmod line itself (1..8, not a prefix of a longer number).
   725	   153	        m = re.search(rb"^elif insmod /nvidia_rs\.ko [^\n]*\bbringup=([1-8])(?![0-9])", init, re.M)
   726	   154	        checks["archive"]["init_level"] = m.group(1).decode() if m else None
   727	   155	    # The binary decides, not the source: the module carries NV_RS_R595_GB20X_GATE=<0|1>.
   728	   156	    marker = subprocess.run(f"strings '{ko}' | grep -ao 'NV_RS_R595_GB20X_GATE=[01]' | head -1",
   729	   157	                            shell=True, capture_output=True, text=True).stdout.strip()
   730	   158	    checks["gate_in_module"] = marker or None
   731	   159	    if marker != "NV_RS_R595_GB20X_GATE=1":
   732	   160	        problems.append("kernel-open/nvidia_rs.ko is not a gate-enabled build")
   733	   161	    checks["firmware"] = {"path": str(FW), "sha256": sha256(FW)}
   734	   162	    if checks["firmware"]["sha256"] is None:
   735	   163	        problems.append(f"{FW} missing")
   736	   164	    checks["host_iommu_pt"] = "iommu=pt" in (rd(Path("/proc/cmdline")) or "")
   737	   165	    return {"checks": checks, "problems": problems}
   738	   166	
   739	   167	
   740	   168	def plan(gpu: str, pf: dict, level: int) -> list[str]:
   741	   169	    if pf["problems"]:
   742	   170	        # No executable handoff or launch steps while anything is unresolved.
   743	   171	        return ["# NOT READY: resolve the problems above, rebuild the archive, rerun."]
   744	   172	    hole = pf["checks"]["pci_hole64_bytes"] >> 30
   745	   173	    fns = pf["checks"]["iommu_group"]
   746	   174	    return [
   747	   175	        "# Offline, before any handoff (no GPU access):",
   748	   176	        "#   build with R595_GB20X_FSP_BOOT_ENABLED = true; python3 tools/check_kernel_module.py",
   749	   177	        f"#   sh tools/blackwell/build_gb202_initramfs.sh kernel-open/nvidia_rs.ko {level}",
   750	   178	        "#   rerun this preflight: it must print READY.",
   751	   179	        "# 0. Operator + Muse: stop the desktop session on this GPU and every GPU job;",
   752	   180	        "#    confirm nothing holds /dev/nvidia*; keep SSH access to the host.",
   753	   181	        "# 1. Hand the whole IOMMU group to vfio-pci (both functions):",
   754	   182	        *[f"echo {f} | sudo tee /sys/bus/pci/devices/{f}/driver/unbind; "
   755	   183	          f"echo vfio-pci | sudo tee /sys/bus/pci/devices/{f}/driver_override; "
   756	   184	          f"echo {f} | sudo tee /sys/bus/pci/drivers/vfio-pci/bind" for f in fns],
   757	   185	        "# 2. One disposable guest, bounded from the host; serial and exit status are kept:",
   758	   186	        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
   759	   187	        f"-global q35-pcihost.pci-hole64-size={hole}G "
   760	   188	        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
   761	   189	        + " -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz "
   762	   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
   763	   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
   764	   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
   765	   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
   766	   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
   767	   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
   768	   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
   769	   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
   770	   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
   771	   199	        "#    return it to the stock driver.",
   772	   200	    ]
   773	   201	
   774	   202	
   775	   203	def score(log: Path, rc_file: Path) -> int:
   776	   204	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict."""
   777	   205	    text = log.read_text(errors="replace") if log.is_file() else ""
   778	   206	    # The serial console is shared: a kernel message can land in the middle of a guest
   779	   207	    # line ("GB202_R595_OPEN_" + "[ 4.93] nvidia_rs ...\n" + "RC=0", attempt 4). Remove a
   780	   208	    # kernel message that starts mid-line, which rejoins the guest line; nothing else changes.
   781	   209	    text = text.replace("\r\n", "\n").replace("\r", "\n")
   782	   210	    text = re.sub(r"(?<=[^\n])\[\s*\d+\.\d+\] [^\n]*\n", "", text)
   783	   211	    rc = rd(rc_file)
   784	   212	    opens = re.findall(r"^GB202_R595_OPEN_RC=(\d+)\s*$", text, re.M)
   785	   213	    verdicts = re.findall(r"^GB202_R595_ATTEMPT_(PASS|FAIL)\s*$", text, re.M)
   786	   214	    # Only what the guest printed after it started this attempt counts.
   787	   215	    start = text.find("GB202_R595_ATTEMPT_START")
   788	   216	    fresh = text[start:] if start >= 0 else ""
   789	   217	    stage3 = re.search(r"\S+ \d{4}:[0-9a-f]{2}:[0-9a-f]{2}\.\d: bringup note 47530001 00000003\b", fresh)
   790	   218	    # Exactly one open (exit 0), exactly one verdict (PASS), the stage-3 note, QEMU exit 0.
   791	   219	    ok = rc == "0" and opens == ["0"] and verdicts == ["PASS"] and stage3 is not None
   792	   220	    notes = re.findall(r"bringup note (4753\w{4} \w{8})", text)
   793	   221	    print(json.dumps({"verdict": "PASS" if ok else "FAIL", "qemu_rc": rc, "notes": notes}, indent=2))
   794	   222	    return 0 if ok else 1
   795	   223	
   796	   224	
   797	   225	def main() -> int:
   798	   226	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   799	   227	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   800	   228	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   801	   229	    ap.add_argument("--gpu", default=GPU)
   802	   230	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   803	   231	    ap.add_argument("--json", action="store_true")
   804	   232	    a = ap.parse_args()
   805	   233	    if not 1 <= a.level <= 8:
   806	   234	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   807	   235	    pf = preflight(a.gpu)
   808	   236	    # The archived /init decides the level the guest will use.
   809	   237	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   810	   238	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   811	   239	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   812	   240	    if a.json:
   813	   241	        print(json.dumps(out, indent=2))
   814	   242	    else:
   815	   243	        print(json.dumps(pf, indent=2))
   816	   244	        print("\n".join(out["plan"]))
   817	   245	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   818	   246	    return 0 if out["ready"] else 1
   819	   247	
   820	   248	
   821	   249	if __name__ == "__main__":
   822	   250	    raise SystemExit(main())
   823	
   824	exec
   825	/bin/bash -lc "ls -1 reports | grep -iE 'gb202|round-3'
   826	ls -la tools/blackwell
   827	find . -name 'run-attempt.sh'" in /mnt/6tb/nvdriver
   828	 succeeded in 0ms:
   829	blackwell-gb202-oracle-analysis.md
   830	blackwell-gb202-oracle-patch.diff
   831	blackwell-gb202-oracle-serial.log
   832	blackwell-gb202-r595-attempt-1-analysis.md
   833	blackwell-gb202-r595-attempt-1-serial.log
   834	blackwell-gb202-r595-attempt-2-analysis.md
   835	blackwell-gb202-r595-attempt-2-serial.log
   836	blackwell-gb202-r595-attempt-3-analysis.md
   837	blackwell-gb202-r595-attempt-3-serial.log
   838	blackwell-gb202-r595-attempt-4-analysis.md
   839	blackwell-gb202-r595-attempt-4-serial.log
   840	blackwell-gb202-r595-attempt-serial.log
   841	blackwell-gb202-r595-attempt1-serial.log
   842	total 160
   843	drwxrwxr-x 3 darask darask  4096 Dec  4 13:01 .
   844	drwxrwxr-x 4 darask darask 36864 Dec  4 10:28 ..
   845	drwxrwxr-x 2 darask darask  4096 Dec  4 13:01 __pycache__
   846	-rw-rw-r-- 1 darask darask   774 Dec  3 05:59 build.sh
   847	-rw-rw-r-- 1 darask darask  5352 Dec  4 13:42 build_gb202_initramfs.sh
   848	-rwxrwxr-x 1 darask darask  5540 Dec  4 13:42 build_gb202_oracle_initramfs.sh
   849	-rw-rw-r-- 1 darask darask  3589 Dec  3 16:49 compare.py
   850	-rw-rw-r-- 1 darask darask  8023 Dec  4 13:43 decode_r595_notes.py
   851	-rw-rw-r-- 1 darask darask  1865 Dec  3 06:02 gpu_busy.c
   852	-rw-rw-r-- 1 darask darask  5581 Dec  3 05:59 h2d_sweep.c
   853	-rw-rw-r-- 1 darask darask  2691 Dec  2 11:50 hymt3_bench.py
   854	-rw-rw-r-- 1 darask darask  2513 Dec  3 17:10 link_watch.sh
   855	-rw-rw-r-- 1 darask darask 14139 Dec  2 10:56 llm_driver_bench.c
   856	-rw-rw-r-- 1 darask darask   790 Dec  2 10:55 llm_kernels.cu
   857	-rw-rw-r-- 1 darask darask 16285 Dec  4 13:12 oracle_diff.py
   858	-rw-rw-r-- 1 darask darask  5185 Dec  3 17:11 rerun_after_iommu_pt.sh
   859	-rw-rw-r-- 1 darask darask 13283 Dec  4 14:01 vfio_gb202_plan.py
   860	./run-attempt.sh
   861	
   862	exec
   863	/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2150,2235p;2634,2657p;2690,2841p;2880,3170p;3220,3302p'" in /mnt/6tb/nvdriver
   864	 succeeded in 0ms:
   865	  2150	        self.regs.write32(offset, value)
   866	  2151	    }
   867	  2152	}
   868	  2153	
   869	  2154	impl SequencerHost for R595Host<'_> {
   870	  2155	    fn delay_us(&mut self, us: u32) {
   871	  2156	        unsafe { nv_rs_os_busy_us(us) };
   872	  2157	    }
   873	  2158	    fn store_reg(&mut self, index: u32, value: u32) -> Result<(), NvStatus> {
   874	  2159	        let slot = self
   875	  2160	            .reg_save_area
   876	  2161	            .get_mut(index as usize)
   877	  2162	            .ok_or(NvStatus::INVALID_ARGUMENT)?;
   878	  2163	        *slot = value;
   879	  2164	        Ok(())
   880	  2165	    }
   881	  2166	    fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
   882	  2167	        Ok(())
   883	  2168	    }
   884	  2169	    fn now_us(&mut self) -> Option<u64> {
   885	  2170	        Some(crate::clock::LinuxClock.monotonic_ns() / 1000)
   886	  2171	    }
   887	  2172	}
   888	  2173	
   889	  2174	/// Releases every buffer the R595 boot allocated, payloads included. Returns `false` if
   890	  2175	/// any buffer failed to release; those stay in their workspace slots (Codex J13), so the
   891	  2176	/// caller must keep the workspace and its DMA context (`retire_r595`).
   892	  2177	#[inline(never)]
   893	  2178	fn release_r595(ws: &mut GspWorkspace, dma: &mut LinuxDma) -> bool {
   894	  2179	    // One at a time: gathering the `Option<DmaBuffer>`s in an array costs a 1.2 KiB frame
   895	  2180	    // and a `memcpy`.
   896	  2181	    let mut ok = release_slot(&mut ws.r595_queue, dma);
   897	  2182	    for slot in ws.r595_queue_pages.iter_mut() {
   898	  2183	        ok &= release_slot(slot, dma);
   899	  2184	    }
   900	  2185	    ok &= release_slot(&mut ws.r595_libos, dma);
   901	  2186	    ok &= release_slot(&mut ws.r595_rmargs, dma);
   902	  2187	    ok &= release_slot(&mut ws.r595_state_monitor, dma);
   903	  2188	    ok &= release_slot(&mut ws.r595_flush, dma);
   904	  2189	    ok &= release_slot(&mut ws.r595_wpr, dma);
   905	  2190	    ok &= release_slot(&mut ws.r595_fmc_image, dma);
   906	  2191	    ok &= release_slot(&mut ws.r595_fmc_params, dma);
   907	  2192	    ok &= release_slot(&mut ws.r595_notify, dma);
   908	  2193	    ok &= release_slot(&mut ws.bootloader_dma, dma);
   909	  2194	    ok &= release_slot(&mut ws.crash_report_dma, dma);
   910	  2195	    ok &= release_slot(&mut ws.signature_dma, dma);
   911	  2196	    ok &= release_slot(&mut ws.radix3_dma, dma);
   912	  2197	    for slot in ws.r595_logs.iter_mut() {
   913	  2198	        ok &= release_slot(slot, dma);
   914	  2199	    }
   915	  2200	    for slot in ws.radix3_data.iter_mut() {
   916	  2201	        ok &= release_slot(slot, dma);
   917	  2202	    }
   918	  2203	    ok
   919	  2204	}
   920	  2205	
   921	  2206	/// Frees an R595 boot's memory once nothing on the device can address it (COT never sent,
   922	  2207	/// or GSP confirmed halted). Any buffer that fails to release, or a DMA context that fails
   923	  2208	/// to close, keeps the whole workspace and context owned in the parking table (as "cleanup
   924	  2209	/// pending", which blocks a new boot of this GPU) instead of dropping descriptors or
   925	  2210	/// leaking an open context unowned. Returns whether everything was freed.
   926	  2211	#[inline(never)]
   927	  2212	fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
   928	  2213	    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
   929	  2214	        drop(ws);
   930	  2215	        return true;
   931	  2216	    }
   932	  2217	    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
   933	  2218	    park_r595(gpu_id, ws, dma, false);
   934	  2219	    false
   935	  2220	}
   936	  2221	
   937	  2222	/// Allocates and fills the R595 boot memory (steps 1–2 of `gsp_boot_r595`): queue block,
   938	  2223	/// LibOS init arguments, `RMARGS`, log buffers. Leaves the CPU queue state in
   939	  2224	/// `ws.r595_q` and the bus addresses in `ws.r595_addrs`.
   940	  2225	#[inline(never)]
   941	  2226	fn prepare_r595_dma(
   942	  2227	    ws: &mut GspWorkspace,
   943	  2228	    dma: &mut LinuxDma,
   944	  2229	    fw_family: GspFirmwareChipFamily,
   945	  2230	    layout: &SharedQueueLayout,
   946	  2231	) -> Result<(), i32> {
   947	  2232	    let v = LibosVersion::for_family(fw_family).ok_or(-95)?;
   948	  2233	    ws.r595_wpr = Some(DmaBuffer::allocate(dma, GSP_WPR_META_DMA_BYTES)?);
   949	  2234	    if layout.total_bytes() != (R595_QUEUE_PAGES as u64) * 0x1000 {
   950	  2235	        return Err(-22);
   951	  2634	/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
   952	  2635	/// because R595 has no live RPC session yet (level >= 9 then reports `-EOPNOTSUPP`). If
   953	  2636	/// the engine cannot be confirmed stopped, the buffers are kept (a device may still DMA
   954	  2637	/// into them) and `-EIO` is returned.
   955	  2638	#[inline(never)]
   956	  2639	fn boot_gsp_rm_r595(
   957	  2640	    lease: &GpuLease,
   958	  2641	    boot_id: BootId,
   959	  2642	    fw_family: GspFirmwareChipFamily,
   960	  2643	    family: ArchFamily,
   961	  2644	    loaded: &LoadedGspFirmware,
   962	  2645	    level: u32,
   963	  2646	) -> Result<(), i32> {
   964	  2647	    let mut phase = R595Phase::Admission;
   965	  2648	    let r = boot_gsp_rm_r595_phased(lease, boot_id, fw_family, family, loaded, level, &mut phase);
   966	  2649	    // Terminal note for every exit, after retirement or parking (Codex round 16): 0 on
   967	  2650	    // success, else phase << 16 | -errno.
   968	  2651	    note_r595_exit(lease.pci_token(), phase as u32, r);
   969	  2652	    r
   970	  2653	}
   971	  2654	
   972	  2655	/// `NOTE_R595_EXIT`: 0 on success, else `phase << 16 | -errno`. Phase 0 is the R595 entry
   973	  2656	/// before `boot_gsp_rm_r595` (bootstrap availability, boot claim, recovery latch,
   974	  2657	/// firmware request).
   975	  2690	fn boot_gsp_rm_r595_phased(
   976	  2691	    lease: &GpuLease,
   977	  2692	    boot_id: BootId,
   978	  2693	    fw_family: GspFirmwareChipFamily,
   979	  2694	    family: ArchFamily,
   980	  2695	    loaded: &LoadedGspFirmware,
   981	  2696	    level: u32,
   982	  2697	    phase: &mut R595Phase,
   983	  2698	) -> Result<(), i32> {
   984	  2699	    let pci = lease.pci_token();
   985	  2700	    let Some(class) = GspBootstrapClass::from_fw_family(fw_family) else {
   986	  2701	        return Err(-95);
   987	  2702	    };
   988	  2703	    let _ = class;
   989	  2704	    if !r595_bootstrap_available(fw_family) {
   990	  2705	        return Err(-95);
   991	  2706	    }
   992	  2707	    // A previous boot left memory the device may still address: never re-enable mastering
   993	  2708	    // or boot again until the GPU has been reset (stock marks it for recovery as well).
   994	  2709	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
   995	  2710	    if r595_recovery_required(gpu_id) {
   996	  2711	        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
   997	  2712	    }
   998	  2713	    // Every failure from here on may park the workspace and DMA context. Admit the boot
   999	  2714	    // only if a parking slot is free, so a park never falls into the overflow path that
  1000	  2715	    // forgets its owner (Codex K3). The boot claim keeps it free until the boot returns.
  1001	  2716	    if !r595_park_slot_free() {
  1002	  2717	        return Err(-16);
  1003	  2718	    }
  1004	  2719	    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
  1005	  2720	    // anything is booted (the boot claim keeps it free until install).
  1006	  2721	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
  1007	  2722	        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
  1008	  2723	        if !pool.sessions.iter().any(|s| !s.active) {
  1009	  2724	            return Err(-12);
  1010	  2725	        }
  1011	  2726	    }
  1012	  2727	    let layout = SharedQueueLayout::silicon_default();
  1013	  2728	    *phase = R595Phase::Prepare;
  1014	  2729	    let mut ws = HeapWorkspace::allocate()?;
  1015	  2730	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  1016	  2731	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  1017	  2732	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  1018	  2733	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  1019	  2734	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  1020	  2735	    if let Err(e) = prepared {
  1021	  2736	        let _ = retire_r595(gpu_id, pci, ws, dma);
  1022	  2737	        return Err(e);
  1023	  2738	    }
  1024	  2739	
  1025	  2740	    *phase = R595Phase::PreBootChecks;
  1026	  2741	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  1027	  2742	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  1028	  2743	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  1029	  2744	    // (stock marks it so), so the latch is set even though nothing was published.
  1030	  2745	    let admitted = (|| {
  1031	  2746	        let mut guard = unsafe { lease.lock_register_io() }?;
  1032	  2747	        let mut probe = R595Host {
  1033	  2748	            regs: &mut guard,
  1034	  2749	            reg_save_area: [0; 8],
  1035	  2750	        };
  1036	  2751	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  1037	  2752	            &mut probe,
  1038	  2753	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  1039	  2754	        )
  1040	  2755	        .map_err(|e| {
  1041	  2756	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  1042	  2757	                r595_latch_recovery(gpu_id);
  1043	  2758	            }
  1044	  2759	            status_errno(e)
  1045	  2760	        })?;
  1046	  2761	        // A live WPR2 means an earlier GSP may still run and DMA: refuse before bus
  1047	  2762	        // mastering is enabled (read-only; checked again where stock checks it).
  1048	  2763	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe).map_err(status_errno)?;
  1049	  2764	        // The FB hub sysmem-flush pair must be the reset value: anything else may name a
  1050	  2765	        // stale mapping, which this boot could neither safely keep nor restore.
  1051	  2766	        let flush = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_read_sysmem_flush(&mut probe)
  1052	  2767	            .map_err(status_errno)?;
  1053	  2768	        unsafe {
  1054	  2769	            nv_rs_bringup_note(pci, NOTE_R595_FLUSH, flush.0);
  1055	  2770	            nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 1, flush.1);
  1056	  2771	        }
  1057	  2772	        if flush != (0, 0) {
  1058	  2773	            return Err(-16);
  1059	  2774	        }
  1060	  2775	        Ok(())
  1061	  2776	    })();
  1062	  2777	    if let Err(e) = admitted {
  1063	  2778	        let _ = retire_r595(gpu_id, pci, ws, dma);
  1064	  2779	        return Err(e);
  1065	  2780	    }
  1066	  2781	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  1067	  2782	    // cold first-open path reaches here without any other bring-up stage enabling it.
  1068	  2783	    *phase = R595Phase::BusMaster;
  1069	  2784	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  1070	  2785	        let _ = retire_r595(gpu_id, pci, ws, dma);
  1071	  2786	        return Err(-5);
  1072	  2787	    }
  1073	  2788	    let mut touched = false;
  1074	  2789	    let mut cot_sent = false;
  1075	  2790	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  1076	  2791	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  1077	  2792	    let mut halted = false;
  1078	  2793	    let mut clock_boost = false;
  1079	  2794	    // Set before the first FB hub sysmem-flush write: from then on the registers may name
  1080	  2795	    // our page, and the page may only go once they verifiably hold the reset pair again.
  1081	  2796	    let mut flush_touched = false;
  1082	  2797	    *phase = R595Phase::Boot;
  1083	  2798	    let res = (|| {
  1084	  2799	        let mut guard = unsafe { lease.lock_register_io() }?;
  1085	  2800	        {
  1086	  2801	            let mut probe = R595Host {
  1087	  2802	                regs: &mut guard,
  1088	  2803	                reg_save_area: [0; 8],
  1089	  2804	            };
  1090	  2805	            let st = ws.as_mut();
  1091	  2806	            // kgspInitRm: tmrSetCurrentTime after GFW boot (status ignored, as stock), the
  1092	  2807	            // offset published as `sysTimerOffsetNs`.
  1093	  2808	            let t = crate::clock::LinuxClock.system_time();
  1094	  2809	            let os_ns = (u64::from(t.seconds) * 1_000_000 + u64::from(t.microseconds)) * 1000;
  1095	  2810	            let off = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_set_current_time(&mut probe, os_ns)
  1096	  2811	                .unwrap_or(0);
  1097	  2812	            let o = nv_rs_core::gpu::gsp_sysinfo_595::SYS_TIMER_OFFSET_NS_OFFSET;
  1098	  2813	            for (i, b) in off.to_le_bytes().iter().enumerate() {
  1099	  2814	                st.r595_sysinfo[o + i] = *b;
  1100	  2815	            }
  1101	  2816	            // kmemsysConstructEngine (GSP client): the sysmem flush page must be programmed
  1102	  2817	            // before GSP-RM starts, which only asserts it (attempts 2 and 3: INIT_DONE
  1103	  2818	            // NV_ERR_INVALID_STATE with it unset).
  1104	  2819	            let flush_pa = st.r595_flush.as_ref().ok_or(-12)?.mapping.address;
  1105	  2820	            let words = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_sysmem_flush_words(flush_pa)
  1106	  2821	                .map_err(status_errno)?;
  1107	  2822	            flush_touched = true;
  1108	  2823	            // One readback sample: logged (what GSP-RM will find) and compared.
  1109	  2824	            let rb = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut probe, words)
  1110	  2825	                .map_err(status_errno)?;
  1111	  2826	            unsafe {
  1112	  2827	                nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 2, rb.0);
  1113	  2828	                nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 3, rb.1);
  1114	  2829	            }
  1115	  2830	            if rb != words {
  1116	  2831	                return Err(-5);
  1117	  2832	            }
  1118	  2833	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  1119	  2834	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  1120	  2835	                &mut probe,
  1121	  2836	                &mut st.r595_fsp_pkt,
  1122	  2837	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  1123	  2838	            );
  1124	  2839	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  1125	  2840	                clock_boost as u8;
  1126	  2841	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  1127	  2880	            dma: &mut dma,
  1128	  2881	            buf: state.r595_queue.as_ref(),
  1129	  2882	            pages: &state.r595_queue_pages,
  1130	  2883	            len: layout.total_bytes() as usize,
  1131	  2884	        };
  1132	  2885	        let mut host = R595Host {
  1133	  2886	            regs: &mut guard,
  1134	  2887	            reg_save_area: [0; 8],
  1135	  2888	        };
  1136	  2889	        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
  1137	  2890	            system_info: &state.r595_sysinfo,
  1138	  2891	            registry: &state.r595_registry[..state.r595_registry_len],
  1139	  2892	        };
  1140	  2893	        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
  1141	  2894	            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
  1142	  2895	            fmc_hash384: fmc.hash384,
  1143	  2896	            fmc_signature: fmc.signature,
  1144	  2897	            fmc_public_key: fmc.public_key,
  1145	  2898	            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
  1146	  2899	            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
  1147	  2900	            app_version: 0,
  1148	  2901	            clock_boost_supported: clock_boost,
  1149	  2902	            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
  1150	  2903	        };
  1151	  2904	        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
  1152	  2905	            inp,
  1153	  2906	            pkt: &mut state.r595_fsp_pkt,
  1154	  2907	            cot: &mut state.r595_cot,
  1155	  2908	            touched: false,
  1156	  2909	            diag: Default::default(),
  1157	  2910	            cot_sent: false,
  1158	  2911	            target_mask_released: false,
  1159	  2912	        };
  1160	  2913	        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
  1161	  2914	        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
  1162	  2915	            &mut host,
  1163	  2916	            &mut bootstrap,
  1164	  2917	            rpcs,
  1165	  2918	            &mut state.r595_q,
  1166	  2919	            &mut mem,
  1167	  2920	            &layout,
  1168	  2921	            &mut state.r595_elem,
  1169	  2922	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  1170	  2923	            &mut step,
  1171	  2924	        );
  1172	  2925	        if let Err(e) = ran {
  1173	  2926	            // Which step failed, its raw status, the GSP/FSP registers and the queue element
  1174	  2927	            // in hand (attempt-1 analysis: a post-COT failure left no other evidence).
  1175	  2928	            note_r595_failure(
  1176	  2929	                pci,
  1177	  2930	                &mut host,
  1178	  2931	                step,
  1179	  2932	                e,
  1180	  2933	                &state.r595_elem,
  1181	  2934	                &state.r595_q,
  1182	  2935	                &*bootstrap.pkt,
  1183	  2936	                bootstrap.target_mask_released,
  1184	  2937	            );
  1185	  2938	            // GSP-RM ran (queues linked): dump what it read and logged, for the paired
  1186	  2939	            // comparison with the stock oracle capture.
  1187	  2940	            if step as u32 >= nv_rs_core::gpu::gsp_boot_r595::R595Step::LinkStatusQueue as u32 {
  1188	  2941	                let mut tags: [&[u8]; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS] =
  1189	  2942	                    [b""; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
  1190	  2943	                if let Some(v) = LibosVersion::for_family(fw_family) {
  1191	  2944	                    for (t, r) in tags.iter_mut().zip(nv_rs_core::gpu::gsp_boot_args::log_regions(v)) {
  1192	  2945	                        *t = r.tag;
  1193	  2946	                    }
  1194	  2947	                }
  1195	  2948	                dump_r595_failure_memory(
  1196	  2949	                    pci,
  1197	  2950	                    &mut mem,
  1198	  2951	                    &state.r595_logs,
  1199	  2952	                    &tags,
  1200	  2953	                    &state.r595_rmargs_page,
  1201	  2954	                    &state.r595_libos_page,
  1202	  2955	                    &state.r595_fmc_params_page,
  1203	  2956	                    layout.statq_offset() as usize,
  1204	  2957	                );
  1205	  2958	            }
  1206	  2959	        }
  1207	  2960	        touched = bootstrap.touched;
  1208	  2961	        cot_sent = bootstrap.cot_sent;
  1209	  2962	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  1210	  2963	            // Registers only now, after every cached note was emitted.
  1211	  2964	            bootstrap.capture_diag(&mut host);
  1212	  2965	            note_gb20x_diag(pci, &bootstrap.diag);
  1213	  2966	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  1214	  2967	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  1215	  2968	                r595_latch_recovery(gpu_id);
  1216	  2969	            }
  1217	  2970	        }
  1218	  2971	        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
  1219	  2972	            r595_latch_recovery(gpu_id);
  1220	  2973	        }
  1221	  2974	        let done = ran.map_err(status_errno)?;
  1222	  2975	        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
  1223	  2976	        if done.reset_required_events != 0 {
  1224	  2977	            r595_latch_recovery(gpu_id);
  1225	  2978	        }
  1226	  2979	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  1227	  2980	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  1228	  2981	        // rest, as stock does; the unload below runs either way.
  1229	  2982	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  1230	  2983	            sequence: done.next_rpc_sequence,
  1231	  2984	            // `pRpc->bFatalError` is not cleared by INIT_DONE: a fatal event during the wait
  1232	  2985	            // refuses further RPCs (`_kgspRpcSanityCheck`); the unload still awaits HALTED.
  1233	  2986	            fatal: done.reset_required_events != 0,
  1234	  2987	        };
  1235	  2988	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  1236	  2989	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  1237	  2990	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  1238	  2991	            &mut host,
  1239	  2992	            &mut state.r595_q,
  1240	  2993	            &mut mem,
  1241	  2994	            &mut state.r595_elem,
  1242	  2995	            &mut rpc,
  1243	  2996	            &mut state.r595_guest_info,
  1244	  2997	            send,
  1245	  2998	            reply,
  1246	  2999	        )
  1247	  3000	        .and_then(|(major, minor)| {
  1248	  3001	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  1249	  3002	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  1250	  3003	                &mut host,
  1251	  3004	                &mut state.r595_q,
  1252	  3005	                &mut mem,
  1253	  3006	                &mut state.r595_elem,
  1254	  3007	                &mut rpc,
  1255	  3008	                send,
  1256	  3009	                reply,
  1257	  3010	                &mut state.r595_static_info,
  1258	  3011	            )
  1259	  3012	        });
  1260	  3013	        let info = &state.r595_static_info;
  1261	  3014	        match &post_init {
  1262	  3015	            Ok(()) => unsafe {
  1263	  3016	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  1264	  3017	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  1265	  3018	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  1266	  3019	            },
  1267	  3020	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  1268	  3021	        }
  1269	  3022	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  1270	  3023	            keep = Some(rpc);
  1271	  3024	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  1272	  3025	            return Ok(());
  1273	  3026	        }
  1274	  3027	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  1275	  3028	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  1276	  3029	        // awaited. A clean halt lets the buffers go back.
  1277	  3030	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  1278	  3031	            &mut host,
  1279	  3032	            &mut state.r595_q,
  1280	  3033	            &mut mem,
  1281	  3034	            &mut state.r595_elem,
  1282	  3035	            &mut rpc,
  1283	  3036	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  1284	  3037	        );
  1285	  3038	        halted = unloaded.halted;
  1286	  3039	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  1287	  3040	        // halt still lets the buffers go, but the reset requirement must outlive them.
  1288	  3041	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  1289	  3042	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  1290	  3043	            r595_latch_recovery(gpu_id);
  1291	  3044	        }
  1292	  3045	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  1293	  3046	        // the suspend / HALTED observations (bit 1 / bit 0).
  1294	  3047	        unsafe {
  1295	  3048	            nv_rs_bringup_note(
  1296	  3049	                pci,
  1297	  3050	                NOTE_GSP_UNLOAD,
  1298	  3051	                match unloaded.status {
  1299	  3052	                    Ok(()) => 0,
  1300	  3053	                    Err(s) => 0x8000_0000 | s.0,
  1301	  3054	                },
  1302	  3055	            );
  1303	  3056	            nv_rs_bringup_note(
  1304	  3057	                pci,
  1305	  3058	                NOTE_GSP_UNLOAD_STATE,
  1306	  3059	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  1307	  3060	            );
  1308	  3061	        }
  1309	  3062	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  1310	  3063	        // follows does not replace it.
  1311	  3064	        post_init.map_err(status_errno)?;
  1312	  3065	        unloaded.status.map_err(status_errno)?;
  1313	  3066	        unsafe {
  1314	  3067	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  1315	  3068	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  1316	  3069	        }
  1317	  3070	        Ok(())
  1318	  3071	    })();
  1319	  3072	
  1320	  3073	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  1321	  3074	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  1322	  3075	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  1323	  3076	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  1324	  3077	    if let (Some(rpc), Ok(())) = (keep, &res) {
  1325	  3078	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  1326	  3079	        return Ok(());
  1327	  3080	    }
  1328	  3081	    if res.is_ok() {
  1329	  3082	        *phase = R595Phase::Teardown;
  1330	  3083	    }
  1331	  3084	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  1332	  3085	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  1333	  3086	    // stock attempts it and only logs a failure.
  1334	  3087	    if clock_boost {
  1335	  3088	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  1336	  3089	            let mut host = R595Host {
  1337	  3090	                regs: &mut guard,
  1338	  3091	                reg_save_area: [0; 8],
  1339	  3092	            };
  1340	  3093	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  1341	  3094	                &mut host,
  1342	  3095	                &mut ws.as_mut().r595_fsp_pkt,
  1343	  3096	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  1344	  3097	            )
  1345	  3098	            .is_err()
  1346	  3099	            {
  1347	  3100	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  1348	  3101	            }
  1349	  3102	        } else {
  1350	  3103	            // The register lock was not available: clock boost was left enabled.
  1351	  3104	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  1352	  3105	        }
  1353	  3106	    }
  1354	  3107	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  1355	  3108	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  1356	  3109	    let _ = touched;
  1357	  3110	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  1358	  3111	        cot_sent,
  1359	  3112	        halted,
  1360	  3113	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  1361	  3114	        cot_sent && !halted && stop_gsp_engine(lease, family),
  1362	  3115	    );
  1363	  3116	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  1364	  3117	        // A failed boot does not leave bus mastering on (Codex round 17): nothing may
  1365	  3118	        // address the buffers about to be freed. A failed clear is noted.
  1366	  3119	        if res.is_err() && unsafe { nv_rs_bus_master_off(pci) } != 0 {
  1367	  3120	            // Mastering could not be confirmed off: never free what the device might still
  1368	  3121	            // address. Keep everything owned and require a reset (Codex round 18).
  1369	  3122	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  1370	  3123	            park_r595(gpu_id, ws, dma, true);
  1371	  3124	            return Err(res.err().unwrap_or(-5));
  1372	  3125	        }
  1373	  3126	        // The flush page is about to be freed: the FB hub must verifiably name nothing again
  1374	  3127	        // (the reset pair this boot was admitted with).
  1375	  3128	        if flush_touched {
  1376	  3129	            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
  1377	  3130	                let mut host = R595Host {
  1378	  3131	                    regs: &mut guard,
  1379	  3132	                    reg_save_area: [0; 8],
  1380	  3133	                };
  1381	  3134	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
  1382	  3135	            });
  1383	  3136	            if restored != Some((0, 0)) {
  1384	  3137	                // The register may still name the page: keep it (and everything) owned, and
  1385	  3138	                // stop the function from mastering whatever an unload left running.
  1386	  3139	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  1387	  3140	                if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  1388	  3141	                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  1389	  3142	                }
  1390	  3143	                park_r595(gpu_id, ws, dma, true);
  1391	  3144	                return Err(res.err().unwrap_or(-5));
  1392	  3145	            }
  1393	  3146	        }
  1394	  3147	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  1395	  3148	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  1396	  3149	        if !retire_r595(gpu_id, pci, ws, dma) {
  1397	  3150	            return Err(res.err().unwrap_or(-5));
  1398	  3151	        }
  1399	  3152	    } else {
  1400	  3153	        // The COT may have been published and the halt is unconfirmed: contain (no new
  1401	  3154	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  1402	  3155	        // BME clear is noted; the memory stays owned either way.
  1403	  3156	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  1404	  3157	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  1405	  3158	        }
  1406	  3159	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  1407	  3160	        park_r595(gpu_id, ws, dma, true);
  1408	  3161	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  1409	  3162	        return Err(res.err().unwrap_or(-5));
  1410	  3163	    }
  1411	  3164	    match res {
  1412	  3165	        // Without a live R595 session the boot was torn down again.
  1413	  3166	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  1414	  3167	        other => other,
  1415	  3168	    }
  1416	  3169	}
  1417	  3170	
  1418	  3220	#[inline(never)]
  1419	  3221	pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
  1420	  3222	    let family = boot_id.arch_family().ok_or(-95)?;
  1421	  3223	    if !family.uses_gsp_rm() {
  1422	  3224	        return Err(-95);
  1423	  3225	    }
  1424	  3226	    let fw_family = GspFirmwareChipFamily::from_boot_id(&boot_id);
  1425	  3227	    if fw_family == GspFirmwareChipFamily::Null {
  1426	  3228	        return Err(-95);
  1427	  3229	    }
  1428	  3230	    let pci = lease.pci_token();
  1429	  3231	    unsafe {
  1430	  3232	        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
  1431	  3233	        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
  1432	  3234	    }
  1433	  3235	    // Preserve software-only no-write gate when bringup=0.
  1434	  3236	    if level == 0 {
  1435	  3237	        return Err(-95);
  1436	  3238	    }
  1437	  3239	
  1438	  3240	    // A live session already owns this GPU's GSP, so a second open of the node must reuse
  1439	  3241	    // it. Booting again would hand GSP a second set of payload addresses, and
  1440	  3242	    // `GspSessionPool::install` would then tear down (reset included) the session it had
  1441	  3243	    // just created, publishing a session whose engine is stopped.
  1442	  3244	    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
  1443	  3245	        return Ok(());
  1444	  3246	    }
  1445	  3247	
  1446	  3248	    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
  1447	  3249	    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
  1448	  3250	    if gsp_abi() == GspAbiVersion::R595
  1449	  3251	        && !r595_bootstrap_available(fw_family)
  1450	  3252	    {
  1451	  3253	        note_r595_exit(pci, 0, Err(-95));
  1452	  3254	        return Err(-95);
  1453	  3255	    }
  1454	  3256	    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
  1455	  3257	    // decided before the firmware request and held until the boot returns.
  1456	  3258	    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
  1457	  3259	        let Some(claim) = R595BootClaim::take() else {
  1458	  3260	            note_r595_exit(pci, 0, Err(-16));
  1459	  3261	            return Err(-16);
  1460	  3262	        };
  1461	  3263	        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
  1462	  3264	            note_r595_exit(pci, 0, Err(-16));
  1463	  3265	            return Err(-16);
  1464	  3266	        }
  1465	  3267	        Some(claim)
  1466	  3268	    } else {
  1467	  3269	        None
  1468	  3270	    };
  1469	  3271	
  1470	  3272	    // Request firmware in sleepable process context before locking registers.
  1471	  3273	    let loaded = match unsafe { LoadedGspFirmware::request(pci, fw_family) } {
  1472	  3274	        Ok(fw) => {
  1473	  3275	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
  1474	  3276	            fw
  1475	  3277	        }
  1476	  3278	        Err(err) => {
  1477	  3279	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
  1478	  3280	            if gsp_abi() == GspAbiVersion::R595 {
  1479	  3281	                note_r595_exit(pci, 0, Err(err));
  1480	  3282	            }
  1481	  3283	            return Err(err);
  1482	  3284	        }
  1483	  3285	    };
  1484	  3286	
  1485	  3287	    if gsp_abi() == GspAbiVersion::R595 {
  1486	  3288	        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
  1487	  3289	    }
  1488	  3290	
  1489	  3291	    let mut ws = HeapWorkspace::allocate()?;
  1490	  3292	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  1491	  3293	    let wpr_dma = DmaBuffer::allocate(&mut dma, GSP_WPR_META_DMA_BYTES)?;
  1492	  3294	    let cmdq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
  1493	  3295	        Ok(b) => b,
  1494	  3296	        Err(e) => {
  1495	  3297	            wpr_dma.release(&mut dma);
  1496	  3298	            let _ = dma.close_in_place();
  1497	  3299	            return Err(e);
  1498	  3300	        }
  1499	  3301	    };
  1500	  3302	    let msgq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
  1501	
  1502	exec
  1503	/bin/bash -lc 'nl -ba run-attempt.sh
  1504	nl -ba tools/blackwell/build_gb202_initramfs.sh | tail -100
  1505	ls -la target/vm-gb202
  1506	nl -ba reports/blackwell-gb202-r595-attempt-3-analysis.md | head -140
  1507	nl -ba reports/blackwell-gb202-oracle-analysis.md | head -140' in /mnt/6tb/nvdriver
  1508	 succeeded in 0ms:
  1509	     1	#!/bin/bash
  1510	     2	cd /mnt/6tb/nvdriver
  1511	     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
  1512	     4	echo $? > target/vm-gb202/qemu.rc
  1513	     6	#
  1514	     7	# The guest loads the module for the single 10de:2bb1 function it sees, opens its node
  1515	     8	# exactly once, prints every 4753xxxx bring-up note and one verdict line, and powers off:
  1516	     9	#   GB202_R595_ATTEMPT_PASS   only for note 47530001 00000003 (INIT_DONE, unload, HALTED)
  1517	    10	#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
  1518	    11	set -eu
  1519	    12	ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
  1520	    13	KO=${1:?usage: $0 <gate-enabled nvidia_rs.ko> [level]}
  1521	    14	LEVEL=${2:-1}
  1522	    15	case "$LEVEL" in [1-8]) ;; *) echo "ERROR: level must be 1..8" >&2; exit 1 ;; esac
  1523	    16	OUT="$ROOT/target/vm-gb202"
  1524	    17	FS="$OUT/root"
  1525	    18	FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
  1526	    19	KREL=$(uname -r)
  1527	    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
  1528	    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
  1529	    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
  1530	    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
  1531	    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
  1532	    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
  1533	    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
  1534	    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
  1535	    28	    exit 1
  1536	    29	fi
  1537	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
  1538	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
  1539	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  1540	    33	cp "$KO" "$FS/nvidia_rs.ko"
  1541	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  1542	    35	cat > "$FS/init" <<INIT
  1543	    36	#!/bin/busybox sh
  1544	    37	/bin/busybox --install -s /bin
  1545	    38	mount -t proc proc /proc
  1546	    39	mount -t sysfs sysfs /sys
  1547	    40	mount -t devtmpfs devtmpfs /dev
  1548	    41	echo GB202_R595_ATTEMPT_START level=$LEVEL
  1549	    42	verdict=FAIL
  1550	    43	bdf=""
  1551	    44	for d in /sys/bus/pci/devices/*; do
  1552	    45	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  1553	    46	done
  1554	    47	if [ -z "\$bdf" ]; then
  1555	    48	    echo GB202_R595_NO_GPU
  1556	    49	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  1557	    50	    node=/dev/nvidia-rs-\$bdf
  1558	    51	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  1559	    52	    if [ -c \$node ]; then
  1560	    53	        # The single first-open; its result is reported, never retried.
  1561	    54	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  1562	    55	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  1563	    56	        echo GB202_R595_CONFIG_BEGIN
  1564	    57	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  1565	    58	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  1566	    59	        echo GB202_R595_CONFIG_END
  1567	    60	        dmesg | grep "bringup note 4753" || true
  1568	    61	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  1569	    62	        # Literal match (-F): the BDF's dots are not wildcards.
  1570	    63	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  1571	    64	            verdict=PASS
  1572	    65	        fi
  1573	    66	    else
  1574	    67	        echo GB202_R595_NO_NODE
  1575	    68	        dmesg | grep "bringup note 4753" || true
  1576	    69	    fi
  1577	    70	else
  1578	    71	    echo GB202_R595_INSMOD_FAIL
  1579	    72	fi
  1580	    73	echo GB202_R595_ATTEMPT_\$verdict
  1581	    74	sync
  1582	    75	poweroff -f
  1583	    76	INIT
  1584	    77	chmod +x "$FS/init"
  1585	    78	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  1586	    79	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  1587	    80	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  1588	    81	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  1589	    82	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  1590	    83	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  1591	    84	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  1592	    85	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  1593	    86	echo "${GATE:-0}" > "$OUT/gate"
  1594	    87	echo "$LEVEL" > "$OUT/level"
  1595	    88	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
  1596	    89	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
  1597	    90	# tracked copy in reports/ is restored afterwards (the gate owns that file).
  1598	    91	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
  1599	    92	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
  1600	    93	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
  1601	    94	    # there (committed or locally edited) and put it back afterwards.
  1602	    95	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
  1603	    96	    SAVED="$OUT/report.saved"
  1604	    97	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
  1605	    98	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
  1606	    99	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
  1607	   100	        cp "$REPORT" "$OUT/audit-report.json"
  1608	   101	    fi
  1609	   102	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
  1610	   103	fi
  1611	   104	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
  1612	   105	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"
  1613	total 65136
  1614	drwxrwxr-x  3 darask darask     4096 Dec  4 13:49 .
  1615	drwxrwxr-x 30 darask darask     4096 Dec  4 12:25 ..
  1616	-rw-rw-r--  1 darask darask    10104 Dec  4 13:49 audit-report.json
  1617	-rw-rw-r--  1 darask darask      632 Dec  4 13:49 audit.json
  1618	-rw-rw-r--  1 darask darask      632 Dec  4 13:49 audit.txt
  1619	-rw-rw-r--  1 darask darask       65 Dec  4 13:49 firmware.sha256
  1620	-rw-rw-r--  1 darask darask        2 Dec  4 13:49 gate
  1621	-rw-rw-r--  1 darask darask 66639245 Dec  4 13:49 initramfs.cpio.gz
  1622	-rw-rw-r--  1 darask darask        2 Dec  4 13:49 level
  1623	-rw-rw-r--  1 darask darask       65 Dec  4 13:49 module.sha256
  1624	-rw-rw-r--  1 darask darask        2 Dec  4 14:00 qemu.rc
  1625	drwxrwxr-x  8 darask darask     4096 Dec  4 13:49 root
  1626	     1	# GB202 R595 attempt 3: analysis (2026-12-04)
  1627	     2	
  1628	     3	Run details:
  1629	     4	- Approved at 13:24 JST. The operator ran `run-attempt.sh`.
  1630	     5	- Module `a30dda73…`: the attempt-2 build plus the oracle-driven `GspSystemInfo` fixes
  1631	     6	  (`reports/blackwell-gb202-oracle-analysis.md`).
  1632	     7	- Same guest as before. QEMU rc 0.
  1633	     8	- `vfio_gb202_plan.py --score`: **FAIL**.
  1634	     9	
  1635	    10	Logs:
  1636	    11	- This run: `reports/blackwell-gb202-r595-attempt-serial.log`
  1637	    12	- Attempt 2: `reports/blackwell-gb202-r595-attempt-2-serial.log`
  1638	    13	
  1639	    14	## Result: identical to attempt 2
  1640	    15	
  1641	    16	| Evidence | Attempt 2 | Attempt 3 |
  1642	    17	|---|---|---|
  1643	    18	| Stages | 1, 2 | 1, 2 |
  1644	    19	| FSP COT response | type 0x15, cmd 0x14, errorCode 0 | same |
  1645	    20	| GSP-FMC / RISC-V | FMC_ERROR 0, MAILBOX0 0, CPUCTL 0x180 (active) | same |
  1646	    21	| Status queue | 6 records: `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | same |
  1647	    22	| INIT_DONE `rpc_result` | **0x40** (`NV_ERR_INVALID_STATE`) | **0x40** |
  1648	    23	| Rejects / `OS_ERROR_LOG` / `LOAD_EXEC` | none | none |
  1649	    24	| Exit | `47530007 00050005` (boot phase, −EIO), `dead0001` (parked) | same |
  1650	    25	
  1651	    26	The `GspSystemInfo` fixes changed nothing observable. Those fields were real divergences from
  1652	    27	stock, and they are now byte-identical with stock (927 of 944 bytes compared independently).
  1653	    28	But they were not what GSP-RM rejected, or not the only thing.
  1654	    29	
  1655	    30	## What is now known to be equal to stock in this guest
  1656	    31	
  1657	    32	- **Every init RPC GSP-RM receives:**
  1658	    33	  - `GSP_SET_SYSTEM_INFO` (oracle byte test)
  1659	    34	  - `SET_REGISTRY` (1454 bytes identical, same order)
  1660	    35	  - both element headers and RPC headers (version `0x03000000`, signature, `rpc_result` and
  1661	    36	    `rpc_result_private` sentinel `0xffffffff`, seq 0 then 1, one element each)
  1662	    37	- **`GspFwWprMeta`:** identical apart from the image-derived sizes, which match for the real
  1663	    38	  firmware.
  1664	    39	- **The guest itself:** stock initialises GSP-RM there (oracle `open_ok`, INIT_DONE 0).
  1665	    40	
  1666	    41	## What is not yet compared (Codex round 27, R6)
  1667	    42	
  1668	    43	These are inputs GSP-RM reads directly from memory rather than from queue messages. The oracle
  1669	    44	patch did not capture them:
  1670	    45	
  1671	    46	1. `GSP_ARGUMENTS_CACHED` (RMARGS): message-queue init args, SR args, `gpuInstance`,
  1672	    47	   `bDmemStack`, profiler, sysmem heap and the RM state-monitor buffer. Our encoder follows
  1673	    48	   `kgspPopulateGspRmInitArgs_IMPL`, but has never been compared against a live stock page.
  1674	    49	2. The LibOS init-args array: memory regions, IDs, sizes and targets for the logs, RMARGS and
  1675	    50	   so on.
  1676	    51	3. `GSP_FMC_BOOT_PARAMS`, the page FSP and GSP-FMC consume: the WPR meta and boot-args targets,
  1677	    52	   offsets and sizes.
  1678	    53	4. The shared queue page table and the queue headers, as GSP-RM finds them before boot.
  1679	    54	5. **GSP-RM's own LibOS log rings (`LOGINIT`, `LOGRM`).** We cannot print the format strings
  1680	    55	   because no log ELF exists for Linux. Each record still carries a call-site ID
  1681	    56	   (`meta_offset`) and its arguments. Stock and ours run the same firmware, so the first
  1682	    57	   record where the two streams differ marks where GSP-RM's init diverges. Its arguments
  1683	    58	   probably carry the failing value.
  1684	    59	6. **The three `UCODE_LIBOS_PRINT` payloads** we receive just before INIT_DONE. We discard
  1685	    60	   them today.
  1686	    61	
  1687	    62	## Root cause found offline: the FB hub sysmem flush buffer
  1688	    63	
  1689	    64	While reading what stock does before the GSP boot that we skip, one item matches the failure
  1690	    65	exactly:
  1691	    66	
  1692	    67	- **What stock does.** Kernel RM runs as a GSP client. In `kmemsysConstructEngine` it calls
  1693	    68	  `kmemsysInitFlushSysmemBuffer_GA100`, which allocates one sysmem page. It then calls
  1694	    69	  `kmemsysProgramSysmemFlushBuffer_GB10B` (GB202 binds the GB10B HAL), which writes that page's
  1695	    70	  address to `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI/LO` (0x8a1d5c / 0x8a1d58). This happens
  1696	    71	  long before GSP boots.
  1697	    72	- **What GSP-RM does.** The stock comment in `kmemsysInitMemoryStateLocked` reads: *"RM
  1698	    73	  offloaded to ucode won't program the register itself but will assert that its contents are
  1699	    74	  valid"*. `kmemsysAssertSysmemFlushBufferValid_GB10B` returns **`NV_ERR_INVALID_STATE` when
  1700	    75	  both registers are zero**.
  1701	    76	- **What we did.** Our R595 path never programmed them. After the reset between runs they are
  1702	    77	  zero, so GSP-RM's memory-system init fails with exactly the `0x40` that INIT_DONE carried in
  1703	    78	  attempts 2 and 3. The `GspSystemInfo` fixes could not have changed that.
  1704	    79	
  1705	    80	### Fix (offline)
  1706	    81	
  1707	    82	- `gsp_boot_gb20x::gb20x_program_sysmem_flush` and `gb20x_restore_sysmem_flush`:
  1708	    83	  - write HI then LO, as stock does
  1709	    84	  - require 256-byte alignment (`kmemsysGetFlushSysmemBufferAddrShift_GB10B` = 8)
  1710	    85	  - mask HI to 20 bits
  1711	    86	  - return the previous values
  1712	    87	  - unit-tested
  1713	    88	- `gsp_bringup.rs`:
  1714	    89	  - a 4 KiB workspace page `r595_flush`, allocated with the other R595 buffers; stock fails the
  1715	    90	    attach without it, and so does this
  1716	    91	  - programmed after bus mastering and before the FSP boot
  1717	    92	  - on the Release teardown, the previous register values are restored before the page is
  1718	    93	    freed; if the restore fails, everything is parked (`dead0006`)
  1719	    94	  - on park, both the page and the register stay as they are
  1720	    95	
  1721	    96	### If attempt 4 still fails: a paired capture
  1722	    97	
  1723	    98	The instrumentation is built and stays in place:
  1724	    99	- On a failure after the queues are linked, our module now dumps RMARGS, the LibOS args, the
  1725	   100	  FMC params, the used part of each LibOS log ring, and the start of the status queue (the
  1726	   101	  `UCODE_LIBOS_PRINT` payloads). Each is printed as `NVDUMP` lines.
  1727	   102	- Oracle v2 dumps the same pages and log rings from stock at INIT_DONE. It also prints the
  1728	   103	  flush registers stock programmed.
  1729	   104	
  1730	   105	These allow a field-by-field and log-call-site comparison (Codex round 27, R6).
  1731	   106	
  1732	   107	## GPU state
  1733	   108	
  1734	   109	As in attempt 2: GSP-RM was left running, our buffers were parked (`dead0001`), and the guest is
  1735	   110	gone. Keep the group on vfio-pci and run the reset procedure before any other use.
  1736	   111	
  1737	   112	## Housekeeping
  1738	   113	
  1739	   114	- The source gate is back to `R595_GB20X_FSP_BOOT_ENABLED = false`, and the module was rebuilt.
  1740	   115	- `run-attempt.sh` still lacks `-no-reboot`; add it for future runs.
  1741	     1	# GB202 stock oracle run: analysis (2026-12-04)
  1742	     2	
  1743	     3	The operator approved and ran the oracle at 13:07 JST with `run-oracle.sh`. The guest was the
  1744	     4	same as in attempts 1 and 2: q35, VFIO, GPU at guest 00:03.0 on the root bus, no PCIe root port.
  1745	     5	
  1746	     6	- Log: `reports/blackwell-gb202-oracle-serial.log`
  1747	     7	- Tools: `tools/blackwell/oracle_diff.py`, `reports/blackwell-gb202-oracle-patch.diff`
  1748	     8	- Review trail: Codex rounds 20–26
  1749	     9	
  1750	    10	## Result
  1751	    11	
  1752	    12	| Evidence | Value |
  1753	    13	|---|---|
  1754	    14	| QEMU rc | 0 |
  1755	    15	| `GB202_ORACLE_BOUND` | driver=nvidia minor=0 |
  1756	    16	| `GB202_ORACLE_OPEN_RC` | 0 |
  1757	    17	| `NVORACLE initdone result` | **0x0** (private 0x0) |
  1758	    18	| `GB202_ORACLE_RMMOD` | OK |
  1759	    19	| `GB202_ORACLE_STAGE` | open_ok |
  1760	    20	
  1761	    21	**Stock 595.99.02 initialises GSP-RM on this GB202, in this exact guest.** This rules out the
  1762	    22	guest topology as the cause of attempt 2's `NV_ERR_INVALID_STATE`. The cause is in our inputs.
  1763	    23	
  1764	    24	## What stock sent, compared with what we sent
  1765	    25	
  1766	    26	`oracle_diff.py` decoded both init RPCs and the WPR meta. All dump lines were present, the wire
  1767	    27	headers and sequences were consistent, and there was one GPU and one dmesg copy.
  1768	    28	
  1769	    29	**Registry (`SET_REGISTRY`, 39 entries, 1454 B):** byte-identical to ours, in the same order.
  1770	    30	
  1771	    31	**`GspFwWprMeta`:** identical to ours given the same DMA addresses. The only fields that differ
  1772	    32	are the two derived from the image (`sizeOfRadix3Elf`, `sizeOfSignature`). For the real
  1773	    33	firmware, ours resolve to stock's values. A new test now pins this:
  1774	    34	`gsp_transport::tests::r595_gb202_wpr_meta_matches_the_stock_oracle_capture`.
  1775	    35	
  1776	    36	**`GspSystemInfo` (`GSP_SET_SYSTEM_INFO`):** this is where we diverged. Rows marked † were found
  1777	    37	from the guest config dump in the oracle log: our attempt-2 values came from Linux capability
  1778	    38	helpers, which find no PCIe capability here (see the note below the table).
  1779	    39	
  1780	    40	| Field (offset) | Stock | Attempt 2 (ours) | Stock source |
  1781	    41	|---|---|---|---|
  1782	    42	| `pciConfigMirrorBase/Size` (0x50/0x54) | 0x92000 / 0x1000 | 0 / 0 | `kbifGetPciConfigSpacePriMirror_GH100` = `NV_EP_PCFGM`. GB202 binds the GH100 HAL. Our "Blackwell has no mirror" was true only for GB100/GB102/GB11x |
  1783	    43	| `pcieAtomicsCplDeviceCapMask` (0x64) | 0x3f | 0 | `kbifReadPcieCplCapsFromConfigSpace_GB10B`: DEVCAP2 at config 0x84 (32/64-bit completer) |
  1784	    44	| `clPdbProperties` (0x70) | 0x100020000 | 0x1 | `clSyncWithGsp_IMPL` order: IO_COHERENT bit 32 (`clConstruct` default), NOSNOOP_NOT_CAPABLE bit 17 (passthrough). An HVM guest skips host-bridge detection, so bit 0 stays clear |
  1785	    45	| `upstreamAddressValid` (0x89) | 1 | 0 | `objClInitGpuPortData`: valid even when no upstream port is found |
  1786	    46	| `acpiMethodData` (0xa0..0x344) | bValid 1, DOD status 0xffff with len 0x40, JT and CAPS status 0x59 | all 0 | `_acpiCacheMethodData` with the ACPI methods absent |
  1787	    47	| `bIsUnixHdmiFrlComplianceEnabled` (0x381) | 1 | 0 | NVOC default (`g_gpu_nvoc.c`) |
  1788	    48	| `bWindowChannelAlwaysMapped` (0x3a3) | 1 | 0 | NVOC default (`g_kern_disp_nvoc.c`) |
  1789	    49	| `pcieLinkCap` (0x384) † | 0x457905 | (0) | `kbifGetGpuLinkCapabilities`: fixed `NV_EP_PCFG_GPU_LINK_CAPABILITIES` 0x6c |
  1790	    50	| `bFlrSupported` (0x7d) † | 1 | (0) | `kbifCacheFlrSupport_GH100`: config 0x64 bit 28 |
  1791	    51	| `pf0DeviceControl2Reg` (0x3ac) | 0 | (DEVCTL2 or 0) | `kbifCacheDeviceControlStatus2Reg` is a no-op stub off GB100/GB11x |
  1792	    52	
  1793	    53	† **Why the capability helpers fail here.** In this guest QEMU presents the GPU as conventional PCI
  1794	    54	on the root bus. The PCIe capability at config 0x60 exists but is not linked into the capability
  1795	    55	chain (0x40 PM → 0x48 MSI → 0x9c vendor). Stock does not walk the chain: it reads the fixed
  1796	    56	`NV_EP_PCFG_GPU_*` offsets. Linux `pcie_capability_read_dword` finds nothing.
  1797	    57	
  1798	    58	Which of these divergences triggered GSP-RM's `INVALID_STATE` cannot be told from the host. The
  1799	    59	config mirror, the link capability and the platform flags are the plausible ones. All of them are
  1800	    60	now fixed, so the question no longer blocks.
  1801	    61	
  1802	    62	## Fixes (offline, no GPU access)
  1803	    63	
  1804	    64	- **`src/nvidia/src/gpu/gsp_sysinfo_595.rs`.**
  1805	    65	  - Field fixes:
  1806	    66	    - the GB20x config mirror;
  1807	    67	    - the completer-atomics mask from DEVCAP2 (`cpl_atomics_mask`);
  1808	    68	    - `pf0DeviceControl2Reg` set to 0;
  1809	    69	    - the HDMI FRL and window-channel defaults;
  1810	    70	    - the "ACPI methods absent" cache (`acpi_methods_absent`);
  1811	    71	    - `clPdbProperties`, now in 595 order (bits 17 and 32 under KVM, 0 and 32 on bare metal);
  1812	    72	    - `upstreamAddressValid` set to 1.
  1813	    73	  - `HostPciInfo.device_control2` becomes `device_caps2`.
  1814	    74	- **`kernel-open/nvidia/pci_adapter.c`.** `link_cap`, `device_caps2` and `flr_supported` now come
  1815	    75	  from the GPU's fixed config offsets 0x6c, 0x84 and 0x64 bit 28, as stock reads them. They no
  1816	    76	  longer come from Linux capability helpers. The struct layout is unchanged.
  1817	    77	- **Tests.**
  1818	    78	  - `gsp_sysinfo_595::tests::for_host_matches_the_stock_oracle_capture_byte_for_byte`. It takes
  1819	    79	    the guest's own facts from the oracle config dump, encodes them, and compares all 944 bytes
  1820	    80	    with the stock capture (`stock_gb202_kvm_guest.bin`). They are equal. Only the fields set
  1821	    81	    later from run-specific state are patched in: the notifier surface address, the timer offset
  1822	    82	    and clock boost.
  1823	    83	  - The WPR-meta oracle test described above.
  1824	    84	- **`oracle_diff.py` against the capture:** **0 differences** in the policy fields and the
  1825	    85	  registry.
  1826	    86	
  1827	    87	## GPU state
  1828	    88	
  1829	    89	Stock unloaded GSP-RM itself (`RMMOD_OK`). That is better evidence of a clean teardown than any
  1830	    90	run of ours so far, though it is still not a hardware proof that GSP halted. The group stays on
  1831	    91	vfio-pci until the operator's reset procedure has run.
  1832	    92	
  1833	    93	**Note on `run-oracle.sh`:** it has no `-no-reboot`. With `panic=-1`, a guest panic would have
  1834	    94	rebooted the guest and run the init a second time. That did not happen: one dmesg block, one
  1835	    95	stage line. Add `-no-reboot` for future runs.
  1836	    96	
  1837	    97	## Next step (attempt 3 needs separate approval)
  1838	    98	
  1839	    99	1. Codex review of these fixes.
  1840	   100	2. Gate-on build, audit, archive, `vfio_gb202_plan.py` READY.
  1841	   101	3. An operator-approved attempt 3 at `bringup=1`. The expected outcome is INIT_DONE with result 0,
  1842	   102	   then the post-INIT_DONE RPCs and a clean unload.
  1843	
  1844	exec
  1845	/bin/bash -lc "find . \\( -name 'gsp_boot_r595.rs' -o -name 'gsp_boot_gb20x.rs' -o -iname '*flush*gb10b*' -o -iname '*attempt-4*' \\)
  1846	grep -nE 'unload|static_info|guest_system_info|wait.*init_done|suspend' src/nvidia/kernel/gsp_bringup.rs | tail -80
  1847	sha256sum reports/*gb202*serial.log" in /mnt/6tb/nvdriver
  1848	 succeeded in 0ms:
  1849	./reports/blackwell-gb202-r595-attempt-4-serial.log
  1850	./reports/blackwell-gb202-r595-attempt-4-analysis.md
  1851	./src/nvidia/src/gpu/gsp_boot_gb20x.rs
  1852	./src/nvidia/src/gpu/gsp_boot_r595.rs
  1853	82:/// R595 boot-path unload: bit 0 HALTED observed, bit 1 processor suspended.
  1854	288:    r595_static_info: nv_rs_core::gpu::gsp_static_info_595::GspStaticInfo595,
  1855	1319:    pub fn unloading_guest_driver<H: SequencerHost>(
  1856	1413:        let unloaded = {
  1857	1428:            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  1858	1447:        let note_val = match unloaded.status {
  1859	1453:            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
  1860	1496:            let st = self.engine.unloading_guest_driver(
  1861	2331:/// first. Until then level >= 9 boots, unloads and returns `-EOPNOTSUPP` as before.
  1862	2678:    /// Clock boost, WPR2, FB size, FSP/COT, INIT_DONE, post-init RPCs and unload.
  1863	2790:    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  1864	2981:        // rest, as stock does; the unload below runs either way.
  1865	2985:            // refuses further RPCs (`_kgspRpcSanityCheck`); the unload still awaits HALTED.
  1866	2990:        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  1867	3002:            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  1868	3010:                &mut state.r595_static_info,
  1869	3013:        let info = &state.r595_static_info;
  1870	3027:        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  1871	3030:        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  1872	3038:        halted = unloaded.halted;
  1873	3042:        if rpc.fatal || post_init == reset || unloaded.status == reset {
  1874	3045:        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  1875	3046:        // the suspend / HALTED observations (bit 1 / bit 0).
  1876	3051:                match unloaded.status {
  1877	3059:                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  1878	3062:        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  1879	3065:        unloaded.status.map_err(status_errno)?;
  1880	3074:    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  1881	3085:    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  1882	3138:                // stop the function from mastering whatever an unload left running.
  1883	3148:        // earlier boot/unload error keeps precedence (stock unload error ordering).
  1884	3729:        let unload_reply = [0u8; UNLOADING_GUEST_DRIVER_V1_BYTES];
  1885	3730:        let unload_seq = eng.indices.next_seq;
  1886	3736:            unload_seq,
  1887	3738:            &unload_reply,
  1888	3741:            .unloading_guest_driver(
  1889	5335ddbcd2cf0031e31c826e43d785d11c583019a7dfe87807ae598b27f0ffc7  reports/blackwell-gb202-oracle-serial.log
  1890	58f836aa36eb0c5b33fdebf1f3df74bb87ad821a5bc72883e497ffac09dd7d80  reports/blackwell-gb202-r595-attempt-1-serial.log
  1891	cac45d1ef2c5d0fba8c670593e1dc8126ffbbd743c5181b20e6a044cf1100455  reports/blackwell-gb202-r595-attempt-2-serial.log
  1892	ea5d5fa7f46e571ec9a0cb4fe2884a1e8f942bb2ba3df2cf9906ca8e5d14ae83  reports/blackwell-gb202-r595-attempt-3-serial.log
  1893	95e5ed4af8848cb39d0792dd0fe3e7bf66a0dcc2910ddf86cd0ab2d11f334dfa  reports/blackwell-gb202-r595-attempt-4-serial.log
  1894	95e5ed4af8848cb39d0792dd0fe3e7bf66a0dcc2910ddf86cd0ab2d11f334dfa  reports/blackwell-gb202-r595-attempt-serial.log
  1895	58f836aa36eb0c5b33fdebf1f3df74bb87ad821a5bc72883e497ffac09dd7d80  reports/blackwell-gb202-r595-attempt1-serial.log
  1896	
  1897	exec
  1898	/bin/bash -lc "grep -nE 'INIT_DONE|init_done|rpc_result|other_events|unload_gsp_rm_r595|pub fn .*halt|suspend|r595_teardown|fn .*rpc' src/nvidia/src/gpu/gsp_boot_r595.rs | head -170
  1899	grep -nE 'pub fn|major|minor|fb_length' src/nvidia/src/gpu/{gsp_guest_info_595.rs,gsp_static_info_595.rs} | head -90
  1900	grep -nE 'flush|halted' src/nvidia/src/gpu/gsp_boot_gb20x.rs | head -75
  1901	grep -nE '4753003[cdf]|ATTEMPT_|setting system clock' reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log | head -60" in /mnt/6tb/nvdriver
  1902	 succeeded in 0ms:
  1903	15://! 7. `kgspWaitForRmInitDone`: `GSP_INIT_DONE` with sequence 0. 595 has no CPU
  1904	239:    /// Empty status queue while waiting for `GSP_INIT_DONE`. Messages that do arrive
  1905	241:    pub init_done: u32,
  1906	248:        init_done: 400_000,
  1907	257:pub fn send_rpc_r595<H: SequencerHost>(
  1908	296:pub fn recv_rpc_r595(
  1909	315:        rpc_result: rd(16),
  1910	316:        rpc_result_private: rd(20),
  1911	353:/// What [`wait_for_rm_init_done_r595`] saw before `GSP_INIT_DONE`.
  1912	360:    /// `_kgspProcessRpcEvent` has no handler, and an `INIT_DONE` with a nonzero sequence.
  1913	361:    pub other_events: u32,
  1914	362:    /// `rpc_init_done_v17_00.bIsD3Hot` (stock reports it for GC6 / RTD3 exit).
  1915	383:/// `kgspWaitForRmInitDone` → `rpcRecvPoll(INIT_DONE, sequence 0)`: process events until
  1916	384:/// `GSP_INIT_DONE` with sequence 0. The two host-service boot events
  1917	389:pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
  1918	403:                let r = init_done_event(&mut done, rpc, plen, elem);
  1919	427:                let r = init_done_event(&mut done, rpc, plen, elem);
  1920	524:/// One event during the INIT_DONE wait; `Some` ends the wait.
  1921	525:fn init_done_event(
  1922	532:        event::GSP_INIT_DONE if rpc.sequence == 0 => {
  1923	533:            if rpc.rpc_result != 0 {
  1924	534:                return Some(Err(NvStatus(rpc.rpc_result)));
  1925	536:            // A real reply carries `rpc_init_done_v17_00`; stock reads it unchecked.
  1926	553:        // goes on, so a GSP that depends on it ends in the INIT_DONE timeout with evidence.
  1927	564:        _ => done.other_events = done.other_events.saturating_add(1),
  1928	569:/// `NV_PFALCON_FALCON_MAILBOX0` of GSP and the LibOS "processor suspended" flag
  1929	583:/// Idle-poll budgets (10 µs each) for [`unload_gsp_rm_r595`].
  1930	588:    pub suspend: u32,
  1931	594:    /// graphics default); suspend and halt: `GPU_TIMEOUT_DEFAULT` (4 s).
  1932	598:        suspend: 400_000,
  1933	613:pub fn unload_gsp_rm_r595<H: SequencerHost>(
  1934	637:    let mut suspended = false;
  1935	638:    for _ in 0..polls.suspend.max(1) {
  1936	641:                suspended = true;
  1937	666:        // suspend wait's result is not part of it.
  1938	669:        suspended,
  1939	673:/// Outcome of [`unload_gsp_rm_r595`].
  1940	680:    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
  1941	681:    pub suspended: bool,
  1942	694:pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
  1943	732:pub fn issue_rpc_and_wait_r595<H: SequencerHost>(
  1944	761:pub fn issue_rpc_and_wait_large_r595<H: SequencerHost>(
  1945	856:    map_rpc_result(result)?;
  1946	860:/// `rpcRecvPoll(function, sequence)` without evaluating the reply's `rpc_result`:
  1947	880:                    return Ok((plen, rpc.rpc_result));
  1948	924:pub const fn r595_teardown(cot_sent: bool, halted: bool, engine_reset: bool) -> R595Teardown {
  1949	1031:    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
  1950	1043:/// `seqNum`, `elemCount`, RPC `header_version`, `length`, `function`, `rpc_result`
  1951	1116:pub fn send_rpc_large_r595<H: SequencerHost>(
  1952	src/nvidia/src/gpu/gsp_guest_info_595.rs:5://! Payload `rpc_set_guest_system_info_v03_00` (0x318 bytes): VGX major, minor, three buffer
  1953	src/nvidia/src/gpu/gsp_guest_info_595.rs:30:/// `RPC_VERSION_FROM_VGX_VERSION`: major 31:24, minor 23:16.
  1954	src/nvidia/src/gpu/gsp_guest_info_595.rs:31:const fn rpc_version(major: u32, minor: u32) -> u32 {
  1955	src/nvidia/src/gpu/gsp_guest_info_595.rs:32:    ((major & 0xff) << 24) | ((minor & 0xff) << 16)
  1956	src/nvidia/src/gpu/gsp_guest_info_595.rs:35:/// Writes the payload for VGX version `major.minor` into `out[..0x318]`.
  1957	src/nvidia/src/gpu/gsp_guest_info_595.rs:36:pub fn encode_guest_system_info(major: u32, minor: u32, out: &mut [u8]) -> Option<usize> {
  1958	src/nvidia/src/gpu/gsp_guest_info_595.rs:39:    for (i, v) in [major, minor, BUF, BUF, BUF, 0].iter().enumerate() {
  1959	src/nvidia/src/gpu/gsp_guest_info_595.rs:56:pub fn set_guest_system_info_r595<H: SequencerHost>(
  1960	src/nvidia/src/gpu/gsp_guest_info_595.rs:87:    let (mut major, mut minor, private) = reply(elem);
  1961	src/nvidia/src/gpu/gsp_guest_info_595.rs:89:        if (major, minor) != (VGX_MAJOR, VGX_MINOR)
  1962	src/nvidia/src/gpu/gsp_guest_info_595.rs:90:            && rpc_version(major, minor) >= rpc_version(MIN_MAJOR, MIN_MINOR)
  1963	src/nvidia/src/gpu/gsp_guest_info_595.rs:93:            encode_guest_system_info(major, minor, scratch).ok_or(NvStatus::INVALID_ARGUMENT)?;
  1964	src/nvidia/src/gpu/gsp_guest_info_595.rs:106:            (major, minor) = (r.0, r.1);
  1965	src/nvidia/src/gpu/gsp_guest_info_595.rs:111:    Ok((major, minor))
  1966	src/nvidia/src/gpu/gsp_static_info_595.rs:21:    pub fb_length: u64,                       // 0x540
  1967	src/nvidia/src/gpu/gsp_static_info_595.rs:43:            fb_length: 0,
  1968	src/nvidia/src/gpu/gsp_static_info_595.rs:66:    pub fn decode_into(&mut self, b: &[u8]) -> bool {
  1969	src/nvidia/src/gpu/gsp_static_info_595.rs:72:        self.fb_length = u64_at(0x540);
  1970	src/nvidia/src/gpu/gsp_static_info_595.rs:92:    pub fn decode(b: &[u8]) -> Option<Self> {
  1971	src/nvidia/src/gpu/gsp_static_info_595.rs:101:pub fn get_gsp_static_info_r595<H: SequencerHost>(
  1972	426:/// The FB hub sysmem-flush pair (LO, HI) as the GPU holds it now.
  1973	427:pub fn gb20x_read_sysmem_flush(h: &mut impl SequencerHost) -> Result<(u32, u32), NvStatus> {
  1974	436:pub fn gb20x_sysmem_flush_words(pa: u64) -> Result<(u32, u32), NvStatus> {
  1975	444:/// RM (a GSP client) points the FB hub's sysmem flush at a page of its own in
  1976	453:pub fn gb20x_write_sysmem_flush(
  1977	459:    gb20x_read_sysmem_flush(h)
  1978	reports/blackwell-gb202-r595-attempt-1-serial.log:373:[    0.313364] rtc_cmos PNP0B00:00: setting system clock to 2026-12-04T00:42:26 UTC (1796344946)
  1979	reports/blackwell-gb202-r595-attempt-1-serial.log:438:GB202_R595_ATTEMPT_START level=1
  1980	reports/blackwell-gb202-r595-attempt-1-serial.log:456:GB202_R595_ATTEMPT_FAIL
  1981	reports/blackwell-gb202-r595-attempt-2-serial.log:373:[    0.333150] rtc_cmos PNP0B00:00: setting system clock to 2026-12-04T03:19:35 UTC (1796354375)
  1982	reports/blackwell-gb202-r595-attempt-2-serial.log:439:GB202_R595_ATTEMPT_START level=1
  1983	reports/blackwell-gb202-r595-attempt-2-serial.log:526:[    4.402669] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
  1984	reports/blackwell-gb202-r595-attempt-2-serial.log:527:[    4.402670] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
  1985	reports/blackwell-gb202-r595-attempt-2-serial.log:529:[    4.402671] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
  1986	reports/blackwell-gb202-r595-attempt-2-serial.log:575:[    4.402669] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
  1987	reports/blackwell-gb202-r595-attempt-2-serial.log:576:[    4.402670] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
  1988	reports/blackwell-gb202-r595-attempt-2-serial.log:578:[    4.402671] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
  1989	reports/blackwell-gb202-r595-attempt-2-serial.log:598:GB202_R595_ATTEMPT_FAIL
  1990	reports/blackwell-gb202-r595-attempt-3-serial.log:373:[    0.338322] rtc_cmos PNP0B00:00: setting system clock to 2026-12-04T04:24:44 UTC (1796358284)
  1991	reports/blackwell-gb202-r595-attempt-3-serial.log:438:GB202_R595_ATTEMPT_START level=1
  1992	reports/blackwell-gb202-r595-attempt-3-serial.log:516:[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
  1993	reports/blackwell-gb202-r595-attempt-3-serial.log:517:[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
  1994	reports/blackwell-gb202-r595-attempt-3-serial.log:519:[    4.474721] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
  1995	reports/blackwell-gb202-r595-attempt-3-serial.log:572:[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
  1996	reports/blackwell-gb202-r595-attempt-3-serial.log:573:[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
  1997	reports/blackwell-gb202-r595-attempt-3-serial.log:575:[    4.474721] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
  1998	reports/blackwell-gb202-r595-attempt-3-serial.log:597:GB202_R595_ATTEMPT_FAIL
  1999	
  2000	exec
  2001	/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3000,3172p'
  2002	nl -ba run-attempt.sh
  2003	nl -ba target/vm-gb202/root/init
  2004	cat target/vm-gb202/{module.sha256,firmware.sha256,qemu.rc}
  2005	ls -d /mnt/6tb/* | head -80" in /mnt/6tb/nvdriver
  2006	 succeeded in 0ms:
  2007	  3000	        .and_then(|(major, minor)| {
  2008	  3001	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  2009	  3002	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  2010	  3003	                &mut host,
  2011	  3004	                &mut state.r595_q,
  2012	  3005	                &mut mem,
  2013	  3006	                &mut state.r595_elem,
  2014	  3007	                &mut rpc,
  2015	  3008	                send,
  2016	  3009	                reply,
  2017	  3010	                &mut state.r595_static_info,
  2018	  3011	            )
  2019	  3012	        });
  2020	  3013	        let info = &state.r595_static_info;
  2021	  3014	        match &post_init {
  2022	  3015	            Ok(()) => unsafe {
  2023	  3016	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  2024	  3017	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  2025	  3018	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  2026	  3019	            },
  2027	  3020	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  2028	  3021	        }
  2029	  3022	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  2030	  3023	            keep = Some(rpc);
  2031	  3024	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  2032	  3025	            return Ok(());
  2033	  3026	        }
  2034	  3027	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  2035	  3028	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  2036	  3029	        // awaited. A clean halt lets the buffers go back.
  2037	  3030	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  2038	  3031	            &mut host,
  2039	  3032	            &mut state.r595_q,
  2040	  3033	            &mut mem,
  2041	  3034	            &mut state.r595_elem,
  2042	  3035	            &mut rpc,
  2043	  3036	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  2044	  3037	        );
  2045	  3038	        halted = unloaded.halted;
  2046	  3039	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  2047	  3040	        // halt still lets the buffers go, but the reset requirement must outlive them.
  2048	  3041	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  2049	  3042	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  2050	  3043	            r595_latch_recovery(gpu_id);
  2051	  3044	        }
  2052	  3045	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  2053	  3046	        // the suspend / HALTED observations (bit 1 / bit 0).
  2054	  3047	        unsafe {
  2055	  3048	            nv_rs_bringup_note(
  2056	  3049	                pci,
  2057	  3050	                NOTE_GSP_UNLOAD,
  2058	  3051	                match unloaded.status {
  2059	  3052	                    Ok(()) => 0,
  2060	  3053	                    Err(s) => 0x8000_0000 | s.0,
  2061	  3054	                },
  2062	  3055	            );
  2063	  3056	            nv_rs_bringup_note(
  2064	  3057	                pci,
  2065	  3058	                NOTE_GSP_UNLOAD_STATE,
  2066	  3059	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  2067	  3060	            );
  2068	  3061	        }
  2069	  3062	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  2070	  3063	        // follows does not replace it.
  2071	  3064	        post_init.map_err(status_errno)?;
  2072	  3065	        unloaded.status.map_err(status_errno)?;
  2073	  3066	        unsafe {
  2074	  3067	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  2075	  3068	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  2076	  3069	        }
  2077	  3070	        Ok(())
  2078	  3071	    })();
  2079	  3072	
  2080	  3073	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  2081	  3074	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  2082	  3075	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  2083	  3076	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  2084	  3077	    if let (Some(rpc), Ok(())) = (keep, &res) {
  2085	  3078	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  2086	  3079	        return Ok(());
  2087	  3080	    }
  2088	  3081	    if res.is_ok() {
  2089	  3082	        *phase = R595Phase::Teardown;
  2090	  3083	    }
  2091	  3084	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  2092	  3085	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  2093	  3086	    // stock attempts it and only logs a failure.
  2094	  3087	    if clock_boost {
  2095	  3088	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  2096	  3089	            let mut host = R595Host {
  2097	  3090	                regs: &mut guard,
  2098	  3091	                reg_save_area: [0; 8],
  2099	  3092	            };
  2100	  3093	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  2101	  3094	                &mut host,
  2102	  3095	                &mut ws.as_mut().r595_fsp_pkt,
  2103	  3096	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2104	  3097	            )
  2105	  3098	            .is_err()
  2106	  3099	            {
  2107	  3100	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  2108	  3101	            }
  2109	  3102	        } else {
  2110	  3103	            // The register lock was not available: clock boost was left enabled.
  2111	  3104	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  2112	  3105	        }
  2113	  3106	    }
  2114	  3107	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  2115	  3108	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  2116	  3109	    let _ = touched;
  2117	  3110	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  2118	  3111	        cot_sent,
  2119	  3112	        halted,
  2120	  3113	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  2121	  3114	        cot_sent && !halted && stop_gsp_engine(lease, family),
  2122	  3115	    );
  2123	  3116	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  2124	  3117	        // A failed boot does not leave bus mastering on (Codex round 17): nothing may
  2125	  3118	        // address the buffers about to be freed. A failed clear is noted.
  2126	  3119	        if res.is_err() && unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2127	  3120	            // Mastering could not be confirmed off: never free what the device might still
  2128	  3121	            // address. Keep everything owned and require a reset (Codex round 18).
  2129	  3122	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2130	  3123	            park_r595(gpu_id, ws, dma, true);
  2131	  3124	            return Err(res.err().unwrap_or(-5));
  2132	  3125	        }
  2133	  3126	        // The flush page is about to be freed: the FB hub must verifiably name nothing again
  2134	  3127	        // (the reset pair this boot was admitted with).
  2135	  3128	        if flush_touched {
  2136	  3129	            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
  2137	  3130	                let mut host = R595Host {
  2138	  3131	                    regs: &mut guard,
  2139	  3132	                    reg_save_area: [0; 8],
  2140	  3133	                };
  2141	  3134	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
  2142	  3135	            });
  2143	  3136	            if restored != Some((0, 0)) {
  2144	  3137	                // The register may still name the page: keep it (and everything) owned, and
  2145	  3138	                // stop the function from mastering whatever an unload left running.
  2146	  3139	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  2147	  3140	                if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2148	  3141	                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2149	  3142	                }
  2150	  3143	                park_r595(gpu_id, ws, dma, true);
  2151	  3144	                return Err(res.err().unwrap_or(-5));
  2152	  3145	            }
  2153	  3146	        }
  2154	  3147	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  2155	  3148	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  2156	  3149	        if !retire_r595(gpu_id, pci, ws, dma) {
  2157	  3150	            return Err(res.err().unwrap_or(-5));
  2158	  3151	        }
  2159	  3152	    } else {
  2160	  3153	        // The COT may have been published and the halt is unconfirmed: contain (no new
  2161	  3154	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  2162	  3155	        // BME clear is noted; the memory stays owned either way.
  2163	  3156	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2164	  3157	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2165	  3158	        }
  2166	  3159	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  2167	  3160	        park_r595(gpu_id, ws, dma, true);
  2168	  3161	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  2169	  3162	        return Err(res.err().unwrap_or(-5));
  2170	  3163	    }
  2171	  3164	    match res {
  2172	  3165	        // Without a live R595 session the boot was torn down again.
  2173	  3166	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  2174	  3167	        other => other,
  2175	  3168	    }
  2176	  3169	}
  2177	  3170	
  2178	  3171	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  2179	  3172	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
  2180	     1	#!/bin/bash
  2181	     2	cd /mnt/6tb/nvdriver
  2182	     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
  2183	     4	echo $? > target/vm-gb202/qemu.rc
  2184	     1	#!/bin/busybox sh
  2185	     2	/bin/busybox --install -s /bin
  2186	     3	mount -t proc proc /proc
  2187	     4	mount -t sysfs sysfs /sys
  2188	     5	mount -t devtmpfs devtmpfs /dev
  2189	     6	echo GB202_R595_ATTEMPT_START level=1
  2190	     7	verdict=FAIL
  2191	     8	bdf=""
  2192	     9	for d in /sys/bus/pci/devices/*; do
  2193	    10	    [ "$(cat $d/vendor):$(cat $d/device)" = "0x10de:0x2bb1" ] && bdf=$(basename $d) && break
  2194	    11	done
  2195	    12	if [ -z "$bdf" ]; then
  2196	    13	    echo GB202_R595_NO_GPU
  2197	    14	elif insmod /nvidia_rs.ko pci_target=$bdf gsp_abi=595 runtime_engines=0 bringup=1; then
  2198	    15	    node=/dev/nvidia-rs-$bdf
  2199	    16	    i=0; while [ ! -e $node ] && [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done
  2200	    17	    if [ -c $node ]; then
  2201	    18	        # The single first-open; its result is reported, never retried.
  2202	    19	        timeout 120 sh -c "exec 3<$node; exec 3<&-"; rc=$?; echo GB202_R595_OPEN_RC=$rc
  2203	    20	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  2204	    21	        echo GB202_R595_CONFIG_BEGIN
  2205	    22	        if cat /sys/bus/pci/devices/$bdf/config > /tmp/config; then hexdump -C /tmp/config
  2206	    23	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  2207	    24	        echo GB202_R595_CONFIG_END
  2208	    25	        dmesg | grep "bringup note 4753" || true
  2209	    26	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  2210	    27	        # Literal match (-F): the BDF's dots are not wildcards.
  2211	    28	        if [ $rc -eq 0 ] && dmesg | grep -qF "$bdf: bringup note 47530001 00000003"; then
  2212	    29	            verdict=PASS
  2213	    30	        fi
  2214	    31	    else
  2215	    32	        echo GB202_R595_NO_NODE
  2216	    33	        dmesg | grep "bringup note 4753" || true
  2217	    34	    fi
  2218	    35	else
  2219	    36	    echo GB202_R595_INSMOD_FAIL
  2220	    37	fi
  2221	    38	echo GB202_R595_ATTEMPT_$verdict
  2222	    39	sync
  2223	    40	poweroff -f
  2224	f06c3e79b3f40af653733fcf852b220d504bc834f36cbcaba5f22bbd96bc8109
  2225	f2848c5da315a636a4b03945b9edebb762eda2140df750ce2cf140b9d4b19fc3
  2226	0
  2227	/mnt/6tb/Hy-MT3
  2228	/mnt/6tb/Koikatsu
  2229	/mnt/6tb/comfy-cuda
  2230	/mnt/6tb/daraskDSH
  2231	/mnt/6tb/lost+found
  2232	/mnt/6tb/nvdriver
  2233	
  2234	exec
  2235	/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '388,441p;521,544p;569,704p;827,909p;1019,1037p'
  2236	nl -ba src/nvidia/src/gpu/gsp_guest_info_595.rs | sed -n '53,116p'
  2237	nl -ba src/nvidia/src/gpu/gsp_static_info_595.rs | sed -n '99,145p'" in /mnt/6tb/nvdriver
  2238	 succeeded in 0ms:
  2239	   388	#[inline(never)]
  2240	   389	pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
  2241	   390	    host: &mut H,
  2242	   391	    q: &mut GspRpcQueue,
  2243	   392	    mem: &mut (impl QueueMem + ?Sized),
  2244	   393	    elem: &mut [u8; ELEMENT_BUF_BYTES],
  2245	   394	    idle_polls: u32,
  2246	   395	) -> Result<R595InitDone, NvStatus> {
  2247	   396	    let mut done = R595InitDone::default();
  2248	   397	    // `rpcRecvPoll` deadline: `defaultus + defaultus / 2` (6 s with the Linux graphics
  2249	   398	    // default) of wall time; without a host clock every iteration spends one poll.
  2250	   399	    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, idle_polls);
  2251	   400	    loop {
  2252	   401	        match recv_rpc_r595(q, mem, elem)? {
  2253	   402	            Some((rpc, plen)) => {
  2254	   403	                let r = init_done_event(&mut done, rpc, plen, elem);
  2255	   404	                note_boot_event(q, rpc, plen, elem);
  2256	   405	                if let Some(r) = r {
  2257	   406	                    return r;
  2258	   407	                }
  2259	   408	            }
  2260	   409	            None => {
  2261	   410	                if deadline.expired(host) {
  2262	   411	                    break;
  2263	   412	                }
  2264	   413	                host.delay_us(10);
  2265	   414	                continue;
  2266	   415	            }
  2267	   416	        }
  2268	   417	        // An event: it spends budget too, so a GSP that only streams events times out.
  2269	   418	        if deadline.expired(host) {
  2270	   419	            break;
  2271	   420	        }
  2272	   421	    }
  2273	   422	    // Final drain: records already queued at the deadline (e.g. the vCPU was descheduled)
  2274	   423	    // are still processed, at most one queue's worth so new arrivals cannot extend it.
  2275	   424	    for _ in 0..FINAL_DRAIN_RECORDS {
  2276	   425	        match recv_rpc_r595(q, mem, elem)? {
  2277	   426	            Some((rpc, plen)) => {
  2278	   427	                let r = init_done_event(&mut done, rpc, plen, elem);
  2279	   428	                note_boot_event(q, rpc, plen, elem);
  2280	   429	                if let Some(r) = r {
  2281	   430	                    return r;
  2282	   431	                }
  2283	   432	            }
  2284	   433	            None => break,
  2285	   434	        }
  2286	   435	    }
  2287	   436	    Err(NV_ERR_TIMEOUT)
  2288	   437	}
  2289	   438	
  2290	   439	/// Layout of [`GspRpcQueue::rpc_diag`] during the R595 boot wait.
  2291	   440	pub mod diag {
  2292	   441	    /// Unserviced `GSP_LOAD_EXEC_*` requests: `count << 16 | last function & 0xffff`.
  2293	   521	/// Upper bound of the final drain: the status queue holds at most this many messages.
  2294	   522	pub(crate) const FINAL_DRAIN_RECORDS: u32 = 64;
  2295	   523	
  2296	   524	/// One event during the INIT_DONE wait; `Some` ends the wait.
  2297	   525	fn init_done_event(
  2298	   526	    done: &mut R595InitDone,
  2299	   527	    rpc: RpcHeader,
  2300	   528	    plen: usize,
  2301	   529	    elem: &[u8; ELEMENT_BUF_BYTES],
  2302	   530	) -> Option<Result<R595InitDone, NvStatus>> {
  2303	   531	    match rpc.function {
  2304	   532	        event::GSP_INIT_DONE if rpc.sequence == 0 => {
  2305	   533	            if rpc.rpc_result != 0 {
  2306	   534	                return Some(Err(NvStatus(rpc.rpc_result)));
  2307	   535	            }
  2308	   536	            // A real reply carries `rpc_init_done_v17_00`; stock reads it unchecked.
  2309	   537	            if plen < 1 {
  2310	   538	                return Some(Err(NvStatus(0x25))); // NV_ERR_INVALID_DATA
  2311	   539	            }
  2312	   540	            done.is_d3hot = elem[PAYLOAD_OFF] != 0;
  2313	   541	            return Some(Ok(*done));
  2314	   542	        }
  2315	   543	        event::GSP_LOCKDOWN_NOTICE if plen >= 1 => {
  2316	   544	            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
  2317	   569	/// `NV_PFALCON_FALCON_MAILBOX0` of GSP and the LibOS "processor suspended" flag
  2318	   570	/// (`INTERRUPT_PROCESSOR_SUSPENDED_VALUE`, `kernel_gsp_tu102.c`).
  2319	   571	const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
  2320	   572	const PROCESSOR_SUSPENDED: u32 = 0x8000_0000;
  2321	   573	/// GSP `NV_PRISCV_RISCV_CPUCTL` and its `HALTED` bit (4:4, ampere `dev_riscv_pri.h`).
  2322	   574	const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
  2323	   575	const CPUCTL_HALTED: u32 = 1 << 4;
  2324	   576	
  2325	   577	/// A register value that is real data: not all ones (dead bus / surprise removal) and not
  2326	   578	/// a PRI error code (`0xbadXXXXX`, the family stock's checked reads flag).
  2327	   579	pub const fn valid_reg_read(v: u32) -> bool {
  2328	   580	    v != u32::MAX && (v & 0xfff0_0000) != 0xbad0_0000
  2329	   581	}
  2330	   582	
  2331	   583	/// Idle-poll budgets (10 µs each) for [`unload_gsp_rm_r595`].
  2332	   584	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
  2333	   585	pub struct R595UnloadPolls {
  2334	   586	    pub send: u32,
  2335	   587	    pub reply: u32,
  2336	   588	    pub suspend: u32,
  2337	   589	    pub halt: u32,
  2338	   590	}
  2339	   591	
  2340	   592	impl R595UnloadPolls {
  2341	   593	    /// Reply: `_issueRpcAndWait` grants `defaultus + defaultus / 2` (6 s with the Linux
  2342	   594	    /// graphics default); suspend and halt: `GPU_TIMEOUT_DEFAULT` (4 s).
  2343	   595	    pub const SILICON: Self = Self {
  2344	   596	        send: 100_000,
  2345	   597	        reply: 600_000,
  2346	   598	        suspend: 400_000,
  2347	   599	        halt: 400_000,
  2348	   600	    };
  2349	   601	}
  2350	   602	
  2351	   603	/// `kgspUnloadRm` (normal unload) for GSP-RM booted by FSP: `UNLOADING_GUEST_DRIVER`
  2352	   604	/// (`rpc_unloading_guest_driver_v1F_07` = {bInPMTransition 0, bGc6Entering 0, newLevel 0})
  2353	   605	/// sent with `_issueRpcAndWait` (header sequence `sequence`, the RPC counter), wait for
  2354	   606	/// its reply (events in between are dropped), `kgspWaitForProcessorSuspend_TU102`
  2355	   607	/// (`MAILBOX0 & 0x8000_0000`), then `kgspTeardown_GH100` (`kflcnWaitForHaltRiscv_GA102`:
  2356	   608	/// `CPUCTL.HALTED`). Stock logs the RPC failure but still waits; so does this.
  2357	   609	/// `halted` reports whether `HALTED` was observed, independent of the RPC outcome: only
  2358	   610	/// a halted core lets the caller hand its DMA buffers back.
  2359	   611	#[inline(never)]
  2360	   612	#[allow(clippy::too_many_arguments)]
  2361	   613	pub fn unload_gsp_rm_r595<H: SequencerHost>(
  2362	   614	    host: &mut H,
  2363	   615	    q: &mut GspRpcQueue,
  2364	   616	    mem: &mut (impl QueueMem + ?Sized),
  2365	   617	    elem: &mut [u8; ELEMENT_BUF_BYTES],
  2366	   618	    st: &mut R595Rpc,
  2367	   619	    polls: R595UnloadPolls,
  2368	   620	) -> R595Unload {
  2369	   621	    // bInPMTransition, bGc6Entering, pad, newLevel. `_issueRpcAndWait`: refused without a
  2370	   622	    // send once fatal (RESET_REQUIRED), stock result mapping, first matching reply wins.
  2371	   623	    let payload = [0u8; 8];
  2372	   624	    let rpc_status = issue_rpc_and_wait_r595(
  2373	   625	        host,
  2374	   626	        q,
  2375	   627	        mem,
  2376	   628	        elem,
  2377	   629	        st,
  2378	   630	        func::UNLOADING_GUEST_DRIVER,
  2379	   631	        &payload,
  2380	   632	        polls.send,
  2381	   633	        polls.reply,
  2382	   634	    )
  2383	   635	    .map(|_| ());
  2384	   636	    // An all-ones read is a dead bus or PRI error, never a valid flag.
  2385	   637	    let mut suspended = false;
  2386	   638	    for _ in 0..polls.suspend.max(1) {
  2387	   639	        match host.read32(NV_PGSP_FALCON_MAILBOX0) {
  2388	   640	            Ok(v) if valid_reg_read(v) && v & PROCESSOR_SUSPENDED != 0 => {
  2389	   641	                suspended = true;
  2390	   642	                break;
  2391	   643	            }
  2392	   644	            Ok(_) => host.delay_us(10),
  2393	   645	            Err(_) => break,
  2394	   646	        }
  2395	   647	    }
  2396	   648	    let mut halted = false;
  2397	   649	    let mut halt_status = Err(NV_ERR_TIMEOUT);
  2398	   650	    for _ in 0..polls.halt.max(1) {
  2399	   651	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
  2400	   652	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
  2401	   653	                halted = true;
  2402	   654	                halt_status = Ok(());
  2403	   655	                break;
  2404	   656	            }
  2405	   657	            Ok(_) => host.delay_us(10),
  2406	   658	            Err(e) => {
  2407	   659	                halt_status = Err(e);
  2408	   660	                break;
  2409	   661	            }
  2410	   662	        }
  2411	   663	    }
  2412	   664	    R595Unload {
  2413	   665	        // kgspUnloadRm returns the RPC status first, then the teardown status; the
  2414	   666	        // suspend wait's result is not part of it.
  2415	   667	        status: rpc_status.and(halt_status),
  2416	   668	        halted,
  2417	   669	        suspended,
  2418	   670	    }
  2419	   671	}
  2420	   672	
  2421	   673	/// Outcome of [`unload_gsp_rm_r595`].
  2422	   674	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
  2423	   675	pub struct R595Unload {
  2424	   676	    pub status: Result<(), NvStatus>,
  2425	   677	    /// A valid `CPUCTL.HALTED` read was observed: the core no longer runs and DMA may be
  2426	   678	    /// released.
  2427	   679	    pub halted: bool,
  2428	   680	    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
  2429	   681	    pub suspended: bool,
  2430	   682	}
  2431	   683	
  2432	   684	/// `NV_ERR_GENERIC`, `NV_ERR_RESET_REQUIRED`.
  2433	   685	pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xffff);
  2434	   686	pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
  2435	   687	/// `NV_VGPU_MSG_RESULT_RPC_API_CONTROL_NOT_SUPPORTED` and the VMIOP result range base
  2436	   688	/// (`DRF_BASE(NV_VGPU_MSG_RESULT__VMIOP)`).
  2437	   689	const RPC_API_CONTROL_NOT_SUPPORTED: u32 = 0xff10_0009;
  2438	   690	const VMIOP_RESULT_BASE: u32 = 0xff00_0000;
  2439	   691	
  2440	   692	/// `_issueRpcAndWait`'s reply mapping: success, the API-control "not supported" result
  2441	   693	/// as-is, NV status codes below the VMIOP range as-is, every VMIOP result as generic.
  2442	   694	pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
  2443	   695	    if r == 0 {
  2444	   696	        Ok(())
  2445	   697	    } else if r == RPC_API_CONTROL_NOT_SUPPORTED || r < VMIOP_RESULT_BASE {
  2446	   698	        Err(NvStatus(r))
  2447	   699	    } else {
  2448	   700	        Err(NV_ERR_GENERIC)
  2449	   701	    }
  2450	   702	}
  2451	   703	
  2452	   704	/// `_issueRpcAndWait`'s send mapping: an exhausted `BUSY_RETRY` becomes generic.
  2453	   827	        remaining -= plen;
  2454	   828	        last_result = result;
  2455	   829	        left -= 1;
  2456	   830	        seq = seq.wrapping_add(1);
  2457	   831	    }
  2458	   832	    if last_result != 0 {
  2459	   833	        return Err(if last_result < VMIOP_RESULT_BASE {
  2460	   834	            NvStatus(last_result)
  2461	   835	        } else {
  2462	   836	            NV_ERR_GENERIC
  2463	   837	        });
  2464	   838	    }
  2465	   839	    Ok(got)
  2466	   840	}
  2467	   841	
  2468	   842	/// `rpcRecvPoll(function, sequence)`: the shared wait of the synchronous RPCs (fatal events
  2469	   843	/// end it, bounded final drain, stock result mapping). The payload is left in `elem`.
  2470	   844	#[allow(clippy::too_many_arguments)]
  2471	   845	fn wait_reply_r595<H: SequencerHost>(
  2472	   846	    host: &mut H,
  2473	   847	    q: &mut GspRpcQueue,
  2474	   848	    mem: &mut (impl QueueMem + ?Sized),
  2475	   849	    elem: &mut [u8; ELEMENT_BUF_BYTES],
  2476	   850	    st: &mut R595Rpc,
  2477	   851	    function: u32,
  2478	   852	    seq: u32,
  2479	   853	    reply_polls: u32,
  2480	   854	) -> Result<usize, NvStatus> {
  2481	   855	    let (plen, result) = wait_reply_raw_r595(host, q, mem, elem, st, function, seq, reply_polls)?;
  2482	   856	    map_rpc_result(result)?;
  2483	   857	    Ok(plen)
  2484	   858	}
  2485	   859	
  2486	   860	/// `rpcRecvPoll(function, sequence)` without evaluating the reply's `rpc_result`:
  2487	   861	/// returns the payload length and the raw result.
  2488	   862	#[allow(clippy::too_many_arguments)]
  2489	   863	fn wait_reply_raw_r595<H: SequencerHost>(
  2490	   864	    host: &mut H,
  2491	   865	    q: &mut GspRpcQueue,
  2492	   866	    mem: &mut (impl QueueMem + ?Sized),
  2493	   867	    elem: &mut [u8; ELEMENT_BUF_BYTES],
  2494	   868	    st: &mut R595Rpc,
  2495	   869	    function: u32,
  2496	   870	    seq: u32,
  2497	   871	    reply_polls: u32,
  2498	   872	) -> Result<(usize, u32), NvStatus> {
  2499	   873	    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, reply_polls);
  2500	   874	    let mut drain = 0u32;
  2501	   875	    let mut expired = false;
  2502	   876	    loop {
  2503	   877	        match recv_rpc_r595(q, mem, elem)? {
  2504	   878	            Some((rpc, plen)) => {
  2505	   879	                if rpc.function == function && rpc.sequence == seq {
  2506	   880	                    return Ok((plen, rpc.rpc_result));
  2507	   881	                }
  2508	   882	                if is_fatal_event(rpc.function) {
  2509	   883	                    st.fatal = true;
  2510	   884	                    return Err(NV_ERR_RESET_REQUIRED);
  2511	   885	                }
  2512	   886	                if expired {
  2513	   887	                    drain += 1;
  2514	   888	                    if drain >= FINAL_DRAIN_RECORDS {
  2515	   889	                        break;
  2516	   890	                    }
  2517	   891	                } else {
  2518	   892	                    expired = deadline.expired(host);
  2519	   893	                }
  2520	   894	            }
  2521	   895	            None => {
  2522	   896	                if expired {
  2523	   897	                    break;
  2524	   898	                }
  2525	   899	                if deadline.expired(host) {
  2526	   900	                    expired = true;
  2527	   901	                    continue;
  2528	   902	                }
  2529	   903	                host.delay_us(10);
  2530	   904	            }
  2531	   905	        }
  2532	   906	    }
  2533	   907	    Err(NV_ERR_TIMEOUT)
  2534	   908	}
  2535	   909	
  2536	  1019	        mem,
  2537	  1020	        elem,
  2538	  1021	        func::SET_REGISTRY,
  2539	  1022	        init_rpcs.registry,
  2540	  1023	        &mut rpc_sequence,
  2541	  1024	        polls.send,
  2542	  1025	    )?;
  2543	  1026	    *step = R595Step::ConfirmRunning;
  2544	  1027	    bootstrap.confirm_running(host)?;
  2545	  1028	    *step = R595Step::LinkStatusQueue;
  2546	  1029	    link_status_queue_r595(host, q, mem, layout, polls.link)?;
  2547	  1030	    *step = R595Step::WaitInitDone;
  2548	  1031	    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
  2549	  1032	    done.next_rpc_sequence = rpc_sequence;
  2550	  1033	    *step = R595Step::Done;
  2551	  1034	    Ok(done)
  2552	  1035	}
  2553	  1036	
  2554	  1037	/// Words of [`r595_failure_snapshot`].
  2555	    53	/// whose reply carries a different version at least the minimum supported one is retried
  2556	    54	/// once with that version (a second counted RPC), as stock does; otherwise it is the error.
  2557	    55	#[allow(clippy::too_many_arguments)]
  2558	    56	pub fn set_guest_system_info_r595<H: SequencerHost>(
  2559	    57	    host: &mut H,
  2560	    58	    q: &mut GspRpcQueue,
  2561	    59	    mem: &mut (impl QueueMem + ?Sized),
  2562	    60	    elem: &mut [u8; ELEMENT_BUF_BYTES],
  2563	    61	    st: &mut R595Rpc,
  2564	    62	    scratch: &mut [u8; SET_GUEST_SYSTEM_INFO_595_BYTES],
  2565	    63	    send_polls: u32,
  2566	    64	    reply_polls: u32,
  2567	    65	) -> Result<(u32, u32), NvStatus> {
  2568	    66	    encode_guest_system_info(VGX_MAJOR, VGX_MINOR, scratch).ok_or(NvStatus::INVALID_ARGUMENT)?;
  2569	    67	    let reply = |elem: &[u8; ELEMENT_BUF_BYTES]| {
  2570	    68	        let at = |o: usize| u32::from_le_bytes([elem[o], elem[o + 1], elem[o + 2], elem[o + 3]]);
  2571	    69	        // rpc_result_private is header word 5 (RPC header at the element's RPC offset).
  2572	    70	        (
  2573	    71	            at(PAYLOAD_OFF_PUB),
  2574	    72	            at(PAYLOAD_OFF_PUB + 4),
  2575	    73	            at(PAYLOAD_OFF_PUB - 0x20 + 20),
  2576	    74	        )
  2577	    75	    };
  2578	    76	    issue_rpc_and_wait_r595(
  2579	    77	        host,
  2580	    78	        q,
  2581	    79	        mem,
  2582	    80	        elem,
  2583	    81	        st,
  2584	    82	        func::SET_GUEST_SYSTEM_INFO,
  2585	    83	        &scratch[..],
  2586	    84	        send_polls,
  2587	    85	        reply_polls,
  2588	    86	    )?;
  2589	    87	    let (mut major, mut minor, private) = reply(elem);
  2590	    88	    if private != 0 {
  2591	    89	        if (major, minor) != (VGX_MAJOR, VGX_MINOR)
  2592	    90	            && rpc_version(major, minor) >= rpc_version(MIN_MAJOR, MIN_MINOR)
  2593	    91	        {
  2594	    92	            // Retry with the version the host asked for.
  2595	    93	            encode_guest_system_info(major, minor, scratch).ok_or(NvStatus::INVALID_ARGUMENT)?;
  2596	    94	            issue_rpc_and_wait_r595(
  2597	    95	                host,
  2598	    96	                q,
  2599	    97	                mem,
  2600	    98	                elem,
  2601	    99	                st,
  2602	   100	                func::SET_GUEST_SYSTEM_INFO,
  2603	   101	                &scratch[..],
  2604	   102	                send_polls,
  2605	   103	                reply_polls,
  2606	   104	            )?;
  2607	   105	            let r = reply(elem);
  2608	   106	            (major, minor) = (r.0, r.1);
  2609	   107	        } else {
  2610	   108	            return Err(NvStatus(private));
  2611	   109	        }
  2612	   110	    }
  2613	   111	    Ok((major, minor))
  2614	   112	}
  2615	    99	/// sequence): a zeroed 0x638-byte request; the reply is decoded in place into `out`.
  2616	   100	#[allow(clippy::too_many_arguments)]
  2617	   101	pub fn get_gsp_static_info_r595<H: SequencerHost>(
  2618	   102	    host: &mut H,
  2619	   103	    q: &mut GspRpcQueue,
  2620	   104	    mem: &mut (impl QueueMem + ?Sized),
  2621	   105	    elem: &mut [u8; ELEMENT_BUF_BYTES],
  2622	   106	    st: &mut R595Rpc,
  2623	   107	    send_polls: u32,
  2624	   108	    reply_polls: u32,
  2625	   109	    out: &mut GspStaticInfo595,
  2626	   110	) -> Result<(), NvStatus> {
  2627	   111	    // The zeroed request comes from static storage: kernel stack frames stay small.
  2628	   112	    let plen = issue_rpc_and_wait_r595(
  2629	   113	        host,
  2630	   114	        q,
  2631	   115	        mem,
  2632	   116	        elem,
  2633	   117	        st,
  2634	   118	        func::GET_GSP_STATIC_INFO,
  2635	   119	        &ZERO_REQUEST,
  2636	   120	        send_polls,
  2637	   121	        reply_polls,
  2638	   122	    )?;
  2639	   123	    if plen < GSP_STATIC_CONFIG_INFO_595_BYTES || !out.decode_into(&elem[PAYLOAD_OFF_PUB..]) {
  2640	   124	        return Err(NvStatus(0x25)); // NV_ERR_INVALID_DATA
  2641	   125	    }
  2642	   126	    Ok(())
  2643	   127	}
  2644	   128	
  2645	   129	// Tests: `gsp_boot_r595::tests` (simulated GSP-RM).
  2646	
  2647	exec
  2648	/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '424,461p'
  2649	grep -RInE 'int nv_rs_bus_master_off|void nv_rs_bringup_note|fn nv_rs_bus_master_off' kernel-open src/nvidia/kernel | head -35
  2650	ls
  2651	git log -6 --oneline -- src/nvidia/kernel/gsp_bringup.rs
  2652	nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '30,76p'
  2653	nl -ba reports/blackwell-gb202-r595-attempt-1-serial.log | sed -n '438,458p'" in /mnt/6tb/nvdriver
  2654	 succeeded in 0ms:
  2655	   424	const FLUSH_SYSMEM_ADDR_HI_MASK: u32 = 0x000f_ffff;
  2656	   425	
  2657	   426	/// The FB hub sysmem-flush pair (LO, HI) as the GPU holds it now.
  2658	   427	pub fn gb20x_read_sysmem_flush(h: &mut impl SequencerHost) -> Result<(u32, u32), NvStatus> {
  2659	   428	    Ok((
  2660	   429	        h.read32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO)?,
  2661	   430	        h.read32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI)?,
  2662	   431	    ))
  2663	   432	}
  2664	   433	
  2665	   434	/// The (LO, HI) pair `kmemsysProgramSysmemFlushBuffer_GB10B` writes for `pa`, or an error
  2666	   435	/// for an address it cannot hold (0, not 256-byte aligned, wider than 52 bits).
  2667	   436	pub fn gb20x_sysmem_flush_words(pa: u64) -> Result<(u32, u32), NvStatus> {
  2668	   437	    if pa == 0 || pa & 0xff != 0 || (pa >> 32) as u32 & !FLUSH_SYSMEM_ADDR_HI_MASK != 0 {
  2669	   438	        return Err(INVALID_STATE);
  2670	   439	    }
  2671	   440	    Ok((pa as u32, (pa >> 32) as u32))
  2672	   441	}
  2673	   442	
  2674	   443	/// `kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`: kernel
  2675	   444	/// RM (a GSP client) points the FB hub's sysmem flush at a page of its own in
  2676	   445	/// `kmemsysConstructEngine`, long before GSP boots. GSP-RM only asserts it
  2677	   446	/// (`kmemsysStatePreLoad` → `kmemsysAssertSysmemFlushBufferValid_GB10B`: both registers
  2678	   447	/// zero → `NV_ERR_INVALID_STATE`, reported in `GSP_INIT_DONE`).
  2679	   448	///
  2680	   449	/// Writes `pair` HI then LO (stock order) and returns the one readback sample, which the
  2681	   450	/// caller both logs and compares with `pair` (a write or read error is an error). The
  2682	   451	/// caller must treat the registers as possibly modified from before the first write,
  2683	   452	/// whatever this returns.
  2684	   453	pub fn gb20x_write_sysmem_flush(
  2685	   454	    h: &mut impl SequencerHost,
  2686	   455	    pair: (u32, u32),
  2687	   456	) -> Result<(u32, u32), NvStatus> {
  2688	   457	    h.write32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI, pair.1)?;
  2689	   458	    h.write32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, pair.0)?;
  2690	   459	    gb20x_read_sysmem_flush(h)
  2691	   460	}
  2692	   461	
  2693	kernel-open/nvidia/gpu_owner.c:392:void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)
  2694	kernel-open/nvidia/gpu_bridge.h:19:void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value);
  2695	src/nvidia/kernel/gsp_bringup.rs:2381:unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
  2696	AGENTS.md
  2697	ATTEMPT2_RESULT.md
  2698	ATTEMPT3_APPROVED.md
  2699	ATTEMPT4_APPROVED.md
  2700	CLAUDE.md
  2701	Cargo.lock
  2702	Cargo.toml
  2703	HANDOFF.md
  2704	LICENSE
  2705	Makefile
  2706	NOTICE.txt
  2707	ORACLE_RUN_APPROVED.md
  2708	README.md
  2709	README.txt
  2710	abi
  2711	analysis
  2712	contrib
  2713	dkms.conf
  2714	docs
  2715	install.sh
  2716	kernel-open
  2717	licenses
  2718	reports
  2719	run-attempt.sh
  2720	run-oracle.sh
  2721	rust-toolchain.toml
  2722	src
  2723	target
  2724	tests
  2725	tools
  2726	utils.mk
  2727	version.mk
  2728	faf69d5 gsp: honor gsp_abi in boot/recovery RPCs, fix 6.12+ guest header, clarify driver_version
  2729	0986771 Merge pull request #30 from kubuntugamer/gsp-radix3-run-list
  2730	41ff4ff gsp: load 620.73.04 firmware as well as 620.70.06, and check `.fwversion` per ABI
  2731	4095aeb gsp: gate buffer release on the family reset and never re-boot a live session
  2732	f8b9de7 gsp: fail closed without a bundled bootloader image
  2733	8151c66 gsp: back the radix3 data pages with a non-contiguous run list
  2734	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
  2735	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
  2736	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  2737	    33	cp "$KO" "$FS/nvidia_rs.ko"
  2738	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  2739	    35	cat > "$FS/init" <<INIT
  2740	    36	#!/bin/busybox sh
  2741	    37	/bin/busybox --install -s /bin
  2742	    38	mount -t proc proc /proc
  2743	    39	mount -t sysfs sysfs /sys
  2744	    40	mount -t devtmpfs devtmpfs /dev
  2745	    41	echo GB202_R595_ATTEMPT_START level=$LEVEL
  2746	    42	verdict=FAIL
  2747	    43	bdf=""
  2748	    44	for d in /sys/bus/pci/devices/*; do
  2749	    45	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  2750	    46	done
  2751	    47	if [ -z "\$bdf" ]; then
  2752	    48	    echo GB202_R595_NO_GPU
  2753	    49	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  2754	    50	    node=/dev/nvidia-rs-\$bdf
  2755	    51	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  2756	    52	    if [ -c \$node ]; then
  2757	    53	        # The single first-open; its result is reported, never retried.
  2758	    54	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  2759	    55	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  2760	    56	        echo GB202_R595_CONFIG_BEGIN
  2761	    57	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  2762	    58	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  2763	    59	        echo GB202_R595_CONFIG_END
  2764	    60	        dmesg | grep "bringup note 4753" || true
  2765	    61	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  2766	    62	        # Literal match (-F): the BDF's dots are not wildcards.
  2767	    63	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  2768	    64	            verdict=PASS
  2769	    65	        fi
  2770	    66	    else
  2771	    67	        echo GB202_R595_NO_NODE
  2772	    68	        dmesg | grep "bringup note 4753" || true
  2773	    69	    fi
  2774	    70	else
  2775	    71	    echo GB202_R595_INSMOD_FAIL
  2776	    72	fi
  2777	    73	echo GB202_R595_ATTEMPT_\$verdict
  2778	    74	sync
  2779	    75	poweroff -f
  2780	    76	INIT
  2781	   438	GB202_R595_ATTEMPT_START level=1
  2782	   439	[    0.415322] nvidia_rs: loading out-of-tree module taints kernel.
  2783	   440	[    0.415331] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
  2784	   441	[    0.417854] ACPI: \_SB_.GSIH: Enabled at IRQ 23
  2785	   442	[    0.417942] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
  2786	   443	[    0.417967] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
  2787	   444	[    0.418785] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  2788	   445	[    0.418788] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  2789	   446	[    0.463207] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  2790	   447	[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  2791	   448	sh: can't open /[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  2792	   449	dev/nvidia-rs-0000:00:03.0: Input/output error
  2793	   450	GB202_R595_OPEN_RC=1
  2794	   451	[    0.418785] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  2795	   452	[    0.418788] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  2796	   453	[    0.463207] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  2797	   454	[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  2798	   455	[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  2799	   456	GB202_R595_ATTEMPT_FAIL
  2800	   457	[    4.451633] ACPI: PM: Preparing to enter system sleep state S5
  2801	   458	[    4.451961] reboot: Power down
  2802	
  2803	exec
  2804	/bin/bash -lc "find . -iname '*mem*sys*' | head -30
  2805	grep -RIn 'nv_rs_pci_bus_master(' kernel-open/nvidia | head -30
  2806	grep -nE 'r595_flush|r595_notify' src/nvidia/kernel/gsp_bringup.rs | head -35
  2807	grep -n '47530004' tools/blackwell/decode_r595_notes.py" in /mnt/6tb/nvdriver
  2808	 exited 1 in 0ms:
  2809	./target/ext/ogkm-oracle/src/nvidia/generated/g_kern_mem_sys_nvoc.h
  2810	./target/ext/ogkm-oracle/src/nvidia/generated/g_kern_mem_sys_nvoc.c
  2811	./target/ext/ogkm-oracle/src/nvidia/inc/kernel/gpu/mem_sys
  2812	./target/ext/ogkm-oracle/src/nvidia/inc/kernel/gpu/mem_sys/kern_mem_sys.h
  2813	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys.o
  2814	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys.d
  2815	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ctrl.d.to_be_processed
  2816	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_tu102.d.to_be_processed
  2817	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gp102.d.to_be_processed
  2818	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gm200.o
  2819	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gm200.d
  2820	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gb10b.d
  2821	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gb10b.o
  2822	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gb10b.d.to_be_processed
  2823	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_t194.d.to_be_processed
  2824	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_t194.o
  2825	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_tu102.o
  2826	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gh100.d.to_be_processed
  2827	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ctrl.o
  2828	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_t194.d
  2829	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ga102.d.to_be_processed
  2830	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/g_kern_mem_sys_nvoc.o
  2831	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gm107.o
  2832	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_tu102.d
  2833	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ctrl.d
  2834	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/g_kern_mem_sys_nvoc.d.to_be_processed
  2835	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ga100.d
  2836	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ga100.o
  2837	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ga102.o
  2838	./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ga102.d
  2839	find: ‘standard output’: Broken pipe
  2840	find: write error
  2841	kernel-open/nvidia/pci_adapter.c:277:int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)
  2842	kernel-open/nvidia/pci_adapter.h:27:int nv_rs_pci_bus_master(struct nv_rs_pci *pci, bool enable);
  2843	266:    r595_flush: Option<DmaBuffer>,
  2844	277:    r595_notify: Option<DmaBuffer>,
  2845	345:        addr_of_mut!((*ws).r595_flush).write(None);
  2846	351:        addr_of_mut!((*ws).r595_notify).write(None);
  2847	2188:    ok &= release_slot(&mut ws.r595_flush, dma);
  2848	2192:    ok &= release_slot(&mut ws.r595_notify, dma);
  2849	2269:    ws.r595_flush = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2850	2396:    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2851	2397:    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
  2852	2819:            let flush_pa = st.r595_flush.as_ref().ok_or(-12)?.mapping.address;
  2853	
  2854	exec
  2855	/bin/bash -lc "python3 -B - <<'PY'
  2856	from pathlib import Path
  2857	import contextlib, io, runpy, re
  2858	from unittest.mock import Mock
  2859	score = runpy.run_path('tools/blackwell/vfio_gb202_plan.py')['score']
  2860	decode = runpy.run_path('tools/blackwell/decode_r595_notes.py')['main']
  2861	rc=Path('target/vm-gb202/qemu.rc')
  2862	for i in range(1,5):
  2863	 p=Path(f'reports/blackwell-gb202-r595-attempt-{i}-serial.log')
  2864	 with contextlib.redirect_stdout(io.StringIO()): s=score(p,rc)
  2865	 print(i,s)
  2866	 if i==4:
  2867	  decode(str(p))
  2868	  b=p.read_text()
  2869	  notes=re.findall(r'\\[ *[0-9.]+\\] nvidia_rs \\S+: bringup note 4753[0-9a-f]{4} [0-9a-f]{8}',b)
  2870	  print(len(notes),notes[:16]==notes[16:],b.count('Linux version '),b.count('GB202_R595_ATTEMPT_START'))
  2871	  for name,ext in [('second open','other[    5.10] printk\\nGB202_R595_OPEN_RC=1\\n'),('FAIL','other[    5.10] printk\\nGB202_R595_ATTEMPT_FAIL\\n'),('second boot','GB202_R595_ATTEMPT_START level=1\\n')]:
  2872	   tmp=Mock(); tmp.is_file.return_value=True;tmp.read_text.return_value=b+ext
  2873	   with contextlib.redirect_stdout(io.StringIO()): res=score(tmp,rc)
  2874	   print(name, res)
  2875	PY
  2876	ls -l --full-time target/vm-gb202/{qemu.rc,module.sha256} reports/blackwell-gb202-r595-attempt-{4-serial,serial}.log
  2877	ls -d /tmp/*595* /usr/src/*595* 2>/dev/null" in /mnt/6tb/nvdriver
  2878	 exited 2 in 0ms:
  2879	1 1
  2880	2 1
  2881	3 1
  2882	4 0
  2883	stages: [1, 2, 3]
  2884	unload result / teardown verdict notes (0x47530005): 0x00000000
  2885	fw family: 0x00000009
  2886	fw size/err: 0x0457f7f0
  2887	guest-info version (major<<8|minor): 0x00002d03
  2888	static info: FB MiB: 0x00017e5f
  2889	static info: hInternalClient: 0xc2000006
  2890	unload state (b0 halted, b1 suspended): 0x00000003
  2891	boot exit (0x47530007): success
  2892	FB hub sysmem flush: at admission LO 0x00000000 HI 0x00000000 (must be 0/0); programmed readback LO 0x01148000 HI 0x00000000
  2893	32 True 1 1
  2894	second open 0
  2895	FAIL 0
  2896	second boot 0
  2897	-rw-rw-r-- 1 darask darask 34884 2026-12-04 14:01:12.326446657 +0900 reports/blackwell-gb202-r595-attempt-4-serial.log
  2898	-rw-rw-r-- 1 darask darask 34884 2026-12-04 14:00:25.068210566 +0900 reports/blackwell-gb202-r595-attempt-serial.log
  2899	-rw-rw-r-- 1 darask darask    65 2026-12-04 13:49:27.191274771 +0900 target/vm-gb202/module.sha256
  2900	-rw-rw-r-- 1 darask darask     2 2026-12-04 14:00:25.812975268 +0900 target/vm-gb202/qemu.rc
  2901	/usr/src/nvidia-595.99.02
  2902	
  2903	exec
  2904	/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '648,710p;732,766p'
  2905	nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2356,2405p;3220,3299p'
  2906	nl -ba ATTEMPT4_APPROVED.md | head -80
  2907	nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '385,408p'
  2908	find /tmp /home/darask /usr/src /mnt/6tb/nvdriver -name 'kern_mem_sys_gb10b.c' -o -name 'kern_mem_sys.c' 2>/dev/null | head -40" in /mnt/6tb/nvdriver
  2909	codex
  2910	The capture has one boot and 16 live driver notes. The later 16 match them exactly, including timestamps. I also reproduced false PASS results with in-memory inputs that add a FAIL marker or a second open, so I’m judging this capture separately from the scorer.
  2911	exec
  2912	/bin/bash -lc "find target/ext/ogkm-oracle/src/nvidia/src -name 'kern_mem_sys_gb10b.c' -o -name 'kern_mem_sys.c' -o -name 'kern_mem_sys_ga100.c'
  2913	grep -RInE 'kmemsys(Destroy|Free|Deinit|Assert|Program|Init)FlushSysmemBuffer|kmemsysAssertSysmemFlushBufferValid' target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys | head -75
  2914	nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '270,316p'
  2915	grep -nE 'flush|GSP.*halt|DMA.*idle' target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/arch/gh100/kernel_gsp_gh100.c | head -45
  2916	nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2252,2282p;2377,2391p'
  2917	grep -RInE 'enum GspFirmwareChipFamily|Gb20[xX] = 9' src/nvidia/src | head" in /mnt/6tb/nvdriver
  2918	 succeeded in 0ms:
  2919	target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/ampere/kern_mem_sys_ga100.c
  2920	target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c
  2921	target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c
  2922	target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/hopper/kern_mem_sys_gh100.c:417:kmemsysAssertSysmemFlushBufferValid_GH100
  2923	target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/ampere/kern_mem_sys_ga100.c:81:kmemsysInitFlushSysmemBuffer_GA100
  2924	target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/ampere/kern_mem_sys_ga100.c:142:kmemsysAssertSysmemFlushBufferValid_GA100
  2925	target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb100.c:102:kmemsysAssertSysmemFlushBufferValid_GB100
  2926	target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c:75:kmemsysAssertSysmemFlushBufferValid_GB10B
  2927	target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/maxwell/kern_mem_sys_gm107.c:213:kmemsysInitFlushSysmemBuffer_GM107
  2928	target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/maxwell/kern_mem_sys_gm107.c:415:kmemsysAssertSysmemFlushBufferValid_GM107
  2929	target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c:92:        NV_ASSERT_OK_OR_RETURN(kmemsysInitFlushSysmemBuffer_HAL(pGpu, pKernelMemorySystem));
  2930	target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c:250:    NV_ASSERT_OK_OR_RETURN(kmemsysAssertSysmemFlushBufferValid_HAL(pGpu, pKernelMemorySystem));
  2931	target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c:878:    return kmemsysInitFlushSysmemBuffer_HAL(pGpu, pKernelMemorySystem);
  2932	   270	void nv_rs_pci_dma_release(struct nv_rs_pci *p)
  2933	   271	{
  2934	   272	    if (!p) return;
  2935	   273	    mutex_lock(&p->access);
  2936	   274	    if (!WARN_ON_ONCE(!p->dma_users)) p->dma_users--;
  2937	   275	    mutex_unlock(&p->access);
  2938	   276	}
  2939	   277	int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)
  2940	   278	{
  2941	   279	    int error = 0;
  2942	   280	    if (!p) return -EINVAL;
  2943	   281	    mutex_lock(&p->access);
  2944	   282	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
  2945	   283	    else {
  2946	   284	        u16 cmd = 0;
  2947	   285	        if (enable) pci_set_master(p->pdev);
  2948	   286	        else pci_clear_master(p->pdev);
  2949	   287	        /* Read the command register back: success means the device now reports the
  2950	   288	         * requested Bus Master Enable state (a dead device reads all ones). */
  2951	   289	        if (pci_read_config_word(p->pdev, PCI_COMMAND, &cmd) || cmd == 0xffff ||
  2952	   290	            !!(cmd & PCI_COMMAND_MASTER) != !!enable)
  2953	   291	            error = -EIO;
  2954	   292	    }
  2955	   293	    mutex_unlock(&p->access);
  2956	   294	    return error;
  2957	   295	}
  2958	   296	int nv_rs_pci_function_present(struct nv_rs_pci *p, u32 domain, u32 bus,
  2959	   297	                               u32 slot, u32 function, bool *present)
  2960	   298	{
  2961	   299	    struct pci_dev *target;
  2962	   300	    int error = 0;
  2963	   301	    if (!present) return -EINVAL;
  2964	   302	    *present = false;
  2965	   303	    /* Linux takes a signed int domain, an 8-bit bus and PCI_DEVFN(slot,fn).
  2966	   304	     * Validate before casts/macros: malformed addresses must never alias a BDF. */
  2967	   305	    if (!p || domain > INT_MAX || bus > 255 || slot > 31 || function > 7)
  2968	   306	        return -EINVAL;
  2969	   307	    mutex_lock(&p->access);
  2970	   308	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
  2971	   309	    else {
  2972	   310	        target = pci_get_domain_bus_and_slot((int)domain, bus,
  2973	   311	                                             PCI_DEVFN(slot, function));
  2974	   312	        if (target) {
  2975	   313	            *present = !pci_dev_is_disconnected(target);
  2976	   314	            pci_dev_put(target);
  2977	   315	        }
  2978	   316	    }
  2979	grep: target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/arch/gh100/kernel_gsp_gh100.c: No such file or directory
  2980	  2252	    for (i, r) in log_regions(v).enumerate() {
  2981	  2253	        // Owned by the workspace before anything can fail, so `release_r595` finds it.
  2982	  2254	        ws.r595_logs[i] = Some(DmaBuffer::allocate(dma, r.size)?);
  2983	  2255	        let Some(b) = ws.r595_logs[i].as_ref() else {
  2984	  2256	            return Err(-12);
  2985	  2257	        };
  2986	  2258	        // `_setupLogBufferBaremetal`: word 1 holds the buffer's own bus address.
  2987	  2259	        let mut head = [0u8; 16];
  2988	  2260	        head[8..16].copy_from_slice(&b.mapping.address.to_le_bytes());
  2989	  2261	        unsafe { dma.write_backing(&b.backing, 0, &head) }.map_err(|e| e.0)?;
  2990	  2262	        ws.r595_addrs.logs[i] = b.mapping.address;
  2991	  2263	    }
  2992	  2264	    // `kgspAllocRmStateMonitorBuffer`: one 4 KiB page, described in RMARGS. Stock only
  2993	  2265	    // logs an allocation failure and boots with (0, 0) in RMARGS; so does this.
  2994	  2266	    ws.r595_state_monitor = DmaBuffer::allocate(dma, 0x1000).ok();
  2995	  2267	    // `kmemsysInitFlushSysmemBuffer_GA100`: one page, RM_PAGE_SIZE, uncached sysmem; unlike
  2996	  2268	    // the state monitor, stock fails the attach without it, and so does this.
  2997	  2269	    ws.r595_flush = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2998	  2270	    ws.r595_addrs.state_monitor = ws
  2999	  2271	        .r595_state_monitor
  3000	  2272	        .as_ref()
  3001	  2273	        .map_or(0, |b| b.mapping.address);
  3002	  2274	    let (Some(libos), Some(rmargs)) = (ws.r595_libos.as_ref(), ws.r595_rmargs.as_ref()) else {
  3003	  2275	        return Err(-12);
  3004	  2276	    };
  3005	  2277	    let queue = ws.r595_queue.as_ref();
  3006	  2278	    let page0 = match queue {
  3007	  2279	        Some(q) => q.mapping.address,
  3008	  2280	        None => ws.r595_queue_pages[0].as_ref().ok_or(-12)?.mapping.address,
  3009	  2281	    };
  3010	  2282	    ws.r595_addrs.queue_block = page0;
  3011	  2377	    fn nv_rs_pci_bus_master(pci: *mut core::ffi::c_void, enabled: bool) -> i32;
  3012	  2378	}
  3013	  2379	
  3014	  2380	/// Containment only: stops new requests from the function.
  3015	  2381	unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
  3016	  2382	    unsafe { nv_rs_pci_bus_master(pci, false) }
  3017	  2383	}
  3018	  2384	
  3019	  2385	/// Builds the two init-RPC payloads into the workspace: `GspSystemInfo` from the PCI
  3020	  2386	/// function (`_kgspPrepareSystemInfo`) and the stock registry table
  3021	  2387	/// (`_kgspPrepareRegistry`, `nv-reg.h` defaults).
  3022	  2388	#[inline(never)]
  3023	  2389	fn prepare_r595_payloads(
  3024	  2390	    ws: &mut GspWorkspace,
  3025	  2391	    dma: &mut LinuxDma,
  3026	src/nvidia/src/gpu/gsp_boot.rs:1180:pub enum GspFirmwareChipFamily {
  3027	src/nvidia/src/gpu/gsp_boot.rs:1189:    Gb20x = 9,
  3028	
  3029	exec
  3030	/bin/bash -lc "ls -1 target/ext
  3031	nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | head -17
  3032	python3 -B - <<'PY'
  3033	from pathlib import Path
  3034	import gzip, hashlib
  3035	p=Path(\"target/vm-gb202/initramfs.cpio.gz\")
  3036	with gzip.open(p,'rb') as f:
  3037	 while True:
  3038	  header=f.read(110)
  3039	  l=int(header[94:102],16)
  3040	  size=int(header[54:62],16)
  3041	  n=f.read(l).rstrip(b'\\0').decode()
  3042	  f.read(-(110+l)%4)
  3043	  if n=='TRAILER"'!!!'"':break
  3044	  data=f.read(size)
  3045	  if n in ['init','nvidia_rs.ko','lib/firmware/nvidia/595.99.02/gsp_ga10x.bin']:
  3046	   print(n,len(data),hashlib.sha256(data).hexdigest(), data==(p.parent/'root'/n).read_bytes())
  3047	  f.read(-size%4)
  3048	PY" in /mnt/6tb/nvdriver
  3049	 succeeded in 106ms:
  3050	ogkm-oracle
  3051	ogkm-oracle-build.log
  3052	open-gpu-doc
  3053	     1	[    0.000000] Linux version 7.0.0-44-generic (buildd@lcy02-amd64-068) (x86_64-linux-gnu-gcc (Ubuntu 15.2.0-16ubuntu1) 15.2.0, GNU ld (GNU Binutils for Ubuntu) 2.46) #44-Ubuntu SMP PREEMPT_DYNAMIC Fri Nov  6 02:38:04 UTC 2026 (Ubuntu 7.0.0-44.44-generic 7.0.14)
  3054	     2	[    0.000000] Command line: console=ttyS0 panic=-1
  3055	     3	[    0.000000] KERNEL supported cpus:
  3056	     4	[    0.000000]   Intel GenuineIntel
  3057	     5	[    0.000000]   AMD AuthenticAMD
  3058	     6	[    0.000000]   Hygon HygonGenuine
  3059	     7	[    0.000000]   Centaur CentaurHauls
  3060	     8	[    0.000000]   zhaoxin   Shanghai  
  3061	     9	[    0.000000] BIOS-provided physical RAM map:
  3062	    10	[    0.000000] BIOS-e820: [mem 0x0000000000000000-0x000000000009fbff]  System RAM
  3063	    11	[    0.000000] BIOS-e820: [mem 0x000000000009fc00-0x000000000009ffff]  device reserved
  3064	    12	[    0.000000] BIOS-e820: [gap 0x00000000000a0000-0x00000000000effff]
  3065	    13	[    0.000000] BIOS-e820: [mem 0x00000000000f0000-0x00000000000fffff]  device reserved
  3066	    14	[    0.000000] BIOS-e820: [mem 0x0000000000100000-0x000000007ffdefff]  System RAM
  3067	    15	[    0.000000] BIOS-e820: [mem 0x000000007ffdf000-0x000000007fffffff]  device reserved
  3068	    16	[    0.000000] BIOS-e820: [gap 0x0000000080000000-0x00000000afffffff]
  3069	    17	[    0.000000] BIOS-e820: [mem 0x00000000b0000000-0x00000000bfffffff]  device reserved
  3070	nvidia_rs.ko 8520624 f06c3e79b3f40af653733fcf852b220d504bc834f36cbcaba5f22bbd96bc8109 True
  3071	init 1561 2312765a9f64ae93d49149b1a1f8babd9d0f8c440ee2cb07bcbef6b168647f41 True
  3072	lib/firmware/nvidia/595.99.02/gsp_ga10x.bin 72873968 f2848c5da315a636a4b03945b9edebb762eda2140df750ce2cf140b9d4b19fc3 True
  3073	
  3074	 succeeded in 27039ms:
  3075	   648	    let mut halted = false;
  3076	   649	    let mut halt_status = Err(NV_ERR_TIMEOUT);
  3077	   650	    for _ in 0..polls.halt.max(1) {
  3078	   651	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
  3079	   652	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
  3080	   653	                halted = true;
  3081	   654	                halt_status = Ok(());
  3082	   655	                break;
  3083	   656	            }
  3084	   657	            Ok(_) => host.delay_us(10),
  3085	   658	            Err(e) => {
  3086	   659	                halt_status = Err(e);
  3087	   660	                break;
  3088	   661	            }
  3089	   662	        }
  3090	   663	    }
  3091	   664	    R595Unload {
  3092	   665	        // kgspUnloadRm returns the RPC status first, then the teardown status; the
  3093	   666	        // suspend wait's result is not part of it.
  3094	   667	        status: rpc_status.and(halt_status),
  3095	   668	        halted,
  3096	   669	        suspended,
  3097	   670	    }
  3098	   671	}
  3099	   672	
  3100	   673	/// Outcome of [`unload_gsp_rm_r595`].
  3101	   674	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
  3102	   675	pub struct R595Unload {
  3103	   676	    pub status: Result<(), NvStatus>,
  3104	   677	    /// A valid `CPUCTL.HALTED` read was observed: the core no longer runs and DMA may be
  3105	   678	    /// released.
  3106	   679	    pub halted: bool,
  3107	   680	    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
  3108	   681	    pub suspended: bool,
  3109	   682	}
  3110	   683	
  3111	   684	/// `NV_ERR_GENERIC`, `NV_ERR_RESET_REQUIRED`.
  3112	   685	pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xffff);
  3113	   686	pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
  3114	   687	/// `NV_VGPU_MSG_RESULT_RPC_API_CONTROL_NOT_SUPPORTED` and the VMIOP result range base
  3115	   688	/// (`DRF_BASE(NV_VGPU_MSG_RESULT__VMIOP)`).
  3116	   689	const RPC_API_CONTROL_NOT_SUPPORTED: u32 = 0xff10_0009;
  3117	   690	const VMIOP_RESULT_BASE: u32 = 0xff00_0000;
  3118	   691	
  3119	   692	/// `_issueRpcAndWait`'s reply mapping: success, the API-control "not supported" result
  3120	   693	/// as-is, NV status codes below the VMIOP range as-is, every VMIOP result as generic.
  3121	   694	pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
  3122	   695	    if r == 0 {
  3123	   696	        Ok(())
  3124	   697	    } else if r == RPC_API_CONTROL_NOT_SUPPORTED || r < VMIOP_RESULT_BASE {
  3125	   698	        Err(NvStatus(r))
  3126	   699	    } else {
  3127	   700	        Err(NV_ERR_GENERIC)
  3128	   701	    }
  3129	   702	}
  3130	   703	
  3131	   704	/// `_issueRpcAndWait`'s send mapping: an exhausted `BUSY_RETRY` becomes generic.
  3132	   705	pub fn map_send_error(e: NvStatus) -> NvStatus {
  3133	   706	    if e == super::gsp_msgq::status::BUSY_RETRY {
  3134	   707	        NV_ERR_GENERIC
  3135	   708	    } else {
  3136	   709	        e
  3137	   710	    }
  3138	   732	pub fn issue_rpc_and_wait_r595<H: SequencerHost>(
  3139	   733	    host: &mut H,
  3140	   734	    q: &mut GspRpcQueue,
  3141	   735	    mem: &mut (impl QueueMem + ?Sized),
  3142	   736	    elem: &mut [u8; ELEMENT_BUF_BYTES],
  3143	   737	    st: &mut R595Rpc,
  3144	   738	    function: u32,
  3145	   739	    payload: &[u8],
  3146	   740	    send_polls: u32,
  3147	   741	    reply_polls: u32,
  3148	   742	) -> Result<usize, NvStatus> {
  3149	   743	    if st.fatal {
  3150	   744	        return Err(NV_ERR_RESET_REQUIRED);
  3151	   745	    }
  3152	   746	    let seq = st.sequence;
  3153	   747	    st.sequence = st.sequence.wrapping_add(1);
  3154	   748	    send_rpc_r595(host, q, mem, elem, function, payload, seq, send_polls)
  3155	   749	        .map_err(map_send_error)?;
  3156	   750	    wait_reply_r595(host, q, mem, elem, st, function, seq, reply_polls)
  3157	   751	}
  3158	   752	
  3159	   753	/// `_issueRpcAndWaitLarge` with `bBidirectional` (`_issueRpcLarge`): `payload` goes out as
  3160	   754	/// one record or, when larger than one RPC, as a first record plus `CONTINUATION_RECORD`s,
  3161	   755	/// every record taking a counted sequence. The reply comes back the same way: the record
  3162	   756	/// for `(function, first sequence)`, then one `CONTINUATION_RECORD` per extra request
  3163	   757	/// record at the following sequences; their payloads are concatenated into `rx_out`.
  3164	   758	/// Returns the reply byte count (at most `rx_out.len()`).
  3165	   759	#[inline(never)]
  3166	   760	#[allow(clippy::too_many_arguments)]
  3167	   761	pub fn issue_rpc_and_wait_large_r595<H: SequencerHost>(
  3168	   762	    host: &mut H,
  3169	   763	    q: &mut GspRpcQueue,
  3170	   764	    mem: &mut (impl QueueMem + ?Sized),
  3171	   765	    elem: &mut [u8; ELEMENT_BUF_BYTES],
  3172	   766	    st: &mut R595Rpc,
  3173	  2356	    max_user_va: u64,
  3174	  2357	    page_size: u64,
  3175	  2358	    domain: u32,
  3176	  2359	    link_cap: u32,
  3177	  2360	    device_caps2: u32,
  3178	  2361	    vendor: u16,
  3179	  2362	    device: u16,
  3180	  2363	    subsystem_vendor: u16,
  3181	  2364	    subsystem_device: u16,
  3182	  2365	    bus: u8,
  3183	  2366	    slot: u8,
  3184	  2367	    revision: u8,
  3185	  2368	    bar0_is_64bit: u8,
  3186	  2369	    flr_supported: u8,
  3187	  2370	    is_primary: u8,
  3188	  2371	    kvm_guest: u8,
  3189	  2372	    pad: u8,
  3190	  2373	}
  3191	  2374	
  3192	  2375	extern "C" {
  3193	  2376	    fn nv_rs_pci_host_info(pci: *mut core::ffi::c_void, out: *mut HostPciInfoFfi) -> i32;
  3194	  2377	    fn nv_rs_pci_bus_master(pci: *mut core::ffi::c_void, enabled: bool) -> i32;
  3195	  2378	}
  3196	  2379	
  3197	  2380	/// Containment only: stops new requests from the function.
  3198	  2381	unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
  3199	  2382	    unsafe { nv_rs_pci_bus_master(pci, false) }
  3200	  2383	}
  3201	  2384	
  3202	  2385	/// Builds the two init-RPC payloads into the workspace: `GspSystemInfo` from the PCI
  3203	  2386	/// function (`_kgspPrepareSystemInfo`) and the stock registry table
  3204	  2387	/// (`_kgspPrepareRegistry`, `nv-reg.h` defaults).
  3205	  2388	#[inline(never)]
  3206	  2389	fn prepare_r595_payloads(
  3207	  2390	    ws: &mut GspWorkspace,
  3208	  2391	    dma: &mut LinuxDma,
  3209	  2392	    pci: *mut core::ffi::c_void,
  3210	  2393	) -> Result<(), i32> {
  3211	  2394	    use nv_rs_core::gpu::{gsp_registry_595, gsp_sysinfo_595};
  3212	  2395	    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
  3213	  2396	    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
  3214	  2397	    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
  3215	  2398	    let mut f = HostPciInfoFfi::default();
  3216	  2399	    let rc = unsafe { nv_rs_pci_host_info(pci, &mut f) };
  3217	  2400	    if rc != 0 {
  3218	  2401	        return Err(rc);
  3219	  2402	    }
  3220	  2403	    let h = gsp_sysinfo_595::HostPciInfo {
  3221	  2404	        bar0: f.bar0,
  3222	  2405	        bar1: f.bar1,
  3223	  3220	#[inline(never)]
  3224	  3221	pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
  3225	  3222	    let family = boot_id.arch_family().ok_or(-95)?;
  3226	  3223	    if !family.uses_gsp_rm() {
  3227	  3224	        return Err(-95);
  3228	  3225	    }
  3229	  3226	    let fw_family = GspFirmwareChipFamily::from_boot_id(&boot_id);
  3230	  3227	    if fw_family == GspFirmwareChipFamily::Null {
  3231	  3228	        return Err(-95);
  3232	  3229	    }
  3233	  3230	    let pci = lease.pci_token();
  3234	  3231	    unsafe {
  3235	  3232	        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
  3236	  3233	        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
  3237	  3234	    }
  3238	  3235	    // Preserve software-only no-write gate when bringup=0.
  3239	  3236	    if level == 0 {
  3240	  3237	        return Err(-95);
  3241	  3238	    }
  3242	  3239	
  3243	  3240	    // A live session already owns this GPU's GSP, so a second open of the node must reuse
  3244	  3241	    // it. Booting again would hand GSP a second set of payload addresses, and
  3245	  3242	    // `GspSessionPool::install` would then tear down (reset included) the session it had
  3246	  3243	    // just created, publishing a session whose engine is stopped.
  3247	  3244	    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3248	  3245	        return Ok(());
  3249	  3246	    }
  3250	  3247	
  3251	  3248	    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
  3252	  3249	    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
  3253	  3250	    if gsp_abi() == GspAbiVersion::R595
  3254	  3251	        && !r595_bootstrap_available(fw_family)
  3255	  3252	    {
  3256	  3253	        note_r595_exit(pci, 0, Err(-95));
  3257	  3254	        return Err(-95);
  3258	  3255	    }
  3259	  3256	    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
  3260	  3257	    // decided before the firmware request and held until the boot returns.
  3261	  3258	    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
  3262	  3259	        let Some(claim) = R595BootClaim::take() else {
  3263	  3260	            note_r595_exit(pci, 0, Err(-16));
  3264	  3261	            return Err(-16);
  3265	  3262	        };
  3266	  3263	        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3267	  3264	            note_r595_exit(pci, 0, Err(-16));
  3268	  3265	            return Err(-16);
  3269	  3266	        }
  3270	  3267	        Some(claim)
  3271	  3268	    } else {
  3272	  3269	        None
  3273	  3270	    };
  3274	  3271	
  3275	  3272	    // Request firmware in sleepable process context before locking registers.
  3276	  3273	    let loaded = match unsafe { LoadedGspFirmware::request(pci, fw_family) } {
  3277	  3274	        Ok(fw) => {
  3278	  3275	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
  3279	  3276	            fw
  3280	  3277	        }
  3281	  3278	        Err(err) => {
  3282	  3279	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
  3283	  3280	            if gsp_abi() == GspAbiVersion::R595 {
  3284	  3281	                note_r595_exit(pci, 0, Err(err));
  3285	  3282	            }
  3286	  3283	            return Err(err);
  3287	  3284	        }
  3288	  3285	    };
  3289	  3286	
  3290	  3287	    if gsp_abi() == GspAbiVersion::R595 {
  3291	  3288	        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
  3292	  3289	    }
  3293	  3290	
  3294	  3291	    let mut ws = HeapWorkspace::allocate()?;
  3295	  3292	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  3296	  3293	    let wpr_dma = DmaBuffer::allocate(&mut dma, GSP_WPR_META_DMA_BYTES)?;
  3297	  3294	    let cmdq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
  3298	  3295	        Ok(b) => b,
  3299	  3296	        Err(e) => {
  3300	  3297	            wpr_dma.release(&mut dma);
  3301	  3298	            let _ = dma.close_in_place();
  3302	  3299	            return Err(e);
  3303	     1	# Attempt 4 approved (2026-12-04 13:59 JST)
  3304	     2	
  3305	     3	The operator has approved attempt 4 with the round-30 build (module f06c3e79, sysmem flush fix). The operator will now run the FLR reset and launch /mnt/6tb/nvdriver/run-attempt.sh with sudo (detached). Preserve the attempt 3 serial log before it is overwritten. When the run finishes, score it with vfio_gb202_plan.py --score and write the analysis to reports/. No further boot attempts without separate approval.
  3306	   385	        complete(&owner->runtime_stop);
  3307	   386	        wait_for_completion(&owner->runtime_stopped);
  3308	   387	        owner->runtime_started = false;
  3309	   388	        owner->runtime_parked = false;
  3310	   389	    }
  3311	   390	    mutex_unlock(&owner->runtime_lock);
  3312	   391	}
  3313	   392	void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)
  3314	   393	{
  3315	   394	    dev_info(nv_rs_pci_device(pci), "bringup note %08x %08x\n", code, value);
  3316	   395	}
  3317	   396	/* One 32-byte line of a bring-up memory dump: "NVDUMP <tag> <offset> <64 hex>". */
  3318	   397	void nv_rs_bringup_dump(struct nv_rs_pci *pci, const char *tag, u32 tag_len, u32 offset,
  3319	   398	                        const u8 *line)
  3320	   399	{
  3321	   400	    dev_info(nv_rs_pci_device(pci), "NVDUMP %.*s %05x %32phN\n", (int)tag_len, tag, offset,
  3322	   401	             line);
  3323	   402	}
  3324	   403	void nv_rs_hardware_inventory_log(struct nv_rs_pci *pci, u32 offset, u32 value)
  3325	   404	{
  3326	   405	    dev_info(nv_rs_pci_device(pci), "inventory %06x %08x\n", offset, value);
  3327	   406	}
  3328	   407	void nv_rs_hardware_inventory_firmware(struct nv_rs_pci *pci, int error, u32 records, u32 bytes)
  3329	   408	{
  3330	/home/darask/src/open-gpu-kernel-modules-580.178.04/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c
  3331	/home/darask/src/open-gpu-kernel-modules-580.178.04/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c
  3332	/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c
  3333	/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c
  3334	/home/darask/.cache/nvdriver-ref/595.99.02/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c
  3335	/home/darask/.cache/nvdriver-ref/595.99.02/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c
  3336	/home/darask/.cache/nvdriver-ref/580.178.04/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c
  3337	/home/darask/.cache/nvdriver-ref/580.178.04/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c
  3338	/mnt/6tb/nvdriver/target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c
  3339	/mnt/6tb/nvdriver/target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c
  3340	
  3341	exec
  3342	/bin/bash -lc "nl -ba target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c | sed -n '34,112p'
  3343	nl -ba target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c | sed -n '83,145p;223,266p'
  3344	grep -nE 'FlushBuffer|FlushSysmem' target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c
  3345	find target/ext/ogkm-oracle -name 'kernel_gsp_gh100.c'
  3346	nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '542,567p'
  3347	grep -nEi 'gate|sha256' target/vm-gb202/audit.json | cut -c 1-300" in /mnt/6tb/nvdriver
  3348	 succeeded in 0ms:
  3349	    34	 * @param[in] pGpu                OBJGPU pointer
  3350	    35	 * @param[in[ pKernelMemorySystem KernelMemorySystem pointer
  3351	    36	 *
  3352	    37	 * @returns void
  3353	    38	 */
  3354	    39	void
  3355	    40	kmemsysProgramSysmemFlushBuffer_GB10B
  3356	    41	(
  3357	    42	    OBJGPU *pGpu,
  3358	    43	    KernelMemorySystem *pKernelMemorySystem
  3359	    44	)
  3360	    45	{
  3361	    46	    NvU32                  alignedSysmemFlushBufferAddr   = 0x0;
  3362	    47	    NvU32                  alignedSysmemFlushBufferAddrHi = 0x0;
  3363	    48	
  3364	    49	    NV_ASSERT(pKernelMemorySystem->sysmemFlushBuffer != 0);
  3365	    50	
  3366	    51	    // alignedSysmemFlushBufferAddr will have the lower 32 bits of the buffer address
  3367	    52	    alignedSysmemFlushBufferAddr = NvU64_LO32(pKernelMemorySystem->sysmemFlushBuffer);
  3368	    53	
  3369	    54	    // alignedSysmemFlushBufferAddrHi will have the upper 32 bits of the buffer address
  3370	    55	    alignedSysmemFlushBufferAddrHi = NvU64_HI32(pKernelMemorySystem->sysmemFlushBuffer);
  3371	    56	
  3372	    57	    // Assert when Sysmem Flush buffer has more than 52-bit address
  3373	    58	    NV_ASSERT((alignedSysmemFlushBufferAddrHi & (~NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI_ADR_MASK)) == 0);
  3374	    59	
  3375	    60	    alignedSysmemFlushBufferAddrHi &= NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI_ADR_MASK;
  3376	    61	
  3377	    62	    GPU_FLD_WR_DRF_NUM(pGpu, _PFB, _FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI, _ADR, alignedSysmemFlushBufferAddrHi);
  3378	    63	    GPU_FLD_WR_DRF_NUM(pGpu, _PFB, _FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, _ADR, alignedSysmemFlushBufferAddr);
  3379	    64	}
  3380	    65	
  3381	    66	/*!
  3382	    67	 * @brief Validate the sysmemFlushBuffer val and assert
  3383	    68	 *
  3384	    69	 * @param[in] pGpu                OBJGPU pointer
  3385	    70	 * @param[in[ pKernelMemorySystem KernelMemorySystem pointer
  3386	    71	 *
  3387	    72	 * @returns void
  3388	    73	 */
  3389	    74	NV_STATUS
  3390	    75	kmemsysAssertSysmemFlushBufferValid_GB10B
  3391	    76	(
  3392	    77	    OBJGPU *pGpu,
  3393	    78	    KernelMemorySystem *pKernelMemorySystem
  3394	    79	)
  3395	    80	{
  3396	    81	    NvU32 regPfbFbhub0PcieFlushSysmemAddrValLo = GPU_REG_RD_DRF(pGpu, _PFB, _FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, _ADR);
  3397	    82	    NvU32 regPfbFbhub0PcieFlushSysmemAddrValHi = GPU_REG_RD_DRF(pGpu, _PFB, _FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI, _ADR);
  3398	    83	
  3399	    84	    if (regPfbFbhub0PcieFlushSysmemAddrValLo == 0 && regPfbFbhub0PcieFlushSysmemAddrValHi == 0)
  3400	    85	    {
  3401	    86	        return NV_ERR_INVALID_STATE;
  3402	    87	    }
  3403	    88	
  3404	    89	    return NV_OK;
  3405	    90	}
  3406	    91	
  3407	    92	/*!
  3408	    93	 * @brief Gets the address shift for the sysmem flush buffer address.
  3409	    94	 *
  3410	    95	 * @param[in] pGpu                OBJGPU pointer
  3411	    96	 * @param[in[ pKernelMemorySystem KernelMemorySystem pointer
  3412	    97	 *
  3413	    98	 * @returns NvU32 - The number of bits the address needs to be shifted by
  3414	    99	 */
  3415	   100	NvU32
  3416	   101	kmemsysGetFlushSysmemBufferAddrShift_GB10B
  3417	   102	(
  3418	   103	    OBJGPU *pGpu,
  3419	   104	    KernelMemorySystem *pKernelMemorySystem
  3420	   105	)
  3421	   106	{
  3422	   107	    return portUtilCountTrailingZeros32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO_ADR_MASK);
  3423	   108	}
  3424	    83	
  3425	    84	    kmemsysInitRegistryOverrides(pGpu, pKernelMemorySystem);
  3426	    85	
  3427	    86	    if (IS_GSP_CLIENT(pGpu))
  3428	    87	    {
  3429	    88	        // Setting up the sysmem flush buffer needs to be done very early in some cases
  3430	    89	        // as it's required for the GPU to perform a system flush. One such case is
  3431	    90	        // resetting GPU FALCONs and in particular resetting the PMU as part of VBIOS
  3432	    91	        // init.
  3433	    92	        NV_ASSERT_OK_OR_RETURN(kmemsysInitFlushSysmemBuffer_HAL(pGpu, pKernelMemorySystem));
  3434	    93	
  3435	    94	    }
  3436	    95	
  3437	    96	    return NV_OK;
  3438	    97	}
  3439	    98	
  3440	    99	NV_STATUS
  3441	   100	kmemsysStatePreInitLocked_IMPL
  3442	   101	(
  3443	   102	    OBJGPU *pGpu,
  3444	   103	    KernelMemorySystem *pKernelMemorySystem
  3445	   104	)
  3446	   105	{
  3447	   106	    NV_STATUS status = NV_OK;
  3448	   107	    MEMORY_SYSTEM_STATIC_CONFIG *pStaticConfig;
  3449	   108	
  3450	   109	    pStaticConfig =
  3451	   110	        portMemAllocNonPaged(sizeof(*pStaticConfig));
  3452	   111	    NV_ASSERT_TRUE_OR_GOTO(status,
  3453	   112	        (pStaticConfig != NULL),
  3454	   113	        NV_ERR_INSUFFICIENT_RESOURCES,
  3455	   114	        exit);
  3456	   115	    portMemSet(pStaticConfig, 0, sizeof(*pStaticConfig));
  3457	   116	    //
  3458	   117	    // Assign the pointer immediately after allocating to make sure it will
  3459	   118	    // always be freed
  3460	   119	    //
  3461	   120	    pKernelMemorySystem->pStaticConfig = pStaticConfig;
  3462	   121	
  3463	   122	    NV_ASSERT_OK_OR_GOTO(status,
  3464	   123	        kmemsysInitStaticConfig_HAL(
  3465	   124	            pGpu, pKernelMemorySystem, pStaticConfig),
  3466	   125	        exit);
  3467	   126	
  3468	   127	exit:
  3469	   128	    if (status != NV_OK)
  3470	   129	    {
  3471	   130	        portMemFree((void *)pKernelMemorySystem->pStaticConfig);
  3472	   131	        pKernelMemorySystem->pStaticConfig = NULL;
  3473	   132	    }
  3474	   133	
  3475	   134	    return status;
  3476	   135	}
  3477	   136	
  3478	   137	/*
  3479	   138	 * Initialize the Kernel Memory System state.
  3480	   139	 *
  3481	   140	 * @param[in]  pGpu pointer to the GPU instance.
  3482	   141	 * @param[in]  pKernelMemorySystem pointer to the kernel side KernelMemorySystem instance.
  3483	   142	 *
  3484	   143	 * @return NV_OK upon success.
  3485	   144	 */
  3486	   145	NV_STATUS kmemsysStateInitLocked_IMPL
  3487	   223	
  3488	   224	        //
  3489	   225	        // Ask GMMU to set the large page size after we have initialized
  3490	   226	        // memory and before we initialize BAR2.
  3491	   227	        //
  3492	   228	        NV_CHECK_OK_OR_RETURN(LEVEL_ERROR,
  3493	   229	            kgmmuCheckAndDecideBigPageSize_HAL(pGpu, pKernelGmmu));
  3494	   230	    }
  3495	   231	
  3496	   232	fail:
  3497	   233	    return status;
  3498	   234	}
  3499	   235	
  3500	   236	NV_STATUS
  3501	   237	kmemsysStatePreLoad_IMPL
  3502	   238	(
  3503	   239	    OBJGPU *pGpu,
  3504	   240	    KernelMemorySystem *pKernelMemorySystem,
  3505	   241	    NvU32 flags
  3506	   242	)
  3507	   243	{
  3508	   244	    //
  3509	   245	    // Program the sysmem flush buffer address and assert that the register contents are valid.
  3510	   246	    // The HAL wiring is such that a given RM build will only do one or the other (e.g., RM offloaded
  3511	   247	    // to ucode won't program the register itself but will assert that its contents are valid).
  3512	   248	    //
  3513	   249	    kmemsysProgramSysmemFlushBuffer_HAL(pGpu, pKernelMemorySystem);
  3514	   250	    NV_ASSERT_OK_OR_RETURN(kmemsysAssertSysmemFlushBufferValid_HAL(pGpu, pKernelMemorySystem));
  3515	   251	
  3516	   252	    // Self Hosted GPUs should have its memory onlined by now.
  3517	   253	    if (gpuIsSelfHosted(pGpu) &&
  3518	   254	        pGpu->getProperty(pGpu, PDB_PROP_GPU_COHERENT_CPU_MAPPING) &&
  3519	   255	        osNumaOnliningEnabled(pGpu->pOsGpuInfo) &&
  3520	   256	        !pKernelMemorySystem->bNumaNodesAdded)
  3521	   257	    {
  3522	   258	        //
  3523	   259	        // TODO: Bug 1945658: Deferred error checking from stateInit so that stateDestroy
  3524	   260	        // gets called. Refer kmemsysNumaAddMemory_HAL call site for further
  3525	   261	        // details.
  3526	   262	        //
  3527	   263	        return NV_ERR_INVALID_STATE;
  3528	   264	    }
  3529	   265	
  3530	   266	    return NV_OK;
  3531	92:        NV_ASSERT_OK_OR_RETURN(kmemsysInitFlushSysmemBuffer_HAL(pGpu, pKernelMemorySystem));
  3532	154:    NV_ASSERT_OK_OR_GOTO(status, kmemsysEnsureSysmemFlushBufferInitialized(pGpu, pKernelMemorySystem), fail);
  3533	249:    kmemsysProgramSysmemFlushBuffer_HAL(pGpu, pKernelMemorySystem);
  3534	250:    NV_ASSERT_OK_OR_RETURN(kmemsysAssertSysmemFlushBufferValid_HAL(pGpu, pKernelMemorySystem));
  3535	396:    pKernelMemorySystem->sysmemFlushBuffer = 0;
  3536	397:    memdescFree(pKernelMemorySystem->pSysmemFlushBufferMemDesc);
  3537	398:    memdescDestroy(pKernelMemorySystem->pSysmemFlushBufferMemDesc);
  3538	399:    pKernelMemorySystem->pSysmemFlushBufferMemDesc = NULL;
  3539	865:kmemsysEnsureSysmemFlushBufferInitialized_IMPL
  3540	878:    return kmemsysInitFlushSysmemBuffer_HAL(pGpu, pKernelMemorySystem);
  3541	target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c
  3542	   542	        }
  3543	   543	        event::GSP_LOCKDOWN_NOTICE if plen >= 1 => {
  3544	   544	            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
  3545	   545	        }
  3546	   546	        event::PFM_REQ_HNDLR_STATE_SYNC_CALLBACK => {
  3547	   547	            done.pfm_state_sync_events = done.pfm_state_sync_events.saturating_add(1);
  3548	   548	        }
  3549	   549	        // Host-service requests. Stock `_kgspProcessRpcEvent` logs a failed handler and keeps
  3550	   550	        // polling ("soldier on"); on GB202 the generic-bootloader handler itself is the
  3551	   551	        // unsupported stub. The HS-binary service (`kgspLoadAndExecuteHsBinary_GA102`) is
  3552	   552	        // not implemented here: the request is recorded (attempt-1 candidate) and the wait
  3553	   553	        // goes on, so a GSP that depends on it ends in the INIT_DONE timeout with evidence.
  3554	   554	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
  3555	   555	            done.load_exec_requests = done.load_exec_requests.saturating_add(1);
  3556	   556	            done.last_load_exec = rpc.function;
  3557	   557	        }
  3558	   558	        event::GSP_POST_NOCAT_RECORD => {
  3559	   559	            done.nocat_records_seen = done.nocat_records_seen.saturating_add(1);
  3560	   560	        }
  3561	   561	        f if is_fatal_event(f) => {
  3562	   562	            done.reset_required_events = done.reset_required_events.saturating_add(1);
  3563	   563	        }
  3564	   564	        _ => done.other_events = done.other_events.saturating_add(1),
  3565	   565	    }
  3566	   566	    None
  3567	   567	}
  3568	
  3569	exec
  3570	/bin/bash -lc "python3 -B - <<'PY'
  3571	import runpy, io, contextlib
  3572	from pathlib import Path
  3573	from unittest.mock import Mock
  3574	s=runpy.run_path('tools/blackwell/vfio_gb202_plan.py')['score']
  3575	rc=Path('target/vm-gb202/qemu.rc')
  3576	p=Path('reports/blackwell-gb202-r595-attempt-4-serial.log')
  3577	raw=p.read_text()
  3578	normal=raw.replace('GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\\nRC=0','GB202_R595_OPEN_RC=0')
  3579	def result(b):
  3580	 m=Mock()
  3581	 m.read_text.return_value=b
  3582	 with contextlib.redirect_stdout(io.StringIO()): return 'FAIL' if s(m,rc) else 'PASS'
  3583	for marker in ('GB202_R595_ATTEMPT_FAIL','GB202_R595_OPEN_RC=1','GB202_R595_OPEN_RC=0'):
  3584	 print(marker, result(normal.replace('GB202_R595_ATTEMPT_PASS','noise\\n'+marker+'\\nGB202_R595_ATTEMPT_PASS')),result(normal.replace('GB202_R595_ATTEMPT_PASS','noise[ 4.97] printk\\n'+marker+'\\nGB202_R595_ATTEMPT_PASS')))
  3585	PY" in /mnt/6tb/nvdriver
  3586	 succeeded in 0ms:
  3587	GB202_R595_ATTEMPT_FAIL FAIL PASS
  3588	GB202_R595_OPEN_RC=1 FAIL PASS
  3589	GB202_R595_OPEN_RC=0 FAIL PASS
  3590	
  3591	exec
  3592	/bin/bash -lc "grep -n -A75 'kgspTeardown_GH100' target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c
  3593	nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2836,2879p'
  3594	nl -ba target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c | sed -n '385,402p'" in /mnt/6tb/nvdriver
  3595	 succeeded in 0ms:
  3596	1122:kgspTeardown_GH100
  3597	1123-(
  3598	1124-    OBJGPU *pGpu,
  3599	1125-    KernelGsp *pKernelGsp,
  3600	1126-    KernelGspUnloadMode unloadMode
  3601	1127-)
  3602	1128-{
  3603	1129-    // Wait for GSP to halt to allow ACR and GSP FMC to finish shutdown
  3604	1130-    return kflcnWaitForHaltRiscv_HAL(pGpu, staticCast(pKernelGsp, KernelFalcon), GPU_TIMEOUT_DEFAULT, 0);
  3605	1131-}
  3606	1132-
  3607	1133-void
  3608	1134-kgspGetGspRmBootUcodeStorage_GH100
  3609	1135-(
  3610	1136-    OBJGPU *pGpu,
  3611	1137-    KernelGsp *pKernelGsp,
  3612	1138-    BINDATA_STORAGE **ppBinStorageImage,
  3613	1139-    BINDATA_STORAGE **ppBinStorageDesc
  3614	1140-)
  3615	1141-{
  3616	1142-
  3617	1143-        ConfidentialCompute *pCC = GPU_GET_CONF_COMPUTE(pGpu);
  3618	1144-        if (pCC != NULL && pCC->getProperty(pCC, PDB_PROP_CONFCOMPUTE_CC_FEATURE_ENABLED))
  3619	1145-        {
  3620	1146-            const BINDATA_ARCHIVE *pBinArchiveConcatenatedFMCDesc = kgspGetBinArchiveConcatenatedFMCDesc_HAL(pKernelGsp);
  3621	1147-            const BINDATA_ARCHIVE *pBinArchiveConcatenatedFMC     = kgspGetBinArchiveConcatenatedFMC_HAL(pKernelGsp);
  3622	1148-
  3623	1149-            if (kgspIsDebugModeEnabled(pGpu, pKernelGsp))
  3624	1150-            {
  3625	1151-                *ppBinStorageImage = (BINDATA_STORAGE *)bindataArchiveGetStorage(pBinArchiveConcatenatedFMC, BINDATA_LABEL_UCODE_IMAGE_DBG);
  3626	1152-                *ppBinStorageDesc  = (BINDATA_STORAGE *)bindataArchiveGetStorage(pBinArchiveConcatenatedFMCDesc, BINDATA_LABEL_UCODE_DESC_DBG);
  3627	1153-            }
  3628	1154-            else
  3629	1155-            {
  3630	1156-                *ppBinStorageImage = (BINDATA_STORAGE *)bindataArchiveGetStorage(pBinArchiveConcatenatedFMC, BINDATA_LABEL_UCODE_IMAGE_PROD);
  3631	1157-                *ppBinStorageDesc  = (BINDATA_STORAGE *)bindataArchiveGetStorage(pBinArchiveConcatenatedFMCDesc, BINDATA_LABEL_UCODE_DESC_PROD);
  3632	1158-            }
  3633	1159-
  3634	1160-            return;
  3635	1161-        }
  3636	1162-
  3637	1163-    kgspGetGspRmBootUcodeStorage_GA102(pGpu, pKernelGsp, ppBinStorageImage, ppBinStorageDesc);
  3638	1164-}
  3639	1165-
  3640	1166-NV_STATUS
  3641	1167-kgspIssueNotifyOp_GH100
  3642	1168-(
  3643	1169-    OBJGPU *pGpu,
  3644	1170-    KernelGsp *pKernelGsp,
  3645	1171-    NvU32 opCode,
  3646	1172-    NvU32 *pArgs,
  3647	1173-    NvU32 argc
  3648	1174-)
  3649	1175-{
  3650	1176-    NV_STATUS status = NV_OK;
  3651	1177-    NotifyOpSharedSurface *pNotifyOpSharedSurface;
  3652	1178-    PORT_ATOMIC NvU32 *pInUse;
  3653	1179-    volatile NvU32 *pSeqAddr;
  3654	1180-    volatile NvU32 *pStatusAddr;
  3655	1181-    NvU32 *pOpCodeAddr;
  3656	1182-    NvU32 *pArgsAddr;
  3657	1183-    NvU32 *pArgcAddr;
  3658	1184-
  3659	1185-    NvU32 seqValue;
  3660	1186-    NvU32 i;
  3661	1187-    RMTIMEOUT timeout;
  3662	1188-
  3663	1189-    ct_assert(sizeof(PORT_ATOMIC NvU32) == sizeof(NvU32));
  3664	1190-    ct_assert(NV_ALIGNOF(PORT_ATOMIC NvU32) == NV_ALIGNOF(NvU32));
  3665	1191-
  3666	1192-    // 1. Validate the arguments.
  3667	1193-    NV_CHECK_OR_RETURN(LEVEL_ERROR, opCode < GSP_NOTIFY_OP_OPCODE_MAX, NV_ERR_INVALID_ARGUMENT);
  3668	1194-    NV_CHECK_OR_RETURN(LEVEL_ERROR, argc <= GSP_NOTIFY_OP_MAX_ARGUMENT_COUNT, NV_ERR_INVALID_ARGUMENT);
  3669	1195-    NV_CHECK_OR_RETURN(LEVEL_ERROR, (argc == 0 || pArgs != NULL), NV_ERR_INVALID_ARGUMENT);
  3670	1196-
  3671	1197-    // 2. Set up ptrs to the shared memory.
  3672	  2836	                &mut st.r595_fsp_pkt,
  3673	  2837	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  3674	  2838	            );
  3675	  2839	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  3676	  2840	                clock_boost as u8;
  3677	  2841	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  3678	  2842	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  3679	  2843	                .map_err(status_errno)?;
  3680	  2844	        }
  3681	  2845	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  3682	  2846	            // An unreadable FB-size register must not size the WPR heap.
  3683	  2847	            match guard.read(a) {
  3684	  2848	                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
  3685	  2849	                _ => Err(NvStatus(0x40)),
  3686	  2850	            }
  3687	  2851	        })
  3688	  2852	        .map_err(status_errno)?;
  3689	  2853	        let state = ws.as_mut();
  3690	  2854	        let payload = payload_boot_dma(state)?;
  3691	  2855	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  3692	  2856	        let cfg = GspBootConfig {
  3693	  2857	            boot_id,
  3694	  2858	            fb_size,
  3695	  2859	            wpr_meta_dma: wpr.mapping.address,
  3696	  2860	            radix3_elf_dma: payload.0,
  3697	  2861	            bootloader_dma: payload.3 .0,
  3698	  2862	            bootloader_size: payload.3 .1,
  3699	  2863	            signature_dma: payload.1,
  3700	  2864	            crash_report_dma: payload.2,
  3701	  2865	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
  3702	  2866	            ring_pages: GSP_RING_PAGES,
  3703	  2867	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  3704	  2868	            confidential_compute: false,
  3705	  2869	        };
  3706	  2870	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  3707	  2871	            .map_err(status_errno)?;
  3708	  2872	        state
  3709	  2873	            .wpr_meta
  3710	  2874	            .write_le_bytes(&mut state.wpr_bytes)
  3711	  2875	            .ok_or(-22)?;
  3712	  2876	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  3713	  2877	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  3714	  2878	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  3715	  2879	        let mut mem = DmaQueueMem {
  3716	   385	    // memory will fail, which will cause failures in future RM init attempts.
  3717	   386	    //
  3718	   387	    if (pKernelMemorySystem->memPartitionNumaInfo != NULL)
  3719	   388	    {
  3720	   389	        if (pKernelMemorySystem->bNumaNodesAdded == NV_TRUE)
  3721	   390	        {
  3722	   391	            kmemsysNumaRemoveAllMemory_HAL(pGpu, pKernelMemorySystem);
  3723	   392	        }
  3724	   393	        portMemFree(pKernelMemorySystem->memPartitionNumaInfo);
  3725	   394	    }
  3726	   395	
  3727	   396	    pKernelMemorySystem->sysmemFlushBuffer = 0;
  3728	   397	    memdescFree(pKernelMemorySystem->pSysmemFlushBufferMemDesc);
  3729	   398	    memdescDestroy(pKernelMemorySystem->pSysmemFlushBufferMemDesc);
  3730	   399	    pKernelMemorySystem->pSysmemFlushBufferMemDesc = NULL;
  3731	   400	
  3732	   401	    portMemSet(pKernelMemorySystem->gpuInstanceMemConfig, 0, sizeof(pKernelMemorySystem->gpuInstanceMemConfig));
  3733	   402	}
  3734	
  3735	exec
  3736	/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '290,344p'
  3737	grep -nE 'fn .*firmware|fwversion|595.99.02' src/nvidia/kernel/gsp_bringup.rs | head -32
  3738	python3 -B -c 'print(0x17e5f,0x457f7f0)'" in /mnt/6tb/nvdriver
  3739	 succeeded in 0ms:
  3740	   290	    // `kgspSetCmdQueueHead_TU102(queueIdx 0, value 0)`: a doorbell, not an index.
  3741	   291	    host.write32(NV_PGSP_QUEUE_HEAD_0, 0)?;
  3742	   292	    Ok(())
  3743	   293	}
  3744	   294	
  3745	   295	/// Receives one RPC; payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`.
  3746	   296	pub fn recv_rpc_r595(
  3747	   297	    q: &mut GspRpcQueue,
  3748	   298	    mem: &mut (impl QueueMem + ?Sized),
  3749	   299	    elem: &mut [u8; ELEMENT_BUF_BYTES],
  3750	   300	) -> Result<Option<(RpcHeader, usize)>, NvStatus> {
  3751	   301	    let Some(len) = q.receive(mem, elem)? else {
  3752	   302	        return Ok(None);
  3753	   303	    };
  3754	   304	    // Stock (`GspMsgQueueReceiveStatus`, `_kgspRpcDrainOneEvent`) validates only the element
  3755	   305	    // checksum and sequence; it never checks `header_version` or `signature` of what GSP
  3756	   306	    // sends. Neither does this: a strict decode would fail the boot on a header stock
  3757	   307	    // accepts. The length still bounds the payload.
  3758	   308	    let b = &elem[RPC_OFF..PAYLOAD_OFF];
  3759	   309	    let rd = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
  3760	   310	    let rpc = RpcHeader {
  3761	   311	        header_version: rd(0),
  3762	   312	        signature: rd(4),
  3763	   313	        length: rd(8),
  3764	   314	        function: rd(12),
  3765	   315	        rpc_result: rd(16),
  3766	   316	        rpc_result_private: rd(20),
  3767	   317	        sequence: rd(24),
  3768	   318	        cpu_rm_gfid: rd(28),
  3769	   319	    };
  3770	   320	    if (rpc.length as usize) < RPC_HEADER_BYTES {
  3771	   321	        return Err(NvStatus(0x25)); // NV_ERR_INVALID_DATA
  3772	   322	    }
  3773	   323	    Ok(Some((rpc, len.saturating_sub(PAYLOAD_OFF))))
  3774	   324	}
  3775	   325	
  3776	   326	/// `GspStatusQueueInit`: link the status queue once GSP-RM has created it, with a full
  3777	   327	/// fence before every attempt.
  3778	   328	pub fn link_status_queue_r595<H: SequencerHost>(
  3779	   329	    host: &mut H,
  3780	   330	    q: &mut GspRpcQueue,
  3781	   331	    mem: &mut (impl QueueMem + ?Sized),
  3782	   332	    layout: &SharedQueueLayout,
  3783	   333	    polls: u32,
  3784	   334	) -> Result<(), NvStatus> {
  3785	   335	    for _ in 0..polls.max(1) {
  3786	   336	        mem.fence();
  3787	   337	        if q.msgq
  3788	   338	            .rx_link(
  3789	   339	                mem,
  3790	   340	                layout.statq_offset() as usize,
  3791	   341	                layout.statq_size as u32,
  3792	   342	                QUEUE_ELEMENT_SIZE_MIN as u32,
  3793	   343	            )
  3794	   344	            .is_ok()
  3795	68:/// Runs of firmware data at [`GSP_RADIX3_CHUNK_BYTES`]: 80 MiB. 595.99.02's
  3796	105:    fn nv_rs_firmware_request(
  3797	112:    fn nv_rs_firmware_release(handle: *mut c_void);
  3798	3213:/// 3. Validates ELF64 sections & `"580.178.04"` `.fwversion`, computes `GspRadix3Layout`,
  3799	97887 72873968
  3800	
  3801	codex
  3802	| Severity | Finding | Evidence (file:line) | Fix |
  3803	|---|---|---|---|
  3804	| High | **The scorer can turn FAIL into PASS.** I reproduced it by placing `noise[ 4.97] printk` immediately before a standalone `GB202_R595_ATTEMPT_FAIL` in an otherwise passing record. The substitution deletes the newline, leaving `noiseGB202_R595_ATTEMPT_FAIL`, which the anchored verdict check misses. A second `OPEN_RC=1` or `OPEN_RC=0` disappears the same way. Only stage 3 is scoped after START, and its regex accepts any driver or BDF. | [vfio_gb202_plan.py:210](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:210), [vfio_gb202_plan.py:215](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:215) | Preserve raw markers. Repair only a recognized split marker around a complete expected printk. Reject ambiguous fragments and duplicate starts, opens, or verdicts. Require ordered notes from `nvidia_rs` on the selected BDF. |
  3805	| High | **DMA safety after retirement remains unproven.** Exit `07=0` implies the driver read back `0/0`, released its buffers, and closed the DMA context. The post-open PCI command word is `0x0107`, with BME set. GSP HALTED and flush-register readback establish neither completion of outstanding DMA nor quiescence of other requesters. The capture shows no resulting corruption. | [serial:460](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:460), [serial:463](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:463), [gsp_bringup.rs:3119](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3119), [restore:3134](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3134), [retirement:2213](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2213) | Establish device-wide quiescence before zeroing the target and freeing pages. For this terminal level-1 path, clear and verify BME and account for in-flight transactions. Park the buffers if completion cannot be established. |
  3806	| Medium | **The flush pair is the leading explanation for attempts 2 and 3.** Both recorded `INIT_DONE=0x40`. Stock returns that status for a zero pair. Attempt 4 alone measured `0/0`, programmed `0x01148000/0`, and passed. Neither earlier run recorded the pair or the failing firmware call site. The new page allocation also changes DMA layout. Attempt 1 has no INIT_DONE result. | [attempt 2:526](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-2-serial.log:526), [attempt 3:516](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-3-serial.log:516), [stock check:84](/mnt/6tb/nvdriver/target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c:84), [allocation:2269](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2269), [attempt 4:448](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:448), [attempt 1:447](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-1-serial.log:447) | Qualify “root cause confirmed.” A firmware call-site trace or a controlled comparison holding allocation and layout fixed would distinguish causation from correlation. |
  3807	| Low | **The early notes support the reported sequence.** `02=9` identifies GB20x, `01=1` marks entry, and `03=0457f7f0` records firmware byte count. The archived 595.99.02 image matches that count. `08/09` are admission reads, `0a/0b` are programming readbacks checked against the allocated address, and `01=2` follows the WPR write and flush. | [serial:445](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:445), [family/stage:3232](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3232), [firmware:3275](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3275), [admission:2766](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2766), [readback:2824](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2824), [WPR:2876](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2876) | Label `03` as byte count and cite the archive digest for image identity. |
  3808	| Low | **The success chain holds.** `23=2d03` follows acceptance of sequence-zero INIT_DONE with raw result zero and a matched `SET_GUEST_SYSTEM_INFO` reply. `20/21` follow successful static-info decoding and report 97,887 MiB and handle `c2000006`. `05=0` requires both successful unload RPC and halt. `06=3` records valid MAILBOX0 suspend and CPUCTL HALTED reads. `04=3` counts three **other events**. `01=3` is the success stage. | [serial:453](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:453), [INIT_DONE:532](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:532), [reply matching:879](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:879), [post-init notes:3001](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3001), [unload observations:637](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:637), [combined status:667](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:667), [event count/stage:3067](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3067) | Give `04` its own timeline entry and decoder label. Describe `05` as combined unload-and-halt status. |
  3809	| Info | **The raw capture supports one attempt-4 open.** It contains one boot, a 05:00:20 UTC guest clock, one START, and 16 live `nvidia_rs` notes on `0000:00:03.0`. All 16 recur with identical timestamps in the scripted `dmesg` replay. The split open result encloses exactly the replayed exit note. One guest PASS and power-down follow. QEMU rc is 0, the archived module hashes to `f06c3e79…`, and attempts 1–3 still score FAIL with rc 0. The reused log and rc paths leave no tamper-evident run binding. | [clock:373](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:373), [START:439](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:439), [split:460](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:460), [replay:477](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:477), [guest init:19](/mnt/6tb/nvdriver/target/vm-gb202/root/init:19), [decoder:44](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:44), [runner:3](/mnt/6tb/nvdriver/run-attempt.sh:3), [qemu.rc:1](/mnt/6tb/nvdriver/target/vm-gb202/qemu.rc:1) | Bind the serial log, rc, and module/firmware hashes to one run ID. Add `-no-reboot` to the actual runner. |
  3810	
  3811	PASS CONFIRMED
  3812	tokens used
  3813	83,624
  3814	| Severity | Finding | Evidence (file:line) | Fix |
  3815	|---|---|---|---|
  3816	| High | **The scorer can turn FAIL into PASS.** I reproduced it by placing `noise[ 4.97] printk` immediately before a standalone `GB202_R595_ATTEMPT_FAIL` in an otherwise passing record. The substitution deletes the newline, leaving `noiseGB202_R595_ATTEMPT_FAIL`, which the anchored verdict check misses. A second `OPEN_RC=1` or `OPEN_RC=0` disappears the same way. Only stage 3 is scoped after START, and its regex accepts any driver or BDF. | [vfio_gb202_plan.py:210](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:210), [vfio_gb202_plan.py:215](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:215) | Preserve raw markers. Repair only a recognized split marker around a complete expected printk. Reject ambiguous fragments and duplicate starts, opens, or verdicts. Require ordered notes from `nvidia_rs` on the selected BDF. |
  3817	| High | **DMA safety after retirement remains unproven.** Exit `07=0` implies the driver read back `0/0`, released its buffers, and closed the DMA context. The post-open PCI command word is `0x0107`, with BME set. GSP HALTED and flush-register readback establish neither completion of outstanding DMA nor quiescence of other requesters. The capture shows no resulting corruption. | [serial:460](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:460), [serial:463](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:463), [gsp_bringup.rs:3119](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3119), [restore:3134](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3134), [retirement:2213](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2213) | Establish device-wide quiescence before zeroing the target and freeing pages. For this terminal level-1 path, clear and verify BME and account for in-flight transactions. Park the buffers if completion cannot be established. |
  3818	| Medium | **The flush pair is the leading explanation for attempts 2 and 3.** Both recorded `INIT_DONE=0x40`. Stock returns that status for a zero pair. Attempt 4 alone measured `0/0`, programmed `0x01148000/0`, and passed. Neither earlier run recorded the pair or the failing firmware call site. The new page allocation also changes DMA layout. Attempt 1 has no INIT_DONE result. | [attempt 2:526](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-2-serial.log:526), [attempt 3:516](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-3-serial.log:516), [stock check:84](/mnt/6tb/nvdriver/target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c:84), [allocation:2269](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2269), [attempt 4:448](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:448), [attempt 1:447](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-1-serial.log:447) | Qualify “root cause confirmed.” A firmware call-site trace or a controlled comparison holding allocation and layout fixed would distinguish causation from correlation. |
  3819	| Low | **The early notes support the reported sequence.** `02=9` identifies GB20x, `01=1` marks entry, and `03=0457f7f0` records firmware byte count. The archived 595.99.02 image matches that count. `08/09` are admission reads, `0a/0b` are programming readbacks checked against the allocated address, and `01=2` follows the WPR write and flush. | [serial:445](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:445), [family/stage:3232](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3232), [firmware:3275](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3275), [admission:2766](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2766), [readback:2824](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2824), [WPR:2876](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2876) | Label `03` as byte count and cite the archive digest for image identity. |
  3820	| Low | **The success chain holds.** `23=2d03` follows acceptance of sequence-zero INIT_DONE with raw result zero and a matched `SET_GUEST_SYSTEM_INFO` reply. `20/21` follow successful static-info decoding and report 97,887 MiB and handle `c2000006`. `05=0` requires both successful unload RPC and halt. `06=3` records valid MAILBOX0 suspend and CPUCTL HALTED reads. `04=3` counts three **other events**. `01=3` is the success stage. | [serial:453](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:453), [INIT_DONE:532](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:532), [reply matching:879](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:879), [post-init notes:3001](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3001), [unload observations:637](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:637), [combined status:667](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:667), [event count/stage:3067](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3067) | Give `04` its own timeline entry and decoder label. Describe `05` as combined unload-and-halt status. |
  3821	| Info | **The raw capture supports one attempt-4 open.** It contains one boot, a 05:00:20 UTC guest clock, one START, and 16 live `nvidia_rs` notes on `0000:00:03.0`. All 16 recur with identical timestamps in the scripted `dmesg` replay. The split open result encloses exactly the replayed exit note. One guest PASS and power-down follow. QEMU rc is 0, the archived module hashes to `f06c3e79…`, and attempts 1–3 still score FAIL with rc 0. The reused log and rc paths leave no tamper-evident run binding. | [clock:373](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:373), [START:439](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:439), [split:460](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:460), [replay:477](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:477), [guest init:19](/mnt/6tb/nvdriver/target/vm-gb202/root/init:19), [decoder:44](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:44), [runner:3](/mnt/6tb/nvdriver/run-attempt.sh:3), [qemu.rc:1](/mnt/6tb/nvdriver/target/vm-gb202/qemu.rc:1) | Bind the serial log, rc, and module/firmware hashes to one run ID. Add `-no-reboot` to the actual runner. |
  3822	
  3823	PASS CONFIRMED
     1	# GB202 R595 attempt 4: analysis (2026-12-04) — PASS
     2	
     3	This is the first time **our Rust driver brought GSP-RM 595.99.02 up on a real GB202** (RTX PRO 6000
     4	Blackwell, 10de:2bb1) and unloaded it cleanly.
     5	
     6	**Run:**
     7	- Approved at 13:59 JST. The operator ran `run-attempt.sh`.
     8	- Module `f06c3e79…`, gate 1, `bringup=1`: the attempt-3 build plus the FB hub sysmem-flush fix.
     9	- Same VFIO q35 guest as before.
    10	
    11	**Logs:**
    12	- This run: `reports/blackwell-gb202-r595-attempt-4-serial.log`
    13	- Attempts 1–3: `reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log`
    14	
    15	**Verdict:** `vfio_gb202_plan.py --score` reports **PASS**: QEMU rc 0, `GB202_R595_OPEN_RC=0`, the
    16	stage-3 note, and `GB202_R595_ATTEMPT_PASS`.
    17	
    18	## Timeline (guest clock, decoded with `tools/blackwell/decode_r595_notes.py`)
    19	
    20	| t (s) | Note | Meaning |
    21	|---|---|---|
    22	| 0.450 | `47530002 9`, `47530001 1` | GB20x family; R595 boot entered |
    23	| 0.492 | `47530003 0457f7f0` | Firmware image byte count (72,875,504). It matches the archived 595.99.02 `gsp_ga10x.bin`, whose digest preflight checked |
    24	| 3.657 | `47530008/09 0/0` | FB hub sysmem-flush pair at admission is the reset value, as required |
    25	| 3.657 | `4753000a/0b 01148000/0` | Flush pair programmed. The single readback matches the flush page bus address `0x01148000` |
    26	| 3.660 | `47530001 2` | Staging done, WPR meta written; FSP COT, GSP-FMC and GSP-RM start follow |
    27	| 4.760 | `47530023 00002d03` | **INIT_DONE accepted** (result 0). `SET_GUEST_SYSTEM_INFO` answered, version 0x2d.03 |
    28	| 4.763 | `47530020 00017e5f` | `GET_GSP_STATIC_INFO`: FB = 0x17e5f MiB = **97,887 MiB (96 GB)** |
    29	| 4.763 | `47530021 c2000006` | GSP-RM internal client handle `0xc2000006` |
    30	| 4.936 | `47530005 0` | Combined unload status: the `UNLOADING_GUEST_DRIVER` RPC succeeded **and** HALTED was observed |
    31	| 4.936 | `47530006 3` | GSP suspended (bit 1) and **RISC-V halted (bit 0)** |
    32	| 4.936 | `47530004 3` | Three other GSP events during the INIT_DONE wait (counted, not errors) |
    33	| 4.936 | `47530001 3` | Stage 3: INIT_DONE, unload and HALTED |
    34	| 4.936 | `47530007 0` | Boot exit: success, after retirement |
    35	
    36	Other evidence:
    37	- No `NVDUMP` failure dump was printed, which is correct for a pass.
    38	- There was no park (`dead000x`).
    39	- The buffers were released, after the flush pair was verifiably restored to 0/0.
    40	
    41	## Root cause of attempts 2–3: the leading explanation, strongly supported
    42	
    43	Attempts 2 and 3 reached GSP-RM, which answered INIT_DONE with `0x40` (`NV_ERR_INVALID_STATE`).
    44	Attempt 1 most likely failed the same way: the strict header check it still had threw the reply
    45	away.
    46	
    47	- **Stock.** Kernel RM, as a GSP client, programs `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`
    48	  (0x8a1d58/5c) in `kmemsysConstructEngine`, before GSP boots
    49	  (`kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`).
    50	- **GSP-RM.** It only asserts the pair, in `kmemsysStatePreLoad` →
    51	  `kmemsysAssertSysmemFlushBufferValid_GB10B`. A zero/zero pair returns `NV_ERR_INVALID_STATE`.
    52	- **Ours.** We never programmed it. Attempt 4 adds this, plus one extra page allocation that
    53	  slightly changes the DMA layout, and the failure disappeared.
    54	
    55	Codex round 31 confirmed the PASS but qualified the attribution. Attempts 2 and 3 never recorded
    56	the flush pair or the failing firmware call site, so this is correlation backed by stock source,
    57	not a firmware-side trace. A controlled run would prove causation: the same build with only the
    58	flush programming disabled, with allocation and layout held fixed. Nothing else changed between
    59	the failing and passing builds.
    60	
    61	The earlier `GspSystemInfo` fixes from the oracle run were real divergences from stock and stay
    62	in. They were not this failure.
    63	
    64	## Scorer fix
    65	
    66	The serial console is shared, so a kernel message landed in the middle of the guest's open-result
    67	line:
    68	
    69	    GB202_R595_OPEN_[    4.936387] nvidia_rs ...: bringup note 47530007 00000000
    70	    RC=0
    71	
    72	The first `--score` therefore said FAIL. `vfio_gb202_plan.py --score` now:
    73	- normalises CR/LF;
    74	- removes a kernel message that starts mid-line, which rejoins the guest line.
    75	
    76	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
    77	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
    78	
    79	## Teardown hardening after the PASS (Codex round 31)
    80	
    81	- **Scorer.** The rejoin is now limited to a line that starts with a guest marker fragment. Every
    82	  marker is counted wherever it appears: exactly one START, open result, PASS, and no FAIL. The
    83	  stage-3 note must come from `nvidia_rs` on the same BDF as the stage-2 note before it. Newer
    84	  archives print the loaded module's digest, which is checked against the archived one.
    85	  Adversarial fixtures (a FAIL behind a stray prefix, a second open result) now score FAIL.
    86	- **DMA.** On every Release, bus mastering is now cleared and verified first. Then 1 ms passes
    87	  for posted writes to drain, the flush pair goes back to 0/0, and only then are pages freed. A
    88	  failed clear parks everything. Attempt 4's own teardown left BME on (post-open command word
    89	  `0x0107`); the capture shows no harm.
    90	
    91	## GPU state and safe return
    92	
    93	GSP-RM was unloaded and halted, and every buffer was released after the flush pair was restored.
    94	This is the cleanest end state of any run so far. Return the GPU by the usual procedure: reset
    95	while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
    96	
    97	## What this does not yet cover (the driver is not complete)
    98	
    99	- **Bring-up levels 2–8 on GB202 R595,** and the live R595 session (level ≥ 9). The live session
   100	  is gated off: the forwarding layer, session lock and teardown need finishing, and so does the
   101	  flush-pair handover for it (Codex round 28, S6).
   102	- **Bare-metal parity:**
   103	  - real ACPI data;
   104	  - chipset tables;
   105	  - the window-channel flag on display-less SKUs;
   106	  - PCIe Device Control and LTR. The config dumps from both guests are available for comparison.
   107	- **Repeatability:** one PASS is one sample.
   108	
   109	## Housekeeping
   110	
   111	- The source gate is back to `R595_GB20X_FSP_BOOT_ENABLED = false`, and the module is rebuilt.
   112	- `run-attempt.sh` still lacks `-no-reboot`.

exec
/bin/bash -lc "grep -inE 'Release|dead0004|drain|restore|retire|master|BME|park' src/nvidia/kernel/gsp_bringup.rs | tail -165" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | sed -n '35,95p'
tail -12 reports/codex-review-r595-round31.md" in /mnt/6tb/nvdriver
 succeeded in 0ms:
112:    fn nv_rs_firmware_release(handle: *mut c_void);
193:        // One candidate per release the session's ABI is defined for: R580 has one,
197:        for release in gsp_image::releases_for_abi(gsp_abi()) {
198:            let Some(name) = gsp_image::firmware_filename_cstr_for_release(family, *release)
213:                    nv_rs_firmware_release(handle);
229:        unsafe { nv_rs_firmware_release(self.handle.as_ptr()) };
375:                let _ = dma.release(&backing);
386:    fn release(self, dma: &mut LinuxDma) {
387:        let _ = self.try_release(dma);
392:    fn try_release(mut self, dma: &mut LinuxDma) -> Result<(), Self> {
399:        dma.release(&self.backing).map_err(|_| self)
403:/// Releases the buffer in `slot`, if any. A buffer that fails to release goes back into
406:fn release_slot(slot: &mut Option<DmaBuffer>, dma: &mut LinuxDma) -> bool {
409:        Some(b) => match b.try_release(dma) {
419:/// Releases the scattered firmware-data pages.
421:fn release_radix3_data(chunks: &mut [Option<DmaBuffer>], dma: &mut LinuxDma) {
424:            b.release(dma);
468:            release_radix3_data(&mut ws.radix3_data, dma);
469:            radix3.release(dma);
476:                release_radix3_data(&mut ws.radix3_data, dma);
477:                radix3.release(dma);
489:            release_radix3_data(&mut ws.radix3_data, dma);
490:            radix3.release(dma);
497:            signature.release(dma);
498:            release_radix3_data(&mut ws.radix3_data, dma);
499:            radix3.release(dma);
509:            crash_report.release(dma);
510:            signature.release(dma);
511:            release_radix3_data(&mut ws.radix3_data, dma);
512:            radix3.release(dma);
562:        bootloader.release(dma);
563:        crash_report.release(dma);
564:        signature.release(dma);
565:        release_radix3_data(&mut ws.radix3_data, dma);
566:        radix3.release(dma);
1398:    /// disable, then release on a valid halt or park otherwise (bus mastering cleared,
1457:        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
1458:            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
1460:            if unsafe { nv_rs_bus_master_off(self.pci) } != 0 {
1464:            park_r595(self.gpu_id, owned, dma, true);
1530:                    b.release(&mut dma);
1533:                    b.release(&mut dma);
1536:                    b.release(&mut dma);
1539:                    b.release(&mut dma);
1541:                release_radix3_data(&mut self.radix3_data, &mut dma);
1543:                    b.release(&mut dma);
1546:                    b.release(&mut dma);
1549:                    b.release(&mut dma);
1627:            // does. `DmaBuffer` has no `Drop`, so whatever cannot be released safely is
1642:                    b.release(&mut dma);
1645:                    b.release(&mut dma);
1648:                    b.release(&mut dma);
1651:                    b.release(&mut dma);
1653:                release_radix3_data(&mut state.radix3_data, &mut dma);
1654:                msgq_dma.release(&mut dma);
1655:                cmdq_dma.release(&mut dma);
1656:                wpr_dma.release(&mut dma);
1688:/// could not be confirmed. Clearing bus mastering only stops new requests; it does not
1689:/// prove earlier transactions drained, and the IOMMU mapping stays live. So the memory is
1691:/// latched "recovery required" so no later open re-enables mastering or boots again.
1692:struct ParkedR595 {
1695:    /// Why it is parked: `true` = the device may still address the memory (reset
1704:const MAX_PARKED_R595: usize = 4;
1705:static mut R595_PARKED: [ParkedR595; MAX_PARKED_R595] = [const {
1706:    ParkedR595 {
1713:}; MAX_PARKED_R595];
1716:/// apart from the parking table so the latch survives even when no parking slot is left;
1723:/// check, the boot and `R595_PARKED` across GPUs and entry paths.
1740:        R595_BOOT_BUSY.store(false, core::sync::atomic::Ordering::Release);
1756:    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
1768:/// Whether `gpu_id` still has parked R595 memory (either reason). Callers hold the R595
1771:    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| p.active && p.gpu_id == gpu_id) }
1774:/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
1775:fn r595_park_slot_free() -> bool {
1776:    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| !p.active) }
1782:fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
1783:    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
1784:    let slot = parked.iter_mut().find(|p| !p.active);
2174:/// Releases every buffer the R595 boot allocated, payloads included. Returns `false` if
2175:/// any buffer failed to release; those stay in their workspace slots (Codex J13), so the
2176:/// caller must keep the workspace and its DMA context (`retire_r595`).
2178:fn release_r595(ws: &mut GspWorkspace, dma: &mut LinuxDma) -> bool {
2181:    let mut ok = release_slot(&mut ws.r595_queue, dma);
2183:        ok &= release_slot(slot, dma);
2185:    ok &= release_slot(&mut ws.r595_libos, dma);
2186:    ok &= release_slot(&mut ws.r595_rmargs, dma);
2187:    ok &= release_slot(&mut ws.r595_state_monitor, dma);
2188:    ok &= release_slot(&mut ws.r595_flush, dma);
2189:    ok &= release_slot(&mut ws.r595_wpr, dma);
2190:    ok &= release_slot(&mut ws.r595_fmc_image, dma);
2191:    ok &= release_slot(&mut ws.r595_fmc_params, dma);
2192:    ok &= release_slot(&mut ws.r595_notify, dma);
2193:    ok &= release_slot(&mut ws.bootloader_dma, dma);
2194:    ok &= release_slot(&mut ws.crash_report_dma, dma);
2195:    ok &= release_slot(&mut ws.signature_dma, dma);
2196:    ok &= release_slot(&mut ws.radix3_dma, dma);
2198:        ok &= release_slot(slot, dma);
2201:        ok &= release_slot(slot, dma);
2207:/// or GSP confirmed halted). Any buffer that fails to release, or a DMA context that fails
2208:/// to close, keeps the whole workspace and context owned in the parking table (as "cleanup
2212:fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
2213:    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
2218:    park_r595(gpu_id, ws, dma, false);
2253:        // Owned by the workspace before anything can fail, so `release_r595` finds it.
2377:    fn nv_rs_pci_bus_master(pci: *mut core::ffi::c_void, enabled: bool) -> i32;
2381:unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
2382:    unsafe { nv_rs_pci_bus_master(pci, false) }
2395:    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
2489:    // Registers last; GSP falcon registers only once FSP released the target mask.
2649:    // Terminal note for every exit, after retirement or parking (Codex round 16): 0 on
2670:    /// Bootstrap availability, recovery latch, park/live-slot admission.
2676:    /// `pci_set_master`.
2677:    BusMaster = 4,
2680:    /// Teardown: clock-boost disable, release or park.
2707:    // A previous boot left memory the device may still address: never re-enable mastering
2713:    // Every failure from here on may park the workspace and DMA context. Admit the boot
2714:    // only if a parking slot is free, so a park never falls into the overflow path that
2716:    if !r595_park_slot_free() {
2736:        let _ = retire_r595(gpu_id, pci, ws, dma);
2743:    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
2762:        // mastering is enabled (read-only; checked again where stock checks it).
2765:        // stale mapping, which this boot could neither safely keep nor restore.
2778:        let _ = retire_r595(gpu_id, pci, ws, dma);
2781:    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
2783:    *phase = R595Phase::BusMaster;
2784:    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
2785:        let _ = retire_r595(gpu_id, pci, ws, dma);
2911:            target_mask_released: false,
2936:                bootstrap.target_mask_released,
3073:    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
3116:    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
3118:        // stops mastering, verified by config readback (Codex rounds 17 and 31). A boot
3119:        // that is torn down here (levels 1..8 keep no session) needs no mastering after,
3120:        // and the next boot re-enables it. A failed clear parks everything.
3121:        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
3122:            // Mastering could not be confirmed off: never free what the device might still
3125:            park_r595(gpu_id, ws, dma, true);
3130:        // before mastering stopped get 1 ms to drain first.
3132:            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
3140:            if restored != Some((0, 0)) {
3142:                // stop the function from mastering whatever an unload left running.
3144:                if unsafe { nv_rs_bus_master_off(pci) } != 0 {
3147:                park_r595(gpu_id, ws, dma, true);
3151:        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
3153:        if !retire_r595(gpu_id, pci, ws, dma) {
3159:        // BME clear is noted; the memory stays owned either way.
3160:        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
3164:        park_r595(gpu_id, ws, dma, true);
3192:        park_r595(gpu_id, ws, dma, true);
3301:            wpr_dma.release(&mut dma);
3309:            cmdq_dma.release(&mut dma);
3310:            wpr_dma.release(&mut dma);
3320:        msgq_dma.release(&mut dma);
3321:        cmdq_dma.release(&mut dma);
3322:        wpr_dma.release(&mut dma);
3328:    // payload address, so the buffers can only be released after a confirmed reset.
3492:            // reached the register lease cannot have handed GSP anything, so it releases
3497:                    b.release(&mut dma);
3500:                    b.release(&mut dma);
3503:                    b.release(&mut dma);
3506:                    b.release(&mut dma);
3508:                release_radix3_data(&mut state.radix3_data, &mut dma);
3509:                msgq_dma.release(&mut dma);
3510:                cmdq_dma.release(&mut dma);
3511:                wpr_dma.release(&mut dma);

 succeeded in 0ms:
    35	
    36	Other evidence:
    37	- No `NVDUMP` failure dump was printed, which is correct for a pass.
    38	- There was no park (`dead000x`).
    39	- The buffers were released, after the flush pair was verifiably restored to 0/0.
    40	
    41	## Root cause of attempts 2–3: the leading explanation, strongly supported
    42	
    43	Attempts 2 and 3 reached GSP-RM, which answered INIT_DONE with `0x40` (`NV_ERR_INVALID_STATE`).
    44	Attempt 1 most likely failed the same way: the strict header check it still had threw the reply
    45	away.
    46	
    47	- **Stock.** Kernel RM, as a GSP client, programs `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`
    48	  (0x8a1d58/5c) in `kmemsysConstructEngine`, before GSP boots
    49	  (`kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`).
    50	- **GSP-RM.** It only asserts the pair, in `kmemsysStatePreLoad` →
    51	  `kmemsysAssertSysmemFlushBufferValid_GB10B`. A zero/zero pair returns `NV_ERR_INVALID_STATE`.
    52	- **Ours.** We never programmed it. Attempt 4 adds this, plus one extra page allocation that
    53	  slightly changes the DMA layout, and the failure disappeared.
    54	
    55	Codex round 31 confirmed the PASS but qualified the attribution. Attempts 2 and 3 never recorded
    56	the flush pair or the failing firmware call site, so this is correlation backed by stock source,
    57	not a firmware-side trace. A controlled run would prove causation: the same build with only the
    58	flush programming disabled, with allocation and layout held fixed. Nothing else changed between
    59	the failing and passing builds.
    60	
    61	The earlier `GspSystemInfo` fixes from the oracle run were real divergences from stock and stay
    62	in. They were not this failure.
    63	
    64	## Scorer fix
    65	
    66	The serial console is shared, so a kernel message landed in the middle of the guest's open-result
    67	line:
    68	
    69	    GB202_R595_OPEN_[    4.936387] nvidia_rs ...: bringup note 47530007 00000000
    70	    RC=0
    71	
    72	The first `--score` therefore said FAIL. `vfio_gb202_plan.py --score` now:
    73	- normalises CR/LF;
    74	- removes a kernel message that starts mid-line, which rejoins the guest line.
    75	
    76	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
    77	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
    78	
    79	## Teardown hardening after the PASS (Codex round 31)
    80	
    81	- **Scorer.** The rejoin is now limited to a line that starts with a guest marker fragment. Every
    82	  marker is counted wherever it appears: exactly one START, open result, PASS, and no FAIL. The
    83	  stage-3 note must come from `nvidia_rs` on the same BDF as the stage-2 note before it. Newer
    84	  archives print the loaded module's digest, which is checked against the archived one.
    85	  Adversarial fixtures (a FAIL behind a stray prefix, a second open result) now score FAIL.
    86	- **DMA.** On every Release, bus mastering is now cleared and verified first. Then 1 ms passes
    87	  for posted writes to drain, the flush pair goes back to 0/0, and only then are pages freed. A
    88	  failed clear parks everything. Attempt 4's own teardown left BME on (post-open command word
    89	  `0x0107`); the capture shows no harm.
    90	
    91	## GPU state and safe return
    92	
    93	GSP-RM was unloaded and halted, and every buffer was released after the flush pair was restored.
    94	This is the cleanest end state of any run so far. Return the GPU by the usual procedure: reset
    95	while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
tokens used
83,624
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **The scorer can turn FAIL into PASS.** I reproduced it by placing `noise[ 4.97] printk` immediately before a standalone `GB202_R595_ATTEMPT_FAIL` in an otherwise passing record. The substitution deletes the newline, leaving `noiseGB202_R595_ATTEMPT_FAIL`, which the anchored verdict check misses. A second `OPEN_RC=1` or `OPEN_RC=0` disappears the same way. Only stage 3 is scoped after START, and its regex accepts any driver or BDF. | [vfio_gb202_plan.py:210](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:210), [vfio_gb202_plan.py:215](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:215) | Preserve raw markers. Repair only a recognized split marker around a complete expected printk. Reject ambiguous fragments and duplicate starts, opens, or verdicts. Require ordered notes from `nvidia_rs` on the selected BDF. |
| High | **DMA safety after retirement remains unproven.** Exit `07=0` implies the driver read back `0/0`, released its buffers, and closed the DMA context. The post-open PCI command word is `0x0107`, with BME set. GSP HALTED and flush-register readback establish neither completion of outstanding DMA nor quiescence of other requesters. The capture shows no resulting corruption. | [serial:460](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:460), [serial:463](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:463), [gsp_bringup.rs:3119](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3119), [restore:3134](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3134), [retirement:2213](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2213) | Establish device-wide quiescence before zeroing the target and freeing pages. For this terminal level-1 path, clear and verify BME and account for in-flight transactions. Park the buffers if completion cannot be established. |
| Medium | **The flush pair is the leading explanation for attempts 2 and 3.** Both recorded `INIT_DONE=0x40`. Stock returns that status for a zero pair. Attempt 4 alone measured `0/0`, programmed `0x01148000/0`, and passed. Neither earlier run recorded the pair or the failing firmware call site. The new page allocation also changes DMA layout. Attempt 1 has no INIT_DONE result. | [attempt 2:526](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-2-serial.log:526), [attempt 3:516](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-3-serial.log:516), [stock check:84](/mnt/6tb/nvdriver/target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c:84), [allocation:2269](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2269), [attempt 4:448](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:448), [attempt 1:447](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-1-serial.log:447) | Qualify “root cause confirmed.” A firmware call-site trace or a controlled comparison holding allocation and layout fixed would distinguish causation from correlation. |
| Low | **The early notes support the reported sequence.** `02=9` identifies GB20x, `01=1` marks entry, and `03=0457f7f0` records firmware byte count. The archived 595.99.02 image matches that count. `08/09` are admission reads, `0a/0b` are programming readbacks checked against the allocated address, and `01=2` follows the WPR write and flush. | [serial:445](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:445), [family/stage:3232](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3232), [firmware:3275](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3275), [admission:2766](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2766), [readback:2824](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2824), [WPR:2876](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2876) | Label `03` as byte count and cite the archive digest for image identity. |
| Low | **The success chain holds.** `23=2d03` follows acceptance of sequence-zero INIT_DONE with raw result zero and a matched `SET_GUEST_SYSTEM_INFO` reply. `20/21` follow successful static-info decoding and report 97,887 MiB and handle `c2000006`. `05=0` requires both successful unload RPC and halt. `06=3` records valid MAILBOX0 suspend and CPUCTL HALTED reads. `04=3` counts three **other events**. `01=3` is the success stage. | [serial:453](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:453), [INIT_DONE:532](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:532), [reply matching:879](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:879), [post-init notes:3001](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3001), [unload observations:637](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:637), [combined status:667](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:667), [event count/stage:3067](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3067) | Give `04` its own timeline entry and decoder label. Describe `05` as combined unload-and-halt status. |
| Info | **The raw capture supports one attempt-4 open.** It contains one boot, a 05:00:20 UTC guest clock, one START, and 16 live `nvidia_rs` notes on `0000:00:03.0`. All 16 recur with identical timestamps in the scripted `dmesg` replay. The split open result encloses exactly the replayed exit note. One guest PASS and power-down follow. QEMU rc is 0, the archived module hashes to `f06c3e79…`, and attempts 1–3 still score FAIL with rc 0. The reused log and rc paths leave no tamper-evident run binding. | [clock:373](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:373), [START:439](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:439), [split:460](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:460), [replay:477](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:477), [guest init:19](/mnt/6tb/nvdriver/target/vm-gb202/root/init:19), [decoder:44](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:44), [runner:3](/mnt/6tb/nvdriver/run-attempt.sh:3), [qemu.rc:1](/mnt/6tb/nvdriver/target/vm-gb202/qemu.rc:1) | Bind the serial log, rc, and module/firmware hashes to one run ID. Add `-no-reboot` to the actual runner. |

PASS CONFIRMED

exec
/bin/bash -lc "sed -n '1,47p' tools/blackwell/vfio_gb202_plan.py
ls target/vm-gb202/module.sha256" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
target/vm-gb202/module.sha256

exec
/bin/bash -lc "grep -nE 'teardown_r595|r595_live|R595_.*LIVE|install_r595|sleep_ms' src/nvidia/kernel/gsp_bringup.rs
nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | head -20" in /mnt/6tb/nvdriver
 succeeded in 0ms:
1401:    fn teardown_r595(&mut self) {
1474:            self.teardown_r595();
2332:const R595_LIVE_SESSION_ENABLED: bool = false;
2721:    if level >= 9 && R595_LIVE_SESSION_ENABLED {
3022:        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
3078:        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
3170:        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
3180:fn install_r595_session(
     1	# GB202 R595 attempt 4: analysis (2026-12-04) — PASS
     2	
     3	This is the first time **our Rust driver brought GSP-RM 595.99.02 up on a real GB202** (RTX PRO 6000
     4	Blackwell, 10de:2bb1) and unloaded it cleanly.
     5	
     6	**Run:**
     7	- Approved at 13:59 JST. The operator ran `run-attempt.sh`.
     8	- Module `f06c3e79…`, gate 1, `bringup=1`: the attempt-3 build plus the FB hub sysmem-flush fix.
     9	- Same VFIO q35 guest as before.
    10	
    11	**Logs:**
    12	- This run: `reports/blackwell-gb202-r595-attempt-4-serial.log`
    13	- Attempts 1–3: `reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log`
    14	
    15	**Verdict:** `vfio_gb202_plan.py --score` reports **PASS**: QEMU rc 0, `GB202_R595_OPEN_RC=0`, the
    16	stage-3 note, and `GB202_R595_ATTEMPT_PASS`.
    17	
    18	## Timeline (guest clock, decoded with `tools/blackwell/decode_r595_notes.py`)
    19	
    20	| t (s) | Note | Meaning |

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1380,1472p;3030,3197p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1380	            gpu_id: 0,
  1381	            pci: ptr::null_mut(),
  1382	            family: ArchFamily::Turing,
  1383	            engine: GspRpcEngine::new(RingIndices::new(GSP_RING_PAGES), GSP_RPC_POLL_ITERS),
  1384	            workspace: ptr::null_mut(),
  1385	            dma: None,
  1386	            wpr_dma: None,
  1387	            cmdq_dma: None,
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
  1402	        let link = self.engine.r595;
  1403	        let ws = self.workspace;
  1404	        let Some(mut dma) = self.dma.take() else {
  1405	            return;
  1406	        };
  1407	        let mut host = GspPciHost {
  1408	            pci: self.pci,
  1409	            reg_save_area: [0; 8],
  1410	            queue: None,
  1411	        };
  1412	        let mut rpc = link.rpc;
  1413	        let unloaded = {
  1414	            let (q, elem, queue, pages) = unsafe {
  1415	                (
  1416	                    &mut (*ws).r595_q,
  1417	                    &mut (*ws).r595_elem,
  1418	                    (*ws).r595_queue.as_ref(),
  1419	                    &(*ws).r595_queue_pages,
  1420	                )
  1421	            };
  1422	            let mut mem = DmaQueueMem {
  1423	                dma: &mut dma,
  1424	                buf: queue,
  1425	                pages,
  1426	                len: (R595_QUEUE_PAGES as usize) * 0x1000,
  1427	            };
  1428	            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  1429	                &mut host,
  1430	                q,
  1431	                &mut mem,
  1432	                elem,
  1433	                &mut rpc,
  1434	                nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  1435	            )
  1436	        };
  1437	        if link.clock_boost {
  1438	            let _ = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  1439	                &mut host,
  1440	                unsafe { &mut (*ws).r595_fsp_pkt },
  1441	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  1442	            );
  1443	        }
  1444	        if rpc.fatal {
  1445	            r595_latch_recovery(self.gpu_id);
  1446	        }
  1447	        let note_val = match unloaded.status {
  1448	            Ok(()) => 0,
  1449	            Err(s) => 0x8000_0000 | s.0,
  1450	        };
  1451	        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1452	        let decision =
  1453	            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
  1454	        let owned = HeapWorkspace(unsafe { NonNull::new_unchecked(ws) });
  1455	        self.workspace = ptr::null_mut();
  1456	        self.engine.r595 = R595Link::NONE;
  1457	        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  1458	            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
  1459	        } else {
  1460	            if unsafe { nv_rs_bus_master_off(self.pci) } != 0 {
  1461	                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  1462	            }
  1463	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  1464	            park_r595(self.gpu_id, owned, dma, true);
  1465	        }
  1466	        self.active = false;
  1467	        self.gpu_id = 0;
  1468	        self.pci = ptr::null_mut();
  1469	    }
  1470	
  1471	    #[inline(never)]
  1472	    fn teardown(&mut self) {
  3030	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  3031	            &mut host,
  3032	            &mut state.r595_q,
  3033	            &mut mem,
  3034	            &mut state.r595_elem,
  3035	            &mut rpc,
  3036	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  3037	        );
  3038	        halted = unloaded.halted;
  3039	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  3040	        // halt still lets the buffers go, but the reset requirement must outlive them.
  3041	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  3042	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  3043	            r595_latch_recovery(gpu_id);
  3044	        }
  3045	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  3046	        // the suspend / HALTED observations (bit 1 / bit 0).
  3047	        unsafe {
  3048	            nv_rs_bringup_note(
  3049	                pci,
  3050	                NOTE_GSP_UNLOAD,
  3051	                match unloaded.status {
  3052	                    Ok(()) => 0,
  3053	                    Err(s) => 0x8000_0000 | s.0,
  3054	                },
  3055	            );
  3056	            nv_rs_bringup_note(
  3057	                pci,
  3058	                NOTE_GSP_UNLOAD_STATE,
  3059	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  3060	            );
  3061	        }
  3062	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  3063	        // follows does not replace it.
  3064	        post_init.map_err(status_errno)?;
  3065	        unloaded.status.map_err(status_errno)?;
  3066	        unsafe {
  3067	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  3068	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  3069	        }
  3070	        Ok(())
  3071	    })();
  3072	
  3073	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  3074	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  3075	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  3076	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  3077	    if let (Some(rpc), Ok(())) = (keep, &res) {
  3078	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  3079	        return Ok(());
  3080	    }
  3081	    if res.is_ok() {
  3082	        *phase = R595Phase::Teardown;
  3083	    }
  3084	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  3085	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  3086	    // stock attempts it and only logs a failure.
  3087	    if clock_boost {
  3088	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  3089	            let mut host = R595Host {
  3090	                regs: &mut guard,
  3091	                reg_save_area: [0; 8],
  3092	            };
  3093	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  3094	                &mut host,
  3095	                &mut ws.as_mut().r595_fsp_pkt,
  3096	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  3097	            )
  3098	            .is_err()
  3099	            {
  3100	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  3101	            }
  3102	        } else {
  3103	            // The register lock was not available: clock boost was left enabled.
  3104	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  3105	        }
  3106	    }
  3107	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  3108	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  3109	    let _ = touched;
  3110	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  3111	        cot_sent,
  3112	        halted,
  3113	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  3114	        cot_sent && !halted && stop_gsp_engine(lease, family),
  3115	    );
  3116	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  3117	        // Before anything the device might address is freed or retargeted, the function
  3118	        // stops mastering, verified by config readback (Codex rounds 17 and 31). A boot
  3119	        // that is torn down here (levels 1..8 keep no session) needs no mastering after,
  3120	        // and the next boot re-enables it. A failed clear parks everything.
  3121	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3122	            // Mastering could not be confirmed off: never free what the device might still
  3123	            // address. Keep everything owned and require a reset (Codex round 18).
  3124	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3125	            park_r595(gpu_id, ws, dma, true);
  3126	            return Err(res.err().unwrap_or(-5));
  3127	        }
  3128	        // The flush page is about to be freed: the FB hub must verifiably name nothing again
  3129	        // (the reset pair this boot was admitted with). Posted writes the function issued
  3130	        // before mastering stopped get 1 ms to drain first.
  3131	        if flush_touched {
  3132	            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
  3133	                let mut host = R595Host {
  3134	                    regs: &mut guard,
  3135	                    reg_save_area: [0; 8],
  3136	                };
  3137	                nv_rs_core::gpu::gsp_sequencer::SequencerHost::delay_us(&mut host, 1000);
  3138	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
  3139	            });
  3140	            if restored != Some((0, 0)) {
  3141	                // The register may still name the page: keep it (and everything) owned, and
  3142	                // stop the function from mastering whatever an unload left running.
  3143	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  3144	                if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3145	                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3146	                }
  3147	                park_r595(gpu_id, ws, dma, true);
  3148	                return Err(res.err().unwrap_or(-5));
  3149	            }
  3150	        }
  3151	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  3152	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  3153	        if !retire_r595(gpu_id, pci, ws, dma) {
  3154	            return Err(res.err().unwrap_or(-5));
  3155	        }
  3156	    } else {
  3157	        // The COT may have been published and the halt is unconfirmed: contain (no new
  3158	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  3159	        // BME clear is noted; the memory stays owned either way.
  3160	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3161	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3162	        }
  3163	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  3164	        park_r595(gpu_id, ws, dma, true);
  3165	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  3166	        return Err(res.err().unwrap_or(-5));
  3167	    }
  3168	    match res {
  3169	        // Without a live R595 session the boot was torn down again.
  3170	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  3171	        other => other,
  3172	    }
  3173	}
  3174	
  3175	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  3176	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
  3177	/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
  3178	/// at boot entry under the R595 boot claim.
  3179	#[inline(never)]
  3180	fn install_r595_session(
  3181	    gpu_id: u32,
  3182	    pci: *mut c_void,
  3183	    family: ArchFamily,
  3184	    ws: HeapWorkspace,
  3185	    dma: LinuxDma,
  3186	    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
  3187	    clock_boost: bool,
  3188	) {
  3189	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  3190	    let Some(slot) = pool.sessions.iter_mut().find(|s| !s.active) else {
  3191	        // Unreachable: checked at entry. Never free memory a running GSP addresses.
  3192	        park_r595(gpu_id, ws, dma, true);
  3193	        return;
  3194	    };
  3195	    slot.active = true;
  3196	    slot.gpu_id = gpu_id;
  3197	    slot.pci = pci;

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2720,2865p'
grep -R -n --include='*.c' 'int nv_rs_pci_bus_master' kernel-open src" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2720	    // anything is booted (the boot claim keeps it free until install).
  2721	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
  2722	        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
  2723	        if !pool.sessions.iter().any(|s| !s.active) {
  2724	            return Err(-12);
  2725	        }
  2726	    }
  2727	    let layout = SharedQueueLayout::silicon_default();
  2728	    *phase = R595Phase::Prepare;
  2729	    let mut ws = HeapWorkspace::allocate()?;
  2730	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2731	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2732	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2733	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2734	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2735	    if let Err(e) = prepared {
  2736	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2737	        return Err(e);
  2738	    }
  2739	
  2740	    *phase = R595Phase::PreBootChecks;
  2741	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2742	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2743	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2744	    // (stock marks it so), so the latch is set even though nothing was published.
  2745	    let admitted = (|| {
  2746	        let mut guard = unsafe { lease.lock_register_io() }?;
  2747	        let mut probe = R595Host {
  2748	            regs: &mut guard,
  2749	            reg_save_area: [0; 8],
  2750	        };
  2751	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2752	            &mut probe,
  2753	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2754	        )
  2755	        .map_err(|e| {
  2756	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2757	                r595_latch_recovery(gpu_id);
  2758	            }
  2759	            status_errno(e)
  2760	        })?;
  2761	        // A live WPR2 means an earlier GSP may still run and DMA: refuse before bus
  2762	        // mastering is enabled (read-only; checked again where stock checks it).
  2763	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe).map_err(status_errno)?;
  2764	        // The FB hub sysmem-flush pair must be the reset value: anything else may name a
  2765	        // stale mapping, which this boot could neither safely keep nor restore.
  2766	        let flush = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_read_sysmem_flush(&mut probe)
  2767	            .map_err(status_errno)?;
  2768	        unsafe {
  2769	            nv_rs_bringup_note(pci, NOTE_R595_FLUSH, flush.0);
  2770	            nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 1, flush.1);
  2771	        }
  2772	        if flush != (0, 0) {
  2773	            return Err(-16);
  2774	        }
  2775	        Ok(())
  2776	    })();
  2777	    if let Err(e) = admitted {
  2778	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2779	        return Err(e);
  2780	    }
  2781	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2782	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2783	    *phase = R595Phase::BusMaster;
  2784	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2785	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2786	        return Err(-5);
  2787	    }
  2788	    let mut touched = false;
  2789	    let mut cot_sent = false;
  2790	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2791	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  2792	    let mut halted = false;
  2793	    let mut clock_boost = false;
  2794	    // Set before the first FB hub sysmem-flush write: from then on the registers may name
  2795	    // our page, and the page may only go once they verifiably hold the reset pair again.
  2796	    let mut flush_touched = false;
  2797	    *phase = R595Phase::Boot;
  2798	    let res = (|| {
  2799	        let mut guard = unsafe { lease.lock_register_io() }?;
  2800	        {
  2801	            let mut probe = R595Host {
  2802	                regs: &mut guard,
  2803	                reg_save_area: [0; 8],
  2804	            };
  2805	            let st = ws.as_mut();
  2806	            // kgspInitRm: tmrSetCurrentTime after GFW boot (status ignored, as stock), the
  2807	            // offset published as `sysTimerOffsetNs`.
  2808	            let t = crate::clock::LinuxClock.system_time();
  2809	            let os_ns = (u64::from(t.seconds) * 1_000_000 + u64::from(t.microseconds)) * 1000;
  2810	            let off = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_set_current_time(&mut probe, os_ns)
  2811	                .unwrap_or(0);
  2812	            let o = nv_rs_core::gpu::gsp_sysinfo_595::SYS_TIMER_OFFSET_NS_OFFSET;
  2813	            for (i, b) in off.to_le_bytes().iter().enumerate() {
  2814	                st.r595_sysinfo[o + i] = *b;
  2815	            }
  2816	            // kmemsysConstructEngine (GSP client): the sysmem flush page must be programmed
  2817	            // before GSP-RM starts, which only asserts it (attempts 2 and 3: INIT_DONE
  2818	            // NV_ERR_INVALID_STATE with it unset).
  2819	            let flush_pa = st.r595_flush.as_ref().ok_or(-12)?.mapping.address;
  2820	            let words = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_sysmem_flush_words(flush_pa)
  2821	                .map_err(status_errno)?;
  2822	            flush_touched = true;
  2823	            // One readback sample: logged (what GSP-RM will find) and compared.
  2824	            let rb = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut probe, words)
  2825	                .map_err(status_errno)?;
  2826	            unsafe {
  2827	                nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 2, rb.0);
  2828	                nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 3, rb.1);
  2829	            }
  2830	            if rb != words {
  2831	                return Err(-5);
  2832	            }
  2833	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  2834	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  2835	                &mut probe,
  2836	                &mut st.r595_fsp_pkt,
  2837	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2838	            );
  2839	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  2840	                clock_boost as u8;
  2841	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  2842	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  2843	                .map_err(status_errno)?;
  2844	        }
  2845	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  2846	            // An unreadable FB-size register must not size the WPR heap.
  2847	            match guard.read(a) {
  2848	                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
  2849	                _ => Err(NvStatus(0x40)),
  2850	            }
  2851	        })
  2852	        .map_err(status_errno)?;
  2853	        let state = ws.as_mut();
  2854	        let payload = payload_boot_dma(state)?;
  2855	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  2856	        let cfg = GspBootConfig {
  2857	            boot_id,
  2858	            fb_size,
  2859	            wpr_meta_dma: wpr.mapping.address,
  2860	            radix3_elf_dma: payload.0,
  2861	            bootloader_dma: payload.3 .0,
  2862	            bootloader_size: payload.3 .1,
  2863	            signature_dma: payload.1,
  2864	            crash_report_dma: payload.2,
  2865	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
kernel-open/nvidia/pci_adapter.c:277:int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '267,307p'
grep -n 'fn delay_us' src/nvidia/kernel/gsp_bringup.rs
grep -n -A18 'pub fn gb20x_write_sysmem_flush' src/nvidia/src/gpu/gsp_boot_gb20x.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
737:    fn delay_us(&mut self, us: u32) {
826:    fn delay_us(&mut self, us: u32) {
2155:    fn delay_us(&mut self, us: u32) {
3561:        fn delay_us(&mut self, _us: u32) {}
453:pub fn gb20x_write_sysmem_flush(
454-    h: &mut impl SequencerHost,
455-    pair: (u32, u32),
456-) -> Result<(u32, u32), NvStatus> {
457-    h.write32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI, pair.1)?;
458-    h.write32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, pair.0)?;
459-    gb20x_read_sysmem_flush(h)
460-}
461-
462-#[cfg(test)]
463-mod tests;

exec
/bin/bash -lc "nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | sed -n '438,463p;489,495p'
grep -R -inE 'transactions? pending|drain.*posted|posted.*drain' kernel-open/nvidia src/nvidia/kernel --include='*.c' --include='*.rs' | head -45" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   438	[    0.441200] Run /init as init process
   439	GB202_R595_ATTEMPT_START level=1
   440	[    0.446800] nvidia_rs: loading out-of-tree module taints kernel.
   441	[    0.446807] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
   442	[    0.449488] ACPI: \_SB_.GSIH: Enabled at IRQ 23
   443	[    0.449570] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
   444	[    0.449594] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
   445	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
   446	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
   447	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
   448	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
   449	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
   450	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
   451	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
   452	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
   453	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
   454	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
   455	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
   456	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
   457	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
   458	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
   459	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
   460	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
   461	RC=0
   462	GB202_R595_CONFIG_BEGIN
   463	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
   489	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
   490	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
   491	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
   492	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
   493	GB202_R595_ATTEMPT_PASS
   494	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
   495	[    4.950887] reboot: Power down

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1685,1696p;2147,2166p;2320,2334p'
grep -R -n --include='*.c' --include='*.rs' 'nv_rs_pci_bus_master(' src kernel-open/nvidia | head -30" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1685	static mut GSP_SESSIONS: GspSessionPool = GspSessionPool::new();
  1686	
  1687	/// R595 boot memory that FSP / GSP-FMC may still address after a failed boot whose stop
  1688	/// could not be confirmed. Clearing bus mastering only stops new requests; it does not
  1689	/// prove earlier transactions drained, and the IOMMU mapping stays live. So the memory is
  1690	/// never freed here: it stays owned (reachable) until a verified reset, and the GPU is
  1691	/// latched "recovery required" so no later open re-enables mastering or boots again.
  1692	struct ParkedR595 {
  1693	    gpu_id: u32,
  1694	    active: bool,
  1695	    /// Why it is parked: `true` = the device may still address the memory (reset
  1696	    /// required, latched in `R595_RECOVERY`); `false` = host cleanup failed after the
  2147	        self.regs.read32(offset)
  2148	    }
  2149	    fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
  2150	        self.regs.write32(offset, value)
  2151	    }
  2152	}
  2153	
  2154	impl SequencerHost for R595Host<'_> {
  2155	    fn delay_us(&mut self, us: u32) {
  2156	        unsafe { nv_rs_os_busy_us(us) };
  2157	    }
  2158	    fn store_reg(&mut self, index: u32, value: u32) -> Result<(), NvStatus> {
  2159	        let slot = self
  2160	            .reg_save_area
  2161	            .get_mut(index as usize)
  2162	            .ok_or(NvStatus::INVALID_ARGUMENT)?;
  2163	        *slot = value;
  2164	        Ok(())
  2165	    }
  2166	    fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
  2320	    Ok(())
  2321	}
  2322	
  2323	/// The GB20x FSP chain-of-trust start (`gsp_boot_gb20x`) is wired end to end but stays
  2324	/// off until a hardware bring-up session (VFIO guest, explicit approval) turns it on.
  2325	/// Booter Load (TU10x–AD10x) and GH100/GB10x are not implemented for R595.
  2326	const R595_GB20X_FSP_BOOT_ENABLED: bool = false;
  2327	
  2328	/// R595 live session (level >= 9) is held back (Codex round 10): the forwarding layer it
  2329	/// plugs into needs a common session lock, a guarded session reference, the runtime-worker
  2330	/// success path, last-close/PCI-removal teardown, and the stock CONTROL/ALLOC contracts
  2331	/// first. Until then level >= 9 boots, unloads and returns `-EOPNOTSUPP` as before.
  2332	const R595_LIVE_SESSION_ENABLED: bool = false;
  2333	
  2334	/// The gate's value as a string in the built module, so the trial tooling can check the
src/nvidia/kernel/pci.rs:46:    fn nv_rs_pci_bus_master(pci: *mut c_void, enabled: bool) -> i32;
src/nvidia/kernel/pci.rs:784:        status(nv_rs_pci_bus_master(self.raw.as_ptr(), enabled))
src/nvidia/kernel/gsp_bringup.rs:2377:    fn nv_rs_pci_bus_master(pci: *mut core::ffi::c_void, enabled: bool) -> i32;
src/nvidia/kernel/gsp_bringup.rs:2382:    unsafe { nv_rs_pci_bus_master(pci, false) }
src/nvidia/kernel/gsp_bringup.rs:2784:    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
src/nvidia/kernel/devinit_bringup.rs:32:    fn nv_rs_pci_bus_master(pci: *mut c_void, enabled: bool) -> i32;
src/nvidia/kernel/devinit_bringup.rs:414:        let _ = unsafe { nv_rs_pci_bus_master(pci, true) };
src/nvidia/kernel/acr_bringup.rs:69:    fn nv_rs_pci_bus_master(pci: *mut c_void, enabled: bool) -> i32;
src/nvidia/kernel/acr_bringup.rs:1919:        && unsafe { nv_rs_pci_bus_master(pci, false) } == 0
src/nvidia/kernel/acr_bringup.rs:2015:    let mastering = dma.is_some() && unsafe { nv_rs_pci_bus_master(pci, true) } == 0;
src/nvidia/kernel/acr_bringup.rs:2025:                let _ = unsafe { nv_rs_pci_bus_master(pci, false) };
src/nvidia/kernel/pci-fixtures.c:72: CHECK(!nv_rs_pci_bus_master(lease,true)&&p.master);CHECK(!nv_rs_pci_bus_master(lease,false)&&!p.master);p.bme_stuck=true;CHECK(!nv_rs_pci_bus_master(lease,true));CHECK(nv_rs_pci_bus_master(lease,false)==-EIO&&p.master);p.bme_stuck=false;CHECK(!nv_rs_pci_bus_master(lease,true)&&p.master);CHECK(nv_rs_pci_get(lease));nv_rs_pci_mark_removed(lease);CHECK(nv_rs_pci_is_removed(lease));CHECK(nv_rs_pci_read32(lease,0,&v)==-ENODEV);CHECK(nv_rs_pci_write32(lease,0,0)==-ENODEV);CHECK(nv_rs_pci_dma_acquire(lease,32)==-ENODEV);CHECK(nv_rs_pci_bus_master(lease,true)==-ENODEV);
src/nvidia/kernel/bar1_bringup.rs:55:    fn nv_rs_pci_bus_master(pci: *mut c_void, enabled: bool) -> i32;
src/nvidia/kernel/bar1_bringup.rs:479:    if !master_was_on && unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
src/nvidia/kernel/bar1_bringup.rs:643:        let _ = unsafe { nv_rs_pci_bus_master(pci, false) };
kernel-open/nvidia/pci_adapter.c:277:int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)

exec
/bin/bash -lc "python3 -B - <<'PY'
import runpy, contextlib, io, json
from pathlib import Path
from types import SimpleNamespace
s = runpy.run_path('tools/blackwell/vfio_gb202_plan.py')['score']
f=lambda t: SimpleNamespace(is_file=lambda: True, read_text=lambda **kw:t)
a=Path('reports/blackwell-gb202-r595-attempt-4-serial.log').read_text()
p='GB202_R595_'
start=p+'ATTEMPT_START level=1\\n'
notes=''.join(f'[  1.{k}] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000{k}\\n' for k in (2,3))
end=p+'OPEN_RC=0\\n'+p+'ATTEMPT_PASS\\n'
base=start+notes+end
ref=Path('target/vm-gb202/module.sha256').read_text().strip()
sha=p+'MODULE_SHA256='
for label,t in [('archive '+str(k),Path(f'reports/blackwell-gb202-r595-attempt-{k}-serial.log').read_text()) for k in range(1,5)]+[('literal FAIL inside removed text',a.replace('47530007 00000000\\nRC=0','47530007 00000000 '+p+'ATTEMPT_FAIL\\nRC=0')),('split prefix hides extra open',base+'GB202_[ 5.1] kernel message\\nR595_OPEN_RC=1\\n'),('standalone FAIL',base+p+'ATTEMPT_FAIL\\n'),('open/pass only before START',end+start+notes),('wrong driver',base.replace('] nvidia_rs','] other_driver')),('different BDF',base.replace('03.0: bringup note 47530001 00000003','04.0: bringup note 47530001 00000003')),('notes inside other-driver message',base.replace('] nvidia_rs','] other_driver: quoted ] nvidia_rs')),('bad digest',base+sha+'0'*64+'\\n'),('malformed digest',base+sha+'abc\\n'),('two digests',base+sha+ref+'\\n'+sha+'0'*64+'\\n')]:
    out=io.StringIO()
    with contextlib.redirect_stdout(out): s(f(t),f('0'))
    d=json.loads(out.getvalue()); print(label,d['verdict'],d['module_digest_checked'])
PY" in /mnt/6tb/nvdriver
 succeeded in 0ms:
archive 1 FAIL False
archive 2 FAIL False
archive 3 FAIL False
archive 4 PASS False
literal FAIL inside removed text PASS False
split prefix hides extra open PASS False
standalone FAIL FAIL False
open/pass only before START PASS False
wrong driver FAIL False
different BDF FAIL False
notes inside other-driver message PASS False
bad digest FAIL True
malformed digest PASS False
two digests PASS True

exec
/bin/bash -lc "grep -n -A6 'fn delay_us(&mut self, us: u32)' src/nvidia/kernel/gsp_bringup.rs | tail -7
grep -R -n --include='*.c' -A8 'void nv_rs_os_busy_us' kernel-open/nvidia src/nvidia/kernel | head -22" in /mnt/6tb/nvdriver
 succeeded in 0ms:
2155:    fn delay_us(&mut self, us: u32) {
2156-        unsafe { nv_rs_os_busy_us(us) };
2157-    }
2158-    fn store_reg(&mut self, index: u32, value: u32) -> Result<(), NvStatus> {
2159-        let slot = self
2160-            .reg_save_area
2161-            .get_mut(index as usize)
kernel-open/nvidia/scheduling_adapter.c:15:void nv_rs_os_busy_us(u32 us) { udelay(us); }
kernel-open/nvidia/scheduling_adapter.c-16-void nv_rs_os_schedule_tick(void)
kernel-open/nvidia/scheduling_adapter.c-17-{
kernel-open/nvidia/scheduling_adapter.c-18-    set_current_state(TASK_INTERRUPTIBLE);
kernel-open/nvidia/scheduling_adapter.c-19-    schedule_timeout(1);
kernel-open/nvidia/scheduling_adapter.c-20-}
kernel-open/nvidia/scheduling_adapter.c-21-void nv_rs_os_illegal_yield(void)
kernel-open/nvidia/scheduling_adapter.c-22-{
kernel-open/nvidia/scheduling_adapter.c-23-    pr_err("nvidia_rs: attempted CPU yield in atomic or interrupt context\n");

codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **A FAIL still scores PASS.** I appended `GB202_R595_ATTEMPT_FAIL` to the printk interrupting attempt 4’s open result. The repair erased the literal FAIL before counting markers. A second `OPEN_RC=1` split immediately after `GB202_` also escaped detection. | [repair and count:211](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:211), [serial split:460](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:460) | Preserve every raw marker. Rejoin only an unambiguous split around a recognized printk, and reject unresolved marker fragments. |
| High | **Stale evidence still scores PASS.** A fixture with its only open result and PASS **before** START passed when stage 2 and 3 followed START. Another passed with both `nvidia_rs` notes quoted inside another driver’s messages. Genuine notes on different BDFs were rejected. | [open and verdict:223](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:223), [note matching:231](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:231) | Require a complete START record, then the open result, then PASS. Match complete timestamped `nvidia_rs` records on one BDF between START and PASS. |
| Medium | **The optional digest check accepts contradictory evidence.** A matching digest followed by a different digest scored PASS with `module_digest_checked=true`. A malformed digest also passed. | [guest emitter:43](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:43), [digest check:240](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:240), [reported status:249](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:249) | Allow an absent marker for legacy logs. If present, require exactly one valid in-attempt digest and a matching archive digest before reporting it checked. |
| High | **The boot Release order is corrected, but DMA drain remains unverified.** A failed BME clear emits `dead0004` and parks. After a successful clear, the flush-touched path waits 1 ms, verifies `0/0`, then retires. The wait supplies no completion evidence for earlier DMA. | [BME readback:289](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:289), [clear and park:3121](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3121), [delay and restore:3137](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3137), [retire:3153](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3153) | Establish a documented drain guarantee covering outstanding DMA before retargeting or freeing memory. Park if quiescence cannot be established. |
| Medium | **Live-session Release bypasses the fix.** It retires immediately after a confirmed halt, skipping BME clear, drain and flush restoration. The live-session gate is disabled, so this path did not affect attempt 4. | [live Release:1457](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1457), [disabled gate:2332](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2332) | Route both Release paths through the same checked teardown before enabling live sessions. |
| Info | **The root-cause qualification is supported.** The report identifies the flush pair as the leading explanation for attempts 2–3, acknowledges the DMA-layout change and names the missing firmware evidence. Offline rescoring with QEMU rc 0 returned FAIL for attempts 1–3 and PASS for attempt 4. | [attribution:41](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:41), [evidence limits:52](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:52) | None. |

OPEN
tokens used
41,739
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **A FAIL still scores PASS.** I appended `GB202_R595_ATTEMPT_FAIL` to the printk interrupting attempt 4’s open result. The repair erased the literal FAIL before counting markers. A second `OPEN_RC=1` split immediately after `GB202_` also escaped detection. | [repair and count:211](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:211), [serial split:460](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:460) | Preserve every raw marker. Rejoin only an unambiguous split around a recognized printk, and reject unresolved marker fragments. |
| High | **Stale evidence still scores PASS.** A fixture with its only open result and PASS **before** START passed when stage 2 and 3 followed START. Another passed with both `nvidia_rs` notes quoted inside another driver’s messages. Genuine notes on different BDFs were rejected. | [open and verdict:223](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:223), [note matching:231](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:231) | Require a complete START record, then the open result, then PASS. Match complete timestamped `nvidia_rs` records on one BDF between START and PASS. |
| Medium | **The optional digest check accepts contradictory evidence.** A matching digest followed by a different digest scored PASS with `module_digest_checked=true`. A malformed digest also passed. | [guest emitter:43](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:43), [digest check:240](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:240), [reported status:249](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:249) | Allow an absent marker for legacy logs. If present, require exactly one valid in-attempt digest and a matching archive digest before reporting it checked. |
| High | **The boot Release order is corrected, but DMA drain remains unverified.** A failed BME clear emits `dead0004` and parks. After a successful clear, the flush-touched path waits 1 ms, verifies `0/0`, then retires. The wait supplies no completion evidence for earlier DMA. | [BME readback:289](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:289), [clear and park:3121](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3121), [delay and restore:3137](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3137), [retire:3153](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3153) | Establish a documented drain guarantee covering outstanding DMA before retargeting or freeing memory. Park if quiescence cannot be established. |
| Medium | **Live-session Release bypasses the fix.** It retires immediately after a confirmed halt, skipping BME clear, drain and flush restoration. The live-session gate is disabled, so this path did not affect attempt 4. | [live Release:1457](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1457), [disabled gate:2332](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2332) | Route both Release paths through the same checked teardown before enabling live sessions. |
| Info | **The root-cause qualification is supported.** The report identifies the flush pair as the leading explanation for attempts 2–3, acknowledges the DMA-layout change and names the missing firmware evidence. Offline rescoring with QEMU rc 0 returned FAIL for attempts 1–3 and PASS for attempt 4. | [attribution:41](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:41), [evidence limits:52](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:52) | None. |

OPEN

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '240,355p'; grep -nE 'dead0007|wait_no_pending|::Release|restor.*flush|retire_r595|park_r595' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   240	}
   241	int nv_rs_pci_negotiate_dma(struct nv_rs_pci *p, unsigned int bits)
   242	{
   243	    int error;
   244	    if (!p || bits < 32 || bits > 64) return -EINVAL;
   245	    mutex_lock(&p->access);
   246	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
   247	    else if (p->dma_users && bits != p->dma_bits) error = -EBUSY;
   248	    else {
   249	        error = dma_set_mask_and_coherent(&p->pdev->dev, DMA_BIT_MASK(bits));
   250	        if (!error) p->dma_bits = bits;
   251	    }
   252	    mutex_unlock(&p->access);
   253	    return error;
   254	}
   255	int nv_rs_pci_dma_acquire(struct nv_rs_pci *p, unsigned int bits)
   256	{
   257	    int error = 0;
   258	    if (!p || bits < 32 || bits > 64) return -EINVAL;
   259	    mutex_lock(&p->access);
   260	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
   261	    else if (p->dma_users == UINT_MAX) error = -EOVERFLOW;
   262	    else if (p->dma_users && p->dma_bits != bits) error = -EBUSY;
   263	    else {
   264	        if (p->dma_bits != bits)
   265	            error = dma_set_mask_and_coherent(&p->pdev->dev, DMA_BIT_MASK(bits));
   266	        if (!error) { p->dma_bits = bits; p->dma_users++; }
   267	    }
   268	    mutex_unlock(&p->access);
   269	    return error;
   270	}
   271	void nv_rs_pci_dma_release(struct nv_rs_pci *p)
   272	{
   273	    if (!p) return;
   274	    mutex_lock(&p->access);
   275	    if (!WARN_ON_ONCE(!p->dma_users)) p->dma_users--;
   276	    mutex_unlock(&p->access);
   277	}
   278	int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)
   279	{
   280	    int error = 0;
   281	    if (!p) return -EINVAL;
   282	    mutex_lock(&p->access);
   283	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
   284	    else {
   285	        u16 cmd = 0;
   286	        if (enable) pci_set_master(p->pdev);
   287	        else pci_clear_master(p->pdev);
   288	        /* Read the command register back: success means the device now reports the
   289	         * requested Bus Master Enable state (a dead device reads all ones). */
   290	        if (pci_read_config_word(p->pdev, PCI_COMMAND, &cmd) || cmd == 0xffff ||
   291	            !!(cmd & PCI_COMMAND_MASTER) != !!enable)
   292	            error = -EIO;
   293	    }
   294	    mutex_unlock(&p->access);
   295	    return error;
   296	}
   297	/* After Bus Master Enable was cleared: wait until the GB20x function reports no
   298	 * outstanding non-posted requests (Device Status Transactions Pending, the fixed
   299	 * NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS dword at 0x68, bit 21). Posted writes it issued
   300	 * earlier are already ordered ahead of the BME readback's completion (a completion may not
   301	 * pass a posted request). 0 when idle, -EBUSY when still pending after `timeout_us`,
   302	 * -EIO for an unreadable or dead function. */
   303	int nv_rs_pci_wait_no_pending(struct nv_rs_pci *p, u32 timeout_us)
   304	{
   305	    u32 v = 0, waited = 0;
   306	    int error = -EBUSY;
   307	    if (!p) return -EINVAL;
   308	    mutex_lock(&p->access);
   309	    for (;;) {
   310	        if (nv_rs_pci_is_removed(p) || pci_read_config_dword(p->pdev, 0x68, &v) ||
   311	            v == 0xffffffff) {
   312	            error = -EIO;
   313	            break;
   314	        }
   315	        if (!(v & (1u << 21))) {
   316	            error = 0;
   317	            break;
   318	        }
   319	        if (waited >= timeout_us)
   320	            break;
   321	        usleep_range(10, 20);
   322	        waited += 10;
   323	    }
   324	    mutex_unlock(&p->access);
   325	    return error;
   326	}
   327	int nv_rs_pci_function_present(struct nv_rs_pci *p, u32 domain, u32 bus,
   328	                               u32 slot, u32 function, bool *present)
   329	{
   330	    struct pci_dev *target;
   331	    int error = 0;
   332	    if (!present) return -EINVAL;
   333	    *present = false;
   334	    /* Linux takes a signed int domain, an 8-bit bus and PCI_DEVFN(slot,fn).
   335	     * Validate before casts/macros: malformed addresses must never alias a BDF. */
   336	    if (!p || domain > INT_MAX || bus > 255 || slot > 31 || function > 7)
   337	        return -EINVAL;
   338	    mutex_lock(&p->access);
   339	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
   340	    else {
   341	        target = pci_get_domain_bus_and_slot((int)domain, bus,
   342	                                             PCI_DEVFN(slot, function));
   343	        if (target) {
   344	            *present = !pci_dev_is_disconnected(target);
   345	            pci_dev_put(target);
   346	        }
   347	    }
   348	    mutex_unlock(&p->access);
   349	    return error;
   350	}
   351	int nv_rs_pci_read_config32(struct nv_rs_pci *p, u32 domain, u32 bus,
   352	                           u32 slot, u32 function, u32 offset, u32 *value)
   353	{
   354	    struct pci_dev *target;
   355	    int error = 0;
1457:        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
1458:            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
1464:            park_r595(self.gpu_id, owned, dma, true);
1740:        R595_BOOT_BUSY.store(false, core::sync::atomic::Ordering::Release);
1756:    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
1774:/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
1782:fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
2176:/// caller must keep the workspace and its DMA context (`retire_r595`).
2212:fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
2218:    park_r595(gpu_id, ws, dma, false);
2378:    fn nv_rs_pci_wait_no_pending(pci: *mut core::ffi::c_void, timeout_us: u32) -> i32;
2737:        let _ = retire_r595(gpu_id, pci, ws, dma);
2779:        let _ = retire_r595(gpu_id, pci, ws, dma);
2786:        let _ = retire_r595(gpu_id, pci, ws, dma);
3117:    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
3126:            park_r595(gpu_id, ws, dma, true);
3132:        if unsafe { nv_rs_pci_wait_no_pending(pci, 100_000) } != 0 {
3134:            park_r595(gpu_id, ws, dma, true);
3156:                park_r595(gpu_id, ws, dma, true);
3162:        if !retire_r595(gpu_id, pci, ws, dma) {
3173:        park_r595(gpu_id, ws, dma, true);
3201:        park_r595(gpu_id, ws, dma, true);

exec
/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '182,350p'; nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '30,91p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   182	        *[f"echo {f} | sudo tee /sys/bus/pci/devices/{f}/driver/unbind; "
   183	          f"echo vfio-pci | sudo tee /sys/bus/pci/devices/{f}/driver_override; "
   184	          f"echo {f} | sudo tee /sys/bus/pci/drivers/vfio-pci/bind" for f in fns],
   185	        "# 2. One disposable guest, bounded from the host; serial and exit status are kept:",
   186	        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
   187	        f"-global q35-pcihost.pci-hole64-size={hole}G "
   188	        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
   189	        + " -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz "
   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
   199	        "#    return it to the stock driver.",
   200	    ]
   201	
   202	
   203	NOTE_RE = re.compile(r"\[\s*\d+\.\d+\] nvidia_rs (\d{4}:[0-9a-f]{2}:[0-9a-f]{2}\.\d): "
   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})")
   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)")
   209	
   210	
   211	def score(log: Path, rc_file: Path) -> int:
   212	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
   213	
   214	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
   215	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
   216	    record on the shared console; START, open result and PASS appear once each, in that
   217	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
   218	    records on one BDF between START and PASS."""
   219	    raw = log.read_text(errors="replace") if log.is_file() else ""
   220	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
   221	    problems = []
   222	    out: list[str] = []
   223	    i = 0
   224	    while i < len(lines):
   225	        l = lines[i]
   226	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
   227	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
   228	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and \
   229	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
   230	            out.append(m.group(2))
   231	            out.append(m.group(1) + lines[i + 1])
   232	            i += 2
   233	            continue
   234	        out.append(l)
   235	        i += 1
   236	    for n, l in enumerate(out):
   237	        if "GB202" in l and not MARKER_RE.fullmatch(l):
   238	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
   239	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
   240	
   241	    def where(prefix: str) -> list[int]:
   242	        return [n for n, l in marks if l.startswith(prefix)]
   243	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
   244	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
   245	    digests = where("GB202_R595_MODULE_SHA256=")
   246	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
   247	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
   248	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
   249	    elif not starts[0] < opens[0] < passes[0]:
   250	        problems.append("START, open result and PASS are not in that order")
   251	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
   252	        problems.append(f"open result {out[opens[0]]!r}")
   253	    digest_checked = False
   254	    if digests:
   255	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
   256	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
   257	            problems.append("module digest marker missing order or repeated")
   258	        elif out[digests[0]].split("=", 1)[1] != want_ko:
   259	            problems.append("guest loaded a module other than the archived one")
   260	        else:
   261	            digest_checked = True
   262	    if len(starts) == 1 and len(passes) == 1 and starts[0] < passes[0]:
   263	        notes = [NOTE_RE.fullmatch(l) for l in out[starts[0]:passes[0]]]
   264	        notes = [m for m in notes if m]
   265	        s3 = [k for k, m in enumerate(notes) if (m.group(2), m.group(3)) == ("47530001", "00000003")]
   266	        ok3 = any(any(m2.group(1) == notes[k].group(1) and
   267	                      (m2.group(2), m2.group(3)) == ("47530001", "00000002")
   268	                      for m2 in notes[:k]) for k in s3)
   269	        if not ok3:
   270	            problems.append("no stage-2 then stage-3 nvidia_rs note on one BDF between START and PASS")
   271	    rc = rd(rc_file)
   272	    if rc != "0":
   273	        problems.append(f"QEMU rc {rc}")
   274	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
   275	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
   276	                      "module_digest_checked": digest_checked, "problems": problems,
   277	                      "notes": notes_all}, indent=2))
   278	    return 1 if problems else 0
   279	
   280	
   281	def main() -> int:
   282	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   283	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   284	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   285	    ap.add_argument("--gpu", default=GPU)
   286	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   287	    ap.add_argument("--json", action="store_true")
   288	    a = ap.parse_args()
   289	    if not 1 <= a.level <= 8:
   290	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   291	    pf = preflight(a.gpu)
   292	    # The archived /init decides the level the guest will use.
   293	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   294	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   295	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   296	    if a.json:
   297	        print(json.dumps(out, indent=2))
   298	    else:
   299	        print(json.dumps(pf, indent=2))
   300	        print("\n".join(out["plan"]))
   301	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   302	    return 0 if out["ready"] else 1
   303	
   304	
   305	if __name__ == "__main__":
   306	    raise SystemExit(main())
    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
    32	cp /usr/bin/busybox "$FS/bin/busybox"
    33	cp "$KO" "$FS/nvidia_rs.ko"
    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
    35	cat > "$FS/init" <<INIT
    36	#!/bin/busybox sh
    37	/bin/busybox --install -s /bin
    38	mount -t proc proc /proc
    39	mount -t sysfs sysfs /sys
    40	mount -t devtmpfs devtmpfs /dev
    41	echo GB202_R595_ATTEMPT_START level=$LEVEL
    42	# Run binding: the digest of the module this guest loads (checked by --score).
    43	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
    44	verdict=FAIL
    45	bdf=""
    46	for d in /sys/bus/pci/devices/*; do
    47	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
    48	done
    49	if [ -z "\$bdf" ]; then
    50	    echo GB202_R595_NO_GPU
    51	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
    52	    node=/dev/nvidia-rs-\$bdf
    53	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
    54	    if [ -c \$node ]; then
    55	        # The single first-open; its result is reported, never retried.
    56	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
    57	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
    58	        echo GB202_R595_CONFIG_BEGIN
    59	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
    60	        else echo GB202_R595_CONFIG_READ_FAIL; fi
    61	        echo GB202_R595_CONFIG_END
    62	        dmesg | grep "bringup note 4753" || true
    63	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    64	        # Literal match (-F): the BDF's dots are not wildcards.
    65	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
    66	            verdict=PASS
    67	        fi
    68	    else
    69	        echo GB202_R595_NO_NODE
    70	        dmesg | grep "bringup note 4753" || true
    71	    fi
    72	else
    73	    echo GB202_R595_INSMOD_FAIL
    74	fi
    75	echo GB202_R595_ATTEMPT_\$verdict
    76	sync
    77	poweroff -f
    78	INIT
    79	chmod +x "$FS/init"
    80	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
    81	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
    82	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
    83	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
    84	gzip -t "$OUT/initramfs.cpio.gz.tmp"
    85	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
    86	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
    87	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
    88	echo "${GATE:-0}" > "$OUT/gate"
    89	echo "$LEVEL" > "$OUT/level"
    90	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
    91	# Keep the auditor's full report: it records `module_sha256` of the audited object. The

exec
/bin/bash -lc "ls /usr/src; ls -a | head -90; command -v qemu-system-x86_64; dpkg-query -W qemu-system-x86; cat target/vm-gb202/module.sha256; grep -nE 'GB202|47530001' reports/blackwell-gb202-r595-attempt-4-serial.log | tail -18" in /mnt/6tb/nvdriver
 succeeded in 0ms:
linux-headers-7.0.0-43
linux-headers-7.0.0-43-generic
linux-headers-7.0.0-44
linux-headers-7.0.0-44-generic
nvidia-595.99.02
python3.14
.
..
.git
.gitignore
.step
AGENTS.md
ATTEMPT2_RESULT.md
ATTEMPT3_APPROVED.md
ATTEMPT4_APPROVED.md
CLAUDE.md
Cargo.lock
Cargo.toml
HANDOFF.md
LICENSE
Makefile
NOTICE.txt
ORACLE_RUN_APPROVED.md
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
run-attempt.sh
run-oracle.sh
rust-toolchain.toml
src
target
tests
tools
utils.mk
version.mk
/usr/bin/qemu-system-x86_64
qemu-system-x86	1:10.2.1+ds-1ubuntu3.3
f06c3e79b3f40af653733fcf852b220d504bc834f36cbcaba5f22bbd96bc8109
439:GB202_R595_ATTEMPT_START level=1
446:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
452:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
459:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
460:GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
462:GB202_R595_CONFIG_BEGIN
476:GB202_R595_CONFIG_END
478:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
484:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
491:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
493:GB202_R595_ATTEMPT_PASS

web search: 
exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3090,3173p'; nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | sed -n '458,477p'; nl -ba run-attempt.sh | head -170; grep -n -iE 'relaxed|ordering|ats|pri|0x68' reports/blackwell-gb202-r595-attempt-4-analysis.md" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  3090	            let mut host = R595Host {
  3091	                regs: &mut guard,
  3092	                reg_save_area: [0; 8],
  3093	            };
  3094	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  3095	                &mut host,
  3096	                &mut ws.as_mut().r595_fsp_pkt,
  3097	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  3098	            )
  3099	            .is_err()
  3100	            {
  3101	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  3102	            }
  3103	        } else {
  3104	            // The register lock was not available: clock boost was left enabled.
  3105	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  3106	        }
  3107	    }
  3108	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  3109	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  3110	    let _ = touched;
  3111	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  3112	        cot_sent,
  3113	        halted,
  3114	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  3115	        cot_sent && !halted && stop_gsp_engine(lease, family),
  3116	    );
  3117	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  3118	        // Before anything the device might address is freed or retargeted, the function
  3119	        // stops mastering, verified by config readback (Codex rounds 17 and 31). A boot
  3120	        // that is torn down here (levels 1..8 keep no session) needs no mastering after,
  3121	        // and the next boot re-enables it. A failed clear parks everything.
  3122	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3123	            // Mastering could not be confirmed off: never free what the device might still
  3124	            // address. Keep everything owned and require a reset (Codex round 18).
  3125	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3126	            park_r595(gpu_id, ws, dma, true);
  3127	            return Err(res.err().unwrap_or(-5));
  3128	        }
  3129	        // Drain evidence (Codex round 32): the BME readback's completion already pushed every
  3130	        // earlier posted write ahead of it; non-posted requests still in flight show as
  3131	        // Transactions Pending. Not idle within 100 ms: keep everything owned.
  3132	        if unsafe { nv_rs_pci_wait_no_pending(pci, 100_000) } != 0 {
  3133	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0007) };
  3134	            park_r595(gpu_id, ws, dma, true);
  3135	            return Err(res.err().unwrap_or(-5));
  3136	        }
  3137	        // The flush page is about to be freed: the FB hub must verifiably name nothing again
  3138	        // (the reset pair this boot was admitted with). Mastering is off and drained (above);
  3139	        // 1 ms more margin before the target changes.
  3140	        if flush_touched {
  3141	            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
  3142	                let mut host = R595Host {
  3143	                    regs: &mut guard,
  3144	                    reg_save_area: [0; 8],
  3145	                };
  3146	                nv_rs_core::gpu::gsp_sequencer::SequencerHost::delay_us(&mut host, 1000);
  3147	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
  3148	            });
  3149	            if restored != Some((0, 0)) {
  3150	                // The register may still name the page: keep it (and everything) owned, and
  3151	                // stop the function from mastering whatever an unload left running.
  3152	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  3153	                if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3154	                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3155	                }
  3156	                park_r595(gpu_id, ws, dma, true);
  3157	                return Err(res.err().unwrap_or(-5));
  3158	            }
  3159	        }
  3160	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  3161	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  3162	        if !retire_r595(gpu_id, pci, ws, dma) {
  3163	            return Err(res.err().unwrap_or(-5));
  3164	        }
  3165	    } else {
  3166	        // The COT may have been published and the halt is unconfirmed: contain (no new
  3167	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  3168	        // BME clear is noted; the memory stays owned either way.
  3169	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3170	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3171	        }
  3172	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  3173	        park_r595(gpu_id, ws, dma, true);
   458	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
   459	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
   460	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
   461	RC=0
   462	GB202_R595_CONFIG_BEGIN
   463	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
   464	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
   465	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
   466	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
   467	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
   468	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
   469	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
   470	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
   471	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
   472	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
   473	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
   474	*
   475	00000100
   476	GB202_R595_CONFIG_END
   477	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
     1	#!/bin/bash
     2	cd /mnt/6tb/nvdriver
     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
     4	echo $? > target/vm-gb202/qemu.rc
37:- No `NVDUMP` failure dump was printed, which is correct for a pass.
84:  archives print the loaded module's digest, which is checked against the archived one.

web search: PCI Express ordering rules D2a Completion must not pass Posted Request I/O Configuration Write Read Completions Relaxed Ordering IDO same Traffic Class PCI SIG ...
web search: 
web search: 'memcpy(&emu_bits' in https://raw.githubusercontent.com/qemu/qemu/v10.2.1/hw/vfio/pci.c
web search: 
web search: 'PCI_COMMAND,'
exec
/bin/bash -lc "python3 -B - <<'PY'
import runpy, contextlib, io, json
from pathlib import Path
from types import SimpleNamespace
p=runpy.run_path('tools/blackwell/vfio_gb202_plan.py')
t=runpy.run_path('tools/blackwell/test_vfio_score.py')
def f(s): return SimpleNamespace(is_file=lambda:True,read_text=lambda **kw:s)
def score(s,rc=\"0\"):
    out=io.StringIO()
    with contextlib.redirect_stdout(out): p['score'](f(s),f(rc))
    return json.loads(out.getvalue())['verdict']
t['main'].__globals__['verdict']=score
assert t['main']()==0
pre='GB202_R595_'
s=pre+'ATTEMPT_START level=1'
o=pre+'OPEN_RC=0'
pa=pre+'ATTEMPT_PASS'
fa=pre+'ATTEMPT_FAIL'
n='[ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000'
a,b=n+'2',n+'3'
baseline=[s,a,b,o,pa]
def verdict(label,items): print(label,score('\\n'.join(items)+'\\n'))
for offset in [1,2,3,4,5,6,10,11]:
    verdict('extra FAIL split at '+str(offset),baseline+[fa[:offset]+a,fa[offset:]])
for m in ['NO_NODE','NO_GPU','INSMOD_FAIL']:
    verdict(m,baseline[:1]+[pre+m]+baseline[1:])
verdict('stage 3 after complete PASS empty rest',[s,a,o,pa+b,''])
verdict('nonexistent BDF',[s,a.replace('03.0','ff.9'),b.replace('03.0','ff.9'),o,pa])
verdict('reversed stages repeated via dmesg',[s,b.replace('1.0','1.1'),a.replace('1.0','1.2'),o,b.replace('1.0','1.1'),a.replace('1.0','1.2'),pa])
k=p['ROOT'].joinpath('target/vm-gb202/module.sha256').read_text().strip()
d=pre+'MODULE_SHA256='+k
for label,rows in [('good',[s,d,a,b,o,pa]),('late',[s,a,b,o,d,pa]),('double',[s,d,d,a,b,o,pa]),('mismatch',[s,d[:-1]+('0' if d[-1]"'!='"'0' else '1'),a,b,o,pa]),('bad',[s,d[:-1],a,b,o,pa]),('no notes',[s,o,pa]),('nonzero open',[s,a,b,pre+'OPEN_RC=1',pa]),('different BDF',[s,a,b.replace('03.0','04.0'),o,pa])]: verdict(label,rows)
PY" in /mnt/6tb/nvdriver
 succeeded in 0ms:
ok  attempt 4 as captured: PASS (want PASS)
ok  attempt 4, QEMU rc 124: FAIL (want FAIL)
ok  FAIL appended to the splitting printk: FAIL (want FAIL)
ok  FAIL behind a stray prefix: FAIL (want FAIL)
ok  second open result split after GB202_: FAIL (want FAIL)
ok  open and PASS before START: FAIL (want FAIL)
ok  stage notes quoted by another driver: FAIL (want FAIL)
ok  contradictory module digests: FAIL (want FAIL)
extra FAIL split at 1 PASS
extra FAIL split at 2 PASS
extra FAIL split at 3 PASS
extra FAIL split at 4 PASS
extra FAIL split at 5 FAIL
extra FAIL split at 6 FAIL
extra FAIL split at 10 FAIL
extra FAIL split at 11 FAIL
NO_NODE PASS
NO_GPU PASS
INSMOD_FAIL PASS
stage 3 after complete PASS empty rest PASS
nonexistent BDF PASS
reversed stages repeated via dmesg PASS
good PASS
late FAIL
double FAIL
mismatch FAIL
bad FAIL
no notes FAIL
nonzero open FAIL
different BDF FAIL

web search: 
web search: PCI spec "Transactions Pending" "Translation" bit ATS outstanding page requests PRI Stopped semantics PCI-SIG page request service ...
exec
/bin/bash -lc "grep -inE '01:00.1|00:04.0|ATS|PRI|iommu|virtual channel|traffic class' reports/blackwell-gb202-r595-attempt-4-serial.log | tail -28; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2730,2808p;1448,1465p;2327,2335p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
112:[    0.014232] printk: log buffer data + meta data: 262144 + 1114112 = 1376256 bytes
137:[    0.056735] printk: console [ttyS0] enabled
261:[    0.182170] pci 0000:00:04.0: [10de:22e8] type 00 class 0x040300 PCIe Root Complex Integrated Endpoint
262:[    0.182796] pci 0000:00:04.0: BAR 0 [mem 0xfc154000-0xfc157fff]
286:[    0.194854] iommu: Default domain type: Translated
287:[    0.194854] iommu: DMA domain TLB invalidation policy: lazy mode
340:[    0.303502] pci 0000:00:04.0: extending delay after power-on from D3hot to 20 msec
389:[    0.352703] registered taskstats version 1
  1448	            Ok(()) => 0,
  1449	            Err(s) => 0x8000_0000 | s.0,
  1450	        };
  1451	        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1452	        let decision =
  1453	            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
  1454	        let owned = HeapWorkspace(unsafe { NonNull::new_unchecked(ws) });
  1455	        self.workspace = ptr::null_mut();
  1456	        self.engine.r595 = R595Link::NONE;
  1457	        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  1458	            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
  1459	        } else {
  1460	            if unsafe { nv_rs_bus_master_off(self.pci) } != 0 {
  1461	                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  1462	            }
  1463	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  1464	            park_r595(self.gpu_id, owned, dma, true);
  1465	        }
  2327	
  2328	/// R595 live session (level >= 9) is held back (Codex round 10): the forwarding layer it
  2329	/// plugs into needs a common session lock, a guarded session reference, the runtime-worker
  2330	/// success path, last-close/PCI-removal teardown, and the stock CONTROL/ALLOC contracts
  2331	/// first. Until then level >= 9 boots, unloads and returns `-EOPNOTSUPP` as before.
  2332	const R595_LIVE_SESSION_ENABLED: bool = false;
  2333	
  2334	/// The gate's value as a string in the built module, so the trial tooling can check the
  2335	/// binary itself (`strings nvidia_rs.ko | grep NV_RS_R595_GB20X_GATE=`), not the source.
  2730	    let mut ws = HeapWorkspace::allocate()?;
  2731	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2732	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2733	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2734	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2735	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2736	    if let Err(e) = prepared {
  2737	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2738	        return Err(e);
  2739	    }
  2740	
  2741	    *phase = R595Phase::PreBootChecks;
  2742	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2743	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2744	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2745	    // (stock marks it so), so the latch is set even though nothing was published.
  2746	    let admitted = (|| {
  2747	        let mut guard = unsafe { lease.lock_register_io() }?;
  2748	        let mut probe = R595Host {
  2749	            regs: &mut guard,
  2750	            reg_save_area: [0; 8],
  2751	        };
  2752	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2753	            &mut probe,
  2754	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2755	        )
  2756	        .map_err(|e| {
  2757	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2758	                r595_latch_recovery(gpu_id);
  2759	            }
  2760	            status_errno(e)
  2761	        })?;
  2762	        // A live WPR2 means an earlier GSP may still run and DMA: refuse before bus
  2763	        // mastering is enabled (read-only; checked again where stock checks it).
  2764	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe).map_err(status_errno)?;
  2765	        // The FB hub sysmem-flush pair must be the reset value: anything else may name a
  2766	        // stale mapping, which this boot could neither safely keep nor restore.
  2767	        let flush = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_read_sysmem_flush(&mut probe)
  2768	            .map_err(status_errno)?;
  2769	        unsafe {
  2770	            nv_rs_bringup_note(pci, NOTE_R595_FLUSH, flush.0);
  2771	            nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 1, flush.1);
  2772	        }
  2773	        if flush != (0, 0) {
  2774	            return Err(-16);
  2775	        }
  2776	        Ok(())
  2777	    })();
  2778	    if let Err(e) = admitted {
  2779	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2780	        return Err(e);
  2781	    }
  2782	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2783	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2784	    *phase = R595Phase::BusMaster;
  2785	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2786	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2787	        return Err(-5);
  2788	    }
  2789	    let mut touched = false;
  2790	    let mut cot_sent = false;
  2791	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2792	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  2793	    let mut halted = false;
  2794	    let mut clock_boost = false;
  2795	    // Set before the first FB hub sysmem-flush write: from then on the registers may name
  2796	    // our page, and the page may only go once they verifiably hold the reset pair again.
  2797	    let mut flush_touched = false;
  2798	    *phase = R595Phase::Boot;
  2799	    let res = (|| {
  2800	        let mut guard = unsafe { lease.lock_register_io() }?;
  2801	        {
  2802	            let mut probe = R595Host {
  2803	                regs: &mut guard,
  2804	                reg_save_area: [0; 8],
  2805	            };
  2806	            let st = ws.as_mut();
  2807	            // kgspInitRm: tmrSetCurrentTime after GFW boot (status ignored, as stock), the
  2808	            // offset published as `sysTimerOffsetNs`.

exec
/bin/bash -lc "grep -RInE 'RELAXED_ORDER|RELAXED_ORD|TRANSACTIONS_PENDING|PCI_EXP_DEVCTL_RELAX_EN|enable_ats|enable_pri' src/nvidia/kernel src/nv_rs_core kernel-open/nvidia 2>/dev/null | head -55; find . -iname '*gb202*' | head -80" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/uvm_interface_ffi.rs:392:    enable_ats: bool,
src/nvidia/kernel/uvm_interface_ffi.rs:401:    match iface.address_space_create(device, va_base, va_size, enable_ats) {
kernel-open/nvidia/uvm_iface_exports.c:31:extern u32 nv_rs_uvm_iface_address_space_create(u64 device, u64 va_base, u64 va_size, bool enable_ats, u64 *va_space_out, void *info_out);
./target/ext/ogkm-oracle/src/nvidia/generated/g_bindata_kgspGetBinArchiveGspRmBoot_GB202.c
./target/ext/ogkm-oracle/src/nvidia/generated/g_bindata_kgspGetBinArchiveConcatenatedFMC_GB202.c
./target/ext/ogkm-oracle/src/nvidia/generated/g_bindata_spdmGetBinArchiveIndividualL3Certificate_GB202.c
./target/ext/ogkm-oracle/src/nvidia/generated/g_bindata_kgspGetBinArchiveGspRmFmcGfwDebugSigned_GB202.c
./target/ext/ogkm-oracle/src/nvidia/generated/g_bindata_kgspGetBinArchiveGspRmCcFmcGfwProdSigned_GB202.c
./target/ext/ogkm-oracle/src/nvidia/generated/g_bindata_kgspGetBinArchiveConcatenatedFMCDesc_GB202.c
./target/ext/ogkm-oracle/src/nvidia/generated/g_bindata_kgspGetBinArchiveGspRmFmcGfwProdSigned_GB202.c
./target/ext/ogkm-oracle/src/nvidia/inc/kernel/spdm/bin/blackwell/gb202_l3_cert.pem.bin
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/intr_gb202.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_gpu_gb202.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_falcon_gb202.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kmigmgr_gb202.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kmigmgr_gb202.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/mem_mgr_gb202_base.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_ce_gb202.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/mem_mgr_gb202_base.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_bus_gb202.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_falcon_gb202.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_bif_gb202.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/mem_mgr_gb202_base.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_gsp_gb202.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_bus_gb202.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/mem_mgr_gb202.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_ce_gb202.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/mem_mgr_gb202.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_bif_gb202.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_fifo_gb202.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_fifo_gb202.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_bif_gb202.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_gsp_gb202.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_bus_gb202.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/intr_gb202.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_fsp_gb202.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/intr_gb202.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_fsp_gb202.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_falcon_gb202.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_ce_gb202.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_gpu_gb202.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_gpu_gb202.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_fifo_gb202.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kmigmgr_gb202.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/mem_mgr_gb202.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_fsp_gb202.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kernel_gsp_gb202.o
./target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/arch/blackwell/kern_gpu_gb202.c
./target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_mgr/arch/blackwell/mem_mgr_gb202.c
./target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_mgr/arch/blackwell/mem_mgr_gb202_base.c
./target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/arch/blackwell/kernel_gsp_gb202.c
./target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/bus/arch/blackwell/kern_bus_gb202.c
./target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/ce/arch/blackwell/kernel_ce_gb202.c
./target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/intr/arch/blackwell/intr_gb202.c
./target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb202.c
./target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/fsp/arch/blackwell/kern_fsp_gb202.c
./target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/falcon/arch/blackwell/kernel_falcon_gb202.c
./target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/fifo/arch/blackwell/kernel_fifo_gb202.c
./target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mig_mgr/arch/blackwell/kmigmgr_gb202.c
./target/ext/ogkm-oracle/src/common/inc/swref/published/blackwell/gb202
./target/vm-gb202-oracle
./target/vm-gb202
./tools/blackwell/build_gb202_oracle_initramfs.sh
./tools/blackwell/build_gb202_initramfs.sh
./tools/blackwell/vfio_gb202_plan.py
./licenses/gsp-gb202-bindata-mit.txt
./reports/blackwell-gb202-r595-attempt-4-serial.log
./reports/blackwell-gb202-oracle-patch.diff
./reports/blackwell-gb202-r595-attempt-3-serial.log
./reports/blackwell-gb202-r595-attempt-1-serial.log
./reports/blackwell-gb202-oracle-analysis.md
./reports/blackwell-gb202-r595-attempt-3-analysis.md
./reports/blackwell-gb202-oracle-serial.log
./reports/blackwell-gb202-r595-attempt-serial.log
./reports/blackwell-gb202-r595-attempt-2-serial.log
./reports/blackwell-gb202-r595-attempt-2-analysis.md
./reports/blackwell-gb202-r595-attempt1-serial.log
./reports/blackwell-gb202-r595-attempt-1-analysis.md
./reports/blackwell-gb202-r595-attempt-4-analysis.md
./src/nvidia/src/gpu/gsp_sysinfo_595/stock_gb202_kvm_guest.bin
./src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_sig.bin
./src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_pkey.bin
./src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_hash.bin

exec
/bin/bash -lc "grep -RInE '#define NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS(_TRANSACTIONS_PENDING)? +' target/ext/ogkm-oracle/src/common/inc/swref/published/blackwell | head -25; grep -n 'PCI_PRI_STATUS_STOPPED\\|PCI_EXP_DEVSTA_TRPND' /usr/src/linux-headers-7.0.0-44/include/uapi/linux/pci_regs.h; grep -inE 'config.*(shadow|emulat)|relaxed' reports/blackwell-gb202-oracle-analysis.md | head -25" in /mnt/6tb/nvdriver
 succeeded in 0ms:
543:#define  PCI_EXP_DEVSTA_TRPND	0x0020	/* Transactions Pending */
959:#define  PCI_PRI_STATUS_STOPPED	0x0100	/* PRI Stopped */

codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **A split FAIL still scores PASS.** All eight round-32 fixtures gave their expected verdicts. But inserting one complete note after `GB20` in an extra `GB202_R595_ATTEMPT_FAIL` hid the FAIL. Neither resulting line contains `GB202`. Splits after `G`, `GB`, and `GB2` also passed. | [vfio_gb202_plan.py:227](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:227), [vfio_gb202_plan.py:237](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:237) | Recognize splits at every boundary inside a marker. Reconstruct and count the marker when unambiguous, and reject ambiguous fragments. |
| High | **Stage 3 can come after PASS.** A complete PASS marker immediately followed by the only stage-3 note and a newline scored PASS. Repair accepted an empty marker remainder and moved the note before PASS. Separately, stage 3 then stage 2, repeated in the same order by `dmesg`, scored PASS despite the reversed event timestamps. | [vfio_gb202_plan.py:229](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:229), [vfio_gb202_plan.py:265](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:265), [guest replay:62](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:62) | Require a proper marker prefix and nonempty remainder. Verify stage order within one chronological stream and validate the BDF fields; `0000:00:ff.9` also passed. |
| High | **Explicit guest failures score PASS.** Adding any one of `NO_GPU`, `NO_NODE`, or `INSMOD_FAIL` to a passing log still yielded PASS. Each selects a guest branch that leaves the verdict at FAIL. The optional digest checks behaved as requested. | [vfio_gb202_plan.py:206](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:206), [vfio_gb202_plan.py:244](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:244), [guest branches:49](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:49) | Treat those three markers as terminal failures wherever they appear. |
| High | **BME readback plus Transactions Pending does not establish a general DMA drain.** `0x68[21]` is the expected TP bit here. A physical config-read completion orders earlier writes from the same requester in the same traffic class. The relaxed-ordering exception concerns the **completion’s** RO bit; RO on an earlier write alone does not defeat that readback. The code establishes no traffic-class bound. TP covers outstanding non-posted requests. A guest read served entirely from emulated config produces no endpoint completion. QEMU 10.2.1 and Linux VFIO normally forward the relevant BME and TP bits on this PF path. | [pci_adapter.c:290](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:290), [pci_adapter.c:310](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:310), [guest config:469](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:469), [PCIe §§2.4–2.5](https://studylib.net/doc/28952562/pci-sig.-pci-express-base-specification--revision-6.0--ve...), [QEMU config reads](https://github.com/qemu/qemu/blob/v10.2.1/hw/vfio/pci.c#L1290-L1318), [VFIO register masks](https://github.com/torvalds/linux/blob/v7.0/drivers/vfio/pci/vfio_pci_config.c#L625-L638) | Establish that all relevant writes use the ordered path and that the fence reaches hardware, or use a documented GB20x drain covering those writes. Park while either condition is unverified. |
| High, conditional | **The drain covers function `.0` only.** HDA `01:00.1` is a separate requester. It matters if it can address the retiring buffers. Likewise, if ATS/PRI is active, TP clear alone establishes neither device translation-cache invalidation nor completion of outstanding page-request handling. The review found no evidence that HDA touched these buffers or that PRI was active. | [both assigned functions:3](/mnt/6tb/nvdriver/run-attempt.sh:3), [GPU DMA allocation:2731](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2731), [single-function poll:310](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:310), [PCIe ch. 10](https://studylib.net/doc/28952562/pci-sig.-pci-express-base-specification--revision-6.0--ve...) | Establish exclusive buffer use by `.0` and the ATS/PRI state for this path. Where applicable, quiesce shared users and complete translation invalidation and page-request teardown before reuse. |
| Medium | **The 100 ms deadline is not enforced.** The boot path correctly parks with `dead0007` on poll error before flush restore or retirement. But each 10–20 µs sleep advances the counter by exactly 10 µs, and a late clear is accepted before the timeout check. | [pci_adapter.c:315](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:315), [park:3132](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3132), [restore:3147](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3147), [retire:3162](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3162) | Use a monotonic deadline and park if idle was not observed by expiry. |

OPEN
tokens used
58,302
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **A split FAIL still scores PASS.** All eight round-32 fixtures gave their expected verdicts. But inserting one complete note after `GB20` in an extra `GB202_R595_ATTEMPT_FAIL` hid the FAIL. Neither resulting line contains `GB202`. Splits after `G`, `GB`, and `GB2` also passed. | [vfio_gb202_plan.py:227](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:227), [vfio_gb202_plan.py:237](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:237) | Recognize splits at every boundary inside a marker. Reconstruct and count the marker when unambiguous, and reject ambiguous fragments. |
| High | **Stage 3 can come after PASS.** A complete PASS marker immediately followed by the only stage-3 note and a newline scored PASS. Repair accepted an empty marker remainder and moved the note before PASS. Separately, stage 3 then stage 2, repeated in the same order by `dmesg`, scored PASS despite the reversed event timestamps. | [vfio_gb202_plan.py:229](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:229), [vfio_gb202_plan.py:265](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:265), [guest replay:62](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:62) | Require a proper marker prefix and nonempty remainder. Verify stage order within one chronological stream and validate the BDF fields; `0000:00:ff.9` also passed. |
| High | **Explicit guest failures score PASS.** Adding any one of `NO_GPU`, `NO_NODE`, or `INSMOD_FAIL` to a passing log still yielded PASS. Each selects a guest branch that leaves the verdict at FAIL. The optional digest checks behaved as requested. | [vfio_gb202_plan.py:206](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:206), [vfio_gb202_plan.py:244](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:244), [guest branches:49](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:49) | Treat those three markers as terminal failures wherever they appear. |
| High | **BME readback plus Transactions Pending does not establish a general DMA drain.** `0x68[21]` is the expected TP bit here. A physical config-read completion orders earlier writes from the same requester in the same traffic class. The relaxed-ordering exception concerns the **completion’s** RO bit; RO on an earlier write alone does not defeat that readback. The code establishes no traffic-class bound. TP covers outstanding non-posted requests. A guest read served entirely from emulated config produces no endpoint completion. QEMU 10.2.1 and Linux VFIO normally forward the relevant BME and TP bits on this PF path. | [pci_adapter.c:290](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:290), [pci_adapter.c:310](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:310), [guest config:469](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:469), [PCIe §§2.4–2.5](https://studylib.net/doc/28952562/pci-sig.-pci-express-base-specification--revision-6.0--ve...), [QEMU config reads](https://github.com/qemu/qemu/blob/v10.2.1/hw/vfio/pci.c#L1290-L1318), [VFIO register masks](https://github.com/torvalds/linux/blob/v7.0/drivers/vfio/pci/vfio_pci_config.c#L625-L638) | Establish that all relevant writes use the ordered path and that the fence reaches hardware, or use a documented GB20x drain covering those writes. Park while either condition is unverified. |
| High, conditional | **The drain covers function `.0` only.** HDA `01:00.1` is a separate requester. It matters if it can address the retiring buffers. Likewise, if ATS/PRI is active, TP clear alone establishes neither device translation-cache invalidation nor completion of outstanding page-request handling. The review found no evidence that HDA touched these buffers or that PRI was active. | [both assigned functions:3](/mnt/6tb/nvdriver/run-attempt.sh:3), [GPU DMA allocation:2731](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2731), [single-function poll:310](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:310), [PCIe ch. 10](https://studylib.net/doc/28952562/pci-sig.-pci-express-base-specification--revision-6.0--ve...) | Establish exclusive buffer use by `.0` and the ATS/PRI state for this path. Where applicable, quiesce shared users and complete translation invalidation and page-request teardown before reuse. |
| Medium | **The 100 ms deadline is not enforced.** The boot path correctly parks with `dead0007` on poll error before flush restore or retirement. But each 10–20 µs sleep advances the counter by exactly 10 µs, and a late clear is accepted before the timeout check. | [pci_adapter.c:315](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:315), [park:3132](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3132), [restore:3147](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3147), [retire:3162](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3162) | Use a monotonic deadline and park if idle was not observed by expiry. |

OPEN
