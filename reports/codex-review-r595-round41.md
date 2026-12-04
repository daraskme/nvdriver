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
session id: 01a23f8b-fd8a-7f90-9775-23d3b6a1b5d9
--------
user
Adversarial review, round 41. Round 40 (reports/codex-review-r595-round40.md) was OPEN with six accidental-log findings, now fixed: tools/blackwell/build_gb202_initramfs.sh checks dmesg's status in the final sweep (FINAL_READ_FAIL), restores the console (dmesg -n 7) before shutdown, refuses PASS if its own dmesg snapshot shows '47530005 dead' or '47530022', and uses hexdump -Cv; tools/blackwell/vfio_gb202_plan.py score() requires power-down to be the last non-blank record after PASS, 16 complete config rows plus 00000100 for newer archives (legacy attempt-4 -C collapse allowed only without a digest), one ordered replay pair, exactly one empty FINAL block between PASS and power-down for newer archives, rejects FINAL_READ_FAIL, and verifies <rc>.manifest (log sha256 + rc) written by the new runner tools/blackwell/run_gb202_attempt.sh (-no-reboot) when present, else requires the rc not to predate the log. tools/blackwell/test_vfio_score.py has 45 fixtures, all passing. Same threat model: accidental logs from our own guest, not a forger. Report only findings an accidental log could trigger; fabricated-only gaps as Info. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
codex
I’ll trace the guest, runner, and scorer together, then check whether any remaining gap can arise from an accidental log.
exec
/bin/bash -lc 'nl -ba tools/blackwell/run_gb202_attempt.sh' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	#!/bin/sh
     2	# One GB202 VFIO guest run with its evidence bound together (Codex round 40). Run as root by
     3	# the operator, after the GPU group is on vfio-pci and preflight printed READY:
     4	#
     5	#   sudo sh tools/blackwell/run_gb202_attempt.sh [archive] [log] [rc]
     6	#
     7	# Defaults: the R595 attempt archive, reports/blackwell-gb202-r595-attempt-serial.log and
     8	# target/vm-gb202/qemu.rc. After QEMU exits it writes <rc>.manifest with the log's sha256
     9	# and the exit status, which `vfio_gb202_plan.py --score` verifies. -no-reboot keeps a guest
    10	# panic from rebooting into a second run.
    11	set -u
    12	ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
    13	cd "$ROOT" || exit 2
    14	ARCHIVE=${1:-target/vm-gb202/initramfs.cpio.gz}
    15	LOG=${2:-reports/blackwell-gb202-r595-attempt-serial.log}
    16	RC=${3:-target/vm-gb202/qemu.rc}
    17	rm -f "$RC" "$RC.manifest"
    18	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 \
    19	    -global q35-pcihost.pci-hole64-size=512G \
    20	    -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 \
    21	    -kernel target/vm/vmlinuz -initrd "$ARCHIVE" -append "console=ttyS0 panic=-1" \
    22	    -display none -monitor none -no-reboot -serial "file:$LOG"
    23	status=$?
    24	echo "$status" > "$RC"
    25	printf 'log_sha256=%s\nrc=%s\n' "$(sha256sum "$LOG" | cut -d' ' -f1)" "$status" > "$RC.manifest"
    26	echo "qemu exit $status; log $LOG; manifest $RC.manifest"

exec
/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba tools/blackwell/vfio_gb202_plan.py' in /mnt/6tb/nvdriver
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
    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config && hexdump -Cv /tmp/config; then :
    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
    67	        echo GB202_R595_CONFIG_END
    68	        echo GB202_R595_REPLAY_BEGIN
    69	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753|Oops|BUG:|Kernel panic|Call Trace" || true
    70	        echo GB202_R595_REPLAY_END
    71	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    72	        # Literal match (-F): the BDF's dots are not wildcards.
    73	        # ... and no driver-reported teardown failure or post-init error in this snapshot.
    74	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003" &&
    75	           ! dmesg | grep -qE "bringup note (47530005 dead|47530022 )"; then
    76	            verdict=PASS
    77	        fi
    78	    else
    79	        echo GB202_R595_NO_NODE
    80	        echo GB202_R595_REPLAY_BEGIN
    81	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753|Oops|BUG:|Kernel panic|Call Trace" || true
    82	        echo GB202_R595_REPLAY_END
    83	    fi
    84	else
    85	    echo GB202_R595_INSMOD_FAIL
    86	fi
    87	echo GB202_R595_ATTEMPT_\$verdict
    88	# Anything the kernel reported after the verdict (the console only showed emergencies);
    89	# from here on the console shows everything again, through power-down.
    90	echo GB202_R595_FINAL_BEGIN
    91	if dmesg > /tmp/final; then grep -E "Oops|BUG:|Kernel panic|Call Trace" /tmp/final || true
    92	else echo GB202_R595_FINAL_READ_FAIL; fi
    93	echo GB202_R595_FINAL_END
    94	dmesg -n 7
    95	sync
    96	poweroff -f
    97	INIT
    98	chmod +x "$FS/init"
    99	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
   100	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
   101	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
   102	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
   103	gzip -t "$OUT/initramfs.cpio.gz.tmp"
   104	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
   105	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
   106	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
   107	echo "${GATE:-0}" > "$OUT/gate"
   108	echo "$LEVEL" > "$OUT/level"
   109	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
   110	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
   111	# tracked copy in reports/ is restored afterwards (the gate owns that file).
   112	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
   113	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
   114	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
   115	    # there (committed or locally edited) and put it back afterwards.
   116	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
   117	    SAVED="$OUT/report.saved"
   118	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
   119	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
   120	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
   121	        cp "$REPORT" "$OUT/audit-report.json"
   122	    fi
   123	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
   124	fi
   125	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
   126	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"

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
   185	        "# 2. One disposable guest, bounded from the host; serial, exit status and their",
   186	        "#    manifest are kept. Preferred: sudo sh tools/blackwell/run_gb202_attempt.sh",
   187	        "#    (adds -no-reboot and writes target/vm-gb202/qemu.rc.manifest). Equivalent:",
   188	        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
   189	        f"-global q35-pcihost.pci-hole64-size={hole}G "
   190	        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
   191	        + " -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz "
   192	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
   193	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
   194	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
   195	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
   196	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
   197	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
   198	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
   199	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
   200	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
   201	        "#    return it to the stock driver.",
   202	    ]
   203	
   204	
   205	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
   206	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
   207	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
   208	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
   209	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
   210	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL|REPLAY_BEGIN|REPLAY_END|"
   211	                       r"FINAL_BEGIN|FINAL_END|FINAL_READ_FAIL)", re.ASCII)
   212	
   213	
   214	def score(log: Path, rc_file: Path) -> int:
   215	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
   216	
   217	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
   218	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
   219	    record on the shared console; START, open result and PASS appear once each, in that
   220	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
   221	    records on one BDF between START and PASS."""
   222	    raw = log.read_text(errors="replace") if log.is_file() else ""
   223	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
   224	    problems = []
   225	    out: list[str] = []
   226	    i = 0
   227	    while i < len(lines):
   228	        l = lines[i]
   229	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
   230	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
   231	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
   232	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
   233	            out.append(m.group(2))
   234	            out.append(m.group(1) + lines[i + 1])
   235	            i += 2
   236	            continue
   237	        out.append(l)
   238	        i += 1
   239	    for n, l in enumerate(out):
   240	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
   241	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
   242	                and not MARKER_RE.fullmatch(l):
   243	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
   244	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
   245	    # Fail closed on guest-side failure signs anywhere in the log (Codex round 38).
   246	    for n, l in enumerate(out):
   247	        if any(k in l for k in ("Kernel panic", "Oops", "BUG:", "Call Trace")):
   248	            problems.append(f"line {n + 1}: guest kernel fault {l[:60]!r}")
   249	        if "bringup note 4753" in l and not NOTE_RE.fullmatch(l):
   250	            problems.append(f"line {n + 1}: unresolved bring-up note {l[:80]!r}")
   251	        if l == "GB202_R595_CONFIG_READ_FAIL":
   252	            problems.append("guest could not read config space after the open")
   253	
   254	    def where(prefix: str) -> list[int]:
   255	        return [n for n, l in marks if l.startswith(prefix)]
   256	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
   257	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
   258	    # Branches of /init that end the attempt without a pass.
   259	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
   260	        if where(term):
   261	            problems.append(f"guest reported {term}")
   262	    digests = where("GB202_R595_MODULE_SHA256=")
   263	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
   264	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
   265	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
   266	    elif not starts[0] < opens[0] < passes[0]:
   267	        problems.append("START, open result and PASS are not in that order")
   268	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
   269	        problems.append(f"open result {out[opens[0]]!r}")
   270	    digest_checked = False
   271	    if digests:
   272	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
   273	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
   274	            problems.append("module digest marker missing order or repeated")
   275	        elif out[digests[0]].split("=", 1)[1] != want_ko:
   276	            problems.append("guest loaded a module other than the archived one")
   277	        else:
   278	            digest_checked = True
   279	    # Stage evidence, by log position (Codex rounds 33-36). Windows: live = (START, OPEN_RC),
   280	    # replay = (last CONFIG_END, PASS); OPEN_RC < last CONFIG_END < PASS keeps them disjoint.
   281	    BND = re.compile(r"\[\s*([0-9]+\.[0-9]+)\] nvrs-attempt-boundary", re.ASCII)
   282	    bnds = [n for n, l in enumerate(out) if BND.fullmatch(l)]
   283	    if any("nvrs-attempt-boundary" in l and not BND.fullmatch(l) for l in out):
   284	        problems.append("malformed attempt boundary record")
   285	    # Archives that print the module digest also write the boundary: both or neither.
   286	    if digests and not bnds:
   287	        problems.append("newer archive (module digest present) without an attempt boundary")
   288	    if bnds and len(digests) != 1:
   289	        problems.append("attempt boundary present without exactly one module digest")
   290	    ces, cbs = where("GB202_R595_CONFIG_END"), where("GB202_R595_CONFIG_BEGIN")
   291	    # The GPU this guest enumerated as 10de:2bb1: stage evidence must name it.
   292	    pre = "\n".join(out[:starts[0]] if len(starts) == 1 else [])
   293	    enum = re.findall(r"^\[\s*[0-9.]+\] pci ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
   294	                      r"\[([0-9a-f]{4}:[0-9a-f]{4})\] ", pre, re.M | re.ASCII)
   295	    gpus = {b for b, i in enum if i == "10de:2bb1"}
   296	    if any(b in gpus and i != "10de:2bb1" for b, i in enum):
   297	        problems.append("conflicting device IDs for the GPU's BDF")
   298	    if len(gpus) != 1:
   299	        problems.append(f"guest enumerated {len(gpus)} 10de:2bb1 functions (expected 1)")
   300	    gpu = next(iter(gpus)) if len(gpus) == 1 else None
   301	    # The driver's own verdict: a teardown failure or a non-zero exit fails the attempt.
   302	    for m in map(NOTE_RE.fullmatch, out):
   303	        if m and m.group(2) == "47530005" and m.group(3).startswith("dead"):
   304	            problems.append(f"teardown verdict {m.group(3)}")
   305	        if m and m.group(2) == "47530007" and m.group(3) != "00000000":
   306	            problems.append(f"boot exit {m.group(3)}")
   307	    # Lower bound for this attempt's kernel records: when /init started.
   308	    init_ts = [float(m.group(1)) for m in
   309	               (re.fullmatch(r"\[\s*([0-9]+\.[0-9]+)\] Run /init as init process", l, re.ASCII)
   310	                for l in out) if m]
   311	    if len(init_ts) != 1:
   312	        problems.append(f"{len(init_ts)} '/init' start records (expected 1)")
   313	    t_init = init_ts[0] if len(init_ts) == 1 else float("inf")
   314	    if len(starts) == 1 and len(opens) == 1 and len(passes) == 1:
   315	        S0, O0, P0 = starts[0], opens[0], passes[0]
   316	        if not (S0 < O0 < P0) or len(ces) != 1 or len(cbs) != 1 or \
   317	                not O0 < cbs[0] < ces[0] < P0:
   318	            problems.append("no single START < OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS order")
   319	        else:
   320	            C0 = ces[0]
   321	
   322	            def ts(m):
   323	                return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
   324	
   325	            def bdf_ok(b):
   326	                dev, fn = b.split(":")[2].split(".")
   327	                return int(dev, 16) < 32
   328	
   329	            def stages(lo, hi):
   330	                """(position, match) of the stage-2/3 nvidia_rs records strictly inside."""
   331	                got = {}
   332	                for n in range(lo + 1, hi):
   333	                    m = NOTE_RE.fullmatch(out[n])
   334	                    if m and m.group(2) == "47530001" and m.group(3) in ("00000002", "00000003"):
   335	                        got.setdefault(m.group(3), []).append((n, m))
   336	                return got
   337	
   338	            def ordered(got, after_ts=None):
   339	                """Exactly one stage 2 and one stage 3, same valid BDF, 2 before 3 by position
   340	                and by timestamp (and after `after_ts`)."""
   341	                s2, s3 = got.get("00000002", []), got.get("00000003", [])
   342	                if len(s2) != 1 or len(s3) != 1:
   343	                    return None
   344	                (n2, m2), (n3, m3) = s2[0], s3[0]
   345	                if not (n2 < n3 and ts(m2) < ts(m3) and m2.group(1) == m3.group(1)
   346	                        and bdf_ok(m2.group(1)) and m2.group(1) == gpu):
   347	                    return None
   348	                if after_ts is not None and not ts(m2) > after_ts:
   349	                    return None
   350	                if not ts(m2) > t_init:
   351	                    return None
   352	                return (m2.group(0), m3.group(0))
   353	
   354	            def key(r):
   355	                m = NOTE_RE.fullmatch(r)
   356	                return (ts(m), m.group(1), m.group(2), m.group(3))
   357	
   358	            def success_after(lo, hi, n2, n3):
   359	                """In (lo, hi): the GPU's unload status 0 and HALTED set after stage 2 (the
   360	                driver emits them just before stage 3), exit 0 after stage 3, and no
   361	                post-init error note anywhere in the window."""
   362	                want = {"47530005": None, "47530006": None, "47530007": None}
   363	                for n in range(lo + 1, hi):
   364	                    m = NOTE_RE.fullmatch(out[n])
   365	                    if not m or m.group(1) != gpu:
   366	                        continue
   367	                    if m.group(2) == "47530022":
   368	                        return False
   369	                    after = n > n3 if m.group(2) == "47530007" else n > n2
   370	                    if after and m.group(2) in want:
   371	                        want[m.group(2)] = int(m.group(3), 16)
   372	                return (want["47530005"] == 0 and want["47530006"] is not None
   373	                        and want["47530006"] & 1 == 1 and want["47530007"] == 0)
   374	            replay = stages(C0, P0)
   375	            if bnds:
   376	                # Newer archives: exactly one boundary in the whole log, in the replay window,
   377	                # and both stage records after it there.
   378	                if len(bnds) != 1 or not C0 < bnds[0] < P0:
   379	                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
   380	                else:
   381	                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
   382	                    got = stages(bnds[0], P0)
   383	                    if ordered(got, t0) is None:
   384	                        problems.append("no stage 2 then stage 3 after the attempt boundary")
   385	                    elif not t0 > t_init:
   386	                        problems.append("attempt boundary older than /init")
   387	                    elif not success_after(bnds[0], P0, got["00000002"][0][0],
   388	                                           got["00000003"][0][0]):
   389	                        problems.append("replay lacks unload 0, HALTED and exit 0 after stage 3 "
   390	                                        "(or has a post-init error)")
   391	            else:
   392	                # Legacy (attempt 4): the identical ordered pair live and in the replay.
   393	                live = ordered(stages(S0, O0))
   394	                before = {key(l) for l in out[:S0] if NOTE_RE.fullmatch(l)}
   395	                rep_pair = ordered(replay)
   396	                if live is None or rep_pair is None or \
   397	                        [key(r) for r in rep_pair] != [key(r) for r in live] or \
   398	                        any(key(r) in before for r in live) or \
   399	                        not success_after(C0, P0, replay["00000002"][0][0],
   400	                                          replay["00000003"][0][0]):
   401	                    problems.append("legacy log: stage 2/3 not both live and replayed identically, "
   402	                                    "new to this attempt, and followed by unload 0, HALTED, exit 0")
   403	    # One boot, cleanly powered off after the verdict (a cut log or a second boot fails).
   404	    boots = sum(1 for l in out if re.search(r"\] Linux version ", l))
   405	    if boots != 1:
   406	        problems.append(f"{boots} guest boot banner(s) (expected 1)")
   407	    offs = [n for n, l in enumerate(out) if re.fullmatch(r"\[\s*[0-9.]+\] reboot: Power down", l)]
   408	    tail = [l for l in out if l.strip()]
   409	    if not (len(passes) == 1 and offs and offs[-1] > passes[0] and tail and
   410	            re.fullmatch(r"\[\s*[0-9.]+\] reboot: Power down", tail[-1])):
   411	        problems.append("'reboot: Power down' is not the last record after the verdict")
   412	    # The exit status belongs to this log: a manifest written by the runner after QEMU exits
   413	    # (sha256 of the log and the rc) when present, else the rc must not predate the log.
   414	    man = rc_file.with_name(rc_file.name + ".manifest")
   415	    if man.is_file():
   416	        import hashlib
   417	        want = dict(l.split("=", 1) for l in man.read_text().split() if "=" in l)
   418	        got_log = hashlib.sha256(log.read_bytes()).hexdigest() if log.is_file() else None
   419	        if want.get("log_sha256") != got_log or want.get("rc") != rd(rc_file):
   420	            problems.append("manifest does not match this log and exit status")
   421	    else:
   422	        try:
   423	            if rc_file.stat().st_mtime + 1 < log.stat().st_mtime:
   424	                problems.append("QEMU exit status is older than the serial log (no manifest)")
   425	        except OSError:
   426	            problems.append("QEMU exit status or log unreadable")
   427	    # Config dump: 16 complete rows of `hexdump -Cv` (0x00..0xf0, GPU ID first) then 0x100.
   428	    if len(cbs) == 1 and len(ces) == 1 and cbs[0] < ces[0]:
   429	        blk = out[cbs[0] + 1:ces[0]]
   430	        row = re.compile(r"([0-9a-f]{8})  (?:[0-9a-f]{2} ){8} (?:[0-9a-f]{2} ){8} \|.{16}\|")
   431	        rows = [row.fullmatch(l) for l in blk[:16]]
   432	        if not (len(blk) == 17 and all(rows) and
   433	                [int(m.group(1), 16) for m in rows] == list(range(0, 0x100, 16)) and
   434	                blk[0].startswith("00000000  de 10 b1 2b") and blk[16] == "00000100"):
   435	            # Legacy (attempt 4, `hexdump -C`): collapsed zero rows ("*") are allowed.
   436	            legacy_ok = (not digests and blk and blk[0].startswith("00000000  de 10 b1 2b")
   437	                         and blk[-1] == "00000100" and
   438	                         all(row.fullmatch(l) or l == "*" for l in blk[:-1]))
   439	            if not legacy_ok:
   440	                problems.append("config dump incomplete or damaged")
   441	    # Newer archives: one ordered replay pair with only complete records inside, and one
   442	    # empty, successful final sweep between the verdict and power-down.
   443	    rb, re_ = where("GB202_R595_REPLAY_BEGIN"), where("GB202_R595_REPLAY_END")
   444	    if digests and not (len(rb) == 1 and len(re_) == 1 and rb[0] < re_[0]):
   445	        problems.append("newer archive without one ordered, delimited replay")
   446	    for b, e in zip(rb, re_):
   447	        for n in range(b + 1, e):
   448	            if not (NOTE_RE.fullmatch(out[n]) or BND.fullmatch(out[n])):
   449	                problems.append(f"line {n + 1}: unrecognized record inside the replay")
   450	    fb, fe = where("GB202_R595_FINAL_BEGIN"), where("GB202_R595_FINAL_END")
   451	    if digests:
   452	        if not (len(fb) == 1 and len(fe) == 1 and passes and passes[0] < fb[0] < fe[0] and
   453	                fe[0] == fb[0] + 1 and offs and fe[0] < offs[-1]):
   454	            problems.append("newer archive without one empty final sweep before power-down")
   455	    if where("GB202_R595_FINAL_READ_FAIL"):
   456	        problems.append("guest could not read the kernel log for the final sweep")
   457	    rc = rd(rc_file)
   458	    if rc != "0":
   459	        problems.append(f"QEMU rc {rc}")
   460	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
   461	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
   462	                      "module_digest_checked": digest_checked, "problems": problems,
   463	                      "notes": notes_all}, indent=2))
   464	    return 1 if problems else 0
   465	
   466	
   467	def main() -> int:
   468	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   469	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   470	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   471	    ap.add_argument("--gpu", default=GPU)
   472	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   473	    ap.add_argument("--json", action="store_true")
   474	    a = ap.parse_args()
   475	    if not 1 <= a.level <= 8:
   476	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   477	    pf = preflight(a.gpu)
   478	    # The archived /init decides the level the guest will use.
   479	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   480	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   481	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   482	    if a.json:
   483	        print(json.dumps(out, indent=2))
   484	    else:
   485	        print(json.dumps(pf, indent=2))
   486	        print("\n".join(out["plan"]))
   487	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   488	    return 0 if out["ready"] else 1
   489	
   490	
   491	if __name__ == "__main__":
   492	    raise SystemExit(main())

exec
/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba reports/codex-review-r595-round40.md' in /mnt/6tb/nvdriver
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
    22	def verdict(text: str, rc: str = "0", manifest: str | None = None) -> str:
    23	    with tempfile.TemporaryDirectory() as d:
    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
    25	        log.write_text(text)
    26	        rcf.write_text(rc + "\n")
    27	        if manifest is not None:
    28	            (Path(d) / "rc.manifest").write_text(manifest)
    29	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
    30	                             capture_output=True, text=True).stdout
    31	        return json.loads(out)["verdict"]
    32	
    33	
    34	def stale_stages(base: str) -> str:
    35	    """Moves the live console copies of the stage-2/3 records to before START."""
    36	    lines = base.split("\n")
    37	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
    38	    moved = []
    39	    for stage in ("00000002", "00000003"):
    40	        for k in range(start + 1, len(lines)):
    41	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
    42	                moved.append(lines.pop(k))
    43	                break
    44	    return "\n".join(lines[:start] + moved + lines[start:])
    45	
    46	
    47	def dup_replay(base: str) -> str:
    48	    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
    49	    moved = stale_stages(base)
    50	    lines = moved.split("\n")
    51	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
    52	    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
    53	    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])
    54	
    55	
    56	def boundary_case(base: str, stage2_before: bool) -> str:
    57	    """A newer-archive log: the boundary record in the replay, stages around it."""
    58	    lines = base.split("\n")
    59	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
    60	    bnd = "[    0.445000] nvrs-attempt-boundary"
    61	    # Newer archives print the loaded module's digest right after START.
    62	    digest = (ROOT / "target/vm-gb202/module.sha256").read_text().strip()
    63	    k = lines.index("GB202_R595_ATTEMPT_START level=1")
    64	    lines.insert(k + 1, "GB202_R595_MODULE_SHA256=" + digest)
    65	    ce += 1
    66	    if stage2_before:
    67	        # Stage 2 replayed before the boundary (and with an older timestamp).
    68	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
    69	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
    70	        lines.insert(ce + 2, bnd)
    71	    else:
    72	        lines.insert(ce + 1, bnd)
    73	    # Newer archives delimit the replay ...
    74	    lines.insert(ce + 1, "GB202_R595_REPLAY_BEGIN")
    75	    p = lines.index("GB202_R595_ATTEMPT_PASS")
    76	    lines.insert(p, "GB202_R595_REPLAY_END")
    77	    # ... run an empty final sweep after the verdict ...
    78	    p = lines.index("GB202_R595_ATTEMPT_PASS")
    79	    lines[p + 1:p + 1] = ["GB202_R595_FINAL_BEGIN", "GB202_R595_FINAL_END"]
    80	    # ... and dump config space uncollapsed (`hexdump -Cv`).
    81	    cb = lines.index("GB202_R595_CONFIG_BEGIN")
    82	    ce2 = lines.index("GB202_R595_CONFIG_END")
    83	    rows, expanded = lines[cb + 1:ce2 - 1], []
    84	    for r in rows:
    85	        if r == "*":
    86	            last = int(expanded[-1][:8], 16)
    87	            nxt = int(rows[rows.index(r) + 1][:8], 16) if rows.index(r) + 1 < len(rows) else 0x100
    88	            for off in range(last + 16, nxt, 16):
    89	                expanded.append(f"{off:08x}  " + "00 " * 8 + " " + "00 " * 8 + " |................|")
    90	        else:
    91	            expanded.append(r)
    92	    lines[cb + 1:ce2 - 1] = expanded
    93	    return "\n".join(lines)
    94	
    95	
    96	def _drop_config_body(lines):
    97	    cb = lines.index("GB202_R595_CONFIG_BEGIN")
    98	    ce = lines.index("GB202_R595_CONFIG_END")
    99	    return lines[:cb + 1] + lines[ce:]
   100	
   101	
   102	def _ce(lines):
   103	    return max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
   104	
   105	
   106	def boundary_live_only(base: str) -> str:
   107	    lines = base.split("\n")
   108	    ce = _ce(lines)
   109	    lines = [l for k, l in enumerate(lines)
   110	             if not (k > ce and l.endswith(("47530001 00000002", "47530001 00000003")))]
   111	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
   112	    lines.insert(start + 1, "[    0.440000] nvrs-attempt-boundary")
   113	    return "\n".join(lines)
   114	
   115	
   116	def legacy_single_copy(base: str) -> str:
   117	    lines = base.split("\n")
   118	    ce = _ce(lines)
   119	    cb = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_BEGIN")
   120	    block = lines[cb:ce + 1]
   121	    rest = lines[:cb] + lines[ce + 1:]
   122	    rest = [l for k, l in enumerate(rest)
   123	            if not (k >= cb and l.endswith(("47530001 00000002", "47530001 00000003")))]
   124	    start = rest.index("GB202_R595_ATTEMPT_START level=1")
   125	    return "\n".join(rest[:start + 1] + block + rest[start + 1:])
   126	
   127	
   128	def reverse_replay(base: str) -> str:
   129	    lines = base.split("\n")
   130	    ce = _ce(lines)
   131	    k2 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000002"))
   132	    k3 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000003"))
   133	    lines[k2], lines[k3] = lines[k3], lines[k2]
   134	    return "\n".join(lines)
   135	
   136	
   137	def main() -> int:
   138	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
   139	    assert base.count(SPLIT) == 1
   140	    cases = {
   141	        "attempt 4 as captured": (base, "PASS"),
   142	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
   143	        "FAIL appended to the splitting printk": (
   144	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   145	        "FAIL behind a stray prefix": (
   146	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   147	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
   148	            "FAIL"),
   149	        "second open result split after GB202_": (
   150	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   151	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   152	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   153	        "open and PASS before START": (
   154	            base.replace("GB202_R595_ATTEMPT_START level=1",
   155	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
   156	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
   157	        "stage notes quoted by another driver": (
   158	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
   159	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
   160	            "FAIL"),
   161	        "contradictory module digests": (
   162	            base.replace("GB202_R595_ATTEMPT_START level=1",
   163	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
   164	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
   165	        "FAIL split after G": (
   166	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
   167	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   168	        "FAIL split after GB20": (
   169	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
   170	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
   171	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   172	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   173	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   174	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   175	        "stage records moved before START (replay only after)": (
   176	            stale_stages(base), "FAIL"),
   177	        "full-width domain digits in the BDF": (
   178	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
   179	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
   180	        "live stages before START, replay duplicated after CONFIG_END": (
   181	            dup_replay(base), "FAIL"),
   182	        "boundary-mode: stage 2 before the kernel-log boundary": (
   183	            boundary_case(base, stage2_before=True), "FAIL"),
   184	        "boundary-mode: both stages after the kernel-log boundary": (
   185	            boundary_case(base, stage2_before=False), "PASS"),
   186	        "boundary-mode: boundary and stages only before OPEN_RC": (
   187	            boundary_live_only(base), "FAIL"),
   188	        "legacy: config moved before the live stages, replay deleted": (
   189	            legacy_single_copy(base), "FAIL"),
   190	        "boundary-mode: second boundary before START": (
   191	            "[    0.100000] nvrs-attempt-boundary\n" + boundary_case(base, stage2_before=False), "FAIL"),
   192	        "legacy: replay reversed (stage 3 before stage 2)": (reverse_replay(base), "FAIL"),
   193	        "teardown -EIO in the exit note": (
   194	            base.replace("bringup note 47530007 00000000", "bringup note 47530007 00060005"), "FAIL"),
   195	        "stages attributed to the audio function": (
   196	            base.replace("0000:00:03.0: bringup note 47530001", "0000:00:04.0: bringup note 47530001"),
   197	            "FAIL"),
   198	        "malformed boundary selects legacy": (
   199	            boundary_case(base, stage2_before=False).replace(
   200	                "nvrs-attempt-boundary", "nvrs-attempt-boundary [truncated]"), "FAIL"),
   201	        "legacy pair already present before START": (
   202	            base.replace("GB202_R595_ATTEMPT_START level=1",
   203	                         "[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002\n"
   204	                         "GB202_R595_ATTEMPT_START level=1", 1), "FAIL"),
   205	        "stray CONFIG_END before the real config block": (
   206	            base.replace("GB202_R595_CONFIG_BEGIN", "GB202_R595_CONFIG_END\nGB202_R595_CONFIG_BEGIN", 1),
   207	            "FAIL"),
   208	        "unload status non-zero": (
   209	            base.replace("bringup note 47530005 00000000", "bringup note 47530005 80000040"), "FAIL"),
   210	        "HALTED clear": (
   211	            base.replace("bringup note 47530006 00000003", "bringup note 47530006 00000002"), "FAIL"),
   212	        "post-init error note present": (
   213	            base.replace("bringup note 47530021 c2000006",
   214	                         "bringup note 47530021 c2000006\n[    4.762720] nvidia_rs 0000:00:03.0: "
   215	                         "bringup note 47530022 00000040"), "FAIL"),
   216	        "interleaved park note from attempt 1": (
   217	            base.replace("GB202_R595_ATTEMPT_PASS\n", "nvidia-rs-0000:00:03.0: Input/output error"
   218	                         "vidia_rs 0000:00:03.0: bringup note 47530005 dead0001\n"
   219	                         "GB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   220	        "guest kernel panic after PASS": (
   221	            base + "\n[    5.000000] Kernel panic - not syncing: test\n", "FAIL"),
   222	        "config read failure": (
   223	            base.replace("GB202_R595_CONFIG_BEGIN\n", "GB202_R595_CONFIG_BEGIN\nGB202_R595_CONFIG_READ_FAIL\n"),
   224	            "FAIL"),
   225	        "boundary-mode: module digest deleted": (
   226	            "\n".join(l for l in boundary_case(base, stage2_before=False).split("\n")
   227	                      if not l.startswith("GB202_R595_MODULE_SHA256=")), "FAIL"),
   228	        "GPU BDF enumerated as the audio function before START": (
   229	            base.replace("pci 0000:00:03.0: [10de:2bb1]", "pci 0000:00:03.0: [10de:22e8]", 1), "FAIL"),
   230	        "log cut right after PASS": (
   231	            base[:base.index("GB202_R595_ATTEMPT_PASS") + len("GB202_R595_ATTEMPT_PASS\n")], "FAIL"),
   232	        "second boot appended": (
   233	            base + "\n[    0.000000] Linux version 7.0.0-44-generic (test)\n", "FAIL"),
   234	        "kernel Oops after PASS": (
   235	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\n[    4.94] Oops: 0000 [#1]\n"),
   236	            "FAIL"),
   237	        "empty config block": (
   238	            "\n".join(_drop_config_body(base.split("\n"))), "FAIL"),
   239	        "boundary-mode: split note inside the delimited replay": (
   240	            boundary_case(base, stage2_before=False).replace(
   241	                "GB202_R595_REPLAY_BEGIN", "GB202_R595_REPLAY_BEGIN\n[    4.0] nvidia_rs 0000:00:03.0: bringup", 1),
   242	            "FAIL"),
   243	        "boundary-mode: final sweep missing": (
   244	            boundary_case(base, stage2_before=False).replace(
   245	                "GB202_R595_FINAL_BEGIN\nGB202_R595_FINAL_END\n", ""), "FAIL"),
   246	        "boundary-mode: final sweep could not read dmesg": (
   247	            boundary_case(base, stage2_before=False).replace(
   248	                "GB202_R595_FINAL_BEGIN\n", "GB202_R595_FINAL_BEGIN\nGB202_R595_FINAL_READ_FAIL\n"), "FAIL"),
   249	        "boundary-mode: 0x60 config row missing": (
   250	            "\n".join(l for l in boundary_case(base, stage2_before=False).split("\n")
   251	                      if not l.startswith("00000060  ")), "FAIL"),
   252	        "partial second boot after power-down": (base + "\n[    0.000000] Linux ver", "FAIL"),
   253	        "manifest for a different log": (base, "FAIL", "0", "log_sha256=" + "0" * 64 + "\nrc=0\n"),
   254	        "manifest matching the log": (base, "PASS", "0",
   255	                                      "log_sha256=" + __import__("hashlib").sha256(base.encode()).hexdigest()
   256	                                      + "\nrc=0\n"),
   257	    }
   258	    bad = 0
   259	    for name, case in cases.items():
   260	        text, want = case[0], case[1]
   261	        got = verdict(text, case[2] if len(case) > 2 else "0", case[3] if len(case) > 3 else None)
   262	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
   263	        bad += got != want
   264	    return 1 if bad else 0
   265	
   266	
   267	if __name__ == "__main__":
   268	    sys.exit(main())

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
    11	session id: 01a23f88-452f-7651-bea4-fd33d69cfe95
    12	--------
    13	user
    14	Adversarial review, round 40. Round 39 (reports/codex-review-r595-round39.md) was OPEN with five accidental-log findings, now fixed: tools/blackwell/build_gb202_initramfs.sh checks hexdump's status, delimits the replay with GB202_R595_REPLAY_BEGIN/END and includes Oops/BUG:/Kernel panic/Call Trace in it, and adds a final oops sweep (FINAL_BEGIN/END) after the verdict; tools/blackwell/vfio_gb202_plan.py score() requires exactly one 'Linux version' boot banner, 'reboot: Power down' after PASS, a qemu.rc not older than the log, no Oops/BUG:/Call Trace/Kernel panic anywhere, a config dump with 10de:2bb1 at offset 0 and the 0x100 end line, and (for archives with the module digest) a delimited replay containing only complete records. tools/blackwell/test_vfio_score.py has 39 fixtures, all passing. Same threat model as round 39: accidental logs from our own guest over a shared serial console, not a forger. Report only findings an accidental log could trigger; list fabricated-only gaps as Info. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
    15	codex
    16	I’ll trace the guest’s serial output through the scorer and compare it with the round 39 findings and fixtures. I’ll keep the review read-only.
    17	exec
    18	/bin/bash -lc 'nl -ba reports/codex-review-r595-round39.md' in /mnt/6tb/nvdriver
    19	 succeeded in 0ms:
    20	     1	Reading additional input from stdin...
    21	     2	OpenAI Codex v0.171.0-alpha.13.2
    22	     3	--------
    23	     4	workdir: /mnt/6tb/nvdriver
    24	     5	model: gpt-6.2-astra
    25	     6	provider: openai
    26	     7	approval: never
    27	     8	sandbox: read-only
    28	     9	reasoning effort: high
    29	    10	reasoning summaries: none
    30	    11	session id: 01a23f85-78c1-7950-8ba7-8d4cb3f1f2a3
    31	    12	--------
    32	    13	user
    33	    14	Adversarial review, round 39. Round 38 (reports/codex-review-r595-round38.md) was OPEN with eight findings, now fixed in tools/blackwell/vfio_gb202_plan.py score(): fail-closed on Kernel panic, unresolved/interleaved bring-up notes, CONFIG_READ_FAIL; GPU BDF taken only from pre-START enumeration with conflicting IDs rejected; /init start timestamp as lower bound; legacy records compared as parsed (ts, BDF, id, value); a boundary requires exactly one module digest; the replay must carry, for the GPU, unload status 47530005 = 0 and 47530006 bit0 set after stage 2, 47530007 = 0 after stage 3, and no 47530022 anywhere in the window. tools/blackwell/test_vfio_score.py has 34 fixtures, all passing, including your round-38 counterexamples. Threat model for this scorer: logs come from our own guest /init and kernel over a shared serial console; the failure modes to guard against are accidental (interleaving, truncation, stale records from a reused path, a guest-side failure, a driver-reported failure), not a forger who edits the file. Judge the scorer against that model. Report only findings an accidental log could trigger; list fabricated-log-only gaps separately as Info. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
    34	    15	codex
    35	    16	I’ll trace `score()` against the guest and driver emitters, then check any candidate findings against the accidental-log threat model.
    36	    17	exec
    37	    18	/bin/bash -lc "rg -n 'def score|def |475300|START|enumerat|digest' tools/blackwell/vfio_gb202_plan.py" in /mnt/6tb/nvdriver
    38	    19	 exited 127 in 0ms:
    39	    20	/bin/bash: line 1: rg: command not found
    40	    21	
    41	    22	exec
    42	    23	/bin/bash -lc 'cat -n tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
    43	    24	exec
    44	    25	/bin/bash -lc 'cat reports/codex-review-r595-round38.md' in /mnt/6tb/nvdriver
    45	    26	 succeeded in 0ms:
    46	    27	     1	#!/usr/bin/env python3
    47	    28	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
    48	    29	     3	
    49	    30	     4	    python3 tools/blackwell/test_vfio_score.py
    50	    31	     5	
    51	    32	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
    52	    33	     7	"""
    53	    34	     8	from __future__ import annotations
    54	    35	     9	
    55	    36	    10	import json
    56	    37	    11	import subprocess
    57	    38	    12	import sys
    58	    39	    13	import tempfile
    59	    40	    14	from pathlib import Path
    60	    41	    15	
    61	    42	    16	ROOT = Path(__file__).resolve().parents[2]
    62	    43	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
    63	    44	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
    64	    45	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
    65	    46	    20	
    66	    47	    21	
    67	    48	    22	def verdict(text: str, rc: str = "0") -> str:
    68	    49	    23	    with tempfile.TemporaryDirectory() as d:
    69	    50	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
    70	    51	    25	        log.write_text(text)
    71	    52	    26	        rcf.write_text(rc + "\n")
    72	    53	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
    73	    54	    28	                             capture_output=True, text=True).stdout
    74	    55	    29	        return json.loads(out)["verdict"]
    75	    56	    30	
    76	    57	    31	
    77	    58	    32	def stale_stages(base: str) -> str:
    78	    59	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
    79	    60	    34	    lines = base.split("\n")
    80	    61	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
    81	    62	    36	    moved = []
    82	    63	    37	    for stage in ("00000002", "00000003"):
    83	    64	    38	        for k in range(start + 1, len(lines)):
    84	    65	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
    85	    66	    40	                moved.append(lines.pop(k))
    86	    67	    41	                break
    87	    68	    42	    return "\n".join(lines[:start] + moved + lines[start:])
    88	    69	    43	
    89	    70	    44	
    90	    71	    45	def dup_replay(base: str) -> str:
    91	    72	    46	    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
    92	    73	    47	    moved = stale_stages(base)
    93	    74	    48	    lines = moved.split("\n")
    94	    75	    49	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
    95	    76	    50	    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
    96	    77	    51	    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])
    97	    78	    52	
    98	    79	    53	
    99	    80	    54	def boundary_case(base: str, stage2_before: bool) -> str:
   100	    81	    55	    """A newer-archive log: the boundary record in the replay, stages around it."""
   101	    82	    56	    lines = base.split("\n")
   102	    83	    57	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
   103	    84	    58	    bnd = "[    0.445000] nvrs-attempt-boundary"
   104	    85	    59	    # Newer archives print the loaded module's digest right after START.
   105	    86	    60	    digest = (ROOT / "target/vm-gb202/module.sha256").read_text().strip()
   106	    87	    61	    k = lines.index("GB202_R595_ATTEMPT_START level=1")
   107	    88	    62	    lines.insert(k + 1, "GB202_R595_MODULE_SHA256=" + digest)
   108	    89	    63	    ce += 1
   109	    90	    64	    if stage2_before:
   110	    91	    65	        # Stage 2 replayed before the boundary (and with an older timestamp).
   111	    92	    66	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
   112	    93	    67	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
   113	    94	    68	        lines.insert(ce + 2, bnd)
   114	    95	    69	    else:
   115	    96	    70	        lines.insert(ce + 1, bnd)
   116	    97	    71	    return "\n".join(lines)
   117	    98	    72	
   118	    99	    73	
   119	   100	    74	def _ce(lines):
   120	   101	    75	    return max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
   121	   102	    76	
   122	   103	    77	
   123	   104	    78	def boundary_live_only(base: str) -> str:
   124	   105	    79	    lines = base.split("\n")
   125	   106	    80	    ce = _ce(lines)
   126	   107	    81	    lines = [l for k, l in enumerate(lines)
   127	   108	    82	             if not (k > ce and l.endswith(("47530001 00000002", "47530001 00000003")))]
   128	   109	    83	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
   129	   110	    84	    lines.insert(start + 1, "[    0.440000] nvrs-attempt-boundary")
   130	   111	    85	    return "\n".join(lines)
   131	   112	    86	
   132	   113	    87	
   133	   114	    88	def legacy_single_copy(base: str) -> str:
   134	   115	    89	    lines = base.split("\n")
   135	   116	    90	    ce = _ce(lines)
   136	   117	    91	    cb = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_BEGIN")
   137	   118	    92	    block = lines[cb:ce + 1]
   138	   119	    93	    rest = lines[:cb] + lines[ce + 1:]
   139	   120	    94	    rest = [l for k, l in enumerate(rest)
   140	   121	    95	            if not (k >= cb and l.endswith(("47530001 00000002", "47530001 00000003")))]
   141	   122	    96	    start = rest.index("GB202_R595_ATTEMPT_START level=1")
   142	   123	    97	    return "\n".join(rest[:start + 1] + block + rest[start + 1:])
   143	   124	    98	
   144	   125	    99	
   145	   126	   100	def reverse_replay(base: str) -> str:
   146	   127	   101	    lines = base.split("\n")
   147	   128	   102	    ce = _ce(lines)
   148	   129	   103	    k2 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000002"))
   149	   130	   104	    k3 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000003"))
   150	   131	   105	    lines[k2], lines[k3] = lines[k3], lines[k2]
   151	   132	   106	    return "\n".join(lines)
   152	   133	   107	
   153	   134	   108	
   154	   135	   109	def main() -> int:
   155	   136	   110	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
   156	   137	   111	    assert base.count(SPLIT) == 1
   157	   138	   112	    cases = {
   158	   139	   113	        "attempt 4 as captured": (base, "PASS"),
   159	   140	   114	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
   160	   141	   115	        "FAIL appended to the splitting printk": (
   161	   142	   116	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   162	   143	   117	        "FAIL behind a stray prefix": (
   163	   144	   118	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   164	   145	   119	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
   165	   146	   120	            "FAIL"),
   166	   147	   121	        "second open result split after GB202_": (
   167	   148	   122	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   168	   149	   123	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   169	   150	   124	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   170	   151	   125	        "open and PASS before START": (
   171	   152	   126	            base.replace("GB202_R595_ATTEMPT_START level=1",
   172	   153	   127	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
   173	   154	   128	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
   174	   155	   129	        "stage notes quoted by another driver": (
   175	   156	   130	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
   176	   157	   131	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
   177	   158	   132	            "FAIL"),
   178	   159	   133	        "contradictory module digests": (
   179	   160	   134	            base.replace("GB202_R595_ATTEMPT_START level=1",
   180	   161	   135	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
   181	   162	   136	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
   182	   163	   137	        "FAIL split after G": (
   183	   164	   138	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
   184	   165	   139	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   185	   166	   140	        "FAIL split after GB20": (
   186	   167	   141	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
   187	   168	   142	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
   188	   169	   143	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   189	   170	   144	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   190	   171	   145	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   191	   172	   146	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   192	   173	   147	        "stage records moved before START (replay only after)": (
   193	   174	   148	            stale_stages(base), "FAIL"),
   194	   175	   149	        "full-width domain digits in the BDF": (
   195	   176	   150	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
   196	   177	   151	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
   197	   178	   152	        "live stages before START, replay duplicated after CONFIG_END": (
   198	   179	   153	            dup_replay(base), "FAIL"),
   199	   180	   154	        "boundary-mode: stage 2 before the kernel-log boundary": (
   200	   181	   155	            boundary_case(base, stage2_before=True), "FAIL"),
   201	   182	   156	        "boundary-mode: both stages after the kernel-log boundary": (
   202	   183	   157	            boundary_case(base, stage2_before=False), "PASS"),
   203	   184	   158	        "boundary-mode: boundary and stages only before OPEN_RC": (
   204	   185	   159	            boundary_live_only(base), "FAIL"),
   205	   186	   160	        "legacy: config moved before the live stages, replay deleted": (
   206	   187	   161	            legacy_single_copy(base), "FAIL"),
   207	   188	   162	        "boundary-mode: second boundary before START": (
   208	   189	   163	            "[    0.100000] nvrs-attempt-boundary\n" + boundary_case(base, stage2_before=False), "FAIL"),
   209	   190	   164	        "legacy: replay reversed (stage 3 before stage 2)": (reverse_replay(base), "FAIL"),
   210	   191	   165	        "teardown -EIO in the exit note": (
   211	   192	   166	            base.replace("bringup note 47530007 00000000", "bringup note 47530007 00060005"), "FAIL"),
   212	   193	   167	        "stages attributed to the audio function": (
   213	   194	   168	            base.replace("0000:00:03.0: bringup note 47530001", "0000:00:04.0: bringup note 47530001"),
   214	   195	   169	            "FAIL"),
   215	   196	   170	        "malformed boundary selects legacy": (
   216	   197	   171	            boundary_case(base, stage2_before=False).replace(
   217	   198	   172	                "nvrs-attempt-boundary", "nvrs-attempt-boundary [truncated]"), "FAIL"),
   218	   199	   173	        "legacy pair already present before START": (
   219	   200	   174	            base.replace("GB202_R595_ATTEMPT_START level=1",
   220	   201	   175	                         "[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002\n"
   221	   202	   176	                         "GB202_R595_ATTEMPT_START level=1", 1), "FAIL"),
   222	   203	   177	        "stray CONFIG_END before the real config block": (
   223	   204	   178	            base.replace("GB202_R595_CONFIG_BEGIN", "GB202_R595_CONFIG_END\nGB202_R595_CONFIG_BEGIN", 1),
   224	   205	   179	            "FAIL"),
   225	   206	   180	        "unload status non-zero": (
   226	   207	   181	            base.replace("bringup note 47530005 00000000", "bringup note 47530005 80000040"), "FAIL"),
   227	   208	   182	        "HALTED clear": (
   228	   209	   183	            base.replace("bringup note 47530006 00000003", "bringup note 47530006 00000002"), "FAIL"),
   229	   210	   184	        "post-init error note present": (
   230	   211	   185	            base.replace("bringup note 47530021 c2000006",
   231	   212	   186	                         "bringup note 47530021 c2000006\n[    4.762720] nvidia_rs 0000:00:03.0: "
   232	   213	   187	                         "bringup note 47530022 00000040"), "FAIL"),
   233	   214	   188	        "interleaved park note from attempt 1": (
   234	   215	   189	            base.replace("GB202_R595_ATTEMPT_PASS\n", "nvidia-rs-0000:00:03.0: Input/output error"
   235	   216	   190	                         "vidia_rs 0000:00:03.0: bringup note 47530005 dead0001\n"
   236	   217	   191	                         "GB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   237	   218	   192	        "guest kernel panic after PASS": (
   238	   219	   193	            base + "\n[    5.000000] Kernel panic - not syncing: test\n", "FAIL"),
   239	   220	   194	        "config read failure": (
   240	   221	   195	            base.replace("GB202_R595_CONFIG_BEGIN\n", "GB202_R595_CONFIG_BEGIN\nGB202_R595_CONFIG_READ_FAIL\n"),
   241	   222	   196	            "FAIL"),
   242	   223	   197	        "boundary-mode: module digest deleted": (
   243	   224	   198	            "\n".join(l for l in boundary_case(base, stage2_before=False).split("\n")
   244	   225	   199	                      if not l.startswith("GB202_R595_MODULE_SHA256=")), "FAIL"),
   245	   226	   200	        "GPU BDF enumerated as the audio function before START": (
   246	   227	   201	            base.replace("pci 0000:00:03.0: [10de:2bb1]", "pci 0000:00:03.0: [10de:22e8]", 1), "FAIL"),
   247	   228	   202	    }
   248	   229	   203	    bad = 0
   249	   230	   204	    for name, case in cases.items():
   250	   231	   205	        text, want = case[0], case[1]
   251	   232	   206	        got = verdict(text, case[2] if len(case) > 2 else "0")
   252	   233	   207	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
   253	   234	   208	        bad += got != want
   254	   235	   209	    return 1 if bad else 0
   255	   236	   210	
   256	   237	   211	
   257	   238	   212	if __name__ == "__main__":
   258	   239	   213	    sys.exit(main())
   259	   240	
   260	   241	exec
   261	   242	/bin/bash -lc "rg -n 'CONFIG_READ_FAIL|VFIO_GB202|GB202_REPLAY|47530005|47530022|BLACKWELL_VFIO' --glob '"'!reports/**'"' | head -240" in /mnt/6tb/nvdriver
   262	   243	 succeeded in 0ms:
   263	   244	Reading additional input from stdin...
   264	   245	OpenAI Codex v0.171.0-alpha.13.2
   265	   246	--------
   266	   247	workdir: /mnt/6tb/nvdriver
   267	   248	model: gpt-6.2-astra
   268	   249	provider: openai
   269	   250	approval: never
   270	   251	sandbox: read-only
   271	   252	reasoning effort: high
   272	   253	reasoning summaries: none
   273	   254	session id: 01a23f82-98b0-76d2-b6b1-e0dda1eb4ae5
   274	   255	--------
   275	   256	user
   276	   257	Adversarial review, round 38, narrow. Round 37 (reports/codex-review-r595-round37.md) was OPEN with five findings; fixed in tools/blackwell/vfio_gb202_plan.py score(): any 47530005 dead* note or nonzero 47530007 fails, and a zero 47530007 for the GPU is required; the GPU BDF is the single function the guest kernel enumerated as [10de:2bb1] and stage records must name it; malformed boundary text fails and archives that print the module digest must carry a valid boundary; a legacy pair fails if either identical record appears before START; exactly one config block ordered OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS. tools/blackwell/test_vfio_score.py has 26 fixtures including your round-37 counterexamples. Try again, in both modes, to construct a log with a failure that scores PASS. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
   277	   258	codex
   278	   259	I’ll read the scorer and round 37 report, then test candidate logs in memory against both modes without touching files or hardware.
   279	   260	exec
   280	   261	/bin/bash -lc "rg -n '"'^(def |class )|4753000|CONFIG_|boundary'"' tools/blackwell/vfio_gb202_plan.py" in /mnt/6tb/nvdriver
   281	   262	 exited 127 in 0ms:
   282	   263	/bin/bash: line 1: rg: command not found
   283	   264	
   284	   265	exec
   285	   266	/bin/bash -lc pwd in /mnt/6tb/nvdriver
   286	   267	exec
   287	   268	/bin/bash -lc 'cat tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
   288	   269	 succeeded in 0ms:
   289	   270	/mnt/6tb/nvdriver
   290	   271	
   291	   272	exec
   292	   273	/bin/bash -lc 'cat reports/codex-review-r595-round37.md' in /mnt/6tb/nvdriver
   293	   274	 succeeded in 0ms:
   294	   275	#!/usr/bin/env python3
   295	   276	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
   296	   277	
   297	   278	    python3 tools/blackwell/test_vfio_score.py
   298	   279	
   299	   280	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
   300	   281	"""
   301	   282	from __future__ import annotations
   302	   283	
   303	   284	import json
   304	   285	import subprocess
   305	   286	import sys
   306	   287	import tempfile
   307	   288	from pathlib import Path
   308	   289	
   309	   290	ROOT = Path(__file__).resolve().parents[2]
   310	   291	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
   311	   292	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
   312	   293	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   313	   294	
   314	   295	
   315	   296	def verdict(text: str, rc: str = "0") -> str:
   316	   297	    with tempfile.TemporaryDirectory() as d:
   317	   298	        log, rcf = Path(d) / "log", Path(d) / "rc"
   318	   299	        log.write_text(text)
   319	   300	        rcf.write_text(rc + "\n")
   320	   301	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
   321	   302	                             capture_output=True, text=True).stdout
   322	   303	        return json.loads(out)["verdict"]
   323	   304	
   324	   305	
   325	   306	def stale_stages(base: str) -> str:
   326	   307	    """Moves the live console copies of the stage-2/3 records to before START."""
   327	   308	    lines = base.split("\n")
   328	   309	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
   329	   310	    moved = []
   330	   311	    for stage in ("00000002", "00000003"):
   331	   312	        for k in range(start + 1, len(lines)):
   332	   313	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
   333	   314	                moved.append(lines.pop(k))
   334	   315	                break
   335	   316	    return "\n".join(lines[:start] + moved + lines[start:])
   336	   317	
   337	   318	
   338	   319	def dup_replay(base: str) -> str:
   339	   320	    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
   340	   321	    moved = stale_stages(base)
   341	   322	    lines = moved.split("\n")
   342	   323	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
   343	   324	    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
   344	   325	    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])
   345	   326	
   346	   327	
   347	   328	def boundary_case(base: str, stage2_before: bool) -> str:
   348	   329	    """A newer-archive log: the boundary record in the replay, stages around it."""
   349	   330	    lines = base.split("\n")
   350	   331	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
   351	   332	    bnd = "[    0.440000] nvrs-attempt-boundary"
   352	   333	    if stage2_before:
   353	   334	        # Stage 2 replayed before the boundary (and with an older timestamp).
   354	   335	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
   355	   336	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
   356	   337	        lines.insert(ce + 2, bnd)
   357	   338	    else:
   358	   339	        lines.insert(ce + 1, bnd)
   359	   340	    return "\n".join(lines)
   360	   341	
   361	   342	
   362	   343	def _ce(lines):
   363	   344	    return max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
   364	   345	
   365	   346	
   366	   347	def boundary_live_only(base: str) -> str:
   367	   348	    lines = base.split("\n")
   368	   349	    ce = _ce(lines)
   369	   350	    lines = [l for k, l in enumerate(lines)
   370	   351	             if not (k > ce and l.endswith(("47530001 00000002", "47530001 00000003")))]
   371	   352	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
   372	   353	    lines.insert(start + 1, "[    0.440000] nvrs-attempt-boundary")
   373	   354	    return "\n".join(lines)
   374	   355	
   375	   356	
   376	   357	def legacy_single_copy(base: str) -> str:
   377	   358	    lines = base.split("\n")
   378	   359	    ce = _ce(lines)
   379	   360	    cb = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_BEGIN")
   380	   361	    block = lines[cb:ce + 1]
   381	   362	    rest = lines[:cb] + lines[ce + 1:]
   382	   363	    rest = [l for k, l in enumerate(rest)
   383	   364	            if not (k >= cb and l.endswith(("47530001 00000002", "47530001 00000003")))]
   384	   365	    start = rest.index("GB202_R595_ATTEMPT_START level=1")
   385	   366	    return "\n".join(rest[:start + 1] + block + rest[start + 1:])
   386	   367	
   387	   368	
   388	   369	def reverse_replay(base: str) -> str:
   389	   370	    lines = base.split("\n")
   390	   371	    ce = _ce(lines)
   391	   372	    k2 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000002"))
   392	   373	    k3 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000003"))
   393	   374	    lines[k2], lines[k3] = lines[k3], lines[k2]
   394	   375	    return "\n".join(lines)
   395	   376	
   396	   377	
   397	   378	def main() -> int:
   398	   379	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
   399	   380	    assert base.count(SPLIT) == 1
   400	   381	    cases = {
   401	   382	        "attempt 4 as captured": (base, "PASS"),
   402	   383	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
   403	   384	        "FAIL appended to the splitting printk": (
   404	   385	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   405	   386	        "FAIL behind a stray prefix": (
   406	   387	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   407	   388	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
   408	   389	            "FAIL"),
   409	   390	        "second open result split after GB202_": (
   410	   391	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   411	   392	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   412	   393	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   413	   394	        "open and PASS before START": (
   414	   395	            base.replace("GB202_R595_ATTEMPT_START level=1",
   415	   396	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
   416	   397	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
   417	   398	        "stage notes quoted by another driver": (
   418	   399	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
   419	   400	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
   420	   401	            "FAIL"),
   421	   402	        "contradictory module digests": (
   422	   403	            base.replace("GB202_R595_ATTEMPT_START level=1",
   423	   404	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
   424	   405	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
   425	   406	        "FAIL split after G": (
   426	   407	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
   427	   408	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   428	   409	        "FAIL split after GB20": (
   429	   410	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
   430	   411	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
   431	   412	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   432	   413	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   433	   414	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   434	   415	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   435	   416	        "stage records moved before START (replay only after)": (
   436	   417	            stale_stages(base), "FAIL"),
   437	   418	        "full-width domain digits in the BDF": (
   438	   419	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
   439	   420	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
   440	   421	        "live stages before START, replay duplicated after CONFIG_END": (
   441	   422	            dup_replay(base), "FAIL"),
   442	   423	        "boundary-mode: stage 2 before the kernel-log boundary": (
   443	   424	            boundary_case(base, stage2_before=True), "FAIL"),
   444	   425	        "boundary-mode: both stages after the kernel-log boundary": (
   445	   426	            boundary_case(base, stage2_before=False), "PASS"),
   446	   427	        "boundary-mode: boundary and stages only before OPEN_RC": (
   447	   428	            boundary_live_only(base), "FAIL"),
   448	   429	        "legacy: config moved before the live stages, replay deleted": (
   449	   430	            legacy_single_copy(base), "FAIL"),
   450	   431	        "boundary-mode: second boundary before START": (
   451	   432	            "[    0.100000] nvrs-attempt-boundary\n" + boundary_case(base, stage2_before=False), "FAIL"),
   452	   433	        "legacy: replay reversed (stage 3 before stage 2)": (reverse_replay(base), "FAIL"),
   453	   434	        "teardown -EIO in the exit note": (
   454	   435	            base.replace("bringup note 47530007 00000000", "bringup note 47530007 00060005"), "FAIL"),
   455	   436	        "stages attributed to the audio function": (
   456	   437	            base.replace("0000:00:03.0: bringup note 47530001", "0000:00:04.0: bringup note 47530001"),
   457	   438	            "FAIL"),
   458	   439	        "malformed boundary selects legacy": (
   459	   440	            boundary_case(base, stage2_before=False).replace(
   460	   441	                "nvrs-attempt-boundary", "nvrs-attempt-boundary [truncated]"), "FAIL"),
   461	   442	        "legacy pair already present before START": (
   462	   443	            base.replace("GB202_R595_ATTEMPT_START level=1",
   463	   444	                         "[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002\n"
   464	   445	                         "GB202_R595_ATTEMPT_START level=1", 1), "FAIL"),
   465	   446	        "stray CONFIG_END before the real config block": (
   466	   447	            base.replace("GB202_R595_CONFIG_BEGIN", "GB202_R595_CONFIG_END\nGB202_R595_CONFIG_BEGIN", 1),
   467	   448	            "FAIL"),
   468	   449	    }
   469	   450	    bad = 0
   470	   451	    for name, case in cases.items():
   471	   452	        text, want = case[0], case[1]
   472	   453	        got = verdict(text, case[2] if len(case) > 2 else "0")
   473	   454	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
   474	   455	        bad += got != want
   475	   456	    return 1 if bad else 0
   476	   457	
   477	   458	
   478	   459	if __name__ == "__main__":
   479	   460	    sys.exit(main())
   480	   461	
   481	   462	 succeeded in 0ms:
   482	   463	Reading additional input from stdin...
   483	   464	OpenAI Codex v0.171.0-alpha.13.2
   484	   465	--------
   485	   466	workdir: /mnt/6tb/nvdriver
   486	   467	model: gpt-6.2-astra
   487	   468	provider: openai
   488	   469	approval: never
   489	   470	sandbox: read-only
   490	   471	reasoning effort: high
   491	   472	reasoning summaries: none
   492	   473	session id: 01a23f80-9201-7760-927a-dd8c407013c0
   493	   474	--------
   494	   475	user
   495	   476	Adversarial review, round 37, narrow. Round 36 (reports/codex-review-r595-round36.md) was OPEN. The stage-evidence block of tools/blackwell/vfio_gb202_plan.py score() was rewritten with positional windows: live = (START, OPEN_RC), replay = (last CONFIG_END, PASS), requiring START < OPEN_RC < CONFIG_END < PASS; boundary mode needs exactly one 'nvrs-attempt-boundary' record in the whole log, inside the replay window, and exactly one stage 2 and one stage 3 after it, same valid BDF, 2 before 3 by position and timestamp, stage 2 newer than the boundary; legacy mode needs the identical ordered pair (exactly one of each) live and in the replay. tools/blackwell/test_vfio_score.py now has 21 fixtures including your four round-36 counterexamples. Try again, in both modes, to construct a log with a failure that scores PASS. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
   496	   477	codex
   497	   478	I’ll check the scorer and its fixtures, then test candidate logs in memory against both modes.
   498	   479	exec
   499	   480	/bin/bash -lc 'cat reports/codex-review-r595-round36.md' in /mnt/6tb/nvdriver
   500	   481	 succeeded in 0ms:
   501	   482	Reading additional input from stdin...
   502	   483	OpenAI Codex v0.171.0-alpha.13.2
   503	   484	--------
   504	   485	workdir: /mnt/6tb/nvdriver
   505	   486	model: gpt-6.2-astra
   506	   487	provider: openai
   507	   488	approval: never
   508	   489	sandbox: read-only
   509	   490	reasoning effort: high
   510	   491	reasoning summaries: none
   511	   492	session id: 01a23f7f-54f8-7a91-b38a-937a3d0e2859
   512	   493	--------
   513	   494	user
   514	   495	Adversarial review, round 36, narrow. Round 35 (reports/codex-review-r595-round35.md) was OPEN with two false PASS cases. Verify only the fixes in tools/blackwell/vfio_gb202_plan.py score(): newer archives (tools/blackwell/build_gb202_initramfs.sh) write 'nvrs-attempt-boundary' to /dev/kmsg before insmod and replay it with the notes; then only stage records after that record with a later timestamp count, and more than one boundary fails. Legacy logs (no boundary) require each stage record live between START and OPEN_RC and the identical record again in the replay after the last CONFIG_END before PASS. tools/blackwell/test_vfio_score.py has 17 fixtures including your two round-35 cases and boundary-mode cases. Try again to construct a FAIL log that scores PASS, in both modes. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
   515	   496	codex
   516	   497	I’ll read the round‑35 findings and the scoring and logging code, then run the fixtures and test both modes with in-memory logs.
   517	   498	exec
   518	   499	/bin/bash -lc "rg -n 'boundary|CONFIG_END|OPEN_RC|START|PASS|dmesg|stage|insmod' tools/blackwell/build_gb202_initramfs.sh" in /mnt/6tb/nvdriver
   519	   500	 exited 127 in 0ms:
   520	   501	/bin/bash: line 1: rg: command not found
   521	   502	
   522	   503	exec
   523	   504	/bin/bash -lc "rg -n 'def score|BOUNDARY|boundary|CONFIG_END|OPEN_RC|START|PASS|stage' tools/blackwell/vfio_gb202_plan.py" in /mnt/6tb/nvdriver
   524	   505	exec
   525	   506	/bin/bash -lc 'nl -ba reports/codex-review-r595-round35.md' in /mnt/6tb/nvdriver
   526	   507	 exited 127 in 0ms:
   527	   508	/bin/bash: line 1: rg: command not found
   528	   509	
   529	   510	 succeeded in 0ms:
   530	   511	     1	Reading additional input from stdin...
   531	   512	     2	OpenAI Codex v0.171.0-alpha.13.2
   532	   513	     3	--------
   533	   514	     4	workdir: /mnt/6tb/nvdriver
   534	   515	     5	model: gpt-6.2-astra
   535	   516	     6	provider: openai
   536	   517	     7	approval: never
   537	   518	     8	sandbox: read-only
   538	   519	     9	reasoning effort: high
   539	   520	    10	reasoning summaries: none
   540	   521	    11	session id: 01a23f7c-e341-7930-ba3d-7729a3163b90
   541	   522	    12	--------
   542	   523	    13	user
   543	   524	    14	Adversarial review, round 35, narrow. Round 34 (reports/codex-review-r595-round34.md) was OPEN. Verify only: (1) tools/blackwell/vfio_gb202_plan.py: freshness (guest prints GB202_R595_START_UPTIME after START, built by tools/blackwell/build_gb202_initramfs.sh; stage records must be newer; legacy logs without it need both the live copy and the replay of a stage record after START); ASCII-only NOTE_RE/MARKER_RE with domain [0-9a-f]{4} and function [0-7]. tools/blackwell/test_vfio_score.py has 14 fixtures including your stale-stage and full-width-BDF cases. Try again to construct a FAIL that scores PASS. (2) kernel-open/nvidia/pci_adapter.c samples time after the config read; src/nvidia/kernel/pci-fixtures.c now tests clear (0), stuck (-EBUSY), a slow read crossing the deadline (-EBUSY) and a read error (-EIO) via src/nvidia/kernel/pci_mock.h. (3) reports/blackwell-gb202-r595-attempt-4-analysis.md now separates what the drain establishes from what it assumes (TC0, HDA quiescence, physical ATS/PRI). Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
   544	   525	    15	codex
   545	   526	    16	I’ll check the three round-34 items, run the fixtures where the read-only workspace permits, and test the scorer with in-memory log variants.
   546	   527	    17	exec
   547	   528	    18	/bin/bash -lc 'nl -ba tools/blackwell/vfio_gb202_plan.py' in /mnt/6tb/nvdriver
   548	   529	    19	exec
   549	   530	    20	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
   550	   531	    21	 succeeded in 0ms:
   551	   532	    22	     1	#!/usr/bin/env python3
   552	   533	    23	     2	"""Read-only preflight and launch plan for the first R595 GSP boot of the RTX PRO 6000
   553	   534	    24	     3	Blackwell (GB202, 10de:2bb1) inside a disposable VFIO guest.
   554	   535	    25	     4	
   555	   536	    26	     5	This tool never binds, unbinds, loads modules or starts QEMU. It checks what can be
   556	   537	    27	     6	checked without touching the GPU and prints the exact steps for the operator session,
   557	   538	    28	     7	which needs the user's and Muse's explicit go (the GPU drives the desktop).
   558	   539	    29	     8	
   559	   540	    30	     9	Acceptance for the first attempt (Codex round 6): one bounded first-open at a bring-up
   560	   541	    31	    10	level < 9 with `runtime_engines=0`; success = bring-up note `47530001 00000003`
   561	   542	    32	    11	(INIT_DONE, unload RPC answered, valid HALTED). Any other outcome is a failed attempt and
   562	   543	    33	    12	the guest is disposed of; the GPU is not returned to the desktop driver before a
   563	   544	    34	    13	verified function-level reset.
   564	   545	    35	    14	"""
   565	   546	    36	    15	from __future__ import annotations
   566	   547	    37	    16	
   567	   548	    38	    17	import argparse
   568	   549	    39	    18	import hashlib
   569	   550	    40	    19	import json
   570	   551	    41	    20	import os
   571	   552	    42	    21	import re
   572	   553	    43	    22	import subprocess
   573	   554	    44	    23	from pathlib import Path
   574	   555	    45	    24	
   575	   556	    46	    25	ROOT = Path(__file__).resolve().parents[2]
   576	   557	    47	    26	GPU = "0000:01:00.0"
   577	   558	    48	    27	FW = Path("/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
   578	   559	    49	    28	# The whole IOMMU group as recorded on this workstation: GPU + its HDA function.
   579	   560	    50	    29	EXPECTED_GROUP = {"0000:01:00.0": "0x10de:0x2bb1", "0000:01:00.1": "0x10de:0x22e8"}
   580	   561	    51	    30	ARCHIVE = ROOT / "target/vm-gb202/initramfs.cpio.gz"
   581	   562	    52	    31	
   582	   563	    53	    32	
   583	   564	    54	    33	def sha256(p: Path) -> str | None:
   584	   565	    55	    34	    try:
   585	   566	    56	    35	        h = hashlib.sha256()
   586	   567	    57	    36	        with p.open("rb") as f:
   587	   568	    58	    37	            for chunk in iter(lambda: f.read(1 << 20), b""):
   588	   569	    59	    38	                h.update(chunk)
   589	   570	    60	    39	        return h.hexdigest()
   590	   571	    61	    40	    except OSError:
   591	   572	    62	    41	        return None
   592	   573	    63	    42	
   593	   574	    64	    43	
   594	   575	    65	    44	def rd(p: Path) -> str | None:
   595	   576	    66	    45	    try:
   596	   577	    67	    46	        return p.read_text().strip()
   597	   578	    68	    47	    except OSError:
   598	   579	    69	    48	        return None
   599	   580	    70	    49	
   600	   581	    71	    50	
   601	   582	    72	    51	def preflight(gpu: str) -> dict:
   602	   583	    73	    52	    dev = Path("/sys/bus/pci/devices") / gpu
   603	   584	    74	    53	    checks: dict[str, object] = {}
   604	   585	    75	    54	    problems: list[str] = []
   605	   586	    76	    55	    grp = dev / "iommu_group/devices"
   606	   587	    77	    56	    members = sorted(p.name for p in grp.iterdir()) if grp.exists() else []
   607	   588	    78	    57	    checks["iommu_group"] = members
   608	   589	    79	    58	    funcs = {}
   609	   590	    80	    59	    for m in members:
   610	   591	    81	    60	        d = Path("/sys/bus/pci/devices") / m
   611	   592	    82	    61	        drv = d / "driver"
   612	   593	    83	    62	        funcs[m] = {
   613	   594	    84	    63	            "id": f"{rd(d / 'vendor')}:{rd(d / 'device')}",
   614	   595	    85	    64	            "class": rd(d / "class"),
   615	   596	    86	    65	            "driver": drv.resolve().name if drv.exists() else None,
   616	   597	    87	    66	        }
   617	   598	    88	    67	    checks["functions"] = funcs
   618	   599	    89	    68	    if {m: f["id"] for m, f in funcs.items()} != EXPECTED_GROUP:
   619	   600	    90	    69	        problems.append(f"IOMMU group is not exactly {EXPECTED_GROUP}: {members}")
   620	   601	    91	    70	    # BAR sizes: the guest's 64-bit PCI hole must hold BAR1 (and BAR3).
   621	   602	    92	    71	    bars = []
   622	   603	    93	    72	    res = rd(dev / "resource") or ""
   623	   604	    94	    73	    for i, line in enumerate(res.splitlines()[:6]):
   624	   605	    95	    74	        start, end, flags = (int(x, 16) for x in line.split())
   625	   606	    96	    75	        if start:
   626	   607	    97	    76	            bars.append({"bar": i, "start": hex(start), "size": end - start + 1, "flags": hex(flags)})
   627	   608	    98	    77	    checks["bars"] = bars
   628	   609	    99	    78	    # BAR0: 32-bit non-prefetchable registers (>= 16 MiB); a distinct 64-bit prefetchable
   629	   610	   100	    79	    # FB BAR of >= 1 GiB (IORESOURCE_MEM 0x200, _PREFETCH 0x2000, _MEM_64 0x100000).
   630	   611	   101	    80	    by = {b["bar"]: b for b in bars}
   631	   612	   102	    81	    b0, b1 = by.get(0), by.get(1)
   632	   613	   103	    82	    # IORESOURCE_DISABLED 0x10000000, IORESOURCE_UNSET 0x20000000: not usable.
   633	   614	   104	    83	    bad = 0x30000000
   634	   615	   105	    84	    if (not b0 or b0["size"] < 16 << 20 or int(b0["flags"], 16) & 0x2000
   635	   616	   106	    85	            or not int(b0["flags"], 16) & 0x200 or int(b0["flags"], 16) & bad):  # IORESOURCE_MEM
   636	   617	   107	    86	        problems.append("BAR0 is not a >=16 MiB non-prefetchable memory BAR")
   637	   618	   108	    87	    if b1 and int(b1["flags"], 16) & bad:
   638	   619	   109	    88	        problems.append("BAR1 is disabled or unassigned")
   639	   620	   110	    89	    if not b1 or b1["size"] < 1 << 30 or (int(b1["flags"], 16) & 0x102200) != 0x102200:
   640	   621	   111	    90	        problems.append("BAR1 is not a >=1 GiB 64-bit prefetchable FB BAR")
   641	   622	   112	    91	    sub = f"{rd(dev / 'subsystem_vendor')}:{rd(dev / 'subsystem_device')}"
   642	   623	   113	    92	    checks["subsystem"] = sub
   643	   624	   114	    93	    if sub != "0x10de:0x204b":
   644	   625	   115	    94	        problems.append(f"subsystem {sub} is not the recorded 10de:204b")
   645	   626	   116	    95	    hole = 1 << 37  # 128 GiB
   646	   627	   117	    96	    need = sum(b["size"] for b in bars if int(b["flags"], 16) & 0x00100000)  # IORESOURCE_MEM_64
   647	   628	   118	    97	    while hole < 2 * need:
   648	   629	   119	    98	        hole <<= 1
   649	   630	   120	    99	    checks["pci_hole64_bytes"] = hole
   650	   631	   121	   100	    # Guest pieces.
   651	   632	   122	   101	    kver = os.uname().release
   652	   633	   123	   102	    vmlinuz = ROOT / "target/vm/vmlinuz"
   653	   634	   124	   103	    vm_ok = vmlinuz.is_file() and vmlinuz.stat().st_size > 0
   654	   635	   125	   104	    if vm_ok:
   655	   636	   126	   105	        out = subprocess.run(["file", "-b", str(vmlinuz)], capture_output=True, text=True).stdout
   656	   637	   127	   106	        vm_ok = f"version {kver} " in out
   657	   638	   128	   107	    checks["guest_kernel"] = {"path": str(vmlinuz), "ok": vm_ok}
   658	   639	   129	   108	    if not vm_ok:
   659	   640	   130	   109	        problems.append(f"target/vm/vmlinuz missing or not {kver}")
   660	   641	   131	   110	    # The guest archive (tools/blackwell/build_gb202_initramfs.sh) carries the module and
   661	   642	   132	   111	    # the firmware itself; no 9p mounts are used.
   662	   643	   133	   112	    built = rd(ROOT / "target/vm-gb202/module.sha256")
   663	   644	   134	   113	    checks["archive"] = {"path": str(ARCHIVE), "exists": ARCHIVE.is_file(),
   664	   645	   135	   114	                         "module_sha256": built, "level": rd(ROOT / "target/vm-gb202/level")}
   665	   646	   136	   115	    if not ARCHIVE.is_file() or not built:
   666	   647	   137	   116	        problems.append("GB202 guest archive missing (run tools/blackwell/build_gb202_initramfs.sh)")
   667	   648	   138	   117	    ko = ROOT / "kernel-open/nvidia_rs.ko"
   668	   649	   139	   118	    checks["module"] = {"path": str(ko), "sha256": sha256(ko)}
   669	   650	   140	   119	    if built and checks["module"]["sha256"] != built:
   670	   651	   141	   120	        problems.append("archive module differs from kernel-open/nvidia_rs.ko (rebuild the archive)")
   671	   652	   142	   121	    if ARCHIVE.is_file():
   672	   653	   143	   122	        # What the guest will really load: hash the members inside the compressed archive.
   673	   654	   144	   123	        def member_bytes(name: str) -> bytes | None:
   674	   655	   145	   124	            r = subprocess.run(["bash", "-o", "pipefail", "-c",
   675	   656	   146	   125	                                f"gzip -dc '{ARCHIVE}' | cpio -i --quiet --to-stdout '{name}'"],
   676	   657	   147	   126	                               capture_output=True)
   677	   658	   148	   127	            return r.stdout if r.returncode == 0 and r.stdout else None
   678	   659	   149	   128	
   679	   660	   150	   129	        def member(name: str) -> str | None:
   680	   661	   151	   130	            b = member_bytes(name)
   681	   662	   152	   131	            return hashlib.sha256(b).hexdigest() if b is not None else None
   682	   663	   153	   132	        if subprocess.run(["gzip", "-t", str(ARCHIVE)]).returncode != 0:
   683	   664	   154	   133	            problems.append("archive is truncated or corrupt")
   684	   665	   155	   134	        inner_ko = member("nvidia_rs.ko")
   685	   666	   156	   135	        inner_fw = member("lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
   686	   667	   157	   136	        checks["archive"].update(inner_module=inner_ko, inner_firmware=inner_fw)
   687	   668	   158	   137	        if inner_ko != built:
   688	   669	   159	   138	            problems.append("module inside the archive differs from its recorded digest")
   689	   670	   160	   139	        if inner_fw != rd(ROOT / "target/vm-gb202/firmware.sha256"):
   690	   671	   161	   140	            problems.append("firmware inside the archive differs from its recorded digest")
   691	   672	   162	   141	        if rd(ROOT / "target/vm-gb202/gate") != "1":
   692	   673	   163	   142	            problems.append("archived module is not a gate-enabled build")
   693	   674	   164	   143	        try:
   694	   675	   165	   144	            report = json.loads(rd(ROOT / "target/vm-gb202/audit-report.json") or "{}")
   695	   676	   166	   145	        except ValueError:
   696	   677	   167	   146	            report = {}
   697	   678	   168	   147	        checks["archive"]["audited_module"] = report.get("module_sha256")
   698	   679	   169	   148	        # The audit must have passed for the very module inside the archive.
   699	   680	   170	   149	        if report.get("passed") is not True or not inner_ko or report.get("module_sha256") != inner_ko:
   700	   681	   171	   150	            problems.append("no passing tools/check_kernel_module.py audit of the archived module")
   701	   682	   172	   151	        init = member_bytes("init") or b""
   702	   683	   173	   152	        # The level on the insmod line itself (1..8, not a prefix of a longer number).
   703	   684	   174	   153	        m = re.search(rb"^elif insmod /nvidia_rs\.ko [^\n]*\bbringup=([1-8])(?![0-9])", init, re.M)
   704	   685	   175	   154	        checks["archive"]["init_level"] = m.group(1).decode() if m else None
   705	   686	   176	   155	    # The binary decides, not the source: the module carries NV_RS_R595_GB20X_GATE=<0|1>.
   706	   687	   177	   156	    marker = subprocess.run(f"strings '{ko}' | grep -ao 'NV_RS_R595_GB20X_GATE=[01]' | head -1",
   707	   688	   178	   157	                            shell=True, capture_output=True, text=True).stdout.strip()
   708	   689	   179	   158	    checks["gate_in_module"] = marker or None
   709	   690	   180	   159	    if marker != "NV_RS_R595_GB20X_GATE=1":
   710	   691	   181	   160	        problems.append("kernel-open/nvidia_rs.ko is not a gate-enabled build")
   711	   692	   182	   161	    checks["firmware"] = {"path": str(FW), "sha256": sha256(FW)}
   712	   693	   183	   162	    if checks["firmware"]["sha256"] is None:
   713	   694	   184	   163	        problems.append(f"{FW} missing")
   714	   695	   185	   164	    checks["host_iommu_pt"] = "iommu=pt" in (rd(Path("/proc/cmdline")) or "")
   715	   696	   186	   165	    return {"checks": checks, "problems": problems}
   716	   697	   187	   166	
   717	   698	   188	   167	
   718	   699	   189	   168	def plan(gpu: str, pf: dict, level: int) -> list[str]:
   719	   700	   190	   169	    if pf["problems"]:
   720	   701	   191	   170	        # No executable handoff or launch steps while anything is unresolved.
   721	   702	   192	   171	        return ["# NOT READY: resolve the problems above, rebuild the archive, rerun."]
   722	   703	   193	   172	    hole = pf["checks"]["pci_hole64_bytes"] >> 30
   723	   704	   194	   173	    fns = pf["checks"]["iommu_group"]
   724	   705	   195	   174	    return [
   725	   706	   196	   175	        "# Offline, before any handoff (no GPU access):",
   726	   707	   197	   176	        "#   build with R595_GB20X_FSP_BOOT_ENABLED = true; python3 tools/check_kernel_module.py",
   727	   708	   198	   177	        f"#   sh tools/blackwell/build_gb202_initramfs.sh kernel-open/nvidia_rs.ko {level}",
   728	   709	   199	   178	        "#   rerun this preflight: it must print READY.",
   729	   710	   200	   179	        "# 0. Operator + Muse: stop the desktop session on this GPU and every GPU job;",
   730	   711	   201	   180	        "#    confirm nothing holds /dev/nvidia*; keep SSH access to the host.",
   731	   712	   202	   181	        "# 1. Hand the whole IOMMU group to vfio-pci (both functions):",
   732	   713	   203	   182	        *[f"echo {f} | sudo tee /sys/bus/pci/devices/{f}/driver/unbind; "
   733	   714	   204	   183	          f"echo vfio-pci | sudo tee /sys/bus/pci/devices/{f}/driver_override; "
   734	   715	   205	   184	          f"echo {f} | sudo tee /sys/bus/pci/drivers/vfio-pci/bind" for f in fns],
   735	   716	   206	   185	        "# 2. One disposable guest, bounded from the host; serial and exit status are kept:",
   736	   717	   207	   186	        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
   737	   718	   208	   187	        f"-global q35-pcihost.pci-hole64-size={hole}G "
   738	   719	   209	   188	        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
   739	   720	   210	   189	        + " -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz "
   740	   721	   211	   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
   741	   722	   212	   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
   742	   723	   213	   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
   743	   724	   214	   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
   744	   725	   215	   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
   745	   726	   216	   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
   746	   727	   217	   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
   747	   728	   218	   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
   748	   729	   219	   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
   749	   730	   220	   199	        "#    return it to the stock driver.",
   750	   731	   221	   200	    ]
   751	   732	   222	   201	
   752	   733	   223	   202	
   753	   734	   224	   203	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
   754	   735	   225	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
   755	   736	   226	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
   756	   737	   227	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
   757	   738	   228	   207	                       r"START_UPTIME=[0-9]+\.[0-9]+|"
   758	   739	   229	   208	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
   759	   740	   230	   209	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
   760	   741	   231	   210	
   761	   742	   232	   211	
   762	   743	   233	   212	def score(log: Path, rc_file: Path) -> int:
   763	   744	   234	   213	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
   764	   745	   235	   214	
   765	   746	   236	   215	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
   766	   747	   237	   216	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
   767	   748	   238	   217	    record on the shared console; START, open result and PASS appear once each, in that
   768	   749	   239	   218	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
   769	   750	   240	   219	    records on one BDF between START and PASS."""
   770	   751	   241	   220	    raw = log.read_text(errors="replace") if log.is_file() else ""
   771	   752	   242	   221	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
   772	   753	   243	   222	    problems = []
   773	   754	   244	   223	    out: list[str] = []
   774	   755	   245	   224	    i = 0
   775	   756	   246	   225	    while i < len(lines):
   776	   757	   247	   226	        l = lines[i]
   777	   758	   248	   227	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
   778	   759	   249	   228	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
   779	   760	   250	   229	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
   780	   761	   251	   230	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
   781	   762	   252	   231	            out.append(m.group(2))
   782	   763	   253	   232	            out.append(m.group(1) + lines[i + 1])
   783	   764	   254	   233	            i += 2
   784	   765	   255	   234	            continue
   785	   766	   256	   235	        out.append(l)
   786	   767	   257	   236	        i += 1
   787	   768	   258	   237	    for n, l in enumerate(out):
   788	   769	   259	   238	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
   789	   770	   260	   239	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
   790	   771	   261	   240	                and not MARKER_RE.fullmatch(l):
   791	   772	   262	   241	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
   792	   773	   263	   242	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
   793	   774	   264	   243	
   794	   775	   265	   244	    def where(prefix: str) -> list[int]:
   795	   776	   266	   245	        return [n for n, l in marks if l.startswith(prefix)]
   796	   777	   267	   246	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
   797	   778	   268	   247	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
   798	   779	   269	   248	    # Branches of /init that end the attempt without a pass.
   799	   780	   270	   249	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
   800	   781	   271	   250	        if where(term):
   801	   782	   272	   251	            problems.append(f"guest reported {term}")
   802	   783	   273	   252	    digests = where("GB202_R595_MODULE_SHA256=")
   803	   784	   274	   253	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
   804	   785	   275	   254	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
   805	   786	   276	   255	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
   806	   787	   277	   256	    elif not starts[0] < opens[0] < passes[0]:
   807	   788	   278	   257	        problems.append("START, open result and PASS are not in that order")
   808	   789	   279	   258	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
   809	   790	   280	   259	        problems.append(f"open result {out[opens[0]]!r}")
   810	   791	   281	   260	    digest_checked = False
   811	   792	   282	   261	    if digests:
   812	   793	   283	   262	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
   813	   794	   284	   263	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
   814	   795	   285	   264	            problems.append("module digest marker missing order or repeated")
   815	   796	   286	   265	        elif out[digests[0]].split("=", 1)[1] != want_ko:
   816	   797	   287	   266	            problems.append("guest loaded a module other than the archived one")
   817	   798	   288	   267	        else:
   818	   799	   289	   268	            digest_checked = True
   819	   800	   290	   269	    if len(starts) == 1 and len(passes) == 1 and starts[0] < passes[0]:
   820	   801	   291	   270	        notes = [NOTE_RE.fullmatch(l) for l in out[starts[0]:passes[0]]]
   821	   802	   292	   271	        notes = [m for m in notes if m]
   822	   803	   293	   272	
   823	   804	   294	   273	        def ts(m):
   824	   805	   295	   274	            return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
   825	   806	   296	   275	
   826	   807	   297	   276	        def bdf_ok(b):
   827	   808	   298	   277	            d, bus, devfn = b.split(":")
   828	   809	   299	   278	            dev, fn = devfn.split(".")
   829	   810	   300	   279	            return int(dev, 16) < 32 and int(fn) < 8
   830	   811	   301	   280	        # Freshness: with the guest's uptime at START (newer archives) every stage record
   831	   812	   302	   281	        # must be newer than it; legacy logs must carry both the live console copy and the
   832	   813	   303	   282	        # dmesg replay of a stage record after START.
   833	   814	   304	   283	        up = where("GB202_R595_START_UPTIME=")
   834	   815	   305	   284	        if len(up) > 1 or (up and not starts[0] < up[0] < (opens or [len(out)])[0]):
   835	   816	   306	   285	            problems.append("START_UPTIME marker repeated or out of order")
   836	   817	   307	   286	        t0 = float(out[up[0]].split("=", 1)[1]) if len(up) == 1 else None
   837	   818	   308	   287	
   838	   819	   309	   288	        def fresh(m):
   839	   820	   310	   289	            if t0 is not None:
   840	   821	   311	   290	                return ts(m) > t0
   841	   822	   312	   291	            return sum(1 for x in notes if x.group(0) == m.group(0)) >= 2
   842	   823	   313	   292	        notes_f = [m for m in notes if fresh(m)]
   843	   824	   314	   293	        s3 = [m for m in notes_f if (m.group(2), m.group(3)) == ("47530001", "00000003")]
   844	   825	   315	   294	        notes = notes_f
   845	   826	   316	   295	        ok3 = any(bdf_ok(m3.group(1)) and any(
   846	   827	   317	   296	            m2.group(1) == m3.group(1) and (m2.group(2), m2.group(3)) == ("47530001", "00000002")
   847	   828	   318	   297	            and ts(m2) < ts(m3) for m2 in notes) for m3 in s3)
   848	   829	   319	   298	        if not ok3:
   849	   830	   320	   299	            problems.append("no stage-2 then (later timestamp) stage-3 nvidia_rs note on one valid "
   850	   831	   321	   300	                            "BDF between START and PASS")
   851	   832	   322	   301	    rc = rd(rc_file)
   852	   833	   323	   302	    if rc != "0":
   853	   834	   324	   303	        problems.append(f"QEMU rc {rc}")
   854	   835	   325	   304	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
   855	   836	   326	   305	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
   856	   837	   327	   306	                      "module_digest_checked": digest_checked, "problems": problems,
   857	   838	   328	   307	                      "notes": notes_all}, indent=2))
   858	   839	   329	   308	    return 1 if problems else 0
   859	   840	   330	   309	
   860	   841	   331	   310	
   861	   842	   332	   311	def main() -> int:
   862	   843	   333	   312	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   863	   844	   334	   313	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   864	   845	   335	   314	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   865	   846	   336	   315	    ap.add_argument("--gpu", default=GPU)
   866	   847	   337	   316	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   867	   848	   338	   317	    ap.add_argument("--json", action="store_true")
   868	   849	   339	   318	    a = ap.parse_args()
   869	   850	   340	   319	    if not 1 <= a.level <= 8:
   870	   851	   341	   320	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   871	   852	   342	   321	    pf = preflight(a.gpu)
   872	   853	   343	   322	    # The archived /init decides the level the guest will use.
   873	   854	   344	   323	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   874	   855	   345	   324	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   875	   856	   346	   325	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   876	   857	   347	   326	    if a.json:
   877	   858	   348	   327	        print(json.dumps(out, indent=2))
   878	   859	   349	   328	    else:
   879	   860	   350	   329	        print(json.dumps(pf, indent=2))
   880	   861	   351	   330	        print("\n".join(out["plan"]))
   881	   862	   352	   331	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   882	   863	   353	   332	    return 0 if out["ready"] else 1
   883	   864	   354	   333	
   884	   865	   355	   334	
   885	   866	   356	   335	if __name__ == "__main__":
   886	   867	   357	   336	    raise SystemExit(main())
   887	   868	   358	
   888	   869	   359	 succeeded in 0ms:
   889	   870	   360	     1	#!/usr/bin/env python3
   890	   871	   361	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
   891	   872	   362	     3	
   892	   873	   363	     4	    python3 tools/blackwell/test_vfio_score.py
   893	   874	   364	     5	
   894	   875	   365	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
   895	   876	   366	     7	"""
   896	   877	   367	     8	from __future__ import annotations
   897	   878	   368	     9	
   898	   879	   369	    10	import json
   899	   880	   370	    11	import subprocess
   900	   881	   371	    12	import sys
   901	   882	   372	    13	import tempfile
   902	   883	   373	    14	from pathlib import Path
   903	   884	   374	    15	
   904	   885	   375	    16	ROOT = Path(__file__).resolve().parents[2]
   905	   886	   376	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
   906	   887	   377	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
   907	   888	   378	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   908	   889	   379	    20	
   909	   890	   380	    21	
   910	   891	   381	    22	def verdict(text: str, rc: str = "0") -> str:
   911	   892	   382	    23	    with tempfile.TemporaryDirectory() as d:
   912	   893	   383	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
   913	   894	   384	    25	        log.write_text(text)
   914	   895	   385	    26	        rcf.write_text(rc + "\n")
   915	   896	   386	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
   916	   897	   387	    28	                             capture_output=True, text=True).stdout
   917	   898	   388	    29	        return json.loads(out)["verdict"]
   918	   899	   389	    30	
   919	   900	   390	    31	
   920	   901	   391	    32	def stale_stages(base: str) -> str:
   921	   902	   392	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
   922	   903	   393	    34	    lines = base.split("\n")
   923	   904	   394	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
   924	   905	   395	    36	    moved = []
   925	   906	   396	    37	    for stage in ("00000002", "00000003"):
   926	   907	   397	    38	        for k in range(start + 1, len(lines)):
   927	   908	   398	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
   928	   909	   399	    40	                moved.append(lines.pop(k))
   929	   910	   400	    41	                break
   930	   911	   401	    42	    return "\n".join(lines[:start] + moved + lines[start:])
   931	   912	   402	    43	
   932	   913	   403	    44	
   933	   914	   404	    45	def main() -> int:
   934	   915	   405	    46	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
   935	   916	   406	    47	    assert base.count(SPLIT) == 1
   936	   917	   407	    48	    cases = {
   937	   918	   408	    49	        "attempt 4 as captured": (base, "PASS"),
   938	   919	   409	    50	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
   939	   920	   410	    51	        "FAIL appended to the splitting printk": (
   940	   921	   411	    52	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   941	   922	   412	    53	        "FAIL behind a stray prefix": (
   942	   923	   413	    54	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   943	   924	   414	    55	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
   944	   925	   415	    56	            "FAIL"),
   945	   926	   416	    57	        "second open result split after GB202_": (
   946	   927	   417	    58	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   947	   928	   418	    59	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   948	   929	   419	    60	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   949	   930	   420	    61	        "open and PASS before START": (
   950	   931	   421	    62	            base.replace("GB202_R595_ATTEMPT_START level=1",
   951	   932	   422	    63	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
   952	   933	   423	    64	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
   953	   934	   424	    65	        "stage notes quoted by another driver": (
   954	   935	   425	    66	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
   955	   936	   426	    67	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
   956	   937	   427	    68	            "FAIL"),
   957	   938	   428	    69	        "contradictory module digests": (
   958	   939	   429	    70	            base.replace("GB202_R595_ATTEMPT_START level=1",
   959	   940	   430	    71	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
   960	   941	   431	    72	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
   961	   942	   432	    73	        "FAIL split after G": (
   962	   943	   433	    74	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
   963	   944	   434	    75	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   964	   945	   435	    76	        "FAIL split after GB20": (
   965	   946	   436	    77	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
   966	   947	   437	    78	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
   967	   948	   438	    79	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   968	   949	   439	    80	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   969	   950	   440	    81	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   970	   951	   441	    82	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   971	   952	   442	    83	        "stage records moved before START (replay only after)": (
   972	   953	   443	    84	            stale_stages(base), "FAIL"),
   973	   954	   444	    85	        "full-width domain digits in the BDF": (
   974	   955	   445	    86	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
   975	   956	   446	    87	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
   976	   957	   447	    88	    }
   977	   958	   448	    89	    bad = 0
   978	   959	   449	    90	    for name, case in cases.items():
   979	   960	   450	    91	        text, want = case[0], case[1]
   980	   961	   451	    92	        got = verdict(text, case[2] if len(case) > 2 else "0")
   981	   962	   452	    93	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
   982	   963	   453	    94	        bad += got != want
   983	   964	   454	    95	    return 1 if bad else 0
   984	   965	   455	    96	
   985	   966	   456	    97	
   986	   967	   457	    98	if __name__ == "__main__":
   987	   968	   458	    99	    sys.exit(main())
   988	   969	   459	
   989	   970	   460	exec
   990	   971	   461	/bin/bash -lc 'nl -ba reports/codex-review-r595-round34.md' in /mnt/6tb/nvdriver
   991	   972	   462	exec
   992	   973	   463	/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh' in /mnt/6tb/nvdriver
   993	   974	   464	 succeeded in 0ms:
   994	   975	   465	     1	#!/bin/sh
   995	   976	   466	     2	# Builds the disposable-guest initramfs for ONE R595 GSP boot attempt on GB202
   996	   977	   467	     3	# (tools/blackwell/vfio_gb202_plan.py). Offline: touches no GPU, binds nothing.
   997	   978	   468	     4	#
   998	   979	   469	     5	#   build_gb202_initramfs.sh <gate-enabled nvidia_rs.ko> [bringup level 1..8]
   999	   980	   470	     6	#
  1000	   981	   471	     7	# The guest loads the module for the single 10de:2bb1 function it sees, opens its node
  1001	   982	   472	     8	# exactly once, prints every 4753xxxx bring-up note and one verdict line, and powers off:
  1002	   983	   473	     9	#   GB202_R595_ATTEMPT_PASS   only for note 47530001 00000003 (INIT_DONE, unload, HALTED)
  1003	   984	   474	    10	#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
  1004	   985	   475	    11	set -eu
  1005	   986	   476	    12	ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
  1006	   987	   477	    13	KO=${1:?usage: $0 <gate-enabled nvidia_rs.ko> [level]}
  1007	   988	   478	    14	LEVEL=${2:-1}
  1008	   989	   479	    15	case "$LEVEL" in [1-8]) ;; *) echo "ERROR: level must be 1..8" >&2; exit 1 ;; esac
  1009	   990	   480	    16	OUT="$ROOT/target/vm-gb202"
  1010	   991	   481	    17	FS="$OUT/root"
  1011	   992	   482	    18	FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
  1012	   993	   483	    19	KREL=$(uname -r)
  1013	   994	   484	    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
  1014	   995	   485	    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
  1015	   996	   486	    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
  1016	   997	   487	    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
  1017	   998	   488	    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
  1018	   999	   489	    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
  1019	  1000	   490	    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
  1020	  1001	   491	    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
  1021	  1002	   492	    28	    exit 1
  1022	  1003	   493	    29	fi
  1023	  1004	   494	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
  1024	  1005	   495	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
  1025	  1006	   496	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  1026	  1007	   497	    33	cp "$KO" "$FS/nvidia_rs.ko"
  1027	  1008	   498	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  1028	  1009	   499	    35	cat > "$FS/init" <<INIT
  1029	  1010	   500	    36	#!/bin/busybox sh
  1030	  1011	   501	    37	/bin/busybox --install -s /bin
  1031	  1012	   502	    38	mount -t proc proc /proc
  1032	  1013	   503	    39	mount -t sysfs sysfs /sys
  1033	  1014	   504	    40	mount -t devtmpfs devtmpfs /dev
  1034	  1015	   505	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  1035	  1016	   506	    42	# The bring-up notes still reach the log through the dmesg replay below.
  1036	  1017	   507	    43	dmesg -n 1
  1037	  1018	   508	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  1038	  1019	   509	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  1039	  1020	   510	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  1040	  1021	   511	    47	# Freshness boundary for the scorer: kernel records of this attempt are newer than this.
  1041	  1022	   512	    48	echo GB202_R595_START_UPTIME=\$(cut -d' ' -f1 /proc/uptime)
  1042	  1023	   513	    49	verdict=FAIL
  1043	  1024	   514	    50	bdf=""
  1044	  1025	   515	    51	for d in /sys/bus/pci/devices/*; do
  1045	  1026	   516	    52	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  1046	  1027	   517	    53	done
  1047	  1028	   518	    54	if [ -z "\$bdf" ]; then
  1048	  1029	   519	    55	    echo GB202_R595_NO_GPU
  1049	  1030	   520	    56	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  1050	  1031	   521	    57	    node=/dev/nvidia-rs-\$bdf
  1051	  1032	   522	    58	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  1052	  1033	   523	    59	    if [ -c \$node ]; then
  1053	  1034	   524	    60	        # The single first-open; its result is reported, never retried.
  1054	  1035	   525	    61	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  1055	  1036	   526	    62	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  1056	  1037	   527	    63	        echo GB202_R595_CONFIG_BEGIN
  1057	  1038	   528	    64	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  1058	  1039	   529	    65	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  1059	  1040	   530	    66	        echo GB202_R595_CONFIG_END
  1060	  1041	   531	    67	        dmesg | grep "bringup note 4753" || true
  1061	  1042	   532	    68	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  1062	  1043	   533	    69	        # Literal match (-F): the BDF's dots are not wildcards.
  1063	  1044	   534	    70	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  1064	  1045	   535	    71	            verdict=PASS
  1065	  1046	   536	    72	        fi
  1066	  1047	   537	    73	    else
  1067	  1048	   538	    74	        echo GB202_R595_NO_NODE
  1068	  1049	   539	    75	        dmesg | grep "bringup note 4753" || true
  1069	  1050	   540	    76	    fi
  1070	  1051	   541	    77	else
  1071	  1052	   542	    78	    echo GB202_R595_INSMOD_FAIL
  1072	  1053	   543	    79	fi
  1073	  1054	   544	    80	echo GB202_R595_ATTEMPT_\$verdict
  1074	  1055	   545	    81	sync
  1075	  1056	   546	    82	poweroff -f
  1076	  1057	   547	    83	INIT
  1077	  1058	   548	    84	chmod +x "$FS/init"
  1078	  1059	   549	    85	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  1079	  1060	   550	    86	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  1080	  1061	   551	    87	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  1081	  1062	   552	    88	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  1082	  1063	   553	    89	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  1083	  1064	   554	    90	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  1084	  1065	   555	    91	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  1085	  1066	   556	    92	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  1086	  1067	   557	    93	echo "${GATE:-0}" > "$OUT/gate"
  1087	  1068	   558	    94	echo "$LEVEL" > "$OUT/level"
  1088	  1069	   559	    95	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
  1089	  1070	   560	    96	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
  1090	  1071	   561	    97	# tracked copy in reports/ is restored afterwards (the gate owns that file).
  1091	  1072	   562	    98	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
  1092	  1073	   563	    99	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
  1093	  1074	   564	   100	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
  1094	  1075	   565	   101	    # there (committed or locally edited) and put it back afterwards.
  1095	  1076	   566	   102	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
  1096	  1077	   567	   103	    SAVED="$OUT/report.saved"
  1097	  1078	   568	   104	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
  1098	  1079	   569	   105	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
  1099	  1080	   570	   106	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
  1100	  1081	   571	   107	        cp "$REPORT" "$OUT/audit-report.json"
  1101	  1082	   572	   108	    fi
  1102	  1083	   573	   109	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
  1103	  1084	   574	   110	fi
  1104	  1085	   575	   111	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
  1105	  1086	   576	   112	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"
  1106	  1087	   577	
  1107	  1088	   578	 succeeded in 0ms:
  1108	  1089	   579	     1	Reading additional input from stdin...
  1109	  1090	   580	     2	OpenAI Codex v0.171.0-alpha.13.2
  1110	  1091	   581	     3	--------
  1111	  1092	   582	     4	workdir: /mnt/6tb/nvdriver
  1112	  1093	   583	     5	model: gpt-6.2-astra
  1113	  1094	   584	     6	provider: openai
  1114	  1095	   585	     7	approval: never
  1115	  1096	   586	     8	sandbox: read-only
  1116	  1097	   587	     9	reasoning effort: high
  1117	  1098	   588	    10	reasoning summaries: none
  1118	  1099	   589	    11	session id: 01a23f79-89c9-7f72-a39f-b8ef8ee4dd47
  1119	  1100	   590	    12	--------
  1120	  1101	   591	    13	user
  1121	  1102	   592	    14	Adversarial review, round 34, narrow. Round 33 (reports/codex-review-r595-round33.md) was OPEN. Verify only: (1) tools/blackwell/vfio_gb202_plan.py score(): repair requires a full GB202_R595_ prefix and a non-empty remainder; any line containing GB202, R595, or a G..GB202_ prefix directly before a printk timestamp that is not an exact marker fails; NO_GPU/NO_NODE/INSMOD_FAIL fail; stage-2 timestamp < stage-3 timestamp on one valid BDF between START and PASS. tools/blackwell/test_vfio_score.py has 12 fixtures. Try again to construct a FAIL that scores PASS. tools/blackwell/build_gb202_initramfs.sh now sets dmesg -n 1. (2) kernel-open/nvidia/pci_adapter.c nv_rs_pci_wait_no_pending now uses a ktime monotonic deadline and fails a clear observed after expiry; src/nvidia/kernel/pci_mock.h stubs. (3) reports/blackwell-gb202-r595-attempt-4-analysis.md now states the DMA drain argument as conditional (TC0, HDA unbound, no ATS/PRI in a 256-byte guest config space) rather than general. Is that conditional statement accurate for this setup? Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
  1122	  1103	   593	    15	codex
  1123	  1104	   594	    16	I’ll inspect the scorer, deadline, and DMA claim, then run the scorer fixtures and probe for a false PASS in memory. I’ll keep the review read-only.
  1124	  1105	   595	    17	exec
  1125	  1106	   596	    18	/bin/bash -lc "rg -n 'def score|GB202|timestamp|BDF|START|PASS|repair' tools/blackwell/vfio_gb202_plan.py" in /mnt/6tb/nvdriver
  1126	  1107	   597	    19	 exited 127 in 0ms:
  1127	  1108	   598	    20	/bin/bash: line 1: rg: command not found
  1128	  1109	   599	    21	
  1129	  1110	   600	    22	exec
  1130	  1111	   601	    23	/bin/bash -lc "rg -n 'nv_rs_pci_wait_no_pending|ktime|PENDING' kernel-open/nvidia/pci_adapter.c src/nvidia/kernel/pci_mock.h; rg -n 'dmesg|GB202_R595_' tools/blackwell/build_gb202_initramfs.sh" in /mnt/6tb/nvdriver
  1131	  1112	   602	    24	 exited 127 in 0ms:
  1132	  1113	   603	    25	/bin/bash: line 1: rg: command not found
  1133	  1114	   604	    26	/bin/bash: line 1: rg: command not found
  1134	  1115	   605	    27	
  1135	  1116	   606	    28	exec
  1136	  1117	   607	    29	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
  1137	  1118	   608	    30	 succeeded in 0ms:
  1138	  1119	   609	    31	     1	#!/usr/bin/env python3
  1139	  1120	   610	    32	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
  1140	  1121	   611	    33	     3	
  1141	  1122	   612	    34	     4	    python3 tools/blackwell/test_vfio_score.py
  1142	  1123	   613	    35	     5	
  1143	  1124	   614	    36	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
  1144	  1125	   615	    37	     7	"""
  1145	  1126	   616	    38	     8	from __future__ import annotations
  1146	  1127	   617	    39	     9	
  1147	  1128	   618	    40	    10	import json
  1148	  1129	   619	    41	    11	import subprocess
  1149	  1130	   620	    42	    12	import sys
  1150	  1131	   621	    43	    13	import tempfile
  1151	  1132	   622	    44	    14	from pathlib import Path
  1152	  1133	   623	    45	    15	
  1153	  1134	   624	    46	    16	ROOT = Path(__file__).resolve().parents[2]
  1154	  1135	   625	    47	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
  1155	  1136	   626	    48	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
  1156	  1137	   627	    49	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  1157	  1138	   628	    50	    20	
  1158	  1139	   629	    51	    21	
  1159	  1140	   630	    52	    22	def verdict(text: str, rc: str = "0") -> str:
  1160	  1141	   631	    53	    23	    with tempfile.TemporaryDirectory() as d:
  1161	  1142	   632	    54	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
  1162	  1143	   633	    55	    25	        log.write_text(text)
  1163	  1144	   634	    56	    26	        rcf.write_text(rc + "\n")
  1164	  1145	   635	    57	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
  1165	  1146	   636	    58	    28	                             capture_output=True, text=True).stdout
  1166	  1147	   637	    59	    29	        return json.loads(out)["verdict"]
  1167	  1148	   638	    60	    30	
  1168	  1149	   639	    61	    31	
  1169	  1150	   640	    62	    32	def main() -> int:
  1170	  1151	   641	    63	    33	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
  1171	  1152	   642	    64	    34	    assert base.count(SPLIT) == 1
  1172	  1153	   643	    65	    35	    cases = {
  1173	  1154	   644	    66	    36	        "attempt 4 as captured": (base, "PASS"),
  1174	  1155	   645	    67	    37	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
  1175	  1156	   646	    68	    38	        "FAIL appended to the splitting printk": (
  1176	  1157	   647	    69	    39	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  1177	  1158	   648	    70	    40	        "FAIL behind a stray prefix": (
  1178	  1159	   649	    71	    41	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  1179	  1160	   650	    72	    42	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
  1180	  1161	   651	    73	    43	            "FAIL"),
  1181	  1162	   652	    74	    44	        "second open result split after GB202_": (
  1182	  1163	   653	    75	    45	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  1183	  1164	   654	    76	    46	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  1184	  1165	   655	    77	    47	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  1185	  1166	   656	    78	    48	        "open and PASS before START": (
  1186	  1167	   657	    79	    49	            base.replace("GB202_R595_ATTEMPT_START level=1",
  1187	  1168	   658	    80	    50	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
  1188	  1169	   659	    81	    51	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
  1189	  1170	   660	    82	    52	        "stage notes quoted by another driver": (
  1190	  1171	   661	    83	    53	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
  1191	  1172	   662	    84	    54	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
  1192	  1173	   663	    85	    55	            "FAIL"),
  1193	  1174	   664	    86	    56	        "contradictory module digests": (
  1194	  1175	   665	    87	    57	            base.replace("GB202_R595_ATTEMPT_START level=1",
  1195	  1176	   666	    88	    58	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
  1196	  1177	   667	    89	    59	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
  1197	  1178	   668	    90	    60	        "FAIL split after G": (
  1198	  1179	   669	    91	    61	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
  1199	  1180	   670	    92	    62	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  1200	  1181	   671	    93	    63	        "FAIL split after GB20": (
  1201	  1182	   672	    94	    64	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
  1202	  1183	   673	    95	    65	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
  1203	  1184	   674	    96	    66	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  1204	  1185	   675	    97	    67	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  1205	  1186	   676	    98	    68	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  1206	  1187	   677	    99	    69	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  1207	  1188	   678	   100	    70	    }
  1208	  1189	   679	   101	    71	    bad = 0
  1209	  1190	   680	   102	    72	    for name, case in cases.items():
  1210	  1191	   681	   103	    73	        text, want = case[0], case[1]
  1211	  1192	   682	   104	    74	        got = verdict(text, case[2] if len(case) > 2 else "0")
  1212	  1193	   683	   105	    75	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
  1213	  1194	   684	   106	    76	        bad += got != want
  1214	  1195	   685	   107	    77	    return 1 if bad else 0
  1215	  1196	   686	   108	    78	
  1216	  1197	   687	   109	    79	
  1217	  1198	   688	   110	    80	if __name__ == "__main__":
  1218	  1199	   689	   111	    81	    sys.exit(main())
  1219	  1200	   690	   112	
  1220	  1201	   691	   113	exec
  1221	  1202	   692	   114	/bin/bash -lc "grep -nE 'GB202_|47530001|config space|00:04.0|ATS|PRI' reports/blackwell-gb202-r595-attempt-4-serial.log | tail -55" in /mnt/6tb/nvdriver
  1222	  1203	   693	   115	 succeeded in 0ms:
  1223	  1204	   694	   116	261:[    0.182170] pci 0000:00:04.0: [10de:22e8] type 00 class 0x040300 PCIe Root Complex Integrated Endpoint
  1224	  1205	   695	   117	262:[    0.182796] pci 0000:00:04.0: BAR 0 [mem 0xfc154000-0xfc157fff]
  1225	  1206	   696	   118	340:[    0.303502] pci 0000:00:04.0: extending delay after power-on from D3hot to 20 msec
  1226	  1207	   697	   119	439:GB202_R595_ATTEMPT_START level=1
  1227	  1208	   698	   120	446:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  1228	  1209	   699	   121	452:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  1229	  1210	   700	   122	459:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  1230	  1211	   701	   123	460:GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  1231	  1212	   702	   124	462:GB202_R595_CONFIG_BEGIN
  1232	  1213	   703	   125	476:GB202_R595_CONFIG_END
  1233	  1214	   704	   126	478:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  1234	  1215	   705	   127	484:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  1235	  1216	   706	   128	491:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  1236	  1217	   707	   129	493:GB202_R595_ATTEMPT_PASS
  1237	  1218	   708	   130	
  1238	  1219	   709	   131	exec
  1239	  1220	   710	   132	/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '190,330p'" in /mnt/6tb/nvdriver
  1240	  1221	   711	   133	 succeeded in 0ms:
  1241	  1222	   712	   134	   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
  1242	  1223	   713	   135	   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
  1243	  1224	   714	   136	   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
  1244	  1225	   715	   137	   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
  1245	  1226	   716	   138	   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
  1246	  1227	   717	   139	   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
  1247	  1228	   718	   140	   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
  1248	  1229	   719	   141	   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
  1249	  1230	   720	   142	   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
  1250	  1231	   721	   143	   199	        "#    return it to the stock driver.",
  1251	  1232	   722	   144	   200	    ]
  1252	  1233	   723	   145	   201	
  1253	  1234	   724	   146	   202	
  1254	  1235	   725	   147	   203	NOTE_RE = re.compile(r"\[\s*\d+\.\d+\] nvidia_rs (\d{4}:[0-9a-f]{2}:[0-9a-f]{2}\.\d): "
  1255	  1236	   726	   148	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})")
  1256	  1237	   727	   149	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
  1257	  1238	   728	   150	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
  1258	  1239	   729	   151	   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
  1259	  1240	   730	   152	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)")
  1260	  1241	   731	   153	   209	
  1261	  1242	   732	   154	   210	
  1262	  1243	   733	   155	   211	def score(log: Path, rc_file: Path) -> int:
  1263	  1244	   734	   156	   212	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
  1264	  1245	   735	   157	   213	
  1265	  1246	   736	   158	   214	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
  1266	  1247	   737	   159	   215	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
  1267	  1248	   738	   160	   216	    record on the shared console; START, open result and PASS appear once each, in that
  1268	  1249	   739	   161	   217	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
  1269	  1250	   740	   162	   218	    records on one BDF between START and PASS."""
  1270	  1251	   741	   163	   219	    raw = log.read_text(errors="replace") if log.is_file() else ""
  1271	  1252	   742	   164	   220	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
  1272	  1253	   743	   165	   221	    problems = []
  1273	  1254	   744	   166	   222	    out: list[str] = []
  1274	  1255	   745	   167	   223	    i = 0
  1275	  1256	   746	   168	   224	    while i < len(lines):
  1276	  1257	   747	   169	   225	        l = lines[i]
  1277	  1258	   748	   170	   226	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
  1278	  1259	   749	   171	   227	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
  1279	  1260	   750	   172	   228	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
  1280	  1261	   751	   173	   229	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
  1281	  1262	   752	   174	   230	            out.append(m.group(2))
  1282	  1263	   753	   175	   231	            out.append(m.group(1) + lines[i + 1])
  1283	  1264	   754	   176	   232	            i += 2
  1284	  1265	   755	   177	   233	            continue
  1285	  1266	   756	   178	   234	        out.append(l)
  1286	  1267	   757	   179	   235	        i += 1
  1287	  1268	   758	   180	   236	    for n, l in enumerate(out):
  1288	  1269	   759	   181	   237	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
  1289	  1270	   760	   182	   238	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
  1290	  1271	   761	   183	   239	                and not MARKER_RE.fullmatch(l):
  1291	  1272	   762	   184	   240	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
  1292	  1273	   763	   185	   241	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
  1293	  1274	   764	   186	   242	
  1294	  1275	   765	   187	   243	    def where(prefix: str) -> list[int]:
  1295	  1276	   766	   188	   244	        return [n for n, l in marks if l.startswith(prefix)]
  1296	  1277	   767	   189	   245	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
  1297	  1278	   768	   190	   246	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
  1298	  1279	   769	   191	   247	    # Branches of /init that end the attempt without a pass.
  1299	  1280	   770	   192	   248	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
  1300	  1281	   771	   193	   249	        if where(term):
  1301	  1282	   772	   194	   250	            problems.append(f"guest reported {term}")
  1302	  1283	   773	   195	   251	    digests = where("GB202_R595_MODULE_SHA256=")
  1303	  1284	   774	   196	   252	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
  1304	  1285	   775	   197	   253	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
  1305	  1286	   776	   198	   254	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
  1306	  1287	   777	   199	   255	    elif not starts[0] < opens[0] < passes[0]:
  1307	  1288	   778	   200	   256	        problems.append("START, open result and PASS are not in that order")
  1308	  1289	   779	   201	   257	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
  1309	  1290	   780	   202	   258	        problems.append(f"open result {out[opens[0]]!r}")
  1310	  1291	   781	   203	   259	    digest_checked = False
  1311	  1292	   782	   204	   260	    if digests:
  1312	  1293	   783	   205	   261	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
  1313	  1294	   784	   206	   262	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
  1314	  1295	   785	   207	   263	            problems.append("module digest marker missing order or repeated")
  1315	  1296	   786	   208	   264	        elif out[digests[0]].split("=", 1)[1] != want_ko:
  1316	  1297	   787	   209	   265	            problems.append("guest loaded a module other than the archived one")
  1317	  1298	   788	   210	   266	        else:
  1318	  1299	   789	   211	   267	            digest_checked = True
  1319	  1300	   790	   212	   268	    if len(starts) == 1 and len(passes) == 1 and starts[0] < passes[0]:
  1320	  1301	   791	   213	   269	        notes = [NOTE_RE.fullmatch(l) for l in out[starts[0]:passes[0]]]
  1321	  1302	   792	   214	   270	        notes = [m for m in notes if m]
  1322	  1303	   793	   215	   271	
  1323	  1304	   794	   216	   272	        def ts(m):
  1324	  1305	   795	   217	   273	            return float(re.match(r"\[\s*([\d.]+)\]", m.group(0)).group(1))
  1325	  1306	   796	   218	   274	
  1326	  1307	   797	   219	   275	        def bdf_ok(b):
  1327	  1308	   798	   220	   276	            d, bus, devfn = b.split(":")
  1328	  1309	   799	   221	   277	            dev, fn = devfn.split(".")
  1329	  1310	   800	   222	   278	            return int(dev, 16) < 32 and int(fn) < 8
  1330	  1311	   801	   223	   279	        s3 = [m for m in notes if (m.group(2), m.group(3)) == ("47530001", "00000003")]
  1331	  1312	   802	   224	   280	        ok3 = any(bdf_ok(m3.group(1)) and any(
  1332	  1313	   803	   225	   281	            m2.group(1) == m3.group(1) and (m2.group(2), m2.group(3)) == ("47530001", "00000002")
  1333	  1314	   804	   226	   282	            and ts(m2) < ts(m3) for m2 in notes) for m3 in s3)
  1334	  1315	   805	   227	   283	        if not ok3:
  1335	  1316	   806	   228	   284	            problems.append("no stage-2 then (later timestamp) stage-3 nvidia_rs note on one valid "
  1336	  1317	   807	   229	   285	                            "BDF between START and PASS")
  1337	  1318	   808	   230	   286	    rc = rd(rc_file)
  1338	  1319	   809	   231	   287	    if rc != "0":
  1339	  1320	   810	   232	   288	        problems.append(f"QEMU rc {rc}")
  1340	  1321	   811	   233	   289	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
  1341	  1322	   812	   234	   290	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
  1342	  1323	   813	   235	   291	                      "module_digest_checked": digest_checked, "problems": problems,
  1343	  1324	   814	   236	   292	                      "notes": notes_all}, indent=2))
  1344	  1325	   815	   237	   293	    return 1 if problems else 0
  1345	  1326	   816	   238	   294	
  1346	  1327	   817	   239	   295	
  1347	  1328	   818	   240	   296	def main() -> int:
  1348	  1329	   819	   241	   297	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
  1349	  1330	   820	   242	   298	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
  1350	  1331	   821	   243	   299	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
  1351	  1332	   822	   244	   300	    ap.add_argument("--gpu", default=GPU)
  1352	  1333	   823	   245	   301	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
  1353	  1334	   824	   246	   302	    ap.add_argument("--json", action="store_true")
  1354	  1335	   825	   247	   303	    a = ap.parse_args()
  1355	  1336	   826	   248	   304	    if not 1 <= a.level <= 8:
  1356	  1337	   827	   249	   305	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
  1357	  1338	   828	   250	   306	    pf = preflight(a.gpu)
  1358	  1339	   829	   251	   307	    # The archived /init decides the level the guest will use.
  1359	  1340	   830	   252	   308	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
  1360	  1341	   831	   253	   309	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
  1361	  1342	   832	   254	   310	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
  1362	  1343	   833	   255	   311	    if a.json:
  1363	  1344	   834	   256	   312	        print(json.dumps(out, indent=2))
  1364	  1345	   835	   257	   313	    else:
  1365	  1346	   836	   258	   314	        print(json.dumps(pf, indent=2))
  1366	  1347	   837	   259	   315	        print("\n".join(out["plan"]))
  1367	  1348	   838	   260	   316	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
  1368	  1349	   839	   261	   317	    return 0 if out["ready"] else 1
  1369	  1350	   840	   262	   318	
  1370	  1351	   841	   263	   319	
  1371	  1352	   842	   264	   320	if __name__ == "__main__":
  1372	  1353	   843	   265	   321	    raise SystemExit(main())
  1373	  1354	   844	   266	
  1374	  1355	   845	   267	exec
  1375	  1356	   846	   268	/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | tail -90; nl -ba run-attempt.sh | head -15' in /mnt/6tb/nvdriver
  1376	  1357	   847	   269	 succeeded in 0ms:
  1377	  1358	   848	   270	    43	Attempts 2 and 3 reached GSP-RM, which answered INIT_DONE with `0x40` (`NV_ERR_INVALID_STATE`).
  1378	  1359	   849	   271	    44	Attempt 1 most likely failed the same way: the strict header check it still had threw the reply
  1379	  1360	   850	   272	    45	away.
  1380	  1361	   851	   273	    46	
  1381	  1362	   852	   274	    47	- **Stock.** Kernel RM, as a GSP client, programs `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`
  1382	  1363	   853	   275	    48	  (0x8a1d58/5c) in `kmemsysConstructEngine`, before GSP boots
  1383	  1364	   854	   276	    49	  (`kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`).
  1384	  1365	   855	   277	    50	- **GSP-RM.** It only asserts the pair, in `kmemsysStatePreLoad` →
  1385	  1366	   856	   278	    51	  `kmemsysAssertSysmemFlushBufferValid_GB10B`. A zero/zero pair returns `NV_ERR_INVALID_STATE`.
  1386	  1367	   857	   279	    52	- **Ours.** We never programmed it. Attempt 4 adds this, plus one extra page allocation that
  1387	  1368	   858	   280	    53	  slightly changes the DMA layout, and the failure disappeared.
  1388	  1369	   859	   281	    54	
  1389	  1370	   860	   282	    55	Codex round 31 confirmed the PASS but qualified the attribution. Attempts 2 and 3 never recorded
  1390	  1371	   861	   283	    56	the flush pair or the failing firmware call site, so this is correlation backed by stock source,
  1391	  1372	   862	   284	    57	not a firmware-side trace. A controlled run would prove causation: the same build with only the
  1392	  1373	   863	   285	    58	flush programming disabled, with allocation and layout held fixed. Nothing else changed between
  1393	  1374	   864	   286	    59	the failing and passing builds.
  1394	  1375	   865	   287	    60	
  1395	  1376	   866	   288	    61	The earlier `GspSystemInfo` fixes from the oracle run were real divergences from stock and stay
  1396	  1377	   867	   289	    62	in. They were not this failure.
  1397	  1378	   868	   290	    63	
  1398	  1379	   869	   291	    64	## Scorer fix
  1399	  1380	   870	   292	    65	
  1400	  1381	   871	   293	    66	The serial console is shared, so a kernel message landed in the middle of the guest's open-result
  1401	  1382	   872	   294	    67	line:
  1402	  1383	   873	   295	    68	
  1403	  1384	   874	   296	    69	    GB202_R595_OPEN_[    4.936387] nvidia_rs ...: bringup note 47530007 00000000
  1404	  1385	   875	   297	    70	    RC=0
  1405	  1386	   876	   298	    71	
  1406	  1387	   877	   299	    72	The first `--score` therefore said FAIL. `vfio_gb202_plan.py --score` now:
  1407	  1388	   878	   300	    73	- normalises CR/LF;
  1408	  1389	   879	   301	    74	- removes a kernel message that starts mid-line, which rejoins the guest line.
  1409	  1390	   880	   302	    75	
  1410	  1391	   881	   303	    76	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
  1411	  1392	   882	   304	    77	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
  1412	  1393	   883	   305	    78	
  1413	  1394	   884	   306	    79	## Teardown hardening after the PASS (Codex round 31)
  1414	  1395	   885	   307	    80	
  1415	  1396	   886	   308	    81	- **Scorer.** The rejoin is now limited to a line that starts with a guest marker fragment. Every
  1416	  1397	   887	   309	    82	  marker is counted wherever it appears: exactly one START, open result, PASS, and no FAIL. The
  1417	  1398	   888	   310	    83	  stage-3 note must come from `nvidia_rs` on the same BDF as the stage-2 note before it. Newer
  1418	  1399	   889	   311	    84	  archives print the loaded module's digest, which is checked against the archived one.
  1419	  1400	   890	   312	    85	  Adversarial fixtures (a FAIL behind a stray prefix, a second open result) now score FAIL.
  1420	  1401	   891	   313	    86	- **DMA.** On every Release, the teardown now runs in this order:
  1421	  1402	   892	   314	    87	  1. Clear bus mastering, verified by config readback. A failure parks (`dead0004`).
  1422	  1403	   893	   315	    88	  2. Wait, against a monotonic 100 ms deadline, until Device Status Transactions Pending
  1423	  1404	   894	   316	    89	     (GB20x config 0x68 bit 21) is clear. Otherwise park (`dead0007`).
  1424	  1405	   895	   317	    90	  3. Restore the flush pair to 0/0, verified (`dead0006` on failure).
  1425	  1406	   896	   318	    91	  4. Free the pages.
  1426	  1407	   897	   319	    92	
  1427	  1408	   898	   320	    93	  The drain argument holds for this configuration, not in general (Codex round 33):
  1428	  1409	   899	   321	    94	  - the BME readback is a physical config read whose completion orders earlier posted writes
  1429	  1410	   900	   322	    95	    from the same requester in TC0, and all traffic here is TC0;
  1430	  1411	   901	   323	    96	  - Transactions Pending covers non-posted requests;
  1431	  1412	   902	   324	    97	  - the HDA function 01:00.1 has no driver in the guest and no access to these buffers;
  1432	  1413	   903	   325	    98	  - ATS/PRI cannot be enabled, because the guest's 256-byte config space exposes no extended
  1433	  1414	   904	   326	    99	    capabilities.
  1434	  1415	   905	   327	   100	
  1435	  1416	   906	   328	   101	  Bare metal and live sessions need these re-established. Attempt 4's own teardown predates
  1436	  1417	   907	   329	   102	  this and left BME on (post-open command word `0x0107`); the capture shows no harm.
  1437	  1418	   908	   330	   103	- **Console.** The guest now sets `dmesg -n 1`, so kernel messages no longer interleave with
  1438	  1419	   909	   331	   104	  marker lines. Notes still reach the log through the dmesg replay. The scorer additionally:
  1439	  1420	   910	   332	   105	  - rejects any split or partial marker;
  1440	  1421	   911	   333	   106	  - treats `NO_GPU`, `NO_NODE` and `INSMOD_FAIL` as failures;
  1441	  1422	   912	   334	   107	  - requires stage 2 before stage 3 by timestamp, on a valid BDF.
  1442	  1423	   913	   335	   108	
  1443	  1424	   914	   336	   109	  `tools/blackwell/test_vfio_score.py` holds 12 adversarial fixtures.
  1444	  1425	   915	   337	   110	
  1445	  1426	   916	   338	   111	## GPU state and safe return
  1446	  1427	   917	   339	   112	
  1447	  1428	   918	   340	   113	GSP-RM was unloaded and halted, and every buffer was released after the flush pair was restored.
  1448	  1429	   919	   341	   114	This is the cleanest end state of any run so far. Return the GPU by the usual procedure: reset
  1449	  1430	   920	   342	   115	while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
  1450	  1431	   921	   343	   116	
  1451	  1432	   922	   344	   117	## What this does not yet cover (the driver is not complete)
  1452	  1433	   923	   345	   118	
  1453	  1434	   924	   346	   119	- **Bring-up levels 2–8 on GB202 R595,** and the live R595 session (level ≥ 9). The live session
  1454	  1435	   925	   347	   120	  is gated off: the forwarding layer, session lock and teardown need finishing, and so does the
  1455	  1436	   926	   348	   121	  flush-pair handover for it (Codex round 28, S6).
  1456	  1437	   927	   349	   122	- **Bare-metal parity:**
  1457	  1438	   928	   350	   123	  - real ACPI data;
  1458	  1439	   929	   351	   124	  - chipset tables;
  1459	  1440	   930	   352	   125	  - the window-channel flag on display-less SKUs;
  1460	  1441	   931	   353	   126	  - PCIe Device Control and LTR. The config dumps from both guests are available for comparison.
  1461	  1442	   932	   354	   127	- **Repeatability:** one PASS is one sample.
  1462	  1443	   933	   355	   128	
  1463	  1444	   934	   356	   129	## Housekeeping
  1464	  1445	   935	   357	   130	
  1465	  1446	   936	   358	   131	- The source gate is back to `R595_GB20X_FSP_BOOT_ENABLED = false`, and the module is rebuilt.
  1466	  1447	   937	   359	   132	- `run-attempt.sh` still lacks `-no-reboot`.
  1467	  1448	   938	   360	     1	#!/bin/bash
  1468	  1449	   939	   361	     2	cd /mnt/6tb/nvdriver
  1469	  1450	   940	   362	     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
  1470	  1451	   941	   363	     4	echo $? > target/vm-gb202/qemu.rc
  1471	  1452	   942	   364	
  1472	  1453	   943	   365	exec
  1473	  1454	   944	   366	/bin/bash -lc "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '265,350p'; grep -nE 'ktime|usleep' src/nvidia/kernel/pci_mock.h; nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '19,91p'" in /mnt/6tb/nvdriver
  1474	  1455	   945	   367	 succeeded in 0ms:
  1475	  1456	   946	   368	   265	        if (p->dma_bits != bits)
  1476	  1457	   947	   369	   266	            error = dma_set_mask_and_coherent(&p->pdev->dev, DMA_BIT_MASK(bits));
  1477	  1458	   948	   370	   267	        if (!error) { p->dma_bits = bits; p->dma_users++; }
  1478	  1459	   949	   371	   268	    }
  1479	  1460	   950	   372	   269	    mutex_unlock(&p->access);
  1480	  1461	   951	   373	   270	    return error;
  1481	  1462	   952	   374	   271	}
  1482	  1463	   953	   375	   272	void nv_rs_pci_dma_release(struct nv_rs_pci *p)
  1483	  1464	   954	   376	   273	{
  1484	  1465	   955	   377	   274	    if (!p) return;
  1485	  1466	   956	   378	   275	    mutex_lock(&p->access);
  1486	  1467	   957	   379	   276	    if (!WARN_ON_ONCE(!p->dma_users)) p->dma_users--;
  1487	  1468	   958	   380	   277	    mutex_unlock(&p->access);
  1488	  1469	   959	   381	   278	}
  1489	  1470	   960	   382	   279	int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)
  1490	  1471	   961	   383	   280	{
  1491	  1472	   962	   384	   281	    int error = 0;
  1492	  1473	   963	   385	   282	    if (!p) return -EINVAL;
  1493	  1474	   964	   386	   283	    mutex_lock(&p->access);
  1494	  1475	   965	   387	   284	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
  1495	  1476	   966	   388	   285	    else {
  1496	  1477	   967	   389	   286	        u16 cmd = 0;
  1497	  1478	   968	   390	   287	        if (enable) pci_set_master(p->pdev);
  1498	  1479	   969	   391	   288	        else pci_clear_master(p->pdev);
  1499	  1480	   970	   392	   289	        /* Read the command register back: success means the device now reports the
  1500	  1481	   971	   393	   290	         * requested Bus Master Enable state (a dead device reads all ones). */
  1501	  1482	   972	   394	   291	        if (pci_read_config_word(p->pdev, PCI_COMMAND, &cmd) || cmd == 0xffff ||
  1502	  1483	   973	   395	   292	            !!(cmd & PCI_COMMAND_MASTER) != !!enable)
  1503	  1484	   974	   396	   293	            error = -EIO;
  1504	  1485	   975	   397	   294	    }
  1505	  1486	   976	   398	   295	    mutex_unlock(&p->access);
  1506	  1487	   977	   399	   296	    return error;
  1507	  1488	   978	   400	   297	}
  1508	  1489	   979	   401	   298	/* After Bus Master Enable was cleared: wait until the GB20x function reports no
  1509	  1490	   980	   402	   299	 * outstanding non-posted requests (Device Status Transactions Pending, the fixed
  1510	  1491	   981	   403	   300	 * NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS dword at 0x68, bit 21). Posted writes it issued
  1511	  1492	   982	   404	   301	 * earlier are already ordered ahead of the BME readback's completion (a completion may not
  1512	  1493	   983	   405	   302	 * pass a posted request). 0 when idle, -EBUSY when still pending after `timeout_us`,
  1513	  1494	   984	   406	   303	 * -EIO for an unreadable or dead function. */
  1514	  1495	   985	   407	   304	int nv_rs_pci_wait_no_pending(struct nv_rs_pci *p, u32 timeout_us)
  1515	  1496	   986	   408	   305	{
  1516	  1497	   987	   409	   306	    u32 v = 0;
  1517	  1498	   988	   410	   307	    int error = -EBUSY;
  1518	  1499	   989	   411	   308	    /* Monotonic deadline: idle must be observed by expiry (a clear seen later fails). */
  1519	  1500	   990	   412	   309	    u64 deadline = ktime_get_ns() + (u64)timeout_us * NSEC_PER_USEC;
  1520	  1501	   991	   413	   310	    if (!p) return -EINVAL;
  1521	  1502	   992	   414	   311	    mutex_lock(&p->access);
  1522	  1503	   993	   415	   312	    for (;;) {
  1523	  1504	   994	   416	   313	        u64 sampled = ktime_get_ns();
  1524	  1505	   995	   417	   314	        if (nv_rs_pci_is_removed(p) || pci_read_config_dword(p->pdev, 0x68, &v) ||
  1525	  1506	   996	   418	   315	            v == 0xffffffff) {
  1526	  1507	   997	   419	   316	            error = -EIO;
  1527	  1508	   998	   420	   317	            break;
  1528	  1509	   999	   421	   318	        }
  1529	  1510	  1000	   422	   319	        if (!(v & (1u << 21))) {
  1530	  1511	  1001	   423	   320	            error = sampled <= deadline ? 0 : -EBUSY;
  1531	  1512	  1002	   424	   321	            break;
  1532	  1513	  1003	   425	   322	        }
  1533	  1514	  1004	   426	   323	        if (ktime_get_ns() > deadline)
  1534	  1515	  1005	   427	   324	            break;
  1535	  1516	  1006	   428	   325	        usleep_range(10, 20);
  1536	  1517	  1007	   429	   326	    }
  1537	  1518	  1008	   430	   327	    mutex_unlock(&p->access);
  1538	  1519	  1009	   431	   328	    return error;
  1539	  1520	  1010	   432	   329	}
  1540	  1521	  1011	   433	   330	int nv_rs_pci_function_present(struct nv_rs_pci *p, u32 domain, u32 bus,
  1541	  1522	  1012	   434	   331	                               u32 slot, u32 function, bool *present)
  1542	  1523	  1013	   435	   332	{
  1543	  1524	  1014	   436	   333	    struct pci_dev *target;
  1544	  1525	  1015	   437	   334	    int error = 0;
  1545	  1526	  1016	   438	   335	    if (!present) return -EINVAL;
  1546	  1527	  1017	   439	   336	    *present = false;
  1547	  1528	  1018	   440	   337	    /* Linux takes a signed int domain, an 8-bit bus and PCI_DEVFN(slot,fn).
  1548	  1529	  1019	   441	   338	     * Validate before casts/macros: malformed addresses must never alias a BDF. */
  1549	  1530	  1020	   442	   339	    if (!p || domain > INT_MAX || bus > 255 || slot > 31 || function > 7)
  1550	  1531	  1021	   443	   340	        return -EINVAL;
  1551	  1532	  1022	   444	   341	    mutex_lock(&p->access);
  1552	  1533	  1023	   445	   342	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
  1553	  1534	  1024	   446	   343	    else {
  1554	  1535	  1025	   447	   344	        target = pci_get_domain_bus_and_slot((int)domain, bus,
  1555	  1536	  1026	   448	   345	                                             PCI_DEVFN(slot, function));
  1556	  1537	  1027	   449	   346	        if (target) {
  1557	  1538	  1028	   450	   347	            *present = !pci_dev_is_disconnected(target);
  1558	  1539	  1029	   451	   348	            pci_dev_put(target);
  1559	  1540	  1030	   452	   349	        }
  1560	  1541	  1031	   453	   350	    }
  1561	  1542	  1032	   454	31:static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
  1562	  1543	  1033	   455	32:static void usleep_range(unsigned long lo,unsigned long hi){(void)hi;nv_rs_mock_now_ns+=lo*1000ULL;}
  1563	  1544	  1034	   456	    19	KREL=$(uname -r)
  1564	  1545	  1035	   457	    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
  1565	  1546	  1036	   458	    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
  1566	  1547	  1037	   459	    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
  1567	  1548	  1038	   460	    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
  1568	  1549	  1039	   461	    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
  1569	  1550	  1040	   462	    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
  1570	  1551	  1041	   463	    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
  1571	  1552	  1042	   464	    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
  1572	  1553	  1043	   465	    28	    exit 1
  1573	  1554	  1044	   466	    29	fi
  1574	  1555	  1045	   467	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
  1575	  1556	  1046	   468	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
  1576	  1557	  1047	   469	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  1577	  1558	  1048	   470	    33	cp "$KO" "$FS/nvidia_rs.ko"
  1578	  1559	  1049	   471	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  1579	  1560	  1050	   472	    35	cat > "$FS/init" <<INIT
  1580	  1561	  1051	   473	    36	#!/bin/busybox sh
  1581	  1562	  1052	   474	    37	/bin/busybox --install -s /bin
  1582	  1563	  1053	   475	    38	mount -t proc proc /proc
  1583	  1564	  1054	   476	    39	mount -t sysfs sysfs /sys
  1584	  1565	  1055	   477	    40	mount -t devtmpfs devtmpfs /dev
  1585	  1566	  1056	   478	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  1586	  1567	  1057	   479	    42	# The bring-up notes still reach the log through the dmesg replay below.
  1587	  1568	  1058	   480	    43	dmesg -n 1
  1588	  1569	  1059	   481	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  1589	  1570	  1060	   482	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  1590	  1571	  1061	   483	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  1591	  1572	  1062	   484	    47	verdict=FAIL
  1592	  1573	  1063	   485	    48	bdf=""
  1593	  1574	  1064	   486	    49	for d in /sys/bus/pci/devices/*; do
  1594	  1575	  1065	   487	    50	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  1595	  1576	  1066	   488	    51	done
  1596	  1577	  1067	   489	    52	if [ -z "\$bdf" ]; then
  1597	  1578	  1068	   490	    53	    echo GB202_R595_NO_GPU
  1598	  1579	  1069	   491	    54	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  1599	  1580	  1070	   492	    55	    node=/dev/nvidia-rs-\$bdf
  1600	  1581	  1071	   493	    56	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  1601	  1582	  1072	   494	    57	    if [ -c \$node ]; then
  1602	  1583	  1073	   495	    58	        # The single first-open; its result is reported, never retried.
  1603	  1584	  1074	   496	    59	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  1604	  1585	  1075	   497	    60	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  1605	  1586	  1076	   498	    61	        echo GB202_R595_CONFIG_BEGIN
  1606	  1587	  1077	   499	    62	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  1607	  1588	  1078	   500	    63	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  1608	  1589	  1079	   501	    64	        echo GB202_R595_CONFIG_END
  1609	  1590	  1080	   502	    65	        dmesg | grep "bringup note 4753" || true
  1610	  1591	  1081	   503	    66	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  1611	  1592	  1082	   504	    67	        # Literal match (-F): the BDF's dots are not wildcards.
  1612	  1593	  1083	   505	    68	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  1613	  1594	  1084	   506	    69	            verdict=PASS
  1614	  1595	  1085	   507	    70	        fi
  1615	  1596	  1086	   508	    71	    else
  1616	  1597	  1087	   509	    72	        echo GB202_R595_NO_NODE
  1617	  1598	  1088	   510	    73	        dmesg | grep "bringup note 4753" || true
  1618	  1599	  1089	   511	    74	    fi
  1619	  1600	  1090	   512	    75	else
  1620	  1601	  1091	   513	    76	    echo GB202_R595_INSMOD_FAIL
  1621	  1602	  1092	   514	    77	fi
  1622	  1603	  1093	   515	    78	echo GB202_R595_ATTEMPT_\$verdict
  1623	  1604	  1094	   516	    79	sync
  1624	  1605	  1095	   517	    80	poweroff -f
  1625	  1606	  1096	   518	    81	INIT
  1626	  1607	  1097	   519	    82	chmod +x "$FS/init"
  1627	  1608	  1098	   520	    83	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  1628	  1609	  1099	   521	    84	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  1629	  1610	  1100	   522	    85	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  1630	  1611	  1101	   523	    86	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  1631	  1612	  1102	   524	    87	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  1632	  1613	  1103	   525	    88	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  1633	  1614	  1104	   526	    89	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  1634	  1615	  1105	   527	    90	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  1635	  1616	  1106	   528	    91	echo "${GATE:-0}" > "$OUT/gate"
  1636	  1617	  1107	   529	
  1637	  1618	  1108	   530	web search: 
  1638	  1619	  1109	   531	exec
  1639	  1620	  1110	   532	/bin/bash -lc "nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | sed -n '438,499p'; nl -ba src/nvidia/kernel/pci_mock.h | sed -n '17,42p'; grep -inE 'pci_read_config_dword' src/nvidia/kernel/pci_mock.h; grep -nEi 'tc0|traffic class|ats/pri|HDA' reports/blackwell-gb202-oracle-analysis.md" in /mnt/6tb/nvdriver
  1640	  1621	  1111	   533	 exited 1 in 0ms:
  1641	  1622	  1112	   534	   438	[    0.441200] Run /init as init process
  1642	  1623	  1113	   535	   439	GB202_R595_ATTEMPT_START level=1
  1643	  1624	  1114	   536	   440	[    0.446800] nvidia_rs: loading out-of-tree module taints kernel.
  1644	  1625	  1115	   537	   441	[    0.446807] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
  1645	  1626	  1116	   538	   442	[    0.449488] ACPI: \_SB_.GSIH: Enabled at IRQ 23
  1646	  1627	  1117	   539	   443	[    0.449570] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
  1647	  1628	  1118	   540	   444	[    0.449594] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
  1648	  1629	  1119	   541	   445	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  1649	  1630	  1120	   542	   446	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  1650	  1631	  1121	   543	   447	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  1651	  1632	  1122	   544	   448	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  1652	  1633	  1123	   545	   449	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  1653	  1634	  1124	   546	   450	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  1654	  1635	  1125	   547	   451	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  1655	  1636	  1126	   548	   452	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  1656	  1637	  1127	   549	   453	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  1657	  1638	  1128	   550	   454	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  1658	  1639	  1129	   551	   455	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  1659	  1640	  1130	   552	   456	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  1660	  1641	  1131	   553	   457	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  1661	  1642	  1132	   554	   458	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  1662	  1643	  1133	   555	   459	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  1663	  1644	  1134	   556	   460	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  1664	  1645	  1135	   557	   461	RC=0
  1665	  1646	  1136	   558	   462	GB202_R595_CONFIG_BEGIN
  1666	  1647	  1137	   559	   463	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
  1667	  1648	  1138	   560	   464	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
  1668	  1649	  1139	   561	   465	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
  1669	  1650	  1140	   562	   466	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
  1670	  1651	  1141	   563	   467	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
  1671	  1652	  1142	   564	   468	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  1672	  1653	  1143	   565	   469	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
  1673	  1654	  1144	   566	   470	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
  1674	  1655	  1145	   567	   471	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
  1675	  1656	  1146	   568	   472	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
  1676	  1657	  1147	   569	   473	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  1677	  1658	  1148	   570	   474	*
  1678	  1659	  1149	   571	   475	00000100
  1679	  1660	  1150	   572	   476	GB202_R595_CONFIG_END
  1680	  1661	  1151	   573	   477	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  1681	  1662	  1152	   574	   478	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  1682	  1663	  1153	   575	   479	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  1683	  1664	  1154	   576	   480	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  1684	  1665	  1155	   577	   481	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  1685	  1666	  1156	   578	   482	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  1686	  1667	  1157	   579	   483	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  1687	  1668	  1158	   580	   484	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  1688	  1669	  1159	   581	   485	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  1689	  1670	  1160	   582	   486	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  1690	  1671	  1161	   583	   487	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  1691	  1672	  1162	   584	   488	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  1692	  1673	  1163	   585	   489	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  1693	  1674	  1164	   586	   490	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  1694	  1675	  1165	   587	   491	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  1695	  1676	  1166	   588	   492	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  1696	  1677	  1167	   589	   493	GB202_R595_ATTEMPT_PASS
  1697	  1678	  1168	   590	   494	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
  1698	  1679	  1169	   591	   495	[    4.950887] reboot: Power down
  1699	  1680	  1170	   592	    17	#define PCI_BASE_CLASS_DISPLAY 3
  1700	  1681	  1171	   593	    18	#define PCIBIOS_SUCCESSFUL 0
  1701	  1682	  1172	   594	    19	#define PCI_DEVFN(slot,function) (((slot)<<3)|(function))
  1702	  1683	  1173	   595	    20	#define DMA_BIT_MASK(bits) ((bits)==64?UINT64_MAX:((1ULL<<(bits))-1))
  1703	  1684	  1174	   596	    21	#define READ_ONCE(v) (v)
  1704	  1685	  1175	   597	    22	#define WRITE_ONCE(v,n) ((v)=(n))
  1705	  1686	  1176	   598	    23	#define container_of(ptr,type,field) ((type*)((char*)(ptr)-offsetof(type,field)))
  1706	  1687	  1177	   599	    24	struct mutex {int placeholder;};
  1707	  1688	  1178	   600	    25	/* Time for the PCI drain wait (nv_rs_pci_wait_no_pending): a monotonic counter that the
  1708	  1689	  1179	   601	    26	 * mock sleep advances, so deadlines expire deterministically in tests. */
  1709	  1690	  1180	   602	    27	#ifndef NSEC_PER_USEC
  1710	  1691	  1181	   603	    28	#define NSEC_PER_USEC 1000ULL
  1711	  1692	  1182	   604	    29	#endif
  1712	  1693	  1183	   605	    30	static unsigned long long nv_rs_mock_now_ns;
  1713	  1694	  1184	   606	    31	static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
  1714	  1695	  1185	   607	    32	static void usleep_range(unsigned long lo,unsigned long hi){(void)hi;nv_rs_mock_now_ns+=lo*1000ULL;}
  1715	  1696	  1186	   608	    33	static void mutex_init(struct mutex*m){(void)m;}
  1716	  1697	  1187	   609	    34	static void mutex_lock(struct mutex*m){(void)m;}
  1717	  1698	  1188	   610	    35	static void mutex_unlock(struct mutex*m){(void)m;}
  1718	  1699	  1189	   611	    36	typedef struct { bool held; } raw_spinlock_t;
  1719	  1700	  1190	   612	    37	#define raw_spin_lock_init(lock) ((lock)->held = false)
  1720	  1701	  1191	   613	    38	#define raw_spin_lock_irqsave(lock, flags) do { \
  1721	  1702	  1192	   614	    39	    assert(!(lock)->held); (lock)->held = true; (flags) = 1; \
  1722	  1703	  1193	   615	    40	} while (0)
  1723	  1704	  1194	   616	    41	#define raw_spin_unlock_irqrestore(lock, flags) do { \
  1724	  1705	  1195	   617	    42	    assert((lock)->held && (flags) == 1); (lock)->held = false; \
  1725	  1706	  1196	   618	70:static int pci_read_config_dword(struct pci_dev*p,unsigned int offset,u32*value){
  1726	  1707	  1197	   619	
  1727	  1708	  1198	   620	web search: https://raw.githubusercontent.com/qemu/qemu/v10.2.1/hw/vfio/pci.c
  1728	  1709	  1199	   621	web search: 
  1729	  1710	  1200	   622	exec
  1730	  1711	  1201	   623	/bin/bash -lc "grep -inE 'ATS|PRI|TC0|traffic class|BusMaster|HDA|VC0|FLReset' reports/blackwell-gb202*md | head -70; nl -ba src/nvidia/kernel/pci_mock.h | sed -n '60,82p'" in /mnt/6tb/nvdriver
  1731	  1712	  1202	   624	 succeeded in 0ms:
  1732	  1713	  1203	   625	reports/blackwell-gb202-oracle-analysis.md:17:| `NVORACLE initdone result` | **0x0** (private 0x0) |
  1733	  1714	  1204	   626	reports/blackwell-gb202-oracle-analysis.md:42:| `pciConfigMirrorBase/Size` (0x50/0x54) | 0x92000 / 0x1000 | 0 / 0 | `kbifGetPciConfigSpacePriMirror_GH100` = `NV_EP_PCFGM`. GB202 binds the GH100 HAL. Our "Blackwell has no mirror" was true only for GB100/GB102/GB11x |
  1734	  1715	  1205	   627	reports/blackwell-gb202-r595-attempt-1-analysis.md:16:Each note was printed twice: once on the console, then again by the init script's `dmesg` grep. There was one open.
  1735	  1716	  1206	   628	reports/blackwell-gb202-r595-attempt-1-analysis.md:31:2. **FSP accepted the COT, and no diagnosed FSP/FMC stage failed.** Every staged failure records a `Gb20xStage` and prints `47530010..17`:
  1736	  1717	  1207	   629	reports/blackwell-gb202-r595-attempt-1-analysis.md:36:3. **The post-INIT_DONE RPCs never ran.** Both `SET_GUEST_SYSTEM_INFO` and `GET_GSP_STATIC_INFO` print `4753002x` whether they succeed or fail. So `execute_gsp_boot_r595` itself returned an error, or a `?` before it did.
  1737	  1718	  1208	   630	reports/blackwell-gb202-r595-attempt-1-analysis.md:47:   An expired wait in the FSP stages would also have printed a diagnostic note. So this was an immediate error.
  1738	  1719	  1209	   631	reports/blackwell-gb202-r595-attempt-1-analysis.md:104:   echo 0000:01:00.1 | sudo tee /sys/bus/pci/drivers/snd_hda_intel/bind
  1739	  1720	  1210	   632	reports/blackwell-gb202-r595-attempt-1-analysis.md:156:- A boot-event history with `OS_ERROR_LOG` / `UCODE_LIBOS_PRINT` payloads, plus the LOGINIT / LOGRM tails.
  1740	  1721	  1211	   633	reports/blackwell-gb202-r595-attempt-1-analysis.md:192:| Decoder | `tools/blackwell/decode_r595_notes.py LOG` turns the notes into named fields. It drops the guest's dmesg replay and shows the post-init failure (`0x47530022`) as the primary error. Missing words are reported as missing, not as 0 |
  1741	  1722	  1212	   634	reports/blackwell-gb202-r595-attempt-2-analysis.md:24:| | `rx_records 6` (statq `read_ptr` = `write_ptr` = 6): history `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | **GSP-RM ran, linked the queues and sent messages** |
  1742	  1723	  1213	   635	reports/blackwell-gb202-r595-attempt-2-analysis.md:49:   `UCODE_LIBOS_PRINT` records are also discarded.
  1743	  1724	  1214	   636	reports/blackwell-gb202-r595-attempt-2-analysis.md:59:3. Bind 01:00.0 to `nvidia` and 01:00.1 to `snd_hda_intel`, then check `nvidia-smi`.
  1744	  1725	  1215	   637	reports/blackwell-gb202-r595-attempt-2-analysis.md:75:  prints the dumps and `GB202_ORACLE_OPEN_OK` or `_FAIL`, and powers off.
  1745	  1726	  1216	   638	reports/blackwell-gb202-r595-attempt-3-analysis.md:21:| Status queue | 6 records: `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | same |
  1746	  1727	  1217	   639	reports/blackwell-gb202-r595-attempt-3-analysis.md:36:    `rpc_result_private` sentinel `0xffffffff`, seq 0 then 1, one element each)
  1747	  1728	  1218	   640	reports/blackwell-gb202-r595-attempt-3-analysis.md:54:5. **GSP-RM's own LibOS log rings (`LOGINIT`, `LOGRM`).** We cannot print the format strings
  1748	  1729	  1219	   641	reports/blackwell-gb202-r595-attempt-3-analysis.md:59:6. **The three `UCODE_LIBOS_PRINT` payloads** we receive just before INIT_DONE. We discard
  1749	  1730	  1220	   642	reports/blackwell-gb202-r595-attempt-3-analysis.md:101:  `UCODE_LIBOS_PRINT` payloads). Each is printed as `NVDUMP` lines.
  1750	  1731	  1221	   643	reports/blackwell-gb202-r595-attempt-3-analysis.md:102:- Oracle v2 dumps the same pages and log rings from stock at INIT_DONE. It also prints the
  1751	  1732	  1222	   644	reports/blackwell-gb202-r595-attempt-4-analysis.md:37:- No `NVDUMP` failure dump was printed, which is correct for a pass.
  1752	  1733	  1223	   645	reports/blackwell-gb202-r595-attempt-4-analysis.md:84:  archives print the loaded module's digest, which is checked against the archived one.
  1753	  1734	  1224	   646	reports/blackwell-gb202-r595-attempt-4-analysis.md:95:    from the same requester in TC0, and all traffic here is TC0;
  1754	  1735	  1225	   647	reports/blackwell-gb202-r595-attempt-4-analysis.md:97:  - the HDA function 01:00.1 has no driver in the guest and no access to these buffers;
  1755	  1736	  1226	   648	reports/blackwell-gb202-r595-attempt-4-analysis.md:98:  - ATS/PRI cannot be enabled, because the guest's 256-byte config space exposes no extended
  1756	  1737	  1227	   649	reports/blackwell-gb202-r595-attempt-4-analysis.md:106:  - treats `NO_GPU`, `NO_NODE` and `INSMOD_FAIL` as failures;
  1757	  1738	  1228	   650	reports/blackwell-gb202-r595-attempt-4-analysis.md:115:while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
  1758	  1739	  1229	   651	    60	#define WARN_ON_ONCE(v) ((v)?(++warnings,true):false)
  1759	  1740	  1230	   652	    61	static void *kzalloc(size_t n,int flags){(void)flags;if(fail_at==1)return NULL;void*p=calloc(1,n);if(p)allocations++;return p;}
  1760	  1741	  1231	   653	    62	static void kfree(void*p){if(p){allocations--;free(p);}}
  1761	  1742	  1232	   654	    63	static struct pci_dev*pci_dev_get(struct pci_dev*p){p->references++;return p;}
  1762	  1743	  1233	   655	    64	static void pci_dev_put(struct pci_dev*p){assert(p->references>1);p->references--;if(p==lookup_device)lookup_puts++;}
  1763	  1744	  1234	   656	    65	static struct pci_dev*pci_get_domain_bus_and_slot(int domain,unsigned int bus,unsigned int devfn){
  1764	  1745	  1235	   657	    66	 assert(domain>=0&&bus<=255&&devfn<=255);lookup_calls++;
  1765	  1746	  1236	   658	    67	 if(!lookup_device || lookup_device->domain!=(unsigned int)domain || lookup_device->bus!=bus || PCI_DEVFN(lookup_device->slot,lookup_device->function)!=devfn)return NULL;
  1766	  1747	  1237	   659	    68	 lookup_gets++;return pci_dev_get(lookup_device);
  1767	  1748	  1238	   660	    69	}
  1768	  1749	  1239	   661	    70	static int pci_read_config_dword(struct pci_dev*p,unsigned int offset,u32*value){
  1769	  1750	  1240	   662	    71	 assert(p==lookup_device&&offset<=0xffc&&!(offset&3));config_reads++;
  1770	  1751	  1241	   663	    72	 *value=config_read_error?UINT32_MAX:config_space[offset/4];return config_read_error;
  1771	  1752	  1242	   664	    73	}
  1772	  1753	  1243	   665	    74	static unsigned long pci_resource_flags(struct pci_dev*p,int bar){(void)bar;return p->flags;}
  1773	  1754	  1244	   666	    75	static resource_size_t pci_resource_start(struct pci_dev*p,int bar){(void)bar;return p->start;}
  1774	  1755	  1245	   667	    76	static resource_size_t pci_resource_len(struct pci_dev*p,int bar){(void)bar;return p->length;}
  1775	  1756	  1246	   668	    77	static int pci_enable_device_mem(struct pci_dev*p){if(fail_at==2)return -EIO;p->enables++;return 0;}
  1776	  1757	  1247	   669	    78	static void pci_disable_device(struct pci_dev*p){assert(p->enables);p->enables--;}
  1777	  1758	  1248	   670	    79	static int pci_request_region(struct pci_dev*p,int bar,const char*name){(void)bar;(void)name;if(fail_at==3||p->region)return -EBUSY;p->region=1;return 0;}
  1778	  1759	  1249	   671	    80	static void pci_release_region(struct pci_dev*p,int bar){(void)bar;assert(p->region);p->region=0;}
  1779	  1760	  1250	   672	    81	static void*pci_iomap(struct pci_dev*p,int bar,int length){(void)bar;(void)length;if(fail_at==4)return NULL;p->mappings++;return mmio;}
  1780	  1761	  1251	   673	    82	/* A partial mapping of one BAR; the mock has a single window. */
  1781	  1762	  1252	   674	
  1782	  1763	  1253	   675	exec
  1783	  1764	  1254	   676	/bin/bash -lc "python3 -B - <<'PY'
  1784	  1765	  1255	   677	import runpy, io, json, contextlib
  1785	  1766	  1256	   678	from pathlib import Path
  1786	  1767	  1257	   679	from unittest.mock import Mock
  1787	  1768	  1258	   680	p=runpy.run_path('tools/blackwell/vfio_gb202_plan.py')
  1788	  1769	  1259	   681	def verdict(text, rc='0'):
  1789	  1770	  1260	   682	    l,r=Mock(spec=Path),Mock(spec=Path)
  1790	  1771	  1261	   683	    l.is_file.return_value=True
  1791	  1772	  1262	   684	    l.read_text.return_value=text
  1792	  1773	  1263	   685	    r.read_text.return_value=rc
  1793	  1774	  1264	   686	    with contextlib.redirect_stdout(io.StringIO()) as out:
  1794	  1775	  1265	   687	        p['score'](l,r)
  1795	  1776	  1266	   688	    return json.loads(out.getvalue())['verdict']
  1796	  1777	  1267	   689	t=runpy.run_path('tools/blackwell/test_vfio_score.py')
  1797	  1778	  1268	   690	t['main'].__globals__['verdict']=verdict
  1798	  1779	  1269	   691	assert t['main']()==0
  1799	  1780	  1270	   692	base=t['PASS_LOG'].read_text().replace('\\r','')
  1800	  1781	  1271	   693	for marker in ['NO_GPU','NO_NODE','INSMOD_FAIL']:
  1801	  1782	  1272	   694	    print(marker,verdict(base+'GB202_R595_'+marker+'\\n'))
  1802	  1783	  1273	   695	for b in ['００００:00:03.0','000a:00:03.0','0000:00:03.٠','0000:00:20.0','0000:00:03.8']:
  1803	  1784	  1274	   696	    print(repr(b),verdict(base.replace('0000:00:03.0',b)))
  1804	  1785	  1275	   697	stage=[l for l in base.splitlines() if l.endswith(('47530001 00000002','47530001 00000003'))][:2]
  1805	  1786	  1276	   698	trim='\\n'.join(l for l in base.splitlines() if l not in stage)
  1806	  1787	  1277	   699	def inject(text,token,lines):
  1807	  1788	  1278	   700	    return text.replace(token,'\\n'.join(lines+[token]),1)
  1808	  1789	  1279	   701	replayed=inject(inject(trim,'GB202_R595_ATTEMPT_START',stage),'GB202_R595_ATTEMPT_PASS',stage)
  1809	  1790	  1280	   702	print('pre-START stages with only replay in window',verdict(replayed))
  1810	  1791	  1281	   703	rev=inject(trim,'GB202_R595_ATTEMPT_PASS',stage[::-1])
  1811	  1792	  1282	   704	print('only records in reverse line order',verdict(rev))
  1812	  1793	  1283	   705	print('stage3 equal time',verdict(base.replace('4.936220','3.660162')))
  1813	  1794	  1284	   706	print('stage3 with lower timestamp',verdict(base.replace('4.936220','1.660162')))
  1814	  1795	  1285	   707	PY" in /mnt/6tb/nvdriver
  1815	  1796	  1286	   708	 succeeded in 0ms:
  1816	  1797	  1287	   709	ok  attempt 4 as captured: PASS (want PASS)
  1817	  1798	  1288	   710	ok  attempt 4, QEMU rc 124: FAIL (want FAIL)
  1818	  1799	  1289	   711	ok  FAIL appended to the splitting printk: FAIL (want FAIL)
  1819	  1800	  1290	   712	ok  FAIL behind a stray prefix: FAIL (want FAIL)
  1820	  1801	  1291	   713	ok  second open result split after GB202_: FAIL (want FAIL)
  1821	  1802	  1292	   714	ok  open and PASS before START: FAIL (want FAIL)
  1822	  1803	  1293	   715	ok  stage notes quoted by another driver: FAIL (want FAIL)
  1823	  1804	  1294	   716	ok  contradictory module digests: FAIL (want FAIL)
  1824	  1805	  1295	   717	ok  FAIL split after G: FAIL (want FAIL)
  1825	  1806	  1296	   718	ok  FAIL split after GB20: FAIL (want FAIL)
  1826	  1807	  1297	   719	ok  NO_NODE present: FAIL (want FAIL)
  1827	  1808	  1298	   720	ok  INSMOD_FAIL present: FAIL (want FAIL)
  1828	  1809	  1299	   721	NO_GPU FAIL
  1829	  1810	  1300	   722	NO_NODE FAIL
  1830	  1811	  1301	   723	INSMOD_FAIL FAIL
  1831	  1812	  1302	   724	'００００:00:03.0' PASS
  1832	  1813	  1303	   725	'000a:00:03.0' FAIL
  1833	  1814	  1304	   726	'0000:00:03.٠' PASS
  1834	  1815	  1305	   727	'0000:00:20.0' FAIL
  1835	  1816	  1306	   728	'0000:00:03.8' FAIL
  1836	  1817	  1307	   729	pre-START stages with only replay in window PASS
  1837	  1818	  1308	   730	only records in reverse line order PASS
  1838	  1819	  1309	   731	stage3 equal time FAIL
  1839	  1820	  1310	   732	stage3 with lower timestamp FAIL
  1840	  1821	  1311	   733	
  1841	  1822	  1312	   734	web search: 'pci_enable_ats' in https://raw.githubusercontent.com/torvalds/linux/v7.0/drivers/iommu/intel/iommu.c
  1842	  1823	  1313	   735	web search: 
  1843	  1824	  1314	   736	exec
  1844	  1825	  1315	   737	/bin/bash -lc "ls reports | grep -Ei 'host|lspci|vfio|config|preflight|2bb1|iommu' | head -65; ls target/vm-gb202 | head -60; nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '24,32p'; nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | head -27" in /mnt/6tb/nvdriver
  1845	  1826	  1316	   738	 succeeded in 0ms:
  1846	  1827	  1317	   739	adapter-power-pci-host.log
  1847	  1828	  1318	   740	adapter-power-qemu-iommu.log
  1848	  1829	  1319	   741	adapter-timeout-qemu-iommu.log
  1849	  1830	  1320	   742	blackwell-rtxpro6000-bench-stock595-iommu-pt-contended.json
  1850	  1831	  1321	   743	blackwell-rtxpro6000-bench-stock595-iommu-pt-run1-contended.json
  1851	  1832	  1322	   744	blackwell-rtxpro6000-bench-stock595-iommu-pt-run1.json
  1852	  1833	  1323	   745	blackwell-rtxpro6000-bench-stock595-iommu-pt-run2-contended.json
  1853	  1834	  1324	   746	blackwell-rtxpro6000-bench-stock595-iommu-pt-run2.json
  1854	  1835	  1325	   747	blackwell-rtxpro6000-bench-stock595-iommu-pt-run3-contended.json
  1855	  1836	  1326	   748	blackwell-rtxpro6000-bench-stock595-iommu-pt-run3.json
  1856	  1837	  1327	   749	blackwell-rtxpro6000-bench-stock595-iommu-pt.json
  1857	  1838	  1328	   750	blackwell-rtxpro6000-hymt3-stock595-iommu-pt-contended.json
  1858	  1839	  1329	   751	blackwell-rtxpro6000-hymt3-stock595-iommu-pt.json
  1859	  1840	  1330	   752	blackwell-rtxpro6000-iommu-pt-comparison-contended.md
  1860	  1841	  1331	   753	blackwell-rtxpro6000-iommu-pt-comparison.md
  1861	  1842	  1332	   754	cold-msi-host.log
  1862	  1843	  1333	   755	cold-msi-qemu-iommu.log
  1863	  1844	  1334	   756	cold-pci-irq-host.log
  1864	  1845	  1335	   757	cold-pci-irq-qemu-iommu.log
  1865	  1846	  1336	   758	device-software-boot-host.log
  1866	  1847	  1337	   759	device-software-boot-qemu-iommu.log
  1867	  1848	  1338	   760	device-software-host-tests.log
  1868	  1849	  1339	   761	device-software-qemu-iommu.log
  1869	  1850	  1340	   762	direct-bringup-qemu-iommu.log
  1870	  1851	  1341	   763	fault-default-dma-host.log
  1871	  1852	  1342	   764	fault-owner-all-host.log
  1872	  1853	  1343	   765	fault-owner-dma-host.log
  1873	  1854	  1344	   766	fault-words-dma-host.log
  1874	  1855	  1345	   767	fault-words-host.log
  1875	  1856	  1346	   768	fault-words-vm-iommu.log
  1876	  1857	  1347	   769	fecs-mailbox-host.log
  1877	  1858	  1348	   770	gpu-bar0-metadata-host.log
  1878	  1859	  1349	   771	gpu-instances-host-final.log
  1879	  1860	  1350	   772	gpu-instances-host.log
  1880	  1861	  1351	   773	gpu-lifetime-review-host-tests.log
  1881	  1862	  1352	   774	gpu-operation-host.log
  1882	  1863	  1353	   775	gpu-operation-vm-iommu.log
  1883	  1864	  1354	   776	gpu-pci-bar0-vm-iommu.log
  1884	  1865	  1355	   777	gpu-pci-identity-host-final.log
  1885	  1866	  1356	   778	gpu-pci-identity-host.log
  1886	  1867	  1357	   779	gpu-pci-identity-vm-iommu.log
  1887	  1868	  1358	   780	gpu-pf-rom-acpi-host-tests.log
  1888	  1869	  1359	   781	gpu-pf-rom-cached-source-host-tests.log
  1889	  1870	  1360	   782	gpu-pf-rom-capture-host-tests.log
  1890	  1871	  1361	   783	gpu-pf-rom-cpu-u32-host-tests.log
  1891	  1872	  1362	   784	gpu-pf-rom-fwcopy-host-tests.log
  1892	  1873	  1363	   785	gpu-pf-rom-linux-registry-host-tests.log
  1893	  1874	  1364	   786	gpu-pf-rom-prom-host-tests.log
  1894	  1875	  1365	   787	gpu-pf-rom-source-host-tests.log
  1895	  1876	  1366	   788	gpu-pf-rom-supplied-host-tests.log
  1896	  1877	  1367	   789	gpu-pf-rom-tail-host-tests.log
  1897	  1878	  1368	   790	gpu-register-access-host.log
  1898	  1879	  1369	   791	gpu-register-access-vm-iommu.log
  1899	  1880	  1370	   792	gpu-registry-all-host.log
  1900	  1881	  1371	   793	gpu-registry-host-final.log
  1901	  1882	  1372	   794	gpu-registry-host.log
  1902	  1883	  1373	   795	gpu-registry-vm-iommu-final.log
  1903	  1884	  1374	   796	gpu-registry-vm-iommu.log
  1904	  1885	  1375	   797	gpu-stage-host.log
  1905	  1886	  1376	   798	gpu-stage-qemu-iommu.log
  1906	  1887	  1377	   799	gr-images-host.log
  1907	  1888	  1378	   800	gr-images-wpr-dma-host.log
  1908	  1889	  1379	   801	gr-netlist-host.log
  1909	  1890	  1380	   802	gv100-cold-pmc-host.log
  1910	  1891	  1381	   803	gv100-cold-pmc-qemu-iommu.log
  1911	  1892	  1382	   804	audit-report.json
  1912	  1893	  1383	   805	audit.json
  1913	  1894	  1384	   806	audit.txt
  1914	  1895	  1385	   807	firmware.sha256
  1915	  1896	  1386	   808	gate
  1916	  1897	  1387	   809	initramfs.cpio.gz
  1917	  1898	  1388	   810	level
  1918	  1899	  1389	   811	module.sha256
  1919	  1900	  1390	   812	qemu.rc
  1920	  1901	  1391	   813	root
  1921	  1902	  1392	   814	    24	
  1922	  1903	  1393	   815	    25	ROOT = Path(__file__).resolve().parents[2]
  1923	  1904	  1394	   816	    26	GPU = "0000:01:00.0"
  1924	  1905	  1395	   817	    27	FW = Path("/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
  1925	  1906	  1396	   818	    28	# The whole IOMMU group as recorded on this workstation: GPU + its HDA function.
  1926	  1907	  1397	   819	    29	EXPECTED_GROUP = {"0000:01:00.0": "0x10de:0x2bb1", "0000:01:00.1": "0x10de:0x22e8"}
  1927	  1908	  1398	   820	    30	ARCHIVE = ROOT / "target/vm-gb202/initramfs.cpio.gz"
  1928	  1909	  1399	   821	    31	
  1929	  1910	  1400	   822	    32	
  1930	  1911	  1401	   823	     1	# GB202 R595 attempt 4: analysis (2026-12-04) — PASS
  1931	  1912	  1402	   824	     2	
  1932	  1913	  1403	   825	     3	This is the first time **our Rust driver brought GSP-RM 595.99.02 up on a real GB202** (RTX PRO 6000
  1933	  1914	  1404	   826	     4	Blackwell, 10de:2bb1) and unloaded it cleanly.
  1934	  1915	  1405	   827	     5	
  1935	  1916	  1406	   828	     6	**Run:**
  1936	  1917	  1407	   829	     7	- Approved at 13:59 JST. The operator ran `run-attempt.sh`.
  1937	  1918	  1408	   830	     8	- Module `f06c3e79…`, gate 1, `bringup=1`: the attempt-3 build plus the FB hub sysmem-flush fix.
  1938	  1919	  1409	   831	     9	- Same VFIO q35 guest as before.
  1939	  1920	  1410	   832	    10	
  1940	  1921	  1411	   833	    11	**Logs:**
  1941	  1922	  1412	   834	    12	- This run: `reports/blackwell-gb202-r595-attempt-4-serial.log`
  1942	  1923	  1413	   835	    13	- Attempts 1–3: `reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log`
  1943	  1924	  1414	   836	    14	
  1944	  1925	  1415	   837	    15	**Verdict:** `vfio_gb202_plan.py --score` reports **PASS**: QEMU rc 0, `GB202_R595_OPEN_RC=0`, the
  1945	  1926	  1416	   838	    16	stage-3 note, and `GB202_R595_ATTEMPT_PASS`.
  1946	  1927	  1417	   839	    17	
  1947	  1928	  1418	   840	    18	## Timeline (guest clock, decoded with `tools/blackwell/decode_r595_notes.py`)
  1948	  1929	  1419	   841	    19	
  1949	  1930	  1420	   842	    20	| t (s) | Note | Meaning |
  1950	  1931	  1421	   843	    21	|---|---|---|
  1951	  1932	  1422	   844	    22	| 0.450 | `47530002 9`, `47530001 1` | GB20x family; R595 boot entered |
  1952	  1933	  1423	   845	    23	| 0.492 | `47530003 0457f7f0` | Firmware image byte count (72,875,504). It matches the archived 595.99.02 `gsp_ga10x.bin`, whose digest preflight checked |
  1953	  1934	  1424	   846	    24	| 3.657 | `47530008/09 0/0` | FB hub sysmem-flush pair at admission is the reset value, as required |
  1954	  1935	  1425	   847	    25	| 3.657 | `4753000a/0b 01148000/0` | Flush pair programmed. The single readback matches the flush page bus address `0x01148000` |
  1955	  1936	  1426	   848	    26	| 3.660 | `47530001 2` | Staging done, WPR meta written; FSP COT, GSP-FMC and GSP-RM start follow |
  1956	  1937	  1427	   849	    27	| 4.760 | `47530023 00002d03` | **INIT_DONE accepted** (result 0). `SET_GUEST_SYSTEM_INFO` answered, version 0x2d.03 |
  1957	  1938	  1428	   850	
  1958	  1939	  1429	   851	web search: 'pci_enable_ats(' in https://raw.githubusercontent.com/torvalds/linux/v7.0/drivers/pci/ats.c
  1959	  1940	  1430	   852	codex
  1960	  1941	  1431	   853	| Severity | Finding | Evidence (file:line) | Fix |
  1961	  1942	  1432	   854	|---|---|---|---|
  1962	  1943	  1433	   855	| High | **Stale stage records score PASS.** I moved both stages before START and left only their identical `dmesg` replay between START and PASS. The timestamps still compare in order, so the scorer accepts an attempt with no fresh stage events. | [Scorer:269](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:269), [guest replay:65](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:65) | Capture a kernel-log sequence boundary at START and use only newer records for the guest verdict and scorer. |
  1963	  1944	  1434	   856	| Medium | **An invalid BDF scores PASS.** Replacing the domain with four full-width zeros (`００００:00:03.0`) still passed. Conversely, valid ASCII domain `000a` failed. | [Note grammar:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [BDF check:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275) | Use `[0-9a-f]{4}` for the domain and `[0-7]` for the function. |
  1964	  1945	  1435	   857	| Medium | **A late clear can still succeed.** `sampled` is taken before the PCI config read. A read begun at 99 ms that returns clear at 101 ms passes the 100 ms deadline. The mock advances time only during sleep. | [Poll:313](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:313), [success check:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [mock clock:31](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:31) | Sample time immediately after the read. Add a mock read that crosses the deadline and must return `-EBUSY`. |
  1965	  1946	  1436	   858	| High | **The DMA argument is conditional, but its premises remain unverified for this setup.** The capture establishes a 256-byte guest config view. Physical ATS/PRI state and the traffic class of the GPU’s posted writes remain unverified. Both functions share a VFIO group, so an unbound HDA driver alone does not establish DMA isolation. Attempt 4 also predates the drain. | [Drain claim:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [config length:475](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:475), [group membership:28](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:28), [VFIO group semantics](https://www.kernel.org/doc/html/latest/driver-api/vfio.html) | State TC0, HDA quiescence, and physical ATS/PRI state as assumptions until supported by endpoint and host evidence. |
  1966	  1947	  1437	   859	| Verified | All 12 fixtures returned their expected verdicts in memory. All three terminal failure markers failed individually. Repair requires the full prefix and a nonempty remainder, and the guest sets `dmesg -n 1` before START. | [Fixtures:35](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:35), [repair:227](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:227), [terminal markers:248](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:248), [guest init:43](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:43) | None for these checks. |
  1967	  1948	  1438	   860	
  1968	  1949	  1439	   861	OPEN
  1969	  1950	  1440	   862	tokens used
  1970	  1951	  1441	   863	46,306
  1971	  1952	  1442	   864	| Severity | Finding | Evidence (file:line) | Fix |
  1972	  1953	  1443	   865	|---|---|---|---|
  1973	  1954	  1444	   866	| High | **Stale stage records score PASS.** I moved both stages before START and left only their identical `dmesg` replay between START and PASS. The timestamps still compare in order, so the scorer accepts an attempt with no fresh stage events. | [Scorer:269](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:269), [guest replay:65](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:65) | Capture a kernel-log sequence boundary at START and use only newer records for the guest verdict and scorer. |
  1974	  1955	  1445	   867	| Medium | **An invalid BDF scores PASS.** Replacing the domain with four full-width zeros (`００００:00:03.0`) still passed. Conversely, valid ASCII domain `000a` failed. | [Note grammar:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [BDF check:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275) | Use `[0-9a-f]{4}` for the domain and `[0-7]` for the function. |
  1975	  1956	  1446	   868	| Medium | **A late clear can still succeed.** `sampled` is taken before the PCI config read. A read begun at 99 ms that returns clear at 101 ms passes the 100 ms deadline. The mock advances time only during sleep. | [Poll:313](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:313), [success check:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [mock clock:31](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:31) | Sample time immediately after the read. Add a mock read that crosses the deadline and must return `-EBUSY`. |
  1976	  1957	  1447	   869	| High | **The DMA argument is conditional, but its premises remain unverified for this setup.** The capture establishes a 256-byte guest config view. Physical ATS/PRI state and the traffic class of the GPU’s posted writes remain unverified. Both functions share a VFIO group, so an unbound HDA driver alone does not establish DMA isolation. Attempt 4 also predates the drain. | [Drain claim:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [config length:475](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:475), [group membership:28](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:28), [VFIO group semantics](https://www.kernel.org/doc/html/latest/driver-api/vfio.html) | State TC0, HDA quiescence, and physical ATS/PRI state as assumptions until supported by endpoint and host evidence. |
  1977	  1958	  1448	   870	| Verified | All 12 fixtures returned their expected verdicts in memory. All three terminal failure markers failed individually. Repair requires the full prefix and a nonempty remainder, and the guest sets `dmesg -n 1` before START. | [Fixtures:35](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:35), [repair:227](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:227), [terminal markers:248](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:248), [guest init:43](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:43) | None for these checks. |
  1978	  1959	  1449	   871	
  1979	  1960	  1450	   872	OPEN
  1980	  1961	  1451	
  1981	  1962	  1452	exec
  1982	  1963	  1453	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
  1983	  1964	  1454	 succeeded in 0ms:
  1984	  1965	  1455	     1	#!/usr/bin/env python3
  1985	  1966	  1456	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
  1986	  1967	  1457	     3	
  1987	  1968	  1458	     4	    python3 tools/blackwell/test_vfio_score.py
  1988	  1969	  1459	     5	
  1989	  1970	  1460	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
  1990	  1971	  1461	     7	"""
  1991	  1972	  1462	     8	from __future__ import annotations
  1992	  1973	  1463	     9	
  1993	  1974	  1464	    10	import json
  1994	  1975	  1465	    11	import subprocess
  1995	  1976	  1466	    12	import sys
  1996	  1977	  1467	    13	import tempfile
  1997	  1978	  1468	    14	from pathlib import Path
  1998	  1979	  1469	    15	
  1999	  1980	  1470	    16	ROOT = Path(__file__).resolve().parents[2]
  2000	  1981	  1471	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
  2001	  1982	  1472	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
  2002	  1983	  1473	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  2003	  1984	  1474	    20	
  2004	  1985	  1475	    21	
  2005	  1986	  1476	    22	def verdict(text: str, rc: str = "0") -> str:
  2006	  1987	  1477	    23	    with tempfile.TemporaryDirectory() as d:
  2007	  1988	  1478	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
  2008	  1989	  1479	    25	        log.write_text(text)
  2009	  1990	  1480	    26	        rcf.write_text(rc + "\n")
  2010	  1991	  1481	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
  2011	  1992	  1482	    28	                             capture_output=True, text=True).stdout
  2012	  1993	  1483	    29	        return json.loads(out)["verdict"]
  2013	  1994	  1484	    30	
  2014	  1995	  1485	    31	
  2015	  1996	  1486	    32	def stale_stages(base: str) -> str:
  2016	  1997	  1487	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
  2017	  1998	  1488	    34	    lines = base.split("\n")
  2018	  1999	  1489	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  2019	  2000	  1490	    36	    moved = []
  2020	  2001	  1491	    37	    for stage in ("00000002", "00000003"):
  2021	  2002	  1492	    38	        for k in range(start + 1, len(lines)):
  2022	  2003	  1493	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
  2023	  2004	  1494	    40	                moved.append(lines.pop(k))
  2024	  2005	  1495	    41	                break
  2025	  2006	  1496	    42	    return "\n".join(lines[:start] + moved + lines[start:])
  2026	  2007	  1497	    43	
  2027	  2008	  1498	    44	
  2028	  2009	  1499	    45	def main() -> int:
  2029	  2010	  1500	    46	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
  2030	  2011	  1501	    47	    assert base.count(SPLIT) == 1
  2031	  2012	  1502	    48	    cases = {
  2032	  2013	  1503	    49	        "attempt 4 as captured": (base, "PASS"),
  2033	  2014	  1504	    50	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
  2034	  2015	  1505	    51	        "FAIL appended to the splitting printk": (
  2035	  2016	  1506	    52	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  2036	  2017	  1507	    53	        "FAIL behind a stray prefix": (
  2037	  2018	  1508	    54	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  2038	  2019	  1509	    55	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
  2039	  2020	  1510	    56	            "FAIL"),
  2040	  2021	  1511	    57	        "second open result split after GB202_": (
  2041	  2022	  1512	    58	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  2042	  2023	  1513	    59	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  2043	  2024	  1514	    60	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  2044	  2025	  1515	    61	        "open and PASS before START": (
  2045	  2026	  1516	    62	            base.replace("GB202_R595_ATTEMPT_START level=1",
  2046	  2027	  1517	    63	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
  2047	  2028	  1518	    64	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
  2048	  2029	  1519	    65	        "stage notes quoted by another driver": (
  2049	  2030	  1520	    66	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
  2050	  2031	  1521	    67	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
  2051	  2032	  1522	    68	            "FAIL"),
  2052	  2033	  1523	    69	        "contradictory module digests": (
  2053	  2034	  1524	    70	            base.replace("GB202_R595_ATTEMPT_START level=1",
  2054	  2035	  1525	    71	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
  2055	  2036	  1526	    72	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
  2056	  2037	  1527	    73	        "FAIL split after G": (
  2057	  2038	  1528	    74	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
  2058	  2039	  1529	    75	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  2059	  2040	  1530	    76	        "FAIL split after GB20": (
  2060	  2041	  1531	    77	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
  2061	  2042	  1532	    78	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
  2062	  2043	  1533	    79	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  2063	  2044	  1534	    80	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  2064	  2045	  1535	    81	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  2065	  2046	  1536	    82	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  2066	  2047	  1537	    83	        "stage records moved before START (replay only after)": (
  2067	  2048	  1538	    84	            stale_stages(base), "FAIL"),
  2068	  2049	  1539	    85	        "full-width domain digits in the BDF": (
  2069	  2050	  1540	    86	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
  2070	  2051	  1541	    87	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
  2071	  2052	  1542	    88	    }
  2072	  2053	  1543	    89	    bad = 0
  2073	  2054	  1544	    90	    for name, case in cases.items():
  2074	  2055	  1545	    91	        text, want = case[0], case[1]
  2075	  2056	  1546	    92	        got = verdict(text, case[2] if len(case) > 2 else "0")
  2076	  2057	  1547	    93	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
  2077	  2058	  1548	    94	        bad += got != want
  2078	  2059	  1549	    95	    return 1 if bad else 0
  2079	  2060	  1550	    96	
  2080	  2061	  1551	    97	
  2081	  2062	  1552	    98	if __name__ == "__main__":
  2082	  2063	  1553	    99	    sys.exit(main())
  2083	  2064	  1554	
  2084	  2065	  1555	exec
  2085	  2066	  1556	/bin/bash -lc "nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '37,105p'" in /mnt/6tb/nvdriver
  2086	  2067	  1557	 succeeded in 0ms:
  2087	  2068	  1558	    37	/bin/busybox --install -s /bin
  2088	  2069	  1559	    38	mount -t proc proc /proc
  2089	  2070	  1560	    39	mount -t sysfs sysfs /sys
  2090	  2071	  1561	    40	mount -t devtmpfs devtmpfs /dev
  2091	  2072	  1562	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  2092	  2073	  1563	    42	# The bring-up notes still reach the log through the dmesg replay below.
  2093	  2074	  1564	    43	dmesg -n 1
  2094	  2075	  1565	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  2095	  2076	  1566	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  2096	  2077	  1567	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  2097	  2078	  1568	    47	# Freshness boundary for the scorer: kernel records of this attempt are newer than this.
  2098	  2079	  1569	    48	echo GB202_R595_START_UPTIME=\$(cut -d' ' -f1 /proc/uptime)
  2099	  2080	  1570	    49	verdict=FAIL
  2100	  2081	  1571	    50	bdf=""
  2101	  2082	  1572	    51	for d in /sys/bus/pci/devices/*; do
  2102	  2083	  1573	    52	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  2103	  2084	  1574	    53	done
  2104	  2085	  1575	    54	if [ -z "\$bdf" ]; then
  2105	  2086	  1576	    55	    echo GB202_R595_NO_GPU
  2106	  2087	  1577	    56	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  2107	  2088	  1578	    57	    node=/dev/nvidia-rs-\$bdf
  2108	  2089	  1579	    58	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  2109	  2090	  1580	    59	    if [ -c \$node ]; then
  2110	  2091	  1581	    60	        # The single first-open; its result is reported, never retried.
  2111	  2092	  1582	    61	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  2112	  2093	  1583	    62	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  2113	  2094	  1584	    63	        echo GB202_R595_CONFIG_BEGIN
  2114	  2095	  1585	    64	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  2115	  2096	  1586	    65	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  2116	  2097	  1587	    66	        echo GB202_R595_CONFIG_END
  2117	  2098	  1588	    67	        dmesg | grep "bringup note 4753" || true
  2118	  2099	  1589	    68	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  2119	  2100	  1590	    69	        # Literal match (-F): the BDF's dots are not wildcards.
  2120	  2101	  1591	    70	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  2121	  2102	  1592	    71	            verdict=PASS
  2122	  2103	  1593	    72	        fi
  2123	  2104	  1594	    73	    else
  2124	  2105	  1595	    74	        echo GB202_R595_NO_NODE
  2125	  2106	  1596	    75	        dmesg | grep "bringup note 4753" || true
  2126	  2107	  1597	    76	    fi
  2127	  2108	  1598	    77	else
  2128	  2109	  1599	    78	    echo GB202_R595_INSMOD_FAIL
  2129	  2110	  1600	    79	fi
  2130	  2111	  1601	    80	echo GB202_R595_ATTEMPT_\$verdict
  2131	  2112	  1602	    81	sync
  2132	  2113	  1603	    82	poweroff -f
  2133	  2114	  1604	    83	INIT
  2134	  2115	  1605	    84	chmod +x "$FS/init"
  2135	  2116	  1606	    85	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  2136	  2117	  1607	    86	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  2137	  2118	  1608	    87	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  2138	  2119	  1609	    88	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  2139	  2120	  1610	    89	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  2140	  2121	  1611	    90	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  2141	  2122	  1612	    91	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  2142	  2123	  1613	    92	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  2143	  2124	  1614	    93	echo "${GATE:-0}" > "$OUT/gate"
  2144	  2125	  1615	    94	echo "$LEVEL" > "$OUT/level"
  2145	  2126	  1616	    95	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
  2146	  2127	  1617	    96	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
  2147	  2128	  1618	    97	# tracked copy in reports/ is restored afterwards (the gate owns that file).
  2148	  2129	  1619	    98	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
  2149	  2130	  1620	    99	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
  2150	  2131	  1621	   100	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
  2151	  2132	  1622	   101	    # there (committed or locally edited) and put it back afterwards.
  2152	  2133	  1623	   102	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
  2153	  2134	  1624	   103	    SAVED="$OUT/report.saved"
  2154	  2135	  1625	   104	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
  2155	  2136	  1626	   105	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
  2156	  2137	  1627	
  2157	  2138	  1628	exec
  2158	  2139	  1629	/bin/bash -lc "rg -n 'pending|deadline|slow|drain|ktime|delay' src/nvidia/kernel/{pci-fixtures.c,pci_mock.h}" in /mnt/6tb/nvdriver
  2159	  2140	  1630	exec
  2160	  2141	  1631	/bin/bash -lc "nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | sed -n '74,132p'" in /mnt/6tb/nvdriver
  2161	  2142	  1632	 exited 127 in 0ms:
  2162	  2143	  1633	/bin/bash: line 1: rg: command not found
  2163	  2144	  1634	
  2164	  2145	  1635	 succeeded in 0ms:
  2165	  2146	  1636	    74	- removes a kernel message that starts mid-line, which rejoins the guest line.
  2166	  2147	  1637	    75	
  2167	  2148	  1638	    76	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
  2168	  2149	  1639	    77	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
  2169	  2150	  1640	    78	
  2170	  2151	  1641	    79	## Teardown hardening after the PASS (Codex round 31)
  2171	  2152	  1642	    80	
  2172	  2153	  1643	    81	- **Scorer.** The rejoin is now limited to a line that starts with a guest marker fragment. Every
  2173	  2154	  1644	    82	  marker is counted wherever it appears: exactly one START, open result, PASS, and no FAIL. The
  2174	  2155	  1645	    83	  stage-3 note must come from `nvidia_rs` on the same BDF as the stage-2 note before it. Newer
  2175	  2156	  1646	    84	  archives print the loaded module's digest, which is checked against the archived one.
  2176	  2157	  1647	    85	  Adversarial fixtures (a FAIL behind a stray prefix, a second open result) now score FAIL.
  2177	  2158	  1648	    86	- **DMA.** On every Release, the teardown now runs in this order:
  2178	  2159	  1649	    87	  1. Clear bus mastering, verified by config readback. A failure parks (`dead0004`).
  2179	  2160	  1650	    88	  2. Wait, against a monotonic 100 ms deadline, until Device Status Transactions Pending
  2180	  2161	  1651	    89	     (GB20x config 0x68 bit 21) is clear. Otherwise park (`dead0007`).
  2181	  2162	  1652	    90	  3. Restore the flush pair to 0/0, verified (`dead0006` on failure).
  2182	  2163	  1653	    91	  4. Free the pages.
  2183	  2164	  1654	    92	
  2184	  2165	  1655	    93	  What this establishes, and what it assumes (Codex rounds 33–34):
  2185	  2166	  1656	    94	  - **Established.** The BME clear is confirmed by readback. Transactions Pending is observed
  2186	  2167	  1657	    95	    clear before a monotonic deadline; non-posted requests are what it covers.
  2187	  2168	  1658	    96	  - **Assumed, not yet evidenced on this setup.**
  2188	  2169	  1659	    97	    - The GPU's posted writes use TC0, so the BME readback completion orders them.
  2189	  2170	  1660	    98	    - The HDA function 01:00.1, which shares the VFIO group, issues no DMA to these buffers. It
  2190	  2171	  1661	    99	      has no guest driver, but that alone is not isolation.
  2191	  2172	  1662	   100	    - Physical ATS/PRI is disabled. The guest sees only 256 bytes of config space, which says
  2192	  2173	  1663	   101	      nothing about the host-side endpoint state.
  2193	  2174	  1664	   102	
  2194	  2175	  1665	   103	  These need endpoint and host evidence before the drain counts as proven.
  2195	  2176	  1666	   104	  Bare metal and live sessions need these re-established. Attempt 4's own teardown predates
  2196	  2177	  1667	   105	  this and left BME on (post-open command word `0x0107`); the capture shows no harm.
  2197	  2178	  1668	   106	- **Console.** The guest now sets `dmesg -n 1`, so kernel messages no longer interleave with
  2198	  2179	  1669	   107	  marker lines. Notes still reach the log through the dmesg replay. The guest also prints
  2199	  2180	  1670	   108	  `START_UPTIME`, and the scorer counts only stage records newer than it. Legacy logs without
  2200	  2181	  1671	   109	  that marker need both the live copy and the replay after START. The scorer additionally:
  2201	  2182	  1672	   110	  - rejects any split or partial marker;
  2202	  2183	  1673	   111	  - treats `NO_GPU`, `NO_NODE` and `INSMOD_FAIL` as failures;
  2203	  2184	  1674	   112	  - requires stage 2 before stage 3 by timestamp, on a valid BDF.
  2204	  2185	  1675	   113	
  2205	  2186	  1676	   114	  `tools/blackwell/test_vfio_score.py` holds 14 adversarial fixtures.
  2206	  2187	  1677	   115	
  2207	  2188	  1678	   116	## GPU state and safe return
  2208	  2189	  1679	   117	
  2209	  2190	  1680	   118	GSP-RM was unloaded and halted, and every buffer was released after the flush pair was restored.
  2210	  2191	  1681	   119	This is the cleanest end state of any run so far. Return the GPU by the usual procedure: reset
  2211	  2192	  1682	   120	while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
  2212	  2193	  1683	   121	
  2213	  2194	  1684	   122	## What this does not yet cover (the driver is not complete)
  2214	  2195	  1685	   123	
  2215	  2196	  1686	   124	- **Bring-up levels 2–8 on GB202 R595,** and the live R595 session (level ≥ 9). The live session
  2216	  2197	  1687	   125	  is gated off: the forwarding layer, session lock and teardown need finishing, and so does the
  2217	  2198	  1688	   126	  flush-pair handover for it (Codex round 28, S6).
  2218	  2199	  1689	   127	- **Bare-metal parity:**
  2219	  2200	  1690	   128	  - real ACPI data;
  2220	  2201	  1691	   129	  - chipset tables;
  2221	  2202	  1692	   130	  - the window-channel flag on display-less SKUs;
  2222	  2203	  1693	   131	  - PCIe Device Control and LTR. The config dumps from both guests are available for comparison.
  2223	  2204	  1694	   132	- **Repeatability:** one PASS is one sample.
  2224	  2205	  1695	
  2225	  2206	  1696	exec
  2226	  2207	  1697	/bin/bash -lc "rg -n 'ATTEMPT_|OPEN_RC|47530001 0000000[23]|CONFIG_(BEGIN|END)' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
  2227	  2208	  1698	 exited 127 in 0ms:
  2228	  2209	  1699	/bin/bash: line 1: rg: command not found
  2229	  2210	  1700	
  2230	  2211	  1701	exec
  2231	  2212	  1702	/bin/bash -lc "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '285,342p'" in /mnt/6tb/nvdriver
  2232	  2213	  1703	 succeeded in 0ms:
  2233	  2214	  1704	   285	    else {
  2234	  2215	  1705	   286	        u16 cmd = 0;
  2235	  2216	  1706	   287	        if (enable) pci_set_master(p->pdev);
  2236	  2217	  1707	   288	        else pci_clear_master(p->pdev);
  2237	  2218	  1708	   289	        /* Read the command register back: success means the device now reports the
  2238	  2219	  1709	   290	         * requested Bus Master Enable state (a dead device reads all ones). */
  2239	  2220	  1710	   291	        if (pci_read_config_word(p->pdev, PCI_COMMAND, &cmd) || cmd == 0xffff ||
  2240	  2221	  1711	   292	            !!(cmd & PCI_COMMAND_MASTER) != !!enable)
  2241	  2222	  1712	   293	            error = -EIO;
  2242	  2223	  1713	   294	    }
  2243	  2224	  1714	   295	    mutex_unlock(&p->access);
  2244	  2225	  1715	   296	    return error;
  2245	  2226	  1716	   297	}
  2246	  2227	  1717	   298	/* After Bus Master Enable was cleared: wait until the GB20x function reports no
  2247	  2228	  1718	   299	 * outstanding non-posted requests (Device Status Transactions Pending, the fixed
  2248	  2229	  1719	   300	 * NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS dword at 0x68, bit 21). Posted writes it issued
  2249	  2230	  1720	   301	 * earlier are already ordered ahead of the BME readback's completion (a completion may not
  2250	  2231	  1721	   302	 * pass a posted request). 0 when idle, -EBUSY when still pending after `timeout_us`,
  2251	  2232	  1722	   303	 * -EIO for an unreadable or dead function. */
  2252	  2233	  1723	   304	int nv_rs_pci_wait_no_pending(struct nv_rs_pci *p, u32 timeout_us)
  2253	  2234	  1724	   305	{
  2254	  2235	  1725	   306	    u32 v = 0;
  2255	  2236	  1726	   307	    int error = -EBUSY;
  2256	  2237	  1727	   308	    /* Monotonic deadline: idle must be observed by expiry (a clear seen later fails). */
  2257	  2238	  1728	   309	    u64 deadline = ktime_get_ns() + (u64)timeout_us * NSEC_PER_USEC;
  2258	  2239	  1729	   310	    if (!p) return -EINVAL;
  2259	  2240	  1730	   311	    mutex_lock(&p->access);
  2260	  2241	  1731	   312	    for (;;) {
  2261	  2242	  1732	   313	        u64 sampled;
  2262	  2243	  1733	   314	        if (nv_rs_pci_is_removed(p) || pci_read_config_dword(p->pdev, 0x68, &v) ||
  2263	  2244	  1734	   315	            v == 0xffffffff) {
  2264	  2245	  1735	   316	            error = -EIO;
  2265	  2246	  1736	   317	            break;
  2266	  2247	  1737	   318	        }
  2267	  2248	  1738	   319	        /* After the read: a clear that only arrived past the deadline does not count. */
  2268	  2249	  1739	   320	        sampled = ktime_get_ns();
  2269	  2250	  1740	   321	        if (!(v & (1u << 21))) {
  2270	  2251	  1741	   322	            error = sampled <= deadline ? 0 : -EBUSY;
  2271	  2252	  1742	   323	            break;
  2272	  2253	  1743	   324	        }
  2273	  2254	  1744	   325	        if (ktime_get_ns() > deadline)
  2274	  2255	  1745	   326	            break;
  2275	  2256	  1746	   327	        usleep_range(10, 20);
  2276	  2257	  1747	   328	    }
  2277	  2258	  1748	   329	    mutex_unlock(&p->access);
  2278	  2259	  1749	   330	    return error;
  2279	  2260	  1750	   331	}
  2280	  2261	  1751	   332	int nv_rs_pci_function_present(struct nv_rs_pci *p, u32 domain, u32 bus,
  2281	  2262	  1752	   333	                               u32 slot, u32 function, bool *present)
  2282	  2263	  1753	   334	{
  2283	  2264	  1754	   335	    struct pci_dev *target;
  2284	  2265	  1755	   336	    int error = 0;
  2285	  2266	  1756	   337	    if (!present) return -EINVAL;
  2286	  2267	  1757	   338	    *present = false;
  2287	  2268	  1758	   339	    /* Linux takes a signed int domain, an 8-bit bus and PCI_DEVFN(slot,fn).
  2288	  2269	  1759	   340	     * Validate before casts/macros: malformed addresses must never alias a BDF. */
  2289	  2270	  1760	   341	    if (!p || domain > INT_MAX || bus > 255 || slot > 31 || function > 7)
  2290	  2271	  1761	   342	        return -EINVAL;
  2291	  2272	  1762	
  2292	  2273	  1763	exec
  2293	  2274	  1764	/bin/bash -lc "rg --files --hidden --no-ignore target | rg 'pci-fixtures|pci_fixtures|test_pci_adapter' | head -50" in /mnt/6tb/nvdriver
  2294	  2275	  1765	 succeeded in 0ms:
  2295	  2276	  1766	/bin/bash: line 1: rg: command not found
  2296	  2277	  1767	/bin/bash: line 1: rg: command not found
  2297	  2278	  1768	
  2298	  2279	  1769	exec
  2299	  2280	  1770	/bin/bash -lc "grep -anE 'ATTEMPT_|OPEN_RC|47530001 0000000[23]|CONFIG_(BEGIN|END)|GB202_R595_OPEN_' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
  2300	  2281	  1771	 succeeded in 0ms:
  2301	  2282	  1772	439:GB202_R595_ATTEMPT_START level=1
  2302	  2283	  1773	452:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  2303	  2284	  1774	459:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  2304	  2285	  1775	460:GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  2305	  2286	  1776	462:GB202_R595_CONFIG_BEGIN
  2306	  2287	  1777	476:GB202_R595_CONFIG_END
  2307	  2288	  1778	484:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  2308	  2289	  1779	491:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  2309	  2290	  1780	493:GB202_R595_ATTEMPT_PASS
  2310	  2291	  1781	
  2311	  2292	  1782	exec
  2312	  2293	  1783	/bin/bash -lc 'type -P tcc; type -P clang; type -P lli; ls /usr/bin/lli*' in /mnt/6tb/nvdriver
  2313	  2294	  1784	 exited 2 in 0ms:
  2314	  2295	  1785	ls: cannot access '/usr/bin/lli*': No such file or directory
  2315	  2296	  1786	
  2316	  2297	  1787	exec
  2317	  2298	  1788	/bin/bash -lc "grep -nEi 'pending|deadline|slow|drain|ktime|delay|clock' src/nvidia/kernel/{pci-fixtures.c,pci_mock.h}" in /mnt/6tb/nvdriver
  2318	  2299	  1789	 succeeded in 0ms:
  2319	  2300	  1790	src/nvidia/kernel/pci-fixtures.c:73: /* Drain wait: Transactions Pending (0x68 bit 21) clear -> 0; stuck -> -EBUSY by the
  2320	  2301	  1791	src/nvidia/kernel/pci-fixtures.c:74:  * deadline; a read that returns clear only after the deadline -> -EBUSY. */
  2321	  2302	  1792	src/nvidia/kernel/pci-fixtures.c:76: config_space[0x68/4]=0;CHECK(!nv_rs_pci_wait_no_pending(lease,100));
  2322	  2303	  1793	src/nvidia/kernel/pci-fixtures.c:77: config_space[0x68/4]=1u<<21;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
  2323	  2304	  1794	src/nvidia/kernel/pci-fixtures.c:78: config_space[0x68/4]=0;nv_rs_mock_config_read_ns=200000;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
  2324	  2305	  1795	src/nvidia/kernel/pci-fixtures.c:79: nv_rs_mock_config_read_ns=0;config_read_error=1;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EIO);config_read_error=0;lookup_device=NULL;p.bme_stuck=true;CHECK(!nv_rs_pci_bus_master(lease,true));CHECK(nv_rs_pci_bus_master(lease,false)==-EIO&&p.master);p.bme_stuck=false;CHECK(!nv_rs_pci_bus_master(lease,true)&&p.master);CHECK(nv_rs_pci_get(lease));nv_rs_pci_mark_removed(lease);CHECK(nv_rs_pci_is_removed(lease));CHECK(nv_rs_pci_read32(lease,0,&v)==-ENODEV);CHECK(nv_rs_pci_write32(lease,0,0)==-ENODEV);CHECK(nv_rs_pci_dma_acquire(lease,32)==-ENODEV);CHECK(nv_rs_pci_bus_master(lease,true)==-ENODEV);
  2325	  2306	  1796	src/nvidia/kernel/pci_mock.h:25:/* Time for the PCI drain wait (nv_rs_pci_wait_no_pending): a monotonic counter that the
  2326	  2307	  1797	src/nvidia/kernel/pci_mock.h:26: * mock sleep advances, so deadlines expire deterministically in tests. */
  2327	  2308	  1798	src/nvidia/kernel/pci_mock.h:31:/* Simulated duration of one config read (a slow read can cross a deadline). */
  2328	  2309	  1799	src/nvidia/kernel/pci_mock.h:33:static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
  2329	  2310	  1800	
  2330	  2311	  1801	exec
  2331	  2312	  1802	/bin/bash -lc 'head -40 src/nvidia/kernel/pci-fixtures.c; tail -40 src/nvidia/kernel/pci-fixtures.c' in /mnt/6tb/nvdriver
  2332	  2313	  1803	 succeeded in 0ms:
  2333	  2314	  1804	#define NV_RS_PCI_HOST_FIXTURE
  2334	  2315	  1805	#include "../../../kernel-open/nvidia/pci_adapter.c"
  2335	  2316	  1806	#include <stdio.h>
  2336	  2317	  1807	static struct pci_driver own={"nvidia_rs"},other={"nvidia"};
  2337	  2318	  1808	static unsigned int checks;
  2338	  2319	  1809	#define CHECK(v) do{assert(v);checks++;}while(0)
  2339	  2320	  1810	static struct pci_dev initial(void){struct pci_dev p={0};p.driver=&own;p.vendor=0x10de;p.class=0x030200;p.references=1;p.start=0x100000;p.length=sizeof mmio;p.flags=IORESOURCE_MEM;return p;}
  2340	  2321	  1811	static void clean(struct pci_dev*p){CHECK(p->references==1&&p->enables==0&&p->region==0&&p->mappings==0&&allocations==0);}
  2341	  2322	  1812	int main(void){
  2342	  2323	  1813	 struct pci_dev p=initial();struct nv_rs_pci *lease=(void*)1;current=&p;(void)current;
  2343	  2324	  1814	 p.driver=&other;CHECK(nv_rs_pci_open(&p,&lease)==-EPERM&&lease==NULL);clean(&p);
  2344	  2325	  1815	 p=initial();p.class=0x030100;CHECK(nv_rs_pci_open(&p,&lease)==-ENODEV);clean(&p);
  2345	  2326	  1816	 p=initial();p.length=0xa00;CHECK(nv_rs_pci_open(&p,&lease)==-ENXIO);clean(&p);
  2346	  2327	  1817	 for(fail_at=1;fail_at<=5;fail_at++){p=initial();lease=(void*)1;CHECK(nv_rs_pci_open(&p,&lease)!=0&&lease==NULL);clean(&p);}fail_at=0;
  2347	  2328	  1818	 p=initial();CHECK(!nv_rs_pci_open(&p,&lease));CHECK(p.references==2&&p.region&&p.enables==1&&p.mappings==1);CHECK(p.dev.mask==UINT32_MAX);
  2348	  2329	  1819	 struct pci_dev second=initial();
  2349	  2330	  1820	 struct nv_rs_pci *second_lease=NULL;
  2350	  2331	  1821	 CHECK(!nv_rs_pci_open(&second,&second_lease));
  2351	  2332	  1822	 unsigned long first_flags=nv_rs_pci_timer_irq_lock(lease);
  2352	  2333	  1823	 CHECK(lease->timer_irq.held&&!second_lease->timer_irq.held);
  2353	  2334	  1824	 unsigned long fifo_flags=nv_rs_pci_fifo_irq_lock(lease);
  2354	  2335	  1825	 CHECK(lease->fifo_irq.held&&!second_lease->fifo_irq.held);
  2355	  2336	  1826	 nv_rs_pci_fifo_irq_unlock(lease,fifo_flags);
  2356	  2337	  1827	 CHECK(!lease->fifo_irq.held&&lease->timer_irq.held);
  2357	  2338	  1828	 unsigned long second_flags=nv_rs_pci_timer_irq_lock(second_lease);
  2358	  2339	  1829	 nv_rs_pci_timer_irq_unlock(lease,first_flags);
  2359	  2340	  1830	 CHECK(!lease->timer_irq.held&&second_lease->timer_irq.held);
  2360	  2341	  1831	 nv_rs_pci_timer_irq_unlock(second_lease,second_flags);
  2361	  2342	  1832	 CHECK(!second_lease->timer_irq.held);
  2362	  2343	  1833	 nv_rs_pci_put(second_lease);
  2363	  2344	  1834	 CHECK(second.references==1&&!second.enables&&!second.region&&!second.mappings&&allocations==1);
  2364	  2345	  1835	 u64 mapped=1,physical=2,extent=3;
  2365	  2346	  1836	 CHECK(!nv_rs_pci_bar0_info(lease,&mapped,&physical,&extent));
  2366	  2347	  1837	 CHECK(mapped==(u64)(unsigned long)mmio&&physical==p.start&&extent==p.length);
  2367	  2348	  1838	 CHECK(mmio_reads==0&&mmio_writes==0);
  2368	  2349	  1839	 CHECK(nv_rs_pci_bar0_info(lease,NULL,&physical,&extent)==-EINVAL);
  2369	  2350	  1840	 CHECK(nv_rs_pci_bar0_info(NULL,&mapped,&physical,&extent)==-EINVAL);
  2370	  2351	  1841	 p.disconnected=true;CHECK(nv_rs_pci_bar0_info(lease,&mapped,&physical,&extent)==-ENODEV);p.disconnected=false;
  2371	  2352	  1842	 /* Lookup never acquires resources or changes another driver's device. */
  2372	  2353	  1843	 struct pci_dev target=initial();target.driver=&other;target.domain=0x12345;target.bus=255;target.slot=31;target.function=7;lookup_device=&target;
  2373	  2354	  1844	 target.disconnected=true;CHECK(!nv_rs_pci_function_present(lease,target.domain,target.bus,target.slot,target.function,&present)&&!present);CHECK(target.references==1&&lookup_gets==lookup_puts);target.disconnected=false;
  2374	  2355	  1845	 queries=lookup_calls;
  2375	  2356	  1846	 const u32 bad[][4]={{0x80000000u,0,0,0},{UINT32_MAX,0,0,0},{0,256,0,0},{0,0,32,0},{0,0,0,8}};
  2376	  2357	  1847	 for(unsigned int i=0;i<sizeof bad/sizeof bad[0];i++){present=true;CHECK(nv_rs_pci_function_present(lease,bad[i][0],bad[i][1],bad[i][2],bad[i][3],&present)==-EINVAL&&!present);}
  2377	  2358	  1848	 CHECK(lookup_calls==queries);CHECK(nv_rs_pci_function_present(lease,0,0,0,0,NULL)==-EINVAL);CHECK(nv_rs_pci_function_present(NULL,0,0,0,0,&present)==-EINVAL&&!present);
  2378	  2359	  1849	 target.domain=INT_MAX;CHECK(!nv_rs_pci_function_present(lease,target.domain,target.bus,target.slot,target.function,&present)&&present);CHECK(target.references==1&&lookup_gets==lookup_puts);
  2379	  2360	  1850	 /* Config reads are separate from presence and preserve absent/error values. */
  2380	  2361	  1851	 u32 cfg=0;config_space[0xffc/4]=UINT32_MAX;
  2381	  2362	  1852	 CHECK(!nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0xffc,&cfg)&&cfg==UINT32_MAX);
  2382	  2363	  1853	 CHECK(target.references==1&&lookup_gets==lookup_puts&&config_reads==1);
  2383	  2364	  1854	 cfg=123;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,6,0,&cfg)==-ENOENT&&cfg==0);
  2384	  2365	  1855	 target.disconnected=true;cfg=123;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0,&cfg)==-ENODEV&&cfg==0);target.disconnected=false;
  2385	  2366	  1856	 config_read_error=0x86;cfg=123;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0,&cfg)==-EIO&&cfg==0);config_read_error=0;
  2386	  2367	  1857	 CHECK(target.references==1&&lookup_gets==lookup_puts);
  2387	  2368	  1858	 queries=lookup_calls;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,1,&cfg)==-EINVAL);CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0x1000,&cfg)==-ERANGE);
  2388	  2369	  1859	 for(unsigned int i=0;i<sizeof bad/sizeof bad[0];i++)CHECK(nv_rs_pci_read_config32(lease,bad[i][0],bad[i][1],bad[i][2],bad[i][3],0,&cfg)==-EINVAL);
  2389	  2370	  1860	 CHECK(lookup_calls==queries);CHECK(nv_rs_pci_read_config32(lease,0,0,0,0,0,NULL)==-EINVAL);
  2390	  2371	  1861	 CHECK(!mmio_reads&&!mmio_writes&&target.enables==0&&target.region==0&&target.mappings==0);
  2391	  2372	  1862	 /* Looking up our own owned device balances its extra temporary reference too. */
  2392	  2373	  1863	 lookup_device=&p;CHECK(!nv_rs_pci_function_present(lease,0,0,0,0,&present)&&present);CHECK(p.references==2);
  2393	  2374	  1864	 lookup_device=NULL;
  2394	  2375	  1865	 u32 v=0xabcdef;CHECK(nv_rs_pci_read32(lease,1,&v)==-EINVAL&&v==0xabcdef);CHECK(nv_rs_pci_read32(lease,sizeof mmio,&v)==-ERANGE);
  2395	  2376	  1866	 CHECK(!nv_rs_pci_write32(lease,4,0x12345678));CHECK(!nv_rs_pci_read32(lease,4,&v)&&v==0x12345678);CHECK(!nv_rs_pci_flush32(lease,4,&v));
  2396	  2377	  1867	 CHECK(!nv_rs_pci_dma_acquire(lease,48));CHECK(!nv_rs_pci_dma_acquire(lease,48));CHECK(nv_rs_pci_negotiate_dma(lease,32)==-EBUSY);CHECK(nv_rs_pci_dma_acquire(lease,32)==-EBUSY);CHECK(p.dev.mask==((1ULL<<48)-1));
  2397	  2378	  1868	 nv_rs_pci_dma_release(lease);CHECK(nv_rs_pci_negotiate_dma(lease,32)==-EBUSY);nv_rs_pci_dma_release(lease);CHECK(!nv_rs_pci_negotiate_dma(lease,32));
  2398	  2379	  1869	 CHECK(nv_rs_pci_negotiate_dma(lease,0)==-EINVAL);CHECK(nv_rs_pci_negotiate_dma(lease,65)==-EINVAL);
  2399	  2380	  1870	 CHECK(!nv_rs_pci_bus_master(lease,true)&&p.master);CHECK(!nv_rs_pci_bus_master(lease,false)&&!p.master);
  2400	  2381	  1871	 /* Drain wait: Transactions Pending (0x68 bit 21) clear -> 0; stuck -> -EBUSY by the
  2401	  2382	  1872	  * deadline; a read that returns clear only after the deadline -> -EBUSY. */
  2402	  2383	  1873	 lookup_device=&p;
  2403	  2384	  1874	 config_space[0x68/4]=0;CHECK(!nv_rs_pci_wait_no_pending(lease,100));
  2404	  2385	  1875	 config_space[0x68/4]=1u<<21;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
  2405	  2386	  1876	 config_space[0x68/4]=0;nv_rs_mock_config_read_ns=200000;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
  2406	  2387	  1877	 nv_rs_mock_config_read_ns=0;config_read_error=1;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EIO);config_read_error=0;lookup_device=NULL;p.bme_stuck=true;CHECK(!nv_rs_pci_bus_master(lease,true));CHECK(nv_rs_pci_bus_master(lease,false)==-EIO&&p.master);p.bme_stuck=false;CHECK(!nv_rs_pci_bus_master(lease,true)&&p.master);CHECK(nv_rs_pci_get(lease));nv_rs_pci_mark_removed(lease);CHECK(nv_rs_pci_is_removed(lease));CHECK(nv_rs_pci_read32(lease,0,&v)==-ENODEV);CHECK(nv_rs_pci_write32(lease,0,0)==-ENODEV);CHECK(nv_rs_pci_dma_acquire(lease,32)==-ENODEV);CHECK(nv_rs_pci_bus_master(lease,true)==-ENODEV);
  2407	  2388	  1878	 queries=lookup_calls;present=true;CHECK(nv_rs_pci_function_present(lease,0,0,0,0,&present)==-ENODEV&&!present&&lookup_calls==queries);
  2408	  2389	  1879	 mapped=11;physical=22;extent=33;CHECK(nv_rs_pci_bar0_info(lease,&mapped,&physical,&extent)==-ENODEV);
  2409	  2390	  1880	 CHECK(mapped==11&&physical==22&&extent==33);
  2410	  2391	  1881	 nv_rs_pci_put(lease);CHECK(p.references==2&&p.region==1);nv_rs_pci_put(lease);clean(&p);CHECK(!p.master);CHECK(warnings==0);
  2411	  2392	  1882	 printf("{\"production_pci_mock_checks\":%u,\"physical_device_access\":false}\n",checks);return 0;
  2412	  2393	  1883	}
  2413	  2394	  1884	
  2414	  2395	  1885	exec
  2415	  2396	  1886	/bin/bash -lc "find target -iname '*pci*fixture*' -o -iname '*pci*adapter*' | head -50" in /mnt/6tb/nvdriver
  2416	  2397	  1887	 succeeded in 0ms:
  2417	  2398	  1888	target/vm-module/pci_adapter.c
  2418	  2399	  1889	target/vm-module/.pci_adapter.o.cmd
  2419	  2400	  1890	target/vm-module/pci_adapter.o
  2420	  2401	  1891	target/vm-module/pci_adapter.h
  2421	  2402	  1892	
  2422	  2403	  1893	exec
  2423	  2404	  1894	/bin/bash -lc "nl -ba src/nvidia/kernel/pci_mock.h | sed -n '23,35p;70,79p'; ls /usr/src" in /mnt/6tb/nvdriver
  2424	  2405	  1895	 succeeded in 0ms:
  2425	  2406	  1896	    23	#define container_of(ptr,type,field) ((type*)((char*)(ptr)-offsetof(type,field)))
  2426	  2407	  1897	    24	struct mutex {int placeholder;};
  2427	  2408	  1898	    25	/* Time for the PCI drain wait (nv_rs_pci_wait_no_pending): a monotonic counter that the
  2428	  2409	  1899	    26	 * mock sleep advances, so deadlines expire deterministically in tests. */
  2429	  2410	  1900	    27	#ifndef NSEC_PER_USEC
  2430	  2411	  1901	    28	#define NSEC_PER_USEC 1000ULL
  2431	  2412	  1902	    29	#endif
  2432	  2413	  1903	    30	static unsigned long long nv_rs_mock_now_ns;
  2433	  2414	  1904	    31	/* Simulated duration of one config read (a slow read can cross a deadline). */
  2434	  2415	  1905	    32	static unsigned long long nv_rs_mock_config_read_ns;
  2435	  2416	  1906	    33	static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
  2436	  2417	  1907	    34	static void usleep_range(unsigned long lo,unsigned long hi){(void)hi;nv_rs_mock_now_ns+=lo*1000ULL;}
  2437	  2418	  1908	    35	static void mutex_init(struct mutex*m){(void)m;}
  2438	  2419	  1909	    70	 lookup_gets++;return pci_dev_get(lookup_device);
  2439	  2420	  1910	    71	}
  2440	  2421	  1911	    72	static int pci_read_config_dword(struct pci_dev*p,unsigned int offset,u32*value){
  2441	  2422	  1912	    73	 assert(p==lookup_device&&offset<=0xffc&&!(offset&3));config_reads++;nv_rs_mock_now_ns+=nv_rs_mock_config_read_ns;
  2442	  2423	  1913	    74	 *value=config_read_error?UINT32_MAX:config_space[offset/4];return config_read_error;
  2443	  2424	  1914	    75	}
  2444	  2425	  1915	    76	static unsigned long pci_resource_flags(struct pci_dev*p,int bar){(void)bar;return p->flags;}
  2445	  2426	  1916	    77	static resource_size_t pci_resource_start(struct pci_dev*p,int bar){(void)bar;return p->start;}
  2446	  2427	  1917	    78	static resource_size_t pci_resource_len(struct pci_dev*p,int bar){(void)bar;return p->length;}
  2447	  2428	  1918	    79	static int pci_enable_device_mem(struct pci_dev*p){if(fail_at==2)return -EIO;p->enables++;return 0;}
  2448	  2429	  1919	linux-headers-7.0.0-43
  2449	  2430	  1920	linux-headers-7.0.0-43-generic
  2450	  2431	  1921	linux-headers-7.0.0-44
  2451	  2432	  1922	linux-headers-7.0.0-44-generic
  2452	  2433	  1923	nvidia-595.99.02
  2453	  2434	  1924	python3.14
  2454	  2435	  1925	
  2455	  2436	  1926	exec
  2456	  2437	  1927	/bin/bash -lc "python3 -B - <<'PY'
  2457	  2438	  1928	import os,subprocess
  2458	  2439	  1929	a,b=[os.memfd_create('fixture') for _ in range(2)]
  2459	  2440	  1930	pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
  2460	  2441	  1931	subprocess.run(['cc','-pipe','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
  2461	  2442	  1932	subprocess.run(['cc','-x','none',pa,'-o',pb],pass_fds=(a,b),check=True)
  2462	  2443	  1933	subprocess.run([pb],pass_fds=(b,),check=True)
  2463	  2444	  1934	PY" in /mnt/6tb/nvdriver
  2464	  2445	  1935	 exited 1 in 0ms:
  2465	  2446	  1936	In file included from src/nvidia/kernel/pci-fixtures.c:2:
  2466	  2447	  1937	src/nvidia/kernel/../../../kernel-open/nvidia/pci_adapter.c:4:10: fatal error: pci_mock.h: No such file or directory
  2467	  2448	  1938	    4 | #include "pci_mock.h"
  2468	  2449	  1939	      |          ^~~~~~~~~~~~
  2469	  2450	  1940	compilation terminated.
  2470	  2451	  1941	Traceback (most recent call last):
  2471	  2452	  1942	  File "<stdin>", line 4, in <module>
  2472	  2453	  1943	  File "/usr/lib/python3.14/subprocess.py", line 578, in run
  2473	  2454	  1944	    raise CalledProcessError(retcode, process.args,
  2474	  2455	  1945	                             output=stdout, stderr=stderr)
  2475	  2456	  1946	subprocess.CalledProcessError: Command '['cc', '-pipe', '-c', 'src/nvidia/kernel/pci-fixtures.c', '-o', '/proc/self/fd/3']' returned non-zero exit status 1.
  2476	  2457	  1947	
  2477	  2458	  1948	exec
  2478	  2459	  1949	/bin/bash -lc "python3 -B - <<'PY'
  2479	  2460	  1950	import runpy, os, subprocess, sys, json
  2480	  2461	  1951	from pathlib import Path
  2481	  2462	  1952	t=runpy.run_path('tools/blackwell/test_vfio_score.py')
  2482	  2463	  1953	def verdict(log, rc='0'):
  2483	  2464	  1954	    fds=[os.memfd_create('input') for _ in range(2)]
  2484	  2465	  1955	    try:
  2485	  2466	  1956	        for fd,s in zip(fds,(log,rc)): os.write(fd,s.encode())
  2486	  2467	  1957	        r=subprocess.run([sys.executable,'-B',str(t['PLAN']),'--score',*(f'/proc/self/fd/{fd}' for fd in fds)],pass_fds=fds,capture_output=True,text=True)
  2487	  2468	  1958	        v=json.loads(r.stdout)['verdict']
  2488	  2469	  1959	        assert r.returncode==int(v=='FAIL')
  2489	  2470	  1960	        return v
  2490	  2471	  1961	    finally:
  2491	  2472	  1962	        for fd in fds: os.close(fd)
  2492	  2473	  1963	t['main'].__globals__['verdict']=verdict
  2493	  2474	  1964	assert t['main']()==0
  2494	  2475	  1965	base=t['PASS_LOG'].read_text()
  2495	  2476	  1966	stale=t['stale_stages'](base)
  2496	  2477	  1967	s2,s3=[x for x in stale.splitlines() if x.endswith(('bringup note 47530001 00000002','bringup note 47530001 00000003'))][:2]
  2497	  2478	  1968	print('stale legacy, second replay after CONFIG_END:',verdict(stale.replace('GB202_R595_ATTEMPT_PASS',s2+'\\n'+s3+'\\nGB202_R595_ATTEMPT_PASS')))
  2498	  2479	  1969	print('ASCII hex domain, Unicode function, function 8:',*[verdict(base.replace('0000:00:03.0',b)) for b in ('000a:00:03.7','0000:00:03.０','0000:00:03.8')])
  2499	  2480	  1970	# Only stage 2 predates the sample; stage 3 is observed later. Stale stage 2
  2500	  2481	  1971	# is visible before START. After the config dump there is only a replay of it.
  2501	  2482	  1972	digest=Path('target/vm-gb202/module.sha256').read_text().strip()
  2502	  2483	  1973	modern=base.replace(s2+'\\n','',1).replace(s3+'\\n','',1)
  2503	  2484	  1974	start='GB202_R595_ATTEMPT_START level=1'
  2504	  2485	  1975	modern=modern.replace(start,s2+'\\n'+start+'\\nGB202_R595_MODULE_SHA256='+digest+'\\nGB202_R595_START_UPTIME=3.66')
  2505	  2486	  1976	print('modern, pre-START stage 2 at 3.660162, only replay in window; sample at 3.669:',verdict(modern))
  2506	  2487	  1977	print('modern same log, uptime 3.67:',verdict(modern.replace('START_UPTIME=3.66','START_UPTIME=3.67')))
  2507	  2488	  1978	PY" in /mnt/6tb/nvdriver
  2508	  2489	  1979	 succeeded in 402ms:
  2509	  2490	  1980	ok  attempt 4 as captured: PASS (want PASS)
  2510	  2491	  1981	ok  attempt 4, QEMU rc 124: FAIL (want FAIL)
  2511	  2492	  1982	ok  FAIL appended to the splitting printk: FAIL (want FAIL)
  2512	  2493	  1983	ok  FAIL behind a stray prefix: FAIL (want FAIL)
  2513	  2494	  1984	ok  second open result split after GB202_: FAIL (want FAIL)
  2514	  2495	  1985	ok  open and PASS before START: FAIL (want FAIL)
  2515	  2496	  1986	ok  stage notes quoted by another driver: FAIL (want FAIL)
  2516	  2497	  1987	ok  contradictory module digests: FAIL (want FAIL)
  2517	  2498	  1988	ok  FAIL split after G: FAIL (want FAIL)
  2518	  2499	  1989	ok  FAIL split after GB20: FAIL (want FAIL)
  2519	  2500	  1990	ok  NO_NODE present: FAIL (want FAIL)
  2520	  2501	  1991	ok  INSMOD_FAIL present: FAIL (want FAIL)
  2521	  2502	  1992	ok  stage records moved before START (replay only after): FAIL (want FAIL)
  2522	  2503	  1993	ok  full-width domain digits in the BDF: FAIL (want FAIL)
  2523	  2504	  1994	stale legacy, second replay after CONFIG_END: PASS
  2524	  2505	  1995	ASCII hex domain, Unicode function, function 8: PASS FAIL FAIL
  2525	  2506	  1996	modern, pre-START stage 2 at 3.660162, only replay in window; sample at 3.669: PASS
  2526	  2507	  1997	modern same log, uptime 3.67: FAIL
  2527	  2508	  1998	
  2528	  2509	  1999	exec
  2529	  2510	  2000	/bin/bash -lc "python3 -B - <<'PY'
  2530	  2511	  2001	import os,subprocess
  2531	  2512	  2002	a,b=[os.memfd_create('fixture') for _ in range(2)]
  2532	  2513	  2003	pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
  2533	  2514	  2004	subprocess.run(['cc','-pipe','-Isrc/nvidia/kernel','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
  2534	  2515	  2005	subprocess.run(['cc',pa,'-o',pb],pass_fds=(a,b),check=True)
  2535	  2516	  2006	subprocess.run([pb],pass_fds=(b,),check=True)
  2536	  2517	  2007	PY" in /mnt/6tb/nvdriver
  2537	  2518	  2008	 exited 1 in 53ms:
  2538	  2519	  2009	Cannot create temporary file in ./: Read-only file system
  2539	  2520	  2010	Traceback (most recent call last):
  2540	  2521	  2011	  File "<stdin>", line 5, in <module>
  2541	  2522	  2012	  File "/usr/lib/python3.14/subprocess.py", line 578, in run
  2542	  2523	  2013	    raise CalledProcessError(retcode, process.args,
  2543	  2524	  2014	                             output=stdout, stderr=stderr)
  2544	  2525	  2015	subprocess.CalledProcessError: Command '['cc', '/proc/self/fd/3', '-o', '/proc/self/fd/4']' died with <Signals.SIGABRT: 6>.
  2545	  2526	  2016	
  2546	  2527	  2017	exec
  2547	  2528	  2018	/bin/bash -lc "python3 -B - <<'PY'
  2548	  2529	  2019	import os,subprocess
  2549	  2530	  2020	a,b=[os.memfd_create('fixture') for _ in range(2)]
  2550	  2531	  2021	pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
  2551	  2532	  2022	subprocess.run(['cc','-pipe','-Isrc/nvidia/kernel','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
  2552	  2533	  2023	def obj(x): return subprocess.check_output(['cc','-print-file-name='+x],text=True).strip()
  2553	  2534	  2024	subprocess.run(['ld','-o',pb,'-dynamic-linker','/lib64/ld-linux-x86-64.so.2',obj('crt1.o'),obj('crti.o'),pa,'-lc',obj('crtn.o')],pass_fds=(a,b),check=True)
  2554	  2535	  2025	subprocess.run([pb],pass_fds=(b,),check=True)
  2555	  2536	  2026	PY" in /mnt/6tb/nvdriver
  2556	  2537	  2027	 exited 1 in 6ms:
  2557	  2538	  2028	Traceback (most recent call last):
  2558	  2539	  2029	  File "<stdin>", line 7, in <module>
  2559	  2540	  2030	  File "/usr/lib/python3.14/subprocess.py", line 555, in run
  2560	  2541	  2031	    with Popen(*popenargs, **kwargs) as process:
  2561	  2542	  2032	         ~~~~~^^^^^^^^^^^^^^^^^^^^^^
  2562	  2543	  2033	  File "/usr/lib/python3.14/subprocess.py", line 1039, in __init__
  2563	  2544	  2034	    self._execute_child(args, executable, preexec_fn, close_fds,
  2564	  2545	  2035	    ~~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  2565	  2546	  2036	                        pass_fds, cwd, env,
  2566	  2547	  2037	                        ^^^^^^^^^^^^^^^^^^^
  2567	  2548	  2038	    ...<5 lines>...
  2568	  2549	  2039	                        gid, gids, uid, umask,
  2569	  2550	  2040	                        ^^^^^^^^^^^^^^^^^^^^^^
  2570	  2551	  2041	                        start_new_session, process_group)
  2571	  2552	  2042	                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  2572	  2553	  2043	  File "/usr/lib/python3.14/subprocess.py", line 1990, in _execute_child
  2573	  2554	  2044	    raise child_exception_type(errno_num, err_msg, err_filename)
  2574	  2555	  2045	PermissionError: [Errno 13] Permission denied: '/proc/self/fd/4'
  2575	  2556	  2046	
  2576	  2557	  2047	exec
  2577	  2558	  2048	/bin/bash -lc "python3 -B - <<'PY'
  2578	  2559	  2049	import os, subprocess, ctypes
  2579	  2560	  2050	a,b=[os.memfd_create('fixture') for _ in range(2)]
  2580	  2561	  2051	pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
  2581	  2562	  2052	subprocess.run(['cc','-pipe','-fPIC','-Isrc/nvidia/kernel','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
  2582	  2563	  2053	subprocess.run(['ld','-shared','-o',pb,pa,'-lc'],pass_fds=(a,b),check=True)
  2583	  2564	  2054	print('fixture rc',ctypes.CDLL(pb).main())
  2584	  2565	  2055	PY" in /mnt/6tb/nvdriver
  2585	  2566	  2056	 succeeded in 0ms:
  2586	  2567	  2057	fixture rc 0
  2587	  2568	  2058	{"production_pci_mock_checks":103,"physical_device_access":false}
  2588	  2569	  2059	
  2589	  2570	  2060	web search: 
  2590	  2571	  2061	web search: https://raw.githubusercontent.com/torvalds/linux/master/fs/proc/uptime.c
  2591	  2572	  2062	codex
  2592	  2573	  2063	| Severity | Finding | Evidence (file:line) | Fix |
  2593	  2574	  2064	|---|---|---|---|
  2594	  2575	  2065	| High | **Legacy false PASS.** I moved both live stage records before START and duplicated their replay after CONFIG_END. The scorer counted two copies of each stage even though neither appeared live during the attempt. | [vfio_gb202_plan.py:291](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:291), [test_vfio_score.py:32](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:32) | Require each stage once between START and OPEN_RC and again with the identical timestamp and BDF between CONFIG_END and PASS. Add the duplicate-replay fixture. |
  2595	  2576	  2066	| High | **Uptime false PASS.** A pre-START stage 2 at `3.660162`, replayed after `START_UPTIME=3.66`, scored PASS with a fresh stage 3. A sample taken at `3.669` prints `3.66`, so the comparison accepts evidence older than the sample. | [build_gb202_initramfs.sh:48](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:48), [vfio_gb202_plan.py:290](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:290), [Linux uptime formatter](https://raw.githubusercontent.com/torvalds/linux/master/fs/proc/uptime.c) | Emit a boundary record into the kernel log before `insmod` and require both stages to follow it in the replay. |
  2596	  2577	  2067	| Verified | All 14 scorer fixtures returned their expected verdicts. ASCII `000a:00:03.7` passed. A full-width domain, a full-width function digit, and function `8` each failed. | [vfio_gb202_plan.py:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [test_vfio_score.py:83](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:83) | None. |
  2597	  2578	  2068	| Verified | The PCI poll samples time after the config read. All 103 host fixture checks passed, including clear (`0`), stuck (`-EBUSY`), late clear (`-EBUSY`), and read error (`-EIO`). | [pci_adapter.c:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [pci-fixtures.c:76](/mnt/6tb/nvdriver/src/nvidia/kernel/pci-fixtures.c:76), [pci_mock.h:73](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:73) | None. |
  2598	  2579	  2069	| Verified | The report identifies TC0, HDA quiescence, and disabled physical ATS/PRI as assumptions. It also states that attempt 4 predates the drain. | [attempt-4-analysis.md:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [attempt-4-analysis.md:104](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:104) | None. |
  2599	  2580	  2070	
  2600	  2581	  2071	OPEN
  2601	  2582	  2072	tokens used
  2602	  2583	  2073	31,228
  2603	  2584	  2074	| Severity | Finding | Evidence (file:line) | Fix |
  2604	  2585	  2075	|---|---|---|---|
  2605	  2586	  2076	| High | **Legacy false PASS.** I moved both live stage records before START and duplicated their replay after CONFIG_END. The scorer counted two copies of each stage even though neither appeared live during the attempt. | [vfio_gb202_plan.py:291](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:291), [test_vfio_score.py:32](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:32) | Require each stage once between START and OPEN_RC and again with the identical timestamp and BDF between CONFIG_END and PASS. Add the duplicate-replay fixture. |
  2606	  2587	  2077	| High | **Uptime false PASS.** A pre-START stage 2 at `3.660162`, replayed after `START_UPTIME=3.66`, scored PASS with a fresh stage 3. A sample taken at `3.669` prints `3.66`, so the comparison accepts evidence older than the sample. | [build_gb202_initramfs.sh:48](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:48), [vfio_gb202_plan.py:290](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:290), [Linux uptime formatter](https://raw.githubusercontent.com/torvalds/linux/master/fs/proc/uptime.c) | Emit a boundary record into the kernel log before `insmod` and require both stages to follow it in the replay. |
  2607	  2588	  2078	| Verified | All 14 scorer fixtures returned their expected verdicts. ASCII `000a:00:03.7` passed. A full-width domain, a full-width function digit, and function `8` each failed. | [vfio_gb202_plan.py:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [test_vfio_score.py:83](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:83) | None. |
  2608	  2589	  2079	| Verified | The PCI poll samples time after the config read. All 103 host fixture checks passed, including clear (`0`), stuck (`-EBUSY`), late clear (`-EBUSY`), and read error (`-EIO`). | [pci_adapter.c:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [pci-fixtures.c:76](/mnt/6tb/nvdriver/src/nvidia/kernel/pci-fixtures.c:76), [pci_mock.h:73](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:73) | None. |
  2609	  2590	  2080	| Verified | The report identifies TC0, HDA quiescence, and disabled physical ATS/PRI as assumptions. It also states that attempt 4 predates the drain. | [attempt-4-analysis.md:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [attempt-4-analysis.md:104](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:104) | None. |
  2610	  2591	  2081	
  2611	  2592	  2082	OPEN
  2612	  2593	
  2613	  2594	exec
  2614	  2595	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
  2615	  2596	 succeeded in 0ms:
  2616	  2597	     1	#!/usr/bin/env python3
  2617	  2598	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
  2618	  2599	     3	
  2619	  2600	     4	    python3 tools/blackwell/test_vfio_score.py
  2620	  2601	     5	
  2621	  2602	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
  2622	  2603	     7	"""
  2623	  2604	     8	from __future__ import annotations
  2624	  2605	     9	
  2625	  2606	    10	import json
  2626	  2607	    11	import subprocess
  2627	  2608	    12	import sys
  2628	  2609	    13	import tempfile
  2629	  2610	    14	from pathlib import Path
  2630	  2611	    15	
  2631	  2612	    16	ROOT = Path(__file__).resolve().parents[2]
  2632	  2613	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
  2633	  2614	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
  2634	  2615	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  2635	  2616	    20	
  2636	  2617	    21	
  2637	  2618	    22	def verdict(text: str, rc: str = "0") -> str:
  2638	  2619	    23	    with tempfile.TemporaryDirectory() as d:
  2639	  2620	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
  2640	  2621	    25	        log.write_text(text)
  2641	  2622	    26	        rcf.write_text(rc + "\n")
  2642	  2623	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
  2643	  2624	    28	                             capture_output=True, text=True).stdout
  2644	  2625	    29	        return json.loads(out)["verdict"]
  2645	  2626	    30	
  2646	  2627	    31	
  2647	  2628	    32	def stale_stages(base: str) -> str:
  2648	  2629	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
  2649	  2630	    34	    lines = base.split("\n")
  2650	  2631	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  2651	  2632	    36	    moved = []
  2652	  2633	    37	    for stage in ("00000002", "00000003"):
  2653	  2634	    38	        for k in range(start + 1, len(lines)):
  2654	  2635	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
  2655	  2636	    40	                moved.append(lines.pop(k))
  2656	  2637	    41	                break
  2657	  2638	    42	    return "\n".join(lines[:start] + moved + lines[start:])
  2658	  2639	    43	
  2659	  2640	    44	
  2660	  2641	    45	def dup_replay(base: str) -> str:
  2661	  2642	    46	    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
  2662	  2643	    47	    moved = stale_stages(base)
  2663	  2644	    48	    lines = moved.split("\n")
  2664	  2645	    49	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  2665	  2646	    50	    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
  2666	  2647	    51	    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])
  2667	  2648	    52	
  2668	  2649	    53	
  2669	  2650	    54	def boundary_case(base: str, stage2_before: bool) -> str:
  2670	  2651	    55	    """A newer-archive log: the boundary record in the replay, stages around it."""
  2671	  2652	    56	    lines = base.split("\n")
  2672	  2653	    57	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  2673	  2654	    58	    bnd = "[    0.440000] nvrs-attempt-boundary"
  2674	  2655	    59	    if stage2_before:
  2675	  2656	    60	        # Stage 2 replayed before the boundary (and with an older timestamp).
  2676	  2657	    61	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
  2677	  2658	    62	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
  2678	  2659	    63	        lines.insert(ce + 2, bnd)
  2679	  2660	    64	    else:
  2680	  2661	    65	        lines.insert(ce + 1, bnd)
  2681	  2662	    66	    return "\n".join(lines)
  2682	  2663	    67	
  2683	  2664	    68	
  2684	  2665	    69	def main() -> int:
  2685	  2666	    70	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
  2686	  2667	    71	    assert base.count(SPLIT) == 1
  2687	  2668	    72	    cases = {
  2688	  2669	    73	        "attempt 4 as captured": (base, "PASS"),
  2689	  2670	    74	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
  2690	  2671	    75	        "FAIL appended to the splitting printk": (
  2691	  2672	    76	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  2692	  2673	    77	        "FAIL behind a stray prefix": (
  2693	  2674	    78	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  2694	  2675	    79	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
  2695	  2676	    80	            "FAIL"),
  2696	  2677	    81	        "second open result split after GB202_": (
  2697	  2678	    82	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  2698	  2679	    83	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  2699	  2680	    84	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  2700	  2681	    85	        "open and PASS before START": (
  2701	  2682	    86	            base.replace("GB202_R595_ATTEMPT_START level=1",
  2702	  2683	    87	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
  2703	  2684	    88	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
  2704	  2685	    89	        "stage notes quoted by another driver": (
  2705	  2686	    90	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
  2706	  2687	    91	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
  2707	  2688	    92	            "FAIL"),
  2708	  2689	    93	        "contradictory module digests": (
  2709	  2690	    94	            base.replace("GB202_R595_ATTEMPT_START level=1",
  2710	  2691	    95	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
  2711	  2692	    96	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
  2712	  2693	    97	        "FAIL split after G": (
  2713	  2694	    98	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
  2714	  2695	    99	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  2715	  2696	   100	        "FAIL split after GB20": (
  2716	  2697	   101	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
  2717	  2698	   102	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
  2718	  2699	   103	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  2719	  2700	   104	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  2720	  2701	   105	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  2721	  2702	   106	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  2722	  2703	   107	        "stage records moved before START (replay only after)": (
  2723	  2704	   108	            stale_stages(base), "FAIL"),
  2724	  2705	   109	        "full-width domain digits in the BDF": (
  2725	  2706	   110	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
  2726	  2707	   111	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
  2727	  2708	   112	        "live stages before START, replay duplicated after CONFIG_END": (
  2728	  2709	   113	            dup_replay(base), "FAIL"),
  2729	  2710	   114	        "boundary-mode: stage 2 before the kernel-log boundary": (
  2730	  2711	   115	            boundary_case(base, stage2_before=True), "FAIL"),
  2731	  2712	   116	        "boundary-mode: both stages after the kernel-log boundary": (
  2732	  2713	   117	            boundary_case(base, stage2_before=False), "PASS"),
  2733	  2714	   118	    }
  2734	  2715	   119	    bad = 0
  2735	  2716	   120	    for name, case in cases.items():
  2736	  2717	   121	        text, want = case[0], case[1]
  2737	  2718	   122	        got = verdict(text, case[2] if len(case) > 2 else "0")
  2738	  2719	   123	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
  2739	  2720	   124	        bad += got != want
  2740	  2721	   125	    return 1 if bad else 0
  2741	  2722	   126	
  2742	  2723	   127	
  2743	  2724	   128	if __name__ == "__main__":
  2744	  2725	   129	    sys.exit(main())
  2745	  2726	
  2746	  2727	exec
  2747	  2728	/bin/bash -lc "grep -nE 'GB202|47530001' reports/blackwell-gb202-r595-attempt-4-serial.log | tail -40" in /mnt/6tb/nvdriver
  2748	  2729	exec
  2749	  2730	/bin/bash -lc "nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '32,140p'" in /mnt/6tb/nvdriver
  2750	  2731	 succeeded in 0ms:
  2751	  2732	439:GB202_R595_ATTEMPT_START level=1
  2752	  2733	446:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  2753	  2734	452:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  2754	  2735	459:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  2755	  2736	460:GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  2756	  2737	462:GB202_R595_CONFIG_BEGIN
  2757	  2738	476:GB202_R595_CONFIG_END
  2758	  2739	478:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  2759	  2740	484:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  2760	  2741	491:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  2761	  2742	493:GB202_R595_ATTEMPT_PASS
  2762	  2743	
  2763	  2744	exec
  2764	  2745	/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '202,380p'" in /mnt/6tb/nvdriver
  2765	  2746	 succeeded in 0ms:
  2766	  2747	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  2767	  2748	    33	cp "$KO" "$FS/nvidia_rs.ko"
  2768	  2749	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  2769	  2750	    35	cat > "$FS/init" <<INIT
  2770	  2751	    36	#!/bin/busybox sh
  2771	  2752	    37	/bin/busybox --install -s /bin
  2772	  2753	    38	mount -t proc proc /proc
  2773	  2754	    39	mount -t sysfs sysfs /sys
  2774	  2755	    40	mount -t devtmpfs devtmpfs /dev
  2775	  2756	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  2776	  2757	    42	# The bring-up notes still reach the log through the dmesg replay below.
  2777	  2758	    43	dmesg -n 1
  2778	  2759	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  2779	  2760	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  2780	  2761	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  2781	  2762	    47	# Freshness boundary for the scorer, written into the kernel log itself so it is ordered
  2782	  2763	    48	# with the bring-up notes: only records after it belong to this attempt.
  2783	  2764	    49	echo nvrs-attempt-boundary > /dev/kmsg
  2784	  2765	    50	verdict=FAIL
  2785	  2766	    51	bdf=""
  2786	  2767	    52	for d in /sys/bus/pci/devices/*; do
  2787	  2768	    53	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  2788	  2769	    54	done
  2789	  2770	    55	if [ -z "\$bdf" ]; then
  2790	  2771	    56	    echo GB202_R595_NO_GPU
  2791	  2772	    57	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  2792	  2773	    58	    node=/dev/nvidia-rs-\$bdf
  2793	  2774	    59	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  2794	  2775	    60	    if [ -c \$node ]; then
  2795	  2776	    61	        # The single first-open; its result is reported, never retried.
  2796	  2777	    62	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  2797	  2778	    63	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  2798	  2779	    64	        echo GB202_R595_CONFIG_BEGIN
  2799	  2780	    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  2800	  2781	    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  2801	  2782	    67	        echo GB202_R595_CONFIG_END
  2802	  2783	    68	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  2803	  2784	    69	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  2804	  2785	    70	        # Literal match (-F): the BDF's dots are not wildcards.
  2805	  2786	    71	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  2806	  2787	    72	            verdict=PASS
  2807	  2788	    73	        fi
  2808	  2789	    74	    else
  2809	  2790	    75	        echo GB202_R595_NO_NODE
  2810	  2791	    76	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  2811	  2792	    77	    fi
  2812	  2793	    78	else
  2813	  2794	    79	    echo GB202_R595_INSMOD_FAIL
  2814	  2795	    80	fi
  2815	  2796	    81	echo GB202_R595_ATTEMPT_\$verdict
  2816	  2797	    82	sync
  2817	  2798	    83	poweroff -f
  2818	  2799	    84	INIT
  2819	  2800	    85	chmod +x "$FS/init"
  2820	  2801	    86	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  2821	  2802	    87	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  2822	  2803	    88	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  2823	  2804	    89	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  2824	  2805	    90	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  2825	  2806	    91	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  2826	  2807	    92	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  2827	  2808	    93	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  2828	  2809	    94	echo "${GATE:-0}" > "$OUT/gate"
  2829	  2810	    95	echo "$LEVEL" > "$OUT/level"
  2830	  2811	    96	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
  2831	  2812	    97	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
  2832	  2813	    98	# tracked copy in reports/ is restored afterwards (the gate owns that file).
  2833	  2814	    99	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
  2834	  2815	   100	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
  2835	  2816	   101	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
  2836	  2817	   102	    # there (committed or locally edited) and put it back afterwards.
  2837	  2818	   103	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
  2838	  2819	   104	    SAVED="$OUT/report.saved"
  2839	  2820	   105	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
  2840	  2821	   106	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
  2841	  2822	   107	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
  2842	  2823	   108	        cp "$REPORT" "$OUT/audit-report.json"
  2843	  2824	   109	    fi
  2844	  2825	   110	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
  2845	  2826	   111	fi
  2846	  2827	   112	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
  2847	  2828	   113	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"
  2848	  2829	
  2849	  2830	 succeeded in 0ms:
  2850	  2831	   202	
  2851	  2832	   203	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
  2852	  2833	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
  2853	  2834	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
  2854	  2835	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
  2855	  2836	   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
  2856	  2837	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
  2857	  2838	   209	
  2858	  2839	   210	
  2859	  2840	   211	def score(log: Path, rc_file: Path) -> int:
  2860	  2841	   212	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
  2861	  2842	   213	
  2862	  2843	   214	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
  2863	  2844	   215	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
  2864	  2845	   216	    record on the shared console; START, open result and PASS appear once each, in that
  2865	  2846	   217	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
  2866	  2847	   218	    records on one BDF between START and PASS."""
  2867	  2848	   219	    raw = log.read_text(errors="replace") if log.is_file() else ""
  2868	  2849	   220	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
  2869	  2850	   221	    problems = []
  2870	  2851	   222	    out: list[str] = []
  2871	  2852	   223	    i = 0
  2872	  2853	   224	    while i < len(lines):
  2873	  2854	   225	        l = lines[i]
  2874	  2855	   226	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
  2875	  2856	   227	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
  2876	  2857	   228	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
  2877	  2858	   229	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
  2878	  2859	   230	            out.append(m.group(2))
  2879	  2860	   231	            out.append(m.group(1) + lines[i + 1])
  2880	  2861	   232	            i += 2
  2881	  2862	   233	            continue
  2882	  2863	   234	        out.append(l)
  2883	  2864	   235	        i += 1
  2884	  2865	   236	    for n, l in enumerate(out):
  2885	  2866	   237	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
  2886	  2867	   238	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
  2887	  2868	   239	                and not MARKER_RE.fullmatch(l):
  2888	  2869	   240	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
  2889	  2870	   241	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
  2890	  2871	   242	
  2891	  2872	   243	    def where(prefix: str) -> list[int]:
  2892	  2873	   244	        return [n for n, l in marks if l.startswith(prefix)]
  2893	  2874	   245	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
  2894	  2875	   246	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
  2895	  2876	   247	    # Branches of /init that end the attempt without a pass.
  2896	  2877	   248	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
  2897	  2878	   249	        if where(term):
  2898	  2879	   250	            problems.append(f"guest reported {term}")
  2899	  2880	   251	    digests = where("GB202_R595_MODULE_SHA256=")
  2900	  2881	   252	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
  2901	  2882	   253	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
  2902	  2883	   254	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
  2903	  2884	   255	    elif not starts[0] < opens[0] < passes[0]:
  2904	  2885	   256	        problems.append("START, open result and PASS are not in that order")
  2905	  2886	   257	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
  2906	  2887	   258	        problems.append(f"open result {out[opens[0]]!r}")
  2907	  2888	   259	    digest_checked = False
  2908	  2889	   260	    if digests:
  2909	  2890	   261	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
  2910	  2891	   262	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
  2911	  2892	   263	            problems.append("module digest marker missing order or repeated")
  2912	  2893	   264	        elif out[digests[0]].split("=", 1)[1] != want_ko:
  2913	  2894	   265	            problems.append("guest loaded a module other than the archived one")
  2914	  2895	   266	        else:
  2915	  2896	   267	            digest_checked = True
  2916	  2897	   268	    if len(starts) == 1 and len(passes) == 1 and starts[0] < passes[0]:
  2917	  2898	   269	        notes = [NOTE_RE.fullmatch(l) for l in out[starts[0]:passes[0]]]
  2918	  2899	   270	        notes = [m for m in notes if m]
  2919	  2900	   271	
  2920	  2901	   272	        def ts(m):
  2921	  2902	   273	            return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
  2922	  2903	   274	
  2923	  2904	   275	        def bdf_ok(b):
  2924	  2905	   276	            d, bus, devfn = b.split(":")
  2925	  2906	   277	            dev, fn = devfn.split(".")
  2926	  2907	   278	            return int(dev, 16) < 32 and int(fn) < 8
  2927	  2908	   279	        # Freshness. Newer archives write "nvrs-attempt-boundary" into the kernel log before
  2928	  2909	   280	        # insmod and replay it with the notes: stage records count only after that record
  2929	  2910	   281	        # (in the replay) with a later timestamp. Legacy logs (attempt 4) must show each stage
  2930	  2911	   282	        # record live between START and the open result, and the identical record again in
  2931	  2912	   283	        # the replay between CONFIG_END and PASS.
  2932	  2913	   284	        seg = out[starts[0]:passes[0]]
  2933	  2914	   285	        bnd = [k for k, l in enumerate(seg)
  2934	  2915	   286	               if re.fullmatch(r"\[\s*[0-9]+\.[0-9]+\] nvrs-attempt-boundary", l, re.ASCII)]
  2935	  2916	   287	        if len(bnd) > 1:
  2936	  2917	   288	            problems.append("more than one attempt boundary record")
  2937	  2918	   289	        located = [(k, NOTE_RE.fullmatch(l)) for k, l in enumerate(seg)]
  2938	  2919	   290	        located = [(k, m) for k, m in located if m]
  2939	  2920	   291	        if len(bnd) == 1:
  2940	  2921	   292	            t0 = float(re.match(r"\[\s*([0-9.]+)\]", seg[bnd[0]]).group(1))
  2941	  2922	   293	            notes = [m for k, m in located if k > bnd[0] and ts(m) > t0]
  2942	  2923	   294	        else:
  2943	  2924	   295	            o_k = opens[0] - starts[0] if opens and starts[0] < opens[0] < passes[0] else -1
  2944	  2925	   296	            ce = [n - starts[0] for n in where("GB202_R595_CONFIG_END") if starts[0] < n < passes[0]]
  2945	  2926	   297	            live = {m.group(0) for k, m in located if 0 < k < o_k}
  2946	  2927	   298	            replay = {m.group(0) for k, m in located if ce and k > ce[-1]}
  2947	  2928	   299	            notes = [m for k, m in located if k > (ce[-1] if ce else len(seg)) and
  2948	  2929	   300	                     m.group(0) in live and m.group(0) in replay]
  2949	  2930	   301	        s3 = [m for m in notes if (m.group(2), m.group(3)) == ("47530001", "00000003")]
  2950	  2931	   302	        ok3 = any(bdf_ok(m3.group(1)) and any(
  2951	  2932	   303	            m2.group(1) == m3.group(1) and (m2.group(2), m2.group(3)) == ("47530001", "00000002")
  2952	  2933	   304	            and ts(m2) < ts(m3) for m2 in notes) for m3 in s3)
  2953	  2934	   305	        if not ok3:
  2954	  2935	   306	            problems.append("no stage-2 then (later timestamp) stage-3 nvidia_rs note on one valid "
  2955	  2936	   307	                            "BDF between START and PASS")
  2956	  2937	   308	    rc = rd(rc_file)
  2957	  2938	   309	    if rc != "0":
  2958	  2939	   310	        problems.append(f"QEMU rc {rc}")
  2959	  2940	   311	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
  2960	  2941	   312	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
  2961	  2942	   313	                      "module_digest_checked": digest_checked, "problems": problems,
  2962	  2943	   314	                      "notes": notes_all}, indent=2))
  2963	  2944	   315	    return 1 if problems else 0
  2964	  2945	   316	
  2965	  2946	   317	
  2966	  2947	   318	def main() -> int:
  2967	  2948	   319	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
  2968	  2949	   320	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
  2969	  2950	   321	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
  2970	  2951	   322	    ap.add_argument("--gpu", default=GPU)
  2971	  2952	   323	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
  2972	  2953	   324	    ap.add_argument("--json", action="store_true")
  2973	  2954	   325	    a = ap.parse_args()
  2974	  2955	   326	    if not 1 <= a.level <= 8:
  2975	  2956	   327	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
  2976	  2957	   328	    pf = preflight(a.gpu)
  2977	  2958	   329	    # The archived /init decides the level the guest will use.
  2978	  2959	   330	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
  2979	  2960	   331	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
  2980	  2961	   332	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
  2981	  2962	   333	    if a.json:
  2982	  2963	   334	        print(json.dumps(out, indent=2))
  2983	  2964	   335	    else:
  2984	  2965	   336	        print(json.dumps(pf, indent=2))
  2985	  2966	   337	        print("\n".join(out["plan"]))
  2986	  2967	   338	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
  2987	  2968	   339	    return 0 if out["ready"] else 1
  2988	  2969	   340	
  2989	  2970	   341	
  2990	  2971	   342	if __name__ == "__main__":
  2991	  2972	   343	    raise SystemExit(main())
  2992	  2973	
  2993	  2974	exec
  2994	  2975	/bin/bash -lc "python3 -B - <<'PY'
  2995	  2976	import os, runpy, subprocess, sys, json
  2996	  2977	from pathlib import Path
  2997	  2978	t = runpy.run_path('tools/blackwell/test_vfio_score.py')
  2998	  2979	def verdict(log, rc='0'):
  2999	  2980	    fds = [os.memfd_create('score') for _ in range(2)]
  3000	  2981	    try:
  3001	  2982	        for fd, data in zip(fds, (log, rc)):
  3002	  2983	            os.write(fd, data.encode())
  3003	  2984	        p = subprocess.run([sys.executable, '-B', str(t['PLAN']), '--score', *(f'/proc/self/fd/{fd}' for fd in fds)], pass_fds=fds, capture_output=True, text=True, check=False)
  3004	  2985	        v = json.loads(p.stdout)['verdict']
  3005	  2986	        assert p.returncode == int(v == 'FAIL')
  3006	  2987	        return v
  3007	  2988	    finally:
  3008	  2989	        for fd in fds:
  3009	  2990	            os.close(fd)
  3010	  2991	t['main'].__globals__['verdict'] = verdict
  3011	  2992	assert t['main']() == 0
  3012	  2993	base = t['PASS_LOG'].read_text().splitlines()
  3013	  2994	start = next(i for i,l in enumerate(base) if l.startswith('GB202_R595_ATTEMPT_START'))
  3014	  2995	def stage(l):
  3015	  2996	    return l.endswith(('bringup note 47530001 00000002','bringup note 47530001 00000003'))
  3016	  2997	ce = base.index('GB202_R595_CONFIG_END')
  3017	  2998	cb = base.index('GB202_R595_CONFIG_BEGIN')
  3018	  2999	boundary = '[    0.440000] nvrs-attempt-boundary'
  3019	  3000	def emit(name, lines):
  3020	  3001	    print(name, verdict('\\n'.join(lines)))
  3021	  3002	no_replay = [l for i,l in enumerate(base) if i <= ce or not stage(l)]
  3022	  3003	digest = Path('target/vm-gb202/module.sha256').read_text().strip()
  3023	  3004	emit('boundary live only, no replay stages or replay boundary', no_replay[:start+1]+['GB202_R595_MODULE_SHA256='+digest,boundary]+no_replay[start+1:])
  3024	  3005	early_config = no_replay[:start+1] + no_replay[cb:ce+1] + no_replay[start+1:cb] + no_replay[ce+1:]
  3025	  3006	emit('legacy early config block, one copy of each stage total', early_config)
  3026	  3007	modern = t['boundary_case']('\\n'.join(base),False).splitlines()
  3027	  3008	emit('extra complete boundary before START', [boundary]+modern)
  3028	  3009	emit('second boundary inside attempt',modern[:ce+1]+[boundary]+modern[ce+1:])
  3029	  3010	def swap_replay(lines):
  3030	  3011	    out = lines.copy()
  3031	  3012	    a,b = [i for i,l in enumerate(out) if i>ce and stage(l)]
  3032	  3013	    out[a],out[b]=out[b],out[a]
  3033	  3014	    return out
  3034	  3015	emit('boundary reversed replay records', swap_replay(modern))
  3035	  3016	emit('legacy reversed replay records', swap_replay(base))
  3036	  3017	PY" in /mnt/6tb/nvdriver
  3037	  3018	 succeeded in 477ms:
  3038	  3019	ok  attempt 4 as captured: PASS (want PASS)
  3039	  3020	ok  attempt 4, QEMU rc 124: FAIL (want FAIL)
  3040	  3021	ok  FAIL appended to the splitting printk: FAIL (want FAIL)
  3041	  3022	ok  FAIL behind a stray prefix: FAIL (want FAIL)
  3042	  3023	ok  second open result split after GB202_: FAIL (want FAIL)
  3043	  3024	ok  open and PASS before START: FAIL (want FAIL)
  3044	  3025	ok  stage notes quoted by another driver: FAIL (want FAIL)
  3045	  3026	ok  contradictory module digests: FAIL (want FAIL)
  3046	  3027	ok  FAIL split after G: FAIL (want FAIL)
  3047	  3028	ok  FAIL split after GB20: FAIL (want FAIL)
  3048	  3029	ok  NO_NODE present: FAIL (want FAIL)
  3049	  3030	ok  INSMOD_FAIL present: FAIL (want FAIL)
  3050	  3031	ok  stage records moved before START (replay only after): FAIL (want FAIL)
  3051	  3032	ok  full-width domain digits in the BDF: FAIL (want FAIL)
  3052	  3033	ok  live stages before START, replay duplicated after CONFIG_END: FAIL (want FAIL)
  3053	  3034	ok  boundary-mode: stage 2 before the kernel-log boundary: FAIL (want FAIL)
  3054	  3035	ok  boundary-mode: both stages after the kernel-log boundary: PASS (want PASS)
  3055	  3036	boundary live only, no replay stages or replay boundary PASS
  3056	  3037	legacy early config block, one copy of each stage total PASS
  3057	  3038	extra complete boundary before START PASS
  3058	  3039	second boundary inside attempt FAIL
  3059	  3040	boundary reversed replay records PASS
  3060	  3041	legacy reversed replay records PASS
  3061	  3042	
  3062	  3043	codex
  3063	  3044	| Severity | Finding | Evidence (file:line) | Fix |
  3064	  3045	|---|---|---|---|
  3065	  3046	| High | **Boundary mode scored PASS with no replay evidence.** The only boundary and both stages appeared before `OPEN_RC`. The replay contained none of them. | [vfio_gb202_plan.py:293](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:293), [build_gb202_initramfs.sh:68](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:68) | Require `OPEN_RC < last CONFIG_END < boundary < stage 2 < stage 3 < PASS` in log order. Retain the timestamp checks. |
  3066	  3047	| High | **Legacy mode scored PASS with one copy of each stage.** Moving the config block before the live stages and deleting both replay copies let each live line satisfy both checks. | [vfio_gb202_plan.py:296](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:296), [vfio_gb202_plan.py:298](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:298) | Require `OPEN_RC < last CONFIG_END < PASS` so the live and replay windows are disjoint. |
  3067	  3048	| Medium | **A second boundary before START escaped detection.** Adding it to a valid boundary log scored PASS. Placing it inside the attempt scored FAIL. | [vfio_gb202_plan.py:284](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:284) | Count complete boundary records across the log, then validate the sole boundary’s replay position. |
  3068	  3049	| Medium | **Reversing the replay to stage 3 then stage 2 scored PASS in both modes.** The scorer compares timestamps but discards record positions when pairing stages. | [vfio_gb202_plan.py:302](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:302) | Require the matching stage 2 to precede stage 3 in the replay as well as by timestamp. |
  3069	  3050	| Verified | All 17 existing fixtures returned their expected verdicts. | [test_vfio_score.py:120](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:120) | Add the four counterexamples above. |
  3070	  3051	
  3071	  3052	OPEN
  3072	  3053	tokens used
  3073	  3054	27,986
  3074	  3055	| Severity | Finding | Evidence (file:line) | Fix |
  3075	  3056	|---|---|---|---|
  3076	  3057	| High | **Boundary mode scored PASS with no replay evidence.** The only boundary and both stages appeared before `OPEN_RC`. The replay contained none of them. | [vfio_gb202_plan.py:293](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:293), [build_gb202_initramfs.sh:68](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:68) | Require `OPEN_RC < last CONFIG_END < boundary < stage 2 < stage 3 < PASS` in log order. Retain the timestamp checks. |
  3077	  3058	| High | **Legacy mode scored PASS with one copy of each stage.** Moving the config block before the live stages and deleting both replay copies let each live line satisfy both checks. | [vfio_gb202_plan.py:296](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:296), [vfio_gb202_plan.py:298](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:298) | Require `OPEN_RC < last CONFIG_END < PASS` so the live and replay windows are disjoint. |
  3078	  3059	| Medium | **A second boundary before START escaped detection.** Adding it to a valid boundary log scored PASS. Placing it inside the attempt scored FAIL. | [vfio_gb202_plan.py:284](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:284) | Count complete boundary records across the log, then validate the sole boundary’s replay position. |
  3079	  3060	| Medium | **Reversing the replay to stage 3 then stage 2 scored PASS in both modes.** The scorer compares timestamps but discards record positions when pairing stages. | [vfio_gb202_plan.py:302](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:302) | Require the matching stage 2 to precede stage 3 in the replay as well as by timestamp. |
  3080	  3061	| Verified | All 17 existing fixtures returned their expected verdicts. | [test_vfio_score.py:120](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:120) | Add the four counterexamples above. |
  3081	  3062	
  3082	  3063	OPEN
  3083	  3064	
  3084	  3065	exec
  3085	  3066	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
  3086	  3067	exec
  3087	  3068	/bin/bash -lc 'nl -ba tools/blackwell/vfio_gb202_plan.py' in /mnt/6tb/nvdriver
  3088	  3069	 succeeded in 0ms:
  3089	  3070	     1	#!/usr/bin/env python3
  3090	  3071	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
  3091	  3072	     3	
  3092	  3073	     4	    python3 tools/blackwell/test_vfio_score.py
  3093	  3074	     5	
  3094	  3075	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
  3095	  3076	     7	"""
  3096	  3077	     8	from __future__ import annotations
  3097	  3078	     9	
  3098	  3079	    10	import json
  3099	  3080	    11	import subprocess
  3100	  3081	    12	import sys
  3101	  3082	    13	import tempfile
  3102	  3083	    14	from pathlib import Path
  3103	  3084	    15	
  3104	  3085	    16	ROOT = Path(__file__).resolve().parents[2]
  3105	  3086	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
  3106	  3087	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
  3107	  3088	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  3108	  3089	    20	
  3109	  3090	    21	
  3110	  3091	    22	def verdict(text: str, rc: str = "0") -> str:
  3111	  3092	    23	    with tempfile.TemporaryDirectory() as d:
  3112	  3093	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
  3113	  3094	    25	        log.write_text(text)
  3114	  3095	    26	        rcf.write_text(rc + "\n")
  3115	  3096	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
  3116	  3097	    28	                             capture_output=True, text=True).stdout
  3117	  3098	    29	        return json.loads(out)["verdict"]
  3118	  3099	    30	
  3119	  3100	    31	
  3120	  3101	    32	def stale_stages(base: str) -> str:
  3121	  3102	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
  3122	  3103	    34	    lines = base.split("\n")
  3123	  3104	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  3124	  3105	    36	    moved = []
  3125	  3106	    37	    for stage in ("00000002", "00000003"):
  3126	  3107	    38	        for k in range(start + 1, len(lines)):
  3127	  3108	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
  3128	  3109	    40	                moved.append(lines.pop(k))
  3129	  3110	    41	                break
  3130	  3111	    42	    return "\n".join(lines[:start] + moved + lines[start:])
  3131	  3112	    43	
  3132	  3113	    44	
  3133	  3114	    45	def dup_replay(base: str) -> str:
  3134	  3115	    46	    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
  3135	  3116	    47	    moved = stale_stages(base)
  3136	  3117	    48	    lines = moved.split("\n")
  3137	  3118	    49	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  3138	  3119	    50	    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
  3139	  3120	    51	    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])
  3140	  3121	    52	
  3141	  3122	    53	
  3142	  3123	    54	def boundary_case(base: str, stage2_before: bool) -> str:
  3143	  3124	    55	    """A newer-archive log: the boundary record in the replay, stages around it."""
  3144	  3125	    56	    lines = base.split("\n")
  3145	  3126	    57	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  3146	  3127	    58	    bnd = "[    0.440000] nvrs-attempt-boundary"
  3147	  3128	    59	    if stage2_before:
  3148	  3129	    60	        # Stage 2 replayed before the boundary (and with an older timestamp).
  3149	  3130	    61	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
  3150	  3131	    62	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
  3151	  3132	    63	        lines.insert(ce + 2, bnd)
  3152	  3133	    64	    else:
  3153	  3134	    65	        lines.insert(ce + 1, bnd)
  3154	  3135	    66	    return "\n".join(lines)
  3155	  3136	    67	
  3156	  3137	    68	
  3157	  3138	    69	def _ce(lines):
  3158	  3139	    70	    return max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  3159	  3140	    71	
  3160	  3141	    72	
  3161	  3142	    73	def boundary_live_only(base: str) -> str:
  3162	  3143	    74	    lines = base.split("\n")
  3163	  3144	    75	    ce = _ce(lines)
  3164	  3145	    76	    lines = [l for k, l in enumerate(lines)
  3165	  3146	    77	             if not (k > ce and l.endswith(("47530001 00000002", "47530001 00000003")))]
  3166	  3147	    78	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  3167	  3148	    79	    lines.insert(start + 1, "[    0.440000] nvrs-attempt-boundary")
  3168	  3149	    80	    return "\n".join(lines)
  3169	  3150	    81	
  3170	  3151	    82	
  3171	  3152	    83	def legacy_single_copy(base: str) -> str:
  3172	  3153	    84	    lines = base.split("\n")
  3173	  3154	    85	    ce = _ce(lines)
  3174	  3155	    86	    cb = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_BEGIN")
  3175	  3156	    87	    block = lines[cb:ce + 1]
  3176	  3157	    88	    rest = lines[:cb] + lines[ce + 1:]
  3177	  3158	    89	    rest = [l for k, l in enumerate(rest)
  3178	  3159	    90	            if not (k >= cb and l.endswith(("47530001 00000002", "47530001 00000003")))]
  3179	  3160	    91	    start = rest.index("GB202_R595_ATTEMPT_START level=1")
  3180	  3161	    92	    return "\n".join(rest[:start + 1] + block + rest[start + 1:])
  3181	  3162	    93	
  3182	  3163	    94	
  3183	  3164	    95	def reverse_replay(base: str) -> str:
  3184	  3165	    96	    lines = base.split("\n")
  3185	  3166	    97	    ce = _ce(lines)
  3186	  3167	    98	    k2 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000002"))
  3187	  3168	    99	    k3 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000003"))
  3188	  3169	   100	    lines[k2], lines[k3] = lines[k3], lines[k2]
  3189	  3170	   101	    return "\n".join(lines)
  3190	  3171	   102	
  3191	  3172	   103	
  3192	  3173	   104	def main() -> int:
  3193	  3174	   105	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
  3194	  3175	   106	    assert base.count(SPLIT) == 1
  3195	  3176	   107	    cases = {
  3196	  3177	   108	        "attempt 4 as captured": (base, "PASS"),
  3197	  3178	   109	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
  3198	  3179	   110	        "FAIL appended to the splitting printk": (
  3199	  3180	   111	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  3200	  3181	   112	        "FAIL behind a stray prefix": (
  3201	  3182	   113	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  3202	  3183	   114	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
  3203	  3184	   115	            "FAIL"),
  3204	  3185	   116	        "second open result split after GB202_": (
  3205	  3186	   117	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  3206	  3187	   118	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  3207	  3188	   119	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  3208	  3189	   120	        "open and PASS before START": (
  3209	  3190	   121	            base.replace("GB202_R595_ATTEMPT_START level=1",
  3210	  3191	   122	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
  3211	  3192	   123	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
  3212	  3193	   124	        "stage notes quoted by another driver": (
  3213	  3194	   125	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
  3214	  3195	   126	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
  3215	  3196	   127	            "FAIL"),
  3216	  3197	   128	        "contradictory module digests": (
  3217	  3198	   129	            base.replace("GB202_R595_ATTEMPT_START level=1",
  3218	  3199	   130	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
  3219	  3200	   131	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
  3220	  3201	   132	        "FAIL split after G": (
  3221	  3202	   133	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
  3222	  3203	   134	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  3223	  3204	   135	        "FAIL split after GB20": (
  3224	  3205	   136	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
  3225	  3206	   137	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
  3226	  3207	   138	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  3227	  3208	   139	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  3228	  3209	   140	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  3229	  3210	   141	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  3230	  3211	   142	        "stage records moved before START (replay only after)": (
  3231	  3212	   143	            stale_stages(base), "FAIL"),
  3232	  3213	   144	        "full-width domain digits in the BDF": (
  3233	  3214	   145	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
  3234	  3215	   146	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
  3235	  3216	   147	        "live stages before START, replay duplicated after CONFIG_END": (
  3236	  3217	   148	            dup_replay(base), "FAIL"),
  3237	  3218	   149	        "boundary-mode: stage 2 before the kernel-log boundary": (
  3238	  3219	   150	            boundary_case(base, stage2_before=True), "FAIL"),
  3239	  3220	   151	        "boundary-mode: both stages after the kernel-log boundary": (
  3240	  3221	   152	            boundary_case(base, stage2_before=False), "PASS"),
  3241	  3222	   153	        "boundary-mode: boundary and stages only before OPEN_RC": (
  3242	  3223	   154	            boundary_live_only(base), "FAIL"),
  3243	  3224	   155	        "legacy: config moved before the live stages, replay deleted": (
  3244	  3225	   156	            legacy_single_copy(base), "FAIL"),
  3245	  3226	   157	        "boundary-mode: second boundary before START": (
  3246	  3227	   158	            "[    0.100000] nvrs-attempt-boundary\n" + boundary_case(base, stage2_before=False), "FAIL"),
  3247	  3228	   159	        "legacy: replay reversed (stage 3 before stage 2)": (reverse_replay(base), "FAIL"),
  3248	  3229	   160	    }
  3249	  3230	   161	    bad = 0
  3250	  3231	   162	    for name, case in cases.items():
  3251	  3232	   163	        text, want = case[0], case[1]
  3252	  3233	   164	        got = verdict(text, case[2] if len(case) > 2 else "0")
  3253	  3234	   165	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
  3254	  3235	   166	        bad += got != want
  3255	  3236	   167	    return 1 if bad else 0
  3256	  3237	   168	
  3257	  3238	   169	
  3258	  3239	   170	if __name__ == "__main__":
  3259	  3240	   171	    sys.exit(main())
  3260	  3241	
  3261	  3242	 succeeded in 0ms:
  3262	  3243	     1	#!/usr/bin/env python3
  3263	  3244	     2	"""Read-only preflight and launch plan for the first R595 GSP boot of the RTX PRO 6000
  3264	  3245	     3	Blackwell (GB202, 10de:2bb1) inside a disposable VFIO guest.
  3265	  3246	     4	
  3266	  3247	     5	This tool never binds, unbinds, loads modules or starts QEMU. It checks what can be
  3267	  3248	     6	checked without touching the GPU and prints the exact steps for the operator session,
  3268	  3249	     7	which needs the user's and Muse's explicit go (the GPU drives the desktop).
  3269	  3250	     8	
  3270	  3251	     9	Acceptance for the first attempt (Codex round 6): one bounded first-open at a bring-up
  3271	  3252	    10	level < 9 with `runtime_engines=0`; success = bring-up note `47530001 00000003`
  3272	  3253	    11	(INIT_DONE, unload RPC answered, valid HALTED). Any other outcome is a failed attempt and
  3273	  3254	    12	the guest is disposed of; the GPU is not returned to the desktop driver before a
  3274	  3255	    13	verified function-level reset.
  3275	  3256	    14	"""
  3276	  3257	    15	from __future__ import annotations
  3277	  3258	    16	
  3278	  3259	    17	import argparse
  3279	  3260	    18	import hashlib
  3280	  3261	    19	import json
  3281	  3262	    20	import os
  3282	  3263	    21	import re
  3283	  3264	    22	import subprocess
  3284	  3265	    23	from pathlib import Path
  3285	  3266	    24	
  3286	  3267	    25	ROOT = Path(__file__).resolve().parents[2]
  3287	  3268	    26	GPU = "0000:01:00.0"
  3288	  3269	    27	FW = Path("/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
  3289	  3270	    28	# The whole IOMMU group as recorded on this workstation: GPU + its HDA function.
  3290	  3271	    29	EXPECTED_GROUP = {"0000:01:00.0": "0x10de:0x2bb1", "0000:01:00.1": "0x10de:0x22e8"}
  3291	  3272	    30	ARCHIVE = ROOT / "target/vm-gb202/initramfs.cpio.gz"
  3292	  3273	    31	
  3293	  3274	    32	
  3294	  3275	    33	def sha256(p: Path) -> str | None:
  3295	  3276	    34	    try:
  3296	  3277	    35	        h = hashlib.sha256()
  3297	  3278	    36	        with p.open("rb") as f:
  3298	  3279	    37	            for chunk in iter(lambda: f.read(1 << 20), b""):
  3299	  3280	    38	                h.update(chunk)
  3300	  3281	    39	        return h.hexdigest()
  3301	  3282	    40	    except OSError:
  3302	  3283	    41	        return None
  3303	  3284	    42	
  3304	  3285	    43	
  3305	  3286	    44	def rd(p: Path) -> str | None:
  3306	  3287	    45	    try:
  3307	  3288	    46	        return p.read_text().strip()
  3308	  3289	    47	    except OSError:
  3309	  3290	    48	        return None
  3310	  3291	    49	
  3311	  3292	    50	
  3312	  3293	    51	def preflight(gpu: str) -> dict:
  3313	  3294	    52	    dev = Path("/sys/bus/pci/devices") / gpu
  3314	  3295	    53	    checks: dict[str, object] = {}
  3315	  3296	    54	    problems: list[str] = []
  3316	  3297	    55	    grp = dev / "iommu_group/devices"
  3317	  3298	    56	    members = sorted(p.name for p in grp.iterdir()) if grp.exists() else []
  3318	  3299	    57	    checks["iommu_group"] = members
  3319	  3300	    58	    funcs = {}
  3320	  3301	    59	    for m in members:
  3321	  3302	    60	        d = Path("/sys/bus/pci/devices") / m
  3322	  3303	    61	        drv = d / "driver"
  3323	  3304	    62	        funcs[m] = {
  3324	  3305	    63	            "id": f"{rd(d / 'vendor')}:{rd(d / 'device')}",
  3325	  3306	    64	            "class": rd(d / "class"),
  3326	  3307	    65	            "driver": drv.resolve().name if drv.exists() else None,
  3327	  3308	    66	        }
  3328	  3309	    67	    checks["functions"] = funcs
  3329	  3310	    68	    if {m: f["id"] for m, f in funcs.items()} != EXPECTED_GROUP:
  3330	  3311	    69	        problems.append(f"IOMMU group is not exactly {EXPECTED_GROUP}: {members}")
  3331	  3312	    70	    # BAR sizes: the guest's 64-bit PCI hole must hold BAR1 (and BAR3).
  3332	  3313	    71	    bars = []
  3333	  3314	    72	    res = rd(dev / "resource") or ""
  3334	  3315	    73	    for i, line in enumerate(res.splitlines()[:6]):
  3335	  3316	    74	        start, end, flags = (int(x, 16) for x in line.split())
  3336	  3317	    75	        if start:
  3337	  3318	    76	            bars.append({"bar": i, "start": hex(start), "size": end - start + 1, "flags": hex(flags)})
  3338	  3319	    77	    checks["bars"] = bars
  3339	  3320	    78	    # BAR0: 32-bit non-prefetchable registers (>= 16 MiB); a distinct 64-bit prefetchable
  3340	  3321	    79	    # FB BAR of >= 1 GiB (IORESOURCE_MEM 0x200, _PREFETCH 0x2000, _MEM_64 0x100000).
  3341	  3322	    80	    by = {b["bar"]: b for b in bars}
  3342	  3323	    81	    b0, b1 = by.get(0), by.get(1)
  3343	  3324	    82	    # IORESOURCE_DISABLED 0x10000000, IORESOURCE_UNSET 0x20000000: not usable.
  3344	  3325	    83	    bad = 0x30000000
  3345	  3326	    84	    if (not b0 or b0["size"] < 16 << 20 or int(b0["flags"], 16) & 0x2000
  3346	  3327	    85	            or not int(b0["flags"], 16) & 0x200 or int(b0["flags"], 16) & bad):  # IORESOURCE_MEM
  3347	  3328	    86	        problems.append("BAR0 is not a >=16 MiB non-prefetchable memory BAR")
  3348	  3329	    87	    if b1 and int(b1["flags"], 16) & bad:
  3349	  3330	    88	        problems.append("BAR1 is disabled or unassigned")
  3350	  3331	    89	    if not b1 or b1["size"] < 1 << 30 or (int(b1["flags"], 16) & 0x102200) != 0x102200:
  3351	  3332	    90	        problems.append("BAR1 is not a >=1 GiB 64-bit prefetchable FB BAR")
  3352	  3333	    91	    sub = f"{rd(dev / 'subsystem_vendor')}:{rd(dev / 'subsystem_device')}"
  3353	  3334	    92	    checks["subsystem"] = sub
  3354	  3335	    93	    if sub != "0x10de:0x204b":
  3355	  3336	    94	        problems.append(f"subsystem {sub} is not the recorded 10de:204b")
  3356	  3337	    95	    hole = 1 << 37  # 128 GiB
  3357	  3338	    96	    need = sum(b["size"] for b in bars if int(b["flags"], 16) & 0x00100000)  # IORESOURCE_MEM_64
  3358	  3339	    97	    while hole < 2 * need:
  3359	  3340	    98	        hole <<= 1
  3360	  3341	    99	    checks["pci_hole64_bytes"] = hole
  3361	  3342	   100	    # Guest pieces.
  3362	  3343	   101	    kver = os.uname().release
  3363	  3344	   102	    vmlinuz = ROOT / "target/vm/vmlinuz"
  3364	  3345	   103	    vm_ok = vmlinuz.is_file() and vmlinuz.stat().st_size > 0
  3365	  3346	   104	    if vm_ok:
  3366	  3347	   105	        out = subprocess.run(["file", "-b", str(vmlinuz)], capture_output=True, text=True).stdout
  3367	  3348	   106	        vm_ok = f"version {kver} " in out
  3368	  3349	   107	    checks["guest_kernel"] = {"path": str(vmlinuz), "ok": vm_ok}
  3369	  3350	   108	    if not vm_ok:
  3370	  3351	   109	        problems.append(f"target/vm/vmlinuz missing or not {kver}")
  3371	  3352	   110	    # The guest archive (tools/blackwell/build_gb202_initramfs.sh) carries the module and
  3372	  3353	   111	    # the firmware itself; no 9p mounts are used.
  3373	  3354	   112	    built = rd(ROOT / "target/vm-gb202/module.sha256")
  3374	  3355	   113	    checks["archive"] = {"path": str(ARCHIVE), "exists": ARCHIVE.is_file(),
  3375	  3356	   114	                         "module_sha256": built, "level": rd(ROOT / "target/vm-gb202/level")}
  3376	  3357	   115	    if not ARCHIVE.is_file() or not built:
  3377	  3358	   116	        problems.append("GB202 guest archive missing (run tools/blackwell/build_gb202_initramfs.sh)")
  3378	  3359	   117	    ko = ROOT / "kernel-open/nvidia_rs.ko"
  3379	  3360	   118	    checks["module"] = {"path": str(ko), "sha256": sha256(ko)}
  3380	  3361	   119	    if built and checks["module"]["sha256"] != built:
  3381	  3362	   120	        problems.append("archive module differs from kernel-open/nvidia_rs.ko (rebuild the archive)")
  3382	  3363	   121	    if ARCHIVE.is_file():
  3383	  3364	   122	        # What the guest will really load: hash the members inside the compressed archive.
  3384	  3365	   123	        def member_bytes(name: str) -> bytes | None:
  3385	  3366	   124	            r = subprocess.run(["bash", "-o", "pipefail", "-c",
  3386	  3367	   125	                                f"gzip -dc '{ARCHIVE}' | cpio -i --quiet --to-stdout '{name}'"],
  3387	  3368	   126	                               capture_output=True)
  3388	  3369	   127	            return r.stdout if r.returncode == 0 and r.stdout else None
  3389	  3370	   128	
  3390	  3371	   129	        def member(name: str) -> str | None:
  3391	  3372	   130	            b = member_bytes(name)
  3392	  3373	   131	            return hashlib.sha256(b).hexdigest() if b is not None else None
  3393	  3374	   132	        if subprocess.run(["gzip", "-t", str(ARCHIVE)]).returncode != 0:
  3394	  3375	   133	            problems.append("archive is truncated or corrupt")
  3395	  3376	   134	        inner_ko = member("nvidia_rs.ko")
  3396	  3377	   135	        inner_fw = member("lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
  3397	  3378	   136	        checks["archive"].update(inner_module=inner_ko, inner_firmware=inner_fw)
  3398	  3379	   137	        if inner_ko != built:
  3399	  3380	   138	            problems.append("module inside the archive differs from its recorded digest")
  3400	  3381	   139	        if inner_fw != rd(ROOT / "target/vm-gb202/firmware.sha256"):
  3401	  3382	   140	            problems.append("firmware inside the archive differs from its recorded digest")
  3402	  3383	   141	        if rd(ROOT / "target/vm-gb202/gate") != "1":
  3403	  3384	   142	            problems.append("archived module is not a gate-enabled build")
  3404	  3385	   143	        try:
  3405	  3386	   144	            report = json.loads(rd(ROOT / "target/vm-gb202/audit-report.json") or "{}")
  3406	  3387	   145	        except ValueError:
  3407	  3388	   146	            report = {}
  3408	  3389	   147	        checks["archive"]["audited_module"] = report.get("module_sha256")
  3409	  3390	   148	        # The audit must have passed for the very module inside the archive.
  3410	  3391	   149	        if report.get("passed") is not True or not inner_ko or report.get("module_sha256") != inner_ko:
  3411	  3392	   150	            problems.append("no passing tools/check_kernel_module.py audit of the archived module")
  3412	  3393	   151	        init = member_bytes("init") or b""
  3413	  3394	   152	        # The level on the insmod line itself (1..8, not a prefix of a longer number).
  3414	  3395	   153	        m = re.search(rb"^elif insmod /nvidia_rs\.ko [^\n]*\bbringup=([1-8])(?![0-9])", init, re.M)
  3415	  3396	   154	        checks["archive"]["init_level"] = m.group(1).decode() if m else None
  3416	  3397	   155	    # The binary decides, not the source: the module carries NV_RS_R595_GB20X_GATE=<0|1>.
  3417	  3398	   156	    marker = subprocess.run(f"strings '{ko}' | grep -ao 'NV_RS_R595_GB20X_GATE=[01]' | head -1",
  3418	  3399	   157	                            shell=True, capture_output=True, text=True).stdout.strip()
  3419	  3400	   158	    checks["gate_in_module"] = marker or None
  3420	  3401	   159	    if marker != "NV_RS_R595_GB20X_GATE=1":
  3421	  3402	   160	        problems.append("kernel-open/nvidia_rs.ko is not a gate-enabled build")
  3422	  3403	   161	    checks["firmware"] = {"path": str(FW), "sha256": sha256(FW)}
  3423	  3404	   162	    if checks["firmware"]["sha256"] is None:
  3424	  3405	   163	        problems.append(f"{FW} missing")
  3425	  3406	   164	    checks["host_iommu_pt"] = "iommu=pt" in (rd(Path("/proc/cmdline")) or "")
  3426	  3407	   165	    return {"checks": checks, "problems": problems}
  3427	  3408	   166	
  3428	  3409	   167	
  3429	  3410	   168	def plan(gpu: str, pf: dict, level: int) -> list[str]:
  3430	  3411	   169	    if pf["problems"]:
  3431	  3412	   170	        # No executable handoff or launch steps while anything is unresolved.
  3432	  3413	   171	        return ["# NOT READY: resolve the problems above, rebuild the archive, rerun."]
  3433	  3414	   172	    hole = pf["checks"]["pci_hole64_bytes"] >> 30
  3434	  3415	   173	    fns = pf["checks"]["iommu_group"]
  3435	  3416	   174	    return [
  3436	  3417	   175	        "# Offline, before any handoff (no GPU access):",
  3437	  3418	   176	        "#   build with R595_GB20X_FSP_BOOT_ENABLED = true; python3 tools/check_kernel_module.py",
  3438	  3419	   177	        f"#   sh tools/blackwell/build_gb202_initramfs.sh kernel-open/nvidia_rs.ko {level}",
  3439	  3420	   178	        "#   rerun this preflight: it must print READY.",
  3440	  3421	   179	        "# 0. Operator + Muse: stop the desktop session on this GPU and every GPU job;",
  3441	  3422	   180	        "#    confirm nothing holds /dev/nvidia*; keep SSH access to the host.",
  3442	  3423	   181	        "# 1. Hand the whole IOMMU group to vfio-pci (both functions):",
  3443	  3424	   182	        *[f"echo {f} | sudo tee /sys/bus/pci/devices/{f}/driver/unbind; "
  3444	  3425	   183	          f"echo vfio-pci | sudo tee /sys/bus/pci/devices/{f}/driver_override; "
  3445	  3426	   184	          f"echo {f} | sudo tee /sys/bus/pci/drivers/vfio-pci/bind" for f in fns],
  3446	  3427	   185	        "# 2. One disposable guest, bounded from the host; serial and exit status are kept:",
  3447	  3428	   186	        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
  3448	  3429	   187	        f"-global q35-pcihost.pci-hole64-size={hole}G "
  3449	  3430	   188	        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
  3450	  3431	   189	        + " -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz "
  3451	  3432	   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
  3452	  3433	   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
  3453	  3434	   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
  3454	  3435	   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
  3455	  3436	   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
  3456	  3437	   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
  3457	  3438	   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
  3458	  3439	   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
  3459	  3440	   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
  3460	  3441	   199	        "#    return it to the stock driver.",
  3461	  3442	   200	    ]
  3462	  3443	   201	
  3463	  3444	   202	
  3464	  3445	   203	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
  3465	  3446	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
  3466	  3447	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
  3467	  3448	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
  3468	  3449	   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
  3469	  3450	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
  3470	  3451	   209	
  3471	  3452	   210	
  3472	  3453	   211	def score(log: Path, rc_file: Path) -> int:
  3473	  3454	   212	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
  3474	  3455	   213	
  3475	  3456	   214	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
  3476	  3457	   215	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
  3477	  3458	   216	    record on the shared console; START, open result and PASS appear once each, in that
  3478	  3459	   217	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
  3479	  3460	   218	    records on one BDF between START and PASS."""
  3480	  3461	   219	    raw = log.read_text(errors="replace") if log.is_file() else ""
  3481	  3462	   220	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
  3482	  3463	   221	    problems = []
  3483	  3464	   222	    out: list[str] = []
  3484	  3465	   223	    i = 0
  3485	  3466	   224	    while i < len(lines):
  3486	  3467	   225	        l = lines[i]
  3487	  3468	   226	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
  3488	  3469	   227	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
  3489	  3470	   228	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
  3490	  3471	   229	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
  3491	  3472	   230	            out.append(m.group(2))
  3492	  3473	   231	            out.append(m.group(1) + lines[i + 1])
  3493	  3474	   232	            i += 2
  3494	  3475	   233	            continue
  3495	  3476	   234	        out.append(l)
  3496	  3477	   235	        i += 1
  3497	  3478	   236	    for n, l in enumerate(out):
  3498	  3479	   237	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
  3499	  3480	   238	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
  3500	  3481	   239	                and not MARKER_RE.fullmatch(l):
  3501	  3482	   240	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
  3502	  3483	   241	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
  3503	  3484	   242	
  3504	  3485	   243	    def where(prefix: str) -> list[int]:
  3505	  3486	   244	        return [n for n, l in marks if l.startswith(prefix)]
  3506	  3487	   245	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
  3507	  3488	   246	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
  3508	  3489	   247	    # Branches of /init that end the attempt without a pass.
  3509	  3490	   248	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
  3510	  3491	   249	        if where(term):
  3511	  3492	   250	            problems.append(f"guest reported {term}")
  3512	  3493	   251	    digests = where("GB202_R595_MODULE_SHA256=")
  3513	  3494	   252	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
  3514	  3495	   253	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
  3515	  3496	   254	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
  3516	  3497	   255	    elif not starts[0] < opens[0] < passes[0]:
  3517	  3498	   256	        problems.append("START, open result and PASS are not in that order")
  3518	  3499	   257	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
  3519	  3500	   258	        problems.append(f"open result {out[opens[0]]!r}")
  3520	  3501	   259	    digest_checked = False
  3521	  3502	   260	    if digests:
  3522	  3503	   261	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
  3523	  3504	   262	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
  3524	  3505	   263	            problems.append("module digest marker missing order or repeated")
  3525	  3506	   264	        elif out[digests[0]].split("=", 1)[1] != want_ko:
  3526	  3507	   265	            problems.append("guest loaded a module other than the archived one")
  3527	  3508	   266	        else:
  3528	  3509	   267	            digest_checked = True
  3529	  3510	   268	    # Stage evidence, by log position (Codex rounds 33-36). Windows: live = (START, OPEN_RC),
  3530	  3511	   269	    # replay = (last CONFIG_END, PASS); OPEN_RC < last CONFIG_END < PASS keeps them disjoint.
  3531	  3512	   270	    BND = re.compile(r"\[\s*([0-9]+\.[0-9]+)\] nvrs-attempt-boundary", re.ASCII)
  3532	  3513	   271	    bnds = [n for n, l in enumerate(out) if BND.fullmatch(l)]
  3533	  3514	   272	    ces = where("GB202_R595_CONFIG_END")
  3534	  3515	   273	    if len(starts) == 1 and len(opens) == 1 and len(passes) == 1:
  3535	  3516	   274	        S0, O0, P0 = starts[0], opens[0], passes[0]
  3536	  3517	   275	        ce = [n for n in ces if O0 < n < P0]
  3537	  3518	   276	        if not (S0 < O0 < P0) or not ce:
  3538	  3519	   277	            problems.append("no START < OPEN_RC < CONFIG_END < PASS order")
  3539	  3520	   278	        else:
  3540	  3521	   279	            C0 = ce[-1]
  3541	  3522	   280	
  3542	  3523	   281	            def ts(m):
  3543	  3524	   282	                return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
  3544	  3525	   283	
  3545	  3526	   284	            def bdf_ok(b):
  3546	  3527	   285	                dev, fn = b.split(":")[2].split(".")
  3547	  3528	   286	                return int(dev, 16) < 32
  3548	  3529	   287	
  3549	  3530	   288	            def stages(lo, hi):
  3550	  3531	   289	                """(position, match) of the stage-2/3 nvidia_rs records strictly inside."""
  3551	  3532	   290	                got = {}
  3552	  3533	   291	                for n in range(lo + 1, hi):
  3553	  3534	   292	                    m = NOTE_RE.fullmatch(out[n])
  3554	  3535	   293	                    if m and m.group(2) == "47530001" and m.group(3) in ("00000002", "00000003"):
  3555	  3536	   294	                        got.setdefault(m.group(3), []).append((n, m))
  3556	  3537	   295	                return got
  3557	  3538	   296	
  3558	  3539	   297	            def ordered(got, after_ts=None):
  3559	  3540	   298	                """Exactly one stage 2 and one stage 3, same valid BDF, 2 before 3 by position
  3560	  3541	   299	                and by timestamp (and after `after_ts`)."""
  3561	  3542	   300	                s2, s3 = got.get("00000002", []), got.get("00000003", [])
  3562	  3543	   301	                if len(s2) != 1 or len(s3) != 1:
  3563	  3544	   302	                    return None
  3564	  3545	   303	                (n2, m2), (n3, m3) = s2[0], s3[0]
  3565	  3546	   304	                if not (n2 < n3 and ts(m2) < ts(m3) and m2.group(1) == m3.group(1)
  3566	  3547	   305	                        and bdf_ok(m2.group(1))):
  3567	  3548	   306	                    return None
  3568	  3549	   307	                if after_ts is not None and not ts(m2) > after_ts:
  3569	  3550	   308	                    return None
  3570	  3551	   309	                return (m2.group(0), m3.group(0))
  3571	  3552	   310	            replay = stages(C0, P0)
  3572	  3553	   311	            if bnds:
  3573	  3554	   312	                # Newer archives: exactly one boundary in the whole log, in the replay window,
  3574	  3555	   313	                # and both stage records after it there.
  3575	  3556	   314	                if len(bnds) != 1 or not C0 < bnds[0] < P0:
  3576	  3557	   315	                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
  3577	  3558	   316	                else:
  3578	  3559	   317	                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
  3579	  3560	   318	                    if ordered(stages(bnds[0], P0), t0) is None:
  3580	  3561	   319	                        problems.append("no stage 2 then stage 3 after the attempt boundary")
  3581	  3562	   320	            else:
  3582	  3563	   321	                # Legacy (attempt 4): the identical ordered pair live and in the replay.
  3583	  3564	   322	                live = ordered(stages(S0, O0))
  3584	  3565	   323	                if live is None or ordered(replay) != live:
  3585	  3566	   324	                    problems.append("legacy log: stage 2/3 not both live and replayed identically")
  3586	  3567	   325	    rc = rd(rc_file)
  3587	  3568	   326	    if rc != "0":
  3588	  3569	   327	        problems.append(f"QEMU rc {rc}")
  3589	  3570	   328	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
  3590	  3571	   329	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
  3591	  3572	   330	                      "module_digest_checked": digest_checked, "problems": problems,
  3592	  3573	   331	                      "notes": notes_all}, indent=2))
  3593	  3574	   332	    return 1 if problems else 0
  3594	  3575	   333	
  3595	  3576	   334	
  3596	  3577	   335	def main() -> int:
  3597	  3578	   336	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
  3598	  3579	   337	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
  3599	  3580	   338	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
  3600	  3581	   339	    ap.add_argument("--gpu", default=GPU)
  3601	  3582	   340	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
  3602	  3583	   341	    ap.add_argument("--json", action="store_true")
  3603	  3584	   342	    a = ap.parse_args()
  3604	  3585	   343	    if not 1 <= a.level <= 8:
  3605	  3586	   344	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
  3606	  3587	   345	    pf = preflight(a.gpu)
  3607	  3588	   346	    # The archived /init decides the level the guest will use.
  3608	  3589	   347	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
  3609	  3590	   348	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
  3610	  3591	   349	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
  3611	  3592	   350	    if a.json:
  3612	  3593	   351	        print(json.dumps(out, indent=2))
  3613	  3594	   352	    else:
  3614	  3595	   353	        print(json.dumps(pf, indent=2))
  3615	  3596	   354	        print("\n".join(out["plan"]))
  3616	  3597	   355	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
  3617	  3598	   356	    return 0 if out["ready"] else 1
  3618	  3599	   357	
  3619	  3600	   358	
  3620	  3601	   359	if __name__ == "__main__":
  3621	  3602	   360	    raise SystemExit(main())
  3622	  3603	
  3623	  3604	exec
  3624	  3605	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
  3625	  3606	exec
  3626	  3607	/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '308,349p'" in /mnt/6tb/nvdriver
  3627	  3608	exec
  3628	  3609	/bin/bash -lc "nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '40,84p'" in /mnt/6tb/nvdriver
  3629	  3610	 succeeded in 0ms:
  3630	  3611	   308	                    return None
  3631	  3612	   309	                return (m2.group(0), m3.group(0))
  3632	  3613	   310	            replay = stages(C0, P0)
  3633	  3614	   311	            if bnds:
  3634	  3615	   312	                # Newer archives: exactly one boundary in the whole log, in the replay window,
  3635	  3616	   313	                # and both stage records after it there.
  3636	  3617	   314	                if len(bnds) != 1 or not C0 < bnds[0] < P0:
  3637	  3618	   315	                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
  3638	  3619	   316	                else:
  3639	  3620	   317	                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
  3640	  3621	   318	                    if ordered(stages(bnds[0], P0), t0) is None:
  3641	  3622	   319	                        problems.append("no stage 2 then stage 3 after the attempt boundary")
  3642	  3623	   320	            else:
  3643	  3624	   321	                # Legacy (attempt 4): the identical ordered pair live and in the replay.
  3644	  3625	   322	                live = ordered(stages(S0, O0))
  3645	  3626	   323	                if live is None or ordered(replay) != live:
  3646	  3627	   324	                    problems.append("legacy log: stage 2/3 not both live and replayed identically")
  3647	  3628	   325	    rc = rd(rc_file)
  3648	  3629	   326	    if rc != "0":
  3649	  3630	   327	        problems.append(f"QEMU rc {rc}")
  3650	  3631	   328	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
  3651	  3632	   329	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
  3652	  3633	   330	                      "module_digest_checked": digest_checked, "problems": problems,
  3653	  3634	   331	                      "notes": notes_all}, indent=2))
  3654	  3635	   332	    return 1 if problems else 0
  3655	  3636	   333	
  3656	  3637	   334	
  3657	  3638	   335	def main() -> int:
  3658	  3639	   336	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
  3659	  3640	   337	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
  3660	  3641	   338	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
  3661	  3642	   339	    ap.add_argument("--gpu", default=GPU)
  3662	  3643	   340	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
  3663	  3644	   341	    ap.add_argument("--json", action="store_true")
  3664	  3645	   342	    a = ap.parse_args()
  3665	  3646	   343	    if not 1 <= a.level <= 8:
  3666	  3647	   344	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
  3667	  3648	   345	    pf = preflight(a.gpu)
  3668	  3649	   346	    # The archived /init decides the level the guest will use.
  3669	  3650	   347	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
  3670	  3651	   348	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
  3671	  3652	   349	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
  3672	  3653	
  3673	  3654	 succeeded in 0ms:
  3674	  3655	    40	mount -t devtmpfs devtmpfs /dev
  3675	  3656	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  3676	  3657	    42	# The bring-up notes still reach the log through the dmesg replay below.
  3677	  3658	    43	dmesg -n 1
  3678	  3659	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  3679	  3660	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  3680	  3661	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  3681	  3662	    47	# Freshness boundary for the scorer, written into the kernel log itself so it is ordered
  3682	  3663	    48	# with the bring-up notes: only records after it belong to this attempt.
  3683	  3664	    49	echo nvrs-attempt-boundary > /dev/kmsg
  3684	  3665	    50	verdict=FAIL
  3685	  3666	    51	bdf=""
  3686	  3667	    52	for d in /sys/bus/pci/devices/*; do
  3687	  3668	    53	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  3688	  3669	    54	done
  3689	  3670	    55	if [ -z "\$bdf" ]; then
  3690	  3671	    56	    echo GB202_R595_NO_GPU
  3691	  3672	    57	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  3692	  3673	    58	    node=/dev/nvidia-rs-\$bdf
  3693	  3674	    59	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  3694	  3675	    60	    if [ -c \$node ]; then
  3695	  3676	    61	        # The single first-open; its result is reported, never retried.
  3696	  3677	    62	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  3697	  3678	    63	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  3698	  3679	    64	        echo GB202_R595_CONFIG_BEGIN
  3699	  3680	    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  3700	  3681	    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  3701	  3682	    67	        echo GB202_R595_CONFIG_END
  3702	  3683	    68	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  3703	  3684	    69	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  3704	  3685	    70	        # Literal match (-F): the BDF's dots are not wildcards.
  3705	  3686	    71	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  3706	  3687	    72	            verdict=PASS
  3707	  3688	    73	        fi
  3708	  3689	    74	    else
  3709	  3690	    75	        echo GB202_R595_NO_NODE
  3710	  3691	    76	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  3711	  3692	    77	    fi
  3712	  3693	    78	else
  3713	  3694	    79	    echo GB202_R595_INSMOD_FAIL
  3714	  3695	    80	fi
  3715	  3696	    81	echo GB202_R595_ATTEMPT_\$verdict
  3716	  3697	    82	sync
  3717	  3698	    83	poweroff -f
  3718	  3699	    84	INIT
  3719	  3700	
  3720	  3701	 succeeded in 0ms:
  3721	  3702	     1	#!/usr/bin/env python3
  3722	  3703	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
  3723	  3704	     3	
  3724	  3705	     4	    python3 tools/blackwell/test_vfio_score.py
  3725	  3706	     5	
  3726	  3707	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
  3727	  3708	     7	"""
  3728	  3709	     8	from __future__ import annotations
  3729	  3710	     9	
  3730	  3711	    10	import json
  3731	  3712	    11	import subprocess
  3732	  3713	    12	import sys
  3733	  3714	    13	import tempfile
  3734	  3715	    14	from pathlib import Path
  3735	  3716	    15	
  3736	  3717	    16	ROOT = Path(__file__).resolve().parents[2]
  3737	  3718	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
  3738	  3719	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
  3739	  3720	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  3740	  3721	    20	
  3741	  3722	    21	
  3742	  3723	    22	def verdict(text: str, rc: str = "0") -> str:
  3743	  3724	    23	    with tempfile.TemporaryDirectory() as d:
  3744	  3725	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
  3745	  3726	    25	        log.write_text(text)
  3746	  3727	    26	        rcf.write_text(rc + "\n")
  3747	  3728	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
  3748	  3729	    28	                             capture_output=True, text=True).stdout
  3749	  3730	    29	        return json.loads(out)["verdict"]
  3750	  3731	    30	
  3751	  3732	    31	
  3752	  3733	    32	def stale_stages(base: str) -> str:
  3753	  3734	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
  3754	  3735	    34	    lines = base.split("\n")
  3755	  3736	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  3756	  3737	    36	    moved = []
  3757	  3738	    37	    for stage in ("00000002", "00000003"):
  3758	  3739	    38	        for k in range(start + 1, len(lines)):
  3759	  3740	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
  3760	  3741	    40	                moved.append(lines.pop(k))
  3761	  3742	    41	                break
  3762	  3743	    42	    return "\n".join(lines[:start] + moved + lines[start:])
  3763	  3744	    43	
  3764	  3745	    44	
  3765	  3746	    45	def dup_replay(base: str) -> str:
  3766	  3747	    46	    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
  3767	  3748	    47	    moved = stale_stages(base)
  3768	  3749	    48	    lines = moved.split("\n")
  3769	  3750	    49	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  3770	  3751	    50	    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
  3771	  3752	    51	    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])
  3772	  3753	    52	
  3773	  3754	    53	
  3774	  3755	    54	def boundary_case(base: str, stage2_before: bool) -> str:
  3775	  3756	    55	    """A newer-archive log: the boundary record in the replay, stages around it."""
  3776	  3757	    56	    lines = base.split("\n")
  3777	  3758	    57	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  3778	  3759	    58	    bnd = "[    0.440000] nvrs-attempt-boundary"
  3779	  3760	    59	    if stage2_before:
  3780	  3761	    60	        # Stage 2 replayed before the boundary (and with an older timestamp).
  3781	  3762	    61	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
  3782	  3763	    62	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
  3783	  3764	    63	        lines.insert(ce + 2, bnd)
  3784	  3765	    64	    else:
  3785	  3766	    65	        lines.insert(ce + 1, bnd)
  3786	  3767	    66	    return "\n".join(lines)
  3787	  3768	    67	
  3788	  3769	    68	
  3789	  3770	    69	def _ce(lines):
  3790	  3771	    70	    return max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  3791	  3772	    71	
  3792	  3773	    72	
  3793	  3774	    73	def boundary_live_only(base: str) -> str:
  3794	  3775	    74	    lines = base.split("\n")
  3795	  3776	    75	    ce = _ce(lines)
  3796	  3777	    76	    lines = [l for k, l in enumerate(lines)
  3797	  3778	    77	             if not (k > ce and l.endswith(("47530001 00000002", "47530001 00000003")))]
  3798	  3779	    78	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  3799	  3780	    79	    lines.insert(start + 1, "[    0.440000] nvrs-attempt-boundary")
  3800	  3781	    80	    return "\n".join(lines)
  3801	  3782	    81	
  3802	  3783	    82	
  3803	  3784	    83	def legacy_single_copy(base: str) -> str:
  3804	  3785	    84	    lines = base.split("\n")
  3805	  3786	    85	    ce = _ce(lines)
  3806	  3787	    86	    cb = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_BEGIN")
  3807	  3788	    87	    block = lines[cb:ce + 1]
  3808	  3789	    88	    rest = lines[:cb] + lines[ce + 1:]
  3809	  3790	    89	    rest = [l for k, l in enumerate(rest)
  3810	  3791	    90	            if not (k >= cb and l.endswith(("47530001 00000002", "47530001 00000003")))]
  3811	  3792	    91	    start = rest.index("GB202_R595_ATTEMPT_START level=1")
  3812	  3793	    92	    return "\n".join(rest[:start + 1] + block + rest[start + 1:])
  3813	  3794	    93	
  3814	  3795	    94	
  3815	  3796	    95	def reverse_replay(base: str) -> str:
  3816	  3797	    96	    lines = base.split("\n")
  3817	  3798	    97	    ce = _ce(lines)
  3818	  3799	    98	    k2 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000002"))
  3819	  3800	    99	    k3 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000003"))
  3820	  3801	   100	    lines[k2], lines[k3] = lines[k3], lines[k2]
  3821	  3802	   101	    return "\n".join(lines)
  3822	  3803	   102	
  3823	  3804	   103	
  3824	  3805	   104	def main() -> int:
  3825	  3806	   105	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
  3826	  3807	   106	    assert base.count(SPLIT) == 1
  3827	  3808	   107	    cases = {
  3828	  3809	   108	        "attempt 4 as captured": (base, "PASS"),
  3829	  3810	   109	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
  3830	  3811	   110	        "FAIL appended to the splitting printk": (
  3831	  3812	   111	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  3832	  3813	   112	        "FAIL behind a stray prefix": (
  3833	  3814	   113	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  3834	  3815	   114	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
  3835	  3816	   115	            "FAIL"),
  3836	  3817	   116	        "second open result split after GB202_": (
  3837	  3818	   117	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  3838	  3819	   118	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  3839	  3820	   119	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  3840	  3821	   120	        "open and PASS before START": (
  3841	  3822	   121	            base.replace("GB202_R595_ATTEMPT_START level=1",
  3842	  3823	   122	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
  3843	  3824	   123	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
  3844	  3825	   124	        "stage notes quoted by another driver": (
  3845	  3826	   125	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
  3846	  3827	   126	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
  3847	  3828	   127	            "FAIL"),
  3848	  3829	   128	        "contradictory module digests": (
  3849	  3830	   129	            base.replace("GB202_R595_ATTEMPT_START level=1",
  3850	  3831	   130	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
  3851	  3832	   131	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
  3852	  3833	   132	        "FAIL split after G": (
  3853	  3834	   133	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
  3854	  3835	   134	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  3855	  3836	   135	        "FAIL split after GB20": (
  3856	  3837	   136	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
  3857	  3838	   137	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
  3858	  3839	   138	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  3859	  3840	   139	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  3860	  3841	   140	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  3861	  3842	   141	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  3862	  3843	   142	        "stage records moved before START (replay only after)": (
  3863	  3844	   143	            stale_stages(base), "FAIL"),
  3864	  3845	   144	        "full-width domain digits in the BDF": (
  3865	  3846	   145	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
  3866	  3847	   146	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
  3867	  3848	   147	        "live stages before START, replay duplicated after CONFIG_END": (
  3868	  3849	   148	            dup_replay(base), "FAIL"),
  3869	  3850	   149	        "boundary-mode: stage 2 before the kernel-log boundary": (
  3870	  3851	   150	            boundary_case(base, stage2_before=True), "FAIL"),
  3871	  3852	   151	        "boundary-mode: both stages after the kernel-log boundary": (
  3872	  3853	   152	            boundary_case(base, stage2_before=False), "PASS"),
  3873	  3854	   153	        "boundary-mode: boundary and stages only before OPEN_RC": (
  3874	  3855	   154	            boundary_live_only(base), "FAIL"),
  3875	  3856	   155	        "legacy: config moved before the live stages, replay deleted": (
  3876	  3857	   156	            legacy_single_copy(base), "FAIL"),
  3877	  3858	   157	        "boundary-mode: second boundary before START": (
  3878	  3859	   158	            "[    0.100000] nvrs-attempt-boundary\n" + boundary_case(base, stage2_before=False), "FAIL"),
  3879	  3860	   159	        "legacy: replay reversed (stage 3 before stage 2)": (reverse_replay(base), "FAIL"),
  3880	  3861	   160	    }
  3881	  3862	   161	    bad = 0
  3882	  3863	   162	    for name, case in cases.items():
  3883	  3864	   163	        text, want = case[0], case[1]
  3884	  3865	   164	        got = verdict(text, case[2] if len(case) > 2 else "0")
  3885	  3866	   165	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
  3886	  3867	   166	        bad += got != want
  3887	  3868	   167	    return 1 if bad else 0
  3888	  3869	   168	
  3889	  3870	   169	
  3890	  3871	   170	if __name__ == "__main__":
  3891	  3872	   171	    sys.exit(main())
  3892	  3873	
  3893	  3874	exec
  3894	  3875	/bin/bash -lc "rg -n 'GB202_R595|47530001|2bb1|panic|reboot:|0000:00:03.1' reports/blackwell-gb202-r595-attempt-4-serial.log | tail -65" in /mnt/6tb/nvdriver
  3895	  3876	 succeeded in 0ms:
  3896	  3877	/bin/bash: line 1: rg: command not found
  3897	  3878	
  3898	  3879	exec
  3899	  3880	/bin/bash -lc "rg -in '4753_?0001|0x4753_?000[2-9]' --glob '*.rs' | head -120" in /mnt/6tb/nvdriver
  3900	  3881	exec
  3901	  3882	/bin/bash -lc "rg -n 'CONFIG_READ_FAIL|BDF|panic|error note' reports/codex-review-r595-round36.md | cut -c1-300 | tail -24" in /mnt/6tb/nvdriver
  3902	  3883	 succeeded in 0ms:
  3903	  3884	/bin/bash: line 1: rg: command not found
  3904	  3885	
  3905	  3886	 succeeded in 0ms:
  3906	  3887	/bin/bash: line 1: rg: command not found
  3907	  3888	
  3908	  3889	exec
  3909	  3890	/bin/bash -lc 'ls reports/blackwell-gb202-r595-attempt* | head -50' in /mnt/6tb/nvdriver
  3910	  3891	exec
  3911	  3892	/bin/bash -lc "grep -nE 'GB202_R595|47530001|2bb1|panic|reboot:|0000:00:03.1' reports/blackwell-gb202-r595-attempt-4-serial.log | tail -65" in /mnt/6tb/nvdriver
  3912	  3893	 succeeded in 0ms:
  3913	  3894	reports/blackwell-gb202-r595-attempt-1-analysis.md
  3914	  3895	reports/blackwell-gb202-r595-attempt-1-serial.log
  3915	  3896	reports/blackwell-gb202-r595-attempt-2-analysis.md
  3916	  3897	reports/blackwell-gb202-r595-attempt-2-serial.log
  3917	  3898	reports/blackwell-gb202-r595-attempt-3-analysis.md
  3918	  3899	reports/blackwell-gb202-r595-attempt-3-serial.log
  3919	  3900	reports/blackwell-gb202-r595-attempt-4-analysis.md
  3920	  3901	reports/blackwell-gb202-r595-attempt-4-serial.log
  3921	  3902	reports/blackwell-gb202-r595-attempt-serial.log
  3922	  3903	reports/blackwell-gb202-r595-attempt1-serial.log
  3923	  3904	
  3924	  3905	 succeeded in 0ms:
  3925	  3906	2:[    0.000000] Command line: console=ttyS0 panic=-1
  3926	  3907	110:[    0.014209] Kernel command line: console=ttyS0 panic=-1
  3927	  3908	253:[    0.180161] pci 0000:00:03.0: [10de:2bb1] type 00 class 0x030000 conventional PCI endpoint
  3928	  3909	439:GB202_R595_ATTEMPT_START level=1
  3929	  3910	446:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  3930	  3911	452:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  3931	  3912	459:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  3932	  3913	460:GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  3933	  3914	462:GB202_R595_CONFIG_BEGIN
  3934	  3915	476:GB202_R595_CONFIG_END
  3935	  3916	478:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  3936	  3917	484:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  3937	  3918	491:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  3938	  3919	493:GB202_R595_ATTEMPT_PASS
  3939	  3920	495:[    4.950887] reboot: Power down
  3940	  3921	
  3941	  3922	exec
  3942	  3923	/bin/bash -lc "git grep -inE '4753_?0001|0x4753_?000[2-9]' -- '*.rs' | head -120" in /mnt/6tb/nvdriver
  3943	  3924	 succeeded in 0ms:
  3944	  3925	src/nvidia/kernel/gsp_bringup.rs:77:const NOTE_GSP_STAGE: u32 = 0x4753_0001;
  3945	  3926	src/nvidia/kernel/gsp_bringup.rs:78:const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
  3946	  3927	src/nvidia/kernel/gsp_bringup.rs:79:const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
  3947	  3928	src/nvidia/kernel/gsp_bringup.rs:80:const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
  3948	  3929	src/nvidia/kernel/gsp_bringup.rs:81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
  3949	  3930	src/nvidia/kernel/gsp_bringup.rs:83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
  3950	  3931	src/nvidia/kernel/gsp_bringup.rs:2685:const NOTE_R595_EXIT: u32 = 0x4753_0007;
  3951	  3932	src/nvidia/kernel/gsp_bringup.rs:2688:const NOTE_R595_FLUSH: u32 = 0x4753_0008;
  3952	  3933	
  3953	  3934	exec
  3954	  3935	/bin/bash -lc "grep -nE '4753|stage|failed' reports/blackwell-gb202-r595-attempt-3-analysis.md | head -45" in /mnt/6tb/nvdriver
  3955	  3936	exec
  3956	  3937	/bin/bash -lc "grep -nE 'NOTE_GSP_STAGE|NOTE_R595_EXIT|NOTE_GSP_UNLOAD|NOTE_GSP_FW_STATUS' src/nvidia/kernel/gsp_bringup.rs | tail -60" in /mnt/6tb/nvdriver
  3957	  3938	 succeeded in 0ms:
  3958	  3939	24:| Exit | `47530007 00050005` (boot phase, −EIO), `dead0001` (parked) | same |
  3959	  3940	
  3960	  3941	 succeeded in 0ms:
  3961	  3942	77:const NOTE_GSP_STAGE: u32 = 0x4753_0001;
  3962	  3943	79:const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
  3963	  3944	81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
  3964	  3945	83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
  3965	  3946	1451:        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  3966	  3947	1461:                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3967	  3948	1463:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  3968	  3949	1511:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  3969	  3950	2217:    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
  3970	  3951	2656:/// `NOTE_R595_EXIT`: 0 on success, else `phase << 16 | -errno`. Phase 0 is the R595 entry
  3971	  3952	2664:    unsafe { nv_rs_bringup_note(pci, NOTE_R595_EXIT, v) };
  3972	  3953	2667:/// Where a `gsp_abi=595` boot was when it returned (`NOTE_R595_EXIT` bits 16..).
  3973	  3954	2685:const NOTE_R595_EXIT: u32 = 0x4753_0007;
  3974	  3955	2879:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  3975	  3956	3025:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  3976	  3957	3051:                NOTE_GSP_UNLOAD,
  3977	  3958	3059:                NOTE_GSP_UNLOAD_STATE,
  3978	  3959	3069:            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  3979	  3960	3101:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  3980	  3961	3105:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  3981	  3962	3125:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3982	  3963	3133:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0007) };
  3983	  3964	3152:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  3984	  3965	3154:                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3985	  3966	3170:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3986	  3967	3172:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  3987	  3968	3246:        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
  3988	  3969	3288:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
  3989	  3970	3292:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
  3990	  3971	3403:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  3991	  3972	3424:            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  3992	  3973	
  3993	  3974	exec
  3994	  3975	/bin/bash -lc "sed -n '246,274p;436,496p' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
  3995	  3976	 succeeded in 0ms:
  3996	  3977	[    0.178544] pci 0000:00:02.0: [8086:10d3] type 00 class 0x020000 PCIe Root Complex Integrated Endpoint
  3997	  3978	[    0.179493] pci 0000:00:02.0: BAR 0 [mem 0xfc100000-0xfc11ffff]
  3998	  3979	[    0.179498] pci 0000:00:02.0: BAR 1 [mem 0xfc120000-0xfc13ffff]
  3999	  3980	[    0.179505] pci 0000:00:02.0: BAR 2 [io  0xc0c0-0xc0df]
  4000	  3981	[    0.179509] pci 0000:00:02.0: BAR 3 [mem 0xfc150000-0xfc153fff]
  4001	  3982	[    0.179527] pci 0000:00:02.0: ROM [mem 0xfc000000-0xfc07ffff pref]
  4002	  3983	[    0.179561] pci 0000:00:02.0: enabling Extended Tags
  4003	  3984	[    0.180161] pci 0000:00:03.0: [10de:2bb1] type 00 class 0x030000 conventional PCI endpoint
  4004	  3985	[    0.181640] pci 0000:00:03.0: BAR 0 [mem 0xf8000000-0xfbffffff]
  4005	  3986	[    0.181654] pci 0000:00:03.0: BAR 1 [mem 0xe0000000000-0xe1fffffffff 64bit pref]
  4006	  3987	[    0.181668] pci 0000:00:03.0: BAR 3 [mem 0xe2000000000-0xe2001ffffff 64bit pref]
  4007	  3988	[    0.181672] pci 0000:00:03.0: BAR 5 [io  0xc000-0xc07f]
  4008	  3989	[    0.181679] pci 0000:00:03.0: ROM [mem 0xfc080000-0xfc0fffff pref]
  4009	  3990	[    0.181712] pci 0000:00:03.0: Enabling HDA controller
  4010	  3991	[    0.181750] pci 0000:00:03.0: Video device with shadowed ROM at [mem 0x000c0000-0x000dffff]
  4011	  3992	[    0.182170] pci 0000:00:04.0: [10de:22e8] type 00 class 0x040300 PCIe Root Complex Integrated Endpoint
  4012	  3993	[    0.182796] pci 0000:00:04.0: BAR 0 [mem 0xfc154000-0xfc157fff]
  4013	  3994	[    0.187891] pci 0000:00:1f.0: [8086:2918] type 00 class 0x060100 conventional PCI endpoint
  4014	  3995	[    0.188188] pci 0000:00:1f.0: quirk: [io  0x0600-0x067f] claimed by ICH6 ACPI/GPIO/TCO
  4015	  3996	[    0.188364] pci 0000:00:1f.2: [8086:2922] type 00 class 0x010601 conventional PCI endpoint
  4016	  3997	[    0.188877] pci 0000:00:1f.2: BAR 4 [io  0xc0e0-0xc0ff]
  4017	  3998	[    0.188882] pci 0000:00:1f.2: BAR 5 [mem 0xfc159000-0xfc159fff]
  4018	  3999	[    0.189173] pci 0000:00:1f.3: [8086:2930] type 00 class 0x0c0500 conventional PCI endpoint
  4019	  4000	[    0.189819] pci 0000:00:1f.3: BAR 4 [io  0x0700-0x073f]
  4020	  4001	[    0.193072] ACPI: PCI: Interrupt link LNKA configured for IRQ 10
  4021	  4002	[    0.193215] ACPI: PCI: Interrupt link LNKB configured for IRQ 10
  4022	  4003	[    0.193347] ACPI: PCI: Interrupt link LNKC configured for IRQ 11
  4023	  4004	[    0.193463] ACPI: PCI: Interrupt link LNKD configured for IRQ 11
  4024	  4005	[    0.193617] ACPI: PCI: Interrupt link LNKE configured for IRQ 10
  4025	  4006	[    0.435860] Freeing unused kernel image (rodata/data gap) memory: 1712K
  4026	  4007	[    0.441195] x86/mm: Checked W+X mappings: passed, no W+X pages found.
  4027	  4008	[    0.441200] Run /init as init process
  4028	  4009	GB202_R595_ATTEMPT_START level=1
  4029	  4010	[    0.446800] nvidia_rs: loading out-of-tree module taints kernel.
  4030	  4011	[    0.446807] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
  4031	  4012	[    0.449488] ACPI: \_SB_.GSIH: Enabled at IRQ 23
  4032	  4013	[    0.449570] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
  4033	  4014	[    0.449594] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
  4034	  4015	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  4035	  4016	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  4036	  4017	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  4037	  4018	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  4038	  4019	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  4039	  4020	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  4040	  4021	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  4041	  4022	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  4042	  4023	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  4043	  4024	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  4044	  4025	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  4045	  4026	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  4046	  4027	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  4047	  4028	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  4048	  4029	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  4049	  4030	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  4050	  4031	RC=0
  4051	  4032	GB202_R595_CONFIG_BEGIN
  4052	  4033	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
  4053	  4034	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
  4054	  4035	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
  4055	  4036	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
  4056	  4037	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
  4057	  4038	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  4058	  4039	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
  4059	  4040	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
  4060	  4041	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
  4061	  4042	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
  4062	  4043	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  4063	  4044	*
  4064	  4045	00000100
  4065	  4046	GB202_R595_CONFIG_END
  4066	  4047	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  4067	  4048	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  4068	  4049	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  4069	  4050	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  4070	  4051	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  4071	  4052	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  4072	  4053	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  4073	  4054	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  4074	  4055	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  4075	  4056	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  4076	  4057	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  4077	  4058	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  4078	  4059	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  4079	  4060	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  4080	  4061	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  4081	  4062	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  4082	  4063	GB202_R595_ATTEMPT_PASS
  4083	  4064	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
  4084	  4065	[    4.950887] reboot: Power down
  4085	  4066	
  4086	  4067	exec
  4087	  4068	/bin/bash -lc 'for f in reports/codex-review-r595-round{32,33,34,35}.md; do tail -9 "$f"; done' in /mnt/6tb/nvdriver
  4088	  4069	 succeeded in 0ms:
  4089	  4070	|---|---|---|---|
  4090	  4071	| High | **A FAIL still scores PASS.** I appended `GB202_R595_ATTEMPT_FAIL` to the printk interrupting attempt 4’s open result. The repair erased the literal FAIL before counting markers. A second `OPEN_RC=1` split immediately after `GB202_` also escaped detection. | [repair and count:211](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:211), [serial split:460](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:460) | Preserve every raw marker. Rejoin only an unambiguous split around a recognized printk, and reject unresolved marker fragments. |
  4091	  4072	| High | **Stale evidence still scores PASS.** A fixture with its only open result and PASS **before** START passed when stage 2 and 3 followed START. Another passed with both `nvidia_rs` notes quoted inside another driver’s messages. Genuine notes on different BDFs were rejected. | [open and verdict:223](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:223), [note matching:231](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:231) | Require a complete START record, then the open result, then PASS. Match complete timestamped `nvidia_rs` records on one BDF between START and PASS. |
  4092	  4073	| Medium | **The optional digest check accepts contradictory evidence.** A matching digest followed by a different digest scored PASS with `module_digest_checked=true`. A malformed digest also passed. | [guest emitter:43](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:43), [digest check:240](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:240), [reported status:249](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:249) | Allow an absent marker for legacy logs. If present, require exactly one valid in-attempt digest and a matching archive digest before reporting it checked. |
  4093	  4074	| High | **The boot Release order is corrected, but DMA drain remains unverified.** A failed BME clear emits `dead0004` and parks. After a successful clear, the flush-touched path waits 1 ms, verifies `0/0`, then retires. The wait supplies no completion evidence for earlier DMA. | [BME readback:289](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:289), [clear and park:3121](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3121), [delay and restore:3137](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3137), [retire:3153](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3153) | Establish a documented drain guarantee covering outstanding DMA before retargeting or freeing memory. Park if quiescence cannot be established. |
  4094	  4075	| Medium | **Live-session Release bypasses the fix.** It retires immediately after a confirmed halt, skipping BME clear, drain and flush restoration. The live-session gate is disabled, so this path did not affect attempt 4. | [live Release:1457](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1457), [disabled gate:2332](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2332) | Route both Release paths through the same checked teardown before enabling live sessions. |
  4095	  4076	| Info | **The root-cause qualification is supported.** The report identifies the flush pair as the leading explanation for attempts 2–3, acknowledges the DMA-layout change and names the missing firmware evidence. Offline rescoring with QEMU rc 0 returned FAIL for attempts 1–3 and PASS for attempt 4. | [attribution:41](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:41), [evidence limits:52](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:52) | None. |
  4096	  4077	
  4097	  4078	OPEN
  4098	  4079	|---|---|---|---|
  4099	  4080	| High | **A split FAIL still scores PASS.** All eight round-32 fixtures gave their expected verdicts. But inserting one complete note after `GB20` in an extra `GB202_R595_ATTEMPT_FAIL` hid the FAIL. Neither resulting line contains `GB202`. Splits after `G`, `GB`, and `GB2` also passed. | [vfio_gb202_plan.py:227](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:227), [vfio_gb202_plan.py:237](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:237) | Recognize splits at every boundary inside a marker. Reconstruct and count the marker when unambiguous, and reject ambiguous fragments. |
  4100	  4081	| High | **Stage 3 can come after PASS.** A complete PASS marker immediately followed by the only stage-3 note and a newline scored PASS. Repair accepted an empty marker remainder and moved the note before PASS. Separately, stage 3 then stage 2, repeated in the same order by `dmesg`, scored PASS despite the reversed event timestamps. | [vfio_gb202_plan.py:229](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:229), [vfio_gb202_plan.py:265](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:265), [guest replay:62](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:62) | Require a proper marker prefix and nonempty remainder. Verify stage order within one chronological stream and validate the BDF fields; `0000:00:ff.9` also passed. |
  4101	  4082	| High | **Explicit guest failures score PASS.** Adding any one of `NO_GPU`, `NO_NODE`, or `INSMOD_FAIL` to a passing log still yielded PASS. Each selects a guest branch that leaves the verdict at FAIL. The optional digest checks behaved as requested. | [vfio_gb202_plan.py:206](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:206), [vfio_gb202_plan.py:244](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:244), [guest branches:49](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:49) | Treat those three markers as terminal failures wherever they appear. |
  4102	  4083	| High | **BME readback plus Transactions Pending does not establish a general DMA drain.** `0x68[21]` is the expected TP bit here. A physical config-read completion orders earlier writes from the same requester in the same traffic class. The relaxed-ordering exception concerns the **completion’s** RO bit; RO on an earlier write alone does not defeat that readback. The code establishes no traffic-class bound. TP covers outstanding non-posted requests. A guest read served entirely from emulated config produces no endpoint completion. QEMU 10.2.1 and Linux VFIO normally forward the relevant BME and TP bits on this PF path. | [pci_adapter.c:290](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:290), [pci_adapter.c:310](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:310), [guest config:469](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:469), [PCIe §§2.4–2.5](https://studylib.net/doc/28952562/pci-sig.-pci-express-base-specification--revision-6.0--ve...), [QEMU config reads](https://github.com/qemu/qemu/blob/v10.2.1/hw/vfio/pci.c#L1290-L1318), [VFIO register masks](https://github.com/torvalds/linux/blob/v7.0/drivers/vfio/pci/vfio_pci_config.c#L625-L638) | Establish that all relevant writes use the ordered path and that the fence reaches hardware, or use a documented GB20x drain covering those writes. Park while either condition is unverified. |
  4103	  4084	| High, conditional | **The drain covers function `.0` only.** HDA `01:00.1` is a separate requester. It matters if it can address the retiring buffers. Likewise, if ATS/PRI is active, TP clear alone establishes neither device translation-cache invalidation nor completion of outstanding page-request handling. The review found no evidence that HDA touched these buffers or that PRI was active. | [both assigned functions:3](/mnt/6tb/nvdriver/run-attempt.sh:3), [GPU DMA allocation:2731](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2731), [single-function poll:310](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:310), [PCIe ch. 10](https://studylib.net/doc/28952562/pci-sig.-pci-express-base-specification--revision-6.0--ve...) | Establish exclusive buffer use by `.0` and the ATS/PRI state for this path. Where applicable, quiesce shared users and complete translation invalidation and page-request teardown before reuse. |
  4104	  4085	| Medium | **The 100 ms deadline is not enforced.** The boot path correctly parks with `dead0007` on poll error before flush restore or retirement. But each 10–20 µs sleep advances the counter by exactly 10 µs, and a late clear is accepted before the timeout check. | [pci_adapter.c:315](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:315), [park:3132](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3132), [restore:3147](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3147), [retire:3162](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3162) | Use a monotonic deadline and park if idle was not observed by expiry. |
  4105	  4086	
  4106	  4087	OPEN
  4107	  4088	| Severity | Finding | Evidence (file:line) | Fix |
  4108	  4089	|---|---|---|---|
  4109	  4090	| High | **Stale stage records score PASS.** I moved both stages before START and left only their identical `dmesg` replay between START and PASS. The timestamps still compare in order, so the scorer accepts an attempt with no fresh stage events. | [Scorer:269](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:269), [guest replay:65](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:65) | Capture a kernel-log sequence boundary at START and use only newer records for the guest verdict and scorer. |
  4110	  4091	| Medium | **An invalid BDF scores PASS.** Replacing the domain with four full-width zeros (`００００:00:03.0`) still passed. Conversely, valid ASCII domain `000a` failed. | [Note grammar:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [BDF check:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275) | Use `[0-9a-f]{4}` for the domain and `[0-7]` for the function. |
  4111	  4092	| Medium | **A late clear can still succeed.** `sampled` is taken before the PCI config read. A read begun at 99 ms that returns clear at 101 ms passes the 100 ms deadline. The mock advances time only during sleep. | [Poll:313](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:313), [success check:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [mock clock:31](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:31) | Sample time immediately after the read. Add a mock read that crosses the deadline and must return `-EBUSY`. |
  4112	  4093	| High | **The DMA argument is conditional, but its premises remain unverified for this setup.** The capture establishes a 256-byte guest config view. Physical ATS/PRI state and the traffic class of the GPU’s posted writes remain unverified. Both functions share a VFIO group, so an unbound HDA driver alone does not establish DMA isolation. Attempt 4 also predates the drain. | [Drain claim:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [config length:475](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:475), [group membership:28](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:28), [VFIO group semantics](https://www.kernel.org/doc/html/latest/driver-api/vfio.html) | State TC0, HDA quiescence, and physical ATS/PRI state as assumptions until supported by endpoint and host evidence. |
  4113	  4094	| Verified | All 12 fixtures returned their expected verdicts in memory. All three terminal failure markers failed individually. Repair requires the full prefix and a nonempty remainder, and the guest sets `dmesg -n 1` before START. | [Fixtures:35](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:35), [repair:227](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:227), [terminal markers:248](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:248), [guest init:43](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:43) | None for these checks. |
  4114	  4095	
  4115	  4096	OPEN
  4116	  4097	| Severity | Finding | Evidence (file:line) | Fix |
  4117	  4098	|---|---|---|---|
  4118	  4099	| High | **Legacy false PASS.** I moved both live stage records before START and duplicated their replay after CONFIG_END. The scorer counted two copies of each stage even though neither appeared live during the attempt. | [vfio_gb202_plan.py:291](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:291), [test_vfio_score.py:32](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:32) | Require each stage once between START and OPEN_RC and again with the identical timestamp and BDF between CONFIG_END and PASS. Add the duplicate-replay fixture. |
  4119	  4100	| High | **Uptime false PASS.** A pre-START stage 2 at `3.660162`, replayed after `START_UPTIME=3.66`, scored PASS with a fresh stage 3. A sample taken at `3.669` prints `3.66`, so the comparison accepts evidence older than the sample. | [build_gb202_initramfs.sh:48](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:48), [vfio_gb202_plan.py:290](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:290), [Linux uptime formatter](https://raw.githubusercontent.com/torvalds/linux/master/fs/proc/uptime.c) | Emit a boundary record into the kernel log before `insmod` and require both stages to follow it in the replay. |
  4120	  4101	| Verified | All 14 scorer fixtures returned their expected verdicts. ASCII `000a:00:03.7` passed. A full-width domain, a full-width function digit, and function `8` each failed. | [vfio_gb202_plan.py:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [test_vfio_score.py:83](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:83) | None. |
  4121	  4102	| Verified | The PCI poll samples time after the config read. All 103 host fixture checks passed, including clear (`0`), stuck (`-EBUSY`), late clear (`-EBUSY`), and read error (`-EIO`). | [pci_adapter.c:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [pci-fixtures.c:76](/mnt/6tb/nvdriver/src/nvidia/kernel/pci-fixtures.c:76), [pci_mock.h:73](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:73) | None. |
  4122	  4103	| Verified | The report identifies TC0, HDA quiescence, and disabled physical ATS/PRI as assumptions. It also states that attempt 4 predates the drain. | [attempt-4-analysis.md:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [attempt-4-analysis.md:104](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:104) | None. |
  4123	  4104	
  4124	  4105	OPEN
  4125	  4106	
  4126	  4107	exec
  4127	  4108	/bin/bash -lc "grep -nE 'GB202_R595|4753000[157]' reports/blackwell-gb202-r595-attempt-3-serial.log | tail -40; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3044,3084p'" in /mnt/6tb/nvdriver
  4128	  4109	 succeeded in 0ms:
  4129	  4110	438:GB202_R595_ATTEMPT_START level=1
  4130	  4111	445:[    0.442587] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  4131	  4112	447:[    3.664144] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  4132	  4113	452:GB202_R595_OPEN_RC=1
  4133	  4114	457:[    0.442587] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  4134	  4115	459:[    3.664144] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  4135	  4116	585:[    4.475128] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  4136	  4117	586:[    4.475129] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
  4137	  4118	595:[    4.475128] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  4138	  4119	596:[    4.475129] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
  4139	  4120	597:GB202_R595_ATTEMPT_FAIL
  4140	  4121	  3044	            r595_latch_recovery(gpu_id);
  4141	  4122	  3045	        }
  4142	  4123	  3046	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  4143	  4124	  3047	        // the suspend / HALTED observations (bit 1 / bit 0).
  4144	  4125	  3048	        unsafe {
  4145	  4126	  3049	            nv_rs_bringup_note(
  4146	  4127	  3050	                pci,
  4147	  4128	  3051	                NOTE_GSP_UNLOAD,
  4148	  4129	  3052	                match unloaded.status {
  4149	  4130	  3053	                    Ok(()) => 0,
  4150	  4131	  3054	                    Err(s) => 0x8000_0000 | s.0,
  4151	  4132	  3055	                },
  4152	  4133	  3056	            );
  4153	  4134	  3057	            nv_rs_bringup_note(
  4154	  4135	  3058	                pci,
  4155	  4136	  3059	                NOTE_GSP_UNLOAD_STATE,
  4156	  4137	  3060	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  4157	  4138	  3061	            );
  4158	  4139	  3062	        }
  4159	  4140	  3063	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  4160	  4141	  3064	        // follows does not replace it.
  4161	  4142	  3065	        post_init.map_err(status_errno)?;
  4162	  4143	  3066	        unloaded.status.map_err(status_errno)?;
  4163	  4144	  3067	        unsafe {
  4164	  4145	  3068	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  4165	  4146	  3069	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  4166	  4147	  3070	        }
  4167	  4148	  3071	        Ok(())
  4168	  4149	  3072	    })();
  4169	  4150	  3073	
  4170	  4151	  3074	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  4171	  4152	  3075	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  4172	  4153	  3076	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  4173	  4154	  3077	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  4174	  4155	  3078	    if let (Some(rpc), Ok(())) = (keep, &res) {
  4175	  4156	  3079	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  4176	  4157	  3080	        return Ok(());
  4177	  4158	  3081	    }
  4178	  4159	  3082	    if res.is_ok() {
  4179	  4160	  3083	        *phase = R595Phase::Teardown;
  4180	  4161	  3084	    }
  4181	  4162	
  4182	  4163	exec
  4183	  4164	/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3024,3048p;3082,3190p'; ls target/vm-gb202/module.sha256" in /mnt/6tb/nvdriver
  4184	  4165	 succeeded in 0ms:
  4185	  4166	  3024	            keep = Some(rpc);
  4186	  4167	  3025	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  4187	  4168	  3026	            return Ok(());
  4188	  4169	  3027	        }
  4189	  4170	  3028	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  4190	  4171	  3029	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  4191	  4172	  3030	        // awaited. A clean halt lets the buffers go back.
  4192	  4173	  3031	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  4193	  4174	  3032	            &mut host,
  4194	  4175	  3033	            &mut state.r595_q,
  4195	  4176	  3034	            &mut mem,
  4196	  4177	  3035	            &mut state.r595_elem,
  4197	  4178	  3036	            &mut rpc,
  4198	  4179	  3037	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  4199	  4180	  3038	        );
  4200	  4181	  3039	        halted = unloaded.halted;
  4201	  4182	  3040	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  4202	  4183	  3041	        // halt still lets the buffers go, but the reset requirement must outlive them.
  4203	  4184	  3042	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  4204	  4185	  3043	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  4205	  4186	  3044	            r595_latch_recovery(gpu_id);
  4206	  4187	  3045	        }
  4207	  4188	  3046	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  4208	  4189	  3047	        // the suspend / HALTED observations (bit 1 / bit 0).
  4209	  4190	  3048	        unsafe {
  4210	  4191	  3082	    if res.is_ok() {
  4211	  4192	  3083	        *phase = R595Phase::Teardown;
  4212	  4193	  3084	    }
  4213	  4194	  3085	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  4214	  4195	  3086	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  4215	  4196	  3087	    // stock attempts it and only logs a failure.
  4216	  4197	  3088	    if clock_boost {
  4217	  4198	  3089	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  4218	  4199	  3090	            let mut host = R595Host {
  4219	  4200	  3091	                regs: &mut guard,
  4220	  4201	  3092	                reg_save_area: [0; 8],
  4221	  4202	  3093	            };
  4222	  4203	  3094	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  4223	  4204	  3095	                &mut host,
  4224	  4205	  3096	                &mut ws.as_mut().r595_fsp_pkt,
  4225	  4206	  3097	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  4226	  4207	  3098	            )
  4227	  4208	  3099	            .is_err()
  4228	  4209	  3100	            {
  4229	  4210	  3101	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  4230	  4211	  3102	            }
  4231	  4212	  3103	        } else {
  4232	  4213	  3104	            // The register lock was not available: clock boost was left enabled.
  4233	  4214	  3105	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  4234	  4215	  3106	        }
  4235	  4216	  3107	    }
  4236	  4217	  3108	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  4237	  4218	  3109	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  4238	  4219	  3110	    let _ = touched;
  4239	  4220	  3111	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  4240	  4221	  3112	        cot_sent,
  4241	  4222	  3113	        halted,
  4242	  4223	  3114	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  4243	  4224	  3115	        cot_sent && !halted && stop_gsp_engine(lease, family),
  4244	  4225	  3116	    );
  4245	  4226	  3117	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  4246	  4227	  3118	        // Before anything the device might address is freed or retargeted, the function
  4247	  4228	  3119	        // stops mastering, verified by config readback (Codex rounds 17 and 31). A boot
  4248	  4229	  3120	        // that is torn down here (levels 1..8 keep no session) needs no mastering after,
  4249	  4230	  3121	        // and the next boot re-enables it. A failed clear parks everything.
  4250	  4231	  3122	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  4251	  4232	  3123	            // Mastering could not be confirmed off: never free what the device might still
  4252	  4233	  3124	            // address. Keep everything owned and require a reset (Codex round 18).
  4253	  4234	  3125	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4254	  4235	  3126	            park_r595(gpu_id, ws, dma, true);
  4255	  4236	  3127	            return Err(res.err().unwrap_or(-5));
  4256	  4237	  3128	        }
  4257	  4238	  3129	        // Drain evidence (Codex round 32): the BME readback's completion already pushed every
  4258	  4239	  3130	        // earlier posted write ahead of it; non-posted requests still in flight show as
  4259	  4240	  3131	        // Transactions Pending. Not idle within 100 ms: keep everything owned.
  4260	  4241	  3132	        if unsafe { nv_rs_pci_wait_no_pending(pci, 100_000) } != 0 {
  4261	  4242	  3133	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0007) };
  4262	  4243	  3134	            park_r595(gpu_id, ws, dma, true);
  4263	  4244	  3135	            return Err(res.err().unwrap_or(-5));
  4264	  4245	  3136	        }
  4265	  4246	  3137	        // The flush page is about to be freed: the FB hub must verifiably name nothing again
  4266	  4247	  3138	        // (the reset pair this boot was admitted with). Mastering is off and drained (above);
  4267	  4248	  3139	        // 1 ms more margin before the target changes.
  4268	  4249	  3140	        if flush_touched {
  4269	  4250	  3141	            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
  4270	  4251	  3142	                let mut host = R595Host {
  4271	  4252	  3143	                    regs: &mut guard,
  4272	  4253	  3144	                    reg_save_area: [0; 8],
  4273	  4254	  3145	                };
  4274	  4255	  3146	                nv_rs_core::gpu::gsp_sequencer::SequencerHost::delay_us(&mut host, 1000);
  4275	  4256	  3147	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
  4276	  4257	  3148	            });
  4277	  4258	  3149	            if restored != Some((0, 0)) {
  4278	  4259	  3150	                // The register may still name the page: keep it (and everything) owned, and
  4279	  4260	  3151	                // stop the function from mastering whatever an unload left running.
  4280	  4261	  3152	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  4281	  4262	  3153	                if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  4282	  4263	  3154	                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4283	  4264	  3155	                }
  4284	  4265	  3156	                park_r595(gpu_id, ws, dma, true);
  4285	  4266	  3157	                return Err(res.err().unwrap_or(-5));
  4286	  4267	  3158	            }
  4287	  4268	  3159	        }
  4288	  4269	  3160	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  4289	  4270	  3161	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  4290	  4271	  3162	        if !retire_r595(gpu_id, pci, ws, dma) {
  4291	  4272	  3163	            return Err(res.err().unwrap_or(-5));
  4292	  4273	  3164	        }
  4293	  4274	  3165	    } else {
  4294	  4275	  3166	        // The COT may have been published and the halt is unconfirmed: contain (no new
  4295	  4276	  3167	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  4296	  4277	  3168	        // BME clear is noted; the memory stays owned either way.
  4297	  4278	  3169	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  4298	  4279	  3170	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4299	  4280	  3171	        }
  4300	  4281	  3172	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  4301	  4282	  3173	        park_r595(gpu_id, ws, dma, true);
  4302	  4283	  3174	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  4303	  4284	  3175	        return Err(res.err().unwrap_or(-5));
  4304	  4285	  3176	    }
  4305	  4286	  3177	    match res {
  4306	  4287	  3178	        // Without a live R595 session the boot was torn down again.
  4307	  4288	  3179	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  4308	  4289	  3180	        other => other,
  4309	  4290	  3181	    }
  4310	  4291	  3182	}
  4311	  4292	  3183	
  4312	  4293	  3184	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  4313	  4294	  3185	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
  4314	  4295	  3186	/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
  4315	  4296	  3187	/// at boot entry under the R595 boot claim.
  4316	  4297	  3188	#[inline(never)]
  4317	  4298	  3189	fn install_r595_session(
  4318	  4299	  3190	    gpu_id: u32,
  4319	  4300	target/vm-gb202/module.sha256
  4320	  4301	
  4321	  4302	exec
  4322	  4303	/bin/bash -lc "git grep -inE 'config_read_fail|diagnostic.only|optional config' -- 'reports/*analysis.md' 'tools/blackwell/*' | head -35; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2652,2688p'" in /mnt/6tb/nvdriver
  4323	  4304	 succeeded in 0ms:
  4324	  4305	  2652	    note_r595_exit(lease.pci_token(), phase as u32, r);
  4325	  4306	  2653	    r
  4326	  4307	  2654	}
  4327	  4308	  2655	
  4328	  4309	  2656	/// `NOTE_R595_EXIT`: 0 on success, else `phase << 16 | -errno`. Phase 0 is the R595 entry
  4329	  4310	  2657	/// before `boot_gsp_rm_r595` (bootstrap availability, boot claim, recovery latch,
  4330	  4311	  2658	/// firmware request).
  4331	  4312	  2659	fn note_r595_exit(pci: *mut c_void, phase: u32, r: Result<(), i32>) {
  4332	  4313	  2660	    let v = match r {
  4333	  4314	  2661	        Ok(()) => 0,
  4334	  4315	  2662	        Err(e) => (phase << 16) | (e.unsigned_abs() & 0xffff),
  4335	  4316	  2663	    };
  4336	  4317	  2664	    unsafe { nv_rs_bringup_note(pci, NOTE_R595_EXIT, v) };
  4337	  4318	  2665	}
  4338	  4319	  2666	
  4339	  4320	  2667	/// Where a `gsp_abi=595` boot was when it returned (`NOTE_R595_EXIT` bits 16..).
  4340	  4321	  2668	#[derive(Clone, Copy)]
  4341	  4322	  2669	#[repr(u32)]
  4342	  4323	  2670	enum R595Phase {
  4343	  4324	  2671	    /// Bootstrap availability, recovery latch, park/live-slot admission.
  4344	  4325	  2672	    Admission = 1,
  4345	  4326	  2673	    /// Workspace/DMA allocation and staging (`prepare_r595_*`).
  4346	  4327	  2674	    Prepare = 2,
  4347	  4328	  2675	    /// Read-only pre-boot checks (GFW boot, fuse, CC).
  4348	  4329	  2676	    PreBootChecks = 3,
  4349	  4330	  2677	    /// `pci_set_master`.
  4350	  4331	  2678	    BusMaster = 4,
  4351	  4332	  2679	    /// Clock boost, WPR2, FB size, FSP/COT, INIT_DONE, post-init RPCs and unload.
  4352	  4333	  2680	    Boot = 5,
  4353	  4334	  2681	    /// Teardown: clock-boost disable, release or park.
  4354	  4335	  2682	    Teardown = 6,
  4355	  4336	  2683	}
  4356	  4337	  2684	
  4357	  4338	  2685	const NOTE_R595_EXIT: u32 = 0x4753_0007;
  4358	  4339	  2686	/// FB hub sysmem flush: the pair at admission (0x08 LO, 0x09 HI, must be 0/0) and the
  4359	  4340	  2687	/// readback after programming (0x0a LO, 0x0b HI).
  4360	  4341	  2688	const NOTE_R595_FLUSH: u32 = 0x4753_0008;
  4361	  4342	
  4362	  4343	exec
  4363	  4344	/bin/bash -lc "python3 -B - <<'PY'
  4364	  4345	import contextlib, io, json, re, runpy
  4365	  4346	from pathlib import Path
  4366	  4347	from unittest.mock import Mock
  4367	  4348	t = runpy.run_path('tools/blackwell/test_vfio_score.py')
  4368	  4349	score = runpy.run_path(str(t['PLAN']))['score']
  4369	  4350	def verdict(s, rc='0'):
  4370	  4351	    def f(text):
  4371	  4352	        p = Mock(spec=Path)
  4372	  4353	        p.is_file.return_value = True
  4373	  4354	        p.read_text.return_value = text
  4374	  4355	        return p
  4375	  4356	    with contextlib.redirect_stdout(io.StringIO()) as out:
  4376	  4357	        code = score(f(s), f(rc))
  4377	  4358	    j = json.loads(out.getvalue())
  4378	  4359	    assert code == int(j['verdict'] == 'FAIL')
  4379	  4360	    return j['verdict']
  4380	  4361	t['main'].__globals__['verdict'] = verdict
  4381	  4362	with contextlib.redirect_stdout(io.StringIO()) as out:
  4382	  4363	    assert t['main']() == 0
  4383	  4364	print('regressions', len(out.getvalue().splitlines()))
  4384	  4365	base = t['PASS_LOG'].read_text()
  4385	  4366	modern = t['boundary_case'](base, False)
  4386	  4367	start = 'GB202_R595_ATTEMPT_START level=1'
  4387	  4368	digest = Path('target/vm-gb202/module.sha256').read_text().strip()
  4388	  4369	modern = modern.replace(start, start+'\\nGB202_R595_MODULE_SHA256='+digest)
  4389	  4370	for name,s in [('legacy',base),('boundary',modern)]:
  4390	  4371	    variants = {}
  4391	  4372	    variants['nonzero teardown exit'] = s.replace('47530007 00000000','47530007 00060005')
  4392	  4373	    variants['HDA stages'] = re.sub(r'00:03\\.0(?=: bringup note 47530001 0000000[23])','00:04.0',s)
  4393	  4374	    variants['crossed config delimiters'] = s.replace('GB202_R595_CONFIG_END\\n','').replace('GB202_R595_CONFIG_BEGIN','GB202_R595_CONFIG_END\\nGB202_R595_CONFIG_BEGIN').replace('GB202_R595_ATTEMPT_PASS','GB202_R595_ATTEMPT_PASS\\nGB202_R595_CONFIG_END')
  4394	  4375	    if name == 'legacy':
  4395	  4376	        old = s.replace('3.660162]','0.400001]').replace('4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001','0.400002] nvidia_rs 0000:00:03.0: bringup note 47530001')
  4396	  4377	        records = [l for l in old.splitlines() if l.endswith(('47530001 00000002','47530001 00000003'))][:2]
  4397	  4378	        variants['pre-init stages copied in both windows'] = old.replace('[    0.435860]', '\\n'.join(records)+'\\n[    0.435860]',1)
  4398	  4379	    if name == 'boundary':
  4399	  4380	        variants['damaged boundary downgrade'] = s.replace('[    0.440000] nvrs-attempt-boundary','[    4.940000] nvrs-attempt-boundary [truncated]')
  4400	  4381	        variants['unchanged late complete boundary'] = s.replace('0.440000] nvrs-attempt-boundary','4.940000] nvrs-attempt-boundary')
  4401	  4382	    for k, v in variants.items():
  4402	  4383	        assert v "'!= s
  4403	  4384	        print(name,k,verdict(v))
  4404	  4385	PY' in /mnt/6tb/nvdriver
  4405	  4386	 succeeded in 0ms:
  4406	  4387	regressions 21
  4407	  4388	legacy nonzero teardown exit PASS
  4408	  4389	legacy HDA stages PASS
  4409	  4390	legacy crossed config delimiters PASS
  4410	  4391	legacy pre-init stages copied in both windows PASS
  4411	  4392	boundary nonzero teardown exit PASS
  4412	  4393	boundary HDA stages PASS
  4413	  4394	boundary crossed config delimiters PASS
  4414	  4395	boundary damaged boundary downgrade PASS
  4415	  4396	boundary unchanged late complete boundary FAIL
  4416	  4397	
  4417	  4398	codex
  4418	  4399	| Severity | Finding | Evidence (file:line) | Fix |
  4419	  4400	|---|---|---|---|
  4420	  4401	| High | **Both modes passed an explicit teardown failure.** Changing both copies of the driver’s exit note from `47530007 00000000` to `47530007 00060005` (teardown `-EIO`) still scored PASS. | [vfio_gb202_plan.py:293](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:293), [gsp_bringup.rs:2662](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2662), [gsp_bringup.rs:2682](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2682) | Reject a nonzero exit note for the attempted GPU even when stages 2 and 3 succeeded. |
  4421	  4402	| High | **Both modes passed with stages from the audio device.** Changing only the stage-2/3 BDF to `0000:00:04.0` left the actual GPU at `0000:00:03.0` with neither stage. | [vfio_gb202_plan.py:304](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:304), [GPU enumeration:253](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:253), [audio enumeration:262](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:262) | Match the pair to the guest BDF selected for `10de:2bb1`. |
  4422	  4403	| High | **A damaged boundary silently selected legacy mode.** A boundary timestamped `4.940000`, later than both stages, correctly scored FAIL. Appending ` [truncated]` to that line changed the verdict to PASS with the same stages and module digest. | [vfio_gb202_plan.py:271](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:271), [vfio_gb202_plan.py:320](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:320) | Reject malformed boundary records. Require a valid boundary for archives known to emit one. |
  4423	  4404	| High | **Legacy mode passed stages proven stale.** I placed the pair before `/init` at `0.400001` and `0.400002`, then repeated those exact records in both accepted windows. | [vfio_gb202_plan.py:322](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:322), [guest init timestamp:438](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:438) | Reject a legacy pair if either identical record already appeared before START. |
  4424	  4405	| Medium | **Both modes passed with the last `CONFIG_END` after PASS.** A stray `CONFIG_END` before `CONFIG_BEGIN` supplied the replay boundary while the actual config block was still open. | [vfio_gb202_plan.py:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275), [vfio_gb202_plan.py:279](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:279) | Require exactly one config block ordered `OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS`. |
  4425	  4406	| Verified | All 21 existing fixtures returned their expected verdicts in memory. | [test_vfio_score.py:107](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:107) | Add the counterexamples above. |
  4426	  4407	
  4427	  4408	OPEN
  4428	  4409	tokens used
  4429	  4410	47,871
  4430	  4411	| Severity | Finding | Evidence (file:line) | Fix |
  4431	  4412	|---|---|---|---|
  4432	  4413	| High | **Both modes passed an explicit teardown failure.** Changing both copies of the driver’s exit note from `47530007 00000000` to `47530007 00060005` (teardown `-EIO`) still scored PASS. | [vfio_gb202_plan.py:293](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:293), [gsp_bringup.rs:2662](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2662), [gsp_bringup.rs:2682](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2682) | Reject a nonzero exit note for the attempted GPU even when stages 2 and 3 succeeded. |
  4433	  4414	| High | **Both modes passed with stages from the audio device.** Changing only the stage-2/3 BDF to `0000:00:04.0` left the actual GPU at `0000:00:03.0` with neither stage. | [vfio_gb202_plan.py:304](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:304), [GPU enumeration:253](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:253), [audio enumeration:262](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:262) | Match the pair to the guest BDF selected for `10de:2bb1`. |
  4434	  4415	| High | **A damaged boundary silently selected legacy mode.** A boundary timestamped `4.940000`, later than both stages, correctly scored FAIL. Appending ` [truncated]` to that line changed the verdict to PASS with the same stages and module digest. | [vfio_gb202_plan.py:271](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:271), [vfio_gb202_plan.py:320](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:320) | Reject malformed boundary records. Require a valid boundary for archives known to emit one. |
  4435	  4416	| High | **Legacy mode passed stages proven stale.** I placed the pair before `/init` at `0.400001` and `0.400002`, then repeated those exact records in both accepted windows. | [vfio_gb202_plan.py:322](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:322), [guest init timestamp:438](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:438) | Reject a legacy pair if either identical record already appeared before START. |
  4436	  4417	| Medium | **Both modes passed with the last `CONFIG_END` after PASS.** A stray `CONFIG_END` before `CONFIG_BEGIN` supplied the replay boundary while the actual config block was still open. | [vfio_gb202_plan.py:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275), [vfio_gb202_plan.py:279](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:279) | Require exactly one config block ordered `OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS`. |
  4437	  4418	| Verified | All 21 existing fixtures returned their expected verdicts in memory. | [test_vfio_score.py:107](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:107) | Add the counterexamples above. |
  4438	  4419	
  4439	  4420	OPEN
  4440	  4421	
  4441	  4422	exec
  4442	  4423	/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh | tail -170' in /mnt/6tb/nvdriver
  4443	  4424	exec
  4444	  4425	/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | tail -110' in /mnt/6tb/nvdriver
  4445	  4426	 succeeded in 0ms:
  4446	  4427	   386	[    0.349189] input: AT Translated Set 2 keyboard as /devices/platform/i8042/serio0/input/input1
  4447	  4428	   387	[    0.349230] IPI shorthand broadcast: enabled
  4448	  4429	   388	[    0.350054] sched_clock: Marking stable (289001210, 60943709)->(354319988, -4375069)
  4449	  4430	   389	[    0.352703] registered taskstats version 1
  4450	  4431	   390	[    0.355075] Loading compiled-in X.509 certificates
  4451	  4432	   391	[    0.355342] Loaded X.509 cert 'Build time autogenerated kernel key: bc1de7c2f3460e237ee5eab5e5f0f3a3509765a0'
  4452	  4433	   392	[    0.355543] Loaded X.509 cert 'Canonical Ltd. Live Patch Signing 2025 Kmod: d541cef61dc7e793b7eb7e899970a2eef0b5dc8c'
  4453	  4434	   393	[    0.355746] Loaded X.509 cert 'Canonical Ltd. Live Patch Signing: 14df34d1a87cf37625abec039ef2bf521249b969'
  4454	  4435	   394	[    0.355956] Loaded X.509 cert 'Canonical Ltd. Kernel Module Signing 2025 Kmod: 4627603d2357a2a3f81006370894c221175893e9'
  4455	  4436	   395	[    0.356170] Loaded X.509 cert 'Canonical Ltd. Kernel Module Signing: 88f752e560a1e0737e31163a466ad7b70a850c19'
  4456	  4437	   396	[    0.356171] blacklist: Loading compiled-in revocation X.509 certificates
  4457	  4438	   397	[    0.356190] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing: 61482aa2830d0ab2ad5af10b7250da9033ddcef0'
  4458	  4439	   398	[    0.356208] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2017): 242ade75ac4a15e50d50c84b0d45ff3eae707a03'
  4459	  4440	   399	[    0.356223] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (ESM 2018): 365188c1d374d6b07c3c8f240f8ef722433d6a8b'
  4460	  4441	   400	[    0.356228] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2019): c0746fd6c5da3ae827864651ad66ae47fe24b3e8'
  4461	  4442	   401	[    0.356234] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v1): a8d54bbb3825cfb94fa13c9f8a594a195c107b8d'
  4462	  4443	   402	[    0.356238] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v2): 4cf046892d6fd3c9a5b03f98d845f90851dc6a8c'
  4463	  4444	   403	[    0.356245] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v3): 100437bb6de6e469b581e61cd66bce3ef4ed53af'
  4464	  4445	   404	[    0.356249] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (Ubuntu Core 2019): c1d57b8f6b743f23ee41f4f7ee292f06eecadfb9'
  4465	  4446	   405	[    0.358184] Demotion targets for Node 0: null
  4466	  4447	   406	[    0.358246] Key type .fscrypt registered
  4467	  4448	   407	[    0.358247] Key type fscrypt-provisioning registered
  4468	  4449	   408	[    0.358278] Key type big_key registered
  4469	  4450	   409	[    0.426714] Freeing initrd memory: 65080K
  4470	  4451	   410	[    0.427302] Key type encrypted registered
  4471	  4452	   411	[    0.427304] AppArmor: AppArmor sha256 policy hashing enabled
  4472	  4453	   412	[    0.427306] ima: No TPM chip found, activating TPM-bypass!
  4473	  4454	   413	[    0.427309] Loading compiled-in module X.509 certificates
  4474	  4455	   414	[    0.427539] Loaded X.509 cert 'Build time autogenerated kernel key: bc1de7c2f3460e237ee5eab5e5f0f3a3509765a0'
  4475	  4456	   415	[    0.427540] ima: Allocated hash algorithm: sha256
  4476	  4457	   416	[    0.427550] ima: No architecture policies found
  4477	  4458	   417	[    0.427560] evm: Initialising EVM extended attributes:
  4478	  4459	   418	[    0.427560] evm: security.selinux
  4479	  4460	   419	[    0.427561] evm: security.SMACK64
  4480	  4461	   420	[    0.427561] evm: security.SMACK64EXEC
  4481	  4462	   421	[    0.427561] evm: security.SMACK64TRANSMUTE
  4482	  4463	   422	[    0.427561] evm: security.SMACK64MMAP
  4483	  4464	   423	[    0.427561] evm: security.apparmor
  4484	  4465	   424	[    0.427562] evm: security.ima
  4485	  4466	   425	[    0.427562] evm: security.capability
  4486	  4467	   426	[    0.427562] evm: HMAC attrs: 0x1
  4487	  4468	   427	[    0.427722] PM:   Magic number: 6:825:10
  4488	  4469	   428	[    0.427750] memory memory54: hash matches
  4489	  4470	   429	[    0.427858] RAS: Correctable Errors collector initialized.
  4490	  4471	   430	[    0.427954] clk: Disabling unused clocks
  4491	  4472	   431	[    0.427955] PM: genpd: Disabling unused power domains
  4492	  4473	   432	[    0.434892] Freeing unused decrypted memory: 2028K
  4493	  4474	   433	[    0.435403] Freeing unused kernel image (initmem) memory: 5316K
  4494	  4475	   434	[    0.435421] Write protecting the kernel read-only data: 43008k
  4495	  4476	   435	[    0.435609] Freeing unused kernel image (text/rodata gap) memory: 648K
  4496	  4477	   436	[    0.435860] Freeing unused kernel image (rodata/data gap) memory: 1712K
  4497	  4478	   437	[    0.441195] x86/mm: Checked W+X mappings: passed, no W+X pages found.
  4498	  4479	   438	[    0.441200] Run /init as init process
  4499	  4480	   439	GB202_R595_ATTEMPT_START level=1
  4500	  4481	   440	[    0.446800] nvidia_rs: loading out-of-tree module taints kernel.
  4501	  4482	   441	[    0.446807] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
  4502	  4483	   442	[    0.449488] ACPI: \_SB_.GSIH: Enabled at IRQ 23
  4503	  4484	   443	[    0.449570] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
  4504	  4485	   444	[    0.449594] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
  4505	  4486	   445	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  4506	  4487	   446	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  4507	  4488	   447	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  4508	  4489	   448	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  4509	  4490	   449	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  4510	  4491	   450	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  4511	  4492	   451	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  4512	  4493	   452	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  4513	  4494	   453	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  4514	  4495	   454	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  4515	  4496	   455	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  4516	  4497	   456	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  4517	  4498	   457	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  4518	  4499	   458	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  4519	  4500	   459	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  4520	  4501	   460	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  4521	  4502	   461	RC=0
  4522	  4503	   462	GB202_R595_CONFIG_BEGIN
  4523	  4504	   463	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
  4524	  4505	   464	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
  4525	  4506	   465	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
  4526	  4507	   466	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
  4527	  4508	   467	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
  4528	  4509	   468	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  4529	  4510	   469	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
  4530	  4511	   470	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
  4531	  4512	   471	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
  4532	  4513	   472	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
  4533	  4514	   473	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  4534	  4515	   474	*
  4535	  4516	   475	00000100
  4536	  4517	   476	GB202_R595_CONFIG_END
  4537	  4518	   477	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  4538	  4519	   478	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  4539	  4520	   479	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  4540	  4521	   480	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  4541	  4522	   481	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  4542	  4523	   482	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  4543	  4524	   483	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  4544	  4525	   484	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  4545	  4526	   485	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  4546	  4527	   486	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  4547	  4528	   487	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  4548	  4529	   488	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  4549	  4530	   489	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  4550	  4531	   490	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  4551	  4532	   491	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  4552	  4533	   492	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  4553	  4534	   493	GB202_R595_ATTEMPT_PASS
  4554	  4535	   494	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
  4555	  4536	   495	[    4.950887] reboot: Power down
  4556	  4537	
  4557	  4538	 succeeded in 0ms:
  4558	  4539	     1	#!/bin/sh
  4559	  4540	     2	# Builds the disposable-guest initramfs for ONE R595 GSP boot attempt on GB202
  4560	  4541	     3	# (tools/blackwell/vfio_gb202_plan.py). Offline: touches no GPU, binds nothing.
  4561	  4542	     4	#
  4562	  4543	     5	#   build_gb202_initramfs.sh <gate-enabled nvidia_rs.ko> [bringup level 1..8]
  4563	  4544	     6	#
  4564	  4545	     7	# The guest loads the module for the single 10de:2bb1 function it sees, opens its node
  4565	  4546	     8	# exactly once, prints every 4753xxxx bring-up note and one verdict line, and powers off:
  4566	  4547	     9	#   GB202_R595_ATTEMPT_PASS   only for note 47530001 00000003 (INIT_DONE, unload, HALTED)
  4567	  4548	    10	#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
  4568	  4549	    11	set -eu
  4569	  4550	    12	ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
  4570	  4551	    13	KO=${1:?usage: $0 <gate-enabled nvidia_rs.ko> [level]}
  4571	  4552	    14	LEVEL=${2:-1}
  4572	  4553	    15	case "$LEVEL" in [1-8]) ;; *) echo "ERROR: level must be 1..8" >&2; exit 1 ;; esac
  4573	  4554	    16	OUT="$ROOT/target/vm-gb202"
  4574	  4555	    17	FS="$OUT/root"
  4575	  4556	    18	FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
  4576	  4557	    19	KREL=$(uname -r)
  4577	  4558	    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
  4578	  4559	    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
  4579	  4560	    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
  4580	  4561	    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
  4581	  4562	    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
  4582	  4563	    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
  4583	  4564	    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
  4584	  4565	    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
  4585	  4566	    28	    exit 1
  4586	  4567	    29	fi
  4587	  4568	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
  4588	  4569	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
  4589	  4570	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  4590	  4571	    33	cp "$KO" "$FS/nvidia_rs.ko"
  4591	  4572	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  4592	  4573	    35	cat > "$FS/init" <<INIT
  4593	  4574	    36	#!/bin/busybox sh
  4594	  4575	    37	/bin/busybox --install -s /bin
  4595	  4576	    38	mount -t proc proc /proc
  4596	  4577	    39	mount -t sysfs sysfs /sys
  4597	  4578	    40	mount -t devtmpfs devtmpfs /dev
  4598	  4579	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  4599	  4580	    42	# The bring-up notes still reach the log through the dmesg replay below.
  4600	  4581	    43	dmesg -n 1
  4601	  4582	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  4602	  4583	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  4603	  4584	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  4604	  4585	    47	# Freshness boundary for the scorer, written into the kernel log itself so it is ordered
  4605	  4586	    48	# with the bring-up notes: only records after it belong to this attempt.
  4606	  4587	    49	echo nvrs-attempt-boundary > /dev/kmsg
  4607	  4588	    50	verdict=FAIL
  4608	  4589	    51	bdf=""
  4609	  4590	    52	for d in /sys/bus/pci/devices/*; do
  4610	  4591	    53	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  4611	  4592	    54	done
  4612	  4593	    55	if [ -z "\$bdf" ]; then
  4613	  4594	    56	    echo GB202_R595_NO_GPU
  4614	  4595	    57	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  4615	  4596	    58	    node=/dev/nvidia-rs-\$bdf
  4616	  4597	    59	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  4617	  4598	    60	    if [ -c \$node ]; then
  4618	  4599	    61	        # The single first-open; its result is reported, never retried.
  4619	  4600	    62	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  4620	  4601	    63	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  4621	  4602	    64	        echo GB202_R595_CONFIG_BEGIN
  4622	  4603	    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  4623	  4604	    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  4624	  4605	    67	        echo GB202_R595_CONFIG_END
  4625	  4606	    68	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  4626	  4607	    69	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  4627	  4608	    70	        # Literal match (-F): the BDF's dots are not wildcards.
  4628	  4609	    71	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  4629	  4610	    72	            verdict=PASS
  4630	  4611	    73	        fi
  4631	  4612	    74	    else
  4632	  4613	    75	        echo GB202_R595_NO_NODE
  4633	  4614	    76	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  4634	  4615	    77	    fi
  4635	  4616	    78	else
  4636	  4617	    79	    echo GB202_R595_INSMOD_FAIL
  4637	  4618	    80	fi
  4638	  4619	    81	echo GB202_R595_ATTEMPT_\$verdict
  4639	  4620	    82	sync
  4640	  4621	    83	poweroff -f
  4641	  4622	    84	INIT
  4642	  4623	    85	chmod +x "$FS/init"
  4643	  4624	    86	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  4644	  4625	    87	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  4645	  4626	    88	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  4646	  4627	    89	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  4647	  4628	    90	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  4648	  4629	    91	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  4649	  4630	    92	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  4650	  4631	    93	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  4651	  4632	    94	echo "${GATE:-0}" > "$OUT/gate"
  4652	  4633	    95	echo "$LEVEL" > "$OUT/level"
  4653	  4634	    96	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
  4654	  4635	    97	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
  4655	  4636	    98	# tracked copy in reports/ is restored afterwards (the gate owns that file).
  4656	  4637	    99	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
  4657	  4638	   100	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
  4658	  4639	   101	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
  4659	  4640	   102	    # there (committed or locally edited) and put it back afterwards.
  4660	  4641	   103	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
  4661	  4642	   104	    SAVED="$OUT/report.saved"
  4662	  4643	   105	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
  4663	  4644	   106	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
  4664	  4645	   107	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
  4665	  4646	   108	        cp "$REPORT" "$OUT/audit-report.json"
  4666	  4647	   109	    fi
  4667	  4648	   110	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
  4668	  4649	   111	fi
  4669	  4650	   112	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
  4670	  4651	   113	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"
  4671	  4652	
  4672	  4653	exec
  4673	  4654	/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '200,450p'" in /mnt/6tb/nvdriver
  4674	  4655	 succeeded in 0ms:
  4675	  4656	   200	    ]
  4676	  4657	   201	
  4677	  4658	   202	
  4678	  4659	   203	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
  4679	  4660	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
  4680	  4661	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
  4681	  4662	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
  4682	  4663	   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
  4683	  4664	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
  4684	  4665	   209	
  4685	  4666	   210	
  4686	  4667	   211	def score(log: Path, rc_file: Path) -> int:
  4687	  4668	   212	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
  4688	  4669	   213	
  4689	  4670	   214	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
  4690	  4671	   215	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
  4691	  4672	   216	    record on the shared console; START, open result and PASS appear once each, in that
  4692	  4673	   217	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
  4693	  4674	   218	    records on one BDF between START and PASS."""
  4694	  4675	   219	    raw = log.read_text(errors="replace") if log.is_file() else ""
  4695	  4676	   220	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
  4696	  4677	   221	    problems = []
  4697	  4678	   222	    out: list[str] = []
  4698	  4679	   223	    i = 0
  4699	  4680	   224	    while i < len(lines):
  4700	  4681	   225	        l = lines[i]
  4701	  4682	   226	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
  4702	  4683	   227	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
  4703	  4684	   228	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
  4704	  4685	   229	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
  4705	  4686	   230	            out.append(m.group(2))
  4706	  4687	   231	            out.append(m.group(1) + lines[i + 1])
  4707	  4688	   232	            i += 2
  4708	  4689	   233	            continue
  4709	  4690	   234	        out.append(l)
  4710	  4691	   235	        i += 1
  4711	  4692	   236	    for n, l in enumerate(out):
  4712	  4693	   237	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
  4713	  4694	   238	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
  4714	  4695	   239	                and not MARKER_RE.fullmatch(l):
  4715	  4696	   240	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
  4716	  4697	   241	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
  4717	  4698	   242	
  4718	  4699	   243	    def where(prefix: str) -> list[int]:
  4719	  4700	   244	        return [n for n, l in marks if l.startswith(prefix)]
  4720	  4701	   245	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
  4721	  4702	   246	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
  4722	  4703	   247	    # Branches of /init that end the attempt without a pass.
  4723	  4704	   248	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
  4724	  4705	   249	        if where(term):
  4725	  4706	   250	            problems.append(f"guest reported {term}")
  4726	  4707	   251	    digests = where("GB202_R595_MODULE_SHA256=")
  4727	  4708	   252	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
  4728	  4709	   253	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
  4729	  4710	   254	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
  4730	  4711	   255	    elif not starts[0] < opens[0] < passes[0]:
  4731	  4712	   256	        problems.append("START, open result and PASS are not in that order")
  4732	  4713	   257	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
  4733	  4714	   258	        problems.append(f"open result {out[opens[0]]!r}")
  4734	  4715	   259	    digest_checked = False
  4735	  4716	   260	    if digests:
  4736	  4717	   261	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
  4737	  4718	   262	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
  4738	  4719	   263	            problems.append("module digest marker missing order or repeated")
  4739	  4720	   264	        elif out[digests[0]].split("=", 1)[1] != want_ko:
  4740	  4721	   265	            problems.append("guest loaded a module other than the archived one")
  4741	  4722	   266	        else:
  4742	  4723	   267	            digest_checked = True
  4743	  4724	   268	    # Stage evidence, by log position (Codex rounds 33-36). Windows: live = (START, OPEN_RC),
  4744	  4725	   269	    # replay = (last CONFIG_END, PASS); OPEN_RC < last CONFIG_END < PASS keeps them disjoint.
  4745	  4726	   270	    BND = re.compile(r"\[\s*([0-9]+\.[0-9]+)\] nvrs-attempt-boundary", re.ASCII)
  4746	  4727	   271	    bnds = [n for n, l in enumerate(out) if BND.fullmatch(l)]
  4747	  4728	   272	    if any("nvrs-attempt-boundary" in l and not BND.fullmatch(l) for l in out):
  4748	  4729	   273	        problems.append("malformed attempt boundary record")
  4749	  4730	   274	    # Archives that print the module digest also write the boundary: it must be there.
  4750	  4731	   275	    if digests and not bnds:
  4751	  4732	   276	        problems.append("newer archive (module digest present) without an attempt boundary")
  4752	  4733	   277	    ces, cbs = where("GB202_R595_CONFIG_END"), where("GB202_R595_CONFIG_BEGIN")
  4753	  4734	   278	    # The GPU this guest enumerated as 10de:2bb1: stage evidence must name it.
  4754	  4735	   279	    gpus = set(re.findall(r"^\[\s*[0-9.]+\] pci ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
  4755	  4736	   280	                          r"\[10de:2bb1\] ", "\n".join(out), re.M | re.ASCII))
  4756	  4737	   281	    if len(gpus) != 1:
  4757	  4738	   282	        problems.append(f"guest enumerated {len(gpus)} 10de:2bb1 functions (expected 1)")
  4758	  4739	   283	    gpu = next(iter(gpus)) if len(gpus) == 1 else None
  4759	  4740	   284	    # The driver's own verdict: a teardown failure or a non-zero exit fails the attempt.
  4760	  4741	   285	    for m in map(NOTE_RE.fullmatch, out):
  4761	  4742	   286	        if m and m.group(2) == "47530005" and m.group(3).startswith("dead"):
  4762	  4743	   287	            problems.append(f"teardown verdict {m.group(3)}")
  4763	  4744	   288	        if m and m.group(2) == "47530007" and m.group(3) != "00000000":
  4764	  4745	   289	            problems.append(f"boot exit {m.group(3)}")
  4765	  4746	   290	    exits_ok = [m for m in map(NOTE_RE.fullmatch, out)
  4766	  4747	   291	                if m and m.group(2) == "47530007" and m.group(3) == "00000000"
  4767	  4748	   292	                and m.group(1) == gpu]
  4768	  4749	   293	    if not exits_ok:
  4769	  4750	   294	        problems.append("no successful boot-exit note for the GPU")
  4770	  4751	   295	    if len(starts) == 1 and len(opens) == 1 and len(passes) == 1:
  4771	  4752	   296	        S0, O0, P0 = starts[0], opens[0], passes[0]
  4772	  4753	   297	        if not (S0 < O0 < P0) or len(ces) != 1 or len(cbs) != 1 or \
  4773	  4754	   298	                not O0 < cbs[0] < ces[0] < P0:
  4774	  4755	   299	            problems.append("no single START < OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS order")
  4775	  4756	   300	        else:
  4776	  4757	   301	            C0 = ces[0]
  4777	  4758	   302	
  4778	  4759	   303	            def ts(m):
  4779	  4760	   304	                return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
  4780	  4761	   305	
  4781	  4762	   306	            def bdf_ok(b):
  4782	  4763	   307	                dev, fn = b.split(":")[2].split(".")
  4783	  4764	   308	                return int(dev, 16) < 32
  4784	  4765	   309	
  4785	  4766	   310	            def stages(lo, hi):
  4786	  4767	   311	                """(position, match) of the stage-2/3 nvidia_rs records strictly inside."""
  4787	  4768	   312	                got = {}
  4788	  4769	   313	                for n in range(lo + 1, hi):
  4789	  4770	   314	                    m = NOTE_RE.fullmatch(out[n])
  4790	  4771	   315	                    if m and m.group(2) == "47530001" and m.group(3) in ("00000002", "00000003"):
  4791	  4772	   316	                        got.setdefault(m.group(3), []).append((n, m))
  4792	  4773	   317	                return got
  4793	  4774	   318	
  4794	  4775	   319	            def ordered(got, after_ts=None):
  4795	  4776	   320	                """Exactly one stage 2 and one stage 3, same valid BDF, 2 before 3 by position
  4796	  4777	   321	                and by timestamp (and after `after_ts`)."""
  4797	  4778	   322	                s2, s3 = got.get("00000002", []), got.get("00000003", [])
  4798	  4779	   323	                if len(s2) != 1 or len(s3) != 1:
  4799	  4780	   324	                    return None
  4800	  4781	   325	                (n2, m2), (n3, m3) = s2[0], s3[0]
  4801	  4782	   326	                if not (n2 < n3 and ts(m2) < ts(m3) and m2.group(1) == m3.group(1)
  4802	  4783	   327	                        and bdf_ok(m2.group(1)) and m2.group(1) == gpu):
  4803	  4784	   328	                    return None
  4804	  4785	   329	                if after_ts is not None and not ts(m2) > after_ts:
  4805	  4786	   330	                    return None
  4806	  4787	   331	                return (m2.group(0), m3.group(0))
  4807	  4788	   332	            replay = stages(C0, P0)
  4808	  4789	   333	            if bnds:
  4809	  4790	   334	                # Newer archives: exactly one boundary in the whole log, in the replay window,
  4810	  4791	   335	                # and both stage records after it there.
  4811	  4792	   336	                if len(bnds) != 1 or not C0 < bnds[0] < P0:
  4812	  4793	   337	                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
  4813	  4794	   338	                else:
  4814	  4795	   339	                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
  4815	  4796	   340	                    if ordered(stages(bnds[0], P0), t0) is None:
  4816	  4797	   341	                        problems.append("no stage 2 then stage 3 after the attempt boundary")
  4817	  4798	   342	            else:
  4818	  4799	   343	                # Legacy (attempt 4): the identical ordered pair live and in the replay.
  4819	  4800	   344	                live = ordered(stages(S0, O0))
  4820	  4801	   345	                before = set(out[:S0])
  4821	  4802	   346	                if live is None or ordered(replay) != live or any(r in before for r in live):
  4822	  4803	   347	                    problems.append("legacy log: stage 2/3 not both live and replayed identically "
  4823	  4804	   348	                                    "(and new to this attempt)")
  4824	  4805	   349	    rc = rd(rc_file)
  4825	  4806	   350	    if rc != "0":
  4826	  4807	   351	        problems.append(f"QEMU rc {rc}")
  4827	  4808	   352	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
  4828	  4809	   353	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
  4829	  4810	   354	                      "module_digest_checked": digest_checked, "problems": problems,
  4830	  4811	   355	                      "notes": notes_all}, indent=2))
  4831	  4812	   356	    return 1 if problems else 0
  4832	  4813	   357	
  4833	  4814	   358	
  4834	  4815	   359	def main() -> int:
  4835	  4816	   360	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
  4836	  4817	   361	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
  4837	  4818	   362	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
  4838	  4819	   363	    ap.add_argument("--gpu", default=GPU)
  4839	  4820	   364	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
  4840	  4821	   365	    ap.add_argument("--json", action="store_true")
  4841	  4822	   366	    a = ap.parse_args()
  4842	  4823	   367	    if not 1 <= a.level <= 8:
  4843	  4824	   368	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
  4844	  4825	   369	    pf = preflight(a.gpu)
  4845	  4826	   370	    # The archived /init decides the level the guest will use.
  4846	  4827	   371	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
  4847	  4828	   372	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
  4848	  4829	   373	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
  4849	  4830	   374	    if a.json:
  4850	  4831	   375	        print(json.dumps(out, indent=2))
  4851	  4832	   376	    else:
  4852	  4833	   377	        print(json.dumps(pf, indent=2))
  4853	  4834	   378	        print("\n".join(out["plan"]))
  4854	  4835	   379	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
  4855	  4836	   380	    return 0 if out["ready"] else 1
  4856	  4837	   381	
  4857	  4838	   382	
  4858	  4839	   383	if __name__ == "__main__":
  4859	  4840	   384	    raise SystemExit(main())
  4860	  4841	
  4861	  4842	exec
  4862	  4843	/bin/bash -lc 'ls reports/blackwell-gb202*r595*' in /mnt/6tb/nvdriver
  4863	  4844	 succeeded in 0ms:
  4864	  4845	reports/blackwell-gb202-r595-attempt-1-analysis.md
  4865	  4846	reports/blackwell-gb202-r595-attempt-1-serial.log
  4866	  4847	reports/blackwell-gb202-r595-attempt-2-analysis.md
  4867	  4848	reports/blackwell-gb202-r595-attempt-2-serial.log
  4868	  4849	reports/blackwell-gb202-r595-attempt-3-analysis.md
  4869	  4850	reports/blackwell-gb202-r595-attempt-3-serial.log
  4870	  4851	reports/blackwell-gb202-r595-attempt-4-analysis.md
  4871	  4852	reports/blackwell-gb202-r595-attempt-4-serial.log
  4872	  4853	reports/blackwell-gb202-r595-attempt-serial.log
  4873	  4854	reports/blackwell-gb202-r595-attempt1-serial.log
  4874	  4855	
  4875	  4856	exec
  4876	  4857	/bin/bash -lc 'ls -l target/vm-gb202/module.sha256' in /mnt/6tb/nvdriver
  4877	  4858	 succeeded in 0ms:
  4878	  4859	-rw-rw-r-- 1 darask darask 65 Dec  4 13:49 target/vm-gb202/module.sha256
  4879	  4860	
  4880	  4861	exec
  4881	  4862	/bin/bash -lc "git grep -n -Ei 'CONFIG_READ_FAIL|config read fail|config.*diagnostic|module_digest_checked' -- 'reports/blackwell*md' 'tools/blackwell/*' 'docs/*' | head -70" in /mnt/6tb/nvdriver
  4882	  4863	 succeeded in 0ms:
  4883	  4864	exec
  4884	  4865	/bin/bash -lc "git grep -n -Ei 'NOTE_R595_(TEARDOWN|EXIT|UNLOAD|HALT)|4753_000[456]|dead_00' -- src/nvidia | head -180" in /mnt/6tb/nvdriver
  4885	  4866	 succeeded in 0ms:
  4886	  4867	src/nvidia/kernel/acr_bringup.rs:170:const REGIONS_STILL_SET: u32 = 0xdead_0007;
  4887	  4868	src/nvidia/kernel/gsp_bringup.rs:80:const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
  4888	  4869	src/nvidia/kernel/gsp_bringup.rs:81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
  4889	  4870	src/nvidia/kernel/gsp_bringup.rs:83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
  4890	  4871	src/nvidia/kernel/gsp_bringup.rs:1461:                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4891	  4872	src/nvidia/kernel/gsp_bringup.rs:1463:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  4892	  4873	src/nvidia/kernel/gsp_bringup.rs:2217:    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
  4893	  4874	src/nvidia/kernel/gsp_bringup.rs:2652:    note_r595_exit(lease.pci_token(), phase as u32, r);
  4894	  4875	src/nvidia/kernel/gsp_bringup.rs:2656:/// `NOTE_R595_EXIT`: 0 on success, else `phase << 16 | -errno`. Phase 0 is the R595 entry
  4895	  4876	src/nvidia/kernel/gsp_bringup.rs:2659:fn note_r595_exit(pci: *mut c_void, phase: u32, r: Result<(), i32>) {
  4896	  4877	src/nvidia/kernel/gsp_bringup.rs:2664:    unsafe { nv_rs_bringup_note(pci, NOTE_R595_EXIT, v) };
  4897	  4878	src/nvidia/kernel/gsp_bringup.rs:2667:/// Where a `gsp_abi=595` boot was when it returned (`NOTE_R595_EXIT` bits 16..).
  4898	  4879	src/nvidia/kernel/gsp_bringup.rs:2685:const NOTE_R595_EXIT: u32 = 0x4753_0007;
  4899	  4880	src/nvidia/kernel/gsp_bringup.rs:3101:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  4900	  4881	src/nvidia/kernel/gsp_bringup.rs:3105:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  4901	  4882	src/nvidia/kernel/gsp_bringup.rs:3125:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4902	  4883	src/nvidia/kernel/gsp_bringup.rs:3133:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0007) };
  4903	  4884	src/nvidia/kernel/gsp_bringup.rs:3152:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  4904	  4885	src/nvidia/kernel/gsp_bringup.rs:3154:                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4905	  4886	src/nvidia/kernel/gsp_bringup.rs:3170:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4906	  4887	src/nvidia/kernel/gsp_bringup.rs:3172:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  4907	  4888	src/nvidia/kernel/gsp_bringup.rs:3266:        note_r595_exit(pci, 0, Err(-95));
  4908	  4889	src/nvidia/kernel/gsp_bringup.rs:3273:            note_r595_exit(pci, 0, Err(-16));
  4909	  4890	src/nvidia/kernel/gsp_bringup.rs:3277:            note_r595_exit(pci, 0, Err(-16));
  4910	  4891	src/nvidia/kernel/gsp_bringup.rs:3294:                note_r595_exit(pci, 0, Err(err));
  4911	  4892	src/nvidia/kernel/rmapi_engine.rs:1994:                unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0002) };
  4912	  4893	src/nvidia/kernel/rmapi_engine.rs:2001:                unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0002) };
  4913	  4894	src/nvidia/kernel/rmapi_engine.rs:2017:                unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0003) };
  4914	  4895	src/nvidia/kernel/rmapi_engine.rs:2025:            unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0003) };
  4915	  4896	src/nvidia/kernel/rmapi_engine.rs:2035:            unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0004) };
  4916	  4897	src/nvidia/kernel/rmapi_engine.rs:2109:            unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0001) };
  4917	  4898	src/nvidia/src/gpu/ctxsw_dump.rs:68:                NV_PGRAPH_PRI_FECS_CTXSW_MAILBOX_0 => Ok(0xdead_0001),
  4918	  4899	src/nvidia/src/gpu/ctxsw_dump.rs:83:        assert_eq!(snap.fecs_mailbox[0], 0xdead_0001);
  4919	  4900	src/nvidia/src/gpu/display_channels.rs:2634:            .register(DispIrqEventKind::Vblank, 0xb300, 0, 0, 0xdead_0001, 0x11)
  4920	  4901	src/nvidia/src/gpu/display_channels.rs:2637:            .register(DispIrqEventKind::RgLine, 0xb300, 0, 1080, 0xdead_0002, 0x22)
  4921	  4902	
  4922	  4903	exec
  4923	  4904	/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3065,3183p'" in /mnt/6tb/nvdriver
  4924	  4905	exec
  4925	  4906	/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | head -100' in /mnt/6tb/nvdriver
  4926	  4907	 succeeded in 0ms:
  4927	  4908	  3065	        post_init.map_err(status_errno)?;
  4928	  4909	  3066	        unloaded.status.map_err(status_errno)?;
  4929	  4910	  3067	        unsafe {
  4930	  4911	  3068	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  4931	  4912	  3069	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  4932	  4913	  3070	        }
  4933	  4914	  3071	        Ok(())
  4934	  4915	  3072	    })();
  4935	  4916	  3073	
  4936	  4917	  3074	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  4937	  4918	  3075	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  4938	  4919	  3076	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  4939	  4920	  3077	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  4940	  4921	  3078	    if let (Some(rpc), Ok(())) = (keep, &res) {
  4941	  4922	  3079	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  4942	  4923	  3080	        return Ok(());
  4943	  4924	  3081	    }
  4944	  4925	  3082	    if res.is_ok() {
  4945	  4926	  3083	        *phase = R595Phase::Teardown;
  4946	  4927	  3084	    }
  4947	  4928	  3085	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  4948	  4929	  3086	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  4949	  4930	  3087	    // stock attempts it and only logs a failure.
  4950	  4931	  3088	    if clock_boost {
  4951	  4932	  3089	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  4952	  4933	  3090	            let mut host = R595Host {
  4953	  4934	  3091	                regs: &mut guard,
  4954	  4935	  3092	                reg_save_area: [0; 8],
  4955	  4936	  3093	            };
  4956	  4937	  3094	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  4957	  4938	  3095	                &mut host,
  4958	  4939	  3096	                &mut ws.as_mut().r595_fsp_pkt,
  4959	  4940	  3097	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  4960	  4941	  3098	            )
  4961	  4942	  3099	            .is_err()
  4962	  4943	  3100	            {
  4963	  4944	  3101	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  4964	  4945	  3102	            }
  4965	  4946	  3103	        } else {
  4966	  4947	  3104	            // The register lock was not available: clock boost was left enabled.
  4967	  4948	  3105	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  4968	  4949	  3106	        }
  4969	  4950	  3107	    }
  4970	  4951	  3108	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  4971	  4952	  3109	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  4972	  4953	  3110	    let _ = touched;
  4973	  4954	  3111	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  4974	  4955	  3112	        cot_sent,
  4975	  4956	  3113	        halted,
  4976	  4957	  3114	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  4977	  4958	  3115	        cot_sent && !halted && stop_gsp_engine(lease, family),
  4978	  4959	  3116	    );
  4979	  4960	  3117	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  4980	  4961	  3118	        // Before anything the device might address is freed or retargeted, the function
  4981	  4962	  3119	        // stops mastering, verified by config readback (Codex rounds 17 and 31). A boot
  4982	  4963	  3120	        // that is torn down here (levels 1..8 keep no session) needs no mastering after,
  4983	  4964	  3121	        // and the next boot re-enables it. A failed clear parks everything.
  4984	  4965	  3122	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  4985	  4966	  3123	            // Mastering could not be confirmed off: never free what the device might still
  4986	  4967	  3124	            // address. Keep everything owned and require a reset (Codex round 18).
  4987	  4968	  3125	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4988	  4969	  3126	            park_r595(gpu_id, ws, dma, true);
  4989	  4970	  3127	            return Err(res.err().unwrap_or(-5));
  4990	  4971	  3128	        }
  4991	  4972	  3129	        // Drain evidence (Codex round 32): the BME readback's completion already pushed every
  4992	  4973	  3130	        // earlier posted write ahead of it; non-posted requests still in flight show as
  4993	  4974	  3131	        // Transactions Pending. Not idle within 100 ms: keep everything owned.
  4994	  4975	  3132	        if unsafe { nv_rs_pci_wait_no_pending(pci, 100_000) } != 0 {
  4995	  4976	  3133	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0007) };
  4996	  4977	  3134	            park_r595(gpu_id, ws, dma, true);
  4997	  4978	  3135	            return Err(res.err().unwrap_or(-5));
  4998	  4979	  3136	        }
  4999	  4980	  3137	        // The flush page is about to be freed: the FB hub must verifiably name nothing again
  5000	  4981	  3138	        // (the reset pair this boot was admitted with). Mastering is off and drained (above);
  5001	  4982	  3139	        // 1 ms more margin before the target changes.
  5002	  4983	  3140	        if flush_touched {
  5003	  4984	  3141	            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
  5004	  4985	  3142	                let mut host = R595Host {
  5005	  4986	  3143	                    regs: &mut guard,
  5006	  4987	  3144	                    reg_save_area: [0; 8],
  5007	  4988	  3145	                };
  5008	  4989	  3146	                nv_rs_core::gpu::gsp_sequencer::SequencerHost::delay_us(&mut host, 1000);
  5009	  4990	  3147	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
  5010	  4991	  3148	            });
  5011	  4992	  3149	            if restored != Some((0, 0)) {
  5012	  4993	  3150	                // The register may still name the page: keep it (and everything) owned, and
  5013	  4994	  3151	                // stop the function from mastering whatever an unload left running.
  5014	  4995	  3152	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  5015	  4996	  3153	                if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  5016	  4997	  3154	                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  5017	  4998	  3155	                }
  5018	  4999	  3156	                park_r595(gpu_id, ws, dma, true);
  5019	  5000	  3157	                return Err(res.err().unwrap_or(-5));
  5020	  5001	  3158	            }
  5021	  5002	  3159	        }
  5022	  5003	  3160	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  5023	  5004	  3161	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  5024	  5005	  3162	        if !retire_r595(gpu_id, pci, ws, dma) {
  5025	  5006	  3163	            return Err(res.err().unwrap_or(-5));
  5026	  5007	  3164	        }
  5027	  5008	  3165	    } else {
  5028	  5009	  3166	        // The COT may have been published and the halt is unconfirmed: contain (no new
  5029	  5010	  3167	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  5030	  5011	  3168	        // BME clear is noted; the memory stays owned either way.
  5031	  5012	  3169	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  5032	  5013	  3170	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  5033	  5014	  3171	        }
  5034	  5015	  3172	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  5035	  5016	  3173	        park_r595(gpu_id, ws, dma, true);
  5036	  5017	  3174	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  5037	  5018	  3175	        return Err(res.err().unwrap_or(-5));
  5038	  5019	  3176	    }
  5039	  5020	  3177	    match res {
  5040	  5021	  3178	        // Without a live R595 session the boot was torn down again.
  5041	  5022	  3179	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  5042	  5023	  3180	        other => other,
  5043	  5024	  3181	    }
  5044	  5025	  3182	}
  5045	  5026	  3183	
  5046	  5027	
  5047	  5028	 succeeded in 0ms:
  5048	  5029	     1	# GB202 R595 attempt 4: analysis (2026-12-04) — PASS
  5049	  5030	     2	
  5050	  5031	     3	This is the first time **our Rust driver brought GSP-RM 595.99.02 up on a real GB202** (RTX PRO 6000
  5051	  5032	     4	Blackwell, 10de:2bb1) and unloaded it cleanly.
  5052	  5033	     5	
  5053	  5034	     6	**Run:**
  5054	  5035	     7	- Approved at 13:59 JST. The operator ran `run-attempt.sh`.
  5055	  5036	     8	- Module `f06c3e79…`, gate 1, `bringup=1`: the attempt-3 build plus the FB hub sysmem-flush fix.
  5056	  5037	     9	- Same VFIO q35 guest as before.
  5057	  5038	    10	
  5058	  5039	    11	**Logs:**
  5059	  5040	    12	- This run: `reports/blackwell-gb202-r595-attempt-4-serial.log`
  5060	  5041	    13	- Attempts 1–3: `reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log`
  5061	  5042	    14	
  5062	  5043	    15	**Verdict:** `vfio_gb202_plan.py --score` reports **PASS**: QEMU rc 0, `GB202_R595_OPEN_RC=0`, the
  5063	  5044	    16	stage-3 note, and `GB202_R595_ATTEMPT_PASS`.
  5064	  5045	    17	
  5065	  5046	    18	## Timeline (guest clock, decoded with `tools/blackwell/decode_r595_notes.py`)
  5066	  5047	    19	
  5067	  5048	    20	| t (s) | Note | Meaning |
  5068	  5049	    21	|---|---|---|
  5069	  5050	    22	| 0.450 | `47530002 9`, `47530001 1` | GB20x family; R595 boot entered |
  5070	  5051	    23	| 0.492 | `47530003 0457f7f0` | Firmware image byte count (72,875,504). It matches the archived 595.99.02 `gsp_ga10x.bin`, whose digest preflight checked |
  5071	  5052	    24	| 3.657 | `47530008/09 0/0` | FB hub sysmem-flush pair at admission is the reset value, as required |
  5072	  5053	    25	| 3.657 | `4753000a/0b 01148000/0` | Flush pair programmed. The single readback matches the flush page bus address `0x01148000` |
  5073	  5054	    26	| 3.660 | `47530001 2` | Staging done, WPR meta written; FSP COT, GSP-FMC and GSP-RM start follow |
  5074	  5055	    27	| 4.760 | `47530023 00002d03` | **INIT_DONE accepted** (result 0). `SET_GUEST_SYSTEM_INFO` answered, version 0x2d.03 |
  5075	  5056	    28	| 4.763 | `47530020 00017e5f` | `GET_GSP_STATIC_INFO`: FB = 0x17e5f MiB = **97,887 MiB (96 GB)** |
  5076	  5057	    29	| 4.763 | `47530021 c2000006` | GSP-RM internal client handle `0xc2000006` |
  5077	  5058	    30	| 4.936 | `47530005 0` | Combined unload status: the `UNLOADING_GUEST_DRIVER` RPC succeeded **and** HALTED was observed |
  5078	  5059	    31	| 4.936 | `47530006 3` | GSP suspended (bit 1) and **RISC-V halted (bit 0)** |
  5079	  5060	    32	| 4.936 | `47530004 3` | Three other GSP events during the INIT_DONE wait (counted, not errors) |
  5080	  5061	    33	| 4.936 | `47530001 3` | Stage 3: INIT_DONE, unload and HALTED |
  5081	  5062	    34	| 4.936 | `47530007 0` | Boot exit: success, after retirement |
  5082	  5063	    35	
  5083	  5064	    36	Other evidence:
  5084	  5065	    37	- No `NVDUMP` failure dump was printed, which is correct for a pass.
  5085	  5066	    38	- There was no park (`dead000x`).
  5086	  5067	    39	- The buffers were released, after the flush pair was verifiably restored to 0/0.
  5087	  5068	    40	
  5088	  5069	    41	## Root cause of attempts 2–3: the leading explanation, strongly supported
  5089	  5070	    42	
  5090	  5071	    43	Attempts 2 and 3 reached GSP-RM, which answered INIT_DONE with `0x40` (`NV_ERR_INVALID_STATE`).
  5091	  5072	    44	Attempt 1 most likely failed the same way: the strict header check it still had threw the reply
  5092	  5073	    45	away.
  5093	  5074	    46	
  5094	  5075	    47	- **Stock.** Kernel RM, as a GSP client, programs `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`
  5095	  5076	    48	  (0x8a1d58/5c) in `kmemsysConstructEngine`, before GSP boots
  5096	  5077	    49	  (`kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`).
  5097	  5078	    50	- **GSP-RM.** It only asserts the pair, in `kmemsysStatePreLoad` →
  5098	  5079	    51	  `kmemsysAssertSysmemFlushBufferValid_GB10B`. A zero/zero pair returns `NV_ERR_INVALID_STATE`.
  5099	  5080	    52	- **Ours.** We never programmed it. Attempt 4 adds this, plus one extra page allocation that
  5100	  5081	    53	  slightly changes the DMA layout, and the failure disappeared.
  5101	  5082	    54	
  5102	  5083	    55	Codex round 31 confirmed the PASS but qualified the attribution. Attempts 2 and 3 never recorded
  5103	  5084	    56	the flush pair or the failing firmware call site, so this is correlation backed by stock source,
  5104	  5085	    57	not a firmware-side trace. A controlled run would prove causation: the same build with only the
  5105	  5086	    58	flush programming disabled, with allocation and layout held fixed. Nothing else changed between
  5106	  5087	    59	the failing and passing builds.
  5107	  5088	    60	
  5108	  5089	    61	The earlier `GspSystemInfo` fixes from the oracle run were real divergences from stock and stay
  5109	  5090	    62	in. They were not this failure.
  5110	  5091	    63	
  5111	  5092	    64	## Scorer fix
  5112	  5093	    65	
  5113	  5094	    66	The serial console is shared, so a kernel message landed in the middle of the guest's open-result
  5114	  5095	    67	line:
  5115	  5096	    68	
  5116	  5097	    69	    GB202_R595_OPEN_[    4.936387] nvidia_rs ...: bringup note 47530007 00000000
  5117	  5098	    70	    RC=0
  5118	  5099	    71	
  5119	  5100	    72	The first `--score` therefore said FAIL. `vfio_gb202_plan.py --score` now:
  5120	  5101	    73	- normalises CR/LF;
  5121	  5102	    74	- removes a kernel message that starts mid-line, which rejoins the guest line.
  5122	  5103	    75	
  5123	  5104	    76	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
  5124	  5105	    77	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
  5125	  5106	    78	
  5126	  5107	    79	## Teardown hardening after the PASS (Codex round 31)
  5127	  5108	    80	
  5128	  5109	    81	- **Scorer.** The rejoin is now limited to a line that starts with a guest marker fragment. Every
  5129	  5110	    82	  marker is counted wherever it appears: exactly one START, open result, PASS, and no FAIL. The
  5130	  5111	    83	  stage-3 note must come from `nvidia_rs` on the same BDF as the stage-2 note before it. Newer
  5131	  5112	    84	  archives print the loaded module's digest, which is checked against the archived one.
  5132	  5113	    85	  Adversarial fixtures (a FAIL behind a stray prefix, a second open result) now score FAIL.
  5133	  5114	    86	- **DMA.** On every Release, the teardown now runs in this order:
  5134	  5115	    87	  1. Clear bus mastering, verified by config readback. A failure parks (`dead0004`).
  5135	  5116	    88	  2. Wait, against a monotonic 100 ms deadline, until Device Status Transactions Pending
  5136	  5117	    89	     (GB20x config 0x68 bit 21) is clear. Otherwise park (`dead0007`).
  5137	  5118	    90	  3. Restore the flush pair to 0/0, verified (`dead0006` on failure).
  5138	  5119	    91	  4. Free the pages.
  5139	  5120	    92	
  5140	  5121	    93	  What this establishes, and what it assumes (Codex rounds 33–34):
  5141	  5122	    94	  - **Established.** The BME clear is confirmed by readback. Transactions Pending is observed
  5142	  5123	    95	    clear before a monotonic deadline; non-posted requests are what it covers.
  5143	  5124	    96	  - **Assumed, not yet evidenced on this setup.**
  5144	  5125	    97	    - The GPU's posted writes use TC0, so the BME readback completion orders them.
  5145	  5126	    98	    - The HDA function 01:00.1, which shares the VFIO group, issues no DMA to these buffers. It
  5146	  5127	    99	      has no guest driver, but that alone is not isolation.
  5147	  5128	   100	    - Physical ATS/PRI is disabled. The guest sees only 256 bytes of config space, which says
  5148	  5129	
  5149	  5130	exec
  5150	  5131	/bin/bash -lc 'git status --short -- tools/blackwell reports/blackwell-gb202-r595-attempt-4-analysis.md' in /mnt/6tb/nvdriver
  5151	  5132	exec
  5152	  5133	/bin/bash -lc 'for f in reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log; do tail -27 "$f"; done' in /mnt/6tb/nvdriver
  5153	  5134	 succeeded in 0ms:
  5154	  5135	?? reports/blackwell-gb202-r595-attempt-4-analysis.md
  5155	  5136	?? tools/blackwell/
  5156	  5137	
  5157	  5138	 succeeded in 0ms:
  5158	  5139	[    0.401393] Freeing unused kernel image (initmem) memory: 5316K
  5159	  5140	[    0.401435] Write protecting the kernel read-only data: 43008k
  5160	  5141	[    0.402161] Freeing unused kernel image (text/rodata gap) memory: 648K
  5161	  5142	[    0.402452] Freeing unused kernel image (rodata/data gap) memory: 1712K
  5162	  5143	[    0.407943] x86/mm: Checked W+X mappings: passed, no W+X pages found.
  5163	  5144	[    0.407955] Run /init as init process
  5164	  5145	GB202_R595_ATTEMPT_START level=1
  5165	  5146	[    0.415322] nvidia_rs: loading out-of-tree module taints kernel.
  5166	  5147	[    0.415331] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
  5167	  5148	[    0.417854] ACPI: \_SB_.GSIH: Enabled at IRQ 23
  5168	  5149	[    0.417942] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
  5169	  5150	[    0.417967] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
  5170	  5151	[    0.418785] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  5171	  5152	[    0.418788] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  5172	  5153	[    0.463207] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  5173	  5154	[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  5174	  5155	sh: can't open /[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5175	  5156	dev/nvidia-rs-0000:00:03.0: Input/output error
  5176	  5157	GB202_R595_OPEN_RC=1
  5177	  5158	[    0.418785] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  5178	  5159	[    0.418788] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  5179	  5160	[    0.463207] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  5180	  5161	[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  5181	  5162	[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5182	  5163	GB202_R595_ATTEMPT_FAIL
  5183	  5164	[    4.451633] ACPI: PM: Preparing to enter system sleep state S5
  5184	  5165	[    4.451961] reboot: Power down
  5185	  5166	[    4.402667] nvidia_rs 0000:00:03.0: bringup note 4753003a 03000000
  5186	  5167	[    4.402669] nvidia_rs 0000:00:03.0: bringup note 4753003b 00000021
  5187	  5168	[    4.402669] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
  5188	  5169	[    4.402670] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
  5189	  5170	[    4.402670] nvidia_rs 0000:00:03.0: bringup note 4753003e 00000000
  5190	  5171	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
  5191	  5172	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 47530040 00000006
  5192	  5173	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 47530041 00000002
  5193	  5174	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530042 00000000
  5194	  5175	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530043 00000006
  5195	  5176	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530044 0000100c
  5196	  5177	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530045 0000100c
  5197	  5178	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530046 0000100c
  5198	  5179	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530047 00001001
  5199	  5180	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530048 00000000
  5200	  5181	[    4.403149] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5201	  5182	[    4.403151] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
  5202	  5183	[    4.429306] ACPI: PM: Preparing to enter system sleep state S5
  5203	  5184	c
  5204	  5185	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530045 0000100c
  5205	  5186	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530046 0000100c
  5206	  5187	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530047 00001001
  5207	  5188	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530048 00000000
  5208	  5189	[    4.403149] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5209	  5190	[    4.403151] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
  5210	  5191	GB202_R595_ATTEMPT_FAIL
  5211	  5192	[    4.448453] reboot: Power down
  5212	  5193	[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
  5213	  5194	[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
  5214	  5195	[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003e 00000000
  5215	  5196	[    4.474721] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
  5216	  5197	[    4.474721] nvidia_rs 0000:00:03.0: bringup note 47530040 00000006
  5217	  5198	[    4.474722] nvidia_rs 0000:00:03.0: bringup note 47530041 00000002
  5218	  5199	[    4.474722] nvidia_rs 0000:00:03.0: bringup note 47530042 00000000
  5219	  5200	[    4.474722] nvidia_rs 0000:00:03.0: bringup note 47530043 00000006
  5220	  5201	[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530044 0000100c
  5221	  5202	[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530045 0000100c
  5222	  5203	[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530046 0000100c
  5223	  5204	[    4.474724] nvidia_rs 0000:00:03.0: bringup note 47530047 00001001
  5224	  5205	[    4.474724] nvidia_rs 0000:00:03.0: bringup note 47530048 00000000
  5225	  5206	[    4.475128] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5226	  5207	[    4.475129] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
  5227	  5208	[    4.498434] ACPI: PM: Preparing to enter system sleep state S5
  5228	  5209	e 47530042 00000000
  5229	  5210	[    4.474722] nvidia_rs 0000:00:03.0: bringup note 47530043 00000006
  5230	  5211	[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530044 0000100c
  5231	  5212	[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530045 0000100c
  5232	  5213	[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530046 0000100c
  5233	  5214	[    4.474724] nvidia_rs 0000:00:03.0: bringup note 47530047 00001001
  5234	  5215	[    4.474724] nvidia_rs 0000:00:03.0: bringup note 47530048 00000000
  5235	  5216	[    4.475128] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5236	  5217	[    4.475129] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
  5237	  5218	GB202_R595_ATTEMPT_FAIL
  5238	  5219	[    4.519532] reboot: Power down
  5239	  5220	
  5240	  5221	exec
  5241	  5222	/bin/bash -lc "grep -nE 'pci 0000:00:0[34].0: \\[' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
  5242	  5223	 succeeded in 0ms:
  5243	  5224	253:[    0.180161] pci 0000:00:03.0: [10de:2bb1] type 00 class 0x030000 conventional PCI endpoint
  5244	  5225	261:[    0.182170] pci 0000:00:04.0: [10de:22e8] type 00 class 0x040300 PCIe Root Complex Integrated Endpoint
  5245	  5226	
  5246	  5227	exec
  5247	  5228	/bin/bash -lc "grep -n -E 'config|teardown|digest' reports/codex-review-r595-round37.md | tail -15" in /mnt/6tb/nvdriver
  5248	  5229	exec
  5249	  5230	/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2980,3069p'" in /mnt/6tb/nvdriver
  5250	  5231	exec
  5251	  5232	/bin/bash -lc 'nl -ba tools/blackwell/decode_r595_notes.py | head -155' in /mnt/6tb/nvdriver
  5252	  5233	 succeeded in 0ms:
  5253	  5234	3841:/bin/bash -lc "git grep -inE 'config_read_fail|diagnostic.only|optional config' -- 'reports/*analysis.md' 'tools/blackwell/*' | head -35; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2652,2688p'" in /mnt/6tb/nvdriver
  5254	  5235	3906:digest = Path('target/vm-gb202/module.sha256').read_text().strip()
  5255	  5236	3907:modern = modern.replace(start, start+'\\nGB202_R595_MODULE_SHA256='+digest)
  5256	  5237	3910:    variants['nonzero teardown exit'] = s.replace('47530007 00000000','47530007 00060005')
  5257	  5238	3912:    variants['crossed config delimiters'] = s.replace('GB202_R595_CONFIG_END\\n','').replace('GB202_R595_CONFIG_BEGIN','GB202_R595_CONFIG_END\\nGB202_R595_CONFIG_BEGIN').replace('GB202_R595_ATTEMPT_PASS','GB202_R595_ATTEMPT_PASS\\nGB202_R595_CONFIG_END')
  5258	  5239	3926:legacy nonzero teardown exit PASS
  5259	  5240	3928:legacy crossed config delimiters PASS
  5260	  5241	3930:boundary nonzero teardown exit PASS
  5261	  5242	3932:boundary crossed config delimiters PASS
  5262	  5243	3939:| High | **Both modes passed an explicit teardown failure.** Changing both copies of the driver’s exit note from `47530007 00000000` to `47530007 00060005` (teardown `-EIO`) still scored PASS. | [vfio_gb202_plan.py:293](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:293), [gsp_bringup.rs:2662](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2662), [gsp_bringup.rs:2682](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2682) | Reject a nonzero exit note for the attempted GPU even when stages 2 and 3 succeeded. |
  5263	  5244	3941:| High | **A damaged boundary silently selected legacy mode.** A boundary timestamped `4.940000`, later than both stages, correctly scored FAIL. Appending ` [truncated]` to that line changed the verdict to PASS with the same stages and module digest. | [vfio_gb202_plan.py:271](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:271), [vfio_gb202_plan.py:320](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:320) | Reject malformed boundary records. Require a valid boundary for archives known to emit one. |
  5264	  5245	3943:| Medium | **Both modes passed with the last `CONFIG_END` after PASS.** A stray `CONFIG_END` before `CONFIG_BEGIN` supplied the replay boundary while the actual config block was still open. | [vfio_gb202_plan.py:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275), [vfio_gb202_plan.py:279](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:279) | Require exactly one config block ordered `OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS`. |
  5265	  5246	3951:| High | **Both modes passed an explicit teardown failure.** Changing both copies of the driver’s exit note from `47530007 00000000` to `47530007 00060005` (teardown `-EIO`) still scored PASS. | [vfio_gb202_plan.py:293](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:293), [gsp_bringup.rs:2662](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2662), [gsp_bringup.rs:2682](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2682) | Reject a nonzero exit note for the attempted GPU even when stages 2 and 3 succeeded. |
  5266	  5247	3953:| High | **A damaged boundary silently selected legacy mode.** A boundary timestamped `4.940000`, later than both stages, correctly scored FAIL. Appending ` [truncated]` to that line changed the verdict to PASS with the same stages and module digest. | [vfio_gb202_plan.py:271](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:271), [vfio_gb202_plan.py:320](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:320) | Reject malformed boundary records. Require a valid boundary for archives known to emit one. |
  5267	  5248	3955:| Medium | **Both modes passed with the last `CONFIG_END` after PASS.** A stray `CONFIG_END` before `CONFIG_BEGIN` supplied the replay boundary while the actual config block was still open. | [vfio_gb202_plan.py:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275), [vfio_gb202_plan.py:279](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:279) | Require exactly one config block ordered `OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS`. |
  5268	  5249	
  5269	  5250	 succeeded in 0ms:
  5270	  5251	     1	#!/usr/bin/env python3
  5271	  5252	     2	"""Decode the R595 bring-up notes (`bringup note 4753xxxx vvvvvvvv`) of a GB202 attempt log.
  5272	  5253	     3	
  5273	  5254	     4	    decode_r595_notes.py reports/blackwell-gb202-r595-attempt-serial.log
  5274	  5255	     5	
  5275	  5256	     6	Read-only. Each note appears twice in an attempt log (console + the guest's dmesg grep);
  5276	  5257	     7	the first occurrence of each id is used. Layout: src/nvidia/kernel/gsp_bringup.rs
  5277	  5258	     8	(NOTE_*), `gsp_boot_r595::r595_failure_snapshot`, `gsp_fsp::last_response_fields`,
  5278	  5259	     9	`gsp_boot_r595::diag`.
  5279	  5260	    10	"""
  5280	  5261	    11	from __future__ import annotations
  5281	  5262	    12	
  5282	  5263	    13	import re
  5283	  5264	    14	import sys
  5284	  5265	    15	
  5285	  5266	    16	STEPS = {1: "start (FSP/COT)", 2: "send GSP_SET_SYSTEM_INFO", 3: "send SET_REGISTRY",
  5286	  5267	    17	         4: "confirm running (lockdown/FMC/mailbox/CPUCTL)", 5: "link status queue",
  5287	  5268	    18	         6: "wait INIT_DONE", 7: "done"}
  5288	  5269	    19	SNAPSHOT = ["step", "status", "MAILBOX0", "MAILBOX1", "RISCV_CPUCTL", "HWCFG2",
  5289	  5270	    20	            "GSP_FMC_ERROR", "FSP_BOOT_SCRATCH", "elem.seqNum", "elem.elemCount",
  5290	  5271	    21	            "rpc.header_version", "rpc.length", "rpc.function", "rpc.rpc_result",
  5291	  5272	    22	            "last_rx_reject", "statq.read_ptr", "statq.write_ptr", "cmdq.write_ptr",
  5292	  5273	    23	            "cmdq.read_ptr(GSP)", "rx_records", "rx_hist[-4]", "rx_hist[-3]", "rx_hist[-2]",
  5293	  5274	    24	            "rx_hist[-1]", "load_exec", "fsp.nvdm_type", "fsp.taskId", "fsp.commandNvdmType",
  5294	  5275	    25	            "fsp.errorCode"]
  5295	  5276	    26	REJECT = {1: "element count", 2: "incomplete record", 3: "checksum", 4: "sequence",
  5296	  5277	    27	          5: "RPC length", 6: "consume"}
  5297	  5278	    28	FUNCS = {0x1001: "GSP_INIT_DONE", 0x1002: "GSP_RUN_CPU_SEQUENCER", 0x1006: "OS_ERROR_LOG",
  5298	  5279	    29	         0x100c: "UCODE_LIBOS_PRINT", 0x101c: "GSP_LOCKDOWN_NOTICE",
  5299	  5280	    30	         0x1020: "GSP_POST_NOCAT_RECORD", 0x1025: "FORCED_DRIVER_SHUTDOWN",
  5300	  5281	    31	         0x1026: "GSP_LOAD_EXEC_GENERIC_BOOTLOADER", 0x1027: "GSP_LOAD_EXEC_HS_BINARY",
  5301	  5282	    32	         0x1029: "PMU_HALTED", 0x101a: "PFM_REQ_HNDLR_STATE_SYNC_CALLBACK", 0x41: "GET_GSP_STATIC_INFO", 0x48: "GSP_SET_SYSTEM_INFO",
  5302	  5283	    33	         0x49: "SET_REGISTRY", 0x47: "CONTINUATION_RECORD"}
  5303	  5284	    34	
  5304	  5285	    35	
  5305	  5286	    36	def main(path: str) -> int:
  5306	  5287	    37	    notes: dict[int, int] = {}
  5307	  5288	    38	    order: list[int] = []
  5308	  5289	    39	    unload: list[int] = []
  5309	  5290	    40	    seen: set[tuple[str, str, int, int]] = set()
  5310	  5291	    41	    pat = r"\[\s*([0-9.]+)\] \S+ (\S+): bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})"
  5311	  5292	    42	    for m in re.finditer(pat, open(path, errors="replace").read()):
  5312	  5293	    43	        k, v = int(m.group(3), 16), int(m.group(4), 16)
  5313	  5294	    44	        # The guest replays dmesg after the open: same timestamp, BDF, id and value.
  5314	  5295	    45	        rec = (m.group(1), m.group(2), k, v)
  5315	  5296	    46	        if rec in seen:
  5316	  5297	    47	            continue
  5317	  5298	    48	        seen.add(rec)
  5318	  5299	    49	        if k == 0x47530001:  # stages repeat legitimately; keep them in order
  5319	  5300	    50	            order.append(v)
  5320	  5301	    51	        if k == 0x47530005:  # unload status, then teardown verdict (dead000x)
  5321	  5302	    52	            unload.append(v)
  5322	  5303	    53	        notes.setdefault(k, v)
  5323	  5304	    54	    print("stages:", order)
  5324	  5305	    55	    print("unload+halt status / teardown verdict notes (0x47530005, 0 = unload RPC ok AND halted):",
  5325	  5306	    56	          " ".join(f"0x{v:08x}" for v in unload))
  5326	  5307	    57	    for k, label in [(0x47530002, "fw family"), (0x47530003, "fw image byte count (or -errno)"),
  5327	  5308	    58	                     (0x47530023, "guest-info version (major<<8|minor)"),
  5328	  5309	    59	                     (0x47530020, "static info: FB MiB"),
  5329	  5310	    60	                     (0x47530021, "static info: hInternalClient"),
  5330	  5311	    61	                     (0x47530022, "POST-INIT FAILURE status (primary boot error)"),
  5331	  5312	    62	                     (0x47530006, "unload state (b0 halted, b1 suspended)"),
  5332	  5313	    63	                     (0x47530004, "other GSP events seen during the INIT_DONE wait (count)")]:
  5333	  5314	    64	        if k in notes:
  5334	  5315	    65	            print(f"{label}: 0x{notes[k]:08x}")
  5335	  5316	    66	    if 0x47530007 in notes:
  5336	  5317	    67	        v = notes[0x47530007]
  5337	  5318	    68	        phases = {0: "entry (bootstrap/claim/recovery latch/firmware)", 1: "admission", 2: "prepare (alloc/staging)", 3: "pre-boot checks",
  5338	  5319	    69	                  4: "bus master", 5: "boot (FSP/COT .. unload)", 6: "teardown"}
  5339	  5320	    70	        print("boot exit (0x47530007):", "success" if v == 0 else
  5340	  5321	    71	              f"phase {v >> 16} {phases.get(v >> 16, '?')}, errno -{v & 0xffff}")
  5341	  5322	    72	    else:
  5342	  5323	    73	        print("boot exit (0x47530007): missing (the boot never returned, or an older module)")
  5343	  5324	    74	    fl = [notes.get(0x47530008 + i) for i in range(4)]
  5344	  5325	    75	    if any(v is not None for v in fl):
  5345	  5326	    76	        f = lambda v: "missing" if v is None else f"0x{v:08x}"
  5346	  5327	    77	        print(f"FB hub sysmem flush: at admission LO {f(fl[0])} HI {f(fl[1])} (must be 0/0); "
  5347	  5328	    78	              f"programmed readback LO {f(fl[2])} HI {f(fl[3])}")
  5348	  5329	    79	    verdicts = {0xdead0001: "parked: COT sent, HALTED not seen", 0xdead0002: "clock-boost disable failed",
  5349	  5330	    80	                0xdead0003: "buffer release failed (parked)", 0xdead0004: "bus-master clear failed",
  5350	  5331	    81	                0xdead0005: "clock-boost disable skipped: register lock unavailable",
  5351	  5332	    82	                0xdead0006: "sysmem-flush registers not restored (parked)",
  5352	  5333	    83	                0xdead0007: "transactions still pending after bus-master clear (parked)"}
  5353	  5334	    84	    for v in unload:
  5354	  5335	    85	        if v in verdicts:
  5355	  5336	    86	            print(f"  0x{v:08x}: {verdicts[v]}")
  5356	  5337	    87	    snap = [notes.get(0x47530030 + i) for i in range(len(SNAPSHOT))]
  5357	  5338	    88	    if snap[0] is not None:
  5358	  5339	    89	        print("-- R595 failure snapshot --")
  5359	  5340	    90	        for name, v in zip(SNAPSHOT, snap):
  5360	  5341	    91	            if v is None:
  5361	  5342	    92	                continue
  5362	  5343	    93	            extra = ""
  5363	  5344	    94	            if v == 0xfffffffe and name in ("MAILBOX0", "MAILBOX1", "RISCV_CPUCTL"):
  5364	  5345	    95	                extra = "not read (GSP target mask still held by FSP)"
  5365	  5346	    96	            elif name == "step":
  5366	  5347	    97	                extra = STEPS.get(v, "?")
  5367	  5348	    98	            elif name in ("rpc.function",) or name.startswith("rx_hist"):
  5368	  5349	    99	                extra = FUNCS.get(v, "")
  5369	  5350	   100	            elif name == "last_rx_reject" and v:
  5370	  5351	   101	                extra = f"{REJECT.get(v >> 24, '?')}, elemCount {(v >> 16) & 0xff}, seq {v & 0xffff}"
  5371	  5352	   102	            elif name == "fsp.nvdm_type" and v == 0xff:
  5372	  5353	   103	                extra = "response unavailable (none received, or unparsable)"
  5373	  5354	   104	            elif name == "load_exec" and v:
  5374	  5355	   105	                extra = f"{v >> 16} request(s), last {FUNCS.get(v & 0xffff, hex(v & 0xffff))}"
  5375	  5356	   106	            print(f"  {name:22} 0x{v:08x} {extra}")
  5376	  5357	   107	    ev = [notes.get(0x47530050 + i) for i in range(40)]
  5377	  5358	   108	    if any(w is not None for w in ev):
  5378	  5359	   109	        print("-- boot events --")
  5379	  5360	   110	        fmt = lambda w: "missing" if w is None else str(w)
  5380	  5361	   111	        print(f"  load_exec 0x{ev[0] or 0:08x}, OS_ERROR_LOG count {fmt(ev[1])}, "
  5381	  5362	   112	              f"exceptType/Xid {fmt(ev[2])}, prev Xid {fmt(ev[3])}")
  5382	  5363	   113	        text = b""
  5383	  5364	   114	        complete = True
  5384	  5365	   115	        for w in ev[4:20]:
  5385	  5366	   116	            if w is None:
  5386	  5367	   117	                complete = False
  5387	  5368	   118	                break
  5388	  5369	   119	            text += w.to_bytes(4, "little")
  5389	  5370	   120	        text = text.split(b"\0")[0]
  5390	  5371	   121	        tail = "" if complete else " [incomplete: words missing]"
  5391	  5372	   122	        print(f"  first error text: {text.decode(errors='replace')!r}{tail}")
  5392	  5373	   123	        hs = ev[20:40]
  5393	  5374	   124	        if any(hs):
  5394	  5375	   125	            names = ["imemPhysAddr.lo", "imemPhysAddr.hi", "dmemPhysAddr.lo", "dmemPhysAddr.hi",
  5395	  5376	   126	                     "reserved64", "reserved64", "reserved64", "reserved64", "ucodeImemVA",
  5396	  5377	   127	                     "ucodeImemPA", "ucodeImemSize", "ucodeDmemVA", "ucodeDmemPA",
  5397	  5378	   128	                     "ucodeDmemSize", "hsSigDmemAddr", "engineIdMask", "ucodeId",
  5398	  5379	   129	                     "reserved32", "reserved32", "reserved32"]
  5399	  5380	   130	            print("  first GSP_LOAD_EXEC_HS_BINARY params:")
  5400	  5381	   131	            for n, w in zip(names, hs):
  5401	  5382	   132	                print(f"    {n:16} {'missing' if w is None else f'0x{w:08x}'}")
  5402	  5383	   133	    diag = [notes.get(0x47530010 + i) for i in range(8)]
  5403	  5384	   134	    if diag[0] is not None:
  5404	  5385	   135	        names = ["stage", "status", "FSP_BOOT_SCRATCH", "GSP_FMC_ERROR", "MAILBOX0", "MAILBOX1",
  5405	  5386	   136	                 "HWCFG2", "RISCV_CPUCTL"]
  5406	  5387	   137	        print("-- GB20x FSP diag --")
  5407	  5388	   138	        for n, d in zip(names, diag):
  5408	  5389	   139	            if d is None:
  5409	  5390	   140	                print(f"  {n:16} missing")
  5410	  5391	   141	            elif d == 0xfffffffe and (n in ("MAILBOX0", "MAILBOX1", "RISCV_CPUCTL")
  5411	  5392	   142	                                      or diag[0] == 1):  # SigningMaterial: nothing captured
  5412	  5393	   143	                print(f"  {n:16} not read" + (" (GSP target mask still held by FSP)"
  5413	  5394	   144	                                               if diag[0] != 1 else " (refused before GPU access)"))
  5414	  5395	   145	            else:
  5415	  5396	   146	                print(f"  {n:16} 0x{d:08x}")
  5416	  5397	   147	    return 0
  5417	  5398	   148	
  5418	  5399	   149	
  5419	  5400	   150	if __name__ == "__main__":
  5420	  5401	   151	    sys.exit(main(sys.argv[1]))
  5421	  5402	
  5422	  5403	 succeeded in 0ms:
  5423	  5404	  2980	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  5424	  5405	  2981	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  5425	  5406	  2982	        // rest, as stock does; the unload below runs either way.
  5426	  5407	  2983	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  5427	  5408	  2984	            sequence: done.next_rpc_sequence,
  5428	  5409	  2985	            // `pRpc->bFatalError` is not cleared by INIT_DONE: a fatal event during the wait
  5429	  5410	  2986	            // refuses further RPCs (`_kgspRpcSanityCheck`); the unload still awaits HALTED.
  5430	  5411	  2987	            fatal: done.reset_required_events != 0,
  5431	  5412	  2988	        };
  5432	  5413	  2989	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  5433	  5414	  2990	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  5434	  5415	  2991	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  5435	  5416	  2992	            &mut host,
  5436	  5417	  2993	            &mut state.r595_q,
  5437	  5418	  2994	            &mut mem,
  5438	  5419	  2995	            &mut state.r595_elem,
  5439	  5420	  2996	            &mut rpc,
  5440	  5421	  2997	            &mut state.r595_guest_info,
  5441	  5422	  2998	            send,
  5442	  5423	  2999	            reply,
  5443	  5424	  3000	        )
  5444	  5425	  3001	        .and_then(|(major, minor)| {
  5445	  5426	  3002	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  5446	  5427	  3003	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  5447	  5428	  3004	                &mut host,
  5448	  5429	  3005	                &mut state.r595_q,
  5449	  5430	  3006	                &mut mem,
  5450	  5431	  3007	                &mut state.r595_elem,
  5451	  5432	  3008	                &mut rpc,
  5452	  5433	  3009	                send,
  5453	  5434	  3010	                reply,
  5454	  5435	  3011	                &mut state.r595_static_info,
  5455	  5436	  3012	            )
  5456	  5437	  3013	        });
  5457	  5438	  3014	        let info = &state.r595_static_info;
  5458	  5439	  3015	        match &post_init {
  5459	  5440	  3016	            Ok(()) => unsafe {
  5460	  5441	  3017	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  5461	  5442	  3018	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  5462	  5443	  3019	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  5463	  5444	  3020	            },
  5464	  5445	  3021	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  5465	  5446	  3022	        }
  5466	  5447	  3023	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  5467	  5448	  3024	            keep = Some(rpc);
  5468	  5449	  3025	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  5469	  5450	  3026	            return Ok(());
  5470	  5451	  3027	        }
  5471	  5452	  3028	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  5472	  5453	  3029	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  5473	  5454	  3030	        // awaited. A clean halt lets the buffers go back.
  5474	  5455	  3031	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  5475	  5456	  3032	            &mut host,
  5476	  5457	  3033	            &mut state.r595_q,
  5477	  5458	  3034	            &mut mem,
  5478	  5459	  3035	            &mut state.r595_elem,
  5479	  5460	  3036	            &mut rpc,
  5480	  5461	  3037	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  5481	  5462	  3038	        );
  5482	  5463	  3039	        halted = unloaded.halted;
  5483	  5464	  3040	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  5484	  5465	  3041	        // halt still lets the buffers go, but the reset requirement must outlive them.
  5485	  5466	  3042	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  5486	  5467	  3043	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  5487	  5468	  3044	            r595_latch_recovery(gpu_id);
  5488	  5469	  3045	        }
  5489	  5470	  3046	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  5490	  5471	  3047	        // the suspend / HALTED observations (bit 1 / bit 0).
  5491	  5472	  3048	        unsafe {
  5492	  5473	  3049	            nv_rs_bringup_note(
  5493	  5474	  3050	                pci,
  5494	  5475	  3051	                NOTE_GSP_UNLOAD,
  5495	  5476	  3052	                match unloaded.status {
  5496	  5477	  3053	                    Ok(()) => 0,
  5497	  5478	  3054	                    Err(s) => 0x8000_0000 | s.0,
  5498	  5479	  3055	                },
  5499	  5480	  3056	            );
  5500	  5481	  3057	            nv_rs_bringup_note(
  5501	  5482	  3058	                pci,
  5502	  5483	  3059	                NOTE_GSP_UNLOAD_STATE,
  5503	  5484	  3060	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  5504	  5485	  3061	            );
  5505	  5486	  3062	        }
  5506	  5487	  3063	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  5507	  5488	  3064	        // follows does not replace it.
  5508	  5489	  3065	        post_init.map_err(status_errno)?;
  5509	  5490	  3066	        unloaded.status.map_err(status_errno)?;
  5510	  5491	  3067	        unsafe {
  5511	  5492	  3068	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  5512	  5493	  3069	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  5513	  5494	
  5514	  5495	exec
  5515	  5496	/bin/bash -lc "nl -ba tools/blackwell/test_vfio_score.py | sed -n '52,66p'" in /mnt/6tb/nvdriver
  5516	  5497	exec
  5517	  5498	/bin/bash -lc "grep -nE 'sh: can.t open|47530005 dead0001' reports/blackwell-gb202-r595-attempt-1-serial.log | head" in /mnt/6tb/nvdriver
  5518	  5499	 succeeded in 0ms:
  5519	  5500	448:sh: can't open /[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5520	  5501	455:[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5521	  5502	
  5522	  5503	 succeeded in 0ms:
  5523	  5504	    52	
  5524	  5505	    53	
  5525	  5506	    54	def boundary_case(base: str, stage2_before: bool) -> str:
  5526	  5507	    55	    """A newer-archive log: the boundary record in the replay, stages around it."""
  5527	  5508	    56	    lines = base.split("\n")
  5528	  5509	    57	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  5529	  5510	    58	    bnd = "[    0.440000] nvrs-attempt-boundary"
  5530	  5511	    59	    if stage2_before:
  5531	  5512	    60	        # Stage 2 replayed before the boundary (and with an older timestamp).
  5532	  5513	    61	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
  5533	  5514	    62	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
  5534	  5515	    63	        lines.insert(ce + 2, bnd)
  5535	  5516	    64	    else:
  5536	  5517	    65	        lines.insert(ce + 1, bnd)
  5537	  5518	    66	    return "\n".join(lines)
  5538	  5519	
  5539	  5520	exec
  5540	  5521	/bin/bash -lc "grep -inE 'config_read_fail|diagnostic.only|optional config' reports/codex-review-r595-round37.md | cut -c1-250 | tail -18" in /mnt/6tb/nvdriver
  5541	  5522	 succeeded in 0ms:
  5542	  5523	278:   230	   209	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
  5543	  5524	577:   529	    65	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  5544	  5525	778:   730	   152	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)")
  5545	  5526	1126:  1078	   500	    63	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  5546	  5527	1634:  1586	    65	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  5547	  5528	2319:    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  5548	  5529	2375:   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
  5549	  5530	2988:   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
  5550	  5531	3219:    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  5551	  5532	3420:/bin/bash -lc "rg -n 'CONFIG_READ_FAIL|BDF|panic|error note' reports/codex-review-r595-round36.md | cut -c1-300 | tail -24" in /mnt/6tb/nvdriver
  5552	  5533	3841:/bin/bash -lc "git grep -inE 'config_read_fail|diagnostic.only|optional config' -- 'reports/*analysis.md' 'tools/blackwell/*' | head -35; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2652,2688p'" in /mnt/6tb/nvdriver
  5553	  5534	
  5554	  5535	exec
  5555	  5536	/bin/bash -lc "python3 -B - <<'PY'
  5556	  5537	import contextlib, io, json, re, runpy
  5557	  5538	from pathlib import Path
  5558	  5539	from unittest.mock import Mock
  5559	  5540	t = runpy.run_path('tools/blackwell/test_vfio_score.py')
  5560	  5541	score = runpy.run_path(str(t['PLAN']))['score']
  5561	  5542	def verdict(text, rc=\"0\", details=False):
  5562	  5543	    def file(body):
  5563	  5544	        p = Mock(spec=Path)
  5564	  5545	        p.is_file.return_value = True
  5565	  5546	        p.read_text.return_value = body
  5566	  5547	        return p
  5567	  5548	    with contextlib.redirect_stdout(io.StringIO()) as out:
  5568	  5549	        code = score(file(text),file(rc))
  5569	  5550	    j = json.loads(out.getvalue())
  5570	  5551	    assert (j['verdict']==\"PASS\") == (code==0)
  5571	  5552	    return j if details else j['verdict']
  5572	  5553	t['main'].__globals__['verdict'] = verdict
  5573	  5554	with contextlib.redirect_stdout(io.StringIO()) as results:
  5574	  5555	    assert t['main']()==0
  5575	  5556	print('fixtures',len(results.getvalue().splitlines()))
  5576	  5557	base = t['PASS_LOG'].read_text()
  5577	  5558	start = 'GB202_R595_ATTEMPT_START level=1'
  5578	  5559	digest = 'GB202_R595_MODULE_SHA256='+Path('target/vm-gb202/module.sha256').read_text().strip()
  5579	  5560	modern=t['boundary_case'](base,False).replace('0.440000] nvrs','0.443000] nvrs').replace(start,start+'\\n'+digest)
  5580	  5561	oldexit='[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000'
  5581	  5562	enum=next(l for l in base.splitlines() if '[10de:2bb1]' in l)
  5582	  5563	fail_note=next(l for l in Path('reports/blackwell-gb202-r595-attempt-1-serial.log').read_text().splitlines() if l.startswith(\"sh: can't open /[\"))
  5583	  5564	stage2line=next(l for l in base.splitlines() if l.endswith('47530001 00000002'))
  5584	  5565	for mode,s in [('legacy',base),('boundary',modern)]:
  5585	  5566	    cand = {
  5586	  5567	     'control':s,
  5587	  5568	     'exit before START only':s.replace('GB202_R595_OPEN_'+oldexit+'\\nRC=0','GB202_R595_OPEN_RC=0').replace(oldexit+'\\n','').replace(start,oldexit.replace('4.936387','0.440000')+'\\n'+start),
  5588	  5569	     'unload RPC error':s.replace('47530005 00000000','47530005 80000040'),
  5589	  5570	     'HALTED clear':s.replace('47530006 00000003','47530006 00000002'),
  5590	  5571	     'post-init err':s.replace('47530020 00017e5f','47530022 00000040'),
  5591	  5572	     'interleaved park note':s.replace('GB202_R595_CONFIG_END\\n','GB202_R595_CONFIG_END\\n'+fail_note+'\\n'),
  5592	  5573	     'wrong PCI identity before START':s.replace(enum,enum.replace('10de:2bb1','10de:22e8'))+'\\n'+enum+'\\n',
  5593	  5574	     'config read fail':re.sub('(?<=GB202_R595_CONFIG_BEGIN\\n).*?(?=GB202_R595_CONFIG_END)','GB202_R595_CONFIG_READ_FAIL\\n',s,flags=re.S),
  5594	  5575	     'panic at shutdown':s[:s.index('[    4.950571]')]+'[    4.950571] Kernel panic - not syncing: Fatal exception\\n',
  5595	  5576	     'stages predating init':s.replace('3.660162]','0.420001]').replace('4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001','0.420002] nvidia_rs 0000:00:03.0: bringup note 47530001').replace('0.443000] nvrs','0.420000] nvrs'),
  5596	  5577	    }
  5597	  5578	    if mode=='legacy':
  5598	  5579	        cand['same pre-START note with timestamp padding changed']=s.replace(start,stage2line.replace('[    3.','[ 3.')+'\\n'+start)
  5599	  5580	    if mode=='boundary':
  5600	  5581	        cand['wrong module digest']=s.replace(digest,'GB202_R595_MODULE_SHA256='+'0'*64)
  5601	  5582	        cand['missing module digest']=s.replace(digest+'\\n','')
  5602	  5583	    for name,c in cand.items():
  5603	  5584	        assert name=='control' or c"'!=s
  5604	  5585	        print(mode,name,verdict(c))
  5605	  5586	PY' in /mnt/6tb/nvdriver
  5606	  5587	 succeeded in 0ms:
  5607	  5588	fixtures 26
  5608	  5589	legacy control PASS
  5609	  5590	legacy exit before START only PASS
  5610	  5591	legacy unload RPC error PASS
  5611	  5592	legacy HALTED clear PASS
  5612	  5593	legacy post-init err PASS
  5613	  5594	legacy interleaved park note PASS
  5614	  5595	legacy wrong PCI identity before START PASS
  5615	  5596	legacy config read fail PASS
  5616	  5597	legacy panic at shutdown PASS
  5617	  5598	legacy stages predating init PASS
  5618	  5599	legacy same pre-START note with timestamp padding changed PASS
  5619	  5600	boundary control PASS
  5620	  5601	boundary exit before START only PASS
  5621	  5602	boundary unload RPC error PASS
  5622	  5603	boundary HALTED clear PASS
  5623	  5604	boundary post-init err PASS
  5624	  5605	boundary interleaved park note PASS
  5625	  5606	boundary wrong PCI identity before START PASS
  5626	  5607	boundary config read fail PASS
  5627	  5608	boundary panic at shutdown PASS
  5628	  5609	boundary stages predating init PASS
  5629	  5610	boundary wrong module digest FAIL
  5630	  5611	boundary missing module digest PASS
  5631	  5612	
  5632	  5613	exec
  5633	  5614	/bin/bash -lc "python3 -B - <<'PY'
  5634	  5615	import contextlib,io,json,runpy
  5635	  5616	from pathlib import Path
  5636	  5617	from unittest.mock import Mock
  5637	  5618	t=runpy.run_path('tools/blackwell/test_vfio_score.py')
  5638	  5619	score=runpy.run_path(str(t['PLAN']))['score']
  5639	  5620	def f(x):
  5640	  5621	    q=Mock(spec=Path)
  5641	  5622	    q.is_file.return_value=True
  5642	  5623	    q.read_text.return_value=x
  5643	  5624	    return q
  5644	  5625	base=t['PASS_LOG'].read_text()
  5645	  5626	before='GB202_R595_OPEN_'
  5646	  5627	live=next(l for l in Path('reports/blackwell-gb202-r595-attempt-1-serial.log').read_text().splitlines() if l.startswith(\"sh: can't open /[\"))
  5647	  5628	p=base.index(before)
  5648	  5629	a=base[:p]+live+'\\ndev/nvidia-rs-0000:00:03.0: Input/output error\\n'+base[p:]
  5649	  5630	b=t['boundary_case'](a,False).replace('0.440000] nvrs','0.443000] nvrs').replace('ATTEMPT_START level=1','ATTEMPT_START level=1\\nGB202_R595_MODULE_SHA256='+Path('target/vm-gb202/module.sha256').read_text().strip())
  5650	  5631	for s in [a,b]:
  5651	  5632	    with contextlib.redirect_stdout(io.StringIO()) as out:
  5652	  5633	        score(f(s),f('0'))
  5653	  5634	    print(json.loads(out.getvalue())['verdict'])
  5654	  5635	PY" in /mnt/6tb/nvdriver
  5655	  5636	 succeeded in 0ms:
  5656	  5637	PASS
  5657	  5638	PASS
  5658	  5639	
  5659	  5640	codex
  5660	  5641	| Severity | Finding | Evidence (file:line) | Fix |
  5661	  5642	|---|---|---|---|
  5662	  5643	| High | Both modes returned PASS with the GPU’s only zero `47530007` **before START**. The scored attempt had no successful exit record. | [vfio_gb202_plan.py:290](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:290) | Require the GPU’s zero exit after stage 3 in the same replay, before PASS. |
  5663	  5644	| High | Both modes returned PASS for three independent driver failures: unload status `47530005 80000040`, HALTED clear (`47530006 00000002`), and post-init error `47530022 00000040`. | [vfio_gb202_plan.py:285](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:285), [post-init error:3021](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3021), [unload status and HALTED encoding:3052](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3052) | Reject an attempt whose driver records contradict stage 3 on any of these conditions. |
  5664	  5645	| High | Both modes returned PASS after inserting attempt 1’s actual interleaved `47530005 dead0001` line and shell open error. The shell prefix hides the park note from `fullmatch`. | [captured failure:448](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-1-serial.log:448), [vfio_gb202_plan.py:285](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:285) | Fail closed on unresolved interleaved failure notes. Keep positive evidence restricted to complete records. |
  5665	  5646	| High | Both modes accepted stages timestamped `0.420001` and `0.420002`, before `/init` ran at `0.441200`. Boundary mode accepted a boundary at `0.420000`. Legacy also accepted a pre-START copy when only timestamp padding differed. | [guest init:438](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:438), [boundary check:339](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:339), [legacy comparison:345](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:345) | Use the guest’s `/init` timestamp as a lower bound and compare parsed legacy records independently of padding. |
  5666	  5647	| High | Boundary mode rejected a wrong module digest, then returned PASS when just that digest line was deleted. | [vfio_gb202_plan.py:260](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:260), [guest digest emission:46](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:46) | Require exactly one matching digest whenever a boundary selects the newer archive format. |
  5667	  5648	| High | Both modes returned PASS when the pre-START enumeration identified the scored BDF as `10de:22e8` and its only `10de:2bb1` enumeration appeared after power-down. | [vfio_gb202_plan.py:279](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:279) | Resolve the GPU from pre-START enumeration and reject conflicting device IDs for that BDF. |
  5668	  5649	| High | Both modes returned PASS with QEMU rc `0` when the log ended in `Kernel panic - not syncing` immediately after the guest PASS marker. | [vfio_gb202_plan.py:349](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:349), [captured clean power-down:495](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:495) | Reject explicit guest panics through the end of the log. |
  5669	  5650	| Medium | Both modes returned PASS with `GB202_R595_CONFIG_READ_FAIL` as the entire config block. The result omitted the capture failure. | [vfio_gb202_plan.py:248](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:248), [guest read-failure branch:66](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:66) | Surface the config-read failure explicitly and require a successful read for a complete capture. |
  5670	  5651	
  5671	  5652	OPEN
  5672	  5653	tokens used
  5673	  5654	56,155
  5674	  5655	| Severity | Finding | Evidence (file:line) | Fix |
  5675	  5656	|---|---|---|---|
  5676	  5657	| High | Both modes returned PASS with the GPU’s only zero `47530007` **before START**. The scored attempt had no successful exit record. | [vfio_gb202_plan.py:290](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:290) | Require the GPU’s zero exit after stage 3 in the same replay, before PASS. |
  5677	  5658	| High | Both modes returned PASS for three independent driver failures: unload status `47530005 80000040`, HALTED clear (`47530006 00000002`), and post-init error `47530022 00000040`. | [vfio_gb202_plan.py:285](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:285), [post-init error:3021](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3021), [unload status and HALTED encoding:3052](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3052) | Reject an attempt whose driver records contradict stage 3 on any of these conditions. |
  5678	  5659	| High | Both modes returned PASS after inserting attempt 1’s actual interleaved `47530005 dead0001` line and shell open error. The shell prefix hides the park note from `fullmatch`. | [captured failure:448](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-1-serial.log:448), [vfio_gb202_plan.py:285](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:285) | Fail closed on unresolved interleaved failure notes. Keep positive evidence restricted to complete records. |
  5679	  5660	| High | Both modes accepted stages timestamped `0.420001` and `0.420002`, before `/init` ran at `0.441200`. Boundary mode accepted a boundary at `0.420000`. Legacy also accepted a pre-START copy when only timestamp padding differed. | [guest init:438](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:438), [boundary check:339](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:339), [legacy comparison:345](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:345) | Use the guest’s `/init` timestamp as a lower bound and compare parsed legacy records independently of padding. |
  5680	  5661	| High | Boundary mode rejected a wrong module digest, then returned PASS when just that digest line was deleted. | [vfio_gb202_plan.py:260](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:260), [guest digest emission:46](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:46) | Require exactly one matching digest whenever a boundary selects the newer archive format. |
  5681	  5662	| High | Both modes returned PASS when the pre-START enumeration identified the scored BDF as `10de:22e8` and its only `10de:2bb1` enumeration appeared after power-down. | [vfio_gb202_plan.py:279](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:279) | Resolve the GPU from pre-START enumeration and reject conflicting device IDs for that BDF. |
  5682	  5663	| High | Both modes returned PASS with QEMU rc `0` when the log ended in `Kernel panic - not syncing` immediately after the guest PASS marker. | [vfio_gb202_plan.py:349](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:349), [captured clean power-down:495](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:495) | Reject explicit guest panics through the end of the log. |
  5683	  5664	| Medium | Both modes returned PASS with `GB202_R595_CONFIG_READ_FAIL` as the entire config block. The result omitted the capture failure. | [vfio_gb202_plan.py:248](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:248), [guest read-failure branch:66](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:66) | Surface the config-read failure explicitly and require a successful read for a complete capture. |
  5684	  5665	
  5685	  5666	OPEN
  5686	  5667	
  5687	  5668	 succeeded in 0ms:
  5688	  5669	/bin/bash: line 1: rg: command not found
  5689	  5670	
  5690	  5671	exec
  5691	  5672	/bin/bash -lc 'ls tools/blackwell' in /mnt/6tb/nvdriver
  5692	  5673	exec
  5693	  5674	/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh | head -175' in /mnt/6tb/nvdriver
  5694	  5675	 succeeded in 0ms:
  5695	  5676	__pycache__
  5696	  5677	build.sh
  5697	  5678	build_gb202_initramfs.sh
  5698	  5679	build_gb202_oracle_initramfs.sh
  5699	  5680	compare.py
  5700	  5681	decode_r595_notes.py
  5701	  5682	gpu_busy.c
  5702	  5683	h2d_sweep.c
  5703	  5684	hymt3_bench.py
  5704	  5685	link_watch.sh
  5705	  5686	llm_driver_bench.c
  5706	  5687	llm_kernels.cu
  5707	  5688	oracle_diff.py
  5708	  5689	rerun_after_iommu_pt.sh
  5709	  5690	test_vfio_score.py
  5710	  5691	vfio_gb202_plan.py
  5711	  5692	
  5712	  5693	 succeeded in 0ms:
  5713	  5694	     1	#!/bin/sh
  5714	  5695	     2	# Builds the disposable-guest initramfs for ONE R595 GSP boot attempt on GB202
  5715	  5696	     3	# (tools/blackwell/vfio_gb202_plan.py). Offline: touches no GPU, binds nothing.
  5716	  5697	     4	#
  5717	  5698	     5	#   build_gb202_initramfs.sh <gate-enabled nvidia_rs.ko> [bringup level 1..8]
  5718	  5699	     6	#
  5719	  5700	     7	# The guest loads the module for the single 10de:2bb1 function it sees, opens its node
  5720	  5701	     8	# exactly once, prints every 4753xxxx bring-up note and one verdict line, and powers off:
  5721	  5702	     9	#   GB202_R595_ATTEMPT_PASS   only for note 47530001 00000003 (INIT_DONE, unload, HALTED)
  5722	  5703	    10	#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
  5723	  5704	    11	set -eu
  5724	  5705	    12	ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
  5725	  5706	    13	KO=${1:?usage: $0 <gate-enabled nvidia_rs.ko> [level]}
  5726	  5707	    14	LEVEL=${2:-1}
  5727	  5708	    15	case "$LEVEL" in [1-8]) ;; *) echo "ERROR: level must be 1..8" >&2; exit 1 ;; esac
  5728	  5709	    16	OUT="$ROOT/target/vm-gb202"
  5729	  5710	    17	FS="$OUT/root"
  5730	  5711	    18	FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
  5731	  5712	    19	KREL=$(uname -r)
  5732	  5713	    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
  5733	  5714	    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
  5734	  5715	    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
  5735	  5716	    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
  5736	  5717	    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
  5737	  5718	    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
  5738	  5719	    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
  5739	  5720	    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
  5740	  5721	    28	    exit 1
  5741	  5722	    29	fi
  5742	  5723	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
  5743	  5724	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
  5744	  5725	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  5745	  5726	    33	cp "$KO" "$FS/nvidia_rs.ko"
  5746	  5727	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  5747	  5728	    35	cat > "$FS/init" <<INIT
  5748	  5729	    36	#!/bin/busybox sh
  5749	  5730	    37	/bin/busybox --install -s /bin
  5750	  5731	    38	mount -t proc proc /proc
  5751	  5732	    39	mount -t sysfs sysfs /sys
  5752	  5733	    40	mount -t devtmpfs devtmpfs /dev
  5753	  5734	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  5754	  5735	    42	# The bring-up notes still reach the log through the dmesg replay below.
  5755	  5736	    43	dmesg -n 1
  5756	  5737	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  5757	  5738	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  5758	  5739	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  5759	  5740	    47	# Freshness boundary for the scorer, written into the kernel log itself so it is ordered
  5760	  5741	    48	# with the bring-up notes: only records after it belong to this attempt.
  5761	  5742	    49	echo nvrs-attempt-boundary > /dev/kmsg
  5762	  5743	    50	verdict=FAIL
  5763	  5744	    51	bdf=""
  5764	  5745	    52	for d in /sys/bus/pci/devices/*; do
  5765	  5746	    53	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  5766	  5747	    54	done
  5767	  5748	    55	if [ -z "\$bdf" ]; then
  5768	  5749	    56	    echo GB202_R595_NO_GPU
  5769	  5750	    57	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  5770	  5751	    58	    node=/dev/nvidia-rs-\$bdf
  5771	  5752	    59	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  5772	  5753	    60	    if [ -c \$node ]; then
  5773	  5754	    61	        # The single first-open; its result is reported, never retried.
  5774	  5755	    62	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  5775	  5756	    63	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  5776	  5757	    64	        echo GB202_R595_CONFIG_BEGIN
  5777	  5758	    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  5778	  5759	    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  5779	  5760	    67	        echo GB202_R595_CONFIG_END
  5780	  5761	    68	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  5781	  5762	    69	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  5782	  5763	    70	        # Literal match (-F): the BDF's dots are not wildcards.
  5783	  5764	    71	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  5784	  5765	    72	            verdict=PASS
  5785	  5766	    73	        fi
  5786	  5767	    74	    else
  5787	  5768	    75	        echo GB202_R595_NO_NODE
  5788	  5769	    76	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  5789	  5770	    77	    fi
  5790	  5771	    78	else
  5791	  5772	    79	    echo GB202_R595_INSMOD_FAIL
  5792	  5773	    80	fi
  5793	  5774	    81	echo GB202_R595_ATTEMPT_\$verdict
  5794	  5775	    82	sync
  5795	  5776	    83	poweroff -f
  5796	  5777	    84	INIT
  5797	  5778	    85	chmod +x "$FS/init"
  5798	  5779	    86	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  5799	  5780	    87	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  5800	  5781	    88	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  5801	  5782	    89	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  5802	  5783	    90	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  5803	  5784	    91	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  5804	  5785	    92	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  5805	  5786	    93	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  5806	  5787	    94	echo "${GATE:-0}" > "$OUT/gate"
  5807	  5788	    95	echo "$LEVEL" > "$OUT/level"
  5808	  5789	    96	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
  5809	  5790	    97	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
  5810	  5791	    98	# tracked copy in reports/ is restored afterwards (the gate owns that file).
  5811	  5792	    99	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
  5812	  5793	   100	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
  5813	  5794	   101	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
  5814	  5795	   102	    # there (committed or locally edited) and put it back afterwards.
  5815	  5796	   103	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
  5816	  5797	   104	    SAVED="$OUT/report.saved"
  5817	  5798	   105	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
  5818	  5799	   106	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
  5819	  5800	   107	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
  5820	  5801	   108	        cp "$REPORT" "$OUT/audit-report.json"
  5821	  5802	   109	    fi
  5822	  5803	   110	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
  5823	  5804	   111	fi
  5824	  5805	   112	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
  5825	  5806	   113	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"
  5826	  5807	
  5827	  5808	exec
  5828	  5809	/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | tail -80' in /mnt/6tb/nvdriver
  5829	  5810	 succeeded in 0ms:
  5830	  5811	   416	[    0.427550] ima: No architecture policies found
  5831	  5812	   417	[    0.427560] evm: Initialising EVM extended attributes:
  5832	  5813	   418	[    0.427560] evm: security.selinux
  5833	  5814	   419	[    0.427561] evm: security.SMACK64
  5834	  5815	   420	[    0.427561] evm: security.SMACK64EXEC
  5835	  5816	   421	[    0.427561] evm: security.SMACK64TRANSMUTE
  5836	  5817	   422	[    0.427561] evm: security.SMACK64MMAP
  5837	  5818	   423	[    0.427561] evm: security.apparmor
  5838	  5819	   424	[    0.427562] evm: security.ima
  5839	  5820	   425	[    0.427562] evm: security.capability
  5840	  5821	   426	[    0.427562] evm: HMAC attrs: 0x1
  5841	  5822	   427	[    0.427722] PM:   Magic number: 6:825:10
  5842	  5823	   428	[    0.427750] memory memory54: hash matches
  5843	  5824	   429	[    0.427858] RAS: Correctable Errors collector initialized.
  5844	  5825	   430	[    0.427954] clk: Disabling unused clocks
  5845	  5826	   431	[    0.427955] PM: genpd: Disabling unused power domains
  5846	  5827	   432	[    0.434892] Freeing unused decrypted memory: 2028K
  5847	  5828	   433	[    0.435403] Freeing unused kernel image (initmem) memory: 5316K
  5848	  5829	   434	[    0.435421] Write protecting the kernel read-only data: 43008k
  5849	  5830	   435	[    0.435609] Freeing unused kernel image (text/rodata gap) memory: 648K
  5850	  5831	   436	[    0.435860] Freeing unused kernel image (rodata/data gap) memory: 1712K
  5851	  5832	   437	[    0.441195] x86/mm: Checked W+X mappings: passed, no W+X pages found.
  5852	  5833	   438	[    0.441200] Run /init as init process
  5853	  5834	   439	GB202_R595_ATTEMPT_START level=1
  5854	  5835	   440	[    0.446800] nvidia_rs: loading out-of-tree module taints kernel.
  5855	  5836	   441	[    0.446807] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
  5856	  5837	   442	[    0.449488] ACPI: \_SB_.GSIH: Enabled at IRQ 23
  5857	  5838	   443	[    0.449570] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
  5858	  5839	   444	[    0.449594] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
  5859	  5840	   445	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  5860	  5841	   446	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  5861	  5842	   447	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  5862	  5843	   448	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  5863	  5844	   449	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  5864	  5845	   450	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  5865	  5846	   451	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  5866	  5847	   452	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  5867	  5848	   453	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  5868	  5849	   454	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  5869	  5850	   455	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  5870	  5851	   456	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  5871	  5852	   457	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  5872	  5853	   458	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  5873	  5854	   459	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  5874	  5855	   460	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  5875	  5856	   461	RC=0
  5876	  5857	   462	GB202_R595_CONFIG_BEGIN
  5877	  5858	   463	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
  5878	  5859	   464	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
  5879	  5860	   465	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
  5880	  5861	   466	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
  5881	  5862	   467	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
  5882	  5863	   468	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  5883	  5864	   469	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
  5884	  5865	   470	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
  5885	  5866	   471	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
  5886	  5867	   472	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
  5887	  5868	   473	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  5888	  5869	   474	*
  5889	  5870	   475	00000100
  5890	  5871	   476	GB202_R595_CONFIG_END
  5891	  5872	   477	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  5892	  5873	   478	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  5893	  5874	   479	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  5894	  5875	   480	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  5895	  5876	   481	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  5896	  5877	   482	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  5897	  5878	   483	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  5898	  5879	   484	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  5899	  5880	   485	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  5900	  5881	   486	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  5901	  5882	   487	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  5902	  5883	   488	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  5903	  5884	   489	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  5904	  5885	   490	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  5905	  5886	   491	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  5906	  5887	   492	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  5907	  5888	   493	GB202_R595_ATTEMPT_PASS
  5908	  5889	   494	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
  5909	  5890	   495	[    4.950887] reboot: Power down
  5910	  5891	
  5911	  5892	exec
  5912	  5893	/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '150,490p'" in /mnt/6tb/nvdriver
  5913	  5894	 succeeded in 0ms:
  5914	  5895	   150	            problems.append("no passing tools/check_kernel_module.py audit of the archived module")
  5915	  5896	   151	        init = member_bytes("init") or b""
  5916	  5897	   152	        # The level on the insmod line itself (1..8, not a prefix of a longer number).
  5917	  5898	   153	        m = re.search(rb"^elif insmod /nvidia_rs\.ko [^\n]*\bbringup=([1-8])(?![0-9])", init, re.M)
  5918	  5899	   154	        checks["archive"]["init_level"] = m.group(1).decode() if m else None
  5919	  5900	   155	    # The binary decides, not the source: the module carries NV_RS_R595_GB20X_GATE=<0|1>.
  5920	  5901	   156	    marker = subprocess.run(f"strings '{ko}' | grep -ao 'NV_RS_R595_GB20X_GATE=[01]' | head -1",
  5921	  5902	   157	                            shell=True, capture_output=True, text=True).stdout.strip()
  5922	  5903	   158	    checks["gate_in_module"] = marker or None
  5923	  5904	   159	    if marker != "NV_RS_R595_GB20X_GATE=1":
  5924	  5905	   160	        problems.append("kernel-open/nvidia_rs.ko is not a gate-enabled build")
  5925	  5906	   161	    checks["firmware"] = {"path": str(FW), "sha256": sha256(FW)}
  5926	  5907	   162	    if checks["firmware"]["sha256"] is None:
  5927	  5908	   163	        problems.append(f"{FW} missing")
  5928	  5909	   164	    checks["host_iommu_pt"] = "iommu=pt" in (rd(Path("/proc/cmdline")) or "")
  5929	  5910	   165	    return {"checks": checks, "problems": problems}
  5930	  5911	   166	
  5931	  5912	   167	
  5932	  5913	   168	def plan(gpu: str, pf: dict, level: int) -> list[str]:
  5933	  5914	   169	    if pf["problems"]:
  5934	  5915	   170	        # No executable handoff or launch steps while anything is unresolved.
  5935	  5916	   171	        return ["# NOT READY: resolve the problems above, rebuild the archive, rerun."]
  5936	  5917	   172	    hole = pf["checks"]["pci_hole64_bytes"] >> 30
  5937	  5918	   173	    fns = pf["checks"]["iommu_group"]
  5938	  5919	   174	    return [
  5939	  5920	   175	        "# Offline, before any handoff (no GPU access):",
  5940	  5921	   176	        "#   build with R595_GB20X_FSP_BOOT_ENABLED = true; python3 tools/check_kernel_module.py",
  5941	  5922	   177	        f"#   sh tools/blackwell/build_gb202_initramfs.sh kernel-open/nvidia_rs.ko {level}",
  5942	  5923	   178	        "#   rerun this preflight: it must print READY.",
  5943	  5924	   179	        "# 0. Operator + Muse: stop the desktop session on this GPU and every GPU job;",
  5944	  5925	   180	        "#    confirm nothing holds /dev/nvidia*; keep SSH access to the host.",
  5945	  5926	   181	        "# 1. Hand the whole IOMMU group to vfio-pci (both functions):",
  5946	  5927	   182	        *[f"echo {f} | sudo tee /sys/bus/pci/devices/{f}/driver/unbind; "
  5947	  5928	   183	          f"echo vfio-pci | sudo tee /sys/bus/pci/devices/{f}/driver_override; "
  5948	  5929	   184	          f"echo {f} | sudo tee /sys/bus/pci/drivers/vfio-pci/bind" for f in fns],
  5949	  5930	   185	        "# 2. One disposable guest, bounded from the host; serial and exit status are kept:",
  5950	  5931	   186	        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
  5951	  5932	   187	        f"-global q35-pcihost.pci-hole64-size={hole}G "
  5952	  5933	   188	        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
  5953	  5934	   189	        + " -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz "
  5954	  5935	   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
  5955	  5936	   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
  5956	  5937	   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
  5957	  5938	   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
  5958	  5939	   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
  5959	  5940	   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
  5960	  5941	   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
  5961	  5942	   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
  5962	  5943	   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
  5963	  5944	   199	        "#    return it to the stock driver.",
  5964	  5945	   200	    ]
  5965	  5946	   201	
  5966	  5947	   202	
  5967	  5948	   203	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
  5968	  5949	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
  5969	  5950	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
  5970	  5951	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
  5971	  5952	   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
  5972	  5953	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
  5973	  5954	   209	
  5974	  5955	   210	
  5975	  5956	   211	def score(log: Path, rc_file: Path) -> int:
  5976	  5957	   212	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
  5977	  5958	   213	
  5978	  5959	   214	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
  5979	  5960	   215	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
  5980	  5961	   216	    record on the shared console; START, open result and PASS appear once each, in that
  5981	  5962	   217	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
  5982	  5963	   218	    records on one BDF between START and PASS."""
  5983	  5964	   219	    raw = log.read_text(errors="replace") if log.is_file() else ""
  5984	  5965	   220	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
  5985	  5966	   221	    problems = []
  5986	  5967	   222	    out: list[str] = []
  5987	  5968	   223	    i = 0
  5988	  5969	   224	    while i < len(lines):
  5989	  5970	   225	        l = lines[i]
  5990	  5971	   226	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
  5991	  5972	   227	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
  5992	  5973	   228	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
  5993	  5974	   229	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
  5994	  5975	   230	            out.append(m.group(2))
  5995	  5976	   231	            out.append(m.group(1) + lines[i + 1])
  5996	  5977	   232	            i += 2
  5997	  5978	   233	            continue
  5998	  5979	   234	        out.append(l)
  5999	  5980	   235	        i += 1
  6000	  5981	   236	    for n, l in enumerate(out):
  6001	  5982	   237	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
  6002	  5983	   238	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
  6003	  5984	   239	                and not MARKER_RE.fullmatch(l):
  6004	  5985	   240	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
  6005	  5986	   241	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
  6006	  5987	   242	    # Fail closed on guest-side failure signs anywhere in the log (Codex round 38).
  6007	  5988	   243	    for n, l in enumerate(out):
  6008	  5989	   244	        if "Kernel panic" in l:
  6009	  5990	   245	            problems.append(f"line {n + 1}: guest kernel panic")
  6010	  5991	   246	        if "bringup note 4753" in l and not NOTE_RE.fullmatch(l):
  6011	  5992	   247	            problems.append(f"line {n + 1}: unresolved bring-up note {l[:80]!r}")
  6012	  5993	   248	        if l == "GB202_R595_CONFIG_READ_FAIL":
  6013	  5994	   249	            problems.append("guest could not read config space after the open")
  6014	  5995	   250	
  6015	  5996	   251	    def where(prefix: str) -> list[int]:
  6016	  5997	   252	        return [n for n, l in marks if l.startswith(prefix)]
  6017	  5998	   253	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
  6018	  5999	   254	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
  6019	  6000	   255	    # Branches of /init that end the attempt without a pass.
  6020	  6001	   256	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
  6021	  6002	   257	        if where(term):
  6022	  6003	   258	            problems.append(f"guest reported {term}")
  6023	  6004	   259	    digests = where("GB202_R595_MODULE_SHA256=")
  6024	  6005	   260	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
  6025	  6006	   261	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
  6026	  6007	   262	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
  6027	  6008	   263	    elif not starts[0] < opens[0] < passes[0]:
  6028	  6009	   264	        problems.append("START, open result and PASS are not in that order")
  6029	  6010	   265	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
  6030	  6011	   266	        problems.append(f"open result {out[opens[0]]!r}")
  6031	  6012	   267	    digest_checked = False
  6032	  6013	   268	    if digests:
  6033	  6014	   269	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
  6034	  6015	   270	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
  6035	  6016	   271	            problems.append("module digest marker missing order or repeated")
  6036	  6017	   272	        elif out[digests[0]].split("=", 1)[1] != want_ko:
  6037	  6018	   273	            problems.append("guest loaded a module other than the archived one")
  6038	  6019	   274	        else:
  6039	  6020	   275	            digest_checked = True
  6040	  6021	   276	    # Stage evidence, by log position (Codex rounds 33-36). Windows: live = (START, OPEN_RC),
  6041	  6022	   277	    # replay = (last CONFIG_END, PASS); OPEN_RC < last CONFIG_END < PASS keeps them disjoint.
  6042	  6023	   278	    BND = re.compile(r"\[\s*([0-9]+\.[0-9]+)\] nvrs-attempt-boundary", re.ASCII)
  6043	  6024	   279	    bnds = [n for n, l in enumerate(out) if BND.fullmatch(l)]
  6044	  6025	   280	    if any("nvrs-attempt-boundary" in l and not BND.fullmatch(l) for l in out):
  6045	  6026	   281	        problems.append("malformed attempt boundary record")
  6046	  6027	   282	    # Archives that print the module digest also write the boundary: both or neither.
  6047	  6028	   283	    if digests and not bnds:
  6048	  6029	   284	        problems.append("newer archive (module digest present) without an attempt boundary")
  6049	  6030	   285	    if bnds and len(digests) != 1:
  6050	  6031	   286	        problems.append("attempt boundary present without exactly one module digest")
  6051	  6032	   287	    ces, cbs = where("GB202_R595_CONFIG_END"), where("GB202_R595_CONFIG_BEGIN")
  6052	  6033	   288	    # The GPU this guest enumerated as 10de:2bb1: stage evidence must name it.
  6053	  6034	   289	    pre = "\n".join(out[:starts[0]] if len(starts) == 1 else [])
  6054	  6035	   290	    enum = re.findall(r"^\[\s*[0-9.]+\] pci ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
  6055	  6036	   291	                      r"\[([0-9a-f]{4}:[0-9a-f]{4})\] ", pre, re.M | re.ASCII)
  6056	  6037	   292	    gpus = {b for b, i in enum if i == "10de:2bb1"}
  6057	  6038	   293	    if any(b in gpus and i != "10de:2bb1" for b, i in enum):
  6058	  6039	   294	        problems.append("conflicting device IDs for the GPU's BDF")
  6059	  6040	   295	    if len(gpus) != 1:
  6060	  6041	   296	        problems.append(f"guest enumerated {len(gpus)} 10de:2bb1 functions (expected 1)")
  6061	  6042	   297	    gpu = next(iter(gpus)) if len(gpus) == 1 else None
  6062	  6043	   298	    # The driver's own verdict: a teardown failure or a non-zero exit fails the attempt.
  6063	  6044	   299	    for m in map(NOTE_RE.fullmatch, out):
  6064	  6045	   300	        if m and m.group(2) == "47530005" and m.group(3).startswith("dead"):
  6065	  6046	   301	            problems.append(f"teardown verdict {m.group(3)}")
  6066	  6047	   302	        if m and m.group(2) == "47530007" and m.group(3) != "00000000":
  6067	  6048	   303	            problems.append(f"boot exit {m.group(3)}")
  6068	  6049	   304	    # Lower bound for this attempt's kernel records: when /init started.
  6069	  6050	   305	    init_ts = [float(m.group(1)) for m in
  6070	  6051	   306	               (re.fullmatch(r"\[\s*([0-9]+\.[0-9]+)\] Run /init as init process", l, re.ASCII)
  6071	  6052	   307	                for l in out) if m]
  6072	  6053	   308	    if len(init_ts) != 1:
  6073	  6054	   309	        problems.append(f"{len(init_ts)} '/init' start records (expected 1)")
  6074	  6055	   310	    t_init = init_ts[0] if len(init_ts) == 1 else float("inf")
  6075	  6056	   311	    if len(starts) == 1 and len(opens) == 1 and len(passes) == 1:
  6076	  6057	   312	        S0, O0, P0 = starts[0], opens[0], passes[0]
  6077	  6058	   313	        if not (S0 < O0 < P0) or len(ces) != 1 or len(cbs) != 1 or \
  6078	  6059	   314	                not O0 < cbs[0] < ces[0] < P0:
  6079	  6060	   315	            problems.append("no single START < OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS order")
  6080	  6061	   316	        else:
  6081	  6062	   317	            C0 = ces[0]
  6082	  6063	   318	
  6083	  6064	   319	            def ts(m):
  6084	  6065	   320	                return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
  6085	  6066	   321	
  6086	  6067	   322	            def bdf_ok(b):
  6087	  6068	   323	                dev, fn = b.split(":")[2].split(".")
  6088	  6069	   324	                return int(dev, 16) < 32
  6089	  6070	   325	
  6090	  6071	   326	            def stages(lo, hi):
  6091	  6072	   327	                """(position, match) of the stage-2/3 nvidia_rs records strictly inside."""
  6092	  6073	   328	                got = {}
  6093	  6074	   329	                for n in range(lo + 1, hi):
  6094	  6075	   330	                    m = NOTE_RE.fullmatch(out[n])
  6095	  6076	   331	                    if m and m.group(2) == "47530001" and m.group(3) in ("00000002", "00000003"):
  6096	  6077	   332	                        got.setdefault(m.group(3), []).append((n, m))
  6097	  6078	   333	                return got
  6098	  6079	   334	
  6099	  6080	   335	            def ordered(got, after_ts=None):
  6100	  6081	   336	                """Exactly one stage 2 and one stage 3, same valid BDF, 2 before 3 by position
  6101	  6082	   337	                and by timestamp (and after `after_ts`)."""
  6102	  6083	   338	                s2, s3 = got.get("00000002", []), got.get("00000003", [])
  6103	  6084	   339	                if len(s2) != 1 or len(s3) != 1:
  6104	  6085	   340	                    return None
  6105	  6086	   341	                (n2, m2), (n3, m3) = s2[0], s3[0]
  6106	  6087	   342	                if not (n2 < n3 and ts(m2) < ts(m3) and m2.group(1) == m3.group(1)
  6107	  6088	   343	                        and bdf_ok(m2.group(1)) and m2.group(1) == gpu):
  6108	  6089	   344	                    return None
  6109	  6090	   345	                if after_ts is not None and not ts(m2) > after_ts:
  6110	  6091	   346	                    return None
  6111	  6092	   347	                if not ts(m2) > t_init:
  6112	  6093	   348	                    return None
  6113	  6094	   349	                return (m2.group(0), m3.group(0))
  6114	  6095	   350	
  6115	  6096	   351	            def key(r):
  6116	  6097	   352	                m = NOTE_RE.fullmatch(r)
  6117	  6098	   353	                return (ts(m), m.group(1), m.group(2), m.group(3))
  6118	  6099	   354	
  6119	  6100	   355	            def success_after(lo, hi, n2, n3):
  6120	  6101	   356	                """In (lo, hi): the GPU's unload status 0 and HALTED set after stage 2 (the
  6121	  6102	   357	                driver emits them just before stage 3), exit 0 after stage 3, and no
  6122	  6103	   358	                post-init error note anywhere in the window."""
  6123	  6104	   359	                want = {"47530005": None, "47530006": None, "47530007": None}
  6124	  6105	   360	                for n in range(lo + 1, hi):
  6125	  6106	   361	                    m = NOTE_RE.fullmatch(out[n])
  6126	  6107	   362	                    if not m or m.group(1) != gpu:
  6127	  6108	   363	                        continue
  6128	  6109	   364	                    if m.group(2) == "47530022":
  6129	  6110	   365	                        return False
  6130	  6111	   366	                    after = n > n3 if m.group(2) == "47530007" else n > n2
  6131	  6112	   367	                    if after and m.group(2) in want:
  6132	  6113	   368	                        want[m.group(2)] = int(m.group(3), 16)
  6133	  6114	   369	                return (want["47530005"] == 0 and want["47530006"] is not None
  6134	  6115	   370	                        and want["47530006"] & 1 == 1 and want["47530007"] == 0)
  6135	  6116	   371	            replay = stages(C0, P0)
  6136	  6117	   372	            if bnds:
  6137	  6118	   373	                # Newer archives: exactly one boundary in the whole log, in the replay window,
  6138	  6119	   374	                # and both stage records after it there.
  6139	  6120	   375	                if len(bnds) != 1 or not C0 < bnds[0] < P0:
  6140	  6121	   376	                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
  6141	  6122	   377	                else:
  6142	  6123	   378	                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
  6143	  6124	   379	                    got = stages(bnds[0], P0)
  6144	  6125	   380	                    if ordered(got, t0) is None:
  6145	  6126	   381	                        problems.append("no stage 2 then stage 3 after the attempt boundary")
  6146	  6127	   382	                    elif not t0 > t_init:
  6147	  6128	   383	                        problems.append("attempt boundary older than /init")
  6148	  6129	   384	                    elif not success_after(bnds[0], P0, got["00000002"][0][0],
  6149	  6130	   385	                                           got["00000003"][0][0]):
  6150	  6131	   386	                        problems.append("replay lacks unload 0, HALTED and exit 0 after stage 3 "
  6151	  6132	   387	                                        "(or has a post-init error)")
  6152	  6133	   388	            else:
  6153	  6134	   389	                # Legacy (attempt 4): the identical ordered pair live and in the replay.
  6154	  6135	   390	                live = ordered(stages(S0, O0))
  6155	  6136	   391	                before = {key(l) for l in out[:S0] if NOTE_RE.fullmatch(l)}
  6156	  6137	   392	                rep_pair = ordered(replay)
  6157	  6138	   393	                if live is None or rep_pair is None or \
  6158	  6139	   394	                        [key(r) for r in rep_pair] != [key(r) for r in live] or \
  6159	  6140	   395	                        any(key(r) in before for r in live) or \
  6160	  6141	   396	                        not success_after(C0, P0, replay["00000002"][0][0],
  6161	  6142	   397	                                          replay["00000003"][0][0]):
  6162	  6143	   398	                    problems.append("legacy log: stage 2/3 not both live and replayed identically, "
  6163	  6144	   399	                                    "new to this attempt, and followed by unload 0, HALTED, exit 0")
  6164	  6145	   400	    rc = rd(rc_file)
  6165	  6146	   401	    if rc != "0":
  6166	  6147	   402	        problems.append(f"QEMU rc {rc}")
  6167	  6148	   403	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
  6168	  6149	   404	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
  6169	  6150	   405	                      "module_digest_checked": digest_checked, "problems": problems,
  6170	  6151	   406	                      "notes": notes_all}, indent=2))
  6171	  6152	   407	    return 1 if problems else 0
  6172	  6153	   408	
  6173	  6154	   409	
  6174	  6155	   410	def main() -> int:
  6175	  6156	   411	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
  6176	  6157	   412	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
  6177	  6158	   413	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
  6178	  6159	   414	    ap.add_argument("--gpu", default=GPU)
  6179	  6160	   415	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
  6180	  6161	   416	    ap.add_argument("--json", action="store_true")
  6181	  6162	   417	    a = ap.parse_args()
  6182	  6163	   418	    if not 1 <= a.level <= 8:
  6183	  6164	   419	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
  6184	  6165	   420	    pf = preflight(a.gpu)
  6185	  6166	   421	    # The archived /init decides the level the guest will use.
  6186	  6167	   422	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
  6187	  6168	   423	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
  6188	  6169	   424	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
  6189	  6170	   425	    if a.json:
  6190	  6171	   426	        print(json.dumps(out, indent=2))
  6191	  6172	   427	    else:
  6192	  6173	   428	        print(json.dumps(pf, indent=2))
  6193	  6174	   429	        print("\n".join(out["plan"]))
  6194	  6175	   430	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
  6195	  6176	   431	    return 0 if out["ready"] else 1
  6196	  6177	   432	
  6197	  6178	   433	
  6198	  6179	   434	if __name__ == "__main__":
  6199	  6180	   435	    raise SystemExit(main())
  6200	  6181	
  6201	  6182	exec
  6202	  6183	/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2820,3140p'" in /mnt/6tb/nvdriver
  6203	  6184	exec
  6204	  6185	/bin/bash -lc "grep -niE '4753[_0-9a-f]|NOTE_(STAGE|EXIT|HALT|UNLOAD|POST)' src/nvidia/kernel/gsp_bringup.rs | tail -180" in /mnt/6tb/nvdriver
  6205	  6186	 succeeded in 0ms:
  6206	  6187	  2820	            let flush_pa = st.r595_flush.as_ref().ok_or(-12)?.mapping.address;
  6207	  6188	  2821	            let words = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_sysmem_flush_words(flush_pa)
  6208	  6189	  2822	                .map_err(status_errno)?;
  6209	  6190	  2823	            flush_touched = true;
  6210	  6191	  2824	            // One readback sample: logged (what GSP-RM will find) and compared.
  6211	  6192	  2825	            let rb = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut probe, words)
  6212	  6193	  2826	                .map_err(status_errno)?;
  6213	  6194	  2827	            unsafe {
  6214	  6195	  2828	                nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 2, rb.0);
  6215	  6196	  2829	                nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 3, rb.1);
  6216	  6197	  2830	            }
  6217	  6198	  2831	            if rb != words {
  6218	  6199	  2832	                return Err(-5);
  6219	  6200	  2833	            }
  6220	  6201	  2834	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  6221	  6202	  2835	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  6222	  6203	  2836	                &mut probe,
  6223	  6204	  2837	                &mut st.r595_fsp_pkt,
  6224	  6205	  2838	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  6225	  6206	  2839	            );
  6226	  6207	  2840	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  6227	  6208	  2841	                clock_boost as u8;
  6228	  6209	  2842	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  6229	  6210	  2843	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  6230	  6211	  2844	                .map_err(status_errno)?;
  6231	  6212	  2845	        }
  6232	  6213	  2846	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  6233	  6214	  2847	            // An unreadable FB-size register must not size the WPR heap.
  6234	  6215	  2848	            match guard.read(a) {
  6235	  6216	  2849	                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
  6236	  6217	  2850	                _ => Err(NvStatus(0x40)),
  6237	  6218	  2851	            }
  6238	  6219	  2852	        })
  6239	  6220	  2853	        .map_err(status_errno)?;
  6240	  6221	  2854	        let state = ws.as_mut();
  6241	  6222	  2855	        let payload = payload_boot_dma(state)?;
  6242	  6223	  2856	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  6243	  6224	  2857	        let cfg = GspBootConfig {
  6244	  6225	  2858	            boot_id,
  6245	  6226	  2859	            fb_size,
  6246	  6227	  2860	            wpr_meta_dma: wpr.mapping.address,
  6247	  6228	  2861	            radix3_elf_dma: payload.0,
  6248	  6229	  2862	            bootloader_dma: payload.3 .0,
  6249	  6230	  2863	            bootloader_size: payload.3 .1,
  6250	  6231	  2864	            signature_dma: payload.1,
  6251	  6232	  2865	            crash_report_dma: payload.2,
  6252	  6233	  2866	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
  6253	  6234	  2867	            ring_pages: GSP_RING_PAGES,
  6254	  6235	  2868	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  6255	  6236	  2869	            confidential_compute: false,
  6256	  6237	  2870	        };
  6257	  6238	  2871	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  6258	  6239	  2872	            .map_err(status_errno)?;
  6259	  6240	  2873	        state
  6260	  6241	  2874	            .wpr_meta
  6261	  6242	  2875	            .write_le_bytes(&mut state.wpr_bytes)
  6262	  6243	  2876	            .ok_or(-22)?;
  6263	  6244	  2877	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  6264	  6245	  2878	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  6265	  6246	  2879	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  6266	  6247	  2880	        let mut mem = DmaQueueMem {
  6267	  6248	  2881	            dma: &mut dma,
  6268	  6249	  2882	            buf: state.r595_queue.as_ref(),
  6269	  6250	  2883	            pages: &state.r595_queue_pages,
  6270	  6251	  2884	            len: layout.total_bytes() as usize,
  6271	  6252	  2885	        };
  6272	  6253	  2886	        let mut host = R595Host {
  6273	  6254	  2887	            regs: &mut guard,
  6274	  6255	  2888	            reg_save_area: [0; 8],
  6275	  6256	  2889	        };
  6276	  6257	  2890	        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
  6277	  6258	  2891	            system_info: &state.r595_sysinfo,
  6278	  6259	  2892	            registry: &state.r595_registry[..state.r595_registry_len],
  6279	  6260	  2893	        };
  6280	  6261	  2894	        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
  6281	  6262	  2895	            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
  6282	  6263	  2896	            fmc_hash384: fmc.hash384,
  6283	  6264	  2897	            fmc_signature: fmc.signature,
  6284	  6265	  2898	            fmc_public_key: fmc.public_key,
  6285	  6266	  2899	            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
  6286	  6267	  2900	            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
  6287	  6268	  2901	            app_version: 0,
  6288	  6269	  2902	            clock_boost_supported: clock_boost,
  6289	  6270	  2903	            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
  6290	  6271	  2904	        };
  6291	  6272	  2905	        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
  6292	  6273	  2906	            inp,
  6293	  6274	  2907	            pkt: &mut state.r595_fsp_pkt,
  6294	  6275	  2908	            cot: &mut state.r595_cot,
  6295	  6276	  2909	            touched: false,
  6296	  6277	  2910	            diag: Default::default(),
  6297	  6278	  2911	            cot_sent: false,
  6298	  6279	  2912	            target_mask_released: false,
  6299	  6280	  2913	        };
  6300	  6281	  2914	        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
  6301	  6282	  2915	        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
  6302	  6283	  2916	            &mut host,
  6303	  6284	  2917	            &mut bootstrap,
  6304	  6285	  2918	            rpcs,
  6305	  6286	  2919	            &mut state.r595_q,
  6306	  6287	  2920	            &mut mem,
  6307	  6288	  2921	            &layout,
  6308	  6289	  2922	            &mut state.r595_elem,
  6309	  6290	  2923	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  6310	  6291	  2924	            &mut step,
  6311	  6292	  2925	        );
  6312	  6293	  2926	        if let Err(e) = ran {
  6313	  6294	  2927	            // Which step failed, its raw status, the GSP/FSP registers and the queue element
  6314	  6295	  2928	            // in hand (attempt-1 analysis: a post-COT failure left no other evidence).
  6315	  6296	  2929	            note_r595_failure(
  6316	  6297	  2930	                pci,
  6317	  6298	  2931	                &mut host,
  6318	  6299	  2932	                step,
  6319	  6300	  2933	                e,
  6320	  6301	  2934	                &state.r595_elem,
  6321	  6302	  2935	                &state.r595_q,
  6322	  6303	  2936	                &*bootstrap.pkt,
  6323	  6304	  2937	                bootstrap.target_mask_released,
  6324	  6305	  2938	            );
  6325	  6306	  2939	            // GSP-RM ran (queues linked): dump what it read and logged, for the paired
  6326	  6307	  2940	            // comparison with the stock oracle capture.
  6327	  6308	  2941	            if step as u32 >= nv_rs_core::gpu::gsp_boot_r595::R595Step::LinkStatusQueue as u32 {
  6328	  6309	  2942	                let mut tags: [&[u8]; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS] =
  6329	  6310	  2943	                    [b""; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
  6330	  6311	  2944	                if let Some(v) = LibosVersion::for_family(fw_family) {
  6331	  6312	  2945	                    for (t, r) in tags.iter_mut().zip(nv_rs_core::gpu::gsp_boot_args::log_regions(v)) {
  6332	  6313	  2946	                        *t = r.tag;
  6333	  6314	  2947	                    }
  6334	  6315	  2948	                }
  6335	  6316	  2949	                dump_r595_failure_memory(
  6336	  6317	  2950	                    pci,
  6337	  6318	  2951	                    &mut mem,
  6338	  6319	  2952	                    &state.r595_logs,
  6339	  6320	  2953	                    &tags,
  6340	  6321	  2954	                    &state.r595_rmargs_page,
  6341	  6322	  2955	                    &state.r595_libos_page,
  6342	  6323	  2956	                    &state.r595_fmc_params_page,
  6343	  6324	  2957	                    layout.statq_offset() as usize,
  6344	  6325	  2958	                );
  6345	  6326	  2959	            }
  6346	  6327	  2960	        }
  6347	  6328	  2961	        touched = bootstrap.touched;
  6348	  6329	  2962	        cot_sent = bootstrap.cot_sent;
  6349	  6330	  2963	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  6350	  6331	  2964	            // Registers only now, after every cached note was emitted.
  6351	  6332	  2965	            bootstrap.capture_diag(&mut host);
  6352	  6333	  2966	            note_gb20x_diag(pci, &bootstrap.diag);
  6353	  6334	  2967	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  6354	  6335	  2968	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  6355	  6336	  2969	                r595_latch_recovery(gpu_id);
  6356	  6337	  2970	            }
  6357	  6338	  2971	        }
  6358	  6339	  2972	        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
  6359	  6340	  2973	            r595_latch_recovery(gpu_id);
  6360	  6341	  2974	        }
  6361	  6342	  2975	        let done = ran.map_err(status_errno)?;
  6362	  6343	  2976	        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
  6363	  6344	  2977	        if done.reset_required_events != 0 {
  6364	  6345	  2978	            r595_latch_recovery(gpu_id);
  6365	  6346	  2979	        }
  6366	  6347	  2980	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  6367	  6348	  2981	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  6368	  6349	  2982	        // rest, as stock does; the unload below runs either way.
  6369	  6350	  2983	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  6370	  6351	  2984	            sequence: done.next_rpc_sequence,
  6371	  6352	  2985	            // `pRpc->bFatalError` is not cleared by INIT_DONE: a fatal event during the wait
  6372	  6353	  2986	            // refuses further RPCs (`_kgspRpcSanityCheck`); the unload still awaits HALTED.
  6373	  6354	  2987	            fatal: done.reset_required_events != 0,
  6374	  6355	  2988	        };
  6375	  6356	  2989	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  6376	  6357	  2990	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  6377	  6358	  2991	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  6378	  6359	  2992	            &mut host,
  6379	  6360	  2993	            &mut state.r595_q,
  6380	  6361	  2994	            &mut mem,
  6381	  6362	  2995	            &mut state.r595_elem,
  6382	  6363	  2996	            &mut rpc,
  6383	  6364	  2997	            &mut state.r595_guest_info,
  6384	  6365	  2998	            send,
  6385	  6366	  2999	            reply,
  6386	  6367	  3000	        )
  6387	  6368	  3001	        .and_then(|(major, minor)| {
  6388	  6369	  3002	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  6389	  6370	  3003	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  6390	  6371	  3004	                &mut host,
  6391	  6372	  3005	                &mut state.r595_q,
  6392	  6373	  3006	                &mut mem,
  6393	  6374	  3007	                &mut state.r595_elem,
  6394	  6375	  3008	                &mut rpc,
  6395	  6376	  3009	                send,
  6396	  6377	  3010	                reply,
  6397	  6378	  3011	                &mut state.r595_static_info,
  6398	  6379	  3012	            )
  6399	  6380	  3013	        });
  6400	  6381	  3014	        let info = &state.r595_static_info;
  6401	  6382	  3015	        match &post_init {
  6402	  6383	  3016	            Ok(()) => unsafe {
  6403	  6384	  3017	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  6404	  6385	  3018	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  6405	  6386	  3019	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  6406	  6387	  3020	            },
  6407	  6388	  3021	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  6408	  6389	  3022	        }
  6409	  6390	  3023	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  6410	  6391	  3024	            keep = Some(rpc);
  6411	  6392	  3025	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  6412	  6393	  3026	            return Ok(());
  6413	  6394	  3027	        }
  6414	  6395	  3028	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  6415	  6396	  3029	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  6416	  6397	  3030	        // awaited. A clean halt lets the buffers go back.
  6417	  6398	  3031	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  6418	  6399	  3032	            &mut host,
  6419	  6400	  3033	            &mut state.r595_q,
  6420	  6401	  3034	            &mut mem,
  6421	  6402	  3035	            &mut state.r595_elem,
  6422	  6403	  3036	            &mut rpc,
  6423	  6404	  3037	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  6424	  6405	  3038	        );
  6425	  6406	  3039	        halted = unloaded.halted;
  6426	  6407	  3040	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  6427	  6408	  3041	        // halt still lets the buffers go, but the reset requirement must outlive them.
  6428	  6409	  3042	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  6429	  6410	  3043	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  6430	  6411	  3044	            r595_latch_recovery(gpu_id);
  6431	  6412	  3045	        }
  6432	  6413	  3046	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  6433	  6414	  3047	        // the suspend / HALTED observations (bit 1 / bit 0).
  6434	  6415	  3048	        unsafe {
  6435	  6416	  3049	            nv_rs_bringup_note(
  6436	  6417	  3050	                pci,
  6437	  6418	  3051	                NOTE_GSP_UNLOAD,
  6438	  6419	  3052	                match unloaded.status {
  6439	  6420	  3053	                    Ok(()) => 0,
  6440	  6421	  3054	                    Err(s) => 0x8000_0000 | s.0,
  6441	  6422	  3055	                },
  6442	  6423	  3056	            );
  6443	  6424	  3057	            nv_rs_bringup_note(
  6444	  6425	  3058	                pci,
  6445	  6426	  3059	                NOTE_GSP_UNLOAD_STATE,
  6446	  6427	  3060	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  6447	  6428	  3061	            );
  6448	  6429	  3062	        }
  6449	  6430	  3063	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  6450	  6431	  3064	        // follows does not replace it.
  6451	  6432	  3065	        post_init.map_err(status_errno)?;
  6452	  6433	  3066	        unloaded.status.map_err(status_errno)?;
  6453	  6434	  3067	        unsafe {
  6454	  6435	  3068	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  6455	  6436	  3069	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  6456	  6437	  3070	        }
  6457	  6438	  3071	        Ok(())
  6458	  6439	  3072	    })();
  6459	  6440	  3073	
  6460	  6441	  3074	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  6461	  6442	  3075	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  6462	  6443	  3076	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  6463	  6444	  3077	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  6464	  6445	  3078	    if let (Some(rpc), Ok(())) = (keep, &res) {
  6465	  6446	  3079	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  6466	  6447	  3080	        return Ok(());
  6467	  6448	  3081	    }
  6468	  6449	  3082	    if res.is_ok() {
  6469	  6450	  3083	        *phase = R595Phase::Teardown;
  6470	  6451	  3084	    }
  6471	  6452	  3085	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  6472	  6453	  3086	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  6473	  6454	  3087	    // stock attempts it and only logs a failure.
  6474	  6455	  3088	    if clock_boost {
  6475	  6456	  3089	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  6476	  6457	  3090	            let mut host = R595Host {
  6477	  6458	  3091	                regs: &mut guard,
  6478	  6459	  3092	                reg_save_area: [0; 8],
  6479	  6460	  3093	            };
  6480	  6461	  3094	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  6481	  6462	  3095	                &mut host,
  6482	  6463	  3096	                &mut ws.as_mut().r595_fsp_pkt,
  6483	  6464	  3097	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  6484	  6465	  3098	            )
  6485	  6466	  3099	            .is_err()
  6486	  6467	  3100	            {
  6487	  6468	  3101	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  6488	  6469	  3102	            }
  6489	  6470	  3103	        } else {
  6490	  6471	  3104	            // The register lock was not available: clock boost was left enabled.
  6491	  6472	  3105	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  6492	  6473	  3106	        }
  6493	  6474	  3107	    }
  6494	  6475	  3108	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  6495	  6476	  3109	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  6496	  6477	  3110	    let _ = touched;
  6497	  6478	  3111	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  6498	  6479	  3112	        cot_sent,
  6499	  6480	  3113	        halted,
  6500	  6481	  3114	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  6501	  6482	  3115	        cot_sent && !halted && stop_gsp_engine(lease, family),
  6502	  6483	  3116	    );
  6503	  6484	  3117	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  6504	  6485	  3118	        // Before anything the device might address is freed or retargeted, the function
  6505	  6486	  3119	        // stops mastering, verified by config readback (Codex rounds 17 and 31). A boot
  6506	  6487	  3120	        // that is torn down here (levels 1..8 keep no session) needs no mastering after,
  6507	  6488	  3121	        // and the next boot re-enables it. A failed clear parks everything.
  6508	  6489	  3122	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  6509	  6490	  3123	            // Mastering could not be confirmed off: never free what the device might still
  6510	  6491	  3124	            // address. Keep everything owned and require a reset (Codex round 18).
  6511	  6492	  3125	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  6512	  6493	  3126	            park_r595(gpu_id, ws, dma, true);
  6513	  6494	  3127	            return Err(res.err().unwrap_or(-5));
  6514	  6495	  3128	        }
  6515	  6496	  3129	        // Drain evidence (Codex round 32): the BME readback's completion already pushed every
  6516	  6497	  3130	        // earlier posted write ahead of it; non-posted requests still in flight show as
  6517	  6498	  3131	        // Transactions Pending. Not idle within 100 ms: keep everything owned.
  6518	  6499	  3132	        if unsafe { nv_rs_pci_wait_no_pending(pci, 100_000) } != 0 {
  6519	  6500	  3133	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0007) };
  6520	  6501	  3134	            park_r595(gpu_id, ws, dma, true);
  6521	  6502	  3135	            return Err(res.err().unwrap_or(-5));
  6522	  6503	  3136	        }
  6523	  6504	  3137	        // The flush page is about to be freed: the FB hub must verifiably name nothing again
  6524	  6505	  3138	        // (the reset pair this boot was admitted with). Mastering is off and drained (above);
  6525	  6506	  3139	        // 1 ms more margin before the target changes.
  6526	  6507	  3140	        if flush_touched {
  6527	  6508	
  6528	  6509	 succeeded in 0ms:
  6529	  6510	77:const NOTE_GSP_STAGE: u32 = 0x4753_0001;
  6530	  6511	78:const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
  6531	  6512	79:const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
  6532	  6513	80:const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
  6533	  6514	81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
  6534	  6515	83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
  6535	  6516	86:const NOTE_GSP_STATIC_INFO: u32 = 0x4753_0020;
  6536	  6517	88:const NOTE_GB20X_DIAG: u32 = 0x4753_0010;
  6537	  6518	2456:/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
  6538	  6519	2458:const NOTE_R595_FAILURE: u32 = 0x4753_0030;
  6539	  6520	2486:    // the first HS-binary request's parameters, at notes 0x47530050..77.
  6540	  6521	2504:const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
  6541	  6522	2685:const NOTE_R595_EXIT: u32 = 0x4753_0007;
  6542	  6523	2688:const NOTE_R595_FLUSH: u32 = 0x4753_0008;
  6543	  6524	
  6544	  6525	exec
  6545	  6526	/bin/bash -lc 'ls -la target/vm-gb202; ls reports/*gb202*serial*; cat reports/blackwell-gb202-r595-attempt-4-analysis.md | head -90' in /mnt/6tb/nvdriver
  6546	  6527	 succeeded in 0ms:
  6547	  6528	total 65136
  6548	  6529	drwxrwxr-x  3 darask darask     4096 Dec  4 13:49 .
  6549	  6530	drwxrwxr-x 30 darask darask     4096 Dec  4 12:25 ..
  6550	  6531	-rw-rw-r--  1 darask darask    10104 Dec  4 13:49 audit-report.json
  6551	  6532	-rw-rw-r--  1 darask darask      632 Dec  4 13:49 audit.json
  6552	  6533	-rw-rw-r--  1 darask darask      632 Dec  4 13:49 audit.txt
  6553	  6534	-rw-rw-r--  1 darask darask       65 Dec  4 13:49 firmware.sha256
  6554	  6535	-rw-rw-r--  1 darask darask        2 Dec  4 13:49 gate
  6555	  6536	-rw-rw-r--  1 darask darask 66639245 Dec  4 13:49 initramfs.cpio.gz
  6556	  6537	-rw-rw-r--  1 darask darask        2 Dec  4 13:49 level
  6557	  6538	-rw-rw-r--  1 darask darask       65 Dec  4 13:49 module.sha256
  6558	  6539	-rw-rw-r--  1 darask darask        2 Dec  4 14:00 qemu.rc
  6559	  6540	drwxrwxr-x  8 darask darask     4096 Dec  4 13:49 root
  6560	  6541	reports/blackwell-gb202-oracle-serial.log
  6561	  6542	reports/blackwell-gb202-r595-attempt-1-serial.log
  6562	  6543	reports/blackwell-gb202-r595-attempt-2-serial.log
  6563	  6544	reports/blackwell-gb202-r595-attempt-3-serial.log
  6564	  6545	reports/blackwell-gb202-r595-attempt-4-serial.log
  6565	  6546	reports/blackwell-gb202-r595-attempt-serial.log
  6566	  6547	reports/blackwell-gb202-r595-attempt1-serial.log
  6567	  6548	# GB202 R595 attempt 4: analysis (2026-12-04) — PASS
  6568	  6549	
  6569	  6550	This is the first time **our Rust driver brought GSP-RM 595.99.02 up on a real GB202** (RTX PRO 6000
  6570	  6551	Blackwell, 10de:2bb1) and unloaded it cleanly.
  6571	  6552	
  6572	  6553	**Run:**
  6573	  6554	- Approved at 13:59 JST. The operator ran `run-attempt.sh`.
  6574	  6555	- Module `f06c3e79…`, gate 1, `bringup=1`: the attempt-3 build plus the FB hub sysmem-flush fix.
  6575	  6556	- Same VFIO q35 guest as before.
  6576	  6557	
  6577	  6558	**Logs:**
  6578	  6559	- This run: `reports/blackwell-gb202-r595-attempt-4-serial.log`
  6579	  6560	- Attempts 1–3: `reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log`
  6580	  6561	
  6581	  6562	**Verdict:** `vfio_gb202_plan.py --score` reports **PASS**: QEMU rc 0, `GB202_R595_OPEN_RC=0`, the
  6582	  6563	stage-3 note, and `GB202_R595_ATTEMPT_PASS`.
  6583	  6564	
  6584	  6565	## Timeline (guest clock, decoded with `tools/blackwell/decode_r595_notes.py`)
  6585	  6566	
  6586	  6567	| t (s) | Note | Meaning |
  6587	  6568	|---|---|---|
  6588	  6569	| 0.450 | `47530002 9`, `47530001 1` | GB20x family; R595 boot entered |
  6589	  6570	| 0.492 | `47530003 0457f7f0` | Firmware image byte count (72,875,504). It matches the archived 595.99.02 `gsp_ga10x.bin`, whose digest preflight checked |
  6590	  6571	| 3.657 | `47530008/09 0/0` | FB hub sysmem-flush pair at admission is the reset value, as required |
  6591	  6572	| 3.657 | `4753000a/0b 01148000/0` | Flush pair programmed. The single readback matches the flush page bus address `0x01148000` |
  6592	  6573	| 3.660 | `47530001 2` | Staging done, WPR meta written; FSP COT, GSP-FMC and GSP-RM start follow |
  6593	  6574	| 4.760 | `47530023 00002d03` | **INIT_DONE accepted** (result 0). `SET_GUEST_SYSTEM_INFO` answered, version 0x2d.03 |
  6594	  6575	| 4.763 | `47530020 00017e5f` | `GET_GSP_STATIC_INFO`: FB = 0x17e5f MiB = **97,887 MiB (96 GB)** |
  6595	  6576	| 4.763 | `47530021 c2000006` | GSP-RM internal client handle `0xc2000006` |
  6596	  6577	| 4.936 | `47530005 0` | Combined unload status: the `UNLOADING_GUEST_DRIVER` RPC succeeded **and** HALTED was observed |
  6597	  6578	| 4.936 | `47530006 3` | GSP suspended (bit 1) and **RISC-V halted (bit 0)** |
  6598	  6579	| 4.936 | `47530004 3` | Three other GSP events during the INIT_DONE wait (counted, not errors) |
  6599	  6580	| 4.936 | `47530001 3` | Stage 3: INIT_DONE, unload and HALTED |
  6600	  6581	| 4.936 | `47530007 0` | Boot exit: success, after retirement |
  6601	  6582	
  6602	  6583	Other evidence:
  6603	  6584	- No `NVDUMP` failure dump was printed, which is correct for a pass.
  6604	  6585	- There was no park (`dead000x`).
  6605	  6586	- The buffers were released, after the flush pair was verifiably restored to 0/0.
  6606	  6587	
  6607	  6588	## Root cause of attempts 2–3: the leading explanation, strongly supported
  6608	  6589	
  6609	  6590	Attempts 2 and 3 reached GSP-RM, which answered INIT_DONE with `0x40` (`NV_ERR_INVALID_STATE`).
  6610	  6591	Attempt 1 most likely failed the same way: the strict header check it still had threw the reply
  6611	  6592	away.
  6612	  6593	
  6613	  6594	- **Stock.** Kernel RM, as a GSP client, programs `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`
  6614	  6595	  (0x8a1d58/5c) in `kmemsysConstructEngine`, before GSP boots
  6615	  6596	  (`kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`).
  6616	  6597	- **GSP-RM.** It only asserts the pair, in `kmemsysStatePreLoad` →
  6617	  6598	  `kmemsysAssertSysmemFlushBufferValid_GB10B`. A zero/zero pair returns `NV_ERR_INVALID_STATE`.
  6618	  6599	- **Ours.** We never programmed it. Attempt 4 adds this, plus one extra page allocation that
  6619	  6600	  slightly changes the DMA layout, and the failure disappeared.
  6620	  6601	
  6621	  6602	Codex round 31 confirmed the PASS but qualified the attribution. Attempts 2 and 3 never recorded
  6622	  6603	the flush pair or the failing firmware call site, so this is correlation backed by stock source,
  6623	  6604	not a firmware-side trace. A controlled run would prove causation: the same build with only the
  6624	  6605	flush programming disabled, with allocation and layout held fixed. Nothing else changed between
  6625	  6606	the failing and passing builds.
  6626	  6607	
  6627	  6608	The earlier `GspSystemInfo` fixes from the oracle run were real divergences from stock and stay
  6628	  6609	in. They were not this failure.
  6629	  6610	
  6630	  6611	## Scorer fix
  6631	  6612	
  6632	  6613	The serial console is shared, so a kernel message landed in the middle of the guest's open-result
  6633	  6614	line:
  6634	  6615	
  6635	  6616	    GB202_R595_OPEN_[    4.936387] nvidia_rs ...: bringup note 47530007 00000000
  6636	  6617	    RC=0
  6637	  6618	
  6638	  6619	The first `--score` therefore said FAIL. `vfio_gb202_plan.py --score` now:
  6639	  6620	- normalises CR/LF;
  6640	  6621	- removes a kernel message that starts mid-line, which rejoins the guest line.
  6641	  6622	
  6642	  6623	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
  6643	  6624	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
  6644	  6625	
  6645	  6626	## Teardown hardening after the PASS (Codex round 31)
  6646	  6627	
  6647	  6628	- **Scorer.** The rejoin is now limited to a line that starts with a guest marker fragment. Every
  6648	  6629	  marker is counted wherever it appears: exactly one START, open result, PASS, and no FAIL. The
  6649	  6630	  stage-3 note must come from `nvidia_rs` on the same BDF as the stage-2 note before it. Newer
  6650	  6631	  archives print the loaded module's digest, which is checked against the archived one.
  6651	  6632	  Adversarial fixtures (a FAIL behind a stray prefix, a second open result) now score FAIL.
  6652	  6633	- **DMA.** On every Release, the teardown now runs in this order:
  6653	  6634	  1. Clear bus mastering, verified by config readback. A failure parks (`dead0004`).
  6654	  6635	  2. Wait, against a monotonic 100 ms deadline, until Device Status Transactions Pending
  6655	  6636	     (GB20x config 0x68 bit 21) is clear. Otherwise park (`dead0007`).
  6656	  6637	  3. Restore the flush pair to 0/0, verified (`dead0006` on failure).
  6657	  6638	
  6658	  6639	exec
  6659	  6640	/bin/bash -lc "grep -nE 'Kernel panic|Oops:|BUG:|Power down|Linux version' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
  6660	  6641	 succeeded in 0ms:
  6661	  6642	1:[    0.000000] Linux version 7.0.0-44-generic (buildd@lcy02-amd64-068) (x86_64-linux-gnu-gcc (Ubuntu 15.2.0-16ubuntu1) 15.2.0, GNU ld (GNU Binutils for Ubuntu) 2.46) #44-Ubuntu SMP PREEMPT_DYNAMIC Fri Nov  6 02:38:04 UTC 2026 (Ubuntu 7.0.0-44.44-generic 7.0.14)
  6662	  6643	495:[    4.950887] reboot: Power down
  6663	  6644	
  6664	  6645	exec
  6665	  6646	/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3142,3184p'; cat tools/blackwell/decode_r595_notes.py | head -100" in /mnt/6tb/nvdriver
  6666	  6647	 succeeded in 0ms:
  6667	  6648	  3142	                let mut host = R595Host {
  6668	  6649	  3143	                    regs: &mut guard,
  6669	  6650	  3144	                    reg_save_area: [0; 8],
  6670	  6651	  3145	                };
  6671	  6652	  3146	                nv_rs_core::gpu::gsp_sequencer::SequencerHost::delay_us(&mut host, 1000);
  6672	  6653	  3147	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
  6673	  6654	  3148	            });
  6674	  6655	  3149	            if restored != Some((0, 0)) {
  6675	  6656	  3150	                // The register may still name the page: keep it (and everything) owned, and
  6676	  6657	  3151	                // stop the function from mastering whatever an unload left running.
  6677	  6658	  3152	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  6678	  6659	  3153	                if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  6679	  6660	  3154	                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  6680	  6661	  3155	                }
  6681	  6662	  3156	                park_r595(gpu_id, ws, dma, true);
  6682	  6663	  3157	                return Err(res.err().unwrap_or(-5));
  6683	  6664	  3158	            }
  6684	  6665	  3159	        }
  6685	  6666	  3160	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  6686	  6667	  3161	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  6687	  6668	  3162	        if !retire_r595(gpu_id, pci, ws, dma) {
  6688	  6669	  3163	            return Err(res.err().unwrap_or(-5));
  6689	  6670	  3164	        }
  6690	  6671	  3165	    } else {
  6691	  6672	  3166	        // The COT may have been published and the halt is unconfirmed: contain (no new
  6692	  6673	  3167	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  6693	  6674	  3168	        // BME clear is noted; the memory stays owned either way.
  6694	  6675	  3169	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  6695	  6676	  3170	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  6696	  6677	  3171	        }
  6697	  6678	  3172	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  6698	  6679	  3173	        park_r595(gpu_id, ws, dma, true);
  6699	  6680	  3174	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  6700	  6681	  3175	        return Err(res.err().unwrap_or(-5));
  6701	  6682	  3176	    }
  6702	  6683	  3177	    match res {
  6703	  6684	  3178	        // Without a live R595 session the boot was torn down again.
  6704	  6685	  3179	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  6705	  6686	  3180	        other => other,
  6706	  6687	  3181	    }
  6707	  6688	  3182	}
  6708	  6689	  3183	
  6709	  6690	  3184	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  6710	  6691	#!/usr/bin/env python3
  6711	  6692	"""Decode the R595 bring-up notes (`bringup note 4753xxxx vvvvvvvv`) of a GB202 attempt log.
  6712	  6693	
  6713	  6694	    decode_r595_notes.py reports/blackwell-gb202-r595-attempt-serial.log
  6714	  6695	
  6715	  6696	Read-only. Each note appears twice in an attempt log (console + the guest's dmesg grep);
  6716	  6697	the first occurrence of each id is used. Layout: src/nvidia/kernel/gsp_bringup.rs
  6717	  6698	(NOTE_*), `gsp_boot_r595::r595_failure_snapshot`, `gsp_fsp::last_response_fields`,
  6718	  6699	`gsp_boot_r595::diag`.
  6719	  6700	"""
  6720	  6701	from __future__ import annotations
  6721	  6702	
  6722	  6703	import re
  6723	  6704	import sys
  6724	  6705	
  6725	  6706	STEPS = {1: "start (FSP/COT)", 2: "send GSP_SET_SYSTEM_INFO", 3: "send SET_REGISTRY",
  6726	  6707	         4: "confirm running (lockdown/FMC/mailbox/CPUCTL)", 5: "link status queue",
  6727	  6708	         6: "wait INIT_DONE", 7: "done"}
  6728	  6709	SNAPSHOT = ["step", "status", "MAILBOX0", "MAILBOX1", "RISCV_CPUCTL", "HWCFG2",
  6729	  6710	            "GSP_FMC_ERROR", "FSP_BOOT_SCRATCH", "elem.seqNum", "elem.elemCount",
  6730	  6711	            "rpc.header_version", "rpc.length", "rpc.function", "rpc.rpc_result",
  6731	  6712	            "last_rx_reject", "statq.read_ptr", "statq.write_ptr", "cmdq.write_ptr",
  6732	  6713	            "cmdq.read_ptr(GSP)", "rx_records", "rx_hist[-4]", "rx_hist[-3]", "rx_hist[-2]",
  6733	  6714	            "rx_hist[-1]", "load_exec", "fsp.nvdm_type", "fsp.taskId", "fsp.commandNvdmType",
  6734	  6715	            "fsp.errorCode"]
  6735	  6716	REJECT = {1: "element count", 2: "incomplete record", 3: "checksum", 4: "sequence",
  6736	  6717	          5: "RPC length", 6: "consume"}
  6737	  6718	FUNCS = {0x1001: "GSP_INIT_DONE", 0x1002: "GSP_RUN_CPU_SEQUENCER", 0x1006: "OS_ERROR_LOG",
  6738	  6719	         0x100c: "UCODE_LIBOS_PRINT", 0x101c: "GSP_LOCKDOWN_NOTICE",
  6739	  6720	         0x1020: "GSP_POST_NOCAT_RECORD", 0x1025: "FORCED_DRIVER_SHUTDOWN",
  6740	  6721	         0x1026: "GSP_LOAD_EXEC_GENERIC_BOOTLOADER", 0x1027: "GSP_LOAD_EXEC_HS_BINARY",
  6741	  6722	         0x1029: "PMU_HALTED", 0x101a: "PFM_REQ_HNDLR_STATE_SYNC_CALLBACK", 0x41: "GET_GSP_STATIC_INFO", 0x48: "GSP_SET_SYSTEM_INFO",
  6742	  6723	         0x49: "SET_REGISTRY", 0x47: "CONTINUATION_RECORD"}
  6743	  6724	
  6744	  6725	
  6745	  6726	def main(path: str) -> int:
  6746	  6727	    notes: dict[int, int] = {}
  6747	  6728	    order: list[int] = []
  6748	  6729	    unload: list[int] = []
  6749	  6730	    seen: set[tuple[str, str, int, int]] = set()
  6750	  6731	    pat = r"\[\s*([0-9.]+)\] \S+ (\S+): bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})"
  6751	  6732	    for m in re.finditer(pat, open(path, errors="replace").read()):
  6752	  6733	        k, v = int(m.group(3), 16), int(m.group(4), 16)
  6753	  6734	        # The guest replays dmesg after the open: same timestamp, BDF, id and value.
  6754	  6735	        rec = (m.group(1), m.group(2), k, v)
  6755	  6736	        if rec in seen:
  6756	  6737	            continue
  6757	  6738	        seen.add(rec)
  6758	  6739	        if k == 0x47530001:  # stages repeat legitimately; keep them in order
  6759	  6740	            order.append(v)
  6760	  6741	        if k == 0x47530005:  # unload status, then teardown verdict (dead000x)
  6761	  6742	            unload.append(v)
  6762	  6743	        notes.setdefault(k, v)
  6763	  6744	    print("stages:", order)
  6764	  6745	    print("unload+halt status / teardown verdict notes (0x47530005, 0 = unload RPC ok AND halted):",
  6765	  6746	          " ".join(f"0x{v:08x}" for v in unload))
  6766	  6747	    for k, label in [(0x47530002, "fw family"), (0x47530003, "fw image byte count (or -errno)"),
  6767	  6748	                     (0x47530023, "guest-info version (major<<8|minor)"),
  6768	  6749	                     (0x47530020, "static info: FB MiB"),
  6769	  6750	                     (0x47530021, "static info: hInternalClient"),
  6770	  6751	                     (0x47530022, "POST-INIT FAILURE status (primary boot error)"),
  6771	  6752	                     (0x47530006, "unload state (b0 halted, b1 suspended)"),
  6772	  6753	                     (0x47530004, "other GSP events seen during the INIT_DONE wait (count)")]:
  6773	  6754	        if k in notes:
  6774	  6755	            print(f"{label}: 0x{notes[k]:08x}")
  6775	  6756	    if 0x47530007 in notes:
  6776	  6757	        v = notes[0x47530007]
  6777	  6758	        phases = {0: "entry (bootstrap/claim/recovery latch/firmware)", 1: "admission", 2: "prepare (alloc/staging)", 3: "pre-boot checks",
  6778	  6759	                  4: "bus master", 5: "boot (FSP/COT .. unload)", 6: "teardown"}
  6779	  6760	        print("boot exit (0x47530007):", "success" if v == 0 else
  6780	  6761	              f"phase {v >> 16} {phases.get(v >> 16, '?')}, errno -{v & 0xffff}")
  6781	  6762	    else:
  6782	  6763	        print("boot exit (0x47530007): missing (the boot never returned, or an older module)")
  6783	  6764	    fl = [notes.get(0x47530008 + i) for i in range(4)]
  6784	  6765	    if any(v is not None for v in fl):
  6785	  6766	        f = lambda v: "missing" if v is None else f"0x{v:08x}"
  6786	  6767	        print(f"FB hub sysmem flush: at admission LO {f(fl[0])} HI {f(fl[1])} (must be 0/0); "
  6787	  6768	              f"programmed readback LO {f(fl[2])} HI {f(fl[3])}")
  6788	  6769	    verdicts = {0xdead0001: "parked: COT sent, HALTED not seen", 0xdead0002: "clock-boost disable failed",
  6789	  6770	                0xdead0003: "buffer release failed (parked)", 0xdead0004: "bus-master clear failed",
  6790	  6771	                0xdead0005: "clock-boost disable skipped: register lock unavailable",
  6791	  6772	                0xdead0006: "sysmem-flush registers not restored (parked)",
  6792	  6773	                0xdead0007: "transactions still pending after bus-master clear (parked)"}
  6793	  6774	    for v in unload:
  6794	  6775	        if v in verdicts:
  6795	  6776	            print(f"  0x{v:08x}: {verdicts[v]}")
  6796	  6777	    snap = [notes.get(0x47530030 + i) for i in range(len(SNAPSHOT))]
  6797	  6778	    if snap[0] is not None:
  6798	  6779	        print("-- R595 failure snapshot --")
  6799	  6780	        for name, v in zip(SNAPSHOT, snap):
  6800	  6781	            if v is None:
  6801	  6782	                continue
  6802	  6783	            extra = ""
  6803	  6784	            if v == 0xfffffffe and name in ("MAILBOX0", "MAILBOX1", "RISCV_CPUCTL"):
  6804	  6785	                extra = "not read (GSP target mask still held by FSP)"
  6805	  6786	            elif name == "step":
  6806	  6787	                extra = STEPS.get(v, "?")
  6807	  6788	            elif name in ("rpc.function",) or name.startswith("rx_hist"):
  6808	  6789	                extra = FUNCS.get(v, "")
  6809	  6790	            elif name == "last_rx_reject" and v:
  6810	  6791	
  6811	  6792	exec
  6812	  6793	/bin/bash -lc 'ls -l reports/*gb202*serial*; tail -12 reports/blackwell-gb202-r595-attempt-1-serial.log; cat target/vm-gb202/root/init' in /mnt/6tb/nvdriver
  6813	  6794	 succeeded in 0ms:
  6814	  6795	-rw-r--r-- 1 nobody nogroup 89867 Dec  4 13:07 reports/blackwell-gb202-oracle-serial.log
  6815	  6796	-rw-rw-r-- 1 darask darask  32399 Dec  4 11:29 reports/blackwell-gb202-r595-attempt-1-serial.log
  6816	  6797	-rw-rw-r-- 1 darask darask  42381 Dec  4 13:18 reports/blackwell-gb202-r595-attempt-2-serial.log
  6817	  6798	-rw-rw-r-- 1 darask darask  42340 Dec  4 13:26 reports/blackwell-gb202-r595-attempt-3-serial.log
  6818	  6799	-rw-rw-r-- 1 darask darask  34884 Dec  4 14:01 reports/blackwell-gb202-r595-attempt-4-serial.log
  6819	  6800	-rw-rw-r-- 1 darask darask  34884 Dec  4 14:00 reports/blackwell-gb202-r595-attempt-serial.log
  6820	  6801	-rw-rw-r-- 1 darask darask  32399 Dec  4 12:14 reports/blackwell-gb202-r595-attempt1-serial.log
  6821	  6802	[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  6822	  6803	sh: can't open /[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  6823	  6804	dev/nvidia-rs-0000:00:03.0: Input/output error
  6824	  6805	GB202_R595_OPEN_RC=1
  6825	  6806	[    0.418785] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  6826	  6807	[    0.418788] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  6827	  6808	[    0.463207] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  6828	  6809	[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  6829	  6810	[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  6830	  6811	GB202_R595_ATTEMPT_FAIL
  6831	  6812	[    4.451633] ACPI: PM: Preparing to enter system sleep state S5
  6832	  6813	[    4.451961] reboot: Power down
  6833	  6814	#!/bin/busybox sh
  6834	  6815	/bin/busybox --install -s /bin
  6835	  6816	mount -t proc proc /proc
  6836	  6817	mount -t sysfs sysfs /sys
  6837	  6818	mount -t devtmpfs devtmpfs /dev
  6838	  6819	echo GB202_R595_ATTEMPT_START level=1
  6839	  6820	verdict=FAIL
  6840	  6821	bdf=""
  6841	  6822	for d in /sys/bus/pci/devices/*; do
  6842	  6823	    [ "$(cat $d/vendor):$(cat $d/device)" = "0x10de:0x2bb1" ] && bdf=$(basename $d) && break
  6843	  6824	done
  6844	  6825	if [ -z "$bdf" ]; then
  6845	  6826	    echo GB202_R595_NO_GPU
  6846	  6827	elif insmod /nvidia_rs.ko pci_target=$bdf gsp_abi=595 runtime_engines=0 bringup=1; then
  6847	  6828	    node=/dev/nvidia-rs-$bdf
  6848	  6829	    i=0; while [ ! -e $node ] && [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done
  6849	  6830	    if [ -c $node ]; then
  6850	  6831	        # The single first-open; its result is reported, never retried.
  6851	  6832	        timeout 120 sh -c "exec 3<$node; exec 3<&-"; rc=$?; echo GB202_R595_OPEN_RC=$rc
  6852	  6833	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  6853	  6834	        echo GB202_R595_CONFIG_BEGIN
  6854	  6835	        if cat /sys/bus/pci/devices/$bdf/config > /tmp/config; then hexdump -C /tmp/config
  6855	  6836	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  6856	  6837	        echo GB202_R595_CONFIG_END
  6857	  6838	        dmesg | grep "bringup note 4753" || true
  6858	  6839	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  6859	  6840	        # Literal match (-F): the BDF's dots are not wildcards.
  6860	  6841	        if [ $rc -eq 0 ] && dmesg | grep -qF "$bdf: bringup note 47530001 00000003"; then
  6861	  6842	            verdict=PASS
  6862	  6843	        fi
  6863	  6844	    else
  6864	  6845	        echo GB202_R595_NO_NODE
  6865	  6846	        dmesg | grep "bringup note 4753" || true
  6866	  6847	    fi
  6867	  6848	else
  6868	  6849	    echo GB202_R595_INSMOD_FAIL
  6869	  6850	fi
  6870	  6851	echo GB202_R595_ATTEMPT_$verdict
  6871	  6852	sync
  6872	  6853	poweroff -f
  6873	  6854	
  6874	  6855	exec
  6875	  6856	/bin/bash -lc "find . -name 'run-attempt.sh' -o -name 'run_attempt.sh'" in /mnt/6tb/nvdriver
  6876	  6857	 succeeded in 0ms:
  6877	  6858	./run-attempt.sh
  6878	  6859	
  6879	  6860	exec
  6880	  6861	/bin/bash -lc 'nl -ba run-attempt.sh | tail -120' in /mnt/6tb/nvdriver
  6881	  6862	 succeeded in 0ms:
  6882	  6863	     1	#!/bin/bash
  6883	  6864	     2	cd /mnt/6tb/nvdriver
  6884	  6865	     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
  6885	  6866	     4	echo $? > target/vm-gb202/qemu.rc
  6886	  6867	
  6887	  6868	exec
  6888	  6869	/bin/bash -lc "python3 -B - <<'PY'
  6889	  6870	import contextlib, io, json, sys
  6890	  6871	from pathlib import Path
  6891	  6872	from unittest.mock import Mock, patch
  6892	  6873	sys.path.insert(0,'tools/blackwell')
  6893	  6874	import test_vfio_score as t, vfio_gb202_plan as s
  6894	  6875	def score(log, rc='0'):
  6895	  6876	    lp, rp = Mock(spec=Path), Mock(spec=Path)
  6896	  6877	    lp.is_file.return_value=True
  6897	  6878	    lp.read_text.return_value=log
  6898	  6879	    rp.read_text.return_value=rc
  6899	  6880	    out=io.StringIO()
  6900	  6881	    with contextlib.redirect_stdout(out):
  6901	  6882	        s.score(lp,rp)
  6902	  6883	    return json.loads(out.getvalue())['verdict']
  6903	  6884	with patch.object(t, 'verdict', score), contextlib.redirect_stdout(io.StringIO()) as cap:
  6904	  6885	    res=t.main()
  6905	  6886	print('checked fixtures:',len(cap.getvalue().splitlines()),'suite result:',res)
  6906	  6887	base=t.PASS_LOG.read_text().replace('\\r','')
  6907	  6888	first=Path('reports/blackwell-gb202-r595-attempt-1-serial.log').read_text()
  6908	  6889	for mode, log in [('legacy',base),('boundary',t.boundary_case(base,False))]:
  6909	  6890	    start=log.index('GB202_R595_CONFIG_BEGIN\\n')+len('GB202_R595_CONFIG_BEGIN\\n')
  6910	  6891	    end=log.index('GB202_R595_CONFIG_END\\n')
  6911	  6892	    post=log.index('GB202_R595_ATTEMPT_PASS')+len('GB202_R595_ATTEMPT_PASS')
  6912	  6893	    at=log.rindex('[    4.936387]')
  6913	  6894	    loc=log.rindex('[    4.936218]')
  6914	  6895	    pref='[    4.936300] nvidia_rs 0000:00:03.0: '
  6915	  6896	    cases={
  6916	  6897	       'truncated at PASS':log[:post],
  6917	  6898	       'hexdump error only':log[:start]+'hexdump: /tmp/config: Input/output error\\n'+log[end:],
  6918	  6899	       'empty config':log[:start]+log[end:],
  6919	  6900	       'oops after PASS':log[:post]+'\\n[    4.948000] Oops: 0000 [#1] SMP\\n'+log[post:],
  6920	  6901	       'stale appended early boot':log+first.splitlines(keepends=True)[0],
  6921	  6902	       'torn teardown note': log[:at]+pref+'bringup no\\nte 47530005 dead0002\\n'+log[at:],
  6922	  6903	       'superseded unload status':log[:loc]+'[    4.936200] nvidia_rs 0000:00:03.0: bringup note 47530005 80000040\\n'+log[loc:],
  6923	  6904	    }
  6924	  6905	    print(mode, {k:score(v) for k,v in cases.items()})
  6925	  6906	PY" in /mnt/6tb/nvdriver
  6926	  6907	 succeeded in 0ms:
  6927	  6908	checked fixtures: 34 suite result: 0
  6928	  6909	legacy {'truncated at PASS': 'PASS', 'hexdump error only': 'PASS', 'empty config': 'PASS', 'oops after PASS': 'PASS', 'stale appended early boot': 'PASS', 'torn teardown note': 'PASS', 'superseded unload status': 'PASS'}
  6929	  6910	boundary {'truncated at PASS': 'PASS', 'hexdump error only': 'PASS', 'empty config': 'PASS', 'oops after PASS': 'PASS', 'stale appended early boot': 'PASS', 'torn teardown note': 'PASS', 'superseded unload status': 'PASS'}
  6930	  6911	
  6931	  6912	codex
  6932	  6913	All 34 fixtures passed in memory. Both modes also returned PASS when the capture ended at the guest PASS marker and when the config block contained only a `hexdump` error. I’ll check which remaining cases the guest and driver can actually produce.
  6933	  6914	exec
  6934	  6915	/bin/bash -lc "python3 -B - <<'PY'
  6935	  6916	import sys,contextlib,io,json
  6936	  6917	from pathlib import Path
  6937	  6918	from unittest.mock import Mock
  6938	  6919	sys.path.insert(0,'tools/blackwell')
  6939	  6920	import test_vfio_score as t, vfio_gb202_plan as s
  6940	  6921	base=t.PASS_LOG.read_text()
  6941	  6922	pair=t.boundary_case(base,False)
  6942	  6923	# dmesg -n 1 on this archive: no live module printk between START and open.
  6943	  6924	start=pair.index('\\n',pair.index('GB202_R595_MODULE_SHA256='))+1
  6944	  6925	end=pair.index('RC=0\\n',pair.index('GB202_R595_OPEN_'))+len('RC=0\\n')
  6945	  6926	pair=pair[:start]+'GB202_R595_OPEN_RC=0\\n'+pair[end:]
  6946	  6927	ins=pair.rindex('[    4.936387]')
  6947	  6928	prefix='[    4.936300] nvidia_rs 0000:00:03.0: bringup '
  6948	  6929	suffix='note 47530005 dead0002\\n'
  6949	  6930	oldboot=Path('reports/blackwell-gb202-r595-attempt-1-serial.log').read_text().split('Run /init as init process')[0]
  6950	  6931	for label,log in [('control',pair),('clean teardown error',pair[:ins]+prefix+suffix+pair[ins:]),('interrupted replay',pair[:ins]+prefix+'[    4.943000] console output\\n'+suffix+pair[ins:]),('one-byte loss',pair[:ins]+prefix+suffix[1:]+pair[ins:]),('previous run + partial new boot',pair+oldboot)]:
  6951	  6932	    lp=Mock(); lp.read_text.return_value=log; rp=Mock();rp.read_text.return_value='0'
  6952	  6933	    with contextlib.redirect_stdout(io.StringIO()) as out: s.score(lp,rp)
  6953	  6934	    print(label,json.loads(out.getvalue())['verdict'])
  6954	  6935	PY" in /mnt/6tb/nvdriver
  6955	  6936	 succeeded in 0ms:
  6956	  6937	control PASS
  6957	  6938	clean teardown error FAIL
  6958	  6939	interrupted replay PASS
  6959	  6940	one-byte loss PASS
  6960	  6941	previous run + partial new boot PASS
  6961	  6942	
  6962	  6943	codex
  6963	  6944	| Severity | Finding | Evidence (file:line) | Fix |
  6964	  6945	|---|---|---|---|
  6965	  6946	| High | Both modes returned PASS with the log cut immediately after `ATTEMPT_PASS`. `/init` still had to sync and power off, and a reused `qemu.rc` can still contain the previous run’s `0`. | [Guest shutdown:81](tools/blackwell/build_gb202_initramfs.sh:81) · [RC writer:4](run-attempt.sh:4) · [Scorer:400](tools/blackwell/vfio_gb202_plan.py:400) | Require positive shutdown evidence after PASS and publish the serial log and exit status together after QEMU exits. |
  6966	  6947	| High | Both modes accepted a complete passing capture followed by a real second boot truncated before `/init`. The old attempt supplied every required marker while the newer boot supplied none. | [Boot identification:305](tools/blackwell/vfio_gb202_plan.py:305) · [Captured boot banner:1](reports/blackwell-gb202-r595-attempt-1-serial.log:1) | Reject a second boot banner anywhere in the capture. Use a unique log and status path per launch. |
  6967	  6948	| High | Boundary mode rejected an intact `47530005 dead0002` but passed when console output split `bringup note` in its replay. This clock-boost cleanup failure can coexist with stage 3 and exit 0, and the newer guest suppresses the live copy. | [Driver failure:3101](src/nvidia/kernel/gsp_bringup.rs:3101) · [Console suppression:43](tools/blackwell/build_gb202_initramfs.sh:43) · [Literal substring check:246](tools/blackwell/vfio_gb202_plan.py:246) | Delimit the filtered replay and reject unrecognized lines inside it, including partial records. |
  6968	  6949	| High | Both modes accepted an explicit kernel `Oops:` after `ATTEMPT_PASS`, followed by power-down. A fault in a kernel worker can leave `/init` able to finish. | [Panic check:244](tools/blackwell/vfio_gb202_plan.py:244) · [Guest replay filter:68](tools/blackwell/build_gb202_initramfs.sh:68) | Reject kernel oops records through shutdown and include them in the guest replay when console logging is suppressed. |
  6969	  6950	| Medium | Both modes passed an empty config block and one containing only a `hexdump` I/O error. `/init` checks `cat` but emits `CONFIG_END` even if `hexdump` fails. | [Guest config dump:65](tools/blackwell/build_gb202_initramfs.sh:65) · [Marker-order check:313](tools/blackwell/vfio_gb202_plan.py:313) | Check `hexdump`’s exit status and require a complete dump with the GPU ID and final byte count. |
  6970	  6951	| Info | A fabricated single-open replay can overwrite a failed unload status with a later zero. The driver’s actual error path exits before stage 3. | [Last value wins:368](tools/blackwell/vfio_gb202_plan.py:368) · [Driver error propagation:3066](src/nvidia/kernel/gsp_bringup.rs:3066) | Optional hardening would reject contradictory status records. |
  6971	  6952	
  6972	  6953	OPEN
  6973	  6954	tokens used
  6974	  6955	49,121
  6975	  6956	| Severity | Finding | Evidence (file:line) | Fix |
  6976	  6957	|---|---|---|---|
  6977	  6958	| High | Both modes returned PASS with the log cut immediately after `ATTEMPT_PASS`. `/init` still had to sync and power off, and a reused `qemu.rc` can still contain the previous run’s `0`. | [Guest shutdown:81](tools/blackwell/build_gb202_initramfs.sh:81) · [RC writer:4](run-attempt.sh:4) · [Scorer:400](tools/blackwell/vfio_gb202_plan.py:400) | Require positive shutdown evidence after PASS and publish the serial log and exit status together after QEMU exits. |
  6978	  6959	| High | Both modes accepted a complete passing capture followed by a real second boot truncated before `/init`. The old attempt supplied every required marker while the newer boot supplied none. | [Boot identification:305](tools/blackwell/vfio_gb202_plan.py:305) · [Captured boot banner:1](reports/blackwell-gb202-r595-attempt-1-serial.log:1) | Reject a second boot banner anywhere in the capture. Use a unique log and status path per launch. |
  6979	  6960	| High | Boundary mode rejected an intact `47530005 dead0002` but passed when console output split `bringup note` in its replay. This clock-boost cleanup failure can coexist with stage 3 and exit 0, and the newer guest suppresses the live copy. | [Driver failure:3101](src/nvidia/kernel/gsp_bringup.rs:3101) · [Console suppression:43](tools/blackwell/build_gb202_initramfs.sh:43) · [Literal substring check:246](tools/blackwell/vfio_gb202_plan.py:246) | Delimit the filtered replay and reject unrecognized lines inside it, including partial records. |
  6980	  6961	| High | Both modes accepted an explicit kernel `Oops:` after `ATTEMPT_PASS`, followed by power-down. A fault in a kernel worker can leave `/init` able to finish. | [Panic check:244](tools/blackwell/vfio_gb202_plan.py:244) · [Guest replay filter:68](tools/blackwell/build_gb202_initramfs.sh:68) | Reject kernel oops records through shutdown and include them in the guest replay when console logging is suppressed. |
  6981	  6962	| Medium | Both modes passed an empty config block and one containing only a `hexdump` I/O error. `/init` checks `cat` but emits `CONFIG_END` even if `hexdump` fails. | [Guest config dump:65](tools/blackwell/build_gb202_initramfs.sh:65) · [Marker-order check:313](tools/blackwell/vfio_gb202_plan.py:313) | Check `hexdump`’s exit status and require a complete dump with the GPU ID and final byte count. |
  6982	  6963	| Info | A fabricated single-open replay can overwrite a failed unload status with a later zero. The driver’s actual error path exits before stage 3. | [Last value wins:368](tools/blackwell/vfio_gb202_plan.py:368) · [Driver error propagation:3066](src/nvidia/kernel/gsp_bringup.rs:3066) | Optional hardening would reject contradictory status records. |
  6983	  6964	
  6984	  6965	OPEN
  6985	
  6986	exec
  6987	/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh' in /mnt/6tb/nvdriver
  6988	exec
  6989	/bin/bash -lc 'nl -ba tools/blackwell/vfio_gb202_plan.py' in /mnt/6tb/nvdriver
  6990	exec
  6991	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
  6992	 succeeded in 0ms:
  6993	     1	#!/bin/sh
  6994	     2	# Builds the disposable-guest initramfs for ONE R595 GSP boot attempt on GB202
  6995	     3	# (tools/blackwell/vfio_gb202_plan.py). Offline: touches no GPU, binds nothing.
  6996	     4	#
  6997	     5	#   build_gb202_initramfs.sh <gate-enabled nvidia_rs.ko> [bringup level 1..8]
  6998	     6	#
  6999	     7	# The guest loads the module for the single 10de:2bb1 function it sees, opens its node
  7000	     8	# exactly once, prints every 4753xxxx bring-up note and one verdict line, and powers off:
  7001	     9	#   GB202_R595_ATTEMPT_PASS   only for note 47530001 00000003 (INIT_DONE, unload, HALTED)
  7002	    10	#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
  7003	    11	set -eu
  7004	    12	ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
  7005	    13	KO=${1:?usage: $0 <gate-enabled nvidia_rs.ko> [level]}
  7006	    14	LEVEL=${2:-1}
  7007	    15	case "$LEVEL" in [1-8]) ;; *) echo "ERROR: level must be 1..8" >&2; exit 1 ;; esac
  7008	    16	OUT="$ROOT/target/vm-gb202"
  7009	    17	FS="$OUT/root"
  7010	    18	FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
  7011	    19	KREL=$(uname -r)
  7012	    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
  7013	    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
  7014	    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
  7015	    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
  7016	    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
  7017	    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
  7018	    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
  7019	    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
  7020	    28	    exit 1
  7021	    29	fi
  7022	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
  7023	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
  7024	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  7025	    33	cp "$KO" "$FS/nvidia_rs.ko"
  7026	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  7027	    35	cat > "$FS/init" <<INIT
  7028	    36	#!/bin/busybox sh
  7029	    37	/bin/busybox --install -s /bin
  7030	    38	mount -t proc proc /proc
  7031	    39	mount -t sysfs sysfs /sys
  7032	    40	mount -t devtmpfs devtmpfs /dev
  7033	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  7034	    42	# The bring-up notes still reach the log through the dmesg replay below.
  7035	    43	dmesg -n 1
  7036	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  7037	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  7038	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  7039	    47	# Freshness boundary for the scorer, written into the kernel log itself so it is ordered
  7040	    48	# with the bring-up notes: only records after it belong to this attempt.
  7041	    49	echo nvrs-attempt-boundary > /dev/kmsg
  7042	    50	verdict=FAIL
  7043	    51	bdf=""
  7044	    52	for d in /sys/bus/pci/devices/*; do
  7045	    53	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  7046	    54	done
  7047	    55	if [ -z "\$bdf" ]; then
  7048	    56	    echo GB202_R595_NO_GPU
  7049	    57	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  7050	    58	    node=/dev/nvidia-rs-\$bdf
  7051	    59	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  7052	    60	    if [ -c \$node ]; then
  7053	    61	        # The single first-open; its result is reported, never retried.
  7054	    62	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  7055	    63	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  7056	    64	        echo GB202_R595_CONFIG_BEGIN
  7057	    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config && hexdump -C /tmp/config; then :
  7058	    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  7059	    67	        echo GB202_R595_CONFIG_END
  7060	    68	        echo GB202_R595_REPLAY_BEGIN
  7061	    69	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753|Oops|BUG:|Kernel panic|Call Trace" || true
  7062	    70	        echo GB202_R595_REPLAY_END
  7063	    71	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  7064	    72	        # Literal match (-F): the BDF's dots are not wildcards.
  7065	    73	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  7066	    74	            verdict=PASS
  7067	    75	        fi
  7068	    76	    else
  7069	    77	        echo GB202_R595_NO_NODE
  7070	    78	        echo GB202_R595_REPLAY_BEGIN
  7071	    79	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753|Oops|BUG:|Kernel panic|Call Trace" || true
  7072	    80	        echo GB202_R595_REPLAY_END
  7073	    81	    fi
  7074	    82	else
  7075	    83	    echo GB202_R595_INSMOD_FAIL
  7076	    84	fi
  7077	    85	echo GB202_R595_ATTEMPT_\$verdict
  7078	    86	# Anything the kernel reported after the verdict (the console only shows emergencies).
  7079	    87	echo GB202_R595_FINAL_BEGIN
  7080	    88	dmesg | grep -E "Oops|BUG:|Kernel panic|Call Trace" || true
  7081	    89	echo GB202_R595_FINAL_END
  7082	    90	sync
  7083	    91	poweroff -f
  7084	    92	INIT
  7085	    93	chmod +x "$FS/init"
  7086	    94	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  7087	    95	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  7088	    96	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  7089	    97	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  7090	    98	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  7091	    99	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  7092	   100	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  7093	   101	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  7094	   102	echo "${GATE:-0}" > "$OUT/gate"
  7095	   103	echo "$LEVEL" > "$OUT/level"
  7096	   104	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
  7097	   105	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
  7098	   106	# tracked copy in reports/ is restored afterwards (the gate owns that file).
  7099	   107	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
  7100	   108	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
  7101	   109	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
  7102	   110	    # there (committed or locally edited) and put it back afterwards.
  7103	   111	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
  7104	   112	    SAVED="$OUT/report.saved"
  7105	   113	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
  7106	   114	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
  7107	   115	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
  7108	   116	        cp "$REPORT" "$OUT/audit-report.json"
  7109	   117	    fi
  7110	   118	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
  7111	   119	fi
  7112	   120	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
  7113	   121	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"
  7114	
  7115	 succeeded in 0ms:
  7116	     1	#!/usr/bin/env python3
  7117	     2	"""Read-only preflight and launch plan for the first R595 GSP boot of the RTX PRO 6000
  7118	     3	Blackwell (GB202, 10de:2bb1) inside a disposable VFIO guest.
  7119	     4	
  7120	     5	This tool never binds, unbinds, loads modules or starts QEMU. It checks what can be
  7121	     6	checked without touching the GPU and prints the exact steps for the operator session,
  7122	     7	which needs the user's and Muse's explicit go (the GPU drives the desktop).
  7123	     8	
  7124	     9	Acceptance for the first attempt (Codex round 6): one bounded first-open at a bring-up
  7125	    10	level < 9 with `runtime_engines=0`; success = bring-up note `47530001 00000003`
  7126	    11	(INIT_DONE, unload RPC answered, valid HALTED). Any other outcome is a failed attempt and
  7127	    12	the guest is disposed of; the GPU is not returned to the desktop driver before a
  7128	    13	verified function-level reset.
  7129	    14	"""
  7130	    15	from __future__ import annotations
  7131	    16	
  7132	    17	import argparse
  7133	    18	import hashlib
  7134	    19	import json
  7135	    20	import os
  7136	    21	import re
  7137	    22	import subprocess
  7138	    23	from pathlib import Path
  7139	    24	
  7140	    25	ROOT = Path(__file__).resolve().parents[2]
  7141	    26	GPU = "0000:01:00.0"
  7142	    27	FW = Path("/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
  7143	    28	# The whole IOMMU group as recorded on this workstation: GPU + its HDA function.
  7144	    29	EXPECTED_GROUP = {"0000:01:00.0": "0x10de:0x2bb1", "0000:01:00.1": "0x10de:0x22e8"}
  7145	    30	ARCHIVE = ROOT / "target/vm-gb202/initramfs.cpio.gz"
  7146	    31	
  7147	    32	
  7148	    33	def sha256(p: Path) -> str | None:
  7149	    34	    try:
  7150	    35	        h = hashlib.sha256()
  7151	    36	        with p.open("rb") as f:
  7152	    37	            for chunk in iter(lambda: f.read(1 << 20), b""):
  7153	    38	                h.update(chunk)
  7154	    39	        return h.hexdigest()
  7155	    40	    except OSError:
  7156	    41	        return None
  7157	    42	
  7158	    43	
  7159	    44	def rd(p: Path) -> str | None:
  7160	    45	    try:
  7161	    46	        return p.read_text().strip()
  7162	    47	    except OSError:
  7163	    48	        return None
  7164	    49	
  7165	    50	
  7166	    51	def preflight(gpu: str) -> dict:
  7167	    52	    dev = Path("/sys/bus/pci/devices") / gpu
  7168	    53	    checks: dict[str, object] = {}
  7169	    54	    problems: list[str] = []
  7170	    55	    grp = dev / "iommu_group/devices"
  7171	    56	    members = sorted(p.name for p in grp.iterdir()) if grp.exists() else []
  7172	    57	    checks["iommu_group"] = members
  7173	    58	    funcs = {}
  7174	    59	    for m in members:
  7175	    60	        d = Path("/sys/bus/pci/devices") / m
  7176	    61	        drv = d / "driver"
  7177	    62	        funcs[m] = {
  7178	    63	            "id": f"{rd(d / 'vendor')}:{rd(d / 'device')}",
  7179	    64	            "class": rd(d / "class"),
  7180	    65	            "driver": drv.resolve().name if drv.exists() else None,
  7181	    66	        }
  7182	    67	    checks["functions"] = funcs
  7183	    68	    if {m: f["id"] for m, f in funcs.items()} != EXPECTED_GROUP:
  7184	    69	        problems.append(f"IOMMU group is not exactly {EXPECTED_GROUP}: {members}")
  7185	    70	    # BAR sizes: the guest's 64-bit PCI hole must hold BAR1 (and BAR3).
  7186	    71	    bars = []
  7187	    72	    res = rd(dev / "resource") or ""
  7188	    73	    for i, line in enumerate(res.splitlines()[:6]):
  7189	    74	        start, end, flags = (int(x, 16) for x in line.split())
  7190	    75	        if start:
  7191	    76	            bars.append({"bar": i, "start": hex(start), "size": end - start + 1, "flags": hex(flags)})
  7192	    77	    checks["bars"] = bars
  7193	    78	    # BAR0: 32-bit non-prefetchable registers (>= 16 MiB); a distinct 64-bit prefetchable
  7194	    79	    # FB BAR of >= 1 GiB (IORESOURCE_MEM 0x200, _PREFETCH 0x2000, _MEM_64 0x100000).
  7195	    80	    by = {b["bar"]: b for b in bars}
  7196	    81	    b0, b1 = by.get(0), by.get(1)
  7197	    82	    # IORESOURCE_DISABLED 0x10000000, IORESOURCE_UNSET 0x20000000: not usable.
  7198	    83	    bad = 0x30000000
  7199	    84	    if (not b0 or b0["size"] < 16 << 20 or int(b0["flags"], 16) & 0x2000
  7200	    85	            or not int(b0["flags"], 16) & 0x200 or int(b0["flags"], 16) & bad):  # IORESOURCE_MEM
  7201	    86	        problems.append("BAR0 is not a >=16 MiB non-prefetchable memory BAR")
  7202	    87	    if b1 and int(b1["flags"], 16) & bad:
  7203	    88	        problems.append("BAR1 is disabled or unassigned")
  7204	    89	    if not b1 or b1["size"] < 1 << 30 or (int(b1["flags"], 16) & 0x102200) != 0x102200:
  7205	    90	        problems.append("BAR1 is not a >=1 GiB 64-bit prefetchable FB BAR")
  7206	    91	    sub = f"{rd(dev / 'subsystem_vendor')}:{rd(dev / 'subsystem_device')}"
  7207	    92	    checks["subsystem"] = sub
  7208	    93	    if sub != "0x10de:0x204b":
  7209	    94	        problems.append(f"subsystem {sub} is not the recorded 10de:204b")
  7210	    95	    hole = 1 << 37  # 128 GiB
  7211	    96	    need = sum(b["size"] for b in bars if int(b["flags"], 16) & 0x00100000)  # IORESOURCE_MEM_64
  7212	    97	    while hole < 2 * need:
  7213	    98	        hole <<= 1
  7214	    99	    checks["pci_hole64_bytes"] = hole
  7215	   100	    # Guest pieces.
  7216	   101	    kver = os.uname().release
  7217	   102	    vmlinuz = ROOT / "target/vm/vmlinuz"
  7218	   103	    vm_ok = vmlinuz.is_file() and vmlinuz.stat().st_size > 0
  7219	   104	    if vm_ok:
  7220	   105	        out = subprocess.run(["file", "-b", str(vmlinuz)], capture_output=True, text=True).stdout
  7221	   106	        vm_ok = f"version {kver} " in out
  7222	   107	    checks["guest_kernel"] = {"path": str(vmlinuz), "ok": vm_ok}
  7223	   108	    if not vm_ok:
  7224	   109	        problems.append(f"target/vm/vmlinuz missing or not {kver}")
  7225	   110	    # The guest archive (tools/blackwell/build_gb202_initramfs.sh) carries the module and
  7226	   111	    # the firmware itself; no 9p mounts are used.
  7227	   112	    built = rd(ROOT / "target/vm-gb202/module.sha256")
  7228	   113	    checks["archive"] = {"path": str(ARCHIVE), "exists": ARCHIVE.is_file(),
  7229	   114	                         "module_sha256": built, "level": rd(ROOT / "target/vm-gb202/level")}
  7230	   115	    if not ARCHIVE.is_file() or not built:
  7231	   116	        problems.append("GB202 guest archive missing (run tools/blackwell/build_gb202_initramfs.sh)")
  7232	   117	    ko = ROOT / "kernel-open/nvidia_rs.ko"
  7233	   118	    checks["module"] = {"path": str(ko), "sha256": sha256(ko)}
  7234	   119	    if built and checks["module"]["sha256"] != built:
  7235	   120	        problems.append("archive module differs from kernel-open/nvidia_rs.ko (rebuild the archive)")
  7236	   121	    if ARCHIVE.is_file():
  7237	   122	        # What the guest will really load: hash the members inside the compressed archive.
  7238	   123	        def member_bytes(name: str) -> bytes | None:
  7239	   124	            r = subprocess.run(["bash", "-o", "pipefail", "-c",
  7240	   125	                                f"gzip -dc '{ARCHIVE}' | cpio -i --quiet --to-stdout '{name}'"],
  7241	   126	                               capture_output=True)
  7242	   127	            return r.stdout if r.returncode == 0 and r.stdout else None
  7243	   128	
  7244	   129	        def member(name: str) -> str | None:
  7245	   130	            b = member_bytes(name)
  7246	   131	            return hashlib.sha256(b).hexdigest() if b is not None else None
  7247	   132	        if subprocess.run(["gzip", "-t", str(ARCHIVE)]).returncode != 0:
  7248	   133	            problems.append("archive is truncated or corrupt")
  7249	   134	        inner_ko = member("nvidia_rs.ko")
  7250	   135	        inner_fw = member("lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
  7251	   136	        checks["archive"].update(inner_module=inner_ko, inner_firmware=inner_fw)
  7252	   137	        if inner_ko != built:
  7253	   138	            problems.append("module inside the archive differs from its recorded digest")
  7254	   139	        if inner_fw != rd(ROOT / "target/vm-gb202/firmware.sha256"):
  7255	   140	            problems.append("firmware inside the archive differs from its recorded digest")
  7256	   141	        if rd(ROOT / "target/vm-gb202/gate") != "1":
  7257	   142	            problems.append("archived module is not a gate-enabled build")
  7258	   143	        try:
  7259	   144	            report = json.loads(rd(ROOT / "target/vm-gb202/audit-report.json") or "{}")
  7260	   145	        except ValueError:
  7261	   146	            report = {}
  7262	   147	        checks["archive"]["audited_module"] = report.get("module_sha256")
  7263	   148	        # The audit must have passed for the very module inside the archive.
  7264	   149	        if report.get("passed") is not True or not inner_ko or report.get("module_sha256") != inner_ko:
  7265	   150	            problems.append("no passing tools/check_kernel_module.py audit of the archived module")
  7266	   151	        init = member_bytes("init") or b""
  7267	   152	        # The level on the insmod line itself (1..8, not a prefix of a longer number).
  7268	   153	        m = re.search(rb"^elif insmod /nvidia_rs\.ko [^\n]*\bbringup=([1-8])(?![0-9])", init, re.M)
  7269	   154	        checks["archive"]["init_level"] = m.group(1).decode() if m else None
  7270	   155	    # The binary decides, not the source: the module carries NV_RS_R595_GB20X_GATE=<0|1>.
  7271	   156	    marker = subprocess.run(f"strings '{ko}' | grep -ao 'NV_RS_R595_GB20X_GATE=[01]' | head -1",
  7272	   157	                            shell=True, capture_output=True, text=True).stdout.strip()
  7273	   158	    checks["gate_in_module"] = marker or None
  7274	   159	    if marker != "NV_RS_R595_GB20X_GATE=1":
  7275	   160	        problems.append("kernel-open/nvidia_rs.ko is not a gate-enabled build")
  7276	   161	    checks["firmware"] = {"path": str(FW), "sha256": sha256(FW)}
  7277	   162	    if checks["firmware"]["sha256"] is None:
  7278	   163	        problems.append(f"{FW} missing")
  7279	   164	    checks["host_iommu_pt"] = "iommu=pt" in (rd(Path("/proc/cmdline")) or "")
  7280	   165	    return {"checks": checks, "problems": problems}
  7281	   166	
  7282	   167	
  7283	   168	def plan(gpu: str, pf: dict, level: int) -> list[str]:
  7284	   169	    if pf["problems"]:
  7285	   170	        # No executable handoff or launch steps while anything is unresolved.
  7286	   171	        return ["# NOT READY: resolve the problems above, rebuild the archive, rerun."]
  7287	   172	    hole = pf["checks"]["pci_hole64_bytes"] >> 30
  7288	   173	    fns = pf["checks"]["iommu_group"]
  7289	   174	    return [
  7290	   175	        "# Offline, before any handoff (no GPU access):",
  7291	   176	        "#   build with R595_GB20X_FSP_BOOT_ENABLED = true; python3 tools/check_kernel_module.py",
  7292	   177	        f"#   sh tools/blackwell/build_gb202_initramfs.sh kernel-open/nvidia_rs.ko {level}",
  7293	   178	        "#   rerun this preflight: it must print READY.",
  7294	   179	        "# 0. Operator + Muse: stop the desktop session on this GPU and every GPU job;",
  7295	   180	        "#    confirm nothing holds /dev/nvidia*; keep SSH access to the host.",
  7296	   181	        "# 1. Hand the whole IOMMU group to vfio-pci (both functions):",
  7297	   182	        *[f"echo {f} | sudo tee /sys/bus/pci/devices/{f}/driver/unbind; "
  7298	   183	          f"echo vfio-pci | sudo tee /sys/bus/pci/devices/{f}/driver_override; "
  7299	   184	          f"echo {f} | sudo tee /sys/bus/pci/drivers/vfio-pci/bind" for f in fns],
  7300	   185	        "# 2. One disposable guest, bounded from the host; serial and exit status are kept:",
  7301	   186	        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
  7302	   187	        f"-global q35-pcihost.pci-hole64-size={hole}G "
  7303	   188	        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
  7304	   189	        + " -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz "
  7305	   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
  7306	   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
  7307	   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
  7308	   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
  7309	   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
  7310	   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
  7311	   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
  7312	   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
  7313	   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
  7314	   199	        "#    return it to the stock driver.",
  7315	   200	    ]
  7316	   201	
  7317	   202	
  7318	   203	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
  7319	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
  7320	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
  7321	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
  7322	   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
  7323	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL|REPLAY_BEGIN|REPLAY_END|"
  7324	   209	                       r"FINAL_BEGIN|FINAL_END)", re.ASCII)
  7325	   210	
  7326	   211	
  7327	   212	def score(log: Path, rc_file: Path) -> int:
  7328	   213	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
  7329	   214	
  7330	   215	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
  7331	   216	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
  7332	   217	    record on the shared console; START, open result and PASS appear once each, in that
  7333	   218	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
  7334	   219	    records on one BDF between START and PASS."""
  7335	   220	    raw = log.read_text(errors="replace") if log.is_file() else ""
  7336	   221	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
  7337	   222	    problems = []
  7338	   223	    out: list[str] = []
  7339	   224	    i = 0
  7340	   225	    while i < len(lines):
  7341	   226	        l = lines[i]
  7342	   227	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
  7343	   228	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
  7344	   229	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
  7345	   230	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
  7346	   231	            out.append(m.group(2))
  7347	   232	            out.append(m.group(1) + lines[i + 1])
  7348	   233	            i += 2
  7349	   234	            continue
  7350	   235	        out.append(l)
  7351	   236	        i += 1
  7352	   237	    for n, l in enumerate(out):
  7353	   238	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
  7354	   239	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
  7355	   240	                and not MARKER_RE.fullmatch(l):
  7356	   241	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
  7357	   242	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
  7358	   243	    # Fail closed on guest-side failure signs anywhere in the log (Codex round 38).
  7359	   244	    for n, l in enumerate(out):
  7360	   245	        if any(k in l for k in ("Kernel panic", "Oops", "BUG:", "Call Trace")):
  7361	   246	            problems.append(f"line {n + 1}: guest kernel fault {l[:60]!r}")
  7362	   247	        if "bringup note 4753" in l and not NOTE_RE.fullmatch(l):
  7363	   248	            problems.append(f"line {n + 1}: unresolved bring-up note {l[:80]!r}")
  7364	   249	        if l == "GB202_R595_CONFIG_READ_FAIL":
  7365	   250	            problems.append("guest could not read config space after the open")
  7366	   251	
  7367	   252	    def where(prefix: str) -> list[int]:
  7368	   253	        return [n for n, l in marks if l.startswith(prefix)]
  7369	   254	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
  7370	   255	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
  7371	   256	    # Branches of /init that end the attempt without a pass.
  7372	   257	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
  7373	   258	        if where(term):
  7374	   259	            problems.append(f"guest reported {term}")
  7375	   260	    digests = where("GB202_R595_MODULE_SHA256=")
  7376	   261	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
  7377	   262	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
  7378	   263	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
  7379	   264	    elif not starts[0] < opens[0] < passes[0]:
  7380	   265	        problems.append("START, open result and PASS are not in that order")
  7381	   266	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
  7382	   267	        problems.append(f"open result {out[opens[0]]!r}")
  7383	   268	    digest_checked = False
  7384	   269	    if digests:
  7385	   270	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
  7386	   271	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
  7387	   272	            problems.append("module digest marker missing order or repeated")
  7388	   273	        elif out[digests[0]].split("=", 1)[1] != want_ko:
  7389	   274	            problems.append("guest loaded a module other than the archived one")
  7390	   275	        else:
  7391	   276	            digest_checked = True
  7392	   277	    # Stage evidence, by log position (Codex rounds 33-36). Windows: live = (START, OPEN_RC),
  7393	   278	    # replay = (last CONFIG_END, PASS); OPEN_RC < last CONFIG_END < PASS keeps them disjoint.
  7394	   279	    BND = re.compile(r"\[\s*([0-9]+\.[0-9]+)\] nvrs-attempt-boundary", re.ASCII)
  7395	   280	    bnds = [n for n, l in enumerate(out) if BND.fullmatch(l)]
  7396	   281	    if any("nvrs-attempt-boundary" in l and not BND.fullmatch(l) for l in out):
  7397	   282	        problems.append("malformed attempt boundary record")
  7398	   283	    # Archives that print the module digest also write the boundary: both or neither.
  7399	   284	    if digests and not bnds:
  7400	   285	        problems.append("newer archive (module digest present) without an attempt boundary")
  7401	   286	    if bnds and len(digests) != 1:
  7402	   287	        problems.append("attempt boundary present without exactly one module digest")
  7403	   288	    ces, cbs = where("GB202_R595_CONFIG_END"), where("GB202_R595_CONFIG_BEGIN")
  7404	   289	    # The GPU this guest enumerated as 10de:2bb1: stage evidence must name it.
  7405	   290	    pre = "\n".join(out[:starts[0]] if len(starts) == 1 else [])
  7406	   291	    enum = re.findall(r"^\[\s*[0-9.]+\] pci ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
  7407	   292	                      r"\[([0-9a-f]{4}:[0-9a-f]{4})\] ", pre, re.M | re.ASCII)
  7408	   293	    gpus = {b for b, i in enum if i == "10de:2bb1"}
  7409	   294	    if any(b in gpus and i != "10de:2bb1" for b, i in enum):
  7410	   295	        problems.append("conflicting device IDs for the GPU's BDF")
  7411	   296	    if len(gpus) != 1:
  7412	   297	        problems.append(f"guest enumerated {len(gpus)} 10de:2bb1 functions (expected 1)")
  7413	   298	    gpu = next(iter(gpus)) if len(gpus) == 1 else None
  7414	   299	    # The driver's own verdict: a teardown failure or a non-zero exit fails the attempt.
  7415	   300	    for m in map(NOTE_RE.fullmatch, out):
  7416	   301	        if m and m.group(2) == "47530005" and m.group(3).startswith("dead"):
  7417	   302	            problems.append(f"teardown verdict {m.group(3)}")
  7418	   303	        if m and m.group(2) == "47530007" and m.group(3) != "00000000":
  7419	   304	            problems.append(f"boot exit {m.group(3)}")
  7420	   305	    # Lower bound for this attempt's kernel records: when /init started.
  7421	   306	    init_ts = [float(m.group(1)) for m in
  7422	   307	               (re.fullmatch(r"\[\s*([0-9]+\.[0-9]+)\] Run /init as init process", l, re.ASCII)
  7423	   308	                for l in out) if m]
  7424	   309	    if len(init_ts) != 1:
  7425	   310	        problems.append(f"{len(init_ts)} '/init' start records (expected 1)")
  7426	   311	    t_init = init_ts[0] if len(init_ts) == 1 else float("inf")
  7427	   312	    if len(starts) == 1 and len(opens) == 1 and len(passes) == 1:
  7428	   313	        S0, O0, P0 = starts[0], opens[0], passes[0]
  7429	   314	        if not (S0 < O0 < P0) or len(ces) != 1 or len(cbs) != 1 or \
  7430	   315	                not O0 < cbs[0] < ces[0] < P0:
  7431	   316	            problems.append("no single START < OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS order")
  7432	   317	        else:
  7433	   318	            C0 = ces[0]
  7434	   319	
  7435	   320	            def ts(m):
  7436	   321	                return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
  7437	   322	
  7438	   323	            def bdf_ok(b):
  7439	   324	                dev, fn = b.split(":")[2].split(".")
  7440	   325	                return int(dev, 16) < 32
  7441	   326	
  7442	   327	            def stages(lo, hi):
  7443	   328	                """(position, match) of the stage-2/3 nvidia_rs records strictly inside."""
  7444	   329	                got = {}
  7445	   330	                for n in range(lo + 1, hi):
  7446	   331	                    m = NOTE_RE.fullmatch(out[n])
  7447	   332	                    if m and m.group(2) == "47530001" and m.group(3) in ("00000002", "00000003"):
  7448	   333	                        got.setdefault(m.group(3), []).append((n, m))
  7449	   334	                return got
  7450	   335	
  7451	   336	            def ordered(got, after_ts=None):
  7452	   337	                """Exactly one stage 2 and one stage 3, same valid BDF, 2 before 3 by position
  7453	   338	                and by timestamp (and after `after_ts`)."""
  7454	   339	                s2, s3 = got.get("00000002", []), got.get("00000003", [])
  7455	   340	                if len(s2) != 1 or len(s3) != 1:
  7456	   341	                    return None
  7457	   342	                (n2, m2), (n3, m3) = s2[0], s3[0]
  7458	   343	                if not (n2 < n3 and ts(m2) < ts(m3) and m2.group(1) == m3.group(1)
  7459	   344	                        and bdf_ok(m2.group(1)) and m2.group(1) == gpu):
  7460	   345	                    return None
  7461	   346	                if after_ts is not None and not ts(m2) > after_ts:
  7462	   347	                    return None
  7463	   348	                if not ts(m2) > t_init:
  7464	   349	                    return None
  7465	   350	                return (m2.group(0), m3.group(0))
  7466	   351	
  7467	   352	            def key(r):
  7468	   353	                m = NOTE_RE.fullmatch(r)
  7469	   354	                return (ts(m), m.group(1), m.group(2), m.group(3))
  7470	   355	
  7471	   356	            def success_after(lo, hi, n2, n3):
  7472	   357	                """In (lo, hi): the GPU's unload status 0 and HALTED set after stage 2 (the
  7473	   358	                driver emits them just before stage 3), exit 0 after stage 3, and no
  7474	   359	                post-init error note anywhere in the window."""
  7475	   360	                want = {"47530005": None, "47530006": None, "47530007": None}
  7476	   361	                for n in range(lo + 1, hi):
  7477	   362	                    m = NOTE_RE.fullmatch(out[n])
  7478	   363	                    if not m or m.group(1) != gpu:
  7479	   364	                        continue
  7480	   365	                    if m.group(2) == "47530022":
  7481	   366	                        return False
  7482	   367	                    after = n > n3 if m.group(2) == "47530007" else n > n2
  7483	   368	                    if after and m.group(2) in want:
  7484	   369	                        want[m.group(2)] = int(m.group(3), 16)
  7485	   370	                return (want["47530005"] == 0 and want["47530006"] is not None
  7486	   371	                        and want["47530006"] & 1 == 1 and want["47530007"] == 0)
  7487	   372	            replay = stages(C0, P0)
  7488	   373	            if bnds:
  7489	   374	                # Newer archives: exactly one boundary in the whole log, in the replay window,
  7490	   375	                # and both stage records after it there.
  7491	   376	                if len(bnds) != 1 or not C0 < bnds[0] < P0:
  7492	   377	                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
  7493	   378	                else:
  7494	   379	                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
  7495	   380	                    got = stages(bnds[0], P0)
  7496	   381	                    if ordered(got, t0) is None:
  7497	   382	                        problems.append("no stage 2 then stage 3 after the attempt boundary")
  7498	   383	                    elif not t0 > t_init:
  7499	   384	                        problems.append("attempt boundary older than /init")
  7500	   385	                    elif not success_after(bnds[0], P0, got["00000002"][0][0],
  7501	   386	                                           got["00000003"][0][0]):
  7502	   387	                        problems.append("replay lacks unload 0, HALTED and exit 0 after stage 3 "
  7503	   388	                                        "(or has a post-init error)")
  7504	   389	            else:
  7505	   390	                # Legacy (attempt 4): the identical ordered pair live and in the replay.
  7506	   391	                live = ordered(stages(S0, O0))
  7507	   392	                before = {key(l) for l in out[:S0] if NOTE_RE.fullmatch(l)}
  7508	   393	                rep_pair = ordered(replay)
  7509	   394	                if live is None or rep_pair is None or \
  7510	   395	                        [key(r) for r in rep_pair] != [key(r) for r in live] or \
  7511	   396	                        any(key(r) in before for r in live) or \
  7512	   397	                        not success_after(C0, P0, replay["00000002"][0][0],
  7513	   398	                                          replay["00000003"][0][0]):
  7514	   399	                    problems.append("legacy log: stage 2/3 not both live and replayed identically, "
  7515	   400	                                    "new to this attempt, and followed by unload 0, HALTED, exit 0")
  7516	   401	    # One boot, cleanly powered off after the verdict (a cut log or a second boot fails).
  7517	   402	    boots = sum(1 for l in out if re.search(r"\] Linux version ", l))
  7518	   403	    if boots != 1:
  7519	   404	        problems.append(f"{boots} guest boot banner(s) (expected 1)")
  7520	   405	    offs = [n for n, l in enumerate(out) if re.fullmatch(r"\[\s*[0-9.]+\] reboot: Power down", l)]
  7521	   406	    if not (len(passes) == 1 and offs and offs[-1] > passes[0]):
  7522	   407	        problems.append("no 'reboot: Power down' after the verdict (log cut short?)")
  7523	   408	    # The exit status must not predate the log it scores (a reused path).
  7524	   409	    try:
  7525	   410	        if rc_file.stat().st_mtime + 1 < log.stat().st_mtime:
  7526	   411	            problems.append("QEMU exit status is older than the serial log")
  7527	   412	    except OSError:
  7528	   413	        problems.append("QEMU exit status or log unreadable")
  7529	   414	    # Config dump: the GPU's ID at offset 0 and the full 256 bytes.
  7530	   415	    if len(cbs) == 1 and len(ces) == 1 and cbs[0] < ces[0]:
  7531	   416	        blk = out[cbs[0] + 1:ces[0]]
  7532	   417	        if not (blk and blk[0].startswith("00000000  de 10 b1 2b") and "00000100" in blk):
  7533	   418	            problems.append("config dump incomplete (no 10de:2bb1 at 0 or not 256 bytes)")
  7534	   419	    # Newer archives delimit the replay: every line inside must be a complete record.
  7535	   420	    rb, re_ = where("GB202_R595_REPLAY_BEGIN"), where("GB202_R595_REPLAY_END")
  7536	   421	    if digests and not (rb and re_):
  7537	   422	        problems.append("newer archive without a delimited replay")
  7538	   423	    for b, e in zip(rb, re_):
  7539	   424	        for n in range(b + 1, e):
  7540	   425	            if not (NOTE_RE.fullmatch(out[n]) or BND.fullmatch(out[n])):
  7541	   426	                problems.append(f"line {n + 1}: unrecognized record inside the replay")
  7542	   427	    rc = rd(rc_file)
  7543	   428	    if rc != "0":
  7544	   429	        problems.append(f"QEMU rc {rc}")
  7545	   430	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
  7546	   431	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
  7547	   432	                      "module_digest_checked": digest_checked, "problems": problems,
  7548	   433	                      "notes": notes_all}, indent=2))
  7549	   434	    return 1 if problems else 0
  7550	   435	
  7551	   436	
  7552	   437	def main() -> int:
  7553	   438	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
  7554	   439	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
  7555	   440	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
  7556	   441	    ap.add_argument("--gpu", default=GPU)
  7557	   442	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
  7558	   443	    ap.add_argument("--json", action="store_true")
  7559	   444	    a = ap.parse_args()
  7560	   445	    if not 1 <= a.level <= 8:
  7561	   446	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
  7562	   447	    pf = preflight(a.gpu)
  7563	   448	    # The archived /init decides the level the guest will use.
  7564	   449	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
  7565	   450	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
  7566	   451	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
  7567	   452	    if a.json:
  7568	   453	        print(json.dumps(out, indent=2))
  7569	   454	    else:
  7570	   455	        print(json.dumps(pf, indent=2))
  7571	   456	        print("\n".join(out["plan"]))
  7572	   457	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
  7573	   458	    return 0 if out["ready"] else 1
  7574	   459	
  7575	   460	
  7576	   461	if __name__ == "__main__":
  7577	   462	    raise SystemExit(main())
  7578	
  7579	 succeeded in 0ms:
  7580	     1	#!/usr/bin/env python3
  7581	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
  7582	     3	
  7583	     4	    python3 tools/blackwell/test_vfio_score.py
  7584	     5	
  7585	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
  7586	     7	"""
  7587	     8	from __future__ import annotations
  7588	     9	
  7589	    10	import json
  7590	    11	import subprocess
  7591	    12	import sys
  7592	    13	import tempfile
  7593	    14	from pathlib import Path
  7594	    15	
  7595	    16	ROOT = Path(__file__).resolve().parents[2]
  7596	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
  7597	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
  7598	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  7599	    20	
  7600	    21	
  7601	    22	def verdict(text: str, rc: str = "0") -> str:
  7602	    23	    with tempfile.TemporaryDirectory() as d:
  7603	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
  7604	    25	        log.write_text(text)
  7605	    26	        rcf.write_text(rc + "\n")
  7606	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
  7607	    28	                             capture_output=True, text=True).stdout
  7608	    29	        return json.loads(out)["verdict"]
  7609	    30	
  7610	    31	
  7611	    32	def stale_stages(base: str) -> str:
  7612	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
  7613	    34	    lines = base.split("\n")
  7614	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  7615	    36	    moved = []
  7616	    37	    for stage in ("00000002", "00000003"):
  7617	    38	        for k in range(start + 1, len(lines)):
  7618	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
  7619	    40	                moved.append(lines.pop(k))
  7620	    41	                break
  7621	    42	    return "\n".join(lines[:start] + moved + lines[start:])
  7622	    43	
  7623	    44	
  7624	    45	def dup_replay(base: str) -> str:
  7625	    46	    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
  7626	    47	    moved = stale_stages(base)
  7627	    48	    lines = moved.split("\n")
  7628	    49	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  7629	    50	    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
  7630	    51	    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])
  7631	    52	
  7632	    53	
  7633	    54	def boundary_case(base: str, stage2_before: bool) -> str:
  7634	    55	    """A newer-archive log: the boundary record in the replay, stages around it."""
  7635	    56	    lines = base.split("\n")
  7636	    57	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  7637	    58	    bnd = "[    0.445000] nvrs-attempt-boundary"
  7638	    59	    # Newer archives print the loaded module's digest right after START.
  7639	    60	    digest = (ROOT / "target/vm-gb202/module.sha256").read_text().strip()
  7640	    61	    k = lines.index("GB202_R595_ATTEMPT_START level=1")
  7641	    62	    lines.insert(k + 1, "GB202_R595_MODULE_SHA256=" + digest)
  7642	    63	    ce += 1
  7643	    64	    if stage2_before:
  7644	    65	        # Stage 2 replayed before the boundary (and with an older timestamp).
  7645	    66	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
  7646	    67	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
  7647	    68	        lines.insert(ce + 2, bnd)
  7648	    69	    else:
  7649	    70	        lines.insert(ce + 1, bnd)
  7650	    71	    # Newer archives delimit the replay.
  7651	    72	    lines.insert(ce + 1, "GB202_R595_REPLAY_BEGIN")
  7652	    73	    p = lines.index("GB202_R595_ATTEMPT_PASS")
  7653	    74	    lines.insert(p, "GB202_R595_REPLAY_END")
  7654	    75	    return "\n".join(lines)
  7655	    76	
  7656	    77	
  7657	    78	def _drop_config_body(lines):
  7658	    79	    cb = lines.index("GB202_R595_CONFIG_BEGIN")
  7659	    80	    ce = lines.index("GB202_R595_CONFIG_END")
  7660	    81	    return lines[:cb + 1] + lines[ce:]
  7661	    82	
  7662	    83	
  7663	    84	def _ce(lines):
  7664	    85	    return max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  7665	    86	
  7666	    87	
  7667	    88	def boundary_live_only(base: str) -> str:
  7668	    89	    lines = base.split("\n")
  7669	    90	    ce = _ce(lines)
  7670	    91	    lines = [l for k, l in enumerate(lines)
  7671	    92	             if not (k > ce and l.endswith(("47530001 00000002", "47530001 00000003")))]
  7672	    93	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  7673	    94	    lines.insert(start + 1, "[    0.440000] nvrs-attempt-boundary")
  7674	    95	    return "\n".join(lines)
  7675	    96	
  7676	    97	
  7677	    98	def legacy_single_copy(base: str) -> str:
  7678	    99	    lines = base.split("\n")
  7679	   100	    ce = _ce(lines)
  7680	   101	    cb = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_BEGIN")
  7681	   102	    block = lines[cb:ce + 1]
  7682	   103	    rest = lines[:cb] + lines[ce + 1:]
  7683	   104	    rest = [l for k, l in enumerate(rest)
  7684	   105	            if not (k >= cb and l.endswith(("47530001 00000002", "47530001 00000003")))]
  7685	   106	    start = rest.index("GB202_R595_ATTEMPT_START level=1")
  7686	   107	    return "\n".join(rest[:start + 1] + block + rest[start + 1:])
  7687	   108	
  7688	   109	
  7689	   110	def reverse_replay(base: str) -> str:
  7690	   111	    lines = base.split("\n")
  7691	   112	    ce = _ce(lines)
  7692	   113	    k2 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000002"))
  7693	   114	    k3 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000003"))
  7694	   115	    lines[k2], lines[k3] = lines[k3], lines[k2]
  7695	   116	    return "\n".join(lines)
  7696	   117	
  7697	   118	
  7698	   119	def main() -> int:
  7699	   120	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
  7700	   121	    assert base.count(SPLIT) == 1
  7701	   122	    cases = {
  7702	   123	        "attempt 4 as captured": (base, "PASS"),
  7703	   124	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
  7704	   125	        "FAIL appended to the splitting printk": (
  7705	   126	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  7706	   127	        "FAIL behind a stray prefix": (
  7707	   128	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  7708	   129	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
  7709	   130	            "FAIL"),
  7710	   131	        "second open result split after GB202_": (
  7711	   132	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  7712	   133	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  7713	   134	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  7714	   135	        "open and PASS before START": (
  7715	   136	            base.replace("GB202_R595_ATTEMPT_START level=1",
  7716	   137	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
  7717	   138	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
  7718	   139	        "stage notes quoted by another driver": (
  7719	   140	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
  7720	   141	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
  7721	   142	            "FAIL"),
  7722	   143	        "contradictory module digests": (
  7723	   144	            base.replace("GB202_R595_ATTEMPT_START level=1",
  7724	   145	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
  7725	   146	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
  7726	   147	        "FAIL split after G": (
  7727	   148	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
  7728	   149	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  7729	   150	        "FAIL split after GB20": (
  7730	   151	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
  7731	   152	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
  7732	   153	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  7733	   154	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  7734	   155	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  7735	   156	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  7736	   157	        "stage records moved before START (replay only after)": (
  7737	   158	            stale_stages(base), "FAIL"),
  7738	   159	        "full-width domain digits in the BDF": (
  7739	   160	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
  7740	   161	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
  7741	   162	        "live stages before START, replay duplicated after CONFIG_END": (
  7742	   163	            dup_replay(base), "FAIL"),
  7743	   164	        "boundary-mode: stage 2 before the kernel-log boundary": (
  7744	   165	            boundary_case(base, stage2_before=True), "FAIL"),
  7745	   166	        "boundary-mode: both stages after the kernel-log boundary": (
  7746	   167	            boundary_case(base, stage2_before=False), "PASS"),
  7747	   168	        "boundary-mode: boundary and stages only before OPEN_RC": (
  7748	   169	            boundary_live_only(base), "FAIL"),
  7749	   170	        "legacy: config moved before the live stages, replay deleted": (
  7750	   171	            legacy_single_copy(base), "FAIL"),
  7751	   172	        "boundary-mode: second boundary before START": (
  7752	   173	            "[    0.100000] nvrs-attempt-boundary\n" + boundary_case(base, stage2_before=False), "FAIL"),
  7753	   174	        "legacy: replay reversed (stage 3 before stage 2)": (reverse_replay(base), "FAIL"),
  7754	   175	        "teardown -EIO in the exit note": (
  7755	   176	            base.replace("bringup note 47530007 00000000", "bringup note 47530007 00060005"), "FAIL"),
  7756	   177	        "stages attributed to the audio function": (
  7757	   178	            base.replace("0000:00:03.0: bringup note 47530001", "0000:00:04.0: bringup note 47530001"),
  7758	   179	            "FAIL"),
  7759	   180	        "malformed boundary selects legacy": (
  7760	   181	            boundary_case(base, stage2_before=False).replace(
  7761	   182	                "nvrs-attempt-boundary", "nvrs-attempt-boundary [truncated]"), "FAIL"),
  7762	   183	        "legacy pair already present before START": (
  7763	   184	            base.replace("GB202_R595_ATTEMPT_START level=1",
  7764	   185	                         "[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002\n"
  7765	   186	                         "GB202_R595_ATTEMPT_START level=1", 1), "FAIL"),
  7766	   187	        "stray CONFIG_END before the real config block": (
  7767	   188	            base.replace("GB202_R595_CONFIG_BEGIN", "GB202_R595_CONFIG_END\nGB202_R595_CONFIG_BEGIN", 1),
  7768	   189	            "FAIL"),
  7769	   190	        "unload status non-zero": (
  7770	   191	            base.replace("bringup note 47530005 00000000", "bringup note 47530005 80000040"), "FAIL"),
  7771	   192	        "HALTED clear": (
  7772	   193	            base.replace("bringup note 47530006 00000003", "bringup note 47530006 00000002"), "FAIL"),
  7773	   194	        "post-init error note present": (
  7774	   195	            base.replace("bringup note 47530021 c2000006",
  7775	   196	                         "bringup note 47530021 c2000006\n[    4.762720] nvidia_rs 0000:00:03.0: "
  7776	   197	                         "bringup note 47530022 00000040"), "FAIL"),
  7777	   198	        "interleaved park note from attempt 1": (
  7778	   199	            base.replace("GB202_R595_ATTEMPT_PASS\n", "nvidia-rs-0000:00:03.0: Input/output error"
  7779	   200	                         "vidia_rs 0000:00:03.0: bringup note 47530005 dead0001\n"
  7780	   201	                         "GB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  7781	   202	        "guest kernel panic after PASS": (
  7782	   203	            base + "\n[    5.000000] Kernel panic - not syncing: test\n", "FAIL"),
  7783	   204	        "config read failure": (
  7784	   205	            base.replace("GB202_R595_CONFIG_BEGIN\n", "GB202_R595_CONFIG_BEGIN\nGB202_R595_CONFIG_READ_FAIL\n"),
  7785	   206	            "FAIL"),
  7786	   207	        "boundary-mode: module digest deleted": (
  7787	   208	            "\n".join(l for l in boundary_case(base, stage2_before=False).split("\n")
  7788	   209	                      if not l.startswith("GB202_R595_MODULE_SHA256=")), "FAIL"),
  7789	   210	        "GPU BDF enumerated as the audio function before START": (
  7790	   211	            base.replace("pci 0000:00:03.0: [10de:2bb1]", "pci 0000:00:03.0: [10de:22e8]", 1), "FAIL"),
  7791	   212	        "log cut right after PASS": (
  7792	   213	            base[:base.index("GB202_R595_ATTEMPT_PASS") + len("GB202_R595_ATTEMPT_PASS\n")], "FAIL"),
  7793	   214	        "second boot appended": (
  7794	   215	            base + "\n[    0.000000] Linux version 7.0.0-44-generic (test)\n", "FAIL"),
  7795	   216	        "kernel Oops after PASS": (
  7796	   217	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\n[    4.94] Oops: 0000 [#1]\n"),
  7797	   218	            "FAIL"),
  7798	   219	        "empty config block": (
  7799	   220	            "\n".join(_drop_config_body(base.split("\n"))), "FAIL"),
  7800	   221	        "boundary-mode: split note inside the delimited replay": (
  7801	   222	            boundary_case(base, stage2_before=False).replace(
  7802	   223	                "GB202_R595_REPLAY_BEGIN", "GB202_R595_REPLAY_BEGIN\n[    4.0] nvidia_rs 0000:00:03.0: bringup", 1),
  7803	   224	            "FAIL"),
  7804	   225	    }
  7805	   226	    bad = 0
  7806	   227	    for name, case in cases.items():
  7807	   228	        text, want = case[0], case[1]
  7808	   229	        got = verdict(text, case[2] if len(case) > 2 else "0")
  7809	   230	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
  7810	   231	        bad += got != want
  7811	   232	    return 1 if bad else 0
  7812	   233	
  7813	   234	
  7814	   235	if __name__ == "__main__":
  7815	   236	    sys.exit(main())
  7816	
  7817	exec
  7818	/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '318,495p'" in /mnt/6tb/nvdriver
  7819	 succeeded in 0ms:
  7820	   318	            C0 = ces[0]
  7821	   319	
  7822	   320	            def ts(m):
  7823	   321	                return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
  7824	   322	
  7825	   323	            def bdf_ok(b):
  7826	   324	                dev, fn = b.split(":")[2].split(".")
  7827	   325	                return int(dev, 16) < 32
  7828	   326	
  7829	   327	            def stages(lo, hi):
  7830	   328	                """(position, match) of the stage-2/3 nvidia_rs records strictly inside."""
  7831	   329	                got = {}
  7832	   330	                for n in range(lo + 1, hi):
  7833	   331	                    m = NOTE_RE.fullmatch(out[n])
  7834	   332	                    if m and m.group(2) == "47530001" and m.group(3) in ("00000002", "00000003"):
  7835	   333	                        got.setdefault(m.group(3), []).append((n, m))
  7836	   334	                return got
  7837	   335	
  7838	   336	            def ordered(got, after_ts=None):
  7839	   337	                """Exactly one stage 2 and one stage 3, same valid BDF, 2 before 3 by position
  7840	   338	                and by timestamp (and after `after_ts`)."""
  7841	   339	                s2, s3 = got.get("00000002", []), got.get("00000003", [])
  7842	   340	                if len(s2) != 1 or len(s3) != 1:
  7843	   341	                    return None
  7844	   342	                (n2, m2), (n3, m3) = s2[0], s3[0]
  7845	   343	                if not (n2 < n3 and ts(m2) < ts(m3) and m2.group(1) == m3.group(1)
  7846	   344	                        and bdf_ok(m2.group(1)) and m2.group(1) == gpu):
  7847	   345	                    return None
  7848	   346	                if after_ts is not None and not ts(m2) > after_ts:
  7849	   347	                    return None
  7850	   348	                if not ts(m2) > t_init:
  7851	   349	                    return None
  7852	   350	                return (m2.group(0), m3.group(0))
  7853	   351	
  7854	   352	            def key(r):
  7855	   353	                m = NOTE_RE.fullmatch(r)
  7856	   354	                return (ts(m), m.group(1), m.group(2), m.group(3))
  7857	   355	
  7858	   356	            def success_after(lo, hi, n2, n3):
  7859	   357	                """In (lo, hi): the GPU's unload status 0 and HALTED set after stage 2 (the
  7860	   358	                driver emits them just before stage 3), exit 0 after stage 3, and no
  7861	   359	                post-init error note anywhere in the window."""
  7862	   360	                want = {"47530005": None, "47530006": None, "47530007": None}
  7863	   361	                for n in range(lo + 1, hi):
  7864	   362	                    m = NOTE_RE.fullmatch(out[n])
  7865	   363	                    if not m or m.group(1) != gpu:
  7866	   364	                        continue
  7867	   365	                    if m.group(2) == "47530022":
  7868	   366	                        return False
  7869	   367	                    after = n > n3 if m.group(2) == "47530007" else n > n2
  7870	   368	                    if after and m.group(2) in want:
  7871	   369	                        want[m.group(2)] = int(m.group(3), 16)
  7872	   370	                return (want["47530005"] == 0 and want["47530006"] is not None
  7873	   371	                        and want["47530006"] & 1 == 1 and want["47530007"] == 0)
  7874	   372	            replay = stages(C0, P0)
  7875	   373	            if bnds:
  7876	   374	                # Newer archives: exactly one boundary in the whole log, in the replay window,
  7877	   375	                # and both stage records after it there.
  7878	   376	                if len(bnds) != 1 or not C0 < bnds[0] < P0:
  7879	   377	                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
  7880	   378	                else:
  7881	   379	                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
  7882	   380	                    got = stages(bnds[0], P0)
  7883	   381	                    if ordered(got, t0) is None:
  7884	   382	                        problems.append("no stage 2 then stage 3 after the attempt boundary")
  7885	   383	                    elif not t0 > t_init:
  7886	   384	                        problems.append("attempt boundary older than /init")
  7887	   385	                    elif not success_after(bnds[0], P0, got["00000002"][0][0],
  7888	   386	                                           got["00000003"][0][0]):
  7889	   387	                        problems.append("replay lacks unload 0, HALTED and exit 0 after stage 3 "
  7890	   388	                                        "(or has a post-init error)")
  7891	   389	            else:
  7892	   390	                # Legacy (attempt 4): the identical ordered pair live and in the replay.
  7893	   391	                live = ordered(stages(S0, O0))
  7894	   392	                before = {key(l) for l in out[:S0] if NOTE_RE.fullmatch(l)}
  7895	   393	                rep_pair = ordered(replay)
  7896	   394	                if live is None or rep_pair is None or \
  7897	   395	                        [key(r) for r in rep_pair] != [key(r) for r in live] or \
  7898	   396	                        any(key(r) in before for r in live) or \
  7899	   397	                        not success_after(C0, P0, replay["00000002"][0][0],
  7900	   398	                                          replay["00000003"][0][0]):
  7901	   399	                    problems.append("legacy log: stage 2/3 not both live and replayed identically, "
  7902	   400	                                    "new to this attempt, and followed by unload 0, HALTED, exit 0")
  7903	   401	    # One boot, cleanly powered off after the verdict (a cut log or a second boot fails).
  7904	   402	    boots = sum(1 for l in out if re.search(r"\] Linux version ", l))
  7905	   403	    if boots != 1:
  7906	   404	        problems.append(f"{boots} guest boot banner(s) (expected 1)")
  7907	   405	    offs = [n for n, l in enumerate(out) if re.fullmatch(r"\[\s*[0-9.]+\] reboot: Power down", l)]
  7908	   406	    if not (len(passes) == 1 and offs and offs[-1] > passes[0]):
  7909	   407	        problems.append("no 'reboot: Power down' after the verdict (log cut short?)")
  7910	   408	    # The exit status must not predate the log it scores (a reused path).
  7911	   409	    try:
  7912	   410	        if rc_file.stat().st_mtime + 1 < log.stat().st_mtime:
  7913	   411	            problems.append("QEMU exit status is older than the serial log")
  7914	   412	    except OSError:
  7915	   413	        problems.append("QEMU exit status or log unreadable")
  7916	   414	    # Config dump: the GPU's ID at offset 0 and the full 256 bytes.
  7917	   415	    if len(cbs) == 1 and len(ces) == 1 and cbs[0] < ces[0]:
  7918	   416	        blk = out[cbs[0] + 1:ces[0]]
  7919	   417	        if not (blk and blk[0].startswith("00000000  de 10 b1 2b") and "00000100" in blk):
  7920	   418	            problems.append("config dump incomplete (no 10de:2bb1 at 0 or not 256 bytes)")
  7921	   419	    # Newer archives delimit the replay: every line inside must be a complete record.
  7922	   420	    rb, re_ = where("GB202_R595_REPLAY_BEGIN"), where("GB202_R595_REPLAY_END")
  7923	   421	    if digests and not (rb and re_):
  7924	   422	        problems.append("newer archive without a delimited replay")
  7925	   423	    for b, e in zip(rb, re_):
  7926	   424	        for n in range(b + 1, e):
  7927	   425	            if not (NOTE_RE.fullmatch(out[n]) or BND.fullmatch(out[n])):
  7928	   426	                problems.append(f"line {n + 1}: unrecognized record inside the replay")
  7929	   427	    rc = rd(rc_file)
  7930	   428	    if rc != "0":
  7931	   429	        problems.append(f"QEMU rc {rc}")
  7932	   430	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
  7933	   431	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
  7934	   432	                      "module_digest_checked": digest_checked, "problems": problems,
  7935	   433	                      "notes": notes_all}, indent=2))
  7936	   434	    return 1 if problems else 0
  7937	   435	
  7938	   436	
  7939	   437	def main() -> int:
  7940	   438	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
  7941	   439	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
  7942	   440	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
  7943	   441	    ap.add_argument("--gpu", default=GPU)
  7944	   442	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
  7945	   443	    ap.add_argument("--json", action="store_true")
  7946	   444	    a = ap.parse_args()
  7947	   445	    if not 1 <= a.level <= 8:
  7948	   446	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
  7949	   447	    pf = preflight(a.gpu)
  7950	   448	    # The archived /init decides the level the guest will use.
  7951	   449	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
  7952	   450	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
  7953	   451	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
  7954	   452	    if a.json:
  7955	   453	        print(json.dumps(out, indent=2))
  7956	   454	    else:
  7957	   455	        print(json.dumps(pf, indent=2))
  7958	   456	        print("\n".join(out["plan"]))
  7959	   457	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
  7960	   458	    return 0 if out["ready"] else 1
  7961	   459	
  7962	   460	
  7963	   461	if __name__ == "__main__":
  7964	   462	    raise SystemExit(main())
  7965	
  7966	exec
  7967	/bin/bash -lc "rg -n 'GB202_R595_|Power down|Linux version' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
  7968	 exited 127 in 0ms:
  7969	/bin/bash: line 1: rg: command not found
  7970	
  7971	exec
  7972	/bin/bash -lc 'nl -ba run-attempt.sh' in /mnt/6tb/nvdriver
  7973	exec
  7974	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
  7975	exec
  7976	/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh | head -155' in /mnt/6tb/nvdriver
  7977	 succeeded in 0ms:
  7978	     1	#!/bin/bash
  7979	     2	cd /mnt/6tb/nvdriver
  7980	     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
  7981	     4	echo $? > target/vm-gb202/qemu.rc
  7982	
  7983	 succeeded in 0ms:
  7984	     1	#!/bin/sh
  7985	     2	# Builds the disposable-guest initramfs for ONE R595 GSP boot attempt on GB202
  7986	     3	# (tools/blackwell/vfio_gb202_plan.py). Offline: touches no GPU, binds nothing.
  7987	     4	#
  7988	     5	#   build_gb202_initramfs.sh <gate-enabled nvidia_rs.ko> [bringup level 1..8]
  7989	     6	#
  7990	     7	# The guest loads the module for the single 10de:2bb1 function it sees, opens its node
  7991	     8	# exactly once, prints every 4753xxxx bring-up note and one verdict line, and powers off:
  7992	     9	#   GB202_R595_ATTEMPT_PASS   only for note 47530001 00000003 (INIT_DONE, unload, HALTED)
  7993	    10	#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
  7994	    11	set -eu
  7995	    12	ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
  7996	    13	KO=${1:?usage: $0 <gate-enabled nvidia_rs.ko> [level]}
  7997	    14	LEVEL=${2:-1}
  7998	    15	case "$LEVEL" in [1-8]) ;; *) echo "ERROR: level must be 1..8" >&2; exit 1 ;; esac
  7999	    16	OUT="$ROOT/target/vm-gb202"
  8000	    17	FS="$OUT/root"
  8001	    18	FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
  8002	    19	KREL=$(uname -r)
  8003	    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
  8004	    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
  8005	    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
  8006	    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
  8007	    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
  8008	    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
  8009	    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
  8010	    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
  8011	    28	    exit 1
  8012	    29	fi
  8013	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
  8014	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
  8015	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  8016	    33	cp "$KO" "$FS/nvidia_rs.ko"
  8017	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  8018	    35	cat > "$FS/init" <<INIT
  8019	    36	#!/bin/busybox sh
  8020	    37	/bin/busybox --install -s /bin
  8021	    38	mount -t proc proc /proc
  8022	    39	mount -t sysfs sysfs /sys
  8023	    40	mount -t devtmpfs devtmpfs /dev
  8024	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  8025	    42	# The bring-up notes still reach the log through the dmesg replay below.
  8026	    43	dmesg -n 1
  8027	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  8028	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  8029	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  8030	    47	# Freshness boundary for the scorer, written into the kernel log itself so it is ordered
  8031	    48	# with the bring-up notes: only records after it belong to this attempt.
  8032	    49	echo nvrs-attempt-boundary > /dev/kmsg
  8033	    50	verdict=FAIL
  8034	    51	bdf=""
  8035	    52	for d in /sys/bus/pci/devices/*; do
  8036	    53	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  8037	    54	done
  8038	    55	if [ -z "\$bdf" ]; then
  8039	    56	    echo GB202_R595_NO_GPU
  8040	    57	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  8041	    58	    node=/dev/nvidia-rs-\$bdf
  8042	    59	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  8043	    60	    if [ -c \$node ]; then
  8044	    61	        # The single first-open; its result is reported, never retried.
  8045	    62	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  8046	    63	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  8047	    64	        echo GB202_R595_CONFIG_BEGIN
  8048	    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config && hexdump -C /tmp/config; then :
  8049	    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  8050	    67	        echo GB202_R595_CONFIG_END
  8051	    68	        echo GB202_R595_REPLAY_BEGIN
  8052	    69	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753|Oops|BUG:|Kernel panic|Call Trace" || true
  8053	    70	        echo GB202_R595_REPLAY_END
  8054	    71	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  8055	    72	        # Literal match (-F): the BDF's dots are not wildcards.
  8056	    73	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  8057	    74	            verdict=PASS
  8058	    75	        fi
  8059	    76	    else
  8060	    77	        echo GB202_R595_NO_NODE
  8061	    78	        echo GB202_R595_REPLAY_BEGIN
  8062	    79	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753|Oops|BUG:|Kernel panic|Call Trace" || true
  8063	    80	        echo GB202_R595_REPLAY_END
  8064	    81	    fi
  8065	    82	else
  8066	    83	    echo GB202_R595_INSMOD_FAIL
  8067	    84	fi
  8068	    85	echo GB202_R595_ATTEMPT_\$verdict
  8069	    86	# Anything the kernel reported after the verdict (the console only shows emergencies).
  8070	    87	echo GB202_R595_FINAL_BEGIN
  8071	    88	dmesg | grep -E "Oops|BUG:|Kernel panic|Call Trace" || true
  8072	    89	echo GB202_R595_FINAL_END
  8073	    90	sync
  8074	    91	poweroff -f
  8075	    92	INIT
  8076	    93	chmod +x "$FS/init"
  8077	    94	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  8078	    95	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  8079	    96	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  8080	    97	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  8081	    98	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  8082	    99	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  8083	   100	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  8084	   101	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  8085	   102	echo "${GATE:-0}" > "$OUT/gate"
  8086	   103	echo "$LEVEL" > "$OUT/level"
  8087	   104	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
  8088	   105	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
  8089	   106	# tracked copy in reports/ is restored afterwards (the gate owns that file).
  8090	   107	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
  8091	   108	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
  8092	   109	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
  8093	   110	    # there (committed or locally edited) and put it back afterwards.
  8094	   111	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
  8095	   112	    SAVED="$OUT/report.saved"
  8096	   113	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
  8097	   114	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
  8098	   115	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
  8099	   116	        cp "$REPORT" "$OUT/audit-report.json"
  8100	   117	    fi
  8101	   118	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
  8102	   119	fi
  8103	   120	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
  8104	   121	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"
  8105	
  8106	 succeeded in 0ms:
  8107	     1	#!/usr/bin/env python3
  8108	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
  8109	     3	
  8110	     4	    python3 tools/blackwell/test_vfio_score.py
  8111	     5	
  8112	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
  8113	     7	"""
  8114	     8	from __future__ import annotations
  8115	     9	
  8116	    10	import json
  8117	    11	import subprocess
  8118	    12	import sys
  8119	    13	import tempfile
  8120	    14	from pathlib import Path
  8121	    15	
  8122	    16	ROOT = Path(__file__).resolve().parents[2]
  8123	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
  8124	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
  8125	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  8126	    20	
  8127	    21	
  8128	    22	def verdict(text: str, rc: str = "0") -> str:
  8129	    23	    with tempfile.TemporaryDirectory() as d:
  8130	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
  8131	    25	        log.write_text(text)
  8132	    26	        rcf.write_text(rc + "\n")
  8133	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
  8134	    28	                             capture_output=True, text=True).stdout
  8135	    29	        return json.loads(out)["verdict"]
  8136	    30	
  8137	    31	
  8138	    32	def stale_stages(base: str) -> str:
  8139	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
  8140	    34	    lines = base.split("\n")
  8141	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  8142	    36	    moved = []
  8143	    37	    for stage in ("00000002", "00000003"):
  8144	    38	        for k in range(start + 1, len(lines)):
  8145	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
  8146	    40	                moved.append(lines.pop(k))
  8147	    41	                break
  8148	    42	    return "\n".join(lines[:start] + moved + lines[start:])
  8149	    43	
  8150	    44	
  8151	    45	def dup_replay(base: str) -> str:
  8152	    46	    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
  8153	    47	    moved = stale_stages(base)
  8154	    48	    lines = moved.split("\n")
  8155	    49	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  8156	    50	    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
  8157	    51	    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])
  8158	    52	
  8159	    53	
  8160	    54	def boundary_case(base: str, stage2_before: bool) -> str:
  8161	    55	    """A newer-archive log: the boundary record in the replay, stages around it."""
  8162	    56	    lines = base.split("\n")
  8163	    57	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  8164	    58	    bnd = "[    0.445000] nvrs-attempt-boundary"
  8165	    59	    # Newer archives print the loaded module's digest right after START.
  8166	    60	    digest = (ROOT / "target/vm-gb202/module.sha256").read_text().strip()
  8167	    61	    k = lines.index("GB202_R595_ATTEMPT_START level=1")
  8168	    62	    lines.insert(k + 1, "GB202_R595_MODULE_SHA256=" + digest)
  8169	    63	    ce += 1
  8170	    64	    if stage2_before:
  8171	    65	        # Stage 2 replayed before the boundary (and with an older timestamp).
  8172	    66	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
  8173	    67	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
  8174	    68	        lines.insert(ce + 2, bnd)
  8175	    69	    else:
  8176	    70	        lines.insert(ce + 1, bnd)
  8177	    71	    # Newer archives delimit the replay.
  8178	    72	    lines.insert(ce + 1, "GB202_R595_REPLAY_BEGIN")
  8179	    73	    p = lines.index("GB202_R595_ATTEMPT_PASS")
  8180	    74	    lines.insert(p, "GB202_R595_REPLAY_END")
  8181	    75	    return "\n".join(lines)
  8182	    76	
  8183	    77	
  8184	    78	def _drop_config_body(lines):
  8185	    79	    cb = lines.index("GB202_R595_CONFIG_BEGIN")
  8186	    80	    ce = lines.index("GB202_R595_CONFIG_END")
  8187	    81	    return lines[:cb + 1] + lines[ce:]
  8188	    82	
  8189	    83	
  8190	    84	def _ce(lines):
  8191	    85	    return max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  8192	    86	
  8193	    87	
  8194	    88	def boundary_live_only(base: str) -> str:
  8195	    89	    lines = base.split("\n")
  8196	    90	    ce = _ce(lines)
  8197	    91	    lines = [l for k, l in enumerate(lines)
  8198	    92	             if not (k > ce and l.endswith(("47530001 00000002", "47530001 00000003")))]
  8199	    93	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  8200	    94	    lines.insert(start + 1, "[    0.440000] nvrs-attempt-boundary")
  8201	    95	    return "\n".join(lines)
  8202	    96	
  8203	    97	
  8204	    98	def legacy_single_copy(base: str) -> str:
  8205	    99	    lines = base.split("\n")
  8206	   100	    ce = _ce(lines)
  8207	   101	    cb = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_BEGIN")
  8208	   102	    block = lines[cb:ce + 1]
  8209	   103	    rest = lines[:cb] + lines[ce + 1:]
  8210	   104	    rest = [l for k, l in enumerate(rest)
  8211	   105	            if not (k >= cb and l.endswith(("47530001 00000002", "47530001 00000003")))]
  8212	   106	    start = rest.index("GB202_R595_ATTEMPT_START level=1")
  8213	   107	    return "\n".join(rest[:start + 1] + block + rest[start + 1:])
  8214	   108	
  8215	   109	
  8216	   110	def reverse_replay(base: str) -> str:
  8217	   111	    lines = base.split("\n")
  8218	   112	    ce = _ce(lines)
  8219	   113	    k2 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000002"))
  8220	   114	    k3 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000003"))
  8221	   115	    lines[k2], lines[k3] = lines[k3], lines[k2]
  8222	   116	    return "\n".join(lines)
  8223	   117	
  8224	   118	
  8225	   119	def main() -> int:
  8226	   120	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
  8227	   121	    assert base.count(SPLIT) == 1
  8228	   122	    cases = {
  8229	   123	        "attempt 4 as captured": (base, "PASS"),
  8230	   124	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
  8231	   125	        "FAIL appended to the splitting printk": (
  8232	   126	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  8233	   127	        "FAIL behind a stray prefix": (
  8234	   128	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  8235	   129	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
  8236	   130	            "FAIL"),
  8237	   131	        "second open result split after GB202_": (
  8238	   132	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  8239	   133	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  8240	   134	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  8241	   135	        "open and PASS before START": (
  8242	   136	            base.replace("GB202_R595_ATTEMPT_START level=1",
  8243	   137	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
  8244	   138	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
  8245	   139	        "stage notes quoted by another driver": (
  8246	   140	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
  8247	   141	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
  8248	   142	            "FAIL"),
  8249	   143	        "contradictory module digests": (
  8250	   144	            base.replace("GB202_R595_ATTEMPT_START level=1",
  8251	   145	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
  8252	   146	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
  8253	   147	        "FAIL split after G": (
  8254	   148	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
  8255	   149	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  8256	   150	        "FAIL split after GB20": (
  8257	   151	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
  8258	   152	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
  8259	   153	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  8260	   154	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  8261	   155	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  8262	   156	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  8263	   157	        "stage records moved before START (replay only after)": (
  8264	   158	            stale_stages(base), "FAIL"),
  8265	   159	        "full-width domain digits in the BDF": (
  8266	   160	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
  8267	   161	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
  8268	   162	        "live stages before START, replay duplicated after CONFIG_END": (
  8269	   163	            dup_replay(base), "FAIL"),
  8270	   164	        "boundary-mode: stage 2 before the kernel-log boundary": (
  8271	   165	            boundary_case(base, stage2_before=True), "FAIL"),
  8272	   166	        "boundary-mode: both stages after the kernel-log boundary": (
  8273	   167	            boundary_case(base, stage2_before=False), "PASS"),
  8274	   168	        "boundary-mode: boundary and stages only before OPEN_RC": (
  8275	   169	            boundary_live_only(base), "FAIL"),
  8276	   170	        "legacy: config moved before the live stages, replay deleted": (
  8277	   171	            legacy_single_copy(base), "FAIL"),
  8278	   172	        "boundary-mode: second boundary before START": (
  8279	   173	            "[    0.100000] nvrs-attempt-boundary\n" + boundary_case(base, stage2_before=False), "FAIL"),
  8280	   174	        "legacy: replay reversed (stage 3 before stage 2)": (reverse_replay(base), "FAIL"),
  8281	   175	        "teardown -EIO in the exit note": (
  8282	   176	            base.replace("bringup note 47530007 00000000", "bringup note 47530007 00060005"), "FAIL"),
  8283	   177	        "stages attributed to the audio function": (
  8284	   178	            base.replace("0000:00:03.0: bringup note 47530001", "0000:00:04.0: bringup note 47530001"),
  8285	   179	            "FAIL"),
  8286	   180	        "malformed boundary selects legacy": (
  8287	   181	            boundary_case(base, stage2_before=False).replace(
  8288	   182	                "nvrs-attempt-boundary", "nvrs-attempt-boundary [truncated]"), "FAIL"),
  8289	   183	        "legacy pair already present before START": (
  8290	   184	            base.replace("GB202_R595_ATTEMPT_START level=1",
  8291	   185	                         "[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002\n"
  8292	   186	                         "GB202_R595_ATTEMPT_START level=1", 1), "FAIL"),
  8293	   187	        "stray CONFIG_END before the real config block": (
  8294	   188	            base.replace("GB202_R595_CONFIG_BEGIN", "GB202_R595_CONFIG_END\nGB202_R595_CONFIG_BEGIN", 1),
  8295	   189	            "FAIL"),
  8296	   190	        "unload status non-zero": (
  8297	   191	            base.replace("bringup note 47530005 00000000", "bringup note 47530005 80000040"), "FAIL"),
  8298	   192	        "HALTED clear": (
  8299	   193	            base.replace("bringup note 47530006 00000003", "bringup note 47530006 00000002"), "FAIL"),
  8300	   194	        "post-init error note present": (
  8301	   195	            base.replace("bringup note 47530021 c2000006",
  8302	   196	                         "bringup note 47530021 c2000006\n[    4.762720] nvidia_rs 0000:00:03.0: "
  8303	   197	                         "bringup note 47530022 00000040"), "FAIL"),
  8304	   198	        "interleaved park note from attempt 1": (
  8305	   199	            base.replace("GB202_R595_ATTEMPT_PASS\n", "nvidia-rs-0000:00:03.0: Input/output error"
  8306	   200	                         "vidia_rs 0000:00:03.0: bringup note 47530005 dead0001\n"
  8307	   201	                         "GB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  8308	   202	        "guest kernel panic after PASS": (
  8309	   203	            base + "\n[    5.000000] Kernel panic - not syncing: test\n", "FAIL"),
  8310	   204	        "config read failure": (
  8311	   205	            base.replace("GB202_R595_CONFIG_BEGIN\n", "GB202_R595_CONFIG_BEGIN\nGB202_R595_CONFIG_READ_FAIL\n"),
  8312	   206	            "FAIL"),
  8313	   207	        "boundary-mode: module digest deleted": (
  8314	   208	            "\n".join(l for l in boundary_case(base, stage2_before=False).split("\n")
  8315	   209	                      if not l.startswith("GB202_R595_MODULE_SHA256=")), "FAIL"),
  8316	   210	        "GPU BDF enumerated as the audio function before START": (
  8317	   211	            base.replace("pci 0000:00:03.0: [10de:2bb1]", "pci 0000:00:03.0: [10de:22e8]", 1), "FAIL"),
  8318	   212	        "log cut right after PASS": (
  8319	   213	            base[:base.index("GB202_R595_ATTEMPT_PASS") + len("GB202_R595_ATTEMPT_PASS\n")], "FAIL"),
  8320	   214	        "second boot appended": (
  8321	   215	            base + "\n[    0.000000] Linux version 7.0.0-44-generic (test)\n", "FAIL"),
  8322	   216	        "kernel Oops after PASS": (
  8323	   217	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\n[    4.94] Oops: 0000 [#1]\n"),
  8324	   218	            "FAIL"),
  8325	   219	        "empty config block": (
  8326	   220	            "\n".join(_drop_config_body(base.split("\n"))), "FAIL"),
  8327	   221	        "boundary-mode: split note inside the delimited replay": (
  8328	   222	            boundary_case(base, stage2_before=False).replace(
  8329	   223	                "GB202_R595_REPLAY_BEGIN", "GB202_R595_REPLAY_BEGIN\n[    4.0] nvidia_rs 0000:00:03.0: bringup", 1),
  8330	   224	            "FAIL"),
  8331	   225	    }
  8332	   226	    bad = 0
  8333	   227	    for name, case in cases.items():
  8334	   228	        text, want = case[0], case[1]
  8335	   229	        got = verdict(text, case[2] if len(case) > 2 else "0")
  8336	   230	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
  8337	   231	        bad += got != want
  8338	   232	    return 1 if bad else 0
  8339	   233	
  8340	   234	
  8341	   235	if __name__ == "__main__":
  8342	   236	    sys.exit(main())
  8343	
  8344	exec
  8345	/bin/bash -lc "grep -nE 'Oops|BUG:|Call Trace|Kernel panic' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
  8346	 exited 1 in 0ms:
  8347	exec
  8348	/bin/bash -lc 'ls reports/*gb202*serial*' in /mnt/6tb/nvdriver
  8349	 succeeded in 0ms:
  8350	reports/blackwell-gb202-oracle-serial.log
  8351	reports/blackwell-gb202-r595-attempt-1-serial.log
  8352	reports/blackwell-gb202-r595-attempt-2-serial.log
  8353	reports/blackwell-gb202-r595-attempt-3-serial.log
  8354	reports/blackwell-gb202-r595-attempt-4-serial.log
  8355	reports/blackwell-gb202-r595-attempt-serial.log
  8356	reports/blackwell-gb202-r595-attempt1-serial.log
  8357	
  8358	exec
  8359	/bin/bash -lc 'tail -85 reports/blackwell-gb202-r595-attempt-4-serial.log | cat -n' in /mnt/6tb/nvdriver
  8360	exec
  8361	/bin/bash -lc 'ls -l /usr/bin/busybox' in /mnt/6tb/nvdriver
  8362	exec
  8363	/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3050,3135p'" in /mnt/6tb/nvdriver
  8364	 succeeded in 0ms:
  8365	-rwxr-xr-x 1 nobody nogroup 2190672 Jan 15  2026 /usr/bin/busybox
  8366	
  8367	 succeeded in 0ms:
  8368	     1	[    0.427304] AppArmor: AppArmor sha256 policy hashing enabled
  8369	     2	[    0.427306] ima: No TPM chip found, activating TPM-bypass!
  8370	     3	[    0.427309] Loading compiled-in module X.509 certificates
  8371	     4	[    0.427539] Loaded X.509 cert 'Build time autogenerated kernel key: bc1de7c2f3460e237ee5eab5e5f0f3a3509765a0'
  8372	     5	[    0.427540] ima: Allocated hash algorithm: sha256
  8373	     6	[    0.427550] ima: No architecture policies found
  8374	     7	[    0.427560] evm: Initialising EVM extended attributes:
  8375	     8	[    0.427560] evm: security.selinux
  8376	     9	[    0.427561] evm: security.SMACK64
  8377	    10	[    0.427561] evm: security.SMACK64EXEC
  8378	    11	[    0.427561] evm: security.SMACK64TRANSMUTE
  8379	    12	[    0.427561] evm: security.SMACK64MMAP
  8380	    13	[    0.427561] evm: security.apparmor
  8381	    14	[    0.427562] evm: security.ima
  8382	    15	[    0.427562] evm: security.capability
  8383	    16	[    0.427562] evm: HMAC attrs: 0x1
  8384	    17	[    0.427722] PM:   Magic number: 6:825:10
  8385	    18	[    0.427750] memory memory54: hash matches
  8386	    19	[    0.427858] RAS: Correctable Errors collector initialized.
  8387	    20	[    0.427954] clk: Disabling unused clocks
  8388	    21	[    0.427955] PM: genpd: Disabling unused power domains
  8389	    22	[    0.434892] Freeing unused decrypted memory: 2028K
  8390	    23	[    0.435403] Freeing unused kernel image (initmem) memory: 5316K
  8391	    24	[    0.435421] Write protecting the kernel read-only data: 43008k
  8392	    25	[    0.435609] Freeing unused kernel image (text/rodata gap) memory: 648K
  8393	    26	[    0.435860] Freeing unused kernel image (rodata/data gap) memory: 1712K
  8394	    27	[    0.441195] x86/mm: Checked W+X mappings: passed, no W+X pages found.
  8395	    28	[    0.441200] Run /init as init process
  8396	    29	GB202_R595_ATTEMPT_START level=1
  8397	    30	[    0.446800] nvidia_rs: loading out-of-tree module taints kernel.
  8398	    31	[    0.446807] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
  8399	    32	[    0.449488] ACPI: \_SB_.GSIH: Enabled at IRQ 23
  8400	    33	[    0.449570] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
  8401	    34	[    0.449594] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
  8402	    35	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  8403	    36	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  8404	    37	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  8405	    38	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  8406	    39	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  8407	    40	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  8408	    41	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  8409	    42	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  8410	    43	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  8411	    44	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  8412	    45	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  8413	    46	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  8414	    47	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  8415	    48	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  8416	    49	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  8417	    50	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  8418	    51	RC=0
  8419	    52	GB202_R595_CONFIG_BEGIN
  8420	    53	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
  8421	    54	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
  8422	    55	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
  8423	    56	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
  8424	    57	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
  8425	    58	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  8426	    59	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
  8427	    60	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
  8428	    61	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
  8429	    62	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
  8430	    63	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  8431	    64	*
  8432	    65	00000100
  8433	    66	GB202_R595_CONFIG_END
  8434	    67	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  8435	    68	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  8436	    69	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  8437	    70	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  8438	    71	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  8439	    72	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  8440	    73	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  8441	    74	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  8442	    75	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  8443	    76	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  8444	    77	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  8445	    78	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  8446	    79	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  8447	    80	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  8448	    81	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  8449	    82	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  8450	    83	GB202_R595_ATTEMPT_PASS
  8451	    84	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
  8452	    85	[    4.950887] reboot: Power down
  8453	
  8454	 succeeded in 0ms:
  8455	  3050	                pci,
  8456	  3051	                NOTE_GSP_UNLOAD,
  8457	  3052	                match unloaded.status {
  8458	  3053	                    Ok(()) => 0,
  8459	  3054	                    Err(s) => 0x8000_0000 | s.0,
  8460	  3055	                },
  8461	  3056	            );
  8462	  3057	            nv_rs_bringup_note(
  8463	  3058	                pci,
  8464	  3059	                NOTE_GSP_UNLOAD_STATE,
  8465	  3060	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  8466	  3061	            );
  8467	  3062	        }
  8468	  3063	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  8469	  3064	        // follows does not replace it.
  8470	  3065	        post_init.map_err(status_errno)?;
  8471	  3066	        unloaded.status.map_err(status_errno)?;
  8472	  3067	        unsafe {
  8473	  3068	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  8474	  3069	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  8475	  3070	        }
  8476	  3071	        Ok(())
  8477	  3072	    })();
  8478	  3073	
  8479	  3074	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  8480	  3075	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  8481	  3076	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  8482	  3077	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  8483	  3078	    if let (Some(rpc), Ok(())) = (keep, &res) {
  8484	  3079	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  8485	  3080	        return Ok(());
  8486	  3081	    }
  8487	  3082	    if res.is_ok() {
  8488	  3083	        *phase = R595Phase::Teardown;
  8489	  3084	    }
  8490	  3085	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  8491	  3086	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  8492	  3087	    // stock attempts it and only logs a failure.
  8493	  3088	    if clock_boost {
  8494	  3089	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  8495	  3090	            let mut host = R595Host {
  8496	  3091	                regs: &mut guard,
  8497	  3092	                reg_save_area: [0; 8],
  8498	  3093	            };
  8499	  3094	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  8500	  3095	                &mut host,
  8501	  3096	                &mut ws.as_mut().r595_fsp_pkt,
  8502	  3097	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  8503	  3098	            )
  8504	  3099	            .is_err()
  8505	  3100	            {
  8506	  3101	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  8507	  3102	            }
  8508	  3103	        } else {
  8509	  3104	            // The register lock was not available: clock boost was left enabled.
  8510	  3105	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  8511	  3106	        }
  8512	  3107	    }
  8513	  3108	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  8514	  3109	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  8515	  3110	    let _ = touched;
  8516	  3111	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  8517	  3112	        cot_sent,
  8518	  3113	        halted,
  8519	  3114	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  8520	  3115	        cot_sent && !halted && stop_gsp_engine(lease, family),
  8521	  3116	    );
  8522	  3117	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  8523	  3118	        // Before anything the device might address is freed or retargeted, the function
  8524	  3119	        // stops mastering, verified by config readback (Codex rounds 17 and 31). A boot
  8525	  3120	        // that is torn down here (levels 1..8 keep no session) needs no mastering after,
  8526	  3121	        // and the next boot re-enables it. A failed clear parks everything.
  8527	  3122	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  8528	  3123	            // Mastering could not be confirmed off: never free what the device might still
  8529	  3124	            // address. Keep everything owned and require a reset (Codex round 18).
  8530	  3125	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  8531	  3126	            park_r595(gpu_id, ws, dma, true);
  8532	  3127	            return Err(res.err().unwrap_or(-5));
  8533	  3128	        }
  8534	  3129	        // Drain evidence (Codex round 32): the BME readback's completion already pushed every
  8535	  3130	        // earlier posted write ahead of it; non-posted requests still in flight show as
  8536	  3131	        // Transactions Pending. Not idle within 100 ms: keep everything owned.
  8537	  3132	        if unsafe { nv_rs_pci_wait_no_pending(pci, 100_000) } != 0 {
  8538	  3133	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0007) };
  8539	  3134	            park_r595(gpu_id, ws, dma, true);
  8540	  3135	            return Err(res.err().unwrap_or(-5));
  8541	
  8542	exec
  8543	/bin/bash -lc 'ls -l --time-style=full-iso target/vm-gb202/qemu.rc reports/blackwell-gb202-r595-attempt*-serial.log' in /mnt/6tb/nvdriver
  8544	 succeeded in 0ms:
  8545	-rw-rw-r-- 1 darask darask 32399 2026-12-04 11:29:54.337493631 +0900 reports/blackwell-gb202-r595-attempt-1-serial.log
  8546	-rw-rw-r-- 1 darask darask 42381 2026-12-04 13:18:22.403346031 +0900 reports/blackwell-gb202-r595-attempt-2-serial.log
  8547	-rw-rw-r-- 1 darask darask 42340 2026-12-04 13:26:46.403497926 +0900 reports/blackwell-gb202-r595-attempt-3-serial.log
  8548	-rw-rw-r-- 1 darask darask 34884 2026-12-04 14:01:12.326446657 +0900 reports/blackwell-gb202-r595-attempt-4-serial.log
  8549	-rw-rw-r-- 1 darask darask 34884 2026-12-04 14:00:25.068210566 +0900 reports/blackwell-gb202-r595-attempt-serial.log
  8550	-rw-rw-r-- 1 darask darask 32399 2026-12-04 12:14:44.966173471 +0900 reports/blackwell-gb202-r595-attempt1-serial.log
  8551	-rw-rw-r-- 1 darask darask     2 2026-12-04 14:00:25.812975268 +0900 target/vm-gb202/qemu.rc
  8552	
  8553	exec
  8554	/bin/bash -lc "ls -1 reports | grep -E 'qemu|attempt.*(\\.rc|status|exit)'" in /mnt/6tb/nvdriver
  8555	 succeeded in 0ms:
  8556	adapter-power-qemu-iommu.log
  8557	adapter-power-qemu.log
  8558	adapter-timeout-qemu-iommu.log
  8559	adapter-timeout-qemu.log
  8560	cold-msi-qemu-iommu.log
  8561	cold-msi-qemu.log
  8562	cold-pci-irq-qemu-iommu.log
  8563	cold-pci-irq-qemu.log
  8564	device-software-boot-qemu-iommu.log
  8565	device-software-boot-qemu.log
  8566	device-software-qemu-iommu.log
  8567	device-software-qemu.log
  8568	direct-bringup-qemu-iommu.log
  8569	direct-bringup-qemu.log
  8570	gpu-stage-qemu-iommu.log
  8571	gpu-stage-qemu.log
  8572	gv100-cold-pmc-qemu-iommu.log
  8573	gv100-cold-pmc-qemu.log
  8574	gv100-first-open-irq-qemu-iommu.log
  8575	gv100-first-open-irq-qemu.log
  8576	gv100-first-open-qemu-iommu.log
  8577	gv100-first-open-qemu.log
  8578	gv100-physical-topology-qemu-iommu.log
  8579	gv100-physical-topology-qemu.log
  8580	hardware-inventory-qemu-iommu.log
  8581	hardware-inventory-qemu.log
  8582	qemu-install.log
  8583	runtime-hypervisor-qemu-iommu.log
  8584	runtime-hypervisor-qemu.log
  8585	runtime-threads-qemu-iommu.log
  8586	runtime-threads-qemu.log
  8587	timeout-config-qemu-iommu.log
  8588	timeout-config-qemu.log
  8589	timeout-registry-qemu-iommu.log
  8590	timeout-registry-qemu.log
  8591	timer-os-event-qemu-command.log
  8592	timer-os-event-qemu-iommu-command.log
  8593	
  8594	exec
  8595	/bin/bash -lc "grep -n 'GB202_R595' target/vm-gb202/root/init" in /mnt/6tb/nvdriver
  8596	 succeeded in 0ms:
  8597	6:echo GB202_R595_ATTEMPT_START level=1
  8598	13:    echo GB202_R595_NO_GPU
  8599	19:        timeout 120 sh -c "exec 3<$node; exec 3<&-"; rc=$?; echo GB202_R595_OPEN_RC=$rc
  8600	21:        echo GB202_R595_CONFIG_BEGIN
  8601	23:        else echo GB202_R595_CONFIG_READ_FAIL; fi
  8602	24:        echo GB202_R595_CONFIG_END
  8603	32:        echo GB202_R595_NO_NODE
  8604	36:    echo GB202_R595_INSMOD_FAIL
  8605	38:echo GB202_R595_ATTEMPT_$verdict
  8606	
  8607	exec
  8608	/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | tail -38' in /mnt/6tb/nvdriver
  8609	 succeeded in 0ms:
  8610	   458	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  8611	   459	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  8612	   460	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  8613	   461	RC=0
  8614	   462	GB202_R595_CONFIG_BEGIN
  8615	   463	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
  8616	   464	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
  8617	   465	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
  8618	   466	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
  8619	   467	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
  8620	   468	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  8621	   469	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
  8622	   470	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
  8623	   471	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
  8624	   472	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
  8625	   473	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  8626	   474	*
  8627	   475	00000100
  8628	   476	GB202_R595_CONFIG_END
  8629	   477	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  8630	   478	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  8631	   479	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  8632	   480	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  8633	   481	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  8634	   482	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  8635	   483	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  8636	   484	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  8637	   485	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  8638	   486	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  8639	   487	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  8640	   488	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  8641	   489	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  8642	   490	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  8643	   491	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  8644	   492	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  8645	   493	GB202_R595_ATTEMPT_PASS
  8646	   494	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
  8647	   495	[    4.950887] reboot: Power down
  8648	
  8649	exec
  8650	/bin/bash -lc "grep -n -m 10 -Ei 'accidental|threat model|forger' reports/codex-review-r595-round39.md | cut -c1-650" in /mnt/6tb/nvdriver
  8651	exec
  8652	/bin/bash -lc 'ls -l target/vm-gb202' in /mnt/6tb/nvdriver
  8653	 succeeded in 0ms:
  8654	14:Adversarial review, round 39. Round 38 (reports/codex-review-r595-round38.md) was OPEN with eight findings, now fixed in tools/blackwell/vfio_gb202_plan.py score(): fail-closed on Kernel panic, unresolved/interleaved bring-up notes, CONFIG_READ_FAIL; GPU BDF taken only from pre-START enumeration with conflicting IDs rejected; /init start timestamp as lower bound; legacy records compared as parsed (ts, BDF, id, value); a boundary requires exactly one module digest; the replay must carry, for the GPU, unload status 47530005 = 0 and 47530006 bit0 set after stage 2, 47530007 = 0 after stage 3, and no 47530022 anywhere in the window. tools/blac
  8655	16:I’ll trace `score()` against the guest and driver emitters, then check any candidate findings against the accidental-log threat model.
  8656	
  8657	 succeeded in 0ms:
  8658	total 65128
  8659	-rw-rw-r-- 1 darask darask    10104 Dec  4 13:49 audit-report.json
  8660	-rw-rw-r-- 1 darask darask      632 Dec  4 13:49 audit.json
  8661	-rw-rw-r-- 1 darask darask      632 Dec  4 13:49 audit.txt
  8662	-rw-rw-r-- 1 darask darask       65 Dec  4 13:49 firmware.sha256
  8663	-rw-rw-r-- 1 darask darask        2 Dec  4 13:49 gate
  8664	-rw-rw-r-- 1 darask darask 66639245 Dec  4 13:49 initramfs.cpio.gz
  8665	-rw-rw-r-- 1 darask darask        2 Dec  4 13:49 level
  8666	-rw-rw-r-- 1 darask darask       65 Dec  4 13:49 module.sha256
  8667	-rw-rw-r-- 1 darask darask        2 Dec  4 14:00 qemu.rc
  8668	drwxrwxr-x 8 darask darask     4096 Dec  4 13:49 root
  8669	
  8670	exec
  8671	/bin/bash -lc "sed -n '14p' reports/codex-review-r595-round39.md" in /mnt/6tb/nvdriver
  8672	 succeeded in 0ms:
  8673	Adversarial review, round 39. Round 38 (reports/codex-review-r595-round38.md) was OPEN with eight findings, now fixed in tools/blackwell/vfio_gb202_plan.py score(): fail-closed on Kernel panic, unresolved/interleaved bring-up notes, CONFIG_READ_FAIL; GPU BDF taken only from pre-START enumeration with conflicting IDs rejected; /init start timestamp as lower bound; legacy records compared as parsed (ts, BDF, id, value); a boundary requires exactly one module digest; the replay must carry, for the GPU, unload status 47530005 = 0 and 47530006 bit0 set after stage 2, 47530007 = 0 after stage 3, and no 47530022 anywhere in the window. tools/blackwell/test_vfio_score.py has 34 fixtures, all passing, including your round-38 counterexamples. Threat model for this scorer: logs come from our own guest /init and kernel over a shared serial console; the failure modes to guard against are accidental (interleaving, truncation, stale records from a reused path, a guest-side failure, a driver-reported failure), not a forger who edits the file. Judge the scorer against that model. Report only findings an accidental log could trigger; list fabricated-log-only gaps separately as Info. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
  8674	
  8675	exec
  8676	/bin/bash -lc 'ls /usr/src' in /mnt/6tb/nvdriver
  8677	 succeeded in 0ms:
  8678	linux-headers-7.0.0-43
  8679	linux-headers-7.0.0-43-generic
  8680	linux-headers-7.0.0-44
  8681	linux-headers-7.0.0-44-generic
  8682	nvidia-595.99.02
  8683	python3.14
  8684	
  8685	exec
  8686	/bin/bash -lc 'sha256sum reports/blackwell-gb202-r595-attempt{,-4}-serial.log' in /mnt/6tb/nvdriver
  8687	 succeeded in 0ms:
  8688	95e5ed4af8848cb39d0792dd0fe3e7bf66a0dcc2910ddf86cd0ab2d11f334dfa  reports/blackwell-gb202-r595-attempt-serial.log
  8689	95e5ed4af8848cb39d0792dd0fe3e7bf66a0dcc2910ddf86cd0ab2d11f334dfa  reports/blackwell-gb202-r595-attempt-4-serial.log
  8690	
  8691	exec
  8692	/bin/bash -lc 'python3 -B tools/blackwell/vfio_gb202_plan.py --score reports/blackwell-gb202-r595-attempt-4-serial.log target/vm-gb202/qemu.rc | head -9' in /mnt/6tb/nvdriver
  8693	 succeeded in 0ms:
  8694	{
  8695	  "verdict": "FAIL",
  8696	  "qemu_rc": "0",
  8697	  "module_digest_checked": false,
  8698	  "problems": [
  8699	    "QEMU exit status is older than the serial log"
  8700	  ],
  8701	  "notes": [
  8702	    "47530002 00000009",
  8703	
  8704	exec
  8705	/bin/bash -lc 'python3 -B tools/blackwell/vfio_gb202_plan.py --score reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc | head -9' in /mnt/6tb/nvdriver
  8706	 succeeded in 0ms:
  8707	{
  8708	  "verdict": "PASS",
  8709	  "qemu_rc": "0",
  8710	  "module_digest_checked": false,
  8711	  "problems": [],
  8712	  "notes": [
  8713	    "47530002 00000009",
  8714	    "47530001 00000001",
  8715	    "47530003 0457f7f0",
  8716	
  8717	exec
  8718	/bin/bash -lc "grep -nE 'console_verbose|CONSOLE_LOGLEVEL|console_loglevel' /usr/src/linux-headers-7.0.0-44/include/linux/printk.h" in /mnt/6tb/nvdriver
  8719	 succeeded in 0ms:
  8720	53:#define CONSOLE_LOGLEVEL_SILENT  0 /* Mum's the word */
  8721	54:#define CONSOLE_LOGLEVEL_MIN	 1 /* Minimum loglevel we let people use */
  8722	55:#define CONSOLE_LOGLEVEL_DEBUG	10 /* issue debug messages */
  8723	56:#define CONSOLE_LOGLEVEL_MOTORMOUTH 15	/* You can't shut this one up */
  8724	62:#define CONSOLE_LOGLEVEL_DEFAULT CONFIG_CONSOLE_LOGLEVEL_DEFAULT
  8725	63:#define CONSOLE_LOGLEVEL_QUIET	 CONFIG_CONSOLE_LOGLEVEL_QUIET
  8726	71:#define console_loglevel (console_printk[0])
  8727	73:#define minimum_console_loglevel (console_printk[2])
  8728	74:#define default_console_loglevel (console_printk[3])
  8729	76:extern void console_verbose(void);
  8730	503: * then changes console_loglevel may break. This is because console_loglevel
  8731	
  8732	exec
  8733	/bin/bash -lc 'head -c 640 reports/blackwell-gb202-r595-attempt-4-serial.log' in /mnt/6tb/nvdriver
  8734	 succeeded in 0ms:
  8735	[    0.000000] Linux version 7.0.0-44-generic (buildd@lcy02-amd64-068) (x86_64-linux-gnu-gcc (Ubuntu 15.2.0-16ubuntu1) 15.2.0, GNU ld (GNU Binutils for Ubuntu) 2.46) #44-Ubuntu SMP PREEMPT_DYNAMIC Fri Nov  6 02:38:04 UTC 2026 (Ubuntu 7.0.0-44.44-generic 7.0.14)
  8736	[    0.000000] Command line: console=ttyS0 panic=-1
  8737	[    0.000000] KERNEL supported cpus:
  8738	[    0.000000]   Intel GenuineIntel
  8739	[    0.000000]   AMD AuthenticAMD
  8740	[    0.000000]   Hygon HygonGenuine
  8741	[    0.000000]   Centaur CentaurHauls
  8742	[    0.000000]   zhaoxin   Shanghai  
  8743	[    0.000000] BIOS-provided physical RAM map:
  8744	[    0.000000] BIOS-e820: [mem 0x0000000000000000-
  8745	exec
  8746	/bin/bash -lc 'nl -ba target/vm-gb202/root/init | tail -21' in /mnt/6tb/nvdriver
  8747	exec
  8748	/bin/bash -lc 'head -c 640 reports/blackwell-gb202-r595-attempt-1-serial.log' in /mnt/6tb/nvdriver
  8749	 succeeded in 0ms:
  8750	[    0.000000] Linux version 7.0.0-44-generic (buildd@lcy02-amd64-068) (x86_64-linux-gnu-gcc (Ubuntu 15.2.0-16ubuntu1) 15.2.0, GNU ld (GNU Binutils for Ubuntu) 2.46) #44-Ubuntu SMP PREEMPT_DYNAMIC Fri Nov  6 02:38:04 UTC 2026 (Ubuntu 7.0.0-44.44-generic 7.0.14)
  8751	[    0.000000] Command line: console=ttyS0 panic=-1
  8752	[    0.000000] KERNEL supported cpus:
  8753	[    0.000000]   Intel GenuineIntel
  8754	[    0.000000]   AMD AuthenticAMD
  8755	[    0.000000]   Hygon HygonGenuine
  8756	[    0.000000]   Centaur CentaurHauls
  8757	[    0.000000]   zhaoxin   Shanghai  
  8758	[    0.000000] BIOS-provided physical RAM map:
  8759	[    0.000000] BIOS-e820: [mem 0x0000000000000000-
  8760	 succeeded in 0ms:
  8761	    20	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  8762	    21	        echo GB202_R595_CONFIG_BEGIN
  8763	    22	        if cat /sys/bus/pci/devices/$bdf/config > /tmp/config; then hexdump -C /tmp/config
  8764	    23	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  8765	    24	        echo GB202_R595_CONFIG_END
  8766	    25	        dmesg | grep "bringup note 4753" || true
  8767	    26	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  8768	    27	        # Literal match (-F): the BDF's dots are not wildcards.
  8769	    28	        if [ $rc -eq 0 ] && dmesg | grep -qF "$bdf: bringup note 47530001 00000003"; then
  8770	    29	            verdict=PASS
  8771	    30	        fi
  8772	    31	    else
  8773	    32	        echo GB202_R595_NO_NODE
  8774	    33	        dmesg | grep "bringup note 4753" || true
  8775	    34	    fi
  8776	    35	else
  8777	    36	    echo GB202_R595_INSMOD_FAIL
  8778	    37	fi
  8779	    38	echo GB202_R595_ATTEMPT_$verdict
  8780	    39	sync
  8781	    40	poweroff -f
  8782	
  8783	exec
  8784	/bin/bash -lc 'ls -l reports/*attempt* | tail -45' in /mnt/6tb/nvdriver
  8785	 succeeded in 0ms:
  8786	-rw-rw-r-- 1 darask darask 13807 Dec  4 10:24 reports/blackwell-gb202-r595-attempt-1-analysis.md
  8787	-rw-rw-r-- 1 darask darask 32399 Dec  4 11:29 reports/blackwell-gb202-r595-attempt-1-serial.log
  8788	-rw-rw-r-- 1 darask darask  6284 Dec  4 12:26 reports/blackwell-gb202-r595-attempt-2-analysis.md
  8789	-rw-rw-r-- 1 darask darask 42381 Dec  4 13:18 reports/blackwell-gb202-r595-attempt-2-serial.log
  8790	-rw-rw-r-- 1 darask darask  5860 Dec  4 13:35 reports/blackwell-gb202-r595-attempt-3-analysis.md
  8791	-rw-rw-r-- 1 darask darask 42340 Dec  4 13:26 reports/blackwell-gb202-r595-attempt-3-serial.log
  8792	-rw-rw-r-- 1 darask darask  7948 Dec  4 14:20 reports/blackwell-gb202-r595-attempt-4-analysis.md
  8793	-rw-rw-r-- 1 darask darask 34884 Dec  4 14:01 reports/blackwell-gb202-r595-attempt-4-serial.log
  8794	-rw-rw-r-- 1 darask darask 34884 Dec  4 14:00 reports/blackwell-gb202-r595-attempt-serial.log
  8795	-rw-rw-r-- 1 darask darask 32399 Dec  4 12:14 reports/blackwell-gb202-r595-attempt1-serial.log
  8796	
  8797	exec
  8798	/bin/bash -lc "python3 -B - <<'PY'
  8799	import sys, io, json, contextlib
  8800	from unittest.mock import patch
  8801	from pathlib import Path
  8802	from types import SimpleNamespace
  8803	sys.path.insert(0, 'tools/blackwell')
  8804	import test_vfio_score as t, vfio_gb202_plan as s
  8805	class File:
  8806	    def __init__(self,data,mtime): self.data,self.mtime=data,mtime
  8807	    def read_text(self,**kwargs): return self.data
  8808	    def stat(self): return SimpleNamespace(st_mtime=self.mtime)
  8809	    def is_file(self): return True
  8810	def score(log,rc=\"0\",delta=0):
  8811	    with contextlib.redirect_stdout(io.StringIO()) as out:
  8812	        s.score(File(log,10), File(rc,10+delta))
  8813	    return json.loads(out.getvalue())['verdict']
  8814	with patch.object(t,'verdict',score), contextlib.redirect_stdout(io.StringIO()) as out:
  8815	    res=t.main()
  8816	print('fixture count and result',len(out.getvalue().splitlines()),res)
  8817	base=t.PASS_LOG.read_text()
  8818	b=t.boundary_case(base,False)
  8819	d=b.index('\\n',b.index('GB202_R595_MODULE_SHA256='))+1
  8820	e=b.index('RC=0\\n',d)+5
  8821	b=b[:d]+'GB202_R595_OPEN_RC=0\\n'+b[e:]
  8822	begin='GB202_R595_FINAL_BEGIN\\n'
  8823	end='GB202_R595_FINAL_END\\n'
  8824	p='GB202_R595_ATTEMPT_PASS\\n'
  8825	b=b.replace(p,p+begin+end)
  8826	pre,mid=b.split('GB202_R595_REPLAY_BEGIN\\n')
  8827	mid,post=mid.split('GB202_R595_REPLAY_END\\n')
  8828	note=mid.splitlines(keepends=True)[-1]
  8829	neg=note.replace('4.936387','4.936300').replace('47530007 00000000','47530005 dead0002')
  8830	fail=b.replace(note+'GB202_R595_REPLAY_END',neg+note+'GB202_R595_REPLAY_END')
  8831	for name,log,delta in [
  8832	('boundary control',b,0),
  8833	('final missing',b.replace(begin+end,''),0),
  8834	('final read failed',b.replace(begin,begin+'dmesg: klogctl: Interrupted system call\\n'),0),
  8835	('partial config', '\\n'.join(l for l in b.split('\\n') if not l.startswith('00000060  ')),0),
  8836	('config row interrupted', b.replace('00000060  10 9c','00000060  [    4.939000] console message\\n10 9c'),0),
  8837	('next boot fragment',b+base[:20],0),
  8838	('stale status',b,-0.5),
  8839	('unrelated newer status',b,600),
  8840	('reversed replay delimiters',pre+'GB202_R595_REPLAY_END\\n'+mid+'GB202_R595_REPLAY_BEGIN\\n'+post,0),
  8841	('actual teardown failure value',fail,0),
  8842	('one entire teardown record dropped',fail.replace(neg,''),0),
  8843	]:
  8844	 print(name,score(log,delta=delta))
  8845	PY" in /mnt/6tb/nvdriver
  8846	 succeeded in 2ms:
  8847	fixture count and result 39 0
  8848	boundary control PASS
  8849	final missing PASS
  8850	final read failed PASS
  8851	partial config PASS
  8852	config row interrupted PASS
  8853	next boot fragment PASS
  8854	stale status PASS
  8855	unrelated newer status PASS
  8856	reversed replay delimiters PASS
  8857	actual teardown failure value FAIL
  8858	one entire teardown record dropped PASS
  8859	
  8860	codex
  8861	All 39 fixtures passed in memory. I also reproduced PASS with a missing config row, a failed final `dmesg` read, and the first 20 bytes of a second boot appended after power-down.
  8862	exec
  8863	/bin/bash -lc 'cat target/vm-gb202/qemu.rc' in /mnt/6tb/nvdriver
  8864	 succeeded in 0ms:
  8865	0
  8866	
  8867	exec
  8868	/bin/bash -lc 'head -c 42 reports/blackwell-gb202-r595-attempt-1-serial.log | od -An -tc' in /mnt/6tb/nvdriver
  8869	exec
  8870	/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | head -65' in /mnt/6tb/nvdriver
  8871	exec
  8872	/bin/bash -lc "grep -Rn --include='*.c' 'void nv_rs_bringup_note' kernel-open | head -10" in /mnt/6tb/nvdriver
  8873	 succeeded in 0ms:
  8874	   [                   0   .   0   0   0   0   0   0   ]       L
  8875	   i   n   u   x       v   e   r   s   i   o   n       7   .   0
  8876	   .   0   -   4   4   -   g   e   n   e
  8877	
  8878	 succeeded in 0ms:
  8879	kernel-open/nvidia/gpu_owner.c:392:void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)
  8880	
  8881	 succeeded in 0ms:
  8882	     1	# GB202 R595 attempt 4: analysis (2026-12-04) — PASS
  8883	     2	
  8884	     3	This is the first time **our Rust driver brought GSP-RM 595.99.02 up on a real GB202** (RTX PRO 6000
  8885	     4	Blackwell, 10de:2bb1) and unloaded it cleanly.
  8886	     5	
  8887	     6	**Run:**
  8888	     7	- Approved at 13:59 JST. The operator ran `run-attempt.sh`.
  8889	     8	- Module `f06c3e79…`, gate 1, `bringup=1`: the attempt-3 build plus the FB hub sysmem-flush fix.
  8890	     9	- Same VFIO q35 guest as before.
  8891	    10	
  8892	    11	**Logs:**
  8893	    12	- This run: `reports/blackwell-gb202-r595-attempt-4-serial.log`
  8894	    13	- Attempts 1–3: `reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log`
  8895	    14	
  8896	    15	**Verdict:** `vfio_gb202_plan.py --score` reports **PASS**: QEMU rc 0, `GB202_R595_OPEN_RC=0`, the
  8897	    16	stage-3 note, and `GB202_R595_ATTEMPT_PASS`.
  8898	    17	
  8899	    18	## Timeline (guest clock, decoded with `tools/blackwell/decode_r595_notes.py`)
  8900	    19	
  8901	    20	| t (s) | Note | Meaning |
  8902	    21	|---|---|---|
  8903	    22	| 0.450 | `47530002 9`, `47530001 1` | GB20x family; R595 boot entered |
  8904	    23	| 0.492 | `47530003 0457f7f0` | Firmware image byte count (72,875,504). It matches the archived 595.99.02 `gsp_ga10x.bin`, whose digest preflight checked |
  8905	    24	| 3.657 | `47530008/09 0/0` | FB hub sysmem-flush pair at admission is the reset value, as required |
  8906	    25	| 3.657 | `4753000a/0b 01148000/0` | Flush pair programmed. The single readback matches the flush page bus address `0x01148000` |
  8907	    26	| 3.660 | `47530001 2` | Staging done, WPR meta written; FSP COT, GSP-FMC and GSP-RM start follow |
  8908	    27	| 4.760 | `47530023 00002d03` | **INIT_DONE accepted** (result 0). `SET_GUEST_SYSTEM_INFO` answered, version 0x2d.03 |
  8909	    28	| 4.763 | `47530020 00017e5f` | `GET_GSP_STATIC_INFO`: FB = 0x17e5f MiB = **97,887 MiB (96 GB)** |
  8910	    29	| 4.763 | `47530021 c2000006` | GSP-RM internal client handle `0xc2000006` |
  8911	    30	| 4.936 | `47530005 0` | Combined unload status: the `UNLOADING_GUEST_DRIVER` RPC succeeded **and** HALTED was observed |
  8912	    31	| 4.936 | `47530006 3` | GSP suspended (bit 1) and **RISC-V halted (bit 0)** |
  8913	    32	| 4.936 | `47530004 3` | Three other GSP events during the INIT_DONE wait (counted, not errors) |
  8914	    33	| 4.936 | `47530001 3` | Stage 3: INIT_DONE, unload and HALTED |
  8915	    34	| 4.936 | `47530007 0` | Boot exit: success, after retirement |
  8916	    35	
  8917	    36	Other evidence:
  8918	    37	- No `NVDUMP` failure dump was printed, which is correct for a pass.
  8919	    38	- There was no park (`dead000x`).
  8920	    39	- The buffers were released, after the flush pair was verifiably restored to 0/0.
  8921	    40	
  8922	    41	## Root cause of attempts 2–3: the leading explanation, strongly supported
  8923	    42	
  8924	    43	Attempts 2 and 3 reached GSP-RM, which answered INIT_DONE with `0x40` (`NV_ERR_INVALID_STATE`).
  8925	    44	Attempt 1 most likely failed the same way: the strict header check it still had threw the reply
  8926	    45	away.
  8927	    46	
  8928	    47	- **Stock.** Kernel RM, as a GSP client, programs `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`
  8929	    48	  (0x8a1d58/5c) in `kmemsysConstructEngine`, before GSP boots
  8930	    49	  (`kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`).
  8931	    50	- **GSP-RM.** It only asserts the pair, in `kmemsysStatePreLoad` →
  8932	    51	  `kmemsysAssertSysmemFlushBufferValid_GB10B`. A zero/zero pair returns `NV_ERR_INVALID_STATE`.
  8933	    52	- **Ours.** We never programmed it. Attempt 4 adds this, plus one extra page allocation that
  8934	    53	  slightly changes the DMA layout, and the failure disappeared.
  8935	    54	
  8936	    55	Codex round 31 confirmed the PASS but qualified the attribution. Attempts 2 and 3 never recorded
  8937	    56	the flush pair or the failing firmware call site, so this is correlation backed by stock source,
  8938	    57	not a firmware-side trace. A controlled run would prove causation: the same build with only the
  8939	    58	flush programming disabled, with allocation and layout held fixed. Nothing else changed between
  8940	    59	the failing and passing builds.
  8941	    60	
  8942	    61	The earlier `GspSystemInfo` fixes from the oracle run were real divergences from stock and stay
  8943	    62	in. They were not this failure.
  8944	    63	
  8945	    64	## Scorer fix
  8946	    65	
  8947	
  8948	exec
  8949	/bin/bash -lc "nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '383,412p'" in /mnt/6tb/nvdriver
  8950	 succeeded in 0ms:
  8951	   383	        WRITE_ONCE(owner->runtime_stop_req, true);
  8952	   384	        wake_up(&owner->runtime_wq);
  8953	   385	        complete(&owner->runtime_stop);
  8954	   386	        wait_for_completion(&owner->runtime_stopped);
  8955	   387	        owner->runtime_started = false;
  8956	   388	        owner->runtime_parked = false;
  8957	   389	    }
  8958	   390	    mutex_unlock(&owner->runtime_lock);
  8959	   391	}
  8960	   392	void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)
  8961	   393	{
  8962	   394	    dev_info(nv_rs_pci_device(pci), "bringup note %08x %08x\n", code, value);
  8963	   395	}
  8964	   396	/* One 32-byte line of a bring-up memory dump: "NVDUMP <tag> <offset> <64 hex>". */
  8965	   397	void nv_rs_bringup_dump(struct nv_rs_pci *pci, const char *tag, u32 tag_len, u32 offset,
  8966	   398	                        const u8 *line)
  8967	   399	{
  8968	   400	    dev_info(nv_rs_pci_device(pci), "NVDUMP %.*s %05x %32phN\n", (int)tag_len, tag, offset,
  8969	   401	             line);
  8970	   402	}
  8971	   403	void nv_rs_hardware_inventory_log(struct nv_rs_pci *pci, u32 offset, u32 value)
  8972	   404	{
  8973	   405	    dev_info(nv_rs_pci_device(pci), "inventory %06x %08x\n", offset, value);
  8974	   406	}
  8975	   407	void nv_rs_hardware_inventory_firmware(struct nv_rs_pci *pci, int error, u32 records, u32 bytes)
  8976	   408	{
  8977	   409	    if (error)
  8978	   410	        dev_info(nv_rs_pci_device(pci), "inventory firmware container unavailable: %d\n", error);
  8979	   411	    else
  8980	   412	        dev_info(nv_rs_pci_device(pci), "inventory firmware container: %u records, %u bytes\n",
  8981	
  8982	codex
  8983	| Severity | Finding | Evidence (file:line) | Fix |
  8984	|---|---|---|---|
  8985	| High | A failed final `dmesg` read still scored PASS. So did a digest-bearing log missing the entire FINAL block. The guest masks the read error, and the scorer accepts both transcripts. | [Guest sweep:88](tools/blackwell/build_gb202_initramfs.sh:88) · [Scorer:423](tools/blackwell/vfio_gb202_plan.py:423) | Check `dmesg`’s status before filtering. Require exactly one complete, empty FINAL block between PASS and power-down for current archives. |
  8986	| High | Fault monitoring ends before `sync` and device shutdown. With console loglevel 1, a warning-level `Call Trace` during shutdown can go unrecorded while `reboot: Power down` still appears. | [Console suppression:43](tools/blackwell/build_gb202_initramfs.sh:43) · [Shutdown sequence:87](tools/blackwell/build_gb202_initramfs.sh:87) | Restore console logging before the final sweep and keep it enabled through power-down. |
  8987	| High | Losing one whole replay record can hide a driver-reported failure. `47530005 dead0002` records failed clock-boost cleanup after stage 3 and can coexist with exit 0. The boundary case failed with that record present and passed with only that line dropped. | [Driver failure:3101](src/nvidia/kernel/gsp_bringup.rs:3101) · [Guest verdict:73](tools/blackwell/build_gb202_initramfs.sh:73) · [Replay check:424](tools/blackwell/vfio_gb202_plan.py:424) | Have `/init` reject teardown-failure notes from its local `dmesg` snapshot before printing PASS. |
  8988	| Medium | Both a missing `0x60` config row and a printk splitting that row scored PASS. The row contains PCIe Device Control data. The scorer checks only the first-row prefix and the presence of `00000100`. | [Captured row:469](reports/blackwell-gb202-r595-attempt-4-serial.log:469) · [Config check:417](tools/blackwell/vfio_gb202_plan.py:417) | Emit `hexdump -Cv` and require sixteen consecutive, complete 16-byte rows followed by the end offset. |
  8989	| Medium | A passing capture followed by the first 20 bytes of a real second boot still scored PASS. The partial banner falls short of `] Linux version `, and the scorer accepts the earlier power-down. | [Boot banner:1](reports/blackwell-gb202-r595-attempt-1-serial.log:1) · [Boot and shutdown checks:402](tools/blackwell/vfio_gb202_plan.py:402) | Require power-down to be the final nonblank guest serial record. |
  8990	| Medium | The exit status is unbound to the capture. A `0` half a second older than the log passed, as did an unrelated newer `0`. Conversely, the byte-identical archived attempt-4 copy failed with the same status that passed for the original path. | [Reused status path:4](run-attempt.sh:4) · [One-second allowance:410](tools/blackwell/vfio_gb202_plan.py:410) | Publish the status and serial-log digest together in a per-run manifest after QEMU exits. Verify the digest when scoring archived copies. |
  8991	| Info | Reversing the replay delimiters also scored PASS. This requires reordering `/init` output in the tested case. | [Guest emission order:68](tools/blackwell/build_gb202_initramfs.sh:68) · [Delimiter pairing:423](tools/blackwell/vfio_gb202_plan.py:423) | Require one ordered delimiter pair and evaluate replay evidence strictly inside it. |
  8992	
  8993	OPEN
  8994	tokens used
  8995	46,571
  8996	| Severity | Finding | Evidence (file:line) | Fix |
  8997	|---|---|---|---|
  8998	| High | A failed final `dmesg` read still scored PASS. So did a digest-bearing log missing the entire FINAL block. The guest masks the read error, and the scorer accepts both transcripts. | [Guest sweep:88](tools/blackwell/build_gb202_initramfs.sh:88) · [Scorer:423](tools/blackwell/vfio_gb202_plan.py:423) | Check `dmesg`’s status before filtering. Require exactly one complete, empty FINAL block between PASS and power-down for current archives. |
  8999	| High | Fault monitoring ends before `sync` and device shutdown. With console loglevel 1, a warning-level `Call Trace` during shutdown can go unrecorded while `reboot: Power down` still appears. | [Console suppression:43](tools/blackwell/build_gb202_initramfs.sh:43) · [Shutdown sequence:87](tools/blackwell/build_gb202_initramfs.sh:87) | Restore console logging before the final sweep and keep it enabled through power-down. |
  9000	| High | Losing one whole replay record can hide a driver-reported failure. `47530005 dead0002` records failed clock-boost cleanup after stage 3 and can coexist with exit 0. The boundary case failed with that record present and passed with only that line dropped. | [Driver failure:3101](src/nvidia/kernel/gsp_bringup.rs:3101) · [Guest verdict:73](tools/blackwell/build_gb202_initramfs.sh:73) · [Replay check:424](tools/blackwell/vfio_gb202_plan.py:424) | Have `/init` reject teardown-failure notes from its local `dmesg` snapshot before printing PASS. |
  9001	| Medium | Both a missing `0x60` config row and a printk splitting that row scored PASS. The row contains PCIe Device Control data. The scorer checks only the first-row prefix and the presence of `00000100`. | [Captured row:469](reports/blackwell-gb202-r595-attempt-4-serial.log:469) · [Config check:417](tools/blackwell/vfio_gb202_plan.py:417) | Emit `hexdump -Cv` and require sixteen consecutive, complete 16-byte rows followed by the end offset. |
  9002	| Medium | A passing capture followed by the first 20 bytes of a real second boot still scored PASS. The partial banner falls short of `] Linux version `, and the scorer accepts the earlier power-down. | [Boot banner:1](reports/blackwell-gb202-r595-attempt-1-serial.log:1) · [Boot and shutdown checks:402](tools/blackwell/vfio_gb202_plan.py:402) | Require power-down to be the final nonblank guest serial record. |
  9003	| Medium | The exit status is unbound to the capture. A `0` half a second older than the log passed, as did an unrelated newer `0`. Conversely, the byte-identical archived attempt-4 copy failed with the same status that passed for the original path. | [Reused status path:4](run-attempt.sh:4) · [One-second allowance:410](tools/blackwell/vfio_gb202_plan.py:410) | Publish the status and serial-log digest together in a per-run manifest after QEMU exits. Verify the digest when scoring archived copies. |
  9004	| Info | Reversing the replay delimiters also scored PASS. This requires reordering `/init` output in the tested case. | [Guest emission order:68](tools/blackwell/build_gb202_initramfs.sh:68) · [Delimiter pairing:423](tools/blackwell/vfio_gb202_plan.py:423) | Require one ordered delimiter pair and evaluate replay evidence strictly inside it. |
  9005	
  9006	OPEN

exec
/bin/bash -lc "grep -nE 'def |manifest|runner|qemu-system' tools/blackwell/vfio_gb202_plan.py" in /mnt/6tb/nvdriver
 succeeded in 0ms:
33:def sha256(p: Path) -> str | None:
44:def rd(p: Path) -> str | None:
51:def preflight(gpu: str) -> dict:
123:        def member_bytes(name: str) -> bytes | None:
129:        def member(name: str) -> str | None:
168:def plan(gpu: str, pf: dict, level: int) -> list[str]:
186:        "#    manifest are kept. Preferred: sudo sh tools/blackwell/run_gb202_attempt.sh",
187:        "#    (adds -no-reboot and writes target/vm-gb202/qemu.rc.manifest). Equivalent:",
188:        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
214:def score(log: Path, rc_file: Path) -> int:
254:    def where(prefix: str) -> list[int]:
322:            def ts(m):
325:            def bdf_ok(b):
329:            def stages(lo, hi):
338:            def ordered(got, after_ts=None):
354:            def key(r):
358:            def success_after(lo, hi, n2, n3):
412:    # The exit status belongs to this log: a manifest written by the runner after QEMU exits
414:    man = rc_file.with_name(rc_file.name + ".manifest")
420:            problems.append("manifest does not match this log and exit status")
424:                problems.append("QEMU exit status is older than the serial log (no manifest)")
467:def main() -> int:

exec
/bin/bash -lc 'tail -13 reports/codex-review-r595-round40.md' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh | head -103' in /mnt/6tb/nvdriver
 succeeded in 0ms:
tokens used
46,571
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | A failed final `dmesg` read still scored PASS. So did a digest-bearing log missing the entire FINAL block. The guest masks the read error, and the scorer accepts both transcripts. | [Guest sweep:88](tools/blackwell/build_gb202_initramfs.sh:88) · [Scorer:423](tools/blackwell/vfio_gb202_plan.py:423) | Check `dmesg`’s status before filtering. Require exactly one complete, empty FINAL block between PASS and power-down for current archives. |
| High | Fault monitoring ends before `sync` and device shutdown. With console loglevel 1, a warning-level `Call Trace` during shutdown can go unrecorded while `reboot: Power down` still appears. | [Console suppression:43](tools/blackwell/build_gb202_initramfs.sh:43) · [Shutdown sequence:87](tools/blackwell/build_gb202_initramfs.sh:87) | Restore console logging before the final sweep and keep it enabled through power-down. |
| High | Losing one whole replay record can hide a driver-reported failure. `47530005 dead0002` records failed clock-boost cleanup after stage 3 and can coexist with exit 0. The boundary case failed with that record present and passed with only that line dropped. | [Driver failure:3101](src/nvidia/kernel/gsp_bringup.rs:3101) · [Guest verdict:73](tools/blackwell/build_gb202_initramfs.sh:73) · [Replay check:424](tools/blackwell/vfio_gb202_plan.py:424) | Have `/init` reject teardown-failure notes from its local `dmesg` snapshot before printing PASS. |
| Medium | Both a missing `0x60` config row and a printk splitting that row scored PASS. The row contains PCIe Device Control data. The scorer checks only the first-row prefix and the presence of `00000100`. | [Captured row:469](reports/blackwell-gb202-r595-attempt-4-serial.log:469) · [Config check:417](tools/blackwell/vfio_gb202_plan.py:417) | Emit `hexdump -Cv` and require sixteen consecutive, complete 16-byte rows followed by the end offset. |
| Medium | A passing capture followed by the first 20 bytes of a real second boot still scored PASS. The partial banner falls short of `] Linux version `, and the scorer accepts the earlier power-down. | [Boot banner:1](reports/blackwell-gb202-r595-attempt-1-serial.log:1) · [Boot and shutdown checks:402](tools/blackwell/vfio_gb202_plan.py:402) | Require power-down to be the final nonblank guest serial record. |
| Medium | The exit status is unbound to the capture. A `0` half a second older than the log passed, as did an unrelated newer `0`. Conversely, the byte-identical archived attempt-4 copy failed with the same status that passed for the original path. | [Reused status path:4](run-attempt.sh:4) · [One-second allowance:410](tools/blackwell/vfio_gb202_plan.py:410) | Publish the status and serial-log digest together in a per-run manifest after QEMU exits. Verify the digest when scoring archived copies. |
| Info | Reversing the replay delimiters also scored PASS. This requires reordering `/init` output in the tested case. | [Guest emission order:68](tools/blackwell/build_gb202_initramfs.sh:68) · [Delimiter pairing:423](tools/blackwell/vfio_gb202_plan.py:423) | Require one ordered delimiter pair and evaluate replay evidence strictly inside it. |

OPEN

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
    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config && hexdump -Cv /tmp/config; then :
    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
    67	        echo GB202_R595_CONFIG_END
    68	        echo GB202_R595_REPLAY_BEGIN
    69	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753|Oops|BUG:|Kernel panic|Call Trace" || true
    70	        echo GB202_R595_REPLAY_END
    71	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    72	        # Literal match (-F): the BDF's dots are not wildcards.
    73	        # ... and no driver-reported teardown failure or post-init error in this snapshot.
    74	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003" &&
    75	           ! dmesg | grep -qE "bringup note (47530005 dead|47530022 )"; then
    76	            verdict=PASS
    77	        fi
    78	    else
    79	        echo GB202_R595_NO_NODE
    80	        echo GB202_R595_REPLAY_BEGIN
    81	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753|Oops|BUG:|Kernel panic|Call Trace" || true
    82	        echo GB202_R595_REPLAY_END
    83	    fi
    84	else
    85	    echo GB202_R595_INSMOD_FAIL
    86	fi
    87	echo GB202_R595_ATTEMPT_\$verdict
    88	# Anything the kernel reported after the verdict (the console only showed emergencies);
    89	# from here on the console shows everything again, through power-down.
    90	echo GB202_R595_FINAL_BEGIN
    91	if dmesg > /tmp/final; then grep -E "Oops|BUG:|Kernel panic|Call Trace" /tmp/final || true
    92	else echo GB202_R595_FINAL_READ_FAIL; fi
    93	echo GB202_R595_FINAL_END
    94	dmesg -n 7
    95	sync
    96	poweroff -f
    97	INIT
    98	chmod +x "$FS/init"
    99	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
   100	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
   101	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
   102	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
   103	gzip -t "$OUT/initramfs.cpio.gz.tmp"

exec
/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '166,468p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
   185	        "# 2. One disposable guest, bounded from the host; serial, exit status and their",
   186	        "#    manifest are kept. Preferred: sudo sh tools/blackwell/run_gb202_attempt.sh",
   187	        "#    (adds -no-reboot and writes target/vm-gb202/qemu.rc.manifest). Equivalent:",
   188	        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
   189	        f"-global q35-pcihost.pci-hole64-size={hole}G "
   190	        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
   191	        + " -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz "
   192	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
   193	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
   194	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
   195	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
   196	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
   197	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
   198	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
   199	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
   200	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
   201	        "#    return it to the stock driver.",
   202	    ]
   203	
   204	
   205	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
   206	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
   207	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
   208	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
   209	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
   210	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL|REPLAY_BEGIN|REPLAY_END|"
   211	                       r"FINAL_BEGIN|FINAL_END|FINAL_READ_FAIL)", re.ASCII)
   212	
   213	
   214	def score(log: Path, rc_file: Path) -> int:
   215	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
   216	
   217	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
   218	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
   219	    record on the shared console; START, open result and PASS appear once each, in that
   220	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
   221	    records on one BDF between START and PASS."""
   222	    raw = log.read_text(errors="replace") if log.is_file() else ""
   223	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
   224	    problems = []
   225	    out: list[str] = []
   226	    i = 0
   227	    while i < len(lines):
   228	        l = lines[i]
   229	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
   230	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
   231	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
   232	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
   233	            out.append(m.group(2))
   234	            out.append(m.group(1) + lines[i + 1])
   235	            i += 2
   236	            continue
   237	        out.append(l)
   238	        i += 1
   239	    for n, l in enumerate(out):
   240	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
   241	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
   242	                and not MARKER_RE.fullmatch(l):
   243	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
   244	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
   245	    # Fail closed on guest-side failure signs anywhere in the log (Codex round 38).
   246	    for n, l in enumerate(out):
   247	        if any(k in l for k in ("Kernel panic", "Oops", "BUG:", "Call Trace")):
   248	            problems.append(f"line {n + 1}: guest kernel fault {l[:60]!r}")
   249	        if "bringup note 4753" in l and not NOTE_RE.fullmatch(l):
   250	            problems.append(f"line {n + 1}: unresolved bring-up note {l[:80]!r}")
   251	        if l == "GB202_R595_CONFIG_READ_FAIL":
   252	            problems.append("guest could not read config space after the open")
   253	
   254	    def where(prefix: str) -> list[int]:
   255	        return [n for n, l in marks if l.startswith(prefix)]
   256	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
   257	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
   258	    # Branches of /init that end the attempt without a pass.
   259	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
   260	        if where(term):
   261	            problems.append(f"guest reported {term}")
   262	    digests = where("GB202_R595_MODULE_SHA256=")
   263	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
   264	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
   265	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
   266	    elif not starts[0] < opens[0] < passes[0]:
   267	        problems.append("START, open result and PASS are not in that order")
   268	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
   269	        problems.append(f"open result {out[opens[0]]!r}")
   270	    digest_checked = False
   271	    if digests:
   272	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
   273	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
   274	            problems.append("module digest marker missing order or repeated")
   275	        elif out[digests[0]].split("=", 1)[1] != want_ko:
   276	            problems.append("guest loaded a module other than the archived one")
   277	        else:
   278	            digest_checked = True
   279	    # Stage evidence, by log position (Codex rounds 33-36). Windows: live = (START, OPEN_RC),
   280	    # replay = (last CONFIG_END, PASS); OPEN_RC < last CONFIG_END < PASS keeps them disjoint.
   281	    BND = re.compile(r"\[\s*([0-9]+\.[0-9]+)\] nvrs-attempt-boundary", re.ASCII)
   282	    bnds = [n for n, l in enumerate(out) if BND.fullmatch(l)]
   283	    if any("nvrs-attempt-boundary" in l and not BND.fullmatch(l) for l in out):
   284	        problems.append("malformed attempt boundary record")
   285	    # Archives that print the module digest also write the boundary: both or neither.
   286	    if digests and not bnds:
   287	        problems.append("newer archive (module digest present) without an attempt boundary")
   288	    if bnds and len(digests) != 1:
   289	        problems.append("attempt boundary present without exactly one module digest")
   290	    ces, cbs = where("GB202_R595_CONFIG_END"), where("GB202_R595_CONFIG_BEGIN")
   291	    # The GPU this guest enumerated as 10de:2bb1: stage evidence must name it.
   292	    pre = "\n".join(out[:starts[0]] if len(starts) == 1 else [])
   293	    enum = re.findall(r"^\[\s*[0-9.]+\] pci ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
   294	                      r"\[([0-9a-f]{4}:[0-9a-f]{4})\] ", pre, re.M | re.ASCII)
   295	    gpus = {b for b, i in enum if i == "10de:2bb1"}
   296	    if any(b in gpus and i != "10de:2bb1" for b, i in enum):
   297	        problems.append("conflicting device IDs for the GPU's BDF")
   298	    if len(gpus) != 1:
   299	        problems.append(f"guest enumerated {len(gpus)} 10de:2bb1 functions (expected 1)")
   300	    gpu = next(iter(gpus)) if len(gpus) == 1 else None
   301	    # The driver's own verdict: a teardown failure or a non-zero exit fails the attempt.
   302	    for m in map(NOTE_RE.fullmatch, out):
   303	        if m and m.group(2) == "47530005" and m.group(3).startswith("dead"):
   304	            problems.append(f"teardown verdict {m.group(3)}")
   305	        if m and m.group(2) == "47530007" and m.group(3) != "00000000":
   306	            problems.append(f"boot exit {m.group(3)}")
   307	    # Lower bound for this attempt's kernel records: when /init started.
   308	    init_ts = [float(m.group(1)) for m in
   309	               (re.fullmatch(r"\[\s*([0-9]+\.[0-9]+)\] Run /init as init process", l, re.ASCII)
   310	                for l in out) if m]
   311	    if len(init_ts) != 1:
   312	        problems.append(f"{len(init_ts)} '/init' start records (expected 1)")
   313	    t_init = init_ts[0] if len(init_ts) == 1 else float("inf")
   314	    if len(starts) == 1 and len(opens) == 1 and len(passes) == 1:
   315	        S0, O0, P0 = starts[0], opens[0], passes[0]
   316	        if not (S0 < O0 < P0) or len(ces) != 1 or len(cbs) != 1 or \
   317	                not O0 < cbs[0] < ces[0] < P0:
   318	            problems.append("no single START < OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS order")
   319	        else:
   320	            C0 = ces[0]
   321	
   322	            def ts(m):
   323	                return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
   324	
   325	            def bdf_ok(b):
   326	                dev, fn = b.split(":")[2].split(".")
   327	                return int(dev, 16) < 32
   328	
   329	            def stages(lo, hi):
   330	                """(position, match) of the stage-2/3 nvidia_rs records strictly inside."""
   331	                got = {}
   332	                for n in range(lo + 1, hi):
   333	                    m = NOTE_RE.fullmatch(out[n])
   334	                    if m and m.group(2) == "47530001" and m.group(3) in ("00000002", "00000003"):
   335	                        got.setdefault(m.group(3), []).append((n, m))
   336	                return got
   337	
   338	            def ordered(got, after_ts=None):
   339	                """Exactly one stage 2 and one stage 3, same valid BDF, 2 before 3 by position
   340	                and by timestamp (and after `after_ts`)."""
   341	                s2, s3 = got.get("00000002", []), got.get("00000003", [])
   342	                if len(s2) != 1 or len(s3) != 1:
   343	                    return None
   344	                (n2, m2), (n3, m3) = s2[0], s3[0]
   345	                if not (n2 < n3 and ts(m2) < ts(m3) and m2.group(1) == m3.group(1)
   346	                        and bdf_ok(m2.group(1)) and m2.group(1) == gpu):
   347	                    return None
   348	                if after_ts is not None and not ts(m2) > after_ts:
   349	                    return None
   350	                if not ts(m2) > t_init:
   351	                    return None
   352	                return (m2.group(0), m3.group(0))
   353	
   354	            def key(r):
   355	                m = NOTE_RE.fullmatch(r)
   356	                return (ts(m), m.group(1), m.group(2), m.group(3))
   357	
   358	            def success_after(lo, hi, n2, n3):
   359	                """In (lo, hi): the GPU's unload status 0 and HALTED set after stage 2 (the
   360	                driver emits them just before stage 3), exit 0 after stage 3, and no
   361	                post-init error note anywhere in the window."""
   362	                want = {"47530005": None, "47530006": None, "47530007": None}
   363	                for n in range(lo + 1, hi):
   364	                    m = NOTE_RE.fullmatch(out[n])
   365	                    if not m or m.group(1) != gpu:
   366	                        continue
   367	                    if m.group(2) == "47530022":
   368	                        return False
   369	                    after = n > n3 if m.group(2) == "47530007" else n > n2
   370	                    if after and m.group(2) in want:
   371	                        want[m.group(2)] = int(m.group(3), 16)
   372	                return (want["47530005"] == 0 and want["47530006"] is not None
   373	                        and want["47530006"] & 1 == 1 and want["47530007"] == 0)
   374	            replay = stages(C0, P0)
   375	            if bnds:
   376	                # Newer archives: exactly one boundary in the whole log, in the replay window,
   377	                # and both stage records after it there.
   378	                if len(bnds) != 1 or not C0 < bnds[0] < P0:
   379	                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
   380	                else:
   381	                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
   382	                    got = stages(bnds[0], P0)
   383	                    if ordered(got, t0) is None:
   384	                        problems.append("no stage 2 then stage 3 after the attempt boundary")
   385	                    elif not t0 > t_init:
   386	                        problems.append("attempt boundary older than /init")
   387	                    elif not success_after(bnds[0], P0, got["00000002"][0][0],
   388	                                           got["00000003"][0][0]):
   389	                        problems.append("replay lacks unload 0, HALTED and exit 0 after stage 3 "
   390	                                        "(or has a post-init error)")
   391	            else:
   392	                # Legacy (attempt 4): the identical ordered pair live and in the replay.
   393	                live = ordered(stages(S0, O0))
   394	                before = {key(l) for l in out[:S0] if NOTE_RE.fullmatch(l)}
   395	                rep_pair = ordered(replay)
   396	                if live is None or rep_pair is None or \
   397	                        [key(r) for r in rep_pair] != [key(r) for r in live] or \
   398	                        any(key(r) in before for r in live) or \
   399	                        not success_after(C0, P0, replay["00000002"][0][0],
   400	                                          replay["00000003"][0][0]):
   401	                    problems.append("legacy log: stage 2/3 not both live and replayed identically, "
   402	                                    "new to this attempt, and followed by unload 0, HALTED, exit 0")
   403	    # One boot, cleanly powered off after the verdict (a cut log or a second boot fails).
   404	    boots = sum(1 for l in out if re.search(r"\] Linux version ", l))
   405	    if boots != 1:
   406	        problems.append(f"{boots} guest boot banner(s) (expected 1)")
   407	    offs = [n for n, l in enumerate(out) if re.fullmatch(r"\[\s*[0-9.]+\] reboot: Power down", l)]
   408	    tail = [l for l in out if l.strip()]
   409	    if not (len(passes) == 1 and offs and offs[-1] > passes[0] and tail and
   410	            re.fullmatch(r"\[\s*[0-9.]+\] reboot: Power down", tail[-1])):
   411	        problems.append("'reboot: Power down' is not the last record after the verdict")
   412	    # The exit status belongs to this log: a manifest written by the runner after QEMU exits
   413	    # (sha256 of the log and the rc) when present, else the rc must not predate the log.
   414	    man = rc_file.with_name(rc_file.name + ".manifest")
   415	    if man.is_file():
   416	        import hashlib
   417	        want = dict(l.split("=", 1) for l in man.read_text().split() if "=" in l)
   418	        got_log = hashlib.sha256(log.read_bytes()).hexdigest() if log.is_file() else None
   419	        if want.get("log_sha256") != got_log or want.get("rc") != rd(rc_file):
   420	            problems.append("manifest does not match this log and exit status")
   421	    else:
   422	        try:
   423	            if rc_file.stat().st_mtime + 1 < log.stat().st_mtime:
   424	                problems.append("QEMU exit status is older than the serial log (no manifest)")
   425	        except OSError:
   426	            problems.append("QEMU exit status or log unreadable")
   427	    # Config dump: 16 complete rows of `hexdump -Cv` (0x00..0xf0, GPU ID first) then 0x100.
   428	    if len(cbs) == 1 and len(ces) == 1 and cbs[0] < ces[0]:
   429	        blk = out[cbs[0] + 1:ces[0]]
   430	        row = re.compile(r"([0-9a-f]{8})  (?:[0-9a-f]{2} ){8} (?:[0-9a-f]{2} ){8} \|.{16}\|")
   431	        rows = [row.fullmatch(l) for l in blk[:16]]
   432	        if not (len(blk) == 17 and all(rows) and
   433	                [int(m.group(1), 16) for m in rows] == list(range(0, 0x100, 16)) and
   434	                blk[0].startswith("00000000  de 10 b1 2b") and blk[16] == "00000100"):
   435	            # Legacy (attempt 4, `hexdump -C`): collapsed zero rows ("*") are allowed.
   436	            legacy_ok = (not digests and blk and blk[0].startswith("00000000  de 10 b1 2b")
   437	                         and blk[-1] == "00000100" and
   438	                         all(row.fullmatch(l) or l == "*" for l in blk[:-1]))
   439	            if not legacy_ok:
   440	                problems.append("config dump incomplete or damaged")
   441	    # Newer archives: one ordered replay pair with only complete records inside, and one
   442	    # empty, successful final sweep between the verdict and power-down.
   443	    rb, re_ = where("GB202_R595_REPLAY_BEGIN"), where("GB202_R595_REPLAY_END")
   444	    if digests and not (len(rb) == 1 and len(re_) == 1 and rb[0] < re_[0]):
   445	        problems.append("newer archive without one ordered, delimited replay")
   446	    for b, e in zip(rb, re_):
   447	        for n in range(b + 1, e):
   448	            if not (NOTE_RE.fullmatch(out[n]) or BND.fullmatch(out[n])):
   449	                problems.append(f"line {n + 1}: unrecognized record inside the replay")
   450	    fb, fe = where("GB202_R595_FINAL_BEGIN"), where("GB202_R595_FINAL_END")
   451	    if digests:
   452	        if not (len(fb) == 1 and len(fe) == 1 and passes and passes[0] < fb[0] < fe[0] and
   453	                fe[0] == fb[0] + 1 and offs and fe[0] < offs[-1]):
   454	            problems.append("newer archive without one empty final sweep before power-down")
   455	    if where("GB202_R595_FINAL_READ_FAIL"):
   456	        problems.append("guest could not read the kernel log for the final sweep")
   457	    rc = rd(rc_file)
   458	    if rc != "0":
   459	        problems.append(f"QEMU rc {rc}")
   460	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
   461	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
   462	                      "module_digest_checked": digest_checked, "problems": problems,
   463	                      "notes": notes_all}, indent=2))
   464	    return 1 if problems else 0
   465	
   466	
   467	def main() -> int:
   468	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":

exec
/bin/bash -lc 'ls -l target/vm-gb202' in /mnt/6tb/nvdriver
 succeeded in 0ms:
total 65128
-rw-rw-r-- 1 darask darask    10104 Dec  4 13:49 audit-report.json
-rw-rw-r-- 1 darask darask      632 Dec  4 13:49 audit.json
-rw-rw-r-- 1 darask darask      632 Dec  4 13:49 audit.txt
-rw-rw-r-- 1 darask darask       65 Dec  4 13:49 firmware.sha256
-rw-rw-r-- 1 darask darask        2 Dec  4 13:49 gate
-rw-rw-r-- 1 darask darask 66639245 Dec  4 13:49 initramfs.cpio.gz
-rw-rw-r-- 1 darask darask        2 Dec  4 13:49 level
-rw-rw-r-- 1 darask darask       65 Dec  4 13:49 module.sha256
-rw-rw-r-- 1 darask darask        2 Dec  4 14:00 qemu.rc
drwxrwxr-x 8 darask darask     4096 Dec  4 13:49 root

exec
/bin/bash -lc 'nl -ba tools/blackwell/vfio_gb202_plan.py | head -168' in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | sed -n '432,550p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba run-attempt.sh' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	#!/bin/bash
     2	cd /mnt/6tb/nvdriver
     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
     4	echo $? > target/vm-gb202/qemu.rc

 succeeded in 0ms:
   432	[    0.434892] Freeing unused decrypted memory: 2028K
   433	[    0.435403] Freeing unused kernel image (initmem) memory: 5316K
   434	[    0.435421] Write protecting the kernel read-only data: 43008k
   435	[    0.435609] Freeing unused kernel image (text/rodata gap) memory: 648K
   436	[    0.435860] Freeing unused kernel image (rodata/data gap) memory: 1712K
   437	[    0.441195] x86/mm: Checked W+X mappings: passed, no W+X pages found.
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
   478	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
   479	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
   480	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
   481	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
   482	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
   483	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
   484	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
   485	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
   486	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
   487	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
   488	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
   489	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
   490	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
   491	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
   492	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
   493	GB202_R595_ATTEMPT_PASS
   494	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
   495	[    4.950887] reboot: Power down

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

exec
/bin/bash -lc 'ls -l tools/blackwell' in /mnt/6tb/nvdriver
 succeeded in 0ms:
total 152
drwxrwxr-x 2 darask darask  4096 Dec  4 14:33 __pycache__
-rw-rw-r-- 1 darask darask   774 Dec  3 05:59 build.sh
-rw-rw-r-- 1 darask darask  6668 Dec  4 14:33 build_gb202_initramfs.sh
-rwxrwxr-x 1 darask darask  5540 Dec  4 13:42 build_gb202_oracle_initramfs.sh
-rw-rw-r-- 1 darask darask  3589 Dec  3 16:49 compare.py
-rw-rw-r-- 1 darask darask  8262 Dec  4 14:09 decode_r595_notes.py
-rw-rw-r-- 1 darask darask  1865 Dec  3 06:02 gpu_busy.c
-rw-rw-r-- 1 darask darask  5581 Dec  3 05:59 h2d_sweep.c
-rw-rw-r-- 1 darask darask  2691 Dec  2 11:50 hymt3_bench.py
-rw-rw-r-- 1 darask darask  2513 Dec  3 17:10 link_watch.sh
-rw-rw-r-- 1 darask darask 14139 Dec  2 10:56 llm_driver_bench.c
-rw-rw-r-- 1 darask darask   790 Dec  2 10:55 llm_kernels.cu
-rw-rw-r-- 1 darask darask 16285 Dec  4 13:12 oracle_diff.py
-rw-rw-r-- 1 darask darask  5185 Dec  3 17:11 rerun_after_iommu_pt.sh
-rw-rw-r-- 1 darask darask  1365 Dec  4 14:34 run_gb202_attempt.sh
-rw-rw-r-- 1 darask darask 14050 Dec  4 14:34 test_vfio_score.py
-rw-rw-r-- 1 darask darask 27621 Dec  4 14:34 vfio_gb202_plan.py

exec
/bin/bash -lc "python3 -B - <<'PY'
import contextlib, hashlib, io, json, runpy
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch
p = runpy.run_path('tools/blackwell/vfio_gb202_plan.py')
t = runpy.run_path('tools/blackwell/test_vfio_score.py')
base = t['PASS_LOG'].read_text()
def check(label, content, delta=0, manifest=False, verify_bytes=None, actual_rc='0'):
    log,rc,man=map(Path,('/virtual/log','/virtual/rc','/virtual/rc.manifest'))
    files={log:content,rc:actual_rc}
    if manifest:
        files[man]='log_sha256='+hashlib.sha256((verify_bytes if verify_bytes is not None else content).encode()).hexdigest()+'\\nrc='+actual_rc+'\\n'
    read=Path.read_text
    with patch.object(Path,'read_text',lambda path,*args,**kw: files[path] if path in files else read(path,*args,**kw)),patch.object(Path,'read_bytes',lambda path:(verify_bytes if verify_bytes is not None else files[path]).encode()),patch.object(Path,'is_file',lambda path:path in files),patch.object(Path,'stat',lambda path:SimpleNamespace(st_mtime=10000000+(delta if path==rc else 0))),contextlib.redirect_stdout(io.StringIO()) as s:
        p['score'](log,rc)
    result=json.loads(s.getvalue()); print(label,result['verdict'],result['problems'])
check('attempt 4 no row 0x60','\\n'.join(l for l in base.split('\\n') if not l.startswith('00000060  ')))
check('rc older by half second',base,delta=-.5)
new=t['boundary_case'](base,False)
check('dropped early config in new', '\\n'.join(l for l in new.split('\\n') if not l.startswith('00000060  ')))
check('delimiter scope',new.replace('GB202_R595_REPLAY_END\\n','').replace('GB202_R595_REPLAY_BEGIN\\n','GB202_R595_REPLAY_BEGIN\\nGB202_R595_REPLAY_END\\n'))
check('manifest TOCTOU',new,manifest=True,verify_bytes=new.replace('GB202_R595_ATTEMPT_PASS','GB202_R595_ATTEMPT_FAIL'))
PY" in /mnt/6tb/nvdriver
 succeeded in 0ms:
attempt 4 no row 0x60 PASS []
rc older by half second PASS []
dropped early config in new FAIL ['config dump incomplete or damaged']
delimiter scope PASS []
manifest TOCTOU PASS []

exec
/bin/bash -lc "nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '100,113p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'command -v busybox' in /mnt/6tb/nvdriver
 succeeded in 0ms:
/usr/bin/busybox

 succeeded in 0ms:
   100	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
   101	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
   102	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
   103	gzip -t "$OUT/initramfs.cpio.gz.tmp"
   104	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
   105	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
   106	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
   107	echo "${GATE:-0}" > "$OUT/gate"
   108	echo "$LEVEL" > "$OUT/level"
   109	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
   110	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
   111	# tracked copy in reports/ is restored afterwards (the gate owns that file).
   112	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
   113	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then

exec
/bin/bash -lc "grep -nEi '4753_0022|47530022|dead_0002|dead0002|4753_0007' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
2685:const NOTE_R595_EXIT: u32 = 0x4753_0007;
3101:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };

exec
/bin/bash -lc 'ls -l reports/blackwell-gb202*r595* | tail -45' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba target/vm-gb202/root/init | head -100' in /mnt/6tb/nvdriver
 succeeded in 0ms:
-rw-rw-r-- 1 darask darask 13807 Dec  4 10:24 reports/blackwell-gb202-r595-attempt-1-analysis.md
-rw-rw-r-- 1 darask darask 32399 Dec  4 11:29 reports/blackwell-gb202-r595-attempt-1-serial.log
-rw-rw-r-- 1 darask darask  6284 Dec  4 12:26 reports/blackwell-gb202-r595-attempt-2-analysis.md
-rw-rw-r-- 1 darask darask 42381 Dec  4 13:18 reports/blackwell-gb202-r595-attempt-2-serial.log
-rw-rw-r-- 1 darask darask  5860 Dec  4 13:35 reports/blackwell-gb202-r595-attempt-3-analysis.md
-rw-rw-r-- 1 darask darask 42340 Dec  4 13:26 reports/blackwell-gb202-r595-attempt-3-serial.log
-rw-rw-r-- 1 darask darask  7948 Dec  4 14:20 reports/blackwell-gb202-r595-attempt-4-analysis.md
-rw-rw-r-- 1 darask darask 34884 Dec  4 14:01 reports/blackwell-gb202-r595-attempt-4-serial.log
-rw-rw-r-- 1 darask darask 34884 Dec  4 14:00 reports/blackwell-gb202-r595-attempt-serial.log
-rw-rw-r-- 1 darask darask 32399 Dec  4 12:14 reports/blackwell-gb202-r595-attempt1-serial.log

 succeeded in 0ms:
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
    20	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
    21	        echo GB202_R595_CONFIG_BEGIN
    22	        if cat /sys/bus/pci/devices/$bdf/config > /tmp/config; then hexdump -C /tmp/config
    23	        else echo GB202_R595_CONFIG_READ_FAIL; fi
    24	        echo GB202_R595_CONFIG_END
    25	        dmesg | grep "bringup note 4753" || true
    26	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    27	        # Literal match (-F): the BDF's dots are not wildcards.
    28	        if [ $rc -eq 0 ] && dmesg | grep -qF "$bdf: bringup note 47530001 00000003"; then
    29	            verdict=PASS
    30	        fi
    31	    else
    32	        echo GB202_R595_NO_NODE
    33	        dmesg | grep "bringup note 4753" || true
    34	    fi
    35	else
    36	    echo GB202_R595_INSMOD_FAIL
    37	fi
    38	echo GB202_R595_ATTEMPT_$verdict
    39	sync
    40	poweroff -f

exec
/bin/bash -lc 'nl -ba tools/blackwell/vfio_gb202_plan.py | tail -29' in /mnt/6tb/nvdriver
 succeeded in 0ms:
   464	    return 1 if problems else 0
   465	
   466	
   467	def main() -> int:
   468	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   469	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   470	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   471	    ap.add_argument("--gpu", default=GPU)
   472	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   473	    ap.add_argument("--json", action="store_true")
   474	    a = ap.parse_args()
   475	    if not 1 <= a.level <= 8:
   476	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   477	    pf = preflight(a.gpu)
   478	    # The archived /init decides the level the guest will use.
   479	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   480	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   481	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   482	    if a.json:
   483	        print(json.dumps(out, indent=2))
   484	    else:
   485	        print(json.dumps(pf, indent=2))
   486	        print("\n".join(out["plan"]))
   487	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   488	    return 0 if out["ready"] else 1
   489	
   490	
   491	if __name__ == "__main__":
   492	    raise SystemExit(main())

exec
/bin/bash -lc "grep -n '4753_0022\\|47530022' src/nvidia/kernel/*rs | head -30" in /mnt/6tb/nvdriver
 succeeded in 0ms:
exec
/bin/bash -lc "stat --format '%y %n' target/vm-gb202/qemu.rc reports/blackwell-gb202-r595-attempt{,-4}-serial.log" in /mnt/6tb/nvdriver
 succeeded in 0ms:
2026-12-04 14:00:25.812975268 +0900 target/vm-gb202/qemu.rc
2026-12-04 14:00:25.068210566 +0900 reports/blackwell-gb202-r595-attempt-serial.log
2026-12-04 14:01:12.326446657 +0900 reports/blackwell-gb202-r595-attempt-4-serial.log

exec
/bin/bash -lc 'gzip -dc target/vm-gb202/initramfs.cpio.gz | cpio -i --quiet --to-stdout init | nl -ba | tail -24' in /mnt/6tb/nvdriver
 succeeded in 51ms:
    17	    if [ -c $node ]; then
    18	        # The single first-open; its result is reported, never retried.
    19	        timeout 120 sh -c "exec 3<$node; exec 3<&-"; rc=$?; echo GB202_R595_OPEN_RC=$rc
    20	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
    21	        echo GB202_R595_CONFIG_BEGIN
    22	        if cat /sys/bus/pci/devices/$bdf/config > /tmp/config; then hexdump -C /tmp/config
    23	        else echo GB202_R595_CONFIG_READ_FAIL; fi
    24	        echo GB202_R595_CONFIG_END
    25	        dmesg | grep "bringup note 4753" || true
    26	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    27	        # Literal match (-F): the BDF's dots are not wildcards.
    28	        if [ $rc -eq 0 ] && dmesg | grep -qF "$bdf: bringup note 47530001 00000003"; then
    29	            verdict=PASS
    30	        fi
    31	    else
    32	        echo GB202_R595_NO_NODE
    33	        dmesg | grep "bringup note 4753" || true
    34	    fi
    35	else
    36	    echo GB202_R595_INSMOD_FAIL
    37	fi
    38	echo GB202_R595_ATTEMPT_$verdict
    39	sync
    40	poweroff -f

codex
I reproduced two false PASS results in memory using the attempt-4 capture: dropping its `0x60` config row and pairing it with an rc file half a second older than the log. I also checked which guest protocol the runner’s default archive actually contains.
exec
/bin/bash -lc "python3 -B - <<'PY'
import contextlib, hashlib, io, json, runpy
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch
s=runpy.run_path('tools/blackwell/vfio_gb202_plan.py')['score']
t=runpy.run_path('tools/blackwell/test_vfio_score.py')
p0,p1,p2=map(Path,('/virtual/log','/virtual/rc','/virtual/rc.manifest'))
orig=Path.read_text
def mem(text,rc='0',manifest=None):
    files={p0:text,p1:rc}
    if manifest is not None: files[p2]=manifest
    with patch.object(Path,'read_text',lambda p,*a,**k:files[p] if p in files else orig(p,*a,**k)),patch.object(Path,'read_bytes',lambda p:files[p].encode()),patch.object(Path,'is_file',lambda p:p in files),patch.object(Path,'stat',lambda p: SimpleNamespace(st_mtime=1)),contextlib.redirect_stdout(io.StringIO()) as o:
        s(p0,p1)
    return json.loads(o.getvalue())['verdict']
t['main'].__globals__['verdict']=mem
with contextlib.redirect_stdout(io.StringIO()) as o: rc=t['main']()
print('in-memory fixtures:',len(o.getvalue().splitlines()),'mismatches',rc)
base=t['PASS_LOG'].read_text()
new=t['boundary_case'](base,False)
print('dmesg read error after replay:',mem(new.replace('GB202_R595_REPLAY_END\\n','GB202_R595_REPLAY_END\\ndmesg: klogctl: Operation not permitted\\n')))
print('console restore error:',mem(new.replace('GB202_R595_FINAL_END\\n','GB202_R595_FINAL_END\\ndmesg: klogctl: Operation not permitted\\n')))
PY" in /mnt/6tb/nvdriver
 succeeded in 0ms:
in-memory fixtures: 45 mismatches 0
dmesg read error after replay: PASS
console restore error: PASS

codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | A kernel fault between the final `dmesg` read and `dmesg -n 7` can escape both the snapshot and the console. A failed console restore also scored PASS. | [build_gb202_initramfs.sh:91](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:91) · [build_gb202_initramfs.sh:94](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:94) | Restore console logging before taking the final snapshot. Emit a scored failure marker if restoration fails. |
| High | The teardown check reads `dmesg` again. If that read fails, the negated `grep` succeeds. A `dead0002` record lost from serial can therefore still escape detection. A read-error diagnostic after `REPLAY_END` scored PASS. | [build_gb202_initramfs.sh:69](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:69) · [build_gb202_initramfs.sh:75](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:75) | Capture `dmesg` once, require a successful read, and use those same bytes for replay and verdict checks. |
| High | A fresh run can silently use the legacy protocol. I verified that the runner’s current default archive contains the old `/init`, with no digest or final sweep. Preflight checks its bring-up level, and even a manifest-bearing capture can score under legacy rules. | [run_gb202_attempt.sh:14](/mnt/6tb/nvdriver/tools/blackwell/run_gb202_attempt.sh:14) · [vfio_gb202_plan.py:153](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:153) · [vfio_gb202_plan.py:451](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:451) | Verify the guest protocol in the selected archive before launch. Reserve legacy scoring for the recorded attempt-4 capture. |
| Medium | Without a manifest, an rc **0.5 seconds older** than the log still scored PASS. The fallback retains the one-second allowance, and the printed launch command still produces no manifest. | [vfio_gb202_plan.py:193](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:193) · [vfio_gb202_plan.py:423](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:423) | Compare `st_mtime_ns` directly for legacy evidence and use the manifest-writing runner for current attempts. |
| Medium | Deleting the complete `0x60` PCIe config row from the captured attempt-4 log still scored PASS. The legacy fallback validates surviving row syntax but allows an offset gap with no `*` at that position. | [attempt-4-serial.log:469](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:469) · [vfio_gb202_plan.py:436](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:436) | Require consecutive offsets except where an intervening `*` accounts for repeated rows. |
| Medium | Reusing a path during scoring can bind the verdict to the wrong capture. In a simulated replacement, the scorer parsed a PASS log, verified the manifest against a FAIL log, and returned PASS. | [vfio_gb202_plan.py:222](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:222) · [vfio_gb202_plan.py:418](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:418) · [vfio_gb202_plan.py:457](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:457) | Read the log bytes and rc once each. Hash and score those same values. |
| Info | Moving `REPLAY_END` immediately after `REPLAY_BEGIN` still scored PASS with all evidence outside the block. This example required reordering guest output. | [vfio_gb202_plan.py:382](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:382) · [vfio_gb202_plan.py:444](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:444) | Evaluate the boundary, stages, and status records strictly inside the replay pair. |

OPEN
tokens used
45,057
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | A kernel fault between the final `dmesg` read and `dmesg -n 7` can escape both the snapshot and the console. A failed console restore also scored PASS. | [build_gb202_initramfs.sh:91](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:91) · [build_gb202_initramfs.sh:94](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:94) | Restore console logging before taking the final snapshot. Emit a scored failure marker if restoration fails. |
| High | The teardown check reads `dmesg` again. If that read fails, the negated `grep` succeeds. A `dead0002` record lost from serial can therefore still escape detection. A read-error diagnostic after `REPLAY_END` scored PASS. | [build_gb202_initramfs.sh:69](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:69) · [build_gb202_initramfs.sh:75](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:75) | Capture `dmesg` once, require a successful read, and use those same bytes for replay and verdict checks. |
| High | A fresh run can silently use the legacy protocol. I verified that the runner’s current default archive contains the old `/init`, with no digest or final sweep. Preflight checks its bring-up level, and even a manifest-bearing capture can score under legacy rules. | [run_gb202_attempt.sh:14](/mnt/6tb/nvdriver/tools/blackwell/run_gb202_attempt.sh:14) · [vfio_gb202_plan.py:153](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:153) · [vfio_gb202_plan.py:451](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:451) | Verify the guest protocol in the selected archive before launch. Reserve legacy scoring for the recorded attempt-4 capture. |
| Medium | Without a manifest, an rc **0.5 seconds older** than the log still scored PASS. The fallback retains the one-second allowance, and the printed launch command still produces no manifest. | [vfio_gb202_plan.py:193](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:193) · [vfio_gb202_plan.py:423](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:423) | Compare `st_mtime_ns` directly for legacy evidence and use the manifest-writing runner for current attempts. |
| Medium | Deleting the complete `0x60` PCIe config row from the captured attempt-4 log still scored PASS. The legacy fallback validates surviving row syntax but allows an offset gap with no `*` at that position. | [attempt-4-serial.log:469](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:469) · [vfio_gb202_plan.py:436](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:436) | Require consecutive offsets except where an intervening `*` accounts for repeated rows. |
| Medium | Reusing a path during scoring can bind the verdict to the wrong capture. In a simulated replacement, the scorer parsed a PASS log, verified the manifest against a FAIL log, and returned PASS. | [vfio_gb202_plan.py:222](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:222) · [vfio_gb202_plan.py:418](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:418) · [vfio_gb202_plan.py:457](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:457) | Read the log bytes and rc once each. Hash and score those same values. |
| Info | Moving `REPLAY_END` immediately after `REPLAY_BEGIN` still scored PASS with all evidence outside the block. This example required reordering guest output. | [vfio_gb202_plan.py:382](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:382) · [vfio_gb202_plan.py:444](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:444) | Evaluate the boundary, stages, and status records strictly inside the replay pair. |

OPEN
