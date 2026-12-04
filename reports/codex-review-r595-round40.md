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
session id: 01a23f88-452f-7651-bea4-fd33d69cfe95
--------
user
Adversarial review, round 40. Round 39 (reports/codex-review-r595-round39.md) was OPEN with five accidental-log findings, now fixed: tools/blackwell/build_gb202_initramfs.sh checks hexdump's status, delimits the replay with GB202_R595_REPLAY_BEGIN/END and includes Oops/BUG:/Kernel panic/Call Trace in it, and adds a final oops sweep (FINAL_BEGIN/END) after the verdict; tools/blackwell/vfio_gb202_plan.py score() requires exactly one 'Linux version' boot banner, 'reboot: Power down' after PASS, a qemu.rc not older than the log, no Oops/BUG:/Call Trace/Kernel panic anywhere, a config dump with 10de:2bb1 at offset 0 and the 0x100 end line, and (for archives with the module digest) a delimited replay containing only complete records. tools/blackwell/test_vfio_score.py has 39 fixtures, all passing. Same threat model as round 39: accidental logs from our own guest over a shared serial console, not a forger. Report only findings an accidental log could trigger; list fabricated-only gaps as Info. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
codex
I’ll trace the guest’s serial output through the scorer and compare it with the round 39 findings and fixtures. I’ll keep the review read-only.
exec
/bin/bash -lc 'nl -ba reports/codex-review-r595-round39.md' in /mnt/6tb/nvdriver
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
    11	session id: 01a23f85-78c1-7950-8ba7-8d4cb3f1f2a3
    12	--------
    13	user
    14	Adversarial review, round 39. Round 38 (reports/codex-review-r595-round38.md) was OPEN with eight findings, now fixed in tools/blackwell/vfio_gb202_plan.py score(): fail-closed on Kernel panic, unresolved/interleaved bring-up notes, CONFIG_READ_FAIL; GPU BDF taken only from pre-START enumeration with conflicting IDs rejected; /init start timestamp as lower bound; legacy records compared as parsed (ts, BDF, id, value); a boundary requires exactly one module digest; the replay must carry, for the GPU, unload status 47530005 = 0 and 47530006 bit0 set after stage 2, 47530007 = 0 after stage 3, and no 47530022 anywhere in the window. tools/blackwell/test_vfio_score.py has 34 fixtures, all passing, including your round-38 counterexamples. Threat model for this scorer: logs come from our own guest /init and kernel over a shared serial console; the failure modes to guard against are accidental (interleaving, truncation, stale records from a reused path, a guest-side failure, a driver-reported failure), not a forger who edits the file. Judge the scorer against that model. Report only findings an accidental log could trigger; list fabricated-log-only gaps separately as Info. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
    15	codex
    16	I’ll trace `score()` against the guest and driver emitters, then check any candidate findings against the accidental-log threat model.
    17	exec
    18	/bin/bash -lc "rg -n 'def score|def |475300|START|enumerat|digest' tools/blackwell/vfio_gb202_plan.py" in /mnt/6tb/nvdriver
    19	 exited 127 in 0ms:
    20	/bin/bash: line 1: rg: command not found
    21	
    22	exec
    23	/bin/bash -lc 'cat -n tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
    24	exec
    25	/bin/bash -lc 'cat reports/codex-review-r595-round38.md' in /mnt/6tb/nvdriver
    26	 succeeded in 0ms:
    27	     1	#!/usr/bin/env python3
    28	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
    29	     3	
    30	     4	    python3 tools/blackwell/test_vfio_score.py
    31	     5	
    32	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
    33	     7	"""
    34	     8	from __future__ import annotations
    35	     9	
    36	    10	import json
    37	    11	import subprocess
    38	    12	import sys
    39	    13	import tempfile
    40	    14	from pathlib import Path
    41	    15	
    42	    16	ROOT = Path(__file__).resolve().parents[2]
    43	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
    44	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
    45	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
    46	    20	
    47	    21	
    48	    22	def verdict(text: str, rc: str = "0") -> str:
    49	    23	    with tempfile.TemporaryDirectory() as d:
    50	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
    51	    25	        log.write_text(text)
    52	    26	        rcf.write_text(rc + "\n")
    53	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
    54	    28	                             capture_output=True, text=True).stdout
    55	    29	        return json.loads(out)["verdict"]
    56	    30	
    57	    31	
    58	    32	def stale_stages(base: str) -> str:
    59	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
    60	    34	    lines = base.split("\n")
    61	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
    62	    36	    moved = []
    63	    37	    for stage in ("00000002", "00000003"):
    64	    38	        for k in range(start + 1, len(lines)):
    65	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
    66	    40	                moved.append(lines.pop(k))
    67	    41	                break
    68	    42	    return "\n".join(lines[:start] + moved + lines[start:])
    69	    43	
    70	    44	
    71	    45	def dup_replay(base: str) -> str:
    72	    46	    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
    73	    47	    moved = stale_stages(base)
    74	    48	    lines = moved.split("\n")
    75	    49	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
    76	    50	    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
    77	    51	    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])
    78	    52	
    79	    53	
    80	    54	def boundary_case(base: str, stage2_before: bool) -> str:
    81	    55	    """A newer-archive log: the boundary record in the replay, stages around it."""
    82	    56	    lines = base.split("\n")
    83	    57	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
    84	    58	    bnd = "[    0.445000] nvrs-attempt-boundary"
    85	    59	    # Newer archives print the loaded module's digest right after START.
    86	    60	    digest = (ROOT / "target/vm-gb202/module.sha256").read_text().strip()
    87	    61	    k = lines.index("GB202_R595_ATTEMPT_START level=1")
    88	    62	    lines.insert(k + 1, "GB202_R595_MODULE_SHA256=" + digest)
    89	    63	    ce += 1
    90	    64	    if stage2_before:
    91	    65	        # Stage 2 replayed before the boundary (and with an older timestamp).
    92	    66	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
    93	    67	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
    94	    68	        lines.insert(ce + 2, bnd)
    95	    69	    else:
    96	    70	        lines.insert(ce + 1, bnd)
    97	    71	    return "\n".join(lines)
    98	    72	
    99	    73	
   100	    74	def _ce(lines):
   101	    75	    return max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
   102	    76	
   103	    77	
   104	    78	def boundary_live_only(base: str) -> str:
   105	    79	    lines = base.split("\n")
   106	    80	    ce = _ce(lines)
   107	    81	    lines = [l for k, l in enumerate(lines)
   108	    82	             if not (k > ce and l.endswith(("47530001 00000002", "47530001 00000003")))]
   109	    83	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
   110	    84	    lines.insert(start + 1, "[    0.440000] nvrs-attempt-boundary")
   111	    85	    return "\n".join(lines)
   112	    86	
   113	    87	
   114	    88	def legacy_single_copy(base: str) -> str:
   115	    89	    lines = base.split("\n")
   116	    90	    ce = _ce(lines)
   117	    91	    cb = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_BEGIN")
   118	    92	    block = lines[cb:ce + 1]
   119	    93	    rest = lines[:cb] + lines[ce + 1:]
   120	    94	    rest = [l for k, l in enumerate(rest)
   121	    95	            if not (k >= cb and l.endswith(("47530001 00000002", "47530001 00000003")))]
   122	    96	    start = rest.index("GB202_R595_ATTEMPT_START level=1")
   123	    97	    return "\n".join(rest[:start + 1] + block + rest[start + 1:])
   124	    98	
   125	    99	
   126	   100	def reverse_replay(base: str) -> str:
   127	   101	    lines = base.split("\n")
   128	   102	    ce = _ce(lines)
   129	   103	    k2 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000002"))
   130	   104	    k3 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000003"))
   131	   105	    lines[k2], lines[k3] = lines[k3], lines[k2]
   132	   106	    return "\n".join(lines)
   133	   107	
   134	   108	
   135	   109	def main() -> int:
   136	   110	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
   137	   111	    assert base.count(SPLIT) == 1
   138	   112	    cases = {
   139	   113	        "attempt 4 as captured": (base, "PASS"),
   140	   114	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
   141	   115	        "FAIL appended to the splitting printk": (
   142	   116	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   143	   117	        "FAIL behind a stray prefix": (
   144	   118	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   145	   119	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
   146	   120	            "FAIL"),
   147	   121	        "second open result split after GB202_": (
   148	   122	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   149	   123	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   150	   124	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   151	   125	        "open and PASS before START": (
   152	   126	            base.replace("GB202_R595_ATTEMPT_START level=1",
   153	   127	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
   154	   128	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
   155	   129	        "stage notes quoted by another driver": (
   156	   130	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
   157	   131	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
   158	   132	            "FAIL"),
   159	   133	        "contradictory module digests": (
   160	   134	            base.replace("GB202_R595_ATTEMPT_START level=1",
   161	   135	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
   162	   136	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
   163	   137	        "FAIL split after G": (
   164	   138	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
   165	   139	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   166	   140	        "FAIL split after GB20": (
   167	   141	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
   168	   142	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
   169	   143	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   170	   144	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   171	   145	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   172	   146	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   173	   147	        "stage records moved before START (replay only after)": (
   174	   148	            stale_stages(base), "FAIL"),
   175	   149	        "full-width domain digits in the BDF": (
   176	   150	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
   177	   151	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
   178	   152	        "live stages before START, replay duplicated after CONFIG_END": (
   179	   153	            dup_replay(base), "FAIL"),
   180	   154	        "boundary-mode: stage 2 before the kernel-log boundary": (
   181	   155	            boundary_case(base, stage2_before=True), "FAIL"),
   182	   156	        "boundary-mode: both stages after the kernel-log boundary": (
   183	   157	            boundary_case(base, stage2_before=False), "PASS"),
   184	   158	        "boundary-mode: boundary and stages only before OPEN_RC": (
   185	   159	            boundary_live_only(base), "FAIL"),
   186	   160	        "legacy: config moved before the live stages, replay deleted": (
   187	   161	            legacy_single_copy(base), "FAIL"),
   188	   162	        "boundary-mode: second boundary before START": (
   189	   163	            "[    0.100000] nvrs-attempt-boundary\n" + boundary_case(base, stage2_before=False), "FAIL"),
   190	   164	        "legacy: replay reversed (stage 3 before stage 2)": (reverse_replay(base), "FAIL"),
   191	   165	        "teardown -EIO in the exit note": (
   192	   166	            base.replace("bringup note 47530007 00000000", "bringup note 47530007 00060005"), "FAIL"),
   193	   167	        "stages attributed to the audio function": (
   194	   168	            base.replace("0000:00:03.0: bringup note 47530001", "0000:00:04.0: bringup note 47530001"),
   195	   169	            "FAIL"),
   196	   170	        "malformed boundary selects legacy": (
   197	   171	            boundary_case(base, stage2_before=False).replace(
   198	   172	                "nvrs-attempt-boundary", "nvrs-attempt-boundary [truncated]"), "FAIL"),
   199	   173	        "legacy pair already present before START": (
   200	   174	            base.replace("GB202_R595_ATTEMPT_START level=1",
   201	   175	                         "[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002\n"
   202	   176	                         "GB202_R595_ATTEMPT_START level=1", 1), "FAIL"),
   203	   177	        "stray CONFIG_END before the real config block": (
   204	   178	            base.replace("GB202_R595_CONFIG_BEGIN", "GB202_R595_CONFIG_END\nGB202_R595_CONFIG_BEGIN", 1),
   205	   179	            "FAIL"),
   206	   180	        "unload status non-zero": (
   207	   181	            base.replace("bringup note 47530005 00000000", "bringup note 47530005 80000040"), "FAIL"),
   208	   182	        "HALTED clear": (
   209	   183	            base.replace("bringup note 47530006 00000003", "bringup note 47530006 00000002"), "FAIL"),
   210	   184	        "post-init error note present": (
   211	   185	            base.replace("bringup note 47530021 c2000006",
   212	   186	                         "bringup note 47530021 c2000006\n[    4.762720] nvidia_rs 0000:00:03.0: "
   213	   187	                         "bringup note 47530022 00000040"), "FAIL"),
   214	   188	        "interleaved park note from attempt 1": (
   215	   189	            base.replace("GB202_R595_ATTEMPT_PASS\n", "nvidia-rs-0000:00:03.0: Input/output error"
   216	   190	                         "vidia_rs 0000:00:03.0: bringup note 47530005 dead0001\n"
   217	   191	                         "GB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   218	   192	        "guest kernel panic after PASS": (
   219	   193	            base + "\n[    5.000000] Kernel panic - not syncing: test\n", "FAIL"),
   220	   194	        "config read failure": (
   221	   195	            base.replace("GB202_R595_CONFIG_BEGIN\n", "GB202_R595_CONFIG_BEGIN\nGB202_R595_CONFIG_READ_FAIL\n"),
   222	   196	            "FAIL"),
   223	   197	        "boundary-mode: module digest deleted": (
   224	   198	            "\n".join(l for l in boundary_case(base, stage2_before=False).split("\n")
   225	   199	                      if not l.startswith("GB202_R595_MODULE_SHA256=")), "FAIL"),
   226	   200	        "GPU BDF enumerated as the audio function before START": (
   227	   201	            base.replace("pci 0000:00:03.0: [10de:2bb1]", "pci 0000:00:03.0: [10de:22e8]", 1), "FAIL"),
   228	   202	    }
   229	   203	    bad = 0
   230	   204	    for name, case in cases.items():
   231	   205	        text, want = case[0], case[1]
   232	   206	        got = verdict(text, case[2] if len(case) > 2 else "0")
   233	   207	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
   234	   208	        bad += got != want
   235	   209	    return 1 if bad else 0
   236	   210	
   237	   211	
   238	   212	if __name__ == "__main__":
   239	   213	    sys.exit(main())
   240	
   241	exec
   242	/bin/bash -lc "rg -n 'CONFIG_READ_FAIL|VFIO_GB202|GB202_REPLAY|47530005|47530022|BLACKWELL_VFIO' --glob '"'!reports/**'"' | head -240" in /mnt/6tb/nvdriver
   243	 succeeded in 0ms:
   244	Reading additional input from stdin...
   245	OpenAI Codex v0.171.0-alpha.13.2
   246	--------
   247	workdir: /mnt/6tb/nvdriver
   248	model: gpt-6.2-astra
   249	provider: openai
   250	approval: never
   251	sandbox: read-only
   252	reasoning effort: high
   253	reasoning summaries: none
   254	session id: 01a23f82-98b0-76d2-b6b1-e0dda1eb4ae5
   255	--------
   256	user
   257	Adversarial review, round 38, narrow. Round 37 (reports/codex-review-r595-round37.md) was OPEN with five findings; fixed in tools/blackwell/vfio_gb202_plan.py score(): any 47530005 dead* note or nonzero 47530007 fails, and a zero 47530007 for the GPU is required; the GPU BDF is the single function the guest kernel enumerated as [10de:2bb1] and stage records must name it; malformed boundary text fails and archives that print the module digest must carry a valid boundary; a legacy pair fails if either identical record appears before START; exactly one config block ordered OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS. tools/blackwell/test_vfio_score.py has 26 fixtures including your round-37 counterexamples. Try again, in both modes, to construct a log with a failure that scores PASS. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
   258	codex
   259	I’ll read the scorer and round 37 report, then test candidate logs in memory against both modes without touching files or hardware.
   260	exec
   261	/bin/bash -lc "rg -n '"'^(def |class )|4753000|CONFIG_|boundary'"' tools/blackwell/vfio_gb202_plan.py" in /mnt/6tb/nvdriver
   262	 exited 127 in 0ms:
   263	/bin/bash: line 1: rg: command not found
   264	
   265	exec
   266	/bin/bash -lc pwd in /mnt/6tb/nvdriver
   267	exec
   268	/bin/bash -lc 'cat tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
   269	 succeeded in 0ms:
   270	/mnt/6tb/nvdriver
   271	
   272	exec
   273	/bin/bash -lc 'cat reports/codex-review-r595-round37.md' in /mnt/6tb/nvdriver
   274	 succeeded in 0ms:
   275	#!/usr/bin/env python3
   276	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
   277	
   278	    python3 tools/blackwell/test_vfio_score.py
   279	
   280	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
   281	"""
   282	from __future__ import annotations
   283	
   284	import json
   285	import subprocess
   286	import sys
   287	import tempfile
   288	from pathlib import Path
   289	
   290	ROOT = Path(__file__).resolve().parents[2]
   291	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
   292	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
   293	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   294	
   295	
   296	def verdict(text: str, rc: str = "0") -> str:
   297	    with tempfile.TemporaryDirectory() as d:
   298	        log, rcf = Path(d) / "log", Path(d) / "rc"
   299	        log.write_text(text)
   300	        rcf.write_text(rc + "\n")
   301	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
   302	                             capture_output=True, text=True).stdout
   303	        return json.loads(out)["verdict"]
   304	
   305	
   306	def stale_stages(base: str) -> str:
   307	    """Moves the live console copies of the stage-2/3 records to before START."""
   308	    lines = base.split("\n")
   309	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
   310	    moved = []
   311	    for stage in ("00000002", "00000003"):
   312	        for k in range(start + 1, len(lines)):
   313	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
   314	                moved.append(lines.pop(k))
   315	                break
   316	    return "\n".join(lines[:start] + moved + lines[start:])
   317	
   318	
   319	def dup_replay(base: str) -> str:
   320	    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
   321	    moved = stale_stages(base)
   322	    lines = moved.split("\n")
   323	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
   324	    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
   325	    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])
   326	
   327	
   328	def boundary_case(base: str, stage2_before: bool) -> str:
   329	    """A newer-archive log: the boundary record in the replay, stages around it."""
   330	    lines = base.split("\n")
   331	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
   332	    bnd = "[    0.440000] nvrs-attempt-boundary"
   333	    if stage2_before:
   334	        # Stage 2 replayed before the boundary (and with an older timestamp).
   335	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
   336	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
   337	        lines.insert(ce + 2, bnd)
   338	    else:
   339	        lines.insert(ce + 1, bnd)
   340	    return "\n".join(lines)
   341	
   342	
   343	def _ce(lines):
   344	    return max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
   345	
   346	
   347	def boundary_live_only(base: str) -> str:
   348	    lines = base.split("\n")
   349	    ce = _ce(lines)
   350	    lines = [l for k, l in enumerate(lines)
   351	             if not (k > ce and l.endswith(("47530001 00000002", "47530001 00000003")))]
   352	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
   353	    lines.insert(start + 1, "[    0.440000] nvrs-attempt-boundary")
   354	    return "\n".join(lines)
   355	
   356	
   357	def legacy_single_copy(base: str) -> str:
   358	    lines = base.split("\n")
   359	    ce = _ce(lines)
   360	    cb = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_BEGIN")
   361	    block = lines[cb:ce + 1]
   362	    rest = lines[:cb] + lines[ce + 1:]
   363	    rest = [l for k, l in enumerate(rest)
   364	            if not (k >= cb and l.endswith(("47530001 00000002", "47530001 00000003")))]
   365	    start = rest.index("GB202_R595_ATTEMPT_START level=1")
   366	    return "\n".join(rest[:start + 1] + block + rest[start + 1:])
   367	
   368	
   369	def reverse_replay(base: str) -> str:
   370	    lines = base.split("\n")
   371	    ce = _ce(lines)
   372	    k2 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000002"))
   373	    k3 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000003"))
   374	    lines[k2], lines[k3] = lines[k3], lines[k2]
   375	    return "\n".join(lines)
   376	
   377	
   378	def main() -> int:
   379	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
   380	    assert base.count(SPLIT) == 1
   381	    cases = {
   382	        "attempt 4 as captured": (base, "PASS"),
   383	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
   384	        "FAIL appended to the splitting printk": (
   385	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   386	        "FAIL behind a stray prefix": (
   387	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   388	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
   389	            "FAIL"),
   390	        "second open result split after GB202_": (
   391	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   392	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   393	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   394	        "open and PASS before START": (
   395	            base.replace("GB202_R595_ATTEMPT_START level=1",
   396	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
   397	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
   398	        "stage notes quoted by another driver": (
   399	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
   400	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
   401	            "FAIL"),
   402	        "contradictory module digests": (
   403	            base.replace("GB202_R595_ATTEMPT_START level=1",
   404	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
   405	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
   406	        "FAIL split after G": (
   407	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
   408	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   409	        "FAIL split after GB20": (
   410	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
   411	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
   412	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   413	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   414	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   415	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   416	        "stage records moved before START (replay only after)": (
   417	            stale_stages(base), "FAIL"),
   418	        "full-width domain digits in the BDF": (
   419	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
   420	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
   421	        "live stages before START, replay duplicated after CONFIG_END": (
   422	            dup_replay(base), "FAIL"),
   423	        "boundary-mode: stage 2 before the kernel-log boundary": (
   424	            boundary_case(base, stage2_before=True), "FAIL"),
   425	        "boundary-mode: both stages after the kernel-log boundary": (
   426	            boundary_case(base, stage2_before=False), "PASS"),
   427	        "boundary-mode: boundary and stages only before OPEN_RC": (
   428	            boundary_live_only(base), "FAIL"),
   429	        "legacy: config moved before the live stages, replay deleted": (
   430	            legacy_single_copy(base), "FAIL"),
   431	        "boundary-mode: second boundary before START": (
   432	            "[    0.100000] nvrs-attempt-boundary\n" + boundary_case(base, stage2_before=False), "FAIL"),
   433	        "legacy: replay reversed (stage 3 before stage 2)": (reverse_replay(base), "FAIL"),
   434	        "teardown -EIO in the exit note": (
   435	            base.replace("bringup note 47530007 00000000", "bringup note 47530007 00060005"), "FAIL"),
   436	        "stages attributed to the audio function": (
   437	            base.replace("0000:00:03.0: bringup note 47530001", "0000:00:04.0: bringup note 47530001"),
   438	            "FAIL"),
   439	        "malformed boundary selects legacy": (
   440	            boundary_case(base, stage2_before=False).replace(
   441	                "nvrs-attempt-boundary", "nvrs-attempt-boundary [truncated]"), "FAIL"),
   442	        "legacy pair already present before START": (
   443	            base.replace("GB202_R595_ATTEMPT_START level=1",
   444	                         "[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002\n"
   445	                         "GB202_R595_ATTEMPT_START level=1", 1), "FAIL"),
   446	        "stray CONFIG_END before the real config block": (
   447	            base.replace("GB202_R595_CONFIG_BEGIN", "GB202_R595_CONFIG_END\nGB202_R595_CONFIG_BEGIN", 1),
   448	            "FAIL"),
   449	    }
   450	    bad = 0
   451	    for name, case in cases.items():
   452	        text, want = case[0], case[1]
   453	        got = verdict(text, case[2] if len(case) > 2 else "0")
   454	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
   455	        bad += got != want
   456	    return 1 if bad else 0
   457	
   458	
   459	if __name__ == "__main__":
   460	    sys.exit(main())
   461	
   462	 succeeded in 0ms:
   463	Reading additional input from stdin...
   464	OpenAI Codex v0.171.0-alpha.13.2
   465	--------
   466	workdir: /mnt/6tb/nvdriver
   467	model: gpt-6.2-astra
   468	provider: openai
   469	approval: never
   470	sandbox: read-only
   471	reasoning effort: high
   472	reasoning summaries: none
   473	session id: 01a23f80-9201-7760-927a-dd8c407013c0
   474	--------
   475	user
   476	Adversarial review, round 37, narrow. Round 36 (reports/codex-review-r595-round36.md) was OPEN. The stage-evidence block of tools/blackwell/vfio_gb202_plan.py score() was rewritten with positional windows: live = (START, OPEN_RC), replay = (last CONFIG_END, PASS), requiring START < OPEN_RC < CONFIG_END < PASS; boundary mode needs exactly one 'nvrs-attempt-boundary' record in the whole log, inside the replay window, and exactly one stage 2 and one stage 3 after it, same valid BDF, 2 before 3 by position and timestamp, stage 2 newer than the boundary; legacy mode needs the identical ordered pair (exactly one of each) live and in the replay. tools/blackwell/test_vfio_score.py now has 21 fixtures including your four round-36 counterexamples. Try again, in both modes, to construct a log with a failure that scores PASS. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
   477	codex
   478	I’ll check the scorer and its fixtures, then test candidate logs in memory against both modes.
   479	exec
   480	/bin/bash -lc 'cat reports/codex-review-r595-round36.md' in /mnt/6tb/nvdriver
   481	 succeeded in 0ms:
   482	Reading additional input from stdin...
   483	OpenAI Codex v0.171.0-alpha.13.2
   484	--------
   485	workdir: /mnt/6tb/nvdriver
   486	model: gpt-6.2-astra
   487	provider: openai
   488	approval: never
   489	sandbox: read-only
   490	reasoning effort: high
   491	reasoning summaries: none
   492	session id: 01a23f7f-54f8-7a91-b38a-937a3d0e2859
   493	--------
   494	user
   495	Adversarial review, round 36, narrow. Round 35 (reports/codex-review-r595-round35.md) was OPEN with two false PASS cases. Verify only the fixes in tools/blackwell/vfio_gb202_plan.py score(): newer archives (tools/blackwell/build_gb202_initramfs.sh) write 'nvrs-attempt-boundary' to /dev/kmsg before insmod and replay it with the notes; then only stage records after that record with a later timestamp count, and more than one boundary fails. Legacy logs (no boundary) require each stage record live between START and OPEN_RC and the identical record again in the replay after the last CONFIG_END before PASS. tools/blackwell/test_vfio_score.py has 17 fixtures including your two round-35 cases and boundary-mode cases. Try again to construct a FAIL log that scores PASS, in both modes. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
   496	codex
   497	I’ll read the round‑35 findings and the scoring and logging code, then run the fixtures and test both modes with in-memory logs.
   498	exec
   499	/bin/bash -lc "rg -n 'boundary|CONFIG_END|OPEN_RC|START|PASS|dmesg|stage|insmod' tools/blackwell/build_gb202_initramfs.sh" in /mnt/6tb/nvdriver
   500	 exited 127 in 0ms:
   501	/bin/bash: line 1: rg: command not found
   502	
   503	exec
   504	/bin/bash -lc "rg -n 'def score|BOUNDARY|boundary|CONFIG_END|OPEN_RC|START|PASS|stage' tools/blackwell/vfio_gb202_plan.py" in /mnt/6tb/nvdriver
   505	exec
   506	/bin/bash -lc 'nl -ba reports/codex-review-r595-round35.md' in /mnt/6tb/nvdriver
   507	 exited 127 in 0ms:
   508	/bin/bash: line 1: rg: command not found
   509	
   510	 succeeded in 0ms:
   511	     1	Reading additional input from stdin...
   512	     2	OpenAI Codex v0.171.0-alpha.13.2
   513	     3	--------
   514	     4	workdir: /mnt/6tb/nvdriver
   515	     5	model: gpt-6.2-astra
   516	     6	provider: openai
   517	     7	approval: never
   518	     8	sandbox: read-only
   519	     9	reasoning effort: high
   520	    10	reasoning summaries: none
   521	    11	session id: 01a23f7c-e341-7930-ba3d-7729a3163b90
   522	    12	--------
   523	    13	user
   524	    14	Adversarial review, round 35, narrow. Round 34 (reports/codex-review-r595-round34.md) was OPEN. Verify only: (1) tools/blackwell/vfio_gb202_plan.py: freshness (guest prints GB202_R595_START_UPTIME after START, built by tools/blackwell/build_gb202_initramfs.sh; stage records must be newer; legacy logs without it need both the live copy and the replay of a stage record after START); ASCII-only NOTE_RE/MARKER_RE with domain [0-9a-f]{4} and function [0-7]. tools/blackwell/test_vfio_score.py has 14 fixtures including your stale-stage and full-width-BDF cases. Try again to construct a FAIL that scores PASS. (2) kernel-open/nvidia/pci_adapter.c samples time after the config read; src/nvidia/kernel/pci-fixtures.c now tests clear (0), stuck (-EBUSY), a slow read crossing the deadline (-EBUSY) and a read error (-EIO) via src/nvidia/kernel/pci_mock.h. (3) reports/blackwell-gb202-r595-attempt-4-analysis.md now separates what the drain establishes from what it assumes (TC0, HDA quiescence, physical ATS/PRI). Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
   525	    15	codex
   526	    16	I’ll check the three round-34 items, run the fixtures where the read-only workspace permits, and test the scorer with in-memory log variants.
   527	    17	exec
   528	    18	/bin/bash -lc 'nl -ba tools/blackwell/vfio_gb202_plan.py' in /mnt/6tb/nvdriver
   529	    19	exec
   530	    20	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
   531	    21	 succeeded in 0ms:
   532	    22	     1	#!/usr/bin/env python3
   533	    23	     2	"""Read-only preflight and launch plan for the first R595 GSP boot of the RTX PRO 6000
   534	    24	     3	Blackwell (GB202, 10de:2bb1) inside a disposable VFIO guest.
   535	    25	     4	
   536	    26	     5	This tool never binds, unbinds, loads modules or starts QEMU. It checks what can be
   537	    27	     6	checked without touching the GPU and prints the exact steps for the operator session,
   538	    28	     7	which needs the user's and Muse's explicit go (the GPU drives the desktop).
   539	    29	     8	
   540	    30	     9	Acceptance for the first attempt (Codex round 6): one bounded first-open at a bring-up
   541	    31	    10	level < 9 with `runtime_engines=0`; success = bring-up note `47530001 00000003`
   542	    32	    11	(INIT_DONE, unload RPC answered, valid HALTED). Any other outcome is a failed attempt and
   543	    33	    12	the guest is disposed of; the GPU is not returned to the desktop driver before a
   544	    34	    13	verified function-level reset.
   545	    35	    14	"""
   546	    36	    15	from __future__ import annotations
   547	    37	    16	
   548	    38	    17	import argparse
   549	    39	    18	import hashlib
   550	    40	    19	import json
   551	    41	    20	import os
   552	    42	    21	import re
   553	    43	    22	import subprocess
   554	    44	    23	from pathlib import Path
   555	    45	    24	
   556	    46	    25	ROOT = Path(__file__).resolve().parents[2]
   557	    47	    26	GPU = "0000:01:00.0"
   558	    48	    27	FW = Path("/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
   559	    49	    28	# The whole IOMMU group as recorded on this workstation: GPU + its HDA function.
   560	    50	    29	EXPECTED_GROUP = {"0000:01:00.0": "0x10de:0x2bb1", "0000:01:00.1": "0x10de:0x22e8"}
   561	    51	    30	ARCHIVE = ROOT / "target/vm-gb202/initramfs.cpio.gz"
   562	    52	    31	
   563	    53	    32	
   564	    54	    33	def sha256(p: Path) -> str | None:
   565	    55	    34	    try:
   566	    56	    35	        h = hashlib.sha256()
   567	    57	    36	        with p.open("rb") as f:
   568	    58	    37	            for chunk in iter(lambda: f.read(1 << 20), b""):
   569	    59	    38	                h.update(chunk)
   570	    60	    39	        return h.hexdigest()
   571	    61	    40	    except OSError:
   572	    62	    41	        return None
   573	    63	    42	
   574	    64	    43	
   575	    65	    44	def rd(p: Path) -> str | None:
   576	    66	    45	    try:
   577	    67	    46	        return p.read_text().strip()
   578	    68	    47	    except OSError:
   579	    69	    48	        return None
   580	    70	    49	
   581	    71	    50	
   582	    72	    51	def preflight(gpu: str) -> dict:
   583	    73	    52	    dev = Path("/sys/bus/pci/devices") / gpu
   584	    74	    53	    checks: dict[str, object] = {}
   585	    75	    54	    problems: list[str] = []
   586	    76	    55	    grp = dev / "iommu_group/devices"
   587	    77	    56	    members = sorted(p.name for p in grp.iterdir()) if grp.exists() else []
   588	    78	    57	    checks["iommu_group"] = members
   589	    79	    58	    funcs = {}
   590	    80	    59	    for m in members:
   591	    81	    60	        d = Path("/sys/bus/pci/devices") / m
   592	    82	    61	        drv = d / "driver"
   593	    83	    62	        funcs[m] = {
   594	    84	    63	            "id": f"{rd(d / 'vendor')}:{rd(d / 'device')}",
   595	    85	    64	            "class": rd(d / "class"),
   596	    86	    65	            "driver": drv.resolve().name if drv.exists() else None,
   597	    87	    66	        }
   598	    88	    67	    checks["functions"] = funcs
   599	    89	    68	    if {m: f["id"] for m, f in funcs.items()} != EXPECTED_GROUP:
   600	    90	    69	        problems.append(f"IOMMU group is not exactly {EXPECTED_GROUP}: {members}")
   601	    91	    70	    # BAR sizes: the guest's 64-bit PCI hole must hold BAR1 (and BAR3).
   602	    92	    71	    bars = []
   603	    93	    72	    res = rd(dev / "resource") or ""
   604	    94	    73	    for i, line in enumerate(res.splitlines()[:6]):
   605	    95	    74	        start, end, flags = (int(x, 16) for x in line.split())
   606	    96	    75	        if start:
   607	    97	    76	            bars.append({"bar": i, "start": hex(start), "size": end - start + 1, "flags": hex(flags)})
   608	    98	    77	    checks["bars"] = bars
   609	    99	    78	    # BAR0: 32-bit non-prefetchable registers (>= 16 MiB); a distinct 64-bit prefetchable
   610	   100	    79	    # FB BAR of >= 1 GiB (IORESOURCE_MEM 0x200, _PREFETCH 0x2000, _MEM_64 0x100000).
   611	   101	    80	    by = {b["bar"]: b for b in bars}
   612	   102	    81	    b0, b1 = by.get(0), by.get(1)
   613	   103	    82	    # IORESOURCE_DISABLED 0x10000000, IORESOURCE_UNSET 0x20000000: not usable.
   614	   104	    83	    bad = 0x30000000
   615	   105	    84	    if (not b0 or b0["size"] < 16 << 20 or int(b0["flags"], 16) & 0x2000
   616	   106	    85	            or not int(b0["flags"], 16) & 0x200 or int(b0["flags"], 16) & bad):  # IORESOURCE_MEM
   617	   107	    86	        problems.append("BAR0 is not a >=16 MiB non-prefetchable memory BAR")
   618	   108	    87	    if b1 and int(b1["flags"], 16) & bad:
   619	   109	    88	        problems.append("BAR1 is disabled or unassigned")
   620	   110	    89	    if not b1 or b1["size"] < 1 << 30 or (int(b1["flags"], 16) & 0x102200) != 0x102200:
   621	   111	    90	        problems.append("BAR1 is not a >=1 GiB 64-bit prefetchable FB BAR")
   622	   112	    91	    sub = f"{rd(dev / 'subsystem_vendor')}:{rd(dev / 'subsystem_device')}"
   623	   113	    92	    checks["subsystem"] = sub
   624	   114	    93	    if sub != "0x10de:0x204b":
   625	   115	    94	        problems.append(f"subsystem {sub} is not the recorded 10de:204b")
   626	   116	    95	    hole = 1 << 37  # 128 GiB
   627	   117	    96	    need = sum(b["size"] for b in bars if int(b["flags"], 16) & 0x00100000)  # IORESOURCE_MEM_64
   628	   118	    97	    while hole < 2 * need:
   629	   119	    98	        hole <<= 1
   630	   120	    99	    checks["pci_hole64_bytes"] = hole
   631	   121	   100	    # Guest pieces.
   632	   122	   101	    kver = os.uname().release
   633	   123	   102	    vmlinuz = ROOT / "target/vm/vmlinuz"
   634	   124	   103	    vm_ok = vmlinuz.is_file() and vmlinuz.stat().st_size > 0
   635	   125	   104	    if vm_ok:
   636	   126	   105	        out = subprocess.run(["file", "-b", str(vmlinuz)], capture_output=True, text=True).stdout
   637	   127	   106	        vm_ok = f"version {kver} " in out
   638	   128	   107	    checks["guest_kernel"] = {"path": str(vmlinuz), "ok": vm_ok}
   639	   129	   108	    if not vm_ok:
   640	   130	   109	        problems.append(f"target/vm/vmlinuz missing or not {kver}")
   641	   131	   110	    # The guest archive (tools/blackwell/build_gb202_initramfs.sh) carries the module and
   642	   132	   111	    # the firmware itself; no 9p mounts are used.
   643	   133	   112	    built = rd(ROOT / "target/vm-gb202/module.sha256")
   644	   134	   113	    checks["archive"] = {"path": str(ARCHIVE), "exists": ARCHIVE.is_file(),
   645	   135	   114	                         "module_sha256": built, "level": rd(ROOT / "target/vm-gb202/level")}
   646	   136	   115	    if not ARCHIVE.is_file() or not built:
   647	   137	   116	        problems.append("GB202 guest archive missing (run tools/blackwell/build_gb202_initramfs.sh)")
   648	   138	   117	    ko = ROOT / "kernel-open/nvidia_rs.ko"
   649	   139	   118	    checks["module"] = {"path": str(ko), "sha256": sha256(ko)}
   650	   140	   119	    if built and checks["module"]["sha256"] != built:
   651	   141	   120	        problems.append("archive module differs from kernel-open/nvidia_rs.ko (rebuild the archive)")
   652	   142	   121	    if ARCHIVE.is_file():
   653	   143	   122	        # What the guest will really load: hash the members inside the compressed archive.
   654	   144	   123	        def member_bytes(name: str) -> bytes | None:
   655	   145	   124	            r = subprocess.run(["bash", "-o", "pipefail", "-c",
   656	   146	   125	                                f"gzip -dc '{ARCHIVE}' | cpio -i --quiet --to-stdout '{name}'"],
   657	   147	   126	                               capture_output=True)
   658	   148	   127	            return r.stdout if r.returncode == 0 and r.stdout else None
   659	   149	   128	
   660	   150	   129	        def member(name: str) -> str | None:
   661	   151	   130	            b = member_bytes(name)
   662	   152	   131	            return hashlib.sha256(b).hexdigest() if b is not None else None
   663	   153	   132	        if subprocess.run(["gzip", "-t", str(ARCHIVE)]).returncode != 0:
   664	   154	   133	            problems.append("archive is truncated or corrupt")
   665	   155	   134	        inner_ko = member("nvidia_rs.ko")
   666	   156	   135	        inner_fw = member("lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
   667	   157	   136	        checks["archive"].update(inner_module=inner_ko, inner_firmware=inner_fw)
   668	   158	   137	        if inner_ko != built:
   669	   159	   138	            problems.append("module inside the archive differs from its recorded digest")
   670	   160	   139	        if inner_fw != rd(ROOT / "target/vm-gb202/firmware.sha256"):
   671	   161	   140	            problems.append("firmware inside the archive differs from its recorded digest")
   672	   162	   141	        if rd(ROOT / "target/vm-gb202/gate") != "1":
   673	   163	   142	            problems.append("archived module is not a gate-enabled build")
   674	   164	   143	        try:
   675	   165	   144	            report = json.loads(rd(ROOT / "target/vm-gb202/audit-report.json") or "{}")
   676	   166	   145	        except ValueError:
   677	   167	   146	            report = {}
   678	   168	   147	        checks["archive"]["audited_module"] = report.get("module_sha256")
   679	   169	   148	        # The audit must have passed for the very module inside the archive.
   680	   170	   149	        if report.get("passed") is not True or not inner_ko or report.get("module_sha256") != inner_ko:
   681	   171	   150	            problems.append("no passing tools/check_kernel_module.py audit of the archived module")
   682	   172	   151	        init = member_bytes("init") or b""
   683	   173	   152	        # The level on the insmod line itself (1..8, not a prefix of a longer number).
   684	   174	   153	        m = re.search(rb"^elif insmod /nvidia_rs\.ko [^\n]*\bbringup=([1-8])(?![0-9])", init, re.M)
   685	   175	   154	        checks["archive"]["init_level"] = m.group(1).decode() if m else None
   686	   176	   155	    # The binary decides, not the source: the module carries NV_RS_R595_GB20X_GATE=<0|1>.
   687	   177	   156	    marker = subprocess.run(f"strings '{ko}' | grep -ao 'NV_RS_R595_GB20X_GATE=[01]' | head -1",
   688	   178	   157	                            shell=True, capture_output=True, text=True).stdout.strip()
   689	   179	   158	    checks["gate_in_module"] = marker or None
   690	   180	   159	    if marker != "NV_RS_R595_GB20X_GATE=1":
   691	   181	   160	        problems.append("kernel-open/nvidia_rs.ko is not a gate-enabled build")
   692	   182	   161	    checks["firmware"] = {"path": str(FW), "sha256": sha256(FW)}
   693	   183	   162	    if checks["firmware"]["sha256"] is None:
   694	   184	   163	        problems.append(f"{FW} missing")
   695	   185	   164	    checks["host_iommu_pt"] = "iommu=pt" in (rd(Path("/proc/cmdline")) or "")
   696	   186	   165	    return {"checks": checks, "problems": problems}
   697	   187	   166	
   698	   188	   167	
   699	   189	   168	def plan(gpu: str, pf: dict, level: int) -> list[str]:
   700	   190	   169	    if pf["problems"]:
   701	   191	   170	        # No executable handoff or launch steps while anything is unresolved.
   702	   192	   171	        return ["# NOT READY: resolve the problems above, rebuild the archive, rerun."]
   703	   193	   172	    hole = pf["checks"]["pci_hole64_bytes"] >> 30
   704	   194	   173	    fns = pf["checks"]["iommu_group"]
   705	   195	   174	    return [
   706	   196	   175	        "# Offline, before any handoff (no GPU access):",
   707	   197	   176	        "#   build with R595_GB20X_FSP_BOOT_ENABLED = true; python3 tools/check_kernel_module.py",
   708	   198	   177	        f"#   sh tools/blackwell/build_gb202_initramfs.sh kernel-open/nvidia_rs.ko {level}",
   709	   199	   178	        "#   rerun this preflight: it must print READY.",
   710	   200	   179	        "# 0. Operator + Muse: stop the desktop session on this GPU and every GPU job;",
   711	   201	   180	        "#    confirm nothing holds /dev/nvidia*; keep SSH access to the host.",
   712	   202	   181	        "# 1. Hand the whole IOMMU group to vfio-pci (both functions):",
   713	   203	   182	        *[f"echo {f} | sudo tee /sys/bus/pci/devices/{f}/driver/unbind; "
   714	   204	   183	          f"echo vfio-pci | sudo tee /sys/bus/pci/devices/{f}/driver_override; "
   715	   205	   184	          f"echo {f} | sudo tee /sys/bus/pci/drivers/vfio-pci/bind" for f in fns],
   716	   206	   185	        "# 2. One disposable guest, bounded from the host; serial and exit status are kept:",
   717	   207	   186	        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
   718	   208	   187	        f"-global q35-pcihost.pci-hole64-size={hole}G "
   719	   209	   188	        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
   720	   210	   189	        + " -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz "
   721	   211	   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
   722	   212	   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
   723	   213	   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
   724	   214	   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
   725	   215	   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
   726	   216	   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
   727	   217	   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
   728	   218	   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
   729	   219	   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
   730	   220	   199	        "#    return it to the stock driver.",
   731	   221	   200	    ]
   732	   222	   201	
   733	   223	   202	
   734	   224	   203	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
   735	   225	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
   736	   226	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
   737	   227	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
   738	   228	   207	                       r"START_UPTIME=[0-9]+\.[0-9]+|"
   739	   229	   208	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
   740	   230	   209	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
   741	   231	   210	
   742	   232	   211	
   743	   233	   212	def score(log: Path, rc_file: Path) -> int:
   744	   234	   213	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
   745	   235	   214	
   746	   236	   215	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
   747	   237	   216	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
   748	   238	   217	    record on the shared console; START, open result and PASS appear once each, in that
   749	   239	   218	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
   750	   240	   219	    records on one BDF between START and PASS."""
   751	   241	   220	    raw = log.read_text(errors="replace") if log.is_file() else ""
   752	   242	   221	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
   753	   243	   222	    problems = []
   754	   244	   223	    out: list[str] = []
   755	   245	   224	    i = 0
   756	   246	   225	    while i < len(lines):
   757	   247	   226	        l = lines[i]
   758	   248	   227	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
   759	   249	   228	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
   760	   250	   229	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
   761	   251	   230	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
   762	   252	   231	            out.append(m.group(2))
   763	   253	   232	            out.append(m.group(1) + lines[i + 1])
   764	   254	   233	            i += 2
   765	   255	   234	            continue
   766	   256	   235	        out.append(l)
   767	   257	   236	        i += 1
   768	   258	   237	    for n, l in enumerate(out):
   769	   259	   238	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
   770	   260	   239	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
   771	   261	   240	                and not MARKER_RE.fullmatch(l):
   772	   262	   241	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
   773	   263	   242	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
   774	   264	   243	
   775	   265	   244	    def where(prefix: str) -> list[int]:
   776	   266	   245	        return [n for n, l in marks if l.startswith(prefix)]
   777	   267	   246	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
   778	   268	   247	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
   779	   269	   248	    # Branches of /init that end the attempt without a pass.
   780	   270	   249	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
   781	   271	   250	        if where(term):
   782	   272	   251	            problems.append(f"guest reported {term}")
   783	   273	   252	    digests = where("GB202_R595_MODULE_SHA256=")
   784	   274	   253	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
   785	   275	   254	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
   786	   276	   255	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
   787	   277	   256	    elif not starts[0] < opens[0] < passes[0]:
   788	   278	   257	        problems.append("START, open result and PASS are not in that order")
   789	   279	   258	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
   790	   280	   259	        problems.append(f"open result {out[opens[0]]!r}")
   791	   281	   260	    digest_checked = False
   792	   282	   261	    if digests:
   793	   283	   262	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
   794	   284	   263	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
   795	   285	   264	            problems.append("module digest marker missing order or repeated")
   796	   286	   265	        elif out[digests[0]].split("=", 1)[1] != want_ko:
   797	   287	   266	            problems.append("guest loaded a module other than the archived one")
   798	   288	   267	        else:
   799	   289	   268	            digest_checked = True
   800	   290	   269	    if len(starts) == 1 and len(passes) == 1 and starts[0] < passes[0]:
   801	   291	   270	        notes = [NOTE_RE.fullmatch(l) for l in out[starts[0]:passes[0]]]
   802	   292	   271	        notes = [m for m in notes if m]
   803	   293	   272	
   804	   294	   273	        def ts(m):
   805	   295	   274	            return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
   806	   296	   275	
   807	   297	   276	        def bdf_ok(b):
   808	   298	   277	            d, bus, devfn = b.split(":")
   809	   299	   278	            dev, fn = devfn.split(".")
   810	   300	   279	            return int(dev, 16) < 32 and int(fn) < 8
   811	   301	   280	        # Freshness: with the guest's uptime at START (newer archives) every stage record
   812	   302	   281	        # must be newer than it; legacy logs must carry both the live console copy and the
   813	   303	   282	        # dmesg replay of a stage record after START.
   814	   304	   283	        up = where("GB202_R595_START_UPTIME=")
   815	   305	   284	        if len(up) > 1 or (up and not starts[0] < up[0] < (opens or [len(out)])[0]):
   816	   306	   285	            problems.append("START_UPTIME marker repeated or out of order")
   817	   307	   286	        t0 = float(out[up[0]].split("=", 1)[1]) if len(up) == 1 else None
   818	   308	   287	
   819	   309	   288	        def fresh(m):
   820	   310	   289	            if t0 is not None:
   821	   311	   290	                return ts(m) > t0
   822	   312	   291	            return sum(1 for x in notes if x.group(0) == m.group(0)) >= 2
   823	   313	   292	        notes_f = [m for m in notes if fresh(m)]
   824	   314	   293	        s3 = [m for m in notes_f if (m.group(2), m.group(3)) == ("47530001", "00000003")]
   825	   315	   294	        notes = notes_f
   826	   316	   295	        ok3 = any(bdf_ok(m3.group(1)) and any(
   827	   317	   296	            m2.group(1) == m3.group(1) and (m2.group(2), m2.group(3)) == ("47530001", "00000002")
   828	   318	   297	            and ts(m2) < ts(m3) for m2 in notes) for m3 in s3)
   829	   319	   298	        if not ok3:
   830	   320	   299	            problems.append("no stage-2 then (later timestamp) stage-3 nvidia_rs note on one valid "
   831	   321	   300	                            "BDF between START and PASS")
   832	   322	   301	    rc = rd(rc_file)
   833	   323	   302	    if rc != "0":
   834	   324	   303	        problems.append(f"QEMU rc {rc}")
   835	   325	   304	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
   836	   326	   305	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
   837	   327	   306	                      "module_digest_checked": digest_checked, "problems": problems,
   838	   328	   307	                      "notes": notes_all}, indent=2))
   839	   329	   308	    return 1 if problems else 0
   840	   330	   309	
   841	   331	   310	
   842	   332	   311	def main() -> int:
   843	   333	   312	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   844	   334	   313	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   845	   335	   314	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   846	   336	   315	    ap.add_argument("--gpu", default=GPU)
   847	   337	   316	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   848	   338	   317	    ap.add_argument("--json", action="store_true")
   849	   339	   318	    a = ap.parse_args()
   850	   340	   319	    if not 1 <= a.level <= 8:
   851	   341	   320	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   852	   342	   321	    pf = preflight(a.gpu)
   853	   343	   322	    # The archived /init decides the level the guest will use.
   854	   344	   323	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   855	   345	   324	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   856	   346	   325	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   857	   347	   326	    if a.json:
   858	   348	   327	        print(json.dumps(out, indent=2))
   859	   349	   328	    else:
   860	   350	   329	        print(json.dumps(pf, indent=2))
   861	   351	   330	        print("\n".join(out["plan"]))
   862	   352	   331	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   863	   353	   332	    return 0 if out["ready"] else 1
   864	   354	   333	
   865	   355	   334	
   866	   356	   335	if __name__ == "__main__":
   867	   357	   336	    raise SystemExit(main())
   868	   358	
   869	   359	 succeeded in 0ms:
   870	   360	     1	#!/usr/bin/env python3
   871	   361	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
   872	   362	     3	
   873	   363	     4	    python3 tools/blackwell/test_vfio_score.py
   874	   364	     5	
   875	   365	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
   876	   366	     7	"""
   877	   367	     8	from __future__ import annotations
   878	   368	     9	
   879	   369	    10	import json
   880	   370	    11	import subprocess
   881	   371	    12	import sys
   882	   372	    13	import tempfile
   883	   373	    14	from pathlib import Path
   884	   374	    15	
   885	   375	    16	ROOT = Path(__file__).resolve().parents[2]
   886	   376	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
   887	   377	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
   888	   378	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   889	   379	    20	
   890	   380	    21	
   891	   381	    22	def verdict(text: str, rc: str = "0") -> str:
   892	   382	    23	    with tempfile.TemporaryDirectory() as d:
   893	   383	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
   894	   384	    25	        log.write_text(text)
   895	   385	    26	        rcf.write_text(rc + "\n")
   896	   386	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
   897	   387	    28	                             capture_output=True, text=True).stdout
   898	   388	    29	        return json.loads(out)["verdict"]
   899	   389	    30	
   900	   390	    31	
   901	   391	    32	def stale_stages(base: str) -> str:
   902	   392	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
   903	   393	    34	    lines = base.split("\n")
   904	   394	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
   905	   395	    36	    moved = []
   906	   396	    37	    for stage in ("00000002", "00000003"):
   907	   397	    38	        for k in range(start + 1, len(lines)):
   908	   398	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
   909	   399	    40	                moved.append(lines.pop(k))
   910	   400	    41	                break
   911	   401	    42	    return "\n".join(lines[:start] + moved + lines[start:])
   912	   402	    43	
   913	   403	    44	
   914	   404	    45	def main() -> int:
   915	   405	    46	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
   916	   406	    47	    assert base.count(SPLIT) == 1
   917	   407	    48	    cases = {
   918	   408	    49	        "attempt 4 as captured": (base, "PASS"),
   919	   409	    50	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
   920	   410	    51	        "FAIL appended to the splitting printk": (
   921	   411	    52	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   922	   412	    53	        "FAIL behind a stray prefix": (
   923	   413	    54	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   924	   414	    55	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
   925	   415	    56	            "FAIL"),
   926	   416	    57	        "second open result split after GB202_": (
   927	   417	    58	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   928	   418	    59	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   929	   419	    60	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   930	   420	    61	        "open and PASS before START": (
   931	   421	    62	            base.replace("GB202_R595_ATTEMPT_START level=1",
   932	   422	    63	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
   933	   423	    64	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
   934	   424	    65	        "stage notes quoted by another driver": (
   935	   425	    66	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
   936	   426	    67	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
   937	   427	    68	            "FAIL"),
   938	   428	    69	        "contradictory module digests": (
   939	   429	    70	            base.replace("GB202_R595_ATTEMPT_START level=1",
   940	   430	    71	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
   941	   431	    72	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
   942	   432	    73	        "FAIL split after G": (
   943	   433	    74	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
   944	   434	    75	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   945	   435	    76	        "FAIL split after GB20": (
   946	   436	    77	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
   947	   437	    78	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
   948	   438	    79	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   949	   439	    80	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   950	   440	    81	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   951	   441	    82	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   952	   442	    83	        "stage records moved before START (replay only after)": (
   953	   443	    84	            stale_stages(base), "FAIL"),
   954	   444	    85	        "full-width domain digits in the BDF": (
   955	   445	    86	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
   956	   446	    87	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
   957	   447	    88	    }
   958	   448	    89	    bad = 0
   959	   449	    90	    for name, case in cases.items():
   960	   450	    91	        text, want = case[0], case[1]
   961	   451	    92	        got = verdict(text, case[2] if len(case) > 2 else "0")
   962	   452	    93	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
   963	   453	    94	        bad += got != want
   964	   454	    95	    return 1 if bad else 0
   965	   455	    96	
   966	   456	    97	
   967	   457	    98	if __name__ == "__main__":
   968	   458	    99	    sys.exit(main())
   969	   459	
   970	   460	exec
   971	   461	/bin/bash -lc 'nl -ba reports/codex-review-r595-round34.md' in /mnt/6tb/nvdriver
   972	   462	exec
   973	   463	/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh' in /mnt/6tb/nvdriver
   974	   464	 succeeded in 0ms:
   975	   465	     1	#!/bin/sh
   976	   466	     2	# Builds the disposable-guest initramfs for ONE R595 GSP boot attempt on GB202
   977	   467	     3	# (tools/blackwell/vfio_gb202_plan.py). Offline: touches no GPU, binds nothing.
   978	   468	     4	#
   979	   469	     5	#   build_gb202_initramfs.sh <gate-enabled nvidia_rs.ko> [bringup level 1..8]
   980	   470	     6	#
   981	   471	     7	# The guest loads the module for the single 10de:2bb1 function it sees, opens its node
   982	   472	     8	# exactly once, prints every 4753xxxx bring-up note and one verdict line, and powers off:
   983	   473	     9	#   GB202_R595_ATTEMPT_PASS   only for note 47530001 00000003 (INIT_DONE, unload, HALTED)
   984	   474	    10	#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
   985	   475	    11	set -eu
   986	   476	    12	ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
   987	   477	    13	KO=${1:?usage: $0 <gate-enabled nvidia_rs.ko> [level]}
   988	   478	    14	LEVEL=${2:-1}
   989	   479	    15	case "$LEVEL" in [1-8]) ;; *) echo "ERROR: level must be 1..8" >&2; exit 1 ;; esac
   990	   480	    16	OUT="$ROOT/target/vm-gb202"
   991	   481	    17	FS="$OUT/root"
   992	   482	    18	FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
   993	   483	    19	KREL=$(uname -r)
   994	   484	    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
   995	   485	    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
   996	   486	    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
   997	   487	    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
   998	   488	    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
   999	   489	    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
  1000	   490	    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
  1001	   491	    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
  1002	   492	    28	    exit 1
  1003	   493	    29	fi
  1004	   494	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
  1005	   495	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
  1006	   496	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  1007	   497	    33	cp "$KO" "$FS/nvidia_rs.ko"
  1008	   498	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  1009	   499	    35	cat > "$FS/init" <<INIT
  1010	   500	    36	#!/bin/busybox sh
  1011	   501	    37	/bin/busybox --install -s /bin
  1012	   502	    38	mount -t proc proc /proc
  1013	   503	    39	mount -t sysfs sysfs /sys
  1014	   504	    40	mount -t devtmpfs devtmpfs /dev
  1015	   505	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  1016	   506	    42	# The bring-up notes still reach the log through the dmesg replay below.
  1017	   507	    43	dmesg -n 1
  1018	   508	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  1019	   509	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  1020	   510	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  1021	   511	    47	# Freshness boundary for the scorer: kernel records of this attempt are newer than this.
  1022	   512	    48	echo GB202_R595_START_UPTIME=\$(cut -d' ' -f1 /proc/uptime)
  1023	   513	    49	verdict=FAIL
  1024	   514	    50	bdf=""
  1025	   515	    51	for d in /sys/bus/pci/devices/*; do
  1026	   516	    52	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  1027	   517	    53	done
  1028	   518	    54	if [ -z "\$bdf" ]; then
  1029	   519	    55	    echo GB202_R595_NO_GPU
  1030	   520	    56	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  1031	   521	    57	    node=/dev/nvidia-rs-\$bdf
  1032	   522	    58	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  1033	   523	    59	    if [ -c \$node ]; then
  1034	   524	    60	        # The single first-open; its result is reported, never retried.
  1035	   525	    61	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  1036	   526	    62	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  1037	   527	    63	        echo GB202_R595_CONFIG_BEGIN
  1038	   528	    64	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  1039	   529	    65	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  1040	   530	    66	        echo GB202_R595_CONFIG_END
  1041	   531	    67	        dmesg | grep "bringup note 4753" || true
  1042	   532	    68	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  1043	   533	    69	        # Literal match (-F): the BDF's dots are not wildcards.
  1044	   534	    70	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  1045	   535	    71	            verdict=PASS
  1046	   536	    72	        fi
  1047	   537	    73	    else
  1048	   538	    74	        echo GB202_R595_NO_NODE
  1049	   539	    75	        dmesg | grep "bringup note 4753" || true
  1050	   540	    76	    fi
  1051	   541	    77	else
  1052	   542	    78	    echo GB202_R595_INSMOD_FAIL
  1053	   543	    79	fi
  1054	   544	    80	echo GB202_R595_ATTEMPT_\$verdict
  1055	   545	    81	sync
  1056	   546	    82	poweroff -f
  1057	   547	    83	INIT
  1058	   548	    84	chmod +x "$FS/init"
  1059	   549	    85	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  1060	   550	    86	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  1061	   551	    87	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  1062	   552	    88	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  1063	   553	    89	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  1064	   554	    90	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  1065	   555	    91	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  1066	   556	    92	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  1067	   557	    93	echo "${GATE:-0}" > "$OUT/gate"
  1068	   558	    94	echo "$LEVEL" > "$OUT/level"
  1069	   559	    95	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
  1070	   560	    96	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
  1071	   561	    97	# tracked copy in reports/ is restored afterwards (the gate owns that file).
  1072	   562	    98	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
  1073	   563	    99	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
  1074	   564	   100	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
  1075	   565	   101	    # there (committed or locally edited) and put it back afterwards.
  1076	   566	   102	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
  1077	   567	   103	    SAVED="$OUT/report.saved"
  1078	   568	   104	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
  1079	   569	   105	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
  1080	   570	   106	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
  1081	   571	   107	        cp "$REPORT" "$OUT/audit-report.json"
  1082	   572	   108	    fi
  1083	   573	   109	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
  1084	   574	   110	fi
  1085	   575	   111	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
  1086	   576	   112	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"
  1087	   577	
  1088	   578	 succeeded in 0ms:
  1089	   579	     1	Reading additional input from stdin...
  1090	   580	     2	OpenAI Codex v0.171.0-alpha.13.2
  1091	   581	     3	--------
  1092	   582	     4	workdir: /mnt/6tb/nvdriver
  1093	   583	     5	model: gpt-6.2-astra
  1094	   584	     6	provider: openai
  1095	   585	     7	approval: never
  1096	   586	     8	sandbox: read-only
  1097	   587	     9	reasoning effort: high
  1098	   588	    10	reasoning summaries: none
  1099	   589	    11	session id: 01a23f79-89c9-7f72-a39f-b8ef8ee4dd47
  1100	   590	    12	--------
  1101	   591	    13	user
  1102	   592	    14	Adversarial review, round 34, narrow. Round 33 (reports/codex-review-r595-round33.md) was OPEN. Verify only: (1) tools/blackwell/vfio_gb202_plan.py score(): repair requires a full GB202_R595_ prefix and a non-empty remainder; any line containing GB202, R595, or a G..GB202_ prefix directly before a printk timestamp that is not an exact marker fails; NO_GPU/NO_NODE/INSMOD_FAIL fail; stage-2 timestamp < stage-3 timestamp on one valid BDF between START and PASS. tools/blackwell/test_vfio_score.py has 12 fixtures. Try again to construct a FAIL that scores PASS. tools/blackwell/build_gb202_initramfs.sh now sets dmesg -n 1. (2) kernel-open/nvidia/pci_adapter.c nv_rs_pci_wait_no_pending now uses a ktime monotonic deadline and fails a clear observed after expiry; src/nvidia/kernel/pci_mock.h stubs. (3) reports/blackwell-gb202-r595-attempt-4-analysis.md now states the DMA drain argument as conditional (TC0, HDA unbound, no ATS/PRI in a 256-byte guest config space) rather than general. Is that conditional statement accurate for this setup? Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.
  1103	   593	    15	codex
  1104	   594	    16	I’ll inspect the scorer, deadline, and DMA claim, then run the scorer fixtures and probe for a false PASS in memory. I’ll keep the review read-only.
  1105	   595	    17	exec
  1106	   596	    18	/bin/bash -lc "rg -n 'def score|GB202|timestamp|BDF|START|PASS|repair' tools/blackwell/vfio_gb202_plan.py" in /mnt/6tb/nvdriver
  1107	   597	    19	 exited 127 in 0ms:
  1108	   598	    20	/bin/bash: line 1: rg: command not found
  1109	   599	    21	
  1110	   600	    22	exec
  1111	   601	    23	/bin/bash -lc "rg -n 'nv_rs_pci_wait_no_pending|ktime|PENDING' kernel-open/nvidia/pci_adapter.c src/nvidia/kernel/pci_mock.h; rg -n 'dmesg|GB202_R595_' tools/blackwell/build_gb202_initramfs.sh" in /mnt/6tb/nvdriver
  1112	   602	    24	 exited 127 in 0ms:
  1113	   603	    25	/bin/bash: line 1: rg: command not found
  1114	   604	    26	/bin/bash: line 1: rg: command not found
  1115	   605	    27	
  1116	   606	    28	exec
  1117	   607	    29	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
  1118	   608	    30	 succeeded in 0ms:
  1119	   609	    31	     1	#!/usr/bin/env python3
  1120	   610	    32	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
  1121	   611	    33	     3	
  1122	   612	    34	     4	    python3 tools/blackwell/test_vfio_score.py
  1123	   613	    35	     5	
  1124	   614	    36	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
  1125	   615	    37	     7	"""
  1126	   616	    38	     8	from __future__ import annotations
  1127	   617	    39	     9	
  1128	   618	    40	    10	import json
  1129	   619	    41	    11	import subprocess
  1130	   620	    42	    12	import sys
  1131	   621	    43	    13	import tempfile
  1132	   622	    44	    14	from pathlib import Path
  1133	   623	    45	    15	
  1134	   624	    46	    16	ROOT = Path(__file__).resolve().parents[2]
  1135	   625	    47	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
  1136	   626	    48	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
  1137	   627	    49	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  1138	   628	    50	    20	
  1139	   629	    51	    21	
  1140	   630	    52	    22	def verdict(text: str, rc: str = "0") -> str:
  1141	   631	    53	    23	    with tempfile.TemporaryDirectory() as d:
  1142	   632	    54	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
  1143	   633	    55	    25	        log.write_text(text)
  1144	   634	    56	    26	        rcf.write_text(rc + "\n")
  1145	   635	    57	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
  1146	   636	    58	    28	                             capture_output=True, text=True).stdout
  1147	   637	    59	    29	        return json.loads(out)["verdict"]
  1148	   638	    60	    30	
  1149	   639	    61	    31	
  1150	   640	    62	    32	def main() -> int:
  1151	   641	    63	    33	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
  1152	   642	    64	    34	    assert base.count(SPLIT) == 1
  1153	   643	    65	    35	    cases = {
  1154	   644	    66	    36	        "attempt 4 as captured": (base, "PASS"),
  1155	   645	    67	    37	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
  1156	   646	    68	    38	        "FAIL appended to the splitting printk": (
  1157	   647	    69	    39	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  1158	   648	    70	    40	        "FAIL behind a stray prefix": (
  1159	   649	    71	    41	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  1160	   650	    72	    42	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
  1161	   651	    73	    43	            "FAIL"),
  1162	   652	    74	    44	        "second open result split after GB202_": (
  1163	   653	    75	    45	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  1164	   654	    76	    46	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  1165	   655	    77	    47	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  1166	   656	    78	    48	        "open and PASS before START": (
  1167	   657	    79	    49	            base.replace("GB202_R595_ATTEMPT_START level=1",
  1168	   658	    80	    50	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
  1169	   659	    81	    51	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
  1170	   660	    82	    52	        "stage notes quoted by another driver": (
  1171	   661	    83	    53	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
  1172	   662	    84	    54	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
  1173	   663	    85	    55	            "FAIL"),
  1174	   664	    86	    56	        "contradictory module digests": (
  1175	   665	    87	    57	            base.replace("GB202_R595_ATTEMPT_START level=1",
  1176	   666	    88	    58	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
  1177	   667	    89	    59	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
  1178	   668	    90	    60	        "FAIL split after G": (
  1179	   669	    91	    61	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
  1180	   670	    92	    62	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  1181	   671	    93	    63	        "FAIL split after GB20": (
  1182	   672	    94	    64	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
  1183	   673	    95	    65	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
  1184	   674	    96	    66	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  1185	   675	    97	    67	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  1186	   676	    98	    68	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  1187	   677	    99	    69	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  1188	   678	   100	    70	    }
  1189	   679	   101	    71	    bad = 0
  1190	   680	   102	    72	    for name, case in cases.items():
  1191	   681	   103	    73	        text, want = case[0], case[1]
  1192	   682	   104	    74	        got = verdict(text, case[2] if len(case) > 2 else "0")
  1193	   683	   105	    75	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
  1194	   684	   106	    76	        bad += got != want
  1195	   685	   107	    77	    return 1 if bad else 0
  1196	   686	   108	    78	
  1197	   687	   109	    79	
  1198	   688	   110	    80	if __name__ == "__main__":
  1199	   689	   111	    81	    sys.exit(main())
  1200	   690	   112	
  1201	   691	   113	exec
  1202	   692	   114	/bin/bash -lc "grep -nE 'GB202_|47530001|config space|00:04.0|ATS|PRI' reports/blackwell-gb202-r595-attempt-4-serial.log | tail -55" in /mnt/6tb/nvdriver
  1203	   693	   115	 succeeded in 0ms:
  1204	   694	   116	261:[    0.182170] pci 0000:00:04.0: [10de:22e8] type 00 class 0x040300 PCIe Root Complex Integrated Endpoint
  1205	   695	   117	262:[    0.182796] pci 0000:00:04.0: BAR 0 [mem 0xfc154000-0xfc157fff]
  1206	   696	   118	340:[    0.303502] pci 0000:00:04.0: extending delay after power-on from D3hot to 20 msec
  1207	   697	   119	439:GB202_R595_ATTEMPT_START level=1
  1208	   698	   120	446:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  1209	   699	   121	452:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  1210	   700	   122	459:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  1211	   701	   123	460:GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  1212	   702	   124	462:GB202_R595_CONFIG_BEGIN
  1213	   703	   125	476:GB202_R595_CONFIG_END
  1214	   704	   126	478:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  1215	   705	   127	484:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  1216	   706	   128	491:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  1217	   707	   129	493:GB202_R595_ATTEMPT_PASS
  1218	   708	   130	
  1219	   709	   131	exec
  1220	   710	   132	/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '190,330p'" in /mnt/6tb/nvdriver
  1221	   711	   133	 succeeded in 0ms:
  1222	   712	   134	   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
  1223	   713	   135	   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
  1224	   714	   136	   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
  1225	   715	   137	   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
  1226	   716	   138	   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
  1227	   717	   139	   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
  1228	   718	   140	   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
  1229	   719	   141	   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
  1230	   720	   142	   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
  1231	   721	   143	   199	        "#    return it to the stock driver.",
  1232	   722	   144	   200	    ]
  1233	   723	   145	   201	
  1234	   724	   146	   202	
  1235	   725	   147	   203	NOTE_RE = re.compile(r"\[\s*\d+\.\d+\] nvidia_rs (\d{4}:[0-9a-f]{2}:[0-9a-f]{2}\.\d): "
  1236	   726	   148	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})")
  1237	   727	   149	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
  1238	   728	   150	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
  1239	   729	   151	   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
  1240	   730	   152	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)")
  1241	   731	   153	   209	
  1242	   732	   154	   210	
  1243	   733	   155	   211	def score(log: Path, rc_file: Path) -> int:
  1244	   734	   156	   212	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
  1245	   735	   157	   213	
  1246	   736	   158	   214	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
  1247	   737	   159	   215	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
  1248	   738	   160	   216	    record on the shared console; START, open result and PASS appear once each, in that
  1249	   739	   161	   217	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
  1250	   740	   162	   218	    records on one BDF between START and PASS."""
  1251	   741	   163	   219	    raw = log.read_text(errors="replace") if log.is_file() else ""
  1252	   742	   164	   220	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
  1253	   743	   165	   221	    problems = []
  1254	   744	   166	   222	    out: list[str] = []
  1255	   745	   167	   223	    i = 0
  1256	   746	   168	   224	    while i < len(lines):
  1257	   747	   169	   225	        l = lines[i]
  1258	   748	   170	   226	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
  1259	   749	   171	   227	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
  1260	   750	   172	   228	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
  1261	   751	   173	   229	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
  1262	   752	   174	   230	            out.append(m.group(2))
  1263	   753	   175	   231	            out.append(m.group(1) + lines[i + 1])
  1264	   754	   176	   232	            i += 2
  1265	   755	   177	   233	            continue
  1266	   756	   178	   234	        out.append(l)
  1267	   757	   179	   235	        i += 1
  1268	   758	   180	   236	    for n, l in enumerate(out):
  1269	   759	   181	   237	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
  1270	   760	   182	   238	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
  1271	   761	   183	   239	                and not MARKER_RE.fullmatch(l):
  1272	   762	   184	   240	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
  1273	   763	   185	   241	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
  1274	   764	   186	   242	
  1275	   765	   187	   243	    def where(prefix: str) -> list[int]:
  1276	   766	   188	   244	        return [n for n, l in marks if l.startswith(prefix)]
  1277	   767	   189	   245	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
  1278	   768	   190	   246	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
  1279	   769	   191	   247	    # Branches of /init that end the attempt without a pass.
  1280	   770	   192	   248	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
  1281	   771	   193	   249	        if where(term):
  1282	   772	   194	   250	            problems.append(f"guest reported {term}")
  1283	   773	   195	   251	    digests = where("GB202_R595_MODULE_SHA256=")
  1284	   774	   196	   252	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
  1285	   775	   197	   253	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
  1286	   776	   198	   254	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
  1287	   777	   199	   255	    elif not starts[0] < opens[0] < passes[0]:
  1288	   778	   200	   256	        problems.append("START, open result and PASS are not in that order")
  1289	   779	   201	   257	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
  1290	   780	   202	   258	        problems.append(f"open result {out[opens[0]]!r}")
  1291	   781	   203	   259	    digest_checked = False
  1292	   782	   204	   260	    if digests:
  1293	   783	   205	   261	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
  1294	   784	   206	   262	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
  1295	   785	   207	   263	            problems.append("module digest marker missing order or repeated")
  1296	   786	   208	   264	        elif out[digests[0]].split("=", 1)[1] != want_ko:
  1297	   787	   209	   265	            problems.append("guest loaded a module other than the archived one")
  1298	   788	   210	   266	        else:
  1299	   789	   211	   267	            digest_checked = True
  1300	   790	   212	   268	    if len(starts) == 1 and len(passes) == 1 and starts[0] < passes[0]:
  1301	   791	   213	   269	        notes = [NOTE_RE.fullmatch(l) for l in out[starts[0]:passes[0]]]
  1302	   792	   214	   270	        notes = [m for m in notes if m]
  1303	   793	   215	   271	
  1304	   794	   216	   272	        def ts(m):
  1305	   795	   217	   273	            return float(re.match(r"\[\s*([\d.]+)\]", m.group(0)).group(1))
  1306	   796	   218	   274	
  1307	   797	   219	   275	        def bdf_ok(b):
  1308	   798	   220	   276	            d, bus, devfn = b.split(":")
  1309	   799	   221	   277	            dev, fn = devfn.split(".")
  1310	   800	   222	   278	            return int(dev, 16) < 32 and int(fn) < 8
  1311	   801	   223	   279	        s3 = [m for m in notes if (m.group(2), m.group(3)) == ("47530001", "00000003")]
  1312	   802	   224	   280	        ok3 = any(bdf_ok(m3.group(1)) and any(
  1313	   803	   225	   281	            m2.group(1) == m3.group(1) and (m2.group(2), m2.group(3)) == ("47530001", "00000002")
  1314	   804	   226	   282	            and ts(m2) < ts(m3) for m2 in notes) for m3 in s3)
  1315	   805	   227	   283	        if not ok3:
  1316	   806	   228	   284	            problems.append("no stage-2 then (later timestamp) stage-3 nvidia_rs note on one valid "
  1317	   807	   229	   285	                            "BDF between START and PASS")
  1318	   808	   230	   286	    rc = rd(rc_file)
  1319	   809	   231	   287	    if rc != "0":
  1320	   810	   232	   288	        problems.append(f"QEMU rc {rc}")
  1321	   811	   233	   289	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
  1322	   812	   234	   290	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
  1323	   813	   235	   291	                      "module_digest_checked": digest_checked, "problems": problems,
  1324	   814	   236	   292	                      "notes": notes_all}, indent=2))
  1325	   815	   237	   293	    return 1 if problems else 0
  1326	   816	   238	   294	
  1327	   817	   239	   295	
  1328	   818	   240	   296	def main() -> int:
  1329	   819	   241	   297	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
  1330	   820	   242	   298	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
  1331	   821	   243	   299	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
  1332	   822	   244	   300	    ap.add_argument("--gpu", default=GPU)
  1333	   823	   245	   301	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
  1334	   824	   246	   302	    ap.add_argument("--json", action="store_true")
  1335	   825	   247	   303	    a = ap.parse_args()
  1336	   826	   248	   304	    if not 1 <= a.level <= 8:
  1337	   827	   249	   305	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
  1338	   828	   250	   306	    pf = preflight(a.gpu)
  1339	   829	   251	   307	    # The archived /init decides the level the guest will use.
  1340	   830	   252	   308	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
  1341	   831	   253	   309	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
  1342	   832	   254	   310	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
  1343	   833	   255	   311	    if a.json:
  1344	   834	   256	   312	        print(json.dumps(out, indent=2))
  1345	   835	   257	   313	    else:
  1346	   836	   258	   314	        print(json.dumps(pf, indent=2))
  1347	   837	   259	   315	        print("\n".join(out["plan"]))
  1348	   838	   260	   316	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
  1349	   839	   261	   317	    return 0 if out["ready"] else 1
  1350	   840	   262	   318	
  1351	   841	   263	   319	
  1352	   842	   264	   320	if __name__ == "__main__":
  1353	   843	   265	   321	    raise SystemExit(main())
  1354	   844	   266	
  1355	   845	   267	exec
  1356	   846	   268	/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | tail -90; nl -ba run-attempt.sh | head -15' in /mnt/6tb/nvdriver
  1357	   847	   269	 succeeded in 0ms:
  1358	   848	   270	    43	Attempts 2 and 3 reached GSP-RM, which answered INIT_DONE with `0x40` (`NV_ERR_INVALID_STATE`).
  1359	   849	   271	    44	Attempt 1 most likely failed the same way: the strict header check it still had threw the reply
  1360	   850	   272	    45	away.
  1361	   851	   273	    46	
  1362	   852	   274	    47	- **Stock.** Kernel RM, as a GSP client, programs `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`
  1363	   853	   275	    48	  (0x8a1d58/5c) in `kmemsysConstructEngine`, before GSP boots
  1364	   854	   276	    49	  (`kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`).
  1365	   855	   277	    50	- **GSP-RM.** It only asserts the pair, in `kmemsysStatePreLoad` →
  1366	   856	   278	    51	  `kmemsysAssertSysmemFlushBufferValid_GB10B`. A zero/zero pair returns `NV_ERR_INVALID_STATE`.
  1367	   857	   279	    52	- **Ours.** We never programmed it. Attempt 4 adds this, plus one extra page allocation that
  1368	   858	   280	    53	  slightly changes the DMA layout, and the failure disappeared.
  1369	   859	   281	    54	
  1370	   860	   282	    55	Codex round 31 confirmed the PASS but qualified the attribution. Attempts 2 and 3 never recorded
  1371	   861	   283	    56	the flush pair or the failing firmware call site, so this is correlation backed by stock source,
  1372	   862	   284	    57	not a firmware-side trace. A controlled run would prove causation: the same build with only the
  1373	   863	   285	    58	flush programming disabled, with allocation and layout held fixed. Nothing else changed between
  1374	   864	   286	    59	the failing and passing builds.
  1375	   865	   287	    60	
  1376	   866	   288	    61	The earlier `GspSystemInfo` fixes from the oracle run were real divergences from stock and stay
  1377	   867	   289	    62	in. They were not this failure.
  1378	   868	   290	    63	
  1379	   869	   291	    64	## Scorer fix
  1380	   870	   292	    65	
  1381	   871	   293	    66	The serial console is shared, so a kernel message landed in the middle of the guest's open-result
  1382	   872	   294	    67	line:
  1383	   873	   295	    68	
  1384	   874	   296	    69	    GB202_R595_OPEN_[    4.936387] nvidia_rs ...: bringup note 47530007 00000000
  1385	   875	   297	    70	    RC=0
  1386	   876	   298	    71	
  1387	   877	   299	    72	The first `--score` therefore said FAIL. `vfio_gb202_plan.py --score` now:
  1388	   878	   300	    73	- normalises CR/LF;
  1389	   879	   301	    74	- removes a kernel message that starts mid-line, which rejoins the guest line.
  1390	   880	   302	    75	
  1391	   881	   303	    76	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
  1392	   882	   304	    77	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
  1393	   883	   305	    78	
  1394	   884	   306	    79	## Teardown hardening after the PASS (Codex round 31)
  1395	   885	   307	    80	
  1396	   886	   308	    81	- **Scorer.** The rejoin is now limited to a line that starts with a guest marker fragment. Every
  1397	   887	   309	    82	  marker is counted wherever it appears: exactly one START, open result, PASS, and no FAIL. The
  1398	   888	   310	    83	  stage-3 note must come from `nvidia_rs` on the same BDF as the stage-2 note before it. Newer
  1399	   889	   311	    84	  archives print the loaded module's digest, which is checked against the archived one.
  1400	   890	   312	    85	  Adversarial fixtures (a FAIL behind a stray prefix, a second open result) now score FAIL.
  1401	   891	   313	    86	- **DMA.** On every Release, the teardown now runs in this order:
  1402	   892	   314	    87	  1. Clear bus mastering, verified by config readback. A failure parks (`dead0004`).
  1403	   893	   315	    88	  2. Wait, against a monotonic 100 ms deadline, until Device Status Transactions Pending
  1404	   894	   316	    89	     (GB20x config 0x68 bit 21) is clear. Otherwise park (`dead0007`).
  1405	   895	   317	    90	  3. Restore the flush pair to 0/0, verified (`dead0006` on failure).
  1406	   896	   318	    91	  4. Free the pages.
  1407	   897	   319	    92	
  1408	   898	   320	    93	  The drain argument holds for this configuration, not in general (Codex round 33):
  1409	   899	   321	    94	  - the BME readback is a physical config read whose completion orders earlier posted writes
  1410	   900	   322	    95	    from the same requester in TC0, and all traffic here is TC0;
  1411	   901	   323	    96	  - Transactions Pending covers non-posted requests;
  1412	   902	   324	    97	  - the HDA function 01:00.1 has no driver in the guest and no access to these buffers;
  1413	   903	   325	    98	  - ATS/PRI cannot be enabled, because the guest's 256-byte config space exposes no extended
  1414	   904	   326	    99	    capabilities.
  1415	   905	   327	   100	
  1416	   906	   328	   101	  Bare metal and live sessions need these re-established. Attempt 4's own teardown predates
  1417	   907	   329	   102	  this and left BME on (post-open command word `0x0107`); the capture shows no harm.
  1418	   908	   330	   103	- **Console.** The guest now sets `dmesg -n 1`, so kernel messages no longer interleave with
  1419	   909	   331	   104	  marker lines. Notes still reach the log through the dmesg replay. The scorer additionally:
  1420	   910	   332	   105	  - rejects any split or partial marker;
  1421	   911	   333	   106	  - treats `NO_GPU`, `NO_NODE` and `INSMOD_FAIL` as failures;
  1422	   912	   334	   107	  - requires stage 2 before stage 3 by timestamp, on a valid BDF.
  1423	   913	   335	   108	
  1424	   914	   336	   109	  `tools/blackwell/test_vfio_score.py` holds 12 adversarial fixtures.
  1425	   915	   337	   110	
  1426	   916	   338	   111	## GPU state and safe return
  1427	   917	   339	   112	
  1428	   918	   340	   113	GSP-RM was unloaded and halted, and every buffer was released after the flush pair was restored.
  1429	   919	   341	   114	This is the cleanest end state of any run so far. Return the GPU by the usual procedure: reset
  1430	   920	   342	   115	while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
  1431	   921	   343	   116	
  1432	   922	   344	   117	## What this does not yet cover (the driver is not complete)
  1433	   923	   345	   118	
  1434	   924	   346	   119	- **Bring-up levels 2–8 on GB202 R595,** and the live R595 session (level ≥ 9). The live session
  1435	   925	   347	   120	  is gated off: the forwarding layer, session lock and teardown need finishing, and so does the
  1436	   926	   348	   121	  flush-pair handover for it (Codex round 28, S6).
  1437	   927	   349	   122	- **Bare-metal parity:**
  1438	   928	   350	   123	  - real ACPI data;
  1439	   929	   351	   124	  - chipset tables;
  1440	   930	   352	   125	  - the window-channel flag on display-less SKUs;
  1441	   931	   353	   126	  - PCIe Device Control and LTR. The config dumps from both guests are available for comparison.
  1442	   932	   354	   127	- **Repeatability:** one PASS is one sample.
  1443	   933	   355	   128	
  1444	   934	   356	   129	## Housekeeping
  1445	   935	   357	   130	
  1446	   936	   358	   131	- The source gate is back to `R595_GB20X_FSP_BOOT_ENABLED = false`, and the module is rebuilt.
  1447	   937	   359	   132	- `run-attempt.sh` still lacks `-no-reboot`.
  1448	   938	   360	     1	#!/bin/bash
  1449	   939	   361	     2	cd /mnt/6tb/nvdriver
  1450	   940	   362	     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
  1451	   941	   363	     4	echo $? > target/vm-gb202/qemu.rc
  1452	   942	   364	
  1453	   943	   365	exec
  1454	   944	   366	/bin/bash -lc "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '265,350p'; grep -nE 'ktime|usleep' src/nvidia/kernel/pci_mock.h; nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '19,91p'" in /mnt/6tb/nvdriver
  1455	   945	   367	 succeeded in 0ms:
  1456	   946	   368	   265	        if (p->dma_bits != bits)
  1457	   947	   369	   266	            error = dma_set_mask_and_coherent(&p->pdev->dev, DMA_BIT_MASK(bits));
  1458	   948	   370	   267	        if (!error) { p->dma_bits = bits; p->dma_users++; }
  1459	   949	   371	   268	    }
  1460	   950	   372	   269	    mutex_unlock(&p->access);
  1461	   951	   373	   270	    return error;
  1462	   952	   374	   271	}
  1463	   953	   375	   272	void nv_rs_pci_dma_release(struct nv_rs_pci *p)
  1464	   954	   376	   273	{
  1465	   955	   377	   274	    if (!p) return;
  1466	   956	   378	   275	    mutex_lock(&p->access);
  1467	   957	   379	   276	    if (!WARN_ON_ONCE(!p->dma_users)) p->dma_users--;
  1468	   958	   380	   277	    mutex_unlock(&p->access);
  1469	   959	   381	   278	}
  1470	   960	   382	   279	int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)
  1471	   961	   383	   280	{
  1472	   962	   384	   281	    int error = 0;
  1473	   963	   385	   282	    if (!p) return -EINVAL;
  1474	   964	   386	   283	    mutex_lock(&p->access);
  1475	   965	   387	   284	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
  1476	   966	   388	   285	    else {
  1477	   967	   389	   286	        u16 cmd = 0;
  1478	   968	   390	   287	        if (enable) pci_set_master(p->pdev);
  1479	   969	   391	   288	        else pci_clear_master(p->pdev);
  1480	   970	   392	   289	        /* Read the command register back: success means the device now reports the
  1481	   971	   393	   290	         * requested Bus Master Enable state (a dead device reads all ones). */
  1482	   972	   394	   291	        if (pci_read_config_word(p->pdev, PCI_COMMAND, &cmd) || cmd == 0xffff ||
  1483	   973	   395	   292	            !!(cmd & PCI_COMMAND_MASTER) != !!enable)
  1484	   974	   396	   293	            error = -EIO;
  1485	   975	   397	   294	    }
  1486	   976	   398	   295	    mutex_unlock(&p->access);
  1487	   977	   399	   296	    return error;
  1488	   978	   400	   297	}
  1489	   979	   401	   298	/* After Bus Master Enable was cleared: wait until the GB20x function reports no
  1490	   980	   402	   299	 * outstanding non-posted requests (Device Status Transactions Pending, the fixed
  1491	   981	   403	   300	 * NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS dword at 0x68, bit 21). Posted writes it issued
  1492	   982	   404	   301	 * earlier are already ordered ahead of the BME readback's completion (a completion may not
  1493	   983	   405	   302	 * pass a posted request). 0 when idle, -EBUSY when still pending after `timeout_us`,
  1494	   984	   406	   303	 * -EIO for an unreadable or dead function. */
  1495	   985	   407	   304	int nv_rs_pci_wait_no_pending(struct nv_rs_pci *p, u32 timeout_us)
  1496	   986	   408	   305	{
  1497	   987	   409	   306	    u32 v = 0;
  1498	   988	   410	   307	    int error = -EBUSY;
  1499	   989	   411	   308	    /* Monotonic deadline: idle must be observed by expiry (a clear seen later fails). */
  1500	   990	   412	   309	    u64 deadline = ktime_get_ns() + (u64)timeout_us * NSEC_PER_USEC;
  1501	   991	   413	   310	    if (!p) return -EINVAL;
  1502	   992	   414	   311	    mutex_lock(&p->access);
  1503	   993	   415	   312	    for (;;) {
  1504	   994	   416	   313	        u64 sampled = ktime_get_ns();
  1505	   995	   417	   314	        if (nv_rs_pci_is_removed(p) || pci_read_config_dword(p->pdev, 0x68, &v) ||
  1506	   996	   418	   315	            v == 0xffffffff) {
  1507	   997	   419	   316	            error = -EIO;
  1508	   998	   420	   317	            break;
  1509	   999	   421	   318	        }
  1510	  1000	   422	   319	        if (!(v & (1u << 21))) {
  1511	  1001	   423	   320	            error = sampled <= deadline ? 0 : -EBUSY;
  1512	  1002	   424	   321	            break;
  1513	  1003	   425	   322	        }
  1514	  1004	   426	   323	        if (ktime_get_ns() > deadline)
  1515	  1005	   427	   324	            break;
  1516	  1006	   428	   325	        usleep_range(10, 20);
  1517	  1007	   429	   326	    }
  1518	  1008	   430	   327	    mutex_unlock(&p->access);
  1519	  1009	   431	   328	    return error;
  1520	  1010	   432	   329	}
  1521	  1011	   433	   330	int nv_rs_pci_function_present(struct nv_rs_pci *p, u32 domain, u32 bus,
  1522	  1012	   434	   331	                               u32 slot, u32 function, bool *present)
  1523	  1013	   435	   332	{
  1524	  1014	   436	   333	    struct pci_dev *target;
  1525	  1015	   437	   334	    int error = 0;
  1526	  1016	   438	   335	    if (!present) return -EINVAL;
  1527	  1017	   439	   336	    *present = false;
  1528	  1018	   440	   337	    /* Linux takes a signed int domain, an 8-bit bus and PCI_DEVFN(slot,fn).
  1529	  1019	   441	   338	     * Validate before casts/macros: malformed addresses must never alias a BDF. */
  1530	  1020	   442	   339	    if (!p || domain > INT_MAX || bus > 255 || slot > 31 || function > 7)
  1531	  1021	   443	   340	        return -EINVAL;
  1532	  1022	   444	   341	    mutex_lock(&p->access);
  1533	  1023	   445	   342	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
  1534	  1024	   446	   343	    else {
  1535	  1025	   447	   344	        target = pci_get_domain_bus_and_slot((int)domain, bus,
  1536	  1026	   448	   345	                                             PCI_DEVFN(slot, function));
  1537	  1027	   449	   346	        if (target) {
  1538	  1028	   450	   347	            *present = !pci_dev_is_disconnected(target);
  1539	  1029	   451	   348	            pci_dev_put(target);
  1540	  1030	   452	   349	        }
  1541	  1031	   453	   350	    }
  1542	  1032	   454	31:static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
  1543	  1033	   455	32:static void usleep_range(unsigned long lo,unsigned long hi){(void)hi;nv_rs_mock_now_ns+=lo*1000ULL;}
  1544	  1034	   456	    19	KREL=$(uname -r)
  1545	  1035	   457	    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
  1546	  1036	   458	    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
  1547	  1037	   459	    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
  1548	  1038	   460	    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
  1549	  1039	   461	    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
  1550	  1040	   462	    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
  1551	  1041	   463	    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
  1552	  1042	   464	    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
  1553	  1043	   465	    28	    exit 1
  1554	  1044	   466	    29	fi
  1555	  1045	   467	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
  1556	  1046	   468	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
  1557	  1047	   469	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  1558	  1048	   470	    33	cp "$KO" "$FS/nvidia_rs.ko"
  1559	  1049	   471	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  1560	  1050	   472	    35	cat > "$FS/init" <<INIT
  1561	  1051	   473	    36	#!/bin/busybox sh
  1562	  1052	   474	    37	/bin/busybox --install -s /bin
  1563	  1053	   475	    38	mount -t proc proc /proc
  1564	  1054	   476	    39	mount -t sysfs sysfs /sys
  1565	  1055	   477	    40	mount -t devtmpfs devtmpfs /dev
  1566	  1056	   478	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  1567	  1057	   479	    42	# The bring-up notes still reach the log through the dmesg replay below.
  1568	  1058	   480	    43	dmesg -n 1
  1569	  1059	   481	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  1570	  1060	   482	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  1571	  1061	   483	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  1572	  1062	   484	    47	verdict=FAIL
  1573	  1063	   485	    48	bdf=""
  1574	  1064	   486	    49	for d in /sys/bus/pci/devices/*; do
  1575	  1065	   487	    50	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  1576	  1066	   488	    51	done
  1577	  1067	   489	    52	if [ -z "\$bdf" ]; then
  1578	  1068	   490	    53	    echo GB202_R595_NO_GPU
  1579	  1069	   491	    54	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  1580	  1070	   492	    55	    node=/dev/nvidia-rs-\$bdf
  1581	  1071	   493	    56	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  1582	  1072	   494	    57	    if [ -c \$node ]; then
  1583	  1073	   495	    58	        # The single first-open; its result is reported, never retried.
  1584	  1074	   496	    59	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  1585	  1075	   497	    60	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  1586	  1076	   498	    61	        echo GB202_R595_CONFIG_BEGIN
  1587	  1077	   499	    62	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  1588	  1078	   500	    63	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  1589	  1079	   501	    64	        echo GB202_R595_CONFIG_END
  1590	  1080	   502	    65	        dmesg | grep "bringup note 4753" || true
  1591	  1081	   503	    66	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  1592	  1082	   504	    67	        # Literal match (-F): the BDF's dots are not wildcards.
  1593	  1083	   505	    68	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  1594	  1084	   506	    69	            verdict=PASS
  1595	  1085	   507	    70	        fi
  1596	  1086	   508	    71	    else
  1597	  1087	   509	    72	        echo GB202_R595_NO_NODE
  1598	  1088	   510	    73	        dmesg | grep "bringup note 4753" || true
  1599	  1089	   511	    74	    fi
  1600	  1090	   512	    75	else
  1601	  1091	   513	    76	    echo GB202_R595_INSMOD_FAIL
  1602	  1092	   514	    77	fi
  1603	  1093	   515	    78	echo GB202_R595_ATTEMPT_\$verdict
  1604	  1094	   516	    79	sync
  1605	  1095	   517	    80	poweroff -f
  1606	  1096	   518	    81	INIT
  1607	  1097	   519	    82	chmod +x "$FS/init"
  1608	  1098	   520	    83	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  1609	  1099	   521	    84	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  1610	  1100	   522	    85	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  1611	  1101	   523	    86	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  1612	  1102	   524	    87	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  1613	  1103	   525	    88	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  1614	  1104	   526	    89	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  1615	  1105	   527	    90	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  1616	  1106	   528	    91	echo "${GATE:-0}" > "$OUT/gate"
  1617	  1107	   529	
  1618	  1108	   530	web search: 
  1619	  1109	   531	exec
  1620	  1110	   532	/bin/bash -lc "nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | sed -n '438,499p'; nl -ba src/nvidia/kernel/pci_mock.h | sed -n '17,42p'; grep -inE 'pci_read_config_dword' src/nvidia/kernel/pci_mock.h; grep -nEi 'tc0|traffic class|ats/pri|HDA' reports/blackwell-gb202-oracle-analysis.md" in /mnt/6tb/nvdriver
  1621	  1111	   533	 exited 1 in 0ms:
  1622	  1112	   534	   438	[    0.441200] Run /init as init process
  1623	  1113	   535	   439	GB202_R595_ATTEMPT_START level=1
  1624	  1114	   536	   440	[    0.446800] nvidia_rs: loading out-of-tree module taints kernel.
  1625	  1115	   537	   441	[    0.446807] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
  1626	  1116	   538	   442	[    0.449488] ACPI: \_SB_.GSIH: Enabled at IRQ 23
  1627	  1117	   539	   443	[    0.449570] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
  1628	  1118	   540	   444	[    0.449594] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
  1629	  1119	   541	   445	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  1630	  1120	   542	   446	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  1631	  1121	   543	   447	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  1632	  1122	   544	   448	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  1633	  1123	   545	   449	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  1634	  1124	   546	   450	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  1635	  1125	   547	   451	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  1636	  1126	   548	   452	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  1637	  1127	   549	   453	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  1638	  1128	   550	   454	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  1639	  1129	   551	   455	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  1640	  1130	   552	   456	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  1641	  1131	   553	   457	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  1642	  1132	   554	   458	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  1643	  1133	   555	   459	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  1644	  1134	   556	   460	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  1645	  1135	   557	   461	RC=0
  1646	  1136	   558	   462	GB202_R595_CONFIG_BEGIN
  1647	  1137	   559	   463	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
  1648	  1138	   560	   464	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
  1649	  1139	   561	   465	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
  1650	  1140	   562	   466	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
  1651	  1141	   563	   467	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
  1652	  1142	   564	   468	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  1653	  1143	   565	   469	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
  1654	  1144	   566	   470	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
  1655	  1145	   567	   471	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
  1656	  1146	   568	   472	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
  1657	  1147	   569	   473	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  1658	  1148	   570	   474	*
  1659	  1149	   571	   475	00000100
  1660	  1150	   572	   476	GB202_R595_CONFIG_END
  1661	  1151	   573	   477	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  1662	  1152	   574	   478	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  1663	  1153	   575	   479	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  1664	  1154	   576	   480	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  1665	  1155	   577	   481	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  1666	  1156	   578	   482	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  1667	  1157	   579	   483	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  1668	  1158	   580	   484	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  1669	  1159	   581	   485	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  1670	  1160	   582	   486	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  1671	  1161	   583	   487	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  1672	  1162	   584	   488	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  1673	  1163	   585	   489	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  1674	  1164	   586	   490	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  1675	  1165	   587	   491	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  1676	  1166	   588	   492	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  1677	  1167	   589	   493	GB202_R595_ATTEMPT_PASS
  1678	  1168	   590	   494	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
  1679	  1169	   591	   495	[    4.950887] reboot: Power down
  1680	  1170	   592	    17	#define PCI_BASE_CLASS_DISPLAY 3
  1681	  1171	   593	    18	#define PCIBIOS_SUCCESSFUL 0
  1682	  1172	   594	    19	#define PCI_DEVFN(slot,function) (((slot)<<3)|(function))
  1683	  1173	   595	    20	#define DMA_BIT_MASK(bits) ((bits)==64?UINT64_MAX:((1ULL<<(bits))-1))
  1684	  1174	   596	    21	#define READ_ONCE(v) (v)
  1685	  1175	   597	    22	#define WRITE_ONCE(v,n) ((v)=(n))
  1686	  1176	   598	    23	#define container_of(ptr,type,field) ((type*)((char*)(ptr)-offsetof(type,field)))
  1687	  1177	   599	    24	struct mutex {int placeholder;};
  1688	  1178	   600	    25	/* Time for the PCI drain wait (nv_rs_pci_wait_no_pending): a monotonic counter that the
  1689	  1179	   601	    26	 * mock sleep advances, so deadlines expire deterministically in tests. */
  1690	  1180	   602	    27	#ifndef NSEC_PER_USEC
  1691	  1181	   603	    28	#define NSEC_PER_USEC 1000ULL
  1692	  1182	   604	    29	#endif
  1693	  1183	   605	    30	static unsigned long long nv_rs_mock_now_ns;
  1694	  1184	   606	    31	static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
  1695	  1185	   607	    32	static void usleep_range(unsigned long lo,unsigned long hi){(void)hi;nv_rs_mock_now_ns+=lo*1000ULL;}
  1696	  1186	   608	    33	static void mutex_init(struct mutex*m){(void)m;}
  1697	  1187	   609	    34	static void mutex_lock(struct mutex*m){(void)m;}
  1698	  1188	   610	    35	static void mutex_unlock(struct mutex*m){(void)m;}
  1699	  1189	   611	    36	typedef struct { bool held; } raw_spinlock_t;
  1700	  1190	   612	    37	#define raw_spin_lock_init(lock) ((lock)->held = false)
  1701	  1191	   613	    38	#define raw_spin_lock_irqsave(lock, flags) do { \
  1702	  1192	   614	    39	    assert(!(lock)->held); (lock)->held = true; (flags) = 1; \
  1703	  1193	   615	    40	} while (0)
  1704	  1194	   616	    41	#define raw_spin_unlock_irqrestore(lock, flags) do { \
  1705	  1195	   617	    42	    assert((lock)->held && (flags) == 1); (lock)->held = false; \
  1706	  1196	   618	70:static int pci_read_config_dword(struct pci_dev*p,unsigned int offset,u32*value){
  1707	  1197	   619	
  1708	  1198	   620	web search: https://raw.githubusercontent.com/qemu/qemu/v10.2.1/hw/vfio/pci.c
  1709	  1199	   621	web search: 
  1710	  1200	   622	exec
  1711	  1201	   623	/bin/bash -lc "grep -inE 'ATS|PRI|TC0|traffic class|BusMaster|HDA|VC0|FLReset' reports/blackwell-gb202*md | head -70; nl -ba src/nvidia/kernel/pci_mock.h | sed -n '60,82p'" in /mnt/6tb/nvdriver
  1712	  1202	   624	 succeeded in 0ms:
  1713	  1203	   625	reports/blackwell-gb202-oracle-analysis.md:17:| `NVORACLE initdone result` | **0x0** (private 0x0) |
  1714	  1204	   626	reports/blackwell-gb202-oracle-analysis.md:42:| `pciConfigMirrorBase/Size` (0x50/0x54) | 0x92000 / 0x1000 | 0 / 0 | `kbifGetPciConfigSpacePriMirror_GH100` = `NV_EP_PCFGM`. GB202 binds the GH100 HAL. Our "Blackwell has no mirror" was true only for GB100/GB102/GB11x |
  1715	  1205	   627	reports/blackwell-gb202-r595-attempt-1-analysis.md:16:Each note was printed twice: once on the console, then again by the init script's `dmesg` grep. There was one open.
  1716	  1206	   628	reports/blackwell-gb202-r595-attempt-1-analysis.md:31:2. **FSP accepted the COT, and no diagnosed FSP/FMC stage failed.** Every staged failure records a `Gb20xStage` and prints `47530010..17`:
  1717	  1207	   629	reports/blackwell-gb202-r595-attempt-1-analysis.md:36:3. **The post-INIT_DONE RPCs never ran.** Both `SET_GUEST_SYSTEM_INFO` and `GET_GSP_STATIC_INFO` print `4753002x` whether they succeed or fail. So `execute_gsp_boot_r595` itself returned an error, or a `?` before it did.
  1718	  1208	   630	reports/blackwell-gb202-r595-attempt-1-analysis.md:47:   An expired wait in the FSP stages would also have printed a diagnostic note. So this was an immediate error.
  1719	  1209	   631	reports/blackwell-gb202-r595-attempt-1-analysis.md:104:   echo 0000:01:00.1 | sudo tee /sys/bus/pci/drivers/snd_hda_intel/bind
  1720	  1210	   632	reports/blackwell-gb202-r595-attempt-1-analysis.md:156:- A boot-event history with `OS_ERROR_LOG` / `UCODE_LIBOS_PRINT` payloads, plus the LOGINIT / LOGRM tails.
  1721	  1211	   633	reports/blackwell-gb202-r595-attempt-1-analysis.md:192:| Decoder | `tools/blackwell/decode_r595_notes.py LOG` turns the notes into named fields. It drops the guest's dmesg replay and shows the post-init failure (`0x47530022`) as the primary error. Missing words are reported as missing, not as 0 |
  1722	  1212	   634	reports/blackwell-gb202-r595-attempt-2-analysis.md:24:| | `rx_records 6` (statq `read_ptr` = `write_ptr` = 6): history `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | **GSP-RM ran, linked the queues and sent messages** |
  1723	  1213	   635	reports/blackwell-gb202-r595-attempt-2-analysis.md:49:   `UCODE_LIBOS_PRINT` records are also discarded.
  1724	  1214	   636	reports/blackwell-gb202-r595-attempt-2-analysis.md:59:3. Bind 01:00.0 to `nvidia` and 01:00.1 to `snd_hda_intel`, then check `nvidia-smi`.
  1725	  1215	   637	reports/blackwell-gb202-r595-attempt-2-analysis.md:75:  prints the dumps and `GB202_ORACLE_OPEN_OK` or `_FAIL`, and powers off.
  1726	  1216	   638	reports/blackwell-gb202-r595-attempt-3-analysis.md:21:| Status queue | 6 records: `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | same |
  1727	  1217	   639	reports/blackwell-gb202-r595-attempt-3-analysis.md:36:    `rpc_result_private` sentinel `0xffffffff`, seq 0 then 1, one element each)
  1728	  1218	   640	reports/blackwell-gb202-r595-attempt-3-analysis.md:54:5. **GSP-RM's own LibOS log rings (`LOGINIT`, `LOGRM`).** We cannot print the format strings
  1729	  1219	   641	reports/blackwell-gb202-r595-attempt-3-analysis.md:59:6. **The three `UCODE_LIBOS_PRINT` payloads** we receive just before INIT_DONE. We discard
  1730	  1220	   642	reports/blackwell-gb202-r595-attempt-3-analysis.md:101:  `UCODE_LIBOS_PRINT` payloads). Each is printed as `NVDUMP` lines.
  1731	  1221	   643	reports/blackwell-gb202-r595-attempt-3-analysis.md:102:- Oracle v2 dumps the same pages and log rings from stock at INIT_DONE. It also prints the
  1732	  1222	   644	reports/blackwell-gb202-r595-attempt-4-analysis.md:37:- No `NVDUMP` failure dump was printed, which is correct for a pass.
  1733	  1223	   645	reports/blackwell-gb202-r595-attempt-4-analysis.md:84:  archives print the loaded module's digest, which is checked against the archived one.
  1734	  1224	   646	reports/blackwell-gb202-r595-attempt-4-analysis.md:95:    from the same requester in TC0, and all traffic here is TC0;
  1735	  1225	   647	reports/blackwell-gb202-r595-attempt-4-analysis.md:97:  - the HDA function 01:00.1 has no driver in the guest and no access to these buffers;
  1736	  1226	   648	reports/blackwell-gb202-r595-attempt-4-analysis.md:98:  - ATS/PRI cannot be enabled, because the guest's 256-byte config space exposes no extended
  1737	  1227	   649	reports/blackwell-gb202-r595-attempt-4-analysis.md:106:  - treats `NO_GPU`, `NO_NODE` and `INSMOD_FAIL` as failures;
  1738	  1228	   650	reports/blackwell-gb202-r595-attempt-4-analysis.md:115:while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
  1739	  1229	   651	    60	#define WARN_ON_ONCE(v) ((v)?(++warnings,true):false)
  1740	  1230	   652	    61	static void *kzalloc(size_t n,int flags){(void)flags;if(fail_at==1)return NULL;void*p=calloc(1,n);if(p)allocations++;return p;}
  1741	  1231	   653	    62	static void kfree(void*p){if(p){allocations--;free(p);}}
  1742	  1232	   654	    63	static struct pci_dev*pci_dev_get(struct pci_dev*p){p->references++;return p;}
  1743	  1233	   655	    64	static void pci_dev_put(struct pci_dev*p){assert(p->references>1);p->references--;if(p==lookup_device)lookup_puts++;}
  1744	  1234	   656	    65	static struct pci_dev*pci_get_domain_bus_and_slot(int domain,unsigned int bus,unsigned int devfn){
  1745	  1235	   657	    66	 assert(domain>=0&&bus<=255&&devfn<=255);lookup_calls++;
  1746	  1236	   658	    67	 if(!lookup_device || lookup_device->domain!=(unsigned int)domain || lookup_device->bus!=bus || PCI_DEVFN(lookup_device->slot,lookup_device->function)!=devfn)return NULL;
  1747	  1237	   659	    68	 lookup_gets++;return pci_dev_get(lookup_device);
  1748	  1238	   660	    69	}
  1749	  1239	   661	    70	static int pci_read_config_dword(struct pci_dev*p,unsigned int offset,u32*value){
  1750	  1240	   662	    71	 assert(p==lookup_device&&offset<=0xffc&&!(offset&3));config_reads++;
  1751	  1241	   663	    72	 *value=config_read_error?UINT32_MAX:config_space[offset/4];return config_read_error;
  1752	  1242	   664	    73	}
  1753	  1243	   665	    74	static unsigned long pci_resource_flags(struct pci_dev*p,int bar){(void)bar;return p->flags;}
  1754	  1244	   666	    75	static resource_size_t pci_resource_start(struct pci_dev*p,int bar){(void)bar;return p->start;}
  1755	  1245	   667	    76	static resource_size_t pci_resource_len(struct pci_dev*p,int bar){(void)bar;return p->length;}
  1756	  1246	   668	    77	static int pci_enable_device_mem(struct pci_dev*p){if(fail_at==2)return -EIO;p->enables++;return 0;}
  1757	  1247	   669	    78	static void pci_disable_device(struct pci_dev*p){assert(p->enables);p->enables--;}
  1758	  1248	   670	    79	static int pci_request_region(struct pci_dev*p,int bar,const char*name){(void)bar;(void)name;if(fail_at==3||p->region)return -EBUSY;p->region=1;return 0;}
  1759	  1249	   671	    80	static void pci_release_region(struct pci_dev*p,int bar){(void)bar;assert(p->region);p->region=0;}
  1760	  1250	   672	    81	static void*pci_iomap(struct pci_dev*p,int bar,int length){(void)bar;(void)length;if(fail_at==4)return NULL;p->mappings++;return mmio;}
  1761	  1251	   673	    82	/* A partial mapping of one BAR; the mock has a single window. */
  1762	  1252	   674	
  1763	  1253	   675	exec
  1764	  1254	   676	/bin/bash -lc "python3 -B - <<'PY'
  1765	  1255	   677	import runpy, io, json, contextlib
  1766	  1256	   678	from pathlib import Path
  1767	  1257	   679	from unittest.mock import Mock
  1768	  1258	   680	p=runpy.run_path('tools/blackwell/vfio_gb202_plan.py')
  1769	  1259	   681	def verdict(text, rc='0'):
  1770	  1260	   682	    l,r=Mock(spec=Path),Mock(spec=Path)
  1771	  1261	   683	    l.is_file.return_value=True
  1772	  1262	   684	    l.read_text.return_value=text
  1773	  1263	   685	    r.read_text.return_value=rc
  1774	  1264	   686	    with contextlib.redirect_stdout(io.StringIO()) as out:
  1775	  1265	   687	        p['score'](l,r)
  1776	  1266	   688	    return json.loads(out.getvalue())['verdict']
  1777	  1267	   689	t=runpy.run_path('tools/blackwell/test_vfio_score.py')
  1778	  1268	   690	t['main'].__globals__['verdict']=verdict
  1779	  1269	   691	assert t['main']()==0
  1780	  1270	   692	base=t['PASS_LOG'].read_text().replace('\\r','')
  1781	  1271	   693	for marker in ['NO_GPU','NO_NODE','INSMOD_FAIL']:
  1782	  1272	   694	    print(marker,verdict(base+'GB202_R595_'+marker+'\\n'))
  1783	  1273	   695	for b in ['００００:00:03.0','000a:00:03.0','0000:00:03.٠','0000:00:20.0','0000:00:03.8']:
  1784	  1274	   696	    print(repr(b),verdict(base.replace('0000:00:03.0',b)))
  1785	  1275	   697	stage=[l for l in base.splitlines() if l.endswith(('47530001 00000002','47530001 00000003'))][:2]
  1786	  1276	   698	trim='\\n'.join(l for l in base.splitlines() if l not in stage)
  1787	  1277	   699	def inject(text,token,lines):
  1788	  1278	   700	    return text.replace(token,'\\n'.join(lines+[token]),1)
  1789	  1279	   701	replayed=inject(inject(trim,'GB202_R595_ATTEMPT_START',stage),'GB202_R595_ATTEMPT_PASS',stage)
  1790	  1280	   702	print('pre-START stages with only replay in window',verdict(replayed))
  1791	  1281	   703	rev=inject(trim,'GB202_R595_ATTEMPT_PASS',stage[::-1])
  1792	  1282	   704	print('only records in reverse line order',verdict(rev))
  1793	  1283	   705	print('stage3 equal time',verdict(base.replace('4.936220','3.660162')))
  1794	  1284	   706	print('stage3 with lower timestamp',verdict(base.replace('4.936220','1.660162')))
  1795	  1285	   707	PY" in /mnt/6tb/nvdriver
  1796	  1286	   708	 succeeded in 0ms:
  1797	  1287	   709	ok  attempt 4 as captured: PASS (want PASS)
  1798	  1288	   710	ok  attempt 4, QEMU rc 124: FAIL (want FAIL)
  1799	  1289	   711	ok  FAIL appended to the splitting printk: FAIL (want FAIL)
  1800	  1290	   712	ok  FAIL behind a stray prefix: FAIL (want FAIL)
  1801	  1291	   713	ok  second open result split after GB202_: FAIL (want FAIL)
  1802	  1292	   714	ok  open and PASS before START: FAIL (want FAIL)
  1803	  1293	   715	ok  stage notes quoted by another driver: FAIL (want FAIL)
  1804	  1294	   716	ok  contradictory module digests: FAIL (want FAIL)
  1805	  1295	   717	ok  FAIL split after G: FAIL (want FAIL)
  1806	  1296	   718	ok  FAIL split after GB20: FAIL (want FAIL)
  1807	  1297	   719	ok  NO_NODE present: FAIL (want FAIL)
  1808	  1298	   720	ok  INSMOD_FAIL present: FAIL (want FAIL)
  1809	  1299	   721	NO_GPU FAIL
  1810	  1300	   722	NO_NODE FAIL
  1811	  1301	   723	INSMOD_FAIL FAIL
  1812	  1302	   724	'００００:00:03.0' PASS
  1813	  1303	   725	'000a:00:03.0' FAIL
  1814	  1304	   726	'0000:00:03.٠' PASS
  1815	  1305	   727	'0000:00:20.0' FAIL
  1816	  1306	   728	'0000:00:03.8' FAIL
  1817	  1307	   729	pre-START stages with only replay in window PASS
  1818	  1308	   730	only records in reverse line order PASS
  1819	  1309	   731	stage3 equal time FAIL
  1820	  1310	   732	stage3 with lower timestamp FAIL
  1821	  1311	   733	
  1822	  1312	   734	web search: 'pci_enable_ats' in https://raw.githubusercontent.com/torvalds/linux/v7.0/drivers/iommu/intel/iommu.c
  1823	  1313	   735	web search: 
  1824	  1314	   736	exec
  1825	  1315	   737	/bin/bash -lc "ls reports | grep -Ei 'host|lspci|vfio|config|preflight|2bb1|iommu' | head -65; ls target/vm-gb202 | head -60; nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '24,32p'; nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | head -27" in /mnt/6tb/nvdriver
  1826	  1316	   738	 succeeded in 0ms:
  1827	  1317	   739	adapter-power-pci-host.log
  1828	  1318	   740	adapter-power-qemu-iommu.log
  1829	  1319	   741	adapter-timeout-qemu-iommu.log
  1830	  1320	   742	blackwell-rtxpro6000-bench-stock595-iommu-pt-contended.json
  1831	  1321	   743	blackwell-rtxpro6000-bench-stock595-iommu-pt-run1-contended.json
  1832	  1322	   744	blackwell-rtxpro6000-bench-stock595-iommu-pt-run1.json
  1833	  1323	   745	blackwell-rtxpro6000-bench-stock595-iommu-pt-run2-contended.json
  1834	  1324	   746	blackwell-rtxpro6000-bench-stock595-iommu-pt-run2.json
  1835	  1325	   747	blackwell-rtxpro6000-bench-stock595-iommu-pt-run3-contended.json
  1836	  1326	   748	blackwell-rtxpro6000-bench-stock595-iommu-pt-run3.json
  1837	  1327	   749	blackwell-rtxpro6000-bench-stock595-iommu-pt.json
  1838	  1328	   750	blackwell-rtxpro6000-hymt3-stock595-iommu-pt-contended.json
  1839	  1329	   751	blackwell-rtxpro6000-hymt3-stock595-iommu-pt.json
  1840	  1330	   752	blackwell-rtxpro6000-iommu-pt-comparison-contended.md
  1841	  1331	   753	blackwell-rtxpro6000-iommu-pt-comparison.md
  1842	  1332	   754	cold-msi-host.log
  1843	  1333	   755	cold-msi-qemu-iommu.log
  1844	  1334	   756	cold-pci-irq-host.log
  1845	  1335	   757	cold-pci-irq-qemu-iommu.log
  1846	  1336	   758	device-software-boot-host.log
  1847	  1337	   759	device-software-boot-qemu-iommu.log
  1848	  1338	   760	device-software-host-tests.log
  1849	  1339	   761	device-software-qemu-iommu.log
  1850	  1340	   762	direct-bringup-qemu-iommu.log
  1851	  1341	   763	fault-default-dma-host.log
  1852	  1342	   764	fault-owner-all-host.log
  1853	  1343	   765	fault-owner-dma-host.log
  1854	  1344	   766	fault-words-dma-host.log
  1855	  1345	   767	fault-words-host.log
  1856	  1346	   768	fault-words-vm-iommu.log
  1857	  1347	   769	fecs-mailbox-host.log
  1858	  1348	   770	gpu-bar0-metadata-host.log
  1859	  1349	   771	gpu-instances-host-final.log
  1860	  1350	   772	gpu-instances-host.log
  1861	  1351	   773	gpu-lifetime-review-host-tests.log
  1862	  1352	   774	gpu-operation-host.log
  1863	  1353	   775	gpu-operation-vm-iommu.log
  1864	  1354	   776	gpu-pci-bar0-vm-iommu.log
  1865	  1355	   777	gpu-pci-identity-host-final.log
  1866	  1356	   778	gpu-pci-identity-host.log
  1867	  1357	   779	gpu-pci-identity-vm-iommu.log
  1868	  1358	   780	gpu-pf-rom-acpi-host-tests.log
  1869	  1359	   781	gpu-pf-rom-cached-source-host-tests.log
  1870	  1360	   782	gpu-pf-rom-capture-host-tests.log
  1871	  1361	   783	gpu-pf-rom-cpu-u32-host-tests.log
  1872	  1362	   784	gpu-pf-rom-fwcopy-host-tests.log
  1873	  1363	   785	gpu-pf-rom-linux-registry-host-tests.log
  1874	  1364	   786	gpu-pf-rom-prom-host-tests.log
  1875	  1365	   787	gpu-pf-rom-source-host-tests.log
  1876	  1366	   788	gpu-pf-rom-supplied-host-tests.log
  1877	  1367	   789	gpu-pf-rom-tail-host-tests.log
  1878	  1368	   790	gpu-register-access-host.log
  1879	  1369	   791	gpu-register-access-vm-iommu.log
  1880	  1370	   792	gpu-registry-all-host.log
  1881	  1371	   793	gpu-registry-host-final.log
  1882	  1372	   794	gpu-registry-host.log
  1883	  1373	   795	gpu-registry-vm-iommu-final.log
  1884	  1374	   796	gpu-registry-vm-iommu.log
  1885	  1375	   797	gpu-stage-host.log
  1886	  1376	   798	gpu-stage-qemu-iommu.log
  1887	  1377	   799	gr-images-host.log
  1888	  1378	   800	gr-images-wpr-dma-host.log
  1889	  1379	   801	gr-netlist-host.log
  1890	  1380	   802	gv100-cold-pmc-host.log
  1891	  1381	   803	gv100-cold-pmc-qemu-iommu.log
  1892	  1382	   804	audit-report.json
  1893	  1383	   805	audit.json
  1894	  1384	   806	audit.txt
  1895	  1385	   807	firmware.sha256
  1896	  1386	   808	gate
  1897	  1387	   809	initramfs.cpio.gz
  1898	  1388	   810	level
  1899	  1389	   811	module.sha256
  1900	  1390	   812	qemu.rc
  1901	  1391	   813	root
  1902	  1392	   814	    24	
  1903	  1393	   815	    25	ROOT = Path(__file__).resolve().parents[2]
  1904	  1394	   816	    26	GPU = "0000:01:00.0"
  1905	  1395	   817	    27	FW = Path("/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
  1906	  1396	   818	    28	# The whole IOMMU group as recorded on this workstation: GPU + its HDA function.
  1907	  1397	   819	    29	EXPECTED_GROUP = {"0000:01:00.0": "0x10de:0x2bb1", "0000:01:00.1": "0x10de:0x22e8"}
  1908	  1398	   820	    30	ARCHIVE = ROOT / "target/vm-gb202/initramfs.cpio.gz"
  1909	  1399	   821	    31	
  1910	  1400	   822	    32	
  1911	  1401	   823	     1	# GB202 R595 attempt 4: analysis (2026-12-04) — PASS
  1912	  1402	   824	     2	
  1913	  1403	   825	     3	This is the first time **our Rust driver brought GSP-RM 595.99.02 up on a real GB202** (RTX PRO 6000
  1914	  1404	   826	     4	Blackwell, 10de:2bb1) and unloaded it cleanly.
  1915	  1405	   827	     5	
  1916	  1406	   828	     6	**Run:**
  1917	  1407	   829	     7	- Approved at 13:59 JST. The operator ran `run-attempt.sh`.
  1918	  1408	   830	     8	- Module `f06c3e79…`, gate 1, `bringup=1`: the attempt-3 build plus the FB hub sysmem-flush fix.
  1919	  1409	   831	     9	- Same VFIO q35 guest as before.
  1920	  1410	   832	    10	
  1921	  1411	   833	    11	**Logs:**
  1922	  1412	   834	    12	- This run: `reports/blackwell-gb202-r595-attempt-4-serial.log`
  1923	  1413	   835	    13	- Attempts 1–3: `reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log`
  1924	  1414	   836	    14	
  1925	  1415	   837	    15	**Verdict:** `vfio_gb202_plan.py --score` reports **PASS**: QEMU rc 0, `GB202_R595_OPEN_RC=0`, the
  1926	  1416	   838	    16	stage-3 note, and `GB202_R595_ATTEMPT_PASS`.
  1927	  1417	   839	    17	
  1928	  1418	   840	    18	## Timeline (guest clock, decoded with `tools/blackwell/decode_r595_notes.py`)
  1929	  1419	   841	    19	
  1930	  1420	   842	    20	| t (s) | Note | Meaning |
  1931	  1421	   843	    21	|---|---|---|
  1932	  1422	   844	    22	| 0.450 | `47530002 9`, `47530001 1` | GB20x family; R595 boot entered |
  1933	  1423	   845	    23	| 0.492 | `47530003 0457f7f0` | Firmware image byte count (72,875,504). It matches the archived 595.99.02 `gsp_ga10x.bin`, whose digest preflight checked |
  1934	  1424	   846	    24	| 3.657 | `47530008/09 0/0` | FB hub sysmem-flush pair at admission is the reset value, as required |
  1935	  1425	   847	    25	| 3.657 | `4753000a/0b 01148000/0` | Flush pair programmed. The single readback matches the flush page bus address `0x01148000` |
  1936	  1426	   848	    26	| 3.660 | `47530001 2` | Staging done, WPR meta written; FSP COT, GSP-FMC and GSP-RM start follow |
  1937	  1427	   849	    27	| 4.760 | `47530023 00002d03` | **INIT_DONE accepted** (result 0). `SET_GUEST_SYSTEM_INFO` answered, version 0x2d.03 |
  1938	  1428	   850	
  1939	  1429	   851	web search: 'pci_enable_ats(' in https://raw.githubusercontent.com/torvalds/linux/v7.0/drivers/pci/ats.c
  1940	  1430	   852	codex
  1941	  1431	   853	| Severity | Finding | Evidence (file:line) | Fix |
  1942	  1432	   854	|---|---|---|---|
  1943	  1433	   855	| High | **Stale stage records score PASS.** I moved both stages before START and left only their identical `dmesg` replay between START and PASS. The timestamps still compare in order, so the scorer accepts an attempt with no fresh stage events. | [Scorer:269](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:269), [guest replay:65](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:65) | Capture a kernel-log sequence boundary at START and use only newer records for the guest verdict and scorer. |
  1944	  1434	   856	| Medium | **An invalid BDF scores PASS.** Replacing the domain with four full-width zeros (`００００:00:03.0`) still passed. Conversely, valid ASCII domain `000a` failed. | [Note grammar:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [BDF check:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275) | Use `[0-9a-f]{4}` for the domain and `[0-7]` for the function. |
  1945	  1435	   857	| Medium | **A late clear can still succeed.** `sampled` is taken before the PCI config read. A read begun at 99 ms that returns clear at 101 ms passes the 100 ms deadline. The mock advances time only during sleep. | [Poll:313](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:313), [success check:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [mock clock:31](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:31) | Sample time immediately after the read. Add a mock read that crosses the deadline and must return `-EBUSY`. |
  1946	  1436	   858	| High | **The DMA argument is conditional, but its premises remain unverified for this setup.** The capture establishes a 256-byte guest config view. Physical ATS/PRI state and the traffic class of the GPU’s posted writes remain unverified. Both functions share a VFIO group, so an unbound HDA driver alone does not establish DMA isolation. Attempt 4 also predates the drain. | [Drain claim:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [config length:475](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:475), [group membership:28](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:28), [VFIO group semantics](https://www.kernel.org/doc/html/latest/driver-api/vfio.html) | State TC0, HDA quiescence, and physical ATS/PRI state as assumptions until supported by endpoint and host evidence. |
  1947	  1437	   859	| Verified | All 12 fixtures returned their expected verdicts in memory. All three terminal failure markers failed individually. Repair requires the full prefix and a nonempty remainder, and the guest sets `dmesg -n 1` before START. | [Fixtures:35](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:35), [repair:227](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:227), [terminal markers:248](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:248), [guest init:43](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:43) | None for these checks. |
  1948	  1438	   860	
  1949	  1439	   861	OPEN
  1950	  1440	   862	tokens used
  1951	  1441	   863	46,306
  1952	  1442	   864	| Severity | Finding | Evidence (file:line) | Fix |
  1953	  1443	   865	|---|---|---|---|
  1954	  1444	   866	| High | **Stale stage records score PASS.** I moved both stages before START and left only their identical `dmesg` replay between START and PASS. The timestamps still compare in order, so the scorer accepts an attempt with no fresh stage events. | [Scorer:269](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:269), [guest replay:65](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:65) | Capture a kernel-log sequence boundary at START and use only newer records for the guest verdict and scorer. |
  1955	  1445	   867	| Medium | **An invalid BDF scores PASS.** Replacing the domain with four full-width zeros (`００００:00:03.0`) still passed. Conversely, valid ASCII domain `000a` failed. | [Note grammar:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [BDF check:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275) | Use `[0-9a-f]{4}` for the domain and `[0-7]` for the function. |
  1956	  1446	   868	| Medium | **A late clear can still succeed.** `sampled` is taken before the PCI config read. A read begun at 99 ms that returns clear at 101 ms passes the 100 ms deadline. The mock advances time only during sleep. | [Poll:313](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:313), [success check:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [mock clock:31](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:31) | Sample time immediately after the read. Add a mock read that crosses the deadline and must return `-EBUSY`. |
  1957	  1447	   869	| High | **The DMA argument is conditional, but its premises remain unverified for this setup.** The capture establishes a 256-byte guest config view. Physical ATS/PRI state and the traffic class of the GPU’s posted writes remain unverified. Both functions share a VFIO group, so an unbound HDA driver alone does not establish DMA isolation. Attempt 4 also predates the drain. | [Drain claim:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [config length:475](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:475), [group membership:28](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:28), [VFIO group semantics](https://www.kernel.org/doc/html/latest/driver-api/vfio.html) | State TC0, HDA quiescence, and physical ATS/PRI state as assumptions until supported by endpoint and host evidence. |
  1958	  1448	   870	| Verified | All 12 fixtures returned their expected verdicts in memory. All three terminal failure markers failed individually. Repair requires the full prefix and a nonempty remainder, and the guest sets `dmesg -n 1` before START. | [Fixtures:35](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:35), [repair:227](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:227), [terminal markers:248](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:248), [guest init:43](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:43) | None for these checks. |
  1959	  1449	   871	
  1960	  1450	   872	OPEN
  1961	  1451	
  1962	  1452	exec
  1963	  1453	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
  1964	  1454	 succeeded in 0ms:
  1965	  1455	     1	#!/usr/bin/env python3
  1966	  1456	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
  1967	  1457	     3	
  1968	  1458	     4	    python3 tools/blackwell/test_vfio_score.py
  1969	  1459	     5	
  1970	  1460	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
  1971	  1461	     7	"""
  1972	  1462	     8	from __future__ import annotations
  1973	  1463	     9	
  1974	  1464	    10	import json
  1975	  1465	    11	import subprocess
  1976	  1466	    12	import sys
  1977	  1467	    13	import tempfile
  1978	  1468	    14	from pathlib import Path
  1979	  1469	    15	
  1980	  1470	    16	ROOT = Path(__file__).resolve().parents[2]
  1981	  1471	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
  1982	  1472	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
  1983	  1473	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  1984	  1474	    20	
  1985	  1475	    21	
  1986	  1476	    22	def verdict(text: str, rc: str = "0") -> str:
  1987	  1477	    23	    with tempfile.TemporaryDirectory() as d:
  1988	  1478	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
  1989	  1479	    25	        log.write_text(text)
  1990	  1480	    26	        rcf.write_text(rc + "\n")
  1991	  1481	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
  1992	  1482	    28	                             capture_output=True, text=True).stdout
  1993	  1483	    29	        return json.loads(out)["verdict"]
  1994	  1484	    30	
  1995	  1485	    31	
  1996	  1486	    32	def stale_stages(base: str) -> str:
  1997	  1487	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
  1998	  1488	    34	    lines = base.split("\n")
  1999	  1489	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  2000	  1490	    36	    moved = []
  2001	  1491	    37	    for stage in ("00000002", "00000003"):
  2002	  1492	    38	        for k in range(start + 1, len(lines)):
  2003	  1493	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
  2004	  1494	    40	                moved.append(lines.pop(k))
  2005	  1495	    41	                break
  2006	  1496	    42	    return "\n".join(lines[:start] + moved + lines[start:])
  2007	  1497	    43	
  2008	  1498	    44	
  2009	  1499	    45	def main() -> int:
  2010	  1500	    46	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
  2011	  1501	    47	    assert base.count(SPLIT) == 1
  2012	  1502	    48	    cases = {
  2013	  1503	    49	        "attempt 4 as captured": (base, "PASS"),
  2014	  1504	    50	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
  2015	  1505	    51	        "FAIL appended to the splitting printk": (
  2016	  1506	    52	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  2017	  1507	    53	        "FAIL behind a stray prefix": (
  2018	  1508	    54	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  2019	  1509	    55	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
  2020	  1510	    56	            "FAIL"),
  2021	  1511	    57	        "second open result split after GB202_": (
  2022	  1512	    58	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  2023	  1513	    59	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  2024	  1514	    60	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  2025	  1515	    61	        "open and PASS before START": (
  2026	  1516	    62	            base.replace("GB202_R595_ATTEMPT_START level=1",
  2027	  1517	    63	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
  2028	  1518	    64	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
  2029	  1519	    65	        "stage notes quoted by another driver": (
  2030	  1520	    66	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
  2031	  1521	    67	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
  2032	  1522	    68	            "FAIL"),
  2033	  1523	    69	        "contradictory module digests": (
  2034	  1524	    70	            base.replace("GB202_R595_ATTEMPT_START level=1",
  2035	  1525	    71	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
  2036	  1526	    72	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
  2037	  1527	    73	        "FAIL split after G": (
  2038	  1528	    74	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
  2039	  1529	    75	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  2040	  1530	    76	        "FAIL split after GB20": (
  2041	  1531	    77	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
  2042	  1532	    78	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
  2043	  1533	    79	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  2044	  1534	    80	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  2045	  1535	    81	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  2046	  1536	    82	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  2047	  1537	    83	        "stage records moved before START (replay only after)": (
  2048	  1538	    84	            stale_stages(base), "FAIL"),
  2049	  1539	    85	        "full-width domain digits in the BDF": (
  2050	  1540	    86	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
  2051	  1541	    87	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
  2052	  1542	    88	    }
  2053	  1543	    89	    bad = 0
  2054	  1544	    90	    for name, case in cases.items():
  2055	  1545	    91	        text, want = case[0], case[1]
  2056	  1546	    92	        got = verdict(text, case[2] if len(case) > 2 else "0")
  2057	  1547	    93	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
  2058	  1548	    94	        bad += got != want
  2059	  1549	    95	    return 1 if bad else 0
  2060	  1550	    96	
  2061	  1551	    97	
  2062	  1552	    98	if __name__ == "__main__":
  2063	  1553	    99	    sys.exit(main())
  2064	  1554	
  2065	  1555	exec
  2066	  1556	/bin/bash -lc "nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '37,105p'" in /mnt/6tb/nvdriver
  2067	  1557	 succeeded in 0ms:
  2068	  1558	    37	/bin/busybox --install -s /bin
  2069	  1559	    38	mount -t proc proc /proc
  2070	  1560	    39	mount -t sysfs sysfs /sys
  2071	  1561	    40	mount -t devtmpfs devtmpfs /dev
  2072	  1562	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  2073	  1563	    42	# The bring-up notes still reach the log through the dmesg replay below.
  2074	  1564	    43	dmesg -n 1
  2075	  1565	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  2076	  1566	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  2077	  1567	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  2078	  1568	    47	# Freshness boundary for the scorer: kernel records of this attempt are newer than this.
  2079	  1569	    48	echo GB202_R595_START_UPTIME=\$(cut -d' ' -f1 /proc/uptime)
  2080	  1570	    49	verdict=FAIL
  2081	  1571	    50	bdf=""
  2082	  1572	    51	for d in /sys/bus/pci/devices/*; do
  2083	  1573	    52	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  2084	  1574	    53	done
  2085	  1575	    54	if [ -z "\$bdf" ]; then
  2086	  1576	    55	    echo GB202_R595_NO_GPU
  2087	  1577	    56	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  2088	  1578	    57	    node=/dev/nvidia-rs-\$bdf
  2089	  1579	    58	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  2090	  1580	    59	    if [ -c \$node ]; then
  2091	  1581	    60	        # The single first-open; its result is reported, never retried.
  2092	  1582	    61	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  2093	  1583	    62	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  2094	  1584	    63	        echo GB202_R595_CONFIG_BEGIN
  2095	  1585	    64	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  2096	  1586	    65	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  2097	  1587	    66	        echo GB202_R595_CONFIG_END
  2098	  1588	    67	        dmesg | grep "bringup note 4753" || true
  2099	  1589	    68	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  2100	  1590	    69	        # Literal match (-F): the BDF's dots are not wildcards.
  2101	  1591	    70	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  2102	  1592	    71	            verdict=PASS
  2103	  1593	    72	        fi
  2104	  1594	    73	    else
  2105	  1595	    74	        echo GB202_R595_NO_NODE
  2106	  1596	    75	        dmesg | grep "bringup note 4753" || true
  2107	  1597	    76	    fi
  2108	  1598	    77	else
  2109	  1599	    78	    echo GB202_R595_INSMOD_FAIL
  2110	  1600	    79	fi
  2111	  1601	    80	echo GB202_R595_ATTEMPT_\$verdict
  2112	  1602	    81	sync
  2113	  1603	    82	poweroff -f
  2114	  1604	    83	INIT
  2115	  1605	    84	chmod +x "$FS/init"
  2116	  1606	    85	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  2117	  1607	    86	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  2118	  1608	    87	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  2119	  1609	    88	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  2120	  1610	    89	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  2121	  1611	    90	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  2122	  1612	    91	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  2123	  1613	    92	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  2124	  1614	    93	echo "${GATE:-0}" > "$OUT/gate"
  2125	  1615	    94	echo "$LEVEL" > "$OUT/level"
  2126	  1616	    95	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
  2127	  1617	    96	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
  2128	  1618	    97	# tracked copy in reports/ is restored afterwards (the gate owns that file).
  2129	  1619	    98	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
  2130	  1620	    99	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
  2131	  1621	   100	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
  2132	  1622	   101	    # there (committed or locally edited) and put it back afterwards.
  2133	  1623	   102	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
  2134	  1624	   103	    SAVED="$OUT/report.saved"
  2135	  1625	   104	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
  2136	  1626	   105	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
  2137	  1627	
  2138	  1628	exec
  2139	  1629	/bin/bash -lc "rg -n 'pending|deadline|slow|drain|ktime|delay' src/nvidia/kernel/{pci-fixtures.c,pci_mock.h}" in /mnt/6tb/nvdriver
  2140	  1630	exec
  2141	  1631	/bin/bash -lc "nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | sed -n '74,132p'" in /mnt/6tb/nvdriver
  2142	  1632	 exited 127 in 0ms:
  2143	  1633	/bin/bash: line 1: rg: command not found
  2144	  1634	
  2145	  1635	 succeeded in 0ms:
  2146	  1636	    74	- removes a kernel message that starts mid-line, which rejoins the guest line.
  2147	  1637	    75	
  2148	  1638	    76	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
  2149	  1639	    77	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
  2150	  1640	    78	
  2151	  1641	    79	## Teardown hardening after the PASS (Codex round 31)
  2152	  1642	    80	
  2153	  1643	    81	- **Scorer.** The rejoin is now limited to a line that starts with a guest marker fragment. Every
  2154	  1644	    82	  marker is counted wherever it appears: exactly one START, open result, PASS, and no FAIL. The
  2155	  1645	    83	  stage-3 note must come from `nvidia_rs` on the same BDF as the stage-2 note before it. Newer
  2156	  1646	    84	  archives print the loaded module's digest, which is checked against the archived one.
  2157	  1647	    85	  Adversarial fixtures (a FAIL behind a stray prefix, a second open result) now score FAIL.
  2158	  1648	    86	- **DMA.** On every Release, the teardown now runs in this order:
  2159	  1649	    87	  1. Clear bus mastering, verified by config readback. A failure parks (`dead0004`).
  2160	  1650	    88	  2. Wait, against a monotonic 100 ms deadline, until Device Status Transactions Pending
  2161	  1651	    89	     (GB20x config 0x68 bit 21) is clear. Otherwise park (`dead0007`).
  2162	  1652	    90	  3. Restore the flush pair to 0/0, verified (`dead0006` on failure).
  2163	  1653	    91	  4. Free the pages.
  2164	  1654	    92	
  2165	  1655	    93	  What this establishes, and what it assumes (Codex rounds 33–34):
  2166	  1656	    94	  - **Established.** The BME clear is confirmed by readback. Transactions Pending is observed
  2167	  1657	    95	    clear before a monotonic deadline; non-posted requests are what it covers.
  2168	  1658	    96	  - **Assumed, not yet evidenced on this setup.**
  2169	  1659	    97	    - The GPU's posted writes use TC0, so the BME readback completion orders them.
  2170	  1660	    98	    - The HDA function 01:00.1, which shares the VFIO group, issues no DMA to these buffers. It
  2171	  1661	    99	      has no guest driver, but that alone is not isolation.
  2172	  1662	   100	    - Physical ATS/PRI is disabled. The guest sees only 256 bytes of config space, which says
  2173	  1663	   101	      nothing about the host-side endpoint state.
  2174	  1664	   102	
  2175	  1665	   103	  These need endpoint and host evidence before the drain counts as proven.
  2176	  1666	   104	  Bare metal and live sessions need these re-established. Attempt 4's own teardown predates
  2177	  1667	   105	  this and left BME on (post-open command word `0x0107`); the capture shows no harm.
  2178	  1668	   106	- **Console.** The guest now sets `dmesg -n 1`, so kernel messages no longer interleave with
  2179	  1669	   107	  marker lines. Notes still reach the log through the dmesg replay. The guest also prints
  2180	  1670	   108	  `START_UPTIME`, and the scorer counts only stage records newer than it. Legacy logs without
  2181	  1671	   109	  that marker need both the live copy and the replay after START. The scorer additionally:
  2182	  1672	   110	  - rejects any split or partial marker;
  2183	  1673	   111	  - treats `NO_GPU`, `NO_NODE` and `INSMOD_FAIL` as failures;
  2184	  1674	   112	  - requires stage 2 before stage 3 by timestamp, on a valid BDF.
  2185	  1675	   113	
  2186	  1676	   114	  `tools/blackwell/test_vfio_score.py` holds 14 adversarial fixtures.
  2187	  1677	   115	
  2188	  1678	   116	## GPU state and safe return
  2189	  1679	   117	
  2190	  1680	   118	GSP-RM was unloaded and halted, and every buffer was released after the flush pair was restored.
  2191	  1681	   119	This is the cleanest end state of any run so far. Return the GPU by the usual procedure: reset
  2192	  1682	   120	while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
  2193	  1683	   121	
  2194	  1684	   122	## What this does not yet cover (the driver is not complete)
  2195	  1685	   123	
  2196	  1686	   124	- **Bring-up levels 2–8 on GB202 R595,** and the live R595 session (level ≥ 9). The live session
  2197	  1687	   125	  is gated off: the forwarding layer, session lock and teardown need finishing, and so does the
  2198	  1688	   126	  flush-pair handover for it (Codex round 28, S6).
  2199	  1689	   127	- **Bare-metal parity:**
  2200	  1690	   128	  - real ACPI data;
  2201	  1691	   129	  - chipset tables;
  2202	  1692	   130	  - the window-channel flag on display-less SKUs;
  2203	  1693	   131	  - PCIe Device Control and LTR. The config dumps from both guests are available for comparison.
  2204	  1694	   132	- **Repeatability:** one PASS is one sample.
  2205	  1695	
  2206	  1696	exec
  2207	  1697	/bin/bash -lc "rg -n 'ATTEMPT_|OPEN_RC|47530001 0000000[23]|CONFIG_(BEGIN|END)' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
  2208	  1698	 exited 127 in 0ms:
  2209	  1699	/bin/bash: line 1: rg: command not found
  2210	  1700	
  2211	  1701	exec
  2212	  1702	/bin/bash -lc "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '285,342p'" in /mnt/6tb/nvdriver
  2213	  1703	 succeeded in 0ms:
  2214	  1704	   285	    else {
  2215	  1705	   286	        u16 cmd = 0;
  2216	  1706	   287	        if (enable) pci_set_master(p->pdev);
  2217	  1707	   288	        else pci_clear_master(p->pdev);
  2218	  1708	   289	        /* Read the command register back: success means the device now reports the
  2219	  1709	   290	         * requested Bus Master Enable state (a dead device reads all ones). */
  2220	  1710	   291	        if (pci_read_config_word(p->pdev, PCI_COMMAND, &cmd) || cmd == 0xffff ||
  2221	  1711	   292	            !!(cmd & PCI_COMMAND_MASTER) != !!enable)
  2222	  1712	   293	            error = -EIO;
  2223	  1713	   294	    }
  2224	  1714	   295	    mutex_unlock(&p->access);
  2225	  1715	   296	    return error;
  2226	  1716	   297	}
  2227	  1717	   298	/* After Bus Master Enable was cleared: wait until the GB20x function reports no
  2228	  1718	   299	 * outstanding non-posted requests (Device Status Transactions Pending, the fixed
  2229	  1719	   300	 * NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS dword at 0x68, bit 21). Posted writes it issued
  2230	  1720	   301	 * earlier are already ordered ahead of the BME readback's completion (a completion may not
  2231	  1721	   302	 * pass a posted request). 0 when idle, -EBUSY when still pending after `timeout_us`,
  2232	  1722	   303	 * -EIO for an unreadable or dead function. */
  2233	  1723	   304	int nv_rs_pci_wait_no_pending(struct nv_rs_pci *p, u32 timeout_us)
  2234	  1724	   305	{
  2235	  1725	   306	    u32 v = 0;
  2236	  1726	   307	    int error = -EBUSY;
  2237	  1727	   308	    /* Monotonic deadline: idle must be observed by expiry (a clear seen later fails). */
  2238	  1728	   309	    u64 deadline = ktime_get_ns() + (u64)timeout_us * NSEC_PER_USEC;
  2239	  1729	   310	    if (!p) return -EINVAL;
  2240	  1730	   311	    mutex_lock(&p->access);
  2241	  1731	   312	    for (;;) {
  2242	  1732	   313	        u64 sampled;
  2243	  1733	   314	        if (nv_rs_pci_is_removed(p) || pci_read_config_dword(p->pdev, 0x68, &v) ||
  2244	  1734	   315	            v == 0xffffffff) {
  2245	  1735	   316	            error = -EIO;
  2246	  1736	   317	            break;
  2247	  1737	   318	        }
  2248	  1738	   319	        /* After the read: a clear that only arrived past the deadline does not count. */
  2249	  1739	   320	        sampled = ktime_get_ns();
  2250	  1740	   321	        if (!(v & (1u << 21))) {
  2251	  1741	   322	            error = sampled <= deadline ? 0 : -EBUSY;
  2252	  1742	   323	            break;
  2253	  1743	   324	        }
  2254	  1744	   325	        if (ktime_get_ns() > deadline)
  2255	  1745	   326	            break;
  2256	  1746	   327	        usleep_range(10, 20);
  2257	  1747	   328	    }
  2258	  1748	   329	    mutex_unlock(&p->access);
  2259	  1749	   330	    return error;
  2260	  1750	   331	}
  2261	  1751	   332	int nv_rs_pci_function_present(struct nv_rs_pci *p, u32 domain, u32 bus,
  2262	  1752	   333	                               u32 slot, u32 function, bool *present)
  2263	  1753	   334	{
  2264	  1754	   335	    struct pci_dev *target;
  2265	  1755	   336	    int error = 0;
  2266	  1756	   337	    if (!present) return -EINVAL;
  2267	  1757	   338	    *present = false;
  2268	  1758	   339	    /* Linux takes a signed int domain, an 8-bit bus and PCI_DEVFN(slot,fn).
  2269	  1759	   340	     * Validate before casts/macros: malformed addresses must never alias a BDF. */
  2270	  1760	   341	    if (!p || domain > INT_MAX || bus > 255 || slot > 31 || function > 7)
  2271	  1761	   342	        return -EINVAL;
  2272	  1762	
  2273	  1763	exec
  2274	  1764	/bin/bash -lc "rg --files --hidden --no-ignore target | rg 'pci-fixtures|pci_fixtures|test_pci_adapter' | head -50" in /mnt/6tb/nvdriver
  2275	  1765	 succeeded in 0ms:
  2276	  1766	/bin/bash: line 1: rg: command not found
  2277	  1767	/bin/bash: line 1: rg: command not found
  2278	  1768	
  2279	  1769	exec
  2280	  1770	/bin/bash -lc "grep -anE 'ATTEMPT_|OPEN_RC|47530001 0000000[23]|CONFIG_(BEGIN|END)|GB202_R595_OPEN_' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
  2281	  1771	 succeeded in 0ms:
  2282	  1772	439:GB202_R595_ATTEMPT_START level=1
  2283	  1773	452:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  2284	  1774	459:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  2285	  1775	460:GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  2286	  1776	462:GB202_R595_CONFIG_BEGIN
  2287	  1777	476:GB202_R595_CONFIG_END
  2288	  1778	484:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  2289	  1779	491:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  2290	  1780	493:GB202_R595_ATTEMPT_PASS
  2291	  1781	
  2292	  1782	exec
  2293	  1783	/bin/bash -lc 'type -P tcc; type -P clang; type -P lli; ls /usr/bin/lli*' in /mnt/6tb/nvdriver
  2294	  1784	 exited 2 in 0ms:
  2295	  1785	ls: cannot access '/usr/bin/lli*': No such file or directory
  2296	  1786	
  2297	  1787	exec
  2298	  1788	/bin/bash -lc "grep -nEi 'pending|deadline|slow|drain|ktime|delay|clock' src/nvidia/kernel/{pci-fixtures.c,pci_mock.h}" in /mnt/6tb/nvdriver
  2299	  1789	 succeeded in 0ms:
  2300	  1790	src/nvidia/kernel/pci-fixtures.c:73: /* Drain wait: Transactions Pending (0x68 bit 21) clear -> 0; stuck -> -EBUSY by the
  2301	  1791	src/nvidia/kernel/pci-fixtures.c:74:  * deadline; a read that returns clear only after the deadline -> -EBUSY. */
  2302	  1792	src/nvidia/kernel/pci-fixtures.c:76: config_space[0x68/4]=0;CHECK(!nv_rs_pci_wait_no_pending(lease,100));
  2303	  1793	src/nvidia/kernel/pci-fixtures.c:77: config_space[0x68/4]=1u<<21;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
  2304	  1794	src/nvidia/kernel/pci-fixtures.c:78: config_space[0x68/4]=0;nv_rs_mock_config_read_ns=200000;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
  2305	  1795	src/nvidia/kernel/pci-fixtures.c:79: nv_rs_mock_config_read_ns=0;config_read_error=1;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EIO);config_read_error=0;lookup_device=NULL;p.bme_stuck=true;CHECK(!nv_rs_pci_bus_master(lease,true));CHECK(nv_rs_pci_bus_master(lease,false)==-EIO&&p.master);p.bme_stuck=false;CHECK(!nv_rs_pci_bus_master(lease,true)&&p.master);CHECK(nv_rs_pci_get(lease));nv_rs_pci_mark_removed(lease);CHECK(nv_rs_pci_is_removed(lease));CHECK(nv_rs_pci_read32(lease,0,&v)==-ENODEV);CHECK(nv_rs_pci_write32(lease,0,0)==-ENODEV);CHECK(nv_rs_pci_dma_acquire(lease,32)==-ENODEV);CHECK(nv_rs_pci_bus_master(lease,true)==-ENODEV);
  2306	  1796	src/nvidia/kernel/pci_mock.h:25:/* Time for the PCI drain wait (nv_rs_pci_wait_no_pending): a monotonic counter that the
  2307	  1797	src/nvidia/kernel/pci_mock.h:26: * mock sleep advances, so deadlines expire deterministically in tests. */
  2308	  1798	src/nvidia/kernel/pci_mock.h:31:/* Simulated duration of one config read (a slow read can cross a deadline). */
  2309	  1799	src/nvidia/kernel/pci_mock.h:33:static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
  2310	  1800	
  2311	  1801	exec
  2312	  1802	/bin/bash -lc 'head -40 src/nvidia/kernel/pci-fixtures.c; tail -40 src/nvidia/kernel/pci-fixtures.c' in /mnt/6tb/nvdriver
  2313	  1803	 succeeded in 0ms:
  2314	  1804	#define NV_RS_PCI_HOST_FIXTURE
  2315	  1805	#include "../../../kernel-open/nvidia/pci_adapter.c"
  2316	  1806	#include <stdio.h>
  2317	  1807	static struct pci_driver own={"nvidia_rs"},other={"nvidia"};
  2318	  1808	static unsigned int checks;
  2319	  1809	#define CHECK(v) do{assert(v);checks++;}while(0)
  2320	  1810	static struct pci_dev initial(void){struct pci_dev p={0};p.driver=&own;p.vendor=0x10de;p.class=0x030200;p.references=1;p.start=0x100000;p.length=sizeof mmio;p.flags=IORESOURCE_MEM;return p;}
  2321	  1811	static void clean(struct pci_dev*p){CHECK(p->references==1&&p->enables==0&&p->region==0&&p->mappings==0&&allocations==0);}
  2322	  1812	int main(void){
  2323	  1813	 struct pci_dev p=initial();struct nv_rs_pci *lease=(void*)1;current=&p;(void)current;
  2324	  1814	 p.driver=&other;CHECK(nv_rs_pci_open(&p,&lease)==-EPERM&&lease==NULL);clean(&p);
  2325	  1815	 p=initial();p.class=0x030100;CHECK(nv_rs_pci_open(&p,&lease)==-ENODEV);clean(&p);
  2326	  1816	 p=initial();p.length=0xa00;CHECK(nv_rs_pci_open(&p,&lease)==-ENXIO);clean(&p);
  2327	  1817	 for(fail_at=1;fail_at<=5;fail_at++){p=initial();lease=(void*)1;CHECK(nv_rs_pci_open(&p,&lease)!=0&&lease==NULL);clean(&p);}fail_at=0;
  2328	  1818	 p=initial();CHECK(!nv_rs_pci_open(&p,&lease));CHECK(p.references==2&&p.region&&p.enables==1&&p.mappings==1);CHECK(p.dev.mask==UINT32_MAX);
  2329	  1819	 struct pci_dev second=initial();
  2330	  1820	 struct nv_rs_pci *second_lease=NULL;
  2331	  1821	 CHECK(!nv_rs_pci_open(&second,&second_lease));
  2332	  1822	 unsigned long first_flags=nv_rs_pci_timer_irq_lock(lease);
  2333	  1823	 CHECK(lease->timer_irq.held&&!second_lease->timer_irq.held);
  2334	  1824	 unsigned long fifo_flags=nv_rs_pci_fifo_irq_lock(lease);
  2335	  1825	 CHECK(lease->fifo_irq.held&&!second_lease->fifo_irq.held);
  2336	  1826	 nv_rs_pci_fifo_irq_unlock(lease,fifo_flags);
  2337	  1827	 CHECK(!lease->fifo_irq.held&&lease->timer_irq.held);
  2338	  1828	 unsigned long second_flags=nv_rs_pci_timer_irq_lock(second_lease);
  2339	  1829	 nv_rs_pci_timer_irq_unlock(lease,first_flags);
  2340	  1830	 CHECK(!lease->timer_irq.held&&second_lease->timer_irq.held);
  2341	  1831	 nv_rs_pci_timer_irq_unlock(second_lease,second_flags);
  2342	  1832	 CHECK(!second_lease->timer_irq.held);
  2343	  1833	 nv_rs_pci_put(second_lease);
  2344	  1834	 CHECK(second.references==1&&!second.enables&&!second.region&&!second.mappings&&allocations==1);
  2345	  1835	 u64 mapped=1,physical=2,extent=3;
  2346	  1836	 CHECK(!nv_rs_pci_bar0_info(lease,&mapped,&physical,&extent));
  2347	  1837	 CHECK(mapped==(u64)(unsigned long)mmio&&physical==p.start&&extent==p.length);
  2348	  1838	 CHECK(mmio_reads==0&&mmio_writes==0);
  2349	  1839	 CHECK(nv_rs_pci_bar0_info(lease,NULL,&physical,&extent)==-EINVAL);
  2350	  1840	 CHECK(nv_rs_pci_bar0_info(NULL,&mapped,&physical,&extent)==-EINVAL);
  2351	  1841	 p.disconnected=true;CHECK(nv_rs_pci_bar0_info(lease,&mapped,&physical,&extent)==-ENODEV);p.disconnected=false;
  2352	  1842	 /* Lookup never acquires resources or changes another driver's device. */
  2353	  1843	 struct pci_dev target=initial();target.driver=&other;target.domain=0x12345;target.bus=255;target.slot=31;target.function=7;lookup_device=&target;
  2354	  1844	 target.disconnected=true;CHECK(!nv_rs_pci_function_present(lease,target.domain,target.bus,target.slot,target.function,&present)&&!present);CHECK(target.references==1&&lookup_gets==lookup_puts);target.disconnected=false;
  2355	  1845	 queries=lookup_calls;
  2356	  1846	 const u32 bad[][4]={{0x80000000u,0,0,0},{UINT32_MAX,0,0,0},{0,256,0,0},{0,0,32,0},{0,0,0,8}};
  2357	  1847	 for(unsigned int i=0;i<sizeof bad/sizeof bad[0];i++){present=true;CHECK(nv_rs_pci_function_present(lease,bad[i][0],bad[i][1],bad[i][2],bad[i][3],&present)==-EINVAL&&!present);}
  2358	  1848	 CHECK(lookup_calls==queries);CHECK(nv_rs_pci_function_present(lease,0,0,0,0,NULL)==-EINVAL);CHECK(nv_rs_pci_function_present(NULL,0,0,0,0,&present)==-EINVAL&&!present);
  2359	  1849	 target.domain=INT_MAX;CHECK(!nv_rs_pci_function_present(lease,target.domain,target.bus,target.slot,target.function,&present)&&present);CHECK(target.references==1&&lookup_gets==lookup_puts);
  2360	  1850	 /* Config reads are separate from presence and preserve absent/error values. */
  2361	  1851	 u32 cfg=0;config_space[0xffc/4]=UINT32_MAX;
  2362	  1852	 CHECK(!nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0xffc,&cfg)&&cfg==UINT32_MAX);
  2363	  1853	 CHECK(target.references==1&&lookup_gets==lookup_puts&&config_reads==1);
  2364	  1854	 cfg=123;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,6,0,&cfg)==-ENOENT&&cfg==0);
  2365	  1855	 target.disconnected=true;cfg=123;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0,&cfg)==-ENODEV&&cfg==0);target.disconnected=false;
  2366	  1856	 config_read_error=0x86;cfg=123;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0,&cfg)==-EIO&&cfg==0);config_read_error=0;
  2367	  1857	 CHECK(target.references==1&&lookup_gets==lookup_puts);
  2368	  1858	 queries=lookup_calls;CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,1,&cfg)==-EINVAL);CHECK(nv_rs_pci_read_config32(lease,target.domain,target.bus,target.slot,target.function,0x1000,&cfg)==-ERANGE);
  2369	  1859	 for(unsigned int i=0;i<sizeof bad/sizeof bad[0];i++)CHECK(nv_rs_pci_read_config32(lease,bad[i][0],bad[i][1],bad[i][2],bad[i][3],0,&cfg)==-EINVAL);
  2370	  1860	 CHECK(lookup_calls==queries);CHECK(nv_rs_pci_read_config32(lease,0,0,0,0,0,NULL)==-EINVAL);
  2371	  1861	 CHECK(!mmio_reads&&!mmio_writes&&target.enables==0&&target.region==0&&target.mappings==0);
  2372	  1862	 /* Looking up our own owned device balances its extra temporary reference too. */
  2373	  1863	 lookup_device=&p;CHECK(!nv_rs_pci_function_present(lease,0,0,0,0,&present)&&present);CHECK(p.references==2);
  2374	  1864	 lookup_device=NULL;
  2375	  1865	 u32 v=0xabcdef;CHECK(nv_rs_pci_read32(lease,1,&v)==-EINVAL&&v==0xabcdef);CHECK(nv_rs_pci_read32(lease,sizeof mmio,&v)==-ERANGE);
  2376	  1866	 CHECK(!nv_rs_pci_write32(lease,4,0x12345678));CHECK(!nv_rs_pci_read32(lease,4,&v)&&v==0x12345678);CHECK(!nv_rs_pci_flush32(lease,4,&v));
  2377	  1867	 CHECK(!nv_rs_pci_dma_acquire(lease,48));CHECK(!nv_rs_pci_dma_acquire(lease,48));CHECK(nv_rs_pci_negotiate_dma(lease,32)==-EBUSY);CHECK(nv_rs_pci_dma_acquire(lease,32)==-EBUSY);CHECK(p.dev.mask==((1ULL<<48)-1));
  2378	  1868	 nv_rs_pci_dma_release(lease);CHECK(nv_rs_pci_negotiate_dma(lease,32)==-EBUSY);nv_rs_pci_dma_release(lease);CHECK(!nv_rs_pci_negotiate_dma(lease,32));
  2379	  1869	 CHECK(nv_rs_pci_negotiate_dma(lease,0)==-EINVAL);CHECK(nv_rs_pci_negotiate_dma(lease,65)==-EINVAL);
  2380	  1870	 CHECK(!nv_rs_pci_bus_master(lease,true)&&p.master);CHECK(!nv_rs_pci_bus_master(lease,false)&&!p.master);
  2381	  1871	 /* Drain wait: Transactions Pending (0x68 bit 21) clear -> 0; stuck -> -EBUSY by the
  2382	  1872	  * deadline; a read that returns clear only after the deadline -> -EBUSY. */
  2383	  1873	 lookup_device=&p;
  2384	  1874	 config_space[0x68/4]=0;CHECK(!nv_rs_pci_wait_no_pending(lease,100));
  2385	  1875	 config_space[0x68/4]=1u<<21;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
  2386	  1876	 config_space[0x68/4]=0;nv_rs_mock_config_read_ns=200000;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EBUSY);
  2387	  1877	 nv_rs_mock_config_read_ns=0;config_read_error=1;CHECK(nv_rs_pci_wait_no_pending(lease,100)==-EIO);config_read_error=0;lookup_device=NULL;p.bme_stuck=true;CHECK(!nv_rs_pci_bus_master(lease,true));CHECK(nv_rs_pci_bus_master(lease,false)==-EIO&&p.master);p.bme_stuck=false;CHECK(!nv_rs_pci_bus_master(lease,true)&&p.master);CHECK(nv_rs_pci_get(lease));nv_rs_pci_mark_removed(lease);CHECK(nv_rs_pci_is_removed(lease));CHECK(nv_rs_pci_read32(lease,0,&v)==-ENODEV);CHECK(nv_rs_pci_write32(lease,0,0)==-ENODEV);CHECK(nv_rs_pci_dma_acquire(lease,32)==-ENODEV);CHECK(nv_rs_pci_bus_master(lease,true)==-ENODEV);
  2388	  1878	 queries=lookup_calls;present=true;CHECK(nv_rs_pci_function_present(lease,0,0,0,0,&present)==-ENODEV&&!present&&lookup_calls==queries);
  2389	  1879	 mapped=11;physical=22;extent=33;CHECK(nv_rs_pci_bar0_info(lease,&mapped,&physical,&extent)==-ENODEV);
  2390	  1880	 CHECK(mapped==11&&physical==22&&extent==33);
  2391	  1881	 nv_rs_pci_put(lease);CHECK(p.references==2&&p.region==1);nv_rs_pci_put(lease);clean(&p);CHECK(!p.master);CHECK(warnings==0);
  2392	  1882	 printf("{\"production_pci_mock_checks\":%u,\"physical_device_access\":false}\n",checks);return 0;
  2393	  1883	}
  2394	  1884	
  2395	  1885	exec
  2396	  1886	/bin/bash -lc "find target -iname '*pci*fixture*' -o -iname '*pci*adapter*' | head -50" in /mnt/6tb/nvdriver
  2397	  1887	 succeeded in 0ms:
  2398	  1888	target/vm-module/pci_adapter.c
  2399	  1889	target/vm-module/.pci_adapter.o.cmd
  2400	  1890	target/vm-module/pci_adapter.o
  2401	  1891	target/vm-module/pci_adapter.h
  2402	  1892	
  2403	  1893	exec
  2404	  1894	/bin/bash -lc "nl -ba src/nvidia/kernel/pci_mock.h | sed -n '23,35p;70,79p'; ls /usr/src" in /mnt/6tb/nvdriver
  2405	  1895	 succeeded in 0ms:
  2406	  1896	    23	#define container_of(ptr,type,field) ((type*)((char*)(ptr)-offsetof(type,field)))
  2407	  1897	    24	struct mutex {int placeholder;};
  2408	  1898	    25	/* Time for the PCI drain wait (nv_rs_pci_wait_no_pending): a monotonic counter that the
  2409	  1899	    26	 * mock sleep advances, so deadlines expire deterministically in tests. */
  2410	  1900	    27	#ifndef NSEC_PER_USEC
  2411	  1901	    28	#define NSEC_PER_USEC 1000ULL
  2412	  1902	    29	#endif
  2413	  1903	    30	static unsigned long long nv_rs_mock_now_ns;
  2414	  1904	    31	/* Simulated duration of one config read (a slow read can cross a deadline). */
  2415	  1905	    32	static unsigned long long nv_rs_mock_config_read_ns;
  2416	  1906	    33	static unsigned long long ktime_get_ns(void){return nv_rs_mock_now_ns;}
  2417	  1907	    34	static void usleep_range(unsigned long lo,unsigned long hi){(void)hi;nv_rs_mock_now_ns+=lo*1000ULL;}
  2418	  1908	    35	static void mutex_init(struct mutex*m){(void)m;}
  2419	  1909	    70	 lookup_gets++;return pci_dev_get(lookup_device);
  2420	  1910	    71	}
  2421	  1911	    72	static int pci_read_config_dword(struct pci_dev*p,unsigned int offset,u32*value){
  2422	  1912	    73	 assert(p==lookup_device&&offset<=0xffc&&!(offset&3));config_reads++;nv_rs_mock_now_ns+=nv_rs_mock_config_read_ns;
  2423	  1913	    74	 *value=config_read_error?UINT32_MAX:config_space[offset/4];return config_read_error;
  2424	  1914	    75	}
  2425	  1915	    76	static unsigned long pci_resource_flags(struct pci_dev*p,int bar){(void)bar;return p->flags;}
  2426	  1916	    77	static resource_size_t pci_resource_start(struct pci_dev*p,int bar){(void)bar;return p->start;}
  2427	  1917	    78	static resource_size_t pci_resource_len(struct pci_dev*p,int bar){(void)bar;return p->length;}
  2428	  1918	    79	static int pci_enable_device_mem(struct pci_dev*p){if(fail_at==2)return -EIO;p->enables++;return 0;}
  2429	  1919	linux-headers-7.0.0-43
  2430	  1920	linux-headers-7.0.0-43-generic
  2431	  1921	linux-headers-7.0.0-44
  2432	  1922	linux-headers-7.0.0-44-generic
  2433	  1923	nvidia-595.99.02
  2434	  1924	python3.14
  2435	  1925	
  2436	  1926	exec
  2437	  1927	/bin/bash -lc "python3 -B - <<'PY'
  2438	  1928	import os,subprocess
  2439	  1929	a,b=[os.memfd_create('fixture') for _ in range(2)]
  2440	  1930	pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
  2441	  1931	subprocess.run(['cc','-pipe','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
  2442	  1932	subprocess.run(['cc','-x','none',pa,'-o',pb],pass_fds=(a,b),check=True)
  2443	  1933	subprocess.run([pb],pass_fds=(b,),check=True)
  2444	  1934	PY" in /mnt/6tb/nvdriver
  2445	  1935	 exited 1 in 0ms:
  2446	  1936	In file included from src/nvidia/kernel/pci-fixtures.c:2:
  2447	  1937	src/nvidia/kernel/../../../kernel-open/nvidia/pci_adapter.c:4:10: fatal error: pci_mock.h: No such file or directory
  2448	  1938	    4 | #include "pci_mock.h"
  2449	  1939	      |          ^~~~~~~~~~~~
  2450	  1940	compilation terminated.
  2451	  1941	Traceback (most recent call last):
  2452	  1942	  File "<stdin>", line 4, in <module>
  2453	  1943	  File "/usr/lib/python3.14/subprocess.py", line 578, in run
  2454	  1944	    raise CalledProcessError(retcode, process.args,
  2455	  1945	                             output=stdout, stderr=stderr)
  2456	  1946	subprocess.CalledProcessError: Command '['cc', '-pipe', '-c', 'src/nvidia/kernel/pci-fixtures.c', '-o', '/proc/self/fd/3']' returned non-zero exit status 1.
  2457	  1947	
  2458	  1948	exec
  2459	  1949	/bin/bash -lc "python3 -B - <<'PY'
  2460	  1950	import runpy, os, subprocess, sys, json
  2461	  1951	from pathlib import Path
  2462	  1952	t=runpy.run_path('tools/blackwell/test_vfio_score.py')
  2463	  1953	def verdict(log, rc='0'):
  2464	  1954	    fds=[os.memfd_create('input') for _ in range(2)]
  2465	  1955	    try:
  2466	  1956	        for fd,s in zip(fds,(log,rc)): os.write(fd,s.encode())
  2467	  1957	        r=subprocess.run([sys.executable,'-B',str(t['PLAN']),'--score',*(f'/proc/self/fd/{fd}' for fd in fds)],pass_fds=fds,capture_output=True,text=True)
  2468	  1958	        v=json.loads(r.stdout)['verdict']
  2469	  1959	        assert r.returncode==int(v=='FAIL')
  2470	  1960	        return v
  2471	  1961	    finally:
  2472	  1962	        for fd in fds: os.close(fd)
  2473	  1963	t['main'].__globals__['verdict']=verdict
  2474	  1964	assert t['main']()==0
  2475	  1965	base=t['PASS_LOG'].read_text()
  2476	  1966	stale=t['stale_stages'](base)
  2477	  1967	s2,s3=[x for x in stale.splitlines() if x.endswith(('bringup note 47530001 00000002','bringup note 47530001 00000003'))][:2]
  2478	  1968	print('stale legacy, second replay after CONFIG_END:',verdict(stale.replace('GB202_R595_ATTEMPT_PASS',s2+'\\n'+s3+'\\nGB202_R595_ATTEMPT_PASS')))
  2479	  1969	print('ASCII hex domain, Unicode function, function 8:',*[verdict(base.replace('0000:00:03.0',b)) for b in ('000a:00:03.7','0000:00:03.０','0000:00:03.8')])
  2480	  1970	# Only stage 2 predates the sample; stage 3 is observed later. Stale stage 2
  2481	  1971	# is visible before START. After the config dump there is only a replay of it.
  2482	  1972	digest=Path('target/vm-gb202/module.sha256').read_text().strip()
  2483	  1973	modern=base.replace(s2+'\\n','',1).replace(s3+'\\n','',1)
  2484	  1974	start='GB202_R595_ATTEMPT_START level=1'
  2485	  1975	modern=modern.replace(start,s2+'\\n'+start+'\\nGB202_R595_MODULE_SHA256='+digest+'\\nGB202_R595_START_UPTIME=3.66')
  2486	  1976	print('modern, pre-START stage 2 at 3.660162, only replay in window; sample at 3.669:',verdict(modern))
  2487	  1977	print('modern same log, uptime 3.67:',verdict(modern.replace('START_UPTIME=3.66','START_UPTIME=3.67')))
  2488	  1978	PY" in /mnt/6tb/nvdriver
  2489	  1979	 succeeded in 402ms:
  2490	  1980	ok  attempt 4 as captured: PASS (want PASS)
  2491	  1981	ok  attempt 4, QEMU rc 124: FAIL (want FAIL)
  2492	  1982	ok  FAIL appended to the splitting printk: FAIL (want FAIL)
  2493	  1983	ok  FAIL behind a stray prefix: FAIL (want FAIL)
  2494	  1984	ok  second open result split after GB202_: FAIL (want FAIL)
  2495	  1985	ok  open and PASS before START: FAIL (want FAIL)
  2496	  1986	ok  stage notes quoted by another driver: FAIL (want FAIL)
  2497	  1987	ok  contradictory module digests: FAIL (want FAIL)
  2498	  1988	ok  FAIL split after G: FAIL (want FAIL)
  2499	  1989	ok  FAIL split after GB20: FAIL (want FAIL)
  2500	  1990	ok  NO_NODE present: FAIL (want FAIL)
  2501	  1991	ok  INSMOD_FAIL present: FAIL (want FAIL)
  2502	  1992	ok  stage records moved before START (replay only after): FAIL (want FAIL)
  2503	  1993	ok  full-width domain digits in the BDF: FAIL (want FAIL)
  2504	  1994	stale legacy, second replay after CONFIG_END: PASS
  2505	  1995	ASCII hex domain, Unicode function, function 8: PASS FAIL FAIL
  2506	  1996	modern, pre-START stage 2 at 3.660162, only replay in window; sample at 3.669: PASS
  2507	  1997	modern same log, uptime 3.67: FAIL
  2508	  1998	
  2509	  1999	exec
  2510	  2000	/bin/bash -lc "python3 -B - <<'PY'
  2511	  2001	import os,subprocess
  2512	  2002	a,b=[os.memfd_create('fixture') for _ in range(2)]
  2513	  2003	pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
  2514	  2004	subprocess.run(['cc','-pipe','-Isrc/nvidia/kernel','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
  2515	  2005	subprocess.run(['cc',pa,'-o',pb],pass_fds=(a,b),check=True)
  2516	  2006	subprocess.run([pb],pass_fds=(b,),check=True)
  2517	  2007	PY" in /mnt/6tb/nvdriver
  2518	  2008	 exited 1 in 53ms:
  2519	  2009	Cannot create temporary file in ./: Read-only file system
  2520	  2010	Traceback (most recent call last):
  2521	  2011	  File "<stdin>", line 5, in <module>
  2522	  2012	  File "/usr/lib/python3.14/subprocess.py", line 578, in run
  2523	  2013	    raise CalledProcessError(retcode, process.args,
  2524	  2014	                             output=stdout, stderr=stderr)
  2525	  2015	subprocess.CalledProcessError: Command '['cc', '/proc/self/fd/3', '-o', '/proc/self/fd/4']' died with <Signals.SIGABRT: 6>.
  2526	  2016	
  2527	  2017	exec
  2528	  2018	/bin/bash -lc "python3 -B - <<'PY'
  2529	  2019	import os,subprocess
  2530	  2020	a,b=[os.memfd_create('fixture') for _ in range(2)]
  2531	  2021	pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
  2532	  2022	subprocess.run(['cc','-pipe','-Isrc/nvidia/kernel','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
  2533	  2023	def obj(x): return subprocess.check_output(['cc','-print-file-name='+x],text=True).strip()
  2534	  2024	subprocess.run(['ld','-o',pb,'-dynamic-linker','/lib64/ld-linux-x86-64.so.2',obj('crt1.o'),obj('crti.o'),pa,'-lc',obj('crtn.o')],pass_fds=(a,b),check=True)
  2535	  2025	subprocess.run([pb],pass_fds=(b,),check=True)
  2536	  2026	PY" in /mnt/6tb/nvdriver
  2537	  2027	 exited 1 in 6ms:
  2538	  2028	Traceback (most recent call last):
  2539	  2029	  File "<stdin>", line 7, in <module>
  2540	  2030	  File "/usr/lib/python3.14/subprocess.py", line 555, in run
  2541	  2031	    with Popen(*popenargs, **kwargs) as process:
  2542	  2032	         ~~~~~^^^^^^^^^^^^^^^^^^^^^^
  2543	  2033	  File "/usr/lib/python3.14/subprocess.py", line 1039, in __init__
  2544	  2034	    self._execute_child(args, executable, preexec_fn, close_fds,
  2545	  2035	    ~~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  2546	  2036	                        pass_fds, cwd, env,
  2547	  2037	                        ^^^^^^^^^^^^^^^^^^^
  2548	  2038	    ...<5 lines>...
  2549	  2039	                        gid, gids, uid, umask,
  2550	  2040	                        ^^^^^^^^^^^^^^^^^^^^^^
  2551	  2041	                        start_new_session, process_group)
  2552	  2042	                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  2553	  2043	  File "/usr/lib/python3.14/subprocess.py", line 1990, in _execute_child
  2554	  2044	    raise child_exception_type(errno_num, err_msg, err_filename)
  2555	  2045	PermissionError: [Errno 13] Permission denied: '/proc/self/fd/4'
  2556	  2046	
  2557	  2047	exec
  2558	  2048	/bin/bash -lc "python3 -B - <<'PY'
  2559	  2049	import os, subprocess, ctypes
  2560	  2050	a,b=[os.memfd_create('fixture') for _ in range(2)]
  2561	  2051	pa,pb=(f'/proc/self/fd/{fd}' for fd in (a,b))
  2562	  2052	subprocess.run(['cc','-pipe','-fPIC','-Isrc/nvidia/kernel','-c','src/nvidia/kernel/pci-fixtures.c','-o',pa],pass_fds=(a,),check=True)
  2563	  2053	subprocess.run(['ld','-shared','-o',pb,pa,'-lc'],pass_fds=(a,b),check=True)
  2564	  2054	print('fixture rc',ctypes.CDLL(pb).main())
  2565	  2055	PY" in /mnt/6tb/nvdriver
  2566	  2056	 succeeded in 0ms:
  2567	  2057	fixture rc 0
  2568	  2058	{"production_pci_mock_checks":103,"physical_device_access":false}
  2569	  2059	
  2570	  2060	web search: 
  2571	  2061	web search: https://raw.githubusercontent.com/torvalds/linux/master/fs/proc/uptime.c
  2572	  2062	codex
  2573	  2063	| Severity | Finding | Evidence (file:line) | Fix |
  2574	  2064	|---|---|---|---|
  2575	  2065	| High | **Legacy false PASS.** I moved both live stage records before START and duplicated their replay after CONFIG_END. The scorer counted two copies of each stage even though neither appeared live during the attempt. | [vfio_gb202_plan.py:291](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:291), [test_vfio_score.py:32](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:32) | Require each stage once between START and OPEN_RC and again with the identical timestamp and BDF between CONFIG_END and PASS. Add the duplicate-replay fixture. |
  2576	  2066	| High | **Uptime false PASS.** A pre-START stage 2 at `3.660162`, replayed after `START_UPTIME=3.66`, scored PASS with a fresh stage 3. A sample taken at `3.669` prints `3.66`, so the comparison accepts evidence older than the sample. | [build_gb202_initramfs.sh:48](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:48), [vfio_gb202_plan.py:290](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:290), [Linux uptime formatter](https://raw.githubusercontent.com/torvalds/linux/master/fs/proc/uptime.c) | Emit a boundary record into the kernel log before `insmod` and require both stages to follow it in the replay. |
  2577	  2067	| Verified | All 14 scorer fixtures returned their expected verdicts. ASCII `000a:00:03.7` passed. A full-width domain, a full-width function digit, and function `8` each failed. | [vfio_gb202_plan.py:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [test_vfio_score.py:83](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:83) | None. |
  2578	  2068	| Verified | The PCI poll samples time after the config read. All 103 host fixture checks passed, including clear (`0`), stuck (`-EBUSY`), late clear (`-EBUSY`), and read error (`-EIO`). | [pci_adapter.c:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [pci-fixtures.c:76](/mnt/6tb/nvdriver/src/nvidia/kernel/pci-fixtures.c:76), [pci_mock.h:73](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:73) | None. |
  2579	  2069	| Verified | The report identifies TC0, HDA quiescence, and disabled physical ATS/PRI as assumptions. It also states that attempt 4 predates the drain. | [attempt-4-analysis.md:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [attempt-4-analysis.md:104](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:104) | None. |
  2580	  2070	
  2581	  2071	OPEN
  2582	  2072	tokens used
  2583	  2073	31,228
  2584	  2074	| Severity | Finding | Evidence (file:line) | Fix |
  2585	  2075	|---|---|---|---|
  2586	  2076	| High | **Legacy false PASS.** I moved both live stage records before START and duplicated their replay after CONFIG_END. The scorer counted two copies of each stage even though neither appeared live during the attempt. | [vfio_gb202_plan.py:291](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:291), [test_vfio_score.py:32](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:32) | Require each stage once between START and OPEN_RC and again with the identical timestamp and BDF between CONFIG_END and PASS. Add the duplicate-replay fixture. |
  2587	  2077	| High | **Uptime false PASS.** A pre-START stage 2 at `3.660162`, replayed after `START_UPTIME=3.66`, scored PASS with a fresh stage 3. A sample taken at `3.669` prints `3.66`, so the comparison accepts evidence older than the sample. | [build_gb202_initramfs.sh:48](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:48), [vfio_gb202_plan.py:290](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:290), [Linux uptime formatter](https://raw.githubusercontent.com/torvalds/linux/master/fs/proc/uptime.c) | Emit a boundary record into the kernel log before `insmod` and require both stages to follow it in the replay. |
  2588	  2078	| Verified | All 14 scorer fixtures returned their expected verdicts. ASCII `000a:00:03.7` passed. A full-width domain, a full-width function digit, and function `8` each failed. | [vfio_gb202_plan.py:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [test_vfio_score.py:83](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:83) | None. |
  2589	  2079	| Verified | The PCI poll samples time after the config read. All 103 host fixture checks passed, including clear (`0`), stuck (`-EBUSY`), late clear (`-EBUSY`), and read error (`-EIO`). | [pci_adapter.c:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [pci-fixtures.c:76](/mnt/6tb/nvdriver/src/nvidia/kernel/pci-fixtures.c:76), [pci_mock.h:73](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:73) | None. |
  2590	  2080	| Verified | The report identifies TC0, HDA quiescence, and disabled physical ATS/PRI as assumptions. It also states that attempt 4 predates the drain. | [attempt-4-analysis.md:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [attempt-4-analysis.md:104](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:104) | None. |
  2591	  2081	
  2592	  2082	OPEN
  2593	
  2594	exec
  2595	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
  2596	 succeeded in 0ms:
  2597	     1	#!/usr/bin/env python3
  2598	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
  2599	     3	
  2600	     4	    python3 tools/blackwell/test_vfio_score.py
  2601	     5	
  2602	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
  2603	     7	"""
  2604	     8	from __future__ import annotations
  2605	     9	
  2606	    10	import json
  2607	    11	import subprocess
  2608	    12	import sys
  2609	    13	import tempfile
  2610	    14	from pathlib import Path
  2611	    15	
  2612	    16	ROOT = Path(__file__).resolve().parents[2]
  2613	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
  2614	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
  2615	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  2616	    20	
  2617	    21	
  2618	    22	def verdict(text: str, rc: str = "0") -> str:
  2619	    23	    with tempfile.TemporaryDirectory() as d:
  2620	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
  2621	    25	        log.write_text(text)
  2622	    26	        rcf.write_text(rc + "\n")
  2623	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
  2624	    28	                             capture_output=True, text=True).stdout
  2625	    29	        return json.loads(out)["verdict"]
  2626	    30	
  2627	    31	
  2628	    32	def stale_stages(base: str) -> str:
  2629	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
  2630	    34	    lines = base.split("\n")
  2631	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  2632	    36	    moved = []
  2633	    37	    for stage in ("00000002", "00000003"):
  2634	    38	        for k in range(start + 1, len(lines)):
  2635	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
  2636	    40	                moved.append(lines.pop(k))
  2637	    41	                break
  2638	    42	    return "\n".join(lines[:start] + moved + lines[start:])
  2639	    43	
  2640	    44	
  2641	    45	def dup_replay(base: str) -> str:
  2642	    46	    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
  2643	    47	    moved = stale_stages(base)
  2644	    48	    lines = moved.split("\n")
  2645	    49	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  2646	    50	    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
  2647	    51	    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])
  2648	    52	
  2649	    53	
  2650	    54	def boundary_case(base: str, stage2_before: bool) -> str:
  2651	    55	    """A newer-archive log: the boundary record in the replay, stages around it."""
  2652	    56	    lines = base.split("\n")
  2653	    57	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  2654	    58	    bnd = "[    0.440000] nvrs-attempt-boundary"
  2655	    59	    if stage2_before:
  2656	    60	        # Stage 2 replayed before the boundary (and with an older timestamp).
  2657	    61	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
  2658	    62	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
  2659	    63	        lines.insert(ce + 2, bnd)
  2660	    64	    else:
  2661	    65	        lines.insert(ce + 1, bnd)
  2662	    66	    return "\n".join(lines)
  2663	    67	
  2664	    68	
  2665	    69	def main() -> int:
  2666	    70	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
  2667	    71	    assert base.count(SPLIT) == 1
  2668	    72	    cases = {
  2669	    73	        "attempt 4 as captured": (base, "PASS"),
  2670	    74	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
  2671	    75	        "FAIL appended to the splitting printk": (
  2672	    76	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  2673	    77	        "FAIL behind a stray prefix": (
  2674	    78	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  2675	    79	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
  2676	    80	            "FAIL"),
  2677	    81	        "second open result split after GB202_": (
  2678	    82	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  2679	    83	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  2680	    84	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  2681	    85	        "open and PASS before START": (
  2682	    86	            base.replace("GB202_R595_ATTEMPT_START level=1",
  2683	    87	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
  2684	    88	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
  2685	    89	        "stage notes quoted by another driver": (
  2686	    90	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
  2687	    91	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
  2688	    92	            "FAIL"),
  2689	    93	        "contradictory module digests": (
  2690	    94	            base.replace("GB202_R595_ATTEMPT_START level=1",
  2691	    95	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
  2692	    96	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
  2693	    97	        "FAIL split after G": (
  2694	    98	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
  2695	    99	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  2696	   100	        "FAIL split after GB20": (
  2697	   101	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
  2698	   102	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
  2699	   103	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  2700	   104	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  2701	   105	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  2702	   106	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  2703	   107	        "stage records moved before START (replay only after)": (
  2704	   108	            stale_stages(base), "FAIL"),
  2705	   109	        "full-width domain digits in the BDF": (
  2706	   110	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
  2707	   111	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
  2708	   112	        "live stages before START, replay duplicated after CONFIG_END": (
  2709	   113	            dup_replay(base), "FAIL"),
  2710	   114	        "boundary-mode: stage 2 before the kernel-log boundary": (
  2711	   115	            boundary_case(base, stage2_before=True), "FAIL"),
  2712	   116	        "boundary-mode: both stages after the kernel-log boundary": (
  2713	   117	            boundary_case(base, stage2_before=False), "PASS"),
  2714	   118	    }
  2715	   119	    bad = 0
  2716	   120	    for name, case in cases.items():
  2717	   121	        text, want = case[0], case[1]
  2718	   122	        got = verdict(text, case[2] if len(case) > 2 else "0")
  2719	   123	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
  2720	   124	        bad += got != want
  2721	   125	    return 1 if bad else 0
  2722	   126	
  2723	   127	
  2724	   128	if __name__ == "__main__":
  2725	   129	    sys.exit(main())
  2726	
  2727	exec
  2728	/bin/bash -lc "grep -nE 'GB202|47530001' reports/blackwell-gb202-r595-attempt-4-serial.log | tail -40" in /mnt/6tb/nvdriver
  2729	exec
  2730	/bin/bash -lc "nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '32,140p'" in /mnt/6tb/nvdriver
  2731	 succeeded in 0ms:
  2732	439:GB202_R595_ATTEMPT_START level=1
  2733	446:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  2734	452:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  2735	459:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  2736	460:GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  2737	462:GB202_R595_CONFIG_BEGIN
  2738	476:GB202_R595_CONFIG_END
  2739	478:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  2740	484:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  2741	491:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  2742	493:GB202_R595_ATTEMPT_PASS
  2743	
  2744	exec
  2745	/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '202,380p'" in /mnt/6tb/nvdriver
  2746	 succeeded in 0ms:
  2747	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  2748	    33	cp "$KO" "$FS/nvidia_rs.ko"
  2749	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  2750	    35	cat > "$FS/init" <<INIT
  2751	    36	#!/bin/busybox sh
  2752	    37	/bin/busybox --install -s /bin
  2753	    38	mount -t proc proc /proc
  2754	    39	mount -t sysfs sysfs /sys
  2755	    40	mount -t devtmpfs devtmpfs /dev
  2756	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  2757	    42	# The bring-up notes still reach the log through the dmesg replay below.
  2758	    43	dmesg -n 1
  2759	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  2760	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  2761	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  2762	    47	# Freshness boundary for the scorer, written into the kernel log itself so it is ordered
  2763	    48	# with the bring-up notes: only records after it belong to this attempt.
  2764	    49	echo nvrs-attempt-boundary > /dev/kmsg
  2765	    50	verdict=FAIL
  2766	    51	bdf=""
  2767	    52	for d in /sys/bus/pci/devices/*; do
  2768	    53	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  2769	    54	done
  2770	    55	if [ -z "\$bdf" ]; then
  2771	    56	    echo GB202_R595_NO_GPU
  2772	    57	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  2773	    58	    node=/dev/nvidia-rs-\$bdf
  2774	    59	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  2775	    60	    if [ -c \$node ]; then
  2776	    61	        # The single first-open; its result is reported, never retried.
  2777	    62	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  2778	    63	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  2779	    64	        echo GB202_R595_CONFIG_BEGIN
  2780	    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  2781	    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  2782	    67	        echo GB202_R595_CONFIG_END
  2783	    68	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  2784	    69	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  2785	    70	        # Literal match (-F): the BDF's dots are not wildcards.
  2786	    71	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  2787	    72	            verdict=PASS
  2788	    73	        fi
  2789	    74	    else
  2790	    75	        echo GB202_R595_NO_NODE
  2791	    76	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  2792	    77	    fi
  2793	    78	else
  2794	    79	    echo GB202_R595_INSMOD_FAIL
  2795	    80	fi
  2796	    81	echo GB202_R595_ATTEMPT_\$verdict
  2797	    82	sync
  2798	    83	poweroff -f
  2799	    84	INIT
  2800	    85	chmod +x "$FS/init"
  2801	    86	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  2802	    87	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  2803	    88	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  2804	    89	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  2805	    90	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  2806	    91	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  2807	    92	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  2808	    93	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  2809	    94	echo "${GATE:-0}" > "$OUT/gate"
  2810	    95	echo "$LEVEL" > "$OUT/level"
  2811	    96	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
  2812	    97	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
  2813	    98	# tracked copy in reports/ is restored afterwards (the gate owns that file).
  2814	    99	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
  2815	   100	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
  2816	   101	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
  2817	   102	    # there (committed or locally edited) and put it back afterwards.
  2818	   103	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
  2819	   104	    SAVED="$OUT/report.saved"
  2820	   105	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
  2821	   106	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
  2822	   107	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
  2823	   108	        cp "$REPORT" "$OUT/audit-report.json"
  2824	   109	    fi
  2825	   110	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
  2826	   111	fi
  2827	   112	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
  2828	   113	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"
  2829	
  2830	 succeeded in 0ms:
  2831	   202	
  2832	   203	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
  2833	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
  2834	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
  2835	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
  2836	   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
  2837	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
  2838	   209	
  2839	   210	
  2840	   211	def score(log: Path, rc_file: Path) -> int:
  2841	   212	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
  2842	   213	
  2843	   214	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
  2844	   215	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
  2845	   216	    record on the shared console; START, open result and PASS appear once each, in that
  2846	   217	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
  2847	   218	    records on one BDF between START and PASS."""
  2848	   219	    raw = log.read_text(errors="replace") if log.is_file() else ""
  2849	   220	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
  2850	   221	    problems = []
  2851	   222	    out: list[str] = []
  2852	   223	    i = 0
  2853	   224	    while i < len(lines):
  2854	   225	        l = lines[i]
  2855	   226	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
  2856	   227	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
  2857	   228	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
  2858	   229	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
  2859	   230	            out.append(m.group(2))
  2860	   231	            out.append(m.group(1) + lines[i + 1])
  2861	   232	            i += 2
  2862	   233	            continue
  2863	   234	        out.append(l)
  2864	   235	        i += 1
  2865	   236	    for n, l in enumerate(out):
  2866	   237	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
  2867	   238	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
  2868	   239	                and not MARKER_RE.fullmatch(l):
  2869	   240	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
  2870	   241	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
  2871	   242	
  2872	   243	    def where(prefix: str) -> list[int]:
  2873	   244	        return [n for n, l in marks if l.startswith(prefix)]
  2874	   245	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
  2875	   246	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
  2876	   247	    # Branches of /init that end the attempt without a pass.
  2877	   248	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
  2878	   249	        if where(term):
  2879	   250	            problems.append(f"guest reported {term}")
  2880	   251	    digests = where("GB202_R595_MODULE_SHA256=")
  2881	   252	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
  2882	   253	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
  2883	   254	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
  2884	   255	    elif not starts[0] < opens[0] < passes[0]:
  2885	   256	        problems.append("START, open result and PASS are not in that order")
  2886	   257	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
  2887	   258	        problems.append(f"open result {out[opens[0]]!r}")
  2888	   259	    digest_checked = False
  2889	   260	    if digests:
  2890	   261	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
  2891	   262	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
  2892	   263	            problems.append("module digest marker missing order or repeated")
  2893	   264	        elif out[digests[0]].split("=", 1)[1] != want_ko:
  2894	   265	            problems.append("guest loaded a module other than the archived one")
  2895	   266	        else:
  2896	   267	            digest_checked = True
  2897	   268	    if len(starts) == 1 and len(passes) == 1 and starts[0] < passes[0]:
  2898	   269	        notes = [NOTE_RE.fullmatch(l) for l in out[starts[0]:passes[0]]]
  2899	   270	        notes = [m for m in notes if m]
  2900	   271	
  2901	   272	        def ts(m):
  2902	   273	            return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
  2903	   274	
  2904	   275	        def bdf_ok(b):
  2905	   276	            d, bus, devfn = b.split(":")
  2906	   277	            dev, fn = devfn.split(".")
  2907	   278	            return int(dev, 16) < 32 and int(fn) < 8
  2908	   279	        # Freshness. Newer archives write "nvrs-attempt-boundary" into the kernel log before
  2909	   280	        # insmod and replay it with the notes: stage records count only after that record
  2910	   281	        # (in the replay) with a later timestamp. Legacy logs (attempt 4) must show each stage
  2911	   282	        # record live between START and the open result, and the identical record again in
  2912	   283	        # the replay between CONFIG_END and PASS.
  2913	   284	        seg = out[starts[0]:passes[0]]
  2914	   285	        bnd = [k for k, l in enumerate(seg)
  2915	   286	               if re.fullmatch(r"\[\s*[0-9]+\.[0-9]+\] nvrs-attempt-boundary", l, re.ASCII)]
  2916	   287	        if len(bnd) > 1:
  2917	   288	            problems.append("more than one attempt boundary record")
  2918	   289	        located = [(k, NOTE_RE.fullmatch(l)) for k, l in enumerate(seg)]
  2919	   290	        located = [(k, m) for k, m in located if m]
  2920	   291	        if len(bnd) == 1:
  2921	   292	            t0 = float(re.match(r"\[\s*([0-9.]+)\]", seg[bnd[0]]).group(1))
  2922	   293	            notes = [m for k, m in located if k > bnd[0] and ts(m) > t0]
  2923	   294	        else:
  2924	   295	            o_k = opens[0] - starts[0] if opens and starts[0] < opens[0] < passes[0] else -1
  2925	   296	            ce = [n - starts[0] for n in where("GB202_R595_CONFIG_END") if starts[0] < n < passes[0]]
  2926	   297	            live = {m.group(0) for k, m in located if 0 < k < o_k}
  2927	   298	            replay = {m.group(0) for k, m in located if ce and k > ce[-1]}
  2928	   299	            notes = [m for k, m in located if k > (ce[-1] if ce else len(seg)) and
  2929	   300	                     m.group(0) in live and m.group(0) in replay]
  2930	   301	        s3 = [m for m in notes if (m.group(2), m.group(3)) == ("47530001", "00000003")]
  2931	   302	        ok3 = any(bdf_ok(m3.group(1)) and any(
  2932	   303	            m2.group(1) == m3.group(1) and (m2.group(2), m2.group(3)) == ("47530001", "00000002")
  2933	   304	            and ts(m2) < ts(m3) for m2 in notes) for m3 in s3)
  2934	   305	        if not ok3:
  2935	   306	            problems.append("no stage-2 then (later timestamp) stage-3 nvidia_rs note on one valid "
  2936	   307	                            "BDF between START and PASS")
  2937	   308	    rc = rd(rc_file)
  2938	   309	    if rc != "0":
  2939	   310	        problems.append(f"QEMU rc {rc}")
  2940	   311	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
  2941	   312	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
  2942	   313	                      "module_digest_checked": digest_checked, "problems": problems,
  2943	   314	                      "notes": notes_all}, indent=2))
  2944	   315	    return 1 if problems else 0
  2945	   316	
  2946	   317	
  2947	   318	def main() -> int:
  2948	   319	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
  2949	   320	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
  2950	   321	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
  2951	   322	    ap.add_argument("--gpu", default=GPU)
  2952	   323	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
  2953	   324	    ap.add_argument("--json", action="store_true")
  2954	   325	    a = ap.parse_args()
  2955	   326	    if not 1 <= a.level <= 8:
  2956	   327	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
  2957	   328	    pf = preflight(a.gpu)
  2958	   329	    # The archived /init decides the level the guest will use.
  2959	   330	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
  2960	   331	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
  2961	   332	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
  2962	   333	    if a.json:
  2963	   334	        print(json.dumps(out, indent=2))
  2964	   335	    else:
  2965	   336	        print(json.dumps(pf, indent=2))
  2966	   337	        print("\n".join(out["plan"]))
  2967	   338	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
  2968	   339	    return 0 if out["ready"] else 1
  2969	   340	
  2970	   341	
  2971	   342	if __name__ == "__main__":
  2972	   343	    raise SystemExit(main())
  2973	
  2974	exec
  2975	/bin/bash -lc "python3 -B - <<'PY'
  2976	import os, runpy, subprocess, sys, json
  2977	from pathlib import Path
  2978	t = runpy.run_path('tools/blackwell/test_vfio_score.py')
  2979	def verdict(log, rc='0'):
  2980	    fds = [os.memfd_create('score') for _ in range(2)]
  2981	    try:
  2982	        for fd, data in zip(fds, (log, rc)):
  2983	            os.write(fd, data.encode())
  2984	        p = subprocess.run([sys.executable, '-B', str(t['PLAN']), '--score', *(f'/proc/self/fd/{fd}' for fd in fds)], pass_fds=fds, capture_output=True, text=True, check=False)
  2985	        v = json.loads(p.stdout)['verdict']
  2986	        assert p.returncode == int(v == 'FAIL')
  2987	        return v
  2988	    finally:
  2989	        for fd in fds:
  2990	            os.close(fd)
  2991	t['main'].__globals__['verdict'] = verdict
  2992	assert t['main']() == 0
  2993	base = t['PASS_LOG'].read_text().splitlines()
  2994	start = next(i for i,l in enumerate(base) if l.startswith('GB202_R595_ATTEMPT_START'))
  2995	def stage(l):
  2996	    return l.endswith(('bringup note 47530001 00000002','bringup note 47530001 00000003'))
  2997	ce = base.index('GB202_R595_CONFIG_END')
  2998	cb = base.index('GB202_R595_CONFIG_BEGIN')
  2999	boundary = '[    0.440000] nvrs-attempt-boundary'
  3000	def emit(name, lines):
  3001	    print(name, verdict('\\n'.join(lines)))
  3002	no_replay = [l for i,l in enumerate(base) if i <= ce or not stage(l)]
  3003	digest = Path('target/vm-gb202/module.sha256').read_text().strip()
  3004	emit('boundary live only, no replay stages or replay boundary', no_replay[:start+1]+['GB202_R595_MODULE_SHA256='+digest,boundary]+no_replay[start+1:])
  3005	early_config = no_replay[:start+1] + no_replay[cb:ce+1] + no_replay[start+1:cb] + no_replay[ce+1:]
  3006	emit('legacy early config block, one copy of each stage total', early_config)
  3007	modern = t['boundary_case']('\\n'.join(base),False).splitlines()
  3008	emit('extra complete boundary before START', [boundary]+modern)
  3009	emit('second boundary inside attempt',modern[:ce+1]+[boundary]+modern[ce+1:])
  3010	def swap_replay(lines):
  3011	    out = lines.copy()
  3012	    a,b = [i for i,l in enumerate(out) if i>ce and stage(l)]
  3013	    out[a],out[b]=out[b],out[a]
  3014	    return out
  3015	emit('boundary reversed replay records', swap_replay(modern))
  3016	emit('legacy reversed replay records', swap_replay(base))
  3017	PY" in /mnt/6tb/nvdriver
  3018	 succeeded in 477ms:
  3019	ok  attempt 4 as captured: PASS (want PASS)
  3020	ok  attempt 4, QEMU rc 124: FAIL (want FAIL)
  3021	ok  FAIL appended to the splitting printk: FAIL (want FAIL)
  3022	ok  FAIL behind a stray prefix: FAIL (want FAIL)
  3023	ok  second open result split after GB202_: FAIL (want FAIL)
  3024	ok  open and PASS before START: FAIL (want FAIL)
  3025	ok  stage notes quoted by another driver: FAIL (want FAIL)
  3026	ok  contradictory module digests: FAIL (want FAIL)
  3027	ok  FAIL split after G: FAIL (want FAIL)
  3028	ok  FAIL split after GB20: FAIL (want FAIL)
  3029	ok  NO_NODE present: FAIL (want FAIL)
  3030	ok  INSMOD_FAIL present: FAIL (want FAIL)
  3031	ok  stage records moved before START (replay only after): FAIL (want FAIL)
  3032	ok  full-width domain digits in the BDF: FAIL (want FAIL)
  3033	ok  live stages before START, replay duplicated after CONFIG_END: FAIL (want FAIL)
  3034	ok  boundary-mode: stage 2 before the kernel-log boundary: FAIL (want FAIL)
  3035	ok  boundary-mode: both stages after the kernel-log boundary: PASS (want PASS)
  3036	boundary live only, no replay stages or replay boundary PASS
  3037	legacy early config block, one copy of each stage total PASS
  3038	extra complete boundary before START PASS
  3039	second boundary inside attempt FAIL
  3040	boundary reversed replay records PASS
  3041	legacy reversed replay records PASS
  3042	
  3043	codex
  3044	| Severity | Finding | Evidence (file:line) | Fix |
  3045	|---|---|---|---|
  3046	| High | **Boundary mode scored PASS with no replay evidence.** The only boundary and both stages appeared before `OPEN_RC`. The replay contained none of them. | [vfio_gb202_plan.py:293](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:293), [build_gb202_initramfs.sh:68](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:68) | Require `OPEN_RC < last CONFIG_END < boundary < stage 2 < stage 3 < PASS` in log order. Retain the timestamp checks. |
  3047	| High | **Legacy mode scored PASS with one copy of each stage.** Moving the config block before the live stages and deleting both replay copies let each live line satisfy both checks. | [vfio_gb202_plan.py:296](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:296), [vfio_gb202_plan.py:298](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:298) | Require `OPEN_RC < last CONFIG_END < PASS` so the live and replay windows are disjoint. |
  3048	| Medium | **A second boundary before START escaped detection.** Adding it to a valid boundary log scored PASS. Placing it inside the attempt scored FAIL. | [vfio_gb202_plan.py:284](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:284) | Count complete boundary records across the log, then validate the sole boundary’s replay position. |
  3049	| Medium | **Reversing the replay to stage 3 then stage 2 scored PASS in both modes.** The scorer compares timestamps but discards record positions when pairing stages. | [vfio_gb202_plan.py:302](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:302) | Require the matching stage 2 to precede stage 3 in the replay as well as by timestamp. |
  3050	| Verified | All 17 existing fixtures returned their expected verdicts. | [test_vfio_score.py:120](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:120) | Add the four counterexamples above. |
  3051	
  3052	OPEN
  3053	tokens used
  3054	27,986
  3055	| Severity | Finding | Evidence (file:line) | Fix |
  3056	|---|---|---|---|
  3057	| High | **Boundary mode scored PASS with no replay evidence.** The only boundary and both stages appeared before `OPEN_RC`. The replay contained none of them. | [vfio_gb202_plan.py:293](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:293), [build_gb202_initramfs.sh:68](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:68) | Require `OPEN_RC < last CONFIG_END < boundary < stage 2 < stage 3 < PASS` in log order. Retain the timestamp checks. |
  3058	| High | **Legacy mode scored PASS with one copy of each stage.** Moving the config block before the live stages and deleting both replay copies let each live line satisfy both checks. | [vfio_gb202_plan.py:296](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:296), [vfio_gb202_plan.py:298](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:298) | Require `OPEN_RC < last CONFIG_END < PASS` so the live and replay windows are disjoint. |
  3059	| Medium | **A second boundary before START escaped detection.** Adding it to a valid boundary log scored PASS. Placing it inside the attempt scored FAIL. | [vfio_gb202_plan.py:284](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:284) | Count complete boundary records across the log, then validate the sole boundary’s replay position. |
  3060	| Medium | **Reversing the replay to stage 3 then stage 2 scored PASS in both modes.** The scorer compares timestamps but discards record positions when pairing stages. | [vfio_gb202_plan.py:302](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:302) | Require the matching stage 2 to precede stage 3 in the replay as well as by timestamp. |
  3061	| Verified | All 17 existing fixtures returned their expected verdicts. | [test_vfio_score.py:120](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:120) | Add the four counterexamples above. |
  3062	
  3063	OPEN
  3064	
  3065	exec
  3066	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
  3067	exec
  3068	/bin/bash -lc 'nl -ba tools/blackwell/vfio_gb202_plan.py' in /mnt/6tb/nvdriver
  3069	 succeeded in 0ms:
  3070	     1	#!/usr/bin/env python3
  3071	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
  3072	     3	
  3073	     4	    python3 tools/blackwell/test_vfio_score.py
  3074	     5	
  3075	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
  3076	     7	"""
  3077	     8	from __future__ import annotations
  3078	     9	
  3079	    10	import json
  3080	    11	import subprocess
  3081	    12	import sys
  3082	    13	import tempfile
  3083	    14	from pathlib import Path
  3084	    15	
  3085	    16	ROOT = Path(__file__).resolve().parents[2]
  3086	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
  3087	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
  3088	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  3089	    20	
  3090	    21	
  3091	    22	def verdict(text: str, rc: str = "0") -> str:
  3092	    23	    with tempfile.TemporaryDirectory() as d:
  3093	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
  3094	    25	        log.write_text(text)
  3095	    26	        rcf.write_text(rc + "\n")
  3096	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
  3097	    28	                             capture_output=True, text=True).stdout
  3098	    29	        return json.loads(out)["verdict"]
  3099	    30	
  3100	    31	
  3101	    32	def stale_stages(base: str) -> str:
  3102	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
  3103	    34	    lines = base.split("\n")
  3104	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  3105	    36	    moved = []
  3106	    37	    for stage in ("00000002", "00000003"):
  3107	    38	        for k in range(start + 1, len(lines)):
  3108	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
  3109	    40	                moved.append(lines.pop(k))
  3110	    41	                break
  3111	    42	    return "\n".join(lines[:start] + moved + lines[start:])
  3112	    43	
  3113	    44	
  3114	    45	def dup_replay(base: str) -> str:
  3115	    46	    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
  3116	    47	    moved = stale_stages(base)
  3117	    48	    lines = moved.split("\n")
  3118	    49	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  3119	    50	    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
  3120	    51	    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])
  3121	    52	
  3122	    53	
  3123	    54	def boundary_case(base: str, stage2_before: bool) -> str:
  3124	    55	    """A newer-archive log: the boundary record in the replay, stages around it."""
  3125	    56	    lines = base.split("\n")
  3126	    57	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  3127	    58	    bnd = "[    0.440000] nvrs-attempt-boundary"
  3128	    59	    if stage2_before:
  3129	    60	        # Stage 2 replayed before the boundary (and with an older timestamp).
  3130	    61	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
  3131	    62	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
  3132	    63	        lines.insert(ce + 2, bnd)
  3133	    64	    else:
  3134	    65	        lines.insert(ce + 1, bnd)
  3135	    66	    return "\n".join(lines)
  3136	    67	
  3137	    68	
  3138	    69	def _ce(lines):
  3139	    70	    return max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  3140	    71	
  3141	    72	
  3142	    73	def boundary_live_only(base: str) -> str:
  3143	    74	    lines = base.split("\n")
  3144	    75	    ce = _ce(lines)
  3145	    76	    lines = [l for k, l in enumerate(lines)
  3146	    77	             if not (k > ce and l.endswith(("47530001 00000002", "47530001 00000003")))]
  3147	    78	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  3148	    79	    lines.insert(start + 1, "[    0.440000] nvrs-attempt-boundary")
  3149	    80	    return "\n".join(lines)
  3150	    81	
  3151	    82	
  3152	    83	def legacy_single_copy(base: str) -> str:
  3153	    84	    lines = base.split("\n")
  3154	    85	    ce = _ce(lines)
  3155	    86	    cb = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_BEGIN")
  3156	    87	    block = lines[cb:ce + 1]
  3157	    88	    rest = lines[:cb] + lines[ce + 1:]
  3158	    89	    rest = [l for k, l in enumerate(rest)
  3159	    90	            if not (k >= cb and l.endswith(("47530001 00000002", "47530001 00000003")))]
  3160	    91	    start = rest.index("GB202_R595_ATTEMPT_START level=1")
  3161	    92	    return "\n".join(rest[:start + 1] + block + rest[start + 1:])
  3162	    93	
  3163	    94	
  3164	    95	def reverse_replay(base: str) -> str:
  3165	    96	    lines = base.split("\n")
  3166	    97	    ce = _ce(lines)
  3167	    98	    k2 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000002"))
  3168	    99	    k3 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000003"))
  3169	   100	    lines[k2], lines[k3] = lines[k3], lines[k2]
  3170	   101	    return "\n".join(lines)
  3171	   102	
  3172	   103	
  3173	   104	def main() -> int:
  3174	   105	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
  3175	   106	    assert base.count(SPLIT) == 1
  3176	   107	    cases = {
  3177	   108	        "attempt 4 as captured": (base, "PASS"),
  3178	   109	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
  3179	   110	        "FAIL appended to the splitting printk": (
  3180	   111	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  3181	   112	        "FAIL behind a stray prefix": (
  3182	   113	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  3183	   114	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
  3184	   115	            "FAIL"),
  3185	   116	        "second open result split after GB202_": (
  3186	   117	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  3187	   118	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  3188	   119	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  3189	   120	        "open and PASS before START": (
  3190	   121	            base.replace("GB202_R595_ATTEMPT_START level=1",
  3191	   122	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
  3192	   123	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
  3193	   124	        "stage notes quoted by another driver": (
  3194	   125	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
  3195	   126	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
  3196	   127	            "FAIL"),
  3197	   128	        "contradictory module digests": (
  3198	   129	            base.replace("GB202_R595_ATTEMPT_START level=1",
  3199	   130	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
  3200	   131	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
  3201	   132	        "FAIL split after G": (
  3202	   133	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
  3203	   134	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  3204	   135	        "FAIL split after GB20": (
  3205	   136	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
  3206	   137	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
  3207	   138	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  3208	   139	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  3209	   140	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  3210	   141	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  3211	   142	        "stage records moved before START (replay only after)": (
  3212	   143	            stale_stages(base), "FAIL"),
  3213	   144	        "full-width domain digits in the BDF": (
  3214	   145	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
  3215	   146	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
  3216	   147	        "live stages before START, replay duplicated after CONFIG_END": (
  3217	   148	            dup_replay(base), "FAIL"),
  3218	   149	        "boundary-mode: stage 2 before the kernel-log boundary": (
  3219	   150	            boundary_case(base, stage2_before=True), "FAIL"),
  3220	   151	        "boundary-mode: both stages after the kernel-log boundary": (
  3221	   152	            boundary_case(base, stage2_before=False), "PASS"),
  3222	   153	        "boundary-mode: boundary and stages only before OPEN_RC": (
  3223	   154	            boundary_live_only(base), "FAIL"),
  3224	   155	        "legacy: config moved before the live stages, replay deleted": (
  3225	   156	            legacy_single_copy(base), "FAIL"),
  3226	   157	        "boundary-mode: second boundary before START": (
  3227	   158	            "[    0.100000] nvrs-attempt-boundary\n" + boundary_case(base, stage2_before=False), "FAIL"),
  3228	   159	        "legacy: replay reversed (stage 3 before stage 2)": (reverse_replay(base), "FAIL"),
  3229	   160	    }
  3230	   161	    bad = 0
  3231	   162	    for name, case in cases.items():
  3232	   163	        text, want = case[0], case[1]
  3233	   164	        got = verdict(text, case[2] if len(case) > 2 else "0")
  3234	   165	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
  3235	   166	        bad += got != want
  3236	   167	    return 1 if bad else 0
  3237	   168	
  3238	   169	
  3239	   170	if __name__ == "__main__":
  3240	   171	    sys.exit(main())
  3241	
  3242	 succeeded in 0ms:
  3243	     1	#!/usr/bin/env python3
  3244	     2	"""Read-only preflight and launch plan for the first R595 GSP boot of the RTX PRO 6000
  3245	     3	Blackwell (GB202, 10de:2bb1) inside a disposable VFIO guest.
  3246	     4	
  3247	     5	This tool never binds, unbinds, loads modules or starts QEMU. It checks what can be
  3248	     6	checked without touching the GPU and prints the exact steps for the operator session,
  3249	     7	which needs the user's and Muse's explicit go (the GPU drives the desktop).
  3250	     8	
  3251	     9	Acceptance for the first attempt (Codex round 6): one bounded first-open at a bring-up
  3252	    10	level < 9 with `runtime_engines=0`; success = bring-up note `47530001 00000003`
  3253	    11	(INIT_DONE, unload RPC answered, valid HALTED). Any other outcome is a failed attempt and
  3254	    12	the guest is disposed of; the GPU is not returned to the desktop driver before a
  3255	    13	verified function-level reset.
  3256	    14	"""
  3257	    15	from __future__ import annotations
  3258	    16	
  3259	    17	import argparse
  3260	    18	import hashlib
  3261	    19	import json
  3262	    20	import os
  3263	    21	import re
  3264	    22	import subprocess
  3265	    23	from pathlib import Path
  3266	    24	
  3267	    25	ROOT = Path(__file__).resolve().parents[2]
  3268	    26	GPU = "0000:01:00.0"
  3269	    27	FW = Path("/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
  3270	    28	# The whole IOMMU group as recorded on this workstation: GPU + its HDA function.
  3271	    29	EXPECTED_GROUP = {"0000:01:00.0": "0x10de:0x2bb1", "0000:01:00.1": "0x10de:0x22e8"}
  3272	    30	ARCHIVE = ROOT / "target/vm-gb202/initramfs.cpio.gz"
  3273	    31	
  3274	    32	
  3275	    33	def sha256(p: Path) -> str | None:
  3276	    34	    try:
  3277	    35	        h = hashlib.sha256()
  3278	    36	        with p.open("rb") as f:
  3279	    37	            for chunk in iter(lambda: f.read(1 << 20), b""):
  3280	    38	                h.update(chunk)
  3281	    39	        return h.hexdigest()
  3282	    40	    except OSError:
  3283	    41	        return None
  3284	    42	
  3285	    43	
  3286	    44	def rd(p: Path) -> str | None:
  3287	    45	    try:
  3288	    46	        return p.read_text().strip()
  3289	    47	    except OSError:
  3290	    48	        return None
  3291	    49	
  3292	    50	
  3293	    51	def preflight(gpu: str) -> dict:
  3294	    52	    dev = Path("/sys/bus/pci/devices") / gpu
  3295	    53	    checks: dict[str, object] = {}
  3296	    54	    problems: list[str] = []
  3297	    55	    grp = dev / "iommu_group/devices"
  3298	    56	    members = sorted(p.name for p in grp.iterdir()) if grp.exists() else []
  3299	    57	    checks["iommu_group"] = members
  3300	    58	    funcs = {}
  3301	    59	    for m in members:
  3302	    60	        d = Path("/sys/bus/pci/devices") / m
  3303	    61	        drv = d / "driver"
  3304	    62	        funcs[m] = {
  3305	    63	            "id": f"{rd(d / 'vendor')}:{rd(d / 'device')}",
  3306	    64	            "class": rd(d / "class"),
  3307	    65	            "driver": drv.resolve().name if drv.exists() else None,
  3308	    66	        }
  3309	    67	    checks["functions"] = funcs
  3310	    68	    if {m: f["id"] for m, f in funcs.items()} != EXPECTED_GROUP:
  3311	    69	        problems.append(f"IOMMU group is not exactly {EXPECTED_GROUP}: {members}")
  3312	    70	    # BAR sizes: the guest's 64-bit PCI hole must hold BAR1 (and BAR3).
  3313	    71	    bars = []
  3314	    72	    res = rd(dev / "resource") or ""
  3315	    73	    for i, line in enumerate(res.splitlines()[:6]):
  3316	    74	        start, end, flags = (int(x, 16) for x in line.split())
  3317	    75	        if start:
  3318	    76	            bars.append({"bar": i, "start": hex(start), "size": end - start + 1, "flags": hex(flags)})
  3319	    77	    checks["bars"] = bars
  3320	    78	    # BAR0: 32-bit non-prefetchable registers (>= 16 MiB); a distinct 64-bit prefetchable
  3321	    79	    # FB BAR of >= 1 GiB (IORESOURCE_MEM 0x200, _PREFETCH 0x2000, _MEM_64 0x100000).
  3322	    80	    by = {b["bar"]: b for b in bars}
  3323	    81	    b0, b1 = by.get(0), by.get(1)
  3324	    82	    # IORESOURCE_DISABLED 0x10000000, IORESOURCE_UNSET 0x20000000: not usable.
  3325	    83	    bad = 0x30000000
  3326	    84	    if (not b0 or b0["size"] < 16 << 20 or int(b0["flags"], 16) & 0x2000
  3327	    85	            or not int(b0["flags"], 16) & 0x200 or int(b0["flags"], 16) & bad):  # IORESOURCE_MEM
  3328	    86	        problems.append("BAR0 is not a >=16 MiB non-prefetchable memory BAR")
  3329	    87	    if b1 and int(b1["flags"], 16) & bad:
  3330	    88	        problems.append("BAR1 is disabled or unassigned")
  3331	    89	    if not b1 or b1["size"] < 1 << 30 or (int(b1["flags"], 16) & 0x102200) != 0x102200:
  3332	    90	        problems.append("BAR1 is not a >=1 GiB 64-bit prefetchable FB BAR")
  3333	    91	    sub = f"{rd(dev / 'subsystem_vendor')}:{rd(dev / 'subsystem_device')}"
  3334	    92	    checks["subsystem"] = sub
  3335	    93	    if sub != "0x10de:0x204b":
  3336	    94	        problems.append(f"subsystem {sub} is not the recorded 10de:204b")
  3337	    95	    hole = 1 << 37  # 128 GiB
  3338	    96	    need = sum(b["size"] for b in bars if int(b["flags"], 16) & 0x00100000)  # IORESOURCE_MEM_64
  3339	    97	    while hole < 2 * need:
  3340	    98	        hole <<= 1
  3341	    99	    checks["pci_hole64_bytes"] = hole
  3342	   100	    # Guest pieces.
  3343	   101	    kver = os.uname().release
  3344	   102	    vmlinuz = ROOT / "target/vm/vmlinuz"
  3345	   103	    vm_ok = vmlinuz.is_file() and vmlinuz.stat().st_size > 0
  3346	   104	    if vm_ok:
  3347	   105	        out = subprocess.run(["file", "-b", str(vmlinuz)], capture_output=True, text=True).stdout
  3348	   106	        vm_ok = f"version {kver} " in out
  3349	   107	    checks["guest_kernel"] = {"path": str(vmlinuz), "ok": vm_ok}
  3350	   108	    if not vm_ok:
  3351	   109	        problems.append(f"target/vm/vmlinuz missing or not {kver}")
  3352	   110	    # The guest archive (tools/blackwell/build_gb202_initramfs.sh) carries the module and
  3353	   111	    # the firmware itself; no 9p mounts are used.
  3354	   112	    built = rd(ROOT / "target/vm-gb202/module.sha256")
  3355	   113	    checks["archive"] = {"path": str(ARCHIVE), "exists": ARCHIVE.is_file(),
  3356	   114	                         "module_sha256": built, "level": rd(ROOT / "target/vm-gb202/level")}
  3357	   115	    if not ARCHIVE.is_file() or not built:
  3358	   116	        problems.append("GB202 guest archive missing (run tools/blackwell/build_gb202_initramfs.sh)")
  3359	   117	    ko = ROOT / "kernel-open/nvidia_rs.ko"
  3360	   118	    checks["module"] = {"path": str(ko), "sha256": sha256(ko)}
  3361	   119	    if built and checks["module"]["sha256"] != built:
  3362	   120	        problems.append("archive module differs from kernel-open/nvidia_rs.ko (rebuild the archive)")
  3363	   121	    if ARCHIVE.is_file():
  3364	   122	        # What the guest will really load: hash the members inside the compressed archive.
  3365	   123	        def member_bytes(name: str) -> bytes | None:
  3366	   124	            r = subprocess.run(["bash", "-o", "pipefail", "-c",
  3367	   125	                                f"gzip -dc '{ARCHIVE}' | cpio -i --quiet --to-stdout '{name}'"],
  3368	   126	                               capture_output=True)
  3369	   127	            return r.stdout if r.returncode == 0 and r.stdout else None
  3370	   128	
  3371	   129	        def member(name: str) -> str | None:
  3372	   130	            b = member_bytes(name)
  3373	   131	            return hashlib.sha256(b).hexdigest() if b is not None else None
  3374	   132	        if subprocess.run(["gzip", "-t", str(ARCHIVE)]).returncode != 0:
  3375	   133	            problems.append("archive is truncated or corrupt")
  3376	   134	        inner_ko = member("nvidia_rs.ko")
  3377	   135	        inner_fw = member("lib/firmware/nvidia/595.99.02/gsp_ga10x.bin")
  3378	   136	        checks["archive"].update(inner_module=inner_ko, inner_firmware=inner_fw)
  3379	   137	        if inner_ko != built:
  3380	   138	            problems.append("module inside the archive differs from its recorded digest")
  3381	   139	        if inner_fw != rd(ROOT / "target/vm-gb202/firmware.sha256"):
  3382	   140	            problems.append("firmware inside the archive differs from its recorded digest")
  3383	   141	        if rd(ROOT / "target/vm-gb202/gate") != "1":
  3384	   142	            problems.append("archived module is not a gate-enabled build")
  3385	   143	        try:
  3386	   144	            report = json.loads(rd(ROOT / "target/vm-gb202/audit-report.json") or "{}")
  3387	   145	        except ValueError:
  3388	   146	            report = {}
  3389	   147	        checks["archive"]["audited_module"] = report.get("module_sha256")
  3390	   148	        # The audit must have passed for the very module inside the archive.
  3391	   149	        if report.get("passed") is not True or not inner_ko or report.get("module_sha256") != inner_ko:
  3392	   150	            problems.append("no passing tools/check_kernel_module.py audit of the archived module")
  3393	   151	        init = member_bytes("init") or b""
  3394	   152	        # The level on the insmod line itself (1..8, not a prefix of a longer number).
  3395	   153	        m = re.search(rb"^elif insmod /nvidia_rs\.ko [^\n]*\bbringup=([1-8])(?![0-9])", init, re.M)
  3396	   154	        checks["archive"]["init_level"] = m.group(1).decode() if m else None
  3397	   155	    # The binary decides, not the source: the module carries NV_RS_R595_GB20X_GATE=<0|1>.
  3398	   156	    marker = subprocess.run(f"strings '{ko}' | grep -ao 'NV_RS_R595_GB20X_GATE=[01]' | head -1",
  3399	   157	                            shell=True, capture_output=True, text=True).stdout.strip()
  3400	   158	    checks["gate_in_module"] = marker or None
  3401	   159	    if marker != "NV_RS_R595_GB20X_GATE=1":
  3402	   160	        problems.append("kernel-open/nvidia_rs.ko is not a gate-enabled build")
  3403	   161	    checks["firmware"] = {"path": str(FW), "sha256": sha256(FW)}
  3404	   162	    if checks["firmware"]["sha256"] is None:
  3405	   163	        problems.append(f"{FW} missing")
  3406	   164	    checks["host_iommu_pt"] = "iommu=pt" in (rd(Path("/proc/cmdline")) or "")
  3407	   165	    return {"checks": checks, "problems": problems}
  3408	   166	
  3409	   167	
  3410	   168	def plan(gpu: str, pf: dict, level: int) -> list[str]:
  3411	   169	    if pf["problems"]:
  3412	   170	        # No executable handoff or launch steps while anything is unresolved.
  3413	   171	        return ["# NOT READY: resolve the problems above, rebuild the archive, rerun."]
  3414	   172	    hole = pf["checks"]["pci_hole64_bytes"] >> 30
  3415	   173	    fns = pf["checks"]["iommu_group"]
  3416	   174	    return [
  3417	   175	        "# Offline, before any handoff (no GPU access):",
  3418	   176	        "#   build with R595_GB20X_FSP_BOOT_ENABLED = true; python3 tools/check_kernel_module.py",
  3419	   177	        f"#   sh tools/blackwell/build_gb202_initramfs.sh kernel-open/nvidia_rs.ko {level}",
  3420	   178	        "#   rerun this preflight: it must print READY.",
  3421	   179	        "# 0. Operator + Muse: stop the desktop session on this GPU and every GPU job;",
  3422	   180	        "#    confirm nothing holds /dev/nvidia*; keep SSH access to the host.",
  3423	   181	        "# 1. Hand the whole IOMMU group to vfio-pci (both functions):",
  3424	   182	        *[f"echo {f} | sudo tee /sys/bus/pci/devices/{f}/driver/unbind; "
  3425	   183	          f"echo vfio-pci | sudo tee /sys/bus/pci/devices/{f}/driver_override; "
  3426	   184	          f"echo {f} | sudo tee /sys/bus/pci/drivers/vfio-pci/bind" for f in fns],
  3427	   185	        "# 2. One disposable guest, bounded from the host; serial and exit status are kept:",
  3428	   186	        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
  3429	   187	        f"-global q35-pcihost.pci-hole64-size={hole}G "
  3430	   188	        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
  3431	   189	        + " -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz "
  3432	   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
  3433	   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
  3434	   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
  3435	   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
  3436	   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
  3437	   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
  3438	   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
  3439	   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
  3440	   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
  3441	   199	        "#    return it to the stock driver.",
  3442	   200	    ]
  3443	   201	
  3444	   202	
  3445	   203	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
  3446	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
  3447	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
  3448	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
  3449	   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
  3450	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
  3451	   209	
  3452	   210	
  3453	   211	def score(log: Path, rc_file: Path) -> int:
  3454	   212	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
  3455	   213	
  3456	   214	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
  3457	   215	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
  3458	   216	    record on the shared console; START, open result and PASS appear once each, in that
  3459	   217	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
  3460	   218	    records on one BDF between START and PASS."""
  3461	   219	    raw = log.read_text(errors="replace") if log.is_file() else ""
  3462	   220	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
  3463	   221	    problems = []
  3464	   222	    out: list[str] = []
  3465	   223	    i = 0
  3466	   224	    while i < len(lines):
  3467	   225	        l = lines[i]
  3468	   226	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
  3469	   227	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
  3470	   228	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
  3471	   229	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
  3472	   230	            out.append(m.group(2))
  3473	   231	            out.append(m.group(1) + lines[i + 1])
  3474	   232	            i += 2
  3475	   233	            continue
  3476	   234	        out.append(l)
  3477	   235	        i += 1
  3478	   236	    for n, l in enumerate(out):
  3479	   237	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
  3480	   238	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
  3481	   239	                and not MARKER_RE.fullmatch(l):
  3482	   240	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
  3483	   241	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
  3484	   242	
  3485	   243	    def where(prefix: str) -> list[int]:
  3486	   244	        return [n for n, l in marks if l.startswith(prefix)]
  3487	   245	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
  3488	   246	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
  3489	   247	    # Branches of /init that end the attempt without a pass.
  3490	   248	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
  3491	   249	        if where(term):
  3492	   250	            problems.append(f"guest reported {term}")
  3493	   251	    digests = where("GB202_R595_MODULE_SHA256=")
  3494	   252	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
  3495	   253	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
  3496	   254	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
  3497	   255	    elif not starts[0] < opens[0] < passes[0]:
  3498	   256	        problems.append("START, open result and PASS are not in that order")
  3499	   257	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
  3500	   258	        problems.append(f"open result {out[opens[0]]!r}")
  3501	   259	    digest_checked = False
  3502	   260	    if digests:
  3503	   261	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
  3504	   262	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
  3505	   263	            problems.append("module digest marker missing order or repeated")
  3506	   264	        elif out[digests[0]].split("=", 1)[1] != want_ko:
  3507	   265	            problems.append("guest loaded a module other than the archived one")
  3508	   266	        else:
  3509	   267	            digest_checked = True
  3510	   268	    # Stage evidence, by log position (Codex rounds 33-36). Windows: live = (START, OPEN_RC),
  3511	   269	    # replay = (last CONFIG_END, PASS); OPEN_RC < last CONFIG_END < PASS keeps them disjoint.
  3512	   270	    BND = re.compile(r"\[\s*([0-9]+\.[0-9]+)\] nvrs-attempt-boundary", re.ASCII)
  3513	   271	    bnds = [n for n, l in enumerate(out) if BND.fullmatch(l)]
  3514	   272	    ces = where("GB202_R595_CONFIG_END")
  3515	   273	    if len(starts) == 1 and len(opens) == 1 and len(passes) == 1:
  3516	   274	        S0, O0, P0 = starts[0], opens[0], passes[0]
  3517	   275	        ce = [n for n in ces if O0 < n < P0]
  3518	   276	        if not (S0 < O0 < P0) or not ce:
  3519	   277	            problems.append("no START < OPEN_RC < CONFIG_END < PASS order")
  3520	   278	        else:
  3521	   279	            C0 = ce[-1]
  3522	   280	
  3523	   281	            def ts(m):
  3524	   282	                return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
  3525	   283	
  3526	   284	            def bdf_ok(b):
  3527	   285	                dev, fn = b.split(":")[2].split(".")
  3528	   286	                return int(dev, 16) < 32
  3529	   287	
  3530	   288	            def stages(lo, hi):
  3531	   289	                """(position, match) of the stage-2/3 nvidia_rs records strictly inside."""
  3532	   290	                got = {}
  3533	   291	                for n in range(lo + 1, hi):
  3534	   292	                    m = NOTE_RE.fullmatch(out[n])
  3535	   293	                    if m and m.group(2) == "47530001" and m.group(3) in ("00000002", "00000003"):
  3536	   294	                        got.setdefault(m.group(3), []).append((n, m))
  3537	   295	                return got
  3538	   296	
  3539	   297	            def ordered(got, after_ts=None):
  3540	   298	                """Exactly one stage 2 and one stage 3, same valid BDF, 2 before 3 by position
  3541	   299	                and by timestamp (and after `after_ts`)."""
  3542	   300	                s2, s3 = got.get("00000002", []), got.get("00000003", [])
  3543	   301	                if len(s2) != 1 or len(s3) != 1:
  3544	   302	                    return None
  3545	   303	                (n2, m2), (n3, m3) = s2[0], s3[0]
  3546	   304	                if not (n2 < n3 and ts(m2) < ts(m3) and m2.group(1) == m3.group(1)
  3547	   305	                        and bdf_ok(m2.group(1))):
  3548	   306	                    return None
  3549	   307	                if after_ts is not None and not ts(m2) > after_ts:
  3550	   308	                    return None
  3551	   309	                return (m2.group(0), m3.group(0))
  3552	   310	            replay = stages(C0, P0)
  3553	   311	            if bnds:
  3554	   312	                # Newer archives: exactly one boundary in the whole log, in the replay window,
  3555	   313	                # and both stage records after it there.
  3556	   314	                if len(bnds) != 1 or not C0 < bnds[0] < P0:
  3557	   315	                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
  3558	   316	                else:
  3559	   317	                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
  3560	   318	                    if ordered(stages(bnds[0], P0), t0) is None:
  3561	   319	                        problems.append("no stage 2 then stage 3 after the attempt boundary")
  3562	   320	            else:
  3563	   321	                # Legacy (attempt 4): the identical ordered pair live and in the replay.
  3564	   322	                live = ordered(stages(S0, O0))
  3565	   323	                if live is None or ordered(replay) != live:
  3566	   324	                    problems.append("legacy log: stage 2/3 not both live and replayed identically")
  3567	   325	    rc = rd(rc_file)
  3568	   326	    if rc != "0":
  3569	   327	        problems.append(f"QEMU rc {rc}")
  3570	   328	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
  3571	   329	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
  3572	   330	                      "module_digest_checked": digest_checked, "problems": problems,
  3573	   331	                      "notes": notes_all}, indent=2))
  3574	   332	    return 1 if problems else 0
  3575	   333	
  3576	   334	
  3577	   335	def main() -> int:
  3578	   336	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
  3579	   337	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
  3580	   338	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
  3581	   339	    ap.add_argument("--gpu", default=GPU)
  3582	   340	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
  3583	   341	    ap.add_argument("--json", action="store_true")
  3584	   342	    a = ap.parse_args()
  3585	   343	    if not 1 <= a.level <= 8:
  3586	   344	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
  3587	   345	    pf = preflight(a.gpu)
  3588	   346	    # The archived /init decides the level the guest will use.
  3589	   347	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
  3590	   348	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
  3591	   349	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
  3592	   350	    if a.json:
  3593	   351	        print(json.dumps(out, indent=2))
  3594	   352	    else:
  3595	   353	        print(json.dumps(pf, indent=2))
  3596	   354	        print("\n".join(out["plan"]))
  3597	   355	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
  3598	   356	    return 0 if out["ready"] else 1
  3599	   357	
  3600	   358	
  3601	   359	if __name__ == "__main__":
  3602	   360	    raise SystemExit(main())
  3603	
  3604	exec
  3605	/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
  3606	exec
  3607	/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '308,349p'" in /mnt/6tb/nvdriver
  3608	exec
  3609	/bin/bash -lc "nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '40,84p'" in /mnt/6tb/nvdriver
  3610	 succeeded in 0ms:
  3611	   308	                    return None
  3612	   309	                return (m2.group(0), m3.group(0))
  3613	   310	            replay = stages(C0, P0)
  3614	   311	            if bnds:
  3615	   312	                # Newer archives: exactly one boundary in the whole log, in the replay window,
  3616	   313	                # and both stage records after it there.
  3617	   314	                if len(bnds) != 1 or not C0 < bnds[0] < P0:
  3618	   315	                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
  3619	   316	                else:
  3620	   317	                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
  3621	   318	                    if ordered(stages(bnds[0], P0), t0) is None:
  3622	   319	                        problems.append("no stage 2 then stage 3 after the attempt boundary")
  3623	   320	            else:
  3624	   321	                # Legacy (attempt 4): the identical ordered pair live and in the replay.
  3625	   322	                live = ordered(stages(S0, O0))
  3626	   323	                if live is None or ordered(replay) != live:
  3627	   324	                    problems.append("legacy log: stage 2/3 not both live and replayed identically")
  3628	   325	    rc = rd(rc_file)
  3629	   326	    if rc != "0":
  3630	   327	        problems.append(f"QEMU rc {rc}")
  3631	   328	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
  3632	   329	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
  3633	   330	                      "module_digest_checked": digest_checked, "problems": problems,
  3634	   331	                      "notes": notes_all}, indent=2))
  3635	   332	    return 1 if problems else 0
  3636	   333	
  3637	   334	
  3638	   335	def main() -> int:
  3639	   336	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
  3640	   337	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
  3641	   338	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
  3642	   339	    ap.add_argument("--gpu", default=GPU)
  3643	   340	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
  3644	   341	    ap.add_argument("--json", action="store_true")
  3645	   342	    a = ap.parse_args()
  3646	   343	    if not 1 <= a.level <= 8:
  3647	   344	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
  3648	   345	    pf = preflight(a.gpu)
  3649	   346	    # The archived /init decides the level the guest will use.
  3650	   347	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
  3651	   348	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
  3652	   349	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
  3653	
  3654	 succeeded in 0ms:
  3655	    40	mount -t devtmpfs devtmpfs /dev
  3656	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  3657	    42	# The bring-up notes still reach the log through the dmesg replay below.
  3658	    43	dmesg -n 1
  3659	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  3660	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  3661	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  3662	    47	# Freshness boundary for the scorer, written into the kernel log itself so it is ordered
  3663	    48	# with the bring-up notes: only records after it belong to this attempt.
  3664	    49	echo nvrs-attempt-boundary > /dev/kmsg
  3665	    50	verdict=FAIL
  3666	    51	bdf=""
  3667	    52	for d in /sys/bus/pci/devices/*; do
  3668	    53	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  3669	    54	done
  3670	    55	if [ -z "\$bdf" ]; then
  3671	    56	    echo GB202_R595_NO_GPU
  3672	    57	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  3673	    58	    node=/dev/nvidia-rs-\$bdf
  3674	    59	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  3675	    60	    if [ -c \$node ]; then
  3676	    61	        # The single first-open; its result is reported, never retried.
  3677	    62	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  3678	    63	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  3679	    64	        echo GB202_R595_CONFIG_BEGIN
  3680	    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  3681	    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  3682	    67	        echo GB202_R595_CONFIG_END
  3683	    68	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  3684	    69	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  3685	    70	        # Literal match (-F): the BDF's dots are not wildcards.
  3686	    71	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  3687	    72	            verdict=PASS
  3688	    73	        fi
  3689	    74	    else
  3690	    75	        echo GB202_R595_NO_NODE
  3691	    76	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  3692	    77	    fi
  3693	    78	else
  3694	    79	    echo GB202_R595_INSMOD_FAIL
  3695	    80	fi
  3696	    81	echo GB202_R595_ATTEMPT_\$verdict
  3697	    82	sync
  3698	    83	poweroff -f
  3699	    84	INIT
  3700	
  3701	 succeeded in 0ms:
  3702	     1	#!/usr/bin/env python3
  3703	     2	"""Regression fixtures for `vfio_gb202_plan.py --score` (Codex rounds 31/32).
  3704	     3	
  3705	     4	    python3 tools/blackwell/test_vfio_score.py
  3706	     5	
  3707	     6	Builds adversarial variants of the attempt-4 PASS log and checks each verdict. Offline.
  3708	     7	"""
  3709	     8	from __future__ import annotations
  3710	     9	
  3711	    10	import json
  3712	    11	import subprocess
  3713	    12	import sys
  3714	    13	import tempfile
  3715	    14	from pathlib import Path
  3716	    15	
  3717	    16	ROOT = Path(__file__).resolve().parents[2]
  3718	    17	PLAN = ROOT / "tools/blackwell/vfio_gb202_plan.py"
  3719	    18	PASS_LOG = ROOT / "reports/blackwell-gb202-r595-attempt-4-serial.log"
  3720	    19	SPLIT = "GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  3721	    20	
  3722	    21	
  3723	    22	def verdict(text: str, rc: str = "0") -> str:
  3724	    23	    with tempfile.TemporaryDirectory() as d:
  3725	    24	        log, rcf = Path(d) / "log", Path(d) / "rc"
  3726	    25	        log.write_text(text)
  3727	    26	        rcf.write_text(rc + "\n")
  3728	    27	        out = subprocess.run([sys.executable, str(PLAN), "--score", str(log), str(rcf)],
  3729	    28	                             capture_output=True, text=True).stdout
  3730	    29	        return json.loads(out)["verdict"]
  3731	    30	
  3732	    31	
  3733	    32	def stale_stages(base: str) -> str:
  3734	    33	    """Moves the live console copies of the stage-2/3 records to before START."""
  3735	    34	    lines = base.split("\n")
  3736	    35	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  3737	    36	    moved = []
  3738	    37	    for stage in ("00000002", "00000003"):
  3739	    38	        for k in range(start + 1, len(lines)):
  3740	    39	            if lines[k].endswith(f"bringup note 47530001 {stage}") and "nvidia_rs" in lines[k]:
  3741	    40	                moved.append(lines.pop(k))
  3742	    41	                break
  3743	    42	    return "\n".join(lines[:start] + moved + lines[start:])
  3744	    43	
  3745	    44	
  3746	    45	def dup_replay(base: str) -> str:
  3747	    46	    """Live stage copies moved before START; their replay duplicated after CONFIG_END."""
  3748	    47	    moved = stale_stages(base)
  3749	    48	    lines = moved.split("\n")
  3750	    49	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  3751	    50	    reps = [l for l in lines[ce:] if l.endswith(("47530001 00000002", "47530001 00000003"))]
  3752	    51	    return "\n".join(lines[:ce + 1] + reps + lines[ce + 1:])
  3753	    52	
  3754	    53	
  3755	    54	def boundary_case(base: str, stage2_before: bool) -> str:
  3756	    55	    """A newer-archive log: the boundary record in the replay, stages around it."""
  3757	    56	    lines = base.split("\n")
  3758	    57	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  3759	    58	    bnd = "[    0.440000] nvrs-attempt-boundary"
  3760	    59	    if stage2_before:
  3761	    60	        # Stage 2 replayed before the boundary (and with an older timestamp).
  3762	    61	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
  3763	    62	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
  3764	    63	        lines.insert(ce + 2, bnd)
  3765	    64	    else:
  3766	    65	        lines.insert(ce + 1, bnd)
  3767	    66	    return "\n".join(lines)
  3768	    67	
  3769	    68	
  3770	    69	def _ce(lines):
  3771	    70	    return max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  3772	    71	
  3773	    72	
  3774	    73	def boundary_live_only(base: str) -> str:
  3775	    74	    lines = base.split("\n")
  3776	    75	    ce = _ce(lines)
  3777	    76	    lines = [l for k, l in enumerate(lines)
  3778	    77	             if not (k > ce and l.endswith(("47530001 00000002", "47530001 00000003")))]
  3779	    78	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
  3780	    79	    lines.insert(start + 1, "[    0.440000] nvrs-attempt-boundary")
  3781	    80	    return "\n".join(lines)
  3782	    81	
  3783	    82	
  3784	    83	def legacy_single_copy(base: str) -> str:
  3785	    84	    lines = base.split("\n")
  3786	    85	    ce = _ce(lines)
  3787	    86	    cb = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_BEGIN")
  3788	    87	    block = lines[cb:ce + 1]
  3789	    88	    rest = lines[:cb] + lines[ce + 1:]
  3790	    89	    rest = [l for k, l in enumerate(rest)
  3791	    90	            if not (k >= cb and l.endswith(("47530001 00000002", "47530001 00000003")))]
  3792	    91	    start = rest.index("GB202_R595_ATTEMPT_START level=1")
  3793	    92	    return "\n".join(rest[:start + 1] + block + rest[start + 1:])
  3794	    93	
  3795	    94	
  3796	    95	def reverse_replay(base: str) -> str:
  3797	    96	    lines = base.split("\n")
  3798	    97	    ce = _ce(lines)
  3799	    98	    k2 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000002"))
  3800	    99	    k3 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000003"))
  3801	   100	    lines[k2], lines[k3] = lines[k3], lines[k2]
  3802	   101	    return "\n".join(lines)
  3803	   102	
  3804	   103	
  3805	   104	def main() -> int:
  3806	   105	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
  3807	   106	    assert base.count(SPLIT) == 1
  3808	   107	    cases = {
  3809	   108	        "attempt 4 as captured": (base, "PASS"),
  3810	   109	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
  3811	   110	        "FAIL appended to the splitting printk": (
  3812	   111	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  3813	   112	        "FAIL behind a stray prefix": (
  3814	   113	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  3815	   114	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
  3816	   115	            "FAIL"),
  3817	   116	        "second open result split after GB202_": (
  3818	   117	            base.replace("GB202_R595_ATTEMPT_PASS\n",
  3819	   118	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
  3820	   119	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  3821	   120	        "open and PASS before START": (
  3822	   121	            base.replace("GB202_R595_ATTEMPT_START level=1",
  3823	   122	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
  3824	   123	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
  3825	   124	        "stage notes quoted by another driver": (
  3826	   125	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
  3827	   126	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
  3828	   127	            "FAIL"),
  3829	   128	        "contradictory module digests": (
  3830	   129	            base.replace("GB202_R595_ATTEMPT_START level=1",
  3831	   130	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
  3832	   131	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
  3833	   132	        "FAIL split after G": (
  3834	   133	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
  3835	   134	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
  3836	   135	        "FAIL split after GB20": (
  3837	   136	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
  3838	   137	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
  3839	   138	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  3840	   139	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  3841	   140	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
  3842	   141	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
  3843	   142	        "stage records moved before START (replay only after)": (
  3844	   143	            stale_stages(base), "FAIL"),
  3845	   144	        "full-width domain digits in the BDF": (
  3846	   145	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
  3847	   146	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
  3848	   147	        "live stages before START, replay duplicated after CONFIG_END": (
  3849	   148	            dup_replay(base), "FAIL"),
  3850	   149	        "boundary-mode: stage 2 before the kernel-log boundary": (
  3851	   150	            boundary_case(base, stage2_before=True), "FAIL"),
  3852	   151	        "boundary-mode: both stages after the kernel-log boundary": (
  3853	   152	            boundary_case(base, stage2_before=False), "PASS"),
  3854	   153	        "boundary-mode: boundary and stages only before OPEN_RC": (
  3855	   154	            boundary_live_only(base), "FAIL"),
  3856	   155	        "legacy: config moved before the live stages, replay deleted": (
  3857	   156	            legacy_single_copy(base), "FAIL"),
  3858	   157	        "boundary-mode: second boundary before START": (
  3859	   158	            "[    0.100000] nvrs-attempt-boundary\n" + boundary_case(base, stage2_before=False), "FAIL"),
  3860	   159	        "legacy: replay reversed (stage 3 before stage 2)": (reverse_replay(base), "FAIL"),
  3861	   160	    }
  3862	   161	    bad = 0
  3863	   162	    for name, case in cases.items():
  3864	   163	        text, want = case[0], case[1]
  3865	   164	        got = verdict(text, case[2] if len(case) > 2 else "0")
  3866	   165	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
  3867	   166	        bad += got != want
  3868	   167	    return 1 if bad else 0
  3869	   168	
  3870	   169	
  3871	   170	if __name__ == "__main__":
  3872	   171	    sys.exit(main())
  3873	
  3874	exec
  3875	/bin/bash -lc "rg -n 'GB202_R595|47530001|2bb1|panic|reboot:|0000:00:03.1' reports/blackwell-gb202-r595-attempt-4-serial.log | tail -65" in /mnt/6tb/nvdriver
  3876	 succeeded in 0ms:
  3877	/bin/bash: line 1: rg: command not found
  3878	
  3879	exec
  3880	/bin/bash -lc "rg -in '4753_?0001|0x4753_?000[2-9]' --glob '*.rs' | head -120" in /mnt/6tb/nvdriver
  3881	exec
  3882	/bin/bash -lc "rg -n 'CONFIG_READ_FAIL|BDF|panic|error note' reports/codex-review-r595-round36.md | cut -c1-300 | tail -24" in /mnt/6tb/nvdriver
  3883	 succeeded in 0ms:
  3884	/bin/bash: line 1: rg: command not found
  3885	
  3886	 succeeded in 0ms:
  3887	/bin/bash: line 1: rg: command not found
  3888	
  3889	exec
  3890	/bin/bash -lc 'ls reports/blackwell-gb202-r595-attempt* | head -50' in /mnt/6tb/nvdriver
  3891	exec
  3892	/bin/bash -lc "grep -nE 'GB202_R595|47530001|2bb1|panic|reboot:|0000:00:03.1' reports/blackwell-gb202-r595-attempt-4-serial.log | tail -65" in /mnt/6tb/nvdriver
  3893	 succeeded in 0ms:
  3894	reports/blackwell-gb202-r595-attempt-1-analysis.md
  3895	reports/blackwell-gb202-r595-attempt-1-serial.log
  3896	reports/blackwell-gb202-r595-attempt-2-analysis.md
  3897	reports/blackwell-gb202-r595-attempt-2-serial.log
  3898	reports/blackwell-gb202-r595-attempt-3-analysis.md
  3899	reports/blackwell-gb202-r595-attempt-3-serial.log
  3900	reports/blackwell-gb202-r595-attempt-4-analysis.md
  3901	reports/blackwell-gb202-r595-attempt-4-serial.log
  3902	reports/blackwell-gb202-r595-attempt-serial.log
  3903	reports/blackwell-gb202-r595-attempt1-serial.log
  3904	
  3905	 succeeded in 0ms:
  3906	2:[    0.000000] Command line: console=ttyS0 panic=-1
  3907	110:[    0.014209] Kernel command line: console=ttyS0 panic=-1
  3908	253:[    0.180161] pci 0000:00:03.0: [10de:2bb1] type 00 class 0x030000 conventional PCI endpoint
  3909	439:GB202_R595_ATTEMPT_START level=1
  3910	446:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  3911	452:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  3912	459:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  3913	460:GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  3914	462:GB202_R595_CONFIG_BEGIN
  3915	476:GB202_R595_CONFIG_END
  3916	478:[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  3917	484:[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  3918	491:[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  3919	493:GB202_R595_ATTEMPT_PASS
  3920	495:[    4.950887] reboot: Power down
  3921	
  3922	exec
  3923	/bin/bash -lc "git grep -inE '4753_?0001|0x4753_?000[2-9]' -- '*.rs' | head -120" in /mnt/6tb/nvdriver
  3924	 succeeded in 0ms:
  3925	src/nvidia/kernel/gsp_bringup.rs:77:const NOTE_GSP_STAGE: u32 = 0x4753_0001;
  3926	src/nvidia/kernel/gsp_bringup.rs:78:const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
  3927	src/nvidia/kernel/gsp_bringup.rs:79:const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
  3928	src/nvidia/kernel/gsp_bringup.rs:80:const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
  3929	src/nvidia/kernel/gsp_bringup.rs:81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
  3930	src/nvidia/kernel/gsp_bringup.rs:83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
  3931	src/nvidia/kernel/gsp_bringup.rs:2685:const NOTE_R595_EXIT: u32 = 0x4753_0007;
  3932	src/nvidia/kernel/gsp_bringup.rs:2688:const NOTE_R595_FLUSH: u32 = 0x4753_0008;
  3933	
  3934	exec
  3935	/bin/bash -lc "grep -nE '4753|stage|failed' reports/blackwell-gb202-r595-attempt-3-analysis.md | head -45" in /mnt/6tb/nvdriver
  3936	exec
  3937	/bin/bash -lc "grep -nE 'NOTE_GSP_STAGE|NOTE_R595_EXIT|NOTE_GSP_UNLOAD|NOTE_GSP_FW_STATUS' src/nvidia/kernel/gsp_bringup.rs | tail -60" in /mnt/6tb/nvdriver
  3938	 succeeded in 0ms:
  3939	24:| Exit | `47530007 00050005` (boot phase, −EIO), `dead0001` (parked) | same |
  3940	
  3941	 succeeded in 0ms:
  3942	77:const NOTE_GSP_STAGE: u32 = 0x4753_0001;
  3943	79:const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
  3944	81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
  3945	83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
  3946	1451:        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  3947	1461:                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3948	1463:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  3949	1511:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  3950	2217:    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
  3951	2656:/// `NOTE_R595_EXIT`: 0 on success, else `phase << 16 | -errno`. Phase 0 is the R595 entry
  3952	2664:    unsafe { nv_rs_bringup_note(pci, NOTE_R595_EXIT, v) };
  3953	2667:/// Where a `gsp_abi=595` boot was when it returned (`NOTE_R595_EXIT` bits 16..).
  3954	2685:const NOTE_R595_EXIT: u32 = 0x4753_0007;
  3955	2879:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  3956	3025:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  3957	3051:                NOTE_GSP_UNLOAD,
  3958	3059:                NOTE_GSP_UNLOAD_STATE,
  3959	3069:            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  3960	3101:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  3961	3105:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  3962	3125:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3963	3133:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0007) };
  3964	3152:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  3965	3154:                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3966	3170:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3967	3172:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  3968	3246:        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
  3969	3288:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
  3970	3292:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
  3971	3403:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  3972	3424:            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  3973	
  3974	exec
  3975	/bin/bash -lc "sed -n '246,274p;436,496p' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
  3976	 succeeded in 0ms:
  3977	[    0.178544] pci 0000:00:02.0: [8086:10d3] type 00 class 0x020000 PCIe Root Complex Integrated Endpoint
  3978	[    0.179493] pci 0000:00:02.0: BAR 0 [mem 0xfc100000-0xfc11ffff]
  3979	[    0.179498] pci 0000:00:02.0: BAR 1 [mem 0xfc120000-0xfc13ffff]
  3980	[    0.179505] pci 0000:00:02.0: BAR 2 [io  0xc0c0-0xc0df]
  3981	[    0.179509] pci 0000:00:02.0: BAR 3 [mem 0xfc150000-0xfc153fff]
  3982	[    0.179527] pci 0000:00:02.0: ROM [mem 0xfc000000-0xfc07ffff pref]
  3983	[    0.179561] pci 0000:00:02.0: enabling Extended Tags
  3984	[    0.180161] pci 0000:00:03.0: [10de:2bb1] type 00 class 0x030000 conventional PCI endpoint
  3985	[    0.181640] pci 0000:00:03.0: BAR 0 [mem 0xf8000000-0xfbffffff]
  3986	[    0.181654] pci 0000:00:03.0: BAR 1 [mem 0xe0000000000-0xe1fffffffff 64bit pref]
  3987	[    0.181668] pci 0000:00:03.0: BAR 3 [mem 0xe2000000000-0xe2001ffffff 64bit pref]
  3988	[    0.181672] pci 0000:00:03.0: BAR 5 [io  0xc000-0xc07f]
  3989	[    0.181679] pci 0000:00:03.0: ROM [mem 0xfc080000-0xfc0fffff pref]
  3990	[    0.181712] pci 0000:00:03.0: Enabling HDA controller
  3991	[    0.181750] pci 0000:00:03.0: Video device with shadowed ROM at [mem 0x000c0000-0x000dffff]
  3992	[    0.182170] pci 0000:00:04.0: [10de:22e8] type 00 class 0x040300 PCIe Root Complex Integrated Endpoint
  3993	[    0.182796] pci 0000:00:04.0: BAR 0 [mem 0xfc154000-0xfc157fff]
  3994	[    0.187891] pci 0000:00:1f.0: [8086:2918] type 00 class 0x060100 conventional PCI endpoint
  3995	[    0.188188] pci 0000:00:1f.0: quirk: [io  0x0600-0x067f] claimed by ICH6 ACPI/GPIO/TCO
  3996	[    0.188364] pci 0000:00:1f.2: [8086:2922] type 00 class 0x010601 conventional PCI endpoint
  3997	[    0.188877] pci 0000:00:1f.2: BAR 4 [io  0xc0e0-0xc0ff]
  3998	[    0.188882] pci 0000:00:1f.2: BAR 5 [mem 0xfc159000-0xfc159fff]
  3999	[    0.189173] pci 0000:00:1f.3: [8086:2930] type 00 class 0x0c0500 conventional PCI endpoint
  4000	[    0.189819] pci 0000:00:1f.3: BAR 4 [io  0x0700-0x073f]
  4001	[    0.193072] ACPI: PCI: Interrupt link LNKA configured for IRQ 10
  4002	[    0.193215] ACPI: PCI: Interrupt link LNKB configured for IRQ 10
  4003	[    0.193347] ACPI: PCI: Interrupt link LNKC configured for IRQ 11
  4004	[    0.193463] ACPI: PCI: Interrupt link LNKD configured for IRQ 11
  4005	[    0.193617] ACPI: PCI: Interrupt link LNKE configured for IRQ 10
  4006	[    0.435860] Freeing unused kernel image (rodata/data gap) memory: 1712K
  4007	[    0.441195] x86/mm: Checked W+X mappings: passed, no W+X pages found.
  4008	[    0.441200] Run /init as init process
  4009	GB202_R595_ATTEMPT_START level=1
  4010	[    0.446800] nvidia_rs: loading out-of-tree module taints kernel.
  4011	[    0.446807] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
  4012	[    0.449488] ACPI: \_SB_.GSIH: Enabled at IRQ 23
  4013	[    0.449570] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
  4014	[    0.449594] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
  4015	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  4016	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  4017	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  4018	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  4019	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  4020	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  4021	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  4022	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  4023	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  4024	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  4025	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  4026	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  4027	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  4028	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  4029	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  4030	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  4031	RC=0
  4032	GB202_R595_CONFIG_BEGIN
  4033	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
  4034	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
  4035	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
  4036	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
  4037	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
  4038	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  4039	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
  4040	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
  4041	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
  4042	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
  4043	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  4044	*
  4045	00000100
  4046	GB202_R595_CONFIG_END
  4047	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  4048	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  4049	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  4050	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  4051	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  4052	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  4053	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  4054	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  4055	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  4056	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  4057	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  4058	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  4059	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  4060	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  4061	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  4062	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  4063	GB202_R595_ATTEMPT_PASS
  4064	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
  4065	[    4.950887] reboot: Power down
  4066	
  4067	exec
  4068	/bin/bash -lc 'for f in reports/codex-review-r595-round{32,33,34,35}.md; do tail -9 "$f"; done' in /mnt/6tb/nvdriver
  4069	 succeeded in 0ms:
  4070	|---|---|---|---|
  4071	| High | **A FAIL still scores PASS.** I appended `GB202_R595_ATTEMPT_FAIL` to the printk interrupting attempt 4’s open result. The repair erased the literal FAIL before counting markers. A second `OPEN_RC=1` split immediately after `GB202_` also escaped detection. | [repair and count:211](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:211), [serial split:460](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:460) | Preserve every raw marker. Rejoin only an unambiguous split around a recognized printk, and reject unresolved marker fragments. |
  4072	| High | **Stale evidence still scores PASS.** A fixture with its only open result and PASS **before** START passed when stage 2 and 3 followed START. Another passed with both `nvidia_rs` notes quoted inside another driver’s messages. Genuine notes on different BDFs were rejected. | [open and verdict:223](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:223), [note matching:231](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:231) | Require a complete START record, then the open result, then PASS. Match complete timestamped `nvidia_rs` records on one BDF between START and PASS. |
  4073	| Medium | **The optional digest check accepts contradictory evidence.** A matching digest followed by a different digest scored PASS with `module_digest_checked=true`. A malformed digest also passed. | [guest emitter:43](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:43), [digest check:240](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:240), [reported status:249](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:249) | Allow an absent marker for legacy logs. If present, require exactly one valid in-attempt digest and a matching archive digest before reporting it checked. |
  4074	| High | **The boot Release order is corrected, but DMA drain remains unverified.** A failed BME clear emits `dead0004` and parks. After a successful clear, the flush-touched path waits 1 ms, verifies `0/0`, then retires. The wait supplies no completion evidence for earlier DMA. | [BME readback:289](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:289), [clear and park:3121](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3121), [delay and restore:3137](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3137), [retire:3153](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3153) | Establish a documented drain guarantee covering outstanding DMA before retargeting or freeing memory. Park if quiescence cannot be established. |
  4075	| Medium | **Live-session Release bypasses the fix.** It retires immediately after a confirmed halt, skipping BME clear, drain and flush restoration. The live-session gate is disabled, so this path did not affect attempt 4. | [live Release:1457](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1457), [disabled gate:2332](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2332) | Route both Release paths through the same checked teardown before enabling live sessions. |
  4076	| Info | **The root-cause qualification is supported.** The report identifies the flush pair as the leading explanation for attempts 2–3, acknowledges the DMA-layout change and names the missing firmware evidence. Offline rescoring with QEMU rc 0 returned FAIL for attempts 1–3 and PASS for attempt 4. | [attribution:41](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:41), [evidence limits:52](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:52) | None. |
  4077	
  4078	OPEN
  4079	|---|---|---|---|
  4080	| High | **A split FAIL still scores PASS.** All eight round-32 fixtures gave their expected verdicts. But inserting one complete note after `GB20` in an extra `GB202_R595_ATTEMPT_FAIL` hid the FAIL. Neither resulting line contains `GB202`. Splits after `G`, `GB`, and `GB2` also passed. | [vfio_gb202_plan.py:227](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:227), [vfio_gb202_plan.py:237](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:237) | Recognize splits at every boundary inside a marker. Reconstruct and count the marker when unambiguous, and reject ambiguous fragments. |
  4081	| High | **Stage 3 can come after PASS.** A complete PASS marker immediately followed by the only stage-3 note and a newline scored PASS. Repair accepted an empty marker remainder and moved the note before PASS. Separately, stage 3 then stage 2, repeated in the same order by `dmesg`, scored PASS despite the reversed event timestamps. | [vfio_gb202_plan.py:229](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:229), [vfio_gb202_plan.py:265](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:265), [guest replay:62](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:62) | Require a proper marker prefix and nonempty remainder. Verify stage order within one chronological stream and validate the BDF fields; `0000:00:ff.9` also passed. |
  4082	| High | **Explicit guest failures score PASS.** Adding any one of `NO_GPU`, `NO_NODE`, or `INSMOD_FAIL` to a passing log still yielded PASS. Each selects a guest branch that leaves the verdict at FAIL. The optional digest checks behaved as requested. | [vfio_gb202_plan.py:206](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:206), [vfio_gb202_plan.py:244](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:244), [guest branches:49](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:49) | Treat those three markers as terminal failures wherever they appear. |
  4083	| High | **BME readback plus Transactions Pending does not establish a general DMA drain.** `0x68[21]` is the expected TP bit here. A physical config-read completion orders earlier writes from the same requester in the same traffic class. The relaxed-ordering exception concerns the **completion’s** RO bit; RO on an earlier write alone does not defeat that readback. The code establishes no traffic-class bound. TP covers outstanding non-posted requests. A guest read served entirely from emulated config produces no endpoint completion. QEMU 10.2.1 and Linux VFIO normally forward the relevant BME and TP bits on this PF path. | [pci_adapter.c:290](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:290), [pci_adapter.c:310](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:310), [guest config:469](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:469), [PCIe §§2.4–2.5](https://studylib.net/doc/28952562/pci-sig.-pci-express-base-specification--revision-6.0--ve...), [QEMU config reads](https://github.com/qemu/qemu/blob/v10.2.1/hw/vfio/pci.c#L1290-L1318), [VFIO register masks](https://github.com/torvalds/linux/blob/v7.0/drivers/vfio/pci/vfio_pci_config.c#L625-L638) | Establish that all relevant writes use the ordered path and that the fence reaches hardware, or use a documented GB20x drain covering those writes. Park while either condition is unverified. |
  4084	| High, conditional | **The drain covers function `.0` only.** HDA `01:00.1` is a separate requester. It matters if it can address the retiring buffers. Likewise, if ATS/PRI is active, TP clear alone establishes neither device translation-cache invalidation nor completion of outstanding page-request handling. The review found no evidence that HDA touched these buffers or that PRI was active. | [both assigned functions:3](/mnt/6tb/nvdriver/run-attempt.sh:3), [GPU DMA allocation:2731](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2731), [single-function poll:310](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:310), [PCIe ch. 10](https://studylib.net/doc/28952562/pci-sig.-pci-express-base-specification--revision-6.0--ve...) | Establish exclusive buffer use by `.0` and the ATS/PRI state for this path. Where applicable, quiesce shared users and complete translation invalidation and page-request teardown before reuse. |
  4085	| Medium | **The 100 ms deadline is not enforced.** The boot path correctly parks with `dead0007` on poll error before flush restore or retirement. But each 10–20 µs sleep advances the counter by exactly 10 µs, and a late clear is accepted before the timeout check. | [pci_adapter.c:315](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:315), [park:3132](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3132), [restore:3147](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3147), [retire:3162](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3162) | Use a monotonic deadline and park if idle was not observed by expiry. |
  4086	
  4087	OPEN
  4088	| Severity | Finding | Evidence (file:line) | Fix |
  4089	|---|---|---|---|
  4090	| High | **Stale stage records score PASS.** I moved both stages before START and left only their identical `dmesg` replay between START and PASS. The timestamps still compare in order, so the scorer accepts an attempt with no fresh stage events. | [Scorer:269](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:269), [guest replay:65](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:65) | Capture a kernel-log sequence boundary at START and use only newer records for the guest verdict and scorer. |
  4091	| Medium | **An invalid BDF scores PASS.** Replacing the domain with four full-width zeros (`００００:00:03.0`) still passed. Conversely, valid ASCII domain `000a` failed. | [Note grammar:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [BDF check:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275) | Use `[0-9a-f]{4}` for the domain and `[0-7]` for the function. |
  4092	| Medium | **A late clear can still succeed.** `sampled` is taken before the PCI config read. A read begun at 99 ms that returns clear at 101 ms passes the 100 ms deadline. The mock advances time only during sleep. | [Poll:313](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:313), [success check:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [mock clock:31](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:31) | Sample time immediately after the read. Add a mock read that crosses the deadline and must return `-EBUSY`. |
  4093	| High | **The DMA argument is conditional, but its premises remain unverified for this setup.** The capture establishes a 256-byte guest config view. Physical ATS/PRI state and the traffic class of the GPU’s posted writes remain unverified. Both functions share a VFIO group, so an unbound HDA driver alone does not establish DMA isolation. Attempt 4 also predates the drain. | [Drain claim:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [config length:475](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:475), [group membership:28](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:28), [VFIO group semantics](https://www.kernel.org/doc/html/latest/driver-api/vfio.html) | State TC0, HDA quiescence, and physical ATS/PRI state as assumptions until supported by endpoint and host evidence. |
  4094	| Verified | All 12 fixtures returned their expected verdicts in memory. All three terminal failure markers failed individually. Repair requires the full prefix and a nonempty remainder, and the guest sets `dmesg -n 1` before START. | [Fixtures:35](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:35), [repair:227](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:227), [terminal markers:248](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:248), [guest init:43](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:43) | None for these checks. |
  4095	
  4096	OPEN
  4097	| Severity | Finding | Evidence (file:line) | Fix |
  4098	|---|---|---|---|
  4099	| High | **Legacy false PASS.** I moved both live stage records before START and duplicated their replay after CONFIG_END. The scorer counted two copies of each stage even though neither appeared live during the attempt. | [vfio_gb202_plan.py:291](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:291), [test_vfio_score.py:32](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:32) | Require each stage once between START and OPEN_RC and again with the identical timestamp and BDF between CONFIG_END and PASS. Add the duplicate-replay fixture. |
  4100	| High | **Uptime false PASS.** A pre-START stage 2 at `3.660162`, replayed after `START_UPTIME=3.66`, scored PASS with a fresh stage 3. A sample taken at `3.669` prints `3.66`, so the comparison accepts evidence older than the sample. | [build_gb202_initramfs.sh:48](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:48), [vfio_gb202_plan.py:290](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:290), [Linux uptime formatter](https://raw.githubusercontent.com/torvalds/linux/master/fs/proc/uptime.c) | Emit a boundary record into the kernel log before `insmod` and require both stages to follow it in the replay. |
  4101	| Verified | All 14 scorer fixtures returned their expected verdicts. ASCII `000a:00:03.7` passed. A full-width domain, a full-width function digit, and function `8` each failed. | [vfio_gb202_plan.py:203](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:203), [test_vfio_score.py:83](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:83) | None. |
  4102	| Verified | The PCI poll samples time after the config read. All 103 host fixture checks passed, including clear (`0`), stuck (`-EBUSY`), late clear (`-EBUSY`), and read error (`-EIO`). | [pci_adapter.c:320](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:320), [pci-fixtures.c:76](/mnt/6tb/nvdriver/src/nvidia/kernel/pci-fixtures.c:76), [pci_mock.h:73](/mnt/6tb/nvdriver/src/nvidia/kernel/pci_mock.h:73) | None. |
  4103	| Verified | The report identifies TC0, HDA quiescence, and disabled physical ATS/PRI as assumptions. It also states that attempt 4 predates the drain. | [attempt-4-analysis.md:93](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:93), [attempt-4-analysis.md:104](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-analysis.md:104) | None. |
  4104	
  4105	OPEN
  4106	
  4107	exec
  4108	/bin/bash -lc "grep -nE 'GB202_R595|4753000[157]' reports/blackwell-gb202-r595-attempt-3-serial.log | tail -40; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3044,3084p'" in /mnt/6tb/nvdriver
  4109	 succeeded in 0ms:
  4110	438:GB202_R595_ATTEMPT_START level=1
  4111	445:[    0.442587] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  4112	447:[    3.664144] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  4113	452:GB202_R595_OPEN_RC=1
  4114	457:[    0.442587] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  4115	459:[    3.664144] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  4116	585:[    4.475128] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  4117	586:[    4.475129] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
  4118	595:[    4.475128] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  4119	596:[    4.475129] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
  4120	597:GB202_R595_ATTEMPT_FAIL
  4121	  3044	            r595_latch_recovery(gpu_id);
  4122	  3045	        }
  4123	  3046	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  4124	  3047	        // the suspend / HALTED observations (bit 1 / bit 0).
  4125	  3048	        unsafe {
  4126	  3049	            nv_rs_bringup_note(
  4127	  3050	                pci,
  4128	  3051	                NOTE_GSP_UNLOAD,
  4129	  3052	                match unloaded.status {
  4130	  3053	                    Ok(()) => 0,
  4131	  3054	                    Err(s) => 0x8000_0000 | s.0,
  4132	  3055	                },
  4133	  3056	            );
  4134	  3057	            nv_rs_bringup_note(
  4135	  3058	                pci,
  4136	  3059	                NOTE_GSP_UNLOAD_STATE,
  4137	  3060	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  4138	  3061	            );
  4139	  3062	        }
  4140	  3063	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  4141	  3064	        // follows does not replace it.
  4142	  3065	        post_init.map_err(status_errno)?;
  4143	  3066	        unloaded.status.map_err(status_errno)?;
  4144	  3067	        unsafe {
  4145	  3068	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  4146	  3069	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  4147	  3070	        }
  4148	  3071	        Ok(())
  4149	  3072	    })();
  4150	  3073	
  4151	  3074	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  4152	  3075	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  4153	  3076	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  4154	  3077	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  4155	  3078	    if let (Some(rpc), Ok(())) = (keep, &res) {
  4156	  3079	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  4157	  3080	        return Ok(());
  4158	  3081	    }
  4159	  3082	    if res.is_ok() {
  4160	  3083	        *phase = R595Phase::Teardown;
  4161	  3084	    }
  4162	
  4163	exec
  4164	/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3024,3048p;3082,3190p'; ls target/vm-gb202/module.sha256" in /mnt/6tb/nvdriver
  4165	 succeeded in 0ms:
  4166	  3024	            keep = Some(rpc);
  4167	  3025	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  4168	  3026	            return Ok(());
  4169	  3027	        }
  4170	  3028	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  4171	  3029	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  4172	  3030	        // awaited. A clean halt lets the buffers go back.
  4173	  3031	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  4174	  3032	            &mut host,
  4175	  3033	            &mut state.r595_q,
  4176	  3034	            &mut mem,
  4177	  3035	            &mut state.r595_elem,
  4178	  3036	            &mut rpc,
  4179	  3037	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  4180	  3038	        );
  4181	  3039	        halted = unloaded.halted;
  4182	  3040	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  4183	  3041	        // halt still lets the buffers go, but the reset requirement must outlive them.
  4184	  3042	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  4185	  3043	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  4186	  3044	            r595_latch_recovery(gpu_id);
  4187	  3045	        }
  4188	  3046	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  4189	  3047	        // the suspend / HALTED observations (bit 1 / bit 0).
  4190	  3048	        unsafe {
  4191	  3082	    if res.is_ok() {
  4192	  3083	        *phase = R595Phase::Teardown;
  4193	  3084	    }
  4194	  3085	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  4195	  3086	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  4196	  3087	    // stock attempts it and only logs a failure.
  4197	  3088	    if clock_boost {
  4198	  3089	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  4199	  3090	            let mut host = R595Host {
  4200	  3091	                regs: &mut guard,
  4201	  3092	                reg_save_area: [0; 8],
  4202	  3093	            };
  4203	  3094	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  4204	  3095	                &mut host,
  4205	  3096	                &mut ws.as_mut().r595_fsp_pkt,
  4206	  3097	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  4207	  3098	            )
  4208	  3099	            .is_err()
  4209	  3100	            {
  4210	  3101	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  4211	  3102	            }
  4212	  3103	        } else {
  4213	  3104	            // The register lock was not available: clock boost was left enabled.
  4214	  3105	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  4215	  3106	        }
  4216	  3107	    }
  4217	  3108	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  4218	  3109	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  4219	  3110	    let _ = touched;
  4220	  3111	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  4221	  3112	        cot_sent,
  4222	  3113	        halted,
  4223	  3114	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  4224	  3115	        cot_sent && !halted && stop_gsp_engine(lease, family),
  4225	  3116	    );
  4226	  3117	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  4227	  3118	        // Before anything the device might address is freed or retargeted, the function
  4228	  3119	        // stops mastering, verified by config readback (Codex rounds 17 and 31). A boot
  4229	  3120	        // that is torn down here (levels 1..8 keep no session) needs no mastering after,
  4230	  3121	        // and the next boot re-enables it. A failed clear parks everything.
  4231	  3122	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  4232	  3123	            // Mastering could not be confirmed off: never free what the device might still
  4233	  3124	            // address. Keep everything owned and require a reset (Codex round 18).
  4234	  3125	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4235	  3126	            park_r595(gpu_id, ws, dma, true);
  4236	  3127	            return Err(res.err().unwrap_or(-5));
  4237	  3128	        }
  4238	  3129	        // Drain evidence (Codex round 32): the BME readback's completion already pushed every
  4239	  3130	        // earlier posted write ahead of it; non-posted requests still in flight show as
  4240	  3131	        // Transactions Pending. Not idle within 100 ms: keep everything owned.
  4241	  3132	        if unsafe { nv_rs_pci_wait_no_pending(pci, 100_000) } != 0 {
  4242	  3133	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0007) };
  4243	  3134	            park_r595(gpu_id, ws, dma, true);
  4244	  3135	            return Err(res.err().unwrap_or(-5));
  4245	  3136	        }
  4246	  3137	        // The flush page is about to be freed: the FB hub must verifiably name nothing again
  4247	  3138	        // (the reset pair this boot was admitted with). Mastering is off and drained (above);
  4248	  3139	        // 1 ms more margin before the target changes.
  4249	  3140	        if flush_touched {
  4250	  3141	            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
  4251	  3142	                let mut host = R595Host {
  4252	  3143	                    regs: &mut guard,
  4253	  3144	                    reg_save_area: [0; 8],
  4254	  3145	                };
  4255	  3146	                nv_rs_core::gpu::gsp_sequencer::SequencerHost::delay_us(&mut host, 1000);
  4256	  3147	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
  4257	  3148	            });
  4258	  3149	            if restored != Some((0, 0)) {
  4259	  3150	                // The register may still name the page: keep it (and everything) owned, and
  4260	  3151	                // stop the function from mastering whatever an unload left running.
  4261	  3152	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  4262	  3153	                if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  4263	  3154	                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4264	  3155	                }
  4265	  3156	                park_r595(gpu_id, ws, dma, true);
  4266	  3157	                return Err(res.err().unwrap_or(-5));
  4267	  3158	            }
  4268	  3159	        }
  4269	  3160	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  4270	  3161	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  4271	  3162	        if !retire_r595(gpu_id, pci, ws, dma) {
  4272	  3163	            return Err(res.err().unwrap_or(-5));
  4273	  3164	        }
  4274	  3165	    } else {
  4275	  3166	        // The COT may have been published and the halt is unconfirmed: contain (no new
  4276	  3167	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  4277	  3168	        // BME clear is noted; the memory stays owned either way.
  4278	  3169	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  4279	  3170	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4280	  3171	        }
  4281	  3172	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  4282	  3173	        park_r595(gpu_id, ws, dma, true);
  4283	  3174	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  4284	  3175	        return Err(res.err().unwrap_or(-5));
  4285	  3176	    }
  4286	  3177	    match res {
  4287	  3178	        // Without a live R595 session the boot was torn down again.
  4288	  3179	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  4289	  3180	        other => other,
  4290	  3181	    }
  4291	  3182	}
  4292	  3183	
  4293	  3184	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  4294	  3185	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
  4295	  3186	/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
  4296	  3187	/// at boot entry under the R595 boot claim.
  4297	  3188	#[inline(never)]
  4298	  3189	fn install_r595_session(
  4299	  3190	    gpu_id: u32,
  4300	target/vm-gb202/module.sha256
  4301	
  4302	exec
  4303	/bin/bash -lc "git grep -inE 'config_read_fail|diagnostic.only|optional config' -- 'reports/*analysis.md' 'tools/blackwell/*' | head -35; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2652,2688p'" in /mnt/6tb/nvdriver
  4304	 succeeded in 0ms:
  4305	  2652	    note_r595_exit(lease.pci_token(), phase as u32, r);
  4306	  2653	    r
  4307	  2654	}
  4308	  2655	
  4309	  2656	/// `NOTE_R595_EXIT`: 0 on success, else `phase << 16 | -errno`. Phase 0 is the R595 entry
  4310	  2657	/// before `boot_gsp_rm_r595` (bootstrap availability, boot claim, recovery latch,
  4311	  2658	/// firmware request).
  4312	  2659	fn note_r595_exit(pci: *mut c_void, phase: u32, r: Result<(), i32>) {
  4313	  2660	    let v = match r {
  4314	  2661	        Ok(()) => 0,
  4315	  2662	        Err(e) => (phase << 16) | (e.unsigned_abs() & 0xffff),
  4316	  2663	    };
  4317	  2664	    unsafe { nv_rs_bringup_note(pci, NOTE_R595_EXIT, v) };
  4318	  2665	}
  4319	  2666	
  4320	  2667	/// Where a `gsp_abi=595` boot was when it returned (`NOTE_R595_EXIT` bits 16..).
  4321	  2668	#[derive(Clone, Copy)]
  4322	  2669	#[repr(u32)]
  4323	  2670	enum R595Phase {
  4324	  2671	    /// Bootstrap availability, recovery latch, park/live-slot admission.
  4325	  2672	    Admission = 1,
  4326	  2673	    /// Workspace/DMA allocation and staging (`prepare_r595_*`).
  4327	  2674	    Prepare = 2,
  4328	  2675	    /// Read-only pre-boot checks (GFW boot, fuse, CC).
  4329	  2676	    PreBootChecks = 3,
  4330	  2677	    /// `pci_set_master`.
  4331	  2678	    BusMaster = 4,
  4332	  2679	    /// Clock boost, WPR2, FB size, FSP/COT, INIT_DONE, post-init RPCs and unload.
  4333	  2680	    Boot = 5,
  4334	  2681	    /// Teardown: clock-boost disable, release or park.
  4335	  2682	    Teardown = 6,
  4336	  2683	}
  4337	  2684	
  4338	  2685	const NOTE_R595_EXIT: u32 = 0x4753_0007;
  4339	  2686	/// FB hub sysmem flush: the pair at admission (0x08 LO, 0x09 HI, must be 0/0) and the
  4340	  2687	/// readback after programming (0x0a LO, 0x0b HI).
  4341	  2688	const NOTE_R595_FLUSH: u32 = 0x4753_0008;
  4342	
  4343	exec
  4344	/bin/bash -lc "python3 -B - <<'PY'
  4345	import contextlib, io, json, re, runpy
  4346	from pathlib import Path
  4347	from unittest.mock import Mock
  4348	t = runpy.run_path('tools/blackwell/test_vfio_score.py')
  4349	score = runpy.run_path(str(t['PLAN']))['score']
  4350	def verdict(s, rc='0'):
  4351	    def f(text):
  4352	        p = Mock(spec=Path)
  4353	        p.is_file.return_value = True
  4354	        p.read_text.return_value = text
  4355	        return p
  4356	    with contextlib.redirect_stdout(io.StringIO()) as out:
  4357	        code = score(f(s), f(rc))
  4358	    j = json.loads(out.getvalue())
  4359	    assert code == int(j['verdict'] == 'FAIL')
  4360	    return j['verdict']
  4361	t['main'].__globals__['verdict'] = verdict
  4362	with contextlib.redirect_stdout(io.StringIO()) as out:
  4363	    assert t['main']() == 0
  4364	print('regressions', len(out.getvalue().splitlines()))
  4365	base = t['PASS_LOG'].read_text()
  4366	modern = t['boundary_case'](base, False)
  4367	start = 'GB202_R595_ATTEMPT_START level=1'
  4368	digest = Path('target/vm-gb202/module.sha256').read_text().strip()
  4369	modern = modern.replace(start, start+'\\nGB202_R595_MODULE_SHA256='+digest)
  4370	for name,s in [('legacy',base),('boundary',modern)]:
  4371	    variants = {}
  4372	    variants['nonzero teardown exit'] = s.replace('47530007 00000000','47530007 00060005')
  4373	    variants['HDA stages'] = re.sub(r'00:03\\.0(?=: bringup note 47530001 0000000[23])','00:04.0',s)
  4374	    variants['crossed config delimiters'] = s.replace('GB202_R595_CONFIG_END\\n','').replace('GB202_R595_CONFIG_BEGIN','GB202_R595_CONFIG_END\\nGB202_R595_CONFIG_BEGIN').replace('GB202_R595_ATTEMPT_PASS','GB202_R595_ATTEMPT_PASS\\nGB202_R595_CONFIG_END')
  4375	    if name == 'legacy':
  4376	        old = s.replace('3.660162]','0.400001]').replace('4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001','0.400002] nvidia_rs 0000:00:03.0: bringup note 47530001')
  4377	        records = [l for l in old.splitlines() if l.endswith(('47530001 00000002','47530001 00000003'))][:2]
  4378	        variants['pre-init stages copied in both windows'] = old.replace('[    0.435860]', '\\n'.join(records)+'\\n[    0.435860]',1)
  4379	    if name == 'boundary':
  4380	        variants['damaged boundary downgrade'] = s.replace('[    0.440000] nvrs-attempt-boundary','[    4.940000] nvrs-attempt-boundary [truncated]')
  4381	        variants['unchanged late complete boundary'] = s.replace('0.440000] nvrs-attempt-boundary','4.940000] nvrs-attempt-boundary')
  4382	    for k, v in variants.items():
  4383	        assert v "'!= s
  4384	        print(name,k,verdict(v))
  4385	PY' in /mnt/6tb/nvdriver
  4386	 succeeded in 0ms:
  4387	regressions 21
  4388	legacy nonzero teardown exit PASS
  4389	legacy HDA stages PASS
  4390	legacy crossed config delimiters PASS
  4391	legacy pre-init stages copied in both windows PASS
  4392	boundary nonzero teardown exit PASS
  4393	boundary HDA stages PASS
  4394	boundary crossed config delimiters PASS
  4395	boundary damaged boundary downgrade PASS
  4396	boundary unchanged late complete boundary FAIL
  4397	
  4398	codex
  4399	| Severity | Finding | Evidence (file:line) | Fix |
  4400	|---|---|---|---|
  4401	| High | **Both modes passed an explicit teardown failure.** Changing both copies of the driver’s exit note from `47530007 00000000` to `47530007 00060005` (teardown `-EIO`) still scored PASS. | [vfio_gb202_plan.py:293](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:293), [gsp_bringup.rs:2662](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2662), [gsp_bringup.rs:2682](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2682) | Reject a nonzero exit note for the attempted GPU even when stages 2 and 3 succeeded. |
  4402	| High | **Both modes passed with stages from the audio device.** Changing only the stage-2/3 BDF to `0000:00:04.0` left the actual GPU at `0000:00:03.0` with neither stage. | [vfio_gb202_plan.py:304](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:304), [GPU enumeration:253](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:253), [audio enumeration:262](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:262) | Match the pair to the guest BDF selected for `10de:2bb1`. |
  4403	| High | **A damaged boundary silently selected legacy mode.** A boundary timestamped `4.940000`, later than both stages, correctly scored FAIL. Appending ` [truncated]` to that line changed the verdict to PASS with the same stages and module digest. | [vfio_gb202_plan.py:271](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:271), [vfio_gb202_plan.py:320](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:320) | Reject malformed boundary records. Require a valid boundary for archives known to emit one. |
  4404	| High | **Legacy mode passed stages proven stale.** I placed the pair before `/init` at `0.400001` and `0.400002`, then repeated those exact records in both accepted windows. | [vfio_gb202_plan.py:322](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:322), [guest init timestamp:438](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:438) | Reject a legacy pair if either identical record already appeared before START. |
  4405	| Medium | **Both modes passed with the last `CONFIG_END` after PASS.** A stray `CONFIG_END` before `CONFIG_BEGIN` supplied the replay boundary while the actual config block was still open. | [vfio_gb202_plan.py:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275), [vfio_gb202_plan.py:279](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:279) | Require exactly one config block ordered `OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS`. |
  4406	| Verified | All 21 existing fixtures returned their expected verdicts in memory. | [test_vfio_score.py:107](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:107) | Add the counterexamples above. |
  4407	
  4408	OPEN
  4409	tokens used
  4410	47,871
  4411	| Severity | Finding | Evidence (file:line) | Fix |
  4412	|---|---|---|---|
  4413	| High | **Both modes passed an explicit teardown failure.** Changing both copies of the driver’s exit note from `47530007 00000000` to `47530007 00060005` (teardown `-EIO`) still scored PASS. | [vfio_gb202_plan.py:293](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:293), [gsp_bringup.rs:2662](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2662), [gsp_bringup.rs:2682](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2682) | Reject a nonzero exit note for the attempted GPU even when stages 2 and 3 succeeded. |
  4414	| High | **Both modes passed with stages from the audio device.** Changing only the stage-2/3 BDF to `0000:00:04.0` left the actual GPU at `0000:00:03.0` with neither stage. | [vfio_gb202_plan.py:304](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:304), [GPU enumeration:253](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:253), [audio enumeration:262](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:262) | Match the pair to the guest BDF selected for `10de:2bb1`. |
  4415	| High | **A damaged boundary silently selected legacy mode.** A boundary timestamped `4.940000`, later than both stages, correctly scored FAIL. Appending ` [truncated]` to that line changed the verdict to PASS with the same stages and module digest. | [vfio_gb202_plan.py:271](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:271), [vfio_gb202_plan.py:320](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:320) | Reject malformed boundary records. Require a valid boundary for archives known to emit one. |
  4416	| High | **Legacy mode passed stages proven stale.** I placed the pair before `/init` at `0.400001` and `0.400002`, then repeated those exact records in both accepted windows. | [vfio_gb202_plan.py:322](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:322), [guest init timestamp:438](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:438) | Reject a legacy pair if either identical record already appeared before START. |
  4417	| Medium | **Both modes passed with the last `CONFIG_END` after PASS.** A stray `CONFIG_END` before `CONFIG_BEGIN` supplied the replay boundary while the actual config block was still open. | [vfio_gb202_plan.py:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275), [vfio_gb202_plan.py:279](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:279) | Require exactly one config block ordered `OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS`. |
  4418	| Verified | All 21 existing fixtures returned their expected verdicts in memory. | [test_vfio_score.py:107](/mnt/6tb/nvdriver/tools/blackwell/test_vfio_score.py:107) | Add the counterexamples above. |
  4419	
  4420	OPEN
  4421	
  4422	exec
  4423	/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh | tail -170' in /mnt/6tb/nvdriver
  4424	exec
  4425	/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | tail -110' in /mnt/6tb/nvdriver
  4426	 succeeded in 0ms:
  4427	   386	[    0.349189] input: AT Translated Set 2 keyboard as /devices/platform/i8042/serio0/input/input1
  4428	   387	[    0.349230] IPI shorthand broadcast: enabled
  4429	   388	[    0.350054] sched_clock: Marking stable (289001210, 60943709)->(354319988, -4375069)
  4430	   389	[    0.352703] registered taskstats version 1
  4431	   390	[    0.355075] Loading compiled-in X.509 certificates
  4432	   391	[    0.355342] Loaded X.509 cert 'Build time autogenerated kernel key: bc1de7c2f3460e237ee5eab5e5f0f3a3509765a0'
  4433	   392	[    0.355543] Loaded X.509 cert 'Canonical Ltd. Live Patch Signing 2025 Kmod: d541cef61dc7e793b7eb7e899970a2eef0b5dc8c'
  4434	   393	[    0.355746] Loaded X.509 cert 'Canonical Ltd. Live Patch Signing: 14df34d1a87cf37625abec039ef2bf521249b969'
  4435	   394	[    0.355956] Loaded X.509 cert 'Canonical Ltd. Kernel Module Signing 2025 Kmod: 4627603d2357a2a3f81006370894c221175893e9'
  4436	   395	[    0.356170] Loaded X.509 cert 'Canonical Ltd. Kernel Module Signing: 88f752e560a1e0737e31163a466ad7b70a850c19'
  4437	   396	[    0.356171] blacklist: Loading compiled-in revocation X.509 certificates
  4438	   397	[    0.356190] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing: 61482aa2830d0ab2ad5af10b7250da9033ddcef0'
  4439	   398	[    0.356208] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2017): 242ade75ac4a15e50d50c84b0d45ff3eae707a03'
  4440	   399	[    0.356223] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (ESM 2018): 365188c1d374d6b07c3c8f240f8ef722433d6a8b'
  4441	   400	[    0.356228] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2019): c0746fd6c5da3ae827864651ad66ae47fe24b3e8'
  4442	   401	[    0.356234] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v1): a8d54bbb3825cfb94fa13c9f8a594a195c107b8d'
  4443	   402	[    0.356238] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v2): 4cf046892d6fd3c9a5b03f98d845f90851dc6a8c'
  4444	   403	[    0.356245] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v3): 100437bb6de6e469b581e61cd66bce3ef4ed53af'
  4445	   404	[    0.356249] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (Ubuntu Core 2019): c1d57b8f6b743f23ee41f4f7ee292f06eecadfb9'
  4446	   405	[    0.358184] Demotion targets for Node 0: null
  4447	   406	[    0.358246] Key type .fscrypt registered
  4448	   407	[    0.358247] Key type fscrypt-provisioning registered
  4449	   408	[    0.358278] Key type big_key registered
  4450	   409	[    0.426714] Freeing initrd memory: 65080K
  4451	   410	[    0.427302] Key type encrypted registered
  4452	   411	[    0.427304] AppArmor: AppArmor sha256 policy hashing enabled
  4453	   412	[    0.427306] ima: No TPM chip found, activating TPM-bypass!
  4454	   413	[    0.427309] Loading compiled-in module X.509 certificates
  4455	   414	[    0.427539] Loaded X.509 cert 'Build time autogenerated kernel key: bc1de7c2f3460e237ee5eab5e5f0f3a3509765a0'
  4456	   415	[    0.427540] ima: Allocated hash algorithm: sha256
  4457	   416	[    0.427550] ima: No architecture policies found
  4458	   417	[    0.427560] evm: Initialising EVM extended attributes:
  4459	   418	[    0.427560] evm: security.selinux
  4460	   419	[    0.427561] evm: security.SMACK64
  4461	   420	[    0.427561] evm: security.SMACK64EXEC
  4462	   421	[    0.427561] evm: security.SMACK64TRANSMUTE
  4463	   422	[    0.427561] evm: security.SMACK64MMAP
  4464	   423	[    0.427561] evm: security.apparmor
  4465	   424	[    0.427562] evm: security.ima
  4466	   425	[    0.427562] evm: security.capability
  4467	   426	[    0.427562] evm: HMAC attrs: 0x1
  4468	   427	[    0.427722] PM:   Magic number: 6:825:10
  4469	   428	[    0.427750] memory memory54: hash matches
  4470	   429	[    0.427858] RAS: Correctable Errors collector initialized.
  4471	   430	[    0.427954] clk: Disabling unused clocks
  4472	   431	[    0.427955] PM: genpd: Disabling unused power domains
  4473	   432	[    0.434892] Freeing unused decrypted memory: 2028K
  4474	   433	[    0.435403] Freeing unused kernel image (initmem) memory: 5316K
  4475	   434	[    0.435421] Write protecting the kernel read-only data: 43008k
  4476	   435	[    0.435609] Freeing unused kernel image (text/rodata gap) memory: 648K
  4477	   436	[    0.435860] Freeing unused kernel image (rodata/data gap) memory: 1712K
  4478	   437	[    0.441195] x86/mm: Checked W+X mappings: passed, no W+X pages found.
  4479	   438	[    0.441200] Run /init as init process
  4480	   439	GB202_R595_ATTEMPT_START level=1
  4481	   440	[    0.446800] nvidia_rs: loading out-of-tree module taints kernel.
  4482	   441	[    0.446807] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
  4483	   442	[    0.449488] ACPI: \_SB_.GSIH: Enabled at IRQ 23
  4484	   443	[    0.449570] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
  4485	   444	[    0.449594] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
  4486	   445	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  4487	   446	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  4488	   447	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  4489	   448	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  4490	   449	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  4491	   450	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  4492	   451	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  4493	   452	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  4494	   453	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  4495	   454	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  4496	   455	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  4497	   456	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  4498	   457	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  4499	   458	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  4500	   459	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  4501	   460	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  4502	   461	RC=0
  4503	   462	GB202_R595_CONFIG_BEGIN
  4504	   463	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
  4505	   464	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
  4506	   465	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
  4507	   466	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
  4508	   467	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
  4509	   468	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  4510	   469	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
  4511	   470	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
  4512	   471	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
  4513	   472	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
  4514	   473	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  4515	   474	*
  4516	   475	00000100
  4517	   476	GB202_R595_CONFIG_END
  4518	   477	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  4519	   478	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  4520	   479	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  4521	   480	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  4522	   481	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  4523	   482	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  4524	   483	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  4525	   484	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  4526	   485	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  4527	   486	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  4528	   487	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  4529	   488	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  4530	   489	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  4531	   490	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  4532	   491	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  4533	   492	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  4534	   493	GB202_R595_ATTEMPT_PASS
  4535	   494	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
  4536	   495	[    4.950887] reboot: Power down
  4537	
  4538	 succeeded in 0ms:
  4539	     1	#!/bin/sh
  4540	     2	# Builds the disposable-guest initramfs for ONE R595 GSP boot attempt on GB202
  4541	     3	# (tools/blackwell/vfio_gb202_plan.py). Offline: touches no GPU, binds nothing.
  4542	     4	#
  4543	     5	#   build_gb202_initramfs.sh <gate-enabled nvidia_rs.ko> [bringup level 1..8]
  4544	     6	#
  4545	     7	# The guest loads the module for the single 10de:2bb1 function it sees, opens its node
  4546	     8	# exactly once, prints every 4753xxxx bring-up note and one verdict line, and powers off:
  4547	     9	#   GB202_R595_ATTEMPT_PASS   only for note 47530001 00000003 (INIT_DONE, unload, HALTED)
  4548	    10	#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
  4549	    11	set -eu
  4550	    12	ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
  4551	    13	KO=${1:?usage: $0 <gate-enabled nvidia_rs.ko> [level]}
  4552	    14	LEVEL=${2:-1}
  4553	    15	case "$LEVEL" in [1-8]) ;; *) echo "ERROR: level must be 1..8" >&2; exit 1 ;; esac
  4554	    16	OUT="$ROOT/target/vm-gb202"
  4555	    17	FS="$OUT/root"
  4556	    18	FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
  4557	    19	KREL=$(uname -r)
  4558	    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
  4559	    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
  4560	    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
  4561	    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
  4562	    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
  4563	    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
  4564	    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
  4565	    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
  4566	    28	    exit 1
  4567	    29	fi
  4568	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
  4569	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
  4570	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  4571	    33	cp "$KO" "$FS/nvidia_rs.ko"
  4572	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  4573	    35	cat > "$FS/init" <<INIT
  4574	    36	#!/bin/busybox sh
  4575	    37	/bin/busybox --install -s /bin
  4576	    38	mount -t proc proc /proc
  4577	    39	mount -t sysfs sysfs /sys
  4578	    40	mount -t devtmpfs devtmpfs /dev
  4579	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  4580	    42	# The bring-up notes still reach the log through the dmesg replay below.
  4581	    43	dmesg -n 1
  4582	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  4583	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  4584	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  4585	    47	# Freshness boundary for the scorer, written into the kernel log itself so it is ordered
  4586	    48	# with the bring-up notes: only records after it belong to this attempt.
  4587	    49	echo nvrs-attempt-boundary > /dev/kmsg
  4588	    50	verdict=FAIL
  4589	    51	bdf=""
  4590	    52	for d in /sys/bus/pci/devices/*; do
  4591	    53	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  4592	    54	done
  4593	    55	if [ -z "\$bdf" ]; then
  4594	    56	    echo GB202_R595_NO_GPU
  4595	    57	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  4596	    58	    node=/dev/nvidia-rs-\$bdf
  4597	    59	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  4598	    60	    if [ -c \$node ]; then
  4599	    61	        # The single first-open; its result is reported, never retried.
  4600	    62	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  4601	    63	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  4602	    64	        echo GB202_R595_CONFIG_BEGIN
  4603	    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  4604	    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  4605	    67	        echo GB202_R595_CONFIG_END
  4606	    68	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  4607	    69	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  4608	    70	        # Literal match (-F): the BDF's dots are not wildcards.
  4609	    71	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  4610	    72	            verdict=PASS
  4611	    73	        fi
  4612	    74	    else
  4613	    75	        echo GB202_R595_NO_NODE
  4614	    76	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  4615	    77	    fi
  4616	    78	else
  4617	    79	    echo GB202_R595_INSMOD_FAIL
  4618	    80	fi
  4619	    81	echo GB202_R595_ATTEMPT_\$verdict
  4620	    82	sync
  4621	    83	poweroff -f
  4622	    84	INIT
  4623	    85	chmod +x "$FS/init"
  4624	    86	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  4625	    87	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  4626	    88	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  4627	    89	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  4628	    90	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  4629	    91	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  4630	    92	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  4631	    93	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  4632	    94	echo "${GATE:-0}" > "$OUT/gate"
  4633	    95	echo "$LEVEL" > "$OUT/level"
  4634	    96	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
  4635	    97	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
  4636	    98	# tracked copy in reports/ is restored afterwards (the gate owns that file).
  4637	    99	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
  4638	   100	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
  4639	   101	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
  4640	   102	    # there (committed or locally edited) and put it back afterwards.
  4641	   103	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
  4642	   104	    SAVED="$OUT/report.saved"
  4643	   105	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
  4644	   106	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
  4645	   107	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
  4646	   108	        cp "$REPORT" "$OUT/audit-report.json"
  4647	   109	    fi
  4648	   110	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
  4649	   111	fi
  4650	   112	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
  4651	   113	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"
  4652	
  4653	exec
  4654	/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '200,450p'" in /mnt/6tb/nvdriver
  4655	 succeeded in 0ms:
  4656	   200	    ]
  4657	   201	
  4658	   202	
  4659	   203	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
  4660	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
  4661	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
  4662	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
  4663	   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
  4664	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
  4665	   209	
  4666	   210	
  4667	   211	def score(log: Path, rc_file: Path) -> int:
  4668	   212	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
  4669	   213	
  4670	   214	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
  4671	   215	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
  4672	   216	    record on the shared console; START, open result and PASS appear once each, in that
  4673	   217	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
  4674	   218	    records on one BDF between START and PASS."""
  4675	   219	    raw = log.read_text(errors="replace") if log.is_file() else ""
  4676	   220	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
  4677	   221	    problems = []
  4678	   222	    out: list[str] = []
  4679	   223	    i = 0
  4680	   224	    while i < len(lines):
  4681	   225	        l = lines[i]
  4682	   226	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
  4683	   227	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
  4684	   228	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
  4685	   229	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
  4686	   230	            out.append(m.group(2))
  4687	   231	            out.append(m.group(1) + lines[i + 1])
  4688	   232	            i += 2
  4689	   233	            continue
  4690	   234	        out.append(l)
  4691	   235	        i += 1
  4692	   236	    for n, l in enumerate(out):
  4693	   237	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
  4694	   238	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
  4695	   239	                and not MARKER_RE.fullmatch(l):
  4696	   240	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
  4697	   241	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
  4698	   242	
  4699	   243	    def where(prefix: str) -> list[int]:
  4700	   244	        return [n for n, l in marks if l.startswith(prefix)]
  4701	   245	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
  4702	   246	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
  4703	   247	    # Branches of /init that end the attempt without a pass.
  4704	   248	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
  4705	   249	        if where(term):
  4706	   250	            problems.append(f"guest reported {term}")
  4707	   251	    digests = where("GB202_R595_MODULE_SHA256=")
  4708	   252	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
  4709	   253	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
  4710	   254	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
  4711	   255	    elif not starts[0] < opens[0] < passes[0]:
  4712	   256	        problems.append("START, open result and PASS are not in that order")
  4713	   257	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
  4714	   258	        problems.append(f"open result {out[opens[0]]!r}")
  4715	   259	    digest_checked = False
  4716	   260	    if digests:
  4717	   261	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
  4718	   262	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
  4719	   263	            problems.append("module digest marker missing order or repeated")
  4720	   264	        elif out[digests[0]].split("=", 1)[1] != want_ko:
  4721	   265	            problems.append("guest loaded a module other than the archived one")
  4722	   266	        else:
  4723	   267	            digest_checked = True
  4724	   268	    # Stage evidence, by log position (Codex rounds 33-36). Windows: live = (START, OPEN_RC),
  4725	   269	    # replay = (last CONFIG_END, PASS); OPEN_RC < last CONFIG_END < PASS keeps them disjoint.
  4726	   270	    BND = re.compile(r"\[\s*([0-9]+\.[0-9]+)\] nvrs-attempt-boundary", re.ASCII)
  4727	   271	    bnds = [n for n, l in enumerate(out) if BND.fullmatch(l)]
  4728	   272	    if any("nvrs-attempt-boundary" in l and not BND.fullmatch(l) for l in out):
  4729	   273	        problems.append("malformed attempt boundary record")
  4730	   274	    # Archives that print the module digest also write the boundary: it must be there.
  4731	   275	    if digests and not bnds:
  4732	   276	        problems.append("newer archive (module digest present) without an attempt boundary")
  4733	   277	    ces, cbs = where("GB202_R595_CONFIG_END"), where("GB202_R595_CONFIG_BEGIN")
  4734	   278	    # The GPU this guest enumerated as 10de:2bb1: stage evidence must name it.
  4735	   279	    gpus = set(re.findall(r"^\[\s*[0-9.]+\] pci ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
  4736	   280	                          r"\[10de:2bb1\] ", "\n".join(out), re.M | re.ASCII))
  4737	   281	    if len(gpus) != 1:
  4738	   282	        problems.append(f"guest enumerated {len(gpus)} 10de:2bb1 functions (expected 1)")
  4739	   283	    gpu = next(iter(gpus)) if len(gpus) == 1 else None
  4740	   284	    # The driver's own verdict: a teardown failure or a non-zero exit fails the attempt.
  4741	   285	    for m in map(NOTE_RE.fullmatch, out):
  4742	   286	        if m and m.group(2) == "47530005" and m.group(3).startswith("dead"):
  4743	   287	            problems.append(f"teardown verdict {m.group(3)}")
  4744	   288	        if m and m.group(2) == "47530007" and m.group(3) != "00000000":
  4745	   289	            problems.append(f"boot exit {m.group(3)}")
  4746	   290	    exits_ok = [m for m in map(NOTE_RE.fullmatch, out)
  4747	   291	                if m and m.group(2) == "47530007" and m.group(3) == "00000000"
  4748	   292	                and m.group(1) == gpu]
  4749	   293	    if not exits_ok:
  4750	   294	        problems.append("no successful boot-exit note for the GPU")
  4751	   295	    if len(starts) == 1 and len(opens) == 1 and len(passes) == 1:
  4752	   296	        S0, O0, P0 = starts[0], opens[0], passes[0]
  4753	   297	        if not (S0 < O0 < P0) or len(ces) != 1 or len(cbs) != 1 or \
  4754	   298	                not O0 < cbs[0] < ces[0] < P0:
  4755	   299	            problems.append("no single START < OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS order")
  4756	   300	        else:
  4757	   301	            C0 = ces[0]
  4758	   302	
  4759	   303	            def ts(m):
  4760	   304	                return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
  4761	   305	
  4762	   306	            def bdf_ok(b):
  4763	   307	                dev, fn = b.split(":")[2].split(".")
  4764	   308	                return int(dev, 16) < 32
  4765	   309	
  4766	   310	            def stages(lo, hi):
  4767	   311	                """(position, match) of the stage-2/3 nvidia_rs records strictly inside."""
  4768	   312	                got = {}
  4769	   313	                for n in range(lo + 1, hi):
  4770	   314	                    m = NOTE_RE.fullmatch(out[n])
  4771	   315	                    if m and m.group(2) == "47530001" and m.group(3) in ("00000002", "00000003"):
  4772	   316	                        got.setdefault(m.group(3), []).append((n, m))
  4773	   317	                return got
  4774	   318	
  4775	   319	            def ordered(got, after_ts=None):
  4776	   320	                """Exactly one stage 2 and one stage 3, same valid BDF, 2 before 3 by position
  4777	   321	                and by timestamp (and after `after_ts`)."""
  4778	   322	                s2, s3 = got.get("00000002", []), got.get("00000003", [])
  4779	   323	                if len(s2) != 1 or len(s3) != 1:
  4780	   324	                    return None
  4781	   325	                (n2, m2), (n3, m3) = s2[0], s3[0]
  4782	   326	                if not (n2 < n3 and ts(m2) < ts(m3) and m2.group(1) == m3.group(1)
  4783	   327	                        and bdf_ok(m2.group(1)) and m2.group(1) == gpu):
  4784	   328	                    return None
  4785	   329	                if after_ts is not None and not ts(m2) > after_ts:
  4786	   330	                    return None
  4787	   331	                return (m2.group(0), m3.group(0))
  4788	   332	            replay = stages(C0, P0)
  4789	   333	            if bnds:
  4790	   334	                # Newer archives: exactly one boundary in the whole log, in the replay window,
  4791	   335	                # and both stage records after it there.
  4792	   336	                if len(bnds) != 1 or not C0 < bnds[0] < P0:
  4793	   337	                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
  4794	   338	                else:
  4795	   339	                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
  4796	   340	                    if ordered(stages(bnds[0], P0), t0) is None:
  4797	   341	                        problems.append("no stage 2 then stage 3 after the attempt boundary")
  4798	   342	            else:
  4799	   343	                # Legacy (attempt 4): the identical ordered pair live and in the replay.
  4800	   344	                live = ordered(stages(S0, O0))
  4801	   345	                before = set(out[:S0])
  4802	   346	                if live is None or ordered(replay) != live or any(r in before for r in live):
  4803	   347	                    problems.append("legacy log: stage 2/3 not both live and replayed identically "
  4804	   348	                                    "(and new to this attempt)")
  4805	   349	    rc = rd(rc_file)
  4806	   350	    if rc != "0":
  4807	   351	        problems.append(f"QEMU rc {rc}")
  4808	   352	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
  4809	   353	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
  4810	   354	                      "module_digest_checked": digest_checked, "problems": problems,
  4811	   355	                      "notes": notes_all}, indent=2))
  4812	   356	    return 1 if problems else 0
  4813	   357	
  4814	   358	
  4815	   359	def main() -> int:
  4816	   360	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
  4817	   361	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
  4818	   362	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
  4819	   363	    ap.add_argument("--gpu", default=GPU)
  4820	   364	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
  4821	   365	    ap.add_argument("--json", action="store_true")
  4822	   366	    a = ap.parse_args()
  4823	   367	    if not 1 <= a.level <= 8:
  4824	   368	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
  4825	   369	    pf = preflight(a.gpu)
  4826	   370	    # The archived /init decides the level the guest will use.
  4827	   371	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
  4828	   372	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
  4829	   373	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
  4830	   374	    if a.json:
  4831	   375	        print(json.dumps(out, indent=2))
  4832	   376	    else:
  4833	   377	        print(json.dumps(pf, indent=2))
  4834	   378	        print("\n".join(out["plan"]))
  4835	   379	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
  4836	   380	    return 0 if out["ready"] else 1
  4837	   381	
  4838	   382	
  4839	   383	if __name__ == "__main__":
  4840	   384	    raise SystemExit(main())
  4841	
  4842	exec
  4843	/bin/bash -lc 'ls reports/blackwell-gb202*r595*' in /mnt/6tb/nvdriver
  4844	 succeeded in 0ms:
  4845	reports/blackwell-gb202-r595-attempt-1-analysis.md
  4846	reports/blackwell-gb202-r595-attempt-1-serial.log
  4847	reports/blackwell-gb202-r595-attempt-2-analysis.md
  4848	reports/blackwell-gb202-r595-attempt-2-serial.log
  4849	reports/blackwell-gb202-r595-attempt-3-analysis.md
  4850	reports/blackwell-gb202-r595-attempt-3-serial.log
  4851	reports/blackwell-gb202-r595-attempt-4-analysis.md
  4852	reports/blackwell-gb202-r595-attempt-4-serial.log
  4853	reports/blackwell-gb202-r595-attempt-serial.log
  4854	reports/blackwell-gb202-r595-attempt1-serial.log
  4855	
  4856	exec
  4857	/bin/bash -lc 'ls -l target/vm-gb202/module.sha256' in /mnt/6tb/nvdriver
  4858	 succeeded in 0ms:
  4859	-rw-rw-r-- 1 darask darask 65 Dec  4 13:49 target/vm-gb202/module.sha256
  4860	
  4861	exec
  4862	/bin/bash -lc "git grep -n -Ei 'CONFIG_READ_FAIL|config read fail|config.*diagnostic|module_digest_checked' -- 'reports/blackwell*md' 'tools/blackwell/*' 'docs/*' | head -70" in /mnt/6tb/nvdriver
  4863	 succeeded in 0ms:
  4864	exec
  4865	/bin/bash -lc "git grep -n -Ei 'NOTE_R595_(TEARDOWN|EXIT|UNLOAD|HALT)|4753_000[456]|dead_00' -- src/nvidia | head -180" in /mnt/6tb/nvdriver
  4866	 succeeded in 0ms:
  4867	src/nvidia/kernel/acr_bringup.rs:170:const REGIONS_STILL_SET: u32 = 0xdead_0007;
  4868	src/nvidia/kernel/gsp_bringup.rs:80:const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
  4869	src/nvidia/kernel/gsp_bringup.rs:81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
  4870	src/nvidia/kernel/gsp_bringup.rs:83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
  4871	src/nvidia/kernel/gsp_bringup.rs:1461:                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4872	src/nvidia/kernel/gsp_bringup.rs:1463:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  4873	src/nvidia/kernel/gsp_bringup.rs:2217:    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
  4874	src/nvidia/kernel/gsp_bringup.rs:2652:    note_r595_exit(lease.pci_token(), phase as u32, r);
  4875	src/nvidia/kernel/gsp_bringup.rs:2656:/// `NOTE_R595_EXIT`: 0 on success, else `phase << 16 | -errno`. Phase 0 is the R595 entry
  4876	src/nvidia/kernel/gsp_bringup.rs:2659:fn note_r595_exit(pci: *mut c_void, phase: u32, r: Result<(), i32>) {
  4877	src/nvidia/kernel/gsp_bringup.rs:2664:    unsafe { nv_rs_bringup_note(pci, NOTE_R595_EXIT, v) };
  4878	src/nvidia/kernel/gsp_bringup.rs:2667:/// Where a `gsp_abi=595` boot was when it returned (`NOTE_R595_EXIT` bits 16..).
  4879	src/nvidia/kernel/gsp_bringup.rs:2685:const NOTE_R595_EXIT: u32 = 0x4753_0007;
  4880	src/nvidia/kernel/gsp_bringup.rs:3101:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  4881	src/nvidia/kernel/gsp_bringup.rs:3105:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  4882	src/nvidia/kernel/gsp_bringup.rs:3125:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4883	src/nvidia/kernel/gsp_bringup.rs:3133:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0007) };
  4884	src/nvidia/kernel/gsp_bringup.rs:3152:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  4885	src/nvidia/kernel/gsp_bringup.rs:3154:                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4886	src/nvidia/kernel/gsp_bringup.rs:3170:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4887	src/nvidia/kernel/gsp_bringup.rs:3172:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  4888	src/nvidia/kernel/gsp_bringup.rs:3266:        note_r595_exit(pci, 0, Err(-95));
  4889	src/nvidia/kernel/gsp_bringup.rs:3273:            note_r595_exit(pci, 0, Err(-16));
  4890	src/nvidia/kernel/gsp_bringup.rs:3277:            note_r595_exit(pci, 0, Err(-16));
  4891	src/nvidia/kernel/gsp_bringup.rs:3294:                note_r595_exit(pci, 0, Err(err));
  4892	src/nvidia/kernel/rmapi_engine.rs:1994:                unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0002) };
  4893	src/nvidia/kernel/rmapi_engine.rs:2001:                unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0002) };
  4894	src/nvidia/kernel/rmapi_engine.rs:2017:                unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0003) };
  4895	src/nvidia/kernel/rmapi_engine.rs:2025:            unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0003) };
  4896	src/nvidia/kernel/rmapi_engine.rs:2035:            unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0004) };
  4897	src/nvidia/kernel/rmapi_engine.rs:2109:            unsafe { nv_rs_bringup_note(self.pci, NOTE_SCRUB_CE, 0xdead_0001) };
  4898	src/nvidia/src/gpu/ctxsw_dump.rs:68:                NV_PGRAPH_PRI_FECS_CTXSW_MAILBOX_0 => Ok(0xdead_0001),
  4899	src/nvidia/src/gpu/ctxsw_dump.rs:83:        assert_eq!(snap.fecs_mailbox[0], 0xdead_0001);
  4900	src/nvidia/src/gpu/display_channels.rs:2634:            .register(DispIrqEventKind::Vblank, 0xb300, 0, 0, 0xdead_0001, 0x11)
  4901	src/nvidia/src/gpu/display_channels.rs:2637:            .register(DispIrqEventKind::RgLine, 0xb300, 0, 1080, 0xdead_0002, 0x22)
  4902	
  4903	exec
  4904	/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3065,3183p'" in /mnt/6tb/nvdriver
  4905	exec
  4906	/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | head -100' in /mnt/6tb/nvdriver
  4907	 succeeded in 0ms:
  4908	  3065	        post_init.map_err(status_errno)?;
  4909	  3066	        unloaded.status.map_err(status_errno)?;
  4910	  3067	        unsafe {
  4911	  3068	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  4912	  3069	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  4913	  3070	        }
  4914	  3071	        Ok(())
  4915	  3072	    })();
  4916	  3073	
  4917	  3074	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  4918	  3075	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  4919	  3076	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  4920	  3077	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  4921	  3078	    if let (Some(rpc), Ok(())) = (keep, &res) {
  4922	  3079	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  4923	  3080	        return Ok(());
  4924	  3081	    }
  4925	  3082	    if res.is_ok() {
  4926	  3083	        *phase = R595Phase::Teardown;
  4927	  3084	    }
  4928	  3085	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  4929	  3086	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  4930	  3087	    // stock attempts it and only logs a failure.
  4931	  3088	    if clock_boost {
  4932	  3089	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  4933	  3090	            let mut host = R595Host {
  4934	  3091	                regs: &mut guard,
  4935	  3092	                reg_save_area: [0; 8],
  4936	  3093	            };
  4937	  3094	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  4938	  3095	                &mut host,
  4939	  3096	                &mut ws.as_mut().r595_fsp_pkt,
  4940	  3097	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  4941	  3098	            )
  4942	  3099	            .is_err()
  4943	  3100	            {
  4944	  3101	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  4945	  3102	            }
  4946	  3103	        } else {
  4947	  3104	            // The register lock was not available: clock boost was left enabled.
  4948	  3105	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  4949	  3106	        }
  4950	  3107	    }
  4951	  3108	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  4952	  3109	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  4953	  3110	    let _ = touched;
  4954	  3111	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  4955	  3112	        cot_sent,
  4956	  3113	        halted,
  4957	  3114	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  4958	  3115	        cot_sent && !halted && stop_gsp_engine(lease, family),
  4959	  3116	    );
  4960	  3117	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  4961	  3118	        // Before anything the device might address is freed or retargeted, the function
  4962	  3119	        // stops mastering, verified by config readback (Codex rounds 17 and 31). A boot
  4963	  3120	        // that is torn down here (levels 1..8 keep no session) needs no mastering after,
  4964	  3121	        // and the next boot re-enables it. A failed clear parks everything.
  4965	  3122	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  4966	  3123	            // Mastering could not be confirmed off: never free what the device might still
  4967	  3124	            // address. Keep everything owned and require a reset (Codex round 18).
  4968	  3125	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4969	  3126	            park_r595(gpu_id, ws, dma, true);
  4970	  3127	            return Err(res.err().unwrap_or(-5));
  4971	  3128	        }
  4972	  3129	        // Drain evidence (Codex round 32): the BME readback's completion already pushed every
  4973	  3130	        // earlier posted write ahead of it; non-posted requests still in flight show as
  4974	  3131	        // Transactions Pending. Not idle within 100 ms: keep everything owned.
  4975	  3132	        if unsafe { nv_rs_pci_wait_no_pending(pci, 100_000) } != 0 {
  4976	  3133	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0007) };
  4977	  3134	            park_r595(gpu_id, ws, dma, true);
  4978	  3135	            return Err(res.err().unwrap_or(-5));
  4979	  3136	        }
  4980	  3137	        // The flush page is about to be freed: the FB hub must verifiably name nothing again
  4981	  3138	        // (the reset pair this boot was admitted with). Mastering is off and drained (above);
  4982	  3139	        // 1 ms more margin before the target changes.
  4983	  3140	        if flush_touched {
  4984	  3141	            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
  4985	  3142	                let mut host = R595Host {
  4986	  3143	                    regs: &mut guard,
  4987	  3144	                    reg_save_area: [0; 8],
  4988	  3145	                };
  4989	  3146	                nv_rs_core::gpu::gsp_sequencer::SequencerHost::delay_us(&mut host, 1000);
  4990	  3147	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
  4991	  3148	            });
  4992	  3149	            if restored != Some((0, 0)) {
  4993	  3150	                // The register may still name the page: keep it (and everything) owned, and
  4994	  3151	                // stop the function from mastering whatever an unload left running.
  4995	  3152	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  4996	  3153	                if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  4997	  3154	                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  4998	  3155	                }
  4999	  3156	                park_r595(gpu_id, ws, dma, true);
  5000	  3157	                return Err(res.err().unwrap_or(-5));
  5001	  3158	            }
  5002	  3159	        }
  5003	  3160	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  5004	  3161	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  5005	  3162	        if !retire_r595(gpu_id, pci, ws, dma) {
  5006	  3163	            return Err(res.err().unwrap_or(-5));
  5007	  3164	        }
  5008	  3165	    } else {
  5009	  3166	        // The COT may have been published and the halt is unconfirmed: contain (no new
  5010	  3167	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  5011	  3168	        // BME clear is noted; the memory stays owned either way.
  5012	  3169	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  5013	  3170	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  5014	  3171	        }
  5015	  3172	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  5016	  3173	        park_r595(gpu_id, ws, dma, true);
  5017	  3174	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  5018	  3175	        return Err(res.err().unwrap_or(-5));
  5019	  3176	    }
  5020	  3177	    match res {
  5021	  3178	        // Without a live R595 session the boot was torn down again.
  5022	  3179	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  5023	  3180	        other => other,
  5024	  3181	    }
  5025	  3182	}
  5026	  3183	
  5027	
  5028	 succeeded in 0ms:
  5029	     1	# GB202 R595 attempt 4: analysis (2026-12-04) — PASS
  5030	     2	
  5031	     3	This is the first time **our Rust driver brought GSP-RM 595.99.02 up on a real GB202** (RTX PRO 6000
  5032	     4	Blackwell, 10de:2bb1) and unloaded it cleanly.
  5033	     5	
  5034	     6	**Run:**
  5035	     7	- Approved at 13:59 JST. The operator ran `run-attempt.sh`.
  5036	     8	- Module `f06c3e79…`, gate 1, `bringup=1`: the attempt-3 build plus the FB hub sysmem-flush fix.
  5037	     9	- Same VFIO q35 guest as before.
  5038	    10	
  5039	    11	**Logs:**
  5040	    12	- This run: `reports/blackwell-gb202-r595-attempt-4-serial.log`
  5041	    13	- Attempts 1–3: `reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log`
  5042	    14	
  5043	    15	**Verdict:** `vfio_gb202_plan.py --score` reports **PASS**: QEMU rc 0, `GB202_R595_OPEN_RC=0`, the
  5044	    16	stage-3 note, and `GB202_R595_ATTEMPT_PASS`.
  5045	    17	
  5046	    18	## Timeline (guest clock, decoded with `tools/blackwell/decode_r595_notes.py`)
  5047	    19	
  5048	    20	| t (s) | Note | Meaning |
  5049	    21	|---|---|---|
  5050	    22	| 0.450 | `47530002 9`, `47530001 1` | GB20x family; R595 boot entered |
  5051	    23	| 0.492 | `47530003 0457f7f0` | Firmware image byte count (72,875,504). It matches the archived 595.99.02 `gsp_ga10x.bin`, whose digest preflight checked |
  5052	    24	| 3.657 | `47530008/09 0/0` | FB hub sysmem-flush pair at admission is the reset value, as required |
  5053	    25	| 3.657 | `4753000a/0b 01148000/0` | Flush pair programmed. The single readback matches the flush page bus address `0x01148000` |
  5054	    26	| 3.660 | `47530001 2` | Staging done, WPR meta written; FSP COT, GSP-FMC and GSP-RM start follow |
  5055	    27	| 4.760 | `47530023 00002d03` | **INIT_DONE accepted** (result 0). `SET_GUEST_SYSTEM_INFO` answered, version 0x2d.03 |
  5056	    28	| 4.763 | `47530020 00017e5f` | `GET_GSP_STATIC_INFO`: FB = 0x17e5f MiB = **97,887 MiB (96 GB)** |
  5057	    29	| 4.763 | `47530021 c2000006` | GSP-RM internal client handle `0xc2000006` |
  5058	    30	| 4.936 | `47530005 0` | Combined unload status: the `UNLOADING_GUEST_DRIVER` RPC succeeded **and** HALTED was observed |
  5059	    31	| 4.936 | `47530006 3` | GSP suspended (bit 1) and **RISC-V halted (bit 0)** |
  5060	    32	| 4.936 | `47530004 3` | Three other GSP events during the INIT_DONE wait (counted, not errors) |
  5061	    33	| 4.936 | `47530001 3` | Stage 3: INIT_DONE, unload and HALTED |
  5062	    34	| 4.936 | `47530007 0` | Boot exit: success, after retirement |
  5063	    35	
  5064	    36	Other evidence:
  5065	    37	- No `NVDUMP` failure dump was printed, which is correct for a pass.
  5066	    38	- There was no park (`dead000x`).
  5067	    39	- The buffers were released, after the flush pair was verifiably restored to 0/0.
  5068	    40	
  5069	    41	## Root cause of attempts 2–3: the leading explanation, strongly supported
  5070	    42	
  5071	    43	Attempts 2 and 3 reached GSP-RM, which answered INIT_DONE with `0x40` (`NV_ERR_INVALID_STATE`).
  5072	    44	Attempt 1 most likely failed the same way: the strict header check it still had threw the reply
  5073	    45	away.
  5074	    46	
  5075	    47	- **Stock.** Kernel RM, as a GSP client, programs `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`
  5076	    48	  (0x8a1d58/5c) in `kmemsysConstructEngine`, before GSP boots
  5077	    49	  (`kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`).
  5078	    50	- **GSP-RM.** It only asserts the pair, in `kmemsysStatePreLoad` →
  5079	    51	  `kmemsysAssertSysmemFlushBufferValid_GB10B`. A zero/zero pair returns `NV_ERR_INVALID_STATE`.
  5080	    52	- **Ours.** We never programmed it. Attempt 4 adds this, plus one extra page allocation that
  5081	    53	  slightly changes the DMA layout, and the failure disappeared.
  5082	    54	
  5083	    55	Codex round 31 confirmed the PASS but qualified the attribution. Attempts 2 and 3 never recorded
  5084	    56	the flush pair or the failing firmware call site, so this is correlation backed by stock source,
  5085	    57	not a firmware-side trace. A controlled run would prove causation: the same build with only the
  5086	    58	flush programming disabled, with allocation and layout held fixed. Nothing else changed between
  5087	    59	the failing and passing builds.
  5088	    60	
  5089	    61	The earlier `GspSystemInfo` fixes from the oracle run were real divergences from stock and stay
  5090	    62	in. They were not this failure.
  5091	    63	
  5092	    64	## Scorer fix
  5093	    65	
  5094	    66	The serial console is shared, so a kernel message landed in the middle of the guest's open-result
  5095	    67	line:
  5096	    68	
  5097	    69	    GB202_R595_OPEN_[    4.936387] nvidia_rs ...: bringup note 47530007 00000000
  5098	    70	    RC=0
  5099	    71	
  5100	    72	The first `--score` therefore said FAIL. `vfio_gb202_plan.py --score` now:
  5101	    73	- normalises CR/LF;
  5102	    74	- removes a kernel message that starts mid-line, which rejoins the guest line.
  5103	    75	
  5104	    76	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
  5105	    77	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
  5106	    78	
  5107	    79	## Teardown hardening after the PASS (Codex round 31)
  5108	    80	
  5109	    81	- **Scorer.** The rejoin is now limited to a line that starts with a guest marker fragment. Every
  5110	    82	  marker is counted wherever it appears: exactly one START, open result, PASS, and no FAIL. The
  5111	    83	  stage-3 note must come from `nvidia_rs` on the same BDF as the stage-2 note before it. Newer
  5112	    84	  archives print the loaded module's digest, which is checked against the archived one.
  5113	    85	  Adversarial fixtures (a FAIL behind a stray prefix, a second open result) now score FAIL.
  5114	    86	- **DMA.** On every Release, the teardown now runs in this order:
  5115	    87	  1. Clear bus mastering, verified by config readback. A failure parks (`dead0004`).
  5116	    88	  2. Wait, against a monotonic 100 ms deadline, until Device Status Transactions Pending
  5117	    89	     (GB20x config 0x68 bit 21) is clear. Otherwise park (`dead0007`).
  5118	    90	  3. Restore the flush pair to 0/0, verified (`dead0006` on failure).
  5119	    91	  4. Free the pages.
  5120	    92	
  5121	    93	  What this establishes, and what it assumes (Codex rounds 33–34):
  5122	    94	  - **Established.** The BME clear is confirmed by readback. Transactions Pending is observed
  5123	    95	    clear before a monotonic deadline; non-posted requests are what it covers.
  5124	    96	  - **Assumed, not yet evidenced on this setup.**
  5125	    97	    - The GPU's posted writes use TC0, so the BME readback completion orders them.
  5126	    98	    - The HDA function 01:00.1, which shares the VFIO group, issues no DMA to these buffers. It
  5127	    99	      has no guest driver, but that alone is not isolation.
  5128	   100	    - Physical ATS/PRI is disabled. The guest sees only 256 bytes of config space, which says
  5129	
  5130	exec
  5131	/bin/bash -lc 'git status --short -- tools/blackwell reports/blackwell-gb202-r595-attempt-4-analysis.md' in /mnt/6tb/nvdriver
  5132	exec
  5133	/bin/bash -lc 'for f in reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log; do tail -27 "$f"; done' in /mnt/6tb/nvdriver
  5134	 succeeded in 0ms:
  5135	?? reports/blackwell-gb202-r595-attempt-4-analysis.md
  5136	?? tools/blackwell/
  5137	
  5138	 succeeded in 0ms:
  5139	[    0.401393] Freeing unused kernel image (initmem) memory: 5316K
  5140	[    0.401435] Write protecting the kernel read-only data: 43008k
  5141	[    0.402161] Freeing unused kernel image (text/rodata gap) memory: 648K
  5142	[    0.402452] Freeing unused kernel image (rodata/data gap) memory: 1712K
  5143	[    0.407943] x86/mm: Checked W+X mappings: passed, no W+X pages found.
  5144	[    0.407955] Run /init as init process
  5145	GB202_R595_ATTEMPT_START level=1
  5146	[    0.415322] nvidia_rs: loading out-of-tree module taints kernel.
  5147	[    0.415331] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
  5148	[    0.417854] ACPI: \_SB_.GSIH: Enabled at IRQ 23
  5149	[    0.417942] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
  5150	[    0.417967] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
  5151	[    0.418785] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  5152	[    0.418788] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  5153	[    0.463207] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  5154	[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  5155	sh: can't open /[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5156	dev/nvidia-rs-0000:00:03.0: Input/output error
  5157	GB202_R595_OPEN_RC=1
  5158	[    0.418785] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  5159	[    0.418788] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  5160	[    0.463207] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  5161	[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  5162	[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5163	GB202_R595_ATTEMPT_FAIL
  5164	[    4.451633] ACPI: PM: Preparing to enter system sleep state S5
  5165	[    4.451961] reboot: Power down
  5166	[    4.402667] nvidia_rs 0000:00:03.0: bringup note 4753003a 03000000
  5167	[    4.402669] nvidia_rs 0000:00:03.0: bringup note 4753003b 00000021
  5168	[    4.402669] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
  5169	[    4.402670] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
  5170	[    4.402670] nvidia_rs 0000:00:03.0: bringup note 4753003e 00000000
  5171	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
  5172	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 47530040 00000006
  5173	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 47530041 00000002
  5174	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530042 00000000
  5175	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530043 00000006
  5176	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530044 0000100c
  5177	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530045 0000100c
  5178	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530046 0000100c
  5179	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530047 00001001
  5180	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530048 00000000
  5181	[    4.403149] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5182	[    4.403151] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
  5183	[    4.429306] ACPI: PM: Preparing to enter system sleep state S5
  5184	c
  5185	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530045 0000100c
  5186	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530046 0000100c
  5187	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530047 00001001
  5188	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530048 00000000
  5189	[    4.403149] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5190	[    4.403151] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
  5191	GB202_R595_ATTEMPT_FAIL
  5192	[    4.448453] reboot: Power down
  5193	[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
  5194	[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
  5195	[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003e 00000000
  5196	[    4.474721] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
  5197	[    4.474721] nvidia_rs 0000:00:03.0: bringup note 47530040 00000006
  5198	[    4.474722] nvidia_rs 0000:00:03.0: bringup note 47530041 00000002
  5199	[    4.474722] nvidia_rs 0000:00:03.0: bringup note 47530042 00000000
  5200	[    4.474722] nvidia_rs 0000:00:03.0: bringup note 47530043 00000006
  5201	[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530044 0000100c
  5202	[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530045 0000100c
  5203	[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530046 0000100c
  5204	[    4.474724] nvidia_rs 0000:00:03.0: bringup note 47530047 00001001
  5205	[    4.474724] nvidia_rs 0000:00:03.0: bringup note 47530048 00000000
  5206	[    4.475128] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5207	[    4.475129] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
  5208	[    4.498434] ACPI: PM: Preparing to enter system sleep state S5
  5209	e 47530042 00000000
  5210	[    4.474722] nvidia_rs 0000:00:03.0: bringup note 47530043 00000006
  5211	[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530044 0000100c
  5212	[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530045 0000100c
  5213	[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530046 0000100c
  5214	[    4.474724] nvidia_rs 0000:00:03.0: bringup note 47530047 00001001
  5215	[    4.474724] nvidia_rs 0000:00:03.0: bringup note 47530048 00000000
  5216	[    4.475128] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5217	[    4.475129] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
  5218	GB202_R595_ATTEMPT_FAIL
  5219	[    4.519532] reboot: Power down
  5220	
  5221	exec
  5222	/bin/bash -lc "grep -nE 'pci 0000:00:0[34].0: \\[' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
  5223	 succeeded in 0ms:
  5224	253:[    0.180161] pci 0000:00:03.0: [10de:2bb1] type 00 class 0x030000 conventional PCI endpoint
  5225	261:[    0.182170] pci 0000:00:04.0: [10de:22e8] type 00 class 0x040300 PCIe Root Complex Integrated Endpoint
  5226	
  5227	exec
  5228	/bin/bash -lc "grep -n -E 'config|teardown|digest' reports/codex-review-r595-round37.md | tail -15" in /mnt/6tb/nvdriver
  5229	exec
  5230	/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2980,3069p'" in /mnt/6tb/nvdriver
  5231	exec
  5232	/bin/bash -lc 'nl -ba tools/blackwell/decode_r595_notes.py | head -155' in /mnt/6tb/nvdriver
  5233	 succeeded in 0ms:
  5234	3841:/bin/bash -lc "git grep -inE 'config_read_fail|diagnostic.only|optional config' -- 'reports/*analysis.md' 'tools/blackwell/*' | head -35; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2652,2688p'" in /mnt/6tb/nvdriver
  5235	3906:digest = Path('target/vm-gb202/module.sha256').read_text().strip()
  5236	3907:modern = modern.replace(start, start+'\\nGB202_R595_MODULE_SHA256='+digest)
  5237	3910:    variants['nonzero teardown exit'] = s.replace('47530007 00000000','47530007 00060005')
  5238	3912:    variants['crossed config delimiters'] = s.replace('GB202_R595_CONFIG_END\\n','').replace('GB202_R595_CONFIG_BEGIN','GB202_R595_CONFIG_END\\nGB202_R595_CONFIG_BEGIN').replace('GB202_R595_ATTEMPT_PASS','GB202_R595_ATTEMPT_PASS\\nGB202_R595_CONFIG_END')
  5239	3926:legacy nonzero teardown exit PASS
  5240	3928:legacy crossed config delimiters PASS
  5241	3930:boundary nonzero teardown exit PASS
  5242	3932:boundary crossed config delimiters PASS
  5243	3939:| High | **Both modes passed an explicit teardown failure.** Changing both copies of the driver’s exit note from `47530007 00000000` to `47530007 00060005` (teardown `-EIO`) still scored PASS. | [vfio_gb202_plan.py:293](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:293), [gsp_bringup.rs:2662](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2662), [gsp_bringup.rs:2682](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2682) | Reject a nonzero exit note for the attempted GPU even when stages 2 and 3 succeeded. |
  5244	3941:| High | **A damaged boundary silently selected legacy mode.** A boundary timestamped `4.940000`, later than both stages, correctly scored FAIL. Appending ` [truncated]` to that line changed the verdict to PASS with the same stages and module digest. | [vfio_gb202_plan.py:271](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:271), [vfio_gb202_plan.py:320](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:320) | Reject malformed boundary records. Require a valid boundary for archives known to emit one. |
  5245	3943:| Medium | **Both modes passed with the last `CONFIG_END` after PASS.** A stray `CONFIG_END` before `CONFIG_BEGIN` supplied the replay boundary while the actual config block was still open. | [vfio_gb202_plan.py:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275), [vfio_gb202_plan.py:279](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:279) | Require exactly one config block ordered `OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS`. |
  5246	3951:| High | **Both modes passed an explicit teardown failure.** Changing both copies of the driver’s exit note from `47530007 00000000` to `47530007 00060005` (teardown `-EIO`) still scored PASS. | [vfio_gb202_plan.py:293](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:293), [gsp_bringup.rs:2662](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2662), [gsp_bringup.rs:2682](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2682) | Reject a nonzero exit note for the attempted GPU even when stages 2 and 3 succeeded. |
  5247	3953:| High | **A damaged boundary silently selected legacy mode.** A boundary timestamped `4.940000`, later than both stages, correctly scored FAIL. Appending ` [truncated]` to that line changed the verdict to PASS with the same stages and module digest. | [vfio_gb202_plan.py:271](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:271), [vfio_gb202_plan.py:320](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:320) | Reject malformed boundary records. Require a valid boundary for archives known to emit one. |
  5248	3955:| Medium | **Both modes passed with the last `CONFIG_END` after PASS.** A stray `CONFIG_END` before `CONFIG_BEGIN` supplied the replay boundary while the actual config block was still open. | [vfio_gb202_plan.py:275](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:275), [vfio_gb202_plan.py:279](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:279) | Require exactly one config block ordered `OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS`. |
  5249	
  5250	 succeeded in 0ms:
  5251	     1	#!/usr/bin/env python3
  5252	     2	"""Decode the R595 bring-up notes (`bringup note 4753xxxx vvvvvvvv`) of a GB202 attempt log.
  5253	     3	
  5254	     4	    decode_r595_notes.py reports/blackwell-gb202-r595-attempt-serial.log
  5255	     5	
  5256	     6	Read-only. Each note appears twice in an attempt log (console + the guest's dmesg grep);
  5257	     7	the first occurrence of each id is used. Layout: src/nvidia/kernel/gsp_bringup.rs
  5258	     8	(NOTE_*), `gsp_boot_r595::r595_failure_snapshot`, `gsp_fsp::last_response_fields`,
  5259	     9	`gsp_boot_r595::diag`.
  5260	    10	"""
  5261	    11	from __future__ import annotations
  5262	    12	
  5263	    13	import re
  5264	    14	import sys
  5265	    15	
  5266	    16	STEPS = {1: "start (FSP/COT)", 2: "send GSP_SET_SYSTEM_INFO", 3: "send SET_REGISTRY",
  5267	    17	         4: "confirm running (lockdown/FMC/mailbox/CPUCTL)", 5: "link status queue",
  5268	    18	         6: "wait INIT_DONE", 7: "done"}
  5269	    19	SNAPSHOT = ["step", "status", "MAILBOX0", "MAILBOX1", "RISCV_CPUCTL", "HWCFG2",
  5270	    20	            "GSP_FMC_ERROR", "FSP_BOOT_SCRATCH", "elem.seqNum", "elem.elemCount",
  5271	    21	            "rpc.header_version", "rpc.length", "rpc.function", "rpc.rpc_result",
  5272	    22	            "last_rx_reject", "statq.read_ptr", "statq.write_ptr", "cmdq.write_ptr",
  5273	    23	            "cmdq.read_ptr(GSP)", "rx_records", "rx_hist[-4]", "rx_hist[-3]", "rx_hist[-2]",
  5274	    24	            "rx_hist[-1]", "load_exec", "fsp.nvdm_type", "fsp.taskId", "fsp.commandNvdmType",
  5275	    25	            "fsp.errorCode"]
  5276	    26	REJECT = {1: "element count", 2: "incomplete record", 3: "checksum", 4: "sequence",
  5277	    27	          5: "RPC length", 6: "consume"}
  5278	    28	FUNCS = {0x1001: "GSP_INIT_DONE", 0x1002: "GSP_RUN_CPU_SEQUENCER", 0x1006: "OS_ERROR_LOG",
  5279	    29	         0x100c: "UCODE_LIBOS_PRINT", 0x101c: "GSP_LOCKDOWN_NOTICE",
  5280	    30	         0x1020: "GSP_POST_NOCAT_RECORD", 0x1025: "FORCED_DRIVER_SHUTDOWN",
  5281	    31	         0x1026: "GSP_LOAD_EXEC_GENERIC_BOOTLOADER", 0x1027: "GSP_LOAD_EXEC_HS_BINARY",
  5282	    32	         0x1029: "PMU_HALTED", 0x101a: "PFM_REQ_HNDLR_STATE_SYNC_CALLBACK", 0x41: "GET_GSP_STATIC_INFO", 0x48: "GSP_SET_SYSTEM_INFO",
  5283	    33	         0x49: "SET_REGISTRY", 0x47: "CONTINUATION_RECORD"}
  5284	    34	
  5285	    35	
  5286	    36	def main(path: str) -> int:
  5287	    37	    notes: dict[int, int] = {}
  5288	    38	    order: list[int] = []
  5289	    39	    unload: list[int] = []
  5290	    40	    seen: set[tuple[str, str, int, int]] = set()
  5291	    41	    pat = r"\[\s*([0-9.]+)\] \S+ (\S+): bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})"
  5292	    42	    for m in re.finditer(pat, open(path, errors="replace").read()):
  5293	    43	        k, v = int(m.group(3), 16), int(m.group(4), 16)
  5294	    44	        # The guest replays dmesg after the open: same timestamp, BDF, id and value.
  5295	    45	        rec = (m.group(1), m.group(2), k, v)
  5296	    46	        if rec in seen:
  5297	    47	            continue
  5298	    48	        seen.add(rec)
  5299	    49	        if k == 0x47530001:  # stages repeat legitimately; keep them in order
  5300	    50	            order.append(v)
  5301	    51	        if k == 0x47530005:  # unload status, then teardown verdict (dead000x)
  5302	    52	            unload.append(v)
  5303	    53	        notes.setdefault(k, v)
  5304	    54	    print("stages:", order)
  5305	    55	    print("unload+halt status / teardown verdict notes (0x47530005, 0 = unload RPC ok AND halted):",
  5306	    56	          " ".join(f"0x{v:08x}" for v in unload))
  5307	    57	    for k, label in [(0x47530002, "fw family"), (0x47530003, "fw image byte count (or -errno)"),
  5308	    58	                     (0x47530023, "guest-info version (major<<8|minor)"),
  5309	    59	                     (0x47530020, "static info: FB MiB"),
  5310	    60	                     (0x47530021, "static info: hInternalClient"),
  5311	    61	                     (0x47530022, "POST-INIT FAILURE status (primary boot error)"),
  5312	    62	                     (0x47530006, "unload state (b0 halted, b1 suspended)"),
  5313	    63	                     (0x47530004, "other GSP events seen during the INIT_DONE wait (count)")]:
  5314	    64	        if k in notes:
  5315	    65	            print(f"{label}: 0x{notes[k]:08x}")
  5316	    66	    if 0x47530007 in notes:
  5317	    67	        v = notes[0x47530007]
  5318	    68	        phases = {0: "entry (bootstrap/claim/recovery latch/firmware)", 1: "admission", 2: "prepare (alloc/staging)", 3: "pre-boot checks",
  5319	    69	                  4: "bus master", 5: "boot (FSP/COT .. unload)", 6: "teardown"}
  5320	    70	        print("boot exit (0x47530007):", "success" if v == 0 else
  5321	    71	              f"phase {v >> 16} {phases.get(v >> 16, '?')}, errno -{v & 0xffff}")
  5322	    72	    else:
  5323	    73	        print("boot exit (0x47530007): missing (the boot never returned, or an older module)")
  5324	    74	    fl = [notes.get(0x47530008 + i) for i in range(4)]
  5325	    75	    if any(v is not None for v in fl):
  5326	    76	        f = lambda v: "missing" if v is None else f"0x{v:08x}"
  5327	    77	        print(f"FB hub sysmem flush: at admission LO {f(fl[0])} HI {f(fl[1])} (must be 0/0); "
  5328	    78	              f"programmed readback LO {f(fl[2])} HI {f(fl[3])}")
  5329	    79	    verdicts = {0xdead0001: "parked: COT sent, HALTED not seen", 0xdead0002: "clock-boost disable failed",
  5330	    80	                0xdead0003: "buffer release failed (parked)", 0xdead0004: "bus-master clear failed",
  5331	    81	                0xdead0005: "clock-boost disable skipped: register lock unavailable",
  5332	    82	                0xdead0006: "sysmem-flush registers not restored (parked)",
  5333	    83	                0xdead0007: "transactions still pending after bus-master clear (parked)"}
  5334	    84	    for v in unload:
  5335	    85	        if v in verdicts:
  5336	    86	            print(f"  0x{v:08x}: {verdicts[v]}")
  5337	    87	    snap = [notes.get(0x47530030 + i) for i in range(len(SNAPSHOT))]
  5338	    88	    if snap[0] is not None:
  5339	    89	        print("-- R595 failure snapshot --")
  5340	    90	        for name, v in zip(SNAPSHOT, snap):
  5341	    91	            if v is None:
  5342	    92	                continue
  5343	    93	            extra = ""
  5344	    94	            if v == 0xfffffffe and name in ("MAILBOX0", "MAILBOX1", "RISCV_CPUCTL"):
  5345	    95	                extra = "not read (GSP target mask still held by FSP)"
  5346	    96	            elif name == "step":
  5347	    97	                extra = STEPS.get(v, "?")
  5348	    98	            elif name in ("rpc.function",) or name.startswith("rx_hist"):
  5349	    99	                extra = FUNCS.get(v, "")
  5350	   100	            elif name == "last_rx_reject" and v:
  5351	   101	                extra = f"{REJECT.get(v >> 24, '?')}, elemCount {(v >> 16) & 0xff}, seq {v & 0xffff}"
  5352	   102	            elif name == "fsp.nvdm_type" and v == 0xff:
  5353	   103	                extra = "response unavailable (none received, or unparsable)"
  5354	   104	            elif name == "load_exec" and v:
  5355	   105	                extra = f"{v >> 16} request(s), last {FUNCS.get(v & 0xffff, hex(v & 0xffff))}"
  5356	   106	            print(f"  {name:22} 0x{v:08x} {extra}")
  5357	   107	    ev = [notes.get(0x47530050 + i) for i in range(40)]
  5358	   108	    if any(w is not None for w in ev):
  5359	   109	        print("-- boot events --")
  5360	   110	        fmt = lambda w: "missing" if w is None else str(w)
  5361	   111	        print(f"  load_exec 0x{ev[0] or 0:08x}, OS_ERROR_LOG count {fmt(ev[1])}, "
  5362	   112	              f"exceptType/Xid {fmt(ev[2])}, prev Xid {fmt(ev[3])}")
  5363	   113	        text = b""
  5364	   114	        complete = True
  5365	   115	        for w in ev[4:20]:
  5366	   116	            if w is None:
  5367	   117	                complete = False
  5368	   118	                break
  5369	   119	            text += w.to_bytes(4, "little")
  5370	   120	        text = text.split(b"\0")[0]
  5371	   121	        tail = "" if complete else " [incomplete: words missing]"
  5372	   122	        print(f"  first error text: {text.decode(errors='replace')!r}{tail}")
  5373	   123	        hs = ev[20:40]
  5374	   124	        if any(hs):
  5375	   125	            names = ["imemPhysAddr.lo", "imemPhysAddr.hi", "dmemPhysAddr.lo", "dmemPhysAddr.hi",
  5376	   126	                     "reserved64", "reserved64", "reserved64", "reserved64", "ucodeImemVA",
  5377	   127	                     "ucodeImemPA", "ucodeImemSize", "ucodeDmemVA", "ucodeDmemPA",
  5378	   128	                     "ucodeDmemSize", "hsSigDmemAddr", "engineIdMask", "ucodeId",
  5379	   129	                     "reserved32", "reserved32", "reserved32"]
  5380	   130	            print("  first GSP_LOAD_EXEC_HS_BINARY params:")
  5381	   131	            for n, w in zip(names, hs):
  5382	   132	                print(f"    {n:16} {'missing' if w is None else f'0x{w:08x}'}")
  5383	   133	    diag = [notes.get(0x47530010 + i) for i in range(8)]
  5384	   134	    if diag[0] is not None:
  5385	   135	        names = ["stage", "status", "FSP_BOOT_SCRATCH", "GSP_FMC_ERROR", "MAILBOX0", "MAILBOX1",
  5386	   136	                 "HWCFG2", "RISCV_CPUCTL"]
  5387	   137	        print("-- GB20x FSP diag --")
  5388	   138	        for n, d in zip(names, diag):
  5389	   139	            if d is None:
  5390	   140	                print(f"  {n:16} missing")
  5391	   141	            elif d == 0xfffffffe and (n in ("MAILBOX0", "MAILBOX1", "RISCV_CPUCTL")
  5392	   142	                                      or diag[0] == 1):  # SigningMaterial: nothing captured
  5393	   143	                print(f"  {n:16} not read" + (" (GSP target mask still held by FSP)"
  5394	   144	                                               if diag[0] != 1 else " (refused before GPU access)"))
  5395	   145	            else:
  5396	   146	                print(f"  {n:16} 0x{d:08x}")
  5397	   147	    return 0
  5398	   148	
  5399	   149	
  5400	   150	if __name__ == "__main__":
  5401	   151	    sys.exit(main(sys.argv[1]))
  5402	
  5403	 succeeded in 0ms:
  5404	  2980	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  5405	  2981	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  5406	  2982	        // rest, as stock does; the unload below runs either way.
  5407	  2983	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  5408	  2984	            sequence: done.next_rpc_sequence,
  5409	  2985	            // `pRpc->bFatalError` is not cleared by INIT_DONE: a fatal event during the wait
  5410	  2986	            // refuses further RPCs (`_kgspRpcSanityCheck`); the unload still awaits HALTED.
  5411	  2987	            fatal: done.reset_required_events != 0,
  5412	  2988	        };
  5413	  2989	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  5414	  2990	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  5415	  2991	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  5416	  2992	            &mut host,
  5417	  2993	            &mut state.r595_q,
  5418	  2994	            &mut mem,
  5419	  2995	            &mut state.r595_elem,
  5420	  2996	            &mut rpc,
  5421	  2997	            &mut state.r595_guest_info,
  5422	  2998	            send,
  5423	  2999	            reply,
  5424	  3000	        )
  5425	  3001	        .and_then(|(major, minor)| {
  5426	  3002	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  5427	  3003	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  5428	  3004	                &mut host,
  5429	  3005	                &mut state.r595_q,
  5430	  3006	                &mut mem,
  5431	  3007	                &mut state.r595_elem,
  5432	  3008	                &mut rpc,
  5433	  3009	                send,
  5434	  3010	                reply,
  5435	  3011	                &mut state.r595_static_info,
  5436	  3012	            )
  5437	  3013	        });
  5438	  3014	        let info = &state.r595_static_info;
  5439	  3015	        match &post_init {
  5440	  3016	            Ok(()) => unsafe {
  5441	  3017	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  5442	  3018	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  5443	  3019	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  5444	  3020	            },
  5445	  3021	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  5446	  3022	        }
  5447	  3023	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  5448	  3024	            keep = Some(rpc);
  5449	  3025	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  5450	  3026	            return Ok(());
  5451	  3027	        }
  5452	  3028	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  5453	  3029	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  5454	  3030	        // awaited. A clean halt lets the buffers go back.
  5455	  3031	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  5456	  3032	            &mut host,
  5457	  3033	            &mut state.r595_q,
  5458	  3034	            &mut mem,
  5459	  3035	            &mut state.r595_elem,
  5460	  3036	            &mut rpc,
  5461	  3037	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  5462	  3038	        );
  5463	  3039	        halted = unloaded.halted;
  5464	  3040	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  5465	  3041	        // halt still lets the buffers go, but the reset requirement must outlive them.
  5466	  3042	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  5467	  3043	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  5468	  3044	            r595_latch_recovery(gpu_id);
  5469	  3045	        }
  5470	  3046	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  5471	  3047	        // the suspend / HALTED observations (bit 1 / bit 0).
  5472	  3048	        unsafe {
  5473	  3049	            nv_rs_bringup_note(
  5474	  3050	                pci,
  5475	  3051	                NOTE_GSP_UNLOAD,
  5476	  3052	                match unloaded.status {
  5477	  3053	                    Ok(()) => 0,
  5478	  3054	                    Err(s) => 0x8000_0000 | s.0,
  5479	  3055	                },
  5480	  3056	            );
  5481	  3057	            nv_rs_bringup_note(
  5482	  3058	                pci,
  5483	  3059	                NOTE_GSP_UNLOAD_STATE,
  5484	  3060	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  5485	  3061	            );
  5486	  3062	        }
  5487	  3063	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  5488	  3064	        // follows does not replace it.
  5489	  3065	        post_init.map_err(status_errno)?;
  5490	  3066	        unloaded.status.map_err(status_errno)?;
  5491	  3067	        unsafe {
  5492	  3068	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  5493	  3069	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  5494	
  5495	exec
  5496	/bin/bash -lc "nl -ba tools/blackwell/test_vfio_score.py | sed -n '52,66p'" in /mnt/6tb/nvdriver
  5497	exec
  5498	/bin/bash -lc "grep -nE 'sh: can.t open|47530005 dead0001' reports/blackwell-gb202-r595-attempt-1-serial.log | head" in /mnt/6tb/nvdriver
  5499	 succeeded in 0ms:
  5500	448:sh: can't open /[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5501	455:[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  5502	
  5503	 succeeded in 0ms:
  5504	    52	
  5505	    53	
  5506	    54	def boundary_case(base: str, stage2_before: bool) -> str:
  5507	    55	    """A newer-archive log: the boundary record in the replay, stages around it."""
  5508	    56	    lines = base.split("\n")
  5509	    57	    ce = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
  5510	    58	    bnd = "[    0.440000] nvrs-attempt-boundary"
  5511	    59	    if stage2_before:
  5512	    60	        # Stage 2 replayed before the boundary (and with an older timestamp).
  5513	    61	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
  5514	    62	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
  5515	    63	        lines.insert(ce + 2, bnd)
  5516	    64	    else:
  5517	    65	        lines.insert(ce + 1, bnd)
  5518	    66	    return "\n".join(lines)
  5519	
  5520	exec
  5521	/bin/bash -lc "grep -inE 'config_read_fail|diagnostic.only|optional config' reports/codex-review-r595-round37.md | cut -c1-250 | tail -18" in /mnt/6tb/nvdriver
  5522	 succeeded in 0ms:
  5523	278:   230	   209	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
  5524	577:   529	    65	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  5525	778:   730	   152	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)")
  5526	1126:  1078	   500	    63	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  5527	1634:  1586	    65	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  5528	2319:    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  5529	2375:   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
  5530	2988:   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
  5531	3219:    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  5532	3420:/bin/bash -lc "rg -n 'CONFIG_READ_FAIL|BDF|panic|error note' reports/codex-review-r595-round36.md | cut -c1-300 | tail -24" in /mnt/6tb/nvdriver
  5533	3841:/bin/bash -lc "git grep -inE 'config_read_fail|diagnostic.only|optional config' -- 'reports/*analysis.md' 'tools/blackwell/*' | head -35; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2652,2688p'" in /mnt/6tb/nvdriver
  5534	
  5535	exec
  5536	/bin/bash -lc "python3 -B - <<'PY'
  5537	import contextlib, io, json, re, runpy
  5538	from pathlib import Path
  5539	from unittest.mock import Mock
  5540	t = runpy.run_path('tools/blackwell/test_vfio_score.py')
  5541	score = runpy.run_path(str(t['PLAN']))['score']
  5542	def verdict(text, rc=\"0\", details=False):
  5543	    def file(body):
  5544	        p = Mock(spec=Path)
  5545	        p.is_file.return_value = True
  5546	        p.read_text.return_value = body
  5547	        return p
  5548	    with contextlib.redirect_stdout(io.StringIO()) as out:
  5549	        code = score(file(text),file(rc))
  5550	    j = json.loads(out.getvalue())
  5551	    assert (j['verdict']==\"PASS\") == (code==0)
  5552	    return j if details else j['verdict']
  5553	t['main'].__globals__['verdict'] = verdict
  5554	with contextlib.redirect_stdout(io.StringIO()) as results:
  5555	    assert t['main']()==0
  5556	print('fixtures',len(results.getvalue().splitlines()))
  5557	base = t['PASS_LOG'].read_text()
  5558	start = 'GB202_R595_ATTEMPT_START level=1'
  5559	digest = 'GB202_R595_MODULE_SHA256='+Path('target/vm-gb202/module.sha256').read_text().strip()
  5560	modern=t['boundary_case'](base,False).replace('0.440000] nvrs','0.443000] nvrs').replace(start,start+'\\n'+digest)
  5561	oldexit='[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000'
  5562	enum=next(l for l in base.splitlines() if '[10de:2bb1]' in l)
  5563	fail_note=next(l for l in Path('reports/blackwell-gb202-r595-attempt-1-serial.log').read_text().splitlines() if l.startswith(\"sh: can't open /[\"))
  5564	stage2line=next(l for l in base.splitlines() if l.endswith('47530001 00000002'))
  5565	for mode,s in [('legacy',base),('boundary',modern)]:
  5566	    cand = {
  5567	     'control':s,
  5568	     'exit before START only':s.replace('GB202_R595_OPEN_'+oldexit+'\\nRC=0','GB202_R595_OPEN_RC=0').replace(oldexit+'\\n','').replace(start,oldexit.replace('4.936387','0.440000')+'\\n'+start),
  5569	     'unload RPC error':s.replace('47530005 00000000','47530005 80000040'),
  5570	     'HALTED clear':s.replace('47530006 00000003','47530006 00000002'),
  5571	     'post-init err':s.replace('47530020 00017e5f','47530022 00000040'),
  5572	     'interleaved park note':s.replace('GB202_R595_CONFIG_END\\n','GB202_R595_CONFIG_END\\n'+fail_note+'\\n'),
  5573	     'wrong PCI identity before START':s.replace(enum,enum.replace('10de:2bb1','10de:22e8'))+'\\n'+enum+'\\n',
  5574	     'config read fail':re.sub('(?<=GB202_R595_CONFIG_BEGIN\\n).*?(?=GB202_R595_CONFIG_END)','GB202_R595_CONFIG_READ_FAIL\\n',s,flags=re.S),
  5575	     'panic at shutdown':s[:s.index('[    4.950571]')]+'[    4.950571] Kernel panic - not syncing: Fatal exception\\n',
  5576	     'stages predating init':s.replace('3.660162]','0.420001]').replace('4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001','0.420002] nvidia_rs 0000:00:03.0: bringup note 47530001').replace('0.443000] nvrs','0.420000] nvrs'),
  5577	    }
  5578	    if mode=='legacy':
  5579	        cand['same pre-START note with timestamp padding changed']=s.replace(start,stage2line.replace('[    3.','[ 3.')+'\\n'+start)
  5580	    if mode=='boundary':
  5581	        cand['wrong module digest']=s.replace(digest,'GB202_R595_MODULE_SHA256='+'0'*64)
  5582	        cand['missing module digest']=s.replace(digest+'\\n','')
  5583	    for name,c in cand.items():
  5584	        assert name=='control' or c"'!=s
  5585	        print(mode,name,verdict(c))
  5586	PY' in /mnt/6tb/nvdriver
  5587	 succeeded in 0ms:
  5588	fixtures 26
  5589	legacy control PASS
  5590	legacy exit before START only PASS
  5591	legacy unload RPC error PASS
  5592	legacy HALTED clear PASS
  5593	legacy post-init err PASS
  5594	legacy interleaved park note PASS
  5595	legacy wrong PCI identity before START PASS
  5596	legacy config read fail PASS
  5597	legacy panic at shutdown PASS
  5598	legacy stages predating init PASS
  5599	legacy same pre-START note with timestamp padding changed PASS
  5600	boundary control PASS
  5601	boundary exit before START only PASS
  5602	boundary unload RPC error PASS
  5603	boundary HALTED clear PASS
  5604	boundary post-init err PASS
  5605	boundary interleaved park note PASS
  5606	boundary wrong PCI identity before START PASS
  5607	boundary config read fail PASS
  5608	boundary panic at shutdown PASS
  5609	boundary stages predating init PASS
  5610	boundary wrong module digest FAIL
  5611	boundary missing module digest PASS
  5612	
  5613	exec
  5614	/bin/bash -lc "python3 -B - <<'PY'
  5615	import contextlib,io,json,runpy
  5616	from pathlib import Path
  5617	from unittest.mock import Mock
  5618	t=runpy.run_path('tools/blackwell/test_vfio_score.py')
  5619	score=runpy.run_path(str(t['PLAN']))['score']
  5620	def f(x):
  5621	    q=Mock(spec=Path)
  5622	    q.is_file.return_value=True
  5623	    q.read_text.return_value=x
  5624	    return q
  5625	base=t['PASS_LOG'].read_text()
  5626	before='GB202_R595_OPEN_'
  5627	live=next(l for l in Path('reports/blackwell-gb202-r595-attempt-1-serial.log').read_text().splitlines() if l.startswith(\"sh: can't open /[\"))
  5628	p=base.index(before)
  5629	a=base[:p]+live+'\\ndev/nvidia-rs-0000:00:03.0: Input/output error\\n'+base[p:]
  5630	b=t['boundary_case'](a,False).replace('0.440000] nvrs','0.443000] nvrs').replace('ATTEMPT_START level=1','ATTEMPT_START level=1\\nGB202_R595_MODULE_SHA256='+Path('target/vm-gb202/module.sha256').read_text().strip())
  5631	for s in [a,b]:
  5632	    with contextlib.redirect_stdout(io.StringIO()) as out:
  5633	        score(f(s),f('0'))
  5634	    print(json.loads(out.getvalue())['verdict'])
  5635	PY" in /mnt/6tb/nvdriver
  5636	 succeeded in 0ms:
  5637	PASS
  5638	PASS
  5639	
  5640	codex
  5641	| Severity | Finding | Evidence (file:line) | Fix |
  5642	|---|---|---|---|
  5643	| High | Both modes returned PASS with the GPU’s only zero `47530007` **before START**. The scored attempt had no successful exit record. | [vfio_gb202_plan.py:290](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:290) | Require the GPU’s zero exit after stage 3 in the same replay, before PASS. |
  5644	| High | Both modes returned PASS for three independent driver failures: unload status `47530005 80000040`, HALTED clear (`47530006 00000002`), and post-init error `47530022 00000040`. | [vfio_gb202_plan.py:285](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:285), [post-init error:3021](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3021), [unload status and HALTED encoding:3052](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3052) | Reject an attempt whose driver records contradict stage 3 on any of these conditions. |
  5645	| High | Both modes returned PASS after inserting attempt 1’s actual interleaved `47530005 dead0001` line and shell open error. The shell prefix hides the park note from `fullmatch`. | [captured failure:448](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-1-serial.log:448), [vfio_gb202_plan.py:285](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:285) | Fail closed on unresolved interleaved failure notes. Keep positive evidence restricted to complete records. |
  5646	| High | Both modes accepted stages timestamped `0.420001` and `0.420002`, before `/init` ran at `0.441200`. Boundary mode accepted a boundary at `0.420000`. Legacy also accepted a pre-START copy when only timestamp padding differed. | [guest init:438](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:438), [boundary check:339](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:339), [legacy comparison:345](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:345) | Use the guest’s `/init` timestamp as a lower bound and compare parsed legacy records independently of padding. |
  5647	| High | Boundary mode rejected a wrong module digest, then returned PASS when just that digest line was deleted. | [vfio_gb202_plan.py:260](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:260), [guest digest emission:46](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:46) | Require exactly one matching digest whenever a boundary selects the newer archive format. |
  5648	| High | Both modes returned PASS when the pre-START enumeration identified the scored BDF as `10de:22e8` and its only `10de:2bb1` enumeration appeared after power-down. | [vfio_gb202_plan.py:279](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:279) | Resolve the GPU from pre-START enumeration and reject conflicting device IDs for that BDF. |
  5649	| High | Both modes returned PASS with QEMU rc `0` when the log ended in `Kernel panic - not syncing` immediately after the guest PASS marker. | [vfio_gb202_plan.py:349](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:349), [captured clean power-down:495](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:495) | Reject explicit guest panics through the end of the log. |
  5650	| Medium | Both modes returned PASS with `GB202_R595_CONFIG_READ_FAIL` as the entire config block. The result omitted the capture failure. | [vfio_gb202_plan.py:248](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:248), [guest read-failure branch:66](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:66) | Surface the config-read failure explicitly and require a successful read for a complete capture. |
  5651	
  5652	OPEN
  5653	tokens used
  5654	56,155
  5655	| Severity | Finding | Evidence (file:line) | Fix |
  5656	|---|---|---|---|
  5657	| High | Both modes returned PASS with the GPU’s only zero `47530007` **before START**. The scored attempt had no successful exit record. | [vfio_gb202_plan.py:290](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:290) | Require the GPU’s zero exit after stage 3 in the same replay, before PASS. |
  5658	| High | Both modes returned PASS for three independent driver failures: unload status `47530005 80000040`, HALTED clear (`47530006 00000002`), and post-init error `47530022 00000040`. | [vfio_gb202_plan.py:285](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:285), [post-init error:3021](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3021), [unload status and HALTED encoding:3052](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3052) | Reject an attempt whose driver records contradict stage 3 on any of these conditions. |
  5659	| High | Both modes returned PASS after inserting attempt 1’s actual interleaved `47530005 dead0001` line and shell open error. The shell prefix hides the park note from `fullmatch`. | [captured failure:448](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-1-serial.log:448), [vfio_gb202_plan.py:285](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:285) | Fail closed on unresolved interleaved failure notes. Keep positive evidence restricted to complete records. |
  5660	| High | Both modes accepted stages timestamped `0.420001` and `0.420002`, before `/init` ran at `0.441200`. Boundary mode accepted a boundary at `0.420000`. Legacy also accepted a pre-START copy when only timestamp padding differed. | [guest init:438](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:438), [boundary check:339](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:339), [legacy comparison:345](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:345) | Use the guest’s `/init` timestamp as a lower bound and compare parsed legacy records independently of padding. |
  5661	| High | Boundary mode rejected a wrong module digest, then returned PASS when just that digest line was deleted. | [vfio_gb202_plan.py:260](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:260), [guest digest emission:46](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:46) | Require exactly one matching digest whenever a boundary selects the newer archive format. |
  5662	| High | Both modes returned PASS when the pre-START enumeration identified the scored BDF as `10de:22e8` and its only `10de:2bb1` enumeration appeared after power-down. | [vfio_gb202_plan.py:279](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:279) | Resolve the GPU from pre-START enumeration and reject conflicting device IDs for that BDF. |
  5663	| High | Both modes returned PASS with QEMU rc `0` when the log ended in `Kernel panic - not syncing` immediately after the guest PASS marker. | [vfio_gb202_plan.py:349](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:349), [captured clean power-down:495](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:495) | Reject explicit guest panics through the end of the log. |
  5664	| Medium | Both modes returned PASS with `GB202_R595_CONFIG_READ_FAIL` as the entire config block. The result omitted the capture failure. | [vfio_gb202_plan.py:248](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:248), [guest read-failure branch:66](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:66) | Surface the config-read failure explicitly and require a successful read for a complete capture. |
  5665	
  5666	OPEN
  5667	
  5668	 succeeded in 0ms:
  5669	/bin/bash: line 1: rg: command not found
  5670	
  5671	exec
  5672	/bin/bash -lc 'ls tools/blackwell' in /mnt/6tb/nvdriver
  5673	exec
  5674	/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh | head -175' in /mnt/6tb/nvdriver
  5675	 succeeded in 0ms:
  5676	__pycache__
  5677	build.sh
  5678	build_gb202_initramfs.sh
  5679	build_gb202_oracle_initramfs.sh
  5680	compare.py
  5681	decode_r595_notes.py
  5682	gpu_busy.c
  5683	h2d_sweep.c
  5684	hymt3_bench.py
  5685	link_watch.sh
  5686	llm_driver_bench.c
  5687	llm_kernels.cu
  5688	oracle_diff.py
  5689	rerun_after_iommu_pt.sh
  5690	test_vfio_score.py
  5691	vfio_gb202_plan.py
  5692	
  5693	 succeeded in 0ms:
  5694	     1	#!/bin/sh
  5695	     2	# Builds the disposable-guest initramfs for ONE R595 GSP boot attempt on GB202
  5696	     3	# (tools/blackwell/vfio_gb202_plan.py). Offline: touches no GPU, binds nothing.
  5697	     4	#
  5698	     5	#   build_gb202_initramfs.sh <gate-enabled nvidia_rs.ko> [bringup level 1..8]
  5699	     6	#
  5700	     7	# The guest loads the module for the single 10de:2bb1 function it sees, opens its node
  5701	     8	# exactly once, prints every 4753xxxx bring-up note and one verdict line, and powers off:
  5702	     9	#   GB202_R595_ATTEMPT_PASS   only for note 47530001 00000003 (INIT_DONE, unload, HALTED)
  5703	    10	#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
  5704	    11	set -eu
  5705	    12	ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
  5706	    13	KO=${1:?usage: $0 <gate-enabled nvidia_rs.ko> [level]}
  5707	    14	LEVEL=${2:-1}
  5708	    15	case "$LEVEL" in [1-8]) ;; *) echo "ERROR: level must be 1..8" >&2; exit 1 ;; esac
  5709	    16	OUT="$ROOT/target/vm-gb202"
  5710	    17	FS="$OUT/root"
  5711	    18	FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
  5712	    19	KREL=$(uname -r)
  5713	    20	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
  5714	    21	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
  5715	    22	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
  5716	    23	# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
  5717	    24	# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
  5718	    25	GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
  5719	    26	if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
  5720	    27	    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
  5721	    28	    exit 1
  5722	    29	fi
  5723	    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
  5724	    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
  5725	    32	cp /usr/bin/busybox "$FS/bin/busybox"
  5726	    33	cp "$KO" "$FS/nvidia_rs.ko"
  5727	    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
  5728	    35	cat > "$FS/init" <<INIT
  5729	    36	#!/bin/busybox sh
  5730	    37	/bin/busybox --install -s /bin
  5731	    38	mount -t proc proc /proc
  5732	    39	mount -t sysfs sysfs /sys
  5733	    40	mount -t devtmpfs devtmpfs /dev
  5734	    41	# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
  5735	    42	# The bring-up notes still reach the log through the dmesg replay below.
  5736	    43	dmesg -n 1
  5737	    44	echo GB202_R595_ATTEMPT_START level=$LEVEL
  5738	    45	# Run binding: the digest of the module this guest loads (checked by --score).
  5739	    46	echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
  5740	    47	# Freshness boundary for the scorer, written into the kernel log itself so it is ordered
  5741	    48	# with the bring-up notes: only records after it belong to this attempt.
  5742	    49	echo nvrs-attempt-boundary > /dev/kmsg
  5743	    50	verdict=FAIL
  5744	    51	bdf=""
  5745	    52	for d in /sys/bus/pci/devices/*; do
  5746	    53	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
  5747	    54	done
  5748	    55	if [ -z "\$bdf" ]; then
  5749	    56	    echo GB202_R595_NO_GPU
  5750	    57	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
  5751	    58	    node=/dev/nvidia-rs-\$bdf
  5752	    59	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
  5753	    60	    if [ -c \$node ]; then
  5754	    61	        # The single first-open; its result is reported, never retried.
  5755	    62	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
  5756	    63	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  5757	    64	        echo GB202_R595_CONFIG_BEGIN
  5758	    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
  5759	    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  5760	    67	        echo GB202_R595_CONFIG_END
  5761	    68	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  5762	    69	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  5763	    70	        # Literal match (-F): the BDF's dots are not wildcards.
  5764	    71	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
  5765	    72	            verdict=PASS
  5766	    73	        fi
  5767	    74	    else
  5768	    75	        echo GB202_R595_NO_NODE
  5769	    76	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753" || true
  5770	    77	    fi
  5771	    78	else
  5772	    79	    echo GB202_R595_INSMOD_FAIL
  5773	    80	fi
  5774	    81	echo GB202_R595_ATTEMPT_\$verdict
  5775	    82	sync
  5776	    83	poweroff -f
  5777	    84	INIT
  5778	    85	chmod +x "$FS/init"
  5779	    86	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
  5780	    87	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
  5781	    88	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
  5782	    89	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
  5783	    90	gzip -t "$OUT/initramfs.cpio.gz.tmp"
  5784	    91	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
  5785	    92	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
  5786	    93	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
  5787	    94	echo "${GATE:-0}" > "$OUT/gate"
  5788	    95	echo "$LEVEL" > "$OUT/level"
  5789	    96	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
  5790	    97	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
  5791	    98	# tracked copy in reports/ is restored afterwards (the gate owns that file).
  5792	    99	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
  5793	   100	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
  5794	   101	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
  5795	   102	    # there (committed or locally edited) and put it back afterwards.
  5796	   103	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
  5797	   104	    SAVED="$OUT/report.saved"
  5798	   105	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
  5799	   106	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
  5800	   107	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
  5801	   108	        cp "$REPORT" "$OUT/audit-report.json"
  5802	   109	    fi
  5803	   110	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
  5804	   111	fi
  5805	   112	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
  5806	   113	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"
  5807	
  5808	exec
  5809	/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | tail -80' in /mnt/6tb/nvdriver
  5810	 succeeded in 0ms:
  5811	   416	[    0.427550] ima: No architecture policies found
  5812	   417	[    0.427560] evm: Initialising EVM extended attributes:
  5813	   418	[    0.427560] evm: security.selinux
  5814	   419	[    0.427561] evm: security.SMACK64
  5815	   420	[    0.427561] evm: security.SMACK64EXEC
  5816	   421	[    0.427561] evm: security.SMACK64TRANSMUTE
  5817	   422	[    0.427561] evm: security.SMACK64MMAP
  5818	   423	[    0.427561] evm: security.apparmor
  5819	   424	[    0.427562] evm: security.ima
  5820	   425	[    0.427562] evm: security.capability
  5821	   426	[    0.427562] evm: HMAC attrs: 0x1
  5822	   427	[    0.427722] PM:   Magic number: 6:825:10
  5823	   428	[    0.427750] memory memory54: hash matches
  5824	   429	[    0.427858] RAS: Correctable Errors collector initialized.
  5825	   430	[    0.427954] clk: Disabling unused clocks
  5826	   431	[    0.427955] PM: genpd: Disabling unused power domains
  5827	   432	[    0.434892] Freeing unused decrypted memory: 2028K
  5828	   433	[    0.435403] Freeing unused kernel image (initmem) memory: 5316K
  5829	   434	[    0.435421] Write protecting the kernel read-only data: 43008k
  5830	   435	[    0.435609] Freeing unused kernel image (text/rodata gap) memory: 648K
  5831	   436	[    0.435860] Freeing unused kernel image (rodata/data gap) memory: 1712K
  5832	   437	[    0.441195] x86/mm: Checked W+X mappings: passed, no W+X pages found.
  5833	   438	[    0.441200] Run /init as init process
  5834	   439	GB202_R595_ATTEMPT_START level=1
  5835	   440	[    0.446800] nvidia_rs: loading out-of-tree module taints kernel.
  5836	   441	[    0.446807] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
  5837	   442	[    0.449488] ACPI: \_SB_.GSIH: Enabled at IRQ 23
  5838	   443	[    0.449570] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
  5839	   444	[    0.449594] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
  5840	   445	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  5841	   446	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  5842	   447	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  5843	   448	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  5844	   449	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  5845	   450	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  5846	   451	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  5847	   452	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  5848	   453	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  5849	   454	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  5850	   455	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  5851	   456	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  5852	   457	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  5853	   458	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  5854	   459	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  5855	   460	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  5856	   461	RC=0
  5857	   462	GB202_R595_CONFIG_BEGIN
  5858	   463	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
  5859	   464	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
  5860	   465	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
  5861	   466	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
  5862	   467	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
  5863	   468	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  5864	   469	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
  5865	   470	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
  5866	   471	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
  5867	   472	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
  5868	   473	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
  5869	   474	*
  5870	   475	00000100
  5871	   476	GB202_R595_CONFIG_END
  5872	   477	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  5873	   478	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  5874	   479	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  5875	   480	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
  5876	   481	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
  5877	   482	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
  5878	   483	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
  5879	   484	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  5880	   485	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
  5881	   486	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
  5882	   487	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
  5883	   488	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
  5884	   489	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
  5885	   490	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
  5886	   491	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
  5887	   492	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
  5888	   493	GB202_R595_ATTEMPT_PASS
  5889	   494	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
  5890	   495	[    4.950887] reboot: Power down
  5891	
  5892	exec
  5893	/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '150,490p'" in /mnt/6tb/nvdriver
  5894	 succeeded in 0ms:
  5895	   150	            problems.append("no passing tools/check_kernel_module.py audit of the archived module")
  5896	   151	        init = member_bytes("init") or b""
  5897	   152	        # The level on the insmod line itself (1..8, not a prefix of a longer number).
  5898	   153	        m = re.search(rb"^elif insmod /nvidia_rs\.ko [^\n]*\bbringup=([1-8])(?![0-9])", init, re.M)
  5899	   154	        checks["archive"]["init_level"] = m.group(1).decode() if m else None
  5900	   155	    # The binary decides, not the source: the module carries NV_RS_R595_GB20X_GATE=<0|1>.
  5901	   156	    marker = subprocess.run(f"strings '{ko}' | grep -ao 'NV_RS_R595_GB20X_GATE=[01]' | head -1",
  5902	   157	                            shell=True, capture_output=True, text=True).stdout.strip()
  5903	   158	    checks["gate_in_module"] = marker or None
  5904	   159	    if marker != "NV_RS_R595_GB20X_GATE=1":
  5905	   160	        problems.append("kernel-open/nvidia_rs.ko is not a gate-enabled build")
  5906	   161	    checks["firmware"] = {"path": str(FW), "sha256": sha256(FW)}
  5907	   162	    if checks["firmware"]["sha256"] is None:
  5908	   163	        problems.append(f"{FW} missing")
  5909	   164	    checks["host_iommu_pt"] = "iommu=pt" in (rd(Path("/proc/cmdline")) or "")
  5910	   165	    return {"checks": checks, "problems": problems}
  5911	   166	
  5912	   167	
  5913	   168	def plan(gpu: str, pf: dict, level: int) -> list[str]:
  5914	   169	    if pf["problems"]:
  5915	   170	        # No executable handoff or launch steps while anything is unresolved.
  5916	   171	        return ["# NOT READY: resolve the problems above, rebuild the archive, rerun."]
  5917	   172	    hole = pf["checks"]["pci_hole64_bytes"] >> 30
  5918	   173	    fns = pf["checks"]["iommu_group"]
  5919	   174	    return [
  5920	   175	        "# Offline, before any handoff (no GPU access):",
  5921	   176	        "#   build with R595_GB20X_FSP_BOOT_ENABLED = true; python3 tools/check_kernel_module.py",
  5922	   177	        f"#   sh tools/blackwell/build_gb202_initramfs.sh kernel-open/nvidia_rs.ko {level}",
  5923	   178	        "#   rerun this preflight: it must print READY.",
  5924	   179	        "# 0. Operator + Muse: stop the desktop session on this GPU and every GPU job;",
  5925	   180	        "#    confirm nothing holds /dev/nvidia*; keep SSH access to the host.",
  5926	   181	        "# 1. Hand the whole IOMMU group to vfio-pci (both functions):",
  5927	   182	        *[f"echo {f} | sudo tee /sys/bus/pci/devices/{f}/driver/unbind; "
  5928	   183	          f"echo vfio-pci | sudo tee /sys/bus/pci/devices/{f}/driver_override; "
  5929	   184	          f"echo {f} | sudo tee /sys/bus/pci/drivers/vfio-pci/bind" for f in fns],
  5930	   185	        "# 2. One disposable guest, bounded from the host; serial and exit status are kept:",
  5931	   186	        f"timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 "
  5932	   187	        f"-global q35-pcihost.pci-hole64-size={hole}G "
  5933	   188	        + " ".join(f"-device vfio-pci,host={f}" for f in fns)
  5934	   189	        + " -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz "
  5935	   190	          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
  5936	   191	          "> reports/blackwell-gb202-r595-attempt-serial.log 2>&1; echo $? > target/vm-gb202/qemu.rc",
  5937	   192	        "#    The guest loads nvidia_rs.ko with pci_target=<its 10de:2bb1 BDF> gsp_abi=595",
  5938	   193	        f"#    runtime_engines=0 bringup={level}, opens /dev/nvidia-rs-<BDF> once and powers off.",
  5939	   194	        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
  5940	   195	        "reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc",
  5941	   196	        "#    PASS needs QEMU exit 0 (guest powered off, no host timeout), GB202_R595_OPEN_RC=0",
  5942	   197	        "#    and GB202_R595_ATTEMPT_PASS. Anything else is a failed attempt: no retry, no reload.",
  5943	   198	        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",
  5944	   199	        "#    return it to the stock driver.",
  5945	   200	    ]
  5946	   201	
  5947	   202	
  5948	   203	NOTE_RE = re.compile(r"\[\s*[0-9]+\.[0-9]+\] nvidia_rs ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
  5949	   204	                     r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", re.ASCII)
  5950	   205	# Every line the guest's /init prints, exactly (build_gb202_initramfs.sh).
  5951	   206	MARKER_RE = re.compile(r"GB202_R595_(ATTEMPT_START level=[1-8]|MODULE_SHA256=[0-9a-f]{64}|"
  5952	   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
  5953	   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL)", re.ASCII)
  5954	   209	
  5955	   210	
  5956	   211	def score(log: Path, rc_file: Path) -> int:
  5957	   212	    """PASS only for a normal QEMU exit plus the guest's clean open and PASS verdict.
  5958	   213	
  5959	   214	    Strict and sequential (Codex rounds 31/32): every guest marker line must be exactly one
  5960	   215	    of the /init's markers; the only repair is a marker split by one complete nvidia_rs note
  5961	   216	    record on the shared console; START, open result and PASS appear once each, in that
  5962	   217	    order, with no FAIL anywhere; the stage-2 then stage-3 notes are complete nvidia_rs
  5963	   218	    records on one BDF between START and PASS."""
  5964	   219	    raw = log.read_text(errors="replace") if log.is_file() else ""
  5965	   220	    lines = raw.replace("\r\n", "\n").replace("\r", "\n").split("\n")
  5966	   221	    problems = []
  5967	   222	    out: list[str] = []
  5968	   223	    i = 0
  5969	   224	    while i < len(lines):
  5970	   225	        l = lines[i]
  5971	   226	        # Repair: "<marker prefix>[ t] nvidia_rs ...note..." + next line "<marker rest>".
  5972	   227	        m = re.fullmatch(r"(GB202_R595_[A-Z0-9_]*)(\[\s*\d+\.\d+\] nvidia_rs .*)", l)
  5973	   228	        if m and NOTE_RE.fullmatch(m.group(2)) and i + 1 < len(lines) and lines[i + 1] and \
  5974	   229	                MARKER_RE.fullmatch(m.group(1) + lines[i + 1]):
  5975	   230	            out.append(m.group(2))
  5976	   231	            out.append(m.group(1) + lines[i + 1])
  5977	   232	            i += 2
  5978	   233	            continue
  5979	   234	        out.append(l)
  5980	   235	        i += 1
  5981	   236	    for n, l in enumerate(out):
  5982	   237	        # Any marker text, or a marker prefix cut by a printk, that is not an exact marker.
  5983	   238	        if ("GB202" in l or "R595" in l or re.search(r"G(B(2(0(2_?)?)?)?)?\[\s*\d+\.\d+\]", l)) \
  5984	   239	                and not MARKER_RE.fullmatch(l):
  5985	   240	            problems.append(f"line {n + 1}: unresolved guest marker text {l[:80]!r}")
  5986	   241	    marks = [(n, l) for n, l in enumerate(out) if MARKER_RE.fullmatch(l)]
  5987	   242	    # Fail closed on guest-side failure signs anywhere in the log (Codex round 38).
  5988	   243	    for n, l in enumerate(out):
  5989	   244	        if "Kernel panic" in l:
  5990	   245	            problems.append(f"line {n + 1}: guest kernel panic")
  5991	   246	        if "bringup note 4753" in l and not NOTE_RE.fullmatch(l):
  5992	   247	            problems.append(f"line {n + 1}: unresolved bring-up note {l[:80]!r}")
  5993	   248	        if l == "GB202_R595_CONFIG_READ_FAIL":
  5994	   249	            problems.append("guest could not read config space after the open")
  5995	   250	
  5996	   251	    def where(prefix: str) -> list[int]:
  5997	   252	        return [n for n, l in marks if l.startswith(prefix)]
  5998	   253	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
  5999	   254	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
  6000	   255	    # Branches of /init that end the attempt without a pass.
  6001	   256	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
  6002	   257	        if where(term):
  6003	   258	            problems.append(f"guest reported {term}")
  6004	   259	    digests = where("GB202_R595_MODULE_SHA256=")
  6005	   260	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
  6006	   261	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
  6007	   262	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
  6008	   263	    elif not starts[0] < opens[0] < passes[0]:
  6009	   264	        problems.append("START, open result and PASS are not in that order")
  6010	   265	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
  6011	   266	        problems.append(f"open result {out[opens[0]]!r}")
  6012	   267	    digest_checked = False
  6013	   268	    if digests:
  6014	   269	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
  6015	   270	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
  6016	   271	            problems.append("module digest marker missing order or repeated")
  6017	   272	        elif out[digests[0]].split("=", 1)[1] != want_ko:
  6018	   273	            problems.append("guest loaded a module other than the archived one")
  6019	   274	        else:
  6020	   275	            digest_checked = True
  6021	   276	    # Stage evidence, by log position (Codex rounds 33-36). Windows: live = (START, OPEN_RC),
  6022	   277	    # replay = (last CONFIG_END, PASS); OPEN_RC < last CONFIG_END < PASS keeps them disjoint.
  6023	   278	    BND = re.compile(r"\[\s*([0-9]+\.[0-9]+)\] nvrs-attempt-boundary", re.ASCII)
  6024	   279	    bnds = [n for n, l in enumerate(out) if BND.fullmatch(l)]
  6025	   280	    if any("nvrs-attempt-boundary" in l and not BND.fullmatch(l) for l in out):
  6026	   281	        problems.append("malformed attempt boundary record")
  6027	   282	    # Archives that print the module digest also write the boundary: both or neither.
  6028	   283	    if digests and not bnds:
  6029	   284	        problems.append("newer archive (module digest present) without an attempt boundary")
  6030	   285	    if bnds and len(digests) != 1:
  6031	   286	        problems.append("attempt boundary present without exactly one module digest")
  6032	   287	    ces, cbs = where("GB202_R595_CONFIG_END"), where("GB202_R595_CONFIG_BEGIN")
  6033	   288	    # The GPU this guest enumerated as 10de:2bb1: stage evidence must name it.
  6034	   289	    pre = "\n".join(out[:starts[0]] if len(starts) == 1 else [])
  6035	   290	    enum = re.findall(r"^\[\s*[0-9.]+\] pci ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
  6036	   291	                      r"\[([0-9a-f]{4}:[0-9a-f]{4})\] ", pre, re.M | re.ASCII)
  6037	   292	    gpus = {b for b, i in enum if i == "10de:2bb1"}
  6038	   293	    if any(b in gpus and i != "10de:2bb1" for b, i in enum):
  6039	   294	        problems.append("conflicting device IDs for the GPU's BDF")
  6040	   295	    if len(gpus) != 1:
  6041	   296	        problems.append(f"guest enumerated {len(gpus)} 10de:2bb1 functions (expected 1)")
  6042	   297	    gpu = next(iter(gpus)) if len(gpus) == 1 else None
  6043	   298	    # The driver's own verdict: a teardown failure or a non-zero exit fails the attempt.
  6044	   299	    for m in map(NOTE_RE.fullmatch, out):
  6045	   300	        if m and m.group(2) == "47530005" and m.group(3).startswith("dead"):
  6046	   301	            problems.append(f"teardown verdict {m.group(3)}")
  6047	   302	        if m and m.group(2) == "47530007" and m.group(3) != "00000000":
  6048	   303	            problems.append(f"boot exit {m.group(3)}")
  6049	   304	    # Lower bound for this attempt's kernel records: when /init started.
  6050	   305	    init_ts = [float(m.group(1)) for m in
  6051	   306	               (re.fullmatch(r"\[\s*([0-9]+\.[0-9]+)\] Run /init as init process", l, re.ASCII)
  6052	   307	                for l in out) if m]
  6053	   308	    if len(init_ts) != 1:
  6054	   309	        problems.append(f"{len(init_ts)} '/init' start records (expected 1)")
  6055	   310	    t_init = init_ts[0] if len(init_ts) == 1 else float("inf")
  6056	   311	    if len(starts) == 1 and len(opens) == 1 and len(passes) == 1:
  6057	   312	        S0, O0, P0 = starts[0], opens[0], passes[0]
  6058	   313	        if not (S0 < O0 < P0) or len(ces) != 1 or len(cbs) != 1 or \
  6059	   314	                not O0 < cbs[0] < ces[0] < P0:
  6060	   315	            problems.append("no single START < OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS order")
  6061	   316	        else:
  6062	   317	            C0 = ces[0]
  6063	   318	
  6064	   319	            def ts(m):
  6065	   320	                return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
  6066	   321	
  6067	   322	            def bdf_ok(b):
  6068	   323	                dev, fn = b.split(":")[2].split(".")
  6069	   324	                return int(dev, 16) < 32
  6070	   325	
  6071	   326	            def stages(lo, hi):
  6072	   327	                """(position, match) of the stage-2/3 nvidia_rs records strictly inside."""
  6073	   328	                got = {}
  6074	   329	                for n in range(lo + 1, hi):
  6075	   330	                    m = NOTE_RE.fullmatch(out[n])
  6076	   331	                    if m and m.group(2) == "47530001" and m.group(3) in ("00000002", "00000003"):
  6077	   332	                        got.setdefault(m.group(3), []).append((n, m))
  6078	   333	                return got
  6079	   334	
  6080	   335	            def ordered(got, after_ts=None):
  6081	   336	                """Exactly one stage 2 and one stage 3, same valid BDF, 2 before 3 by position
  6082	   337	                and by timestamp (and after `after_ts`)."""
  6083	   338	                s2, s3 = got.get("00000002", []), got.get("00000003", [])
  6084	   339	                if len(s2) != 1 or len(s3) != 1:
  6085	   340	                    return None
  6086	   341	                (n2, m2), (n3, m3) = s2[0], s3[0]
  6087	   342	                if not (n2 < n3 and ts(m2) < ts(m3) and m2.group(1) == m3.group(1)
  6088	   343	                        and bdf_ok(m2.group(1)) and m2.group(1) == gpu):
  6089	   344	                    return None
  6090	   345	                if after_ts is not None and not ts(m2) > after_ts:
  6091	   346	                    return None
  6092	   347	                if not ts(m2) > t_init:
  6093	   348	                    return None
  6094	   349	                return (m2.group(0), m3.group(0))
  6095	   350	
  6096	   351	            def key(r):
  6097	   352	                m = NOTE_RE.fullmatch(r)
  6098	   353	                return (ts(m), m.group(1), m.group(2), m.group(3))
  6099	   354	
  6100	   355	            def success_after(lo, hi, n2, n3):
  6101	   356	                """In (lo, hi): the GPU's unload status 0 and HALTED set after stage 2 (the
  6102	   357	                driver emits them just before stage 3), exit 0 after stage 3, and no
  6103	   358	                post-init error note anywhere in the window."""
  6104	   359	                want = {"47530005": None, "47530006": None, "47530007": None}
  6105	   360	                for n in range(lo + 1, hi):
  6106	   361	                    m = NOTE_RE.fullmatch(out[n])
  6107	   362	                    if not m or m.group(1) != gpu:
  6108	   363	                        continue
  6109	   364	                    if m.group(2) == "47530022":
  6110	   365	                        return False
  6111	   366	                    after = n > n3 if m.group(2) == "47530007" else n > n2
  6112	   367	                    if after and m.group(2) in want:
  6113	   368	                        want[m.group(2)] = int(m.group(3), 16)
  6114	   369	                return (want["47530005"] == 0 and want["47530006"] is not None
  6115	   370	                        and want["47530006"] & 1 == 1 and want["47530007"] == 0)
  6116	   371	            replay = stages(C0, P0)
  6117	   372	            if bnds:
  6118	   373	                # Newer archives: exactly one boundary in the whole log, in the replay window,
  6119	   374	                # and both stage records after it there.
  6120	   375	                if len(bnds) != 1 or not C0 < bnds[0] < P0:
  6121	   376	                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
  6122	   377	                else:
  6123	   378	                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
  6124	   379	                    got = stages(bnds[0], P0)
  6125	   380	                    if ordered(got, t0) is None:
  6126	   381	                        problems.append("no stage 2 then stage 3 after the attempt boundary")
  6127	   382	                    elif not t0 > t_init:
  6128	   383	                        problems.append("attempt boundary older than /init")
  6129	   384	                    elif not success_after(bnds[0], P0, got["00000002"][0][0],
  6130	   385	                                           got["00000003"][0][0]):
  6131	   386	                        problems.append("replay lacks unload 0, HALTED and exit 0 after stage 3 "
  6132	   387	                                        "(or has a post-init error)")
  6133	   388	            else:
  6134	   389	                # Legacy (attempt 4): the identical ordered pair live and in the replay.
  6135	   390	                live = ordered(stages(S0, O0))
  6136	   391	                before = {key(l) for l in out[:S0] if NOTE_RE.fullmatch(l)}
  6137	   392	                rep_pair = ordered(replay)
  6138	   393	                if live is None or rep_pair is None or \
  6139	   394	                        [key(r) for r in rep_pair] != [key(r) for r in live] or \
  6140	   395	                        any(key(r) in before for r in live) or \
  6141	   396	                        not success_after(C0, P0, replay["00000002"][0][0],
  6142	   397	                                          replay["00000003"][0][0]):
  6143	   398	                    problems.append("legacy log: stage 2/3 not both live and replayed identically, "
  6144	   399	                                    "new to this attempt, and followed by unload 0, HALTED, exit 0")
  6145	   400	    rc = rd(rc_file)
  6146	   401	    if rc != "0":
  6147	   402	        problems.append(f"QEMU rc {rc}")
  6148	   403	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
  6149	   404	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
  6150	   405	                      "module_digest_checked": digest_checked, "problems": problems,
  6151	   406	                      "notes": notes_all}, indent=2))
  6152	   407	    return 1 if problems else 0
  6153	   408	
  6154	   409	
  6155	   410	def main() -> int:
  6156	   411	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
  6157	   412	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
  6158	   413	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
  6159	   414	    ap.add_argument("--gpu", default=GPU)
  6160	   415	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
  6161	   416	    ap.add_argument("--json", action="store_true")
  6162	   417	    a = ap.parse_args()
  6163	   418	    if not 1 <= a.level <= 8:
  6164	   419	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
  6165	   420	    pf = preflight(a.gpu)
  6166	   421	    # The archived /init decides the level the guest will use.
  6167	   422	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
  6168	   423	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
  6169	   424	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
  6170	   425	    if a.json:
  6171	   426	        print(json.dumps(out, indent=2))
  6172	   427	    else:
  6173	   428	        print(json.dumps(pf, indent=2))
  6174	   429	        print("\n".join(out["plan"]))
  6175	   430	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
  6176	   431	    return 0 if out["ready"] else 1
  6177	   432	
  6178	   433	
  6179	   434	if __name__ == "__main__":
  6180	   435	    raise SystemExit(main())
  6181	
  6182	exec
  6183	/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2820,3140p'" in /mnt/6tb/nvdriver
  6184	exec
  6185	/bin/bash -lc "grep -niE '4753[_0-9a-f]|NOTE_(STAGE|EXIT|HALT|UNLOAD|POST)' src/nvidia/kernel/gsp_bringup.rs | tail -180" in /mnt/6tb/nvdriver
  6186	 succeeded in 0ms:
  6187	  2820	            let flush_pa = st.r595_flush.as_ref().ok_or(-12)?.mapping.address;
  6188	  2821	            let words = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_sysmem_flush_words(flush_pa)
  6189	  2822	                .map_err(status_errno)?;
  6190	  2823	            flush_touched = true;
  6191	  2824	            // One readback sample: logged (what GSP-RM will find) and compared.
  6192	  2825	            let rb = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut probe, words)
  6193	  2826	                .map_err(status_errno)?;
  6194	  2827	            unsafe {
  6195	  2828	                nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 2, rb.0);
  6196	  2829	                nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 3, rb.1);
  6197	  2830	            }
  6198	  2831	            if rb != words {
  6199	  2832	                return Err(-5);
  6200	  2833	            }
  6201	  2834	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  6202	  2835	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  6203	  2836	                &mut probe,
  6204	  2837	                &mut st.r595_fsp_pkt,
  6205	  2838	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  6206	  2839	            );
  6207	  2840	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  6208	  2841	                clock_boost as u8;
  6209	  2842	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  6210	  2843	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  6211	  2844	                .map_err(status_errno)?;
  6212	  2845	        }
  6213	  2846	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  6214	  2847	            // An unreadable FB-size register must not size the WPR heap.
  6215	  2848	            match guard.read(a) {
  6216	  2849	                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
  6217	  2850	                _ => Err(NvStatus(0x40)),
  6218	  2851	            }
  6219	  2852	        })
  6220	  2853	        .map_err(status_errno)?;
  6221	  2854	        let state = ws.as_mut();
  6222	  2855	        let payload = payload_boot_dma(state)?;
  6223	  2856	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  6224	  2857	        let cfg = GspBootConfig {
  6225	  2858	            boot_id,
  6226	  2859	            fb_size,
  6227	  2860	            wpr_meta_dma: wpr.mapping.address,
  6228	  2861	            radix3_elf_dma: payload.0,
  6229	  2862	            bootloader_dma: payload.3 .0,
  6230	  2863	            bootloader_size: payload.3 .1,
  6231	  2864	            signature_dma: payload.1,
  6232	  2865	            crash_report_dma: payload.2,
  6233	  2866	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
  6234	  2867	            ring_pages: GSP_RING_PAGES,
  6235	  2868	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  6236	  2869	            confidential_compute: false,
  6237	  2870	        };
  6238	  2871	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  6239	  2872	            .map_err(status_errno)?;
  6240	  2873	        state
  6241	  2874	            .wpr_meta
  6242	  2875	            .write_le_bytes(&mut state.wpr_bytes)
  6243	  2876	            .ok_or(-22)?;
  6244	  2877	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  6245	  2878	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  6246	  2879	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  6247	  2880	        let mut mem = DmaQueueMem {
  6248	  2881	            dma: &mut dma,
  6249	  2882	            buf: state.r595_queue.as_ref(),
  6250	  2883	            pages: &state.r595_queue_pages,
  6251	  2884	            len: layout.total_bytes() as usize,
  6252	  2885	        };
  6253	  2886	        let mut host = R595Host {
  6254	  2887	            regs: &mut guard,
  6255	  2888	            reg_save_area: [0; 8],
  6256	  2889	        };
  6257	  2890	        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
  6258	  2891	            system_info: &state.r595_sysinfo,
  6259	  2892	            registry: &state.r595_registry[..state.r595_registry_len],
  6260	  2893	        };
  6261	  2894	        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
  6262	  2895	            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
  6263	  2896	            fmc_hash384: fmc.hash384,
  6264	  2897	            fmc_signature: fmc.signature,
  6265	  2898	            fmc_public_key: fmc.public_key,
  6266	  2899	            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
  6267	  2900	            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
  6268	  2901	            app_version: 0,
  6269	  2902	            clock_boost_supported: clock_boost,
  6270	  2903	            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
  6271	  2904	        };
  6272	  2905	        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
  6273	  2906	            inp,
  6274	  2907	            pkt: &mut state.r595_fsp_pkt,
  6275	  2908	            cot: &mut state.r595_cot,
  6276	  2909	            touched: false,
  6277	  2910	            diag: Default::default(),
  6278	  2911	            cot_sent: false,
  6279	  2912	            target_mask_released: false,
  6280	  2913	        };
  6281	  2914	        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
  6282	  2915	        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
  6283	  2916	            &mut host,
  6284	  2917	            &mut bootstrap,
  6285	  2918	            rpcs,
  6286	  2919	            &mut state.r595_q,
  6287	  2920	            &mut mem,
  6288	  2921	            &layout,
  6289	  2922	            &mut state.r595_elem,
  6290	  2923	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  6291	  2924	            &mut step,
  6292	  2925	        );
  6293	  2926	        if let Err(e) = ran {
  6294	  2927	            // Which step failed, its raw status, the GSP/FSP registers and the queue element
  6295	  2928	            // in hand (attempt-1 analysis: a post-COT failure left no other evidence).
  6296	  2929	            note_r595_failure(
  6297	  2930	                pci,
  6298	  2931	                &mut host,
  6299	  2932	                step,
  6300	  2933	                e,
  6301	  2934	                &state.r595_elem,
  6302	  2935	                &state.r595_q,
  6303	  2936	                &*bootstrap.pkt,
  6304	  2937	                bootstrap.target_mask_released,
  6305	  2938	            );
  6306	  2939	            // GSP-RM ran (queues linked): dump what it read and logged, for the paired
  6307	  2940	            // comparison with the stock oracle capture.
  6308	  2941	            if step as u32 >= nv_rs_core::gpu::gsp_boot_r595::R595Step::LinkStatusQueue as u32 {
  6309	  2942	                let mut tags: [&[u8]; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS] =
  6310	  2943	                    [b""; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
  6311	  2944	                if let Some(v) = LibosVersion::for_family(fw_family) {
  6312	  2945	                    for (t, r) in tags.iter_mut().zip(nv_rs_core::gpu::gsp_boot_args::log_regions(v)) {
  6313	  2946	                        *t = r.tag;
  6314	  2947	                    }
  6315	  2948	                }
  6316	  2949	                dump_r595_failure_memory(
  6317	  2950	                    pci,
  6318	  2951	                    &mut mem,
  6319	  2952	                    &state.r595_logs,
  6320	  2953	                    &tags,
  6321	  2954	                    &state.r595_rmargs_page,
  6322	  2955	                    &state.r595_libos_page,
  6323	  2956	                    &state.r595_fmc_params_page,
  6324	  2957	                    layout.statq_offset() as usize,
  6325	  2958	                );
  6326	  2959	            }
  6327	  2960	        }
  6328	  2961	        touched = bootstrap.touched;
  6329	  2962	        cot_sent = bootstrap.cot_sent;
  6330	  2963	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  6331	  2964	            // Registers only now, after every cached note was emitted.
  6332	  2965	            bootstrap.capture_diag(&mut host);
  6333	  2966	            note_gb20x_diag(pci, &bootstrap.diag);
  6334	  2967	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  6335	  2968	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  6336	  2969	                r595_latch_recovery(gpu_id);
  6337	  2970	            }
  6338	  2971	        }
  6339	  2972	        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
  6340	  2973	            r595_latch_recovery(gpu_id);
  6341	  2974	        }
  6342	  2975	        let done = ran.map_err(status_errno)?;
  6343	  2976	        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
  6344	  2977	        if done.reset_required_events != 0 {
  6345	  2978	            r595_latch_recovery(gpu_id);
  6346	  2979	        }
  6347	  2980	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  6348	  2981	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  6349	  2982	        // rest, as stock does; the unload below runs either way.
  6350	  2983	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  6351	  2984	            sequence: done.next_rpc_sequence,
  6352	  2985	            // `pRpc->bFatalError` is not cleared by INIT_DONE: a fatal event during the wait
  6353	  2986	            // refuses further RPCs (`_kgspRpcSanityCheck`); the unload still awaits HALTED.
  6354	  2987	            fatal: done.reset_required_events != 0,
  6355	  2988	        };
  6356	  2989	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  6357	  2990	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  6358	  2991	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  6359	  2992	            &mut host,
  6360	  2993	            &mut state.r595_q,
  6361	  2994	            &mut mem,
  6362	  2995	            &mut state.r595_elem,
  6363	  2996	            &mut rpc,
  6364	  2997	            &mut state.r595_guest_info,
  6365	  2998	            send,
  6366	  2999	            reply,
  6367	  3000	        )
  6368	  3001	        .and_then(|(major, minor)| {
  6369	  3002	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  6370	  3003	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  6371	  3004	                &mut host,
  6372	  3005	                &mut state.r595_q,
  6373	  3006	                &mut mem,
  6374	  3007	                &mut state.r595_elem,
  6375	  3008	                &mut rpc,
  6376	  3009	                send,
  6377	  3010	                reply,
  6378	  3011	                &mut state.r595_static_info,
  6379	  3012	            )
  6380	  3013	        });
  6381	  3014	        let info = &state.r595_static_info;
  6382	  3015	        match &post_init {
  6383	  3016	            Ok(()) => unsafe {
  6384	  3017	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  6385	  3018	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  6386	  3019	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  6387	  3020	            },
  6388	  3021	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  6389	  3022	        }
  6390	  3023	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  6391	  3024	            keep = Some(rpc);
  6392	  3025	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  6393	  3026	            return Ok(());
  6394	  3027	        }
  6395	  3028	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  6396	  3029	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  6397	  3030	        // awaited. A clean halt lets the buffers go back.
  6398	  3031	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  6399	  3032	            &mut host,
  6400	  3033	            &mut state.r595_q,
  6401	  3034	            &mut mem,
  6402	  3035	            &mut state.r595_elem,
  6403	  3036	            &mut rpc,
  6404	  3037	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  6405	  3038	        );
  6406	  3039	        halted = unloaded.halted;
  6407	  3040	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  6408	  3041	        // halt still lets the buffers go, but the reset requirement must outlive them.
  6409	  3042	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  6410	  3043	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  6411	  3044	            r595_latch_recovery(gpu_id);
  6412	  3045	        }
  6413	  3046	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  6414	  3047	        // the suspend / HALTED observations (bit 1 / bit 0).
  6415	  3048	        unsafe {
  6416	  3049	            nv_rs_bringup_note(
  6417	  3050	                pci,
  6418	  3051	                NOTE_GSP_UNLOAD,
  6419	  3052	                match unloaded.status {
  6420	  3053	                    Ok(()) => 0,
  6421	  3054	                    Err(s) => 0x8000_0000 | s.0,
  6422	  3055	                },
  6423	  3056	            );
  6424	  3057	            nv_rs_bringup_note(
  6425	  3058	                pci,
  6426	  3059	                NOTE_GSP_UNLOAD_STATE,
  6427	  3060	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  6428	  3061	            );
  6429	  3062	        }
  6430	  3063	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  6431	  3064	        // follows does not replace it.
  6432	  3065	        post_init.map_err(status_errno)?;
  6433	  3066	        unloaded.status.map_err(status_errno)?;
  6434	  3067	        unsafe {
  6435	  3068	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  6436	  3069	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  6437	  3070	        }
  6438	  3071	        Ok(())
  6439	  3072	    })();
  6440	  3073	
  6441	  3074	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  6442	  3075	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  6443	  3076	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  6444	  3077	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  6445	  3078	    if let (Some(rpc), Ok(())) = (keep, &res) {
  6446	  3079	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  6447	  3080	        return Ok(());
  6448	  3081	    }
  6449	  3082	    if res.is_ok() {
  6450	  3083	        *phase = R595Phase::Teardown;
  6451	  3084	    }
  6452	  3085	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  6453	  3086	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  6454	  3087	    // stock attempts it and only logs a failure.
  6455	  3088	    if clock_boost {
  6456	  3089	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  6457	  3090	            let mut host = R595Host {
  6458	  3091	                regs: &mut guard,
  6459	  3092	                reg_save_area: [0; 8],
  6460	  3093	            };
  6461	  3094	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  6462	  3095	                &mut host,
  6463	  3096	                &mut ws.as_mut().r595_fsp_pkt,
  6464	  3097	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  6465	  3098	            )
  6466	  3099	            .is_err()
  6467	  3100	            {
  6468	  3101	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  6469	  3102	            }
  6470	  3103	        } else {
  6471	  3104	            // The register lock was not available: clock boost was left enabled.
  6472	  3105	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  6473	  3106	        }
  6474	  3107	    }
  6475	  3108	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  6476	  3109	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  6477	  3110	    let _ = touched;
  6478	  3111	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  6479	  3112	        cot_sent,
  6480	  3113	        halted,
  6481	  3114	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  6482	  3115	        cot_sent && !halted && stop_gsp_engine(lease, family),
  6483	  3116	    );
  6484	  3117	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  6485	  3118	        // Before anything the device might address is freed or retargeted, the function
  6486	  3119	        // stops mastering, verified by config readback (Codex rounds 17 and 31). A boot
  6487	  3120	        // that is torn down here (levels 1..8 keep no session) needs no mastering after,
  6488	  3121	        // and the next boot re-enables it. A failed clear parks everything.
  6489	  3122	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  6490	  3123	            // Mastering could not be confirmed off: never free what the device might still
  6491	  3124	            // address. Keep everything owned and require a reset (Codex round 18).
  6492	  3125	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  6493	  3126	            park_r595(gpu_id, ws, dma, true);
  6494	  3127	            return Err(res.err().unwrap_or(-5));
  6495	  3128	        }
  6496	  3129	        // Drain evidence (Codex round 32): the BME readback's completion already pushed every
  6497	  3130	        // earlier posted write ahead of it; non-posted requests still in flight show as
  6498	  3131	        // Transactions Pending. Not idle within 100 ms: keep everything owned.
  6499	  3132	        if unsafe { nv_rs_pci_wait_no_pending(pci, 100_000) } != 0 {
  6500	  3133	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0007) };
  6501	  3134	            park_r595(gpu_id, ws, dma, true);
  6502	  3135	            return Err(res.err().unwrap_or(-5));
  6503	  3136	        }
  6504	  3137	        // The flush page is about to be freed: the FB hub must verifiably name nothing again
  6505	  3138	        // (the reset pair this boot was admitted with). Mastering is off and drained (above);
  6506	  3139	        // 1 ms more margin before the target changes.
  6507	  3140	        if flush_touched {
  6508	
  6509	 succeeded in 0ms:
  6510	77:const NOTE_GSP_STAGE: u32 = 0x4753_0001;
  6511	78:const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
  6512	79:const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
  6513	80:const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
  6514	81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
  6515	83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
  6516	86:const NOTE_GSP_STATIC_INFO: u32 = 0x4753_0020;
  6517	88:const NOTE_GB20X_DIAG: u32 = 0x4753_0010;
  6518	2456:/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
  6519	2458:const NOTE_R595_FAILURE: u32 = 0x4753_0030;
  6520	2486:    // the first HS-binary request's parameters, at notes 0x47530050..77.
  6521	2504:const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
  6522	2685:const NOTE_R595_EXIT: u32 = 0x4753_0007;
  6523	2688:const NOTE_R595_FLUSH: u32 = 0x4753_0008;
  6524	
  6525	exec
  6526	/bin/bash -lc 'ls -la target/vm-gb202; ls reports/*gb202*serial*; cat reports/blackwell-gb202-r595-attempt-4-analysis.md | head -90' in /mnt/6tb/nvdriver
  6527	 succeeded in 0ms:
  6528	total 65136
  6529	drwxrwxr-x  3 darask darask     4096 Dec  4 13:49 .
  6530	drwxrwxr-x 30 darask darask     4096 Dec  4 12:25 ..
  6531	-rw-rw-r--  1 darask darask    10104 Dec  4 13:49 audit-report.json
  6532	-rw-rw-r--  1 darask darask      632 Dec  4 13:49 audit.json
  6533	-rw-rw-r--  1 darask darask      632 Dec  4 13:49 audit.txt
  6534	-rw-rw-r--  1 darask darask       65 Dec  4 13:49 firmware.sha256
  6535	-rw-rw-r--  1 darask darask        2 Dec  4 13:49 gate
  6536	-rw-rw-r--  1 darask darask 66639245 Dec  4 13:49 initramfs.cpio.gz
  6537	-rw-rw-r--  1 darask darask        2 Dec  4 13:49 level
  6538	-rw-rw-r--  1 darask darask       65 Dec  4 13:49 module.sha256
  6539	-rw-rw-r--  1 darask darask        2 Dec  4 14:00 qemu.rc
  6540	drwxrwxr-x  8 darask darask     4096 Dec  4 13:49 root
  6541	reports/blackwell-gb202-oracle-serial.log
  6542	reports/blackwell-gb202-r595-attempt-1-serial.log
  6543	reports/blackwell-gb202-r595-attempt-2-serial.log
  6544	reports/blackwell-gb202-r595-attempt-3-serial.log
  6545	reports/blackwell-gb202-r595-attempt-4-serial.log
  6546	reports/blackwell-gb202-r595-attempt-serial.log
  6547	reports/blackwell-gb202-r595-attempt1-serial.log
  6548	# GB202 R595 attempt 4: analysis (2026-12-04) — PASS
  6549	
  6550	This is the first time **our Rust driver brought GSP-RM 595.99.02 up on a real GB202** (RTX PRO 6000
  6551	Blackwell, 10de:2bb1) and unloaded it cleanly.
  6552	
  6553	**Run:**
  6554	- Approved at 13:59 JST. The operator ran `run-attempt.sh`.
  6555	- Module `f06c3e79…`, gate 1, `bringup=1`: the attempt-3 build plus the FB hub sysmem-flush fix.
  6556	- Same VFIO q35 guest as before.
  6557	
  6558	**Logs:**
  6559	- This run: `reports/blackwell-gb202-r595-attempt-4-serial.log`
  6560	- Attempts 1–3: `reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log`
  6561	
  6562	**Verdict:** `vfio_gb202_plan.py --score` reports **PASS**: QEMU rc 0, `GB202_R595_OPEN_RC=0`, the
  6563	stage-3 note, and `GB202_R595_ATTEMPT_PASS`.
  6564	
  6565	## Timeline (guest clock, decoded with `tools/blackwell/decode_r595_notes.py`)
  6566	
  6567	| t (s) | Note | Meaning |
  6568	|---|---|---|
  6569	| 0.450 | `47530002 9`, `47530001 1` | GB20x family; R595 boot entered |
  6570	| 0.492 | `47530003 0457f7f0` | Firmware image byte count (72,875,504). It matches the archived 595.99.02 `gsp_ga10x.bin`, whose digest preflight checked |
  6571	| 3.657 | `47530008/09 0/0` | FB hub sysmem-flush pair at admission is the reset value, as required |
  6572	| 3.657 | `4753000a/0b 01148000/0` | Flush pair programmed. The single readback matches the flush page bus address `0x01148000` |
  6573	| 3.660 | `47530001 2` | Staging done, WPR meta written; FSP COT, GSP-FMC and GSP-RM start follow |
  6574	| 4.760 | `47530023 00002d03` | **INIT_DONE accepted** (result 0). `SET_GUEST_SYSTEM_INFO` answered, version 0x2d.03 |
  6575	| 4.763 | `47530020 00017e5f` | `GET_GSP_STATIC_INFO`: FB = 0x17e5f MiB = **97,887 MiB (96 GB)** |
  6576	| 4.763 | `47530021 c2000006` | GSP-RM internal client handle `0xc2000006` |
  6577	| 4.936 | `47530005 0` | Combined unload status: the `UNLOADING_GUEST_DRIVER` RPC succeeded **and** HALTED was observed |
  6578	| 4.936 | `47530006 3` | GSP suspended (bit 1) and **RISC-V halted (bit 0)** |
  6579	| 4.936 | `47530004 3` | Three other GSP events during the INIT_DONE wait (counted, not errors) |
  6580	| 4.936 | `47530001 3` | Stage 3: INIT_DONE, unload and HALTED |
  6581	| 4.936 | `47530007 0` | Boot exit: success, after retirement |
  6582	
  6583	Other evidence:
  6584	- No `NVDUMP` failure dump was printed, which is correct for a pass.
  6585	- There was no park (`dead000x`).
  6586	- The buffers were released, after the flush pair was verifiably restored to 0/0.
  6587	
  6588	## Root cause of attempts 2–3: the leading explanation, strongly supported
  6589	
  6590	Attempts 2 and 3 reached GSP-RM, which answered INIT_DONE with `0x40` (`NV_ERR_INVALID_STATE`).
  6591	Attempt 1 most likely failed the same way: the strict header check it still had threw the reply
  6592	away.
  6593	
  6594	- **Stock.** Kernel RM, as a GSP client, programs `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`
  6595	  (0x8a1d58/5c) in `kmemsysConstructEngine`, before GSP boots
  6596	  (`kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`).
  6597	- **GSP-RM.** It only asserts the pair, in `kmemsysStatePreLoad` →
  6598	  `kmemsysAssertSysmemFlushBufferValid_GB10B`. A zero/zero pair returns `NV_ERR_INVALID_STATE`.
  6599	- **Ours.** We never programmed it. Attempt 4 adds this, plus one extra page allocation that
  6600	  slightly changes the DMA layout, and the failure disappeared.
  6601	
  6602	Codex round 31 confirmed the PASS but qualified the attribution. Attempts 2 and 3 never recorded
  6603	the flush pair or the failing firmware call site, so this is correlation backed by stock source,
  6604	not a firmware-side trace. A controlled run would prove causation: the same build with only the
  6605	flush programming disabled, with allocation and layout held fixed. Nothing else changed between
  6606	the failing and passing builds.
  6607	
  6608	The earlier `GspSystemInfo` fixes from the oracle run were real divergences from stock and stay
  6609	in. They were not this failure.
  6610	
  6611	## Scorer fix
  6612	
  6613	The serial console is shared, so a kernel message landed in the middle of the guest's open-result
  6614	line:
  6615	
  6616	    GB202_R595_OPEN_[    4.936387] nvidia_rs ...: bringup note 47530007 00000000
  6617	    RC=0
  6618	
  6619	The first `--score` therefore said FAIL. `vfio_gb202_plan.py --score` now:
  6620	- normalises CR/LF;
  6621	- removes a kernel message that starts mid-line, which rejoins the guest line.
  6622	
  6623	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
  6624	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
  6625	
  6626	## Teardown hardening after the PASS (Codex round 31)
  6627	
  6628	- **Scorer.** The rejoin is now limited to a line that starts with a guest marker fragment. Every
  6629	  marker is counted wherever it appears: exactly one START, open result, PASS, and no FAIL. The
  6630	  stage-3 note must come from `nvidia_rs` on the same BDF as the stage-2 note before it. Newer
  6631	  archives print the loaded module's digest, which is checked against the archived one.
  6632	  Adversarial fixtures (a FAIL behind a stray prefix, a second open result) now score FAIL.
  6633	- **DMA.** On every Release, the teardown now runs in this order:
  6634	  1. Clear bus mastering, verified by config readback. A failure parks (`dead0004`).
  6635	  2. Wait, against a monotonic 100 ms deadline, until Device Status Transactions Pending
  6636	     (GB20x config 0x68 bit 21) is clear. Otherwise park (`dead0007`).
  6637	  3. Restore the flush pair to 0/0, verified (`dead0006` on failure).
  6638	
  6639	exec
  6640	/bin/bash -lc "grep -nE 'Kernel panic|Oops:|BUG:|Power down|Linux version' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
  6641	 succeeded in 0ms:
  6642	1:[    0.000000] Linux version 7.0.0-44-generic (buildd@lcy02-amd64-068) (x86_64-linux-gnu-gcc (Ubuntu 15.2.0-16ubuntu1) 15.2.0, GNU ld (GNU Binutils for Ubuntu) 2.46) #44-Ubuntu SMP PREEMPT_DYNAMIC Fri Nov  6 02:38:04 UTC 2026 (Ubuntu 7.0.0-44.44-generic 7.0.14)
  6643	495:[    4.950887] reboot: Power down
  6644	
  6645	exec
  6646	/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3142,3184p'; cat tools/blackwell/decode_r595_notes.py | head -100" in /mnt/6tb/nvdriver
  6647	 succeeded in 0ms:
  6648	  3142	                let mut host = R595Host {
  6649	  3143	                    regs: &mut guard,
  6650	  3144	                    reg_save_area: [0; 8],
  6651	  3145	                };
  6652	  3146	                nv_rs_core::gpu::gsp_sequencer::SequencerHost::delay_us(&mut host, 1000);
  6653	  3147	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
  6654	  3148	            });
  6655	  3149	            if restored != Some((0, 0)) {
  6656	  3150	                // The register may still name the page: keep it (and everything) owned, and
  6657	  3151	                // stop the function from mastering whatever an unload left running.
  6658	  3152	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  6659	  3153	                if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  6660	  3154	                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  6661	  3155	                }
  6662	  3156	                park_r595(gpu_id, ws, dma, true);
  6663	  3157	                return Err(res.err().unwrap_or(-5));
  6664	  3158	            }
  6665	  3159	        }
  6666	  3160	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  6667	  3161	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  6668	  3162	        if !retire_r595(gpu_id, pci, ws, dma) {
  6669	  3163	            return Err(res.err().unwrap_or(-5));
  6670	  3164	        }
  6671	  3165	    } else {
  6672	  3166	        // The COT may have been published and the halt is unconfirmed: contain (no new
  6673	  3167	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  6674	  3168	        // BME clear is noted; the memory stays owned either way.
  6675	  3169	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  6676	  3170	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  6677	  3171	        }
  6678	  3172	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  6679	  3173	        park_r595(gpu_id, ws, dma, true);
  6680	  3174	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  6681	  3175	        return Err(res.err().unwrap_or(-5));
  6682	  3176	    }
  6683	  3177	    match res {
  6684	  3178	        // Without a live R595 session the boot was torn down again.
  6685	  3179	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  6686	  3180	        other => other,
  6687	  3181	    }
  6688	  3182	}
  6689	  3183	
  6690	  3184	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  6691	#!/usr/bin/env python3
  6692	"""Decode the R595 bring-up notes (`bringup note 4753xxxx vvvvvvvv`) of a GB202 attempt log.
  6693	
  6694	    decode_r595_notes.py reports/blackwell-gb202-r595-attempt-serial.log
  6695	
  6696	Read-only. Each note appears twice in an attempt log (console + the guest's dmesg grep);
  6697	the first occurrence of each id is used. Layout: src/nvidia/kernel/gsp_bringup.rs
  6698	(NOTE_*), `gsp_boot_r595::r595_failure_snapshot`, `gsp_fsp::last_response_fields`,
  6699	`gsp_boot_r595::diag`.
  6700	"""
  6701	from __future__ import annotations
  6702	
  6703	import re
  6704	import sys
  6705	
  6706	STEPS = {1: "start (FSP/COT)", 2: "send GSP_SET_SYSTEM_INFO", 3: "send SET_REGISTRY",
  6707	         4: "confirm running (lockdown/FMC/mailbox/CPUCTL)", 5: "link status queue",
  6708	         6: "wait INIT_DONE", 7: "done"}
  6709	SNAPSHOT = ["step", "status", "MAILBOX0", "MAILBOX1", "RISCV_CPUCTL", "HWCFG2",
  6710	            "GSP_FMC_ERROR", "FSP_BOOT_SCRATCH", "elem.seqNum", "elem.elemCount",
  6711	            "rpc.header_version", "rpc.length", "rpc.function", "rpc.rpc_result",
  6712	            "last_rx_reject", "statq.read_ptr", "statq.write_ptr", "cmdq.write_ptr",
  6713	            "cmdq.read_ptr(GSP)", "rx_records", "rx_hist[-4]", "rx_hist[-3]", "rx_hist[-2]",
  6714	            "rx_hist[-1]", "load_exec", "fsp.nvdm_type", "fsp.taskId", "fsp.commandNvdmType",
  6715	            "fsp.errorCode"]
  6716	REJECT = {1: "element count", 2: "incomplete record", 3: "checksum", 4: "sequence",
  6717	          5: "RPC length", 6: "consume"}
  6718	FUNCS = {0x1001: "GSP_INIT_DONE", 0x1002: "GSP_RUN_CPU_SEQUENCER", 0x1006: "OS_ERROR_LOG",
  6719	         0x100c: "UCODE_LIBOS_PRINT", 0x101c: "GSP_LOCKDOWN_NOTICE",
  6720	         0x1020: "GSP_POST_NOCAT_RECORD", 0x1025: "FORCED_DRIVER_SHUTDOWN",
  6721	         0x1026: "GSP_LOAD_EXEC_GENERIC_BOOTLOADER", 0x1027: "GSP_LOAD_EXEC_HS_BINARY",
  6722	         0x1029: "PMU_HALTED", 0x101a: "PFM_REQ_HNDLR_STATE_SYNC_CALLBACK", 0x41: "GET_GSP_STATIC_INFO", 0x48: "GSP_SET_SYSTEM_INFO",
  6723	         0x49: "SET_REGISTRY", 0x47: "CONTINUATION_RECORD"}
  6724	
  6725	
  6726	def main(path: str) -> int:
  6727	    notes: dict[int, int] = {}
  6728	    order: list[int] = []
  6729	    unload: list[int] = []
  6730	    seen: set[tuple[str, str, int, int]] = set()
  6731	    pat = r"\[\s*([0-9.]+)\] \S+ (\S+): bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})"
  6732	    for m in re.finditer(pat, open(path, errors="replace").read()):
  6733	        k, v = int(m.group(3), 16), int(m.group(4), 16)
  6734	        # The guest replays dmesg after the open: same timestamp, BDF, id and value.
  6735	        rec = (m.group(1), m.group(2), k, v)
  6736	        if rec in seen:
  6737	            continue
  6738	        seen.add(rec)
  6739	        if k == 0x47530001:  # stages repeat legitimately; keep them in order
  6740	            order.append(v)
  6741	        if k == 0x47530005:  # unload status, then teardown verdict (dead000x)
  6742	            unload.append(v)
  6743	        notes.setdefault(k, v)
  6744	    print("stages:", order)
  6745	    print("unload+halt status / teardown verdict notes (0x47530005, 0 = unload RPC ok AND halted):",
  6746	          " ".join(f"0x{v:08x}" for v in unload))
  6747	    for k, label in [(0x47530002, "fw family"), (0x47530003, "fw image byte count (or -errno)"),
  6748	                     (0x47530023, "guest-info version (major<<8|minor)"),
  6749	                     (0x47530020, "static info: FB MiB"),
  6750	                     (0x47530021, "static info: hInternalClient"),
  6751	                     (0x47530022, "POST-INIT FAILURE status (primary boot error)"),
  6752	                     (0x47530006, "unload state (b0 halted, b1 suspended)"),
  6753	                     (0x47530004, "other GSP events seen during the INIT_DONE wait (count)")]:
  6754	        if k in notes:
  6755	            print(f"{label}: 0x{notes[k]:08x}")
  6756	    if 0x47530007 in notes:
  6757	        v = notes[0x47530007]
  6758	        phases = {0: "entry (bootstrap/claim/recovery latch/firmware)", 1: "admission", 2: "prepare (alloc/staging)", 3: "pre-boot checks",
  6759	                  4: "bus master", 5: "boot (FSP/COT .. unload)", 6: "teardown"}
  6760	        print("boot exit (0x47530007):", "success" if v == 0 else
  6761	              f"phase {v >> 16} {phases.get(v >> 16, '?')}, errno -{v & 0xffff}")
  6762	    else:
  6763	        print("boot exit (0x47530007): missing (the boot never returned, or an older module)")
  6764	    fl = [notes.get(0x47530008 + i) for i in range(4)]
  6765	    if any(v is not None for v in fl):
  6766	        f = lambda v: "missing" if v is None else f"0x{v:08x}"
  6767	        print(f"FB hub sysmem flush: at admission LO {f(fl[0])} HI {f(fl[1])} (must be 0/0); "
  6768	              f"programmed readback LO {f(fl[2])} HI {f(fl[3])}")
  6769	    verdicts = {0xdead0001: "parked: COT sent, HALTED not seen", 0xdead0002: "clock-boost disable failed",
  6770	                0xdead0003: "buffer release failed (parked)", 0xdead0004: "bus-master clear failed",
  6771	                0xdead0005: "clock-boost disable skipped: register lock unavailable",
  6772	                0xdead0006: "sysmem-flush registers not restored (parked)",
  6773	                0xdead0007: "transactions still pending after bus-master clear (parked)"}
  6774	    for v in unload:
  6775	        if v in verdicts:
  6776	            print(f"  0x{v:08x}: {verdicts[v]}")
  6777	    snap = [notes.get(0x47530030 + i) for i in range(len(SNAPSHOT))]
  6778	    if snap[0] is not None:
  6779	        print("-- R595 failure snapshot --")
  6780	        for name, v in zip(SNAPSHOT, snap):
  6781	            if v is None:
  6782	                continue
  6783	            extra = ""
  6784	            if v == 0xfffffffe and name in ("MAILBOX0", "MAILBOX1", "RISCV_CPUCTL"):
  6785	                extra = "not read (GSP target mask still held by FSP)"
  6786	            elif name == "step":
  6787	                extra = STEPS.get(v, "?")
  6788	            elif name in ("rpc.function",) or name.startswith("rx_hist"):
  6789	                extra = FUNCS.get(v, "")
  6790	            elif name == "last_rx_reject" and v:
  6791	
  6792	exec
  6793	/bin/bash -lc 'ls -l reports/*gb202*serial*; tail -12 reports/blackwell-gb202-r595-attempt-1-serial.log; cat target/vm-gb202/root/init' in /mnt/6tb/nvdriver
  6794	 succeeded in 0ms:
  6795	-rw-r--r-- 1 nobody nogroup 89867 Dec  4 13:07 reports/blackwell-gb202-oracle-serial.log
  6796	-rw-rw-r-- 1 darask darask  32399 Dec  4 11:29 reports/blackwell-gb202-r595-attempt-1-serial.log
  6797	-rw-rw-r-- 1 darask darask  42381 Dec  4 13:18 reports/blackwell-gb202-r595-attempt-2-serial.log
  6798	-rw-rw-r-- 1 darask darask  42340 Dec  4 13:26 reports/blackwell-gb202-r595-attempt-3-serial.log
  6799	-rw-rw-r-- 1 darask darask  34884 Dec  4 14:01 reports/blackwell-gb202-r595-attempt-4-serial.log
  6800	-rw-rw-r-- 1 darask darask  34884 Dec  4 14:00 reports/blackwell-gb202-r595-attempt-serial.log
  6801	-rw-rw-r-- 1 darask darask  32399 Dec  4 12:14 reports/blackwell-gb202-r595-attempt1-serial.log
  6802	[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  6803	sh: can't open /[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  6804	dev/nvidia-rs-0000:00:03.0: Input/output error
  6805	GB202_R595_OPEN_RC=1
  6806	[    0.418785] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
  6807	[    0.418788] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
  6808	[    0.463207] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
  6809	[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
  6810	[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
  6811	GB202_R595_ATTEMPT_FAIL
  6812	[    4.451633] ACPI: PM: Preparing to enter system sleep state S5
  6813	[    4.451961] reboot: Power down
  6814	#!/bin/busybox sh
  6815	/bin/busybox --install -s /bin
  6816	mount -t proc proc /proc
  6817	mount -t sysfs sysfs /sys
  6818	mount -t devtmpfs devtmpfs /dev
  6819	echo GB202_R595_ATTEMPT_START level=1
  6820	verdict=FAIL
  6821	bdf=""
  6822	for d in /sys/bus/pci/devices/*; do
  6823	    [ "$(cat $d/vendor):$(cat $d/device)" = "0x10de:0x2bb1" ] && bdf=$(basename $d) && break
  6824	done
  6825	if [ -z "$bdf" ]; then
  6826	    echo GB202_R595_NO_GPU
  6827	elif insmod /nvidia_rs.ko pci_target=$bdf gsp_abi=595 runtime_engines=0 bringup=1; then
  6828	    node=/dev/nvidia-rs-$bdf
  6829	    i=0; while [ ! -e $node ] && [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done
  6830	    if [ -c $node ]; then
  6831	        # The single first-open; its result is reported, never retried.
  6832	        timeout 120 sh -c "exec 3<$node; exec 3<&-"; rc=$?; echo GB202_R595_OPEN_RC=$rc
  6833	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
  6834	        echo GB202_R595_CONFIG_BEGIN
  6835	        if cat /sys/bus/pci/devices/$bdf/config > /tmp/config; then hexdump -C /tmp/config
  6836	        else echo GB202_R595_CONFIG_READ_FAIL; fi
  6837	        echo GB202_R595_CONFIG_END
  6838	        dmesg | grep "bringup note 4753" || true
  6839	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
  6840	        # Literal match (-F): the BDF's dots are not wildcards.
  6841	        if [ $rc -eq 0 ] && dmesg | grep -qF "$bdf: bringup note 47530001 00000003"; then
  6842	            verdict=PASS
  6843	        fi
  6844	    else
  6845	        echo GB202_R595_NO_NODE
  6846	        dmesg | grep "bringup note 4753" || true
  6847	    fi
  6848	else
  6849	    echo GB202_R595_INSMOD_FAIL
  6850	fi
  6851	echo GB202_R595_ATTEMPT_$verdict
  6852	sync
  6853	poweroff -f
  6854	
  6855	exec
  6856	/bin/bash -lc "find . -name 'run-attempt.sh' -o -name 'run_attempt.sh'" in /mnt/6tb/nvdriver
  6857	 succeeded in 0ms:
  6858	./run-attempt.sh
  6859	
  6860	exec
  6861	/bin/bash -lc 'nl -ba run-attempt.sh | tail -120' in /mnt/6tb/nvdriver
  6862	 succeeded in 0ms:
  6863	     1	#!/bin/bash
  6864	     2	cd /mnt/6tb/nvdriver
  6865	     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
  6866	     4	echo $? > target/vm-gb202/qemu.rc
  6867	
  6868	exec
  6869	/bin/bash -lc "python3 -B - <<'PY'
  6870	import contextlib, io, json, sys
  6871	from pathlib import Path
  6872	from unittest.mock import Mock, patch
  6873	sys.path.insert(0,'tools/blackwell')
  6874	import test_vfio_score as t, vfio_gb202_plan as s
  6875	def score(log, rc='0'):
  6876	    lp, rp = Mock(spec=Path), Mock(spec=Path)
  6877	    lp.is_file.return_value=True
  6878	    lp.read_text.return_value=log
  6879	    rp.read_text.return_value=rc
  6880	    out=io.StringIO()
  6881	    with contextlib.redirect_stdout(out):
  6882	        s.score(lp,rp)
  6883	    return json.loads(out.getvalue())['verdict']
  6884	with patch.object(t, 'verdict', score), contextlib.redirect_stdout(io.StringIO()) as cap:
  6885	    res=t.main()
  6886	print('checked fixtures:',len(cap.getvalue().splitlines()),'suite result:',res)
  6887	base=t.PASS_LOG.read_text().replace('\\r','')
  6888	first=Path('reports/blackwell-gb202-r595-attempt-1-serial.log').read_text()
  6889	for mode, log in [('legacy',base),('boundary',t.boundary_case(base,False))]:
  6890	    start=log.index('GB202_R595_CONFIG_BEGIN\\n')+len('GB202_R595_CONFIG_BEGIN\\n')
  6891	    end=log.index('GB202_R595_CONFIG_END\\n')
  6892	    post=log.index('GB202_R595_ATTEMPT_PASS')+len('GB202_R595_ATTEMPT_PASS')
  6893	    at=log.rindex('[    4.936387]')
  6894	    loc=log.rindex('[    4.936218]')
  6895	    pref='[    4.936300] nvidia_rs 0000:00:03.0: '
  6896	    cases={
  6897	       'truncated at PASS':log[:post],
  6898	       'hexdump error only':log[:start]+'hexdump: /tmp/config: Input/output error\\n'+log[end:],
  6899	       'empty config':log[:start]+log[end:],
  6900	       'oops after PASS':log[:post]+'\\n[    4.948000] Oops: 0000 [#1] SMP\\n'+log[post:],
  6901	       'stale appended early boot':log+first.splitlines(keepends=True)[0],
  6902	       'torn teardown note': log[:at]+pref+'bringup no\\nte 47530005 dead0002\\n'+log[at:],
  6903	       'superseded unload status':log[:loc]+'[    4.936200] nvidia_rs 0000:00:03.0: bringup note 47530005 80000040\\n'+log[loc:],
  6904	    }
  6905	    print(mode, {k:score(v) for k,v in cases.items()})
  6906	PY" in /mnt/6tb/nvdriver
  6907	 succeeded in 0ms:
  6908	checked fixtures: 34 suite result: 0
  6909	legacy {'truncated at PASS': 'PASS', 'hexdump error only': 'PASS', 'empty config': 'PASS', 'oops after PASS': 'PASS', 'stale appended early boot': 'PASS', 'torn teardown note': 'PASS', 'superseded unload status': 'PASS'}
  6910	boundary {'truncated at PASS': 'PASS', 'hexdump error only': 'PASS', 'empty config': 'PASS', 'oops after PASS': 'PASS', 'stale appended early boot': 'PASS', 'torn teardown note': 'PASS', 'superseded unload status': 'PASS'}
  6911	
  6912	codex
  6913	All 34 fixtures passed in memory. Both modes also returned PASS when the capture ended at the guest PASS marker and when the config block contained only a `hexdump` error. I’ll check which remaining cases the guest and driver can actually produce.
  6914	exec
  6915	/bin/bash -lc "python3 -B - <<'PY'
  6916	import sys,contextlib,io,json
  6917	from pathlib import Path
  6918	from unittest.mock import Mock
  6919	sys.path.insert(0,'tools/blackwell')
  6920	import test_vfio_score as t, vfio_gb202_plan as s
  6921	base=t.PASS_LOG.read_text()
  6922	pair=t.boundary_case(base,False)
  6923	# dmesg -n 1 on this archive: no live module printk between START and open.
  6924	start=pair.index('\\n',pair.index('GB202_R595_MODULE_SHA256='))+1
  6925	end=pair.index('RC=0\\n',pair.index('GB202_R595_OPEN_'))+len('RC=0\\n')
  6926	pair=pair[:start]+'GB202_R595_OPEN_RC=0\\n'+pair[end:]
  6927	ins=pair.rindex('[    4.936387]')
  6928	prefix='[    4.936300] nvidia_rs 0000:00:03.0: bringup '
  6929	suffix='note 47530005 dead0002\\n'
  6930	oldboot=Path('reports/blackwell-gb202-r595-attempt-1-serial.log').read_text().split('Run /init as init process')[0]
  6931	for label,log in [('control',pair),('clean teardown error',pair[:ins]+prefix+suffix+pair[ins:]),('interrupted replay',pair[:ins]+prefix+'[    4.943000] console output\\n'+suffix+pair[ins:]),('one-byte loss',pair[:ins]+prefix+suffix[1:]+pair[ins:]),('previous run + partial new boot',pair+oldboot)]:
  6932	    lp=Mock(); lp.read_text.return_value=log; rp=Mock();rp.read_text.return_value='0'
  6933	    with contextlib.redirect_stdout(io.StringIO()) as out: s.score(lp,rp)
  6934	    print(label,json.loads(out.getvalue())['verdict'])
  6935	PY" in /mnt/6tb/nvdriver
  6936	 succeeded in 0ms:
  6937	control PASS
  6938	clean teardown error FAIL
  6939	interrupted replay PASS
  6940	one-byte loss PASS
  6941	previous run + partial new boot PASS
  6942	
  6943	codex
  6944	| Severity | Finding | Evidence (file:line) | Fix |
  6945	|---|---|---|---|
  6946	| High | Both modes returned PASS with the log cut immediately after `ATTEMPT_PASS`. `/init` still had to sync and power off, and a reused `qemu.rc` can still contain the previous run’s `0`. | [Guest shutdown:81](tools/blackwell/build_gb202_initramfs.sh:81) · [RC writer:4](run-attempt.sh:4) · [Scorer:400](tools/blackwell/vfio_gb202_plan.py:400) | Require positive shutdown evidence after PASS and publish the serial log and exit status together after QEMU exits. |
  6947	| High | Both modes accepted a complete passing capture followed by a real second boot truncated before `/init`. The old attempt supplied every required marker while the newer boot supplied none. | [Boot identification:305](tools/blackwell/vfio_gb202_plan.py:305) · [Captured boot banner:1](reports/blackwell-gb202-r595-attempt-1-serial.log:1) | Reject a second boot banner anywhere in the capture. Use a unique log and status path per launch. |
  6948	| High | Boundary mode rejected an intact `47530005 dead0002` but passed when console output split `bringup note` in its replay. This clock-boost cleanup failure can coexist with stage 3 and exit 0, and the newer guest suppresses the live copy. | [Driver failure:3101](src/nvidia/kernel/gsp_bringup.rs:3101) · [Console suppression:43](tools/blackwell/build_gb202_initramfs.sh:43) · [Literal substring check:246](tools/blackwell/vfio_gb202_plan.py:246) | Delimit the filtered replay and reject unrecognized lines inside it, including partial records. |
  6949	| High | Both modes accepted an explicit kernel `Oops:` after `ATTEMPT_PASS`, followed by power-down. A fault in a kernel worker can leave `/init` able to finish. | [Panic check:244](tools/blackwell/vfio_gb202_plan.py:244) · [Guest replay filter:68](tools/blackwell/build_gb202_initramfs.sh:68) | Reject kernel oops records through shutdown and include them in the guest replay when console logging is suppressed. |
  6950	| Medium | Both modes passed an empty config block and one containing only a `hexdump` I/O error. `/init` checks `cat` but emits `CONFIG_END` even if `hexdump` fails. | [Guest config dump:65](tools/blackwell/build_gb202_initramfs.sh:65) · [Marker-order check:313](tools/blackwell/vfio_gb202_plan.py:313) | Check `hexdump`’s exit status and require a complete dump with the GPU ID and final byte count. |
  6951	| Info | A fabricated single-open replay can overwrite a failed unload status with a later zero. The driver’s actual error path exits before stage 3. | [Last value wins:368](tools/blackwell/vfio_gb202_plan.py:368) · [Driver error propagation:3066](src/nvidia/kernel/gsp_bringup.rs:3066) | Optional hardening would reject contradictory status records. |
  6952	
  6953	OPEN
  6954	tokens used
  6955	49,121
  6956	| Severity | Finding | Evidence (file:line) | Fix |
  6957	|---|---|---|---|
  6958	| High | Both modes returned PASS with the log cut immediately after `ATTEMPT_PASS`. `/init` still had to sync and power off, and a reused `qemu.rc` can still contain the previous run’s `0`. | [Guest shutdown:81](tools/blackwell/build_gb202_initramfs.sh:81) · [RC writer:4](run-attempt.sh:4) · [Scorer:400](tools/blackwell/vfio_gb202_plan.py:400) | Require positive shutdown evidence after PASS and publish the serial log and exit status together after QEMU exits. |
  6959	| High | Both modes accepted a complete passing capture followed by a real second boot truncated before `/init`. The old attempt supplied every required marker while the newer boot supplied none. | [Boot identification:305](tools/blackwell/vfio_gb202_plan.py:305) · [Captured boot banner:1](reports/blackwell-gb202-r595-attempt-1-serial.log:1) | Reject a second boot banner anywhere in the capture. Use a unique log and status path per launch. |
  6960	| High | Boundary mode rejected an intact `47530005 dead0002` but passed when console output split `bringup note` in its replay. This clock-boost cleanup failure can coexist with stage 3 and exit 0, and the newer guest suppresses the live copy. | [Driver failure:3101](src/nvidia/kernel/gsp_bringup.rs:3101) · [Console suppression:43](tools/blackwell/build_gb202_initramfs.sh:43) · [Literal substring check:246](tools/blackwell/vfio_gb202_plan.py:246) | Delimit the filtered replay and reject unrecognized lines inside it, including partial records. |
  6961	| High | Both modes accepted an explicit kernel `Oops:` after `ATTEMPT_PASS`, followed by power-down. A fault in a kernel worker can leave `/init` able to finish. | [Panic check:244](tools/blackwell/vfio_gb202_plan.py:244) · [Guest replay filter:68](tools/blackwell/build_gb202_initramfs.sh:68) | Reject kernel oops records through shutdown and include them in the guest replay when console logging is suppressed. |
  6962	| Medium | Both modes passed an empty config block and one containing only a `hexdump` I/O error. `/init` checks `cat` but emits `CONFIG_END` even if `hexdump` fails. | [Guest config dump:65](tools/blackwell/build_gb202_initramfs.sh:65) · [Marker-order check:313](tools/blackwell/vfio_gb202_plan.py:313) | Check `hexdump`’s exit status and require a complete dump with the GPU ID and final byte count. |
  6963	| Info | A fabricated single-open replay can overwrite a failed unload status with a later zero. The driver’s actual error path exits before stage 3. | [Last value wins:368](tools/blackwell/vfio_gb202_plan.py:368) · [Driver error propagation:3066](src/nvidia/kernel/gsp_bringup.rs:3066) | Optional hardening would reject contradictory status records. |
  6964	
  6965	OPEN

exec
/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba tools/blackwell/vfio_gb202_plan.py' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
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
    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config && hexdump -C /tmp/config; then :
    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
    67	        echo GB202_R595_CONFIG_END
    68	        echo GB202_R595_REPLAY_BEGIN
    69	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753|Oops|BUG:|Kernel panic|Call Trace" || true
    70	        echo GB202_R595_REPLAY_END
    71	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    72	        # Literal match (-F): the BDF's dots are not wildcards.
    73	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
    74	            verdict=PASS
    75	        fi
    76	    else
    77	        echo GB202_R595_NO_NODE
    78	        echo GB202_R595_REPLAY_BEGIN
    79	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753|Oops|BUG:|Kernel panic|Call Trace" || true
    80	        echo GB202_R595_REPLAY_END
    81	    fi
    82	else
    83	    echo GB202_R595_INSMOD_FAIL
    84	fi
    85	echo GB202_R595_ATTEMPT_\$verdict
    86	# Anything the kernel reported after the verdict (the console only shows emergencies).
    87	echo GB202_R595_FINAL_BEGIN
    88	dmesg | grep -E "Oops|BUG:|Kernel panic|Call Trace" || true
    89	echo GB202_R595_FINAL_END
    90	sync
    91	poweroff -f
    92	INIT
    93	chmod +x "$FS/init"
    94	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
    95	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
    96	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
    97	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
    98	gzip -t "$OUT/initramfs.cpio.gz.tmp"
    99	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
   100	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
   101	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
   102	echo "${GATE:-0}" > "$OUT/gate"
   103	echo "$LEVEL" > "$OUT/level"
   104	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
   105	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
   106	# tracked copy in reports/ is restored afterwards (the gate owns that file).
   107	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
   108	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
   109	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
   110	    # there (committed or locally edited) and put it back afterwards.
   111	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
   112	    SAVED="$OUT/report.saved"
   113	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
   114	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
   115	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
   116	        cp "$REPORT" "$OUT/audit-report.json"
   117	    fi
   118	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
   119	fi
   120	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
   121	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"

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
   207	                       r"OPEN_RC=\d+|ATTEMPT_PASS|ATTEMPT_FAIL|CONFIG_BEGIN|CONFIG_END|"
   208	                       r"CONFIG_READ_FAIL|NO_GPU|NO_NODE|INSMOD_FAIL|REPLAY_BEGIN|REPLAY_END|"
   209	                       r"FINAL_BEGIN|FINAL_END)", re.ASCII)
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
   243	    # Fail closed on guest-side failure signs anywhere in the log (Codex round 38).
   244	    for n, l in enumerate(out):
   245	        if any(k in l for k in ("Kernel panic", "Oops", "BUG:", "Call Trace")):
   246	            problems.append(f"line {n + 1}: guest kernel fault {l[:60]!r}")
   247	        if "bringup note 4753" in l and not NOTE_RE.fullmatch(l):
   248	            problems.append(f"line {n + 1}: unresolved bring-up note {l[:80]!r}")
   249	        if l == "GB202_R595_CONFIG_READ_FAIL":
   250	            problems.append("guest could not read config space after the open")
   251	
   252	    def where(prefix: str) -> list[int]:
   253	        return [n for n, l in marks if l.startswith(prefix)]
   254	    starts, opens = where("GB202_R595_ATTEMPT_START"), where("GB202_R595_OPEN_RC=")
   255	    passes, fails = where("GB202_R595_ATTEMPT_PASS"), where("GB202_R595_ATTEMPT_FAIL")
   256	    # Branches of /init that end the attempt without a pass.
   257	    for term in ("GB202_R595_NO_GPU", "GB202_R595_NO_NODE", "GB202_R595_INSMOD_FAIL"):
   258	        if where(term):
   259	            problems.append(f"guest reported {term}")
   260	    digests = where("GB202_R595_MODULE_SHA256=")
   261	    if len(starts) != 1 or len(opens) != 1 or len(passes) != 1 or fails:
   262	        problems.append(f"markers: {len(starts)} START, {len(opens)} OPEN_RC, "
   263	                        f"{len(passes)} PASS, {len(fails)} FAIL (expected 1, 1, 1, 0)")
   264	    elif not starts[0] < opens[0] < passes[0]:
   265	        problems.append("START, open result and PASS are not in that order")
   266	    elif out[opens[0]] != "GB202_R595_OPEN_RC=0":
   267	        problems.append(f"open result {out[opens[0]]!r}")
   268	    digest_checked = False
   269	    if digests:
   270	        want_ko = rd(ROOT / "target/vm-gb202/module.sha256")
   271	        if len(digests) != 1 or not starts or not starts[0] < digests[0] < (opens or [0])[0]:
   272	            problems.append("module digest marker missing order or repeated")
   273	        elif out[digests[0]].split("=", 1)[1] != want_ko:
   274	            problems.append("guest loaded a module other than the archived one")
   275	        else:
   276	            digest_checked = True
   277	    # Stage evidence, by log position (Codex rounds 33-36). Windows: live = (START, OPEN_RC),
   278	    # replay = (last CONFIG_END, PASS); OPEN_RC < last CONFIG_END < PASS keeps them disjoint.
   279	    BND = re.compile(r"\[\s*([0-9]+\.[0-9]+)\] nvrs-attempt-boundary", re.ASCII)
   280	    bnds = [n for n, l in enumerate(out) if BND.fullmatch(l)]
   281	    if any("nvrs-attempt-boundary" in l and not BND.fullmatch(l) for l in out):
   282	        problems.append("malformed attempt boundary record")
   283	    # Archives that print the module digest also write the boundary: both or neither.
   284	    if digests and not bnds:
   285	        problems.append("newer archive (module digest present) without an attempt boundary")
   286	    if bnds and len(digests) != 1:
   287	        problems.append("attempt boundary present without exactly one module digest")
   288	    ces, cbs = where("GB202_R595_CONFIG_END"), where("GB202_R595_CONFIG_BEGIN")
   289	    # The GPU this guest enumerated as 10de:2bb1: stage evidence must name it.
   290	    pre = "\n".join(out[:starts[0]] if len(starts) == 1 else [])
   291	    enum = re.findall(r"^\[\s*[0-9.]+\] pci ([0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\.[0-7]): "
   292	                      r"\[([0-9a-f]{4}:[0-9a-f]{4})\] ", pre, re.M | re.ASCII)
   293	    gpus = {b for b, i in enum if i == "10de:2bb1"}
   294	    if any(b in gpus and i != "10de:2bb1" for b, i in enum):
   295	        problems.append("conflicting device IDs for the GPU's BDF")
   296	    if len(gpus) != 1:
   297	        problems.append(f"guest enumerated {len(gpus)} 10de:2bb1 functions (expected 1)")
   298	    gpu = next(iter(gpus)) if len(gpus) == 1 else None
   299	    # The driver's own verdict: a teardown failure or a non-zero exit fails the attempt.
   300	    for m in map(NOTE_RE.fullmatch, out):
   301	        if m and m.group(2) == "47530005" and m.group(3).startswith("dead"):
   302	            problems.append(f"teardown verdict {m.group(3)}")
   303	        if m and m.group(2) == "47530007" and m.group(3) != "00000000":
   304	            problems.append(f"boot exit {m.group(3)}")
   305	    # Lower bound for this attempt's kernel records: when /init started.
   306	    init_ts = [float(m.group(1)) for m in
   307	               (re.fullmatch(r"\[\s*([0-9]+\.[0-9]+)\] Run /init as init process", l, re.ASCII)
   308	                for l in out) if m]
   309	    if len(init_ts) != 1:
   310	        problems.append(f"{len(init_ts)} '/init' start records (expected 1)")
   311	    t_init = init_ts[0] if len(init_ts) == 1 else float("inf")
   312	    if len(starts) == 1 and len(opens) == 1 and len(passes) == 1:
   313	        S0, O0, P0 = starts[0], opens[0], passes[0]
   314	        if not (S0 < O0 < P0) or len(ces) != 1 or len(cbs) != 1 or \
   315	                not O0 < cbs[0] < ces[0] < P0:
   316	            problems.append("no single START < OPEN_RC < CONFIG_BEGIN < CONFIG_END < PASS order")
   317	        else:
   318	            C0 = ces[0]
   319	
   320	            def ts(m):
   321	                return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
   322	
   323	            def bdf_ok(b):
   324	                dev, fn = b.split(":")[2].split(".")
   325	                return int(dev, 16) < 32
   326	
   327	            def stages(lo, hi):
   328	                """(position, match) of the stage-2/3 nvidia_rs records strictly inside."""
   329	                got = {}
   330	                for n in range(lo + 1, hi):
   331	                    m = NOTE_RE.fullmatch(out[n])
   332	                    if m and m.group(2) == "47530001" and m.group(3) in ("00000002", "00000003"):
   333	                        got.setdefault(m.group(3), []).append((n, m))
   334	                return got
   335	
   336	            def ordered(got, after_ts=None):
   337	                """Exactly one stage 2 and one stage 3, same valid BDF, 2 before 3 by position
   338	                and by timestamp (and after `after_ts`)."""
   339	                s2, s3 = got.get("00000002", []), got.get("00000003", [])
   340	                if len(s2) != 1 or len(s3) != 1:
   341	                    return None
   342	                (n2, m2), (n3, m3) = s2[0], s3[0]
   343	                if not (n2 < n3 and ts(m2) < ts(m3) and m2.group(1) == m3.group(1)
   344	                        and bdf_ok(m2.group(1)) and m2.group(1) == gpu):
   345	                    return None
   346	                if after_ts is not None and not ts(m2) > after_ts:
   347	                    return None
   348	                if not ts(m2) > t_init:
   349	                    return None
   350	                return (m2.group(0), m3.group(0))
   351	
   352	            def key(r):
   353	                m = NOTE_RE.fullmatch(r)
   354	                return (ts(m), m.group(1), m.group(2), m.group(3))
   355	
   356	            def success_after(lo, hi, n2, n3):
   357	                """In (lo, hi): the GPU's unload status 0 and HALTED set after stage 2 (the
   358	                driver emits them just before stage 3), exit 0 after stage 3, and no
   359	                post-init error note anywhere in the window."""
   360	                want = {"47530005": None, "47530006": None, "47530007": None}
   361	                for n in range(lo + 1, hi):
   362	                    m = NOTE_RE.fullmatch(out[n])
   363	                    if not m or m.group(1) != gpu:
   364	                        continue
   365	                    if m.group(2) == "47530022":
   366	                        return False
   367	                    after = n > n3 if m.group(2) == "47530007" else n > n2
   368	                    if after and m.group(2) in want:
   369	                        want[m.group(2)] = int(m.group(3), 16)
   370	                return (want["47530005"] == 0 and want["47530006"] is not None
   371	                        and want["47530006"] & 1 == 1 and want["47530007"] == 0)
   372	            replay = stages(C0, P0)
   373	            if bnds:
   374	                # Newer archives: exactly one boundary in the whole log, in the replay window,
   375	                # and both stage records after it there.
   376	                if len(bnds) != 1 or not C0 < bnds[0] < P0:
   377	                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
   378	                else:
   379	                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
   380	                    got = stages(bnds[0], P0)
   381	                    if ordered(got, t0) is None:
   382	                        problems.append("no stage 2 then stage 3 after the attempt boundary")
   383	                    elif not t0 > t_init:
   384	                        problems.append("attempt boundary older than /init")
   385	                    elif not success_after(bnds[0], P0, got["00000002"][0][0],
   386	                                           got["00000003"][0][0]):
   387	                        problems.append("replay lacks unload 0, HALTED and exit 0 after stage 3 "
   388	                                        "(or has a post-init error)")
   389	            else:
   390	                # Legacy (attempt 4): the identical ordered pair live and in the replay.
   391	                live = ordered(stages(S0, O0))
   392	                before = {key(l) for l in out[:S0] if NOTE_RE.fullmatch(l)}
   393	                rep_pair = ordered(replay)
   394	                if live is None or rep_pair is None or \
   395	                        [key(r) for r in rep_pair] != [key(r) for r in live] or \
   396	                        any(key(r) in before for r in live) or \
   397	                        not success_after(C0, P0, replay["00000002"][0][0],
   398	                                          replay["00000003"][0][0]):
   399	                    problems.append("legacy log: stage 2/3 not both live and replayed identically, "
   400	                                    "new to this attempt, and followed by unload 0, HALTED, exit 0")
   401	    # One boot, cleanly powered off after the verdict (a cut log or a second boot fails).
   402	    boots = sum(1 for l in out if re.search(r"\] Linux version ", l))
   403	    if boots != 1:
   404	        problems.append(f"{boots} guest boot banner(s) (expected 1)")
   405	    offs = [n for n, l in enumerate(out) if re.fullmatch(r"\[\s*[0-9.]+\] reboot: Power down", l)]
   406	    if not (len(passes) == 1 and offs and offs[-1] > passes[0]):
   407	        problems.append("no 'reboot: Power down' after the verdict (log cut short?)")
   408	    # The exit status must not predate the log it scores (a reused path).
   409	    try:
   410	        if rc_file.stat().st_mtime + 1 < log.stat().st_mtime:
   411	            problems.append("QEMU exit status is older than the serial log")
   412	    except OSError:
   413	        problems.append("QEMU exit status or log unreadable")
   414	    # Config dump: the GPU's ID at offset 0 and the full 256 bytes.
   415	    if len(cbs) == 1 and len(ces) == 1 and cbs[0] < ces[0]:
   416	        blk = out[cbs[0] + 1:ces[0]]
   417	        if not (blk and blk[0].startswith("00000000  de 10 b1 2b") and "00000100" in blk):
   418	            problems.append("config dump incomplete (no 10de:2bb1 at 0 or not 256 bytes)")
   419	    # Newer archives delimit the replay: every line inside must be a complete record.
   420	    rb, re_ = where("GB202_R595_REPLAY_BEGIN"), where("GB202_R595_REPLAY_END")
   421	    if digests and not (rb and re_):
   422	        problems.append("newer archive without a delimited replay")
   423	    for b, e in zip(rb, re_):
   424	        for n in range(b + 1, e):
   425	            if not (NOTE_RE.fullmatch(out[n]) or BND.fullmatch(out[n])):
   426	                problems.append(f"line {n + 1}: unrecognized record inside the replay")
   427	    rc = rd(rc_file)
   428	    if rc != "0":
   429	        problems.append(f"QEMU rc {rc}")
   430	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
   431	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
   432	                      "module_digest_checked": digest_checked, "problems": problems,
   433	                      "notes": notes_all}, indent=2))
   434	    return 1 if problems else 0
   435	
   436	
   437	def main() -> int:
   438	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   439	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   440	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   441	    ap.add_argument("--gpu", default=GPU)
   442	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   443	    ap.add_argument("--json", action="store_true")
   444	    a = ap.parse_args()
   445	    if not 1 <= a.level <= 8:
   446	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   447	    pf = preflight(a.gpu)
   448	    # The archived /init decides the level the guest will use.
   449	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   450	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   451	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   452	    if a.json:
   453	        print(json.dumps(out, indent=2))
   454	    else:
   455	        print(json.dumps(pf, indent=2))
   456	        print("\n".join(out["plan"]))
   457	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   458	    return 0 if out["ready"] else 1
   459	
   460	
   461	if __name__ == "__main__":
   462	    raise SystemExit(main())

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
    58	    bnd = "[    0.445000] nvrs-attempt-boundary"
    59	    # Newer archives print the loaded module's digest right after START.
    60	    digest = (ROOT / "target/vm-gb202/module.sha256").read_text().strip()
    61	    k = lines.index("GB202_R595_ATTEMPT_START level=1")
    62	    lines.insert(k + 1, "GB202_R595_MODULE_SHA256=" + digest)
    63	    ce += 1
    64	    if stage2_before:
    65	        # Stage 2 replayed before the boundary (and with an older timestamp).
    66	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
    67	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
    68	        lines.insert(ce + 2, bnd)
    69	    else:
    70	        lines.insert(ce + 1, bnd)
    71	    # Newer archives delimit the replay.
    72	    lines.insert(ce + 1, "GB202_R595_REPLAY_BEGIN")
    73	    p = lines.index("GB202_R595_ATTEMPT_PASS")
    74	    lines.insert(p, "GB202_R595_REPLAY_END")
    75	    return "\n".join(lines)
    76	
    77	
    78	def _drop_config_body(lines):
    79	    cb = lines.index("GB202_R595_CONFIG_BEGIN")
    80	    ce = lines.index("GB202_R595_CONFIG_END")
    81	    return lines[:cb + 1] + lines[ce:]
    82	
    83	
    84	def _ce(lines):
    85	    return max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
    86	
    87	
    88	def boundary_live_only(base: str) -> str:
    89	    lines = base.split("\n")
    90	    ce = _ce(lines)
    91	    lines = [l for k, l in enumerate(lines)
    92	             if not (k > ce and l.endswith(("47530001 00000002", "47530001 00000003")))]
    93	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
    94	    lines.insert(start + 1, "[    0.440000] nvrs-attempt-boundary")
    95	    return "\n".join(lines)
    96	
    97	
    98	def legacy_single_copy(base: str) -> str:
    99	    lines = base.split("\n")
   100	    ce = _ce(lines)
   101	    cb = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_BEGIN")
   102	    block = lines[cb:ce + 1]
   103	    rest = lines[:cb] + lines[ce + 1:]
   104	    rest = [l for k, l in enumerate(rest)
   105	            if not (k >= cb and l.endswith(("47530001 00000002", "47530001 00000003")))]
   106	    start = rest.index("GB202_R595_ATTEMPT_START level=1")
   107	    return "\n".join(rest[:start + 1] + block + rest[start + 1:])
   108	
   109	
   110	def reverse_replay(base: str) -> str:
   111	    lines = base.split("\n")
   112	    ce = _ce(lines)
   113	    k2 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000002"))
   114	    k3 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000003"))
   115	    lines[k2], lines[k3] = lines[k3], lines[k2]
   116	    return "\n".join(lines)
   117	
   118	
   119	def main() -> int:
   120	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
   121	    assert base.count(SPLIT) == 1
   122	    cases = {
   123	        "attempt 4 as captured": (base, "PASS"),
   124	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
   125	        "FAIL appended to the splitting printk": (
   126	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   127	        "FAIL behind a stray prefix": (
   128	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   129	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
   130	            "FAIL"),
   131	        "second open result split after GB202_": (
   132	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   133	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   134	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   135	        "open and PASS before START": (
   136	            base.replace("GB202_R595_ATTEMPT_START level=1",
   137	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
   138	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
   139	        "stage notes quoted by another driver": (
   140	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
   141	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
   142	            "FAIL"),
   143	        "contradictory module digests": (
   144	            base.replace("GB202_R595_ATTEMPT_START level=1",
   145	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
   146	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
   147	        "FAIL split after G": (
   148	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
   149	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   150	        "FAIL split after GB20": (
   151	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
   152	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
   153	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   154	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   155	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   156	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   157	        "stage records moved before START (replay only after)": (
   158	            stale_stages(base), "FAIL"),
   159	        "full-width domain digits in the BDF": (
   160	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
   161	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
   162	        "live stages before START, replay duplicated after CONFIG_END": (
   163	            dup_replay(base), "FAIL"),
   164	        "boundary-mode: stage 2 before the kernel-log boundary": (
   165	            boundary_case(base, stage2_before=True), "FAIL"),
   166	        "boundary-mode: both stages after the kernel-log boundary": (
   167	            boundary_case(base, stage2_before=False), "PASS"),
   168	        "boundary-mode: boundary and stages only before OPEN_RC": (
   169	            boundary_live_only(base), "FAIL"),
   170	        "legacy: config moved before the live stages, replay deleted": (
   171	            legacy_single_copy(base), "FAIL"),
   172	        "boundary-mode: second boundary before START": (
   173	            "[    0.100000] nvrs-attempt-boundary\n" + boundary_case(base, stage2_before=False), "FAIL"),
   174	        "legacy: replay reversed (stage 3 before stage 2)": (reverse_replay(base), "FAIL"),
   175	        "teardown -EIO in the exit note": (
   176	            base.replace("bringup note 47530007 00000000", "bringup note 47530007 00060005"), "FAIL"),
   177	        "stages attributed to the audio function": (
   178	            base.replace("0000:00:03.0: bringup note 47530001", "0000:00:04.0: bringup note 47530001"),
   179	            "FAIL"),
   180	        "malformed boundary selects legacy": (
   181	            boundary_case(base, stage2_before=False).replace(
   182	                "nvrs-attempt-boundary", "nvrs-attempt-boundary [truncated]"), "FAIL"),
   183	        "legacy pair already present before START": (
   184	            base.replace("GB202_R595_ATTEMPT_START level=1",
   185	                         "[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002\n"
   186	                         "GB202_R595_ATTEMPT_START level=1", 1), "FAIL"),
   187	        "stray CONFIG_END before the real config block": (
   188	            base.replace("GB202_R595_CONFIG_BEGIN", "GB202_R595_CONFIG_END\nGB202_R595_CONFIG_BEGIN", 1),
   189	            "FAIL"),
   190	        "unload status non-zero": (
   191	            base.replace("bringup note 47530005 00000000", "bringup note 47530005 80000040"), "FAIL"),
   192	        "HALTED clear": (
   193	            base.replace("bringup note 47530006 00000003", "bringup note 47530006 00000002"), "FAIL"),
   194	        "post-init error note present": (
   195	            base.replace("bringup note 47530021 c2000006",
   196	                         "bringup note 47530021 c2000006\n[    4.762720] nvidia_rs 0000:00:03.0: "
   197	                         "bringup note 47530022 00000040"), "FAIL"),
   198	        "interleaved park note from attempt 1": (
   199	            base.replace("GB202_R595_ATTEMPT_PASS\n", "nvidia-rs-0000:00:03.0: Input/output error"
   200	                         "vidia_rs 0000:00:03.0: bringup note 47530005 dead0001\n"
   201	                         "GB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   202	        "guest kernel panic after PASS": (
   203	            base + "\n[    5.000000] Kernel panic - not syncing: test\n", "FAIL"),
   204	        "config read failure": (
   205	            base.replace("GB202_R595_CONFIG_BEGIN\n", "GB202_R595_CONFIG_BEGIN\nGB202_R595_CONFIG_READ_FAIL\n"),
   206	            "FAIL"),
   207	        "boundary-mode: module digest deleted": (
   208	            "\n".join(l for l in boundary_case(base, stage2_before=False).split("\n")
   209	                      if not l.startswith("GB202_R595_MODULE_SHA256=")), "FAIL"),
   210	        "GPU BDF enumerated as the audio function before START": (
   211	            base.replace("pci 0000:00:03.0: [10de:2bb1]", "pci 0000:00:03.0: [10de:22e8]", 1), "FAIL"),
   212	        "log cut right after PASS": (
   213	            base[:base.index("GB202_R595_ATTEMPT_PASS") + len("GB202_R595_ATTEMPT_PASS\n")], "FAIL"),
   214	        "second boot appended": (
   215	            base + "\n[    0.000000] Linux version 7.0.0-44-generic (test)\n", "FAIL"),
   216	        "kernel Oops after PASS": (
   217	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\n[    4.94] Oops: 0000 [#1]\n"),
   218	            "FAIL"),
   219	        "empty config block": (
   220	            "\n".join(_drop_config_body(base.split("\n"))), "FAIL"),
   221	        "boundary-mode: split note inside the delimited replay": (
   222	            boundary_case(base, stage2_before=False).replace(
   223	                "GB202_R595_REPLAY_BEGIN", "GB202_R595_REPLAY_BEGIN\n[    4.0] nvidia_rs 0000:00:03.0: bringup", 1),
   224	            "FAIL"),
   225	    }
   226	    bad = 0
   227	    for name, case in cases.items():
   228	        text, want = case[0], case[1]
   229	        got = verdict(text, case[2] if len(case) > 2 else "0")
   230	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
   231	        bad += got != want
   232	    return 1 if bad else 0
   233	
   234	
   235	if __name__ == "__main__":
   236	    sys.exit(main())

exec
/bin/bash -lc "nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '318,495p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   318	            C0 = ces[0]
   319	
   320	            def ts(m):
   321	                return float(re.match(r"\[\s*([0-9.]+)\]", m.group(0)).group(1))
   322	
   323	            def bdf_ok(b):
   324	                dev, fn = b.split(":")[2].split(".")
   325	                return int(dev, 16) < 32
   326	
   327	            def stages(lo, hi):
   328	                """(position, match) of the stage-2/3 nvidia_rs records strictly inside."""
   329	                got = {}
   330	                for n in range(lo + 1, hi):
   331	                    m = NOTE_RE.fullmatch(out[n])
   332	                    if m and m.group(2) == "47530001" and m.group(3) in ("00000002", "00000003"):
   333	                        got.setdefault(m.group(3), []).append((n, m))
   334	                return got
   335	
   336	            def ordered(got, after_ts=None):
   337	                """Exactly one stage 2 and one stage 3, same valid BDF, 2 before 3 by position
   338	                and by timestamp (and after `after_ts`)."""
   339	                s2, s3 = got.get("00000002", []), got.get("00000003", [])
   340	                if len(s2) != 1 or len(s3) != 1:
   341	                    return None
   342	                (n2, m2), (n3, m3) = s2[0], s3[0]
   343	                if not (n2 < n3 and ts(m2) < ts(m3) and m2.group(1) == m3.group(1)
   344	                        and bdf_ok(m2.group(1)) and m2.group(1) == gpu):
   345	                    return None
   346	                if after_ts is not None and not ts(m2) > after_ts:
   347	                    return None
   348	                if not ts(m2) > t_init:
   349	                    return None
   350	                return (m2.group(0), m3.group(0))
   351	
   352	            def key(r):
   353	                m = NOTE_RE.fullmatch(r)
   354	                return (ts(m), m.group(1), m.group(2), m.group(3))
   355	
   356	            def success_after(lo, hi, n2, n3):
   357	                """In (lo, hi): the GPU's unload status 0 and HALTED set after stage 2 (the
   358	                driver emits them just before stage 3), exit 0 after stage 3, and no
   359	                post-init error note anywhere in the window."""
   360	                want = {"47530005": None, "47530006": None, "47530007": None}
   361	                for n in range(lo + 1, hi):
   362	                    m = NOTE_RE.fullmatch(out[n])
   363	                    if not m or m.group(1) != gpu:
   364	                        continue
   365	                    if m.group(2) == "47530022":
   366	                        return False
   367	                    after = n > n3 if m.group(2) == "47530007" else n > n2
   368	                    if after and m.group(2) in want:
   369	                        want[m.group(2)] = int(m.group(3), 16)
   370	                return (want["47530005"] == 0 and want["47530006"] is not None
   371	                        and want["47530006"] & 1 == 1 and want["47530007"] == 0)
   372	            replay = stages(C0, P0)
   373	            if bnds:
   374	                # Newer archives: exactly one boundary in the whole log, in the replay window,
   375	                # and both stage records after it there.
   376	                if len(bnds) != 1 or not C0 < bnds[0] < P0:
   377	                    problems.append(f"{len(bnds)} attempt boundary record(s), or not in the replay")
   378	                else:
   379	                    t0 = float(BND.fullmatch(out[bnds[0]]).group(1))
   380	                    got = stages(bnds[0], P0)
   381	                    if ordered(got, t0) is None:
   382	                        problems.append("no stage 2 then stage 3 after the attempt boundary")
   383	                    elif not t0 > t_init:
   384	                        problems.append("attempt boundary older than /init")
   385	                    elif not success_after(bnds[0], P0, got["00000002"][0][0],
   386	                                           got["00000003"][0][0]):
   387	                        problems.append("replay lacks unload 0, HALTED and exit 0 after stage 3 "
   388	                                        "(or has a post-init error)")
   389	            else:
   390	                # Legacy (attempt 4): the identical ordered pair live and in the replay.
   391	                live = ordered(stages(S0, O0))
   392	                before = {key(l) for l in out[:S0] if NOTE_RE.fullmatch(l)}
   393	                rep_pair = ordered(replay)
   394	                if live is None or rep_pair is None or \
   395	                        [key(r) for r in rep_pair] != [key(r) for r in live] or \
   396	                        any(key(r) in before for r in live) or \
   397	                        not success_after(C0, P0, replay["00000002"][0][0],
   398	                                          replay["00000003"][0][0]):
   399	                    problems.append("legacy log: stage 2/3 not both live and replayed identically, "
   400	                                    "new to this attempt, and followed by unload 0, HALTED, exit 0")
   401	    # One boot, cleanly powered off after the verdict (a cut log or a second boot fails).
   402	    boots = sum(1 for l in out if re.search(r"\] Linux version ", l))
   403	    if boots != 1:
   404	        problems.append(f"{boots} guest boot banner(s) (expected 1)")
   405	    offs = [n for n, l in enumerate(out) if re.fullmatch(r"\[\s*[0-9.]+\] reboot: Power down", l)]
   406	    if not (len(passes) == 1 and offs and offs[-1] > passes[0]):
   407	        problems.append("no 'reboot: Power down' after the verdict (log cut short?)")
   408	    # The exit status must not predate the log it scores (a reused path).
   409	    try:
   410	        if rc_file.stat().st_mtime + 1 < log.stat().st_mtime:
   411	            problems.append("QEMU exit status is older than the serial log")
   412	    except OSError:
   413	        problems.append("QEMU exit status or log unreadable")
   414	    # Config dump: the GPU's ID at offset 0 and the full 256 bytes.
   415	    if len(cbs) == 1 and len(ces) == 1 and cbs[0] < ces[0]:
   416	        blk = out[cbs[0] + 1:ces[0]]
   417	        if not (blk and blk[0].startswith("00000000  de 10 b1 2b") and "00000100" in blk):
   418	            problems.append("config dump incomplete (no 10de:2bb1 at 0 or not 256 bytes)")
   419	    # Newer archives delimit the replay: every line inside must be a complete record.
   420	    rb, re_ = where("GB202_R595_REPLAY_BEGIN"), where("GB202_R595_REPLAY_END")
   421	    if digests and not (rb and re_):
   422	        problems.append("newer archive without a delimited replay")
   423	    for b, e in zip(rb, re_):
   424	        for n in range(b + 1, e):
   425	            if not (NOTE_RE.fullmatch(out[n]) or BND.fullmatch(out[n])):
   426	                problems.append(f"line {n + 1}: unrecognized record inside the replay")
   427	    rc = rd(rc_file)
   428	    if rc != "0":
   429	        problems.append(f"QEMU rc {rc}")
   430	    notes_all = [f"{m.group(2)} {m.group(3)}" for m in map(NOTE_RE.fullmatch, out) if m]
   431	    print(json.dumps({"verdict": "FAIL" if problems else "PASS", "qemu_rc": rc,
   432	                      "module_digest_checked": digest_checked, "problems": problems,
   433	                      "notes": notes_all}, indent=2))
   434	    return 1 if problems else 0
   435	
   436	
   437	def main() -> int:
   438	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   439	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   440	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   441	    ap.add_argument("--gpu", default=GPU)
   442	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   443	    ap.add_argument("--json", action="store_true")
   444	    a = ap.parse_args()
   445	    if not 1 <= a.level <= 8:
   446	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   447	    pf = preflight(a.gpu)
   448	    # The archived /init decides the level the guest will use.
   449	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   450	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   451	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   452	    if a.json:
   453	        print(json.dumps(out, indent=2))
   454	    else:
   455	        print(json.dumps(pf, indent=2))
   456	        print("\n".join(out["plan"]))
   457	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   458	    return 0 if out["ready"] else 1
   459	
   460	
   461	if __name__ == "__main__":
   462	    raise SystemExit(main())

exec
/bin/bash -lc "rg -n 'GB202_R595_|Power down|Linux version' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc 'nl -ba run-attempt.sh' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba tools/blackwell/test_vfio_score.py' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh | head -155' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	#!/bin/bash
     2	cd /mnt/6tb/nvdriver
     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
     4	echo $? > target/vm-gb202/qemu.rc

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
    65	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config && hexdump -C /tmp/config; then :
    66	        else echo GB202_R595_CONFIG_READ_FAIL; fi
    67	        echo GB202_R595_CONFIG_END
    68	        echo GB202_R595_REPLAY_BEGIN
    69	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753|Oops|BUG:|Kernel panic|Call Trace" || true
    70	        echo GB202_R595_REPLAY_END
    71	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    72	        # Literal match (-F): the BDF's dots are not wildcards.
    73	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
    74	            verdict=PASS
    75	        fi
    76	    else
    77	        echo GB202_R595_NO_NODE
    78	        echo GB202_R595_REPLAY_BEGIN
    79	        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753|Oops|BUG:|Kernel panic|Call Trace" || true
    80	        echo GB202_R595_REPLAY_END
    81	    fi
    82	else
    83	    echo GB202_R595_INSMOD_FAIL
    84	fi
    85	echo GB202_R595_ATTEMPT_\$verdict
    86	# Anything the kernel reported after the verdict (the console only shows emergencies).
    87	echo GB202_R595_FINAL_BEGIN
    88	dmesg | grep -E "Oops|BUG:|Kernel panic|Call Trace" || true
    89	echo GB202_R595_FINAL_END
    90	sync
    91	poweroff -f
    92	INIT
    93	chmod +x "$FS/init"
    94	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
    95	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
    96	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
    97	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
    98	gzip -t "$OUT/initramfs.cpio.gz.tmp"
    99	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
   100	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
   101	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
   102	echo "${GATE:-0}" > "$OUT/gate"
   103	echo "$LEVEL" > "$OUT/level"
   104	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
   105	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
   106	# tracked copy in reports/ is restored afterwards (the gate owns that file).
   107	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
   108	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
   109	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
   110	    # there (committed or locally edited) and put it back afterwards.
   111	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
   112	    SAVED="$OUT/report.saved"
   113	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
   114	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
   115	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
   116	        cp "$REPORT" "$OUT/audit-report.json"
   117	    fi
   118	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
   119	fi
   120	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
   121	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"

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
    58	    bnd = "[    0.445000] nvrs-attempt-boundary"
    59	    # Newer archives print the loaded module's digest right after START.
    60	    digest = (ROOT / "target/vm-gb202/module.sha256").read_text().strip()
    61	    k = lines.index("GB202_R595_ATTEMPT_START level=1")
    62	    lines.insert(k + 1, "GB202_R595_MODULE_SHA256=" + digest)
    63	    ce += 1
    64	    if stage2_before:
    65	        # Stage 2 replayed before the boundary (and with an older timestamp).
    66	        lines = [l for k, l in enumerate(lines) if not (k > ce and l.endswith("47530001 00000002"))]
    67	        lines.insert(ce + 1, "[    0.430000] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002")
    68	        lines.insert(ce + 2, bnd)
    69	    else:
    70	        lines.insert(ce + 1, bnd)
    71	    # Newer archives delimit the replay.
    72	    lines.insert(ce + 1, "GB202_R595_REPLAY_BEGIN")
    73	    p = lines.index("GB202_R595_ATTEMPT_PASS")
    74	    lines.insert(p, "GB202_R595_REPLAY_END")
    75	    return "\n".join(lines)
    76	
    77	
    78	def _drop_config_body(lines):
    79	    cb = lines.index("GB202_R595_CONFIG_BEGIN")
    80	    ce = lines.index("GB202_R595_CONFIG_END")
    81	    return lines[:cb + 1] + lines[ce:]
    82	
    83	
    84	def _ce(lines):
    85	    return max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_END")
    86	
    87	
    88	def boundary_live_only(base: str) -> str:
    89	    lines = base.split("\n")
    90	    ce = _ce(lines)
    91	    lines = [l for k, l in enumerate(lines)
    92	             if not (k > ce and l.endswith(("47530001 00000002", "47530001 00000003")))]
    93	    start = lines.index("GB202_R595_ATTEMPT_START level=1")
    94	    lines.insert(start + 1, "[    0.440000] nvrs-attempt-boundary")
    95	    return "\n".join(lines)
    96	
    97	
    98	def legacy_single_copy(base: str) -> str:
    99	    lines = base.split("\n")
   100	    ce = _ce(lines)
   101	    cb = max(k for k, l in enumerate(lines) if l == "GB202_R595_CONFIG_BEGIN")
   102	    block = lines[cb:ce + 1]
   103	    rest = lines[:cb] + lines[ce + 1:]
   104	    rest = [l for k, l in enumerate(rest)
   105	            if not (k >= cb and l.endswith(("47530001 00000002", "47530001 00000003")))]
   106	    start = rest.index("GB202_R595_ATTEMPT_START level=1")
   107	    return "\n".join(rest[:start + 1] + block + rest[start + 1:])
   108	
   109	
   110	def reverse_replay(base: str) -> str:
   111	    lines = base.split("\n")
   112	    ce = _ce(lines)
   113	    k2 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000002"))
   114	    k3 = next(k for k in range(ce, len(lines)) if lines[k].endswith("47530001 00000003"))
   115	    lines[k2], lines[k3] = lines[k3], lines[k2]
   116	    return "\n".join(lines)
   117	
   118	
   119	def main() -> int:
   120	    base = PASS_LOG.read_text(errors="replace").replace("\r", "")
   121	    assert base.count(SPLIT) == 1
   122	    cases = {
   123	        "attempt 4 as captured": (base, "PASS"),
   124	        "attempt 4, QEMU rc 124": (base, "FAIL", "124"),
   125	        "FAIL appended to the splitting printk": (
   126	            base.replace(SPLIT, SPLIT[:-1] + "GB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   127	        "FAIL behind a stray prefix": (
   128	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   129	                         "GB202_R595_ATTEMPT_PASS\nnoise[    4.97] x\nGB202_R595_ATTEMPT_FAIL\n"),
   130	            "FAIL"),
   131	        "second open result split after GB202_": (
   132	            base.replace("GB202_R595_ATTEMPT_PASS\n",
   133	                         "GB202_[    4.99] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\n"
   134	                         "R595_OPEN_RC=1\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   135	        "open and PASS before START": (
   136	            base.replace("GB202_R595_ATTEMPT_START level=1",
   137	                         "GB202_R595_OPEN_RC=0\nGB202_R595_ATTEMPT_PASS\nGB202_R595_ATTEMPT_START level=1", 1)
   138	            .replace("\nGB202_R595_ATTEMPT_PASS\nGB202_R595", "\nGB202_R595", 0), "FAIL"),
   139	        "stage notes quoted by another driver": (
   140	            base.replace("] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000",
   141	                         "] other: quoted [ 1.0] nvidia_rs 0000:00:03.0: bringup note 47530001 0000000"),
   142	            "FAIL"),
   143	        "contradictory module digests": (
   144	            base.replace("GB202_R595_ATTEMPT_START level=1",
   145	                         "GB202_R595_ATTEMPT_START level=1\nGB202_R595_MODULE_SHA256=" + "0" * 64 +
   146	                         "\nGB202_R595_MODULE_SHA256=abc", 1), "FAIL"),
   147	        "FAIL split after G": (
   148	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nG[    4.99] nvidia_rs "
   149	                         "0000:00:03.0: bringup note 47530007 00000000\nB202_R595_ATTEMPT_FAIL\n"), "FAIL"),
   150	        "FAIL split after GB20": (
   151	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\nGB20[    4.99] nvidia_rs "
   152	                         "0000:00:03.0: bringup note 47530007 00000000\n2_R595_ATTEMPT_FAIL\n"), "FAIL"),
   153	        "NO_NODE present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   154	                                         "GB202_R595_NO_NODE\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   155	        "INSMOD_FAIL present": (base.replace("GB202_R595_ATTEMPT_PASS\n",
   156	                                             "GB202_R595_INSMOD_FAIL\nGB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   157	        "stage records moved before START (replay only after)": (
   158	            stale_stages(base), "FAIL"),
   159	        "full-width domain digits in the BDF": (
   160	            base.replace("nvidia_rs 0000:00:03.0: bringup note 47530001",
   161	                         "nvidia_rs \uff10\uff10\uff10\uff10:00:03.0: bringup note 47530001"), "FAIL"),
   162	        "live stages before START, replay duplicated after CONFIG_END": (
   163	            dup_replay(base), "FAIL"),
   164	        "boundary-mode: stage 2 before the kernel-log boundary": (
   165	            boundary_case(base, stage2_before=True), "FAIL"),
   166	        "boundary-mode: both stages after the kernel-log boundary": (
   167	            boundary_case(base, stage2_before=False), "PASS"),
   168	        "boundary-mode: boundary and stages only before OPEN_RC": (
   169	            boundary_live_only(base), "FAIL"),
   170	        "legacy: config moved before the live stages, replay deleted": (
   171	            legacy_single_copy(base), "FAIL"),
   172	        "boundary-mode: second boundary before START": (
   173	            "[    0.100000] nvrs-attempt-boundary\n" + boundary_case(base, stage2_before=False), "FAIL"),
   174	        "legacy: replay reversed (stage 3 before stage 2)": (reverse_replay(base), "FAIL"),
   175	        "teardown -EIO in the exit note": (
   176	            base.replace("bringup note 47530007 00000000", "bringup note 47530007 00060005"), "FAIL"),
   177	        "stages attributed to the audio function": (
   178	            base.replace("0000:00:03.0: bringup note 47530001", "0000:00:04.0: bringup note 47530001"),
   179	            "FAIL"),
   180	        "malformed boundary selects legacy": (
   181	            boundary_case(base, stage2_before=False).replace(
   182	                "nvrs-attempt-boundary", "nvrs-attempt-boundary [truncated]"), "FAIL"),
   183	        "legacy pair already present before START": (
   184	            base.replace("GB202_R595_ATTEMPT_START level=1",
   185	                         "[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002\n"
   186	                         "GB202_R595_ATTEMPT_START level=1", 1), "FAIL"),
   187	        "stray CONFIG_END before the real config block": (
   188	            base.replace("GB202_R595_CONFIG_BEGIN", "GB202_R595_CONFIG_END\nGB202_R595_CONFIG_BEGIN", 1),
   189	            "FAIL"),
   190	        "unload status non-zero": (
   191	            base.replace("bringup note 47530005 00000000", "bringup note 47530005 80000040"), "FAIL"),
   192	        "HALTED clear": (
   193	            base.replace("bringup note 47530006 00000003", "bringup note 47530006 00000002"), "FAIL"),
   194	        "post-init error note present": (
   195	            base.replace("bringup note 47530021 c2000006",
   196	                         "bringup note 47530021 c2000006\n[    4.762720] nvidia_rs 0000:00:03.0: "
   197	                         "bringup note 47530022 00000040"), "FAIL"),
   198	        "interleaved park note from attempt 1": (
   199	            base.replace("GB202_R595_ATTEMPT_PASS\n", "nvidia-rs-0000:00:03.0: Input/output error"
   200	                         "vidia_rs 0000:00:03.0: bringup note 47530005 dead0001\n"
   201	                         "GB202_R595_ATTEMPT_PASS\n"), "FAIL"),
   202	        "guest kernel panic after PASS": (
   203	            base + "\n[    5.000000] Kernel panic - not syncing: test\n", "FAIL"),
   204	        "config read failure": (
   205	            base.replace("GB202_R595_CONFIG_BEGIN\n", "GB202_R595_CONFIG_BEGIN\nGB202_R595_CONFIG_READ_FAIL\n"),
   206	            "FAIL"),
   207	        "boundary-mode: module digest deleted": (
   208	            "\n".join(l for l in boundary_case(base, stage2_before=False).split("\n")
   209	                      if not l.startswith("GB202_R595_MODULE_SHA256=")), "FAIL"),
   210	        "GPU BDF enumerated as the audio function before START": (
   211	            base.replace("pci 0000:00:03.0: [10de:2bb1]", "pci 0000:00:03.0: [10de:22e8]", 1), "FAIL"),
   212	        "log cut right after PASS": (
   213	            base[:base.index("GB202_R595_ATTEMPT_PASS") + len("GB202_R595_ATTEMPT_PASS\n")], "FAIL"),
   214	        "second boot appended": (
   215	            base + "\n[    0.000000] Linux version 7.0.0-44-generic (test)\n", "FAIL"),
   216	        "kernel Oops after PASS": (
   217	            base.replace("GB202_R595_ATTEMPT_PASS\n", "GB202_R595_ATTEMPT_PASS\n[    4.94] Oops: 0000 [#1]\n"),
   218	            "FAIL"),
   219	        "empty config block": (
   220	            "\n".join(_drop_config_body(base.split("\n"))), "FAIL"),
   221	        "boundary-mode: split note inside the delimited replay": (
   222	            boundary_case(base, stage2_before=False).replace(
   223	                "GB202_R595_REPLAY_BEGIN", "GB202_R595_REPLAY_BEGIN\n[    4.0] nvidia_rs 0000:00:03.0: bringup", 1),
   224	            "FAIL"),
   225	    }
   226	    bad = 0
   227	    for name, case in cases.items():
   228	        text, want = case[0], case[1]
   229	        got = verdict(text, case[2] if len(case) > 2 else "0")
   230	        print(f"{'ok ' if got == want else 'BAD'} {name}: {got} (want {want})")
   231	        bad += got != want
   232	    return 1 if bad else 0
   233	
   234	
   235	if __name__ == "__main__":
   236	    sys.exit(main())

exec
/bin/bash -lc "grep -nE 'Oops|BUG:|Call Trace|Kernel panic' reports/blackwell-gb202-r595-attempt-4-serial.log" in /mnt/6tb/nvdriver
 exited 1 in 0ms:
exec
/bin/bash -lc 'ls reports/*gb202*serial*' in /mnt/6tb/nvdriver
 succeeded in 0ms:
reports/blackwell-gb202-oracle-serial.log
reports/blackwell-gb202-r595-attempt-1-serial.log
reports/blackwell-gb202-r595-attempt-2-serial.log
reports/blackwell-gb202-r595-attempt-3-serial.log
reports/blackwell-gb202-r595-attempt-4-serial.log
reports/blackwell-gb202-r595-attempt-serial.log
reports/blackwell-gb202-r595-attempt1-serial.log

exec
/bin/bash -lc 'tail -85 reports/blackwell-gb202-r595-attempt-4-serial.log | cat -n' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'ls -l /usr/bin/busybox' in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3050,3135p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
-rwxr-xr-x 1 nobody nogroup 2190672 Jan 15  2026 /usr/bin/busybox

 succeeded in 0ms:
     1	[    0.427304] AppArmor: AppArmor sha256 policy hashing enabled
     2	[    0.427306] ima: No TPM chip found, activating TPM-bypass!
     3	[    0.427309] Loading compiled-in module X.509 certificates
     4	[    0.427539] Loaded X.509 cert 'Build time autogenerated kernel key: bc1de7c2f3460e237ee5eab5e5f0f3a3509765a0'
     5	[    0.427540] ima: Allocated hash algorithm: sha256
     6	[    0.427550] ima: No architecture policies found
     7	[    0.427560] evm: Initialising EVM extended attributes:
     8	[    0.427560] evm: security.selinux
     9	[    0.427561] evm: security.SMACK64
    10	[    0.427561] evm: security.SMACK64EXEC
    11	[    0.427561] evm: security.SMACK64TRANSMUTE
    12	[    0.427561] evm: security.SMACK64MMAP
    13	[    0.427561] evm: security.apparmor
    14	[    0.427562] evm: security.ima
    15	[    0.427562] evm: security.capability
    16	[    0.427562] evm: HMAC attrs: 0x1
    17	[    0.427722] PM:   Magic number: 6:825:10
    18	[    0.427750] memory memory54: hash matches
    19	[    0.427858] RAS: Correctable Errors collector initialized.
    20	[    0.427954] clk: Disabling unused clocks
    21	[    0.427955] PM: genpd: Disabling unused power domains
    22	[    0.434892] Freeing unused decrypted memory: 2028K
    23	[    0.435403] Freeing unused kernel image (initmem) memory: 5316K
    24	[    0.435421] Write protecting the kernel read-only data: 43008k
    25	[    0.435609] Freeing unused kernel image (text/rodata gap) memory: 648K
    26	[    0.435860] Freeing unused kernel image (rodata/data gap) memory: 1712K
    27	[    0.441195] x86/mm: Checked W+X mappings: passed, no W+X pages found.
    28	[    0.441200] Run /init as init process
    29	GB202_R595_ATTEMPT_START level=1
    30	[    0.446800] nvidia_rs: loading out-of-tree module taints kernel.
    31	[    0.446807] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
    32	[    0.449488] ACPI: \_SB_.GSIH: Enabled at IRQ 23
    33	[    0.449570] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
    34	[    0.449594] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
    35	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
    36	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
    37	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
    38	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
    39	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
    40	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
    41	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
    42	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
    43	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
    44	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
    45	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
    46	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
    47	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
    48	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
    49	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
    50	GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
    51	RC=0
    52	GB202_R595_CONFIG_BEGIN
    53	00000000  de 10 b1 2b 07 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
    54	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
    55	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
    56	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
    57	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
    58	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
    59	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
    60	00000070  40 01 01 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
    61	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
    62	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
    63	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
    64	*
    65	00000100
    66	GB202_R595_CONFIG_END
    67	[    0.450173] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
    68	[    0.450175] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
    69	[    0.492305] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
    70	[    3.656828] nvidia_rs 0000:00:03.0: bringup note 47530008 00000000
    71	[    3.656832] nvidia_rs 0000:00:03.0: bringup note 47530009 00000000
    72	[    3.657058] nvidia_rs 0000:00:03.0: bringup note 4753000a 01148000
    73	[    3.657059] nvidia_rs 0000:00:03.0: bringup note 4753000b 00000000
    74	[    3.660162] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
    75	[    4.760314] nvidia_rs 0000:00:03.0: bringup note 47530023 00002d03
    76	[    4.762718] nvidia_rs 0000:00:03.0: bringup note 47530020 00017e5f
    77	[    4.762719] nvidia_rs 0000:00:03.0: bringup note 47530021 c2000006
    78	[    4.936218] nvidia_rs 0000:00:03.0: bringup note 47530005 00000000
    79	[    4.936219] nvidia_rs 0000:00:03.0: bringup note 47530006 00000003
    80	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530004 00000003
    81	[    4.936220] nvidia_rs 0000:00:03.0: bringup note 47530001 00000003
    82	[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000
    83	GB202_R595_ATTEMPT_PASS
    84	[    4.950571] ACPI: PM: Preparing to enter system sleep state S5
    85	[    4.950887] reboot: Power down

 succeeded in 0ms:
  3050	                pci,
  3051	                NOTE_GSP_UNLOAD,
  3052	                match unloaded.status {
  3053	                    Ok(()) => 0,
  3054	                    Err(s) => 0x8000_0000 | s.0,
  3055	                },
  3056	            );
  3057	            nv_rs_bringup_note(
  3058	                pci,
  3059	                NOTE_GSP_UNLOAD_STATE,
  3060	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  3061	            );
  3062	        }
  3063	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  3064	        // follows does not replace it.
  3065	        post_init.map_err(status_errno)?;
  3066	        unloaded.status.map_err(status_errno)?;
  3067	        unsafe {
  3068	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  3069	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  3070	        }
  3071	        Ok(())
  3072	    })();
  3073	
  3074	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  3075	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  3076	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  3077	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  3078	    if let (Some(rpc), Ok(())) = (keep, &res) {
  3079	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  3080	        return Ok(());
  3081	    }
  3082	    if res.is_ok() {
  3083	        *phase = R595Phase::Teardown;
  3084	    }
  3085	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  3086	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  3087	    // stock attempts it and only logs a failure.
  3088	    if clock_boost {
  3089	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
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

exec
/bin/bash -lc 'ls -l --time-style=full-iso target/vm-gb202/qemu.rc reports/blackwell-gb202-r595-attempt*-serial.log' in /mnt/6tb/nvdriver
 succeeded in 0ms:
-rw-rw-r-- 1 darask darask 32399 2026-12-04 11:29:54.337493631 +0900 reports/blackwell-gb202-r595-attempt-1-serial.log
-rw-rw-r-- 1 darask darask 42381 2026-12-04 13:18:22.403346031 +0900 reports/blackwell-gb202-r595-attempt-2-serial.log
-rw-rw-r-- 1 darask darask 42340 2026-12-04 13:26:46.403497926 +0900 reports/blackwell-gb202-r595-attempt-3-serial.log
-rw-rw-r-- 1 darask darask 34884 2026-12-04 14:01:12.326446657 +0900 reports/blackwell-gb202-r595-attempt-4-serial.log
-rw-rw-r-- 1 darask darask 34884 2026-12-04 14:00:25.068210566 +0900 reports/blackwell-gb202-r595-attempt-serial.log
-rw-rw-r-- 1 darask darask 32399 2026-12-04 12:14:44.966173471 +0900 reports/blackwell-gb202-r595-attempt1-serial.log
-rw-rw-r-- 1 darask darask     2 2026-12-04 14:00:25.812975268 +0900 target/vm-gb202/qemu.rc

exec
/bin/bash -lc "ls -1 reports | grep -E 'qemu|attempt.*(\\.rc|status|exit)'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
adapter-power-qemu-iommu.log
adapter-power-qemu.log
adapter-timeout-qemu-iommu.log
adapter-timeout-qemu.log
cold-msi-qemu-iommu.log
cold-msi-qemu.log
cold-pci-irq-qemu-iommu.log
cold-pci-irq-qemu.log
device-software-boot-qemu-iommu.log
device-software-boot-qemu.log
device-software-qemu-iommu.log
device-software-qemu.log
direct-bringup-qemu-iommu.log
direct-bringup-qemu.log
gpu-stage-qemu-iommu.log
gpu-stage-qemu.log
gv100-cold-pmc-qemu-iommu.log
gv100-cold-pmc-qemu.log
gv100-first-open-irq-qemu-iommu.log
gv100-first-open-irq-qemu.log
gv100-first-open-qemu-iommu.log
gv100-first-open-qemu.log
gv100-physical-topology-qemu-iommu.log
gv100-physical-topology-qemu.log
hardware-inventory-qemu-iommu.log
hardware-inventory-qemu.log
qemu-install.log
runtime-hypervisor-qemu-iommu.log
runtime-hypervisor-qemu.log
runtime-threads-qemu-iommu.log
runtime-threads-qemu.log
timeout-config-qemu-iommu.log
timeout-config-qemu.log
timeout-registry-qemu-iommu.log
timeout-registry-qemu.log
timer-os-event-qemu-command.log
timer-os-event-qemu-iommu-command.log

exec
/bin/bash -lc "grep -n 'GB202_R595' target/vm-gb202/root/init" in /mnt/6tb/nvdriver
 succeeded in 0ms:
6:echo GB202_R595_ATTEMPT_START level=1
13:    echo GB202_R595_NO_GPU
19:        timeout 120 sh -c "exec 3<$node; exec 3<&-"; rc=$?; echo GB202_R595_OPEN_RC=$rc
21:        echo GB202_R595_CONFIG_BEGIN
23:        else echo GB202_R595_CONFIG_READ_FAIL; fi
24:        echo GB202_R595_CONFIG_END
32:        echo GB202_R595_NO_NODE
36:    echo GB202_R595_INSMOD_FAIL
38:echo GB202_R595_ATTEMPT_$verdict

exec
/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | tail -38' in /mnt/6tb/nvdriver
 succeeded in 0ms:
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

exec
/bin/bash -lc "grep -n -m 10 -Ei 'accidental|threat model|forger' reports/codex-review-r595-round39.md | cut -c1-650" in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'ls -l target/vm-gb202' in /mnt/6tb/nvdriver
 succeeded in 0ms:
14:Adversarial review, round 39. Round 38 (reports/codex-review-r595-round38.md) was OPEN with eight findings, now fixed in tools/blackwell/vfio_gb202_plan.py score(): fail-closed on Kernel panic, unresolved/interleaved bring-up notes, CONFIG_READ_FAIL; GPU BDF taken only from pre-START enumeration with conflicting IDs rejected; /init start timestamp as lower bound; legacy records compared as parsed (ts, BDF, id, value); a boundary requires exactly one module digest; the replay must carry, for the GPU, unload status 47530005 = 0 and 47530006 bit0 set after stage 2, 47530007 = 0 after stage 3, and no 47530022 anywhere in the window. tools/blac
16:I’ll trace `score()` against the guest and driver emitters, then check any candidate findings against the accidental-log threat model.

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
/bin/bash -lc "sed -n '14p' reports/codex-review-r595-round39.md" in /mnt/6tb/nvdriver
 succeeded in 0ms:
Adversarial review, round 39. Round 38 (reports/codex-review-r595-round38.md) was OPEN with eight findings, now fixed in tools/blackwell/vfio_gb202_plan.py score(): fail-closed on Kernel panic, unresolved/interleaved bring-up notes, CONFIG_READ_FAIL; GPU BDF taken only from pre-START enumeration with conflicting IDs rejected; /init start timestamp as lower bound; legacy records compared as parsed (ts, BDF, id, value); a boundary requires exactly one module digest; the replay must carry, for the GPU, unload status 47530005 = 0 and 47530006 bit0 set after stage 2, 47530007 = 0 after stage 3, and no 47530022 anywhere in the window. tools/blackwell/test_vfio_score.py has 34 fixtures, all passing, including your round-38 counterexamples. Threat model for this scorer: logs come from our own guest /init and kernel over a shared serial console; the failure modes to guard against are accidental (interleaving, truncation, stale records from a reused path, a guest-side failure, a driver-reported failure), not a forger who edits the file. Judge the scorer against that model. Report only findings an accidental log could trigger; list fabricated-log-only gaps separately as Info. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: CLOSED or OPEN.

exec
/bin/bash -lc 'ls /usr/src' in /mnt/6tb/nvdriver
 succeeded in 0ms:
linux-headers-7.0.0-43
linux-headers-7.0.0-43-generic
linux-headers-7.0.0-44
linux-headers-7.0.0-44-generic
nvidia-595.99.02
python3.14

exec
/bin/bash -lc 'sha256sum reports/blackwell-gb202-r595-attempt{,-4}-serial.log' in /mnt/6tb/nvdriver
 succeeded in 0ms:
95e5ed4af8848cb39d0792dd0fe3e7bf66a0dcc2910ddf86cd0ab2d11f334dfa  reports/blackwell-gb202-r595-attempt-serial.log
95e5ed4af8848cb39d0792dd0fe3e7bf66a0dcc2910ddf86cd0ab2d11f334dfa  reports/blackwell-gb202-r595-attempt-4-serial.log

exec
/bin/bash -lc 'python3 -B tools/blackwell/vfio_gb202_plan.py --score reports/blackwell-gb202-r595-attempt-4-serial.log target/vm-gb202/qemu.rc | head -9' in /mnt/6tb/nvdriver
 succeeded in 0ms:
{
  "verdict": "FAIL",
  "qemu_rc": "0",
  "module_digest_checked": false,
  "problems": [
    "QEMU exit status is older than the serial log"
  ],
  "notes": [
    "47530002 00000009",

exec
/bin/bash -lc 'python3 -B tools/blackwell/vfio_gb202_plan.py --score reports/blackwell-gb202-r595-attempt-serial.log target/vm-gb202/qemu.rc | head -9' in /mnt/6tb/nvdriver
 succeeded in 0ms:
{
  "verdict": "PASS",
  "qemu_rc": "0",
  "module_digest_checked": false,
  "problems": [],
  "notes": [
    "47530002 00000009",
    "47530001 00000001",
    "47530003 0457f7f0",

exec
/bin/bash -lc "grep -nE 'console_verbose|CONSOLE_LOGLEVEL|console_loglevel' /usr/src/linux-headers-7.0.0-44/include/linux/printk.h" in /mnt/6tb/nvdriver
 succeeded in 0ms:
53:#define CONSOLE_LOGLEVEL_SILENT  0 /* Mum's the word */
54:#define CONSOLE_LOGLEVEL_MIN	 1 /* Minimum loglevel we let people use */
55:#define CONSOLE_LOGLEVEL_DEBUG	10 /* issue debug messages */
56:#define CONSOLE_LOGLEVEL_MOTORMOUTH 15	/* You can't shut this one up */
62:#define CONSOLE_LOGLEVEL_DEFAULT CONFIG_CONSOLE_LOGLEVEL_DEFAULT
63:#define CONSOLE_LOGLEVEL_QUIET	 CONFIG_CONSOLE_LOGLEVEL_QUIET
71:#define console_loglevel (console_printk[0])
73:#define minimum_console_loglevel (console_printk[2])
74:#define default_console_loglevel (console_printk[3])
76:extern void console_verbose(void);
503: * then changes console_loglevel may break. This is because console_loglevel

exec
/bin/bash -lc 'head -c 640 reports/blackwell-gb202-r595-attempt-4-serial.log' in /mnt/6tb/nvdriver
 succeeded in 0ms:
[    0.000000] Linux version 7.0.0-44-generic (buildd@lcy02-amd64-068) (x86_64-linux-gnu-gcc (Ubuntu 15.2.0-16ubuntu1) 15.2.0, GNU ld (GNU Binutils for Ubuntu) 2.46) #44-Ubuntu SMP PREEMPT_DYNAMIC Fri Nov  6 02:38:04 UTC 2026 (Ubuntu 7.0.0-44.44-generic 7.0.14)
[    0.000000] Command line: console=ttyS0 panic=-1
[    0.000000] KERNEL supported cpus:
[    0.000000]   Intel GenuineIntel
[    0.000000]   AMD AuthenticAMD
[    0.000000]   Hygon HygonGenuine
[    0.000000]   Centaur CentaurHauls
[    0.000000]   zhaoxin   Shanghai  
[    0.000000] BIOS-provided physical RAM map:
[    0.000000] BIOS-e820: [mem 0x0000000000000000-
exec
/bin/bash -lc 'nl -ba target/vm-gb202/root/init | tail -21' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'head -c 640 reports/blackwell-gb202-r595-attempt-1-serial.log' in /mnt/6tb/nvdriver
 succeeded in 0ms:
[    0.000000] Linux version 7.0.0-44-generic (buildd@lcy02-amd64-068) (x86_64-linux-gnu-gcc (Ubuntu 15.2.0-16ubuntu1) 15.2.0, GNU ld (GNU Binutils for Ubuntu) 2.46) #44-Ubuntu SMP PREEMPT_DYNAMIC Fri Nov  6 02:38:04 UTC 2026 (Ubuntu 7.0.0-44.44-generic 7.0.14)
[    0.000000] Command line: console=ttyS0 panic=-1
[    0.000000] KERNEL supported cpus:
[    0.000000]   Intel GenuineIntel
[    0.000000]   AMD AuthenticAMD
[    0.000000]   Hygon HygonGenuine
[    0.000000]   Centaur CentaurHauls
[    0.000000]   zhaoxin   Shanghai  
[    0.000000] BIOS-provided physical RAM map:
[    0.000000] BIOS-e820: [mem 0x0000000000000000-
 succeeded in 0ms:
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
/bin/bash -lc 'ls -l reports/*attempt* | tail -45' in /mnt/6tb/nvdriver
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

exec
/bin/bash -lc "python3 -B - <<'PY'
import sys, io, json, contextlib
from unittest.mock import patch
from pathlib import Path
from types import SimpleNamespace
sys.path.insert(0, 'tools/blackwell')
import test_vfio_score as t, vfio_gb202_plan as s
class File:
    def __init__(self,data,mtime): self.data,self.mtime=data,mtime
    def read_text(self,**kwargs): return self.data
    def stat(self): return SimpleNamespace(st_mtime=self.mtime)
    def is_file(self): return True
def score(log,rc=\"0\",delta=0):
    with contextlib.redirect_stdout(io.StringIO()) as out:
        s.score(File(log,10), File(rc,10+delta))
    return json.loads(out.getvalue())['verdict']
with patch.object(t,'verdict',score), contextlib.redirect_stdout(io.StringIO()) as out:
    res=t.main()
print('fixture count and result',len(out.getvalue().splitlines()),res)
base=t.PASS_LOG.read_text()
b=t.boundary_case(base,False)
d=b.index('\\n',b.index('GB202_R595_MODULE_SHA256='))+1
e=b.index('RC=0\\n',d)+5
b=b[:d]+'GB202_R595_OPEN_RC=0\\n'+b[e:]
begin='GB202_R595_FINAL_BEGIN\\n'
end='GB202_R595_FINAL_END\\n'
p='GB202_R595_ATTEMPT_PASS\\n'
b=b.replace(p,p+begin+end)
pre,mid=b.split('GB202_R595_REPLAY_BEGIN\\n')
mid,post=mid.split('GB202_R595_REPLAY_END\\n')
note=mid.splitlines(keepends=True)[-1]
neg=note.replace('4.936387','4.936300').replace('47530007 00000000','47530005 dead0002')
fail=b.replace(note+'GB202_R595_REPLAY_END',neg+note+'GB202_R595_REPLAY_END')
for name,log,delta in [
('boundary control',b,0),
('final missing',b.replace(begin+end,''),0),
('final read failed',b.replace(begin,begin+'dmesg: klogctl: Interrupted system call\\n'),0),
('partial config', '\\n'.join(l for l in b.split('\\n') if not l.startswith('00000060  ')),0),
('config row interrupted', b.replace('00000060  10 9c','00000060  [    4.939000] console message\\n10 9c'),0),
('next boot fragment',b+base[:20],0),
('stale status',b,-0.5),
('unrelated newer status',b,600),
('reversed replay delimiters',pre+'GB202_R595_REPLAY_END\\n'+mid+'GB202_R595_REPLAY_BEGIN\\n'+post,0),
('actual teardown failure value',fail,0),
('one entire teardown record dropped',fail.replace(neg,''),0),
]:
 print(name,score(log,delta=delta))
PY" in /mnt/6tb/nvdriver
 succeeded in 2ms:
fixture count and result 39 0
boundary control PASS
final missing PASS
final read failed PASS
partial config PASS
config row interrupted PASS
next boot fragment PASS
stale status PASS
unrelated newer status PASS
reversed replay delimiters PASS
actual teardown failure value FAIL
one entire teardown record dropped PASS

codex
All 39 fixtures passed in memory. I also reproduced PASS with a missing config row, a failed final `dmesg` read, and the first 20 bytes of a second boot appended after power-down.
exec
/bin/bash -lc 'cat target/vm-gb202/qemu.rc' in /mnt/6tb/nvdriver
 succeeded in 0ms:
0

exec
/bin/bash -lc 'head -c 42 reports/blackwell-gb202-r595-attempt-1-serial.log | od -An -tc' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md | head -65' in /mnt/6tb/nvdriver
exec
/bin/bash -lc "grep -Rn --include='*.c' 'void nv_rs_bringup_note' kernel-open | head -10" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   [                   0   .   0   0   0   0   0   0   ]       L
   i   n   u   x       v   e   r   s   i   o   n       7   .   0
   .   0   -   4   4   -   g   e   n   e

 succeeded in 0ms:
kernel-open/nvidia/gpu_owner.c:392:void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)

 succeeded in 0ms:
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

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '383,412p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   383	        WRITE_ONCE(owner->runtime_stop_req, true);
   384	        wake_up(&owner->runtime_wq);
   385	        complete(&owner->runtime_stop);
   386	        wait_for_completion(&owner->runtime_stopped);
   387	        owner->runtime_started = false;
   388	        owner->runtime_parked = false;
   389	    }
   390	    mutex_unlock(&owner->runtime_lock);
   391	}
   392	void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)
   393	{
   394	    dev_info(nv_rs_pci_device(pci), "bringup note %08x %08x\n", code, value);
   395	}
   396	/* One 32-byte line of a bring-up memory dump: "NVDUMP <tag> <offset> <64 hex>". */
   397	void nv_rs_bringup_dump(struct nv_rs_pci *pci, const char *tag, u32 tag_len, u32 offset,
   398	                        const u8 *line)
   399	{
   400	    dev_info(nv_rs_pci_device(pci), "NVDUMP %.*s %05x %32phN\n", (int)tag_len, tag, offset,
   401	             line);
   402	}
   403	void nv_rs_hardware_inventory_log(struct nv_rs_pci *pci, u32 offset, u32 value)
   404	{
   405	    dev_info(nv_rs_pci_device(pci), "inventory %06x %08x\n", offset, value);
   406	}
   407	void nv_rs_hardware_inventory_firmware(struct nv_rs_pci *pci, int error, u32 records, u32 bytes)
   408	{
   409	    if (error)
   410	        dev_info(nv_rs_pci_device(pci), "inventory firmware container unavailable: %d\n", error);
   411	    else
   412	        dev_info(nv_rs_pci_device(pci), "inventory firmware container: %u records, %u bytes\n",

codex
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
