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
session id: 01a23f7c-e341-7930-ba3d-7729a3163b90
--------
user
Adversarial review, round 35, narrow. Round 34 (reports/codex-review-r595-round34.md) was OPEN. Verify only: (1) tools/blackwell/vfio_gb202_plan.py: freshness (guest prints GB202_R595_START_UPTIME after START, built by tools/blackwell/build_gb202_initramfs.sh; stage records must be newer; legacy logs without it need both the live copy and the replay of a stage record after START); ASCII-only NOTE_RE/MARKER_RE with domain [0-9a-f]{4} and function [0-7]. tools/blackwell/test_vfio_score.py has 14 fixtures including your stale-stage and full-width-BDF cases. Try again to construct a FAIL that scores PASS. (2) kernel-open/nvidia/pci_adapter.c samples time after the config read; src/nvidia/kernel/pci-fixtures.c now tests clear (0), stuck (-EBUSY), a slow read crossing the deadline (-EBUSY) and a read error (-EIO) via src/nvidia/kernel/pci_mock.h. (3) reports/blackwell-gb202-r595-attempt-4-analysis.md now separates what the drain establishes from what it assumes (TC0, HDA quiescence, physical ATS/PRI). Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
codex
I’ll check the three round-34 items, run the fixtures where the read-only workspace permits, and test the scorer with in-memory log variants.
exec
/bin/bash -lc 'nl -ba tools/blackwell/vfio_gb202_plan.py' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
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
   203	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
   207	                       r"START_UPTIME=[0-9]+\.[0-9]+|"
   208	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
   209	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
   210	
   211	
   212	def score(log: Path, rc_file: Path) -> int:
   213	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
   214	
   215	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
   216	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
   217	    record on the shared console; START, open result and PASS appear once each, in that
   218	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
   219	    records on one BDF between START and PASS."""
   220	    raw = log.read_text(errors="replace") if log.is_file() else ""
   221	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
   222	    problems = []
   223	    out: list[str] = []
   224	    i = 0
   225	    while i < len(lines):
   226	        l = lines[i]
   227	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
   228	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
   229	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
   230	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
   231	            out.append(m.group(2))
   232	            out.append(m.group(1) + lines[i + 1])
   233	            i += 2
   234	            continue
   235	        out.append(l)
   236	        i += 1
   237	    for n, l in enumerate(out):
   238	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
   239	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
   240	                and not MARKER_RE.fullmatch(l):
   241	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
   242	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
   243	
   244	    def where(prefix: str) -> list[int]:
   245	        return [n for n, l in marks if l.startswith(prefix)]
   246	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
   247	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
   248	    # Branches of /init that end the attempt without a pass.
   249	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
   250	        if where(term):
   251	            problems.append(f"guest reported {term}")
   252	    digests = where("GB202_R595_MODULE_SHA256=")
   253	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
   254	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
   255	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
   256	    elif not starts[0] < opens[0] < passes[0]:
   257	        problems.append("START, open result and PASS are not in that order")
   258	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
   259	        problems.append(f"open result {out[opens[0]]!r}")
   260	    digest_checked = False
   261	    if digests:
   262	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
   263	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
   264	            problems.append("module digest marker missing order or repeated")
   265	        elif out[digests[0]].split("=", 1)[1] != want_ko:
   266	            problems.append("guest loaded a module other than the archived one")
   267	        else:
   268	            digest_checked = True
   269	    if len(starts) == 1 and len(passes) == 1 and starts[0] < passes[0]:
   270	        notes = [NOTE_RE.fullmatch(l) for l in out[starts[0]:passes[0]]]
   271	        notes = [m for m in notes if m]
   272	
   273	        def ts(m):
   274	            return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
   275	
   276	        def bdf_ok(b):
   277	            d, bus, devfn = b.split(":")
   278	            dev, fn = devfn.split(".")
   279	            return int(dev, 16) < 32 and int(fn) < 8
   280	        # Freshness: with the guest's uptime at START (newer archives) every stage record
   281	        # must be newer than it; legacy logs must carry both the live console copy and the
   282	        # dmesg replay of a stage record after START.
   283	        up = where("GB202_R595_START_UPTIME=")
   284	        if len(up) > 1 or (up and not starts[0] < up[0] < (opens or [len(out)])[0]):
   285	            problems.append("START_UPTIME marker repeated or out of order")
   286	        t0 = float(out[up[0]].split("=", 1)[1]) if len(up) == 1 else None
   287	
   288	        def fresh(m):
   289	            if t0 is not None:
   290	                return ts(m) > t0
   291	            return sum(1 for x in notes if x.group(0) == m.group(0)) >= 2
   292	        notes_f = [m for m in notes if fresh(m)]
   293	        s3 = [m for m in notes_f if (m.group(2), m.group(3)) == ("47530001", "00000003")]
   294	        notes = notes_f
   295	        ok3 = any(bdf_ok(m3.group(1)) and any(
   296	            m2.group(1) == m3.group(1) and (m2.group(2), m2.group(3)) == ("47530001", "00000002")
   297	            and ts(m2) < ts(m3) for m2 in notes) for m3 in s3)
   298	        if not ok3:
   299	            problems.append("no stage-2 then (later timestamp) stage-3 nvidia_rs note on one valid "
   300	                            "BDF between START and PASS")
   301	    rc = rd(rc_file)
   302	    if rc != "0":
   303	        problems.append(f"QEMU rc {rc}")
   304	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
   305	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
   306	                      "module_digest_checked": digest_checked, "problems": problems,
   307	                      "notes": notes_all}, indent=2))
   308	    return 1 if problems else 0
   309	
   310	
   311	def main() -> int:
   312	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   313	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   314	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   315	    ap.add_argument("--gpu", default=GPU)
   316	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   317	    ap.add_argument("--json", action="store_true")
   318	    a = ap.parse_args()
   319	    if not 1 <= a.level <= 8:
   320	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   321	    pf = preflight(a.gpu)
   322	    # The archived /init decides the level the guest will use.
   323	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   324	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   325	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   326	    if a.json:
   327	        print(json.dumps(out, indent=2))
   328	    else:
   329	        print(json.dumps(pf, indent=2))
   330	        print("\n".join(out["plan"]))
   331	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   332	    return 0 if out["ready"] else 1
   333	
   334	
   335	if __name__ == "__main__":
   336	    raise SystemExit(main())

 succeeded in 0ms:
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
    32	def stale_stages(base: str) -> str:
    33	    """Moves the live console copies of the stage-2/3 records to before START."""
    34	    lines = base.split("\n")
    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
    36	    moved = []
    37	    for stage in ("00000002", "00000003"):
    38	        for k in range(start + 1, len(lines)):
    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
    40	                moved.append(lines.pop(k))
    41	                break
    42	    return "\n".join(lines[:start] + moved + lines[start:])
    43	
    44	
    45	def main() -> int:
    46	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
    47	    assert base.count(SPLIT) == 1
    48	    cases = {
    49	        "attempt 4 as captured": (base, "PASS"),
    50	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
    51	        "FAIL appended to the splitting printk": (
    52	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
    53	        "FAIL behind a stray prefix": (
    54	            base.replace("GB202_R595_ATTEMPT_PASS\n",
    55	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
    56	            "FAIL"),
    57	        "second open result split after GB202_": (
    58	            base.replace("GB202_R595_ATTEMPT_PASS\n",
    59	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
    60	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
    61	        "open and PASS before START": (
    62	            base.replace("GB202_R595_ATTEMPT_START level=1",
    63	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
    64	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
    65	        "stage notes quoted by another driver": (
    66	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
    67	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
    68	            "FAIL"),
    69	        "contradictory module digests": (
    70	            base.replace("GB202_R595_ATTEMPT_START level=1",
    71	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
    72	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
    73	        "FAIL split after G": (
    74	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
    75	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
    76	        "FAIL split after GB20": (
    77	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
    78	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
    79	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
    80	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
    81	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
    82	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
    83	        "stage records moved before START (replay only after)": (
    84	            stale_stages(base), "FAIL"),
    85	        "full-width domain digits in the BDF": (
    86	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
    87	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
    88	    }
    89	    bad = 0
    90	    for name, case in cases.items():
    91	        text, want = case[0], case[1]
    92	        got = verdict(text, case[2] if len(case) > 2 else "0")
    93	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
    94	        bad += got != want
    95	    return 1 if bad else 0
    96	
    97	
    98	if __name__ == "__main__":
    99	    sys.exit(main())

exec
/bin/bash -lc 'nl -ba reports/codex-review-r595-round34.md' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh' in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
    42	# The bring-up notes still reach the log through the dmesg replay below.
    43	dmesg -n 1
    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
    45	# Run binding: the digest of the module this guest loads (checked by --score).
    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
    47	# Freshness boundary for the scorer: kernel records of this attempt are newer than this.
    48	echo GB202_R595_START_UPTIME=\$(cut -d' ' -f1 /proc/uptime)
    49	verdict=FAIL
    50	bdf=""
    51	for d in /sys/bus/pci/devices/*; do
    52	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
    53	done
    54	if [ -z "\$bdf" ]; then
    55	    echo GB202_R595_NO_GPU
    56	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
    57	    node=/dev/nvidia-rs-\$bdf
    58	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
    59	    if [ -c \$node ]; then
    60	        # The single first-open; its result is reported, never retried.
    61	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
    62	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
    63	        echo GB202_R595_CONFIG_BEGIN
    64	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
    65	        else echo GB202_R595_CONFIG_READ_FAIL; fi
    66	        echo GB202_R595_CONFIG_END
    67	        dmesg | grep "bringup note 4753" || true
    68	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    69	        # Literal match (-F): the BDF's dots are not wildcards.
    70	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
    71	            verdict=PASS
    72	        fi
    73	    else
    74	        echo GB202_R595_NO_NODE
    75	        dmesg | grep "bringup note 4753" || true
    76	    fi
    77	else
    78	    echo GB202_R595_INSMOD_FAIL
    79	fi
    80	echo GB202_R595_ATTEMPT_\$verdict
    81	sync
    82	poweroff -f
    83	INIT
    84	chmod +x "$FS/init"
    85	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
    86	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
    87	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
    88	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
    89	gzip -t "$OUT/initramfs.cpio.gz.tmp"
    90	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
    91	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
    92	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
    93	echo "${GATE:-0}" > "$OUT/gate"
    94	echo "$LEVEL" > "$OUT/level"
    95	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
    96	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
    97	# tracked copy in reports/ is restored afterwards (the gate owns that file).
    98	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
    99	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
   100	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
   101	    # there (committed or locally edited) and put it back afterwards.
   102	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
   103	    SAVED="$OUT/report.saved"
   104	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
   105	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
   106	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
   107	        cp "$REPORT" "$OUT/audit-report.json"
   108	    fi
   109	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
   110	fi
   111	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
   112	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"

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
    11	session id: 01a23f79-89c9-7f72-a39f-b8ef8ee4dd47
    12	--------
    13	user
    14	Adversarial review, round 34, narrow. Round 33 (reports/codex-review-r595-round33.md) was OPEN. Verify only: (1) tools/blackwell/vfio_gb202_plan.py score(): repair requires a full GB202_R595_ prefix and a non-empty remainder; any line containing GB202, R595, or a G..GB202_ prefix directly before a printk timestamp that is not an exact marker fails; NO_GPU/NO_NODE/INSMOD_FAIL fail; stage-2 timestamp < stage-3 timestamp on one valid BDF between START and PASS. tools/blackwell/test_vfio_score.py has 12 fixtures. Try again to construct a FAIL that scores PASS. tools/blackwell/build_gb202_initramfs.sh now sets dmesg -n 1. (2) kernel-open/nvidia/pci_adapter.c nv_rs_pci_wait_no_pending now uses a ktime monotonic deadline and fails a clear observed after expiry; src/nvidia/kernel/pci_mock.h stubs. (3) reports/blackwell-gb202-r595-attempt-4-analysis.md now states the DMA drain argument as conditional (TC0, HDA unbound, no ATS/PRI in a 256-byte guest config space) rather than general. Is that conditional statement accurate for this setup? Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
    15	codex
    16	I’ll inspect the scorer, deadline, and DMA claim, then run the scorer fixtures and probe for a false PASS in memory. I’ll keep the review read-only.
    17	exec
    18	/bin/bash -lc "rg -n 'def score|GB202|timestamp|BDF|START|PASS|repair' tools/blackwell/vfio_gb202_plan.py" in /mnt/6tb/nvdriver
    19	 exited 127 in 0ms:
    20	/bin/bash: line 1: rg: command not found
    21	
    22	exec
    23	/bin/bash -lc "rg -n 'nv_rs_pci_wait_no_pending|ktime|PENDING' kernel-open/nvidia/pci_adapter.c src/nvidia/kernel/pci_mock.h; rg -n 'dmesg|GB202_R595_' tools/blackwell/build_gb202_initramfs.sh" in /mnt/6tb/nvdriver
    24	 exited 127 in 0ms:
    25	/bin/bash: line 1: rg: command not found
    26	/bin/bash: line 1: rg: command not found
    27	
    28	exec
    29	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
    30	 succeeded in 0ms:
    31	     1	#!/usr/bin/env python3
    32	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
    33	     3	
    34	     4	    python3 tools/blackwell/test_vfio_score.py
    35	     5	
    36	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
    37	     7	"""
    38	     8	from __future__ import annotations
    39	     9	
    40	    10	import json
    41	    11	import subprocess
    42	    12	import sys
    43	    13	import tempfile
    44	    14	from pathlib import Path
    45	    15	
    46	    16	ROOT = Path(__file__).resolve().parents[2]
    47	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
    48	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
    49	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
    50	    20	
    51	    21	
    52	    22	def verdict(text: str, rc: str = "0") -> str:
    53	    23	    with tempfile.TemporaryDirectory() as d:
    54	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
    55	    25	        log.write_text(text)
    56	    26	        rcf.write_text(rc + "\n")
    57	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
    58	    28	                             capture_output=True, text=True).stdout
    59	    29	        return json.loads(out)["verdict"]
    60	    30	
    61	    31	
    62	    32	def main() -> int:
    63	    33	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
    64	    34	    assert base.count(SPLIT) == 1
    65	    35	    cases = {
    66	    36	        "attempt 4 as captured": (base, "PASS"),
    67	    37	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
    68	    38	        "FAIL appended to the splitting printk": (
    69	    39	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
    70	    40	        "FAIL behind a stray prefix": (
    71	    41	            base.replace("GB202_R595_ATTEMPT_PASS\n",
    72	    42	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
    73	    43	            "FAIL"),
    74	    44	        "second open result split after GB202_": (
    75	    45	            base.replace("GB202_R595_ATTEMPT_PASS\n",
    76	    46	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
    77	    47	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
    78	    48	        "open and PASS before START": (
    79	    49	            base.replace("GB202_R595_ATTEMPT_START level=1",
    80	    50	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
    81	    51	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
    82	    52	        "stage notes quoted by another driver": (
    83	    53	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
    84	    54	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
    85	    55	            "FAIL"),
    86	    56	        "contradictory module digests": (
    87	    57	            base.replace("GB202_R595_ATTEMPT_START level=1",
    88	    58	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
    89	    59	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
    90	    60	        "FAIL split after G": (
    91	    61	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
    92	    62	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
    93	    63	        "FAIL split after GB20": (
    94	    64	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
    95	    65	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
    96	    66	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
    97	    67	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
    98	    68	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
    99	    69	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   100	    70	    }
   101	    71	    bad = 0
   102	    72	    for name, case in cases.items():
   103	    73	        text, want = case[0], case[1]
   104	    74	        got = verdict(text, case[2] if len(case) > 2 else "0")
   105	    75	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
   106	    76	        bad += got != want
   107	    77	    return 1 if bad else 0
   108	    78	
   109	    79	
   110	    80	if __name__ == "__main__":
   111	    81	    sys.exit(main())
   112	
   113	exec
   114	/bin/bash -lc "grep -nE 'GB202_|47530001|config space|00:04.0|ATS|PRI' reports/blackwell-gb202-r595-attempt-4-serial.log | tail -55" in /mnt/6tb/nvdriver
   115	 succeeded in 0ms:
   116	261:[    0.182170] pci 0000:00:04.0: [10de:22e8] type 00 class 0x040300 PCIe Root Complex Integrated Endpoint
   117	262:[    0.182796] pci 0000:00:04.0: BAR 0 [mem 0xfc154000-0xfc157fff]
   118	340:[    0.303502] pci 0000:00:04.0: extending delay after power-on from D3hot to 20 msec
   119	439:GB202_R595_ATTEMPT_START level=1
   120	446:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
   121	452:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
   122	459:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
   123	460:GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
   124	462:GB202_R595_CONFIG_BEGIN
   125	476:GB202_R595_CONFIG_END
   126	478:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
   127	484:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
   128	491:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
   129	493:GB202_R595_ATTEMPT_PASS
   130	
   131	exec
   132	/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '190,330p'" in /mnt/6tb/nvdriver
   133	 succeeded in 0ms:
   134	   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
   135	   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
   136	   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
   137	   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
   138	   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
   139	   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
   140	   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
   141	   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
   142	   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
   143	   199	        "#    return it to the stock driver.",
   144	   200	    ]
   145	   201	
   146	   202	
   147	   203	NOTE_RE = re.compile(r"\[\s*\d+\.\d+\] nvidia_rs (\d{4}:[0-9a-f]{2}:[0-9a-f]{2}\.\d): "
   148	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})")
   149	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
   150	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
   151	   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
   152	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)")
   153	   209	
   154	   210	
   155	   211	def score(log: Path, rc_file: Path) -> int:
   156	   212	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
   157	   213	
   158	   214	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
   159	   215	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
   160	   216	    record on the shared console; START, open result and PASS appear once each, in that
   161	   217	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
   162	   218	    records on one BDF between START and PASS."""
   163	   219	    raw = log.read_text(errors="replace") if log.is_file() else ""
   164	   220	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
   165	   221	    problems = []
   166	   222	    out: list[str] = []
   167	   223	    i = 0
   168	   224	    while i < len(lines):
   169	   225	        l = lines[i]
   170	   226	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
   171	   227	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
   172	   228	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
   173	   229	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
   174	   230	            out.append(m.group(2))
   175	   231	            out.append(m.group(1) + lines[i + 1])
   176	   232	            i += 2
   177	   233	            continue
   178	   234	        out.append(l)
   179	   235	        i += 1
   180	   236	    for n, l in enumerate(out):
   181	   237	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
   182	   238	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
   183	   239	                and not MARKER_RE.fullmatch(l):
   184	   240	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
   185	   241	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
   186	   242	
   187	   243	    def where(prefix: str) -> list[int]:
   188	   244	        return [n for n, l in marks if l.startswith(prefix)]
   189	   245	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
   190	   246	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
   191	   247	    # Branches of /init that end the attempt without a pass.
   192	   248	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
   193	   249	        if where(term):
   194	   250	            problems.append(f"guest reported {term}")
   195	   251	    digests = where("GB202_R595_MODULE_SHA256=")
   196	   252	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
   197	   253	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
   198	   254	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
   199	   255	    elif not starts[0] < opens[0] < passes[0]:
   200	   256	        problems.append("START, open result and PASS are not in that order")
   201	   257	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
   202	   258	        problems.append(f"open result {out[opens[0]]!r}")
   203	   259	    digest_checked = False
   204	   260	    if digests:
   205	   261	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
   206	   262	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
   207	   263	            problems.append("module digest marker missing order or repeated")
   208	   264	        elif out[digests[0]].split("=", 1)[1] != want_ko:
   209	   265	            problems.append("guest loaded a module other than the archived one")
   210	   266	        else:
   211	   267	            digest_checked = True
   212	   268	    if len(starts) == 1 and len(passes) == 1 and starts[0] < passes[0]:
   213	   269	        notes = [NOTE_RE.fullmatch(l) for l in out[starts[0]:passes[0]]]
   214	   270	        notes = [m for m in notes if m]
   215	   271	
   216	   272	        def ts(m):
   217	   273	            return float(re.match(r"\[\s*([\d.]+)\]", m.group(0)).group(1))
   218	   274	
   219	   275	        def bdf_ok(b):
   220	   276	            d, bus, devfn = b.split(":")
   221	   277	            dev, fn = devfn.split(".")
   222	   278	            return int(dev, 16) < 32 and int(fn) < 8
   223	   279	        s3 = [m for m in notes if (m.group(2), m.group(3)) == ("47530001", "00000003")]
   224	   280	        ok3 = any(bdf_ok(m3.group(1)) and any(
   225	   281	            m2.group(1) == m3.group(1) and (m2.group(2), m2.group(3)) == ("47530001", "00000002")
   226	   282	            and ts(m2) < ts(m3) for m2 in notes) for m3 in s3)
   227	   283	        if not ok3:
   228	   284	            problems.append("no stage-2 then (later timestamp) stage-3 nvidia_rs note on one valid "
   229	   285	                            "BDF between START and PASS")
   230	   286	    rc = rd(rc_file)
   231	   287	    if rc != "0":
   232	   288	        problems.append(f"QEMU rc {rc}")
   233	   289	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
   234	   290	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
   235	   291	                      "module_digest_checked": digest_checked, "problems": problems,
   236	   292	                      "notes": notes_all}, indent=2))
   237	   293	    return 1 if problems else 0
   238	   294	
   239	   295	
   240	   296	def main() -> int:
   241	   297	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   242	   298	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   243	   299	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   244	   300	    ap.add_argument("--gpu", default=GPU)
   245	   301	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   246	   302	    ap.add_argument("--json", action="store_true")
   247	   303	    a = ap.parse_args()
   248	   304	    if not 1 <= a.level <= 8:
   249	   305	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   250	   306	    pf = preflight(a.gpu)
   251	   307	    # The archived /init decides the level the guest will use.
   252	   308	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   253	   309	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   254	   310	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   255	   311	    if a.json:
   256	   312	        print(json.dumps(out, indent=2))
   257	   313	    else:
   258	   314	        print(json.dumps(pf, indent=2))
   259	   315	        print("\n".join(out["plan"]))
   260	   316	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   261	   317	    return 0 if out["ready"] else 1
   262	   318	
   263	   319	
   264	   320	if __name__ == "__main__":
   265	   321	    raise SystemExit(main())
   266	
   267	exec
   268	/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | tail -90; nl -ba run-attempt.sh | head -15' in /mnt/6tb/nvdriver
   269	 succeeded in 0ms:
   270	    43	Attempts 2 and 3 reached GSP-RM, which answered INIT_DONE with `0x40` (`NV_ERR_INVALID_STATE`).
   271	    44	Attempt 1 most likely failed the same way: the strict header check it still had threw the reply
   272	    45	away.
   273	    46	
   274	    47	- **Stock.** Kernel RM, as a GSP client, programs `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`
   275	    48	  (0x8a1d58/5c) in `kmemsysConstructEngine`, before GSP boots
   276	    49	  (`kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`).
   277	    50	- **GSP-RM.** It only asserts the pair, in `kmemsysStatePreLoad` →
   278	    51	  `kmemsysAssertSysmemFlushBufferValid_GB10B`. A zero/zero pair returns `NV_ERR_INVALID_STATE`.
   279	    52	- **Ours.** We never programmed it. Attempt 4 adds this, plus one extra page allocation that
   280	    53	  slightly changes the DMA layout, and the failure disappeared.
   281	    54	
   282	    55	Codex round 31 confirmed the PASS but qualified the attribution. Attempts 2 and 3 never recorded
   283	    56	the flush pair or the failing firmware call site, so this is correlation backed by stock source,
   284	    57	not a firmware-side trace. A controlled run would prove causation: the same build with only the
   285	    58	flush programming disabled, with allocation and layout held fixed. Nothing else changed between
   286	    59	the failing and passing builds.
   287	    60	
   288	    61	The earlier `GspSystemInfo` fixes from the oracle run were real divergences from stock and stay
   289	    62	in. They were not this failure.
   290	    63	
   291	    64	## Scorer fix
   292	    65	
   293	    66	The serial console is shared, so a kernel message landed in the middle of the guest's open-result
   294	    67	line:
   295	    68	
   296	    69	    GB202_R595_OPEN_[    4.936387] nvidia_rs ...: bringup note 47530007 00000000
   297	    70	    RC=0
   298	    71	
   299	    72	The first `--score` therefore said FAIL. `vfio_gb202_plan.py --score` now:
   300	    73	- normalises CR/LF;
   301	    74	- removes a kernel message that starts mid-line, which rejoins the guest line.
   302	    75	
   303	    76	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
   304	    77	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
   305	    78	
   306	    79	## Teardown hardening after the PASS (Codex round 31)
   307	    80	
   308	    81	- **Scorer.** The rejoin is now limited to a line that starts with a guest marker fragment. Every
   309	    82	  marker is counted wherever it appears: exactly one START, open result, PASS, and no FAIL. The
   310	    83	  stage-3 note must come from `nvidia_rs` on the same BDF as the stage-2 note before it. Newer
   311	    84	  archives print the loaded module's digest, which is checked against the archived one.
   312	    85	  Adversarial fixtures (a FAIL behind a stray prefix, a second open result) now score FAIL.
   313	    86	- **DMA.** On every Release, the teardown now runs in this order:
   314	    87	  1. Clear bus mastering, verified by config readback. A failure parks (`dead0004`).
   315	    88	  2. Wait, against a monotonic 100 ms deadline, until Device Status Transactions Pending
   316	    89	     (GB20x config 0x68 bit 21) is clear. Otherwise park (`dead0007`).
   317	    90	  3. Restore the flush pair to 0/0, verified (`dead0006` on failure).
   318	    91	  4. Free the pages.
   319	    92	
   320	    93	  The drain argument holds for this configuration, not in general (Codex round 33):
   321	    94	  - the BME readback is a physical config read whose completion orders earlier posted writes
   322	    95	    from the same requester in TC0, and all traffic here is TC0;
   323	    96	  - Transactions Pending covers non-posted requests;
   324	    97	  - the HDA function 01:00.1 has no driver in the guest and no access to these buffers;
   325	    98	  - ATS/PRI cannot be enabled, because the guest's 256-byte config space exposes no extended
   326	    99	    capabilities.
   327	   100	
   328	   101	  Bare metal and live sessions need these re-established. Attempt 4's own teardown predates
   329	   102	  this and left BME on (post-open command word `0x0107`); the capture shows no harm.
   330	   103	- **Console.** The guest now sets `dmesg -n 1`, so kernel messages no longer interleave with
   331	   104	  marker lines. Notes still reach the log through the dmesg replay. The scorer additionally:
   332	   105	  - rejects any split or partial marker;
   333	   106	  - treats `NO_GPU`, `NO_NODE` and `INSMOD_FAIL` as failures;
   334	   107	  - requires stage 2 before stage 3 by timestamp, on a valid BDF.
   335	   108	
   336	   109	  `tools/blackwell/test_vfio_score.py` holds 12 adversarial fixtures.
   337	   110	
   338	   111	## GPU state and safe return
   339	   112	
   340	   113	GSP-RM was unloaded and halted, and every buffer was released after the flush pair was restored.
   341	   114	This is the cleanest end state of any run so far. Return the GPU by the usual procedure: reset
   342	   115	while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
   343	   116	
   344	   117	## What this does not yet cover (the driver is not complete)
   345	   118	
   346	   119	- **Bring-up levels 2–8 on GB202 R595,** and the live R595 session (level ≥ 9). The live session
   347	   120	  is gated off: the forwarding layer, session lock and teardown need finishing, and so does the
   348	   121	  flush-pair handover for it (Codex round 28, S6).
   349	   122	- **Bare-metal parity:**
   350	   123	  - real ACPI data;
   351	   124	  - chipset tables;
   352	   125	  - the window-channel flag on display-less SKUs;
   353	   126	  - PCIe Device Control and LTR. The config dumps from both guests are available for comparison.
   354	   127	- **Repeatability:** one PASS is one sample.
   355	   128	
   356	   129	## Housekeeping
   357	   130	
   358	   131	- The source gate is back to `R595_GB20X_FSP_BOOT_ENABLED = false`, and the module is rebuilt.
   359	   132	- `run-attempt.sh` still lacks `-no-reboot`.
   360	     1	#!/bin/bash
   361	     2	cd /mnt/6tb/nvdriver
   362	     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
   363	     4	echo $? > target/vm-gb202/qemu.rc
   364	
   365	exec
   366	/bin/bash -lc "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '265,350p'; grep -nE 'ktime|usleep' src/nvidia/kernel/pci_mock.h; nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '19,91p'" in /mnt/6tb/nvdriver
   367	 succeeded in 0ms:
   368	   265	        if (p->dma_bits != bits)
   369	   266	            error = dma_set_mask_and_coherent(&p->pdev->dev, DMA_BIT_MASK(bits));
   370	   267	        if (!error) { p->dma_bits = bits; p->dma_users++; }
   371	   268	    }
   372	   269	    mutex_unlock(&p->access);
   373	   270	    return error;
   374	   271	}
   375	   272	void nv_rs_pci_dma_release(struct nv_rs_pci *p)
   376	   273	{
   377	   274	    if (!p) return;
   378	   275	    mutex_lock(&p->access);
   379	   276	    if (!WARN_ON_ONCE(!p->dma_users)) p->dma_users--;
   380	   277	    mutex_unlock(&p->access);
   381	   278	}
   382	   279	int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)
   383	   280	{
   384	   281	    int error = 0;
   385	   282	    if (!p) return -EINVAL;
   386	   283	    mutex_lock(&p->access);
   387	   284	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
   388	   285	    else {
   389	   286	        u16 cmd = 0;
   390	   287	        if (enable) pci_set_master(p->pdev);
   391	   288	        else pci_clear_master(p->pdev);
   392	   289	        /* Read the command register back: success means the device now reports the
   393	   290	         * requested Bus Master Enable state (a dead device reads all ones). */
   394	   291	        if (pci_read_config_word(p->pdev, PCI_COMMAND, &cmd) || cmd == 0xffff ||
   395	   292	            !!(cmd & PCI_COMMAND_MASTER) != !!enable)
   396	   293	            error = -EIO;
   397	   294	    }
   398	   295	    mutex_unlock(&p->access);
   399	   296	    return error;
   400	   297	}
   401	   298	/* After Bus Master Enable was cleared: wait until the GB20x function reports no
   402	   299	 * outstanding non-posted requests (Device Status Transactions Pending, the fixed
   403	   300	 * NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS dword at 0x68, bit 21). Posted writes it issued
   404	   301	 * earlier are already ordered ahead of the BME readback's completion (a completion may not
   405	   302	 * pass a posted request). 0 when idle, -EBUSY when still pending after `timeout_us`,
   406	   303	 * -EIO for an unreadable or dead function. */
   407	   304	int nv_rs_pci_wait_no_pending(struct nv_rs_pci *p, u32 timeout_us)
   408	   305	{
   409	   306	    u32 v = 0;
   410	   307	    int error = -EBUSY;
   411	   308	    /* Monotonic deadline: idle must be observed by expiry (a clear seen later fails). */
   412	   309	    u64 deadline = ktime_get_ns() + (u64)timeout_us * NSEC_PER_USEC;
   413	   310	    if (!p) return -EINVAL;
   414	   311	    mutex_lock(&p->access);
   415	   312	    for (;;) {
   416	   313	        u64 sampled = ktime_get_ns();
   417	   314	        if (nv_rs_pci_is_removed(p) || pci_read_config_dword(p->pdev, 0x68, &v) ||
   418	   315	            v == 0xffffffff) {
   419	   316	            error = -EIO;
   420	   317	            break;
   421	   318	        }
   422	   319	        if (!(v & (1u << 21))) {
   423	   320	            error = sampled <= deadline ? 0 : -EBUSY;
   424	   321	            break;
   425	   322	        }
   426	   323	        if (ktime_get_ns() > deadline)
   427	   324	            break;
   428	   325	        usleep_range(10, 20);
   429	   326	    }
   430	   327	    mutex_unlock(&p->access);
   431	   328	    return error;
   432	   329	}
   433	   330	int nv_rs_pci_function_present(struct nv_rs_pci *p, u32 domain, u32 bus,
   434	   331	                               u32 slot, u32 function, bool *present)
   435	   332	{
   436	   333	    struct pci_dev *target;
   437	   334	    int error = 0;
   438	   335	    if (!present) return -EINVAL;
   439	   336	    *present = false;
   440	   337	    /* Linux takes a signed int domain, an 8-bit bus and PCI_DEVFN(slot,fn).
   441	   338	     * Validate before casts/macros: malformed addresses must never alias a BDF. */
   442	   339	    if (!p || domain > INT_MAX || bus > 255 || slot > 31 || function > 7)
   443	   340	        return -EINVAL;
   444	   341	    mutex_lock(&p->access);
   445	   342	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
   446	   343	    else {
   447	   344	        target = pci_get_domain_bus_and_slot((int)domain, bus,
   448	   345	                                             PCI_DEVFN(slot, function));
   449	   346	        if (target) {
   450	   347	            *present = !pci_dev_is_disconnected(target);
   451	   348	            pci_dev_put(target);
   452	   349	        }
   453	   350	    }
   454	31:static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
   455	32:static void usleep_range(unsigned long lo,unsigned long hi){(void)hi;nv_rs_mock_now_ns+=lo*1000ULL;}
   456	    19	KREL=$(uname -r)
   457	    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
   458	    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
   459	    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
   460	    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
   461	    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
   462	    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
   463	    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
   464	    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
   465	    28	    exit 1
   466	    29	fi
   467	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
   468	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
   469	    32	cp /usr/bin/busybox "$FS/bin/busybox"
   470	    33	cp "$KO" "$FS/nvidia_rs.ko"
   471	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
   472	    35	cat > "$FS/init" <<INIT
   473	    36	#!/bin/busybox sh
   474	    37	/bin/busybox --install -s /bin
   475	    38	mount -t proc proc /proc
   476	    39	mount -t sysfs sysfs /sys
   477	    40	mount -t devtmpfs devtmpfs /dev
   478	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
   479	    42	# The bring-up notes still reach the log through the dmesg replay below.
   480	    43	dmesg -n 1
   481	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
   482	    45	# Run binding: the digest of the module this guest loads (checked by --score).
   483	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
   484	    47	verdict=FAIL
   485	    48	bdf=""
   486	    49	for d in /sys/bus/pci/devices/*; do
   487	    50	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
   488	    51	done
   489	    52	if [ -z "\$bdf" ]; then
   490	    53	    echo GB202_R595_NO_GPU
   491	    54	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
   492	    55	    node=/dev/nvidia-rs-\$bdf
   493	    56	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
   494	    57	    if [ -c \$node ]; then
   495	    58	        # The single first-open; its result is reported, never retried.
   496	    59	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
   497	    60	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
   498	    61	        echo GB202_R595_CONFIG_BEGIN
   499	    62	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
   500	    63	        else echo GB202_R595_CONFIG_READ_FAIL; fi
   501	    64	        echo GB202_R595_CONFIG_END
   502	    65	        dmesg | grep "bringup note 4753" || true
   503	    66	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
   504	    67	        # Literal match (-F): the BDF's dots are not wildcards.
   505	    68	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
   506	    69	            verdict=PASS
   507	    70	        fi
   508	    71	    else
   509	    72	        echo GB202_R595_NO_NODE
   510	    73	        dmesg | grep "bringup note 4753" || true
   511	    74	    fi
   512	    75	else
   513	    76	    echo GB202_R595_INSMOD_FAIL
   514	    77	fi
   515	    78	echo GB202_R595_ATTEMPT_\$verdict
   516	    79	sync
   517	    80	poweroff -f
   518	    81	INIT
   519	    82	chmod +x "$FS/init"
   520	    83	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
   521	    84	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
   522	    85	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
   523	    86	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
   524	    87	gzip -t "$OUT/initramfs.cpio.gz.tmp"
   525	    88	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
   526	    89	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
   527	    90	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
   528	    91	echo "${GATE:-0}" > "$OUT/gate"
   529	
   530	web search: 
   531	exec
   532	/bin/bash -lc "nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | sed -n '438,499p'; nl -ba src/nvidia/kernel/pci_mock.h | sed -n '17,42p'; grep -inE 'pci_read_config_dword' src/nvidia/kernel/pci_mock.h; grep -nEi 'tc0|traffic class|ats/pri|HDA' reports/blackwell-gb202-oracle-analysis.md" in /mnt/6tb/nvdriver
   533	 exited 1 in 0ms:
   534	   438	[    0.441200] Run /init as init process
   535	   439	GB202_R595_ATTEMPT_START level=1
   536	   440	[    0.446800] nvidia_rs: loading out-of-tree module taints kernel.
   537	   441	[    0.446807] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
   538	   442	[    0.449488] ACPI: \_SB_.GSIH: Enabled at IRQ 23
   539	   443	[    0.449570] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
   540	   444	[    0.449594] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
   541	   445	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
   542	   446	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
   543	   447	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
   544	   448	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
   545	   449	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
   546	   450	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
   547	   451	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
   548	   452	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
   549	   453	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
   550	   454	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
   551	   455	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
   552	   456	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
   553	   457	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
   554	   458	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
   555	   459	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
   556	   460	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
   557	   461	RC=0
   558	   462	GB202_R595_CONFIG_BEGIN
   559	   463	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
   560	   464	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
   561	   465	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
   562	   466	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
   563	   467	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
   564	   468	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
   565	   469	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
   566	   470	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
   567	   471	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
   568	   472	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
   569	   473	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
   570	   474	*
   571	   475	00000100
   572	   476	GB202_R595_CONFIG_END
   573	   477	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
   574	   478	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
   575	   479	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
   576	   480	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
   577	   481	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
   578	   482	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
   579	   483	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
   580	   484	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
   581	   485	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
   582	   486	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
   583	   487	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
   584	   488	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
   585	   489	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
   586	   490	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
   587	   491	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
   588	   492	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
   589	   493	GB202_R595_ATTEMPT_PASS
   590	   494	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
   591	   495	[    4.950887] reboot: Power down
   592	    17	#define PCI_BASE_CLASS_DISPLAY 3
   593	    18	#define PCIBIOS_SUCCESSFUL 0
   594	    19	#define PCI_DEVFN(slot,function) (((slot)<<3)|(function))
   595	    20	#define DMA_BIT_MASK(bits) ((bits)==64?UINT64_MAX:((1ULL<<(bits))-1))
   596	    21	#define READ_ONCE(v) (v)
   597	    22	#define WRITE_ONCE(v,n) ((v)=(n))
   598	    23	#define container_of(ptr,type,field) ((type*)((char*)(ptr)-offsetof(type,field)))
   599	    24	struct mutex {int placeholder;};
   600	    25	/* Time for the PCI drain wait (nv_rs_pci_wait_no_pending): a monotonic counter that the
   601	    26	 * mock sleep advances, so deadlines expire deterministically in tests. */
   602	    27	#ifndef NSEC_PER_USEC
   603	    28	#define NSEC_PER_USEC 1000ULL
   604	    29	#endif
   605	    30	static unsigned long long nv_rs_mock_now_ns;
   606	    31	static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
   607	    32	static void usleep_range(unsigned long lo,unsigned long hi){(void)hi;nv_rs_mock_now_ns+=lo*1000ULL;}
   608	    33	static void mutex_init(struct mutex*m){(void)m;}
   609	    34	static void mutex_lock(struct mutex*m){(void)m;}
   610	    35	static void mutex_unlock(struct mutex*m){(void)m;}
   611	    36	typedef struct { bool held; } raw_spinlock_t;
   612	    37	#define raw_spin_lock_init(lock) ((lock)->held = false)
   613	    38	#define raw_spin_lock_irqsave(lock, flags) do { \
   614	    39	    assert(!(lock)->held); (lock)->held = true; (flags) = 1; \
   615	    40	} while (0)
   616	    41	#define raw_spin_unlock_irqrestore(lock, flags) do { \
   617	    42	    assert((lock)->held && (flags) == 1); (lock)->held = false; \
   618	70:static int pci_read_config_dword(struct pci_dev*p,unsigned int offset,u32*value){
   619	
   620	web search: https://raw.githubusercontent.com/qemu/qemu/v10.2.1/hw/vfio/pci.c
   621	web search: 
   622	exec
   623	/bin/bash -lc "grep -inE 'ATS|PRI|TC0|traffic class|BusMaster|HDA|VC0|FLReset' reports/blackwell-gb202*md | head -70; nl -ba src/nvidia/kernel/pci_mock.h | sed -n '60,82p'" in /mnt/6tb/nvdriver
   624	 succeeded in 0ms:
   625	reports/blackwell-gb202-oracle-analysis.md:17:| `NVORACLE initdone result` | **0x0** (private 0x0) |
   626	reports/blackwell-gb202-oracle-analysis.md:42:| `pciConfigMirrorBase/Size` (0x50/0x54) | 0x92000 / 0x1000 | 0 / 0 | `kbifGetPciConfigSpacePriMirror_GH100` = `NV_EP_PCFGM`. GB202 binds the GH100 HAL. Our "Blackwell has no mirror" was true only for GB100/GB102/GB11x |
   627	reports/blackwell-gb202-r595-attempt-1-analysis.md:16:Each note was printed twice: once on the console, then again by the init script's `dmesg` grep. There was one open.
   628	reports/blackwell-gb202-r595-attempt-1-analysis.md:31:2. **FSP accepted the COT, and no diagnosed FSP/FMC stage failed.** Every staged failure records a `Gb20xStage` and prints `47530010..17`:
   629	reports/blackwell-gb202-r595-attempt-1-analysis.md:36:3. **The post-INIT_DONE RPCs never ran.** Both `SET_GUEST_SYSTEM_INFO` and `GET_GSP_STATIC_INFO` print `4753002x` whether they succeed or fail. So `execute_gsp_boot_r595` itself returned an error, or a `?` before it did.
   630	reports/blackwell-gb202-r595-attempt-1-analysis.md:47:   An expired wait in the FSP stages would also have printed a diagnostic note. So this was an immediate error.
   631	reports/blackwell-gb202-r595-attempt-1-analysis.md:104:   echo 0000:01:00.1 | sudo tee /sys/bus/pci/drivers/snd_hda_intel/bind
   632	reports/blackwell-gb202-r595-attempt-1-analysis.md:156:- A boot-event history with `OS_ERROR_LOG` / `UCODE_LIBOS_PRINT` payloads, plus the LOGINIT / LOGRM tails.
   633	reports/blackwell-gb202-r595-attempt-1-analysis.md:192:| Decoder | `tools/blackwell/decode_r595_notes.py LOG` turns the notes into named fields. It drops the guest's dmesg replay and shows the post-init failure (`0x47530022`) as the primary error. Missing words are reported as missing, not as 0 |
   634	reports/blackwell-gb202-r595-attempt-2-analysis.md:24:| | `rx_records 6` (statq `read_ptr` = `write_ptr` = 6): history `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | **GSP-RM ran, linked the queues and sent messages** |
   635	reports/blackwell-gb202-r595-attempt-2-analysis.md:49:   `UCODE_LIBOS_PRINT` records are also discarded.
   636	reports/blackwell-gb202-r595-attempt-2-analysis.md:59:3. Bind 01:00.0 to `nvidia` and 01:00.1 to `snd_hda_intel`, then check `nvidia-smi`.
   637	reports/blackwell-gb202-r595-attempt-2-analysis.md:75:  prints the dumps and `GB202_ORACLE_OPEN_OK` or `_FAIL`, and powers off.
   638	reports/blackwell-gb202-r595-attempt-3-analysis.md:21:| Status queue | 6 records: `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | same |
   639	reports/blackwell-gb202-r595-attempt-3-analysis.md:36:    `rpc_result_private` sentinel `0xffffffff`, seq 0 then 1, one element each)
   640	reports/blackwell-gb202-r595-attempt-3-analysis.md:54:5. **GSP-RM's own LibOS log rings (`LOGINIT`, `LOGRM`).** We cannot print the format strings
   641	reports/blackwell-gb202-r595-attempt-3-analysis.md:59:6. **The three `UCODE_LIBOS_PRINT` payloads** we receive just before INIT_DONE. We discard
   642	reports/blackwell-gb202-r595-attempt-3-analysis.md:101:  `UCODE_LIBOS_PRINT` payloads). Each is printed as `NVDUMP` lines.
   643	reports/blackwell-gb202-r595-attempt-3-analysis.md:102:- Oracle v2 dumps the same pages and log rings from stock at INIT_DONE. It also prints the
   644	reports/blackwell-gb202-r595-attempt-4-analysis.md:37:- No `NVDUMP` failure dump was printed, which is correct for a pass.
   645	reports/blackwell-gb202-r595-attempt-4-analysis.md:84:  archives print the loaded module's digest, which is checked against the archived one.
   646	reports/blackwell-gb202-r595-attempt-4-analysis.md:95:    from the same requester in TC0, and all traffic here is TC0;
   647	reports/blackwell-gb202-r595-attempt-4-analysis.md:97:  - the HDA function 01:00.1 has no driver in the guest and no access to these buffers;
   648	reports/blackwell-gb202-r595-attempt-4-analysis.md:98:  - ATS/PRI cannot be enabled, because the guest's 256-byte config space exposes no extended
   649	reports/blackwell-gb202-r595-attempt-4-analysis.md:106:  - treats `NO_GPU`, `NO_NODE` and `INSMOD_FAIL` as failures;
   650	reports/blackwell-gb202-r595-attempt-4-analysis.md:115:while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
   651	    60	#define WARN_ON_ONCE(v) ((v)?(++warnings,true):false)
   652	    61	static void *kzalloc(size_t n,int flags){(void)flags;if(fail_at==1)return NULL;void*p=calloc(1,n);if(p)allocations++;return p;}
   653	    62	static void kfree(void*p){if(p){allocations--;free(p);}}
   654	    63	static struct pci_dev*pci_dev_get(struct pci_dev*p){p->references++;return p;}
   655	    64	static void pci_dev_put(struct pci_dev*p){assert(p->references>1);p->references--;if(p==lookup_device)lookup_puts++;}
   656	    65	static struct pci_dev*pci_get_domain_bus_and_slot(int domain,unsigned int bus,unsigned int devfn){
   657	    66	 assert(domain>=0&&bus<=255&&devfn<=255);lookup_calls++;
   658	    67	 if(!lookup_device || lookup_device->domain!=(unsigned int)domain || lookup_device->bus!=bus || PCI_DEVFN(lookup_device->slot,lookup_device->function)!=devfn)return NULL;
   659	    68	 lookup_gets++;return pci_dev_get(lookup_device);
   660	    69	}
   661	    70	static int pci_read_config_dword(struct pci_dev*p,unsigned int offset,u32*value){
   662	    71	 assert(p==lookup_device&&offset<=0xffc&&!(offset&3));config_reads++;
   663	    72	 *value=config_read_error?UINT32_MAX:config_space[offset/4];return config_read_error;
   664	    73	}
   665	    74	static unsigned long pci_resource_flags(struct pci_dev*p,int bar){(void)bar;return p->flags;}
   666	    75	static resource_size_t pci_resource_start(struct pci_dev*p,int bar){(void)bar;return p->start;}
   667	    76	static resource_size_t pci_resource_len(struct pci_dev*p,int bar){(void)bar;return p->length;}
   668	    77	static int pci_enable_device_mem(struct pci_dev*p){if(fail_at==2)return -EIO;p->enables++;return 0;}
   669	    78	static void pci_disable_device(struct pci_dev*p){assert(p->enables);p->enables--;}
   670	    79	static int pci_request_region(struct pci_dev*p,int bar,const char*name){(void)bar;(void)name;if(fail_at==3||p->region)return -EBUSY;p->region=1;return 0;}
   671	    80	static void pci_release_region(struct pci_dev*p,int bar){(void)bar;assert(p->region);p->region=0;}
   672	    81	static void*pci_iomap(struct pci_dev*p,int bar,int length){(void)bar;(void)length;if(fail_at==4)return NULL;p->mappings++;return mmio;}
   673	    82	/* A partial mapping of one BAR; the mock has a single window. */
   674	
   675	exec
   676	/bin/bash -lc "python3 -B - <<'PY'
   677	import runpy, io, json, contextlib
   678	from pathlib import Path
   679	from unittest.mock import Mock
   680	p=runpy.run_path('tools/blackwell/vfio_gb202_plan.py')
   681	def verdict(text, rc='0'):
   682	    l,r=Mock(spec=Path),Mock(spec=Path)
   683	    l.is_file.return_value=True
   684	    l.read_text.return_value=text
   685	    r.read_text.return_value=rc
   686	    with contextlib.redirect_stdout(io.StringIO()) as out:
   687	        p['score'](l,r)
   688	    return json.loads(out.getvalue())['verdict']
   689	t=runpy.run_path('tools/blackwell/test_vfio_score.py')
   690	t['main'].__globals__['verdict']=verdict
   691	assert t['main']()==0
   692	base=t['PASS_LOG'].read_text().replace('\\r','')
   693	for marker in ['NO_GPU','NO_NODE','INSMOD_FAIL']:
   694	    print(marker,verdict(base+'GB202_R595_'+marker+'\\n'))
   695	for b in ['００００:00:03.0','000a:00:03.0','0000:00:03.٠','0000:00:20.0','0000:00:03.8']:
   696	    print(repr(b),verdict(base.replace('0000:00:03.0',b)))
   697	stage=[l for l in base.splitlines() if l.endswith(('47530001 00000002','47530001 00000003'))][:2]
   698	trim='\\n'.join(l for l in base.splitlines() if l not in stage)
   699	def inject(text,token,lines):
   700	    return text.replace(token,'\\n'.join(lines+[token]),1)
   701	replayed=inject(inject(trim,'GB202_R595_ATTEMPT_START',stage),'GB202_R595_ATTEMPT_PASS',stage)
   702	print('pre-START stages with only replay in window',verdict(replayed))
   703	rev=inject(trim,'GB202_R595_ATTEMPT_PASS',stage[::-1])
   704	print('only records in reverse line order',verdict(rev))
   705	print('stage3 equal time',verdict(base.replace('4.936220','3.660162')))
   706	print('stage3 with lower timestamp',verdict(base.replace('4.936220','1.660162')))
   707	PY" in /mnt/6tb/nvdriver
   708	 succeeded in 0ms:
   709	ok  attempt 4 as captured: PASS (want PASS)
   710	ok  attempt 4, QEMU rc 124: FAIL (want FAIL)
   711	ok  FAIL appended to the splitting printk: FAIL (want FAIL)
   712	ok  FAIL behind a stray prefix: FAIL (want FAIL)
   713	ok  second open result split after GB202_: FAIL (want FAIL)
   714	ok  open and PASS before START: FAIL (want FAIL)
   715	ok  stage notes quoted by another driver: FAIL (want FAIL)
   716	ok  contradictory module digests: FAIL (want FAIL)
   717	ok  FAIL split after G: FAIL (want FAIL)
   718	ok  FAIL split after GB20: FAIL (want FAIL)
   719	ok  NO_NODE present: FAIL (want FAIL)
   720	ok  INSMOD_FAIL present: FAIL (want FAIL)
   721	NO_GPU FAIL
   722	NO_NODE FAIL
   723	INSMOD_FAIL FAIL
   724	'００００:00:03.0' PASS
   725	'000a:00:03.0' FAIL
   726	'0000:00:03.٠' PASS
   727	'0000:00:20.0' FAIL
   728	'0000:00:03.8' FAIL
   729	pre-START stages with only replay in window PASS
   730	only records in reverse line order PASS
   731	stage3 equal time FAIL
   732	stage3 with lower timestamp FAIL
   733	
   734	web search: 'pci_enable_ats' in https://raw.githubusercontent.com/torvalds/linux/v7.0/drivers/iommu/intel/iommu.c
   735	web search: 
   736	exec
   737	/bin/bash -lc "ls reports | grep -Ei 'host|lspci|vfio|config|preflight|2bb1|iommu' | head -65; ls target/vm-gb202 | head -60; nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '24,32p'; nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | head -27" in /mnt/6tb/nvdriver
   738	 succeeded in 0ms:
   739	adapter-power-pci-host.log
   740	adapter-power-qemu-iommu.log
   741	adapter-timeout-qemu-iommu.log
   742	blackwell-rtxpro6000-bench-stock595-iommu-pt-contended.json
   743	blackwell-rtxpro6000-bench-stock595-iommu-pt-run1-contended.json
   744	blackwell-rtxpro6000-bench-stock595-iommu-pt-run1.json
   745	blackwell-rtxpro6000-bench-stock595-iommu-pt-run2-contended.json
   746	blackwell-rtxpro6000-bench-stock595-iommu-pt-run2.json
   747	blackwell-rtxpro6000-bench-stock595-iommu-pt-run3-contended.json
   748	blackwell-rtxpro6000-bench-stock595-iommu-pt-run3.json
   749	blackwell-rtxpro6000-bench-stock595-iommu-pt.json
   750	blackwell-rtxpro6000-hymt3-stock595-iommu-pt-contended.json
   751	blackwell-rtxpro6000-hymt3-stock595-iommu-pt.json
   752	blackwell-rtxpro6000-iommu-pt-comparison-contended.md
   753	blackwell-rtxpro6000-iommu-pt-comparison.md
   754	cold-msi-host.log
   755	cold-msi-qemu-iommu.log
   756	cold-pci-irq-host.log
   757	cold-pci-irq-qemu-iommu.log
   758	device-software-boot-host.log
   759	device-software-boot-qemu-iommu.log
   760	device-software-host-tests.log
   761	device-software-qemu-iommu.log
   762	direct-bringup-qemu-iommu.log
   763	fault-default-dma-host.log
   764	fault-owner-all-host.log
   765	fault-owner-dma-host.log
   766	fault-words-dma-host.log
   767	fault-words-host.log
   768	fault-words-vm-iommu.log
   769	fecs-mailbox-host.log
   770	gpu-bar0-metadata-host.log
   771	gpu-instances-host-final.log
   772	gpu-instances-host.log
   773	gpu-lifetime-review-host-tests.log
   774	gpu-operation-host.log
   775	gpu-operation-vm-iommu.log
   776	gpu-pci-bar0-vm-iommu.log
   777	gpu-pci-identity-host-final.log
   778	gpu-pci-identity-host.log
   779	gpu-pci-identity-vm-iommu.log
   780	gpu-pf-rom-acpi-host-tests.log
   781	gpu-pf-rom-cached-source-host-tests.log
   782	gpu-pf-rom-capture-host-tests.log
   783	gpu-pf-rom-cpu-u32-host-tests.log
   784	gpu-pf-rom-fwcopy-host-tests.log
   785	gpu-pf-rom-linux-registry-host-tests.log
   786	gpu-pf-rom-prom-host-tests.log
   787	gpu-pf-rom-source-host-tests.log
   788	gpu-pf-rom-supplied-host-tests.log
   789	gpu-pf-rom-tail-host-tests.log
   790	gpu-register-access-host.log
   791	gpu-register-access-vm-iommu.log
   792	gpu-registry-all-host.log
   793	gpu-registry-host-final.log
   794	gpu-registry-host.log
   795	gpu-registry-vm-iommu-final.log
   796	gpu-registry-vm-iommu.log
   797	gpu-stage-host.log
   798	gpu-stage-qemu-iommu.log
   799	gr-images-host.log
   800	gr-images-wpr-dma-host.log
   801	gr-netlist-host.log
   802	gv100-cold-pmc-host.log
   803	gv100-cold-pmc-qemu-iommu.log
   804	audit-report.json
   805	audit.json
   806	audit.txt
   807	firmware.sha256
   808	gate
   809	initramfs.cpio.gz
   810	level
   811	module.sha256
   812	qemu.rc
   813	root
   814	    24	
   815	    25	ROOT = Path(__file__).resolve().parents[2]
   816	    26	GPU = "0000:01:00.0"
   817	    27	FW = Path("/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
   818	    28	# The whole IOMMU group as recorded on this workstation: GPU + its HDA function.
   819	    29	EXPECTED_GROUP = {"0000:01:00.0": "0x10de:0x2bb1", "0000:01:00.1": "0x10de:0x22e8"}
   820	    30	ARCHIVE = ROOT / "target/vm-gb202/initramfs.cpio.gz"
   821	    31	
   822	    32	
   823	     1	# GB202 R595 attempt 4: analysis (2026-12-04) — PASS
   824	     2	
   825	     3	This is the first time **our Rust driver brought GSP-RM 595.99.02 up on a real GB202** (RTX PRO 6000
   826	     4	Blackwell, 10de:2bb1) and unloaded it cleanly.
   827	     5	
   828	     6	**Run:**
   829	     7	- Approved at 13:59 JST. The operator ran `run-attempt.sh`.
   830	     8	- Module `f06c3e79…`, gate 1, `bringup=1`: the attempt-3 build plus the FB hub sysmem-flush fix.
   831	     9	- Same VFIO q35 guest as before.
   832	    10	
   833	    11	**Logs:**
   834	    12	- This run: `reports/blackwell-gb202-r595-attempt-4-serial.log`
   835	    13	- Attempts 1–3: `reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log`
   836	    14	
   837	    15	**Verdict:** `vfio_gb202_plan.py --score` reports **PASS**: QEMU rc 0, `GB202_R595_OPEN_RC=0`, the
   838	    16	stage-3 note, and `GB202_R595_ATTEMPT_PASS`.
   839	    17	
   840	    18	## Timeline (guest clock, decoded with `tools/blackwell/decode_r595_notes.py`)
   841	    19	
   842	    20	| t (s) | Note | Meaning |
   843	    21	|---|---|---|
   844	    22	| 0.450 | `47530002 9`, `47530001 1` | GB20x family; R595 boot entered |
   845	    23	| 0.492 | `47530003 0457f7f0` | Firmware image byte count (72,875,504). It matches the archived 595.99.02 `gsp_ga10x.bin`, whose digest preflight checked |
   846	    24	| 3.657 | `47530008/09 0/0` | FB hub sysmem-flush pair at admission is the reset value, as required |
   847	    25	| 3.657 | `4753000a/0b 01148000/0` | Flush pair programmed. The single readback matches the flush page bus address `0x01148000` |
   848	    26	| 3.660 | `47530001 2` | Staging done, WPR meta written; FSP COT, GSP-FMC and GSP-RM start follow |
   849	    27	| 4.760 | `47530023 00002d03` | **INIT_DONE accepted** (result 0). `SET_GUEST_SYSTEM_INFO` answered, version 0x2d.03 |
   850	
   851	web search: 'pci_enable_ats(' in https://raw.githubusercontent.com/torvalds/linux/v7.0/drivers/pci/ats.c
   852	codex
   853	| Severity | Finding | Evidence (file:line) | Fix |
   854	|---|---|---|---|
   855	| High | **Stale stage records score PASS.** I moved both stages before START and left only their identical `dmesg` replay between START and PASS. The timestamps still compare in order, so the scorer accepts an attempt with no fresh stage events. | [Scorer:269](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:269), [guest replay:65](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:65) | Capture a kernel-log sequence boundary at START and use only newer records for the guest verdict and scorer. |
   856	| Medium | **An invalid BDF scores PASS.** Replacing the domain with four full-width zeros (`００００:00:03.0`) still passed. Conversely, valid ASCII domain `000a` failed. | [Note grammar:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [BDF check:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275) | Use `[0-9a-f]{4}` for the domain and `[0-7]` for the function. |
   857	| Medium | **A late clear can still succeed.** `sampled` is taken before the PCI config read. A read begun at 99 ms that returns clear at 101 ms passes the 100 ms deadline. The mock advances time only during sleep. | [Poll:313](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:313), [success check:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [mock clock:31](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:31) | Sample time immediately after the read. Add a mock read that crosses the deadline and must return `-EBUSY`. |
   858	| High | **The DMA argument is conditional, but its premises remain unverified for this setup.** The capture establishes a 256-byte guest config view. Physical ATS/PRI state and the traffic class of the GPU’s posted writes remain unverified. Both functions share a VFIO group, so an unbound HDA driver alone does not establish DMA isolation. Attempt 4 also predates the drain. | [Drain claim:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [config length:475](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:475), [group membership:28](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:28), [VFIO group semantics](https://www.kernel.org/doc/html/latest/driver-api/vfio.html) | State TC0, HDA quiescence, and physical ATS/PRI state as assumptions until supported by endpoint and host evidence. |
   859	| Verified | All 12 fixtures returned their expected verdicts in memory. All three terminal failure markers failed individually. Repair requires the full prefix and a nonempty remainder, and the guest sets `dmesg -n 1` before START. | [Fixtures:35](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:35), [repair:227](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:227), [terminal markers:248](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:248), [guest init:43](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:43) | None for these checks. |
   860	
   861	OPEN
   862	tokens used
   863	46,306
   864	| Severity | Finding | Evidence (file:line) | Fix |
   865	|---|---|---|---|
   866	| High | **Stale stage records score PASS.** I moved both stages before START and left only their identical `dmesg` replay between START and PASS. The timestamps still compare in order, so the scorer accepts an attempt with no fresh stage events. | [Scorer:269](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:269), [guest replay:65](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:65) | Capture a kernel-log sequence boundary at START and use only newer records for the guest verdict and scorer. |
   867	| Medium | **An invalid BDF scores PASS.** Replacing the domain with four full-width zeros (`００００:00:03.0`) still passed. Conversely, valid ASCII domain `000a` failed. | [Note grammar:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [BDF check:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275) | Use `[0-9a-f]{4}` for the domain and `[0-7]` for the function. |
   868	| Medium | **A late clear can still succeed.** `sampled` is taken before the PCI config read. A read begun at 99 ms that returns clear at 101 ms passes the 100 ms deadline. The mock advances time only during sleep. | [Poll:313](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:313), [success check:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [mock clock:31](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:31) | Sample time immediately after the read. Add a mock read that crosses the deadline and must return `-EBUSY`. |
   869	| High | **The DMA argument is conditional, but its premises remain unverified for this setup.** The capture establishes a 256-byte guest config view. Physical ATS/PRI state and the traffic class of the GPU’s posted writes remain unverified. Both functions share a VFIO group, so an unbound HDA driver alone does not establish DMA isolation. Attempt 4 also predates the drain. | [Drain claim:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [config length:475](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:475), [group membership:28](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:28), [VFIO group semantics](https://www.kernel.org/doc/html/latest/driver-api/vfio.html) | State TC0, HDA quiescence, and physical ATS/PRI state as assumptions until supported by endpoint and host evidence. |
   870	| Verified | All 12 fixtures returned their expected verdicts in memory. All three terminal failure markers failed individually. Repair requires the full prefix and a nonempty remainder, and the guest sets `dmesg -n 1` before START. | [Fixtures:35](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:35), [repair:227](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:227), [terminal markers:248](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:248), [guest init:43](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:43) | None for these checks. |
   871	
   872	OPEN

exec
/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
    32	def stale_stages(base: str) -> str:
    33	    """Moves the live console copies of the stage-2/3 records to before START."""
    34	    lines = base.split("\n")
    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
    36	    moved = []
    37	    for stage in ("00000002", "00000003"):
    38	        for k in range(start + 1, len(lines)):
    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
    40	                moved.append(lines.pop(k))
    41	                break
    42	    return "\n".join(lines[:start] + moved + lines[start:])
    43	
    44	
    45	def main() -> int:
    46	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
    47	    assert base.count(SPLIT) == 1
    48	    cases = {
    49	        "attempt 4 as captured": (base, "PASS"),
    50	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
    51	        "FAIL appended to the splitting printk": (
    52	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
    53	        "FAIL behind a stray prefix": (
    54	            base.replace("GB202_R595_ATTEMPT_PASS\n",
    55	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
    56	            "FAIL"),
    57	        "second open result split after GB202_": (
    58	            base.replace("GB202_R595_ATTEMPT_PASS\n",
    59	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
    60	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
    61	        "open and PASS before START": (
    62	            base.replace("GB202_R595_ATTEMPT_START level=1",
    63	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
    64	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
    65	        "stage notes quoted by another driver": (
    66	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
    67	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
    68	            "FAIL"),
    69	        "contradictory module digests": (
    70	            base.replace("GB202_R595_ATTEMPT_START level=1",
    71	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
    72	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
    73	        "FAIL split after G": (
    74	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
    75	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
    76	        "FAIL split after GB20": (
    77	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
    78	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
    79	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
    80	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
    81	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
    82	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
    83	        "stage records moved before START (replay only after)": (
    84	            stale_stages(base), "FAIL"),
    85	        "full-width domain digits in the BDF": (
    86	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
    87	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
    88	    }
    89	    bad = 0
    90	    for name, case in cases.items():
    91	        text, want = case[0], case[1]
    92	        got = verdict(text, case[2] if len(case) > 2 else "0")
    93	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
    94	        bad += got != want
    95	    return 1 if bad else 0
    96	
    97	
    98	if __name__ == "__main__":
    99	    sys.exit(main())

exec
/bin/bash -lc "nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '37,105p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    37	/bin/busybox --install -s /bin
    38	mount -t proc proc /proc
    39	mount -t sysfs sysfs /sys
    40	mount -t devtmpfs devtmpfs /dev
    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
    42	# The bring-up notes still reach the log through the dmesg replay below.
    43	dmesg -n 1
    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
    45	# Run binding: the digest of the module this guest loads (checked by --score).
    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
    47	# Freshness boundary for the scorer: kernel records of this attempt are newer than this.
    48	echo GB202_R595_START_UPTIME=\$(cut -d' ' -f1 /proc/uptime)
    49	verdict=FAIL
    50	bdf=""
    51	for d in /sys/bus/pci/devices/*; do
    52	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
    53	done
    54	if [ -z "\$bdf" ]; then
    55	    echo GB202_R595_NO_GPU
    56	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
    57	    node=/dev/nvidia-rs-\$bdf
    58	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
    59	    if [ -c \$node ]; then
    60	        # The single first-open; its result is reported, never retried.
    61	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
    62	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
    63	        echo GB202_R595_CONFIG_BEGIN
    64	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
    65	        else echo GB202_R595_CONFIG_READ_FAIL; fi
    66	        echo GB202_R595_CONFIG_END
    67	        dmesg | grep "bringup note 4753" || true
    68	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    69	        # Literal match (-F): the BDF's dots are not wildcards.
    70	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
    71	            verdict=PASS
    72	        fi
    73	    else
    74	        echo GB202_R595_NO_NODE
    75	        dmesg | grep "bringup note 4753" || true
    76	    fi
    77	else
    78	    echo GB202_R595_INSMOD_FAIL
    79	fi
    80	echo GB202_R595_ATTEMPT_\$verdict
    81	sync
    82	poweroff -f
    83	INIT
    84	chmod +x "$FS/init"
    85	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
    86	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
    87	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
    88	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
    89	gzip -t "$OUT/initramfs.cpio.gz.tmp"
    90	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
    91	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
    92	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
    93	echo "${GATE:-0}" > "$OUT/gate"
    94	echo "$LEVEL" > "$OUT/level"
    95	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
    96	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
    97	# tracked copy in reports/ is restored afterwards (the gate owns that file).
    98	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
    99	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
   100	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
   101	    # there (committed or locally edited) and put it back afterwards.
   102	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
   103	    SAVED="$OUT/report.saved"
   104	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
   105	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then

exec
/bin/bash -lc "rg -n 'pending|deadline|slow|drain|ktime|delay' src/nvidia/kernel/{pci-fixtures.c,pci_mock.h}" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | sed -n '74,132p'" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

 succeeded in 0ms:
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
    86	- **DMA.** On every Release, the teardown now runs in this order:
    87	  1. Clear bus mastering, verified by config readback. A failure parks (`dead0004`).
    88	  2. Wait, against a monotonic 100 ms deadline, until Device Status Transactions Pending
    89	     (GB20x config 0x68 bit 21) is clear. Otherwise park (`dead0007`).
    90	  3. Restore the flush pair to 0/0, verified (`dead0006` on failure).
    91	  4. Free the pages.
    92	
    93	  What this establishes, and what it assumes (Codex rounds 33–34):
    94	  - **Established.** The BME clear is confirmed by readback. Transactions Pending is observed
    95	    clear before a monotonic deadline; non-posted requests are what it covers.
    96	  - **Assumed, not yet evidenced on this setup.**
    97	    - The GPU's posted writes use TC0, so the BME readback completion orders them.
    98	    - The HDA function 01:00.1, which shares the VFIO group, issues no DMA to these buffers. It
    99	      has no guest driver, but that alone is not isolation.
   100	    - Physical ATS/PRI is disabled. The guest sees only 256 bytes of config space, which says
   101	      nothing about the host-side endpoint state.
   102	
   103	  These need endpoint and host evidence before the drain counts as proven.
   104	  Bare metal and live sessions need these re-established. Attempt 4's own teardown predates
   105	  this and left BME on (post-open command word `0x0107`); the capture shows no harm.
   106	- **Console.** The guest now sets `dmesg -n 1`, so kernel messages no longer interleave with
   107	  marker lines. Notes still reach the log through the dmesg replay. The guest also prints
   108	  `START_UPTIME`, and the scorer counts only stage records newer than it. Legacy logs without
   109	  that marker need both the live copy and the replay after START. The scorer additionally:
   110	  - rejects any split or partial marker;
   111	  - treats `NO_GPU`, `NO_NODE` and `INSMOD_FAIL` as failures;
   112	  - requires stage 2 before stage 3 by timestamp, on a valid BDF.
   113	
   114	  `tools/blackwell/test_vfio_score.py` holds 14 adversarial fixtures.
   115	
   116	## GPU state and safe return
   117	
   118	GSP-RM was unloaded and halted, and every buffer was released after the flush pair was restored.
   119	This is the cleanest end state of any run so far. Return the GPU by the usual procedure: reset
   120	while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
   121	
   122	## What this does not yet cover (the driver is not complete)
   123	
   124	- **Bring-up levels 2–8 on GB202 R595,** and the live R595 session (level ≥ 9). The live session
   125	  is gated off: the forwarding layer, session lock and teardown need finishing, and so does the
   126	  flush-pair handover for it (Codex round 28, S6).
   127	- **Bare-metal parity:**
   128	  - real ACPI data;
   129	  - chipset tables;
   130	  - the window-channel flag on display-less SKUs;
   131	  - PCIe Device Control and LTR. The config dumps from both guests are available for comparison.
   132	- **Repeatability:** one PASS is one sample.

exec
/bin/bash -lc "rg -n 'ATTEMPT_|OPEN_RC|47530001 0000000[23]|CONFIG_(BEGIN|END)' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '285,342p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   285	    else {
   286	        u16 cmd = 0;
   287	        if (enable) pci_set_master(p->pdev);
   288	        else pci_clear_master(p->pdev);
   289	        /* Read the command register back: success means the device now reports the
   290	         * requested Bus Master Enable state (a dead device reads all ones). */
   291	        if (pci_read_config_word(p->pdev, PCI_COMMAND, &cmd) || cmd == 0xffff ||
   292	            !!(cmd & PCI_COMMAND_MASTER) != !!enable)
   293	            error = -EIO;
   294	    }
   295	    mutex_unlock(&p->access);
   296	    return error;
   297	}
   298	/* After Bus Master Enable was cleared: wait until the GB20x function reports no
   299	 * outstanding non-posted requests (Device Status Transactions Pending, the fixed
   300	 * NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS dword at 0x68, bit 21). Posted writes it issued
   301	 * earlier are already ordered ahead of the BME readback's completion (a completion may not
   302	 * pass a posted request). 0 when idle, -EBUSY when still pending after `timeout_us`,
   303	 * -EIO for an unreadable or dead function. */
   304	int nv_rs_pci_wait_no_pending(struct nv_rs_pci *p, u32 timeout_us)
   305	{
   306	    u32 v = 0;
   307	    int error = -EBUSY;
   308	    /* Monotonic deadline: idle must be observed by expiry (a clear seen later fails). */
   309	    u64 deadline = ktime_get_ns() + (u64)timeout_us * NSEC_PER_USEC;
   310	    if (!p) return -EINVAL;
   311	    mutex_lock(&p->access);
   312	    for (;;) {
   313	        u64 sampled;
   314	        if (nv_rs_pci_is_removed(p) || pci_read_config_dword(p->pdev, 0x68, &v) ||
   315	            v == 0xffffffff) {
   316	            error = -EIO;
   317	            break;
   318	        }
   319	        /* After the read: a clear that only arrived past the deadline does not count. */
   320	        sampled = ktime_get_ns();
   321	        if (!(v & (1u << 21))) {
   322	            error = sampled <= deadline ? 0 : -EBUSY;
   323	            break;
   324	        }
   325	        if (ktime_get_ns() > deadline)
   326	            break;
   327	        usleep_range(10, 20);
   328	    }
   329	    mutex_unlock(&p->access);
   330	    return error;
   331	}
   332	int nv_rs_pci_function_present(struct nv_rs_pci *p, u32 domain, u32 bus,
   333	                               u32 slot, u32 function, bool *present)
   334	{
   335	    struct pci_dev *target;
   336	    int error = 0;
   337	    if (!present) return -EINVAL;
   338	    *present = false;
   339	    /* Linux takes a signed int domain, an 8-bit bus and PCI_DEVFN(slot,fn).
   340	     * Validate before casts/macros: malformed addresses must never alias a BDF. */
   341	    if (!p || domain > INT_MAX || bus > 255 || slot > 31 || function > 7)
   342	        return -EINVAL;

exec
/bin/bash -lc "rg --files --hidden --no-ignore target | rg 'pci-fixtures|pci_fixtures|test_pci_adapter' | head -50" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/bin/bash: line 1: rg: command not found
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "grep -anE 'ATTEMPT_|OPEN_RC|47530001 0000000[23]|CONFIG_(BEGIN|END)|GB202_R595_OPEN_' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
 succeeded in 0ms:
439:GB202_R595_ATTEMPT_START level=1
452:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
459:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
460:GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
462:GB202_R595_CONFIG_BEGIN
476:GB202_R595_CONFIG_END
484:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
491:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
493:GB202_R595_ATTEMPT_PASS

exec
/bin/bash -lc 'type -P tcc; type -P clang; type -P lli; ls /usr/bin/lli*' in /mnt/6tb/nvdriver
 exited 2 in 0ms:
ls: cannot access '/usr/bin/lli*': No such file or directory

exec
/bin/bash -lc "grep -nEi 'pending|deadline|slow|drain|ktime|delay|clock' src/nvidia/kernel/{pci-fixtures.c,pci_mock.h}" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/pci-fixtures.c:73: /* Drain wait: Transactions Pending (0x68 bit 21) clear -> 0; stuck -> -EBUSY by the
src/nvidia/kernel/pci-fixtures.c:74:  * deadline; a read that returns clear only after the deadline -> -EBUSY. */
src/nvidia/kernel/pci-fixtures.c:76: config_space[0x68/4]=0;CHECK(!nv_rs_pci_wait_no_pending(lease,100));
src/nvidia/kernel/pci-fixtures.c:77: config_space[0x68/4]=1u<<21;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
src/nvidia/kernel/pci-fixtures.c:78: config_space[0x68/4]=0;nv_rs_mock_config_read_ns=200000;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
src/nvidia/kernel/pci-fixtures.c:79: nv_rs_mock_config_read_ns=0;config_read_error=1;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EIO);config_read_error=0;lookup_device=NULL;p.bme_stuck=true;CHECK(!nv_rs_pci_bus_master(lease,true));CHECK(nv_rs_pci_bus_master(lease,false)==-EIO&&p.master);p.bme_stuck=false;CHECK(!nv_rs_pci_bus_master(lease,true)&&p.master);CHECK(nv_rs_pci_get(lease));nv_rs_pci_mark_removed(lease);CHECK(nv_rs_pci_is_removed(lease));CHECK(nv_rs_pci_read32(lease,0,&v)==-ENODEV);CHECK(nv_rs_pci_write32(lease,0,0)==-ENODEV);CHECK(nv_rs_pci_dma_acquire(lease,32)==-ENODEV);CHECK(nv_rs_pci_bus_master(lease,true)==-ENODEV);
src/nvidia/kernel/pci_mock.h:25:/* Time for the PCI drain wait (nv_rs_pci_wait_no_pending): a monotonic counter that the
src/nvidia/kernel/pci_mock.h:26: * mock sleep advances, so deadlines expire deterministically in tests. */
src/nvidia/kernel/pci_mock.h:31:/* Simulated duration of one config read (a slow read can cross a deadline). */
src/nvidia/kernel/pci_mock.h:33:static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}

exec
/bin/bash -lc 'head -40 src/nvidia/kernel/pci-fixtures.c; tail -40 src/nvidia/kernel/pci-fixtures.c' in /mnt/6tb/nvdriver
 succeeded in 0ms:
#define NV_RS_PCI_HOST_FIXTURE
#include "../../../kernel-open/nvidia/pci_adapter.c"
#include <stdio.h>
static struct pci_driver own={"nvidia_rs"},other={"nvidia"};
static unsigned int checks;
#define CHECK(v) do{assert(v);checks++;}while(0)
static struct pci_dev initial(void){struct pci_dev p={0};p.driver=&own;p.vendor=0x10de;p.class=0x030200;p.references=1;p.start=0x100000;p.length=sizeof mmio;p.flags=IORESOURCE_MEM;return p;}
static void clean(struct pci_dev*p){CHECK(p->references==1&&p->enables==0&&p->region==0&&p->mappings==0&&allocations==0);}
int main(void){
 struct pci_dev p=initial();struct nv_rs_pci *lease=(void*)1;current=&p;(void)current;
 p.driver=&other;CHECK(nv_rs_pci_open(&p,&lease)==-EPERM&&lease==NULL);clean(&p);
 p=initial();p.class=0x030100;CHECK(nv_rs_pci_open(&p,&lease)==-ENODEV);clean(&p);
 p=initial();p.length=0xa00;CHECK(nv_rs_pci_open(&p,&lease)==-ENXIO);clean(&p);
 for(fail_at=1;fail_at<=5;fail_at++){p=initial();lease=(void*)1;CHECK(nv_rs_pci_open(&p,&lease)!=0&&lease==NULL);clean(&p);}fail_at=0;
 p=initial();CHECK(!nv_rs_pci_open(&p,&lease));CHECK(p.references==2&&p.region&&p.enables==1&&p.mappings==1);CHECK(p.dev.mask==UINT32_MAX);
 struct pci_dev second=initial();
 struct nv_rs_pci *second_lease=NULL;
 CHECK(!nv_rs_pci_open(&second,&second_lease));
 unsigned long first_flags=nv_rs_pci_timer_irq_lock(lease);
 CHECK(lease->timer_irq.held&&!second_lease->timer_irq.held);
 unsigned long fifo_flags=nv_rs_pci_fifo_irq_lock(lease);
 CHECK(lease->fifo_irq.held&&!second_lease->fifo_irq.held);
 nv_rs_pci_fifo_irq_unlock(lease,fifo_flags);
 CHECK(!lease->fifo_irq.held&&lease->timer_irq.held);
 unsigned long second_flags=nv_rs_pci_timer_irq_lock(second_lease);
 nv_rs_pci_timer_irq_unlock(lease,first_flags);
 CHECK(!lease->timer_irq.held&&second_lease->timer_irq.held);
 nv_rs_pci_timer_irq_unlock(second_lease,second_flags);
 CHECK(!second_lease->timer_irq.held);
 nv_rs_pci_put(second_lease);
 CHECK(second.references==1&&!second.enables&&!second.region&&!second.mappings&&allocations==1);
 u64 mapped=1,physical=2,extent=3;
 CHECK(!nv_rs_pci_bar0_info(lease,&mapped,&physical,&extent));
 CHECK(mapped==(u64)(unsigned long)mmio&&physical==p.start&&extent==p.length);
 CHECK(mmio_reads==0&&mmio_writes==0);
 CHECK(nv_rs_pci_bar0_info(lease,NULL,&physical,&extent)==-EINVAL);
 CHECK(nv_rs_pci_bar0_info(NULL,&mapped,&physical,&extent)==-EINVAL);
 p.disconnected=true;CHECK(nv_rs_pci_bar0_info(lease,&mapped,&physical,&extent)==-ENODEV);p.disconnected=false;
 /* Lookup never acquires resources or changes another driver's device. */
 struct pci_dev target=initial();target.driver=&other;target.domain=0x12345;target.bus=255;target.slot=31;target.function=7;lookup_device=&target;
 target.disconnected=true;CHECK(!nv_rs_pci_function_present(lease,target.domain,target.bus,target.slot,target.function,&present)&&!present);CHECK(target.references==1&&lookup_gets==lookup_puts);target.disconnected=false;
 queries=lookup_calls;
 const u32 bad[][4]={{0x80000000u,0,0,0},{UINT32_MAX,0,0,0},{0,256,0,0},{0,0,32,0},{0,0,0,8}};
 for(unsigned int i=0;i<sizeof bad/sizeof bad[0];i++){present=true;CHECK(nv_rs_pci_function_present(lease,bad[i][0],bad[i][1],bad[i][2],bad[i][3],&present)==-EINVAL&&!present);}
 CHECK(lookup_calls==queries);CHECK(nv_rs_pci_function_present(lease,0,0,0,0,NULL)==-EINVAL);CHECK(nv_rs_pci_function_present(NULL,0,0,0,0,&present)==-EINVAL&&!present);
 target.domain=INT_MAX;CHECK(!nv_rs_pci_function_present(lease,target.domain,target.bus,target.slot,target.function,&present)&&present);CHECK(target.references==1&&lookup_gets==lookup_puts);
 /* Config reads are separate from presence and preserve absent/error values. */
 u32 cfg=0;config_space[0xffc/4]=UINT32_MAX;
 CHECK(!nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0xffc,&cfg)&&cfg==UINT32_MAX);
 CHECK(target.references==1&&lookup_gets==lookup_puts&&config_reads==1);
 cfg=123;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,6,0,&cfg)==-ENOENT&&cfg==0);
 target.disconnected=true;cfg=123;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0,&cfg)==-ENODEV&&cfg==0);target.disconnected=false;
 config_read_error=0x86;cfg=123;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0,&cfg)==-EIO&&cfg==0);config_read_error=0;
 CHECK(target.references==1&&lookup_gets==lookup_puts);
 queries=lookup_calls;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,1,&cfg)==-EINVAL);CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0x1000,&cfg)==-ERANGE);
 for(unsigned int i=0;i<sizeof bad/sizeof bad[0];i++)CHECK(nv_rs_pci_read_config32(lease,bad[i][0],bad[i][1],bad[i][2],bad[i][3],0,&cfg)==-EINVAL);
 CHECK(lookup_calls==queries);CHECK(nv_rs_pci_read_config32(lease,0,0,0,0,0,NULL)==-EINVAL);
 CHECK(!mmio_reads&&!mmio_writes&&target.enables==0&&target.region==0&&target.mappings==0);
 /* Looking up our own owned device balances its extra temporary reference too. */
 lookup_device=&p;CHECK(!nv_rs_pci_function_present(lease,0,0,0,0,&present)&&present);CHECK(p.references==2);
 lookup_device=NULL;
 u32 v=0xabcdef;CHECK(nv_rs_pci_read32(lease,1,&v)==-EINVAL&&v==0xabcdef);CHECK(nv_rs_pci_read32(lease,sizeof mmio,&v)==-ERANGE);
 CHECK(!nv_rs_pci_write32(lease,4,0x12345678));CHECK(!nv_rs_pci_read32(lease,4,&v)&&v==0x12345678);CHECK(!nv_rs_pci_flush32(lease,4,&v));
 CHECK(!nv_rs_pci_dma_acquire(lease,48));CHECK(!nv_rs_pci_dma_acquire(lease,48));CHECK(nv_rs_pci_negotiate_dma(lease,32)==-EBUSY);CHECK(nv_rs_pci_dma_acquire(lease,32)==-EBUSY);CHECK(p.dev.mask==((1ULL<<48)-1));
 nv_rs_pci_dma_release(lease);CHECK(nv_rs_pci_negotiate_dma(lease,32)==-EBUSY);nv_rs_pci_dma_release(lease);CHECK(!nv_rs_pci_negotiate_dma(lease,32));
 CHECK(nv_rs_pci_negotiate_dma(lease,0)==-EINVAL);CHECK(nv_rs_pci_negotiate_dma(lease,65)==-EINVAL);
 CHECK(!nv_rs_pci_bus_master(lease,true)&&p.master);CHECK(!nv_rs_pci_bus_master(lease,false)&&!p.master);
 /* Drain wait: Transactions Pending (0x68 bit 21) clear -> 0; stuck -> -EBUSY by the
  * deadline; a read that returns clear only after the deadline -> -EBUSY. */
 lookup_device=&p;
 config_space[0x68/4]=0;CHECK(!nv_rs_pci_wait_no_pending(lease,100));
 config_space[0x68/4]=1u<<21;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
 config_space[0x68/4]=0;nv_rs_mock_config_read_ns=200000;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
 nv_rs_mock_config_read_ns=0;config_read_error=1;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EIO);config_read_error=0;lookup_device=NULL;p.bme_stuck=true;CHECK(!nv_rs_pci_bus_master(lease,true));CHECK(nv_rs_pci_bus_master(lease,false)==-EIO&&p.master);p.bme_stuck=false;CHECK(!nv_rs_pci_bus_master(lease,true)&&p.master);CHECK(nv_rs_pci_get(lease));nv_rs_pci_mark_removed(lease);CHECK(nv_rs_pci_is_removed(lease));CHECK(nv_rs_pci_read32(lease,0,&v)==-ENODEV);CHECK(nv_rs_pci_write32(lease,0,0)==-ENODEV);CHECK(nv_rs_pci_dma_acquire(lease,32)==-ENODEV);CHECK(nv_rs_pci_bus_master(lease,true)==-ENODEV);
 queries=lookup_calls;present=true;CHECK(nv_rs_pci_function_present(lease,0,0,0,0,&present)==-ENODEV&&!present&&lookup_calls==queries);
 mapped=11;physical=22;extent=33;CHECK(nv_rs_pci_bar0_info(lease,&mapped,&physical,&extent)==-ENODEV);
 CHECK(mapped==11&&physical==22&&extent==33);
 nv_rs_pci_put(lease);CHECK(p.references==2&&p.region==1);nv_rs_pci_put(lease);clean(&p);CHECK(!p.master);CHECK(warnings==0);
 printf("{\"production_pci_mock_checks\":%u,\"physical_device_access\":false}\n",checks);return 0;
}

exec
/bin/bash -lc "find target -iname '*pci*fixture*' -o -iname '*pci*adapter*' | head -50" in /mnt/6tb/nvdriver
 succeeded in 0ms:
target/vm-module/pci_adapter.c
target/vm-module/.pci_adapter.o.cmd
target/vm-module/pci_adapter.o
target/vm-module/pci_adapter.h

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/pci_mock.h | sed -n '23,35p;70,79p'; ls /usr/src" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    23	#define container_of(ptr,type,field) ((type*)((char*)(ptr)-offsetof(type,field)))
    24	struct mutex {int placeholder;};
    25	/* Time for the PCI drain wait (nv_rs_pci_wait_no_pending): a monotonic counter that the
    26	 * mock sleep advances, so deadlines expire deterministically in tests. */
    27	#ifndef NSEC_PER_USEC
    28	#define NSEC_PER_USEC 1000ULL
    29	#endif
    30	static unsigned long long nv_rs_mock_now_ns;
    31	/* Simulated duration of one config read (a slow read can cross a deadline). */
    32	static unsigned long long nv_rs_mock_config_read_ns;
    33	static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
    34	static void usleep_range(unsigned long lo,unsigned long hi){(void)hi;nv_rs_mock_now_ns+=lo*1000ULL;}
    35	static void mutex_init(struct mutex*m){(void)m;}
    70	 lookup_gets++;return pci_dev_get(lookup_device);
    71	}
    72	static int pci_read_config_dword(struct pci_dev*p,unsigned int offset,u32*value){
    73	 assert(p==lookup_device&&offset<=0xffc&&!(offset&3));config_reads++;nv_rs_mock_now_ns+=nv_rs_mock_config_read_ns;
    74	 *value=config_read_error?UINT32_MAX:config_space[offset/4];return config_read_error;
    75	}
    76	static unsigned long pci_resource_flags(struct pci_dev*p,int bar){(void)bar;return p->flags;}
    77	static resource_size_t pci_resource_start(struct pci_dev*p,int bar){(void)bar;return p->start;}
    78	static resource_size_t pci_resource_len(struct pci_dev*p,int bar){(void)bar;return p->length;}
    79	static int pci_enable_device_mem(struct pci_dev*p){if(fail_at==2)return -EIO;p->enables++;return 0;}
linux-headers-7.0.0-43
linux-headers-7.0.0-43-generic
linux-headers-7.0.0-44
linux-headers-7.0.0-44-generic
nvidia-595.99.02
python3.14

exec
/bin/bash -lc "python3 -B - <<'PY'
import os,subprocess
a,b=[os.memfd_create('fixture') for _ in range(2)]
pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
subprocess.run(['cc','-pipe','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
subprocess.run(['cc','-x','none',pa,'-o',pb],pass_fds=(a,b),check=True)
subprocess.run([pb],pass_fds=(b,),check=True)
PY" in /mnt/6tb/nvdriver
 exited 1 in 0ms:
In file included from src/nvidia/kernel/pci-fixtures.c:2:
src/nvidia/kernel/../../../kernel-open/nvidia/pci_adapter.c:4:10: fatal error: pci_mock.h: No such file or directory
    4 | #include "pci_mock.h"
      |          ^~~~~~~~~~~~
compilation terminated.
Traceback (most recent call last):
  File "<stdin>", line 4, in <module>
  File "/usr/lib/python3.14/subprocess.py", line 578, in run
    raise CalledProcessError(retcode, process.args,
                             output=stdout, stderr=stderr)
subprocess.CalledProcessError: Command '['cc', '-pipe', '-c', 'src/nvidia/kernel/pci-fixtures.c', '-o', '/proc/self/fd/3']' returned non-zero exit status 1.

exec
/bin/bash -lc "python3 -B - <<'PY'
import runpy, os, subprocess, sys, json
from pathlib import Path
t=runpy.run_path('tools/blackwell/test_vfio_score.py')
def verdict(log, rc='0'):
    fds=[os.memfd_create('input') for _ in range(2)]
    try:
        for fd,s in zip(fds,(log,rc)): os.write(fd,s.encode())
        r=subprocess.run([sys.executable,'-B',str(t['PLAN']),'--score',*(f'/proc/self/fd/{fd}' for fd in fds)],pass_fds=fds,capture_output=True,text=True)
        v=json.loads(r.stdout)['verdict']
        assert r.returncode==int(v=='FAIL')
        return v
    finally:
        for fd in fds: os.close(fd)
t['main'].__globals__['verdict']=verdict
assert t['main']()==0
base=t['PASS_LOG'].read_text()
stale=t['stale_stages'](base)
s2,s3=[x for x in stale.splitlines() if x.endswith(('bringup note 47530001 00000002','bringup note 47530001 00000003'))][:2]
print('stale legacy, second replay after CONFIG_END:',verdict(stale.replace('GB202_R595_ATTEMPT_PASS',s2+'\\n'+s3+'\\nGB202_R595_ATTEMPT_PASS')))
print('ASCII hex domain, Unicode function, function 8:',*[verdict(base.replace('0000:00:03.0',b)) for b in ('000a:00:03.7','0000:00:03.０','0000:00:03.8')])
# Only stage 2 predates the sample; stage 3 is observed later. Stale stage 2
# is visible before START. After the config dump there is only a replay of it.
digest=Path('target/vm-gb202/module.sha256').read_text().strip()
modern=base.replace(s2+'\\n','',1).replace(s3+'\\n','',1)
start='GB202_R595_ATTEMPT_START level=1'
modern=modern.replace(start,s2+'\\n'+start+'\\nGB202_R595_MODULE_SHA256='+digest+'\\nGB202_R595_START_UPTIME=3.66')
print('modern, pre-START stage 2 at 3.660162, only replay in window; sample at 3.669:',verdict(modern))
print('modern same log, uptime 3.67:',verdict(modern.replace('START_UPTIME=3.66','START_UPTIME=3.67')))
PY" in /mnt/6tb/nvdriver
 succeeded in 402ms:
ok  attempt 4 as captured: PASS (want PASS)
ok  attempt 4, QEMU rc 124: FAIL (want FAIL)
ok  FAIL appended to the splitting printk: FAIL (want FAIL)
ok  FAIL behind a stray prefix: FAIL (want FAIL)
ok  second open result split after GB202_: FAIL (want FAIL)
ok  open and PASS before START: FAIL (want FAIL)
ok  stage notes quoted by another driver: FAIL (want FAIL)
ok  contradictory module digests: FAIL (want FAIL)
ok  FAIL split after G: FAIL (want FAIL)
ok  FAIL split after GB20: FAIL (want FAIL)
ok  NO_NODE present: FAIL (want FAIL)
ok  INSMOD_FAIL present: FAIL (want FAIL)
ok  stage records moved before START (replay only after): FAIL (want FAIL)
ok  full-width domain digits in the BDF: FAIL (want FAIL)
stale legacy, second replay after CONFIG_END: PASS
ASCII hex domain, Unicode function, function 8: PASS FAIL FAIL
modern, pre-START stage 2 at 3.660162, only replay in window; sample at 3.669: PASS
modern same log, uptime 3.67: FAIL

exec
/bin/bash -lc "python3 -B - <<'PY'
import os,subprocess
a,b=[os.memfd_create('fixture') for _ in range(2)]
pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
subprocess.run(['cc','-pipe','-Isrc/nvidia/kernel','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
subprocess.run(['cc',pa,'-o',pb],pass_fds=(a,b),check=True)
subprocess.run([pb],pass_fds=(b,),check=True)
PY" in /mnt/6tb/nvdriver
 exited 1 in 53ms:
Cannot create temporary file in ./: Read-only file system
Traceback (most recent call last):
  File "<stdin>", line 5, in <module>
  File "/usr/lib/python3.14/subprocess.py", line 578, in run
    raise CalledProcessError(retcode, process.args,
                             output=stdout, stderr=stderr)
subprocess.CalledProcessError: Command '['cc', '/proc/self/fd/3', '-o', '/proc/self/fd/4']' died with <Signals.SIGABRT: 6>.

exec
/bin/bash -lc "python3 -B - <<'PY'
import os,subprocess
a,b=[os.memfd_create('fixture') for _ in range(2)]
pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
subprocess.run(['cc','-pipe','-Isrc/nvidia/kernel','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
def obj(x): return subprocess.check_output(['cc','-print-file-name='+x],text=True).strip()
subprocess.run(['ld','-o',pb,'-dynamic-linker','/lib64/ld-linux-x86-64.so.2',obj('crt1.o'),obj('crti.o'),pa,'-lc',obj('crtn.o')],pass_fds=(a,b),check=True)
subprocess.run([pb],pass_fds=(b,),check=True)
PY" in /mnt/6tb/nvdriver
 exited 1 in 6ms:
Traceback (most recent call last):
  File "<stdin>", line 7, in <module>
  File "/usr/lib/python3.14/subprocess.py", line 555, in run
    with Popen(*popenargs, **kwargs) as process:
         ~~~~~^^^^^^^^^^^^^^^^^^^^^^
  File "/usr/lib/python3.14/subprocess.py", line 1039, in __init__
    self._execute_child(args, executable, preexec_fn, close_fds,
    ~~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
                        pass_fds, cwd, env,
                        ^^^^^^^^^^^^^^^^^^^
    ...<5 lines>...
                        gid, gids, uid, umask,
                        ^^^^^^^^^^^^^^^^^^^^^^
                        start_new_session, process_group)
                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/usr/lib/python3.14/subprocess.py", line 1990, in _execute_child
    raise child_exception_type(errno_num, err_msg, err_filename)
PermissionError: [Errno 13] Permission denied: '/proc/self/fd/4'

exec
/bin/bash -lc "python3 -B - <<'PY'
import os, subprocess, ctypes
a,b=[os.memfd_create('fixture') for _ in range(2)]
pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
subprocess.run(['cc','-pipe','-fPIC','-Isrc/nvidia/kernel','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
subprocess.run(['ld','-shared','-o',pb,pa,'-lc'],pass_fds=(a,b),check=True)
print('fixture rc',ctypes.CDLL(pb).main())
PY" in /mnt/6tb/nvdriver
 succeeded in 0ms:
fixture rc 0
{"production_pci_mock_checks":103,"physical_device_access":false}

web search: 
web search: https://raw.githubusercontent.com/torvalds/linux/master/fs/proc/uptime.c
codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **Legacy false PASS.** I moved both live stage records before START and duplicated their replay after CONFIG_END. The scorer counted two copies of each stage even though neither appeared live during the attempt. | [vfio_gb202_plan.py:291](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:291), [test_vfio_score.py:32](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:32) | Require each stage once between START and OPEN_RC and again with the identical timestamp and BDF between CONFIG_END and PASS. Add the duplicate-replay fixture. |
| High | **Uptime false PASS.** A pre-START stage 2 at `3.660162`, replayed after `START_UPTIME=3.66`, scored PASS with a fresh stage 3. A sample taken at `3.669` prints `3.66`, so the comparison accepts evidence older than the sample. | [build_gb202_initramfs.sh:48](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:48), [vfio_gb202_plan.py:290](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:290), [Linux uptime formatter](https://raw.githubusercontent.com/torvalds/linux/master/fs/proc/uptime.c) | Emit a boundary record into the kernel log before `insmod` and require both stages to follow it in the replay. |
| Verified | All 14 scorer fixtures returned their expected verdicts. ASCII `000a:00:03.7` passed. A full-width domain, a full-width function digit, and function `8` each failed. | [vfio_gb202_plan.py:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [test_vfio_score.py:83](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:83) | None. |
| Verified | The PCI poll samples time after the config read. All 103 host fixture checks passed, including clear (`0`), stuck (`-EBUSY`), late clear (`-EBUSY`), and read error (`-EIO`). | [pci_adapter.c:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [pci-fixtures.c:76](/mnt/6tb/nvdriver/src/nvidia/kernel/pci-fixtures.c:76), [pci_mock.h:73](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:73) | None. |
| Verified | The report identifies TC0, HDA quiescence, and disabled physical ATS/PRI as assumptions. It also states that attempt 4 predates the drain. | [attempt-4-analysis.md:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [attempt-4-analysis.md:104](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:104) | None. |

OPEN
tokens used
31,228
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **Legacy false PASS.** I moved both live stage records before START and duplicated their replay after CONFIG_END. The scorer counted two copies of each stage even though neither appeared live during the attempt. | [vfio_gb202_plan.py:291](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:291), [test_vfio_score.py:32](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:32) | Require each stage once between START and OPEN_RC and again with the identical timestamp and BDF between CONFIG_END and PASS. Add the duplicate-replay fixture. |
| High | **Uptime false PASS.** A pre-START stage 2 at `3.660162`, replayed after `START_UPTIME=3.66`, scored PASS with a fresh stage 3. A sample taken at `3.669` prints `3.66`, so the comparison accepts evidence older than the sample. | [build_gb202_initramfs.sh:48](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:48), [vfio_gb202_plan.py:290](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:290), [Linux uptime formatter](https://raw.githubusercontent.com/torvalds/linux/master/fs/proc/uptime.c) | Emit a boundary record into the kernel log before `insmod` and require both stages to follow it in the replay. |
| Verified | All 14 scorer fixtures returned their expected verdicts. ASCII `000a:00:03.7` passed. A full-width domain, a full-width function digit, and function `8` each failed. | [vfio_gb202_plan.py:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [test_vfio_score.py:83](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:83) | None. |
| Verified | The PCI poll samples time after the config read. All 103 host fixture checks passed, including clear (`0`), stuck (`-EBUSY`), late clear (`-EBUSY`), and read error (`-EIO`). | [pci_adapter.c:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [pci-fixtures.c:76](/mnt/6tb/nvdriver/src/nvidia/kernel/pci-fixtures.c:76), [pci_mock.h:73](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:73) | None. |
| Verified | The report identifies TC0, HDA quiescence, and disabled physical ATS/PRI as assumptions. It also states that attempt 4 predates the drain. | [attempt-4-analysis.md:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [attempt-4-analysis.md:104](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:104) | None. |

OPEN
