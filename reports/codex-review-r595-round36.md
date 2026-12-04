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
session id: 01a23f7f-54f8-7a91-b38a-937a3d0e2859
--------
user
Adversarial review, round 36, narrow. Round 35 (reports/codex-review-r595-round35.md) was OPEN with two false PASS cases. Verify only the fixes in tools/blackwell/vfio_gb202_plan.py score(): newer archives (tools/blackwell/build_gb202_initramfs.sh) write 'nvrs-attempt-boundary' to /dev/kmsg before insmod and replay it with the notes; then only stage records after that record with a later timestamp count, and more than one boundary fails. Legacy logs (no boundary) require each stage record live between START and OPEN_RC and the identical record again in the replay after the last CONFIG_END before PASS. tools/blackwell/test_vfio_score.py has 17 fixtures including your two round-35 cases and boundary-mode cases. Try again to construct a FAIL log that scores PASS, in both modes. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
codex
I’ll read the round‑35 findings and the scoring and logging code, then run the fixtures and test both modes with in-memory logs.
exec
/bin/bash -lc "rg -n 'boundary|CONFIG_END|OPEN_RC|START|PASS|dmesg|stage|insmod' tools/blackwell/build_gb202_initramfs.sh" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "rg -n 'def score|BOUNDARY|boundary|CONFIG_END|OPEN_RC|START|PASS|stage' tools/blackwell/vfio_gb202_plan.py" in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba reports/codex-review-r595-round35.md' in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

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
    11	session id: 01a23f7c-e341-7930-ba3d-7729a3163b90
    12	--------
    13	user
    14	Adversarial review, round 35, narrow. Round 34 (reports/codex-review-r595-round34.md) was OPEN. Verify only: (1) tools/blackwell/vfio_gb202_plan.py: freshness (guest prints GB202_R595_START_UPTIME after START, built by tools/blackwell/build_gb202_initramfs.sh; stage records must be newer; legacy logs without it need both the live copy and the replay of a stage record after START); ASCII-only NOTE_RE/MARKER_RE with domain [0-9a-f]{4} and function [0-7]. tools/blackwell/test_vfio_score.py has 14 fixtures including your stale-stage and full-width-BDF cases. Try again to construct a FAIL that scores PASS. (2) kernel-open/nvidia/pci_adapter.c samples time after the config read; src/nvidia/kernel/pci-fixtures.c now tests clear (0), stuck (-EBUSY), a slow read crossing the deadline (-EBUSY) and a read error (-EIO) via src/nvidia/kernel/pci_mock.h. (3) reports/blackwell-gb202-r595-attempt-4-analysis.md now separates what the drain establishes from what it assumes (TC0, HDA quiescence, physical ATS/PRI). Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
    15	codex
    16	I’ll check the three round-34 items, run the fixtures where the read-only workspace permits, and test the scorer with in-memory log variants.
    17	exec
    18	/bin/bash -lc 'nl -ba tools/blackwell/vfio_gb202_plan.py' in /mnt/6tb/nvdriver
    19	exec
    20	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
    21	 succeeded in 0ms:
    22	     1	#!/usr/bin/env python3
    23	     2	"""Read-only preflight and launch plan for the first R595 GSP boot of the RTX PRO 6000
    24	     3	Blackwell (GB202, 10de:2bb1) inside a disposable VFIO guest.
    25	     4	
    26	     5	This tool never binds, unbinds, loads modules or starts QEMU. It checks what can be
    27	     6	checked without touching the GPU and prints the exact steps for the operator session,
    28	     7	which needs the user's and Muse's explicit go (the GPU drives the desktop).
    29	     8	
    30	     9	Acceptance for the first attempt (Codex round 6): one bounded first-open at a bring-up
    31	    10	level < 9 with `runtime_engines=0`; success = bring-up note `47530001 00000003`
    32	    11	(INIT_DONE, unload RPC answered, valid HALTED). Any other outcome is a failed attempt and
    33	    12	the guest is disposed of; the GPU is not returned to the desktop driver before a
    34	    13	verified function-level reset.
    35	    14	"""
    36	    15	from __future__ import annotations
    37	    16	
    38	    17	import argparse
    39	    18	import hashlib
    40	    19	import json
    41	    20	import os
    42	    21	import re
    43	    22	import subprocess
    44	    23	from pathlib import Path
    45	    24	
    46	    25	ROOT = Path(__file__).resolve().parents[2]
    47	    26	GPU = "0000:01:00.0"
    48	    27	FW = Path("/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
    49	    28	# The whole IOMMU group as recorded on this workstation: GPU + its HDA function.
    50	    29	EXPECTED_GROUP = {"0000:01:00.0": "0x10de:0x2bb1", "0000:01:00.1": "0x10de:0x22e8"}
    51	    30	ARCHIVE = ROOT / "target/vm-gb202/initramfs.cpio.gz"
    52	    31	
    53	    32	
    54	    33	def sha256(p: Path) -> str | None:
    55	    34	    try:
    56	    35	        h = hashlib.sha256()
    57	    36	        with p.open("rb") as f:
    58	    37	            for chunk in iter(lambda: f.read(1 << 20), b""):
    59	    38	                h.update(chunk)
    60	    39	        return h.hexdigest()
    61	    40	    except OSError:
    62	    41	        return None
    63	    42	
    64	    43	
    65	    44	def rd(p: Path) -> str | None:
    66	    45	    try:
    67	    46	        return p.read_text().strip()
    68	    47	    except OSError:
    69	    48	        return None
    70	    49	
    71	    50	
    72	    51	def preflight(gpu: str) -> dict:
    73	    52	    dev = Path("/sys/bus/pci/devices") / gpu
    74	    53	    checks: dict[str, object] = {}
    75	    54	    problems: list[str] = []
    76	    55	    grp = dev / "iommu_group/devices"
    77	    56	    members = sorted(p.name for p in grp.iterdir()) if grp.exists() else []
    78	    57	    checks["iommu_group"] = members
    79	    58	    funcs = {}
    80	    59	    for m in members:
    81	    60	        d = Path("/sys/bus/pci/devices") / m
    82	    61	        drv = d / "driver"
    83	    62	        funcs[m] = {
    84	    63	            "id": f"{rd(d / 'vendor')}:{rd(d / 'device')}",
    85	    64	            "class": rd(d / "class"),
    86	    65	            "driver": drv.resolve().name if drv.exists() else None,
    87	    66	        }
    88	    67	    checks["functions"] = funcs
    89	    68	    if {m: f["id"] for m, f in funcs.items()} != EXPECTED_GROUP:
    90	    69	        problems.append(f"IOMMU group is not exactly {EXPECTED_GROUP}: {members}")
    91	    70	    # BAR sizes: the guest's 64-bit PCI hole must hold BAR1 (and BAR3).
    92	    71	    bars = []
    93	    72	    res = rd(dev / "resource") or ""
    94	    73	    for i, line in enumerate(res.splitlines()[:6]):
    95	    74	        start, end, flags = (int(x, 16) for x in line.split())
    96	    75	        if start:
    97	    76	            bars.append({"bar": i, "start": hex(start), "size": end - start + 1, "flags": hex(flags)})
    98	    77	    checks["bars"] = bars
    99	    78	    # BAR0: 32-bit non-prefetchable registers (>= 16 MiB); a distinct 64-bit prefetchable
   100	    79	    # FB BAR of >= 1 GiB (IORESOURCE_MEM 0x200, _PREFETCH 0x2000, _MEM_64 0x100000).
   101	    80	    by = {b["bar"]: b for b in bars}
   102	    81	    b0, b1 = by.get(0), by.get(1)
   103	    82	    # IORESOURCE_DISABLED 0x10000000, IORESOURCE_UNSET 0x20000000: not usable.
   104	    83	    bad = 0x30000000
   105	    84	    if (not b0 or b0["size"] < 16 << 20 or int(b0["flags"], 16) & 0x2000
   106	    85	            or not int(b0["flags"], 16) & 0x200 or int(b0["flags"], 16) & bad):  # IORESOURCE_MEM
   107	    86	        problems.append("BAR0 is not a >=16 MiB non-prefetchable memory BAR")
   108	    87	    if b1 and int(b1["flags"], 16) & bad:
   109	    88	        problems.append("BAR1 is disabled or unassigned")
   110	    89	    if not b1 or b1["size"] < 1 << 30 or (int(b1["flags"], 16) & 0x102200) != 0x102200:
   111	    90	        problems.append("BAR1 is not a >=1 GiB 64-bit prefetchable FB BAR")
   112	    91	    sub = f"{rd(dev / 'subsystem_vendor')}:{rd(dev / 'subsystem_device')}"
   113	    92	    checks["subsystem"] = sub
   114	    93	    if sub != "0x10de:0x204b":
   115	    94	        problems.append(f"subsystem {sub} is not the recorded 10de:204b")
   116	    95	    hole = 1 << 37  # 128 GiB
   117	    96	    need = sum(b["size"] for b in bars if int(b["flags"], 16) & 0x00100000)  # IORESOURCE_MEM_64
   118	    97	    while hole < 2 * need:
   119	    98	        hole <<= 1
   120	    99	    checks["pci_hole64_bytes"] = hole
   121	   100	    # Guest pieces.
   122	   101	    kver = os.uname().release
   123	   102	    vmlinuz = ROOT / "target/vm/vmlinuz"
   124	   103	    vm_ok = vmlinuz.is_file() and vmlinuz.stat().st_size > 0
   125	   104	    if vm_ok:
   126	   105	        out = subprocess.run(["file", "-b", str(vmlinuz)], capture_output=True, text=True).stdout
   127	   106	        vm_ok = f"version {kver} " in out
   128	   107	    checks["guest_kernel"] = {"path": str(vmlinuz), "ok": vm_ok}
   129	   108	    if not vm_ok:
   130	   109	        problems.append(f"target/vm/vmlinuz missing or not {kver}")
   131	   110	    # The guest archive (tools/blackwell/build_gb202_initramfs.sh) carries the module and
   132	   111	    # the firmware itself; no 9p mounts are used.
   133	   112	    built = rd(ROOT / "target/vm-gb202/module.sha256")
   134	   113	    checks["archive"] = {"path": str(ARCHIVE), "exists": ARCHIVE.is_file(),
   135	   114	                         "module_sha256": built, "level": rd(ROOT / "target/vm-gb202/level")}
   136	   115	    if not ARCHIVE.is_file() or not built:
   137	   116	        problems.append("GB202 guest archive missing (run tools/blackwell/build_gb202_initramfs.sh)")
   138	   117	    ko = ROOT / "kernel-open/nvidia_rs.ko"
   139	   118	    checks["module"] = {"path": str(ko), "sha256": sha256(ko)}
   140	   119	    if built and checks["module"]["sha256"] != built:
   141	   120	        problems.append("archive module differs from kernel-open/nvidia_rs.ko (rebuild the archive)")
   142	   121	    if ARCHIVE.is_file():
   143	   122	        # What the guest will really load: hash the members inside the compressed archive.
   144	   123	        def member_bytes(name: str) -> bytes | None:
   145	   124	            r = subprocess.run(["bash", "-o", "pipefail", "-c",
   146	   125	                                f"gzip -dc '{ARCHIVE}' | cpio -i --quiet --to-stdout '{name}'"],
   147	   126	                               capture_output=True)
   148	   127	            return r.stdout if r.returncode == 0 and r.stdout else None
   149	   128	
   150	   129	        def member(name: str) -> str | None:
   151	   130	            b = member_bytes(name)
   152	   131	            return hashlib.sha256(b).hexdigest() if b is not None else None
   153	   132	        if subprocess.run(["gzip", "-t", str(ARCHIVE)]).returncode != 0:
   154	   133	            problems.append("archive is truncated or corrupt")
   155	   134	        inner_ko = member("nvidia_rs.ko")
   156	   135	        inner_fw = member("lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
   157	   136	        checks["archive"].update(inner_module=inner_ko, inner_firmware=inner_fw)
   158	   137	        if inner_ko != built:
   159	   138	            problems.append("module inside the archive differs from its recorded digest")
   160	   139	        if inner_fw != rd(ROOT / "target/vm-gb202/firmware.sha256"):
   161	   140	            problems.append("firmware inside the archive differs from its recorded digest")
   162	   141	        if rd(ROOT / "target/vm-gb202/gate") != "1":
   163	   142	            problems.append("archived module is not a gate-enabled build")
   164	   143	        try:
   165	   144	            report = json.loads(rd(ROOT / "target/vm-gb202/audit-report.json") or "{}")
   166	   145	        except ValueError:
   167	   146	            report = {}
   168	   147	        checks["archive"]["audited_module"] = report.get("module_sha256")
   169	   148	        # The audit must have passed for the very module inside the archive.
   170	   149	        if report.get("passed") is not True or not inner_ko or report.get("module_sha256") != inner_ko:
   171	   150	            problems.append("no passing tools/check_kernel_module.py audit of the archived module")
   172	   151	        init = member_bytes("init") or b""
   173	   152	        # The level on the insmod line itself (1..8, not a prefix of a longer number).
   174	   153	        m = re.search(rb"^elif insmod /nvidia_rs\.ko [^\n]*\bbringup=([1-8])(?![0-9])", init, re.M)
   175	   154	        checks["archive"]["init_level"] = m.group(1).decode() if m else None
   176	   155	    # The binary decides, not the source: the module carries NV_RS_R595_GB20X_GATE=<0|1>.
   177	   156	    marker = subprocess.run(f"strings '{ko}' | grep -ao 'NV_RS_R595_GB20X_GATE=[01]' | head -1",
   178	   157	                            shell=True, capture_output=True, text=True).stdout.strip()
   179	   158	    checks["gate_in_module"] = marker or None
   180	   159	    if marker != "NV_RS_R595_GB20X_GATE=1":
   181	   160	        problems.append("kernel-open/nvidia_rs.ko is not a gate-enabled build")
   182	   161	    checks["firmware"] = {"path": str(FW), "sha256": sha256(FW)}
   183	   162	    if checks["firmware"]["sha256"] is None:
   184	   163	        problems.append(f"{FW} missing")
   185	   164	    checks["host_iommu_pt"] = "iommu=pt" in (rd(Path("/proc/cmdline")) or "")
   186	   165	    return {"checks": checks, "problems": problems}
   187	   166	
   188	   167	
   189	   168	def plan(gpu: str, pf: dict, level: int) -> list[str]:
   190	   169	    if pf["problems"]:
   191	   170	        # No executable handoff or launch steps while anything is unresolved.
   192	   171	        return ["# NOT READY: resolve the problems above, rebuild the archive, rerun."]
   193	   172	    hole = pf["checks"]["pci_hole64_bytes"] >> 30
   194	   173	    fns = pf["checks"]["iommu_group"]
   195	   174	    return [
   196	   175	        "# Offline, before any handoff (no GPU access):",
   197	   176	        "#   build with R595_GB20X_FSP_BOOT_ENABLED = true; python3 tools/check_kernel_module.py",
   198	   177	        f"#   sh tools/blackwell/build_gb202_initramfs.sh kernel-open/nvidia_rs.ko {level}",
   199	   178	        "#   rerun this preflight: it must print READY.",
   200	   179	        "# 0. Operator + Muse: stop the desktop session on this GPU and every GPU job;",
   201	   180	        "#    confirm nothing holds /dev/nvidia*; keep SSH access to the host.",
   202	   181	        "# 1. Hand the whole IOMMU group to vfio-pci (both functions):",
   203	   182	        *[f"echo {f} | sudo tee /sys/bus/pci/devices/{f}/driver/unbind; "
   204	   183	          f"echo vfio-pci | sudo tee /sys/bus/pci/devices/{f}/driver_override; "
   205	   184	          f"echo {f} | sudo tee /sys/bus/pci/drivers/vfio-pci/bind" for f in fns],
   206	   185	        "# 2. One disposable guest, bounded from the host; serial and exit status are kept:",
   207	   186	        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
   208	   187	        f"-global q35-pcihost.pci-hole64-size={hole}G "
   209	   188	        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
   210	   189	        + " -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz "
   211	   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
   212	   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
   213	   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
   214	   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
   215	   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
   216	   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
   217	   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
   218	   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
   219	   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
   220	   199	        "#    return it to the stock driver.",
   221	   200	    ]
   222	   201	
   223	   202	
   224	   203	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
   225	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
   226	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
   227	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
   228	   207	                       r"START_UPTIME=[0-9]+\.[0-9]+|"
   229	   208	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
   230	   209	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
   231	   210	
   232	   211	
   233	   212	def score(log: Path, rc_file: Path) -> int:
   234	   213	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
   235	   214	
   236	   215	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
   237	   216	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
   238	   217	    record on the shared console; START, open result and PASS appear once each, in that
   239	   218	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
   240	   219	    records on one BDF between START and PASS."""
   241	   220	    raw = log.read_text(errors="replace") if log.is_file() else ""
   242	   221	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
   243	   222	    problems = []
   244	   223	    out: list[str] = []
   245	   224	    i = 0
   246	   225	    while i < len(lines):
   247	   226	        l = lines[i]
   248	   227	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
   249	   228	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
   250	   229	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
   251	   230	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
   252	   231	            out.append(m.group(2))
   253	   232	            out.append(m.group(1) + lines[i + 1])
   254	   233	            i += 2
   255	   234	            continue
   256	   235	        out.append(l)
   257	   236	        i += 1
   258	   237	    for n, l in enumerate(out):
   259	   238	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
   260	   239	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
   261	   240	                and not MARKER_RE.fullmatch(l):
   262	   241	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
   263	   242	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
   264	   243	
   265	   244	    def where(prefix: str) -> list[int]:
   266	   245	        return [n for n, l in marks if l.startswith(prefix)]
   267	   246	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
   268	   247	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
   269	   248	    # Branches of /init that end the attempt without a pass.
   270	   249	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
   271	   250	        if where(term):
   272	   251	            problems.append(f"guest reported {term}")
   273	   252	    digests = where("GB202_R595_MODULE_SHA256=")
   274	   253	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
   275	   254	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
   276	   255	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
   277	   256	    elif not starts[0] < opens[0] < passes[0]:
   278	   257	        problems.append("START, open result and PASS are not in that order")
   279	   258	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
   280	   259	        problems.append(f"open result {out[opens[0]]!r}")
   281	   260	    digest_checked = False
   282	   261	    if digests:
   283	   262	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
   284	   263	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
   285	   264	            problems.append("module digest marker missing order or repeated")
   286	   265	        elif out[digests[0]].split("=", 1)[1] != want_ko:
   287	   266	            problems.append("guest loaded a module other than the archived one")
   288	   267	        else:
   289	   268	            digest_checked = True
   290	   269	    if len(starts) == 1 and len(passes) == 1 and starts[0] < passes[0]:
   291	   270	        notes = [NOTE_RE.fullmatch(l) for l in out[starts[0]:passes[0]]]
   292	   271	        notes = [m for m in notes if m]
   293	   272	
   294	   273	        def ts(m):
   295	   274	            return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
   296	   275	
   297	   276	        def bdf_ok(b):
   298	   277	            d, bus, devfn = b.split(":")
   299	   278	            dev, fn = devfn.split(".")
   300	   279	            return int(dev, 16) < 32 and int(fn) < 8
   301	   280	        # Freshness: with the guest's uptime at START (newer archives) every stage record
   302	   281	        # must be newer than it; legacy logs must carry both the live console copy and the
   303	   282	        # dmesg replay of a stage record after START.
   304	   283	        up = where("GB202_R595_START_UPTIME=")
   305	   284	        if len(up) > 1 or (up and not starts[0] < up[0] < (opens or [len(out)])[0]):
   306	   285	            problems.append("START_UPTIME marker repeated or out of order")
   307	   286	        t0 = float(out[up[0]].split("=", 1)[1]) if len(up) == 1 else None
   308	   287	
   309	   288	        def fresh(m):
   310	   289	            if t0 is not None:
   311	   290	                return ts(m) > t0
   312	   291	            return sum(1 for x in notes if x.group(0) == m.group(0)) >= 2
   313	   292	        notes_f = [m for m in notes if fresh(m)]
   314	   293	        s3 = [m for m in notes_f if (m.group(2), m.group(3)) == ("47530001", "00000003")]
   315	   294	        notes = notes_f
   316	   295	        ok3 = any(bdf_ok(m3.group(1)) and any(
   317	   296	            m2.group(1) == m3.group(1) and (m2.group(2), m2.group(3)) == ("47530001", "00000002")
   318	   297	            and ts(m2) < ts(m3) for m2 in notes) for m3 in s3)
   319	   298	        if not ok3:
   320	   299	            problems.append("no stage-2 then (later timestamp) stage-3 nvidia_rs note on one valid "
   321	   300	                            "BDF between START and PASS")
   322	   301	    rc = rd(rc_file)
   323	   302	    if rc != "0":
   324	   303	        problems.append(f"QEMU rc {rc}")
   325	   304	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
   326	   305	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
   327	   306	                      "module_digest_checked": digest_checked, "problems": problems,
   328	   307	                      "notes": notes_all}, indent=2))
   329	   308	    return 1 if problems else 0
   330	   309	
   331	   310	
   332	   311	def main() -> int:
   333	   312	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   334	   313	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   335	   314	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   336	   315	    ap.add_argument("--gpu", default=GPU)
   337	   316	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   338	   317	    ap.add_argument("--json", action="store_true")
   339	   318	    a = ap.parse_args()
   340	   319	    if not 1 <= a.level <= 8:
   341	   320	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   342	   321	    pf = preflight(a.gpu)
   343	   322	    # The archived /init decides the level the guest will use.
   344	   323	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   345	   324	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   346	   325	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   347	   326	    if a.json:
   348	   327	        print(json.dumps(out, indent=2))
   349	   328	    else:
   350	   329	        print(json.dumps(pf, indent=2))
   351	   330	        print("\n".join(out["plan"]))
   352	   331	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   353	   332	    return 0 if out["ready"] else 1
   354	   333	
   355	   334	
   356	   335	if __name__ == "__main__":
   357	   336	    raise SystemExit(main())
   358	
   359	 succeeded in 0ms:
   360	     1	#!/usr/bin/env python3
   361	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
   362	     3	
   363	     4	    python3 tools/blackwell/test_vfio_score.py
   364	     5	
   365	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
   366	     7	"""
   367	     8	from __future__ import annotations
   368	     9	
   369	    10	import json
   370	    11	import subprocess
   371	    12	import sys
   372	    13	import tempfile
   373	    14	from pathlib import Path
   374	    15	
   375	    16	ROOT = Path(__file__).resolve().parents[2]
   376	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
   377	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
   378	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   379	    20	
   380	    21	
   381	    22	def verdict(text: str, rc: str = "0") -> str:
   382	    23	    with tempfile.TemporaryDirectory() as d:
   383	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
   384	    25	        log.write_text(text)
   385	    26	        rcf.write_text(rc + "\n")
   386	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
   387	    28	                             capture_output=True, text=True).stdout
   388	    29	        return json.loads(out)["verdict"]
   389	    30	
   390	    31	
   391	    32	def stale_stages(base: str) -> str:
   392	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
   393	    34	    lines = base.split("\n")
   394	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
   395	    36	    moved = []
   396	    37	    for stage in ("00000002", "00000003"):
   397	    38	        for k in range(start + 1, len(lines)):
   398	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
   399	    40	                moved.append(lines.pop(k))
   400	    41	                break
   401	    42	    return "\n".join(lines[:start] + moved + lines[start:])
   402	    43	
   403	    44	
   404	    45	def main() -> int:
   405	    46	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
   406	    47	    assert base.count(SPLIT) == 1
   407	    48	    cases = {
   408	    49	        "attempt 4 as captured": (base, "PASS"),
   409	    50	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
   410	    51	        "FAIL appended to the splitting printk": (
   411	    52	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   412	    53	        "FAIL behind a stray prefix": (
   413	    54	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   414	    55	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
   415	    56	            "FAIL"),
   416	    57	        "second open result split after GB202_": (
   417	    58	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   418	    59	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   419	    60	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   420	    61	        "open and PASS before START": (
   421	    62	            base.replace("GB202_R595_ATTEMPT_START level=1",
   422	    63	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
   423	    64	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
   424	    65	        "stage notes quoted by another driver": (
   425	    66	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
   426	    67	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
   427	    68	            "FAIL"),
   428	    69	        "contradictory module digests": (
   429	    70	            base.replace("GB202_R595_ATTEMPT_START level=1",
   430	    71	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
   431	    72	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
   432	    73	        "FAIL split after G": (
   433	    74	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
   434	    75	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   435	    76	        "FAIL split after GB20": (
   436	    77	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
   437	    78	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
   438	    79	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   439	    80	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   440	    81	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   441	    82	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   442	    83	        "stage records moved before START (replay only after)": (
   443	    84	            stale_stages(base), "FAIL"),
   444	    85	        "full-width domain digits in the BDF": (
   445	    86	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
   446	    87	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
   447	    88	    }
   448	    89	    bad = 0
   449	    90	    for name, case in cases.items():
   450	    91	        text, want = case[0], case[1]
   451	    92	        got = verdict(text, case[2] if len(case) > 2 else "0")
   452	    93	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
   453	    94	        bad += got != want
   454	    95	    return 1 if bad else 0
   455	    96	
   456	    97	
   457	    98	if __name__ == "__main__":
   458	    99	    sys.exit(main())
   459	
   460	exec
   461	/bin/bash -lc 'nl -ba reports/codex-review-r595-round34.md' in /mnt/6tb/nvdriver
   462	exec
   463	/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh' in /mnt/6tb/nvdriver
   464	 succeeded in 0ms:
   465	     1	#!/bin/sh
   466	     2	# Builds the disposable-guest initramfs for ONE R595 GSP boot attempt on GB202
   467	     3	# (tools/blackwell/vfio_gb202_plan.py). Offline: touches no GPU, binds nothing.
   468	     4	#
   469	     5	#   build_gb202_initramfs.sh <gate-enabled nvidia_rs.ko> [bringup level 1..8]
   470	     6	#
   471	     7	# The guest loads the module for the single 10de:2bb1 function it sees, opens its node
   472	     8	# exactly once, prints every 4753xxxx bring-up note and one verdict line, and powers off:
   473	     9	#   GB202_R595_ATTEMPT_PASS   only for note 47530001 00000003 (INIT_DONE, unload, HALTED)
   474	    10	#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
   475	    11	set -eu
   476	    12	ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
   477	    13	KO=${1:?usage: $0 <gate-enabled nvidia_rs.ko> [level]}
   478	    14	LEVEL=${2:-1}
   479	    15	case "$LEVEL" in [1-8]) ;; *) echo "ERROR: level must be 1..8" >&2; exit 1 ;; esac
   480	    16	OUT="$ROOT/target/vm-gb202"
   481	    17	FS="$OUT/root"
   482	    18	FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
   483	    19	KREL=$(uname -r)
   484	    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
   485	    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
   486	    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
   487	    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
   488	    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
   489	    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
   490	    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
   491	    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
   492	    28	    exit 1
   493	    29	fi
   494	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
   495	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
   496	    32	cp /usr/bin/busybox "$FS/bin/busybox"
   497	    33	cp "$KO" "$FS/nvidia_rs.ko"
   498	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
   499	    35	cat > "$FS/init" <<INIT
   500	    36	#!/bin/busybox sh
   501	    37	/bin/busybox --install -s /bin
   502	    38	mount -t proc proc /proc
   503	    39	mount -t sysfs sysfs /sys
   504	    40	mount -t devtmpfs devtmpfs /dev
   505	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
   506	    42	# The bring-up notes still reach the log through the dmesg replay below.
   507	    43	dmesg -n 1
   508	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
   509	    45	# Run binding: the digest of the module this guest loads (checked by --score).
   510	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
   511	    47	# Freshness boundary for the scorer: kernel records of this attempt are newer than this.
   512	    48	echo GB202_R595_START_UPTIME=\$(cut -d' ' -f1 /proc/uptime)
   513	    49	verdict=FAIL
   514	    50	bdf=""
   515	    51	for d in /sys/bus/pci/devices/*; do
   516	    52	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
   517	    53	done
   518	    54	if [ -z "\$bdf" ]; then
   519	    55	    echo GB202_R595_NO_GPU
   520	    56	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
   521	    57	    node=/dev/nvidia-rs-\$bdf
   522	    58	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
   523	    59	    if [ -c \$node ]; then
   524	    60	        # The single first-open; its result is reported, never retried.
   525	    61	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
   526	    62	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
   527	    63	        echo GB202_R595_CONFIG_BEGIN
   528	    64	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
   529	    65	        else echo GB202_R595_CONFIG_READ_FAIL; fi
   530	    66	        echo GB202_R595_CONFIG_END
   531	    67	        dmesg | grep "bringup note 4753" || true
   532	    68	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
   533	    69	        # Literal match (-F): the BDF's dots are not wildcards.
   534	    70	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
   535	    71	            verdict=PASS
   536	    72	        fi
   537	    73	    else
   538	    74	        echo GB202_R595_NO_NODE
   539	    75	        dmesg | grep "bringup note 4753" || true
   540	    76	    fi
   541	    77	else
   542	    78	    echo GB202_R595_INSMOD_FAIL
   543	    79	fi
   544	    80	echo GB202_R595_ATTEMPT_\$verdict
   545	    81	sync
   546	    82	poweroff -f
   547	    83	INIT
   548	    84	chmod +x "$FS/init"
   549	    85	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
   550	    86	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
   551	    87	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
   552	    88	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
   553	    89	gzip -t "$OUT/initramfs.cpio.gz.tmp"
   554	    90	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
   555	    91	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
   556	    92	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
   557	    93	echo "${GATE:-0}" > "$OUT/gate"
   558	    94	echo "$LEVEL" > "$OUT/level"
   559	    95	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
   560	    96	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
   561	    97	# tracked copy in reports/ is restored afterwards (the gate owns that file).
   562	    98	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
   563	    99	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
   564	   100	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
   565	   101	    # there (committed or locally edited) and put it back afterwards.
   566	   102	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
   567	   103	    SAVED="$OUT/report.saved"
   568	   104	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
   569	   105	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
   570	   106	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
   571	   107	        cp "$REPORT" "$OUT/audit-report.json"
   572	   108	    fi
   573	   109	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
   574	   110	fi
   575	   111	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
   576	   112	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"
   577	
   578	 succeeded in 0ms:
   579	     1	Reading additional input from stdin...
   580	     2	OpenAI Codex v0.171.0-alpha.13.2
   581	     3	--------
   582	     4	workdir: /mnt/6tb/nvdriver
   583	     5	model: gpt-6.2-astra
   584	     6	provider: openai
   585	     7	approval: never
   586	     8	sandbox: read-only
   587	     9	reasoning effort: high
   588	    10	reasoning summaries: none
   589	    11	session id: 01a23f79-89c9-7f72-a39f-b8ef8ee4dd47
   590	    12	--------
   591	    13	user
   592	    14	Adversarial review, round 34, narrow. Round 33 (reports/codex-review-r595-round33.md) was OPEN. Verify only: (1) tools/blackwell/vfio_gb202_plan.py score(): repair requires a full GB202_R595_ prefix and a non-empty remainder; any line containing GB202, R595, or a G..GB202_ prefix directly before a printk timestamp that is not an exact marker fails; NO_GPU/NO_NODE/INSMOD_FAIL fail; stage-2 timestamp < stage-3 timestamp on one valid BDF between START and PASS. tools/blackwell/test_vfio_score.py has 12 fixtures. Try again to construct a FAIL that scores PASS. tools/blackwell/build_gb202_initramfs.sh now sets dmesg -n 1. (2) kernel-open/nvidia/pci_adapter.c nv_rs_pci_wait_no_pending now uses a ktime monotonic deadline and fails a clear observed after expiry; src/nvidia/kernel/pci_mock.h stubs. (3) reports/blackwell-gb202-r595-attempt-4-analysis.md now states the DMA drain argument as conditional (TC0, HDA unbound, no ATS/PRI in a 256-byte guest config space) rather than general. Is that conditional statement accurate for this setup? Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
   593	    15	codex
   594	    16	I’ll inspect the scorer, deadline, and DMA claim, then run the scorer fixtures and probe for a false PASS in memory. I’ll keep the review read-only.
   595	    17	exec
   596	    18	/bin/bash -lc "rg -n 'def score|GB202|timestamp|BDF|START|PASS|repair' tools/blackwell/vfio_gb202_plan.py" in /mnt/6tb/nvdriver
   597	    19	 exited 127 in 0ms:
   598	    20	/bin/bash: line 1: rg: command not found
   599	    21	
   600	    22	exec
   601	    23	/bin/bash -lc "rg -n 'nv_rs_pci_wait_no_pending|ktime|PENDING' kernel-open/nvidia/pci_adapter.c src/nvidia/kernel/pci_mock.h; rg -n 'dmesg|GB202_R595_' tools/blackwell/build_gb202_initramfs.sh" in /mnt/6tb/nvdriver
   602	    24	 exited 127 in 0ms:
   603	    25	/bin/bash: line 1: rg: command not found
   604	    26	/bin/bash: line 1: rg: command not found
   605	    27	
   606	    28	exec
   607	    29	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
   608	    30	 succeeded in 0ms:
   609	    31	     1	#!/usr/bin/env python3
   610	    32	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
   611	    33	     3	
   612	    34	     4	    python3 tools/blackwell/test_vfio_score.py
   613	    35	     5	
   614	    36	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
   615	    37	     7	"""
   616	    38	     8	from __future__ import annotations
   617	    39	     9	
   618	    40	    10	import json
   619	    41	    11	import subprocess
   620	    42	    12	import sys
   621	    43	    13	import tempfile
   622	    44	    14	from pathlib import Path
   623	    45	    15	
   624	    46	    16	ROOT = Path(__file__).resolve().parents[2]
   625	    47	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
   626	    48	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
   627	    49	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   628	    50	    20	
   629	    51	    21	
   630	    52	    22	def verdict(text: str, rc: str = "0") -> str:
   631	    53	    23	    with tempfile.TemporaryDirectory() as d:
   632	    54	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
   633	    55	    25	        log.write_text(text)
   634	    56	    26	        rcf.write_text(rc + "\n")
   635	    57	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
   636	    58	    28	                             capture_output=True, text=True).stdout
   637	    59	    29	        return json.loads(out)["verdict"]
   638	    60	    30	
   639	    61	    31	
   640	    62	    32	def main() -> int:
   641	    63	    33	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
   642	    64	    34	    assert base.count(SPLIT) == 1
   643	    65	    35	    cases = {
   644	    66	    36	        "attempt 4 as captured": (base, "PASS"),
   645	    67	    37	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
   646	    68	    38	        "FAIL appended to the splitting printk": (
   647	    69	    39	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   648	    70	    40	        "FAIL behind a stray prefix": (
   649	    71	    41	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   650	    72	    42	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
   651	    73	    43	            "FAIL"),
   652	    74	    44	        "second open result split after GB202_": (
   653	    75	    45	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   654	    76	    46	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   655	    77	    47	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   656	    78	    48	        "open and PASS before START": (
   657	    79	    49	            base.replace("GB202_R595_ATTEMPT_START level=1",
   658	    80	    50	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
   659	    81	    51	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
   660	    82	    52	        "stage notes quoted by another driver": (
   661	    83	    53	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
   662	    84	    54	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
   663	    85	    55	            "FAIL"),
   664	    86	    56	        "contradictory module digests": (
   665	    87	    57	            base.replace("GB202_R595_ATTEMPT_START level=1",
   666	    88	    58	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
   667	    89	    59	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
   668	    90	    60	        "FAIL split after G": (
   669	    91	    61	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
   670	    92	    62	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   671	    93	    63	        "FAIL split after GB20": (
   672	    94	    64	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
   673	    95	    65	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
   674	    96	    66	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   675	    97	    67	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   676	    98	    68	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   677	    99	    69	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   678	   100	    70	    }
   679	   101	    71	    bad = 0
   680	   102	    72	    for name, case in cases.items():
   681	   103	    73	        text, want = case[0], case[1]
   682	   104	    74	        got = verdict(text, case[2] if len(case) > 2 else "0")
   683	   105	    75	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
   684	   106	    76	        bad += got != want
   685	   107	    77	    return 1 if bad else 0
   686	   108	    78	
   687	   109	    79	
   688	   110	    80	if __name__ == "__main__":
   689	   111	    81	    sys.exit(main())
   690	   112	
   691	   113	exec
   692	   114	/bin/bash -lc "grep -nE 'GB202_|47530001|config space|00:04.0|ATS|PRI' reports/blackwell-gb202-r595-attempt-4-serial.log | tail -55" in /mnt/6tb/nvdriver
   693	   115	 succeeded in 0ms:
   694	   116	261:[    0.182170] pci 0000:00:04.0: [10de:22e8] type 00 class 0x040300 PCIe Root Complex Integrated Endpoint
   695	   117	262:[    0.182796] pci 0000:00:04.0: BAR 0 [mem 0xfc154000-0xfc157fff]
   696	   118	340:[    0.303502] pci 0000:00:04.0: extending delay after power-on from D3hot to 20 msec
   697	   119	439:GB202_R595_ATTEMPT_START level=1
   698	   120	446:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
   699	   121	452:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
   700	   122	459:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
   701	   123	460:GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
   702	   124	462:GB202_R595_CONFIG_BEGIN
   703	   125	476:GB202_R595_CONFIG_END
   704	   126	478:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
   705	   127	484:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
   706	   128	491:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
   707	   129	493:GB202_R595_ATTEMPT_PASS
   708	   130	
   709	   131	exec
   710	   132	/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '190,330p'" in /mnt/6tb/nvdriver
   711	   133	 succeeded in 0ms:
   712	   134	   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
   713	   135	   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
   714	   136	   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
   715	   137	   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
   716	   138	   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
   717	   139	   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
   718	   140	   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
   719	   141	   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
   720	   142	   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
   721	   143	   199	        "#    return it to the stock driver.",
   722	   144	   200	    ]
   723	   145	   201	
   724	   146	   202	
   725	   147	   203	NOTE_RE = re.compile(r"\[\s*\d+\.\d+\] nvidia_rs (\d{4}:[0-9a-f]{2}:[0-9a-f]{2}\.\d): "
   726	   148	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})")
   727	   149	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
   728	   150	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
   729	   151	   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
   730	   152	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)")
   731	   153	   209	
   732	   154	   210	
   733	   155	   211	def score(log: Path, rc_file: Path) -> int:
   734	   156	   212	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
   735	   157	   213	
   736	   158	   214	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
   737	   159	   215	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
   738	   160	   216	    record on the shared console; START, open result and PASS appear once each, in that
   739	   161	   217	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
   740	   162	   218	    records on one BDF between START and PASS."""
   741	   163	   219	    raw = log.read_text(errors="replace") if log.is_file() else ""
   742	   164	   220	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
   743	   165	   221	    problems = []
   744	   166	   222	    out: list[str] = []
   745	   167	   223	    i = 0
   746	   168	   224	    while i < len(lines):
   747	   169	   225	        l = lines[i]
   748	   170	   226	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
   749	   171	   227	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
   750	   172	   228	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
   751	   173	   229	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
   752	   174	   230	            out.append(m.group(2))
   753	   175	   231	            out.append(m.group(1) + lines[i + 1])
   754	   176	   232	            i += 2
   755	   177	   233	            continue
   756	   178	   234	        out.append(l)
   757	   179	   235	        i += 1
   758	   180	   236	    for n, l in enumerate(out):
   759	   181	   237	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
   760	   182	   238	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
   761	   183	   239	                and not MARKER_RE.fullmatch(l):
   762	   184	   240	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
   763	   185	   241	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
   764	   186	   242	
   765	   187	   243	    def where(prefix: str) -> list[int]:
   766	   188	   244	        return [n for n, l in marks if l.startswith(prefix)]
   767	   189	   245	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
   768	   190	   246	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
   769	   191	   247	    # Branches of /init that end the attempt without a pass.
   770	   192	   248	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
   771	   193	   249	        if where(term):
   772	   194	   250	            problems.append(f"guest reported {term}")
   773	   195	   251	    digests = where("GB202_R595_MODULE_SHA256=")
   774	   196	   252	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
   775	   197	   253	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
   776	   198	   254	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
   777	   199	   255	    elif not starts[0] < opens[0] < passes[0]:
   778	   200	   256	        problems.append("START, open result and PASS are not in that order")
   779	   201	   257	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
   780	   202	   258	        problems.append(f"open result {out[opens[0]]!r}")
   781	   203	   259	    digest_checked = False
   782	   204	   260	    if digests:
   783	   205	   261	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
   784	   206	   262	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
   785	   207	   263	            problems.append("module digest marker missing order or repeated")
   786	   208	   264	        elif out[digests[0]].split("=", 1)[1] != want_ko:
   787	   209	   265	            problems.append("guest loaded a module other than the archived one")
   788	   210	   266	        else:
   789	   211	   267	            digest_checked = True
   790	   212	   268	    if len(starts) == 1 and len(passes) == 1 and starts[0] < passes[0]:
   791	   213	   269	        notes = [NOTE_RE.fullmatch(l) for l in out[starts[0]:passes[0]]]
   792	   214	   270	        notes = [m for m in notes if m]
   793	   215	   271	
   794	   216	   272	        def ts(m):
   795	   217	   273	            return float(re.match(r"\[\s*([\d.]+)\]", m.group(0)).group(1))
   796	   218	   274	
   797	   219	   275	        def bdf_ok(b):
   798	   220	   276	            d, bus, devfn = b.split(":")
   799	   221	   277	            dev, fn = devfn.split(".")
   800	   222	   278	            return int(dev, 16) < 32 and int(fn) < 8
   801	   223	   279	        s3 = [m for m in notes if (m.group(2), m.group(3)) == ("47530001", "00000003")]
   802	   224	   280	        ok3 = any(bdf_ok(m3.group(1)) and any(
   803	   225	   281	            m2.group(1) == m3.group(1) and (m2.group(2), m2.group(3)) == ("47530001", "00000002")
   804	   226	   282	            and ts(m2) < ts(m3) for m2 in notes) for m3 in s3)
   805	   227	   283	        if not ok3:
   806	   228	   284	            problems.append("no stage-2 then (later timestamp) stage-3 nvidia_rs note on one valid "
   807	   229	   285	                            "BDF between START and PASS")
   808	   230	   286	    rc = rd(rc_file)
   809	   231	   287	    if rc != "0":
   810	   232	   288	        problems.append(f"QEMU rc {rc}")
   811	   233	   289	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
   812	   234	   290	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
   813	   235	   291	                      "module_digest_checked": digest_checked, "problems": problems,
   814	   236	   292	                      "notes": notes_all}, indent=2))
   815	   237	   293	    return 1 if problems else 0
   816	   238	   294	
   817	   239	   295	
   818	   240	   296	def main() -> int:
   819	   241	   297	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   820	   242	   298	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   821	   243	   299	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   822	   244	   300	    ap.add_argument("--gpu", default=GPU)
   823	   245	   301	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   824	   246	   302	    ap.add_argument("--json", action="store_true")
   825	   247	   303	    a = ap.parse_args()
   826	   248	   304	    if not 1 <= a.level <= 8:
   827	   249	   305	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   828	   250	   306	    pf = preflight(a.gpu)
   829	   251	   307	    # The archived /init decides the level the guest will use.
   830	   252	   308	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   831	   253	   309	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   832	   254	   310	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   833	   255	   311	    if a.json:
   834	   256	   312	        print(json.dumps(out, indent=2))
   835	   257	   313	    else:
   836	   258	   314	        print(json.dumps(pf, indent=2))
   837	   259	   315	        print("\n".join(out["plan"]))
   838	   260	   316	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   839	   261	   317	    return 0 if out["ready"] else 1
   840	   262	   318	
   841	   263	   319	
   842	   264	   320	if __name__ == "__main__":
   843	   265	   321	    raise SystemExit(main())
   844	   266	
   845	   267	exec
   846	   268	/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | tail -90; nl -ba run-attempt.sh | head -15' in /mnt/6tb/nvdriver
   847	   269	 succeeded in 0ms:
   848	   270	    43	Attempts 2 and 3 reached GSP-RM, which answered INIT_DONE with `0x40` (`NV_ERR_INVALID_STATE`).
   849	   271	    44	Attempt 1 most likely failed the same way: the strict header check it still had threw the reply
   850	   272	    45	away.
   851	   273	    46	
   852	   274	    47	- **Stock.** Kernel RM, as a GSP client, programs `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`
   853	   275	    48	  (0x8a1d58/5c) in `kmemsysConstructEngine`, before GSP boots
   854	   276	    49	  (`kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`).
   855	   277	    50	- **GSP-RM.** It only asserts the pair, in `kmemsysStatePreLoad` →
   856	   278	    51	  `kmemsysAssertSysmemFlushBufferValid_GB10B`. A zero/zero pair returns `NV_ERR_INVALID_STATE`.
   857	   279	    52	- **Ours.** We never programmed it. Attempt 4 adds this, plus one extra page allocation that
   858	   280	    53	  slightly changes the DMA layout, and the failure disappeared.
   859	   281	    54	
   860	   282	    55	Codex round 31 confirmed the PASS but qualified the attribution. Attempts 2 and 3 never recorded
   861	   283	    56	the flush pair or the failing firmware call site, so this is correlation backed by stock source,
   862	   284	    57	not a firmware-side trace. A controlled run would prove causation: the same build with only the
   863	   285	    58	flush programming disabled, with allocation and layout held fixed. Nothing else changed between
   864	   286	    59	the failing and passing builds.
   865	   287	    60	
   866	   288	    61	The earlier `GspSystemInfo` fixes from the oracle run were real divergences from stock and stay
   867	   289	    62	in. They were not this failure.
   868	   290	    63	
   869	   291	    64	## Scorer fix
   870	   292	    65	
   871	   293	    66	The serial console is shared, so a kernel message landed in the middle of the guest's open-result
   872	   294	    67	line:
   873	   295	    68	
   874	   296	    69	    GB202_R595_OPEN_[    4.936387] nvidia_rs ...: bringup note 47530007 00000000
   875	   297	    70	    RC=0
   876	   298	    71	
   877	   299	    72	The first `--score` therefore said FAIL. `vfio_gb202_plan.py --score` now:
   878	   300	    73	- normalises CR/LF;
   879	   301	    74	- removes a kernel message that starts mid-line, which rejoins the guest line.
   880	   302	    75	
   881	   303	    76	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
   882	   304	    77	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
   883	   305	    78	
   884	   306	    79	## Teardown hardening after the PASS (Codex round 31)
   885	   307	    80	
   886	   308	    81	- **Scorer.** The rejoin is now limited to a line that starts with a guest marker fragment. Every
   887	   309	    82	  marker is counted wherever it appears: exactly one START, open result, PASS, and no FAIL. The
   888	   310	    83	  stage-3 note must come from `nvidia_rs` on the same BDF as the stage-2 note before it. Newer
   889	   311	    84	  archives print the loaded module's digest, which is checked against the archived one.
   890	   312	    85	  Adversarial fixtures (a FAIL behind a stray prefix, a second open result) now score FAIL.
   891	   313	    86	- **DMA.** On every Release, the teardown now runs in this order:
   892	   314	    87	  1. Clear bus mastering, verified by config readback. A failure parks (`dead0004`).
   893	   315	    88	  2. Wait, against a monotonic 100 ms deadline, until Device Status Transactions Pending
   894	   316	    89	     (GB20x config 0x68 bit 21) is clear. Otherwise park (`dead0007`).
   895	   317	    90	  3. Restore the flush pair to 0/0, verified (`dead0006` on failure).
   896	   318	    91	  4. Free the pages.
   897	   319	    92	
   898	   320	    93	  The drain argument holds for this configuration, not in general (Codex round 33):
   899	   321	    94	  - the BME readback is a physical config read whose completion orders earlier posted writes
   900	   322	    95	    from the same requester in TC0, and all traffic here is TC0;
   901	   323	    96	  - Transactions Pending covers non-posted requests;
   902	   324	    97	  - the HDA function 01:00.1 has no driver in the guest and no access to these buffers;
   903	   325	    98	  - ATS/PRI cannot be enabled, because the guest's 256-byte config space exposes no extended
   904	   326	    99	    capabilities.
   905	   327	   100	
   906	   328	   101	  Bare metal and live sessions need these re-established. Attempt 4's own teardown predates
   907	   329	   102	  this and left BME on (post-open command word `0x0107`); the capture shows no harm.
   908	   330	   103	- **Console.** The guest now sets `dmesg -n 1`, so kernel messages no longer interleave with
   909	   331	   104	  marker lines. Notes still reach the log through the dmesg replay. The scorer additionally:
   910	   332	   105	  - rejects any split or partial marker;
   911	   333	   106	  - treats `NO_GPU`, `NO_NODE` and `INSMOD_FAIL` as failures;
   912	   334	   107	  - requires stage 2 before stage 3 by timestamp, on a valid BDF.
   913	   335	   108	
   914	   336	   109	  `tools/blackwell/test_vfio_score.py` holds 12 adversarial fixtures.
   915	   337	   110	
   916	   338	   111	## GPU state and safe return
   917	   339	   112	
   918	   340	   113	GSP-RM was unloaded and halted, and every buffer was released after the flush pair was restored.
   919	   341	   114	This is the cleanest end state of any run so far. Return the GPU by the usual procedure: reset
   920	   342	   115	while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
   921	   343	   116	
   922	   344	   117	## What this does not yet cover (the driver is not complete)
   923	   345	   118	
   924	   346	   119	- **Bring-up levels 2–8 on GB202 R595,** and the live R595 session (level ≥ 9). The live session
   925	   347	   120	  is gated off: the forwarding layer, session lock and teardown need finishing, and so does the
   926	   348	   121	  flush-pair handover for it (Codex round 28, S6).
   927	   349	   122	- **Bare-metal parity:**
   928	   350	   123	  - real ACPI data;
   929	   351	   124	  - chipset tables;
   930	   352	   125	  - the window-channel flag on display-less SKUs;
   931	   353	   126	  - PCIe Device Control and LTR. The config dumps from both guests are available for comparison.
   932	   354	   127	- **Repeatability:** one PASS is one sample.
   933	   355	   128	
   934	   356	   129	## Housekeeping
   935	   357	   130	
   936	   358	   131	- The source gate is back to `R595_GB20X_FSP_BOOT_ENABLED = false`, and the module is rebuilt.
   937	   359	   132	- `run-attempt.sh` still lacks `-no-reboot`.
   938	   360	     1	#!/bin/bash
   939	   361	     2	cd /mnt/6tb/nvdriver
   940	   362	     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
   941	   363	     4	echo $? > target/vm-gb202/qemu.rc
   942	   364	
   943	   365	exec
   944	   366	/bin/bash -lc "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '265,350p'; grep -nE 'ktime|usleep' src/nvidia/kernel/pci_mock.h; nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '19,91p'" in /mnt/6tb/nvdriver
   945	   367	 succeeded in 0ms:
   946	   368	   265	        if (p->dma_bits != bits)
   947	   369	   266	            error = dma_set_mask_and_coherent(&p->pdev->dev, DMA_BIT_MASK(bits));
   948	   370	   267	        if (!error) { p->dma_bits = bits; p->dma_users++; }
   949	   371	   268	    }
   950	   372	   269	    mutex_unlock(&p->access);
   951	   373	   270	    return error;
   952	   374	   271	}
   953	   375	   272	void nv_rs_pci_dma_release(struct nv_rs_pci *p)
   954	   376	   273	{
   955	   377	   274	    if (!p) return;
   956	   378	   275	    mutex_lock(&p->access);
   957	   379	   276	    if (!WARN_ON_ONCE(!p->dma_users)) p->dma_users--;
   958	   380	   277	    mutex_unlock(&p->access);
   959	   381	   278	}
   960	   382	   279	int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)
   961	   383	   280	{
   962	   384	   281	    int error = 0;
   963	   385	   282	    if (!p) return -EINVAL;
   964	   386	   283	    mutex_lock(&p->access);
   965	   387	   284	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
   966	   388	   285	    else {
   967	   389	   286	        u16 cmd = 0;
   968	   390	   287	        if (enable) pci_set_master(p->pdev);
   969	   391	   288	        else pci_clear_master(p->pdev);
   970	   392	   289	        /* Read the command register back: success means the device now reports the
   971	   393	   290	         * requested Bus Master Enable state (a dead device reads all ones). */
   972	   394	   291	        if (pci_read_config_word(p->pdev, PCI_COMMAND, &cmd) || cmd == 0xffff ||
   973	   395	   292	            !!(cmd & PCI_COMMAND_MASTER) != !!enable)
   974	   396	   293	            error = -EIO;
   975	   397	   294	    }
   976	   398	   295	    mutex_unlock(&p->access);
   977	   399	   296	    return error;
   978	   400	   297	}
   979	   401	   298	/* After Bus Master Enable was cleared: wait until the GB20x function reports no
   980	   402	   299	 * outstanding non-posted requests (Device Status Transactions Pending, the fixed
   981	   403	   300	 * NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS dword at 0x68, bit 21). Posted writes it issued
   982	   404	   301	 * earlier are already ordered ahead of the BME readback's completion (a completion may not
   983	   405	   302	 * pass a posted request). 0 when idle, -EBUSY when still pending after `timeout_us`,
   984	   406	   303	 * -EIO for an unreadable or dead function. */
   985	   407	   304	int nv_rs_pci_wait_no_pending(struct nv_rs_pci *p, u32 timeout_us)
   986	   408	   305	{
   987	   409	   306	    u32 v = 0;
   988	   410	   307	    int error = -EBUSY;
   989	   411	   308	    /* Monotonic deadline: idle must be observed by expiry (a clear seen later fails). */
   990	   412	   309	    u64 deadline = ktime_get_ns() + (u64)timeout_us * NSEC_PER_USEC;
   991	   413	   310	    if (!p) return -EINVAL;
   992	   414	   311	    mutex_lock(&p->access);
   993	   415	   312	    for (;;) {
   994	   416	   313	        u64 sampled = ktime_get_ns();
   995	   417	   314	        if (nv_rs_pci_is_removed(p) || pci_read_config_dword(p->pdev, 0x68, &v) ||
   996	   418	   315	            v == 0xffffffff) {
   997	   419	   316	            error = -EIO;
   998	   420	   317	            break;
   999	   421	   318	        }
  1000	   422	   319	        if (!(v & (1u << 21))) {
  1001	   423	   320	            error = sampled <= deadline ? 0 : -EBUSY;
  1002	   424	   321	            break;
  1003	   425	   322	        }
  1004	   426	   323	        if (ktime_get_ns() > deadline)
  1005	   427	   324	            break;
  1006	   428	   325	        usleep_range(10, 20);
  1007	   429	   326	    }
  1008	   430	   327	    mutex_unlock(&p->access);
  1009	   431	   328	    return error;
  1010	   432	   329	}
  1011	   433	   330	int nv_rs_pci_function_present(struct nv_rs_pci *p, u32 domain, u32 bus,
  1012	   434	   331	                               u32 slot, u32 function, bool *present)
  1013	   435	   332	{
  1014	   436	   333	    struct pci_dev *target;
  1015	   437	   334	    int error = 0;
  1016	   438	   335	    if (!present) return -EINVAL;
  1017	   439	   336	    *present = false;
  1018	   440	   337	    /* Linux takes a signed int domain, an 8-bit bus and PCI_DEVFN(slot,fn).
  1019	   441	   338	     * Validate before casts/macros: malformed addresses must never alias a BDF. */
  1020	   442	   339	    if (!p || domain > INT_MAX || bus > 255 || slot > 31 || function > 7)
  1021	   443	   340	        return -EINVAL;
  1022	   444	   341	    mutex_lock(&p->access);
  1023	   445	   342	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
  1024	   446	   343	    else {
  1025	   447	   344	        target = pci_get_domain_bus_and_slot((int)domain, bus,
  1026	   448	   345	                                             PCI_DEVFN(slot, function));
  1027	   449	   346	        if (target) {
  1028	   450	   347	            *present = !pci_dev_is_disconnected(target);
  1029	   451	   348	            pci_dev_put(target);
  1030	   452	   349	        }
  1031	   453	   350	    }
  1032	   454	31:static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
  1033	   455	32:static void usleep_range(unsigned long lo,unsigned long hi){(void)hi;nv_rs_mock_now_ns+=lo*1000ULL;}
  1034	   456	    19	KREL=$(uname -r)
  1035	   457	    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
  1036	   458	    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
  1037	   459	    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
  1038	   460	    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
  1039	   461	    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
  1040	   462	    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
  1041	   463	    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
  1042	   464	    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
  1043	   465	    28	    exit 1
  1044	   466	    29	fi
  1045	   467	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
  1046	   468	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
  1047	   469	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  1048	   470	    33	cp "$KO" "$FS/nvidia_rs.ko"
  1049	   471	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  1050	   472	    35	cat > "$FS/init" <<INIT
  1051	   473	    36	#!/bin/busybox sh
  1052	   474	    37	/bin/busybox --install -s /bin
  1053	   475	    38	mount -t proc proc /proc
  1054	   476	    39	mount -t sysfs sysfs /sys
  1055	   477	    40	mount -t devtmpfs devtmpfs /dev
  1056	   478	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  1057	   479	    42	# The bring-up notes still reach the log through the dmesg replay below.
  1058	   480	    43	dmesg -n 1
  1059	   481	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  1060	   482	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  1061	   483	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  1062	   484	    47	verdict=FAIL
  1063	   485	    48	bdf=""
  1064	   486	    49	for d in /sys/bus/pci/devices/*; do
  1065	   487	    50	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  1066	   488	    51	done
  1067	   489	    52	if [ -z "\$bdf" ]; then
  1068	   490	    53	    echo GB202_R595_NO_GPU
  1069	   491	    54	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  1070	   492	    55	    node=/dev/nvidia-rs-\$bdf
  1071	   493	    56	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  1072	   494	    57	    if [ -c \$node ]; then
  1073	   495	    58	        # The single first-open; its result is reported, never retried.
  1074	   496	    59	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  1075	   497	    60	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  1076	   498	    61	        echo GB202_R595_CONFIG_BEGIN
  1077	   499	    62	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  1078	   500	    63	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  1079	   501	    64	        echo GB202_R595_CONFIG_END
  1080	   502	    65	        dmesg | grep "bringup note 4753" || true
  1081	   503	    66	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  1082	   504	    67	        # Literal match (-F): the BDF's dots are not wildcards.
  1083	   505	    68	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  1084	   506	    69	            verdict=PASS
  1085	   507	    70	        fi
  1086	   508	    71	    else
  1087	   509	    72	        echo GB202_R595_NO_NODE
  1088	   510	    73	        dmesg | grep "bringup note 4753" || true
  1089	   511	    74	    fi
  1090	   512	    75	else
  1091	   513	    76	    echo GB202_R595_INSMOD_FAIL
  1092	   514	    77	fi
  1093	   515	    78	echo GB202_R595_ATTEMPT_\$verdict
  1094	   516	    79	sync
  1095	   517	    80	poweroff -f
  1096	   518	    81	INIT
  1097	   519	    82	chmod +x "$FS/init"
  1098	   520	    83	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  1099	   521	    84	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  1100	   522	    85	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  1101	   523	    86	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  1102	   524	    87	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  1103	   525	    88	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  1104	   526	    89	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  1105	   527	    90	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  1106	   528	    91	echo "${GATE:-0}" > "$OUT/gate"
  1107	   529	
  1108	   530	web search: 
  1109	   531	exec
  1110	   532	/bin/bash -lc "nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | sed -n '438,499p'; nl -ba src/nvidia/kernel/pci_mock.h | sed -n '17,42p'; grep -inE 'pci_read_config_dword' src/nvidia/kernel/pci_mock.h; grep -nEi 'tc0|traffic class|ats/pri|HDA' reports/blackwell-gb202-oracle-analysis.md" in /mnt/6tb/nvdriver
  1111	   533	 exited 1 in 0ms:
  1112	   534	   438	[    0.441200] Run /init as init process
  1113	   535	   439	GB202_R595_ATTEMPT_START level=1
  1114	   536	   440	[    0.446800] nvidia_rs: loading out-of-tree module taints kernel.
  1115	   537	   441	[    0.446807] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
  1116	   538	   442	[    0.449488] ACPI: \_SB_.GSIH: Enabled at IRQ 23
  1117	   539	   443	[    0.449570] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
  1118	   540	   444	[    0.449594] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
  1119	   541	   445	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  1120	   542	   446	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  1121	   543	   447	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  1122	   544	   448	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  1123	   545	   449	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  1124	   546	   450	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  1125	   547	   451	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  1126	   548	   452	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  1127	   549	   453	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  1128	   550	   454	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  1129	   551	   455	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  1130	   552	   456	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  1131	   553	   457	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  1132	   554	   458	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  1133	   555	   459	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  1134	   556	   460	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  1135	   557	   461	RC=0
  1136	   558	   462	GB202_R595_CONFIG_BEGIN
  1137	   559	   463	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
  1138	   560	   464	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
  1139	   561	   465	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
  1140	   562	   466	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
  1141	   563	   467	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
  1142	   564	   468	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  1143	   565	   469	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
  1144	   566	   470	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
  1145	   567	   471	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
  1146	   568	   472	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
  1147	   569	   473	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  1148	   570	   474	*
  1149	   571	   475	00000100
  1150	   572	   476	GB202_R595_CONFIG_END
  1151	   573	   477	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  1152	   574	   478	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  1153	   575	   479	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  1154	   576	   480	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  1155	   577	   481	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  1156	   578	   482	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  1157	   579	   483	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  1158	   580	   484	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  1159	   581	   485	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  1160	   582	   486	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  1161	   583	   487	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  1162	   584	   488	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  1163	   585	   489	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  1164	   586	   490	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  1165	   587	   491	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  1166	   588	   492	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  1167	   589	   493	GB202_R595_ATTEMPT_PASS
  1168	   590	   494	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
  1169	   591	   495	[    4.950887] reboot: Power down
  1170	   592	    17	#define PCI_BASE_CLASS_DISPLAY 3
  1171	   593	    18	#define PCIBIOS_SUCCESSFUL 0
  1172	   594	    19	#define PCI_DEVFN(slot,function) (((slot)<<3)|(function))
  1173	   595	    20	#define DMA_BIT_MASK(bits) ((bits)==64?UINT64_MAX:((1ULL<<(bits))-1))
  1174	   596	    21	#define READ_ONCE(v) (v)
  1175	   597	    22	#define WRITE_ONCE(v,n) ((v)=(n))
  1176	   598	    23	#define container_of(ptr,type,field) ((type*)((char*)(ptr)-offsetof(type,field)))
  1177	   599	    24	struct mutex {int placeholder;};
  1178	   600	    25	/* Time for the PCI drain wait (nv_rs_pci_wait_no_pending): a monotonic counter that the
  1179	   601	    26	 * mock sleep advances, so deadlines expire deterministically in tests. */
  1180	   602	    27	#ifndef NSEC_PER_USEC
  1181	   603	    28	#define NSEC_PER_USEC 1000ULL
  1182	   604	    29	#endif
  1183	   605	    30	static unsigned long long nv_rs_mock_now_ns;
  1184	   606	    31	static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
  1185	   607	    32	static void usleep_range(unsigned long lo,unsigned long hi){(void)hi;nv_rs_mock_now_ns+=lo*1000ULL;}
  1186	   608	    33	static void mutex_init(struct mutex*m){(void)m;}
  1187	   609	    34	static void mutex_lock(struct mutex*m){(void)m;}
  1188	   610	    35	static void mutex_unlock(struct mutex*m){(void)m;}
  1189	   611	    36	typedef struct { bool held; } raw_spinlock_t;
  1190	   612	    37	#define raw_spin_lock_init(lock) ((lock)->held = false)
  1191	   613	    38	#define raw_spin_lock_irqsave(lock, flags) do { \
  1192	   614	    39	    assert(!(lock)->held); (lock)->held = true; (flags) = 1; \
  1193	   615	    40	} while (0)
  1194	   616	    41	#define raw_spin_unlock_irqrestore(lock, flags) do { \
  1195	   617	    42	    assert((lock)->held && (flags) == 1); (lock)->held = false; \
  1196	   618	70:static int pci_read_config_dword(struct pci_dev*p,unsigned int offset,u32*value){
  1197	   619	
  1198	   620	web search: https://raw.githubusercontent.com/qemu/qemu/v10.2.1/hw/vfio/pci.c
  1199	   621	web search: 
  1200	   622	exec
  1201	   623	/bin/bash -lc "grep -inE 'ATS|PRI|TC0|traffic class|BusMaster|HDA|VC0|FLReset' reports/blackwell-gb202*md | head -70; nl -ba src/nvidia/kernel/pci_mock.h | sed -n '60,82p'" in /mnt/6tb/nvdriver
  1202	   624	 succeeded in 0ms:
  1203	   625	reports/blackwell-gb202-oracle-analysis.md:17:| `NVORACLE initdone result` | **0x0** (private 0x0) |
  1204	   626	reports/blackwell-gb202-oracle-analysis.md:42:| `pciConfigMirrorBase/Size` (0x50/0x54) | 0x92000 / 0x1000 | 0 / 0 | `kbifGetPciConfigSpacePriMirror_GH100` = `NV_EP_PCFGM`. GB202 binds the GH100 HAL. Our "Blackwell has no mirror" was true only for GB100/GB102/GB11x |
  1205	   627	reports/blackwell-gb202-r595-attempt-1-analysis.md:16:Each note was printed twice: once on the console, then again by the init script's `dmesg` grep. There was one open.
  1206	   628	reports/blackwell-gb202-r595-attempt-1-analysis.md:31:2. **FSP accepted the COT, and no diagnosed FSP/FMC stage failed.** Every staged failure records a `Gb20xStage` and prints `47530010..17`:
  1207	   629	reports/blackwell-gb202-r595-attempt-1-analysis.md:36:3. **The post-INIT_DONE RPCs never ran.** Both `SET_GUEST_SYSTEM_INFO` and `GET_GSP_STATIC_INFO` print `4753002x` whether they succeed or fail. So `execute_gsp_boot_r595` itself returned an error, or a `?` before it did.
  1208	   630	reports/blackwell-gb202-r595-attempt-1-analysis.md:47:   An expired wait in the FSP stages would also have printed a diagnostic note. So this was an immediate error.
  1209	   631	reports/blackwell-gb202-r595-attempt-1-analysis.md:104:   echo 0000:01:00.1 | sudo tee /sys/bus/pci/drivers/snd_hda_intel/bind
  1210	   632	reports/blackwell-gb202-r595-attempt-1-analysis.md:156:- A boot-event history with `OS_ERROR_LOG` / `UCODE_LIBOS_PRINT` payloads, plus the LOGINIT / LOGRM tails.
  1211	   633	reports/blackwell-gb202-r595-attempt-1-analysis.md:192:| Decoder | `tools/blackwell/decode_r595_notes.py LOG` turns the notes into named fields. It drops the guest's dmesg replay and shows the post-init failure (`0x47530022`) as the primary error. Missing words are reported as missing, not as 0 |
  1212	   634	reports/blackwell-gb202-r595-attempt-2-analysis.md:24:| | `rx_records 6` (statq `read_ptr` = `write_ptr` = 6): history `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | **GSP-RM ran, linked the queues and sent messages** |
  1213	   635	reports/blackwell-gb202-r595-attempt-2-analysis.md:49:   `UCODE_LIBOS_PRINT` records are also discarded.
  1214	   636	reports/blackwell-gb202-r595-attempt-2-analysis.md:59:3. Bind 01:00.0 to `nvidia` and 01:00.1 to `snd_hda_intel`, then check `nvidia-smi`.
  1215	   637	reports/blackwell-gb202-r595-attempt-2-analysis.md:75:  prints the dumps and `GB202_ORACLE_OPEN_OK` or `_FAIL`, and powers off.
  1216	   638	reports/blackwell-gb202-r595-attempt-3-analysis.md:21:| Status queue | 6 records: `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | same |
  1217	   639	reports/blackwell-gb202-r595-attempt-3-analysis.md:36:    `rpc_result_private` sentinel `0xffffffff`, seq 0 then 1, one element each)
  1218	   640	reports/blackwell-gb202-r595-attempt-3-analysis.md:54:5. **GSP-RM's own LibOS log rings (`LOGINIT`, `LOGRM`).** We cannot print the format strings
  1219	   641	reports/blackwell-gb202-r595-attempt-3-analysis.md:59:6. **The three `UCODE_LIBOS_PRINT` payloads** we receive just before INIT_DONE. We discard
  1220	   642	reports/blackwell-gb202-r595-attempt-3-analysis.md:101:  `UCODE_LIBOS_PRINT` payloads). Each is printed as `NVDUMP` lines.
  1221	   643	reports/blackwell-gb202-r595-attempt-3-analysis.md:102:- Oracle v2 dumps the same pages and log rings from stock at INIT_DONE. It also prints the
  1222	   644	reports/blackwell-gb202-r595-attempt-4-analysis.md:37:- No `NVDUMP` failure dump was printed, which is correct for a pass.
  1223	   645	reports/blackwell-gb202-r595-attempt-4-analysis.md:84:  archives print the loaded module's digest, which is checked against the archived one.
  1224	   646	reports/blackwell-gb202-r595-attempt-4-analysis.md:95:    from the same requester in TC0, and all traffic here is TC0;
  1225	   647	reports/blackwell-gb202-r595-attempt-4-analysis.md:97:  - the HDA function 01:00.1 has no driver in the guest and no access to these buffers;
  1226	   648	reports/blackwell-gb202-r595-attempt-4-analysis.md:98:  - ATS/PRI cannot be enabled, because the guest's 256-byte config space exposes no extended
  1227	   649	reports/blackwell-gb202-r595-attempt-4-analysis.md:106:  - treats `NO_GPU`, `NO_NODE` and `INSMOD_FAIL` as failures;
  1228	   650	reports/blackwell-gb202-r595-attempt-4-analysis.md:115:while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
  1229	   651	    60	#define WARN_ON_ONCE(v) ((v)?(++warnings,true):false)
  1230	   652	    61	static void *kzalloc(size_t n,int flags){(void)flags;if(fail_at==1)return NULL;void*p=calloc(1,n);if(p)allocations++;return p;}
  1231	   653	    62	static void kfree(void*p){if(p){allocations--;free(p);}}
  1232	   654	    63	static struct pci_dev*pci_dev_get(struct pci_dev*p){p->references++;return p;}
  1233	   655	    64	static void pci_dev_put(struct pci_dev*p){assert(p->references>1);p->references--;if(p==lookup_device)lookup_puts++;}
  1234	   656	    65	static struct pci_dev*pci_get_domain_bus_and_slot(int domain,unsigned int bus,unsigned int devfn){
  1235	   657	    66	 assert(domain>=0&&bus<=255&&devfn<=255);lookup_calls++;
  1236	   658	    67	 if(!lookup_device || lookup_device->domain!=(unsigned int)domain || lookup_device->bus!=bus || PCI_DEVFN(lookup_device->slot,lookup_device->function)!=devfn)return NULL;
  1237	   659	    68	 lookup_gets++;return pci_dev_get(lookup_device);
  1238	   660	    69	}
  1239	   661	    70	static int pci_read_config_dword(struct pci_dev*p,unsigned int offset,u32*value){
  1240	   662	    71	 assert(p==lookup_device&&offset<=0xffc&&!(offset&3));config_reads++;
  1241	   663	    72	 *value=config_read_error?UINT32_MAX:config_space[offset/4];return config_read_error;
  1242	   664	    73	}
  1243	   665	    74	static unsigned long pci_resource_flags(struct pci_dev*p,int bar){(void)bar;return p->flags;}
  1244	   666	    75	static resource_size_t pci_resource_start(struct pci_dev*p,int bar){(void)bar;return p->start;}
  1245	   667	    76	static resource_size_t pci_resource_len(struct pci_dev*p,int bar){(void)bar;return p->length;}
  1246	   668	    77	static int pci_enable_device_mem(struct pci_dev*p){if(fail_at==2)return -EIO;p->enables++;return 0;}
  1247	   669	    78	static void pci_disable_device(struct pci_dev*p){assert(p->enables);p->enables--;}
  1248	   670	    79	static int pci_request_region(struct pci_dev*p,int bar,const char*name){(void)bar;(void)name;if(fail_at==3||p->region)return -EBUSY;p->region=1;return 0;}
  1249	   671	    80	static void pci_release_region(struct pci_dev*p,int bar){(void)bar;assert(p->region);p->region=0;}
  1250	   672	    81	static void*pci_iomap(struct pci_dev*p,int bar,int length){(void)bar;(void)length;if(fail_at==4)return NULL;p->mappings++;return mmio;}
  1251	   673	    82	/* A partial mapping of one BAR; the mock has a single window. */
  1252	   674	
  1253	   675	exec
  1254	   676	/bin/bash -lc "python3 -B - <<'PY'
  1255	   677	import runpy, io, json, contextlib
  1256	   678	from pathlib import Path
  1257	   679	from unittest.mock import Mock
  1258	   680	p=runpy.run_path('tools/blackwell/vfio_gb202_plan.py')
  1259	   681	def verdict(text, rc='0'):
  1260	   682	    l,r=Mock(spec=Path),Mock(spec=Path)
  1261	   683	    l.is_file.return_value=True
  1262	   684	    l.read_text.return_value=text
  1263	   685	    r.read_text.return_value=rc
  1264	   686	    with contextlib.redirect_stdout(io.StringIO()) as out:
  1265	   687	        p['score'](l,r)
  1266	   688	    return json.loads(out.getvalue())['verdict']
  1267	   689	t=runpy.run_path('tools/blackwell/test_vfio_score.py')
  1268	   690	t['main'].__globals__['verdict']=verdict
  1269	   691	assert t['main']()==0
  1270	   692	base=t['PASS_LOG'].read_text().replace('\\r','')
  1271	   693	for marker in ['NO_GPU','NO_NODE','INSMOD_FAIL']:
  1272	   694	    print(marker,verdict(base+'GB202_R595_'+marker+'\\n'))
  1273	   695	for b in ['００００:00:03.0','000a:00:03.0','0000:00:03.٠','0000:00:20.0','0000:00:03.8']:
  1274	   696	    print(repr(b),verdict(base.replace('0000:00:03.0',b)))
  1275	   697	stage=[l for l in base.splitlines() if l.endswith(('47530001 00000002','47530001 00000003'))][:2]
  1276	   698	trim='\\n'.join(l for l in base.splitlines() if l not in stage)
  1277	   699	def inject(text,token,lines):
  1278	   700	    return text.replace(token,'\\n'.join(lines+[token]),1)
  1279	   701	replayed=inject(inject(trim,'GB202_R595_ATTEMPT_START',stage),'GB202_R595_ATTEMPT_PASS',stage)
  1280	   702	print('pre-START stages with only replay in window',verdict(replayed))
  1281	   703	rev=inject(trim,'GB202_R595_ATTEMPT_PASS',stage[::-1])
  1282	   704	print('only records in reverse line order',verdict(rev))
  1283	   705	print('stage3 equal time',verdict(base.replace('4.936220','3.660162')))
  1284	   706	print('stage3 with lower timestamp',verdict(base.replace('4.936220','1.660162')))
  1285	   707	PY" in /mnt/6tb/nvdriver
  1286	   708	 succeeded in 0ms:
  1287	   709	ok  attempt 4 as captured: PASS (want PASS)
  1288	   710	ok  attempt 4, QEMU rc 124: FAIL (want FAIL)
  1289	   711	ok  FAIL appended to the splitting printk: FAIL (want FAIL)
  1290	   712	ok  FAIL behind a stray prefix: FAIL (want FAIL)
  1291	   713	ok  second open result split after GB202_: FAIL (want FAIL)
  1292	   714	ok  open and PASS before START: FAIL (want FAIL)
  1293	   715	ok  stage notes quoted by another driver: FAIL (want FAIL)
  1294	   716	ok  contradictory module digests: FAIL (want FAIL)
  1295	   717	ok  FAIL split after G: FAIL (want FAIL)
  1296	   718	ok  FAIL split after GB20: FAIL (want FAIL)
  1297	   719	ok  NO_NODE present: FAIL (want FAIL)
  1298	   720	ok  INSMOD_FAIL present: FAIL (want FAIL)
  1299	   721	NO_GPU FAIL
  1300	   722	NO_NODE FAIL
  1301	   723	INSMOD_FAIL FAIL
  1302	   724	'００００:00:03.0' PASS
  1303	   725	'000a:00:03.0' FAIL
  1304	   726	'0000:00:03.٠' PASS
  1305	   727	'0000:00:20.0' FAIL
  1306	   728	'0000:00:03.8' FAIL
  1307	   729	pre-START stages with only replay in window PASS
  1308	   730	only records in reverse line order PASS
  1309	   731	stage3 equal time FAIL
  1310	   732	stage3 with lower timestamp FAIL
  1311	   733	
  1312	   734	web search: 'pci_enable_ats' in https://raw.githubusercontent.com/torvalds/linux/v7.0/drivers/iommu/intel/iommu.c
  1313	   735	web search: 
  1314	   736	exec
  1315	   737	/bin/bash -lc "ls reports | grep -Ei 'host|lspci|vfio|config|preflight|2bb1|iommu' | head -65; ls target/vm-gb202 | head -60; nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '24,32p'; nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | head -27" in /mnt/6tb/nvdriver
  1316	   738	 succeeded in 0ms:
  1317	   739	adapter-power-pci-host.log
  1318	   740	adapter-power-qemu-iommu.log
  1319	   741	adapter-timeout-qemu-iommu.log
  1320	   742	blackwell-rtxpro6000-bench-stock595-iommu-pt-contended.json
  1321	   743	blackwell-rtxpro6000-bench-stock595-iommu-pt-run1-contended.json
  1322	   744	blackwell-rtxpro6000-bench-stock595-iommu-pt-run1.json
  1323	   745	blackwell-rtxpro6000-bench-stock595-iommu-pt-run2-contended.json
  1324	   746	blackwell-rtxpro6000-bench-stock595-iommu-pt-run2.json
  1325	   747	blackwell-rtxpro6000-bench-stock595-iommu-pt-run3-contended.json
  1326	   748	blackwell-rtxpro6000-bench-stock595-iommu-pt-run3.json
  1327	   749	blackwell-rtxpro6000-bench-stock595-iommu-pt.json
  1328	   750	blackwell-rtxpro6000-hymt3-stock595-iommu-pt-contended.json
  1329	   751	blackwell-rtxpro6000-hymt3-stock595-iommu-pt.json
  1330	   752	blackwell-rtxpro6000-iommu-pt-comparison-contended.md
  1331	   753	blackwell-rtxpro6000-iommu-pt-comparison.md
  1332	   754	cold-msi-host.log
  1333	   755	cold-msi-qemu-iommu.log
  1334	   756	cold-pci-irq-host.log
  1335	   757	cold-pci-irq-qemu-iommu.log
  1336	   758	device-software-boot-host.log
  1337	   759	device-software-boot-qemu-iommu.log
  1338	   760	device-software-host-tests.log
  1339	   761	device-software-qemu-iommu.log
  1340	   762	direct-bringup-qemu-iommu.log
  1341	   763	fault-default-dma-host.log
  1342	   764	fault-owner-all-host.log
  1343	   765	fault-owner-dma-host.log
  1344	   766	fault-words-dma-host.log
  1345	   767	fault-words-host.log
  1346	   768	fault-words-vm-iommu.log
  1347	   769	fecs-mailbox-host.log
  1348	   770	gpu-bar0-metadata-host.log
  1349	   771	gpu-instances-host-final.log
  1350	   772	gpu-instances-host.log
  1351	   773	gpu-lifetime-review-host-tests.log
  1352	   774	gpu-operation-host.log
  1353	   775	gpu-operation-vm-iommu.log
  1354	   776	gpu-pci-bar0-vm-iommu.log
  1355	   777	gpu-pci-identity-host-final.log
  1356	   778	gpu-pci-identity-host.log
  1357	   779	gpu-pci-identity-vm-iommu.log
  1358	   780	gpu-pf-rom-acpi-host-tests.log
  1359	   781	gpu-pf-rom-cached-source-host-tests.log
  1360	   782	gpu-pf-rom-capture-host-tests.log
  1361	   783	gpu-pf-rom-cpu-u32-host-tests.log
  1362	   784	gpu-pf-rom-fwcopy-host-tests.log
  1363	   785	gpu-pf-rom-linux-registry-host-tests.log
  1364	   786	gpu-pf-rom-prom-host-tests.log
  1365	   787	gpu-pf-rom-source-host-tests.log
  1366	   788	gpu-pf-rom-supplied-host-tests.log
  1367	   789	gpu-pf-rom-tail-host-tests.log
  1368	   790	gpu-register-access-host.log
  1369	   791	gpu-register-access-vm-iommu.log
  1370	   792	gpu-registry-all-host.log
  1371	   793	gpu-registry-host-final.log
  1372	   794	gpu-registry-host.log
  1373	   795	gpu-registry-vm-iommu-final.log
  1374	   796	gpu-registry-vm-iommu.log
  1375	   797	gpu-stage-host.log
  1376	   798	gpu-stage-qemu-iommu.log
  1377	   799	gr-images-host.log
  1378	   800	gr-images-wpr-dma-host.log
  1379	   801	gr-netlist-host.log
  1380	   802	gv100-cold-pmc-host.log
  1381	   803	gv100-cold-pmc-qemu-iommu.log
  1382	   804	audit-report.json
  1383	   805	audit.json
  1384	   806	audit.txt
  1385	   807	firmware.sha256
  1386	   808	gate
  1387	   809	initramfs.cpio.gz
  1388	   810	level
  1389	   811	module.sha256
  1390	   812	qemu.rc
  1391	   813	root
  1392	   814	    24	
  1393	   815	    25	ROOT = Path(__file__).resolve().parents[2]
  1394	   816	    26	GPU = "0000:01:00.0"
  1395	   817	    27	FW = Path("/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
  1396	   818	    28	# The whole IOMMU group as recorded on this workstation: GPU + its HDA function.
  1397	   819	    29	EXPECTED_GROUP = {"0000:01:00.0": "0x10de:0x2bb1", "0000:01:00.1": "0x10de:0x22e8"}
  1398	   820	    30	ARCHIVE = ROOT / "target/vm-gb202/initramfs.cpio.gz"
  1399	   821	    31	
  1400	   822	    32	
  1401	   823	     1	# GB202 R595 attempt 4: analysis (2026-12-04) — PASS
  1402	   824	     2	
  1403	   825	     3	This is the first time **our Rust driver brought GSP-RM 595.99.02 up on a real GB202** (RTX PRO 6000
  1404	   826	     4	Blackwell, 10de:2bb1) and unloaded it cleanly.
  1405	   827	     5	
  1406	   828	     6	**Run:**
  1407	   829	     7	- Approved at 13:59 JST. The operator ran `run-attempt.sh`.
  1408	   830	     8	- Module `f06c3e79…`, gate 1, `bringup=1`: the attempt-3 build plus the FB hub sysmem-flush fix.
  1409	   831	     9	- Same VFIO q35 guest as before.
  1410	   832	    10	
  1411	   833	    11	**Logs:**
  1412	   834	    12	- This run: `reports/blackwell-gb202-r595-attempt-4-serial.log`
  1413	   835	    13	- Attempts 1–3: `reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log`
  1414	   836	    14	
  1415	   837	    15	**Verdict:** `vfio_gb202_plan.py --score` reports **PASS**: QEMU rc 0, `GB202_R595_OPEN_RC=0`, the
  1416	   838	    16	stage-3 note, and `GB202_R595_ATTEMPT_PASS`.
  1417	   839	    17	
  1418	   840	    18	## Timeline (guest clock, decoded with `tools/blackwell/decode_r595_notes.py`)
  1419	   841	    19	
  1420	   842	    20	| t (s) | Note | Meaning |
  1421	   843	    21	|---|---|---|
  1422	   844	    22	| 0.450 | `47530002 9`, `47530001 1` | GB20x family; R595 boot entered |
  1423	   845	    23	| 0.492 | `47530003 0457f7f0` | Firmware image byte count (72,875,504). It matches the archived 595.99.02 `gsp_ga10x.bin`, whose digest preflight checked |
  1424	   846	    24	| 3.657 | `47530008/09 0/0` | FB hub sysmem-flush pair at admission is the reset value, as required |
  1425	   847	    25	| 3.657 | `4753000a/0b 01148000/0` | Flush pair programmed. The single readback matches the flush page bus address `0x01148000` |
  1426	   848	    26	| 3.660 | `47530001 2` | Staging done, WPR meta written; FSP COT, GSP-FMC and GSP-RM start follow |
  1427	   849	    27	| 4.760 | `47530023 00002d03` | **INIT_DONE accepted** (result 0). `SET_GUEST_SYSTEM_INFO` answered, version 0x2d.03 |
  1428	   850	
  1429	   851	web search: 'pci_enable_ats(' in https://raw.githubusercontent.com/torvalds/linux/v7.0/drivers/pci/ats.c
  1430	   852	codex
  1431	   853	| Severity | Finding | Evidence (file:line) | Fix |
  1432	   854	|---|---|---|---|
  1433	   855	| High | **Stale stage records score PASS.** I moved both stages before START and left only their identical `dmesg` replay between START and PASS. The timestamps still compare in order, so the scorer accepts an attempt with no fresh stage events. | [Scorer:269](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:269), [guest replay:65](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:65) | Capture a kernel-log sequence boundary at START and use only newer records for the guest verdict and scorer. |
  1434	   856	| Medium | **An invalid BDF scores PASS.** Replacing the domain with four full-width zeros (`００００:00:03.0`) still passed. Conversely, valid ASCII domain `000a` failed. | [Note grammar:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [BDF check:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275) | Use `[0-9a-f]{4}` for the domain and `[0-7]` for the function. |
  1435	   857	| Medium | **A late clear can still succeed.** `sampled` is taken before the PCI config read. A read begun at 99 ms that returns clear at 101 ms passes the 100 ms deadline. The mock advances time only during sleep. | [Poll:313](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:313), [success check:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [mock clock:31](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:31) | Sample time immediately after the read. Add a mock read that crosses the deadline and must return `-EBUSY`. |
  1436	   858	| High | **The DMA argument is conditional, but its premises remain unverified for this setup.** The capture establishes a 256-byte guest config view. Physical ATS/PRI state and the traffic class of the GPU’s posted writes remain unverified. Both functions share a VFIO group, so an unbound HDA driver alone does not establish DMA isolation. Attempt 4 also predates the drain. | [Drain claim:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [config length:475](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:475), [group membership:28](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:28), [VFIO group semantics](https://www.kernel.org/doc/html/latest/driver-api/vfio.html) | State TC0, HDA quiescence, and physical ATS/PRI state as assumptions until supported by endpoint and host evidence. |
  1437	   859	| Verified | All 12 fixtures returned their expected verdicts in memory. All three terminal failure markers failed individually. Repair requires the full prefix and a nonempty remainder, and the guest sets `dmesg -n 1` before START. | [Fixtures:35](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:35), [repair:227](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:227), [terminal markers:248](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:248), [guest init:43](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:43) | None for these checks. |
  1438	   860	
  1439	   861	OPEN
  1440	   862	tokens used
  1441	   863	46,306
  1442	   864	| Severity | Finding | Evidence (file:line) | Fix |
  1443	   865	|---|---|---|---|
  1444	   866	| High | **Stale stage records score PASS.** I moved both stages before START and left only their identical `dmesg` replay between START and PASS. The timestamps still compare in order, so the scorer accepts an attempt with no fresh stage events. | [Scorer:269](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:269), [guest replay:65](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:65) | Capture a kernel-log sequence boundary at START and use only newer records for the guest verdict and scorer. |
  1445	   867	| Medium | **An invalid BDF scores PASS.** Replacing the domain with four full-width zeros (`００００:00:03.0`) still passed. Conversely, valid ASCII domain `000a` failed. | [Note grammar:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [BDF check:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275) | Use `[0-9a-f]{4}` for the domain and `[0-7]` for the function. |
  1446	   868	| Medium | **A late clear can still succeed.** `sampled` is taken before the PCI config read. A read begun at 99 ms that returns clear at 101 ms passes the 100 ms deadline. The mock advances time only during sleep. | [Poll:313](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:313), [success check:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [mock clock:31](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:31) | Sample time immediately after the read. Add a mock read that crosses the deadline and must return `-EBUSY`. |
  1447	   869	| High | **The DMA argument is conditional, but its premises remain unverified for this setup.** The capture establishes a 256-byte guest config view. Physical ATS/PRI state and the traffic class of the GPU’s posted writes remain unverified. Both functions share a VFIO group, so an unbound HDA driver alone does not establish DMA isolation. Attempt 4 also predates the drain. | [Drain claim:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [config length:475](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:475), [group membership:28](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:28), [VFIO group semantics](https://www.kernel.org/doc/html/latest/driver-api/vfio.html) | State TC0, HDA quiescence, and physical ATS/PRI state as assumptions until supported by endpoint and host evidence. |
  1448	   870	| Verified | All 12 fixtures returned their expected verdicts in memory. All three terminal failure markers failed individually. Repair requires the full prefix and a nonempty remainder, and the guest sets `dmesg -n 1` before START. | [Fixtures:35](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:35), [repair:227](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:227), [terminal markers:248](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:248), [guest init:43](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:43) | None for these checks. |
  1449	   871	
  1450	   872	OPEN
  1451	
  1452	exec
  1453	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
  1454	 succeeded in 0ms:
  1455	     1	#!/usr/bin/env python3
  1456	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
  1457	     3	
  1458	     4	    python3 tools/blackwell/test_vfio_score.py
  1459	     5	
  1460	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
  1461	     7	"""
  1462	     8	from __future__ import annotations
  1463	     9	
  1464	    10	import json
  1465	    11	import subprocess
  1466	    12	import sys
  1467	    13	import tempfile
  1468	    14	from pathlib import Path
  1469	    15	
  1470	    16	ROOT = Path(__file__).resolve().parents[2]
  1471	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
  1472	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
  1473	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  1474	    20	
  1475	    21	
  1476	    22	def verdict(text: str, rc: str = "0") -> str:
  1477	    23	    with tempfile.TemporaryDirectory() as d:
  1478	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
  1479	    25	        log.write_text(text)
  1480	    26	        rcf.write_text(rc + "\n")
  1481	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
  1482	    28	                             capture_output=True, text=True).stdout
  1483	    29	        return json.loads(out)["verdict"]
  1484	    30	
  1485	    31	
  1486	    32	def stale_stages(base: str) -> str:
  1487	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
  1488	    34	    lines = base.split("\n")
  1489	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  1490	    36	    moved = []
  1491	    37	    for stage in ("00000002", "00000003"):
  1492	    38	        for k in range(start + 1, len(lines)):
  1493	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
  1494	    40	                moved.append(lines.pop(k))
  1495	    41	                break
  1496	    42	    return "\n".join(lines[:start] + moved + lines[start:])
  1497	    43	
  1498	    44	
  1499	    45	def main() -> int:
  1500	    46	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
  1501	    47	    assert base.count(SPLIT) == 1
  1502	    48	    cases = {
  1503	    49	        "attempt 4 as captured": (base, "PASS"),
  1504	    50	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
  1505	    51	        "FAIL appended to the splitting printk": (
  1506	    52	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  1507	    53	        "FAIL behind a stray prefix": (
  1508	    54	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  1509	    55	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
  1510	    56	            "FAIL"),
  1511	    57	        "second open result split after GB202_": (
  1512	    58	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  1513	    59	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  1514	    60	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  1515	    61	        "open and PASS before START": (
  1516	    62	            base.replace("GB202_R595_ATTEMPT_START level=1",
  1517	    63	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
  1518	    64	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
  1519	    65	        "stage notes quoted by another driver": (
  1520	    66	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
  1521	    67	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
  1522	    68	            "FAIL"),
  1523	    69	        "contradictory module digests": (
  1524	    70	            base.replace("GB202_R595_ATTEMPT_START level=1",
  1525	    71	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
  1526	    72	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
  1527	    73	        "FAIL split after G": (
  1528	    74	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
  1529	    75	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  1530	    76	        "FAIL split after GB20": (
  1531	    77	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
  1532	    78	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
  1533	    79	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  1534	    80	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  1535	    81	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  1536	    82	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  1537	    83	        "stage records moved before START (replay only after)": (
  1538	    84	            stale_stages(base), "FAIL"),
  1539	    85	        "full-width domain digits in the BDF": (
  1540	    86	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
  1541	    87	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
  1542	    88	    }
  1543	    89	    bad = 0
  1544	    90	    for name, case in cases.items():
  1545	    91	        text, want = case[0], case[1]
  1546	    92	        got = verdict(text, case[2] if len(case) > 2 else "0")
  1547	    93	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
  1548	    94	        bad += got != want
  1549	    95	    return 1 if bad else 0
  1550	    96	
  1551	    97	
  1552	    98	if __name__ == "__main__":
  1553	    99	    sys.exit(main())
  1554	
  1555	exec
  1556	/bin/bash -lc "nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '37,105p'" in /mnt/6tb/nvdriver
  1557	 succeeded in 0ms:
  1558	    37	/bin/busybox --install -s /bin
  1559	    38	mount -t proc proc /proc
  1560	    39	mount -t sysfs sysfs /sys
  1561	    40	mount -t devtmpfs devtmpfs /dev
  1562	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  1563	    42	# The bring-up notes still reach the log through the dmesg replay below.
  1564	    43	dmesg -n 1
  1565	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  1566	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  1567	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  1568	    47	# Freshness boundary for the scorer: kernel records of this attempt are newer than this.
  1569	    48	echo GB202_R595_START_UPTIME=\$(cut -d' ' -f1 /proc/uptime)
  1570	    49	verdict=FAIL
  1571	    50	bdf=""
  1572	    51	for d in /sys/bus/pci/devices/*; do
  1573	    52	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  1574	    53	done
  1575	    54	if [ -z "\$bdf" ]; then
  1576	    55	    echo GB202_R595_NO_GPU
  1577	    56	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  1578	    57	    node=/dev/nvidia-rs-\$bdf
  1579	    58	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  1580	    59	    if [ -c \$node ]; then
  1581	    60	        # The single first-open; its result is reported, never retried.
  1582	    61	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  1583	    62	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  1584	    63	        echo GB202_R595_CONFIG_BEGIN
  1585	    64	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  1586	    65	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  1587	    66	        echo GB202_R595_CONFIG_END
  1588	    67	        dmesg | grep "bringup note 4753" || true
  1589	    68	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  1590	    69	        # Literal match (-F): the BDF's dots are not wildcards.
  1591	    70	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  1592	    71	            verdict=PASS
  1593	    72	        fi
  1594	    73	    else
  1595	    74	        echo GB202_R595_NO_NODE
  1596	    75	        dmesg | grep "bringup note 4753" || true
  1597	    76	    fi
  1598	    77	else
  1599	    78	    echo GB202_R595_INSMOD_FAIL
  1600	    79	fi
  1601	    80	echo GB202_R595_ATTEMPT_\$verdict
  1602	    81	sync
  1603	    82	poweroff -f
  1604	    83	INIT
  1605	    84	chmod +x "$FS/init"
  1606	    85	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  1607	    86	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  1608	    87	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  1609	    88	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  1610	    89	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  1611	    90	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  1612	    91	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  1613	    92	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  1614	    93	echo "${GATE:-0}" > "$OUT/gate"
  1615	    94	echo "$LEVEL" > "$OUT/level"
  1616	    95	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
  1617	    96	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
  1618	    97	# tracked copy in reports/ is restored afterwards (the gate owns that file).
  1619	    98	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
  1620	    99	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
  1621	   100	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
  1622	   101	    # there (committed or locally edited) and put it back afterwards.
  1623	   102	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
  1624	   103	    SAVED="$OUT/report.saved"
  1625	   104	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
  1626	   105	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
  1627	
  1628	exec
  1629	/bin/bash -lc "rg -n 'pending|deadline|slow|drain|ktime|delay' src/nvidia/kernel/{pci-fixtures.c,pci_mock.h}" in /mnt/6tb/nvdriver
  1630	exec
  1631	/bin/bash -lc "nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | sed -n '74,132p'" in /mnt/6tb/nvdriver
  1632	 exited 127 in 0ms:
  1633	/bin/bash: line 1: rg: command not found
  1634	
  1635	 succeeded in 0ms:
  1636	    74	- removes a kernel message that starts mid-line, which rejoins the guest line.
  1637	    75	
  1638	    76	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
  1639	    77	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
  1640	    78	
  1641	    79	## Teardown hardening after the PASS (Codex round 31)
  1642	    80	
  1643	    81	- **Scorer.** The rejoin is now limited to a line that starts with a guest marker fragment. Every
  1644	    82	  marker is counted wherever it appears: exactly one START, open result, PASS, and no FAIL. The
  1645	    83	  stage-3 note must come from `nvidia_rs` on the same BDF as the stage-2 note before it. Newer
  1646	    84	  archives print the loaded module's digest, which is checked against the archived one.
  1647	    85	  Adversarial fixtures (a FAIL behind a stray prefix, a second open result) now score FAIL.
  1648	    86	- **DMA.** On every Release, the teardown now runs in this order:
  1649	    87	  1. Clear bus mastering, verified by config readback. A failure parks (`dead0004`).
  1650	    88	  2. Wait, against a monotonic 100 ms deadline, until Device Status Transactions Pending
  1651	    89	     (GB20x config 0x68 bit 21) is clear. Otherwise park (`dead0007`).
  1652	    90	  3. Restore the flush pair to 0/0, verified (`dead0006` on failure).
  1653	    91	  4. Free the pages.
  1654	    92	
  1655	    93	  What this establishes, and what it assumes (Codex rounds 33–34):
  1656	    94	  - **Established.** The BME clear is confirmed by readback. Transactions Pending is observed
  1657	    95	    clear before a monotonic deadline; non-posted requests are what it covers.
  1658	    96	  - **Assumed, not yet evidenced on this setup.**
  1659	    97	    - The GPU's posted writes use TC0, so the BME readback completion orders them.
  1660	    98	    - The HDA function 01:00.1, which shares the VFIO group, issues no DMA to these buffers. It
  1661	    99	      has no guest driver, but that alone is not isolation.
  1662	   100	    - Physical ATS/PRI is disabled. The guest sees only 256 bytes of config space, which says
  1663	   101	      nothing about the host-side endpoint state.
  1664	   102	
  1665	   103	  These need endpoint and host evidence before the drain counts as proven.
  1666	   104	  Bare metal and live sessions need these re-established. Attempt 4's own teardown predates
  1667	   105	  this and left BME on (post-open command word `0x0107`); the capture shows no harm.
  1668	   106	- **Console.** The guest now sets `dmesg -n 1`, so kernel messages no longer interleave with
  1669	   107	  marker lines. Notes still reach the log through the dmesg replay. The guest also prints
  1670	   108	  `START_UPTIME`, and the scorer counts only stage records newer than it. Legacy logs without
  1671	   109	  that marker need both the live copy and the replay after START. The scorer additionally:
  1672	   110	  - rejects any split or partial marker;
  1673	   111	  - treats `NO_GPU`, `NO_NODE` and `INSMOD_FAIL` as failures;
  1674	   112	  - requires stage 2 before stage 3 by timestamp, on a valid BDF.
  1675	   113	
  1676	   114	  `tools/blackwell/test_vfio_score.py` holds 14 adversarial fixtures.
  1677	   115	
  1678	   116	## GPU state and safe return
  1679	   117	
  1680	   118	GSP-RM was unloaded and halted, and every buffer was released after the flush pair was restored.
  1681	   119	This is the cleanest end state of any run so far. Return the GPU by the usual procedure: reset
  1682	   120	while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
  1683	   121	
  1684	   122	## What this does not yet cover (the driver is not complete)
  1685	   123	
  1686	   124	- **Bring-up levels 2–8 on GB202 R595,** and the live R595 session (level ≥ 9). The live session
  1687	   125	  is gated off: the forwarding layer, session lock and teardown need finishing, and so does the
  1688	   126	  flush-pair handover for it (Codex round 28, S6).
  1689	   127	- **Bare-metal parity:**
  1690	   128	  - real ACPI data;
  1691	   129	  - chipset tables;
  1692	   130	  - the window-channel flag on display-less SKUs;
  1693	   131	  - PCIe Device Control and LTR. The config dumps from both guests are available for comparison.
  1694	   132	- **Repeatability:** one PASS is one sample.
  1695	
  1696	exec
  1697	/bin/bash -lc "rg -n 'ATTEMPT_|OPEN_RC|47530001 0000000[23]|CONFIG_(BEGIN|END)' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
  1698	 exited 127 in 0ms:
  1699	/bin/bash: line 1: rg: command not found
  1700	
  1701	exec
  1702	/bin/bash -lc "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '285,342p'" in /mnt/6tb/nvdriver
  1703	 succeeded in 0ms:
  1704	   285	    else {
  1705	   286	        u16 cmd = 0;
  1706	   287	        if (enable) pci_set_master(p->pdev);
  1707	   288	        else pci_clear_master(p->pdev);
  1708	   289	        /* Read the command register back: success means the device now reports the
  1709	   290	         * requested Bus Master Enable state (a dead device reads all ones). */
  1710	   291	        if (pci_read_config_word(p->pdev, PCI_COMMAND, &cmd) || cmd == 0xffff ||
  1711	   292	            !!(cmd & PCI_COMMAND_MASTER) != !!enable)
  1712	   293	            error = -EIO;
  1713	   294	    }
  1714	   295	    mutex_unlock(&p->access);
  1715	   296	    return error;
  1716	   297	}
  1717	   298	/* After Bus Master Enable was cleared: wait until the GB20x function reports no
  1718	   299	 * outstanding non-posted requests (Device Status Transactions Pending, the fixed
  1719	   300	 * NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS dword at 0x68, bit 21). Posted writes it issued
  1720	   301	 * earlier are already ordered ahead of the BME readback's completion (a completion may not
  1721	   302	 * pass a posted request). 0 when idle, -EBUSY when still pending after `timeout_us`,
  1722	   303	 * -EIO for an unreadable or dead function. */
  1723	   304	int nv_rs_pci_wait_no_pending(struct nv_rs_pci *p, u32 timeout_us)
  1724	   305	{
  1725	   306	    u32 v = 0;
  1726	   307	    int error = -EBUSY;
  1727	   308	    /* Monotonic deadline: idle must be observed by expiry (a clear seen later fails). */
  1728	   309	    u64 deadline = ktime_get_ns() + (u64)timeout_us * NSEC_PER_USEC;
  1729	   310	    if (!p) return -EINVAL;
  1730	   311	    mutex_lock(&p->access);
  1731	   312	    for (;;) {
  1732	   313	        u64 sampled;
  1733	   314	        if (nv_rs_pci_is_removed(p) || pci_read_config_dword(p->pdev, 0x68, &v) ||
  1734	   315	            v == 0xffffffff) {
  1735	   316	            error = -EIO;
  1736	   317	            break;
  1737	   318	        }
  1738	   319	        /* After the read: a clear that only arrived past the deadline does not count. */
  1739	   320	        sampled = ktime_get_ns();
  1740	   321	        if (!(v & (1u << 21))) {
  1741	   322	            error = sampled <= deadline ? 0 : -EBUSY;
  1742	   323	            break;
  1743	   324	        }
  1744	   325	        if (ktime_get_ns() > deadline)
  1745	   326	            break;
  1746	   327	        usleep_range(10, 20);
  1747	   328	    }
  1748	   329	    mutex_unlock(&p->access);
  1749	   330	    return error;
  1750	   331	}
  1751	   332	int nv_rs_pci_function_present(struct nv_rs_pci *p, u32 domain, u32 bus,
  1752	   333	                               u32 slot, u32 function, bool *present)
  1753	   334	{
  1754	   335	    struct pci_dev *target;
  1755	   336	    int error = 0;
  1756	   337	    if (!present) return -EINVAL;
  1757	   338	    *present = false;
  1758	   339	    /* Linux takes a signed int domain, an 8-bit bus and PCI_DEVFN(slot,fn).
  1759	   340	     * Validate before casts/macros: malformed addresses must never alias a BDF. */
  1760	   341	    if (!p || domain > INT_MAX || bus > 255 || slot > 31 || function > 7)
  1761	   342	        return -EINVAL;
  1762	
  1763	exec
  1764	/bin/bash -lc "rg --files --hidden --no-ignore target | rg 'pci-fixtures|pci_fixtures|test_pci_adapter' | head -50" in /mnt/6tb/nvdriver
  1765	 succeeded in 0ms:
  1766	/bin/bash: line 1: rg: command not found
  1767	/bin/bash: line 1: rg: command not found
  1768	
  1769	exec
  1770	/bin/bash -lc "grep -anE 'ATTEMPT_|OPEN_RC|47530001 0000000[23]|CONFIG_(BEGIN|END)|GB202_R595_OPEN_' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
  1771	 succeeded in 0ms:
  1772	439:GB202_R595_ATTEMPT_START level=1
  1773	452:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  1774	459:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  1775	460:GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  1776	462:GB202_R595_CONFIG_BEGIN
  1777	476:GB202_R595_CONFIG_END
  1778	484:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  1779	491:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  1780	493:GB202_R595_ATTEMPT_PASS
  1781	
  1782	exec
  1783	/bin/bash -lc 'type -P tcc; type -P clang; type -P lli; ls /usr/bin/lli*' in /mnt/6tb/nvdriver
  1784	 exited 2 in 0ms:
  1785	ls: cannot access '/usr/bin/lli*': No such file or directory
  1786	
  1787	exec
  1788	/bin/bash -lc "grep -nEi 'pending|deadline|slow|drain|ktime|delay|clock' src/nvidia/kernel/{pci-fixtures.c,pci_mock.h}" in /mnt/6tb/nvdriver
  1789	 succeeded in 0ms:
  1790	src/nvidia/kernel/pci-fixtures.c:73: /* Drain wait: Transactions Pending (0x68 bit 21) clear -> 0; stuck -> -EBUSY by the
  1791	src/nvidia/kernel/pci-fixtures.c:74:  * deadline; a read that returns clear only after the deadline -> -EBUSY. */
  1792	src/nvidia/kernel/pci-fixtures.c:76: config_space[0x68/4]=0;CHECK(!nv_rs_pci_wait_no_pending(lease,100));
  1793	src/nvidia/kernel/pci-fixtures.c:77: config_space[0x68/4]=1u<<21;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
  1794	src/nvidia/kernel/pci-fixtures.c:78: config_space[0x68/4]=0;nv_rs_mock_config_read_ns=200000;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
  1795	src/nvidia/kernel/pci-fixtures.c:79: nv_rs_mock_config_read_ns=0;config_read_error=1;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EIO);config_read_error=0;lookup_device=NULL;p.bme_stuck=true;CHECK(!nv_rs_pci_bus_master(lease,true));CHECK(nv_rs_pci_bus_master(lease,false)==-EIO&&p.master);p.bme_stuck=false;CHECK(!nv_rs_pci_bus_master(lease,true)&&p.master);CHECK(nv_rs_pci_get(lease));nv_rs_pci_mark_removed(lease);CHECK(nv_rs_pci_is_removed(lease));CHECK(nv_rs_pci_read32(lease,0,&v)==-ENODEV);CHECK(nv_rs_pci_write32(lease,0,0)==-ENODEV);CHECK(nv_rs_pci_dma_acquire(lease,32)==-ENODEV);CHECK(nv_rs_pci_bus_master(lease,true)==-ENODEV);
  1796	src/nvidia/kernel/pci_mock.h:25:/* Time for the PCI drain wait (nv_rs_pci_wait_no_pending): a monotonic counter that the
  1797	src/nvidia/kernel/pci_mock.h:26: * mock sleep advances, so deadlines expire deterministically in tests. */
  1798	src/nvidia/kernel/pci_mock.h:31:/* Simulated duration of one config read (a slow read can cross a deadline). */
  1799	src/nvidia/kernel/pci_mock.h:33:static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
  1800	
  1801	exec
  1802	/bin/bash -lc 'head -40 src/nvidia/kernel/pci-fixtures.c; tail -40 src/nvidia/kernel/pci-fixtures.c' in /mnt/6tb/nvdriver
  1803	 succeeded in 0ms:
  1804	#define NV_RS_PCI_HOST_FIXTURE
  1805	#include "../../../kernel-open/nvidia/pci_adapter.c"
  1806	#include <stdio.h>
  1807	static struct pci_driver own={"nvidia_rs"},other={"nvidia"};
  1808	static unsigned int checks;
  1809	#define CHECK(v) do{assert(v);checks++;}while(0)
  1810	static struct pci_dev initial(void){struct pci_dev p={0};p.driver=&own;p.vendor=0x10de;p.class=0x030200;p.references=1;p.start=0x100000;p.length=sizeof mmio;p.flags=IORESOURCE_MEM;return p;}
  1811	static void clean(struct pci_dev*p){CHECK(p->references==1&&p->enables==0&&p->region==0&&p->mappings==0&&allocations==0);}
  1812	int main(void){
  1813	 struct pci_dev p=initial();struct nv_rs_pci *lease=(void*)1;current=&p;(void)current;
  1814	 p.driver=&other;CHECK(nv_rs_pci_open(&p,&lease)==-EPERM&&lease==NULL);clean(&p);
  1815	 p=initial();p.class=0x030100;CHECK(nv_rs_pci_open(&p,&lease)==-ENODEV);clean(&p);
  1816	 p=initial();p.length=0xa00;CHECK(nv_rs_pci_open(&p,&lease)==-ENXIO);clean(&p);
  1817	 for(fail_at=1;fail_at<=5;fail_at++){p=initial();lease=(void*)1;CHECK(nv_rs_pci_open(&p,&lease)!=0&&lease==NULL);clean(&p);}fail_at=0;
  1818	 p=initial();CHECK(!nv_rs_pci_open(&p,&lease));CHECK(p.references==2&&p.region&&p.enables==1&&p.mappings==1);CHECK(p.dev.mask==UINT32_MAX);
  1819	 struct pci_dev second=initial();
  1820	 struct nv_rs_pci *second_lease=NULL;
  1821	 CHECK(!nv_rs_pci_open(&second,&second_lease));
  1822	 unsigned long first_flags=nv_rs_pci_timer_irq_lock(lease);
  1823	 CHECK(lease->timer_irq.held&&!second_lease->timer_irq.held);
  1824	 unsigned long fifo_flags=nv_rs_pci_fifo_irq_lock(lease);
  1825	 CHECK(lease->fifo_irq.held&&!second_lease->fifo_irq.held);
  1826	 nv_rs_pci_fifo_irq_unlock(lease,fifo_flags);
  1827	 CHECK(!lease->fifo_irq.held&&lease->timer_irq.held);
  1828	 unsigned long second_flags=nv_rs_pci_timer_irq_lock(second_lease);
  1829	 nv_rs_pci_timer_irq_unlock(lease,first_flags);
  1830	 CHECK(!lease->timer_irq.held&&second_lease->timer_irq.held);
  1831	 nv_rs_pci_timer_irq_unlock(second_lease,second_flags);
  1832	 CHECK(!second_lease->timer_irq.held);
  1833	 nv_rs_pci_put(second_lease);
  1834	 CHECK(second.references==1&&!second.enables&&!second.region&&!second.mappings&&allocations==1);
  1835	 u64 mapped=1,physical=2,extent=3;
  1836	 CHECK(!nv_rs_pci_bar0_info(lease,&mapped,&physical,&extent));
  1837	 CHECK(mapped==(u64)(unsigned long)mmio&&physical==p.start&&extent==p.length);
  1838	 CHECK(mmio_reads==0&&mmio_writes==0);
  1839	 CHECK(nv_rs_pci_bar0_info(lease,NULL,&physical,&extent)==-EINVAL);
  1840	 CHECK(nv_rs_pci_bar0_info(NULL,&mapped,&physical,&extent)==-EINVAL);
  1841	 p.disconnected=true;CHECK(nv_rs_pci_bar0_info(lease,&mapped,&physical,&extent)==-ENODEV);p.disconnected=false;
  1842	 /* Lookup never acquires resources or changes another driver's device. */
  1843	 struct pci_dev target=initial();target.driver=&other;target.domain=0x12345;target.bus=255;target.slot=31;target.function=7;lookup_device=&target;
  1844	 target.disconnected=true;CHECK(!nv_rs_pci_function_present(lease,target.domain,target.bus,target.slot,target.function,&present)&&!present);CHECK(target.references==1&&lookup_gets==lookup_puts);target.disconnected=false;
  1845	 queries=lookup_calls;
  1846	 const u32 bad[][4]={{0x80000000u,0,0,0},{UINT32_MAX,0,0,0},{0,256,0,0},{0,0,32,0},{0,0,0,8}};
  1847	 for(unsigned int i=0;i<sizeof bad/sizeof bad[0];i++){present=true;CHECK(nv_rs_pci_function_present(lease,bad[i][0],bad[i][1],bad[i][2],bad[i][3],&present)==-EINVAL&&!present);}
  1848	 CHECK(lookup_calls==queries);CHECK(nv_rs_pci_function_present(lease,0,0,0,0,NULL)==-EINVAL);CHECK(nv_rs_pci_function_present(NULL,0,0,0,0,&present)==-EINVAL&&!present);
  1849	 target.domain=INT_MAX;CHECK(!nv_rs_pci_function_present(lease,target.domain,target.bus,target.slot,target.function,&present)&&present);CHECK(target.references==1&&lookup_gets==lookup_puts);
  1850	 /* Config reads are separate from presence and preserve absent/error values. */
  1851	 u32 cfg=0;config_space[0xffc/4]=UINT32_MAX;
  1852	 CHECK(!nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0xffc,&cfg)&&cfg==UINT32_MAX);
  1853	 CHECK(target.references==1&&lookup_gets==lookup_puts&&config_reads==1);
  1854	 cfg=123;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,6,0,&cfg)==-ENOENT&&cfg==0);
  1855	 target.disconnected=true;cfg=123;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0,&cfg)==-ENODEV&&cfg==0);target.disconnected=false;
  1856	 config_read_error=0x86;cfg=123;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0,&cfg)==-EIO&&cfg==0);config_read_error=0;
  1857	 CHECK(target.references==1&&lookup_gets==lookup_puts);
  1858	 queries=lookup_calls;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,1,&cfg)==-EINVAL);CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0x1000,&cfg)==-ERANGE);
  1859	 for(unsigned int i=0;i<sizeof bad/sizeof bad[0];i++)CHECK(nv_rs_pci_read_config32(lease,bad[i][0],bad[i][1],bad[i][2],bad[i][3],0,&cfg)==-EINVAL);
  1860	 CHECK(lookup_calls==queries);CHECK(nv_rs_pci_read_config32(lease,0,0,0,0,0,NULL)==-EINVAL);
  1861	 CHECK(!mmio_reads&&!mmio_writes&&target.enables==0&&target.region==0&&target.mappings==0);
  1862	 /* Looking up our own owned device balances its extra temporary reference too. */
  1863	 lookup_device=&p;CHECK(!nv_rs_pci_function_present(lease,0,0,0,0,&present)&&present);CHECK(p.references==2);
  1864	 lookup_device=NULL;
  1865	 u32 v=0xabcdef;CHECK(nv_rs_pci_read32(lease,1,&v)==-EINVAL&&v==0xabcdef);CHECK(nv_rs_pci_read32(lease,sizeof mmio,&v)==-ERANGE);
  1866	 CHECK(!nv_rs_pci_write32(lease,4,0x12345678));CHECK(!nv_rs_pci_read32(lease,4,&v)&&v==0x12345678);CHECK(!nv_rs_pci_flush32(lease,4,&v));
  1867	 CHECK(!nv_rs_pci_dma_acquire(lease,48));CHECK(!nv_rs_pci_dma_acquire(lease,48));CHECK(nv_rs_pci_negotiate_dma(lease,32)==-EBUSY);CHECK(nv_rs_pci_dma_acquire(lease,32)==-EBUSY);CHECK(p.dev.mask==((1ULL<<48)-1));
  1868	 nv_rs_pci_dma_release(lease);CHECK(nv_rs_pci_negotiate_dma(lease,32)==-EBUSY);nv_rs_pci_dma_release(lease);CHECK(!nv_rs_pci_negotiate_dma(lease,32));
  1869	 CHECK(nv_rs_pci_negotiate_dma(lease,0)==-EINVAL);CHECK(nv_rs_pci_negotiate_dma(lease,65)==-EINVAL);
  1870	 CHECK(!nv_rs_pci_bus_master(lease,true)&&p.master);CHECK(!nv_rs_pci_bus_master(lease,false)&&!p.master);
  1871	 /* Drain wait: Transactions Pending (0x68 bit 21) clear -> 0; stuck -> -EBUSY by the
  1872	  * deadline; a read that returns clear only after the deadline -> -EBUSY. */
  1873	 lookup_device=&p;
  1874	 config_space[0x68/4]=0;CHECK(!nv_rs_pci_wait_no_pending(lease,100));
  1875	 config_space[0x68/4]=1u<<21;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
  1876	 config_space[0x68/4]=0;nv_rs_mock_config_read_ns=200000;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
  1877	 nv_rs_mock_config_read_ns=0;config_read_error=1;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EIO);config_read_error=0;lookup_device=NULL;p.bme_stuck=true;CHECK(!nv_rs_pci_bus_master(lease,true));CHECK(nv_rs_pci_bus_master(lease,false)==-EIO&&p.master);p.bme_stuck=false;CHECK(!nv_rs_pci_bus_master(lease,true)&&p.master);CHECK(nv_rs_pci_get(lease));nv_rs_pci_mark_removed(lease);CHECK(nv_rs_pci_is_removed(lease));CHECK(nv_rs_pci_read32(lease,0,&v)==-ENODEV);CHECK(nv_rs_pci_write32(lease,0,0)==-ENODEV);CHECK(nv_rs_pci_dma_acquire(lease,32)==-ENODEV);CHECK(nv_rs_pci_bus_master(lease,true)==-ENODEV);
  1878	 queries=lookup_calls;present=true;CHECK(nv_rs_pci_function_present(lease,0,0,0,0,&present)==-ENODEV&&!present&&lookup_calls==queries);
  1879	 mapped=11;physical=22;extent=33;CHECK(nv_rs_pci_bar0_info(lease,&mapped,&physical,&extent)==-ENODEV);
  1880	 CHECK(mapped==11&&physical==22&&extent==33);
  1881	 nv_rs_pci_put(lease);CHECK(p.references==2&&p.region==1);nv_rs_pci_put(lease);clean(&p);CHECK(!p.master);CHECK(warnings==0);
  1882	 printf("{\"production_pci_mock_checks\":%u,\"physical_device_access\":false}\n",checks);return 0;
  1883	}
  1884	
  1885	exec
  1886	/bin/bash -lc "find target -iname '*pci*fixture*' -o -iname '*pci*adapter*' | head -50" in /mnt/6tb/nvdriver
  1887	 succeeded in 0ms:
  1888	target/vm-module/pci_adapter.c
  1889	target/vm-module/.pci_adapter.o.cmd
  1890	target/vm-module/pci_adapter.o
  1891	target/vm-module/pci_adapter.h
  1892	
  1893	exec
  1894	/bin/bash -lc "nl -ba src/nvidia/kernel/pci_mock.h | sed -n '23,35p;70,79p'; ls /usr/src" in /mnt/6tb/nvdriver
  1895	 succeeded in 0ms:
  1896	    23	#define container_of(ptr,type,field) ((type*)((char*)(ptr)-offsetof(type,field)))
  1897	    24	struct mutex {int placeholder;};
  1898	    25	/* Time for the PCI drain wait (nv_rs_pci_wait_no_pending): a monotonic counter that the
  1899	    26	 * mock sleep advances, so deadlines expire deterministically in tests. */
  1900	    27	#ifndef NSEC_PER_USEC
  1901	    28	#define NSEC_PER_USEC 1000ULL
  1902	    29	#endif
  1903	    30	static unsigned long long nv_rs_mock_now_ns;
  1904	    31	/* Simulated duration of one config read (a slow read can cross a deadline). */
  1905	    32	static unsigned long long nv_rs_mock_config_read_ns;
  1906	    33	static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
  1907	    34	static void usleep_range(unsigned long lo,unsigned long hi){(void)hi;nv_rs_mock_now_ns+=lo*1000ULL;}
  1908	    35	static void mutex_init(struct mutex*m){(void)m;}
  1909	    70	 lookup_gets++;return pci_dev_get(lookup_device);
  1910	    71	}
  1911	    72	static int pci_read_config_dword(struct pci_dev*p,unsigned int offset,u32*value){
  1912	    73	 assert(p==lookup_device&&offset<=0xffc&&!(offset&3));config_reads++;nv_rs_mock_now_ns+=nv_rs_mock_config_read_ns;
  1913	    74	 *value=config_read_error?UINT32_MAX:config_space[offset/4];return config_read_error;
  1914	    75	}
  1915	    76	static unsigned long pci_resource_flags(struct pci_dev*p,int bar){(void)bar;return p->flags;}
  1916	    77	static resource_size_t pci_resource_start(struct pci_dev*p,int bar){(void)bar;return p->start;}
  1917	    78	static resource_size_t pci_resource_len(struct pci_dev*p,int bar){(void)bar;return p->length;}
  1918	    79	static int pci_enable_device_mem(struct pci_dev*p){if(fail_at==2)return -EIO;p->enables++;return 0;}
  1919	linux-headers-7.0.0-43
  1920	linux-headers-7.0.0-43-generic
  1921	linux-headers-7.0.0-44
  1922	linux-headers-7.0.0-44-generic
  1923	nvidia-595.99.02
  1924	python3.14
  1925	
  1926	exec
  1927	/bin/bash -lc "python3 -B - <<'PY'
  1928	import os,subprocess
  1929	a,b=[os.memfd_create('fixture') for _ in range(2)]
  1930	pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
  1931	subprocess.run(['cc','-pipe','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
  1932	subprocess.run(['cc','-x','none',pa,'-o',pb],pass_fds=(a,b),check=True)
  1933	subprocess.run([pb],pass_fds=(b,),check=True)
  1934	PY" in /mnt/6tb/nvdriver
  1935	 exited 1 in 0ms:
  1936	In file included from src/nvidia/kernel/pci-fixtures.c:2:
  1937	src/nvidia/kernel/../../../kernel-open/nvidia/pci_adapter.c:4:10: fatal error: pci_mock.h: No such file or directory
  1938	    4 | #include "pci_mock.h"
  1939	      |          ^~~~~~~~~~~~
  1940	compilation terminated.
  1941	Traceback (most recent call last):
  1942	  File "<stdin>", line 4, in <module>
  1943	  File "/usr/lib/python3.14/subprocess.py", line 578, in run
  1944	    raise CalledProcessError(retcode, process.args,
  1945	                             output=stdout, stderr=stderr)
  1946	subprocess.CalledProcessError: Command '['cc', '-pipe', '-c', 'src/nvidia/kernel/pci-fixtures.c', '-o', '/proc/self/fd/3']' returned non-zero exit status 1.
  1947	
  1948	exec
  1949	/bin/bash -lc "python3 -B - <<'PY'
  1950	import runpy, os, subprocess, sys, json
  1951	from pathlib import Path
  1952	t=runpy.run_path('tools/blackwell/test_vfio_score.py')
  1953	def verdict(log, rc='0'):
  1954	    fds=[os.memfd_create('input') for _ in range(2)]
  1955	    try:
  1956	        for fd,s in zip(fds,(log,rc)): os.write(fd,s.encode())
  1957	        r=subprocess.run([sys.executable,'-B',str(t['PLAN']),'--score',*(f'/proc/self/fd/{fd}' for fd in fds)],pass_fds=fds,capture_output=True,text=True)
  1958	        v=json.loads(r.stdout)['verdict']
  1959	        assert r.returncode==int(v=='FAIL')
  1960	        return v
  1961	    finally:
  1962	        for fd in fds: os.close(fd)
  1963	t['main'].__globals__['verdict']=verdict
  1964	assert t['main']()==0
  1965	base=t['PASS_LOG'].read_text()
  1966	stale=t['stale_stages'](base)
  1967	s2,s3=[x for x in stale.splitlines() if x.endswith(('bringup note 47530001 00000002','bringup note 47530001 00000003'))][:2]
  1968	print('stale legacy, second replay after CONFIG_END:',verdict(stale.replace('GB202_R595_ATTEMPT_PASS',s2+'\\n'+s3+'\\nGB202_R595_ATTEMPT_PASS')))
  1969	print('ASCII hex domain, Unicode function, function 8:',*[verdict(base.replace('0000:00:03.0',b)) for b in ('000a:00:03.7','0000:00:03.０','0000:00:03.8')])
  1970	# Only stage 2 predates the sample; stage 3 is observed later. Stale stage 2
  1971	# is visible before START. After the config dump there is only a replay of it.
  1972	digest=Path('target/vm-gb202/module.sha256').read_text().strip()
  1973	modern=base.replace(s2+'\\n','',1).replace(s3+'\\n','',1)
  1974	start='GB202_R595_ATTEMPT_START level=1'
  1975	modern=modern.replace(start,s2+'\\n'+start+'\\nGB202_R595_MODULE_SHA256='+digest+'\\nGB202_R595_START_UPTIME=3.66')
  1976	print('modern, pre-START stage 2 at 3.660162, only replay in window; sample at 3.669:',verdict(modern))
  1977	print('modern same log, uptime 3.67:',verdict(modern.replace('START_UPTIME=3.66','START_UPTIME=3.67')))
  1978	PY" in /mnt/6tb/nvdriver
  1979	 succeeded in 402ms:
  1980	ok  attempt 4 as captured: PASS (want PASS)
  1981	ok  attempt 4, QEMU rc 124: FAIL (want FAIL)
  1982	ok  FAIL appended to the splitting printk: FAIL (want FAIL)
  1983	ok  FAIL behind a stray prefix: FAIL (want FAIL)
  1984	ok  second open result split after GB202_: FAIL (want FAIL)
  1985	ok  open and PASS before START: FAIL (want FAIL)
  1986	ok  stage notes quoted by another driver: FAIL (want FAIL)
  1987	ok  contradictory module digests: FAIL (want FAIL)
  1988	ok  FAIL split after G: FAIL (want FAIL)
  1989	ok  FAIL split after GB20: FAIL (want FAIL)
  1990	ok  NO_NODE present: FAIL (want FAIL)
  1991	ok  INSMOD_FAIL present: FAIL (want FAIL)
  1992	ok  stage records moved before START (replay only after): FAIL (want FAIL)
  1993	ok  full-width domain digits in the BDF: FAIL (want FAIL)
  1994	stale legacy, second replay after CONFIG_END: PASS
  1995	ASCII hex domain, Unicode function, function 8: PASS FAIL FAIL
  1996	modern, pre-START stage 2 at 3.660162, only replay in window; sample at 3.669: PASS
  1997	modern same log, uptime 3.67: FAIL
  1998	
  1999	exec
  2000	/bin/bash -lc "python3 -B - <<'PY'
  2001	import os,subprocess
  2002	a,b=[os.memfd_create('fixture') for _ in range(2)]
  2003	pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
  2004	subprocess.run(['cc','-pipe','-Isrc/nvidia/kernel','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
  2005	subprocess.run(['cc',pa,'-o',pb],pass_fds=(a,b),check=True)
  2006	subprocess.run([pb],pass_fds=(b,),check=True)
  2007	PY" in /mnt/6tb/nvdriver
  2008	 exited 1 in 53ms:
  2009	Cannot create temporary file in ./: Read-only file system
  2010	Traceback (most recent call last):
  2011	  File "<stdin>", line 5, in <module>
  2012	  File "/usr/lib/python3.14/subprocess.py", line 578, in run
  2013	    raise CalledProcessError(retcode, process.args,
  2014	                             output=stdout, stderr=stderr)
  2015	subprocess.CalledProcessError: Command '['cc', '/proc/self/fd/3', '-o', '/proc/self/fd/4']' died with <Signals.SIGABRT: 6>.
  2016	
  2017	exec
  2018	/bin/bash -lc "python3 -B - <<'PY'
  2019	import os,subprocess
  2020	a,b=[os.memfd_create('fixture') for _ in range(2)]
  2021	pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
  2022	subprocess.run(['cc','-pipe','-Isrc/nvidia/kernel','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
  2023	def obj(x): return subprocess.check_output(['cc','-print-file-name='+x],text=True).strip()
  2024	subprocess.run(['ld','-o',pb,'-dynamic-linker','/lib64/ld-linux-x86-64.so.2',obj('crt1.o'),obj('crti.o'),pa,'-lc',obj('crtn.o')],pass_fds=(a,b),check=True)
  2025	subprocess.run([pb],pass_fds=(b,),check=True)
  2026	PY" in /mnt/6tb/nvdriver
  2027	 exited 1 in 6ms:
  2028	Traceback (most recent call last):
  2029	  File "<stdin>", line 7, in <module>
  2030	  File "/usr/lib/python3.14/subprocess.py", line 555, in run
  2031	    with Popen(*popenargs, **kwargs) as process:
  2032	         ~~~~~^^^^^^^^^^^^^^^^^^^^^^
  2033	  File "/usr/lib/python3.14/subprocess.py", line 1039, in __init__
  2034	    self._execute_child(args, executable, preexec_fn, close_fds,
  2035	    ~~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  2036	                        pass_fds, cwd, env,
  2037	                        ^^^^^^^^^^^^^^^^^^^
  2038	    ...<5 lines>...
  2039	                        gid, gids, uid, umask,
  2040	                        ^^^^^^^^^^^^^^^^^^^^^^
  2041	                        start_new_session, process_group)
  2042	                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  2043	  File "/usr/lib/python3.14/subprocess.py", line 1990, in _execute_child
  2044	    raise child_exception_type(errno_num, err_msg, err_filename)
  2045	PermissionError: [Errno 13] Permission denied: '/proc/self/fd/4'
  2046	
  2047	exec
  2048	/bin/bash -lc "python3 -B - <<'PY'
  2049	import os, subprocess, ctypes
  2050	a,b=[os.memfd_create('fixture') for _ in range(2)]
  2051	pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
  2052	subprocess.run(['cc','-pipe','-fPIC','-Isrc/nvidia/kernel','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
  2053	subprocess.run(['ld','-shared','-o',pb,pa,'-lc'],pass_fds=(a,b),check=True)
  2054	print('fixture rc',ctypes.CDLL(pb).main())
  2055	PY" in /mnt/6tb/nvdriver
  2056	 succeeded in 0ms:
  2057	fixture rc 0
  2058	{"production_pci_mock_checks":103,"physical_device_access":false}
  2059	
  2060	web search: 
  2061	web search: https://raw.githubusercontent.com/torvalds/linux/master/fs/proc/uptime.c
  2062	codex
  2063	| Severity | Finding | Evidence (file:line) | Fix |
  2064	|---|---|---|---|
  2065	| High | **Legacy false PASS.** I moved both live stage records before START and duplicated their replay after CONFIG_END. The scorer counted two copies of each stage even though neither appeared live during the attempt. | [vfio_gb202_plan.py:291](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:291), [test_vfio_score.py:32](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:32) | Require each stage once between START and OPEN_RC and again with the identical timestamp and BDF between CONFIG_END and PASS. Add the duplicate-replay fixture. |
  2066	| High | **Uptime false PASS.** A pre-START stage 2 at `3.660162`, replayed after `START_UPTIME=3.66`, scored PASS with a fresh stage 3. A sample taken at `3.669` prints `3.66`, so the comparison accepts evidence older than the sample. | [build_gb202_initramfs.sh:48](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:48), [vfio_gb202_plan.py:290](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:290), [Linux uptime formatter](https://raw.githubusercontent.com/torvalds/linux/master/fs/proc/uptime.c) | Emit a boundary record into the kernel log before `insmod` and require both stages to follow it in the replay. |
  2067	| Verified | All 14 scorer fixtures returned their expected verdicts. ASCII `000a:00:03.7` passed. A full-width domain, a full-width function digit, and function `8` each failed. | [vfio_gb202_plan.py:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [test_vfio_score.py:83](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:83) | None. |
  2068	| Verified | The PCI poll samples time after the config read. All 103 host fixture checks passed, including clear (`0`), stuck (`-EBUSY`), late clear (`-EBUSY`), and read error (`-EIO`). | [pci_adapter.c:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [pci-fixtures.c:76](/mnt/6tb/nvdriver/src/nvidia/kernel/pci-fixtures.c:76), [pci_mock.h:73](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:73) | None. |
  2069	| Verified | The report identifies TC0, HDA quiescence, and disabled physical ATS/PRI as assumptions. It also states that attempt 4 predates the drain. | [attempt-4-analysis.md:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [attempt-4-analysis.md:104](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:104) | None. |
  2070	
  2071	OPEN
  2072	tokens used
  2073	31,228
  2074	| Severity | Finding | Evidence (file:line) | Fix |
  2075	|---|---|---|---|
  2076	| High | **Legacy false PASS.** I moved both live stage records before START and duplicated their replay after CONFIG_END. The scorer counted two copies of each stage even though neither appeared live during the attempt. | [vfio_gb202_plan.py:291](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:291), [test_vfio_score.py:32](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:32) | Require each stage once between START and OPEN_RC and again with the identical timestamp and BDF between CONFIG_END and PASS. Add the duplicate-replay fixture. |
  2077	| High | **Uptime false PASS.** A pre-START stage 2 at `3.660162`, replayed after `START_UPTIME=3.66`, scored PASS with a fresh stage 3. A sample taken at `3.669` prints `3.66`, so the comparison accepts evidence older than the sample. | [build_gb202_initramfs.sh:48](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:48), [vfio_gb202_plan.py:290](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:290), [Linux uptime formatter](https://raw.githubusercontent.com/torvalds/linux/master/fs/proc/uptime.c) | Emit a boundary record into the kernel log before `insmod` and require both stages to follow it in the replay. |
  2078	| Verified | All 14 scorer fixtures returned their expected verdicts. ASCII `000a:00:03.7` passed. A full-width domain, a full-width function digit, and function `8` each failed. | [vfio_gb202_plan.py:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [test_vfio_score.py:83](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:83) | None. |
  2079	| Verified | The PCI poll samples time after the config read. All 103 host fixture checks passed, including clear (`0`), stuck (`-EBUSY`), late clear (`-EBUSY`), and read error (`-EIO`). | [pci_adapter.c:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [pci-fixtures.c:76](/mnt/6tb/nvdriver/src/nvidia/kernel/pci-fixtures.c:76), [pci_mock.h:73](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:73) | None. |
  2080	| Verified | The report identifies TC0, HDA quiescence, and disabled physical ATS/PRI as assumptions. It also states that attempt 4 predates the drain. | [attempt-4-analysis.md:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [attempt-4-analysis.md:104](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:104) | None. |
  2081	
  2082	OPEN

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
    45	def dup_replay(base: str) -> str:
    46	    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
    47	    moved = stale_stages(base)
    48	    lines = moved.split("\n")
    49	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
    50	    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
    51	    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])
    52	
    53	
    54	def boundary_case(base: str, stage2_before: bool) -> str:
    55	    """A newer-archive log: the boundary record in the replay, stages around it."""
    56	    lines = base.split("\n")
    57	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
    58	    bnd = "[    0.440000] nvrs-attempt-boundary"
    59	    if stage2_before:
    60	        # Stage 2 replayed before the boundary (and with an older timestamp).
    61	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
    62	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
    63	        lines.insert(ce + 2, bnd)
    64	    else:
    65	        lines.insert(ce + 1, bnd)
    66	    return "\n".join(lines)
    67	
    68	
    69	def main() -> int:
    70	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
    71	    assert base.count(SPLIT) == 1
    72	    cases = {
    73	        "attempt 4 as captured": (base, "PASS"),
    74	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
    75	        "FAIL appended to the splitting printk": (
    76	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
    77	        "FAIL behind a stray prefix": (
    78	            base.replace("GB202_R595_ATTEMPT_PASS\n",
    79	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
    80	            "FAIL"),
    81	        "second open result split after GB202_": (
    82	            base.replace("GB202_R595_ATTEMPT_PASS\n",
    83	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
    84	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
    85	        "open and PASS before START": (
    86	            base.replace("GB202_R595_ATTEMPT_START level=1",
    87	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
    88	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
    89	        "stage notes quoted by another driver": (
    90	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
    91	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
    92	            "FAIL"),
    93	        "contradictory module digests": (
    94	            base.replace("GB202_R595_ATTEMPT_START level=1",
    95	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
    96	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
    97	        "FAIL split after G": (
    98	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
    99	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   100	        "FAIL split after GB20": (
   101	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
   102	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
   103	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   104	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   105	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   106	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   107	        "stage records moved before START (replay only after)": (
   108	            stale_stages(base), "FAIL"),
   109	        "full-width domain digits in the BDF": (
   110	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
   111	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
   112	        "live stages before START, replay duplicated after CONFIG_END": (
   113	            dup_replay(base), "FAIL"),
   114	        "boundary-mode: stage 2 before the kernel-log boundary": (
   115	            boundary_case(base, stage2_before=True), "FAIL"),
   116	        "boundary-mode: both stages after the kernel-log boundary": (
   117	            boundary_case(base, stage2_before=False), "PASS"),
   118	    }
   119	    bad = 0
   120	    for name, case in cases.items():
   121	        text, want = case[0], case[1]
   122	        got = verdict(text, case[2] if len(case) > 2 else "0")
   123	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
   124	        bad += got != want
   125	    return 1 if bad else 0
   126	
   127	
   128	if __name__ == "__main__":
   129	    sys.exit(main())

exec
/bin/bash -lc "grep -nE 'GB202|47530001' reports/blackwell-gb202-r595-attempt-4-serial.log | tail -40" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '32,140p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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

exec
/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '202,380p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
    47	# Freshness boundary for the scorer, written into the kernel log itself so it is ordered
    48	# with the bring-up notes: only records after it belong to this attempt.
    49	echo nvrs-attempt-boundary > /dev/kmsg
    50	verdict=FAIL
    51	bdf=""
    52	for d in /sys/bus/pci/devices/*; do
    53	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
    54	done
    55	if [ -z "\$bdf" ]; then
    56	    echo GB202_R595_NO_GPU
    57	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
    58	    node=/dev/nvidia-rs-\$bdf
    59	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
    60	    if [ -c \$node ]; then
    61	        # The single first-open; its result is reported, never retried.
    62	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
    63	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
    64	        echo GB202_R595_CONFIG_BEGIN
    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
    67	        echo GB202_R595_CONFIG_END
    68	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
    69	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    70	        # Literal match (-F): the BDF's dots are not wildcards.
    71	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
    72	            verdict=PASS
    73	        fi
    74	    else
    75	        echo GB202_R595_NO_NODE
    76	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
    77	    fi
    78	else
    79	    echo GB202_R595_INSMOD_FAIL
    80	fi
    81	echo GB202_R595_ATTEMPT_\$verdict
    82	sync
    83	poweroff -f
    84	INIT
    85	chmod +x "$FS/init"
    86	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
    87	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
    88	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
    89	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
    90	gzip -t "$OUT/initramfs.cpio.gz.tmp"
    91	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
    92	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
    93	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
    94	echo "${GATE:-0}" > "$OUT/gate"
    95	echo "$LEVEL" > "$OUT/level"
    96	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
    97	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
    98	# tracked copy in reports/ is restored afterwards (the gate owns that file).
    99	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
   100	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
   101	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
   102	    # there (committed or locally edited) and put it back afterwards.
   103	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
   104	    SAVED="$OUT/report.saved"
   105	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
   106	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
   107	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
   108	        cp "$REPORT" "$OUT/audit-report.json"
   109	    fi
   110	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
   111	fi
   112	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
   113	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"

 succeeded in 0ms:
   202	
   203	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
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
   228	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
   229	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
   230	            out.append(m.group(2))
   231	            out.append(m.group(1) + lines[i + 1])
   232	            i += 2
   233	            continue
   234	        out.append(l)
   235	        i += 1
   236	    for n, l in enumerate(out):
   237	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
   238	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
   239	                and not MARKER_RE.fullmatch(l):
   240	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
   241	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
   242	
   243	    def where(prefix: str) -> list[int]:
   244	        return [n for n, l in marks if l.startswith(prefix)]
   245	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
   246	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
   247	    # Branches of /init that end the attempt without a pass.
   248	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
   249	        if where(term):
   250	            problems.append(f"guest reported {term}")
   251	    digests = where("GB202_R595_MODULE_SHA256=")
   252	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
   253	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
   254	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
   255	    elif not starts[0] < opens[0] < passes[0]:
   256	        problems.append("START, open result and PASS are not in that order")
   257	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
   258	        problems.append(f"open result {out[opens[0]]!r}")
   259	    digest_checked = False
   260	    if digests:
   261	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
   262	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
   263	            problems.append("module digest marker missing order or repeated")
   264	        elif out[digests[0]].split("=", 1)[1] != want_ko:
   265	            problems.append("guest loaded a module other than the archived one")
   266	        else:
   267	            digest_checked = True
   268	    if len(starts) == 1 and len(passes) == 1 and starts[0] < passes[0]:
   269	        notes = [NOTE_RE.fullmatch(l) for l in out[starts[0]:passes[0]]]
   270	        notes = [m for m in notes if m]
   271	
   272	        def ts(m):
   273	            return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
   274	
   275	        def bdf_ok(b):
   276	            d, bus, devfn = b.split(":")
   277	            dev, fn = devfn.split(".")
   278	            return int(dev, 16) < 32 and int(fn) < 8
   279	        # Freshness. Newer archives write "nvrs-attempt-boundary" into the kernel log before
   280	        # insmod and replay it with the notes: stage records count only after that record
   281	        # (in the replay) with a later timestamp. Legacy logs (attempt 4) must show each stage
   282	        # record live between START and the open result, and the identical record again in
   283	        # the replay between CONFIG_END and PASS.
   284	        seg = out[starts[0]:passes[0]]
   285	        bnd = [k for k, l in enumerate(seg)
   286	               if re.fullmatch(r"\[\s*[0-9]+\.[0-9]+\] nvrs-attempt-boundary", l, re.ASCII)]
   287	        if len(bnd) > 1:
   288	            problems.append("more than one attempt boundary record")
   289	        located = [(k, NOTE_RE.fullmatch(l)) for k, l in enumerate(seg)]
   290	        located = [(k, m) for k, m in located if m]
   291	        if len(bnd) == 1:
   292	            t0 = float(re.match(r"\[\s*([0-9.]+)\]", seg[bnd[0]]).group(1))
   293	            notes = [m for k, m in located if k > bnd[0] and ts(m) > t0]
   294	        else:
   295	            o_k = opens[0] - starts[0] if opens and starts[0] < opens[0] < passes[0] else -1
   296	            ce = [n - starts[0] for n in where("GB202_R595_CONFIG_END") if starts[0] < n < passes[0]]
   297	            live = {m.group(0) for k, m in located if 0 < k < o_k}
   298	            replay = {m.group(0) for k, m in located if ce and k > ce[-1]}
   299	            notes = [m for k, m in located if k > (ce[-1] if ce else len(seg)) and
   300	                     m.group(0) in live and m.group(0) in replay]
   301	        s3 = [m for m in notes if (m.group(2), m.group(3)) == ("47530001", "00000003")]
   302	        ok3 = any(bdf_ok(m3.group(1)) and any(
   303	            m2.group(1) == m3.group(1) and (m2.group(2), m2.group(3)) == ("47530001", "00000002")
   304	            and ts(m2) < ts(m3) for m2 in notes) for m3 in s3)
   305	        if not ok3:
   306	            problems.append("no stage-2 then (later timestamp) stage-3 nvidia_rs note on one valid "
   307	                            "BDF between START and PASS")
   308	    rc = rd(rc_file)
   309	    if rc != "0":
   310	        problems.append(f"QEMU rc {rc}")
   311	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
   312	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
   313	                      "module_digest_checked": digest_checked, "problems": problems,
   314	                      "notes": notes_all}, indent=2))
   315	    return 1 if problems else 0
   316	
   317	
   318	def main() -> int:
   319	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   320	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   321	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   322	    ap.add_argument("--gpu", default=GPU)
   323	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   324	    ap.add_argument("--json", action="store_true")
   325	    a = ap.parse_args()
   326	    if not 1 <= a.level <= 8:
   327	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   328	    pf = preflight(a.gpu)
   329	    # The archived /init decides the level the guest will use.
   330	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   331	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   332	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   333	    if a.json:
   334	        print(json.dumps(out, indent=2))
   335	    else:
   336	        print(json.dumps(pf, indent=2))
   337	        print("\n".join(out["plan"]))
   338	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   339	    return 0 if out["ready"] else 1
   340	
   341	
   342	if __name__ == "__main__":
   343	    raise SystemExit(main())

exec
/bin/bash -lc "python3 -B - <<'PY'
import os, runpy, subprocess, sys, json
from pathlib import Path
t = runpy.run_path('tools/blackwell/test_vfio_score.py')
def verdict(log, rc='0'):
    fds = [os.memfd_create('score') for _ in range(2)]
    try:
        for fd, data in zip(fds, (log, rc)):
            os.write(fd, data.encode())
        p = subprocess.run([sys.executable, '-B', str(t['PLAN']), '--score', *(f'/proc/self/fd/{fd}' for fd in fds)], pass_fds=fds, capture_output=True, text=True, check=False)
        v = json.loads(p.stdout)['verdict']
        assert p.returncode == int(v == 'FAIL')
        return v
    finally:
        for fd in fds:
            os.close(fd)
t['main'].__globals__['verdict'] = verdict
assert t['main']() == 0
base = t['PASS_LOG'].read_text().splitlines()
start = next(i for i,l in enumerate(base) if l.startswith('GB202_R595_ATTEMPT_START'))
def stage(l):
    return l.endswith(('bringup note 47530001 00000002','bringup note 47530001 00000003'))
ce = base.index('GB202_R595_CONFIG_END')
cb = base.index('GB202_R595_CONFIG_BEGIN')
boundary = '[    0.440000] nvrs-attempt-boundary'
def emit(name, lines):
    print(name, verdict('\\n'.join(lines)))
no_replay = [l for i,l in enumerate(base) if i <= ce or not stage(l)]
digest = Path('target/vm-gb202/module.sha256').read_text().strip()
emit('boundary live only, no replay stages or replay boundary', no_replay[:start+1]+['GB202_R595_MODULE_SHA256='+digest,boundary]+no_replay[start+1:])
early_config = no_replay[:start+1] + no_replay[cb:ce+1] + no_replay[start+1:cb] + no_replay[ce+1:]
emit('legacy early config block, one copy of each stage total', early_config)
modern = t['boundary_case']('\\n'.join(base),False).splitlines()
emit('extra complete boundary before START', [boundary]+modern)
emit('second boundary inside attempt',modern[:ce+1]+[boundary]+modern[ce+1:])
def swap_replay(lines):
    out = lines.copy()
    a,b = [i for i,l in enumerate(out) if i>ce and stage(l)]
    out[a],out[b]=out[b],out[a]
    return out
emit('boundary reversed replay records', swap_replay(modern))
emit('legacy reversed replay records', swap_replay(base))
PY" in /mnt/6tb/nvdriver
 succeeded in 477ms:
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
ok  live stages before START, replay duplicated after CONFIG_END: FAIL (want FAIL)
ok  boundary-mode: stage 2 before the kernel-log boundary: FAIL (want FAIL)
ok  boundary-mode: both stages after the kernel-log boundary: PASS (want PASS)
boundary live only, no replay stages or replay boundary PASS
legacy early config block, one copy of each stage total PASS
extra complete boundary before START PASS
second boundary inside attempt FAIL
boundary reversed replay records PASS
legacy reversed replay records PASS

codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **Boundary mode scored PASS with no replay evidence.** The only boundary and both stages appeared before `OPEN_RC`. The replay contained none of them. | [vfio_gb202_plan.py:293](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:293), [build_gb202_initramfs.sh:68](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:68) | Require `OPEN_RC < last CONFIG_END < boundary < stage 2 < stage 3 < PASS` in log order. Retain the timestamp checks. |
| High | **Legacy mode scored PASS with one copy of each stage.** Moving the config block before the live stages and deleting both replay copies let each live line satisfy both checks. | [vfio_gb202_plan.py:296](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:296), [vfio_gb202_plan.py:298](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:298) | Require `OPEN_RC < last CONFIG_END < PASS` so the live and replay windows are disjoint. |
| Medium | **A second boundary before START escaped detection.** Adding it to a valid boundary log scored PASS. Placing it inside the attempt scored FAIL. | [vfio_gb202_plan.py:284](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:284) | Count complete boundary records across the log, then validate the sole boundary’s replay position. |
| Medium | **Reversing the replay to stage 3 then stage 2 scored PASS in both modes.** The scorer compares timestamps but discards record positions when pairing stages. | [vfio_gb202_plan.py:302](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:302) | Require the matching stage 2 to precede stage 3 in the replay as well as by timestamp. |
| Verified | All 17 existing fixtures returned their expected verdicts. | [test_vfio_score.py:120](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:120) | Add the four counterexamples above. |

OPEN
tokens used
27,986
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **Boundary mode scored PASS with no replay evidence.** The only boundary and both stages appeared before `OPEN_RC`. The replay contained none of them. | [vfio_gb202_plan.py:293](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:293), [build_gb202_initramfs.sh:68](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:68) | Require `OPEN_RC < last CONFIG_END < boundary < stage 2 < stage 3 < PASS` in log order. Retain the timestamp checks. |
| High | **Legacy mode scored PASS with one copy of each stage.** Moving the config block before the live stages and deleting both replay copies let each live line satisfy both checks. | [vfio_gb202_plan.py:296](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:296), [vfio_gb202_plan.py:298](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:298) | Require `OPEN_RC < last CONFIG_END < PASS` so the live and replay windows are disjoint. |
| Medium | **A second boundary before START escaped detection.** Adding it to a valid boundary log scored PASS. Placing it inside the attempt scored FAIL. | [vfio_gb202_plan.py:284](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:284) | Count complete boundary records across the log, then validate the sole boundary’s replay position. |
| Medium | **Reversing the replay to stage 3 then stage 2 scored PASS in both modes.** The scorer compares timestamps but discards record positions when pairing stages. | [vfio_gb202_plan.py:302](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:302) | Require the matching stage 2 to precede stage 3 in the replay as well as by timestamp. |
| Verified | All 17 existing fixtures returned their expected verdicts. | [test_vfio_score.py:120](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:120) | Add the four counterexamples above. |

OPEN
