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
session id: 01a23f6e-5235-78c2-83d6-b0b85b3415dd
--------
user
Adversarial review, round 31. Attempt 4 is scored PASS (reports/blackwell-gb202-r595-attempt-4-analysis.md, log reports/blackwell-gb202-r595-attempt-4-serial.log). Challenge that claim: (1) does the log actually prove GSP-RM INIT_DONE result 0, the post-INIT_DONE RPCs, unload status 0 and RISC-V halted, from our driver, for this attempt only (not replayed from an earlier run)? Check every note against src/nvidia/kernel/gsp_bringup.rs (NOTE_* emission conditions) and tools/blackwell/decode_r595_notes.py. (2) The scorer change in tools/blackwell/vfio_gb202_plan.py score(): it removes kernel console messages that start mid-line to rejoin a split guest line. Can it turn a FAIL into a false PASS (e.g. remove a real FAIL marker, join unrelated lines, or accept a second open)? (3) Is the root-cause attribution (FB hub sysmem flush, attempts 2/3 vs 4) sound given the evidence, and what remains unproven? (4) Anything in the clean teardown (flush restore to 0/0, buffer release with BME on) that is unsafe now that GSP really runs and halts. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: PASS CONFIRMED or PASS NOT CONFIRMED.
codex
I’ll trace the serial output through the note emitters, decoder, and scorer, then check the flush and teardown claims against the code. I’ll keep the review read-only.
exec
/bin/bash -lc "pwd
wc -l reports/blackwell-gb202-r595-attempt-4* src/nvidia/kernel/gsp_bringup.rs tools/blackwell/{decode_r595_notes.py,vfio_gb202_plan.py}
rg -n 'def score|NOTE_|fn .*teardown|flush|BME' tools/blackwell/decode_r595_notes.py src/nvidia/kernel/gsp_bringup.rs tools/blackwell/vfio_gb202_plan.py" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/mnt/6tb/nvdriver
    93 reports/blackwell-gb202-r595-attempt-4-analysis.md
   495 reports/blackwell-gb202-r595-attempt-4-serial.log
  3756 src/nvidia/kernel/gsp_bringup.rs
   149 tools/blackwell/decode_r595_notes.py
   250 tools/blackwell/vfio_gb202_plan.py
  4743 total
/bin/bash: line 3: rg: command not found

exec
/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-4-analysis.md
nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | tail -180' in /mnt/6tb/nvdriver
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
    23	| 0.492 | `47530003 0457f7f0` | `gsp_ga10x.bin` 595.99.02 loaded |
    24	| 3.657 | `47530008/09 0/0` | FB hub sysmem-flush pair at admission is the reset value, as required |
    25	| 3.657 | `4753000a/0b 01148000/0` | Flush pair programmed. The single readback matches the flush page bus address `0x01148000` |
    26	| 3.660 | `47530001 2` | Staging done, WPR meta written; FSP COT, GSP-FMC and GSP-RM start follow |
    27	| 4.760 | `47530023 00002d03` | **INIT_DONE accepted** (result 0). `SET_GUEST_SYSTEM_INFO` answered, version 0x2d.03 |
    28	| 4.763 | `47530020 00017e5f` | `GET_GSP_STATIC_INFO`: FB = 0x17e5f MiB = **97,887 MiB (96 GB)** |
    29	| 4.763 | `47530021 c2000006` | GSP-RM internal client handle `0xc2000006` |
    30	| 4.936 | `47530005 0` | Unload RPC (`UNLOADING_GUEST_DRIVER`) status 0 |
    31	| 4.936 | `47530006 3` | GSP suspended (bit 1) and **RISC-V halted (bit 0)** |
    32	| 4.936 | `47530004 3`, `47530001 3` | Stage 3: INIT_DONE, unload and HALTED |
    33	| 4.936 | `47530007 0` | Boot exit: success, after retirement |
    34	
    35	Other evidence:
    36	- No `NVDUMP` failure dump was printed, which is correct for a pass.
    37	- There was no park (`dead000x`).
    38	- The buffers were released, after the flush pair was verifiably restored to 0/0.
    39	
    40	## Root cause of attempts 1–3, confirmed
    41	
    42	Attempts 2 and 3 reached GSP-RM, which answered INIT_DONE with `0x40` (`NV_ERR_INVALID_STATE`).
    43	Attempt 1 most likely failed the same way: the strict header check it still had threw the reply
    44	away.
    45	
    46	- **Stock.** Kernel RM, as a GSP client, programs `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI`
    47	  (0x8a1d58/5c) in `kmemsysConstructEngine`, before GSP boots
    48	  (`kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`).
    49	- **GSP-RM.** It only asserts the pair, in `kmemsysStatePreLoad` →
    50	  `kmemsysAssertSysmemFlushBufferValid_GB10B`. A zero/zero pair returns `NV_ERR_INVALID_STATE`.
    51	- **Ours.** We never programmed it. Attempt 4 differs from attempt 3 only in this, and the
    52	  failure disappeared.
    53	
    54	The earlier `GspSystemInfo` fixes from the oracle run were real divergences from stock and stay
    55	in. They were not this failure.
    56	
    57	## Scorer fix
    58	
    59	The serial console is shared, so a kernel message landed in the middle of the guest's open-result
    60	line:
    61	
    62	    GB202_R595_OPEN_[    4.936387] nvidia_rs ...: bringup note 47530007 00000000
    63	    RC=0
    64	
    65	The first `--score` therefore said FAIL. `vfio_gb202_plan.py --score` now:
    66	- normalises CR/LF;
    67	- removes a kernel message that starts mid-line, which rejoins the guest line.
    68	
    69	Its requirements are unchanged: exactly one `OPEN_RC=0`, exactly one `ATTEMPT_PASS`, the stage-3
    70	note and QEMU rc 0. Attempts 1–3 still score FAIL, even when given rc 0.
    71	
    72	## GPU state and safe return
    73	
    74	GSP-RM was unloaded and halted, and every buffer was released after the flush pair was restored.
    75	This is the cleanest end state of any run so far. Return the GPU by the usual procedure: reset
    76	while on vfio-pci, then rebind to `nvidia` and `snd_hda_intel` and check `nvidia-smi`.
    77	
    78	## What this does not yet cover (the driver is not complete)
    79	
    80	- **Bring-up levels 2–8 on GB202 R595,** and the live R595 session (level ≥ 9). The live session
    81	  is gated off: the forwarding layer, session lock and teardown need finishing, and so does the
    82	  flush-pair handover for it (Codex round 28, S6).
    83	- **Bare-metal parity:**
    84	  - real ACPI data;
    85	  - chipset tables;
    86	  - the window-channel flag on display-less SKUs;
    87	  - PCIe Device Control and LTR. The config dumps from both guests are available for comparison.
    88	- **Repeatability:** one PASS is one sample.
    89	
    90	## Housekeeping
    91	
    92	- The source gate is back to `R595_GB20X_FSP_BOOT_ENABLED = false`, and the module is rebuilt.
    93	- `run-attempt.sh` still lacks `-no-reboot`.
   316	[    0.285381] VFS: Dquot-cache hash table entries: 512 (order 0, 4096 bytes)
   317	[    0.286842] AppArmor: AppArmor Filesystem Enabled
   318	[    0.286867] acpi PNP0C01:00: Reserved [mem 0xb0000000-0xbfffffff]
   319	[    0.286887] pnp: PnP ACPI init
   320	[    0.287397] pnp: PnP ACPI: found 4 devices
   321	[    0.293512] clocksource: acpi_pm: mask: 0xffffff max_cycles: 0xffffff, max_idle_ns: 2085701024 ns
   322	[    0.293575] NET: Registered PF_INET protocol family
   323	[    0.293666] IP idents hash table entries: 131072 (order: 8, 1048576 bytes, linear)
   324	[    0.303041] tcp_listen_portaddr_hash hash table entries: 4096 (order: 4, 65536 bytes, linear)
   325	[    0.303063] Table-perturb hash table entries: 65536 (order: 6, 262144 bytes, linear)
   326	[    0.303094] TCP established hash table entries: 65536 (order: 7, 524288 bytes, linear)
   327	[    0.303180] TCP bind hash table entries: 65536 (order: 9, 2097152 bytes, linear)
   328	[    0.303254] TCP: Hash tables configured (established 65536 bind 65536)
   329	[    0.303304] MPTCP token hash table entries: 8192 (order: 6, 196608 bytes, linear)
   330	[    0.303332] UDP hash table entries: 4096 (order: 6, 262144 bytes, linear)
   331	[    0.303361] UDP-Lite hash table entries: 4096 (order: 6, 262144 bytes, linear)
   332	[    0.303404] NET: Registered PF_UNIX/PF_LOCAL protocol family
   333	[    0.303413] NET: Registered PF_XDP protocol family
   334	[    0.303422] pci_bus 0000:00: resource 4 [io  0x0000-0x0cf7 window]
   335	[    0.303424] pci_bus 0000:00: resource 5 [io  0x0d00-0xffff window]
   336	[    0.303425] pci_bus 0000:00: resource 6 [mem 0x000a0000-0x000bffff window]
   337	[    0.303426] pci_bus 0000:00: resource 7 [mem 0x80000000-0xafffffff window]
   338	[    0.303426] pci_bus 0000:00: resource 8 [mem 0xc0000000-0xfebfffff window]
   339	[    0.303427] pci_bus 0000:00: resource 9 [mem 0xe0000000000-0xe7fffffffff window]
   340	[    0.303502] pci 0000:00:04.0: extending delay after power-on from D3hot to 20 msec
   341	[    0.303549] PCI: CLS 64 bytes, default 64
   342	[    0.303575] PCI-DMA: Using software bounce buffering for IO (SWIOTLB)
   343	[    0.303575] software IO TLB: mapped [mem 0x0000000078042000-0x000000007c042000] (64MB)
   344	[    0.303595] clocksource: tsc: mask: 0xffffffffffffffff max_cycles: 0x3143404a908, max_idle_ns: 440795209397 ns
   345	[    0.303650] Trying to unpack rootfs image as initramfs...
   346	[    0.304087] Initialise system trusted keyrings
   347	[    0.304096] Key type blacklist registered
   348	[    0.305042] workingset: timestamp_bits=36 max_order=21 bucket_order=0
   349	[    0.305295] squashfs: version 4.0 (2009/01/31) Phillip Lougher
   350	[    0.305391] fuse: init (API version 7.45)
   351	[    0.310376] integrity: Platform Keyring initialized
   352	[    0.310383] integrity: Machine keyring initialized
   353	[    0.316694] Key type asymmetric registered
   354	[    0.316696] Asymmetric key parser 'x509' registered
   355	[    0.316725] Block layer SCSI generic (bsg) driver version 0.4 loaded (major 242)
   356	[    0.316843] io scheduler mq-deadline registered
   357	[    0.319011] ledtrig-cpu: registered to indicate activity on CPUs
   358	[    0.319107] input: Power Button as /devices/platform/LNXPWRBN:00/input/input0
   359	[    0.319148] ACPI: button: Power Button [PWRF]
   360	[    0.321236] Serial: 8250/16550 driver, 32 ports, IRQ sharing enabled
   361	[    0.342893] 00:03: ttyS0 at I/O 0x3f8 (irq = 4, base_baud = 115200) is a 16550A
   362	[    0.344639] Linux agpgart interface v0.103
   363	[    0.345886] loop: module loaded
   364	[    0.345994] ACPI: bus type drm_connector registered
   365	[    0.346084] tun: Universal TUN/TAP device driver, 1.6
   366	[    0.346103] PPP generic driver version 2.4.2
   367	[    0.346158] i8042: PNP: PS/2 Controller [PNP0303:KBD,PNP0f13:MOU] at 0x60,0x64 irq 1,12
   368	[    0.346865] serio: i8042 KBD port at 0x60,0x64 irq 1
   369	[    0.346870] serio: i8042 AUX port at 0x60,0x64 irq 12
   370	[    0.346922] mousedev: PS/2 mouse device common for all mice
   371	[    0.347004] rtc_cmos PNP0B00:00: RTC can wake from S4
   372	[    0.347378] rtc_cmos PNP0B00:00: registered as rtc0
   373	[    0.347449] rtc_cmos PNP0B00:00: setting system clock to 2026-12-04T05:00:20 UTC (1796360420)
   374	[    0.347487] rtc_cmos PNP0B00:00: alarms up to one day, y3k, 242 bytes nvram, hpet irqs
   375	[    0.347491] i2c_dev: i2c /dev entries driver
   376	[    0.347500] device-mapper: core: CONFIG_IMA_DISABLE_HTABLE is disabled. Duplicate IMA measurements will not be recorded in the IMA log.
   377	[    0.347509] device-mapper: uevent: version 1.0.3
   378	[    0.347532] device-mapper: ioctl: 4.50.0-ioctl (2025-04-28) initialised: dm-devel@lists.linux.dev
   379	[    0.347535] intel_pstate: CPU model not supported
   380	[    0.347569] drop_monitor: Initializing network drop monitor service
   381	[    0.347630] NET: Registered PF_INET6 protocol family
   382	[    0.347799] Segment Routing with IPv6
   383	[    0.347803] In-situ OAM (IOAM) with IPv6
   384	[    0.347814] NET: Registered PF_PACKET protocol family
   385	[    0.347839] Key type dns_resolver registered
   386	[    0.349189] input: AT Translated Set 2 keyboard as /devices/platform/i8042/serio0/input/input1
   387	[    0.349230] IPI shorthand broadcast: enabled
   388	[    0.350054] sched_clock: Marking stable (289001210, 60943709)->(354319988, -4375069)
   389	[    0.352703] registered taskstats version 1
   390	[    0.355075] Loading compiled-in X.509 certificates
   391	[    0.355342] Loaded X.509 cert 'Build time autogenerated kernel key: bc1de7c2f3460e237ee5eab5e5f0f3a3509765a0'
   392	[    0.355543] Loaded X.509 cert 'Canonical Ltd. Live Patch Signing 2025 Kmod: d541cef61dc7e793b7eb7e899970a2eef0b5dc8c'
   393	[    0.355746] Loaded X.509 cert 'Canonical Ltd. Live Patch Signing: 14df34d1a87cf37625abec039ef2bf521249b969'
   394	[    0.355956] Loaded X.509 cert 'Canonical Ltd. Kernel Module Signing 2025 Kmod: 4627603d2357a2a3f81006370894c221175893e9'
   395	[    0.356170] Loaded X.509 cert 'Canonical Ltd. Kernel Module Signing: 88f752e560a1e0737e31163a466ad7b70a850c19'
   396	[    0.356171] blacklist: Loading compiled-in revocation X.509 certificates
   397	[    0.356190] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing: 61482aa2830d0ab2ad5af10b7250da9033ddcef0'
   398	[    0.356208] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2017): 242ade75ac4a15e50d50c84b0d45ff3eae707a03'
   399	[    0.356223] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (ESM 2018): 365188c1d374d6b07c3c8f240f8ef722433d6a8b'
   400	[    0.356228] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2019): c0746fd6c5da3ae827864651ad66ae47fe24b3e8'
   401	[    0.356234] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v1): a8d54bbb3825cfb94fa13c9f8a594a195c107b8d'
   402	[    0.356238] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v2): 4cf046892d6fd3c9a5b03f98d845f90851dc6a8c'
   403	[    0.356245] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v3): 100437bb6de6e469b581e61cd66bce3ef4ed53af'
   404	[    0.356249] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (Ubuntu Core 2019): c1d57b8f6b743f23ee41f4f7ee292f06eecadfb9'
   405	[    0.358184] Demotion targets for Node 0: null
   406	[    0.358246] Key type .fscrypt registered
   407	[    0.358247] Key type fscrypt-provisioning registered
   408	[    0.358278] Key type big_key registered
   409	[    0.426714] Freeing initrd memory: 65080K
   410	[    0.427302] Key type encrypted registered
   411	[    0.427304] AppArmor: AppArmor sha256 policy hashing enabled
   412	[    0.427306] ima: No TPM chip found, activating TPM-bypass!
   413	[    0.427309] Loading compiled-in module X.509 certificates
   414	[    0.427539] Loaded X.509 cert 'Build time autogenerated kernel key: bc1de7c2f3460e237ee5eab5e5f0f3a3509765a0'
   415	[    0.427540] ima: Allocated hash algorithm: sha256
   416	[    0.427550] ima: No architecture policies found
   417	[    0.427560] evm: Initialising EVM extended attributes:
   418	[    0.427560] evm: security.selinux
   419	[    0.427561] evm: security.SMACK64
   420	[    0.427561] evm: security.SMACK64EXEC
   421	[    0.427561] evm: security.SMACK64TRANSMUTE
   422	[    0.427561] evm: security.SMACK64MMAP
   423	[    0.427561] evm: security.apparmor
   424	[    0.427562] evm: security.ima
   425	[    0.427562] evm: security.capability
   426	[    0.427562] evm: HMAC attrs: 0x1
   427	[    0.427722] PM:   Magic number: 6:825:10
   428	[    0.427750] memory memory54: hash matches
   429	[    0.427858] RAS: Correctable Errors collector initialized.
   430	[    0.427954] clk: Disabling unused clocks
   431	[    0.427955] PM: genpd: Disabling unused power domains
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

exec
/bin/bash -lc "grep -nE 'NOTE_|flush_|halted|retire|suspend|INIT_DONE|fn .*boot' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
13://! - `_nv041450rm`: `kgspWaitForRmInitDone` (`GSP_INIT_DONE` `0x1001`, `GSP_RUN_CPU_SEQUENCER` `0x1002`, `GSP_POST_NOCAT_RECORD` `0x1020`)
77:const NOTE_GSP_STAGE: u32 = 0x4753_0001;
78:const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
79:const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
80:const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
82:/// R595 boot-path unload: bit 0 HALTED observed, bit 1 processor suspended.
83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
84:/// Post-INIT_DONE RPCs: +0 FB MiB, +1 internal client handle, +2 failure status,
86:const NOTE_GSP_STATIC_INFO: u32 = 0x4753_0020;
88:const NOTE_GB20X_DIAG: u32 = 0x4753_0010;
433:fn prepare_boot_payload_dma(
538:    .and_then(|_| dma.flush_backing(&radix3.backing).map_err(|e| e.0))
539:    .and_then(|_| dma.flush_backing(&signature.backing).map_err(|e| e.0))
540:    .and_then(|_| dma.flush_backing(&crash_report.backing).map_err(|e| e.0));
546:            if let Err(e) = dma.flush_backing(&chunk.backing) {
557:        Ok(()) => dma.flush_backing(&bootloader.backing).map_err(|e| e.0),
585:fn payload_boot_dma(ws: &mut GspWorkspace) -> Result<(u64, u64, u64, (u64, u64)), i32> {
723:            .flush_backing(&self.cmdq_dma.backing)
768:            .flush_backing(&self.cmdq.backing)
1451:        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
1453:            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
1458:            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
1461:                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
1463:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
1511:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
2041:pub const fn is_gsp_rm_arch(boot_id: &BootId) -> bool {
2127:                let _ = self.dma.flush_backing(&b.backing);
2132:                    let _ = self.dma.flush_backing(&b.backing);
2176:/// caller must keep the workspace and its DMA context (`retire_r595`).
2207:/// or GSP confirmed halted). Any buffer that fails to release, or a DMA context that fails
2212:fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
2217:    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
2345:fn r595_bootstrap_available(fw_family: GspFirmwareChipFamily) -> bool {
2439:fn note_gb20x_diag(pci: *mut core::ffi::c_void, d: &nv_rs_core::gpu::gsp_boot_gb20x::Gb20xDiag) {
2451:        unsafe { nv_rs_bringup_note(pci, NOTE_GB20X_DIAG + i as u32, *v) };
2457:const NOTE_R595_FAILURE: u32 = 0x4753_0030;
2475:        nv_rs_bringup_note(pci, NOTE_R595_FAILURE, step as u32);
2476:        nv_rs_bringup_note(pci, NOTE_R595_FAILURE + 1, status.0);
2480:    let base = NOTE_R595_FAILURE + nv_rs_core::gpu::gsp_boot_r595::R595_SNAPSHOT_WORDS as u32;
2487:        unsafe { nv_rs_bringup_note(pci, NOTE_R595_BOOT_EVENTS + i as u32, *v) };
2499:        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
2503:const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
2614:    dma.flush_backing(&img.backing).map_err(|e| e.0)?;
2628:    dma.flush_backing(&params.backing).map_err(|e| e.0)?;
2634:/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
2639:fn boot_gsp_rm_r595(
2649:    // Terminal note for every exit, after retirement or parking (Codex round 16): 0 on
2655:/// `NOTE_R595_EXIT`: 0 on success, else `phase << 16 | -errno`. Phase 0 is the R595 entry
2663:    unsafe { nv_rs_bringup_note(pci, NOTE_R595_EXIT, v) };
2666:/// Where a `gsp_abi=595` boot was when it returned (`NOTE_R595_EXIT` bits 16..).
2678:    /// Clock boost, WPR2, FB size, FSP/COT, INIT_DONE, post-init RPCs and unload.
2684:const NOTE_R595_EXIT: u32 = 0x4753_0007;
2687:const NOTE_R595_FLUSH: u32 = 0x4753_0008;
2690:fn boot_gsp_rm_r595_phased(
2736:        let _ = retire_r595(gpu_id, pci, ws, dma);
2769:            nv_rs_bringup_note(pci, NOTE_R595_FLUSH, flush.0);
2770:            nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 1, flush.1);
2778:        let _ = retire_r595(gpu_id, pci, ws, dma);
2785:        let _ = retire_r595(gpu_id, pci, ws, dma);
2790:    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
2792:    let mut halted = false;
2796:    let mut flush_touched = false;
2817:            // before GSP-RM starts, which only asserts it (attempts 2 and 3: INIT_DONE
2819:            let flush_pa = st.r595_flush.as_ref().ok_or(-12)?.mapping.address;
2820:            let words = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_sysmem_flush_words(flush_pa)
2822:            flush_touched = true;
2827:                nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 2, rb.0);
2828:                nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 3, rb.1);
2877:        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
2878:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
2975:        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
2984:            // `pRpc->bFatalError` is not cleared by INIT_DONE: a fatal event during the wait
3001:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
3017:                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
3018:                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
3020:            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
3024:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
3038:        halted = unloaded.halted;
3046:        // the suspend / HALTED observations (bit 1 / bit 0).
3050:                NOTE_GSP_UNLOAD,
3058:                NOTE_GSP_UNLOAD_STATE,
3059:                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
3067:            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
3068:            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
3100:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
3104:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
3108:    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
3112:        halted,
3114:        cot_sent && !halted && stop_gsp_engine(lease, family),
3122:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
3128:        if flush_touched {
3139:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
3141:                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
3149:        if !retire_r595(gpu_id, pci, ws, dma) {
3157:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
3159:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
3217:///    `GSP_RUN_CPU_SEQUENCER` (`0x1002`) + `GSP_INIT_DONE` (`0x1001`) RPC handshake loop.
3221:pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
3232:        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
3233:        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
3275:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
3279:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
3389:        dma.flush_backing(&wpr_dma.backing).map_err(|e| e.0)?;
3390:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
3410:            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, outcome.sequencer_cmds_executed);
3411:            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);

exec
/bin/bash -lc 'nl -ba tools/blackwell/decode_r595_notes.py
nl -ba tools/blackwell/vfio_gb202_plan.py' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	#!/usr/bin/env python3
     2	"""Decode the R595 bring-up notes (`bringup note 4753xxxx vvvvvvvv`) of a GB202 attempt log.
     3	
     4	    decode_r595_notes.py reports/blackwell-gb202-r595-attempt-serial.log
     5	
     6	Read-only. Each note appears twice in an attempt log (console + the guest's dmesg grep);
     7	the first occurrence of each id is used. Layout: src/nvidia/kernel/gsp_bringup.rs
     8	(NOTE_*), `gsp_boot_r595::r595_failure_snapshot`, `gsp_fsp::last_response_fields`,
     9	`gsp_boot_r595::diag`.
    10	"""
    11	from __future__ import annotations
    12	
    13	import re
    14	import sys
    15	
    16	STEPS = {1: "start (FSP/COT)", 2: "send GSP_SET_SYSTEM_INFO", 3: "send SET_REGISTRY",
    17	         4: "confirm running (lockdown/FMC/mailbox/CPUCTL)", 5: "link status queue",
    18	         6: "wait INIT_DONE", 7: "done"}
    19	SNAPSHOT = ["step", "status", "MAILBOX0", "MAILBOX1", "RISCV_CPUCTL", "HWCFG2",
    20	            "GSP_FMC_ERROR", "FSP_BOOT_SCRATCH", "elem.seqNum", "elem.elemCount",
    21	            "rpc.header_version", "rpc.length", "rpc.function", "rpc.rpc_result",
    22	            "last_rx_reject", "statq.read_ptr", "statq.write_ptr", "cmdq.write_ptr",
    23	            "cmdq.read_ptr(GSP)", "rx_records", "rx_hist[-4]", "rx_hist[-3]", "rx_hist[-2]",
    24	            "rx_hist[-1]", "load_exec", "fsp.nvdm_type", "fsp.taskId", "fsp.commandNvdmType",
    25	            "fsp.errorCode"]
    26	REJECT = {1: "element count", 2: "incomplete record", 3: "checksum", 4: "sequence",
    27	          5: "RPC length", 6: "consume"}
    28	FUNCS = {0x1001: "GSP_INIT_DONE", 0x1002: "GSP_RUN_CPU_SEQUENCER", 0x1006: "OS_ERROR_LOG",
    29	         0x100c: "UCODE_LIBOS_PRINT", 0x101c: "GSP_LOCKDOWN_NOTICE",
    30	         0x1020: "GSP_POST_NOCAT_RECORD", 0x1025: "FORCED_DRIVER_SHUTDOWN",
    31	         0x1026: "GSP_LOAD_EXEC_GENERIC_BOOTLOADER", 0x1027: "GSP_LOAD_EXEC_HS_BINARY",
    32	         0x1029: "PMU_HALTED", 0x101a: "PFM_REQ_HNDLR_STATE_SYNC_CALLBACK", 0x41: "GET_GSP_STATIC_INFO", 0x48: "GSP_SET_SYSTEM_INFO",
    33	         0x49: "SET_REGISTRY", 0x47: "CONTINUATION_RECORD"}
    34	
    35	
    36	def main(path: str) -> int:
    37	    notes: dict[int, int] = {}
    38	    order: list[int] = []
    39	    unload: list[int] = []
    40	    seen: set[tuple[str, str, int, int]] = set()
    41	    pat = r"\[\s*([0-9.]+)\] \S+ (\S+): bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})"
    42	    for m in re.finditer(pat, open(path, errors="replace").read()):
    43	        k, v = int(m.group(3), 16), int(m.group(4), 16)
    44	        # The guest replays dmesg after the open: same timestamp, BDF, id and value.
    45	        rec = (m.group(1), m.group(2), k, v)
    46	        if rec in seen:
    47	            continue
    48	        seen.add(rec)
    49	        if k == 0x47530001:  # stages repeat legitimately; keep them in order
    50	            order.append(v)
    51	        if k == 0x47530005:  # unload status, then teardown verdict (dead000x)
    52	            unload.append(v)
    53	        notes.setdefault(k, v)
    54	    print("stages:", order)
    55	    print("unload result / teardown verdict notes (0x47530005):",
    56	          " ".join(f"0x{v:08x}" for v in unload))
    57	    for k, label in [(0x47530002, "fw family"), (0x47530003, "fw size/err"),
    58	                     (0x47530023, "guest-info version (major<<8|minor)"),
    59	                     (0x47530020, "static info: FB MiB"),
    60	                     (0x47530021, "static info: hInternalClient"),
    61	                     (0x47530022, "POST-INIT FAILURE status (primary boot error)"),
    62	                     (0x47530006, "unload state (b0 halted, b1 suspended)")]:
    63	        if k in notes:
    64	            print(f"{label}: 0x{notes[k]:08x}")
    65	    if 0x47530007 in notes:
    66	        v = notes[0x47530007]
    67	        phases = {0: "entry (bootstrap/claim/recovery latch/firmware)", 1: "admission", 2: "prepare (alloc/staging)", 3: "pre-boot checks",
    68	                  4: "bus master", 5: "boot (FSP/COT .. unload)", 6: "teardown"}
    69	        print("boot exit (0x47530007):", "success" if v == 0 else
    70	              f"phase {v >> 16} {phases.get(v >> 16, '?')}, errno -{v & 0xffff}")
    71	    else:
    72	        print("boot exit (0x47530007): missing (the boot never returned, or an older module)")
    73	    fl = [notes.get(0x47530008 + i) for i in range(4)]
    74	    if any(v is not None for v in fl):
    75	        f = lambda v: "missing" if v is None else f"0x{v:08x}"
    76	        print(f"FB hub sysmem flush: at admission LO {f(fl[0])} HI {f(fl[1])} (must be 0/0); "
    77	              f"programmed readback LO {f(fl[2])} HI {f(fl[3])}")
    78	    verdicts = {0xdead0001: "parked: COT sent, HALTED not seen", 0xdead0002: "clock-boost disable failed",
    79	                0xdead0003: "buffer release failed (parked)", 0xdead0004: "bus-master clear failed",
    80	                0xdead0005: "clock-boost disable skipped: register lock unavailable",
    81	                0xdead0006: "sysmem-flush registers not restored (parked)"}
    82	    for v in unload:
    83	        if v in verdicts:
    84	            print(f"  0x{v:08x}: {verdicts[v]}")
    85	    snap = [notes.get(0x47530030 + i) for i in range(len(SNAPSHOT))]
    86	    if snap[0] is not None:
    87	        print("-- R595 failure snapshot --")
    88	        for name, v in zip(SNAPSHOT, snap):
    89	            if v is None:
    90	                continue
    91	            extra = ""
    92	            if v == 0xfffffffe and name in ("MAILBOX0", "MAILBOX1", "RISCV_CPUCTL"):
    93	                extra = "not read (GSP target mask still held by FSP)"
    94	            elif name == "step":
    95	                extra = STEPS.get(v, "?")
    96	            elif name in ("rpc.function",) or name.startswith("rx_hist"):
    97	                extra = FUNCS.get(v, "")
    98	            elif name == "last_rx_reject" and v:
    99	                extra = f"{REJECT.get(v >> 24, '?')}, elemCount {(v >> 16) & 0xff}, seq {v & 0xffff}"
   100	            elif name == "fsp.nvdm_type" and v == 0xff:
   101	                extra = "response unavailable (none received, or unparsable)"
   102	            elif name == "load_exec" and v:
   103	                extra = f"{v >> 16} request(s), last {FUNCS.get(v & 0xffff, hex(v & 0xffff))}"
   104	            print(f"  {name:22} 0x{v:08x} {extra}")
   105	    ev = [notes.get(0x47530050 + i) for i in range(40)]
   106	    if any(w is not None for w in ev):
   107	        print("-- boot events --")
   108	        fmt = lambda w: "missing" if w is None else str(w)
   109	        print(f"  load_exec 0x{ev[0] or 0:08x}, OS_ERROR_LOG count {fmt(ev[1])}, "
   110	              f"exceptType/Xid {fmt(ev[2])}, prev Xid {fmt(ev[3])}")
   111	        text = b""
   112	        complete = True
   113	        for w in ev[4:20]:
   114	            if w is None:
   115	                complete = False
   116	                break
   117	            text += w.to_bytes(4, "little")
   118	        text = text.split(b"\0")[0]
   119	        tail = "" if complete else " [incomplete: words missing]"
   120	        print(f"  first error text: {text.decode(errors='replace')!r}{tail}")
   121	        hs = ev[20:40]
   122	        if any(hs):
   123	            names = ["imemPhysAddr.lo", "imemPhysAddr.hi", "dmemPhysAddr.lo", "dmemPhysAddr.hi",
   124	                     "reserved64", "reserved64", "reserved64", "reserved64", "ucodeImemVA",
   125	                     "ucodeImemPA", "ucodeImemSize", "ucodeDmemVA", "ucodeDmemPA",
   126	                     "ucodeDmemSize", "hsSigDmemAddr", "engineIdMask", "ucodeId",
   127	                     "reserved32", "reserved32", "reserved32"]
   128	            print("  first GSP_LOAD_EXEC_HS_BINARY params:")
   129	            for n, w in zip(names, hs):
   130	                print(f"    {n:16} {'missing' if w is None else f'0x{w:08x}'}")
   131	    diag = [notes.get(0x47530010 + i) for i in range(8)]
   132	    if diag[0] is not None:
   133	        names = ["stage", "status", "FSP_BOOT_SCRATCH", "GSP_FMC_ERROR", "MAILBOX0", "MAILBOX1",
   134	                 "HWCFG2", "RISCV_CPUCTL"]
   135	        print("-- GB20x FSP diag --")
   136	        for n, d in zip(names, diag):
   137	            if d is None:
   138	                print(f"  {n:16} missing")
   139	            elif d == 0xfffffffe and (n in ("MAILBOX0", "MAILBOX1", "RISCV_CPUCTL")
   140	                                      or diag[0] == 1):  # SigningMaterial: nothing captured
   141	                print(f"  {n:16} not read" + (" (GSP target mask still held by FSP)"
   142	                                               if diag[0] != 1 else " (refused before GPU access)"))
   143	            else:
   144	                print(f"  {n:16} 0x{d:08x}")
   145	    return 0
   146	
   147	
   148	if __name__ == "__main__":
   149	    sys.exit(main(sys.argv[1]))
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
   205	    text = log.read_text(errors="replace") if log.is_file() else ""
   206	    # The serial console is shared: a kernel message can land in the middle of a guest
   207	    # line ("GB202_R595_OPEN_" + "[ 4.93] nvidia_rs ...\n" + "RC=0", attempt 4). Remove a
   208	    # kernel message that starts mid-line, which rejoins the guest line; nothing else changes.
   209	    text = text.replace("\r\n", "\n").replace("\r", "\n")
   210	    text = re.sub(r"(?<=[^\n])\[\s*\d+\.\d+\] [^\n]*\n", "", text)
   211	    rc = rd(rc_file)
   212	    opens = re.findall(r"^GB202_R595_OPEN_RC=(\d+)\s*$", text, re.M)
   213	    verdicts = re.findall(r"^GB202_R595_ATTEMPT_(PASS|FAIL)\s*$", text, re.M)
   214	    # Only what the guest printed after it started this attempt counts.
   215	    start = text.find("GB202_R595_ATTEMPT_START")
   216	    fresh = text[start:] if start >= 0 else ""
   217	    stage3 = re.search(r"\S+ \d{4}:[0-9a-f]{2}:[0-9a-f]{2}\.\d: bringup note 47530001 00000003\b", fresh)
   218	    # Exactly one open (exit 0), exactly one verdict (PASS), the stage-3 note, QEMU exit 0.
   219	    ok = rc == "0" and opens == ["0"] and verdicts == ["PASS"] and stage3 is not None
   220	    notes = re.findall(r"bringup note (4753\w{4} \w{8})", text)
   221	    print(json.dumps({"verdict": "PASS" if ok else "FAIL", "qemu_rc": rc, "notes": notes}, indent=2))
   222	    return 0 if ok else 1
   223	
   224	
   225	def main() -> int:
   226	    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
   227	        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   228	    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
   229	    ap.add_argument("--gpu", default=GPU)
   230	    ap.add_argument("--level", type=int, default=1, help="bring-up level for the attempt (1..8)")
   231	    ap.add_argument("--json", action="store_true")
   232	    a = ap.parse_args()
   233	    if not 1 <= a.level <= 8:
   234	        ap.error("level must be 1..8 (9 installs a live session, not supported for R595)")
   235	    pf = preflight(a.gpu)
   236	    # The archived /init decides the level the guest will use.
   237	    if pf["checks"].get("archive", {}).get("init_level") != str(a.level):
   238	        pf["problems"].append(f"archived /init is not built for bring-up level {a.level}")
   239	    out = {"preflight": pf, "plan": plan(a.gpu, pf, a.level), "ready": not pf["problems"]}
   240	    if a.json:
   241	        print(json.dumps(out, indent=2))
   242	    else:
   243	        print(json.dumps(pf, indent=2))
   244	        print("\n".join(out["plan"]))
   245	        print("READY" if out["ready"] else f"NOT READY: {len(pf['problems'])} problem(s)")
   246	    return 0 if out["ready"] else 1
   247	
   248	
   249	if __name__ == "__main__":
   250	    raise SystemExit(main())

exec
/bin/bash -lc "ls -1 reports | grep -iE 'gb202|round-3'
ls -la tools/blackwell
find . -name 'run-attempt.sh'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
blackwell-gb202-oracle-analysis.md
blackwell-gb202-oracle-patch.diff
blackwell-gb202-oracle-serial.log
blackwell-gb202-r595-attempt-1-analysis.md
blackwell-gb202-r595-attempt-1-serial.log
blackwell-gb202-r595-attempt-2-analysis.md
blackwell-gb202-r595-attempt-2-serial.log
blackwell-gb202-r595-attempt-3-analysis.md
blackwell-gb202-r595-attempt-3-serial.log
blackwell-gb202-r595-attempt-4-analysis.md
blackwell-gb202-r595-attempt-4-serial.log
blackwell-gb202-r595-attempt-serial.log
blackwell-gb202-r595-attempt1-serial.log
total 160
drwxrwxr-x 3 darask darask  4096 Dec  4 13:01 .
drwxrwxr-x 4 darask darask 36864 Dec  4 10:28 ..
drwxrwxr-x 2 darask darask  4096 Dec  4 13:01 __pycache__
-rw-rw-r-- 1 darask darask   774 Dec  3 05:59 build.sh
-rw-rw-r-- 1 darask darask  5352 Dec  4 13:42 build_gb202_initramfs.sh
-rwxrwxr-x 1 darask darask  5540 Dec  4 13:42 build_gb202_oracle_initramfs.sh
-rw-rw-r-- 1 darask darask  3589 Dec  3 16:49 compare.py
-rw-rw-r-- 1 darask darask  8023 Dec  4 13:43 decode_r595_notes.py
-rw-rw-r-- 1 darask darask  1865 Dec  3 06:02 gpu_busy.c
-rw-rw-r-- 1 darask darask  5581 Dec  3 05:59 h2d_sweep.c
-rw-rw-r-- 1 darask darask  2691 Dec  2 11:50 hymt3_bench.py
-rw-rw-r-- 1 darask darask  2513 Dec  3 17:10 link_watch.sh
-rw-rw-r-- 1 darask darask 14139 Dec  2 10:56 llm_driver_bench.c
-rw-rw-r-- 1 darask darask   790 Dec  2 10:55 llm_kernels.cu
-rw-rw-r-- 1 darask darask 16285 Dec  4 13:12 oracle_diff.py
-rw-rw-r-- 1 darask darask  5185 Dec  3 17:11 rerun_after_iommu_pt.sh
-rw-rw-r-- 1 darask darask 13283 Dec  4 14:01 vfio_gb202_plan.py
./run-attempt.sh

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2150,2235p;2634,2657p;2690,2841p;2880,3170p;3220,3302p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
  2167	        Ok(())
  2168	    }
  2169	    fn now_us(&mut self) -> Option<u64> {
  2170	        Some(crate::clock::LinuxClock.monotonic_ns() / 1000)
  2171	    }
  2172	}
  2173	
  2174	/// Releases every buffer the R595 boot allocated, payloads included. Returns `false` if
  2175	/// any buffer failed to release; those stay in their workspace slots (Codex J13), so the
  2176	/// caller must keep the workspace and its DMA context (`retire_r595`).
  2177	#[inline(never)]
  2178	fn release_r595(ws: &mut GspWorkspace, dma: &mut LinuxDma) -> bool {
  2179	    // One at a time: gathering the `Option<DmaBuffer>`s in an array costs a 1.2 KiB frame
  2180	    // and a `memcpy`.
  2181	    let mut ok = release_slot(&mut ws.r595_queue, dma);
  2182	    for slot in ws.r595_queue_pages.iter_mut() {
  2183	        ok &= release_slot(slot, dma);
  2184	    }
  2185	    ok &= release_slot(&mut ws.r595_libos, dma);
  2186	    ok &= release_slot(&mut ws.r595_rmargs, dma);
  2187	    ok &= release_slot(&mut ws.r595_state_monitor, dma);
  2188	    ok &= release_slot(&mut ws.r595_flush, dma);
  2189	    ok &= release_slot(&mut ws.r595_wpr, dma);
  2190	    ok &= release_slot(&mut ws.r595_fmc_image, dma);
  2191	    ok &= release_slot(&mut ws.r595_fmc_params, dma);
  2192	    ok &= release_slot(&mut ws.r595_notify, dma);
  2193	    ok &= release_slot(&mut ws.bootloader_dma, dma);
  2194	    ok &= release_slot(&mut ws.crash_report_dma, dma);
  2195	    ok &= release_slot(&mut ws.signature_dma, dma);
  2196	    ok &= release_slot(&mut ws.radix3_dma, dma);
  2197	    for slot in ws.r595_logs.iter_mut() {
  2198	        ok &= release_slot(slot, dma);
  2199	    }
  2200	    for slot in ws.radix3_data.iter_mut() {
  2201	        ok &= release_slot(slot, dma);
  2202	    }
  2203	    ok
  2204	}
  2205	
  2206	/// Frees an R595 boot's memory once nothing on the device can address it (COT never sent,
  2207	/// or GSP confirmed halted). Any buffer that fails to release, or a DMA context that fails
  2208	/// to close, keeps the whole workspace and context owned in the parking table (as "cleanup
  2209	/// pending", which blocks a new boot of this GPU) instead of dropping descriptors or
  2210	/// leaking an open context unowned. Returns whether everything was freed.
  2211	#[inline(never)]
  2212	fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
  2213	    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
  2214	        drop(ws);
  2215	        return true;
  2216	    }
  2217	    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
  2218	    park_r595(gpu_id, ws, dma, false);
  2219	    false
  2220	}
  2221	
  2222	/// Allocates and fills the R595 boot memory (steps 1–2 of `gsp_boot_r595`): queue block,
  2223	/// LibOS init arguments, `RMARGS`, log buffers. Leaves the CPU queue state in
  2224	/// `ws.r595_q` and the bus addresses in `ws.r595_addrs`.
  2225	#[inline(never)]
  2226	fn prepare_r595_dma(
  2227	    ws: &mut GspWorkspace,
  2228	    dma: &mut LinuxDma,
  2229	    fw_family: GspFirmwareChipFamily,
  2230	    layout: &SharedQueueLayout,
  2231	) -> Result<(), i32> {
  2232	    let v = LibosVersion::for_family(fw_family).ok_or(-95)?;
  2233	    ws.r595_wpr = Some(DmaBuffer::allocate(dma, GSP_WPR_META_DMA_BYTES)?);
  2234	    if layout.total_bytes() != (R595_QUEUE_PAGES as u64) * 0x1000 {
  2235	        return Err(-22);
  2634	/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
  2635	/// because R595 has no live RPC session yet (level >= 9 then reports `-EOPNOTSUPP`). If
  2636	/// the engine cannot be confirmed stopped, the buffers are kept (a device may still DMA
  2637	/// into them) and `-EIO` is returned.
  2638	#[inline(never)]
  2639	fn boot_gsp_rm_r595(
  2640	    lease: &GpuLease,
  2641	    boot_id: BootId,
  2642	    fw_family: GspFirmwareChipFamily,
  2643	    family: ArchFamily,
  2644	    loaded: &LoadedGspFirmware,
  2645	    level: u32,
  2646	) -> Result<(), i32> {
  2647	    let mut phase = R595Phase::Admission;
  2648	    let r = boot_gsp_rm_r595_phased(lease, boot_id, fw_family, family, loaded, level, &mut phase);
  2649	    // Terminal note for every exit, after retirement or parking (Codex round 16): 0 on
  2650	    // success, else phase << 16 | -errno.
  2651	    note_r595_exit(lease.pci_token(), phase as u32, r);
  2652	    r
  2653	}
  2654	
  2655	/// `NOTE_R595_EXIT`: 0 on success, else `phase << 16 | -errno`. Phase 0 is the R595 entry
  2656	/// before `boot_gsp_rm_r595` (bootstrap availability, boot claim, recovery latch,
  2657	/// firmware request).
  2690	fn boot_gsp_rm_r595_phased(
  2691	    lease: &GpuLease,
  2692	    boot_id: BootId,
  2693	    fw_family: GspFirmwareChipFamily,
  2694	    family: ArchFamily,
  2695	    loaded: &LoadedGspFirmware,
  2696	    level: u32,
  2697	    phase: &mut R595Phase,
  2698	) -> Result<(), i32> {
  2699	    let pci = lease.pci_token();
  2700	    let Some(class) = GspBootstrapClass::from_fw_family(fw_family) else {
  2701	        return Err(-95);
  2702	    };
  2703	    let _ = class;
  2704	    if !r595_bootstrap_available(fw_family) {
  2705	        return Err(-95);
  2706	    }
  2707	    // A previous boot left memory the device may still address: never re-enable mastering
  2708	    // or boot again until the GPU has been reset (stock marks it for recovery as well).
  2709	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  2710	    if r595_recovery_required(gpu_id) {
  2711	        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
  2712	    }
  2713	    // Every failure from here on may park the workspace and DMA context. Admit the boot
  2714	    // only if a parking slot is free, so a park never falls into the overflow path that
  2715	    // forgets its owner (Codex K3). The boot claim keeps it free until the boot returns.
  2716	    if !r595_park_slot_free() {
  2717	        return Err(-16);
  2718	    }
  2719	    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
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
  2880	            dma: &mut dma,
  2881	            buf: state.r595_queue.as_ref(),
  2882	            pages: &state.r595_queue_pages,
  2883	            len: layout.total_bytes() as usize,
  2884	        };
  2885	        let mut host = R595Host {
  2886	            regs: &mut guard,
  2887	            reg_save_area: [0; 8],
  2888	        };
  2889	        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
  2890	            system_info: &state.r595_sysinfo,
  2891	            registry: &state.r595_registry[..state.r595_registry_len],
  2892	        };
  2893	        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
  2894	            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
  2895	            fmc_hash384: fmc.hash384,
  2896	            fmc_signature: fmc.signature,
  2897	            fmc_public_key: fmc.public_key,
  2898	            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
  2899	            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
  2900	            app_version: 0,
  2901	            clock_boost_supported: clock_boost,
  2902	            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
  2903	        };
  2904	        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
  2905	            inp,
  2906	            pkt: &mut state.r595_fsp_pkt,
  2907	            cot: &mut state.r595_cot,
  2908	            touched: false,
  2909	            diag: Default::default(),
  2910	            cot_sent: false,
  2911	            target_mask_released: false,
  2912	        };
  2913	        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
  2914	        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
  2915	            &mut host,
  2916	            &mut bootstrap,
  2917	            rpcs,
  2918	            &mut state.r595_q,
  2919	            &mut mem,
  2920	            &layout,
  2921	            &mut state.r595_elem,
  2922	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  2923	            &mut step,
  2924	        );
  2925	        if let Err(e) = ran {
  2926	            // Which step failed, its raw status, the GSP/FSP registers and the queue element
  2927	            // in hand (attempt-1 analysis: a post-COT failure left no other evidence).
  2928	            note_r595_failure(
  2929	                pci,
  2930	                &mut host,
  2931	                step,
  2932	                e,
  2933	                &state.r595_elem,
  2934	                &state.r595_q,
  2935	                &*bootstrap.pkt,
  2936	                bootstrap.target_mask_released,
  2937	            );
  2938	            // GSP-RM ran (queues linked): dump what it read and logged, for the paired
  2939	            // comparison with the stock oracle capture.
  2940	            if step as u32 >= nv_rs_core::gpu::gsp_boot_r595::R595Step::LinkStatusQueue as u32 {
  2941	                let mut tags: [&[u8]; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS] =
  2942	                    [b""; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
  2943	                if let Some(v) = LibosVersion::for_family(fw_family) {
  2944	                    for (t, r) in tags.iter_mut().zip(nv_rs_core::gpu::gsp_boot_args::log_regions(v)) {
  2945	                        *t = r.tag;
  2946	                    }
  2947	                }
  2948	                dump_r595_failure_memory(
  2949	                    pci,
  2950	                    &mut mem,
  2951	                    &state.r595_logs,
  2952	                    &tags,
  2953	                    &state.r595_rmargs_page,
  2954	                    &state.r595_libos_page,
  2955	                    &state.r595_fmc_params_page,
  2956	                    layout.statq_offset() as usize,
  2957	                );
  2958	            }
  2959	        }
  2960	        touched = bootstrap.touched;
  2961	        cot_sent = bootstrap.cot_sent;
  2962	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  2963	            // Registers only now, after every cached note was emitted.
  2964	            bootstrap.capture_diag(&mut host);
  2965	            note_gb20x_diag(pci, &bootstrap.diag);
  2966	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  2967	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  2968	                r595_latch_recovery(gpu_id);
  2969	            }
  2970	        }
  2971	        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
  2972	            r595_latch_recovery(gpu_id);
  2973	        }
  2974	        let done = ran.map_err(status_errno)?;
  2975	        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
  2976	        if done.reset_required_events != 0 {
  2977	            r595_latch_recovery(gpu_id);
  2978	        }
  2979	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  2980	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  2981	        // rest, as stock does; the unload below runs either way.
  2982	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  2983	            sequence: done.next_rpc_sequence,
  2984	            // `pRpc->bFatalError` is not cleared by INIT_DONE: a fatal event during the wait
  2985	            // refuses further RPCs (`_kgspRpcSanityCheck`); the unload still awaits HALTED.
  2986	            fatal: done.reset_required_events != 0,
  2987	        };
  2988	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  2989	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  2990	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  2991	            &mut host,
  2992	            &mut state.r595_q,
  2993	            &mut mem,
  2994	            &mut state.r595_elem,
  2995	            &mut rpc,
  2996	            &mut state.r595_guest_info,
  2997	            send,
  2998	            reply,
  2999	        )
  3000	        .and_then(|(major, minor)| {
  3001	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  3002	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  3003	                &mut host,
  3004	                &mut state.r595_q,
  3005	                &mut mem,
  3006	                &mut state.r595_elem,
  3007	                &mut rpc,
  3008	                send,
  3009	                reply,
  3010	                &mut state.r595_static_info,
  3011	            )
  3012	        });
  3013	        let info = &state.r595_static_info;
  3014	        match &post_init {
  3015	            Ok(()) => unsafe {
  3016	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  3017	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  3018	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  3019	            },
  3020	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  3021	        }
  3022	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  3023	            keep = Some(rpc);
  3024	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  3025	            return Ok(());
  3026	        }
  3027	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  3028	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  3029	        // awaited. A clean halt lets the buffers go back.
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
  3117	        // A failed boot does not leave bus mastering on (Codex round 17): nothing may
  3118	        // address the buffers about to be freed. A failed clear is noted.
  3119	        if res.is_err() && unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3120	            // Mastering could not be confirmed off: never free what the device might still
  3121	            // address. Keep everything owned and require a reset (Codex round 18).
  3122	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3123	            park_r595(gpu_id, ws, dma, true);
  3124	            return Err(res.err().unwrap_or(-5));
  3125	        }
  3126	        // The flush page is about to be freed: the FB hub must verifiably name nothing again
  3127	        // (the reset pair this boot was admitted with).
  3128	        if flush_touched {
  3129	            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
  3130	                let mut host = R595Host {
  3131	                    regs: &mut guard,
  3132	                    reg_save_area: [0; 8],
  3133	                };
  3134	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
  3135	            });
  3136	            if restored != Some((0, 0)) {
  3137	                // The register may still name the page: keep it (and everything) owned, and
  3138	                // stop the function from mastering whatever an unload left running.
  3139	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  3140	                if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3141	                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3142	                }
  3143	                park_r595(gpu_id, ws, dma, true);
  3144	                return Err(res.err().unwrap_or(-5));
  3145	            }
  3146	        }
  3147	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  3148	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  3149	        if !retire_r595(gpu_id, pci, ws, dma) {
  3150	            return Err(res.err().unwrap_or(-5));
  3151	        }
  3152	    } else {
  3153	        // The COT may have been published and the halt is unconfirmed: contain (no new
  3154	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  3155	        // BME clear is noted; the memory stays owned either way.
  3156	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3157	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3158	        }
  3159	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  3160	        park_r595(gpu_id, ws, dma, true);
  3161	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  3162	        return Err(res.err().unwrap_or(-5));
  3163	    }
  3164	    match res {
  3165	        // Without a live R595 session the boot was torn down again.
  3166	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  3167	        other => other,
  3168	    }
  3169	}
  3170	
  3220	#[inline(never)]
  3221	pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
  3222	    let family = boot_id.arch_family().ok_or(-95)?;
  3223	    if !family.uses_gsp_rm() {
  3224	        return Err(-95);
  3225	    }
  3226	    let fw_family = GspFirmwareChipFamily::from_boot_id(&boot_id);
  3227	    if fw_family == GspFirmwareChipFamily::Null {
  3228	        return Err(-95);
  3229	    }
  3230	    let pci = lease.pci_token();
  3231	    unsafe {
  3232	        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
  3233	        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
  3234	    }
  3235	    // Preserve software-only no-write gate when bringup=0.
  3236	    if level == 0 {
  3237	        return Err(-95);
  3238	    }
  3239	
  3240	    // A live session already owns this GPU's GSP, so a second open of the node must reuse
  3241	    // it. Booting again would hand GSP a second set of payload addresses, and
  3242	    // `GspSessionPool::install` would then tear down (reset included) the session it had
  3243	    // just created, publishing a session whose engine is stopped.
  3244	    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3245	        return Ok(());
  3246	    }
  3247	
  3248	    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
  3249	    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
  3250	    if gsp_abi() == GspAbiVersion::R595
  3251	        && !r595_bootstrap_available(fw_family)
  3252	    {
  3253	        note_r595_exit(pci, 0, Err(-95));
  3254	        return Err(-95);
  3255	    }
  3256	    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
  3257	    // decided before the firmware request and held until the boot returns.
  3258	    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
  3259	        let Some(claim) = R595BootClaim::take() else {
  3260	            note_r595_exit(pci, 0, Err(-16));
  3261	            return Err(-16);
  3262	        };
  3263	        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3264	            note_r595_exit(pci, 0, Err(-16));
  3265	            return Err(-16);
  3266	        }
  3267	        Some(claim)
  3268	    } else {
  3269	        None
  3270	    };
  3271	
  3272	    // Request firmware in sleepable process context before locking registers.
  3273	    let loaded = match unsafe { LoadedGspFirmware::request(pci, fw_family) } {
  3274	        Ok(fw) => {
  3275	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
  3276	            fw
  3277	        }
  3278	        Err(err) => {
  3279	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
  3280	            if gsp_abi() == GspAbiVersion::R595 {
  3281	                note_r595_exit(pci, 0, Err(err));
  3282	            }
  3283	            return Err(err);
  3284	        }
  3285	    };
  3286	
  3287	    if gsp_abi() == GspAbiVersion::R595 {
  3288	        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
  3289	    }
  3290	
  3291	    let mut ws = HeapWorkspace::allocate()?;
  3292	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  3293	    let wpr_dma = DmaBuffer::allocate(&mut dma, GSP_WPR_META_DMA_BYTES)?;
  3294	    let cmdq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
  3295	        Ok(b) => b,
  3296	        Err(e) => {
  3297	            wpr_dma.release(&mut dma);
  3298	            let _ = dma.close_in_place();
  3299	            return Err(e);
  3300	        }
  3301	    };
  3302	    let msgq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {

exec
/bin/bash -lc 'nl -ba run-attempt.sh
nl -ba tools/blackwell/build_gb202_initramfs.sh | tail -100
ls -la target/vm-gb202
nl -ba reports/blackwell-gb202-r595-attempt-3-analysis.md | head -140
nl -ba reports/blackwell-gb202-oracle-analysis.md | head -140' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	#!/bin/bash
     2	cd /mnt/6tb/nvdriver
     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
     4	echo $? > target/vm-gb202/qemu.rc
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
    42	verdict=FAIL
    43	bdf=""
    44	for d in /sys/bus/pci/devices/*; do
    45	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
    46	done
    47	if [ -z "\$bdf" ]; then
    48	    echo GB202_R595_NO_GPU
    49	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
    50	    node=/dev/nvidia-rs-\$bdf
    51	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
    52	    if [ -c \$node ]; then
    53	        # The single first-open; its result is reported, never retried.
    54	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
    55	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
    56	        echo GB202_R595_CONFIG_BEGIN
    57	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
    58	        else echo GB202_R595_CONFIG_READ_FAIL; fi
    59	        echo GB202_R595_CONFIG_END
    60	        dmesg | grep "bringup note 4753" || true
    61	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    62	        # Literal match (-F): the BDF's dots are not wildcards.
    63	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
    64	            verdict=PASS
    65	        fi
    66	    else
    67	        echo GB202_R595_NO_NODE
    68	        dmesg | grep "bringup note 4753" || true
    69	    fi
    70	else
    71	    echo GB202_R595_INSMOD_FAIL
    72	fi
    73	echo GB202_R595_ATTEMPT_\$verdict
    74	sync
    75	poweroff -f
    76	INIT
    77	chmod +x "$FS/init"
    78	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
    79	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
    80	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
    81	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
    82	gzip -t "$OUT/initramfs.cpio.gz.tmp"
    83	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
    84	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
    85	sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
    86	echo "${GATE:-0}" > "$OUT/gate"
    87	echo "$LEVEL" > "$OUT/level"
    88	# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
    89	# Keep the auditor's full report: it records `module_sha256` of the audited object. The
    90	# tracked copy in reports/ is restored afterwards (the gate owns that file).
    91	rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
    92	if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
    93	    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
    94	    # there (committed or locally edited) and put it back afterwards.
    95	    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
    96	    SAVED="$OUT/report.saved"
    97	    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
    98	    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
    99	        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
   100	        cp "$REPORT" "$OUT/audit-report.json"
   101	    fi
   102	    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
   103	fi
   104	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
   105	echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"
total 65136
drwxrwxr-x  3 darask darask     4096 Dec  4 13:49 .
drwxrwxr-x 30 darask darask     4096 Dec  4 12:25 ..
-rw-rw-r--  1 darask darask    10104 Dec  4 13:49 audit-report.json
-rw-rw-r--  1 darask darask      632 Dec  4 13:49 audit.json
-rw-rw-r--  1 darask darask      632 Dec  4 13:49 audit.txt
-rw-rw-r--  1 darask darask       65 Dec  4 13:49 firmware.sha256
-rw-rw-r--  1 darask darask        2 Dec  4 13:49 gate
-rw-rw-r--  1 darask darask 66639245 Dec  4 13:49 initramfs.cpio.gz
-rw-rw-r--  1 darask darask        2 Dec  4 13:49 level
-rw-rw-r--  1 darask darask       65 Dec  4 13:49 module.sha256
-rw-rw-r--  1 darask darask        2 Dec  4 14:00 qemu.rc
drwxrwxr-x  8 darask darask     4096 Dec  4 13:49 root
     1	# GB202 R595 attempt 3: analysis (2026-12-04)
     2	
     3	Run details:
     4	- Approved at 13:24 JST. The operator ran `run-attempt.sh`.
     5	- Module `a30dda73…`: the attempt-2 build plus the oracle-driven `GspSystemInfo` fixes
     6	  (`reports/blackwell-gb202-oracle-analysis.md`).
     7	- Same guest as before. QEMU rc 0.
     8	- `vfio_gb202_plan.py --score`: **FAIL**.
     9	
    10	Logs:
    11	- This run: `reports/blackwell-gb202-r595-attempt-serial.log`
    12	- Attempt 2: `reports/blackwell-gb202-r595-attempt-2-serial.log`
    13	
    14	## Result: identical to attempt 2
    15	
    16	| Evidence | Attempt 2 | Attempt 3 |
    17	|---|---|---|
    18	| Stages | 1, 2 | 1, 2 |
    19	| FSP COT response | type 0x15, cmd 0x14, errorCode 0 | same |
    20	| GSP-FMC / RISC-V | FMC_ERROR 0, MAILBOX0 0, CPUCTL 0x180 (active) | same |
    21	| Status queue | 6 records: `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | same |
    22	| INIT_DONE `rpc_result` | **0x40** (`NV_ERR_INVALID_STATE`) | **0x40** |
    23	| Rejects / `OS_ERROR_LOG` / `LOAD_EXEC` | none | none |
    24	| Exit | `47530007 00050005` (boot phase, −EIO), `dead0001` (parked) | same |
    25	
    26	The `GspSystemInfo` fixes changed nothing observable. Those fields were real divergences from
    27	stock, and they are now byte-identical with stock (927 of 944 bytes compared independently).
    28	But they were not what GSP-RM rejected, or not the only thing.
    29	
    30	## What is now known to be equal to stock in this guest
    31	
    32	- **Every init RPC GSP-RM receives:**
    33	  - `GSP_SET_SYSTEM_INFO` (oracle byte test)
    34	  - `SET_REGISTRY` (1454 bytes identical, same order)
    35	  - both element headers and RPC headers (version `0x03000000`, signature, `rpc_result` and
    36	    `rpc_result_private` sentinel `0xffffffff`, seq 0 then 1, one element each)
    37	- **`GspFwWprMeta`:** identical apart from the image-derived sizes, which match for the real
    38	  firmware.
    39	- **The guest itself:** stock initialises GSP-RM there (oracle `open_ok`, INIT_DONE 0).
    40	
    41	## What is not yet compared (Codex round 27, R6)
    42	
    43	These are inputs GSP-RM reads directly from memory rather than from queue messages. The oracle
    44	patch did not capture them:
    45	
    46	1. `GSP_ARGUMENTS_CACHED` (RMARGS): message-queue init args, SR args, `gpuInstance`,
    47	   `bDmemStack`, profiler, sysmem heap and the RM state-monitor buffer. Our encoder follows
    48	   `kgspPopulateGspRmInitArgs_IMPL`, but has never been compared against a live stock page.
    49	2. The LibOS init-args array: memory regions, IDs, sizes and targets for the logs, RMARGS and
    50	   so on.
    51	3. `GSP_FMC_BOOT_PARAMS`, the page FSP and GSP-FMC consume: the WPR meta and boot-args targets,
    52	   offsets and sizes.
    53	4. The shared queue page table and the queue headers, as GSP-RM finds them before boot.
    54	5. **GSP-RM's own LibOS log rings (`LOGINIT`, `LOGRM`).** We cannot print the format strings
    55	   because no log ELF exists for Linux. Each record still carries a call-site ID
    56	   (`meta_offset`) and its arguments. Stock and ours run the same firmware, so the first
    57	   record where the two streams differ marks where GSP-RM's init diverges. Its arguments
    58	   probably carry the failing value.
    59	6. **The three `UCODE_LIBOS_PRINT` payloads** we receive just before INIT_DONE. We discard
    60	   them today.
    61	
    62	## Root cause found offline: the FB hub sysmem flush buffer
    63	
    64	While reading what stock does before the GSP boot that we skip, one item matches the failure
    65	exactly:
    66	
    67	- **What stock does.** Kernel RM runs as a GSP client. In `kmemsysConstructEngine` it calls
    68	  `kmemsysInitFlushSysmemBuffer_GA100`, which allocates one sysmem page. It then calls
    69	  `kmemsysProgramSysmemFlushBuffer_GB10B` (GB202 binds the GB10B HAL), which writes that page's
    70	  address to `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI/LO` (0x8a1d5c / 0x8a1d58). This happens
    71	  long before GSP boots.
    72	- **What GSP-RM does.** The stock comment in `kmemsysInitMemoryStateLocked` reads: *"RM
    73	  offloaded to ucode won't program the register itself but will assert that its contents are
    74	  valid"*. `kmemsysAssertSysmemFlushBufferValid_GB10B` returns **`NV_ERR_INVALID_STATE` when
    75	  both registers are zero**.
    76	- **What we did.** Our R595 path never programmed them. After the reset between runs they are
    77	  zero, so GSP-RM's memory-system init fails with exactly the `0x40` that INIT_DONE carried in
    78	  attempts 2 and 3. The `GspSystemInfo` fixes could not have changed that.
    79	
    80	### Fix (offline)
    81	
    82	- `gsp_boot_gb20x::gb20x_program_sysmem_flush` and `gb20x_restore_sysmem_flush`:
    83	  - write HI then LO, as stock does
    84	  - require 256-byte alignment (`kmemsysGetFlushSysmemBufferAddrShift_GB10B` = 8)
    85	  - mask HI to 20 bits
    86	  - return the previous values
    87	  - unit-tested
    88	- `gsp_bringup.rs`:
    89	  - a 4 KiB workspace page `r595_flush`, allocated with the other R595 buffers; stock fails the
    90	    attach without it, and so does this
    91	  - programmed after bus mastering and before the FSP boot
    92	  - on the Release teardown, the previous register values are restored before the page is
    93	    freed; if the restore fails, everything is parked (`dead0006`)
    94	  - on park, both the page and the register stay as they are
    95	
    96	### If attempt 4 still fails: a paired capture
    97	
    98	The instrumentation is built and stays in place:
    99	- On a failure after the queues are linked, our module now dumps RMARGS, the LibOS args, the
   100	  FMC params, the used part of each LibOS log ring, and the start of the status queue (the
   101	  `UCODE_LIBOS_PRINT` payloads). Each is printed as `NVDUMP` lines.
   102	- Oracle v2 dumps the same pages and log rings from stock at INIT_DONE. It also prints the
   103	  flush registers stock programmed.
   104	
   105	These allow a field-by-field and log-call-site comparison (Codex round 27, R6).
   106	
   107	## GPU state
   108	
   109	As in attempt 2: GSP-RM was left running, our buffers were parked (`dead0001`), and the guest is
   110	gone. Keep the group on vfio-pci and run the reset procedure before any other use.
   111	
   112	## Housekeeping
   113	
   114	- The source gate is back to `R595_GB20X_FSP_BOOT_ENABLED = false`, and the module was rebuilt.
   115	- `run-attempt.sh` still lacks `-no-reboot`; add it for future runs.
     1	# GB202 stock oracle run: analysis (2026-12-04)
     2	
     3	The operator approved and ran the oracle at 13:07 JST with `run-oracle.sh`. The guest was the
     4	same as in attempts 1 and 2: q35, VFIO, GPU at guest 00:03.0 on the root bus, no PCIe root port.
     5	
     6	- Log: `reports/blackwell-gb202-oracle-serial.log`
     7	- Tools: `tools/blackwell/oracle_diff.py`, `reports/blackwell-gb202-oracle-patch.diff`
     8	- Review trail: Codex rounds 20–26
     9	
    10	## Result
    11	
    12	| Evidence | Value |
    13	|---|---|
    14	| QEMU rc | 0 |
    15	| `GB202_ORACLE_BOUND` | driver=nvidia minor=0 |
    16	| `GB202_ORACLE_OPEN_RC` | 0 |
    17	| `NVORACLE initdone result` | **0x0** (private 0x0) |
    18	| `GB202_ORACLE_RMMOD` | OK |
    19	| `GB202_ORACLE_STAGE` | open_ok |
    20	
    21	**Stock 595.99.02 initialises GSP-RM on this GB202, in this exact guest.** This rules out the
    22	guest topology as the cause of attempt 2's `NV_ERR_INVALID_STATE`. The cause is in our inputs.
    23	
    24	## What stock sent, compared with what we sent
    25	
    26	`oracle_diff.py` decoded both init RPCs and the WPR meta. All dump lines were present, the wire
    27	headers and sequences were consistent, and there was one GPU and one dmesg copy.
    28	
    29	**Registry (`SET_REGISTRY`, 39 entries, 1454 B):** byte-identical to ours, in the same order.
    30	
    31	**`GspFwWprMeta`:** identical to ours given the same DMA addresses. The only fields that differ
    32	are the two derived from the image (`sizeOfRadix3Elf`, `sizeOfSignature`). For the real
    33	firmware, ours resolve to stock's values. A new test now pins this:
    34	`gsp_transport::tests::r595_gb202_wpr_meta_matches_the_stock_oracle_capture`.
    35	
    36	**`GspSystemInfo` (`GSP_SET_SYSTEM_INFO`):** this is where we diverged. Rows marked † were found
    37	from the guest config dump in the oracle log: our attempt-2 values came from Linux capability
    38	helpers, which find no PCIe capability here (see the note below the table).
    39	
    40	| Field (offset) | Stock | Attempt 2 (ours) | Stock source |
    41	|---|---|---|---|
    42	| `pciConfigMirrorBase/Size` (0x50/0x54) | 0x92000 / 0x1000 | 0 / 0 | `kbifGetPciConfigSpacePriMirror_GH100` = `NV_EP_PCFGM`. GB202 binds the GH100 HAL. Our "Blackwell has no mirror" was true only for GB100/GB102/GB11x |
    43	| `pcieAtomicsCplDeviceCapMask` (0x64) | 0x3f | 0 | `kbifReadPcieCplCapsFromConfigSpace_GB10B`: DEVCAP2 at config 0x84 (32/64-bit completer) |
    44	| `clPdbProperties` (0x70) | 0x100020000 | 0x1 | `clSyncWithGsp_IMPL` order: IO_COHERENT bit 32 (`clConstruct` default), NOSNOOP_NOT_CAPABLE bit 17 (passthrough). An HVM guest skips host-bridge detection, so bit 0 stays clear |
    45	| `upstreamAddressValid` (0x89) | 1 | 0 | `objClInitGpuPortData`: valid even when no upstream port is found |
    46	| `acpiMethodData` (0xa0..0x344) | bValid 1, DOD status 0xffff with len 0x40, JT and CAPS status 0x59 | all 0 | `_acpiCacheMethodData` with the ACPI methods absent |
    47	| `bIsUnixHdmiFrlComplianceEnabled` (0x381) | 1 | 0 | NVOC default (`g_gpu_nvoc.c`) |
    48	| `bWindowChannelAlwaysMapped` (0x3a3) | 1 | 0 | NVOC default (`g_kern_disp_nvoc.c`) |
    49	| `pcieLinkCap` (0x384) † | 0x457905 | (0) | `kbifGetGpuLinkCapabilities`: fixed `NV_EP_PCFG_GPU_LINK_CAPABILITIES` 0x6c |
    50	| `bFlrSupported` (0x7d) † | 1 | (0) | `kbifCacheFlrSupport_GH100`: config 0x64 bit 28 |
    51	| `pf0DeviceControl2Reg` (0x3ac) | 0 | (DEVCTL2 or 0) | `kbifCacheDeviceControlStatus2Reg` is a no-op stub off GB100/GB11x |
    52	
    53	† **Why the capability helpers fail here.** In this guest QEMU presents the GPU as conventional PCI
    54	on the root bus. The PCIe capability at config 0x60 exists but is not linked into the capability
    55	chain (0x40 PM → 0x48 MSI → 0x9c vendor). Stock does not walk the chain: it reads the fixed
    56	`NV_EP_PCFG_GPU_*` offsets. Linux `pcie_capability_read_dword` finds nothing.
    57	
    58	Which of these divergences triggered GSP-RM's `INVALID_STATE` cannot be told from the host. The
    59	config mirror, the link capability and the platform flags are the plausible ones. All of them are
    60	now fixed, so the question no longer blocks.
    61	
    62	## Fixes (offline, no GPU access)
    63	
    64	- **`src/nvidia/src/gpu/gsp_sysinfo_595.rs`.**
    65	  - Field fixes:
    66	    - the GB20x config mirror;
    67	    - the completer-atomics mask from DEVCAP2 (`cpl_atomics_mask`);
    68	    - `pf0DeviceControl2Reg` set to 0;
    69	    - the HDMI FRL and window-channel defaults;
    70	    - the "ACPI methods absent" cache (`acpi_methods_absent`);
    71	    - `clPdbProperties`, now in 595 order (bits 17 and 32 under KVM, 0 and 32 on bare metal);
    72	    - `upstreamAddressValid` set to 1.
    73	  - `HostPciInfo.device_control2` becomes `device_caps2`.
    74	- **`kernel-open/nvidia/pci_adapter.c`.** `link_cap`, `device_caps2` and `flr_supported` now come
    75	  from the GPU's fixed config offsets 0x6c, 0x84 and 0x64 bit 28, as stock reads them. They no
    76	  longer come from Linux capability helpers. The struct layout is unchanged.
    77	- **Tests.**
    78	  - `gsp_sysinfo_595::tests::for_host_matches_the_stock_oracle_capture_byte_for_byte`. It takes
    79	    the guest's own facts from the oracle config dump, encodes them, and compares all 944 bytes
    80	    with the stock capture (`stock_gb202_kvm_guest.bin`). They are equal. Only the fields set
    81	    later from run-specific state are patched in: the notifier surface address, the timer offset
    82	    and clock boost.
    83	  - The WPR-meta oracle test described above.
    84	- **`oracle_diff.py` against the capture:** **0 differences** in the policy fields and the
    85	  registry.
    86	
    87	## GPU state
    88	
    89	Stock unloaded GSP-RM itself (`RMMOD_OK`). That is better evidence of a clean teardown than any
    90	run of ours so far, though it is still not a hardware proof that GSP halted. The group stays on
    91	vfio-pci until the operator's reset procedure has run.
    92	
    93	**Note on `run-oracle.sh`:** it has no `-no-reboot`. With `panic=-1`, a guest panic would have
    94	rebooted the guest and run the init a second time. That did not happen: one dmesg block, one
    95	stage line. Add `-no-reboot` for future runs.
    96	
    97	## Next step (attempt 3 needs separate approval)
    98	
    99	1. Codex review of these fixes.
   100	2. Gate-on build, audit, archive, `vfio_gb202_plan.py` READY.
   101	3. An operator-approved attempt 3 at `bringup=1`. The expected outcome is INIT_DONE with result 0,
   102	   then the post-INIT_DONE RPCs and a clean unload.

exec
/bin/bash -lc "find . \\( -name 'gsp_boot_r595.rs' -o -name 'gsp_boot_gb20x.rs' -o -iname '*flush*gb10b*' -o -iname '*attempt-4*' \\)
grep -nE 'unload|static_info|guest_system_info|wait.*init_done|suspend' src/nvidia/kernel/gsp_bringup.rs | tail -80
sha256sum reports/*gb202*serial.log" in /mnt/6tb/nvdriver
 succeeded in 0ms:
./reports/blackwell-gb202-r595-attempt-4-serial.log
./reports/blackwell-gb202-r595-attempt-4-analysis.md
./src/nvidia/src/gpu/gsp_boot_gb20x.rs
./src/nvidia/src/gpu/gsp_boot_r595.rs
82:/// R595 boot-path unload: bit 0 HALTED observed, bit 1 processor suspended.
288:    r595_static_info: nv_rs_core::gpu::gsp_static_info_595::GspStaticInfo595,
1319:    pub fn unloading_guest_driver<H: SequencerHost>(
1413:        let unloaded = {
1428:            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
1447:        let note_val = match unloaded.status {
1453:            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
1496:            let st = self.engine.unloading_guest_driver(
2331:/// first. Until then level >= 9 boots, unloads and returns `-EOPNOTSUPP` as before.
2678:    /// Clock boost, WPR2, FB size, FSP/COT, INIT_DONE, post-init RPCs and unload.
2790:    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
2981:        // rest, as stock does; the unload below runs either way.
2985:            // refuses further RPCs (`_kgspRpcSanityCheck`); the unload still awaits HALTED.
2990:        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
3002:            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
3010:                &mut state.r595_static_info,
3013:        let info = &state.r595_static_info;
3027:        // No live R595 session yet: unload right away (`kgspUnloadRm` →
3030:        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
3038:        halted = unloaded.halted;
3042:        if rpc.fatal || post_init == reset || unloaded.status == reset {
3045:        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
3046:        // the suspend / HALTED observations (bit 1 / bit 0).
3051:                match unloaded.status {
3059:                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
3062:        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
3065:        unloaded.status.map_err(status_errno)?;
3074:    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
3085:    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
3138:                // stop the function from mastering whatever an unload left running.
3148:        // earlier boot/unload error keeps precedence (stock unload error ordering).
3729:        let unload_reply = [0u8; UNLOADING_GUEST_DRIVER_V1_BYTES];
3730:        let unload_seq = eng.indices.next_seq;
3736:            unload_seq,
3738:            &unload_reply,
3741:            .unloading_guest_driver(
5335ddbcd2cf0031e31c826e43d785d11c583019a7dfe87807ae598b27f0ffc7  reports/blackwell-gb202-oracle-serial.log
58f836aa36eb0c5b33fdebf1f3df74bb87ad821a5bc72883e497ffac09dd7d80  reports/blackwell-gb202-r595-attempt-1-serial.log
cac45d1ef2c5d0fba8c670593e1dc8126ffbbd743c5181b20e6a044cf1100455  reports/blackwell-gb202-r595-attempt-2-serial.log
ea5d5fa7f46e571ec9a0cb4fe2884a1e8f942bb2ba3df2cf9906ca8e5d14ae83  reports/blackwell-gb202-r595-attempt-3-serial.log
95e5ed4af8848cb39d0792dd0fe3e7bf66a0dcc2910ddf86cd0ab2d11f334dfa  reports/blackwell-gb202-r595-attempt-4-serial.log
95e5ed4af8848cb39d0792dd0fe3e7bf66a0dcc2910ddf86cd0ab2d11f334dfa  reports/blackwell-gb202-r595-attempt-serial.log
58f836aa36eb0c5b33fdebf1f3df74bb87ad821a5bc72883e497ffac09dd7d80  reports/blackwell-gb202-r595-attempt1-serial.log

exec
/bin/bash -lc "grep -nE 'INIT_DONE|init_done|rpc_result|other_events|unload_gsp_rm_r595|pub fn .*halt|suspend|r595_teardown|fn .*rpc' src/nvidia/src/gpu/gsp_boot_r595.rs | head -170
grep -nE 'pub fn|major|minor|fb_length' src/nvidia/src/gpu/{gsp_guest_info_595.rs,gsp_static_info_595.rs} | head -90
grep -nE 'flush|halted' src/nvidia/src/gpu/gsp_boot_gb20x.rs | head -75
grep -nE '4753003[cdf]|ATTEMPT_|setting system clock' reports/blackwell-gb202-r595-attempt-{1,2,3}-serial.log | head -60" in /mnt/6tb/nvdriver
 succeeded in 0ms:
15://! 7. `kgspWaitForRmInitDone`: `GSP_INIT_DONE` with sequence 0. 595 has no CPU
239:    /// Empty status queue while waiting for `GSP_INIT_DONE`. Messages that do arrive
241:    pub init_done: u32,
248:        init_done: 400_000,
257:pub fn send_rpc_r595<H: SequencerHost>(
296:pub fn recv_rpc_r595(
315:        rpc_result: rd(16),
316:        rpc_result_private: rd(20),
353:/// What [`wait_for_rm_init_done_r595`] saw before `GSP_INIT_DONE`.
360:    /// `_kgspProcessRpcEvent` has no handler, and an `INIT_DONE` with a nonzero sequence.
361:    pub other_events: u32,
362:    /// `rpc_init_done_v17_00.bIsD3Hot` (stock reports it for GC6 / RTD3 exit).
383:/// `kgspWaitForRmInitDone` → `rpcRecvPoll(INIT_DONE, sequence 0)`: process events until
384:/// `GSP_INIT_DONE` with sequence 0. The two host-service boot events
389:pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
403:                let r = init_done_event(&mut done, rpc, plen, elem);
427:                let r = init_done_event(&mut done, rpc, plen, elem);
524:/// One event during the INIT_DONE wait; `Some` ends the wait.
525:fn init_done_event(
532:        event::GSP_INIT_DONE if rpc.sequence == 0 => {
533:            if rpc.rpc_result != 0 {
534:                return Some(Err(NvStatus(rpc.rpc_result)));
536:            // A real reply carries `rpc_init_done_v17_00`; stock reads it unchecked.
553:        // goes on, so a GSP that depends on it ends in the INIT_DONE timeout with evidence.
564:        _ => done.other_events = done.other_events.saturating_add(1),
569:/// `NV_PFALCON_FALCON_MAILBOX0` of GSP and the LibOS "processor suspended" flag
583:/// Idle-poll budgets (10 µs each) for [`unload_gsp_rm_r595`].
588:    pub suspend: u32,
594:    /// graphics default); suspend and halt: `GPU_TIMEOUT_DEFAULT` (4 s).
598:        suspend: 400_000,
613:pub fn unload_gsp_rm_r595<H: SequencerHost>(
637:    let mut suspended = false;
638:    for _ in 0..polls.suspend.max(1) {
641:                suspended = true;
666:        // suspend wait's result is not part of it.
669:        suspended,
673:/// Outcome of [`unload_gsp_rm_r595`].
680:    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
681:    pub suspended: bool,
694:pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
732:pub fn issue_rpc_and_wait_r595<H: SequencerHost>(
761:pub fn issue_rpc_and_wait_large_r595<H: SequencerHost>(
856:    map_rpc_result(result)?;
860:/// `rpcRecvPoll(function, sequence)` without evaluating the reply's `rpc_result`:
880:                    return Ok((plen, rpc.rpc_result));
924:pub const fn r595_teardown(cot_sent: bool, halted: bool, engine_reset: bool) -> R595Teardown {
1031:    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
1043:/// `seqNum`, `elemCount`, RPC `header_version`, `length`, `function`, `rpc_result`
1116:pub fn send_rpc_large_r595<H: SequencerHost>(
src/nvidia/src/gpu/gsp_guest_info_595.rs:5://! Payload `rpc_set_guest_system_info_v03_00` (0x318 bytes): VGX major, minor, three buffer
src/nvidia/src/gpu/gsp_guest_info_595.rs:30:/// `RPC_VERSION_FROM_VGX_VERSION`: major 31:24, minor 23:16.
src/nvidia/src/gpu/gsp_guest_info_595.rs:31:const fn rpc_version(major: u32, minor: u32) -> u32 {
src/nvidia/src/gpu/gsp_guest_info_595.rs:32:    ((major & 0xff) << 24) | ((minor & 0xff) << 16)
src/nvidia/src/gpu/gsp_guest_info_595.rs:35:/// Writes the payload for VGX version `major.minor` into `out[..0x318]`.
src/nvidia/src/gpu/gsp_guest_info_595.rs:36:pub fn encode_guest_system_info(major: u32, minor: u32, out: &mut [u8]) -> Option<usize> {
src/nvidia/src/gpu/gsp_guest_info_595.rs:39:    for (i, v) in [major, minor, BUF, BUF, BUF, 0].iter().enumerate() {
src/nvidia/src/gpu/gsp_guest_info_595.rs:56:pub fn set_guest_system_info_r595<H: SequencerHost>(
src/nvidia/src/gpu/gsp_guest_info_595.rs:87:    let (mut major, mut minor, private) = reply(elem);
src/nvidia/src/gpu/gsp_guest_info_595.rs:89:        if (major, minor) != (VGX_MAJOR, VGX_MINOR)
src/nvidia/src/gpu/gsp_guest_info_595.rs:90:            && rpc_version(major, minor) >= rpc_version(MIN_MAJOR, MIN_MINOR)
src/nvidia/src/gpu/gsp_guest_info_595.rs:93:            encode_guest_system_info(major, minor, scratch).ok_or(NvStatus::INVALID_ARGUMENT)?;
src/nvidia/src/gpu/gsp_guest_info_595.rs:106:            (major, minor) = (r.0, r.1);
src/nvidia/src/gpu/gsp_guest_info_595.rs:111:    Ok((major, minor))
src/nvidia/src/gpu/gsp_static_info_595.rs:21:    pub fb_length: u64,                       // 0x540
src/nvidia/src/gpu/gsp_static_info_595.rs:43:            fb_length: 0,
src/nvidia/src/gpu/gsp_static_info_595.rs:66:    pub fn decode_into(&mut self, b: &[u8]) -> bool {
src/nvidia/src/gpu/gsp_static_info_595.rs:72:        self.fb_length = u64_at(0x540);
src/nvidia/src/gpu/gsp_static_info_595.rs:92:    pub fn decode(b: &[u8]) -> Option<Self> {
src/nvidia/src/gpu/gsp_static_info_595.rs:101:pub fn get_gsp_static_info_r595<H: SequencerHost>(
426:/// The FB hub sysmem-flush pair (LO, HI) as the GPU holds it now.
427:pub fn gb20x_read_sysmem_flush(h: &mut impl SequencerHost) -> Result<(u32, u32), NvStatus> {
436:pub fn gb20x_sysmem_flush_words(pa: u64) -> Result<(u32, u32), NvStatus> {
444:/// RM (a GSP client) points the FB hub's sysmem flush at a page of its own in
453:pub fn gb20x_write_sysmem_flush(
459:    gb20x_read_sysmem_flush(h)
reports/blackwell-gb202-r595-attempt-1-serial.log:373:[    0.313364] rtc_cmos PNP0B00:00: setting system clock to 2026-12-04T00:42:26 UTC (1796344946)
reports/blackwell-gb202-r595-attempt-1-serial.log:438:GB202_R595_ATTEMPT_START level=1
reports/blackwell-gb202-r595-attempt-1-serial.log:456:GB202_R595_ATTEMPT_FAIL
reports/blackwell-gb202-r595-attempt-2-serial.log:373:[    0.333150] rtc_cmos PNP0B00:00: setting system clock to 2026-12-04T03:19:35 UTC (1796354375)
reports/blackwell-gb202-r595-attempt-2-serial.log:439:GB202_R595_ATTEMPT_START level=1
reports/blackwell-gb202-r595-attempt-2-serial.log:526:[    4.402669] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
reports/blackwell-gb202-r595-attempt-2-serial.log:527:[    4.402670] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
reports/blackwell-gb202-r595-attempt-2-serial.log:529:[    4.402671] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
reports/blackwell-gb202-r595-attempt-2-serial.log:575:[    4.402669] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
reports/blackwell-gb202-r595-attempt-2-serial.log:576:[    4.402670] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
reports/blackwell-gb202-r595-attempt-2-serial.log:578:[    4.402671] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
reports/blackwell-gb202-r595-attempt-2-serial.log:598:GB202_R595_ATTEMPT_FAIL
reports/blackwell-gb202-r595-attempt-3-serial.log:373:[    0.338322] rtc_cmos PNP0B00:00: setting system clock to 2026-12-04T04:24:44 UTC (1796358284)
reports/blackwell-gb202-r595-attempt-3-serial.log:438:GB202_R595_ATTEMPT_START level=1
reports/blackwell-gb202-r595-attempt-3-serial.log:516:[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
reports/blackwell-gb202-r595-attempt-3-serial.log:517:[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
reports/blackwell-gb202-r595-attempt-3-serial.log:519:[    4.474721] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
reports/blackwell-gb202-r595-attempt-3-serial.log:572:[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
reports/blackwell-gb202-r595-attempt-3-serial.log:573:[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
reports/blackwell-gb202-r595-attempt-3-serial.log:575:[    4.474721] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
reports/blackwell-gb202-r595-attempt-3-serial.log:597:GB202_R595_ATTEMPT_FAIL

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3000,3172p'
nl -ba run-attempt.sh
nl -ba target/vm-gb202/root/init
cat target/vm-gb202/{module.sha256,firmware.sha256,qemu.rc}
ls -d /mnt/6tb/* | head -80" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  3000	        .and_then(|(major, minor)| {
  3001	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  3002	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  3003	                &mut host,
  3004	                &mut state.r595_q,
  3005	                &mut mem,
  3006	                &mut state.r595_elem,
  3007	                &mut rpc,
  3008	                send,
  3009	                reply,
  3010	                &mut state.r595_static_info,
  3011	            )
  3012	        });
  3013	        let info = &state.r595_static_info;
  3014	        match &post_init {
  3015	            Ok(()) => unsafe {
  3016	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  3017	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  3018	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  3019	            },
  3020	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  3021	        }
  3022	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  3023	            keep = Some(rpc);
  3024	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  3025	            return Ok(());
  3026	        }
  3027	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  3028	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  3029	        // awaited. A clean halt lets the buffers go back.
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
  3117	        // A failed boot does not leave bus mastering on (Codex round 17): nothing may
  3118	        // address the buffers about to be freed. A failed clear is noted.
  3119	        if res.is_err() && unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3120	            // Mastering could not be confirmed off: never free what the device might still
  3121	            // address. Keep everything owned and require a reset (Codex round 18).
  3122	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3123	            park_r595(gpu_id, ws, dma, true);
  3124	            return Err(res.err().unwrap_or(-5));
  3125	        }
  3126	        // The flush page is about to be freed: the FB hub must verifiably name nothing again
  3127	        // (the reset pair this boot was admitted with).
  3128	        if flush_touched {
  3129	            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
  3130	                let mut host = R595Host {
  3131	                    regs: &mut guard,
  3132	                    reg_save_area: [0; 8],
  3133	                };
  3134	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
  3135	            });
  3136	            if restored != Some((0, 0)) {
  3137	                // The register may still name the page: keep it (and everything) owned, and
  3138	                // stop the function from mastering whatever an unload left running.
  3139	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  3140	                if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3141	                    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3142	                }
  3143	                park_r595(gpu_id, ws, dma, true);
  3144	                return Err(res.err().unwrap_or(-5));
  3145	            }
  3146	        }
  3147	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  3148	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  3149	        if !retire_r595(gpu_id, pci, ws, dma) {
  3150	            return Err(res.err().unwrap_or(-5));
  3151	        }
  3152	    } else {
  3153	        // The COT may have been published and the halt is unconfirmed: contain (no new
  3154	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  3155	        // BME clear is noted; the memory stays owned either way.
  3156	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3157	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3158	        }
  3159	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  3160	        park_r595(gpu_id, ws, dma, true);
  3161	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  3162	        return Err(res.err().unwrap_or(-5));
  3163	    }
  3164	    match res {
  3165	        // Without a live R595 session the boot was torn down again.
  3166	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  3167	        other => other,
  3168	    }
  3169	}
  3170	
  3171	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  3172	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
     1	#!/bin/bash
     2	cd /mnt/6tb/nvdriver
     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
     4	echo $? > target/vm-gb202/qemu.rc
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
f06c3e79b3f40af653733fcf852b220d504bc834f36cbcaba5f22bbd96bc8109
f2848c5da315a636a4b03945b9edebb762eda2140df750ce2cf140b9d4b19fc3
0
/mnt/6tb/Hy-MT3
/mnt/6tb/Koikatsu
/mnt/6tb/comfy-cuda
/mnt/6tb/daraskDSH
/mnt/6tb/lost+found
/mnt/6tb/nvdriver

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '388,441p;521,544p;569,704p;827,909p;1019,1037p'
nl -ba src/nvidia/src/gpu/gsp_guest_info_595.rs | sed -n '53,116p'
nl -ba src/nvidia/src/gpu/gsp_static_info_595.rs | sed -n '99,145p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   388	#[inline(never)]
   389	pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
   390	    host: &mut H,
   391	    q: &mut GspRpcQueue,
   392	    mem: &mut (impl QueueMem + ?Sized),
   393	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   394	    idle_polls: u32,
   395	) -> Result<R595InitDone, NvStatus> {
   396	    let mut done = R595InitDone::default();
   397	    // `rpcRecvPoll` deadline: `defaultus + defaultus / 2` (6 s with the Linux graphics
   398	    // default) of wall time; without a host clock every iteration spends one poll.
   399	    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, idle_polls);
   400	    loop {
   401	        match recv_rpc_r595(q, mem, elem)? {
   402	            Some((rpc, plen)) => {
   403	                let r = init_done_event(&mut done, rpc, plen, elem);
   404	                note_boot_event(q, rpc, plen, elem);
   405	                if let Some(r) = r {
   406	                    return r;
   407	                }
   408	            }
   409	            None => {
   410	                if deadline.expired(host) {
   411	                    break;
   412	                }
   413	                host.delay_us(10);
   414	                continue;
   415	            }
   416	        }
   417	        // An event: it spends budget too, so a GSP that only streams events times out.
   418	        if deadline.expired(host) {
   419	            break;
   420	        }
   421	    }
   422	    // Final drain: records already queued at the deadline (e.g. the vCPU was descheduled)
   423	    // are still processed, at most one queue's worth so new arrivals cannot extend it.
   424	    for _ in 0..FINAL_DRAIN_RECORDS {
   425	        match recv_rpc_r595(q, mem, elem)? {
   426	            Some((rpc, plen)) => {
   427	                let r = init_done_event(&mut done, rpc, plen, elem);
   428	                note_boot_event(q, rpc, plen, elem);
   429	                if let Some(r) = r {
   430	                    return r;
   431	                }
   432	            }
   433	            None => break,
   434	        }
   435	    }
   436	    Err(NV_ERR_TIMEOUT)
   437	}
   438	
   439	/// Layout of [`GspRpcQueue::rpc_diag`] during the R595 boot wait.
   440	pub mod diag {
   441	    /// Unserviced `GSP_LOAD_EXEC_*` requests: `count << 16 | last function & 0xffff`.
   521	/// Upper bound of the final drain: the status queue holds at most this many messages.
   522	pub(crate) const FINAL_DRAIN_RECORDS: u32 = 64;
   523	
   524	/// One event during the INIT_DONE wait; `Some` ends the wait.
   525	fn init_done_event(
   526	    done: &mut R595InitDone,
   527	    rpc: RpcHeader,
   528	    plen: usize,
   529	    elem: &[u8; ELEMENT_BUF_BYTES],
   530	) -> Option<Result<R595InitDone, NvStatus>> {
   531	    match rpc.function {
   532	        event::GSP_INIT_DONE if rpc.sequence == 0 => {
   533	            if rpc.rpc_result != 0 {
   534	                return Some(Err(NvStatus(rpc.rpc_result)));
   535	            }
   536	            // A real reply carries `rpc_init_done_v17_00`; stock reads it unchecked.
   537	            if plen < 1 {
   538	                return Some(Err(NvStatus(0x25))); // NV_ERR_INVALID_DATA
   539	            }
   540	            done.is_d3hot = elem[PAYLOAD_OFF] != 0;
   541	            return Some(Ok(*done));
   542	        }
   543	        event::GSP_LOCKDOWN_NOTICE if plen >= 1 => {
   544	            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
   569	/// `NV_PFALCON_FALCON_MAILBOX0` of GSP and the LibOS "processor suspended" flag
   570	/// (`INTERRUPT_PROCESSOR_SUSPENDED_VALUE`, `kernel_gsp_tu102.c`).
   571	const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
   572	const PROCESSOR_SUSPENDED: u32 = 0x8000_0000;
   573	/// GSP `NV_PRISCV_RISCV_CPUCTL` and its `HALTED` bit (4:4, ampere `dev_riscv_pri.h`).
   574	const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
   575	const CPUCTL_HALTED: u32 = 1 << 4;
   576	
   577	/// A register value that is real data: not all ones (dead bus / surprise removal) and not
   578	/// a PRI error code (`0xbadXXXXX`, the family stock's checked reads flag).
   579	pub const fn valid_reg_read(v: u32) -> bool {
   580	    v != u32::MAX && (v & 0xfff0_0000) != 0xbad0_0000
   581	}
   582	
   583	/// Idle-poll budgets (10 µs each) for [`unload_gsp_rm_r595`].
   584	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   585	pub struct R595UnloadPolls {
   586	    pub send: u32,
   587	    pub reply: u32,
   588	    pub suspend: u32,
   589	    pub halt: u32,
   590	}
   591	
   592	impl R595UnloadPolls {
   593	    /// Reply: `_issueRpcAndWait` grants `defaultus + defaultus / 2` (6 s with the Linux
   594	    /// graphics default); suspend and halt: `GPU_TIMEOUT_DEFAULT` (4 s).
   595	    pub const SILICON: Self = Self {
   596	        send: 100_000,
   597	        reply: 600_000,
   598	        suspend: 400_000,
   599	        halt: 400_000,
   600	    };
   601	}
   602	
   603	/// `kgspUnloadRm` (normal unload) for GSP-RM booted by FSP: `UNLOADING_GUEST_DRIVER`
   604	/// (`rpc_unloading_guest_driver_v1F_07` = {bInPMTransition 0, bGc6Entering 0, newLevel 0})
   605	/// sent with `_issueRpcAndWait` (header sequence `sequence`, the RPC counter), wait for
   606	/// its reply (events in between are dropped), `kgspWaitForProcessorSuspend_TU102`
   607	/// (`MAILBOX0 & 0x8000_0000`), then `kgspTeardown_GH100` (`kflcnWaitForHaltRiscv_GA102`:
   608	/// `CPUCTL.HALTED`). Stock logs the RPC failure but still waits; so does this.
   609	/// `halted` reports whether `HALTED` was observed, independent of the RPC outcome: only
   610	/// a halted core lets the caller hand its DMA buffers back.
   611	#[inline(never)]
   612	#[allow(clippy::too_many_arguments)]
   613	pub fn unload_gsp_rm_r595<H: SequencerHost>(
   614	    host: &mut H,
   615	    q: &mut GspRpcQueue,
   616	    mem: &mut (impl QueueMem + ?Sized),
   617	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   618	    st: &mut R595Rpc,
   619	    polls: R595UnloadPolls,
   620	) -> R595Unload {
   621	    // bInPMTransition, bGc6Entering, pad, newLevel. `_issueRpcAndWait`: refused without a
   622	    // send once fatal (RESET_REQUIRED), stock result mapping, first matching reply wins.
   623	    let payload = [0u8; 8];
   624	    let rpc_status = issue_rpc_and_wait_r595(
   625	        host,
   626	        q,
   627	        mem,
   628	        elem,
   629	        st,
   630	        func::UNLOADING_GUEST_DRIVER,
   631	        &payload,
   632	        polls.send,
   633	        polls.reply,
   634	    )
   635	    .map(|_| ());
   636	    // An all-ones read is a dead bus or PRI error, never a valid flag.
   637	    let mut suspended = false;
   638	    for _ in 0..polls.suspend.max(1) {
   639	        match host.read32(NV_PGSP_FALCON_MAILBOX0) {
   640	            Ok(v) if valid_reg_read(v) && v & PROCESSOR_SUSPENDED != 0 => {
   641	                suspended = true;
   642	                break;
   643	            }
   644	            Ok(_) => host.delay_us(10),
   645	            Err(_) => break,
   646	        }
   647	    }
   648	    let mut halted = false;
   649	    let mut halt_status = Err(NV_ERR_TIMEOUT);
   650	    for _ in 0..polls.halt.max(1) {
   651	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
   652	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
   653	                halted = true;
   654	                halt_status = Ok(());
   655	                break;
   656	            }
   657	            Ok(_) => host.delay_us(10),
   658	            Err(e) => {
   659	                halt_status = Err(e);
   660	                break;
   661	            }
   662	        }
   663	    }
   664	    R595Unload {
   665	        // kgspUnloadRm returns the RPC status first, then the teardown status; the
   666	        // suspend wait's result is not part of it.
   667	        status: rpc_status.and(halt_status),
   668	        halted,
   669	        suspended,
   670	    }
   671	}
   672	
   673	/// Outcome of [`unload_gsp_rm_r595`].
   674	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   675	pub struct R595Unload {
   676	    pub status: Result<(), NvStatus>,
   677	    /// A valid `CPUCTL.HALTED` read was observed: the core no longer runs and DMA may be
   678	    /// released.
   679	    pub halted: bool,
   680	    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
   681	    pub suspended: bool,
   682	}
   683	
   684	/// `NV_ERR_GENERIC`, `NV_ERR_RESET_REQUIRED`.
   685	pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xffff);
   686	pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
   687	/// `NV_VGPU_MSG_RESULT_RPC_API_CONTROL_NOT_SUPPORTED` and the VMIOP result range base
   688	/// (`DRF_BASE(NV_VGPU_MSG_RESULT__VMIOP)`).
   689	const RPC_API_CONTROL_NOT_SUPPORTED: u32 = 0xff10_0009;
   690	const VMIOP_RESULT_BASE: u32 = 0xff00_0000;
   691	
   692	/// `_issueRpcAndWait`'s reply mapping: success, the API-control "not supported" result
   693	/// as-is, NV status codes below the VMIOP range as-is, every VMIOP result as generic.
   694	pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
   695	    if r == 0 {
   696	        Ok(())
   697	    } else if r == RPC_API_CONTROL_NOT_SUPPORTED || r < VMIOP_RESULT_BASE {
   698	        Err(NvStatus(r))
   699	    } else {
   700	        Err(NV_ERR_GENERIC)
   701	    }
   702	}
   703	
   704	/// `_issueRpcAndWait`'s send mapping: an exhausted `BUSY_RETRY` becomes generic.
   827	        remaining -= plen;
   828	        last_result = result;
   829	        left -= 1;
   830	        seq = seq.wrapping_add(1);
   831	    }
   832	    if last_result != 0 {
   833	        return Err(if last_result < VMIOP_RESULT_BASE {
   834	            NvStatus(last_result)
   835	        } else {
   836	            NV_ERR_GENERIC
   837	        });
   838	    }
   839	    Ok(got)
   840	}
   841	
   842	/// `rpcRecvPoll(function, sequence)`: the shared wait of the synchronous RPCs (fatal events
   843	/// end it, bounded final drain, stock result mapping). The payload is left in `elem`.
   844	#[allow(clippy::too_many_arguments)]
   845	fn wait_reply_r595<H: SequencerHost>(
   846	    host: &mut H,
   847	    q: &mut GspRpcQueue,
   848	    mem: &mut (impl QueueMem + ?Sized),
   849	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   850	    st: &mut R595Rpc,
   851	    function: u32,
   852	    seq: u32,
   853	    reply_polls: u32,
   854	) -> Result<usize, NvStatus> {
   855	    let (plen, result) = wait_reply_raw_r595(host, q, mem, elem, st, function, seq, reply_polls)?;
   856	    map_rpc_result(result)?;
   857	    Ok(plen)
   858	}
   859	
   860	/// `rpcRecvPoll(function, sequence)` without evaluating the reply's `rpc_result`:
   861	/// returns the payload length and the raw result.
   862	#[allow(clippy::too_many_arguments)]
   863	fn wait_reply_raw_r595<H: SequencerHost>(
   864	    host: &mut H,
   865	    q: &mut GspRpcQueue,
   866	    mem: &mut (impl QueueMem + ?Sized),
   867	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   868	    st: &mut R595Rpc,
   869	    function: u32,
   870	    seq: u32,
   871	    reply_polls: u32,
   872	) -> Result<(usize, u32), NvStatus> {
   873	    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, reply_polls);
   874	    let mut drain = 0u32;
   875	    let mut expired = false;
   876	    loop {
   877	        match recv_rpc_r595(q, mem, elem)? {
   878	            Some((rpc, plen)) => {
   879	                if rpc.function == function && rpc.sequence == seq {
   880	                    return Ok((plen, rpc.rpc_result));
   881	                }
   882	                if is_fatal_event(rpc.function) {
   883	                    st.fatal = true;
   884	                    return Err(NV_ERR_RESET_REQUIRED);
   885	                }
   886	                if expired {
   887	                    drain += 1;
   888	                    if drain >= FINAL_DRAIN_RECORDS {
   889	                        break;
   890	                    }
   891	                } else {
   892	                    expired = deadline.expired(host);
   893	                }
   894	            }
   895	            None => {
   896	                if expired {
   897	                    break;
   898	                }
   899	                if deadline.expired(host) {
   900	                    expired = true;
   901	                    continue;
   902	                }
   903	                host.delay_us(10);
   904	            }
   905	        }
   906	    }
   907	    Err(NV_ERR_TIMEOUT)
   908	}
   909	
  1019	        mem,
  1020	        elem,
  1021	        func::SET_REGISTRY,
  1022	        init_rpcs.registry,
  1023	        &mut rpc_sequence,
  1024	        polls.send,
  1025	    )?;
  1026	    *step = R595Step::ConfirmRunning;
  1027	    bootstrap.confirm_running(host)?;
  1028	    *step = R595Step::LinkStatusQueue;
  1029	    link_status_queue_r595(host, q, mem, layout, polls.link)?;
  1030	    *step = R595Step::WaitInitDone;
  1031	    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
  1032	    done.next_rpc_sequence = rpc_sequence;
  1033	    *step = R595Step::Done;
  1034	    Ok(done)
  1035	}
  1036	
  1037	/// Words of [`r595_failure_snapshot`].
    53	/// whose reply carries a different version at least the minimum supported one is retried
    54	/// once with that version (a second counted RPC), as stock does; otherwise it is the error.
    55	#[allow(clippy::too_many_arguments)]
    56	pub fn set_guest_system_info_r595<H: SequencerHost>(
    57	    host: &mut H,
    58	    q: &mut GspRpcQueue,
    59	    mem: &mut (impl QueueMem + ?Sized),
    60	    elem: &mut [u8; ELEMENT_BUF_BYTES],
    61	    st: &mut R595Rpc,
    62	    scratch: &mut [u8; SET_GUEST_SYSTEM_INFO_595_BYTES],
    63	    send_polls: u32,
    64	    reply_polls: u32,
    65	) -> Result<(u32, u32), NvStatus> {
    66	    encode_guest_system_info(VGX_MAJOR, VGX_MINOR, scratch).ok_or(NvStatus::INVALID_ARGUMENT)?;
    67	    let reply = |elem: &[u8; ELEMENT_BUF_BYTES]| {
    68	        let at = |o: usize| u32::from_le_bytes([elem[o], elem[o + 1], elem[o + 2], elem[o + 3]]);
    69	        // rpc_result_private is header word 5 (RPC header at the element's RPC offset).
    70	        (
    71	            at(PAYLOAD_OFF_PUB),
    72	            at(PAYLOAD_OFF_PUB + 4),
    73	            at(PAYLOAD_OFF_PUB - 0x20 + 20),
    74	        )
    75	    };
    76	    issue_rpc_and_wait_r595(
    77	        host,
    78	        q,
    79	        mem,
    80	        elem,
    81	        st,
    82	        func::SET_GUEST_SYSTEM_INFO,
    83	        &scratch[..],
    84	        send_polls,
    85	        reply_polls,
    86	    )?;
    87	    let (mut major, mut minor, private) = reply(elem);
    88	    if private != 0 {
    89	        if (major, minor) != (VGX_MAJOR, VGX_MINOR)
    90	            && rpc_version(major, minor) >= rpc_version(MIN_MAJOR, MIN_MINOR)
    91	        {
    92	            // Retry with the version the host asked for.
    93	            encode_guest_system_info(major, minor, scratch).ok_or(NvStatus::INVALID_ARGUMENT)?;
    94	            issue_rpc_and_wait_r595(
    95	                host,
    96	                q,
    97	                mem,
    98	                elem,
    99	                st,
   100	                func::SET_GUEST_SYSTEM_INFO,
   101	                &scratch[..],
   102	                send_polls,
   103	                reply_polls,
   104	            )?;
   105	            let r = reply(elem);
   106	            (major, minor) = (r.0, r.1);
   107	        } else {
   108	            return Err(NvStatus(private));
   109	        }
   110	    }
   111	    Ok((major, minor))
   112	}
    99	/// sequence): a zeroed 0x638-byte request; the reply is decoded in place into `out`.
   100	#[allow(clippy::too_many_arguments)]
   101	pub fn get_gsp_static_info_r595<H: SequencerHost>(
   102	    host: &mut H,
   103	    q: &mut GspRpcQueue,
   104	    mem: &mut (impl QueueMem + ?Sized),
   105	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   106	    st: &mut R595Rpc,
   107	    send_polls: u32,
   108	    reply_polls: u32,
   109	    out: &mut GspStaticInfo595,
   110	) -> Result<(), NvStatus> {
   111	    // The zeroed request comes from static storage: kernel stack frames stay small.
   112	    let plen = issue_rpc_and_wait_r595(
   113	        host,
   114	        q,
   115	        mem,
   116	        elem,
   117	        st,
   118	        func::GET_GSP_STATIC_INFO,
   119	        &ZERO_REQUEST,
   120	        send_polls,
   121	        reply_polls,
   122	    )?;
   123	    if plen < GSP_STATIC_CONFIG_INFO_595_BYTES || !out.decode_into(&elem[PAYLOAD_OFF_PUB..]) {
   124	        return Err(NvStatus(0x25)); // NV_ERR_INVALID_DATA
   125	    }
   126	    Ok(())
   127	}
   128	
   129	// Tests: `gsp_boot_r595::tests` (simulated GSP-RM).

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '424,461p'
grep -RInE 'int nv_rs_bus_master_off|void nv_rs_bringup_note|fn nv_rs_bus_master_off' kernel-open src/nvidia/kernel | head -35
ls
git log -6 --oneline -- src/nvidia/kernel/gsp_bringup.rs
nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '30,76p'
nl -ba reports/blackwell-gb202-r595-attempt-1-serial.log | sed -n '438,458p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   424	const FLUSH_SYSMEM_ADDR_HI_MASK: u32 = 0x000f_ffff;
   425	
   426	/// The FB hub sysmem-flush pair (LO, HI) as the GPU holds it now.
   427	pub fn gb20x_read_sysmem_flush(h: &mut impl SequencerHost) -> Result<(u32, u32), NvStatus> {
   428	    Ok((
   429	        h.read32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO)?,
   430	        h.read32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI)?,
   431	    ))
   432	}
   433	
   434	/// The (LO, HI) pair `kmemsysProgramSysmemFlushBuffer_GB10B` writes for `pa`, or an error
   435	/// for an address it cannot hold (0, not 256-byte aligned, wider than 52 bits).
   436	pub fn gb20x_sysmem_flush_words(pa: u64) -> Result<(u32, u32), NvStatus> {
   437	    if pa == 0 || pa & 0xff != 0 || (pa >> 32) as u32 & !FLUSH_SYSMEM_ADDR_HI_MASK != 0 {
   438	        return Err(INVALID_STATE);
   439	    }
   440	    Ok((pa as u32, (pa >> 32) as u32))
   441	}
   442	
   443	/// `kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`: kernel
   444	/// RM (a GSP client) points the FB hub's sysmem flush at a page of its own in
   445	/// `kmemsysConstructEngine`, long before GSP boots. GSP-RM only asserts it
   446	/// (`kmemsysStatePreLoad` → `kmemsysAssertSysmemFlushBufferValid_GB10B`: both registers
   447	/// zero → `NV_ERR_INVALID_STATE`, reported in `GSP_INIT_DONE`).
   448	///
   449	/// Writes `pair` HI then LO (stock order) and returns the one readback sample, which the
   450	/// caller both logs and compares with `pair` (a write or read error is an error). The
   451	/// caller must treat the registers as possibly modified from before the first write,
   452	/// whatever this returns.
   453	pub fn gb20x_write_sysmem_flush(
   454	    h: &mut impl SequencerHost,
   455	    pair: (u32, u32),
   456	) -> Result<(u32, u32), NvStatus> {
   457	    h.write32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI, pair.1)?;
   458	    h.write32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, pair.0)?;
   459	    gb20x_read_sysmem_flush(h)
   460	}
   461	
kernel-open/nvidia/gpu_owner.c:392:void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)
kernel-open/nvidia/gpu_bridge.h:19:void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value);
src/nvidia/kernel/gsp_bringup.rs:2381:unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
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
faf69d5 gsp: honor gsp_abi in boot/recovery RPCs, fix 6.12+ guest header, clarify driver_version
0986771 Merge pull request #30 from kubuntugamer/gsp-radix3-run-list
41ff4ff gsp: load 620.73.04 firmware as well as 620.70.06, and check `.fwversion` per ABI
4095aeb gsp: gate buffer release on the family reset and never re-boot a live session
f8b9de7 gsp: fail closed without a bundled bootloader image
8151c66 gsp: back the radix3 data pages with a non-contiguous run list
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
    42	verdict=FAIL
    43	bdf=""
    44	for d in /sys/bus/pci/devices/*; do
    45	    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
    46	done
    47	if [ -z "\$bdf" ]; then
    48	    echo GB202_R595_NO_GPU
    49	elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
    50	    node=/dev/nvidia-rs-\$bdf
    51	    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
    52	    if [ -c \$node ]; then
    53	        # The single first-open; its result is reported, never retried.
    54	        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
    55	        # Effective config space after the open (PCIe Device Control / LTR as left by us).
    56	        echo GB202_R595_CONFIG_BEGIN
    57	        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config; then hexdump -C /tmp/config
    58	        else echo GB202_R595_CONFIG_READ_FAIL; fi
    59	        echo GB202_R595_CONFIG_END
    60	        dmesg | grep "bringup note 4753" || true
    61	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    62	        # Literal match (-F): the BDF's dots are not wildcards.
    63	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
    64	            verdict=PASS
    65	        fi
    66	    else
    67	        echo GB202_R595_NO_NODE
    68	        dmesg | grep "bringup note 4753" || true
    69	    fi
    70	else
    71	    echo GB202_R595_INSMOD_FAIL
    72	fi
    73	echo GB202_R595_ATTEMPT_\$verdict
    74	sync
    75	poweroff -f
    76	INIT
   438	GB202_R595_ATTEMPT_START level=1
   439	[    0.415322] nvidia_rs: loading out-of-tree module taints kernel.
   440	[    0.415331] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
   441	[    0.417854] ACPI: \_SB_.GSIH: Enabled at IRQ 23
   442	[    0.417942] nvidia_rs 0000:00:03.0: Rust PCI/DMA preparation complete; engine initialization and CUDA unavailable
   443	[    0.417967] nvidia_rs: /dev/nvidia-rsctl protocol 2; GPU/CUDA unsupported
   444	[    0.418785] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
   445	[    0.418788] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
   446	[    0.463207] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
   447	[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
   448	sh: can't open /[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
   449	dev/nvidia-rs-0000:00:03.0: Input/output error
   450	GB202_R595_OPEN_RC=1
   451	[    0.418785] nvidia_rs 0000:00:03.0: bringup note 47530002 00000009
   452	[    0.418788] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
   453	[    0.463207] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
   454	[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
   455	[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
   456	GB202_R595_ATTEMPT_FAIL
   457	[    4.451633] ACPI: PM: Preparing to enter system sleep state S5
   458	[    4.451961] reboot: Power down

exec
/bin/bash -lc "find . -iname '*mem*sys*' | head -30
grep -RIn 'nv_rs_pci_bus_master(' kernel-open/nvidia | head -30
grep -nE 'r595_flush|r595_notify' src/nvidia/kernel/gsp_bringup.rs | head -35
grep -n '47530004' tools/blackwell/decode_r595_notes.py" in /mnt/6tb/nvdriver
 exited 1 in 0ms:
./target/ext/ogkm-oracle/src/nvidia/generated/g_kern_mem_sys_nvoc.h
./target/ext/ogkm-oracle/src/nvidia/generated/g_kern_mem_sys_nvoc.c
./target/ext/ogkm-oracle/src/nvidia/inc/kernel/gpu/mem_sys
./target/ext/ogkm-oracle/src/nvidia/inc/kernel/gpu/mem_sys/kern_mem_sys.h
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ctrl.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_tu102.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gp102.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gm200.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gm200.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gb10b.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gb10b.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gb10b.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_t194.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_t194.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_tu102.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gh100.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ctrl.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_t194.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ga102.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/g_kern_mem_sys_nvoc.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_gm107.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_tu102.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ctrl.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/g_kern_mem_sys_nvoc.d.to_be_processed
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ga100.d
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ga100.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ga102.o
./target/ext/ogkm-oracle/src/nvidia/_out/Linux_x86_64/kern_mem_sys_ga102.d
find: ‘standard output’: Broken pipe
find: write error
kernel-open/nvidia/pci_adapter.c:277:int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)
kernel-open/nvidia/pci_adapter.h:27:int nv_rs_pci_bus_master(struct nv_rs_pci *pci, bool enable);
266:    r595_flush: Option<DmaBuffer>,
277:    r595_notify: Option<DmaBuffer>,
345:        addr_of_mut!((*ws).r595_flush).write(None);
351:        addr_of_mut!((*ws).r595_notify).write(None);
2188:    ok &= release_slot(&mut ws.r595_flush, dma);
2192:    ok &= release_slot(&mut ws.r595_notify, dma);
2269:    ws.r595_flush = Some(DmaBuffer::allocate(dma, 0x1000)?);
2396:    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
2397:    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
2819:            let flush_pa = st.r595_flush.as_ref().ok_or(-12)?.mapping.address;

exec
/bin/bash -lc "python3 -B - <<'PY'
from pathlib import Path
import contextlib, io, runpy, re
from unittest.mock import Mock
score = runpy.run_path('tools/blackwell/vfio_gb202_plan.py')['score']
decode = runpy.run_path('tools/blackwell/decode_r595_notes.py')['main']
rc=Path('target/vm-gb202/qemu.rc')
for i in range(1,5):
 p=Path(f'reports/blackwell-gb202-r595-attempt-{i}-serial.log')
 with contextlib.redirect_stdout(io.StringIO()): s=score(p,rc)
 print(i,s)
 if i==4:
  decode(str(p))
  b=p.read_text()
  notes=re.findall(r'\\[ *[0-9.]+\\] nvidia_rs \\S+: bringup note 4753[0-9a-f]{4} [0-9a-f]{8}',b)
  print(len(notes),notes[:16]==notes[16:],b.count('Linux version '),b.count('GB202_R595_ATTEMPT_START'))
  for name,ext in [('second open','other[    5.10] printk\\nGB202_R595_OPEN_RC=1\\n'),('FAIL','other[    5.10] printk\\nGB202_R595_ATTEMPT_FAIL\\n'),('second boot','GB202_R595_ATTEMPT_START level=1\\n')]:
   tmp=Mock(); tmp.is_file.return_value=True;tmp.read_text.return_value=b+ext
   with contextlib.redirect_stdout(io.StringIO()): res=score(tmp,rc)
   print(name, res)
PY
ls -l --full-time target/vm-gb202/{qemu.rc,module.sha256} reports/blackwell-gb202-r595-attempt-{4-serial,serial}.log
ls -d /tmp/*595* /usr/src/*595* 2>/dev/null" in /mnt/6tb/nvdriver
 exited 2 in 0ms:
1 1
2 1
3 1
4 0
stages: [1, 2, 3]
unload result / teardown verdict notes (0x47530005): 0x00000000
fw family: 0x00000009
fw size/err: 0x0457f7f0
guest-info version (major<<8|minor): 0x00002d03
static info: FB MiB: 0x00017e5f
static info: hInternalClient: 0xc2000006
unload state (b0 halted, b1 suspended): 0x00000003
boot exit (0x47530007): success
FB hub sysmem flush: at admission LO 0x00000000 HI 0x00000000 (must be 0/0); programmed readback LO 0x01148000 HI 0x00000000
32 True 1 1
second open 0
FAIL 0
second boot 0
-rw-rw-r-- 1 darask darask 34884 2026-12-04 14:01:12.326446657 +0900 reports/blackwell-gb202-r595-attempt-4-serial.log
-rw-rw-r-- 1 darask darask 34884 2026-12-04 14:00:25.068210566 +0900 reports/blackwell-gb202-r595-attempt-serial.log
-rw-rw-r-- 1 darask darask    65 2026-12-04 13:49:27.191274771 +0900 target/vm-gb202/module.sha256
-rw-rw-r-- 1 darask darask     2 2026-12-04 14:00:25.812975268 +0900 target/vm-gb202/qemu.rc
/usr/src/nvidia-595.99.02

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '648,710p;732,766p'
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2356,2405p;3220,3299p'
nl -ba ATTEMPT4_APPROVED.md | head -80
nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '385,408p'
find /tmp /home/darask /usr/src /mnt/6tb/nvdriver -name 'kern_mem_sys_gb10b.c' -o -name 'kern_mem_sys.c' 2>/dev/null | head -40" in /mnt/6tb/nvdriver
codex
The capture has one boot and 16 live driver notes. The later 16 match them exactly, including timestamps. I also reproduced false PASS results with in-memory inputs that add a FAIL marker or a second open, so I’m judging this capture separately from the scorer.
exec
/bin/bash -lc "find target/ext/ogkm-oracle/src/nvidia/src -name 'kern_mem_sys_gb10b.c' -o -name 'kern_mem_sys.c' -o -name 'kern_mem_sys_ga100.c'
grep -RInE 'kmemsys(Destroy|Free|Deinit|Assert|Program|Init)FlushSysmemBuffer|kmemsysAssertSysmemFlushBufferValid' target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys | head -75
nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '270,316p'
grep -nE 'flush|GSP.*halt|DMA.*idle' target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/arch/gh100/kernel_gsp_gh100.c | head -45
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2252,2282p;2377,2391p'
grep -RInE 'enum GspFirmwareChipFamily|Gb20[xX] = 9' src/nvidia/src | head" in /mnt/6tb/nvdriver
 succeeded in 0ms:
target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/ampere/kern_mem_sys_ga100.c
target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c
target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c
target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/hopper/kern_mem_sys_gh100.c:417:kmemsysAssertSysmemFlushBufferValid_GH100
target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/ampere/kern_mem_sys_ga100.c:81:kmemsysInitFlushSysmemBuffer_GA100
target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/ampere/kern_mem_sys_ga100.c:142:kmemsysAssertSysmemFlushBufferValid_GA100
target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb100.c:102:kmemsysAssertSysmemFlushBufferValid_GB100
target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c:75:kmemsysAssertSysmemFlushBufferValid_GB10B
target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/maxwell/kern_mem_sys_gm107.c:213:kmemsysInitFlushSysmemBuffer_GM107
target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/maxwell/kern_mem_sys_gm107.c:415:kmemsysAssertSysmemFlushBufferValid_GM107
target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c:92:        NV_ASSERT_OK_OR_RETURN(kmemsysInitFlushSysmemBuffer_HAL(pGpu, pKernelMemorySystem));
target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c:250:    NV_ASSERT_OK_OR_RETURN(kmemsysAssertSysmemFlushBufferValid_HAL(pGpu, pKernelMemorySystem));
target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c:878:    return kmemsysInitFlushSysmemBuffer_HAL(pGpu, pKernelMemorySystem);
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
   308	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
   309	    else {
   310	        target = pci_get_domain_bus_and_slot((int)domain, bus,
   311	                                             PCI_DEVFN(slot, function));
   312	        if (target) {
   313	            *present = !pci_dev_is_disconnected(target);
   314	            pci_dev_put(target);
   315	        }
   316	    }
grep: target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/arch/gh100/kernel_gsp_gh100.c: No such file or directory
  2252	    for (i, r) in log_regions(v).enumerate() {
  2253	        // Owned by the workspace before anything can fail, so `release_r595` finds it.
  2254	        ws.r595_logs[i] = Some(DmaBuffer::allocate(dma, r.size)?);
  2255	        let Some(b) = ws.r595_logs[i].as_ref() else {
  2256	            return Err(-12);
  2257	        };
  2258	        // `_setupLogBufferBaremetal`: word 1 holds the buffer's own bus address.
  2259	        let mut head = [0u8; 16];
  2260	        head[8..16].copy_from_slice(&b.mapping.address.to_le_bytes());
  2261	        unsafe { dma.write_backing(&b.backing, 0, &head) }.map_err(|e| e.0)?;
  2262	        ws.r595_addrs.logs[i] = b.mapping.address;
  2263	    }
  2264	    // `kgspAllocRmStateMonitorBuffer`: one 4 KiB page, described in RMARGS. Stock only
  2265	    // logs an allocation failure and boots with (0, 0) in RMARGS; so does this.
  2266	    ws.r595_state_monitor = DmaBuffer::allocate(dma, 0x1000).ok();
  2267	    // `kmemsysInitFlushSysmemBuffer_GA100`: one page, RM_PAGE_SIZE, uncached sysmem; unlike
  2268	    // the state monitor, stock fails the attach without it, and so does this.
  2269	    ws.r595_flush = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2270	    ws.r595_addrs.state_monitor = ws
  2271	        .r595_state_monitor
  2272	        .as_ref()
  2273	        .map_or(0, |b| b.mapping.address);
  2274	    let (Some(libos), Some(rmargs)) = (ws.r595_libos.as_ref(), ws.r595_rmargs.as_ref()) else {
  2275	        return Err(-12);
  2276	    };
  2277	    let queue = ws.r595_queue.as_ref();
  2278	    let page0 = match queue {
  2279	        Some(q) => q.mapping.address,
  2280	        None => ws.r595_queue_pages[0].as_ref().ok_or(-12)?.mapping.address,
  2281	    };
  2282	    ws.r595_addrs.queue_block = page0;
  2377	    fn nv_rs_pci_bus_master(pci: *mut core::ffi::c_void, enabled: bool) -> i32;
  2378	}
  2379	
  2380	/// Containment only: stops new requests from the function.
  2381	unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
  2382	    unsafe { nv_rs_pci_bus_master(pci, false) }
  2383	}
  2384	
  2385	/// Builds the two init-RPC payloads into the workspace: `GspSystemInfo` from the PCI
  2386	/// function (`_kgspPrepareSystemInfo`) and the stock registry table
  2387	/// (`_kgspPrepareRegistry`, `nv-reg.h` defaults).
  2388	#[inline(never)]
  2389	fn prepare_r595_payloads(
  2390	    ws: &mut GspWorkspace,
  2391	    dma: &mut LinuxDma,
src/nvidia/src/gpu/gsp_boot.rs:1180:pub enum GspFirmwareChipFamily {
src/nvidia/src/gpu/gsp_boot.rs:1189:    Gb20x = 9,

exec
/bin/bash -lc "ls -1 target/ext
nl -ba reports/blackwell-gb202-r595-attempt-4-serial.log | head -17
python3 -B - <<'PY'
from pathlib import Path
import gzip, hashlib
p=Path(\"target/vm-gb202/initramfs.cpio.gz\")
with gzip.open(p,'rb') as f:
 while True:
  header=f.read(110)
  l=int(header[94:102],16)
  size=int(header[54:62],16)
  n=f.read(l).rstrip(b'\\0').decode()
  f.read(-(110+l)%4)
  if n=='TRAILER"'!!!'"':break
  data=f.read(size)
  if n in ['init','nvidia_rs.ko','lib/firmware/nvidia/595.99.02/gsp_ga10x.bin']:
   print(n,len(data),hashlib.sha256(data).hexdigest(), data==(p.parent/'root'/n).read_bytes())
  f.read(-size%4)
PY" in /mnt/6tb/nvdriver
 succeeded in 106ms:
ogkm-oracle
ogkm-oracle-build.log
open-gpu-doc
     1	[    0.000000] Linux version 7.0.0-44-generic (buildd@lcy02-amd64-068) (x86_64-linux-gnu-gcc (Ubuntu 15.2.0-16ubuntu1) 15.2.0, GNU ld (GNU Binutils for Ubuntu) 2.46) #44-Ubuntu SMP PREEMPT_DYNAMIC Fri Nov  6 02:38:04 UTC 2026 (Ubuntu 7.0.0-44.44-generic 7.0.14)
     2	[    0.000000] Command line: console=ttyS0 panic=-1
     3	[    0.000000] KERNEL supported cpus:
     4	[    0.000000]   Intel GenuineIntel
     5	[    0.000000]   AMD AuthenticAMD
     6	[    0.000000]   Hygon HygonGenuine
     7	[    0.000000]   Centaur CentaurHauls
     8	[    0.000000]   zhaoxin   Shanghai  
     9	[    0.000000] BIOS-provided physical RAM map:
    10	[    0.000000] BIOS-e820: [mem 0x0000000000000000-0x000000000009fbff]  System RAM
    11	[    0.000000] BIOS-e820: [mem 0x000000000009fc00-0x000000000009ffff]  device reserved
    12	[    0.000000] BIOS-e820: [gap 0x00000000000a0000-0x00000000000effff]
    13	[    0.000000] BIOS-e820: [mem 0x00000000000f0000-0x00000000000fffff]  device reserved
    14	[    0.000000] BIOS-e820: [mem 0x0000000000100000-0x000000007ffdefff]  System RAM
    15	[    0.000000] BIOS-e820: [mem 0x000000007ffdf000-0x000000007fffffff]  device reserved
    16	[    0.000000] BIOS-e820: [gap 0x0000000080000000-0x00000000afffffff]
    17	[    0.000000] BIOS-e820: [mem 0x00000000b0000000-0x00000000bfffffff]  device reserved
nvidia_rs.ko 8520624 f06c3e79b3f40af653733fcf852b220d504bc834f36cbcaba5f22bbd96bc8109 True
init 1561 2312765a9f64ae93d49149b1a1f8babd9d0f8c440ee2cb07bcbef6b168647f41 True
lib/firmware/nvidia/595.99.02/gsp_ga10x.bin 72873968 f2848c5da315a636a4b03945b9edebb762eda2140df750ce2cf140b9d4b19fc3 True

 succeeded in 27039ms:
   648	    let mut halted = false;
   649	    let mut halt_status = Err(NV_ERR_TIMEOUT);
   650	    for _ in 0..polls.halt.max(1) {
   651	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
   652	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
   653	                halted = true;
   654	                halt_status = Ok(());
   655	                break;
   656	            }
   657	            Ok(_) => host.delay_us(10),
   658	            Err(e) => {
   659	                halt_status = Err(e);
   660	                break;
   661	            }
   662	        }
   663	    }
   664	    R595Unload {
   665	        // kgspUnloadRm returns the RPC status first, then the teardown status; the
   666	        // suspend wait's result is not part of it.
   667	        status: rpc_status.and(halt_status),
   668	        halted,
   669	        suspended,
   670	    }
   671	}
   672	
   673	/// Outcome of [`unload_gsp_rm_r595`].
   674	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   675	pub struct R595Unload {
   676	    pub status: Result<(), NvStatus>,
   677	    /// A valid `CPUCTL.HALTED` read was observed: the core no longer runs and DMA may be
   678	    /// released.
   679	    pub halted: bool,
   680	    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
   681	    pub suspended: bool,
   682	}
   683	
   684	/// `NV_ERR_GENERIC`, `NV_ERR_RESET_REQUIRED`.
   685	pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xffff);
   686	pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
   687	/// `NV_VGPU_MSG_RESULT_RPC_API_CONTROL_NOT_SUPPORTED` and the VMIOP result range base
   688	/// (`DRF_BASE(NV_VGPU_MSG_RESULT__VMIOP)`).
   689	const RPC_API_CONTROL_NOT_SUPPORTED: u32 = 0xff10_0009;
   690	const VMIOP_RESULT_BASE: u32 = 0xff00_0000;
   691	
   692	/// `_issueRpcAndWait`'s reply mapping: success, the API-control "not supported" result
   693	/// as-is, NV status codes below the VMIOP range as-is, every VMIOP result as generic.
   694	pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
   695	    if r == 0 {
   696	        Ok(())
   697	    } else if r == RPC_API_CONTROL_NOT_SUPPORTED || r < VMIOP_RESULT_BASE {
   698	        Err(NvStatus(r))
   699	    } else {
   700	        Err(NV_ERR_GENERIC)
   701	    }
   702	}
   703	
   704	/// `_issueRpcAndWait`'s send mapping: an exhausted `BUSY_RETRY` becomes generic.
   705	pub fn map_send_error(e: NvStatus) -> NvStatus {
   706	    if e == super::gsp_msgq::status::BUSY_RETRY {
   707	        NV_ERR_GENERIC
   708	    } else {
   709	        e
   710	    }
   732	pub fn issue_rpc_and_wait_r595<H: SequencerHost>(
   733	    host: &mut H,
   734	    q: &mut GspRpcQueue,
   735	    mem: &mut (impl QueueMem + ?Sized),
   736	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   737	    st: &mut R595Rpc,
   738	    function: u32,
   739	    payload: &[u8],
   740	    send_polls: u32,
   741	    reply_polls: u32,
   742	) -> Result<usize, NvStatus> {
   743	    if st.fatal {
   744	        return Err(NV_ERR_RESET_REQUIRED);
   745	    }
   746	    let seq = st.sequence;
   747	    st.sequence = st.sequence.wrapping_add(1);
   748	    send_rpc_r595(host, q, mem, elem, function, payload, seq, send_polls)
   749	        .map_err(map_send_error)?;
   750	    wait_reply_r595(host, q, mem, elem, st, function, seq, reply_polls)
   751	}
   752	
   753	/// `_issueRpcAndWaitLarge` with `bBidirectional` (`_issueRpcLarge`): `payload` goes out as
   754	/// one record or, when larger than one RPC, as a first record plus `CONTINUATION_RECORD`s,
   755	/// every record taking a counted sequence. The reply comes back the same way: the record
   756	/// for `(function, first sequence)`, then one `CONTINUATION_RECORD` per extra request
   757	/// record at the following sequences; their payloads are concatenated into `rx_out`.
   758	/// Returns the reply byte count (at most `rx_out.len()`).
   759	#[inline(never)]
   760	#[allow(clippy::too_many_arguments)]
   761	pub fn issue_rpc_and_wait_large_r595<H: SequencerHost>(
   762	    host: &mut H,
   763	    q: &mut GspRpcQueue,
   764	    mem: &mut (impl QueueMem + ?Sized),
   765	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   766	    st: &mut R595Rpc,
  2356	    max_user_va: u64,
  2357	    page_size: u64,
  2358	    domain: u32,
  2359	    link_cap: u32,
  2360	    device_caps2: u32,
  2361	    vendor: u16,
  2362	    device: u16,
  2363	    subsystem_vendor: u16,
  2364	    subsystem_device: u16,
  2365	    bus: u8,
  2366	    slot: u8,
  2367	    revision: u8,
  2368	    bar0_is_64bit: u8,
  2369	    flr_supported: u8,
  2370	    is_primary: u8,
  2371	    kvm_guest: u8,
  2372	    pad: u8,
  2373	}
  2374	
  2375	extern "C" {
  2376	    fn nv_rs_pci_host_info(pci: *mut core::ffi::c_void, out: *mut HostPciInfoFfi) -> i32;
  2377	    fn nv_rs_pci_bus_master(pci: *mut core::ffi::c_void, enabled: bool) -> i32;
  2378	}
  2379	
  2380	/// Containment only: stops new requests from the function.
  2381	unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
  2382	    unsafe { nv_rs_pci_bus_master(pci, false) }
  2383	}
  2384	
  2385	/// Builds the two init-RPC payloads into the workspace: `GspSystemInfo` from the PCI
  2386	/// function (`_kgspPrepareSystemInfo`) and the stock registry table
  2387	/// (`_kgspPrepareRegistry`, `nv-reg.h` defaults).
  2388	#[inline(never)]
  2389	fn prepare_r595_payloads(
  2390	    ws: &mut GspWorkspace,
  2391	    dma: &mut LinuxDma,
  2392	    pci: *mut core::ffi::c_void,
  2393	) -> Result<(), i32> {
  2394	    use nv_rs_core::gpu::{gsp_registry_595, gsp_sysinfo_595};
  2395	    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
  2396	    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2397	    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
  2398	    let mut f = HostPciInfoFfi::default();
  2399	    let rc = unsafe { nv_rs_pci_host_info(pci, &mut f) };
  2400	    if rc != 0 {
  2401	        return Err(rc);
  2402	    }
  2403	    let h = gsp_sysinfo_595::HostPciInfo {
  2404	        bar0: f.bar0,
  2405	        bar1: f.bar1,
  3220	#[inline(never)]
  3221	pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
  3222	    let family = boot_id.arch_family().ok_or(-95)?;
  3223	    if !family.uses_gsp_rm() {
  3224	        return Err(-95);
  3225	    }
  3226	    let fw_family = GspFirmwareChipFamily::from_boot_id(&boot_id);
  3227	    if fw_family == GspFirmwareChipFamily::Null {
  3228	        return Err(-95);
  3229	    }
  3230	    let pci = lease.pci_token();
  3231	    unsafe {
  3232	        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
  3233	        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
  3234	    }
  3235	    // Preserve software-only no-write gate when bringup=0.
  3236	    if level == 0 {
  3237	        return Err(-95);
  3238	    }
  3239	
  3240	    // A live session already owns this GPU's GSP, so a second open of the node must reuse
  3241	    // it. Booting again would hand GSP a second set of payload addresses, and
  3242	    // `GspSessionPool::install` would then tear down (reset included) the session it had
  3243	    // just created, publishing a session whose engine is stopped.
  3244	    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3245	        return Ok(());
  3246	    }
  3247	
  3248	    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
  3249	    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
  3250	    if gsp_abi() == GspAbiVersion::R595
  3251	        && !r595_bootstrap_available(fw_family)
  3252	    {
  3253	        note_r595_exit(pci, 0, Err(-95));
  3254	        return Err(-95);
  3255	    }
  3256	    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
  3257	    // decided before the firmware request and held until the boot returns.
  3258	    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
  3259	        let Some(claim) = R595BootClaim::take() else {
  3260	            note_r595_exit(pci, 0, Err(-16));
  3261	            return Err(-16);
  3262	        };
  3263	        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3264	            note_r595_exit(pci, 0, Err(-16));
  3265	            return Err(-16);
  3266	        }
  3267	        Some(claim)
  3268	    } else {
  3269	        None
  3270	    };
  3271	
  3272	    // Request firmware in sleepable process context before locking registers.
  3273	    let loaded = match unsafe { LoadedGspFirmware::request(pci, fw_family) } {
  3274	        Ok(fw) => {
  3275	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
  3276	            fw
  3277	        }
  3278	        Err(err) => {
  3279	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
  3280	            if gsp_abi() == GspAbiVersion::R595 {
  3281	                note_r595_exit(pci, 0, Err(err));
  3282	            }
  3283	            return Err(err);
  3284	        }
  3285	    };
  3286	
  3287	    if gsp_abi() == GspAbiVersion::R595 {
  3288	        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
  3289	    }
  3290	
  3291	    let mut ws = HeapWorkspace::allocate()?;
  3292	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  3293	    let wpr_dma = DmaBuffer::allocate(&mut dma, GSP_WPR_META_DMA_BYTES)?;
  3294	    let cmdq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
  3295	        Ok(b) => b,
  3296	        Err(e) => {
  3297	            wpr_dma.release(&mut dma);
  3298	            let _ = dma.close_in_place();
  3299	            return Err(e);
     1	# Attempt 4 approved (2026-12-04 13:59 JST)
     2	
     3	The operator has approved attempt 4 with the round-30 build (module f06c3e79, sysmem flush fix). The operator will now run the FLR reset and launch /mnt/6tb/nvdriver/run-attempt.sh with sudo (detached). Preserve the attempt 3 serial log before it is overwritten. When the run finishes, score it with vfio_gb202_plan.py --score and write the analysis to reports/. No further boot attempts without separate approval.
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
/home/darask/src/open-gpu-kernel-modules-580.178.04/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c
/home/darask/src/open-gpu-kernel-modules-580.178.04/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c
/home/darask/.cache/nvdriver-ref/595.99.02/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c
/home/darask/.cache/nvdriver-ref/595.99.02/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c
/home/darask/.cache/nvdriver-ref/580.178.04/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c
/home/darask/.cache/nvdriver-ref/580.178.04/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c
/mnt/6tb/nvdriver/target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c
/mnt/6tb/nvdriver/target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c

exec
/bin/bash -lc "nl -ba target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c | sed -n '34,112p'
nl -ba target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c | sed -n '83,145p;223,266p'
grep -nE 'FlushBuffer|FlushSysmem' target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c
find target/ext/ogkm-oracle -name 'kernel_gsp_gh100.c'
nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '542,567p'
grep -nEi 'gate|sha256' target/vm-gb202/audit.json | cut -c 1-300" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    34	 * @param[in] pGpu                OBJGPU pointer
    35	 * @param[in[ pKernelMemorySystem KernelMemorySystem pointer
    36	 *
    37	 * @returns void
    38	 */
    39	void
    40	kmemsysProgramSysmemFlushBuffer_GB10B
    41	(
    42	    OBJGPU *pGpu,
    43	    KernelMemorySystem *pKernelMemorySystem
    44	)
    45	{
    46	    NvU32                  alignedSysmemFlushBufferAddr   = 0x0;
    47	    NvU32                  alignedSysmemFlushBufferAddrHi = 0x0;
    48	
    49	    NV_ASSERT(pKernelMemorySystem->sysmemFlushBuffer != 0);
    50	
    51	    // alignedSysmemFlushBufferAddr will have the lower 32 bits of the buffer address
    52	    alignedSysmemFlushBufferAddr = NvU64_LO32(pKernelMemorySystem->sysmemFlushBuffer);
    53	
    54	    // alignedSysmemFlushBufferAddrHi will have the upper 32 bits of the buffer address
    55	    alignedSysmemFlushBufferAddrHi = NvU64_HI32(pKernelMemorySystem->sysmemFlushBuffer);
    56	
    57	    // Assert when Sysmem Flush buffer has more than 52-bit address
    58	    NV_ASSERT((alignedSysmemFlushBufferAddrHi & (~NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI_ADR_MASK)) == 0);
    59	
    60	    alignedSysmemFlushBufferAddrHi &= NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI_ADR_MASK;
    61	
    62	    GPU_FLD_WR_DRF_NUM(pGpu, _PFB, _FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI, _ADR, alignedSysmemFlushBufferAddrHi);
    63	    GPU_FLD_WR_DRF_NUM(pGpu, _PFB, _FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, _ADR, alignedSysmemFlushBufferAddr);
    64	}
    65	
    66	/*!
    67	 * @brief Validate the sysmemFlushBuffer val and assert
    68	 *
    69	 * @param[in] pGpu                OBJGPU pointer
    70	 * @param[in[ pKernelMemorySystem KernelMemorySystem pointer
    71	 *
    72	 * @returns void
    73	 */
    74	NV_STATUS
    75	kmemsysAssertSysmemFlushBufferValid_GB10B
    76	(
    77	    OBJGPU *pGpu,
    78	    KernelMemorySystem *pKernelMemorySystem
    79	)
    80	{
    81	    NvU32 regPfbFbhub0PcieFlushSysmemAddrValLo = GPU_REG_RD_DRF(pGpu, _PFB, _FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, _ADR);
    82	    NvU32 regPfbFbhub0PcieFlushSysmemAddrValHi = GPU_REG_RD_DRF(pGpu, _PFB, _FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI, _ADR);
    83	
    84	    if (regPfbFbhub0PcieFlushSysmemAddrValLo == 0 && regPfbFbhub0PcieFlushSysmemAddrValHi == 0)
    85	    {
    86	        return NV_ERR_INVALID_STATE;
    87	    }
    88	
    89	    return NV_OK;
    90	}
    91	
    92	/*!
    93	 * @brief Gets the address shift for the sysmem flush buffer address.
    94	 *
    95	 * @param[in] pGpu                OBJGPU pointer
    96	 * @param[in[ pKernelMemorySystem KernelMemorySystem pointer
    97	 *
    98	 * @returns NvU32 - The number of bits the address needs to be shifted by
    99	 */
   100	NvU32
   101	kmemsysGetFlushSysmemBufferAddrShift_GB10B
   102	(
   103	    OBJGPU *pGpu,
   104	    KernelMemorySystem *pKernelMemorySystem
   105	)
   106	{
   107	    return portUtilCountTrailingZeros32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO_ADR_MASK);
   108	}
    83	
    84	    kmemsysInitRegistryOverrides(pGpu, pKernelMemorySystem);
    85	
    86	    if (IS_GSP_CLIENT(pGpu))
    87	    {
    88	        // Setting up the sysmem flush buffer needs to be done very early in some cases
    89	        // as it's required for the GPU to perform a system flush. One such case is
    90	        // resetting GPU FALCONs and in particular resetting the PMU as part of VBIOS
    91	        // init.
    92	        NV_ASSERT_OK_OR_RETURN(kmemsysInitFlushSysmemBuffer_HAL(pGpu, pKernelMemorySystem));
    93	
    94	    }
    95	
    96	    return NV_OK;
    97	}
    98	
    99	NV_STATUS
   100	kmemsysStatePreInitLocked_IMPL
   101	(
   102	    OBJGPU *pGpu,
   103	    KernelMemorySystem *pKernelMemorySystem
   104	)
   105	{
   106	    NV_STATUS status = NV_OK;
   107	    MEMORY_SYSTEM_STATIC_CONFIG *pStaticConfig;
   108	
   109	    pStaticConfig =
   110	        portMemAllocNonPaged(sizeof(*pStaticConfig));
   111	    NV_ASSERT_TRUE_OR_GOTO(status,
   112	        (pStaticConfig != NULL),
   113	        NV_ERR_INSUFFICIENT_RESOURCES,
   114	        exit);
   115	    portMemSet(pStaticConfig, 0, sizeof(*pStaticConfig));
   116	    //
   117	    // Assign the pointer immediately after allocating to make sure it will
   118	    // always be freed
   119	    //
   120	    pKernelMemorySystem->pStaticConfig = pStaticConfig;
   121	
   122	    NV_ASSERT_OK_OR_GOTO(status,
   123	        kmemsysInitStaticConfig_HAL(
   124	            pGpu, pKernelMemorySystem, pStaticConfig),
   125	        exit);
   126	
   127	exit:
   128	    if (status != NV_OK)
   129	    {
   130	        portMemFree((void *)pKernelMemorySystem->pStaticConfig);
   131	        pKernelMemorySystem->pStaticConfig = NULL;
   132	    }
   133	
   134	    return status;
   135	}
   136	
   137	/*
   138	 * Initialize the Kernel Memory System state.
   139	 *
   140	 * @param[in]  pGpu pointer to the GPU instance.
   141	 * @param[in]  pKernelMemorySystem pointer to the kernel side KernelMemorySystem instance.
   142	 *
   143	 * @return NV_OK upon success.
   144	 */
   145	NV_STATUS kmemsysStateInitLocked_IMPL
   223	
   224	        //
   225	        // Ask GMMU to set the large page size after we have initialized
   226	        // memory and before we initialize BAR2.
   227	        //
   228	        NV_CHECK_OK_OR_RETURN(LEVEL_ERROR,
   229	            kgmmuCheckAndDecideBigPageSize_HAL(pGpu, pKernelGmmu));
   230	    }
   231	
   232	fail:
   233	    return status;
   234	}
   235	
   236	NV_STATUS
   237	kmemsysStatePreLoad_IMPL
   238	(
   239	    OBJGPU *pGpu,
   240	    KernelMemorySystem *pKernelMemorySystem,
   241	    NvU32 flags
   242	)
   243	{
   244	    //
   245	    // Program the sysmem flush buffer address and assert that the register contents are valid.
   246	    // The HAL wiring is such that a given RM build will only do one or the other (e.g., RM offloaded
   247	    // to ucode won't program the register itself but will assert that its contents are valid).
   248	    //
   249	    kmemsysProgramSysmemFlushBuffer_HAL(pGpu, pKernelMemorySystem);
   250	    NV_ASSERT_OK_OR_RETURN(kmemsysAssertSysmemFlushBufferValid_HAL(pGpu, pKernelMemorySystem));
   251	
   252	    // Self Hosted GPUs should have its memory onlined by now.
   253	    if (gpuIsSelfHosted(pGpu) &&
   254	        pGpu->getProperty(pGpu, PDB_PROP_GPU_COHERENT_CPU_MAPPING) &&
   255	        osNumaOnliningEnabled(pGpu->pOsGpuInfo) &&
   256	        !pKernelMemorySystem->bNumaNodesAdded)
   257	    {
   258	        //
   259	        // TODO: Bug 1945658: Deferred error checking from stateInit so that stateDestroy
   260	        // gets called. Refer kmemsysNumaAddMemory_HAL call site for further
   261	        // details.
   262	        //
   263	        return NV_ERR_INVALID_STATE;
   264	    }
   265	
   266	    return NV_OK;
92:        NV_ASSERT_OK_OR_RETURN(kmemsysInitFlushSysmemBuffer_HAL(pGpu, pKernelMemorySystem));
154:    NV_ASSERT_OK_OR_GOTO(status, kmemsysEnsureSysmemFlushBufferInitialized(pGpu, pKernelMemorySystem), fail);
249:    kmemsysProgramSysmemFlushBuffer_HAL(pGpu, pKernelMemorySystem);
250:    NV_ASSERT_OK_OR_RETURN(kmemsysAssertSysmemFlushBufferValid_HAL(pGpu, pKernelMemorySystem));
396:    pKernelMemorySystem->sysmemFlushBuffer = 0;
397:    memdescFree(pKernelMemorySystem->pSysmemFlushBufferMemDesc);
398:    memdescDestroy(pKernelMemorySystem->pSysmemFlushBufferMemDesc);
399:    pKernelMemorySystem->pSysmemFlushBufferMemDesc = NULL;
865:kmemsysEnsureSysmemFlushBufferInitialized_IMPL
878:    return kmemsysInitFlushSysmemBuffer_HAL(pGpu, pKernelMemorySystem);
target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c
   542	        }
   543	        event::GSP_LOCKDOWN_NOTICE if plen >= 1 => {
   544	            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
   545	        }
   546	        event::PFM_REQ_HNDLR_STATE_SYNC_CALLBACK => {
   547	            done.pfm_state_sync_events = done.pfm_state_sync_events.saturating_add(1);
   548	        }
   549	        // Host-service requests. Stock `_kgspProcessRpcEvent` logs a failed handler and keeps
   550	        // polling ("soldier on"); on GB202 the generic-bootloader handler itself is the
   551	        // unsupported stub. The HS-binary service (`kgspLoadAndExecuteHsBinary_GA102`) is
   552	        // not implemented here: the request is recorded (attempt-1 candidate) and the wait
   553	        // goes on, so a GSP that depends on it ends in the INIT_DONE timeout with evidence.
   554	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   555	            done.load_exec_requests = done.load_exec_requests.saturating_add(1);
   556	            done.last_load_exec = rpc.function;
   557	        }
   558	        event::GSP_POST_NOCAT_RECORD => {
   559	            done.nocat_records_seen = done.nocat_records_seen.saturating_add(1);
   560	        }
   561	        f if is_fatal_event(f) => {
   562	            done.reset_required_events = done.reset_required_events.saturating_add(1);
   563	        }
   564	        _ => done.other_events = done.other_events.saturating_add(1),
   565	    }
   566	    None
   567	}

exec
/bin/bash -lc "python3 -B - <<'PY'
import runpy, io, contextlib
from pathlib import Path
from unittest.mock import Mock
s=runpy.run_path('tools/blackwell/vfio_gb202_plan.py')['score']
rc=Path('target/vm-gb202/qemu.rc')
p=Path('reports/blackwell-gb202-r595-attempt-4-serial.log')
raw=p.read_text()
normal=raw.replace('GB202_R595_OPEN_[    4.936387] nvidia_rs 0000:00:03.0: bringup note 47530007 00000000\\nRC=0','GB202_R595_OPEN_RC=0')
def result(b):
 m=Mock()
 m.read_text.return_value=b
 with contextlib.redirect_stdout(io.StringIO()): return 'FAIL' if s(m,rc) else 'PASS'
for marker in ('GB202_R595_ATTEMPT_FAIL','GB202_R595_OPEN_RC=1','GB202_R595_OPEN_RC=0'):
 print(marker, result(normal.replace('GB202_R595_ATTEMPT_PASS','noise\\n'+marker+'\\nGB202_R595_ATTEMPT_PASS')),result(normal.replace('GB202_R595_ATTEMPT_PASS','noise[ 4.97] printk\\n'+marker+'\\nGB202_R595_ATTEMPT_PASS')))
PY" in /mnt/6tb/nvdriver
 succeeded in 0ms:
GB202_R595_ATTEMPT_FAIL FAIL PASS
GB202_R595_OPEN_RC=1 FAIL PASS
GB202_R595_OPEN_RC=0 FAIL PASS

exec
/bin/bash -lc "grep -n -A75 'kgspTeardown_GH100' target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2836,2879p'
nl -ba target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c | sed -n '385,402p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
1122:kgspTeardown_GH100
1123-(
1124-    OBJGPU *pGpu,
1125-    KernelGsp *pKernelGsp,
1126-    KernelGspUnloadMode unloadMode
1127-)
1128-{
1129-    // Wait for GSP to halt to allow ACR and GSP FMC to finish shutdown
1130-    return kflcnWaitForHaltRiscv_HAL(pGpu, staticCast(pKernelGsp, KernelFalcon), GPU_TIMEOUT_DEFAULT, 0);
1131-}
1132-
1133-void
1134-kgspGetGspRmBootUcodeStorage_GH100
1135-(
1136-    OBJGPU *pGpu,
1137-    KernelGsp *pKernelGsp,
1138-    BINDATA_STORAGE **ppBinStorageImage,
1139-    BINDATA_STORAGE **ppBinStorageDesc
1140-)
1141-{
1142-
1143-        ConfidentialCompute *pCC = GPU_GET_CONF_COMPUTE(pGpu);
1144-        if (pCC != NULL && pCC->getProperty(pCC, PDB_PROP_CONFCOMPUTE_CC_FEATURE_ENABLED))
1145-        {
1146-            const BINDATA_ARCHIVE *pBinArchiveConcatenatedFMCDesc = kgspGetBinArchiveConcatenatedFMCDesc_HAL(pKernelGsp);
1147-            const BINDATA_ARCHIVE *pBinArchiveConcatenatedFMC     = kgspGetBinArchiveConcatenatedFMC_HAL(pKernelGsp);
1148-
1149-            if (kgspIsDebugModeEnabled(pGpu, pKernelGsp))
1150-            {
1151-                *ppBinStorageImage = (BINDATA_STORAGE *)bindataArchiveGetStorage(pBinArchiveConcatenatedFMC, BINDATA_LABEL_UCODE_IMAGE_DBG);
1152-                *ppBinStorageDesc  = (BINDATA_STORAGE *)bindataArchiveGetStorage(pBinArchiveConcatenatedFMCDesc, BINDATA_LABEL_UCODE_DESC_DBG);
1153-            }
1154-            else
1155-            {
1156-                *ppBinStorageImage = (BINDATA_STORAGE *)bindataArchiveGetStorage(pBinArchiveConcatenatedFMC, BINDATA_LABEL_UCODE_IMAGE_PROD);
1157-                *ppBinStorageDesc  = (BINDATA_STORAGE *)bindataArchiveGetStorage(pBinArchiveConcatenatedFMCDesc, BINDATA_LABEL_UCODE_DESC_PROD);
1158-            }
1159-
1160-            return;
1161-        }
1162-
1163-    kgspGetGspRmBootUcodeStorage_GA102(pGpu, pKernelGsp, ppBinStorageImage, ppBinStorageDesc);
1164-}
1165-
1166-NV_STATUS
1167-kgspIssueNotifyOp_GH100
1168-(
1169-    OBJGPU *pGpu,
1170-    KernelGsp *pKernelGsp,
1171-    NvU32 opCode,
1172-    NvU32 *pArgs,
1173-    NvU32 argc
1174-)
1175-{
1176-    NV_STATUS status = NV_OK;
1177-    NotifyOpSharedSurface *pNotifyOpSharedSurface;
1178-    PORT_ATOMIC NvU32 *pInUse;
1179-    volatile NvU32 *pSeqAddr;
1180-    volatile NvU32 *pStatusAddr;
1181-    NvU32 *pOpCodeAddr;
1182-    NvU32 *pArgsAddr;
1183-    NvU32 *pArgcAddr;
1184-
1185-    NvU32 seqValue;
1186-    NvU32 i;
1187-    RMTIMEOUT timeout;
1188-
1189-    ct_assert(sizeof(PORT_ATOMIC NvU32) == sizeof(NvU32));
1190-    ct_assert(NV_ALIGNOF(PORT_ATOMIC NvU32) == NV_ALIGNOF(NvU32));
1191-
1192-    // 1. Validate the arguments.
1193-    NV_CHECK_OR_RETURN(LEVEL_ERROR, opCode < GSP_NOTIFY_OP_OPCODE_MAX, NV_ERR_INVALID_ARGUMENT);
1194-    NV_CHECK_OR_RETURN(LEVEL_ERROR, argc <= GSP_NOTIFY_OP_MAX_ARGUMENT_COUNT, NV_ERR_INVALID_ARGUMENT);
1195-    NV_CHECK_OR_RETURN(LEVEL_ERROR, (argc == 0 || pArgs != NULL), NV_ERR_INVALID_ARGUMENT);
1196-
1197-    // 2. Set up ptrs to the shared memory.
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
  2866	            ring_pages: GSP_RING_PAGES,
  2867	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  2868	            confidential_compute: false,
  2869	        };
  2870	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  2871	            .map_err(status_errno)?;
  2872	        state
  2873	            .wpr_meta
  2874	            .write_le_bytes(&mut state.wpr_bytes)
  2875	            .ok_or(-22)?;
  2876	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  2877	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  2878	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  2879	        let mut mem = DmaQueueMem {
   385	    // memory will fail, which will cause failures in future RM init attempts.
   386	    //
   387	    if (pKernelMemorySystem->memPartitionNumaInfo != NULL)
   388	    {
   389	        if (pKernelMemorySystem->bNumaNodesAdded == NV_TRUE)
   390	        {
   391	            kmemsysNumaRemoveAllMemory_HAL(pGpu, pKernelMemorySystem);
   392	        }
   393	        portMemFree(pKernelMemorySystem->memPartitionNumaInfo);
   394	    }
   395	
   396	    pKernelMemorySystem->sysmemFlushBuffer = 0;
   397	    memdescFree(pKernelMemorySystem->pSysmemFlushBufferMemDesc);
   398	    memdescDestroy(pKernelMemorySystem->pSysmemFlushBufferMemDesc);
   399	    pKernelMemorySystem->pSysmemFlushBufferMemDesc = NULL;
   400	
   401	    portMemSet(pKernelMemorySystem->gpuInstanceMemConfig, 0, sizeof(pKernelMemorySystem->gpuInstanceMemConfig));
   402	}

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '290,344p'
grep -nE 'fn .*firmware|fwversion|595.99.02' src/nvidia/kernel/gsp_bringup.rs | head -32
python3 -B -c 'print(0x17e5f,0x457f7f0)'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   290	    // `kgspSetCmdQueueHead_TU102(queueIdx 0, value 0)`: a doorbell, not an index.
   291	    host.write32(NV_PGSP_QUEUE_HEAD_0, 0)?;
   292	    Ok(())
   293	}
   294	
   295	/// Receives one RPC; payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`.
   296	pub fn recv_rpc_r595(
   297	    q: &mut GspRpcQueue,
   298	    mem: &mut (impl QueueMem + ?Sized),
   299	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   300	) -> Result<Option<(RpcHeader, usize)>, NvStatus> {
   301	    let Some(len) = q.receive(mem, elem)? else {
   302	        return Ok(None);
   303	    };
   304	    // Stock (`GspMsgQueueReceiveStatus`, `_kgspRpcDrainOneEvent`) validates only the element
   305	    // checksum and sequence; it never checks `header_version` or `signature` of what GSP
   306	    // sends. Neither does this: a strict decode would fail the boot on a header stock
   307	    // accepts. The length still bounds the payload.
   308	    let b = &elem[RPC_OFF..PAYLOAD_OFF];
   309	    let rd = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
   310	    let rpc = RpcHeader {
   311	        header_version: rd(0),
   312	        signature: rd(4),
   313	        length: rd(8),
   314	        function: rd(12),
   315	        rpc_result: rd(16),
   316	        rpc_result_private: rd(20),
   317	        sequence: rd(24),
   318	        cpu_rm_gfid: rd(28),
   319	    };
   320	    if (rpc.length as usize) < RPC_HEADER_BYTES {
   321	        return Err(NvStatus(0x25)); // NV_ERR_INVALID_DATA
   322	    }
   323	    Ok(Some((rpc, len.saturating_sub(PAYLOAD_OFF))))
   324	}
   325	
   326	/// `GspStatusQueueInit`: link the status queue once GSP-RM has created it, with a full
   327	/// fence before every attempt.
   328	pub fn link_status_queue_r595<H: SequencerHost>(
   329	    host: &mut H,
   330	    q: &mut GspRpcQueue,
   331	    mem: &mut (impl QueueMem + ?Sized),
   332	    layout: &SharedQueueLayout,
   333	    polls: u32,
   334	) -> Result<(), NvStatus> {
   335	    for _ in 0..polls.max(1) {
   336	        mem.fence();
   337	        if q.msgq
   338	            .rx_link(
   339	                mem,
   340	                layout.statq_offset() as usize,
   341	                layout.statq_size as u32,
   342	                QUEUE_ELEMENT_SIZE_MIN as u32,
   343	            )
   344	            .is_ok()
68:/// Runs of firmware data at [`GSP_RADIX3_CHUNK_BYTES`]: 80 MiB. 595.99.02's
105:    fn nv_rs_firmware_request(
112:    fn nv_rs_firmware_release(handle: *mut c_void);
3213:/// 3. Validates ELF64 sections & `"580.178.04"` `.fwversion`, computes `GspRadix3Layout`,
97887 72873968

codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **The scorer can turn FAIL into PASS.** I reproduced it by placing `noise[ 4.97] printk` immediately before a standalone `GB202_R595_ATTEMPT_FAIL` in an otherwise passing record. The substitution deletes the newline, leaving `noiseGB202_R595_ATTEMPT_FAIL`, which the anchored verdict check misses. A second `OPEN_RC=1` or `OPEN_RC=0` disappears the same way. Only stage 3 is scoped after START, and its regex accepts any driver or BDF. | [vfio_gb202_plan.py:210](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:210), [vfio_gb202_plan.py:215](/mnt/6tb/nvdriver/tools/blackwell/vfio_gb202_plan.py:215) | Preserve raw markers. Repair only a recognized split marker around a complete expected printk. Reject ambiguous fragments and duplicate starts, opens, or verdicts. Require ordered notes from `nvidia_rs` on the selected BDF. |
| High | **DMA safety after retirement remains unproven.** Exit `07=0` implies the driver read back `0/0`, released its buffers, and closed the DMA context. The post-open PCI command word is `0x0107`, with BME set. GSP HALTED and flush-register readback establish neither completion of outstanding DMA nor quiescence of other requesters. The capture shows no resulting corruption. | [serial:460](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:460), [serial:463](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:463), [gsp_bringup.rs:3119](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3119), [restore:3134](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3134), [retirement:2213](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2213) | Establish device-wide quiescence before zeroing the target and freeing pages. For this terminal level-1 path, clear and verify BME and account for in-flight transactions. Park the buffers if completion cannot be established. |
| Medium | **The flush pair is the leading explanation for attempts 2 and 3.** Both recorded `INIT_DONE=0x40`. Stock returns that status for a zero pair. Attempt 4 alone measured `0/0`, programmed `0x01148000/0`, and passed. Neither earlier run recorded the pair or the failing firmware call site. The new page allocation also changes DMA layout. Attempt 1 has no INIT_DONE result. | [attempt 2:526](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-2-serial.log:526), [attempt 3:516](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-3-serial.log:516), [stock check:84](/mnt/6tb/nvdriver/target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c:84), [allocation:2269](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2269), [attempt 4:448](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:448), [attempt 1:447](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-1-serial.log:447) | Qualify “root cause confirmed.” A firmware call-site trace or a controlled comparison holding allocation and layout fixed would distinguish causation from correlation. |
| Low | **The early notes support the reported sequence.** `02=9` identifies GB20x, `01=1` marks entry, and `03=0457f7f0` records firmware byte count. The archived 595.99.02 image matches that count. `08/09` are admission reads, `0a/0b` are programming readbacks checked against the allocated address, and `01=2` follows the WPR write and flush. | [serial:445](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:445), [family/stage:3232](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3232), [firmware:3275](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3275), [admission:2766](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2766), [readback:2824](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2824), [WPR:2876](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2876) | Label `03` as byte count and cite the archive digest for image identity. |
| Low | **The success chain holds.** `23=2d03` follows acceptance of sequence-zero INIT_DONE with raw result zero and a matched `SET_GUEST_SYSTEM_INFO` reply. `20/21` follow successful static-info decoding and report 97,887 MiB and handle `c2000006`. `05=0` requires both successful unload RPC and halt. `06=3` records valid MAILBOX0 suspend and CPUCTL HALTED reads. `04=3` counts three **other events**. `01=3` is the success stage. | [serial:453](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:453), [INIT_DONE:532](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:532), [reply matching:879](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:879), [post-init notes:3001](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3001), [unload observations:637](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:637), [combined status:667](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:667), [event count/stage:3067](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3067) | Give `04` its own timeline entry and decoder label. Describe `05` as combined unload-and-halt status. |
| Info | **The raw capture supports one attempt-4 open.** It contains one boot, a 05:00:20 UTC guest clock, one START, and 16 live `nvidia_rs` notes on `0000:00:03.0`. All 16 recur with identical timestamps in the scripted `dmesg` replay. The split open result encloses exactly the replayed exit note. One guest PASS and power-down follow. QEMU rc is 0, the archived module hashes to `f06c3e79…`, and attempts 1–3 still score FAIL with rc 0. The reused log and rc paths leave no tamper-evident run binding. | [clock:373](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:373), [START:439](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:439), [split:460](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:460), [replay:477](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-4-serial.log:477), [guest init:19](/mnt/6tb/nvdriver/target/vm-gb202/root/init:19), [decoder:44](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:44), [runner:3](/mnt/6tb/nvdriver/run-attempt.sh:3), [qemu.rc:1](/mnt/6tb/nvdriver/target/vm-gb202/qemu.rc:1) | Bind the serial log, rc, and module/firmware hashes to one run ID. Add `-no-reboot` to the actual runner. |

PASS CONFIRMED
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
