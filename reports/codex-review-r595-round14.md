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
session id: 01a23e91-42a4-74a0-9fa9-b585394c0373
--------
user
Adversarial review, round 14, narrow. Round 13 (reports/codex-review-r595-round13.md) ranked attempt-1 candidates. Review only these new changes against stock 595.99.02 (/home/darask/src/open-gpu-kernel-modules-595.99.02) and kernel safety: (a) gsp_msgq.rs GspRpcQueue::receive: elemCount now accepts n >= need (bounded by ELEMENT_BUF_BYTES), returns Ok(None) without consuming if fewer than n slots are published; last_rx_reject reasons; rx_history/rx_records; reset() field-wise. (b) gsp_boot_r595.rs: GSP_LOAD_EXEC_* now recorded (load_exec_requests/last_load_exec) and the INIT_DONE wait continues (stock logs a failed handler and keeps polling); lenient received RPC header decode; r595_failure_snapshot (24 words) and its kernel notes 0x47530030..47 in src/nvidia/kernel/gsp_bringup.rs. Look for: infinite loops or livelock (e.g. Ok(None) forever on a lying elemCount within the 6 s deadline is fine, but anything unbounded), sequence/consumption divergence from stock that could desync the queue, wrong snapshot indices, any behaviour change for R580 paths that share GspRpcQueue. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix.
codex
I’ll trace the changed receive and boot paths against stock 595.99.02, then check the shared R580 callers and the snapshot-to-note mapping. I’ll keep the review read-only.
exec
/bin/bash -lc "rg -n 'GSP_LOAD_EXEC|elementCount|elemCount' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "rg --files | rg '(gsp_msgq|gsp_boot_r595|gsp_bringup|codex-review-r595-round13)'" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc 'cat reports/codex-review-r595-round13.md' in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
session id: 01a23e87-bf71-7a72-9209-0ae91517b2e2
--------
user
Adversarial review, round 13. The first real GB202 attempt failed; read reports/blackwell-gb202-r595-attempt-1-analysis.md and reports/blackwell-gb202-r595-attempt-serial.log. Tasks: (1) Using the 595.99.02 sources at /home/darask/src/open-gpu-kernel-modules-595.99.02, challenge the analysis: is the failure localisation right (COT accepted, failure inside execute_gsp_boot_r595 after COT, fast non-timeout error ~0.8 s after stage 2)? Rank the concrete root-cause candidates in our code (src/nvidia/src/gpu/gsp_boot_r595.rs, gsp_msgq.rs, gsp_boot_gb20x.rs, gsp_fsp.rs, src/nvidia/kernel/gsp_bringup.rs) where we diverge from stock in a way that would fail fast on real GB202 but not in our simulators. Specifically consider: GSP_LOAD_EXEC_HS_BINARY/GENERIC_BOOTLOADER (stock binds kgspLoadAndExecuteHsBinary_GA102 for GB202), the strict elemCount check in GspRpcQueue::receive, the RPC header checks, events stock handles during POLL_BOOTUP (UCODE_LIBOS_PRINT, OS_ERROR_LOG...), the confirm_running mailbox/FMC-error checks (e.g. MAILBOX0 nonzero after lockdown release on GB202), the status-queue link, and anything else. (2) Review the new instrumentation (execute_gsp_boot_r595_traced, R595Step, r595_failure_snapshot, note_r595_failure notes 0x47530030..3d, lenient received-header decode, park errno precedence): will a second attempt identify the cause in one run? What is missing (e.g. queue pointers, GSP log buffers)? Do not modify files. Output a markdown table: rank/severity, finding, evidence (file:line, stock file:line), fix. Be concise.
codex
I’ll trace the serial output against the Rust and 595.99.02 source paths, then check which competing failures the new notes can distinguish. I’ll keep the review read-only.
exec
/bin/bash -lc 'wc -l src/nvidia/src/gpu/{gsp_boot_r595,gsp_msgq,gsp_boot_gb20x,gsp_fsp}.rs src/nvidia/kernel/gsp_bringup.rs && ls /home/darask/src/open-gpu-kernel-modules-595.99.02' in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1016 src/nvidia/src/gpu/gsp_boot_r595.rs
   621 src/nvidia/src/gpu/gsp_msgq.rs
   355 src/nvidia/src/gpu/gsp_boot_gb20x.rs
   540 src/nvidia/src/gpu/gsp_fsp.rs
  3424 src/nvidia/kernel/gsp_bringup.rs
  5956 total
CODE_OF_CONDUCT.md
CONTRIBUTING.md
COPYING
Makefile
README.md
SECURITY.md
kernel-open
nouveau
nv-compiler.sh
src
utils.mk
version.mk

exec
/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-serial.log | tail -220' in /mnt/6tb/nvdriver
 succeeded in 0ms:
   239	[    0.155686] pci_bus 0000:00: root bus resource [bus 00-ff]
   240	[    0.155728] pci 0000:00:00.0: [8086:29c0] type 00 class 0x060000 conventional PCI endpoint
   241	[    0.156147] pci 0000:00:01.0: [1234:1111] type 00 class 0x030000 conventional PCI endpoint
   242	[    0.157148] pci 0000:00:01.0: BAR 0 [mem 0xfd000000-0xfdffffff pref]
   243	[    0.157164] pci 0000:00:01.0: BAR 2 [mem 0xfc158000-0xfc158fff]
   244	[    0.157186] pci 0000:00:01.0: ROM [mem 0xfc140000-0xfc14ffff pref]
   245	[    0.157227] pci 0000:00:01.0: Video device with shadowed ROM at [mem 0x000c0000-0x000dffff]
   246	[    0.157414] pci 0000:00:02.0: [8086:10d3] type 00 class 0x020000 PCIe Root Complex Integrated Endpoint
   247	[    0.158399] pci 0000:00:02.0: BAR 0 [mem 0xfc100000-0xfc11ffff]
   248	[    0.158403] pci 0000:00:02.0: BAR 1 [mem 0xfc120000-0xfc13ffff]
   249	[    0.158418] pci 0000:00:02.0: BAR 2 [io  0xc0c0-0xc0df]
   250	[    0.158422] pci 0000:00:02.0: BAR 3 [mem 0xfc150000-0xfc153fff]
   251	[    0.158442] pci 0000:00:02.0: ROM [mem 0xfc000000-0xfc07ffff pref]
   252	[    0.158480] pci 0000:00:02.0: enabling Extended Tags
   253	[    0.159161] pci 0000:00:03.0: [10de:2bb1] type 00 class 0x030000 conventional PCI endpoint
   254	[    0.161579] pci 0000:00:03.0: BAR 0 [mem 0xf8000000-0xfbffffff]
   255	[    0.161597] pci 0000:00:03.0: BAR 1 [mem 0xe0000000000-0xe1fffffffff 64bit pref]
   256	[    0.161605] pci 0000:00:03.0: BAR 3 [mem 0xe2000000000-0xe2001ffffff 64bit pref]
   257	[    0.161609] pci 0000:00:03.0: BAR 5 [io  0xc000-0xc07f]
   258	[    0.161614] pci 0000:00:03.0: ROM [mem 0xfc080000-0xfc0fffff pref]
   259	[    0.161643] pci 0000:00:03.0: Enabling HDA controller
   260	[    0.161683] pci 0000:00:03.0: Video device with shadowed ROM at [mem 0x000c0000-0x000dffff]
   261	[    0.162150] pci 0000:00:04.0: [10de:22e8] type 00 class 0x040300 PCIe Root Complex Integrated Endpoint
   262	[    0.162796] pci 0000:00:04.0: BAR 0 [mem 0xfc154000-0xfc157fff]
   263	[    0.166796] pci 0000:00:1f.0: [8086:2918] type 00 class 0x060100 conventional PCI endpoint
   264	[    0.166816] pci 0000:00:1f.0: quirk: [io  0x0600-0x067f] claimed by ICH6 ACPI/GPIO/TCO
   265	[    0.166816] pci 0000:00:1f.2: [8086:2922] type 00 class 0x010601 conventional PCI endpoint
   266	[    0.167844] pci 0000:00:1f.2: BAR 4 [io  0xc0e0-0xc0ff]
   267	[    0.167851] pci 0000:00:1f.2: BAR 5 [mem 0xfc159000-0xfc159fff]
   268	[    0.168102] pci 0000:00:1f.3: [8086:2930] type 00 class 0x0c0500 conventional PCI endpoint
   269	[    0.168555] pci 0000:00:1f.3: BAR 4 [io  0x0700-0x073f]
   270	[    0.169837] ACPI: PCI: Interrupt link LNKA configured for IRQ 10
   271	[    0.169884] ACPI: PCI: Interrupt link LNKB configured for IRQ 10
   272	[    0.169924] ACPI: PCI: Interrupt link LNKC configured for IRQ 11
   273	[    0.169966] ACPI: PCI: Interrupt link LNKD configured for IRQ 11
   274	[    0.170005] ACPI: PCI: Interrupt link LNKE configured for IRQ 10
   275	[    0.170043] ACPI: PCI: Interrupt link LNKF configured for IRQ 10
   276	[    0.170164] ACPI: PCI: Interrupt link LNKG configured for IRQ 11
   277	[    0.170202] ACPI: PCI: Interrupt link LNKH configured for IRQ 11
   278	[    0.170242] ACPI: PCI: Interrupt link GSIA configured for IRQ 16
   279	[    0.170246] ACPI: PCI: Interrupt link GSIB configured for IRQ 17
   280	[    0.170249] ACPI: PCI: Interrupt link GSIC configured for IRQ 18
   281	[    0.170252] ACPI: PCI: Interrupt link GSID configured for IRQ 19
   282	[    0.170255] ACPI: PCI: Interrupt link GSIE configured for IRQ 20
   283	[    0.170258] ACPI: PCI: Interrupt link GSIF configured for IRQ 21
   284	[    0.170261] ACPI: PCI: Interrupt link GSIG configured for IRQ 22
   285	[    0.170264] ACPI: PCI: Interrupt link GSIH configured for IRQ 23
   286	[    0.170859] iommu: Default domain type: Translated
   287	[    0.170859] iommu: DMA domain TLB invalidation policy: lazy mode
   288	[    0.173908] SCSI subsystem initialized
   289	[    0.173913] ACPI: bus type USB registered
   290	[    0.173913] usbcore: registered new interface driver usbfs
   291	[    0.173913] usbcore: registered new interface driver hub
   292	[    0.173913] usbcore: registered new device driver usb
   293	[    0.173913] pps_core: LinuxPPS API ver. 1 registered
   294	[    0.173913] pps_core: Software ver. 5.3.6 - Copyright 2005-2007 Rodolfo Giometti <giometti@linux.it>
   295	[    0.173913] PTP clock support registered
   296	[    0.173913] EDAC MC: Ver: 3.0.0
   297	[    0.174654] NetLabel: Initializing
   298	[    0.174655] NetLabel:  domain hash size = 128
   299	[    0.174656] NetLabel:  protocols = UNLABELED CIPSOv4 CALIPSO
   300	[    0.174668] NetLabel:  unlabeled traffic allowed by default
   301	[    0.174847] mctp: management component transport protocol core
   302	[    0.174847] NET: Registered PF_MCTP protocol family
   303	[    0.174847] PCI: Using ACPI for IRQ routing
   304	[    0.247063] e820: register RAM buffer resource [mem 0x0009fc00-0x0009ffff]
   305	[    0.247065] e820: register RAM buffer resource [mem 0x7ffdf000-0x7fffffff]
   306	[    0.247089] pci 0000:00:01.0: vgaarb: setting as boot VGA device
   307	[    0.247089] pci 0000:00:01.0: vgaarb: bridge control possible
   308	[    0.247089] pci 0000:00:01.0: vgaarb: VGA device added: decodes=io+mem,owns=io+mem,locks=none
   309	[    0.247089] pci 0000:00:03.0: vgaarb: bridge control possible
   310	[    0.247089] pci 0000:00:03.0: vgaarb: VGA device added: decodes=io+mem,owns=io+mem,locks=none
   311	[    0.247089] vgaarb: loaded
   312	[    0.247089] hpet0: at MMIO 0xfed00000, IRQs 2, 8, 0
   313	[    0.247089] hpet0: 3 comparators, 64-bit 100.000000 MHz counter
   314	[    0.253817] clocksource: Switched to clocksource kvm-clock
   315	[    0.253824] VFS: Disk quotas dquot_6.6.0
   316	[    0.253824] VFS: Dquot-cache hash table entries: 512 (order 0, 4096 bytes)
   317	[    0.254082] AppArmor: AppArmor Filesystem Enabled
   318	[    0.254097] acpi PNP0C01:00: Reserved [mem 0xb0000000-0xbfffffff]
   319	[    0.254108] pnp: PnP ACPI init
   320	[    0.254299] pnp: PnP ACPI: found 4 devices
   321	[    0.259663] clocksource: acpi_pm: mask: 0xffffff max_cycles: 0xffffff, max_idle_ns: 2085701024 ns
   322	[    0.259702] NET: Registered PF_INET protocol family
   323	[    0.259778] IP idents hash table entries: 131072 (order: 8, 1048576 bytes, linear)
   324	[    0.268070] tcp_listen_portaddr_hash hash table entries: 4096 (order: 4, 65536 bytes, linear)
   325	[    0.268079] Table-perturb hash table entries: 65536 (order: 6, 262144 bytes, linear)
   326	[    0.268092] TCP established hash table entries: 65536 (order: 7, 524288 bytes, linear)
   327	[    0.268165] TCP bind hash table entries: 65536 (order: 9, 2097152 bytes, linear)
   328	[    0.268241] TCP: Hash tables configured (established 65536 bind 65536)
   329	[    0.268269] MPTCP token hash table entries: 8192 (order: 6, 196608 bytes, linear)
   330	[    0.268287] UDP hash table entries: 4096 (order: 6, 262144 bytes, linear)
   331	[    0.268306] UDP-Lite hash table entries: 4096 (order: 6, 262144 bytes, linear)
   332	[    0.268343] NET: Registered PF_UNIX/PF_LOCAL protocol family
   333	[    0.268349] NET: Registered PF_XDP protocol family
   334	[    0.268356] pci_bus 0000:00: resource 4 [io  0x0000-0x0cf7 window]
   335	[    0.268358] pci_bus 0000:00: resource 5 [io  0x0d00-0xffff window]
   336	[    0.268359] pci_bus 0000:00: resource 6 [mem 0x000a0000-0x000bffff window]
   337	[    0.268359] pci_bus 0000:00: resource 7 [mem 0x80000000-0xafffffff window]
   338	[    0.268360] pci_bus 0000:00: resource 8 [mem 0xc0000000-0xfebfffff window]
   339	[    0.268360] pci_bus 0000:00: resource 9 [mem 0xe0000000000-0xe7fffffffff window]
   340	[    0.268445] pci 0000:00:04.0: extending delay after power-on from D3hot to 20 msec
   341	[    0.268513] PCI: CLS 64 bytes, default 64
   342	[    0.268545] PCI-DMA: Using software bounce buffering for IO (SWIOTLB)
   343	[    0.268546] software IO TLB: mapped [mem 0x0000000078043000-0x000000007c043000] (64MB)
   344	[    0.268563] clocksource: tsc: mask: 0xffffffffffffffff max_cycles: 0x3143404a908, max_idle_ns: 440795209397 ns
   345	[    0.268616] Trying to unpack rootfs image as initramfs...
   346	[    0.272646] Initialise system trusted keyrings
   347	[    0.272657] Key type blacklist registered
   348	[    0.273542] workingset: timestamp_bits=36 max_order=21 bucket_order=0
   349	[    0.273730] squashfs: version 4.0 (2009/01/31) Phillip Lougher
   350	[    0.273793] fuse: init (API version 7.45)
   351	[    0.278475] integrity: Platform Keyring initialized
   352	[    0.278477] integrity: Machine keyring initialized
   353	[    0.282964] Key type asymmetric registered
   354	[    0.282964] Asymmetric key parser 'x509' registered
   355	[    0.282974] Block layer SCSI generic (bsg) driver version 0.4 loaded (major 242)
   356	[    0.283065] io scheduler mq-deadline registered
   357	[    0.285295] ledtrig-cpu: registered to indicate activity on CPUs
   358	[    0.285365] input: Power Button as /devices/platform/LNXPWRBN:00/input/input0
   359	[    0.285390] ACPI: button: Power Button [PWRF]
   360	[    0.287514] Serial: 8250/16550 driver, 32 ports, IRQ sharing enabled
   361	[    0.309086] 00:03: ttyS0 at I/O 0x3f8 (irq = 4, base_baud = 115200) is a 16550A
   362	[    0.310824] Linux agpgart interface v0.103
   363	[    0.312091] loop: module loaded
   364	[    0.312177] ACPI: bus type drm_connector registered
   365	[    0.312260] tun: Universal TUN/TAP device driver, 1.6
   366	[    0.312279] PPP generic driver version 2.4.2
   367	[    0.312335] i8042: PNP: PS/2 Controller [PNP0303:KBD,PNP0f13:MOU] at 0x60,0x64 irq 1,12
   368	[    0.312856] serio: i8042 KBD port at 0x60,0x64 irq 1
   369	[    0.312859] serio: i8042 AUX port at 0x60,0x64 irq 12
   370	[    0.312952] mousedev: PS/2 mouse device common for all mice
   371	[    0.313006] rtc_cmos PNP0B00:00: RTC can wake from S4
   372	[    0.313324] rtc_cmos PNP0B00:00: registered as rtc0
   373	[    0.313364] rtc_cmos PNP0B00:00: setting system clock to 2026-12-04T00:42:26 UTC (1796344946)
   374	[    0.313399] rtc_cmos PNP0B00:00: alarms up to one day, y3k, 242 bytes nvram, hpet irqs
   375	[    0.313403] i2c_dev: i2c /dev entries driver
   376	[    0.313412] device-mapper: core: CONFIG_IMA_DISABLE_HTABLE is disabled. Duplicate IMA measurements will not be recorded in the IMA log.
   377	[    0.313418] device-mapper: uevent: version 1.0.3
   378	[    0.313447] device-mapper: ioctl: 4.50.0-ioctl (2025-04-28) initialised: dm-devel@lists.linux.dev
   379	[    0.313450] intel_pstate: CPU model not supported
   380	[    0.313477] drop_monitor: Initializing network drop monitor service
   381	[    0.313538] NET: Registered PF_INET6 protocol family
   382	[    0.313801] Segment Routing with IPv6
   383	[    0.313811] In-situ OAM (IOAM) with IPv6
   384	[    0.313830] NET: Registered PF_PACKET protocol family
   385	[    0.313865] Key type dns_resolver registered
   386	[    0.315437] input: AT Translated Set 2 keyboard as /devices/platform/i8042/serio0/input/input1
   387	[    0.315619] IPI shorthand broadcast: enabled
   388	[    0.316914] sched_clock: Marking stable (257001883, 59229330)->(319700308, -3469095)
   389	[    0.319411] registered taskstats version 1
   390	[    0.322462] Loading compiled-in X.509 certificates
   391	[    0.322735] Loaded X.509 cert 'Build time autogenerated kernel key: bc1de7c2f3460e237ee5eab5e5f0f3a3509765a0'
   392	[    0.322933] Loaded X.509 cert 'Canonical Ltd. Live Patch Signing 2025 Kmod: d541cef61dc7e793b7eb7e899970a2eef0b5dc8c'
   393	[    0.323135] Loaded X.509 cert 'Canonical Ltd. Live Patch Signing: 14df34d1a87cf37625abec039ef2bf521249b969'
   394	[    0.323348] Loaded X.509 cert 'Canonical Ltd. Kernel Module Signing 2025 Kmod: 4627603d2357a2a3f81006370894c221175893e9'
   395	[    0.323560] Loaded X.509 cert 'Canonical Ltd. Kernel Module Signing: 88f752e560a1e0737e31163a466ad7b70a850c19'
   396	[    0.323561] blacklist: Loading compiled-in revocation X.509 certificates
   397	[    0.323580] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing: 61482aa2830d0ab2ad5af10b7250da9033ddcef0'
   398	[    0.323596] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2017): 242ade75ac4a15e50d50c84b0d45ff3eae707a03'
   399	[    0.323611] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (ESM 2018): 365188c1d374d6b07c3c8f240f8ef722433d6a8b'
   400	[    0.323615] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2019): c0746fd6c5da3ae827864651ad66ae47fe24b3e8'
   401	[    0.323620] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v1): a8d54bbb3825cfb94fa13c9f8a594a195c107b8d'
   402	[    0.323624] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v2): 4cf046892d6fd3c9a5b03f98d845f90851dc6a8c'
   403	[    0.323629] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v3): 100437bb6de6e469b581e61cd66bce3ef4ed53af'
   404	[    0.323633] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (Ubuntu Core 2019): c1d57b8f6b743f23ee41f4f7ee292f06eecadfb9'
   405	[    0.325513] Demotion targets for Node 0: null
   406	[    0.325560] Key type .fscrypt registered
   407	[    0.325561] Key type fscrypt-provisioning registered
   408	[    0.325592] Key type big_key registered
   409	[    0.392358] Freeing initrd memory: 65076K
   410	[    0.392926] Key type encrypted registered
   411	[    0.392930] AppArmor: AppArmor sha256 policy hashing enabled
   412	[    0.392932] ima: No TPM chip found, activating TPM-bypass!
   413	[    0.392934] Loading compiled-in module X.509 certificates
   414	[    0.393151] Loaded X.509 cert 'Build time autogenerated kernel key: bc1de7c2f3460e237ee5eab5e5f0f3a3509765a0'
   415	[    0.393152] ima: Allocated hash algorithm: sha256
   416	[    0.393158] ima: No architecture policies found
   417	[    0.393167] evm: Initialising EVM extended attributes:
   418	[    0.393168] evm: security.selinux
   419	[    0.393168] evm: security.SMACK64
   420	[    0.393168] evm: security.SMACK64EXEC
   421	[    0.393169] evm: security.SMACK64TRANSMUTE
   422	[    0.393169] evm: security.SMACK64MMAP
   423	[    0.393169] evm: security.apparmor
   424	[    0.393169] evm: security.ima
   425	[    0.393170] evm: security.capability
   426	[    0.393170] evm: HMAC attrs: 0x1
   427	[    0.393311] PM:   Magic number: 6:19:708
   428	[    0.393426] RAS: Correctable Errors collector initialized.
   429	[    0.393522] clk: Disabling unused clocks
   430	[    0.393523] PM: genpd: Disabling unused power domains
   431	[    0.400709] Freeing unused decrypted memory: 2028K
   432	[    0.401393] Freeing unused kernel image (initmem) memory: 5316K
   433	[    0.401435] Write protecting the kernel read-only data: 43008k
   434	[    0.402161] Freeing unused kernel image (text/rodata gap) memory: 648K
   435	[    0.402452] Freeing unused kernel image (rodata/data gap) memory: 1712K
   436	[    0.407943] x86/mm: Checked W+X mappings: passed, no W+X pages found.
   437	[    0.407955] Run /init as init process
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
/bin/bash -lc 'pwd && git status --short && cat reports/blackwell-gb202-r595-attempt-1-analysis.md' in /mnt/6tb/nvdriver
 succeeded in 0ms:
/mnt/6tb/nvdriver
 M HANDOFF.md
 M kernel-open/nvidia/dma_adapter.c
 M kernel-open/nvidia/pci_adapter.c
 M kernel-open/nvidia/pci_adapter.h
 M kernel-open/nvidia/rmapi_node.c
 M reports/kernel-module-codegen-validation.json
 M reports/vm-adapter-iommu-serial.log
 M reports/vm-adapter-iommu-validation.json
 M reports/vm-adapter-serial.log
 M reports/vm-adapter-validation.json
 M reports/vm-rust-object-validation.json
 M src/nvidia/kernel/gsp_bringup.rs
 M src/nvidia/kernel/pci-fixtures.c
 M src/nvidia/kernel/pci_mock.h
 M src/nvidia/src/gpu.rs
 M src/nvidia/src/gpu/gsp_boot.rs
 M src/nvidia/src/gpu/gsp_image.rs
 M src/nvidia/src/gpu/gsp_rpc.rs
 M src/nvidia/src/gpu/gsp_sequencer.rs
 M src/nvidia/src/gpu/gsp_transport.rs
 M src/nvidia/src/gpu/gsp_ucode.rs
 M tests/dma-mock/fixture.c
 M tools/check_kernel_module.py
 M tools/test_native_compute.sh
 M tools/test_timeout_runtime.sh
 M tools/validate_all.sh
 M tools/vm/build_initramfs.sh
 M tools/vm/run_guest.py
 M tools/vm/verify_rust_guest.py
?? licenses/gsp-gb202-bindata-mit.txt
?? reports/blackwell-gb202-r595-attempt-1-analysis.md
?? reports/blackwell-gb202-r595-attempt-serial.log
?? reports/blackwell-rtxpro6000-bench-quick-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-baseline.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run1-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run1.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run2-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run2.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run3-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run3.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt.json
?? reports/blackwell-rtxpro6000-cloud-trial-plan.md
?? reports/blackwell-rtxpro6000-codex-reviews.md
?? reports/blackwell-rtxpro6000-h2d-sweep-boot3.json
?? reports/blackwell-rtxpro6000-h2d-sweep-idle.json
?? reports/blackwell-rtxpro6000-hymt3-stock595-baseline.json
?? reports/blackwell-rtxpro6000-hymt3-stock595-iommu-pt-contended.json
?? reports/blackwell-rtxpro6000-hymt3-stock595-iommu-pt.json
?? reports/blackwell-rtxpro6000-iommu-pt-comparison-contended.md
?? reports/blackwell-rtxpro6000-iommu-pt-comparison.md
?? reports/blackwell-rtxpro6000-link-watch-boot3.log
?? reports/blackwell-rtxpro6000-link-watch-busy.log
?? reports/blackwell-rtxpro6000-link-watch-idle.log
?? reports/blackwell-rtxpro6000-pcie-gen1-finding.md
?? reports/blackwell-rtxpro6000-phase0.md
?? reports/blackwell-rtxpro6000-resume.md
?? reports/codex-review-r595-round1.md
?? reports/codex-review-r595-round10.md
?? reports/codex-review-r595-round11.md
?? reports/codex-review-r595-round12.md
?? reports/codex-review-r595-round13.md
?? reports/codex-review-r595-round2.md
?? reports/codex-review-r595-round3.md
?? reports/codex-review-r595-round4.md
?? reports/codex-review-r595-round5.md
?? reports/codex-review-r595-round6.md
?? reports/codex-review-r595-round7.md
?? reports/codex-review-r595-round8.md
?? reports/codex-review-r595-round9.md
?? reports/oracle-gsp-595.json
?? run-attempt.sh
?? src/nvidia/src/gpu/gsp_boot_args.rs
?? src/nvidia/src/gpu/gsp_boot_gb20x.rs
?? src/nvidia/src/gpu/gsp_boot_gb20x/
?? src/nvidia/src/gpu/gsp_boot_r595.rs
?? src/nvidia/src/gpu/gsp_boot_r595/
?? src/nvidia/src/gpu/gsp_fsp.rs
?? src/nvidia/src/gpu/gsp_fsp/
?? src/nvidia/src/gpu/gsp_guest_info_595.rs
?? src/nvidia/src/gpu/gsp_msgq.rs
?? src/nvidia/src/gpu/gsp_msgq/
?? src/nvidia/src/gpu/gsp_queues.rs
?? src/nvidia/src/gpu/gsp_registry_595.rs
?? src/nvidia/src/gpu/gsp_static_info_595.rs
?? src/nvidia/src/gpu/gsp_sysinfo_595.rs
?? src/nvidia/src/gpu/gsp_sysinfo_595/
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_hash.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_image.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_pkey.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_sig.bin
?? src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod.bin
?? src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod_desc.bin
?? tools/.validate_nolive.sh
?? tools/blackwell/
?? tools/extract_bindata_595.py
?? tools/oracle_gsp_595.py
# GB202 R595 VFIO attempt 1: failure analysis (2026-12-04)

Analysis only. No further boot was attempted. Inputs:
- `reports/blackwell-gb202-r595-attempt-serial.log`
- `target/vm-gb202/qemu.rc` (0)
- the archived module (sha256 `35e39619…310e`, gate 1, level 1)

`vfio_gb202_plan.py --score` reports **FAIL**:
- QEMU exited 0 and the guest powered off normally. There was no host timeout.
- One open returned EIO (`GB202_R595_OPEN_RC=1`).
- The guest's verdict line was `GB202_R595_ATTEMPT_FAIL`.
- The stage-3 note never appeared.

## Timeline (guest clock)

Each note was printed twice: once on the console, then again by the init script's `dmesg` grep. There was one open.

| t (s) | note | meaning |
|---|---|---|
| 0.4188 | `47530002 00000009` | firmware family 9 (GB20x path) |
| 0.4188 | `47530001 00000001` | stage 1: R595 boot entered (claim, latch and park-slot admission passed) |
| 0.4632 | `47530003 0457f7f0` | `gsp_ga10x.bin` loaded, 72,875,504 bytes |
| 3.6391 | `47530001 00000002` | stage 2: all DMA staging done and the WPR meta written. Before this point the run also passed admission (GFW/secure boot, production fuse, CC off), bus mastering, the clock-boost CAPS query, WPR2-down and the FB-size read |
| 4.4465 | `47530005 dead0001` | teardown chose **Park**: COT was sent and HALTED was not observed. The open returned -EIO |

These notes are absent: `4753001x` (GB20x diagnostics), `4753002x` (static info) and `47530005 dead0002` (clock-boost disable failure).

## What this proves about the failure point

1. **COT was sent.** `dead0001` is only emitted when `r595_teardown(cot_sent = true, halted = false, …)` returns Park.
2. **FSP accepted the COT, and no diagnosed FSP/FMC stage failed.** Every staged failure records a `Gb20xStage` and prints `47530010..17`:
   - SigningMaterial, SecureBoot, ClockBoost, Cot (FSP response), TargetMask timeout
   - Lockdown timeout, FmcError, Mailbox, RiscvInactive

   None of those notes appeared.
3. **The post-INIT_DONE RPCs never ran.** Both `SET_GUEST_SYSTEM_INFO` and `GET_GSP_STATIC_INFO` print `4753002x` whether they succeed or fail. So `execute_gsp_boot_r595` itself returned an error, or a `?` before it did.
4. **The error was fast, not a timeout.** Only 0.81 s passes from stage 2 to teardown, and that includes the FSP COT exchange. Every timeout on this path is longer:

   | wait | budget |
   |---|---|
   | target mask | 4 s |
   | lockdown | 4 s |
   | RPC send (queue full) | 1 s |
   | status-queue link | 4 s |
   | INIT_DONE | 6 s (wall-clock deadline) |

   An expired wait in the FSP stages would also have printed a diagnostic note. So this was an immediate error.

### Remaining candidates

Each is an error returned through `?` without a diagnostic note, after the COT was accepted:

| # | Site | Fast error it can return |
|---|---|---|
| A | `wait_for_rm_init_done_r595`: `recv_rpc_r595` | Malformed or mismatched message-queue element (header, checksum, size or version disagreement between our 595 msgq layout and what GSP-RM wrote) |
| B | `init_done_event` | `GSP_INIT_DONE` carrying a nonzero `rpc_result` (GSP-RM init failed and reported it), or `GSP_LOAD_EXEC_*` (→ NOT_SUPPORTED), or a short INIT_DONE payload (→ INVALID_DATA) |
| C | `link_status_queue_r595` | A status-queue header written by GSP that our checks reject |
| D | `send_rpc_r595` (sysinfo / registry) | DMA write failure, or a queue state rejected before the doorbell |
| E | `confirm_running` / target-mask / lockdown reads | `read32` error from the locked BAR0 accessor (unlikely: the same accessor worked for every earlier read) |

A, B and C fit the 0.8 s window best: GSP-FMC and early GSP-RM come up in well under a second. Telling them apart is not possible from this log, for two reasons:

- **The original error code is discarded.** The park path returns a fixed -EIO (Codex round-12 finding L4, still open), and no note carries the `NvStatus` or the failing step.
- **No GSP state is captured on a post-COT failure** that does not go through `Gb20xFspBootstrap::fail`: no MAILBOX0/1, CPUCTL, FMC error scratch, or queue read/write pointers and first message header.

So the root cause is **not determined**. The attempt did not show any defect in the FSP/COT chain of trust; it localised the failure to the GSP-RM handshake after the COT was accepted.

## Device state after the attempt

- Both functions (01:00.0 and 01:00.1) are bound to `vfio-pci` (`driver_override=vfio-pci`), the guest is gone, and the GPU is in D3hot.
- `reset_method` is `flr bus`.
- GSP may have been left running or crashed: HALTED was never seen. The guest's DMA memory went away with the guest, and the host VFIO type1 mappings were torn down when QEMU exited.
- Per the plan, the GPU must not go back to the stock driver before a verified reset.

## Next step 1: safe return of the GPU (operator, root)

1. Keep the desktop stopped and nothing on `/dev/nvidia*`.
2. Verified function reset while still on vfio-pci:

   ```sh
   echo 1 | sudo tee /sys/bus/pci/devices/0000:01:00.0/reset
   ```

   It uses FLR, then bus reset. Check that it returns without error and that `dmesg` shows no AER or reset failure.
3. Read-only sanity check of the config space:

   ```sh
   sudo lspci -s 01:00.0 -vv
   ```

   Expect the vendor/device ID, no `<MAbort` and BARs assigned. Then:

   ```sh
   cat /sys/bus/pci/devices/0000:01:00.0/power_state
   ```
4. Give both functions back:

   ```sh
   for f in 0000:01:00.0 0000:01:00.1; do
     echo $f | sudo tee /sys/bus/pci/drivers/vfio-pci/unbind
     echo | sudo tee /sys/bus/pci/devices/$f/driver_override
   done
   echo 0000:01:00.0 | sudo tee /sys/bus/pci/drivers/nvidia/bind
   echo 0000:01:00.1 | sudo tee /sys/bus/pci/drivers/snd_hda_intel/bind
   ```
5. Confirm with `nvidia-smi` that the card is visible with no "GPU requires reset" or Xid errors. Only then restart the desktop and the GPU jobs.

**Fallback:** if the stock driver reports that the GPU needs a reset, or the probe fails, the reliable recovery is a full host reboot by the operator. FSP-booted GSP state is not always cleared by FLR. Do not retry the bind in a loop.

## Next step 2: before any second attempt (needs separate approval)

These are offline code changes so that a second attempt identifies the cause in one shot:

1. **Report the error, don't flatten it.** On every R595 failure path:
   - emit a note with the failing step id: start / send-sysinfo / send-registry / confirm / link / init-done / post-init / unload;
   - emit the raw `NvStatus`;
   - return the original errno instead of -EIO (closes L4).
2. **Post-COT state dump on any failure.** Emit the following read-only:
   - MAILBOX0/1, CPUCTL, HWCFG2, `SW_SCRATCH_GSP_FMC_ERROR`, `FALCON_OS`;
   - the command/status queue read and write pointers;
   - the header words of the first unread status-queue element (`function`, `rpc_result`, `length`, `sequence`).

   That tells A, B and C apart directly.
3. **On a received INIT_DONE with `rpc_result != 0`,** note the value. It is GSP-RM's own reason.
4. Re-check offline, against the 595.99.02 sources, every check in `recv_rpc_r595` and `link_status_queue_r595` that can reject a GSP-written header:
   - msgq element version and header size, checksum, `rxHdrOff`;
   - the status-queue `readPtr` / `writePtr` placement.

   Extend `tools/oracle_gsp_595.py` where a check is not yet oracle-backed.
5. Rebuild gate-enabled, audit, archive, preflight READY. Then a new, separately approved single attempt, ideally at a time when the GPU is idle.

exec
/bin/bash -lc "rg -n 'r595|4753|cot_sent|Gb20xStage' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "rg -n 'fn |R595Step|Err\\(' src/nvidia/src/gpu/gsp_boot_r595.rs" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_msgq.rs | sed -n '35,620p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'cat reports/codex-review-r595-round13.md' in /mnt/6tb/nvdriver
 succeeded in 0ms:
    35	
    36	const TX_WRITE_PTR: usize = 16; // offsetof(msgqTxHeader, writePtr)
    37	const MSGQ_MSG_SIZE_MIN: u32 = 16;
    38	const MSGQ_RX_HEADER_BYTES: u32 = 4;
    39	
    40	fn rd32(buf: &[u8], off: usize) -> Option<u32> {
    41	    Some(u32::from_le_bytes(buf.get(off..off + 4)?.try_into().ok()?))
    42	}
    43	
    44	/// The memory block holding both queues, as seen by the CPU. `None` = out of range or
    45	/// an access the backing could not perform.
    46	pub trait QueueMem {
    47	    /// Block size in bytes.
    48	    fn len(&self) -> usize;
    49	    /// One aligned shared 32-bit word (`volatile` access in the C).
    50	    fn rd32(&mut self, off: usize) -> Option<u32>;
    51	    fn wr32(&mut self, off: usize, v: u32) -> Option<()>;
    52	    /// Bulk copies of queue entries and headers.
    53	    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()>;
    54	    fn write(&mut self, off: usize, src: &[u8]) -> Option<()>;
    55	    /// Store fence before publishing a write pointer (`portAtomicMemoryFenceStore`).
    56	    fn fence(&mut self) {}
    57	    fn is_empty(&self) -> bool {
    58	        self.len() == 0
    59	    }
    60	}
    61	
    62	impl QueueMem for [u8] {
    63	    fn len(&self) -> usize {
    64	        <[u8]>::len(self)
    65	    }
    66	    fn rd32(&mut self, off: usize) -> Option<u32> {
    67	        rd32(self, off)
    68	    }
    69	    fn wr32(&mut self, off: usize, v: u32) -> Option<()> {
    70	        self.get_mut(off..off + 4)?
    71	            .copy_from_slice(&v.to_le_bytes());
    72	        Some(())
    73	    }
    74	    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {
    75	        let n = dst.len();
    76	        copy_bytes_novec(dst, self.get(off..off + n)?);
    77	        Some(())
    78	    }
    79	    fn write(&mut self, off: usize, src: &[u8]) -> Option<()> {
    80	        copy_bytes_novec(self.get_mut(off..off + src.len())?, src);
    81	        Some(())
    82	    }
    83	}
    84	
    85	fn read_tx_header(mem: &mut (impl QueueMem + ?Sized), off: usize) -> Option<MsgqTxHeader> {
    86	    let mut b = [0u8; MSGQ_TX_HEADER_BYTES];
    87	    mem.read(off, &mut b)?;
    88	    let f = |i: usize| rd32(&b, 4 * i);
    89	    Some(MsgqTxHeader {
    90	        version: f(0)?,
    91	        size: f(1)?,
    92	        msg_size: f(2)?,
    93	        msg_count: f(3)?,
    94	        write_ptr: f(4)?,
    95	        flags: f(5)?,
    96	        rx_hdr_off: f(6)?,
    97	        entry_off: f(7)?,
    98	    })
    99	}
   100	
   101	/// `Option<MsgqTxHeader>` whose all-zero bit pattern is `None`, so a `GspRpcQueue` in
   102	/// zero-filled kernel heap memory is already the `new()` state.
   103	#[derive(Clone, Copy, Debug, Default)]
   104	struct Linked {
   105	    hdr: MsgqTxHeader,
   106	    linked: bool,
   107	}
   108	
   109	impl Linked {
   110	    const NONE: Self = Self {
   111	        hdr: MsgqTxHeader {
   112	            version: 0,
   113	            size: 0,
   114	            msg_size: 0,
   115	            msg_count: 0,
   116	            write_ptr: 0,
   117	            flags: 0,
   118	            rx_hdr_off: 0,
   119	            entry_off: 0,
   120	        },
   121	        linked: false,
   122	    };
   123	    fn get(&self) -> Option<MsgqTxHeader> {
   124	        self.linked.then_some(self.hdr)
   125	    }
   126	    fn set(&mut self, v: Option<MsgqTxHeader>) {
   127	        match v {
   128	            Some(h) => {
   129	                self.hdr = h;
   130	                self.linked = true;
   131	            }
   132	            None => self.linked = false,
   133	        }
   134	    }
   135	}
   136	
   137	/// A location in the queue block standing in for a C pointer; `None` (NULL) is all-zero
   138	/// (`Option<NonZeroUsize>`). Real locations are never 0: they are header words at
   139	/// offset >= 0x10 inside a queue that itself starts after the page table.
   140	#[derive(Clone, Copy, Debug, Default)]
   141	struct Loc(Option<core::num::NonZeroUsize>);
   142	
   143	impl Loc {
   144	    const NONE: Self = Self(None);
   145	    fn from(v: Option<usize>) -> Self {
   146	        Self(v.and_then(core::num::NonZeroUsize::new))
   147	    }
   148	    fn get(&self) -> Option<usize> {
   149	        self.0.map(core::num::NonZeroUsize::get)
   150	    }
   151	}
   152	
   153	/// One end of a `msgq` pair (`msgqMetadata`): our TX queue plus the peer's TX queue we
   154	/// receive from. `Option<usize>` locations stand in for the C pointers, `None` = NULL.
   155	#[derive(Clone, Copy, Debug, Default)]
   156	pub struct MsgqEndpoint {
   157	    tx: Linked,
   158	    our_tx: usize,
   159	    tx_read_ptr: u32,
   160	    tx_free: u32,
   161	    rx: Linked,
   162	    their_tx: usize,
   163	    rx_read_ptr: u32,
   164	    rx_avail: u32,
   165	    rx_swapped: bool,
   166	    read_incoming: Loc,
   167	    write_incoming: Loc,
   168	    read_outgoing: Loc,
   169	}
   170	
   171	impl MsgqEndpoint {
   172	    pub const fn new() -> Self {
   173	        Self {
   174	            tx: Linked::NONE,
   175	            our_tx: 0,
   176	            tx_read_ptr: 0,
   177	            tx_free: 0,
   178	            rx: Linked::NONE,
   179	            their_tx: 0,
   180	            rx_read_ptr: 0,
   181	            rx_avail: 0,
   182	            rx_swapped: false,
   183	            read_incoming: Loc::NONE,
   184	            write_incoming: Loc::NONE,
   185	            read_outgoing: Loc::NONE,
   186	        }
   187	    }
   188	
   189	    /// Back to the `new()` state, field by field (no bulk store for the kernel gate).
   190	    pub fn reset(&mut self) {
   191	        self.tx.set(None);
   192	        self.our_tx = 0;
   193	        self.tx_read_ptr = 0;
   194	        self.tx_free = 0;
   195	        self.rx.set(None);
   196	        self.their_tx = 0;
   197	        self.rx_read_ptr = 0;
   198	        self.rx_avail = 0;
   199	        self.rx_swapped = false;
   200	        self.read_incoming = Loc::from(None);
   201	        self.write_incoming = Loc::from(None);
   202	        self.read_outgoing = Loc::from(None);
   203	    }
   204	
   205	    fn our_rx_hdr(&self) -> Option<usize> {
   206	        self.tx.get().map(|t| self.our_tx + t.rx_hdr_off as usize)
   207	    }
   208	
   209	    fn their_rx_hdr(&self) -> Option<usize> {
   210	        self.rx.get().map(|r| self.their_tx + r.rx_hdr_off as usize)
   211	    }
   212	
   213	    /// `msgqTxCreate`: our TX queue at `mem[off..off + size]`. `Err` carries the C status.
   214	    /// Arguments follow the C signature one for one.
   215	    #[allow(clippy::too_many_arguments)]
   216	    pub fn tx_create(
   217	        &mut self,
   218	        mem: &mut (impl QueueMem + ?Sized),
   219	        off: usize,
   220	        size: u32,
   221	        msg_size: u32,
   222	        hdr_align: u32,
   223	        entry_align: u32,
   224	        flags: u32,
   225	    ) -> Result<(), i32> {
   226	        if self.tx.get().is_some() {
   227	            return Err(-1);
   228	        }
   229	        if (off as u64) & ((1u64 << hdr_align.min(63)) - 1) != 0 {
   230	            return Err(-1);
   231	        }
   232	        let tx = MsgqTxHeader::create(size, msg_size, hdr_align, entry_align, flags).ok_or(-1)?;
   233	        if QueueMem::len(mem) < off + size as usize {
   234	            return Err(-1);
   235	        }
   236	        // Publish the header first; commit local state only once that worked, so a failed
   237	        // attempt can be retried on the same endpoint.
   238	        mem.write(off, &tx.encode()).ok_or(-1)?;
   239	        self.tx.set(Some(tx));
   240	        self.our_tx = off;
   241	        self.rx_avail = 0;
   242	        self.tx_free = tx.msg_count - 1;
   243	        self.rx_swapped = (flags & MSGQ_FLAGS_SWAP_RX != 0)
   244	            && self
   245	                .rx
   246	                .get()
   247	                .is_some_and(|r| r.flags & MSGQ_FLAGS_SWAP_RX != 0);
   248	        if self.rx_swapped {
   249	            self.read_outgoing = Loc::from(self.our_rx_hdr());
   250	            self.read_incoming = Loc::from(self.their_rx_hdr());
   251	        } else {
   252	            self.read_incoming = Loc::from(self.our_rx_hdr());
   253	            if self.rx.get().is_some() {
   254	                self.read_outgoing = Loc::from(self.their_rx_hdr());
   255	            }
   256	        }
   257	        Ok(())
   258	    }
   259	
   260	    /// `msgqRxLink`: the peer's TX queue at `mem[off..off + size]`.
   261	    pub fn rx_link(
   262	        &mut self,
   263	        mem: &mut (impl QueueMem + ?Sized),
   264	        off: usize,
   265	        size: u32,
   266	        msg_size: u32,
   267	    ) -> Result<(), i32> {
   268	        if self.rx.get().is_some() {
   269	            return Err(-1);
   270	        }
   271	        if msg_size < MSGQ_MSG_SIZE_MIN {
   272	            return Err(-2);
   273	        }
   274	        if msg_size > size {
   275	            return Err(-3);
   276	        }
   277	        let rx = read_tx_header(mem, off).ok_or(-5)?;
   278	        if (size as u64) < rx.entry_off as u64 + msg_size as u64 {
   279	            return Err(-6);
   280	        }
   281	        if rx.size != size {
   282	            return Err(-7);
   283	        }
   284	        if rx.msg_size != msg_size {
   285	            return Err(-8);
   286	        }
   287	        if rx.version != MSGQ_VERSION {
   288	            return Err(-9);
   289	        }
   290	        // Note: like the C, the entryOff bound uses *our* tx.rxHdrOff.
   291	        let our_rx_hdr_off = self.tx.get().map_or(0, |t| t.rx_hdr_off);
   292	        if (rx.rx_hdr_off as usize) < MSGQ_TX_HEADER_BYTES
   293	            || (rx.entry_off as u64) < our_rx_hdr_off as u64 + MSGQ_RX_HEADER_BYTES as u64
   294	            || rx.msg_count != (size - rx.entry_off) / msg_size
   295	        {
   296	            return Err(-10);
   297	        }
   298	        // Not in the C: the peer's read-pointer word must be aligned and lie between its
   299	        // header and its first entry, so a corrupt status-queue header cannot point our
   300	        // pointer reads/writes into message data.
   301	        if rx.rx_hdr_off % 4 != 0
   302	            || u64::from(rx.rx_hdr_off) + u64::from(MSGQ_RX_HEADER_BYTES) > u64::from(rx.entry_off)
   303	        {
   304	            return Err(-10);
   305	        }
   306	        let swapped = self
   307	            .tx
   308	            .get()
   309	            .is_some_and(|t| t.flags & MSGQ_FLAGS_SWAP_RX != 0)
   310	            && (rx.flags & MSGQ_FLAGS_SWAP_RX != 0);
   311	        let their_rx_hdr = off + rx.rx_hdr_off as usize;
   312	        let (read_outgoing, read_incoming) = if swapped {
   313	            (self.our_rx_hdr(), Some(their_rx_hdr))
   314	        } else {
   315	            (
   316	                Some(their_rx_hdr),
   317	                if self.tx.get().is_some() {
   318	                    self.our_rx_hdr()
   319	                } else {
   320	                    self.read_incoming.get()
   321	                },
   322	            )
   323	        };
   324	        // Publish our zero read pointer first; commit the link only if that worked, so a
   325	        // failed attempt can be retried (the C would report "already linked" forever).
   326	        mem.wr32(read_outgoing.ok_or(-12)?, 0).ok_or(-12)?;
   327	        self.rx.set(Some(rx));
   328	        self.their_tx = off;
   329	        self.rx_swapped = swapped;
   330	        self.write_incoming = Loc::from(Some(off + TX_WRITE_PTR));
   331	        self.read_outgoing = Loc::from(read_outgoing);
   332	        self.read_incoming = Loc::from(read_incoming);
   333	        self.rx_read_ptr = 0;
   334	        Ok(())
   335	    }
   336	
   337	    /// `msgqTxGetFreeSpace`.
   338	    pub fn tx_free_space(&mut self, mem: &mut (impl QueueMem + ?Sized)) -> u32 {
   339	        let (Some(tx), Some(ri)) = (self.tx.get(), self.read_incoming.get()) else {
   340	            return 0;
   341	        };
   342	        let Some(rp) = mem.rd32(ri) else { return 0 };
   343	        self.tx_read_ptr = rp;
   344	        if rp >= tx.msg_count {
   345	            return 0;
   346	        }
   347	        let mut free = rp
   348	            .wrapping_add(tx.msg_count)
   349	            .wrapping_sub(tx.write_ptr)
   350	            .wrapping_sub(1);
   351	        if free >= tx.msg_count {
   352	            free -= tx.msg_count;
   353	        }
   354	        self.tx_free = free;
   355	        free
   356	    }
   357	
   358	    /// `msgqTxGetWriteBuffer`: offset of the `n`-th free entry.
   359	    pub fn tx_write_buffer(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Option<usize> {
   360	        let tx = self.tx.get()?;
   361	        if n >= self.tx_free && n >= self.tx_free_space(mem) {
   362	            return None;
   363	        }
   364	        let mut wp = tx.write_ptr + n;
   365	        if wp >= tx.msg_count {
   366	            wp -= tx.msg_count;
   367	        }
   368	        Some(self.our_tx + tx.entry_off as usize + (wp * tx.msg_size) as usize)
   369	    }
   370	
   371	    /// `msgqTxSubmitBuffers`.
   372	    pub fn tx_submit(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Result<(), i32> {
   373	        let Some(mut tx) = self.tx.get() else {
   374	            return Err(-1);
   375	        };
   376	        if n > self.tx_free && n > self.tx_free_space(mem) {
   377	            return Err(-1);
   378	        }
   379	        tx.write_ptr += n;
   380	        if tx.write_ptr >= tx.msg_count {
   381	            tx.write_ptr -= tx.msg_count;
   382	        }
   383	        mem.wr32(self.our_tx + TX_WRITE_PTR, tx.write_ptr)
   384	            .ok_or(-2)?;
   385	        self.tx.set(Some(tx));
   386	        self.tx_free -= n;
   387	        Ok(())
   388	    }
   389	
   390	    /// `msgqRxGetReadAvailable`.
   391	    pub fn rx_available(&mut self, mem: &mut (impl QueueMem + ?Sized)) -> u32 {
   392	        let (Some(mut rx), Some(wi)) = (self.rx.get(), self.write_incoming.get()) else {
   393	            return 0;
   394	        };
   395	        let Some(wp) = mem.rd32(wi) else { return 0 };
   396	        rx.write_ptr = wp;
   397	        self.rx.set(Some(rx));
   398	        if wp >= rx.msg_count {
   399	            return 0;
   400	        }
   401	        let mut avail = wp + rx.msg_count - self.rx_read_ptr;
   402	        if avail >= rx.msg_count {
   403	            avail -= rx.msg_count;
   404	        }
   405	        self.rx_avail = avail;
   406	        avail
   407	    }
   408	
   409	    /// `msgqRxGetReadBuffer`: offset of the `n`-th unread entry.
   410	    pub fn rx_read_buffer(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Option<usize> {
   411	        let rx = self.rx.get()?;
   412	        if n >= self.rx_avail && n >= self.rx_available(mem) {
   413	            return None;
   414	        }
   415	        let mut rp = self.rx_read_ptr + n;
   416	        if rp >= rx.msg_count {
   417	            rp -= rx.msg_count;
   418	        }
   419	        Some(self.their_tx + rx.entry_off as usize + (rp * rx.msg_size) as usize)
   420	    }
   421	
   422	    /// `msgqRxMarkConsumed`.
   423	    pub fn rx_mark_consumed(
   424	        &mut self,
   425	        mem: &mut (impl QueueMem + ?Sized),
   426	        n: u32,
   427	    ) -> Result<(), i32> {
   428	        let Some(rx) = self.rx.get() else {
   429	            return Err(-1);
   430	        };
   431	        if n > self.rx_avail && n > self.rx_available(mem) {
   432	            return Err(-1);
   433	        }
   434	        let mut rp = self.rx_read_ptr + n;
   435	        if rp >= rx.msg_count {
   436	            rp -= rx.msg_count;
   437	        }
   438	        // Our reads of the consumed entries must complete before GSP may reuse them.
   439	        mem.fence();
   440	        mem.wr32(self.read_outgoing.get().ok_or(-2)?, rp)
   441	            .ok_or(-2)?;
   442	        self.rx_read_ptr = rp;
   443	        self.rx_avail -= n;
   444	        Ok(())
   445	    }
   446	}
   447	
   448	/// `GSP_MSG_QUEUE_ELEMENT` field offsets.
   449	const ELEM_CHECKSUM: usize = 0x20;
   450	const ELEM_SEQ: usize = 0x24;
   451	const ELEM_COUNT: usize = 0x28;
   452	/// `offsetof(rpc_message_header_v, length)` within the element.
   453	const ELEM_RPC_LENGTH: usize = QUEUE_ELEMENT_HDR_SIZE as usize + 8;
   454	/// `sizeof(GSP_MSG_QUEUE_ELEMENT)`: element header + 32-byte RPC header.
   455	const ELEM_MIN_LEN: usize = QUEUE_ELEMENT_HDR_SIZE as usize + 0x20;
   456	const PAGE: usize = QUEUE_ELEMENT_SIZE_MIN as usize;
   457	/// Work buffer every send/receive needs (`queueElementSizeMax`).
   458	pub const ELEMENT_BUF_BYTES: usize = QUEUE_ELEMENT_SIZE_MAX as usize;
   459	
   460	/// `_checkSum32` over `len` bytes rounded up to 8 (the C reads the zero padding).
   461	fn checksum32(buf: &[u8], len: usize) -> u32 {
   462	    let mut x = 0u64;
   463	    for w in buf[..len.div_ceil(8) * 8].as_chunks::<8>().0 {
   464	        x ^= u64::from_le_bytes(*w);
   465	    }
   466	    ((x >> 32) as u32) ^ (x as u32)
   467	}
   468	
   469	/// CPU side of the RM RPC queue pair (`MESSAGE_QUEUE_INFO` + its msgq handle).
   470	#[derive(Clone, Copy, Debug, Default)]
   471	pub struct GspRpcQueue {
   472	    pub msgq: MsgqEndpoint,
   473	    pub tx_seq: u32,
   474	    pub rx_seq: u32,
   475	}
   476	
   477	impl GspRpcQueue {
   478	    pub const fn new() -> Self {
   479	        Self {
   480	            msgq: MsgqEndpoint::new(),
   481	            tx_seq: 0,
   482	            rx_seq: 0,
   483	        }
   484	    }
   485	
   486	    /// Back to the `new()` state in place.
   487	    pub fn reset(&mut self) {
   488	        self.msgq.reset();
   489	        self.tx_seq = 0;
   490	        self.rx_seq = 0;
   491	    }
   492	
   493	    /// `GspMsgQueueSendCommand` (non-CC). `elem` holds the element: bytes `0x30..` are
   494	    /// the RPC (header + payload) the caller wrote; the element header is filled here.
   495	    /// Bytes past the 8-byte-padded message are zeroed (the C leaves the work buffer's
   496	    /// stale contents there; GSP ignores them). After `Ok`, ring the doorbell:
   497	    /// `NV_PGSP_QUEUE_HEAD(0) = 0` (`kgspSetCmdQueueHead_TU102`).
   498	    /// `BUSY_RETRY` = not enough free entries; nothing was submitted, retry later.
   499	    pub fn send(
   500	        &mut self,
   501	        mem: &mut (impl QueueMem + ?Sized),
   502	        elem: &mut [u8; ELEMENT_BUF_BYTES],
   503	    ) -> Result<u32, NvStatus> {
   504	        let rpc_len = rd32(elem, ELEM_RPC_LENGTH).ok_or(status::INVALID_PARAM_STRUCT)? as usize;
   505	        let msg_len = QUEUE_ELEMENT_HDR_SIZE as usize + rpc_len;
   506	        if !(ELEM_MIN_LEN..=ELEMENT_BUF_BYTES).contains(&msg_len) {
   507	            return Err(status::INVALID_PARAM_STRUCT);
   508	        }
   509	        let count = msg_len.div_ceil(PAGE);
   510	        zero_bytes_novec(&mut elem[msg_len..count * PAGE]);
   511	        elem[ELEM_SEQ..ELEM_SEQ + 4].copy_from_slice(&self.tx_seq.to_le_bytes());
   512	        elem[ELEM_COUNT..ELEM_COUNT + 4].copy_from_slice(&(count as u32).to_le_bytes());
   513	        elem[ELEM_CHECKSUM..ELEM_CHECKSUM + 4].copy_from_slice(&0u32.to_le_bytes());
   514	        let sum = checksum32(elem, msg_len);
   515	        elem[ELEM_CHECKSUM..ELEM_CHECKSUM + 4].copy_from_slice(&sum.to_le_bytes());
   516	        // Like the C, copy element by element as slots turn out free; the C spins with a
   517	        // 1 s timeout per slot, this returns at once. On `BUSY_RETRY` the copied slots are
   518	        // not submitted, so GSP never sees them.
   519	        for i in 0..count {
   520	            let dst = self
   521	                .msgq
   522	                .tx_write_buffer(mem, i as u32)
   523	                .ok_or(status::BUSY_RETRY)?;
   524	            mem.write(dst, &elem[i * PAGE..(i + 1) * PAGE])
   525	                .ok_or(status::INVALID_STATE)?;
   526	        }
   527	        // Entries must be visible before the write pointer publishes them.
   528	        mem.fence();
   529	        self.msgq
   530	            .tx_submit(mem, count as u32)
   531	            .map_err(|_| status::INVALID_STATE)?;
   532	        self.tx_seq = self.tx_seq.wrapping_add(1);
   533	        Ok(count as u32)
   534	    }
   535	
   536	    /// `GspMsgQueueReceiveStatus` (non-CC). On `Ok(Some(len))`, `elem[..len]` is the
   537	    /// element (header + RPC). `Ok(None)` = `NV_WARN_NOTHING_TO_DO`.
   538	    pub fn receive(
   539	        &mut self,
   540	        mem: &mut (impl QueueMem + ?Sized),
   541	        elem: &mut [u8; ELEMENT_BUF_BYTES],
   542	    ) -> Result<Option<usize>, NvStatus> {
   543	        let mut max_retries = 3u32;
   544	        let mut retries = 0u32;
   545	        let mut n_elements = 1u32;
   546	        let mut status = Ok(());
   547	        let mut seq_mismatch_diff = u32::MAX;
   548	        while retries < max_retries {
   549	            status = Ok(());
   550	            n_elements = 1;
   551	            let mut i = 0u32;
   552	            while i < n_elements {
   553	                let Some(src) = self.msgq.rx_read_buffer(mem, i) else {
   554	                    if i == 0 {
   555	                        return Ok(None);
   556	                    }
   557	                    status = Err(status::NOT_READY);
   558	                    break;
   559	                };
   560	                let o = i as usize * PAGE;
   561	                mem.read(src, &mut elem[o..o + PAGE])
   562	                    .ok_or(status::INVALID_STATE)?;
   563	                if i == 0 {
   564	                    n_elements = rd32(elem, ELEM_COUNT).unwrap_or(0);
   565	                    // Not in the C, which trusts `elemCount`: it must be exactly the pages
   566	                    // the advertised RPC needs. Otherwise the checksum and decoder would read
   567	                    // bytes left from an earlier message (count too small), or consumption
   568	                    // would swallow following records (too large), or zero slots would be
   569	                    // consumed forever. Refuse without consuming; the caller fails the boot.
   570	                    let rpc_len = u64::from(rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0));
   571	                    let need = (QUEUE_ELEMENT_HDR_SIZE + rpc_len).div_ceil(PAGE as u64);
   572	                    if n_elements == 0
   573	                        || u64::from(n_elements) != need
   574	                        || n_elements as usize * PAGE > ELEMENT_BUF_BYTES
   575	                    {
   576	                        return Err(status::INVALID_DATA);
   577	                    }
   578	                }
   579	                i += 1;
   580	            }
   581	            if status.is_ok() {
   582	                let len = QUEUE_ELEMENT_HDR_SIZE as usize
   583	                    + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
   584	                if len > ELEMENT_BUF_BYTES || checksum32(elem, len) != 0 {
   585	                    status = Err(status::INVALID_DATA);
   586	                } else {
   587	                    let seq = rd32(elem, ELEM_SEQ).unwrap_or(0);
   588	                    if seq != self.rx_seq {
   589	                        if seq < self.rx_seq && self.rx_seq - seq < seq_mismatch_diff {
   590	                            seq_mismatch_diff = self.rx_seq - seq;
   591	                            let _ = self.msgq.rx_mark_consumed(mem, n_elements);
   592	                            max_retries += 1;
   593	                        }
   594	                        status = Err(status::INVALID_DATA);
   595	                    } else {
   596	                        break;
   597	                    }
   598	                }
   599	            }
   600	            retries += 1;
   601	        }
   602	        let mut result = status.map(|_| 0usize);
   603	        if retries == 0 || status.is_ok() {
   604	            let msg_len =
   605	                QUEUE_ELEMENT_HDR_SIZE as usize + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
   606	            result = if !(ELEM_MIN_LEN..=ELEMENT_BUF_BYTES).contains(&msg_len) {
   607	                Err(status::INVALID_PARAM_STRUCT)
   608	            } else {
   609	                Ok(msg_len)
   610	            };
   611	        }
   612	        self.rx_seq = self.rx_seq.wrapping_add(1);
   613	        if self.msgq.rx_mark_consumed(mem, n_elements).is_err() {
   614	            result = Err(status::GENERIC);
   615	        }
   616	        result.map(Some)
   617	    }
   618	}
   619	
   620	#[cfg(test)]

 succeeded in 0ms:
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
session id: 01a23e87-bf71-7a72-9209-0ae91517b2e2
--------
user
Adversarial review, round 13. The first real GB202 attempt failed; read reports/blackwell-gb202-r595-attempt-1-analysis.md and reports/blackwell-gb202-r595-attempt-serial.log. Tasks: (1) Using the 595.99.02 sources at /home/darask/src/open-gpu-kernel-modules-595.99.02, challenge the analysis: is the failure localisation right (COT accepted, failure inside execute_gsp_boot_r595 after COT, fast non-timeout error ~0.8 s after stage 2)? Rank the concrete root-cause candidates in our code (src/nvidia/src/gpu/gsp_boot_r595.rs, gsp_msgq.rs, gsp_boot_gb20x.rs, gsp_fsp.rs, src/nvidia/kernel/gsp_bringup.rs) where we diverge from stock in a way that would fail fast on real GB202 but not in our simulators. Specifically consider: GSP_LOAD_EXEC_HS_BINARY/GENERIC_BOOTLOADER (stock binds kgspLoadAndExecuteHsBinary_GA102 for GB202), the strict elemCount check in GspRpcQueue::receive, the RPC header checks, events stock handles during POLL_BOOTUP (UCODE_LIBOS_PRINT, OS_ERROR_LOG...), the confirm_running mailbox/FMC-error checks (e.g. MAILBOX0 nonzero after lockdown release on GB202), the status-queue link, and anything else. (2) Review the new instrumentation (execute_gsp_boot_r595_traced, R595Step, r595_failure_snapshot, note_r595_failure notes 0x47530030..3d, lenient received-header decode, park errno precedence): will a second attempt identify the cause in one run? What is missing (e.g. queue pointers, GSP log buffers)? Do not modify files. Output a markdown table: rank/severity, finding, evidence (file:line, stock file:line), fix. Be concise.
codex
I’ll trace the serial output against the Rust and 595.99.02 source paths, then check which competing failures the new notes can distinguish. I’ll keep the review read-only.
exec
/bin/bash -lc 'wc -l src/nvidia/src/gpu/{gsp_boot_r595,gsp_msgq,gsp_boot_gb20x,gsp_fsp}.rs src/nvidia/kernel/gsp_bringup.rs && ls /home/darask/src/open-gpu-kernel-modules-595.99.02' in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1016 src/nvidia/src/gpu/gsp_boot_r595.rs
   621 src/nvidia/src/gpu/gsp_msgq.rs
   355 src/nvidia/src/gpu/gsp_boot_gb20x.rs
   540 src/nvidia/src/gpu/gsp_fsp.rs
  3424 src/nvidia/kernel/gsp_bringup.rs
  5956 total
CODE_OF_CONDUCT.md
CONTRIBUTING.md
COPYING
Makefile
README.md
SECURITY.md
kernel-open
nouveau
nv-compiler.sh
src
utils.mk
version.mk

exec
/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-serial.log | tail -220' in /mnt/6tb/nvdriver
 succeeded in 0ms:
   239	[    0.155686] pci_bus 0000:00: root bus resource [bus 00-ff]
   240	[    0.155728] pci 0000:00:00.0: [8086:29c0] type 00 class 0x060000 conventional PCI endpoint
   241	[    0.156147] pci 0000:00:01.0: [1234:1111] type 00 class 0x030000 conventional PCI endpoint
   242	[    0.157148] pci 0000:00:01.0: BAR 0 [mem 0xfd000000-0xfdffffff pref]
   243	[    0.157164] pci 0000:00:01.0: BAR 2 [mem 0xfc158000-0xfc158fff]
   244	[    0.157186] pci 0000:00:01.0: ROM [mem 0xfc140000-0xfc14ffff pref]
   245	[    0.157227] pci 0000:00:01.0: Video device with shadowed ROM at [mem 0x000c0000-0x000dffff]
   246	[    0.157414] pci 0000:00:02.0: [8086:10d3] type 00 class 0x020000 PCIe Root Complex Integrated Endpoint
   247	[    0.158399] pci 0000:00:02.0: BAR 0 [mem 0xfc100000-0xfc11ffff]
   248	[    0.158403] pci 0000:00:02.0: BAR 1 [mem 0xfc120000-0xfc13ffff]
   249	[    0.158418] pci 0000:00:02.0: BAR 2 [io  0xc0c0-0xc0df]
   250	[    0.158422] pci 0000:00:02.0: BAR 3 [mem 0xfc150000-0xfc153fff]
   251	[    0.158442] pci 0000:00:02.0: ROM [mem 0xfc000000-0xfc07ffff pref]
   252	[    0.158480] pci 0000:00:02.0: enabling Extended Tags
   253	[    0.159161] pci 0000:00:03.0: [10de:2bb1] type 00 class 0x030000 conventional PCI endpoint
   254	[    0.161579] pci 0000:00:03.0: BAR 0 [mem 0xf8000000-0xfbffffff]
   255	[    0.161597] pci 0000:00:03.0: BAR 1 [mem 0xe0000000000-0xe1fffffffff 64bit pref]
   256	[    0.161605] pci 0000:00:03.0: BAR 3 [mem 0xe2000000000-0xe2001ffffff 64bit pref]
   257	[    0.161609] pci 0000:00:03.0: BAR 5 [io  0xc000-0xc07f]
   258	[    0.161614] pci 0000:00:03.0: ROM [mem 0xfc080000-0xfc0fffff pref]
   259	[    0.161643] pci 0000:00:03.0: Enabling HDA controller
   260	[    0.161683] pci 0000:00:03.0: Video device with shadowed ROM at [mem 0x000c0000-0x000dffff]
   261	[    0.162150] pci 0000:00:04.0: [10de:22e8] type 00 class 0x040300 PCIe Root Complex Integrated Endpoint
   262	[    0.162796] pci 0000:00:04.0: BAR 0 [mem 0xfc154000-0xfc157fff]
   263	[    0.166796] pci 0000:00:1f.0: [8086:2918] type 00 class 0x060100 conventional PCI endpoint
   264	[    0.166816] pci 0000:00:1f.0: quirk: [io  0x0600-0x067f] claimed by ICH6 ACPI/GPIO/TCO
   265	[    0.166816] pci 0000:00:1f.2: [8086:2922] type 00 class 0x010601 conventional PCI endpoint
   266	[    0.167844] pci 0000:00:1f.2: BAR 4 [io  0xc0e0-0xc0ff]
   267	[    0.167851] pci 0000:00:1f.2: BAR 5 [mem 0xfc159000-0xfc159fff]
   268	[    0.168102] pci 0000:00:1f.3: [8086:2930] type 00 class 0x0c0500 conventional PCI endpoint
   269	[    0.168555] pci 0000:00:1f.3: BAR 4 [io  0x0700-0x073f]
   270	[    0.169837] ACPI: PCI: Interrupt link LNKA configured for IRQ 10
   271	[    0.169884] ACPI: PCI: Interrupt link LNKB configured for IRQ 10
   272	[    0.169924] ACPI: PCI: Interrupt link LNKC configured for IRQ 11
   273	[    0.169966] ACPI: PCI: Interrupt link LNKD configured for IRQ 11
   274	[    0.170005] ACPI: PCI: Interrupt link LNKE configured for IRQ 10
   275	[    0.170043] ACPI: PCI: Interrupt link LNKF configured for IRQ 10
   276	[    0.170164] ACPI: PCI: Interrupt link LNKG configured for IRQ 11
   277	[    0.170202] ACPI: PCI: Interrupt link LNKH configured for IRQ 11
   278	[    0.170242] ACPI: PCI: Interrupt link GSIA configured for IRQ 16
   279	[    0.170246] ACPI: PCI: Interrupt link GSIB configured for IRQ 17
   280	[    0.170249] ACPI: PCI: Interrupt link GSIC configured for IRQ 18
   281	[    0.170252] ACPI: PCI: Interrupt link GSID configured for IRQ 19
   282	[    0.170255] ACPI: PCI: Interrupt link GSIE configured for IRQ 20
   283	[    0.170258] ACPI: PCI: Interrupt link GSIF configured for IRQ 21
   284	[    0.170261] ACPI: PCI: Interrupt link GSIG configured for IRQ 22
   285	[    0.170264] ACPI: PCI: Interrupt link GSIH configured for IRQ 23
   286	[    0.170859] iommu: Default domain type: Translated
   287	[    0.170859] iommu: DMA domain TLB invalidation policy: lazy mode
   288	[    0.173908] SCSI subsystem initialized
   289	[    0.173913] ACPI: bus type USB registered
   290	[    0.173913] usbcore: registered new interface driver usbfs
   291	[    0.173913] usbcore: registered new interface driver hub
   292	[    0.173913] usbcore: registered new device driver usb
   293	[    0.173913] pps_core: LinuxPPS API ver. 1 registered
   294	[    0.173913] pps_core: Software ver. 5.3.6 - Copyright 2005-2007 Rodolfo Giometti <giometti@linux.it>
   295	[    0.173913] PTP clock support registered
   296	[    0.173913] EDAC MC: Ver: 3.0.0
   297	[    0.174654] NetLabel: Initializing
   298	[    0.174655] NetLabel:  domain hash size = 128
   299	[    0.174656] NetLabel:  protocols = UNLABELED CIPSOv4 CALIPSO
   300	[    0.174668] NetLabel:  unlabeled traffic allowed by default
   301	[    0.174847] mctp: management component transport protocol core
   302	[    0.174847] NET: Registered PF_MCTP protocol family
   303	[    0.174847] PCI: Using ACPI for IRQ routing
   304	[    0.247063] e820: register RAM buffer resource [mem 0x0009fc00-0x0009ffff]
   305	[    0.247065] e820: register RAM buffer resource [mem 0x7ffdf000-0x7fffffff]
   306	[    0.247089] pci 0000:00:01.0: vgaarb: setting as boot VGA device
   307	[    0.247089] pci 0000:00:01.0: vgaarb: bridge control possible
   308	[    0.247089] pci 0000:00:01.0: vgaarb: VGA device added: decodes=io+mem,owns=io+mem,locks=none
   309	[    0.247089] pci 0000:00:03.0: vgaarb: bridge control possible
   310	[    0.247089] pci 0000:00:03.0: vgaarb: VGA device added: decodes=io+mem,owns=io+mem,locks=none
   311	[    0.247089] vgaarb: loaded
   312	[    0.247089] hpet0: at MMIO 0xfed00000, IRQs 2, 8, 0
   313	[    0.247089] hpet0: 3 comparators, 64-bit 100.000000 MHz counter
   314	[    0.253817] clocksource: Switched to clocksource kvm-clock
   315	[    0.253824] VFS: Disk quotas dquot_6.6.0
   316	[    0.253824] VFS: Dquot-cache hash table entries: 512 (order 0, 4096 bytes)
   317	[    0.254082] AppArmor: AppArmor Filesystem Enabled
   318	[    0.254097] acpi PNP0C01:00: Reserved [mem 0xb0000000-0xbfffffff]
   319	[    0.254108] pnp: PnP ACPI init
   320	[    0.254299] pnp: PnP ACPI: found 4 devices
   321	[    0.259663] clocksource: acpi_pm: mask: 0xffffff max_cycles: 0xffffff, max_idle_ns: 2085701024 ns
   322	[    0.259702] NET: Registered PF_INET protocol family
   323	[    0.259778] IP idents hash table entries: 131072 (order: 8, 1048576 bytes, linear)
   324	[    0.268070] tcp_listen_portaddr_hash hash table entries: 4096 (order: 4, 65536 bytes, linear)
   325	[    0.268079] Table-perturb hash table entries: 65536 (order: 6, 262144 bytes, linear)
   326	[    0.268092] TCP established hash table entries: 65536 (order: 7, 524288 bytes, linear)
   327	[    0.268165] TCP bind hash table entries: 65536 (order: 9, 2097152 bytes, linear)
   328	[    0.268241] TCP: Hash tables configured (established 65536 bind 65536)
   329	[    0.268269] MPTCP token hash table entries: 8192 (order: 6, 196608 bytes, linear)
   330	[    0.268287] UDP hash table entries: 4096 (order: 6, 262144 bytes, linear)
   331	[    0.268306] UDP-Lite hash table entries: 4096 (order: 6, 262144 bytes, linear)
   332	[    0.268343] NET: Registered PF_UNIX/PF_LOCAL protocol family
   333	[    0.268349] NET: Registered PF_XDP protocol family
   334	[    0.268356] pci_bus 0000:00: resource 4 [io  0x0000-0x0cf7 window]
   335	[    0.268358] pci_bus 0000:00: resource 5 [io  0x0d00-0xffff window]
   336	[    0.268359] pci_bus 0000:00: resource 6 [mem 0x000a0000-0x000bffff window]
   337	[    0.268359] pci_bus 0000:00: resource 7 [mem 0x80000000-0xafffffff window]
   338	[    0.268360] pci_bus 0000:00: resource 8 [mem 0xc0000000-0xfebfffff window]
   339	[    0.268360] pci_bus 0000:00: resource 9 [mem 0xe0000000000-0xe7fffffffff window]
   340	[    0.268445] pci 0000:00:04.0: extending delay after power-on from D3hot to 20 msec
   341	[    0.268513] PCI: CLS 64 bytes, default 64
   342	[    0.268545] PCI-DMA: Using software bounce buffering for IO (SWIOTLB)
   343	[    0.268546] software IO TLB: mapped [mem 0x0000000078043000-0x000000007c043000] (64MB)
   344	[    0.268563] clocksource: tsc: mask: 0xffffffffffffffff max_cycles: 0x3143404a908, max_idle_ns: 440795209397 ns
   345	[    0.268616] Trying to unpack rootfs image as initramfs...
   346	[    0.272646] Initialise system trusted keyrings
   347	[    0.272657] Key type blacklist registered
   348	[    0.273542] workingset: timestamp_bits=36 max_order=21 bucket_order=0
   349	[    0.273730] squashfs: version 4.0 (2009/01/31) Phillip Lougher
   350	[    0.273793] fuse: init (API version 7.45)
   351	[    0.278475] integrity: Platform Keyring initialized
   352	[    0.278477] integrity: Machine keyring initialized
   353	[    0.282964] Key type asymmetric registered
   354	[    0.282964] Asymmetric key parser 'x509' registered
   355	[    0.282974] Block layer SCSI generic (bsg) driver version 0.4 loaded (major 242)
   356	[    0.283065] io scheduler mq-deadline registered
   357	[    0.285295] ledtrig-cpu: registered to indicate activity on CPUs
   358	[    0.285365] input: Power Button as /devices/platform/LNXPWRBN:00/input/input0
   359	[    0.285390] ACPI: button: Power Button [PWRF]
   360	[    0.287514] Serial: 8250/16550 driver, 32 ports, IRQ sharing enabled
   361	[    0.309086] 00:03: ttyS0 at I/O 0x3f8 (irq = 4, base_baud = 115200) is a 16550A
   362	[    0.310824] Linux agpgart interface v0.103
   363	[    0.312091] loop: module loaded
   364	[    0.312177] ACPI: bus type drm_connector registered
   365	[    0.312260] tun: Universal TUN/TAP device driver, 1.6
   366	[    0.312279] PPP generic driver version 2.4.2
   367	[    0.312335] i8042: PNP: PS/2 Controller [PNP0303:KBD,PNP0f13:MOU] at 0x60,0x64 irq 1,12
   368	[    0.312856] serio: i8042 KBD port at 0x60,0x64 irq 1
   369	[    0.312859] serio: i8042 AUX port at 0x60,0x64 irq 12
   370	[    0.312952] mousedev: PS/2 mouse device common for all mice
   371	[    0.313006] rtc_cmos PNP0B00:00: RTC can wake from S4
   372	[    0.313324] rtc_cmos PNP0B00:00: registered as rtc0
   373	[    0.313364] rtc_cmos PNP0B00:00: setting system clock to 2026-12-04T00:42:26 UTC (1796344946)
   374	[    0.313399] rtc_cmos PNP0B00:00: alarms up to one day, y3k, 242 bytes nvram, hpet irqs
   375	[    0.313403] i2c_dev: i2c /dev entries driver
   376	[    0.313412] device-mapper: core: CONFIG_IMA_DISABLE_HTABLE is disabled. Duplicate IMA measurements will not be recorded in the IMA log.
   377	[    0.313418] device-mapper: uevent: version 1.0.3
   378	[    0.313447] device-mapper: ioctl: 4.50.0-ioctl (2025-04-28) initialised: dm-devel@lists.linux.dev
   379	[    0.313450] intel_pstate: CPU model not supported
   380	[    0.313477] drop_monitor: Initializing network drop monitor service
   381	[    0.313538] NET: Registered PF_INET6 protocol family
   382	[    0.313801] Segment Routing with IPv6
   383	[    0.313811] In-situ OAM (IOAM) with IPv6
   384	[    0.313830] NET: Registered PF_PACKET protocol family
   385	[    0.313865] Key type dns_resolver registered
   386	[    0.315437] input: AT Translated Set 2 keyboard as /devices/platform/i8042/serio0/input/input1
   387	[    0.315619] IPI shorthand broadcast: enabled
   388	[    0.316914] sched_clock: Marking stable (257001883, 59229330)->(319700308, -3469095)
   389	[    0.319411] registered taskstats version 1
   390	[    0.322462] Loading compiled-in X.509 certificates
   391	[    0.322735] Loaded X.509 cert 'Build time autogenerated kernel key: bc1de7c2f3460e237ee5eab5e5f0f3a3509765a0'
   392	[    0.322933] Loaded X.509 cert 'Canonical Ltd. Live Patch Signing 2025 Kmod: d541cef61dc7e793b7eb7e899970a2eef0b5dc8c'
   393	[    0.323135] Loaded X.509 cert 'Canonical Ltd. Live Patch Signing: 14df34d1a87cf37625abec039ef2bf521249b969'
   394	[    0.323348] Loaded X.509 cert 'Canonical Ltd. Kernel Module Signing 2025 Kmod: 4627603d2357a2a3f81006370894c221175893e9'
   395	[    0.323560] Loaded X.509 cert 'Canonical Ltd. Kernel Module Signing: 88f752e560a1e0737e31163a466ad7b70a850c19'
   396	[    0.323561] blacklist: Loading compiled-in revocation X.509 certificates
   397	[    0.323580] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing: 61482aa2830d0ab2ad5af10b7250da9033ddcef0'
   398	[    0.323596] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2017): 242ade75ac4a15e50d50c84b0d45ff3eae707a03'
   399	[    0.323611] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (ESM 2018): 365188c1d374d6b07c3c8f240f8ef722433d6a8b'
   400	[    0.323615] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2019): c0746fd6c5da3ae827864651ad66ae47fe24b3e8'
   401	[    0.323620] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v1): a8d54bbb3825cfb94fa13c9f8a594a195c107b8d'
   402	[    0.323624] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v2): 4cf046892d6fd3c9a5b03f98d845f90851dc6a8c'
   403	[    0.323629] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (2021 v3): 100437bb6de6e469b581e61cd66bce3ef4ed53af'
   404	[    0.323633] Loaded X.509 cert 'Canonical Ltd. Secure Boot Signing (Ubuntu Core 2019): c1d57b8f6b743f23ee41f4f7ee292f06eecadfb9'
   405	[    0.325513] Demotion targets for Node 0: null
   406	[    0.325560] Key type .fscrypt registered
   407	[    0.325561] Key type fscrypt-provisioning registered
   408	[    0.325592] Key type big_key registered
   409	[    0.392358] Freeing initrd memory: 65076K
   410	[    0.392926] Key type encrypted registered
   411	[    0.392930] AppArmor: AppArmor sha256 policy hashing enabled
   412	[    0.392932] ima: No TPM chip found, activating TPM-bypass!
   413	[    0.392934] Loading compiled-in module X.509 certificates
   414	[    0.393151] Loaded X.509 cert 'Build time autogenerated kernel key: bc1de7c2f3460e237ee5eab5e5f0f3a3509765a0'
   415	[    0.393152] ima: Allocated hash algorithm: sha256
   416	[    0.393158] ima: No architecture policies found
   417	[    0.393167] evm: Initialising EVM extended attributes:
   418	[    0.393168] evm: security.selinux
   419	[    0.393168] evm: security.SMACK64
   420	[    0.393168] evm: security.SMACK64EXEC
   421	[    0.393169] evm: security.SMACK64TRANSMUTE
   422	[    0.393169] evm: security.SMACK64MMAP
   423	[    0.393169] evm: security.apparmor
   424	[    0.393169] evm: security.ima
   425	[    0.393170] evm: security.capability
   426	[    0.393170] evm: HMAC attrs: 0x1
   427	[    0.393311] PM:   Magic number: 6:19:708
   428	[    0.393426] RAS: Correctable Errors collector initialized.
   429	[    0.393522] clk: Disabling unused clocks
   430	[    0.393523] PM: genpd: Disabling unused power domains
   431	[    0.400709] Freeing unused decrypted memory: 2028K
   432	[    0.401393] Freeing unused kernel image (initmem) memory: 5316K
   433	[    0.401435] Write protecting the kernel read-only data: 43008k
   434	[    0.402161] Freeing unused kernel image (text/rodata gap) memory: 648K
   435	[    0.402452] Freeing unused kernel image (rodata/data gap) memory: 1712K
   436	[    0.407943] x86/mm: Checked W+X mappings: passed, no W+X pages found.
   437	[    0.407955] Run /init as init process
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
/bin/bash -lc 'pwd && git status --short && cat reports/blackwell-gb202-r595-attempt-1-analysis.md' in /mnt/6tb/nvdriver
 succeeded in 0ms:
/mnt/6tb/nvdriver
 M HANDOFF.md
 M kernel-open/nvidia/dma_adapter.c
 M kernel-open/nvidia/pci_adapter.c
 M kernel-open/nvidia/pci_adapter.h
 M kernel-open/nvidia/rmapi_node.c
 M reports/kernel-module-codegen-validation.json
 M reports/vm-adapter-iommu-serial.log
 M reports/vm-adapter-iommu-validation.json
 M reports/vm-adapter-serial.log
 M reports/vm-adapter-validation.json
 M reports/vm-rust-object-validation.json
 M src/nvidia/kernel/gsp_bringup.rs
 M src/nvidia/kernel/pci-fixtures.c
 M src/nvidia/kernel/pci_mock.h
 M src/nvidia/src/gpu.rs
 M src/nvidia/src/gpu/gsp_boot.rs
 M src/nvidia/src/gpu/gsp_image.rs
 M src/nvidia/src/gpu/gsp_rpc.rs
 M src/nvidia/src/gpu/gsp_sequencer.rs
 M src/nvidia/src/gpu/gsp_transport.rs
 M src/nvidia/src/gpu/gsp_ucode.rs
 M tests/dma-mock/fixture.c
 M tools/check_kernel_module.py
 M tools/test_native_compute.sh
 M tools/test_timeout_runtime.sh
 M tools/validate_all.sh
 M tools/vm/build_initramfs.sh
 M tools/vm/run_guest.py
 M tools/vm/verify_rust_guest.py
?? licenses/gsp-gb202-bindata-mit.txt
?? reports/blackwell-gb202-r595-attempt-1-analysis.md
?? reports/blackwell-gb202-r595-attempt-serial.log
?? reports/blackwell-rtxpro6000-bench-quick-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-baseline.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run1-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run1.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run2-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run2.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run3-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run3.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt.json
?? reports/blackwell-rtxpro6000-cloud-trial-plan.md
?? reports/blackwell-rtxpro6000-codex-reviews.md
?? reports/blackwell-rtxpro6000-h2d-sweep-boot3.json
?? reports/blackwell-rtxpro6000-h2d-sweep-idle.json
?? reports/blackwell-rtxpro6000-hymt3-stock595-baseline.json
?? reports/blackwell-rtxpro6000-hymt3-stock595-iommu-pt-contended.json
?? reports/blackwell-rtxpro6000-hymt3-stock595-iommu-pt.json
?? reports/blackwell-rtxpro6000-iommu-pt-comparison-contended.md
?? reports/blackwell-rtxpro6000-iommu-pt-comparison.md
?? reports/blackwell-rtxpro6000-link-watch-boot3.log
?? reports/blackwell-rtxpro6000-link-watch-busy.log
?? reports/blackwell-rtxpro6000-link-watch-idle.log
?? reports/blackwell-rtxpro6000-pcie-gen1-finding.md
?? reports/blackwell-rtxpro6000-phase0.md
?? reports/blackwell-rtxpro6000-resume.md
?? reports/codex-review-r595-round1.md
?? reports/codex-review-r595-round10.md
?? reports/codex-review-r595-round11.md
?? reports/codex-review-r595-round12.md
?? reports/codex-review-r595-round13.md
?? reports/codex-review-r595-round2.md
?? reports/codex-review-r595-round3.md
?? reports/codex-review-r595-round4.md
?? reports/codex-review-r595-round5.md
?? reports/codex-review-r595-round6.md
?? reports/codex-review-r595-round7.md
?? reports/codex-review-r595-round8.md
?? reports/codex-review-r595-round9.md
?? reports/oracle-gsp-595.json
?? run-attempt.sh
?? src/nvidia/src/gpu/gsp_boot_args.rs
?? src/nvidia/src/gpu/gsp_boot_gb20x.rs
?? src/nvidia/src/gpu/gsp_boot_gb20x/
?? src/nvidia/src/gpu/gsp_boot_r595.rs
?? src/nvidia/src/gpu/gsp_boot_r595/
?? src/nvidia/src/gpu/gsp_fsp.rs
?? src/nvidia/src/gpu/gsp_fsp/
?? src/nvidia/src/gpu/gsp_guest_info_595.rs
?? src/nvidia/src/gpu/gsp_msgq.rs
?? src/nvidia/src/gpu/gsp_msgq/
?? src/nvidia/src/gpu/gsp_queues.rs
?? src/nvidia/src/gpu/gsp_registry_595.rs
?? src/nvidia/src/gpu/gsp_static_info_595.rs
?? src/nvidia/src/gpu/gsp_sysinfo_595.rs
?? src/nvidia/src/gpu/gsp_sysinfo_595/
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_hash.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_image.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_pkey.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_sig.bin
?? src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod.bin
?? src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod_desc.bin
?? tools/.validate_nolive.sh
?? tools/blackwell/
?? tools/extract_bindata_595.py
?? tools/oracle_gsp_595.py
# GB202 R595 VFIO attempt 1: failure analysis (2026-12-04)

Analysis only. No further boot was attempted. Inputs:
- `reports/blackwell-gb202-r595-attempt-serial.log`
- `target/vm-gb202/qemu.rc` (0)
- the archived module (sha256 `35e39619…310e`, gate 1, level 1)

`vfio_gb202_plan.py --score` reports **FAIL**:
- QEMU exited 0 and the guest powered off normally. There was no host timeout.
- One open returned EIO (`GB202_R595_OPEN_RC=1`).
- The guest's verdict line was `GB202_R595_ATTEMPT_FAIL`.
- The stage-3 note never appeared.

## Timeline (guest clock)

Each note was printed twice: once on the console, then again by the init script's `dmesg` grep. There was one open.

| t (s) | note | meaning |
|---|---|---|
| 0.4188 | `47530002 00000009` | firmware family 9 (GB20x path) |
| 0.4188 | `47530001 00000001` | stage 1: R595 boot entered (claim, latch and park-slot admission passed) |
| 0.4632 | `47530003 0457f7f0` | `gsp_ga10x.bin` loaded, 72,875,504 bytes |
| 3.6391 | `47530001 00000002` | stage 2: all DMA staging done and the WPR meta written. Before this point the run also passed admission (GFW/secure boot, production fuse, CC off), bus mastering, the clock-boost CAPS query, WPR2-down and the FB-size read |
| 4.4465 | `47530005 dead0001` | teardown chose **Park**: COT was sent and HALTED was not observed. The open returned -EIO |

These notes are absent: `4753001x` (GB20x diagnostics), `4753002x` (static info) and `47530005 dead0002` (clock-boost disable failure).

## What this proves about the failure point

1. **COT was sent.** `dead0001` is only emitted when `r595_teardown(cot_sent = true, halted = false, …)` returns Park.
2. **FSP accepted the COT, and no diagnosed FSP/FMC stage failed.** Every staged failure records a `Gb20xStage` and prints `47530010..17`:
   - SigningMaterial, SecureBoot, ClockBoost, Cot (FSP response), TargetMask timeout
   - Lockdown timeout, FmcError, Mailbox, RiscvInactive

   None of those notes appeared.
3. **The post-INIT_DONE RPCs never ran.** Both `SET_GUEST_SYSTEM_INFO` and `GET_GSP_STATIC_INFO` print `4753002x` whether they succeed or fail. So `execute_gsp_boot_r595` itself returned an error, or a `?` before it did.
4. **The error was fast, not a timeout.** Only 0.81 s passes from stage 2 to teardown, and that includes the FSP COT exchange. Every timeout on this path is longer:

   | wait | budget |
   |---|---|
   | target mask | 4 s |
   | lockdown | 4 s |
   | RPC send (queue full) | 1 s |
   | status-queue link | 4 s |
   | INIT_DONE | 6 s (wall-clock deadline) |

   An expired wait in the FSP stages would also have printed a diagnostic note. So this was an immediate error.

### Remaining candidates

Each is an error returned through `?` without a diagnostic note, after the COT was accepted:

| # | Site | Fast error it can return |
|---|---|---|
| A | `wait_for_rm_init_done_r595`: `recv_rpc_r595` | Malformed or mismatched message-queue element (header, checksum, size or version disagreement between our 595 msgq layout and what GSP-RM wrote) |
| B | `init_done_event` | `GSP_INIT_DONE` carrying a nonzero `rpc_result` (GSP-RM init failed and reported it), or `GSP_LOAD_EXEC_*` (→ NOT_SUPPORTED), or a short INIT_DONE payload (→ INVALID_DATA) |
| C | `link_status_queue_r595` | A status-queue header written by GSP that our checks reject |
| D | `send_rpc_r595` (sysinfo / registry) | DMA write failure, or a queue state rejected before the doorbell |
| E | `confirm_running` / target-mask / lockdown reads | `read32` error from the locked BAR0 accessor (unlikely: the same accessor worked for every earlier read) |

A, B and C fit the 0.8 s window best: GSP-FMC and early GSP-RM come up in well under a second. Telling them apart is not possible from this log, for two reasons:

- **The original error code is discarded.** The park path returns a fixed -EIO (Codex round-12 finding L4, still open), and no note carries the `NvStatus` or the failing step.
- **No GSP state is captured on a post-COT failure** that does not go through `Gb20xFspBootstrap::fail`: no MAILBOX0/1, CPUCTL, FMC error scratch, or queue read/write pointers and first message header.

So the root cause is **not determined**. The attempt did not show any defect in the FSP/COT chain of trust; it localised the failure to the GSP-RM handshake after the COT was accepted.

## Device state after the attempt

- Both functions (01:00.0 and 01:00.1) are bound to `vfio-pci` (`driver_override=vfio-pci`), the guest is gone, and the GPU is in D3hot.
- `reset_method` is `flr bus`.
- GSP may have been left running or crashed: HALTED was never seen. The guest's DMA memory went away with the guest, and the host VFIO type1 mappings were torn down when QEMU exited.
- Per the plan, the GPU must not go back to the stock driver before a verified reset.

## Next step 1: safe return of the GPU (operator, root)

1. Keep the desktop stopped and nothing on `/dev/nvidia*`.
2. Verified function reset while still on vfio-pci:

   ```sh
   echo 1 | sudo tee /sys/bus/pci/devices/0000:01:00.0/reset
   ```

   It uses FLR, then bus reset. Check that it returns without error and that `dmesg` shows no AER or reset failure.
3. Read-only sanity check of the config space:

   ```sh
   sudo lspci -s 01:00.0 -vv
   ```

   Expect the vendor/device ID, no `<MAbort` and BARs assigned. Then:

   ```sh
   cat /sys/bus/pci/devices/0000:01:00.0/power_state
   ```
4. Give both functions back:

   ```sh
   for f in 0000:01:00.0 0000:01:00.1; do
     echo $f | sudo tee /sys/bus/pci/drivers/vfio-pci/unbind
     echo | sudo tee /sys/bus/pci/devices/$f/driver_override
   done
   echo 0000:01:00.0 | sudo tee /sys/bus/pci/drivers/nvidia/bind
   echo 0000:01:00.1 | sudo tee /sys/bus/pci/drivers/snd_hda_intel/bind
   ```
5. Confirm with `nvidia-smi` that the card is visible with no "GPU requires reset" or Xid errors. Only then restart the desktop and the GPU jobs.

**Fallback:** if the stock driver reports that the GPU needs a reset, or the probe fails, the reliable recovery is a full host reboot by the operator. FSP-booted GSP state is not always cleared by FLR. Do not retry the bind in a loop.

## Next step 2: before any second attempt (needs separate approval)

These are offline code changes so that a second attempt identifies the cause in one shot:

1. **Report the error, don't flatten it.** On every R595 failure path:
   - emit a note with the failing step id: start / send-sysinfo / send-registry / confirm / link / init-done / post-init / unload;
   - emit the raw `NvStatus`;
   - return the original errno instead of -EIO (closes L4).
2. **Post-COT state dump on any failure.** Emit the following read-only:
   - MAILBOX0/1, CPUCTL, HWCFG2, `SW_SCRATCH_GSP_FMC_ERROR`, `FALCON_OS`;
   - the command/status queue read and write pointers;
   - the header words of the first unread status-queue element (`function`, `rpc_result`, `length`, `sequence`).

   That tells A, B and C apart directly.
3. **On a received INIT_DONE with `rpc_result != 0`,** note the value. It is GSP-RM's own reason.
4. Re-check offline, against the 595.99.02 sources, every check in `recv_rpc_r595` and `link_status_queue_r595` that can reject a GSP-written header:
   - msgq element version and header size, checksum, `rxHdrOff`;
   - the status-queue `readPtr` / `writePtr` placement.

   Extend `tools/oracle_gsp_595.py` where a check is not yet oracle-backed.
5. Rebuild gate-enabled, audit, archive, preflight READY. Then a new, separately approved single attempt, ideally at a time when the GPU is idle.


exec
/bin/bash -lc 'nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	//! FSP chain-of-trust start of GSP-RM on GB20x (GB202): the [`R595Bootstrap`] the
     2	//! kernel will hand to `gsp_boot_r595::execute_gsp_boot_r595`.
     3	//!
     4	//! Source of truth: NVIDIA `open-gpu-kernel-modules` 595.99.02 —
     5	//! `kgspPrepareForBootstrap_GH100` → `kfspPrepareBootCommands_GH100` (secure-boot wait,
     6	//! sysmem FRTS programming, COT fill) and `kgspBootstrap_GH100` (FMC error reset, COT send,
     7	//! target-mask wait; after the init RPCs: lockdown release / FMC error, `FALCON_OS`, RISC-V
     8	//! active). Clock boost follows stock GSP-client RM: `kgspInitRm` queries the capability
     9	//! (`kfspCheckForClockBoostCapability_GB100`, [`gb20x_query_clock_boost`]) after the GFW
    10	//! wait; `kfspPrepareBootCommands_GH100` enables it when supported (the
    11	//! `RmBootGspRmWithBoostClocks` override is not set); FSP state destroy disables it
    12	//! ([`gb20x_disable_clock_boost`]). SPDM is not enabled on a non-CC boot.
    13	
    14	use super::gsp_boot_r595::R595Bootstrap;
    15	use super::gsp_fsp::{
    16	    self, gsp_target_mask_released, send_and_read, wait_secure_boot_gb202, CotPayload, FspPolls,
    17	    COT_PAYLOAD_BYTES, FRTS_BYTES, FSP_PACKET_BYTES, NVDM_TYPE_COT,
    18	};
    19	use super::gsp_sequencer::SequencerHost;
    20	use nv_rs_abi::NvStatus;
    21	
    22	/// `NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR` = `NV_PBUS_SW_SCRATCH(0x37)` (hopper/gh100 `dev_bus.h`).
    23	pub const NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR: u32 = 0x1400 + 0x37 * 4;
    24	/// GSP falcon base `0x110000` + `NV_PFALCON_FALCON_{MAILBOX0,MAILBOX1,OS,HWCFG2}`.
    25	pub const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
    26	pub const NV_PGSP_FALCON_MAILBOX1: u32 = 0x0011_0044;
    27	pub const NV_PGSP_FALCON_OS: u32 = 0x0011_0080;
    28	/// GSP RISC-V base `0x111000` + `NV_PRISCV_RISCV_CPUCTL` (ampere/ga102 `dev_riscv_pri.h`,
    29	/// `kflcnIsRiscvActive_GA102` is GB202's binding); `ACTIVE_STAT` is bit 7.
    30	pub const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
    31	/// `NV_PFALCON_FALCON_HWCFG2_RISCV_BR_PRIV_LOCKDOWN` (bit 13; 0 = unlocked).
    32	const HWCFG2_RISCV_BR_PRIV_LOCKDOWN: u32 = 1 << 13;
    33	
    34	/// Everything the FSP start needs, already placed in coherent sysmem by the caller.
    35	#[derive(Clone, Copy, Debug)]
    36	pub struct Gb20xFspInputs<'a> {
    37	    /// GSP-FMC image (`gsp_ucode::r595_fmc_for`), copied to its own 4 KiB-aligned buffer.
    38	    pub fmc_image_dma: u64,
    39	    pub fmc_hash384: &'a [u8],
    40	    pub fmc_signature: &'a [u8],
    41	    pub fmc_public_key: &'a [u8],
    42	    /// `GSP_FMC_BOOT_PARAMS` page (`gsp_fsp::GspFmcBootParams`).
    43	    pub fmc_params_dma: u64,
    44	    /// `RM_RISCV_UCODE_DESC.appVersion` of the GSP-RM boot ucode (0 for GB202 v6).
    45	    pub app_version: u32,
    46	    /// Result of [`gb20x_query_clock_boost`].
    47	    pub clock_boost_supported: bool,
    48	    pub polls: Gb20xPolls,
    49	}
    50	
    51	/// Idle-poll budgets (10 µs each).
    52	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    53	pub struct Gb20xPolls {
    54	    /// `kfspWaitForSecureBoot_GB202`: 5 s.
    55	    pub secure_boot: u32,
    56	    pub fsp: FspPolls,
    57	    /// `kfspWaitForGspTargetMaskReleased_GH100` / lockdown release (`GPU_TIMEOUT_DEFAULT`).
    58	    pub target_mask: u32,
    59	    pub lockdown: u32,
    60	}
    61	
    62	impl Gb20xPolls {
    63	    pub const SILICON: Self = Self {
    64	        secure_boot: 500_000,
    65	        fsp: FspPolls::SILICON,
    66	        target_mask: 400_000,
    67	        lockdown: 400_000,
    68	    };
    69	}
    70	
    71	/// The GB20x FSP start. `pkt` is the 1 KiB FSP packet buffer, `cot` the COT staging area
    72	/// (kept out of the caller's stack frame).
    73	pub struct Gb20xFspBootstrap<'a> {
    74	    pub inp: Gb20xFspInputs<'a>,
    75	    pub pkt: &'a mut [u8; FSP_PACKET_BYTES],
    76	    pub cot: &'a mut [u8; COT_PAYLOAD_BYTES],
    77	    /// Set before the first register write, for the caller's teardown decision.
    78	    pub touched: bool,
    79	    /// Where and how the FSP start failed (zero while nothing failed).
    80	    pub diag: Gb20xDiag,
    81	    /// Set right before the COT is handed to FSP: from then on FSP/GSP-FMC may DMA from the
    82	    /// staged buffers, so they must not be freed without a confirmed halt or a reset.
    83	    pub cot_sent: bool,
    84	}
    85	
    86	/// The step that failed, for [`Gb20xDiag::stage`].
    87	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    88	#[repr(u8)]
    89	pub enum Gb20xStage {
    90	    #[default]
    91	    None = 0,
    92	    SigningMaterial = 1,
    93	    SecureBoot = 2,
    94	    ClockBoost = 3,
    95	    Cot = 4,
    96	    TargetMask = 5,
    97	    Lockdown = 6,
    98	    FmcError = 7,
    99	    Mailbox = 8,
   100	    RiscvInactive = 9,
   101	}
   102	
   103	/// Evidence stock prints on these failures (`kfspDumpDebugState_GB100`,
   104	/// `kgspFmcReportErrorCode_GH100`, the lockdown-timeout mailbox dump), captured read-only
   105	/// before the caller cleans up. After any failure past `SecureBoot` the GPU needs a
   106	/// function-level reset before GSP can be started again (stock marks it for recovery).
   107	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   108	pub struct Gb20xDiag {
   109	    pub stage: Gb20xStage,
   110	    pub status: u32,
   111	    pub fsp_boot_scratch: u32,
   112	    pub fmc_error: u32,
   113	    pub mailbox0: u32,
   114	    pub mailbox1: u32,
   115	    pub hwcfg2: u32,
   116	    pub riscv_cpuctl: u32,
   117	}
   118	
   119	impl Gb20xFspBootstrap<'_> {
   120	    fn fail<H: SequencerHost>(&mut self, h: &mut H, stage: Gb20xStage, e: NvStatus) -> NvStatus {
   121	        if stage == Gb20xStage::SigningMaterial {
   122	            // Refused before touching the GPU at all.
   123	            self.diag = Gb20xDiag {
   124	                stage,
   125	                status: e.0,
   126	                ..Gb20xDiag::default()
   127	            };
   128	            return e;
   129	        }
   130	        // Best effort: a register that cannot be read stays 0.
   131	        let mut rd = |a: u32| h.read32(a).unwrap_or(0);
   132	        self.diag = Gb20xDiag {
   133	            stage,
   134	            status: e.0,
   135	            fsp_boot_scratch: rd(gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202),
   136	            fmc_error: rd(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR),
   137	            mailbox0: rd(NV_PGSP_FALCON_MAILBOX0),
   138	            mailbox1: rd(NV_PGSP_FALCON_MAILBOX1),
   139	            hwcfg2: rd(gsp_fsp::NV_PGSP_FALCON_HWCFG2),
   140	            riscv_cpuctl: rd(NV_PGSP_RISCV_CPUCTL),
   141	        };
   142	        e
   143	    }
   144	}
   145	
   146	impl<H: SequencerHost> R595Bootstrap<H> for Gb20xFspBootstrap<'_> {
   147	    fn start(&mut self, h: &mut H) -> Result<(), NvStatus> {
   148	        let inp = self.inp;
   149	        // GB202 `cotPayloadSignatureSize` / `cotPayloadPublicKeySize` (generated FSP HAL)
   150	        // and the 384-bit hash: refuse short or empty signing material before any write.
   151	        if inp.fmc_hash384.len() != 48
   152	            || inp.fmc_signature.len() != 96
   153	            || inp.fmc_public_key.len() != 97
   154	        {
   155	            return Err(self.fail(
   156	                h,
   157	                Gb20xStage::SigningMaterial,
   158	                gsp_fsp::status::INVALID_ARGUMENT,
   159	            ));
   160	        }
   161	        // kfspPrepareBootCommands_GH100: FSP finished its own boot (second wait; the
   162	        // first is `gb20x_pre_boot_checks`), then the COT payload. The Linux open driver is
   163	        // the `PF_KERNEL_ONLY` RM variant, whose generated `PDB_PROP_KFSP_DISABLE_FRTS_SYSMEM`
   164	        // is true: no sysmem FRTS buffer, no `0x14f4..0x14fc` programming, and the COT's
   165	        // sysmem FRTS fields stay zero. Only the vidmem FRTS request is made.
   166	        if let Err(e) = wait_secure_boot_gb202(h, inp.polls.secure_boot) {
   167	            return Err(self.fail(h, Gb20xStage::SecureBoot, e));
   168	        }
   169	        self.touched = true;
   170	        if inp.clock_boost_supported {
   171	            // A failed enable fails boot-command preparation, as in stock.
   172	            if let Err(e) = send_and_read(
   173	                h,
   174	                &[FSP_CLOCK_BOOST_FEATURE_ENABLE],
   175	                NVDM_TYPE_CLOCK_BOOST,
   176	                self.pkt,
   177	                inp.polls.fsp,
   178	            ) {
   179	                return Err(self.fail(h, Gb20xStage::ClockBoost, e));
   180	            }
   181	        }
   182	        CotPayload {
   183	            version: 2, // cotPayloadVersion on GB10x/GB20x
   184	            gsp_fmc_sysmem_offset: inp.fmc_image_dma,
   185	            frts_sysmem_offset: 0,
   186	            frts_sysmem_size: 0,
   187	            frts_vidmem_offset: gsp_fsp::frts_vidmem_offset_gb20x(),
   188	            frts_vidmem_size: FRTS_BYTES as u32,
   189	            hash384: inp.fmc_hash384,
   190	            public_key: inp.fmc_public_key,
   191	            signature: inp.fmc_signature,
   192	            gsp_boot_args_sysmem_offset: inp.fmc_params_dma,
   193	        }
   194	        .encode(self.cot)?;
   195	        // kgspBootstrap_GH100: kgspFmcResetErrorCode, then kfspSendBootCommands (whose
   196	        // kfspResetGspFmcErrorCode_HAL binds to the generated no-op `_d44104` here).
   197	        h.write32(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR, 0)?;
   198	        self.cot_sent = true;
   199	        if let Err(e) = send_and_read(h, &self.cot[..], NVDM_TYPE_COT, self.pkt, inp.polls.fsp) {
   200	            return Err(self.fail(h, Gb20xStage::Cot, e));
   201	        }
   202	        for _ in 0..inp.polls.target_mask.max(1) {
   203	            if gsp_target_mask_released(h)? {
   204	                return Ok(());
   205	            }
   206	            h.delay_us(10);
   207	        }
   208	        // Final check at expiry (`gpuTimeoutCondWait`).
   209	        if gsp_target_mask_released(h)? {
   210	            return Ok(());
   211	        }
   212	        Err(self.fail(h, Gb20xStage::TargetMask, gsp_fsp::status::TIMEOUT))
   213	    }
   214	
   215	    fn confirm_running(&mut self, h: &mut H) -> Result<(), NvStatus> {
   216	        let inp = self.inp;
   217	        // _kgspLockdownReleasedOrFmcError, polled with a final check at expiry.
   218	        let mut released = false;
   219	        let budget = inp.polls.lockdown.max(1);
   220	        for i in 0..=budget {
   221	            if lockdown_released_or_fmc_error(h, inp.fmc_params_dma)? {
   222	                released = true;
   223	                break;
   224	            }
   225	            if i < budget {
   226	                h.delay_us(10);
   227	            }
   228	        }
   229	        if !released {
   230	            return Err(self.fail(h, Gb20xStage::Lockdown, gsp_fsp::status::TIMEOUT));
   231	        }
   232	        if h.read32(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR)? != 0 {
   233	            return Err(self.fail(h, Gb20xStage::FmcError, NOT_READY));
   234	        }
   235	        if h.read32(NV_PGSP_FALCON_MAILBOX0)? != 0 {
   236	            return Err(self.fail(h, Gb20xStage::Mailbox, NOT_READY));
   237	        }
   238	        h.write32(NV_PGSP_FALCON_OS, inp.app_version)?;
   239	        let cpuctl = h.read32(NV_PGSP_RISCV_CPUCTL)?;
   240	        if !super::gsp_boot_r595::valid_reg_read(cpuctl) || cpuctl & (1 << 7) == 0 {
   241	            // "Failed to boot GSP"
   242	            return Err(self.fail(h, Gb20xStage::RiscvInactive, NOT_READY));
   243	        }
   244	        Ok(())
   245	    }
   246	}
   247	
   248	const NOT_READY: NvStatus = NvStatus(0x55);
   249	
   250	/// `_kgspLockdownReleasedOrFmcError`: GSP-FMC either released PRIV lockdown or logged an
   251	/// error in MAILBOX0. A MAILBOX0/1 pair that still echoes the boot-args address means the
   252	/// FMC has not consumed it yet (not an error code), so keep waiting.
   253	fn lockdown_released_or_fmc_error(
   254	    h: &mut impl SequencerHost,
   255	    fmc_params_dma: u64,
   256	) -> Result<bool, NvStatus> {
   257	    let mb0 = h.read32(NV_PGSP_FALCON_MAILBOX0)?;
   258	    if mb0 != 0
   259	        && mb0 == fmc_params_dma as u32
   260	        && h.read32(NV_PGSP_FALCON_MAILBOX1)? == (fmc_params_dma >> 32) as u32
   261	    {
   262	        return Ok(false);
   263	    }
   264	    let hwcfg2 = h.read32(gsp_fsp::NV_PGSP_FALCON_HWCFG2)?;
   265	    Ok(hwcfg2 & HWCFG2_RISCV_BR_PRIV_LOCKDOWN == 0 || mb0 != 0)
   266	}
   267	/// `fsp_nvdm_format.h` / `fsp_clock_boost_rpc.h`.
   268	pub const NVDM_TYPE_CAPS_QUERY: u8 = 0x16;
   269	pub const NVDM_TYPE_CLOCK_BOOST: u8 = 0x20;
   270	const FSP_CLOCK_BOOST_FEATURE_DISABLE: u8 = 0;
   271	const FSP_CLOCK_BOOST_FEATURE_ENABLE: u8 = 1;
   272	
   273	/// `kfspCheckForClockBoostCapability_GB100`: `CAPS_QUERY` with sub-message
   274	/// `NVDM_TYPE_CLOCK_BOOST`; supported iff FSP answers success. Any failure means "not
   275	/// supported" (stock only logs it).
   276	pub fn gb20x_query_clock_boost(
   277	    h: &mut impl SequencerHost,
   278	    pkt: &mut [u8; FSP_PACKET_BYTES],
   279	    polls: FspPolls,
   280	) -> bool {
   281	    send_and_read(
   282	        h,
   283	        &[NVDM_TYPE_CLOCK_BOOST],
   284	        NVDM_TYPE_CAPS_QUERY,
   285	        pkt,
   286	        polls,
   287	    )
   288	    .is_ok()
   289	}
   290	
   291	/// FSP state destroy (`kern_fsp.c`): disable clock boost again when it was supported.
   292	pub fn gb20x_disable_clock_boost(
   293	    h: &mut impl SequencerHost,
   294	    pkt: &mut [u8; FSP_PACKET_BYTES],
   295	    polls: FspPolls,
   296	) -> Result<(), NvStatus> {
   297	    send_and_read(
   298	        h,
   299	        &[FSP_CLOCK_BOOST_FEATURE_DISABLE],
   300	        NVDM_TYPE_CLOCK_BOOST,
   301	        pkt,
   302	        polls,
   303	    )
   304	}
   305	
   306	/// `NV_FUSE0_PRI_BASE` (0x820000, `gpuGetPrimaryFuseBaseAddr_GH100`) +
   307	/// `NV_FUSE_ZB_OPT_SECURE_GSP_DEBUG_DIS` (0x74c); `_DATA` bit 0, 1 = debug disabled (prod).
   308	pub const NV_FUSE_OPT_SECURE_GSP_DEBUG_DIS: u32 = 0x0082_0000 + 0x74c;
   309	
   310	/// `NV_PMC0_PRI_BASE` (0) + `NV_PMC_ZB_SCRATCH_RESET_2(4)` (gb100 `dev_boot_zb.h`);
   311	/// `_CC_MODE_ENABLED` is bit 0.
   312	pub const NV_PMC_ZB_SCRATCH_RESET_2_CC: u32 = 0x580 + 4 * 4;
   313	
   314	/// `NV_ERR_INVALID_STATE`.
   315	const INVALID_STATE: NvStatus = NvStatus(0x40);
   316	/// `NV_HUBMMU0_PRI_BASE` + `NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI` (gb202), `_VAL` = 31:4.
   317	pub const NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI: u32 = 0x0088_0000 + 0xa828;
   318	
   319	/// What `kgspInitRm` checks first: `kgspWaitForGfwBootOk_GH100` →
   320	/// `kfspWaitForSecureBoot_GB202` (the FB size register is only valid after GFW boot), and
   321	/// a production fuse: a debug-fused board (`kgspIsDebugModeEnabled_GB100`:
   322	/// `OPT_SECURE_GSP_DEBUG_DIS` = NO) needs the `_DBG` boot image and debug FMC signatures
   323	/// this tree does not carry. Read-only. Not reproduced: `tmrSetCurrentTime` after the wait.
   324	pub fn gb20x_pre_boot_checks(
   325	    h: &mut impl SequencerHost,
   326	    secure_boot_polls: u32,
   327	) -> Result<(), NvStatus> {
   328	    wait_secure_boot_gb202(h, secure_boot_polls)?;
   329	    // An unreadable fuse (all ones / PRI error) must not pass as "production".
   330	    let fuse = h.read32(NV_FUSE_OPT_SECURE_GSP_DEBUG_DIS)?;
   331	    if !super::gsp_boot_r595::valid_reg_read(fuse) || fuse & 1 == 0 {
   332	        return Err(NvStatus::NOT_SUPPORTED);
   333	    }
   334	    // `gpuIsCCEnabledInHw_GB100`: a board left in confidential-compute mode needs the CC
   335	    // signature, SPDM and the CC FMC image, none of which this driver provides.
   336	    let cc = h.read32(NV_PMC_ZB_SCRATCH_RESET_2_CC)?;
   337	    if !super::gsp_boot_r595::valid_reg_read(cc) || cc & 1 != 0 {
   338	        return Err(NvStatus::NOT_SUPPORTED);
   339	    }
   340	    Ok(())
   341	}
   342	
   343	/// `_kgspBootGspRm`'s "fail early if WPR2 is up" (`kgspIsWpr2Up_GB100`; GB202 has no
   344	/// `PREINITIALIZED_WPR_REGION`), run where stock runs it: after the clock-boost query and
   345	/// payload preparation, right before the WPR meta is populated. Read-only.
   346	pub fn gb20x_check_wpr2_down(h: &mut impl SequencerHost) -> Result<(), NvStatus> {
   347	    let v = h.read32(NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI)?;
   348	    // A dead bus or PRI error is not a WPR2 address; refuse it too.
   349	    if !super::gsp_boot_r595::valid_reg_read(v) || (v >> 4) != 0 {
   350	        return Err(INVALID_STATE);
   351	    }
   352	    Ok(())
   353	}
   354	#[cfg(test)]
   355	mod tests;

exec
/bin/bash -lc "grep -nE 'fn |R595Step|Err\\(' src/nvidia/src/gpu/gsp_boot_r595.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
71:pub fn prepare_r595_boot_memory(
100:pub fn prepare_r595_boot_memory_paged(
113:        return Err(NvStatus::INVALID_ARGUMENT);
116:        return Err(NvStatus::INVALID_ARGUMENT);
166:pub fn usable_fb_size_595(
184:        GspFirmwareChipFamily::Null => return Err(NvStatus::NOT_SUPPORTED),
188:        return Err(NvStatus(0x40)); // NV_ERR_INVALID_STATE
208:pub fn fw_heap_sizes_595(family: GspFirmwareChipFamily, fb_size: u64) -> Option<(u64, u64)> {
257:pub fn send_rpc_r595<H: SequencerHost>(
268:        return Err(NvStatus::INVALID_ARGUMENT); // CONTINUATION_RECORD not implemented
283:            Err(e) if e == super::gsp_msgq::status::BUSY_RETRY && tries < polls => {
287:            Err(e) => return Err(e),
296:pub fn recv_rpc_r595(
321:        return Err(NvStatus(0x25)); // NV_ERR_INVALID_DATA
328:pub fn link_status_queue_r595<H: SequencerHost>(
350:    Err(NV_ERR_TIMEOUT)
385:pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
428:    Err(NV_ERR_TIMEOUT)
435:fn init_done_event(
444:                return Some(Err(NvStatus(rpc.rpc_result)));
448:                return Some(Err(NvStatus(0x25))); // NV_ERR_INVALID_DATA
460:            return Some(Err(NvStatus::NOT_SUPPORTED));
483:pub const fn valid_reg_read(v: u32) -> bool {
517:pub fn unload_gsp_rm_r595<H: SequencerHost>(
549:            Err(_) => break,
553:    let mut halt_status = Err(NV_ERR_TIMEOUT);
562:            Err(e) => {
563:                halt_status = Err(e);
598:pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
602:        Err(NvStatus(r))
604:        Err(NV_ERR_GENERIC)
609:pub fn map_send_error(e: NvStatus) -> NvStatus {
619:pub const fn is_fatal_event(function: u32) -> bool {
636:pub fn issue_rpc_and_wait_r595<H: SequencerHost>(
648:        return Err(NV_ERR_RESET_REQUIRED);
665:pub fn issue_rpc_and_wait_large_r595<H: SequencerHost>(
678:        return Err(NV_ERR_RESET_REQUIRED);
728:            return Err(NvStatus(0x25)); // no progress: NV_ERR_INVALID_DATA
737:        return Err(if last_result < VMIOP_RESULT_BASE {
749:fn wait_reply_r595<H: SequencerHost>(
767:fn wait_reply_raw_r595<H: SequencerHost>(
788:                    return Err(NV_ERR_RESET_REQUIRED);
811:    Err(NV_ERR_TIMEOUT)
828:pub const fn r595_teardown(cot_sent: bool, halted: bool, engine_reset: bool) -> R595Teardown {
841:    fn start(&mut self, host: &mut H) -> Result<(), NvStatus>;
844:    fn confirm_running(&mut self, host: &mut H) -> Result<(), NvStatus>;
857:pub fn execute_gsp_boot_r595<H: SequencerHost>(
867:    let mut step = R595Step::Start;
876:pub enum R595Step {
891:pub fn execute_gsp_boot_r595_traced<H: SequencerHost>(
900:    step: &mut R595Step,
902:    *step = R595Step::Start;
904:    *step = R595Step::SendSystemInfo;
919:    *step = R595Step::SendRegistry;
930:    *step = R595Step::ConfirmRunning;
932:    *step = R595Step::LinkStatusQueue;
934:    *step = R595Step::WaitInitDone;
937:    *step = R595Step::Done;
949:pub fn r595_failure_snapshot<H: SequencerHost>(
951:    step: R595Step,
989:pub fn send_rpc_large_r595<H: SequencerHost>(

exec
/bin/bash -lc "grep -nE 'r595|4753|cot_sent|Gb20xStage' src/nvidia/kernel/gsp_bringup.rs | tail -220" in /mnt/6tb/nvdriver
 succeeded in 0ms:
259:    r595_libos: Option<DmaBuffer>,
260:    r595_rmargs: Option<DmaBuffer>,
261:    r595_state_monitor: Option<DmaBuffer>,
262:    r595_logs: [Option<DmaBuffer>; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS],
263:    r595_libos_page: [u8; LIBOS_INIT_ARGS_BYTES],
264:    r595_rmargs_page: [u8; LIBOS_INIT_ARGS_BYTES],
265:    r595_elem: [u8; ELEMENT_BUF_BYTES],
266:    r595_q: GspRpcQueue,
267:    r595_addrs: R595BootDma,
269:    r595_fmc_image: Option<DmaBuffer>,
270:    r595_fmc_params: Option<DmaBuffer>,
272:    r595_notify: Option<DmaBuffer>,
273:    r595_fsp_pkt: [u8; nv_rs_core::gpu::gsp_fsp::FSP_PACKET_BYTES],
274:    r595_cot: [u8; nv_rs_core::gpu::gsp_fsp::COT_PAYLOAD_BYTES],
275:    r595_fmc_params_page: [u8; nv_rs_core::gpu::gsp_fsp::GSP_FMC_BOOT_PARAMS_BYTES],
277:    r595_sysinfo: [u8; nv_rs_core::gpu::gsp_sysinfo_595::GSP_SYSTEM_INFO_595_BYTES],
278:    r595_registry: [u8; R595_REGISTRY_BYTES],
279:    r595_registry_len: usize,
281:    r595_guest_info: [u8; nv_rs_core::gpu::gsp_guest_info_595::SET_GUEST_SYSTEM_INFO_595_BYTES],
283:    r595_static_info: nv_rs_core::gpu::gsp_static_info_595::GspStaticInfo595,
332:        addr_of_mut!((*ws).r595_wpr).write(None);
333:        addr_of_mut!((*ws).r595_queue).write(None);
335:            addr_of_mut!((*ws).r595_queue_pages[i]).write(None);
337:        addr_of_mut!((*ws).r595_libos).write(None);
338:        addr_of_mut!((*ws).r595_rmargs).write(None);
339:        addr_of_mut!((*ws).r595_state_monitor).write(None);
341:            addr_of_mut!((*ws).r595_logs[i]).write(None);
343:        addr_of_mut!((*ws).r595_fmc_image).write(None);
344:        addr_of_mut!((*ws).r595_fmc_params).write(None);
345:        addr_of_mut!((*ws).r595_notify).write(None);
439:        nv_rs_core::gpu::gsp_ucode::r595_bootloader_for(fw_family)
853:    r595: R595Link,
860:/// address the session's own heap workspace (only its `r595_*` queue fields, disjoint from
866:    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
874:        rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
887:            r595: R595Link::NONE,
928:    fn rpc_call_r595<H: SequencerHost>(
936:        let link = &mut self.r595;
941:        // workspace's `r595_*` fields are touched here, which no caller borrows.
946:                &mut (*ws).r595_q,
947:                &mut (*ws).r595_elem,
948:                (*ws).r595_queue.as_ref(),
949:                &(*ws).r595_queue_pages,
958:        let n = nv_rs_core::gpu::gsp_boot_r595::issue_rpc_and_wait_large_r595(
967:            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send,
968:            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply,
986:        // R595 talks over `msgq` shared memory (`gsp_boot_r595`), not this page ring.
989:            return self.rpc_call_r595(host, function, tx_payload, rx_out, expected_rx_len);
1395:    fn teardown_r595(&mut self) {
1396:        let link = self.engine.r595;
1410:                    &mut (*ws).r595_q,
1411:                    &mut (*ws).r595_elem,
1412:                    (*ws).r595_queue.as_ref(),
1413:                    &(*ws).r595_queue_pages,
1422:            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
1428:                nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
1434:                unsafe { &mut (*ws).r595_fsp_pkt },
1439:            r595_latch_recovery(self.gpu_id);
1447:            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
1450:        self.engine.r595 = R595Link::NONE;
1451:        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
1452:            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
1458:            park_r595(self.gpu_id, owned, dma, true);
1467:        if self.active && !self.engine.r595.ws.is_null() && !self.pci.is_null() {
1468:            self.teardown_r595();
1739:fn r595_latch_recovery(gpu_id: u32) {
1754:fn r595_recovery_required(gpu_id: u32) -> bool {
1759:        || r595_cleanup_pending(gpu_id)
1764:fn r595_cleanup_pending(gpu_id: u32) -> bool {
1768:/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
1769:fn r595_park_slot_free() -> bool {
1776:fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
1781:        r595_latch_recovery(gpu_id);
2170:/// caller must keep the workspace and its DMA context (`retire_r595`).
2172:fn release_r595(ws: &mut GspWorkspace, dma: &mut LinuxDma) -> bool {
2175:    let mut ok = release_slot(&mut ws.r595_queue, dma);
2176:    for slot in ws.r595_queue_pages.iter_mut() {
2179:    ok &= release_slot(&mut ws.r595_libos, dma);
2180:    ok &= release_slot(&mut ws.r595_rmargs, dma);
2181:    ok &= release_slot(&mut ws.r595_state_monitor, dma);
2182:    ok &= release_slot(&mut ws.r595_wpr, dma);
2183:    ok &= release_slot(&mut ws.r595_fmc_image, dma);
2184:    ok &= release_slot(&mut ws.r595_fmc_params, dma);
2185:    ok &= release_slot(&mut ws.r595_notify, dma);
2190:    for slot in ws.r595_logs.iter_mut() {
2205:fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
2206:    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
2211:    park_r595(gpu_id, ws, dma, false);
2215:/// Allocates and fills the R595 boot memory (steps 1–2 of `gsp_boot_r595`): queue block,
2217:/// `ws.r595_q` and the bus addresses in `ws.r595_addrs`.
2219:fn prepare_r595_dma(
2226:    ws.r595_wpr = Some(DmaBuffer::allocate(dma, GSP_WPR_META_DMA_BYTES)?);
2232:        Ok(b) => ws.r595_queue = Some(b),
2235:                ws.r595_queue_pages[i] = Some(DmaBuffer::allocate(dma, 0x1000)?);
2239:    ws.r595_libos = Some(DmaBuffer::allocate(dma, LIBOS_INIT_ARGS_BYTES as u64)?);
2240:    ws.r595_rmargs = Some(DmaBuffer::allocate(
2244:    ws.r595_addrs.logs = [0; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
2246:        // Owned by the workspace before anything can fail, so `release_r595` finds it.
2247:        ws.r595_logs[i] = Some(DmaBuffer::allocate(dma, r.size)?);
2248:        let Some(b) = ws.r595_logs[i].as_ref() else {
2255:        ws.r595_addrs.logs[i] = b.mapping.address;
2259:    ws.r595_state_monitor = DmaBuffer::allocate(dma, 0x1000).ok();
2260:    ws.r595_addrs.state_monitor = ws
2261:        .r595_state_monitor
2264:    let (Some(libos), Some(rmargs)) = (ws.r595_libos.as_ref(), ws.r595_rmargs.as_ref()) else {
2267:    let queue = ws.r595_queue.as_ref();
2270:        None => ws.r595_queue_pages[0].as_ref().ok_or(-12)?.mapping.address,
2272:    ws.r595_addrs.queue_block = page0;
2273:    ws.r595_addrs.libos_args = libos.mapping.address;
2274:    ws.r595_addrs.rmargs = rmargs.mapping.address;
2276:        let pages = &ws.r595_queue_pages;
2290:        nv_rs_core::gpu::gsp_boot_r595::prepare_r595_boot_memory_paged(
2293:            &ws.r595_addrs,
2296:            &mut ws.r595_libos_page,
2297:            &mut ws.r595_rmargs_page,
2298:            &mut ws.r595_q,
2305:        dma.write_backing(&libos.backing, 0, &ws.r595_libos_page)
2307:        dma.write_backing(&rmargs.backing, 0, &ws.r595_rmargs_page)
2335:fn r595_bootstrap_available(fw_family: GspFirmwareChipFamily) -> bool {
2379:fn prepare_r595_payloads(
2385:    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
2386:    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
2387:    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
2417:    info.encode(&mut ws.r595_sysinfo).ok_or(-22)?;
2418:    ws.r595_registry_len = gsp_registry_595::encode_stock_registry_595(
2420:        &mut ws.r595_registry,
2445:/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
2446:/// `r595_failure_snapshot` order.
2447:const NOTE_R595_FAILURE: u32 = 0x4753_0030;
2450:fn note_r595_failure(
2453:    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
2457:    let words = nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(host, step, status, elem);
2469:fn prepare_r595_fsp_dma(
2475:    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
2477:    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
2478:    ws.r595_fmc_params = Some(DmaBuffer::allocate(dma, 0x1000)?);
2479:    let img = ws.r595_fmc_image.as_ref().ok_or(-12)?;
2482:    let wpr = ws.r595_wpr.as_ref().ok_or(-12)?.mapping.address;
2483:    let libos = ws.r595_libos.as_ref().ok_or(-12)?.mapping.address;
2492:    .encode(&mut ws.r595_fmc_params_page);
2493:    let params = ws.r595_fmc_params.as_ref().ok_or(-12)?;
2494:    unsafe { dma.write_backing(&params.backing, 0, &ws.r595_fmc_params_page) }.map_err(|e| e.0)?;
2499:/// `gsp_abi=595` boot (`nv_rs_core::gpu::gsp_boot_r595`). Refused with `-EOPNOTSUPP`
2501:/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
2506:fn boot_gsp_rm_r595(
2519:    if !r595_bootstrap_available(fw_family) {
2525:    if r595_recovery_required(gpu_id) {
2531:    if !r595_park_slot_free() {
2546:        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
2547:        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
2548:        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
2550:        let _ = retire_r595(gpu_id, pci, ws, dma);
2554:    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
2570:                r595_latch_recovery(gpu_id);
2576:        let _ = retire_r595(gpu_id, pci, ws, dma);
2582:        let _ = retire_r595(gpu_id, pci, ws, dma);
2586:    let mut cot_sent = false;
2588:    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
2602:                &mut st.r595_fsp_pkt,
2605:            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
2611:        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
2614:                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
2621:        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
2647:            buf: state.r595_queue.as_ref(),
2648:            pages: &state.r595_queue_pages,
2655:        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
2656:            system_info: &state.r595_sysinfo,
2657:            registry: &state.r595_registry[..state.r595_registry_len],
2660:            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
2664:            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
2672:            pkt: &mut state.r595_fsp_pkt,
2673:            cot: &mut state.r595_cot,
2676:            cot_sent: false,
2678:        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
2679:        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
2683:            &mut state.r595_q,
2686:            &mut state.r595_elem,
2687:            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
2693:            note_r595_failure(pci, &mut host, step, e, &state.r595_elem);
2696:        cot_sent = bootstrap.cot_sent;
2697:        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
2700:            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
2701:                r595_latch_recovery(gpu_id);
2704:        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
2705:            r595_latch_recovery(gpu_id);
2710:            r595_latch_recovery(gpu_id);
2715:        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
2719:        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
2720:        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
2721:        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
2723:            &mut state.r595_q,
2725:            &mut state.r595_elem,
2727:            &mut state.r595_guest_info,
2733:            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
2735:                &mut state.r595_q,
2737:                &mut state.r595_elem,
2741:                &mut state.r595_static_info,
2744:        let info = &state.r595_static_info;
2761:        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
2763:            &mut state.r595_q,
2765:            &mut state.r595_elem,
2767:            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
2772:        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
2774:            r595_latch_recovery(gpu_id);
2790:        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
2804:                &mut ws.as_mut().r595_fsp_pkt,
2816:    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
2817:        cot_sent,
2820:        cot_sent && !halted && stop_gsp_engine(lease, family),
2822:    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
2825:        if !retire_r595(gpu_id, pci, ws, dma) {
2836:        park_r595(gpu_id, ws, dma, true);
2852:fn install_r595_session(
2858:    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
2864:        park_r595(gpu_id, ws, dma, true);
2878:    slot.engine.r595 = R595Link {
2927:        && !r595_bootstrap_available(fw_family)
2933:    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
2935:        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
2956:        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_msgq.rs | sed -n '525,615p'; grep -nE 'fn |poll|response' src/nvidia/src/gpu/gsp_fsp.rs | tail -85" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   525	                .ok_or(status::INVALID_STATE)?;
   526	        }
   527	        // Entries must be visible before the write pointer publishes them.
   528	        mem.fence();
   529	        self.msgq
   530	            .tx_submit(mem, count as u32)
   531	            .map_err(|_| status::INVALID_STATE)?;
   532	        self.tx_seq = self.tx_seq.wrapping_add(1);
   533	        Ok(count as u32)
   534	    }
   535	
   536	    /// `GspMsgQueueReceiveStatus` (non-CC). On `Ok(Some(len))`, `elem[..len]` is the
   537	    /// element (header + RPC). `Ok(None)` = `NV_WARN_NOTHING_TO_DO`.
   538	    pub fn receive(
   539	        &mut self,
   540	        mem: &mut (impl QueueMem + ?Sized),
   541	        elem: &mut [u8; ELEMENT_BUF_BYTES],
   542	    ) -> Result<Option<usize>, NvStatus> {
   543	        let mut max_retries = 3u32;
   544	        let mut retries = 0u32;
   545	        let mut n_elements = 1u32;
   546	        let mut status = Ok(());
   547	        let mut seq_mismatch_diff = u32::MAX;
   548	        while retries < max_retries {
   549	            status = Ok(());
   550	            n_elements = 1;
   551	            let mut i = 0u32;
   552	            while i < n_elements {
   553	                let Some(src) = self.msgq.rx_read_buffer(mem, i) else {
   554	                    if i == 0 {
   555	                        return Ok(None);
   556	                    }
   557	                    status = Err(status::NOT_READY);
   558	                    break;
   559	                };
   560	                let o = i as usize * PAGE;
   561	                mem.read(src, &mut elem[o..o + PAGE])
   562	                    .ok_or(status::INVALID_STATE)?;
   563	                if i == 0 {
   564	                    n_elements = rd32(elem, ELEM_COUNT).unwrap_or(0);
   565	                    // Not in the C, which trusts `elemCount`: it must be exactly the pages
   566	                    // the advertised RPC needs. Otherwise the checksum and decoder would read
   567	                    // bytes left from an earlier message (count too small), or consumption
   568	                    // would swallow following records (too large), or zero slots would be
   569	                    // consumed forever. Refuse without consuming; the caller fails the boot.
   570	                    let rpc_len = u64::from(rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0));
   571	                    let need = (QUEUE_ELEMENT_HDR_SIZE + rpc_len).div_ceil(PAGE as u64);
   572	                    if n_elements == 0
   573	                        || u64::from(n_elements) != need
   574	                        || n_elements as usize * PAGE > ELEMENT_BUF_BYTES
   575	                    {
   576	                        return Err(status::INVALID_DATA);
   577	                    }
   578	                }
   579	                i += 1;
   580	            }
   581	            if status.is_ok() {
   582	                let len = QUEUE_ELEMENT_HDR_SIZE as usize
   583	                    + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
   584	                if len > ELEMENT_BUF_BYTES || checksum32(elem, len) != 0 {
   585	                    status = Err(status::INVALID_DATA);
   586	                } else {
   587	                    let seq = rd32(elem, ELEM_SEQ).unwrap_or(0);
   588	                    if seq != self.rx_seq {
   589	                        if seq < self.rx_seq && self.rx_seq - seq < seq_mismatch_diff {
   590	                            seq_mismatch_diff = self.rx_seq - seq;
   591	                            let _ = self.msgq.rx_mark_consumed(mem, n_elements);
   592	                            max_retries += 1;
   593	                        }
   594	                        status = Err(status::INVALID_DATA);
   595	                    } else {
   596	                        break;
   597	                    }
   598	                }
   599	            }
   600	            retries += 1;
   601	        }
   602	        let mut result = status.map(|_| 0usize);
   603	        if retries == 0 || status.is_ok() {
   604	            let msg_len =
   605	                QUEUE_ELEMENT_HDR_SIZE as usize + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
   606	            result = if !(ELEM_MIN_LEN..=ELEMENT_BUF_BYTES).contains(&msg_len) {
   607	                Err(status::INVALID_PARAM_STRUCT)
   608	            } else {
   609	                Ok(msg_len)
   610	            };
   611	        }
   612	        self.rx_seq = self.rx_seq.wrapping_add(1);
   613	        if self.msgq.rx_mark_consumed(mem, n_elements).is_err() {
   614	            result = Err(status::GENERIC);
   615	        }
7://! transport, MCTP/NVDM headers, response handling, GSP target-mask check),
13://! by default); headers, COT and responses are `_GH100`; secure-boot wait is `_GB202`.
68:pub const fn mctp_header(som: bool, eom: bool, seid: u8, seq: u8) -> u32 {
73:pub const fn nvdm_header(nvdm_type: u8) -> u32 {
80:pub const fn nvdm_to_seid(nvdm_type: u8) -> u8 {
89:pub const fn fsp_error_to_status(code: u32) -> NvStatus {
108:/// Poll budgets (each poll waits 10 µs). `GPU_TIMEOUT_DEFAULT` is 4 s on silicon.
112:    pub response: u32,
118:        response: 400_000,
122:fn ememc_offset(v: u32) -> u32 {
127:fn config_ememc(
145:fn le32(b: &[u8], i: usize) -> u32 {
152:pub fn can_send(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
161:pub fn response_available(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
168:pub fn send_packet(
171:    polls: FspPolls,
177:    for _ in 0..polls.can_send.max(1) {
219:pub fn read_packet(
246:pub fn packet_info(packet: &[u8]) -> Result<PacketState, NvStatus> {
275:pub fn send_message(
280:    polls: FspPolls,
296:    send_packet(h, &pkt[..first + header], polls)?;
310:            send_packet(h, &pkt[..cur + 4], polls)?;
318:fn wait_response(h: &mut impl SequencerHost, polls: FspPolls) -> Result<(), NvStatus> {
319:    for _ in 0..polls.response.max(1) {
320:        if response_available(h)? {
325:    if response_available(h)? {
333:/// commands pass `NULL`): a single-packet `FSP_RESPONSE`/`SMBPBI` command response.
335:pub fn read_response(
338:    polls: FspPolls,
340:    if !response_available(h)? {
343:    wait_response(h, polls)?;
347:        // A multi-packet response needs a caller buffer, which the boot path never gives.
367:pub fn send_and_read(
372:    polls: FspPolls,
374:    send_message(h, payload, nvdm_type, pkt, polls)?;
375:    wait_response(h, polls)?;
376:    let st = read_response(h, pkt, polls)?;
385:pub fn wait_secure_boot_gb202(h: &mut impl SequencerHost, polls: u32) -> Result<(), NvStatus> {
386:    for _ in 0..polls.max(1) {
400:pub fn gsp_target_mask_released(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
419:pub const fn frts_vidmem_offset_gb20x() -> u64 {
431:pub fn program_frts_sysmem_gb100(
468:    pub fn encode(&self, out: &mut [u8; COT_PAYLOAD_BYTES]) -> Result<(), NvStatus> {
522:    pub fn encode(&self, out: &mut [u8; GSP_FMC_BOOT_PARAMS_BYTES]) {

exec
/bin/bash -lc "find src -name 'message_queue*' -o -name 'msgq.c' -o -name 'kern_gsp*.c' -o -name 'g_rpc*' | head -90" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 4ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/inc/kernel/gpu/gsp/message_queue.h
src/nvidia/inc/kernel/gpu/gsp/message_queue_priv.h
src/nvidia/src/libraries/msgq/msgq.c
src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c
src/nvidia/generated/g_rpcstructurecopy_iom.c
src/nvidia/generated/g_rpc_iom.c
src/nvidia/generated/g_rpc_hal.h
src/nvidia/generated/g_rpc_private.h
src/nvidia/generated/g_rpcstructurecopy_private.h
src/nvidia/generated/g_rpc-message-header.h
src/nvidia/generated/g_rpcstructurecopy_odb.h
src/nvidia/generated/g_rpc_odb.h
src/nvidia/generated/g_rpc-structures.h
src/nvidia/generated/g_rpcstructurecopy_hal.h

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '240,467p;870,988p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   240	    /// do not use up this budget.
   241	    pub init_done: u32,
   242	}
   243	
   244	impl R595Polls {
   245	    pub const SILICON: Self = Self {
   246	        send: 100_000,
   247	        link: 400_000,
   248	        init_done: 400_000,
   249	    };
   250	}
   251	
   252	/// Builds one RPC in `elem`, queues it, and rings the doorbell. `sequence` is the RPC
   253	/// header sequence: 0 for the asynchronous boot RPCs (`_issueRpcAsync` →
   254	/// `_kgspRpcSendMessage(pSequence = NULL)`). A full queue is retried for `polls` × 10 µs.
   255	#[inline(never)]
   256	#[allow(clippy::too_many_arguments)]
   257	pub fn send_rpc_r595<H: SequencerHost>(
   258	    host: &mut H,
   259	    q: &mut GspRpcQueue,
   260	    mem: &mut (impl QueueMem + ?Sized),
   261	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   262	    function: u32,
   263	    payload: &[u8],
   264	    sequence: u32,
   265	    polls: u32,
   266	) -> Result<(), NvStatus> {
   267	    if PAYLOAD_OFF + payload.len() > ELEMENT_BUF_BYTES {
   268	        return Err(NvStatus::INVALID_ARGUMENT); // CONTINUATION_RECORD not implemented
   269	    }
   270	    let rpc = RpcHeader::request(function, payload.len() as u32, sequence, 0);
   271	    // Stock gives every slot its own deadline; this retries the whole message, so the
   272	    // budget is per slot times the slots the message needs.
   273	    let slots = (PAYLOAD_OFF + payload.len()).div_ceil(QUEUE_ELEMENT_SIZE_MIN as usize) as u32;
   274	    let polls = polls.saturating_mul(slots.max(1));
   275	    let mut tries = 0u32;
   276	    loop {
   277	        zero_bytes_novec(&mut elem[..PAYLOAD_OFF]);
   278	        rpc.encode(&mut elem[RPC_OFF..PAYLOAD_OFF])
   279	            .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
   280	        copy_bytes_novec(&mut elem[PAYLOAD_OFF..PAYLOAD_OFF + payload.len()], payload);
   281	        match q.send(mem, elem) {
   282	            Ok(_) => break,
   283	            Err(e) if e == super::gsp_msgq::status::BUSY_RETRY && tries < polls => {
   284	                tries += 1;
   285	                host.delay_us(10);
   286	            }
   287	            Err(e) => return Err(e),
   288	        }
   289	    }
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
   345	        {
   346	            return Ok(());
   347	        }
   348	        host.delay_us(10);
   349	    }
   350	    Err(NV_ERR_TIMEOUT)
   351	}
   352	
   353	/// What [`wait_for_rm_init_done_r595`] saw before `GSP_INIT_DONE`.
   354	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   355	pub struct R595InitDone {
   356	    /// `GSP_POST_NOCAT_RECORD` events (not decoded: the 595 record layout differs from
   357	    /// `GspPostNocatRecord`).
   358	    pub nocat_records_seen: u32,
   359	    /// Other events, including `GSP_RUN_CPU_SEQUENCER`, for which 595's
   360	    /// `_kgspProcessRpcEvent` has no handler, and an `INIT_DONE` with a nonzero sequence.
   361	    pub other_events: u32,
   362	    /// `rpc_init_done_v17_00.bIsD3Hot` (stock reports it for GC6 / RTD3 exit).
   363	    pub is_d3hot: bool,
   364	    /// Last `rpc_gsp_lockdown_notice_v17_00.bLockdownEngaging` (`pKernelGsp->bInLockdown`):
   365	    /// while set, some GSP registers (interrupt status/control) are not accessible.
   366	    pub in_lockdown: bool,
   367	    /// `PFM_REQ_HNDLR_STATE_SYNC_CALLBACK` events. Stock forwards platform state (e.g.
   368	    /// SMBPBI sensor limits) to the PFM handler; that handler does not exist here.
   369	    pub pfm_state_sync_events: u32,
   370	    /// `pRpc->sequence` after the init RPCs: the sequence the next `_issueRpcAndWait`
   371	    /// (e.g. `UNLOADING_GUEST_DRIVER`) uses. 0 unless the registry needed continuations.
   372	    pub next_rpc_sequence: u32,
   373	    /// `PMU_HALTED` / `FORCED_DRIVER_SHUTDOWN` seen during the wait. Stock marks the GPU
   374	    /// for reset on these; the wait itself goes on (the caller must keep the reset
   375	    /// requirement even if the later unload halts GSP cleanly).
   376	    pub reset_required_events: u32,
   377	}
   378	
   379	/// `kgspWaitForRmInitDone` → `rpcRecvPoll(INIT_DONE, sequence 0)`: process events until
   380	/// `GSP_INIT_DONE` with sequence 0. The two host-service boot events
   381	/// (`GSP_LOAD_EXEC_GENERIC_BOOTLOADER`, `GSP_LOAD_EXEC_HS_BINARY`) need ucode loading
   382	/// this driver does not have; they end the wait with `NOT_SUPPORTED` instead of leaving
   383	/// GSP-RM waiting on a host that will never answer.
   384	#[inline(never)]
   385	pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
   386	    host: &mut H,
   387	    q: &mut GspRpcQueue,
   388	    mem: &mut (impl QueueMem + ?Sized),
   389	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   390	    idle_polls: u32,
   391	) -> Result<R595InitDone, NvStatus> {
   392	    let mut done = R595InitDone::default();
   393	    // `rpcRecvPoll` deadline: `defaultus + defaultus / 2` (6 s with the Linux graphics
   394	    // default) of wall time; without a host clock every iteration spends one poll.
   395	    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, idle_polls);
   396	    loop {
   397	        match recv_rpc_r595(q, mem, elem)? {
   398	            Some((rpc, plen)) => {
   399	                if let Some(r) = init_done_event(&mut done, rpc, plen, elem) {
   400	                    return r;
   401	                }
   402	            }
   403	            None => {
   404	                if deadline.expired(host) {
   405	                    break;
   406	                }
   407	                host.delay_us(10);
   408	                continue;
   409	            }
   410	        }
   411	        // An event: it spends budget too, so a GSP that only streams events times out.
   412	        if deadline.expired(host) {
   413	            break;
   414	        }
   415	    }
   416	    // Final drain: records already queued at the deadline (e.g. the vCPU was descheduled)
   417	    // are still processed, at most one queue's worth so new arrivals cannot extend it.
   418	    for _ in 0..FINAL_DRAIN_RECORDS {
   419	        match recv_rpc_r595(q, mem, elem)? {
   420	            Some((rpc, plen)) => {
   421	                if let Some(r) = init_done_event(&mut done, rpc, plen, elem) {
   422	                    return r;
   423	                }
   424	            }
   425	            None => break,
   426	        }
   427	    }
   428	    Err(NV_ERR_TIMEOUT)
   429	}
   430	
   431	/// Upper bound of the final drain: the status queue holds at most this many messages.
   432	pub(crate) const FINAL_DRAIN_RECORDS: u32 = 64;
   433	
   434	/// One event during the INIT_DONE wait; `Some` ends the wait.
   435	fn init_done_event(
   436	    done: &mut R595InitDone,
   437	    rpc: RpcHeader,
   438	    plen: usize,
   439	    elem: &[u8; ELEMENT_BUF_BYTES],
   440	) -> Option<Result<R595InitDone, NvStatus>> {
   441	    match rpc.function {
   442	        event::GSP_INIT_DONE if rpc.sequence == 0 => {
   443	            if rpc.rpc_result != 0 {
   444	                return Some(Err(NvStatus(rpc.rpc_result)));
   445	            }
   446	            // A real reply carries `rpc_init_done_v17_00`; stock reads it unchecked.
   447	            if plen < 1 {
   448	                return Some(Err(NvStatus(0x25))); // NV_ERR_INVALID_DATA
   449	            }
   450	            done.is_d3hot = elem[PAYLOAD_OFF] != 0;
   451	            return Some(Ok(*done));
   452	        }
   453	        event::GSP_LOCKDOWN_NOTICE if plen >= 1 => {
   454	            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
   455	        }
   456	        event::PFM_REQ_HNDLR_STATE_SYNC_CALLBACK => {
   457	            done.pfm_state_sync_events = done.pfm_state_sync_events.saturating_add(1);
   458	        }
   459	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   460	            return Some(Err(NvStatus::NOT_SUPPORTED));
   461	        }
   462	        event::GSP_POST_NOCAT_RECORD => {
   463	            done.nocat_records_seen = done.nocat_records_seen.saturating_add(1);
   464	        }
   465	        f if is_fatal_event(f) => {
   466	            done.reset_required_events = done.reset_required_events.saturating_add(1);
   467	        }
   870	    )
   871	}
   872	
   873	/// Where [`execute_gsp_boot_r595_traced`] was when it returned (the failing step on error).
   874	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   875	#[repr(u32)]
   876	pub enum R595Step {
   877	    #[default]
   878	    Start = 1,
   879	    SendSystemInfo = 2,
   880	    SendRegistry = 3,
   881	    ConfirmRunning = 4,
   882	    LinkStatusQueue = 5,
   883	    WaitInitDone = 6,
   884	    Done = 7,
   885	}
   886	
   887	/// [`execute_gsp_boot_r595`] that also reports the step it reached, so a failure can be
   888	/// attributed without a debugger (attempt-1 analysis).
   889	#[inline(never)]
   890	#[allow(clippy::too_many_arguments)]
   891	pub fn execute_gsp_boot_r595_traced<H: SequencerHost>(
   892	    host: &mut H,
   893	    bootstrap: &mut impl R595Bootstrap<H>,
   894	    init_rpcs: R595InitRpcs<'_>,
   895	    q: &mut GspRpcQueue,
   896	    mem: &mut (impl QueueMem + ?Sized),
   897	    layout: &SharedQueueLayout,
   898	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   899	    polls: R595Polls,
   900	    step: &mut R595Step,
   901	) -> Result<R595InitDone, NvStatus> {
   902	    *step = R595Step::Start;
   903	    bootstrap.start(host)?;
   904	    *step = R595Step::SendSystemInfo;
   905	    // `kgspSendInitRpcs`: both asynchronous, RPC sequence 0.
   906	    send_rpc_r595(
   907	        host,
   908	        q,
   909	        mem,
   910	        elem,
   911	        func::GSP_SET_SYSTEM_INFO,
   912	        init_rpcs.system_info,
   913	        0,
   914	        polls.send,
   915	    )?;
   916	    // `rpcSetRegistry_v17_00`: a table larger than one RPC goes out as
   917	    // `_issueRpcAsyncLarge` (first record + CONTINUATION_RECORDs, counted sequences).
   918	    let mut rpc_sequence = 0u32;
   919	    *step = R595Step::SendRegistry;
   920	    send_rpc_large_r595(
   921	        host,
   922	        q,
   923	        mem,
   924	        elem,
   925	        func::SET_REGISTRY,
   926	        init_rpcs.registry,
   927	        &mut rpc_sequence,
   928	        polls.send,
   929	    )?;
   930	    *step = R595Step::ConfirmRunning;
   931	    bootstrap.confirm_running(host)?;
   932	    *step = R595Step::LinkStatusQueue;
   933	    link_status_queue_r595(host, q, mem, layout, polls.link)?;
   934	    *step = R595Step::WaitInitDone;
   935	    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
   936	    done.next_rpc_sequence = rpc_sequence;
   937	    *step = R595Step::Done;
   938	    Ok(done)
   939	}
   940	
   941	/// Words of [`r595_failure_snapshot`].
   942	pub const R595_SNAPSHOT_WORDS: usize = 14;
   943	
   944	/// Read-only evidence after a failed R595 boot step, in note order:
   945	/// step, status, MAILBOX0, MAILBOX1, RISCV_CPUCTL, HWCFG2, GSP-FMC error scratch, FSP boot
   946	/// scratch, then the queue element in `elem` (the last one sent or received): element
   947	/// `seqNum`, `elemCount`, RPC `header_version`, `length`, `function`, `rpc_result`.
   948	/// An unreadable register reads as 0xffff_ffff.
   949	pub fn r595_failure_snapshot<H: SequencerHost>(
   950	    h: &mut H,
   951	    step: R595Step,
   952	    status: NvStatus,
   953	    elem: &[u8; ELEMENT_BUF_BYTES],
   954	) -> [u32; R595_SNAPSHOT_WORDS] {
   955	    use super::gsp_boot_gb20x::{
   956	        NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR, NV_PGSP_FALCON_MAILBOX1,
   957	    };
   958	    let mut rd = |a: u32| h.read32(a).unwrap_or(u32::MAX);
   959	    let w = |o: usize| u32::from_le_bytes([elem[o], elem[o + 1], elem[o + 2], elem[o + 3]]);
   960	    [
   961	        step as u32,
   962	        status.0,
   963	        rd(NV_PGSP_FALCON_MAILBOX0),
   964	        rd(NV_PGSP_FALCON_MAILBOX1),
   965	        rd(NV_PGSP_RISCV_CPUCTL),
   966	        rd(super::gsp_fsp::NV_PGSP_FALCON_HWCFG2),
   967	        rd(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR),
   968	        rd(super::gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202),
   969	        w(0x24),
   970	        w(0x28),
   971	        w(RPC_OFF),
   972	        w(RPC_OFF + 8),
   973	        w(RPC_OFF + 12),
   974	        w(RPC_OFF + 16),
   975	    ]
   976	}
   977	
   978	/// Largest RPC (header + payload) one queue message carries: `gspMsgQueueGetMaxRpcSize`
   979	/// = `queueElementSizeMax - queueElementHdrSize`.
   980	pub const MAX_RPC_BYTES: usize = ELEMENT_BUF_BYTES - RPC_OFF;
   981	
   982	/// `_issueRpcAsync` / `_issueRpcAsyncLarge`. A payload that fits one message is sent with
   983	/// RPC sequence 0 (`rpcSendMessage(pSequence = NULL)`) and leaves `sequence` alone.
   984	/// Otherwise the first record carries `function` and the first `MAX_RPC_BYTES - header`
   985	/// payload bytes, then `CONTINUATION_RECORD` (71) messages carry the rest; every record
   986	/// takes `*sequence` and increments it (`pRpc->sequence++`).
   987	#[inline(never)]
   988	#[allow(clippy::too_many_arguments)]

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2424,2466p;2624,2847p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2424	}
  2425	
  2426	/// Logs a failed GB20x FSP start: stage, status, then the captured registers. A failure
  2427	/// after the secure-boot stage leaves the GPU needing a function-level reset.
  2428	#[inline(never)]
  2429	fn note_gb20x_diag(pci: *mut core::ffi::c_void, d: &nv_rs_core::gpu::gsp_boot_gb20x::Gb20xDiag) {
  2430	    let fields = [
  2431	        d.stage as u32,
  2432	        d.status,
  2433	        d.fsp_boot_scratch,
  2434	        d.fmc_error,
  2435	        d.mailbox0,
  2436	        d.mailbox1,
  2437	        d.hwcfg2,
  2438	        d.riscv_cpuctl,
  2439	    ];
  2440	    for (i, v) in fields.iter().enumerate() {
  2441	        unsafe { nv_rs_bringup_note(pci, NOTE_GB20X_DIAG + i as u32, *v) };
  2442	    }
  2443	}
  2444	
  2445	/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
  2446	/// `r595_failure_snapshot` order.
  2447	const NOTE_R595_FAILURE: u32 = 0x4753_0030;
  2448	
  2449	#[inline(never)]
  2450	fn note_r595_failure(
  2451	    pci: *mut core::ffi::c_void,
  2452	    host: &mut R595Host<'_>,
  2453	    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
  2454	    status: NvStatus,
  2455	    elem: &[u8; nv_rs_core::gpu::gsp_msgq::ELEMENT_BUF_BYTES],
  2456	) {
  2457	    let words = nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(host, step, status, elem);
  2458	    for (i, v) in words.iter().enumerate() {
  2459	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
  2460	    }
  2461	}
  2462	
  2463	/// FSP start memory (`kgspPrepareForBootstrap_GH100`): the GSP-FMC image (mapped and
  2464	/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
  2465	/// page. No sysmem FRTS: `PF_KERNEL_ONLY` disables it. The params page points pointing at the WPR meta
  2466	/// (cached sysmem → coherent target) and the LibOS init args (uncached → non-coherent),
  2624	            fb_size,
  2625	            wpr_meta_dma: wpr.mapping.address,
  2626	            radix3_elf_dma: payload.0,
  2627	            bootloader_dma: payload.3 .0,
  2628	            bootloader_size: payload.3 .1,
  2629	            signature_dma: payload.1,
  2630	            crash_report_dma: payload.2,
  2631	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
  2632	            ring_pages: GSP_RING_PAGES,
  2633	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  2634	            confidential_compute: false,
  2635	        };
  2636	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  2637	            .map_err(status_errno)?;
  2638	        state
  2639	            .wpr_meta
  2640	            .write_le_bytes(&mut state.wpr_bytes)
  2641	            .ok_or(-22)?;
  2642	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  2643	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  2644	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  2645	        let mut mem = DmaQueueMem {
  2646	            dma: &mut dma,
  2647	            buf: state.r595_queue.as_ref(),
  2648	            pages: &state.r595_queue_pages,
  2649	            len: layout.total_bytes() as usize,
  2650	        };
  2651	        let mut host = R595Host {
  2652	            regs: &mut guard,
  2653	            reg_save_area: [0; 8],
  2654	        };
  2655	        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
  2656	            system_info: &state.r595_sysinfo,
  2657	            registry: &state.r595_registry[..state.r595_registry_len],
  2658	        };
  2659	        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
  2660	            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
  2661	            fmc_hash384: fmc.hash384,
  2662	            fmc_signature: fmc.signature,
  2663	            fmc_public_key: fmc.public_key,
  2664	            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
  2665	            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
  2666	            app_version: 0,
  2667	            clock_boost_supported: clock_boost,
  2668	            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
  2669	        };
  2670	        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
  2671	            inp,
  2672	            pkt: &mut state.r595_fsp_pkt,
  2673	            cot: &mut state.r595_cot,
  2674	            touched: false,
  2675	            diag: Default::default(),
  2676	            cot_sent: false,
  2677	        };
  2678	        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
  2679	        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
  2680	            &mut host,
  2681	            &mut bootstrap,
  2682	            rpcs,
  2683	            &mut state.r595_q,
  2684	            &mut mem,
  2685	            &layout,
  2686	            &mut state.r595_elem,
  2687	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  2688	            &mut step,
  2689	        );
  2690	        if let Err(e) = ran {
  2691	            // Which step failed, its raw status, the GSP/FSP registers and the queue element
  2692	            // in hand (attempt-1 analysis: a post-COT failure left no other evidence).
  2693	            note_r595_failure(pci, &mut host, step, e, &state.r595_elem);
  2694	        }
  2695	        touched = bootstrap.touched;
  2696	        cot_sent = bootstrap.cot_sent;
  2697	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  2698	            note_gb20x_diag(pci, &bootstrap.diag);
  2699	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  2700	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  2701	                r595_latch_recovery(gpu_id);
  2702	            }
  2703	        }
  2704	        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
  2705	            r595_latch_recovery(gpu_id);
  2706	        }
  2707	        let done = ran.map_err(status_errno)?;
  2708	        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
  2709	        if done.reset_required_events != 0 {
  2710	            r595_latch_recovery(gpu_id);
  2711	        }
  2712	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  2713	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  2714	        // rest, as stock does; the unload below runs either way.
  2715	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  2716	            sequence: done.next_rpc_sequence,
  2717	            fatal: false,
  2718	        };
  2719	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  2720	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  2721	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  2722	            &mut host,
  2723	            &mut state.r595_q,
  2724	            &mut mem,
  2725	            &mut state.r595_elem,
  2726	            &mut rpc,
  2727	            &mut state.r595_guest_info,
  2728	            send,
  2729	            reply,
  2730	        )
  2731	        .and_then(|(major, minor)| {
  2732	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  2733	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  2734	                &mut host,
  2735	                &mut state.r595_q,
  2736	                &mut mem,
  2737	                &mut state.r595_elem,
  2738	                &mut rpc,
  2739	                send,
  2740	                reply,
  2741	                &mut state.r595_static_info,
  2742	            )
  2743	        });
  2744	        let info = &state.r595_static_info;
  2745	        match &post_init {
  2746	            Ok(()) => unsafe {
  2747	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  2748	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  2749	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  2750	            },
  2751	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  2752	        }
  2753	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  2754	            keep = Some(rpc);
  2755	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  2756	            return Ok(());
  2757	        }
  2758	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  2759	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  2760	        // awaited. A clean halt lets the buffers go back.
  2761	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  2762	            &mut host,
  2763	            &mut state.r595_q,
  2764	            &mut mem,
  2765	            &mut state.r595_elem,
  2766	            &mut rpc,
  2767	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  2768	        );
  2769	        halted = unloaded.halted;
  2770	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  2771	        // halt still lets the buffers go, but the reset requirement must outlive them.
  2772	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  2773	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  2774	            r595_latch_recovery(gpu_id);
  2775	        }
  2776	        unloaded.status.map_err(status_errno)?;
  2777	        post_init.map_err(status_errno)?;
  2778	        unsafe {
  2779	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  2780	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  2781	        }
  2782	        Ok(())
  2783	    })();
  2784	
  2785	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  2786	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  2787	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  2788	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  2789	    if let (Some(rpc), Ok(())) = (keep, &res) {
  2790	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  2791	        return Ok(());
  2792	    }
  2793	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  2794	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  2795	    // stock attempts it and only logs a failure.
  2796	    if clock_boost {
  2797	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  2798	            let mut host = R595Host {
  2799	                regs: &mut guard,
  2800	                reg_save_area: [0; 8],
  2801	            };
  2802	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  2803	                &mut host,
  2804	                &mut ws.as_mut().r595_fsp_pkt,
  2805	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2806	            )
  2807	            .is_err()
  2808	            {
  2809	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  2810	            }
  2811	        }
  2812	    }
  2813	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  2814	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  2815	    let _ = touched;
  2816	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  2817	        cot_sent,
  2818	        halted,
  2819	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  2820	        cot_sent && !halted && stop_gsp_engine(lease, family),
  2821	    );
  2822	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  2823	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  2824	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  2825	        if !retire_r595(gpu_id, pci, ws, dma) {
  2826	            return Err(res.err().unwrap_or(-5));
  2827	        }
  2828	    } else {
  2829	        // The COT may have been published and the halt is unconfirmed: contain (no new
  2830	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  2831	        // BME clear is noted; the memory stays owned either way.
  2832	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2833	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2834	        }
  2835	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  2836	        park_r595(gpu_id, ws, dma, true);
  2837	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  2838	        return Err(res.err().unwrap_or(-5));
  2839	    }
  2840	    match res {
  2841	        // Without a live R595 session the boot was torn down again.
  2842	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  2843	        other => other,
  2844	    }
  2845	}
  2846	
  2847	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every

exec
/bin/bash -lc "grep -nE 'elemCount|msgqRxLink|checksum|checkSum|seqNum|rpc' src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c | tail -150; grep -Rn 'POLL_BOOTUP' src/nvidia/src | head -60" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
34:#include "vgpu/rpc_headers.h"
39:#include "g_rpc-structures.h"
45:#include "g_rpc-message-header.h"
67:    MESSAGE_QUEUE_INFO *pRmQueueInfo = &pMQCollection->rpcQueues[RPC_TASK_RM_QUEUE_IDX];
73:    pRmQueueInfo->queueElementHdrSize = NV_OFFSETOF(GSP_MSG_QUEUE_ELEMENT, rpc);
174:    pMQI->pRpcMsgBuf   = &pMQI->pCmdQueueElement->rpc;
225:    pRmQueueInfo      = &pMQCollection->rpcQueues[RPC_TASK_RM_QUEUE_IDX];
357:        nRet = msgqRxLink((*ppMQI)->hQueue, (*ppMQI)->pStatusQueue,
392:            "msgqRxLink failed: %d, nvStatus 0x%08x, retries: %d\n",
424:    pRmQueueInfo      = &pMQCollection->rpcQueues[RPC_TASK_RM_QUEUE_IDX];
471:                                  pMQI->pCmdQueueElement->rpc.length;
477:            pMQI->pCmdQueueElement->rpc.length);
482:    // Make sure the queue element in our working space is zero padded for checksum.
486:    pCQE->seqNum    = pMQI->txSeqNum;
487:    pCQE->elemCount = gspMsgQueueBytesToElements(msgLen, pMQI->queueElementSizeMin);
488:    pCQE->checkSum  = 0; // The checkSum field is included in the checksum calculation, so zero it.
495:        portMemCopy((NvU8*)pCQE->aadBuffer, sizeof(pCQE->aadBuffer), (NvU8 *)&pCQE->seqNum, sizeof(pCQE->seqNum));
499:                               (pCQE->elemCount * pMQI->queueElementSizeMin) - pMQI->queueElementHdrSize,
519:        // Now that encryption covers elements completely, include them in checksum.
520:        pCQE->checkSum = _checkSum32(pSrc, pCQE->elemCount * pMQI->queueElementSizeMin);
524:        pCQE->checkSum = _checkSum32(pSrc, msgLen);
533:    for (i = 0; i < pCQE->elemCount; i++)
565:                           pCQE->elemCount, i);
589:    nRet = msgqTxSubmitBuffers(pMQI->hQueue, pCQE->elemCount);
629:    NvU32       checkSum;
669:                nElements = pMQI->pCmdQueueElement->elemCount;
677:        // Retry if checksum fails.
683:            // decryption, therefore the checksum encompasses the whole element
684:            // range. This makes checksum verification significantly slower
687:            checkSum = _checkSum32(pMQI->pCmdQueueElement,
691:            checkSum = _checkSum32(pMQI->pCmdQueueElement,
693:                                    pMQI->pCmdQueueElement->rpc.length));
696:        if (checkSum != 0)
698:            NV_PRINTF(LEVEL_ERROR, "Bad checksum.\n");
704:        if (pMQI->pCmdQueueElement->seqNum != pMQI->rxSeqNum)
707:                pMQI->rxSeqNum, pMQI->pCmdQueueElement->seqNum);
710:            if (pMQI->pCmdQueueElement->seqNum < pMQI->rxSeqNum)
713:                if ((pMQI->rxSeqNum - pMQI->pCmdQueueElement->seqNum) < seqMismatchDiff)
715:                    NV_PRINTF(LEVEL_ERROR, "Attempting recovery: ignoring old package with seqNum=%u of %u elements.\n",
716:                        pMQI->pCmdQueueElement->seqNum, nElements);
718:                    seqMismatchDiff = pMQI->rxSeqNum - pMQI->pCmdQueueElement->seqNum;
771:    msgLen = pMQI->queueElementHdrSize + pMQI->pCmdQueueElement->rpc.length;
779:            pMQI->pCmdQueueElement->rpc.length);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1431:    if ((rpcHandlerContext == KGSP_RPC_EVENT_HANDLER_CONTEXT_POLL_BOOTUP) &&
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:2714:        rpcHandlerContext = KGSP_RPC_EVENT_HANDLER_CONTEXT_POLL_BOOTUP;

exec
/bin/bash -lc "grep -RnE 'kgspLoadAndExecuteHsBinary_GA102|GSP_LOAD_EXEC_GENERIC_BOOTLOADER|case NV_VGPU_MSG_EVENT_UCODE_LIBOS_PRINT|case NV_VGPU_MSG_EVENT_OS_ERROR_LOG|_kgspLockdownReleasedOrFmcError|kgspBootstrap_GH100' src/nvidia/{src,generated} | head -100" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:499:_kgspLockdownReleasedOrFmcError
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:935:kgspBootstrap_GH100
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:1050:    status = gpuTimeoutCondWait(pGpu, _kgspLockdownReleasedOrFmcError, pKernelGsp, NULL);
src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_falcon_ga102.c:311:kgspLoadAndExecuteHsBinary_GA102
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1436:            case NV_VGPU_MSG_EVENT_UCODE_LIBOS_PRINT:
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1440:            case NV_VGPU_MSG_EVENT_OS_ERROR_LOG:
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1442:            case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_GENERIC_BOOTLOADER:
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1475:        case NV_VGPU_MSG_EVENT_OS_ERROR_LOG:
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1531:        case NV_VGPU_MSG_EVENT_UCODE_LIBOS_PRINT:
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1591:        case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_GENERIC_BOOTLOADER:
src/nvidia/generated/g_kernel_gsp_nvoc.h:1611:NV_STATUS kgspBootstrap_GH100(struct OBJGPU *pGpu, struct KernelGsp *pKernelGsp, KernelGspBootMode bootMode);
src/nvidia/generated/g_kernel_gsp_nvoc.h:1795:NV_STATUS kgspLoadAndExecuteHsBinary_GA102(struct OBJGPU *pGpu, struct KernelGsp *pKernelGsp, GspLoadExecHsBinaryParams *pParams);
src/nvidia/generated/g_kernel_gsp_nvoc.c:803:            pThis->__kgspBootstrap__ = &kgspBootstrap_GH100;
src/nvidia/generated/g_kernel_gsp_nvoc.c:2061:            pThis->__kgspLoadAndExecuteHsBinary__ = &kgspLoadAndExecuteHsBinary_GA102;

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '478,555p;962,1128p'; nl -ba src/nvidia/generated/g_kernel_gsp_nvoc.c | sed -n '2025,2074p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   478	        if (status != NV_OK)
   479	        {
   480	            NV_PRINTF(LEVEL_ERROR, "Failure when initializing SPDM messaging infrastructure. Status:0x%x\n",
   481	                                    status);
   482	            return status;
   483	        }
   484	
   485	        // Target will always be GSP_DMA_TARGET_COHERENT_SYSTEM
   486	        pGspFmcBootParams->gspSpdmParams.target               = GSP_DMA_TARGET_COHERENT_SYSTEM;
   487	        pGspFmcBootParams->gspSpdmParams.payloadBufferOffset  = memdescGetPhysAddr(pSpdm->pPayloadBufferMemDesc,
   488	                                                                                   AT_GPU, 0);
   489	        pGspFmcBootParams->gspSpdmParams.payloadBufferSize    = pSpdm->payloadBufferSize;
   490	    }
   491	
   492	    return NV_OK;
   493	}
   494	
   495	/*!
   496	 * Determine if PRIV lockdown is released or the FMC has encountered an error.
   497	 */
   498	static NvBool
   499	_kgspLockdownReleasedOrFmcError
   500	(
   501	    OBJGPU  *pGpu,
   502	    void    *pVoid
   503	)
   504	{
   505	    KernelGsp *pKernelGsp = reinterpretCast(pVoid, KernelGsp *);
   506	    KernelFalcon *pKernelFalcon = staticCast(pKernelGsp, KernelFalcon);
   507	    NvU32 hwcfg2, mailbox0;
   508	
   509	    //
   510	    // If lockdown has not been released, check NV_PGSP_FALCON_MAILBOX0, where the GSP-FMC
   511	    // (namely ACR) logs error codes during boot. GSP-FMC reported errors are always fatal,
   512	    // so there's no reason to continue polling for lockdown release. This register can be
   513	    // accessed when GSP PRIV is locked down, but not when the GSP PRIV target mask is locked
   514	    // to FSP - so this shouldn't be called until the latter has been lifted.
   515	    //
   516	    // Generally, this mailbox check could fail if the PRIV target mask is *never* locked to FSP,
   517	    // e.g., this isn't a Chain-of-Trust (COT) boot, because we'd be able to read the original
   518	    // boot args addresses stuffed in the mailboxes (before the GSP-FMC has read and cleared
   519	    // them during bootstrap, while the PRIV target mask is typically locked in COT). To avoid
   520	    // premature failure in this case, if NV_PGSP_FALCON_MAILBOX0 is non-zero, check whether the
   521	    // boot args address is still in the mailboxes, and continue to wait, if so.
   522	    //
   523	    mailbox0 = kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX0);
   524	    if (mailbox0 != 0)
   525	    {
   526	        //
   527	        // Collision of a real error code with the boot args address should never happen:
   528	        // - the boot args phys address is page-allocated, so at least 4K-aligned, if not more
   529	        // - the GSP-FMC error codes stashed in NV_PGSP_FALCON_MAILBOX0 are effectively 8-bit
   530	        //   and value 0 means "no error"
   531	        //
   532	        NvU64 physAddr = memdescGetPhysAddr(pKernelGsp->pGspFmcArgumentsDescriptor, AT_GPU, 0);
   533	        if ((NvU64_LO32(physAddr) == mailbox0) &&
   534	            (NvU64_HI32(physAddr) == kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX1)))
   535	            return NV_FALSE;
   536	    }
   537	
   538	    hwcfg2 = kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_HWCFG2);
   539	
   540	    return (FLD_TEST_DRF(_PFALCON, _FALCON_HWCFG2, _RISCV_BR_PRIV_LOCKDOWN, _UNLOCK, hwcfg2) ||
   541	            (mailbox0 != 0));
   542	}
   543	
   544	/*!
   545	 * Determine if SPDM partition has booted or the FMC has encountered an error.
   546	 */
   547	static NvBool
   548	_kgspSpdmBootedOrFmcError
   549	(
   550	    OBJGPU  *pGpu,
   551	    void    *pVoid
   552	)
   553	{
   554	    //
   555	    // The GSP-FMC (namely ACR) logs error codes to NV_PGSP_FALCON_MAILBOX0 during boot.
   962	        // vidmem FRTS for boot modes other than normal boot.
   963	        //
   964	        if (bootMode != KGSP_BOOT_MODE_NORMAL)
   965	        {
   966	            pKernelFsp->pCotPayload->frtsVidmemOffset = 0;
   967	            pKernelFsp->pCotPayload->frtsVidmemSize = 0;
   968	        }
   969	
   970	        NV_PRINTF(LEVEL_NOTICE, "Starting to boot GSP via FSP.\n");
   971	        NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, kfspSendBootCommands_HAL(pGpu, pKernelFsp));
   972	    }
   973	    else if (pKernelSec2 != NULL && pKernelSec2->getProperty(pKernelSec2, PDB_PROP_KSEC2_BOOT_GSPFMC))
   974	    {
   975	        NV_PRINTF(LEVEL_INFO, "Starting to boot GSP via SEC2.\n");
   976	        NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, ksec2SendBootCommands_HAL(pGpu, pKernelSec2));
   977	    }
   978	    else
   979	    {
   980	        NV_ASSERT_OK_OR_RETURN(_kgspBootstrapGspFmc_GH100(pGpu, pKernelGsp));
   981	    }
   982	
   983	    // Wait for target mask to be released.
   984	    if (pKernelFsp != NULL)
   985	    {
   986	        status = kfspWaitForGspTargetMaskReleased_HAL(pGpu, pKernelFsp);
   987	        if (status != NV_OK)
   988	        {
   989	            NV_PRINTF(LEVEL_ERROR, "Timeout waiting for GSP target mask release. "
   990	                      "This error may be caused by several reasons: Bootrom may have failed, "
   991	                      "GSP init code may have failed or ACR failed to release target mask. "
   992	                      "RM does not have access to information on which of those conditions happened.\n");
   993	            kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
   994	            if (pKernelFsp->getProperty(pKernelFsp, PDB_PROP_KFSP_GSP_MODE_GSPRM))
   995	            {
   996	                kfspDumpDebugState_HAL(pGpu, pKernelFsp);
   997	            }
   998	
   999	            return status;
  1000	        }
  1001	    }
  1002	    else if (pKernelSec2 != NULL &&
  1003	             pKernelSec2->getProperty(pKernelSec2, PDB_PROP_KSEC2_BOOT_GSPFMC) &&
  1004	             pKernelSec2->getProperty(pKernelSec2, PDB_PROP_KSEC2_GSP_MODE_GSPRM))
  1005	    {
  1006	        status = ksec2WaitForGspTargetMaskReleased_HAL(pGpu, pKernelSec2);
  1007	        if (status != NV_OK)
  1008	        {
  1009	            NV_PRINTF(LEVEL_ERROR, "SEC2 GSP Boot:Timeout waiting for GSP target mask release. "
  1010	                      "This error may be caused by several reasons: Bootrom may have failed, "
  1011	                      "GSP init code may have failed or ACR failed to release target mask. "
  1012	                      "RM does not have access to information on which of those conditions happened.\n");
  1013	            kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
  1014	            return status;
  1015	        }
  1016	    }
  1017	
  1018	    //
  1019	    // When enabled, SPDM session will be established before GSP-RM boots.
  1020	    // Wait until after target mask is released by ACR to minimize busy wait time.
  1021	    // NOTE: This is incompatible with parallel initialization. See function
  1022	    // description for more details.
  1023	    //
  1024	    Spdm *pSpdm = GPU_GET_SPDM(pGpu);
  1025	
  1026	    if (pSpdm != NULL && pSpdm->getProperty(pSpdm, PDB_PROP_SPDM_ENABLED))
  1027	    {
  1028	        NV_ASSERT_OR_RETURN(rmapiLockIsOwner(), NV_ERR_INVALID_LOCK_STATE);
  1029	        NV_ASSERT_OK_OR_RETURN(_kgspEstablishSpdmSession(pGpu, pKernelGsp));
  1030	    }
  1031	
  1032	    //
  1033	    // Send init RPCs necessary for GSP-RM booting, before creating OBJGPU.
  1034	    // This can only be performed after TARGET_MASK is released by FSP. If SPDM is
  1035	    // enabled, the init RPCs will also be encrypted since the session is established.
  1036	    // GSP-RM will keep polling until the last message is successfully sent.
  1037	    // This is not necessary for suspend/resume as GSP saves/restores context
  1038	    if (bootMode == KGSP_BOOT_MODE_NORMAL)
  1039	    {
  1040	        status = kgspSendInitRpcs(pGpu, pKernelGsp);
  1041	        if (status != NV_OK)
  1042	        {
  1043	            NV_PRINTF(LEVEL_ERROR, "kgspSendInitRpcs failed 0x%x!\n", status);
  1044	            return status;
  1045	        }
  1046	    }
  1047	
  1048	
  1049	    // Wait for lockdown to be released or the FMC to report an error
  1050	    status = gpuTimeoutCondWait(pGpu, _kgspLockdownReleasedOrFmcError, pKernelGsp, NULL);
  1051	    if (status != NV_OK)
  1052	    {
  1053	        NV_PRINTF(LEVEL_ERROR, "Timeout waiting for lockdown release. It's also "
  1054	                "possible that bootrom may have failed. RM may not have access to "
  1055	                "the BR status to be able to say for sure what failed.\n");
  1056	        kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
  1057	        if (pKernelFsp != NULL && pKernelFsp->getProperty(pKernelFsp, PDB_PROP_KFSP_GSP_MODE_GSPRM))
  1058	        {
  1059	            kfspDumpDebugState_HAL(pGpu, pKernelFsp);
  1060	        }
  1061	
  1062	        NV_PRINTF(LEVEL_ERROR, "NV_PGSP_FALCON_MAILBOX0 = 0x%x\n",
  1063	                  kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX0));
  1064	        NV_PRINTF(LEVEL_ERROR, "NV_PGSP_FALCON_MAILBOX1 = 0x%x\n",
  1065	                  kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX1));
  1066	        return status;
  1067	    }
  1068	    else if (kgspFmcCheckForErrorCode_HAL(pGpu, pKernelGsp) == NV_TRUE)
  1069	    {
  1070	        kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
  1071	        return NV_ERR_NOT_READY;
  1072	    }
  1073	    else if ((mailbox0 = kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX0)) != 0)
  1074	    {
  1075	        NV_PRINTF(LEVEL_ERROR, "GSP-FMC reported an error while attempting to boot GSP: 0x%x\n",
  1076	            mailbox0);
  1077	        return NV_ERR_NOT_READY;
  1078	    }
  1079	
  1080	    // Program FALCON_OS
  1081	    RM_RISCV_UCODE_DESC *pRiscvDesc = pKernelGsp->pGspRmBootUcodeDesc;
  1082	    kflcnRegWrite_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_OS, pRiscvDesc->appVersion);
  1083	
  1084	    // Ensure the CPU is started
  1085	    if (kflcnIsRiscvActive_HAL(pGpu, pKernelFalcon))
  1086	    {
  1087	        NV_PRINTF(LEVEL_INFO, "GSP ucode loaded and RISCV started.\n");
  1088	    }
  1089	    else
  1090	    {
  1091	        NV_ASSERT_FAILED("Failed to boot GSP");
  1092	        kgspFmcReportErrorCode_HAL(pGpu, pKernelGsp);
  1093	        return NV_ERR_NOT_READY;
  1094	    }
  1095	
  1096	    NV_PRINTF(LEVEL_INFO, "Waiting for GSP fw RM to be ready...\n");
  1097	
  1098	    //
  1099	    // For normal boot, link the status queue.
  1100	    // Note: for resume or GC6 exit, GSP-RM will restore queue state.
  1101	    //
  1102	    if (bootMode == KGSP_BOOT_MODE_NORMAL)
  1103	    {
  1104	        NV_ASSERT_OK_OR_RETURN(GspStatusQueueInit(pGpu, &pKernelGsp->pRpc->pMessageQueueInfo));
  1105	    }
  1106	
  1107	    NV_ASSERT_OK_OR_RETURN(kgspWaitForRmInitDone(pGpu, pKernelGsp));
  1108	
  1109	    NV_PRINTF(LEVEL_INFO, "GSP FW RM ready.\n");
  1110	
  1111	    return status;
  1112	}
  1113	
  1114	/*!
  1115	 * Teardown remaining GSP state after GSP-RM unloads.
  1116	 *
  1117	 * @param[in]   pGpu            GPU object pointer
  1118	 * @param[in]   pKernelGsp      GSP object pointer
  1119	 * @param[in]   unloadMode      GSP unload mode
  1120	 */
  1121	NV_STATUS
  1122	kgspTeardown_GH100
  1123	(
  1124	    OBJGPU *pGpu,
  1125	    KernelGsp *pKernelGsp,
  1126	    KernelGspUnloadMode unloadMode
  1127	)
  1128	{
  2025	    PORT_UNREFERENCED_VARIABLE(chipHal_HalVarIdx);
  2026	    PORT_UNREFERENCED_VARIABLE(rmVariantHal);
  2027	    PORT_UNREFERENCED_VARIABLE(rmVariantHal_HalVarIdx);
  2028	
  2029	    // kgspLoadAndExecuteGenericBootloader -- halified (3 hals) body
  2030	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
  2031	    {
  2032	        pThis->__kgspLoadAndExecuteGenericBootloader__ = &kgspLoadAndExecuteGenericBootloader_5baef9;
  2033	    }
  2034	    else
  2035	    {
  2036	        if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000007e0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 */ 
  2037	        {
  2038	            pThis->__kgspLoadAndExecuteGenericBootloader__ = &kgspLoadAndExecuteGenericBootloader_TU102;
  2039	        }
  2040	        // default
  2041	        else
  2042	        {
  2043	            pThis->__kgspLoadAndExecuteGenericBootloader__ = &kgspLoadAndExecuteGenericBootloader_5baef9;
  2044	        }
  2045	    }
  2046	
  2047	    // kgspLoadAndExecuteHsBinary -- halified (3 hals) body
  2048	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
  2049	    {
  2050	        pThis->__kgspLoadAndExecuteHsBinary__ = &kgspLoadAndExecuteHsBinary_5baef9;
  2051	    }
  2052	    else
  2053	    {
  2054	        if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000007e0UL) ) ||
  2055	            ( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | T234D | T264D */ 
  2056	        {
  2057	            pThis->__kgspLoadAndExecuteHsBinary__ = &kgspLoadAndExecuteHsBinary_5baef9;
  2058	        }
  2059	        else
  2060	        {
  2061	            pThis->__kgspLoadAndExecuteHsBinary__ = &kgspLoadAndExecuteHsBinary_GA102;
  2062	        }
  2063	    }
  2064	
  2065	    // kgspRegRead -- virtual halified (3 hals) inherited (kflcn) base (kflcn) body
  2066	    pThis->__kgspRegRead__ = &__nvoc_up_thunk_KernelFalcon_kgspRegRead;
  2067	
  2068	    // kgspRegWrite -- virtual halified (3 hals) inherited (kflcn) base (kflcn) body
  2069	    pThis->__kgspRegWrite__ = &__nvoc_up_thunk_KernelFalcon_kgspRegWrite;
  2070	
  2071	    // kgspMaskDmemAddr -- virtual halified (4 hals) inherited (kflcn) base (kflcn) body
  2072	    pThis->__kgspMaskDmemAddr__ = &__nvoc_up_thunk_KernelFalcon_kgspMaskDmemAddr;
  2073	
  2074	    // kgspReadDmem -- virtual halified (2 hals) inherited (kcrashcatEngine) base (kflcn) body

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c | sed -n '329,396p;634,816p'; grep -nE 'msgqRxLink|rxHdrOff|MSGQ_FLAGS_SWAP_RX' src/nvidia/src/libraries/msgq/msgq.c | head -80" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   329	    NvU32      timeoutFlags = GPU_TIMEOUT_FLAGS_DEFAULT;
   330	    KernelGsp *pKernelGsp = GPU_GET_KERNEL_GSP(pGpu);
   331	
   332	    // GSP-RM in emulation/simulation environment is extremely slow
   333	    if (IS_EMULATION(pGpu) || IS_SIMULATION(pGpu))
   334	    {
   335	        //
   336	        // Scaling timeoutUs by GSP_SCALE_TIMEOUT_EMU_SIM overflows 32 bits,
   337	        // so just max it out instead.
   338	        //
   339	        timeoutUs = NV_U32_MAX;
   340	
   341	        //
   342	        // On slower emulators and simulation, the time it takes to link the
   343	        // status queue is longer than the thread state timeout, so bypass
   344	        // the thread state so our longer timeout applies.
   345	        //
   346	        timeoutFlags |= GPU_TIMEOUT_FLAGS_BYPASS_THREAD_STATE;
   347	    }
   348	
   349	    gpuSetTimeout(pGpu, timeoutUs, &timeout, timeoutFlags);
   350	
   351	    // Wait other end of the queue to run msgqInit.  Retry until the timeout.
   352	    for (nRetries = 0; ; nRetries++)
   353	    {
   354	        // Link in status queue
   355	        portAtomicMemoryFenceFull();
   356	
   357	        nRet = msgqRxLink((*ppMQI)->hQueue, (*ppMQI)->pStatusQueue,
   358	                          (*ppMQI)->statusQueueSize, (*ppMQI)->queueElementSizeMin);
   359	
   360	        if (nRet == 0)
   361	        {
   362	            NV_PRINTF(LEVEL_INFO, "Status queue linked to command queue.\n");
   363	
   364	            //
   365	            // If we've bypassed the thread state timeout check for slower
   366	            // environments, it will have lapsed by now, so reset it so that
   367	            // the next timeout check doesn't fail immediately.
   368	            //
   369	            if (timeoutFlags & GPU_TIMEOUT_FLAGS_BYPASS_THREAD_STATE)
   370	                threadStateResetTimeout(pGpu);
   371	
   372	            return NV_OK;
   373	        }
   374	
   375	        osSpinLoop();
   376	
   377	        nvStatus = gpuCheckTimeout(pGpu, &timeout);
   378	        if (nvStatus != NV_OK)
   379	            break;
   380	
   381	        kgspDumpGspLogs(pKernelGsp, NV_FALSE);
   382	        if (!kgspHealthCheck_HAL(pGpu, pKernelGsp))
   383	        {
   384	            nvStatus = NV_ERR_RESET_REQUIRED;
   385	            break;
   386	        }
   387	    }
   388	
   389	    if (nRet < 0)
   390	    {
   391	        NV_PRINTF(LEVEL_ERROR,
   392	            "msgqRxLink failed: %d, nvStatus 0x%08x, retries: %d\n",
   393	            nRet, nvStatus, nRetries);
   394	        _gspMsgQueueCleanup(*ppMQI);
   395	    }
   396	
   634	    {
   635	        pTgt      = (NvU8 *)pMQI->pCmdQueueElement;
   636	        nvStatus  = NV_OK;
   637	        nElements = 1;  // Assume record fits in one queue element for now.
   638	
   639	        for (i = 0; i < nElements; i++)
   640	        {
   641	            // Get the pointer to the next queue element.
   642	            pNextElement = msgqRxGetReadBuffer(pMQI->hQueue, i);
   643	            if (pNextElement == NULL)
   644	            {
   645	                // Early exit if this is the first read and there is no data.
   646	                if (i == 0)
   647	                    return NV_WARN_NOTHING_TO_DO;
   648	
   649	                //
   650	                // We already successfully read part of the record, so we are here
   651	                // because the data is in flight (no fence) or the length was wrong.
   652	                //
   653	                NV_PRINTF(LEVEL_ERROR, "Incomplete read.\n");
   654	                nvStatus = NV_ERR_NOT_READY;
   655	                break;
   656	            }
   657	
   658	            // Copy the next element to our staging area.
   659	            portMemCopy(pTgt, pMQI->queueElementSizeMin,
   660	                        pNextElement, pMQI->queueElementSizeMin);
   661	            pTgt += pMQI->queueElementSizeMin;
   662	
   663	            if (i == 0)
   664	            {
   665	                //
   666	                // Special processing for first element of the record.
   667	                // Pull out the element count. This adjusts the loop condition.
   668	                //
   669	                nElements = pMQI->pCmdQueueElement->elemCount;
   670	            }
   671	        }
   672	
   673	        // Retry if there was an error.
   674	        if (nvStatus != NV_OK)
   675	            continue;
   676	
   677	        // Retry if checksum fails.
   678	        if (gpuIsCCFeatureEnabled(pGpu))
   679	        {
   680	            //
   681	            // In the Confidential Compute scenario, the actual message length
   682	            // is inside the encrypted payload, and we can't access it before
   683	            // decryption, therefore the checksum encompasses the whole element
   684	            // range. This makes checksum verification significantly slower
   685	            // because messages are typically much smaller than element size.
   686	            //
   687	            checkSum = _checkSum32(pMQI->pCmdQueueElement,
   688	                                   (nElements * pMQI->queueElementSizeMin));
   689	        } else
   690	        {
   691	            checkSum = _checkSum32(pMQI->pCmdQueueElement,
   692	                                   (pMQI->queueElementHdrSize +
   693	                                    pMQI->pCmdQueueElement->rpc.length));
   694	        }
   695	
   696	        if (checkSum != 0)
   697	        {
   698	            NV_PRINTF(LEVEL_ERROR, "Bad checksum.\n");
   699	            nvStatus = NV_ERR_INVALID_DATA;
   700	            continue;
   701	        }
   702	
   703	        // Retry if sequence number is wrong.
   704	        if (pMQI->pCmdQueueElement->seqNum != pMQI->rxSeqNum)
   705	        {
   706	            NV_PRINTF(LEVEL_ERROR, "Bad sequence number.  Expected %u got %u. Possible memory corruption.\n",
   707	                pMQI->rxSeqNum, pMQI->pCmdQueueElement->seqNum);
   708	
   709	            // If we read an old piece of data, try to ignore it and move on..
   710	            if (pMQI->pCmdQueueElement->seqNum < pMQI->rxSeqNum)
   711	            {
   712	                // Make sure we're converging to the desired pMQI->rxSeqNum
   713	                if ((pMQI->rxSeqNum - pMQI->pCmdQueueElement->seqNum) < seqMismatchDiff)
   714	                {
   715	                    NV_PRINTF(LEVEL_ERROR, "Attempting recovery: ignoring old package with seqNum=%u of %u elements.\n",
   716	                        pMQI->pCmdQueueElement->seqNum, nElements);
   717	
   718	                    seqMismatchDiff = pMQI->rxSeqNum - pMQI->pCmdQueueElement->seqNum;
   719	                    nRet = msgqRxMarkConsumed(pMQI->hQueue, nElements);
   720	                    if (nRet < 0)
   721	                    {
   722	                        NV_PRINTF(LEVEL_ERROR, "msgqRxMarkConsumed failed: %d\n", nRet);
   723	                    }
   724	                    nMaxRetries++;
   725	                }
   726	            }
   727	
   728	            nvStatus = NV_ERR_INVALID_DATA;
   729	            continue;
   730	        }
   731	
   732	        // We have the whole record, so break out of the retry loop.
   733	        break;
   734	    }
   735	
   736	    if (nRetries > 0)
   737	    {
   738	        if (nvStatus == NV_OK)
   739	        {
   740	            NV_PRINTF(LEVEL_ERROR, "Read succeeded with %d retries.\n", nRetries);
   741	        }
   742	        else
   743	        {
   744	            NV_PRINTF(LEVEL_ERROR, "Read failed after %d retries.\n", nRetries);
   745	            goto exit;
   746	        }
   747	    }
   748	
   749	    if (gpuIsCCFeatureEnabled(pGpu))
   750	    {
   751	        ConfidentialCompute *pCC = GPU_GET_CONF_COMPUTE(pGpu);
   752	        nvStatus = ccslDecryptWithRotationChecks(pCC->pRpcCcslCtx,
   753	                               (nElements * pMQI->queueElementSizeMin) - pMQI->queueElementHdrSize,
   754	                               ((NvU8*)pMQI->pCmdQueueElement) + pMQI->queueElementHdrSize,
   755	                               NULL,
   756	                               (NvU8*)pMQI->pCmdQueueElement->aadBuffer,
   757	                               sizeof(pMQI->pCmdQueueElement->aadBuffer),
   758	                               ((NvU8*)pMQI->pCmdQueueElement) + pMQI->queueElementHdrSize,
   759	                               ((NvU8*)pMQI->pCmdQueueElement->authTagBuffer));
   760	
   761	        if (nvStatus != NV_OK)
   762	        {
   763	            // Do not re-try if decryption failed. Decryption failure is considered fatal.
   764	            NV_PRINTF(LEVEL_ERROR, "Fatal error detected in RPC decrypt: 0x%x!\n", nvStatus);
   765	            confComputeSetErrorState(pGpu, pCC);
   766	            return nvStatus;
   767	        }
   768	    }
   769	
   770	    // Sanity check for the given RPC length
   771	    msgLen = pMQI->queueElementHdrSize + pMQI->pCmdQueueElement->rpc.length;
   772	
   773	    if ((msgLen < sizeof(GSP_MSG_QUEUE_ELEMENT)) ||
   774	        (msgLen > pMQI->queueElementSizeMax))
   775	    {
   776	        // The length is not valid.  If we are running without a fence,
   777	        // this could mean that the data is still in flight from the CPU.
   778	        NV_PRINTF(LEVEL_ERROR, "Incorrect message length %u\n",
   779	            pMQI->pCmdQueueElement->rpc.length);
   780	        nvStatus = NV_ERR_INVALID_PARAM_STRUCT;
   781	    }
   782	
   783	exit:
   784	    pMQI->rxSeqNum++;
   785	
   786	    nRet = msgqRxMarkConsumed(pMQI->hQueue, nElements);
   787	    if (nRet < 0)
   788	    {
   789	        NV_PRINTF(LEVEL_ERROR, "msgqRxMarkConsumed failed: %d\n", nRet);
   790	        nvStatus = NV_ERR_GENERIC;
   791	    }
   792	
   793	    return nvStatus;
   794	}
237:    pQueue->tx.rxHdrOff = NV_ALIGN_UP(sizeof(msgqTxHeader), 1 << hdrAlign);
238:    pQueue->tx.entryOff = NV_ALIGN_UP(pQueue->tx.rxHdrOff + sizeof(msgqRxHeader),
256:    pQueue->pOurRxHdr   = (msgqRxHeader*)((NvU8*)pBackingStore + pQueue->tx.rxHdrOff);
265:    pQueue->rxSwapped = (flags & MSGQ_FLAGS_SWAP_RX) &&
266:                        (pQueue->rx.flags & MSGQ_FLAGS_SWAP_RX);
331:msgqRxLink(msgqHandle handle, const void *pBackingStore, unsigned size, unsigned msgSize)
401:    if ((pQueue->rx.rxHdrOff < sizeof(msgqTxHeader))                          ||
402:        (pQueue->rx.entryOff < pQueue->tx.rxHdrOff + sizeof(msgqRxHeader))    ||
408:    pQueue->pTheirRxHdr    = (msgqRxHeader*)((NvU8*)pBackingStore + pQueue->rx.rxHdrOff);
412:    pQueue->rxSwapped      = (pQueue->tx.flags & MSGQ_FLAGS_SWAP_RX) &&
413:                             (pQueue->rx.flags & MSGQ_FLAGS_SWAP_RX);

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '1415,1498p;1515,1550p;1574,1640p;2640,2755p'; grep -nE '_kgspRpcDrainOneEvent|kgspWaitForRmInitDone|rpc_result|LoadExec|LibosPrint|OsErrorLog' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -115" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
  1415	    KernelGspRpcEventHandlerContext rpcHandlerContext
  1416	)
  1417	{
  1418	    rpc_message_header_v *pMsgHdr = RPC_HDR;
  1419	    NV_STATUS nvStatus = NV_OK;
  1420	    NvU32 event = pMsgHdr->function;
  1421	
  1422	    NV_PRINTF(LEVEL_INFO, "received event from GPU%d: 0x%x (%s) status: 0x%x size: %d\n",
  1423	              gpuGetInstance(pGpu), event, _getRpcName(event), pMsgHdr->rpc_result, pMsgHdr->length);
  1424	
  1425	    _kgspAddRpcHistoryEntry(pRpc, pRpc->rpcEventHistory, &pRpc->rpcEventHistoryCurrent);
  1426	
  1427	    /*
  1428	     * Shortlist of RPC's that have been manually screened to be safe without the API lock
  1429	     * that are called during GSP bootup
  1430	     */
  1431	    if ((rpcHandlerContext == KGSP_RPC_EVENT_HANDLER_CONTEXT_POLL_BOOTUP) &&
  1432	        (!rmapiLockIsOwner()))
  1433	    {
  1434	        switch(pMsgHdr->function)
  1435	        {
  1436	            case NV_VGPU_MSG_EVENT_UCODE_LIBOS_PRINT:
  1437	            case NV_VGPU_MSG_EVENT_GSP_LOCKDOWN_NOTICE:
  1438	            case NV_VGPU_MSG_EVENT_GSP_POST_NOCAT_RECORD:
  1439	            case NV_VGPU_MSG_EVENT_GSP_INIT_DONE:
  1440	            case NV_VGPU_MSG_EVENT_OS_ERROR_LOG:
  1441	            case NV_VGPU_MSG_EVENT_PFM_REQ_HNDLR_STATE_SYNC_CALLBACK:
  1442	            case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_GENERIC_BOOTLOADER:
  1443	            case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_HS_BINARY:
  1444	                break;
  1445	            default:
  1446	                NV_PRINTF(LEVEL_ERROR, "Attempted to process RPC event from GPU%d: 0x%x (%s) during bootup without API lock\n",
  1447	                        gpuGetInstance(pGpu), event, _getRpcName(event));
  1448	                NV_ASSERT(0);
  1449	                goto done;
  1450	        }
  1451	    }
  1452	
  1453	    switch(event)
  1454	    {
  1455	        case NV_VGPU_MSG_EVENT_POST_EVENT:
  1456	            nvStatus = _kgspRpcPostEvent(pGpu, pRpc);
  1457	            break;
  1458	
  1459	        case NV_VGPU_MSG_EVENT_RC_TRIGGERED:
  1460	            nvStatus = _kgspRpcRCTriggered(pGpu, pRpc);
  1461	            break;
  1462	
  1463	        case NV_VGPU_MSG_EVENT_MMU_FAULT_QUEUED:
  1464	            nvStatus = _kgspRpcMMUFaultQueued(pGpu, pRpc);
  1465	            break;
  1466	
  1467	        case NV_VGPU_MSG_EVENT_SIM_READ:
  1468	            nvStatus = _kgspRpcSimRead(pGpu, pRpc);
  1469	            break;
  1470	
  1471	        case NV_VGPU_MSG_EVENT_SIM_WRITE:
  1472	            nvStatus = _kgspRpcSimWrite(pGpu, pRpc);
  1473	            break;
  1474	
  1475	        case NV_VGPU_MSG_EVENT_OS_ERROR_LOG:
  1476	            _kgspRpcOsErrorLog(pGpu, pRpc);
  1477	            break;
  1478	
  1479	        case NV_VGPU_MSG_EVENT_GPUACCT_PERFMON_UTIL_SAMPLES:
  1480	            _kgspRpcGpuacctPerfmonUtilSamples(pGpu, pRpc);
  1481	            break;
  1482	
  1483	        case NV_VGPU_MSG_EVENT_PERF_GPU_BOOST_SYNC_LIMITS_CALLBACK:
  1484	            _kgspRpcPerfGpuBoostSyncLimitsCallback(pGpu, pRpc);
  1485	            break;
  1486	
  1487	        case NV_VGPU_MSG_EVENT_PERF_BRIDGELESS_INFO_UPDATE:
  1488	            _kgspRpcPerfBridgelessInfoUpdate(pGpu, pRpc);
  1489	            break;
  1490	
  1491	        case NV_VGPU_MSG_EVENT_SEMAPHORE_SCHEDULE_CALLBACK:
  1492	            _kgspRpcSemaphoreScheduleCallback(pGpu, pRpc);
  1493	            break;
  1494	
  1495	        case NV_VGPU_MSG_EVENT_TIMED_SEMAPHORE_RELEASE:
  1496	            _kgspRpcTimedSemaphoreRelease(pGpu, pRpc);
  1497	            break;
  1498	
  1515	        case NV_VGPU_MSG_EVENT_NVLINK_INBAND_RECEIVED_DATA_2048:
  1516	            _kgspRpcNvlinkInbandReceivedData2048Callback(pGpu, pRpc);
  1517	            break;
  1518	
  1519	        case NV_VGPU_MSG_EVENT_NVLINK_INBAND_RECEIVED_DATA_4096:
  1520	            _kgspRpcNvlinkInbandReceivedData4096Callback(pGpu, pRpc);
  1521	            break;
  1522	
  1523	        case NV_VGPU_MSG_EVENT_NVLINK_FATAL_ERROR_RECOVERY:
  1524	            _kgspRpcNvlinkFatalErrorRecoveryCallback(pGpu, pRpc);
  1525	            break;
  1526	
  1527	        case NV_VGPU_MSG_EVENT_NVLINK_IS_GPU_DEGRADED :
  1528	            _kgspRpcEventIsGpuDegradedCallback(pGpu, pRpc);
  1529	            break;
  1530	
  1531	        case NV_VGPU_MSG_EVENT_UCODE_LIBOS_PRINT:
  1532	            nvStatus = _kgspRpcUcodeLibosPrint(pGpu, pRpc);
  1533	            break;
  1534	
  1535	        case NV_VGPU_MSG_EVENT_VGPU_GSP_PLUGIN_TRIGGERED:
  1536	            nvStatus = _kgspRpcVgpuGspPluginTriggered(pGpu, pRpc);
  1537	            break;
  1538	
  1539	        case NV_VGPU_MSG_EVENT_VGPU_CONFIG:
  1540	            nvStatus = _kgspRpcGspVgpuConfig(pGpu, pRpc);
  1541	            break;
  1542	
  1543	        case NV_VGPU_MSG_EVENT_EXTDEV_INTR_SERVICE:
  1544	            nvStatus = _kgspRpcGspExtdevIntrService(pGpu, pRpc);
  1545	            break;
  1546	
  1547	        case NV_VGPU_MSG_EVENT_PFM_REQ_HNDLR_STATE_SYNC_CALLBACK:
  1548	            nvStatus = _kgspRpcEventPlatformRequestHandlerStateSyncCallback(pGpu, pRpc);
  1549	            break;
  1550	
  1574	
  1575	        case NV_VGPU_MSG_EVENT_RECOVERY_ACTION:
  1576	            nvStatus = _kgspRpcGspEventRecoveryAction(pGpu, pRpc);
  1577	            break;
  1578	
  1579	        case NV_VGPU_MSG_EVENT_TRIGGER_BUGCHECK:
  1580	            nvStatus = _kgspRpcGspTriggerBugcheck(pGpu, pRpc);
  1581	            break;
  1582	
  1583	        case NV_VGPU_MSG_EVENT_UPDATE_GRID_DISPLAYLESS_PARAMS:
  1584	            _kgspRpcGspUpdateGridDisplaylessParams(pGpu, pRpc);
  1585	            break;
  1586	
  1587	        case NV_VGPU_MSG_EVENT_FORCED_DRIVER_SHUTDOWN:
  1588	            _kgspRpcGspForcedDriverShutdown(pGpu);
  1589	            break;
  1590	
  1591	        case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_GENERIC_BOOTLOADER:
  1592	            nvStatus = _kgspRpcLoadAndExecuteGenericBootloader(pGpu, pRpc);
  1593	            break;
  1594	
  1595	        case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_HS_BINARY:
  1596	            nvStatus = _kgspRpcLoadAndExecuteHsBinary(pGpu, pRpc);
  1597	            break;
  1598	
  1599	        case NV_VGPU_MSG_EVENT_GSP_INIT_DONE:   // Handled by _kgspRpcRecvPoll.
  1600	        default:
  1601	            //
  1602	            // Log, but otherwise ignore unexpected events.
  1603	            //
  1604	            // We will get here if the previous RPC timed out.  The response
  1605	            // eventually comes in as an unexpected event.  The error handling
  1606	            // for the timeout should have already happened.
  1607	            //
  1608	            NV_PRINTF(LEVEL_ERROR, "Unexpected RPC event from GPU%d: 0x%x (%s), sequence: %u\n",
  1609	                      gpuGetInstance(pGpu), event, _getRpcName(event), pMsgHdr->sequence);
  1610	            break;
  1611	    }
  1612	
  1613	    if (nvStatus != NV_OK)
  1614	    {
  1615	        //
  1616	        // Failing to properly handle a specific event does not mean we should stop
  1617	        // processing events/RPCs, so print the error and soldier on.
  1618	        //
  1619	        NV_PRINTF(LEVEL_ERROR,
  1620	                  "Failed to process received event 0x%x (%s) from GPU%d: status=0x%x\n",
  1621	                  event, _getRpcName(event), gpuGetInstance(pGpu), nvStatus);
  1622	    }
  1623	
  1624	done:
  1625	    _kgspCompleteRpcHistoryEntry(pRpc->rpcEventHistory, pRpc->rpcEventHistoryCurrent);
  1626	}
  1627	
  1628	/*!
  1629	 * Receive FECS error notification from GSP
  1630	 *
  1631	 * FECS error interrupt goes to GSP, but Kernel needs
  1632	 * to take action
  1633	 */
  1634	static NV_STATUS
  1635	_kgspRpcGspEventFecsError
  1636	(
  1637	    OBJGPU *pGpu,
  1638	    OBJRPC *pRpc
  1639	)
  1640	{
  2640	{
  2641	    // Timeout threshold reached - always fatal
  2642	    if (pRpc->timeoutCount == pKernelGsp->gspRpcTimeoutGpuResetThreshold)
  2643	        return NV_TRUE;
  2644	
  2645	    return errorNum != GSP_RPC_TIMEOUT;
  2646	}
  2647	
  2648	/*!
  2649	 * Check if there is any pending fatal HW error like GSP Poison Error that could have caused GSP to timeout
  2650	 */
  2651	static NvBool
  2652	_kgspCheckGspFatalHwError
  2653	(
  2654	    OBJGPU     *pGpu,
  2655	    KernelGsp  *pKernelGsp
  2656	)
  2657	{
  2658	    NvU32         intrStatus;
  2659	    KernelFalcon *pKernelFalcon = staticCast(pKernelGsp, KernelFalcon);
  2660	
  2661	    // Check if GSP has been poisoned. Mark device for reset if so.
  2662	    intrStatus = kflcnGetPendingHostInterrupts(pGpu, pKernelFalcon);
  2663	    if(kgspCheckGspPoisonError_HAL(pGpu, pKernelGsp, intrStatus))
  2664	    {
  2665	        //
  2666	        // gpuCheckEccCounts_HAL should be able to detect and log Xid 140 (UNRECOVERABLE_ECC_ERROR_ESCAPE)
  2667	        // but the functions it uses to get ecc error counts aren't wired to the right HAL for GB100+,
  2668	        // bug 5816620 will fix it. Revisit this function and remove nvErrorLog_va once bug 5816620 is fixed.
  2669	        //
  2670	        nvErrorLog_va(pGpu, UNRECOVERABLE_ECC_ERROR_ESCAPE, "Poison error in GSP.");
  2671	        gpuCheckEccCounts_HAL(pGpu);
  2672	        gpuMarkDeviceForReset(pGpu);
  2673	        return NV_TRUE;
  2674	    }
  2675	    return NV_FALSE;
  2676	}
  2677	
  2678	/*!
  2679	 * GSP client RM RPC poll routine
  2680	 */
  2681	static NV_STATUS
  2682	_kgspRpcRecvPoll
  2683	(
  2684	    OBJGPU *pGpu,
  2685	    OBJRPC *pRpc,
  2686	    NvU32   expectedFunc,
  2687	    NvU32   expectedSequence
  2688	)
  2689	{
  2690	    KernelGsp *pKernelGsp = GPU_GET_KERNEL_GSP(pGpu);
  2691	    KernelDisplay *pKernelDisplay = GPU_GET_KERNEL_DISPLAY(pGpu);
  2692	    NV_STATUS  rpcStatus = NV_OK;
  2693	    NV_STATUS  timeoutStatus = NV_OK;
  2694	    RMTIMEOUT  timeout;
  2695	    NvU32      timeoutUs;
  2696	    NvU32      timeoutFlags;
  2697	    NvBool     bSlowGspRpc = !IS_SILICON(pGpu);
  2698	    NvU32      gpuMaskUnused;
  2699	
  2700	#if defined(GSPRM_HWASAN_ENABLE)
  2701	    //
  2702	    // TODO HWASAN is SLOW. More investigation is required on where the
  2703	    // bottlenecks are and how to uncork them.
  2704	    //
  2705	    bSlowGspRpc = bSlowGspRpc
  2706	        || (expectedFunc == NV_VGPU_MSG_EVENT_GSP_INIT_DONE)
  2707	        || (expectedFunc == NV_VGPU_MSG_FUNCTION_UNLOADING_GUEST_DRIVER);
  2708	#endif
  2709	
  2710	    KernelGspRpcEventHandlerContext rpcHandlerContext = KGSP_RPC_EVENT_HANDLER_CONTEXT_POLL;
  2711	    if (expectedFunc == NV_VGPU_MSG_EVENT_GSP_INIT_DONE)
  2712	    {
  2713	        // special case for bootup path without API lock
  2714	        rpcHandlerContext = KGSP_RPC_EVENT_HANDLER_CONTEXT_POLL_BOOTUP;
  2715	    }
  2716	    //
  2717	    // We do not allow recursive polling. This can happen if e.g.
  2718	    //    1. CPU-RM issues RPC-A to GSP and polls waiting for it to finish
  2719	    //    2. While servicing RPC-A, GSP emits an async event back to CPU-RM
  2720	    //    3. CPU-RM services the async event and sends another synchronous RPC-B
  2721	    //    4. RPC-A response will come first, but CPU-RM is now waiting on RPC-B
  2722	    //
  2723	    // We don't have a good way to handle this and should just be deferring the
  2724	    // second RPC until the first one is done, via e.g. osQueueWorkItem().
  2725	    // This assert is meant to catch and loudly fail such cases.
  2726	    //
  2727	    NV_ASSERT_OR_RETURN(!pKernelGsp->bPollingForRpcResponse, NV_ERR_INVALID_STATE);
  2728	    pKernelGsp->bPollingForRpcResponse = NV_TRUE;
  2729	
  2730	    //
  2731	    // GSP-RM init in emulation/simulation environment is extremely slow,
  2732	    // so need to increment timeout.
  2733	    // Apply the timeout extension to other RPCs as well, mostly so that
  2734	    // we'll reset the thread state after each RPC, not just while waiting
  2735	    // for the INIT_DONE event.
  2736	    //
  2737	    if (bSlowGspRpc)
  2738	    {
  2739	        NvU32 timeoutResult;
  2740	
  2741	        // On slow Apollo emulators, GSP-RM init could take more than an hour
  2742	        NV_ASSERT(portSafeMulU32(GSP_SCALE_TIMEOUT_EMU_SIM, 1500000, &timeoutResult));
  2743	        timeoutUs = timeoutResult;
  2744	    }
  2745	    else
  2746	    {
  2747	        NvU32 defaultus = pGpu->timeoutData.defaultus;
  2748	
  2749	        if (IS_VGPU_GSP_PLUGIN_OFFLOAD_ENABLED(pGpu))
  2750	        {
  2751	            // Ensure at least 3.1s for vGPU-GSP before adding leeway (Bug 3928607)
  2752	            timeoutUs = NV_MAX(3100 * 1000, defaultus) + (defaultus / 2);
  2753	        }
  2754	        else
  2755	        {
452:    GspLoadExecGenericBootloaderParams *pParams = (GspLoadExecGenericBootloaderParams *)&rpc_params->data;
467:    GspLoadExecHsBinaryParams *pParams = (GspLoadExecHsBinaryParams *)&rpc_params->data;
736:_kgspRpcOsErrorLog
1133:_kgspRpcUcodeLibosPrint
1423:              gpuGetInstance(pGpu), event, _getRpcName(event), pMsgHdr->rpc_result, pMsgHdr->length);
1476:            _kgspRpcOsErrorLog(pGpu, pRpc);
1532:            nvStatus = _kgspRpcUcodeLibosPrint(pGpu, pRpc);
1812:_kgspRpcDrainOneEvent
1880:        nvStatus = _kgspRpcDrainOneEvent(pGpu, pRpc, expectedFunc, expectedSequence, rpcHandlerContext);
6088:kgspWaitForRmInitDone_IMPL
6112:    NV_ASSERT_OK_OR_RETURN(RPC_HDR->rpc_result);

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_falcon_ga102.c | sed -n '218,455p'; grep -RnE 'kgspLoadAndExecuteGeneric|kgspLoadAndExecuteHsBinary_HAL\\(' src/nvidia/src | head -55" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   218	    data = FLD_SET_DRF(_PFALCON, _FBIF_TRANSCFG, _MEM_TYPE, _PHYSICAL, data);
   219	    GPU_REG_WR32(pGpu, pKernelFlcn->fbifBase + NV_PFALCON_FBIF_TRANSCFG(0 /* ctxDma */), data);
   220	
   221	    // Prepare DMA command
   222	    dmaCmd = 0;
   223	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _WRITE, _FALSE, dmaCmd);
   224	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _SIZE, _256B, dmaCmd);
   225	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _CTXDMA, 0, dmaCmd);
   226	
   227	    // Prepare DMA command for IMEM
   228	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _IMEM, _TRUE, dmaCmd);
   229	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _SEC, 0x1, dmaCmd);
   230	
   231	    // Perform DMA for IMEM
   232	    {
   233	        RmPhysAddr srcPhysAddr = memdescGetPhysAddr(pUcode->pUcodeMemDesc, AT_GPU, 0);
   234	        srcPhysAddr = srcPhysAddr + pUcode->codeOffset - pUcode->imemVa;
   235	
   236	        NV_ASSERT_OK_OR_RETURN(
   237	            s_dmaTransfer_GA102(pGpu, pKernelFlcn,
   238	                                pUcode->imemPa,    // dest
   239	                                pUcode->imemVa,    // memOff
   240	                                srcPhysAddr,       // srcPhysAddr
   241	                                pUcode->imemSize,  // sizeInBytes
   242	                                dmaCmd));
   243	    }
   244	
   245	    // Prepare DMA command for DMEM
   246	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _IMEM, _FALSE, dmaCmd);
   247	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _SEC, 0x0, dmaCmd);
   248	    if (pUcode->dmemVa != FLCN_DMEM_VA_INVALID)
   249	    {
   250	        dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _SET_DMTAG, _TRUE, dmaCmd);
   251	    }
   252	
   253	    // Perform DMA for DMEM
   254	    {
   255	        NvU32 memOff = 0;
   256	
   257	        RmPhysAddr srcPhysAddr = memdescGetPhysAddr(pUcode->pUcodeMemDesc, AT_GPU, 0);
   258	        srcPhysAddr += pUcode->dataOffset;
   259	        if (pUcode->dmemVa != FLCN_DMEM_VA_INVALID)
   260	        {
   261	            srcPhysAddr -= pUcode->dmemVa;
   262	            memOff = pUcode->dmemVa;
   263	        }
   264	
   265	        NV_ASSERT_OK_OR_RETURN(
   266	            s_dmaTransfer_GA102(pGpu, pKernelFlcn,
   267	                                pUcode->dmemPa,    // dest
   268	                                memOff,            // memOff
   269	                                srcPhysAddr,       // srcPhysAddr
   270	                                pUcode->dmemSize,  // sizeInBytes
   271	                                dmaCmd));
   272	    }
   273	
   274	    // Program BROM registers for PKC signature validation.
   275	    _kgspSetupPkcParams(pGpu, pKernelFlcn, pUcode->hsSigDmemAddr, pUcode->engineIdMask, pUcode->ucodeId);
   276	
   277	    // Set BOOTVEC to start of secure code.
   278	    kflcnRegWrite_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_BOOTVEC, pUcode->imemVa);
   279	
   280	    // Write mailboxes if requested.
   281	    if (pMailbox0 != NULL)
   282	        kflcnRegWrite_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_MAILBOX0, *pMailbox0);
   283	    if (pMailbox1 != NULL)
   284	        kflcnRegWrite_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_MAILBOX1, *pMailbox1);
   285	
   286	    // Start CPU now.
   287	    kflcnStartCpu_HAL(pGpu, pKernelFlcn);
   288	
   289	    // Wait for completion.
   290	    status = kflcnWaitForHalt_HAL(pGpu, pKernelFlcn, GPU_TIMEOUT_DEFAULT, 0);
   291	
   292	    // Read mailboxes if requested.
   293	    if (pMailbox0 != NULL)
   294	        *pMailbox0 = kflcnRegRead_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_MAILBOX0);
   295	    if (pMailbox1 != NULL)
   296	        *pMailbox1 = kflcnRegRead_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_MAILBOX1);
   297	
   298	    return status;
   299	}
   300	
   301	/*!
   302	 * Load and Execute an HS Binary on request from GSP
   303	 *
   304	 * @param[in]      pGpu             GPU object pointer
   305	 * @param[in]      pKernelGsp       KernelGsp object pointer
   306	 * @param[in]      pParams          Parameters for loading and executing an HS binary
   307	 *
   308	 * @return NV_OK if the HS binary has been loaded and executed successfully
   309	 */
   310	NV_STATUS
   311	kgspLoadAndExecuteHsBinary_GA102
   312	(
   313	    OBJGPU    *pGpu,
   314	    KernelGsp *pKernelGsp,
   315	    GspLoadExecHsBinaryParams *pParams
   316	)
   317	{
   318	    NvU32               dmaCmd = 0;
   319	    NvU32               memOff = 0;
   320	    NvU32               data = 0;
   321	    NV_STATUS           status;
   322	    KernelFalcon        *pKernelFlcn = staticCast(pKernelGsp, KernelFalcon);
   323	
   324	    // Wait for the GSP processor suspend to complete.
   325	    status = kgspWaitForProcessorSuspend_HAL(pGpu, pKernelGsp);
   326	    if (status != NV_OK)
   327	    {
   328	        NvU32 mailbox0 = kflcnRegRead_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_MAILBOX0);
   329	        NV_PRINTF(LEVEL_ERROR, "Timeout waiting for falcon to suspend. mailbox0: 0x%x\n", mailbox0);
   330	        return status;
   331	    }
   332	
   333	    // Perform core reset.
   334	    NV_ASSERT_OK_OR_RETURN(kflcnReset_HAL(pGpu, pKernelFlcn));
   335	
   336	    kflcnDisableCtxReq_HAL(pGpu, pKernelFlcn);
   337	
   338	    // Program Transcfg to fetch the DMA data
   339	    data = GPU_REG_RD32(pGpu, pKernelFlcn->fbifBase + NV_PFALCON_FBIF_TRANSCFG(0 /* ctxDma */));
   340	    data = FLD_SET_DRF(_PFALCON, _FBIF_TRANSCFG, _TARGET, _LOCAL_FB, data);
   341	    data = FLD_SET_DRF(_PFALCON, _FBIF_TRANSCFG, _MEM_TYPE, _PHYSICAL, data);
   342	    data = FLD_SET_DRF(_PFALCON, _FBIF_TRANSCFG, _ENGINE_ID_FLAG, _BAR2_FN0, data);
   343	    GPU_REG_WR32(pGpu, pKernelFlcn->fbifBase + NV_PFALCON_FBIF_TRANSCFG(0 /* ctxDma */), data);
   344	
   345	    // Prepare DMA command
   346	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _WRITE, _FALSE, dmaCmd);
   347	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _SIZE, _256B, dmaCmd);
   348	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _CTXDMA, 0, dmaCmd);
   349	
   350	    // Prepare DMA command for IMEM
   351	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _IMEM, _TRUE, dmaCmd);
   352	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _SEC, 0x1, dmaCmd);
   353	
   354	    // Perform DMA for IMEM
   355	    NV_ASSERT_OK_OR_RETURN(
   356	        s_dmaTransfer_GA102(pGpu, pKernelFlcn,
   357	                            pParams->ucodeImemPA,    // dest
   358	                            pParams->ucodeImemVA,    // memOff
   359	                            pParams->imemPhysAddr,   // srcPhysAddr
   360	                            pParams->ucodeImemSize,  // sizeInBytes
   361	                            dmaCmd));
   362	
   363	    // Prepare DMA command for DMEM
   364	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _IMEM, _FALSE, dmaCmd);
   365	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _SEC, 0x0, dmaCmd);
   366	
   367	    if (pParams->ucodeDmemVA != FLCN_DMEM_VA_INVALID)
   368	    {
   369	        dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _SET_DMTAG, _TRUE, dmaCmd);
   370	        memOff = pParams->ucodeDmemVA;
   371	    }
   372	
   373	    NV_ASSERT_OK_OR_RETURN(
   374	        s_dmaTransfer_GA102(pGpu, pKernelFlcn,
   375	                            pParams->ucodeDmemPA,    // dest
   376	                            memOff,                  // memOff
   377	                            pParams->dmemPhysAddr,   // srcPhysAddr
   378	                            pParams->ucodeDmemSize,  // sizeInBytes
   379	                            dmaCmd));
   380	
   381	    // Program BootRom registers for PKC signature validation.
   382	    _kgspSetupPkcParams(pGpu, pKernelFlcn, pParams->hsSigDmemAddr,
   383	                        pParams->engineIdMask, pParams->ucodeId);
   384	
   385	    //
   386	    // Write FLCN_ERR_BINARY_NOT_STARTED in falcon mailbox register
   387	    // For binaries like ACR, which reads MAILBOX0 register to propagate error code, 0 is considered as success
   388	    // If binary fails to start, ACR thinks it has succeeded even it is not. Writing NOT_STARTED help to identify
   389	    // such cases.
   390	    kflcnRegWrite_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_MAILBOX0, FLCN_ERR_BINARY_NOT_STARTED);
   391	
   392	    // Set BOOTVEC to start of secure code.
   393	    kflcnRegWrite_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_BOOTVEC, pParams->ucodeImemVA);
   394	
   395	    // Start CPU now
   396	    kflcnStartCpu_HAL(pGpu, pKernelFlcn);
   397	
   398	    NV_ASSERT_OK_OR_RETURN(kflcnWaitForHalt_HAL(pGpu, pKernelFlcn, GPU_TIMEOUT_DEFAULT, 0));
   399	
   400	    // Resume RISC-V
   401	    return kgspExecuteCoreResume_HAL(pGpu, pKernelGsp);
   402	}
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_falcon_tu102.c:512: kgspLoadAndExecuteGenericBootloader_TU102
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:454:    return kgspLoadAndExecuteGenericBootloader_HAL(pGpu, pKernelGsp, pParams);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:469:    return kgspLoadAndExecuteHsBinary_HAL(pGpu, pKernelGsp, pParams);

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_fsp.rs | sed -n '242,271p;333,407p'; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2366,2424p'; grep -nE 'elem_count|INIT_DONE|LOAD_EXEC|receive|header_version' src/nvidia/src/gpu/{gsp_boot_r595,gsp_msgq}/tests*.rs | head -100" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   242	    Ok(size)
   243	}
   244	
   245	/// `kfspGetPacketInfo_GH100` + `kfspValidateMctpPayloadHeader_GH100`.
   246	pub fn packet_info(packet: &[u8]) -> Result<PacketState, NvStatus> {
   247	    if packet.len() < 4 {
   248	        return Err(status::INVALID_DATA);
   249	    }
   250	    let h = le32(packet, 0);
   251	    let state = match (h >> 31 & 1, h >> 30 & 1) {
   252	        (1, 0) => PacketState::Start,
   253	        (0, 1) => PacketState::End,
   254	        (1, 1) => PacketState::Single,
   255	        _ => PacketState::Intermediate,
   256	    };
   257	    if matches!(state, PacketState::Start | PacketState::Single) {
   258	        if packet.len() < 8 {
   259	            return Err(status::INVALID_DATA);
   260	        }
   261	        let p = le32(packet, 1);
   262	        if p & 0x7f != MCTP_MSG_HEADER_TYPE_VENDOR_PCI
   263	            || (p >> 8) & 0xffff != MCTP_MSG_HEADER_VENDOR_ID_NV
   264	        {
   265	            return Err(status::INVALID_DATA);
   266	        }
   267	        if packet.len() < MCTP_HEADER_BYTES + 1 {
   268	            return Err(status::INVALID_DATA);
   269	        }
   270	    }
   271	    Ok(state)
   333	/// commands pass `NULL`): a single-packet `FSP_RESPONSE`/`SMBPBI` command response.
   334	/// Returns the status `kfspProcessCommandResponse_GH100` maps the FSP error code to.
   335	pub fn read_response(
   336	    h: &mut impl SequencerHost,
   337	    pkt: &mut [u8; FSP_PACKET_BYTES],
   338	    polls: FspPolls,
   339	) -> Result<NvStatus, NvStatus> {
   340	    if !response_available(h)? {
   341	        return Ok(NvStatus::OK);
   342	    }
   343	    wait_response(h, polls)?;
   344	    let size = read_packet(h, pkt)?;
   345	    let state = packet_info(&pkt[..size])?;
   346	    if state != PacketState::Single {
   347	        // A multi-packet response needs a caller buffer, which the boot path never gives.
   348	        return Err(status::INSUFFICIENT_RESOURCES);
   349	    }
   350	    let body = &pkt[MCTP_HEADER_BYTES..size];
   351	    // `kfspProcessNvdmMessage_GH100`: byte 0 is the NVDM type.
   352	    match body.first().copied() {
   353	        Some(NVDM_TYPE_FSP_RESPONSE | NVDM_TYPE_SMBPBI) => {
   354	            // `NVDM_PAYLOAD_COMMAND_RESPONSE` (packed): taskId, commandNvdmType, errorCode.
   355	            if body.len() < 1 + 12 {
   356	                return Err(status::INVALID_DATA);
   357	            }
   358	            let mut w = [0u8; 4];
   359	            copy_bytes_novec(&mut w, &body[9..13]);
   360	            Ok(fsp_error_to_status(u32::from_le_bytes(w)))
   361	        }
   362	        _ => Err(status::NOT_SUPPORTED),
   363	    }
   364	}
   365	
   366	/// `kfspSendAndReadMessage_IMPL(.., pResponsePayload = NULL, 0)` (not busy).
   367	pub fn send_and_read(
   368	    h: &mut impl SequencerHost,
   369	    payload: &[u8],
   370	    nvdm_type: u8,
   371	    pkt: &mut [u8; FSP_PACKET_BYTES],
   372	    polls: FspPolls,
   373	) -> Result<(), NvStatus> {
   374	    send_message(h, payload, nvdm_type, pkt, polls)?;
   375	    wait_response(h, polls)?;
   376	    let st = read_response(h, pkt, polls)?;
   377	    if st == NvStatus::OK {
   378	        Ok(())
   379	    } else {
   380	        Err(st)
   381	    }
   382	}
   383	
   384	/// `kfspWaitForSecureBoot_GB202`: FSP finished its own boot (`I2CS_SCRATCH == 0xff`).
   385	pub fn wait_secure_boot_gb202(h: &mut impl SequencerHost, polls: u32) -> Result<(), NvStatus> {
   386	    for _ in 0..polls.max(1) {
   387	        if h.read32(NV_THERM_I2CS_SCRATCH_GB202)? == FSP_BOOT_COMPLETE_SUCCESS {
   388	            return Ok(());
   389	        }
   390	        h.delay_us(10);
   391	    }
   392	    // `gpuTimeoutCondWait` tests the condition once more when the deadline has passed.
   393	    if h.read32(NV_THERM_I2CS_SCRATCH_GB202)? == FSP_BOOT_COMPLETE_SUCCESS {
   394	        return Ok(());
   395	    }
   396	    Err(status::TIMEOUT)
   397	}
   398	
   399	/// `_kfspIsGspTargetMaskReleased`: GSP's `HWCFG2` reads non-zero and not `0xbadf41xx`.
   400	pub fn gsp_target_mask_released(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
   401	    let v = h.read32(NV_PGSP_FALCON_HWCFG2)?;
   402	    Ok(v != 0 && (v & 0xffff_ff00) != 0xbadf_4100)
   403	}
   404	
   405	/// FRTS ("firmware runtime security") size: `NV_PGC6_AON_FRTS_INPUT_WPR_SIZE_..._1MB_IN_4K
   406	/// << 12`, used for both the sysmem and the vidmem copy.
   407	pub const FRTS_BYTES: u64 = 0x100 << 12;
  2366	    fn nv_rs_pci_host_info(pci: *mut core::ffi::c_void, out: *mut HostPciInfoFfi) -> i32;
  2367	    fn nv_rs_pci_bus_master(pci: *mut core::ffi::c_void, enabled: bool) -> i32;
  2368	}
  2369	
  2370	/// Containment only: stops new requests from the function.
  2371	unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
  2372	    unsafe { nv_rs_pci_bus_master(pci, false) }
  2373	}
  2374	
  2375	/// Builds the two init-RPC payloads into the workspace: `GspSystemInfo` from the PCI
  2376	/// function (`_kgspPrepareSystemInfo`) and the stock registry table
  2377	/// (`_kgspPrepareRegistry`, `nv-reg.h` defaults).
  2378	#[inline(never)]
  2379	fn prepare_r595_payloads(
  2380	    ws: &mut GspWorkspace,
  2381	    dma: &mut LinuxDma,
  2382	    pci: *mut core::ffi::c_void,
  2383	) -> Result<(), i32> {
  2384	    use nv_rs_core::gpu::{gsp_registry_595, gsp_sysinfo_595};
  2385	    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
  2386	    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2387	    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
  2388	    let mut f = HostPciInfoFfi::default();
  2389	    let rc = unsafe { nv_rs_pci_host_info(pci, &mut f) };
  2390	    if rc != 0 {
  2391	        return Err(rc);
  2392	    }
  2393	    let h = gsp_sysinfo_595::HostPciInfo {
  2394	        bar0: f.bar0,
  2395	        bar1: f.bar1,
  2396	        bar2: f.bar2,
  2397	        bar0_is_64bit: f.bar0_is_64bit != 0,
  2398	        domain: f.domain,
  2399	        bus: f.bus,
  2400	        slot: f.slot,
  2401	        vendor_id: f.vendor,
  2402	        device_id: f.device,
  2403	        subsystem_vendor_id: f.subsystem_vendor,
  2404	        subsystem_id: f.subsystem_device,
  2405	        revision_id: f.revision,
  2406	        link_cap: f.link_cap,
  2407	        device_control2: f.device_control2,
  2408	        flr_supported: f.flr_supported != 0,
  2409	        is_primary: f.is_primary != 0,
  2410	        kvm_passthrough_guest: f.kvm_guest != 0,
  2411	        max_user_va: f.max_user_va,
  2412	        host_page_size: f.page_size,
  2413	        preserve_video_memory_allocations: false,
  2414	    };
  2415	    let mut info = gsp_sysinfo_595::GspSystemInfo595::for_host(&h);
  2416	    info.notify_op_shared_surface_phys_addr = notify;
  2417	    info.encode(&mut ws.r595_sysinfo).ok_or(-22)?;
  2418	    ws.r595_registry_len = gsp_registry_595::encode_stock_registry_595(
  2419	        &gsp_registry_595::NV_PARMS_595_DEFAULTS,
  2420	        &mut ws.r595_registry,
  2421	    )
  2422	    .ok_or(-22)?;
  2423	    Ok(())
  2424	}
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:46:    received: Vec<(u32, u32)>,
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:48:    /// Send every scripted event without a body (malformed INIT_DONE test).
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:113:            self.received.push((rpc.function, rpc.sequence));
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:175:        if self.received.len() >= 2 && !self.script_sent {
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:185:                    event::GSP_INIT_DONE => &[1], // bIsD3Hot
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:199:        rpc.header_version = version;
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:356:            received: Vec::new(),
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:430:        (event::GSP_INIT_DONE, 0, 0),
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:439:        r.host.gsp.received,
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:474:        vec![(event::GSP_INIT_DONE, 0, 0x55)],
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:487:        vec![(event::GSP_INIT_DONE, 1, 0)],
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:498:        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER,
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:499:        event::GSP_LOAD_EXEC_HS_BINARY,
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:504:            vec![(f, 0, 0), (event::GSP_INIT_DONE, 0, 0)],
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:587:    // An INIT_DONE without its `rpc_init_done_v17_00` body is malformed.
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:589:    r.host.gsp.script = vec![(event::GSP_INIT_DONE, 0, 0)];
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:633:        vec![(event::GSP_INIT_DONE, 0, 0)],
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:659:    assert_eq!(g.received.last(), Some(&(func::UNLOADING_GUEST_DRIVER, 0)));
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:803:        vec![(event::GSP_INIT_DONE, 0, 0)],
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:823:        r.host.gsp.received[..3],
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:907:            (event::GSP_INIT_DONE, 0, 0),
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:910:    // Link and boot normally, but give the INIT_DONE wait a single poll: the event spends
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:911:    // it, and the already queued INIT_DONE must still be taken by the final drain.
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1005:        r.host.gsp.received.last(),
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1031:        r.host.gsp.received.last(),
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1165:    let sent: Vec<_> = r.host.gsp.received[2..].to_vec(); // after the two init RPCs
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1254:    let before = r.host.gsp.received.len();
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1268:    assert_eq!(r.host.gsp.received.len(), before);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1309:    let sent: Vec<_> = r.host.gsp.received[2..].to_vec();
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1359:    // Nothing of this transaction is left queued: the next receive finds no record.
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1401:        (event::GSP_INIT_DONE, 0, 0),
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1411:fn received_headers_are_not_rejected_on_version_or_signature() {
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1412:    // Stock never checks either field on receive; only the length bounds the payload.
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1418:    assert_eq!(got.0.header_version, 0x0200_0000);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1424:    // GSP-RM reports a failed init in INIT_DONE's rpc_result.
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1428:        vec![(event::GSP_INIT_DONE, 0, 0x55)],
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1447:    assert_eq!(snap[12], event::GSP_INIT_DONE); // RPC function
src/nvidia/src/gpu/gsp_msgq/tests.rs:86:    received: u64,
src/nvidia/src/gpu/gsp_msgq/tests.rs:104:            received: 0xcbf2_9ce4_8422_2325,
src/nvidia/src/gpu/gsp_msgq/tests.rs:133:    /// Drains `side`'s receive queue; for GSP, replies to each message.
src/nvidia/src/gpu/gsp_msgq/tests.rs:147:            let got = q.receive(&mut self.mem, elem).unwrap();
src/nvidia/src/gpu/gsp_msgq/tests.rs:151:            fnv1a(&mut self.received, &elem[..len]);
src/nvidia/src/gpu/gsp_msgq/tests.rs:175:/// Runs the script; returns (chained digest, steps, received digest, cpu msgs sent,
src/nvidia/src/gpu/gsp_msgq/tests.rs:216:    (w.chain, w.steps, w.received, sent, busy)
src/nvidia/src/gpu/gsp_msgq/tests.rs:228:        let len = w.gsp.receive(&mut w.mem, &mut got).unwrap().unwrap();
src/nvidia/src/gpu/gsp_msgq/tests.rs:233:    assert_eq!(w.gsp.receive(&mut w.mem, &mut got), Ok(None));
src/nvidia/src/gpu/gsp_msgq/tests.rs:266:        w.gsp.receive(&mut w.mem, &mut got),
src/nvidia/src/gpu/gsp_msgq/tests.rs:269:    assert_eq!(w.gsp.receive(&mut w.mem, &mut got), Ok(None));
src/nvidia/src/gpu/gsp_msgq/tests.rs:289:        let (chain, steps, received, sent, _) = run_script_flags(cf, gf);
src/nvidia/src/gpu/gsp_msgq/tests.rs:297:        std::println!("ORACLE\tmsgq_received{sfx}\t{received:016x}");
src/nvidia/src/gpu/gsp_msgq/tests.rs:319:            w.gsp.receive(&mut w.mem, &mut got),
src/nvidia/src/gpu/gsp_msgq/tests.rs:325:    assert!(w.gsp.receive(&mut w.mem, &mut got).unwrap().is_some());

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '728,785p;1128,1164p;1426,1465p;1810,1894p;6088,6124p'; grep -n -A4 'static inline NV_STATUS kgspLoadAndExecuteGenericBootloader_5baef9' src/nvidia/generated/g_kernel_gsp_nvoc.h; grep -n -A18 'kgspFmcCheckForErrorCode_GH100' src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   728	
   729	/*!
   730	 * Receive Xid notification from GSP-RM
   731	 *
   732	 * Passes Xid errors that are triggered on GSP-RM to nvErrorLog for OS interactions
   733	 * (logging and OS notifications).
   734	 */
   735	static void
   736	_kgspRpcOsErrorLog
   737	(
   738	    OBJGPU *pGpu,
   739	    OBJRPC *pRpc
   740	)
   741	{
   742	    RPC_PARAMS(os_error_log, _v17_00);
   743	
   744	    KernelRc      *pKernelRc = GPU_GET_KERNEL_RC(pGpu);
   745	    KernelChannel *pKernelChannel = NULL;
   746	    KernelFifo    *pKernelFifo = GPU_GET_KERNEL_FIFO(pGpu);
   747	    CHID_MGR      *pChidMgr;
   748	
   749	    if (rpc_params->chid != INVALID_CHID)
   750	    {
   751	        pChidMgr = kfifoGetChidMgr(pGpu, pKernelFifo, rpc_params->runlistId);
   752	        if (pChidMgr != NULL)
   753	        {
   754	            pKernelChannel = kfifoChidMgrGetKernelChannel(pGpu, pKernelFifo,
   755	                                                          pChidMgr,
   756	                                                          rpc_params->chid);
   757	        }
   758	    }
   759	
   760	    XidContext context = {
   761	        .xid       = rpc_params->exceptType,
   762	        .rootCause = {
   763	            .preemptiveRemovalPreviousXid =
   764	                rpc_params->preemptiveRemovalPreviousXid
   765	        }
   766	    };
   767	    pKernelRc->pPreviousChannelInError = pKernelChannel;
   768	    // Since this is an XID message passed from GSP-RM, don't send the message
   769	    // to OOB again as the GSP has done so already.
   770	    nvErrorLog2_va(pGpu, context, /* oobLogging */ NV_FALSE, "%s", rpc_params->errString);
   771	    pKernelRc->pPreviousChannelInError = NULL;
   772	}
   773	
   774	/*!
   775	 * Receives RPC events containing periodic perfmon utilization samples, passing them
   776	 * to GPUACCT for processing.
   777	 */
   778	static void
   779	_kgspRpcGpuacctPerfmonUtilSamples
   780	(
   781	    OBJGPU *pGpu,
   782	    OBJRPC *pRpc
   783	)
   784	{
   785	    OBJSYS *pSys = SYS_GET_INSTANCE();
  1128	                            pDevice);
  1129	}
  1130	
  1131	
  1132	static NV_STATUS
  1133	_kgspRpcUcodeLibosPrint
  1134	(
  1135	    OBJGPU *pGpu,
  1136	    OBJRPC *pRpc
  1137	)
  1138	{
  1139	    RPC_PARAMS(ucode_libos_print, _v1E_08);
  1140	
  1141	    // Check ucodes registered with the libos print mechanism
  1142	    switch (rpc_params->ucodeEngDesc)
  1143	    {
  1144	        case ENG_PMU:
  1145	        {
  1146	            KernelPmu *pKernelPmu = GPU_GET_KERNEL_PMU(pGpu);
  1147	            NV_CHECK_OR_RETURN(LEVEL_ERROR, pKernelPmu != NULL, NV_ERR_OBJECT_NOT_FOUND);
  1148	
  1149	            kpmuLogBuf(pGpu, pKernelPmu,
  1150	                       rpc_params->libosPrintBuf, rpc_params->libosPrintBufSize);
  1151	
  1152	            return NV_OK;
  1153	        }
  1154	        default:
  1155	            NV_ASSERT_FAILED("Attempting to use libos prints with an unsupported ucode!\n");
  1156	            return NV_ERR_NOT_SUPPORTED;
  1157	    }
  1158	}
  1159	
  1160	static NV_STATUS
  1161	_kgspRpcVgpuGspPluginTriggered
  1162	(
  1163	    OBJGPU *pGpu,
  1164	    OBJRPC *pRpc
  1426	
  1427	    /*
  1428	     * Shortlist of RPC's that have been manually screened to be safe without the API lock
  1429	     * that are called during GSP bootup
  1430	     */
  1431	    if ((rpcHandlerContext == KGSP_RPC_EVENT_HANDLER_CONTEXT_POLL_BOOTUP) &&
  1432	        (!rmapiLockIsOwner()))
  1433	    {
  1434	        switch(pMsgHdr->function)
  1435	        {
  1436	            case NV_VGPU_MSG_EVENT_UCODE_LIBOS_PRINT:
  1437	            case NV_VGPU_MSG_EVENT_GSP_LOCKDOWN_NOTICE:
  1438	            case NV_VGPU_MSG_EVENT_GSP_POST_NOCAT_RECORD:
  1439	            case NV_VGPU_MSG_EVENT_GSP_INIT_DONE:
  1440	            case NV_VGPU_MSG_EVENT_OS_ERROR_LOG:
  1441	            case NV_VGPU_MSG_EVENT_PFM_REQ_HNDLR_STATE_SYNC_CALLBACK:
  1442	            case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_GENERIC_BOOTLOADER:
  1443	            case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_HS_BINARY:
  1444	                break;
  1445	            default:
  1446	                NV_PRINTF(LEVEL_ERROR, "Attempted to process RPC event from GPU%d: 0x%x (%s) during bootup without API lock\n",
  1447	                        gpuGetInstance(pGpu), event, _getRpcName(event));
  1448	                NV_ASSERT(0);
  1449	                goto done;
  1450	        }
  1451	    }
  1452	
  1453	    switch(event)
  1454	    {
  1455	        case NV_VGPU_MSG_EVENT_POST_EVENT:
  1456	            nvStatus = _kgspRpcPostEvent(pGpu, pRpc);
  1457	            break;
  1458	
  1459	        case NV_VGPU_MSG_EVENT_RC_TRIGGERED:
  1460	            nvStatus = _kgspRpcRCTriggered(pGpu, pRpc);
  1461	            break;
  1462	
  1463	        case NV_VGPU_MSG_EVENT_MMU_FAULT_QUEUED:
  1464	            nvStatus = _kgspRpcMMUFaultQueued(pGpu, pRpc);
  1465	            break;
  1810	 */
  1811	static NV_STATUS
  1812	_kgspRpcDrainOneEvent
  1813	(
  1814	    OBJGPU          *pGpu,
  1815	    OBJRPC          *pRpc,
  1816	    NvU32            expectedFunc,
  1817	    NvU32            expectedSequence,
  1818	    KernelGspRpcEventHandlerContext rpcHandlerContext
  1819	)
  1820	{
  1821	    NV_STATUS nvStatus;
  1822	
  1823	    // Issue a memory barrier to ensure we see any queue updates.
  1824	    // Note: Without the fence, the CPU may get stuck in an infinite loop
  1825	    //       waiting for a message that has already arrived.
  1826	    portAtomicMemoryFenceFull();
  1827	
  1828	    nvStatus = GspMsgQueueReceiveStatus(pRpc->pMessageQueueInfo, pGpu);
  1829	
  1830	    if (nvStatus == NV_OK)
  1831	    {
  1832	        rpc_message_header_v *pMsgHdr = RPC_HDR;
  1833	
  1834	        if (pMsgHdr->function == expectedFunc &&
  1835	            pMsgHdr->sequence == expectedSequence)
  1836	        {
  1837	            return NV_WARN_MORE_PROCESSING_REQUIRED;
  1838	        }
  1839	
  1840	        _kgspProcessRpcEvent(pGpu, pRpc, rpcHandlerContext);
  1841	    }
  1842	
  1843	    //
  1844	    // We don't expect NV_WARN_MORE_PROCESSING_REQUIRED here.
  1845	    // If we get it we need to suppress it to avoid confusing our caller, for whom it has special meaning.
  1846	    //
  1847	    NV_ASSERT_OR_ELSE(nvStatus != NV_WARN_MORE_PROCESSING_REQUIRED,
  1848	        nvStatus = NV_ERR_GENERIC);
  1849	
  1850	    return nvStatus;
  1851	}
  1852	
  1853	/*!
  1854	 * Handle RPC events from GSP until the event is [an RPC return for] expectedFunc,
  1855	 * or there are no events available in the buffer.
  1856	 *
  1857	 * Also dump GSP logs, and check for severe errors coming from GSP.
  1858	 *
  1859	 * @return
  1860	 *   NV_OK                              if one or more events are handled and there are none left.
  1861	 *   NV_WARN_MORE_PROCESSING_REQUIRED   if an expectedFunc event is found: it is unhandled and in the staging area.
  1862	 *                                        (Zero or more preceding events were successfully handled.)
  1863	 *   (Another status)                   if event reading or processing fails.
  1864	 */
  1865	static NV_STATUS
  1866	_kgspRpcDrainEvents
  1867	(
  1868	    OBJGPU    *pGpu,
  1869	    KernelGsp *pKernelGsp,
  1870	    NvU32      expectedFunc,
  1871	    NvU32      expectedSequence,
  1872	    KernelGspRpcEventHandlerContext rpcHandlerContext
  1873	)
  1874	{
  1875	    NV_STATUS nvStatus = NV_OK;
  1876	    OBJRPC *pRpc = GPU_GET_RPC(pGpu);
  1877	
  1878	    while (nvStatus == NV_OK)
  1879	    {
  1880	        nvStatus = _kgspRpcDrainOneEvent(pGpu, pRpc, expectedFunc, expectedSequence, rpcHandlerContext);
  1881	        kgspDumpGspLogs(pKernelGsp, NV_FALSE);
  1882	    }
  1883	
  1884	    // If GSP-RM has died, the GPU will need to be reset
  1885	    if (!kgspHealthCheck_HAL(pGpu, pKernelGsp))
  1886	        return NV_ERR_RESET_REQUIRED;
  1887	
  1888	    if (nvStatus == NV_WARN_NOTHING_TO_DO)
  1889	        nvStatus = NV_OK;
  1890	
  1891	    return nvStatus;
  1892	}
  1893	
  1894	static NvU64
  6088	kgspWaitForRmInitDone_IMPL
  6089	(
  6090	    OBJGPU *pGpu,
  6091	    KernelGsp *pKernelGsp
  6092	)
  6093	{
  6094	    OBJRPC *pRpc = pKernelGsp->pRpc;
  6095	
  6096	    pGpu->bIsRTD3Gc6D3HotTransition   = NV_FALSE;
  6097	    pGpu->bIsRTD3GcoffD3HotTransition = NV_FALSE;
  6098	
  6099	    //
  6100	    // Kernel RM can timeout when GSP-RM has an error condition.  Give GSP-RM
  6101	    // a chance to report the error before we pull the rug out from under it.
  6102	    //
  6103	    threadStateResetTimeout(pGpu);
  6104	
  6105	    NV_CHECK_OK_OR_RETURN(LEVEL_ERROR,
  6106	        rpcRecvPoll(pGpu, pRpc, NV_VGPU_MSG_EVENT_GSP_INIT_DONE, 0));
  6107	
  6108	    //
  6109	    // Now check if RPC really succeeded (NV_VGPU_MSG_RESULT_* are defined to
  6110	    // equivalent NV_STATUS codes in RM).
  6111	    //
  6112	    NV_ASSERT_OK_OR_RETURN(RPC_HDR->rpc_result);
  6113	
  6114	    pGpu->gspRmInitialized = NV_TRUE;
  6115	
  6116	    // GSP starts sending heartbeat after rminit, treat heartbeat values as valid at this point
  6117	    if (kgspIsHeartbeatSupported(pGpu))
  6118	    {
  6119	       _kgspHeartbeatInit(pGpu, pKernelGsp);
  6120	    }
  6121	
  6122	    // Set D3Hot info let Kernel-RM reports it to KMD
  6123	    RPC_PARAMS(init_done, _v17_00);
  6124	    NV_PRINTF(LEVEL_INFO, "GSP-RM reports bIsD3Hot = 0x%08x\n", rpc_params->bIsD3Hot);
2197:static inline NV_STATUS kgspLoadAndExecuteGenericBootloader_5baef9(struct OBJGPU *pGpu, struct KernelGsp *pKernelGsp, GspLoadExecGenericBootloaderParams *pParams){
2198-    NV_ASSERT_OR_RETURN_PRECOMP(0, NV_ERR_NOT_SUPPORTED);
2199-}
2200-
2201-static inline NV_STATUS kgspLoadAndExecuteHsBinary_5baef9(struct OBJGPU *pGpu, struct KernelGsp *pKernelGsp, GspLoadExecHsBinaryParams *pParams){
840:NvBool kgspFmcCheckForErrorCode_GH100
841-(
842-    OBJGPU *pGpu,
843-    KernelGsp *pKernelGsp
844-)
845-{
846-    NvU32 errorCode = GPU_REG_RD32(pGpu, NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR);
847-    if (errorCode == 0)
848-    {
849-        return NV_FALSE;
850-    }
851-    return NV_TRUE;
852-}
853-
854-
855-void kgspFmcReportErrorCode_GH100
856-(
857-    OBJGPU *pGpu,
858-    KernelGsp *pKernelGsp

exec
/bin/bash -lc "grep -RnE 'kfsp(Read|Get).*Response_GH100|kfspSendBootCommands_GH100|kgspDumpGspLogs_IMPL' src/nvidia/src/kernel/gpu | head -70; grep -nE 'kfspFmcCheck|kgspFmcCheck' src/nvidia/generated/g_kernel_gsp_nvoc.c" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:1538:kfspSendBootCommands_GH100
src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:1617:    return kfspSendBootCommands_GH100(pGpu, pKernelFsp);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5280:kgspDumpGspLogs_IMPL
626:    // kgspFmcCheckForErrorCode -- halified (3 hals) body
629:        pThis->__kgspFmcCheckForErrorCode__ = &kgspFmcCheckForErrorCode_d69453;
636:            pThis->__kgspFmcCheckForErrorCode__ = &kgspFmcCheckForErrorCode_GH100;
641:            pThis->__kgspFmcCheckForErrorCode__ = &kgspFmcCheckForErrorCode_d69453;

exec
/bin/bash -lc "grep -Rn -A13 'void nv_rs_bringup_note' kernel-open; ls -la target/vm-gb202; grep -nE 'fn (delay_us|now_us|status_errno)|impl.*QueueMem|R595Host|fn stop_gsp_engine' src/nvidia/kernel/gsp_bringup.rs; grep -nE 'pub fn decode|SIGNATURE|VERSION' src/nvidia/src/gpu/gsp_rpc.rs | head -50; find . -iname '*attempt*' -o -iname '*35e39619*' | head -65" in /mnt/6tb/nvdriver
 succeeded in 257ms:
kernel-open/nvidia/gpu_owner.c:392:void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)
kernel-open/nvidia/gpu_owner.c-393-{
kernel-open/nvidia/gpu_owner.c-394-    dev_info(nv_rs_pci_device(pci), "bringup note %08x %08x\n", code, value);
kernel-open/nvidia/gpu_owner.c-395-}
kernel-open/nvidia/gpu_owner.c-396-void nv_rs_hardware_inventory_log(struct nv_rs_pci *pci, u32 offset, u32 value)
kernel-open/nvidia/gpu_owner.c-397-{
kernel-open/nvidia/gpu_owner.c-398-    dev_info(nv_rs_pci_device(pci), "inventory %06x %08x\n", offset, value);
kernel-open/nvidia/gpu_owner.c-399-}
kernel-open/nvidia/gpu_owner.c-400-void nv_rs_hardware_inventory_firmware(struct nv_rs_pci *pci, int error, u32 records, u32 bytes)
kernel-open/nvidia/gpu_owner.c-401-{
kernel-open/nvidia/gpu_owner.c-402-    if (error)
kernel-open/nvidia/gpu_owner.c-403-        dev_info(nv_rs_pci_device(pci), "inventory firmware container unavailable: %d\n", error);
kernel-open/nvidia/gpu_owner.c-404-    else
kernel-open/nvidia/gpu_owner.c-405-        dev_info(nv_rs_pci_device(pci), "inventory firmware container: %u records, %u bytes\n",
--
kernel-open/nvidia/gpu_bridge.h:19:void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value);
kernel-open/nvidia/gpu_bridge.h-20-void nv_rs_hardware_inventory_log(struct nv_rs_pci *pci, u32 offset, u32 value);
kernel-open/nvidia/gpu_bridge.h-21-void nv_rs_hardware_inventory_firmware(struct nv_rs_pci *pci, int error, u32 records, u32 bytes);
kernel-open/nvidia/gpu_bridge.h-22-int nv_rs_firmware_request(struct nv_rs_pci *pci, const char *name, const u8 **data,
kernel-open/nvidia/gpu_bridge.h-23-                           size_t *size, void **handle);
kernel-open/nvidia/gpu_bridge.h-24-void nv_rs_firmware_release(void *handle);
kernel-open/nvidia/gpu_bridge.h-25-void nv_rs_rm_api_lock(void);
kernel-open/nvidia/gpu_bridge.h-26-void nv_rs_rm_api_unlock(void);
kernel-open/nvidia/gpu_bridge.h-27-unsigned long nv_rs_gpu_registry_lock(void);
kernel-open/nvidia/gpu_bridge.h-28-void nv_rs_gpu_registry_unlock(unsigned long flags);
kernel-open/nvidia/gpu_bridge.h-29-size_t nv_rs_gpu_state_size(void);
kernel-open/nvidia/gpu_bridge.h-30-size_t nv_rs_gpu_state_align(void);
kernel-open/nvidia/gpu_bridge.h-31-int nv_rs_gpu_prepare(struct nv_rs_pci *, const struct nv_rs_probe_info *, void *storage);
kernel-open/nvidia/gpu_bridge.h-32-/* Lock/unlock must both be provided or both NULL. NULL makes locked register
total 65132
drwxrwxr-x  3 darask darask     4096 Dec  4 09:38 .
drwxrwxr-x 29 darask darask     4096 Dec  4 07:47 ..
-rw-rw-r--  1 darask darask    10157 Dec  4 08:30 audit-report.json
-rw-rw-r--  1 darask darask      632 Dec  4 08:30 audit.json
-rw-rw-r--  1 darask darask      632 Dec  4 08:30 audit.txt
-rw-rw-r--  1 darask darask       65 Dec  4 08:30 firmware.sha256
-rw-rw-r--  1 darask darask        2 Dec  4 08:30 gate
-rw-rw-r--  1 darask darask 66637753 Dec  4 08:30 initramfs.cpio.gz
-rw-rw-r--  1 darask darask        2 Dec  4 08:30 level
-rw-rw-r--  1 darask darask       65 Dec  4 08:30 module.sha256
-rw-rw-r--  1 darask darask        2 Dec  4 09:42 qemu.rc
drwxrwxr-x  8 darask darask     4096 Dec  4 08:30 root
610:fn stop_gsp_engine(lease: &GpuLease, family: ArchFamily) -> bool {
731:    fn delay_us(&mut self, us: u32) {
820:    fn delay_us(&mut self, us: u32) {
837:    fn now_us(&mut self) -> Option<u64> {
2024:fn status_errno(status: NvStatus) -> i32 {
2053:impl DmaQueueMem<'_> {
2070:impl QueueMem for DmaQueueMem<'_> {
2134:struct R595Host<'a> {
2139:impl RegisterIo for R595Host<'_> {
2148:impl SequencerHost for R595Host<'_> {
2149:    fn delay_us(&mut self, us: u32) {
2163:    fn now_us(&mut self) -> Option<u64> {
2452:    host: &mut R595Host<'_>,
2560:        let mut probe = R595Host {
2594:            let mut probe = R595Host {
2651:        let mut host = R595Host {
2798:            let mut host = R595Host {
3225:        fn delay_us(&mut self, _us: u32) {}
11:pub const RPC_HEADER_VERSION: u32 = 0x0300_0000;
13:pub const RPC_SIGNATURE: u32 = 0x4350_5256;
92:pub const MCTP_HEADER_VERSION_1: u32 = 0x1;
120:    (MCTP_HEADER_VERSION_1 & 0xf)
136:/// Extracts `MCTP_HEADER_VERSION` (bits `3:0`).
295:            header_version: RPC_HEADER_VERSION,
296:            signature: RPC_SIGNATURE,
321:    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
337:        if hdr.header_version != RPC_HEADER_VERSION {
340:        if hdr.signature != RPC_SIGNATURE {
500:    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
598:    if mctp_header_version(mctp_hdr) != MCTP_HEADER_VERSION_1 as u8 {
713:    pub fn decode(bytes: &[u8]) -> Result<(Self, &[u8]), Error> {
768:    pub fn decode(bytes: &[u8]) -> Result<(Self, &[u8]), Error> {
841:    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
947:    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
1015:    pub fn decode(bytes: &[u8]) -> Result<(Self, usize), Error> {
1074:    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
1114:    pub fn decode_v1(bytes: &[u8]) -> Result<Self, Error> {
1184:    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
1396:    pub fn decode(payload: &[u8]) -> Result<Self, Error> {
./target/doc/nv_rs_core/mmu/mmu_recovery/struct.AttemptFailure.html
./target/doc/nv_rs_core/gpu/rom_acquire/struct.Attempt.html
./target/doc/nv_rs_core/gpu/timer/alarm/constant.ALARM_ATTEMPTS.html
./target/doc/nv_rs_core/fifo/lpwr/struct.Attempt.html
./reports/blackwell-gb202-r595-attempt-serial.log
./reports/blackwell-gb202-r595-attempt-1-analysis.md
./run-attempt.sh

exec
/bin/bash -lc "nl -ba src/nvidia/generated/g_kernel_gsp_nvoc.c | sed -n '622,644p'; grep -nE 'kgspExecuteCoreResume__ =|kgspWaitForProcessorSuspend__ =' src/nvidia/generated/g_kernel_gsp_nvoc.c; nl -ba src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c | sed -n '1538,1600p'; grep -RnE 'kfspProcessCommandResponse_GH100|kfspReadMessage_IMPL|kfspSendAndReadMessage_IMPL' src/nvidia/src/kernel/gpu/fsp; grep -nE 'LOG_|logbuffer|logBuf|LogBuffer' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | tail -70" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   622	            pThis->__kgspFmcResetErrorCode__ = &kgspFmcResetErrorCode_d44104;
   623	        }
   624	    }
   625	
   626	    // kgspFmcCheckForErrorCode -- halified (3 hals) body
   627	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
   628	    {
   629	        pThis->__kgspFmcCheckForErrorCode__ = &kgspFmcCheckForErrorCode_d69453;
   630	    }
   631	    else
   632	    {
   633	        if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0xb8000000UL) ) ||
   634	            ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003f9UL) )) /* ChipHal: GB100 | GB102 | GB10B | GB110 | GB112 | GB202 | GB203 | GB205 | GB206 | GB207 | GB20B | GB20C */ 
   635	        {
   636	            pThis->__kgspFmcCheckForErrorCode__ = &kgspFmcCheckForErrorCode_GH100;
   637	        }
   638	        // default
   639	        else
   640	        {
   641	            pThis->__kgspFmcCheckForErrorCode__ = &kgspFmcCheckForErrorCode_d69453;
   642	        }
   643	    }
   644	
1539:        pThis->__kgspWaitForProcessorSuspend__ = &kgspWaitForProcessorSuspend_5baef9;
1545:            pThis->__kgspWaitForProcessorSuspend__ = &kgspWaitForProcessorSuspend_5baef9;
1549:            pThis->__kgspWaitForProcessorSuspend__ = &kgspWaitForProcessorSuspend_TU102;
1998:        pThis->__kgspExecuteCoreResume__ = &kgspExecuteCoreResume_5baef9;
2005:            pThis->__kgspExecuteCoreResume__ = &kgspExecuteCoreResume_TU102;
2010:            pThis->__kgspExecuteCoreResume__ = &kgspExecuteCoreResume_5baef9;
  1538	kfspSendBootCommands_GH100
  1539	(
  1540	    OBJGPU    *pGpu,
  1541	    KernelFsp *pKernelFsp
  1542	)
  1543	{
  1544	    NV_STATUS status = NV_OK;
  1545	
  1546	    NV_ASSERT_OR_RETURN(pKernelFsp->pCotPayload != NULL, NV_ERR_INVALID_STATE);
  1547	
  1548	    // Reset the GSP-FMC error code register to prevent reporting stale data
  1549	    kfspResetGspFmcErrorCode_HAL(pGpu, pKernelFsp);
  1550	
  1551	    status = kfspSendAndReadMessage(pGpu, pKernelFsp, (NvU8 *)pKernelFsp->pCotPayload,
  1552	                                    sizeof(NVDM_PAYLOAD_COT), NVDM_TYPE_COT, NULL, 0);
  1553	    if (status != NV_OK)
  1554	    {
  1555	        NV_PRINTF(LEVEL_ERROR, "Sent following content to FSP: \n");
  1556	        NV_PRINTF(LEVEL_ERROR, "version=0x%x, size=0x%x, gspFmcSysmemOffset=0x%llx\n",
  1557	            pKernelFsp->pCotPayload->version, pKernelFsp->pCotPayload->size,
  1558	            pKernelFsp->pCotPayload->gspFmcSysmemOffset);
  1559	        NV_PRINTF(LEVEL_ERROR, "frtsSysmemOffset=0x%llx, frtsSysmemSize=0x%x\n",
  1560	            pKernelFsp->pCotPayload->frtsSysmemOffset, pKernelFsp->pCotPayload->frtsSysmemSize);
  1561	        NV_PRINTF(LEVEL_ERROR, "frtsVidmemOffset=0x%llx, frtsVidmemSize=0x%x\n",
  1562	            pKernelFsp->pCotPayload->frtsVidmemOffset, pKernelFsp->pCotPayload->frtsVidmemSize);
  1563	        NV_PRINTF(LEVEL_ERROR, "gspBootArgsSysmemOffset=0x%llx\n",
  1564	            pKernelFsp->pCotPayload->gspBootArgsSysmemOffset);
  1565	        goto failed;
  1566	    }
  1567	
  1568	    //
  1569	    // Need to check if GSP has been booted here so that we can skip booting
  1570	    // GSP again later in ACR code path. On GSP-RM, the calling code path (kgsp)
  1571	    // will check for GSP boot status.
  1572	    //
  1573	    if (!pKernelFsp->getProperty(pKernelFsp, PDB_PROP_KFSP_DISABLE_GSPFMC) &&
  1574	        !pKernelFsp->getProperty(pKernelFsp, PDB_PROP_KFSP_GSP_MODE_GSPRM))
  1575	    {
  1576	        status = _kfspCheckGspBootStatus(pGpu, pKernelFsp);
  1577	        NV_ASSERT_OR_GOTO(status == NV_OK, failed);
  1578	    }
  1579	
  1580	    // Set property to indicate we only support secure boot at this point
  1581	    pKernelFsp->setProperty(pKernelFsp, PDB_PROP_KFSP_BOOT_COMMAND_OK, NV_TRUE);
  1582	    return NV_OK;
  1583	
  1584	failed:
  1585	    NV_PRINTF(LEVEL_ERROR, "FSP boot cmds failed. RM cannot boot.\n");
  1586	    kfspDumpDebugState_HAL(pGpu, pKernelFsp);
  1587	
  1588	    kfspCleanupBootState(pGpu, pKernelFsp);
  1589	
  1590	    return status;
  1591	}
  1592	
  1593	/*!
  1594	 * @brief Prepare and send GSP-FMC and FRTS info to FSP
  1595	 *
  1596	 * @param[in] pGpu       OBJGPU pointer
  1597	 * @param[in] pKernelFsp KernelFsp pointer
  1598	 *
  1599	 * @return NV_OK
  1600	 *     GSP-FMC and FRTS info sent to FSP or determined okay to skip sending info
src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:510:kfspProcessCommandResponse_GH100
src/nvidia/src/kernel/gpu/fsp/kern_fsp.c:697:kfspSendAndReadMessage_IMPL
129:} LOG_VGPU_SETUP_PARAMS;
1974:            NV_ERROR_LOG_DATA(pGpu, errorNum,
1990:            NV_ERROR_LOG_DATA(pGpu, errorNum,
2124:    NV_ERROR_LOG_DATA(pGpu, errorNum,
2130:    NV_ERROR_LOG_DATA(pGpu, errorNum,
2133:    NV_ERROR_LOG_DATA(pGpu, errorNum,
2142:    NV_ERROR_LOG_DATA(pGpu, errorNum,
2145:    NV_ERROR_LOG_DATA(pGpu, errorNum,
2393:    NV_ERROR_LOG_COND(pGpu, errorNum,
3074:_kgspUnmapTaskLogBuf(OBJGPU *pGpu, RM_LIBOS_LOG_MEM *pLog)
3077:    if (pLog->pTaskLogBuffer != NULL)
3080:        pLog->pTaskLogBuffer = NULL;
3102:    RM_LIBOS_LOG_MEM *vgpuLogBuffers[] =
3112:    for (NvU32 i = 0; i < NV_ARRAY_ELEMENTS(vgpuLogBuffers); ++i)
3114:        RM_LIBOS_LOG_MEM *pTaskLog = &vgpuLogBuffers[i][gfid - 1];
3151:_setupLogBufferVgpu
3155:    LOG_VGPU_SETUP_PARAMS logVgpuSetupParams
3159:    RM_LIBOS_LOG_MEM *pTaskLog = NULL;
3179:        pTaskLog->pTaskLogBuffer = pVa;
3180:        portMemSet(pTaskLog->pTaskLogBuffer, 0, logVgpuSetupParams.bufSize);
3188:        libosLogFlags |= LIBOS_LOG_NVLOG_BUFFER_FLAG_PACKED_METADATA;
3191:            libosLogFlags |= LIBOS_LOG_NVLOG_BUFFER_FLAG_MERGED_NVLOG_BUFFER;
3194:            pTaskLog->pTaskLogBuffer,
3203:            LIBOS_LOG_NVLOG_BUFFER_VERSION,
3239:        RM_LIBOS_LOG_MEM *taskLogArr;
3245:    ct_assert(NV_ARRAY_ELEMENTS(logInitValues) <= LIBOS_LOG_MAX_LOGS);
3276:        LOG_VGPU_SETUP_PARAMS logVgpuSetupParams = {gfid, pInfo->memory_id, pInfo->prefix, pInfo->elf_section_name,
3280:        nvStatus = _setupLogBufferVgpu(
3300:    LOG_VGPU_SETUP_PARAMS logVgpuSetupParams = {gfid, NV_FIRMWARE_KERNEL_LOG_MEMORY_ID, NV_FIRMWARE_KERNEL_LOG_PREFIX,
3304:    nvStatus = _setupLogBufferVgpu(
3408:        RM_LIBOS_LOG_MEM *pLog = &pKernelGsp->rmLibosLogMem[idx];
3411:        if (pLog->pTaskLogBuffer != NULL)
3415:                         (void *)pLog->pTaskLogBuffer,
3417:            pLog->pTaskLogBuffer = NULL;
3437:_setupLogBufferBaremetal
3452:    RM_LIBOS_LOG_MEM *pLog = &pKernelGsp->rmLibosLogMem[idx];
3478:    pLog->pTaskLogBuffer = pVa;
3480:    portMemSet(pLog->pTaskLogBuffer, 0, memdescGetSize(pLog->pTaskLogDescriptor));
3483:    pLog->pTaskLogBuffer[1] = memdescGetPhysAddr(pLog->pTaskLogDescriptor, AT_GPU, 0);
3487:    NvU32 libosLogDecodeFlags = (bEnableNvlog ? 0 : LIBOS_LOG_DECODE_LOG_FLAG_NVLOG_DISABLED);
3488:    NvU32 libosLogFlags = LIBOS_LOG_NVLOG_BUFFER_FLAG_PACKED_METADATA;
3493:        pLog->pTaskLogBuffer,
3502:        LIBOS_LOG_NVLOG_BUFFER_VERSION,
3525:    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_INIT, &taskInitLogSize) != NV_OK)
3527:        taskInitLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_INIT_DEFAULT;
3529:    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_INTR, &taskIntrLogSize) != NV_OK)
3531:        taskIntrLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_INTR_DEFAULT;
3533:    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_RM, &taskRmLogSize) != NV_OK)
3535:        taskRmLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_RM_DEFAULT;
3537:    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_MNOC, &taskMnocLogSize) != NV_OK)
3539:        taskMnocLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_MNOC_DEFAULT;
3558:    ct_assert(NV_ARRAY_ELEMENTS(logInitValues) <= LIBOS_LOG_MAX_LOGS);
3587:        nvStatus = _setupLogBufferBaremetal(
3611:            nvStatus = _setupLogBufferBaremetal(
3615:                    NV_FIRMWARE_KERNEL_LOG_MEMORY_ID,
3616:                    NV_FIRMWARE_KERNEL_LOG_PREFIX,
3967:    NV_ERROR_LOG_DATA(pGpu, 0, "******************************RM DUMP REPORT******************************\n");
3982:        NV_ERROR_LOG_DATA(pGpu, 0, "    DPC QUEUE: \n");
3989:                NV_ERROR_LOG_DATA(pGpu, 0, "DPC QUEUE[%02u]: [%u]: %016llx [%u] %016llx [%u] %016llx [%u] %016llx\n",
4015:        NV_ERROR_LOG_DATA(pGpu, 0, "    WORK ITEM QUEUE: \n");
4019:            NV_ERROR_LOG_DATA(pGpu, 0, "[%02u]: %016llx [%02u] %016llx [%02u] %016llx [%02u] %016llx\n", 
4029:    NV_ERROR_LOG_DATA(pGpu, 0, "DPC execution time: %llx\n", pRmStateMonitorBufferLayout->data.lastDpcExecutionTime);
4030:    NV_ERROR_LOG_DATA(pGpu, 0, "Total DPC execution time: %llx\n", pRmStateMonitorBufferLayout->data.totalDpcExecutionTime);
4031:    NV_ERROR_LOG_DATA(pGpu, 0, "Work items execution time: %llx\n", pRmStateMonitorBufferLayout->data.lastWorkItemsExecutionTime);
4032:    NV_ERROR_LOG_DATA(pGpu, 0, "Total work items execution time: %llx\n", pRmStateMonitorBufferLayout->data.totalWorkItemsExecutionTime);
4034:    NV_ERROR_LOG_DATA(pGpu, 0, "**************************************************************************\n");
6035:        pLibosInitArgs[idx].pa   = pKernelGsp->rmLibosLogMem[idx].pTaskLogBuffer[1];
6140:#if LIBOS_LOG_DECODE_ENABLE
6175:#else // LIBOS_LOG_DECODE_ENABLE
6196:#endif // LIBOS_LOG_DECODE_ENABLE

exec
/bin/bash -lc "grep -RnE 'gsp.*Log|LOGID|LOG[A-Z]+_ID' src/nvidia/src/gpu/gsp_boot_args.rs | head -80; grep -nE 'GSP_INIT_DONE|GSP_LOAD_EXEC|OS_ERROR_LOG|UCODE_LIBOS_PRINT' src/nvidia/src/gpu/gsp_rpc.rs; nl -ba src/nvidia/src/gpu/gsp_boot_r595/tests.rs | sed -n '193,228p;495,518p'; grep -Rin 'delay_us(' kernel-open/nvidia | head -60" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "find target/vm-gb202/root -name '*.ko'; cat target/vm-gb202/{module.sha256,qemu.rc}; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2022,2168p'; grep -Rn 'void nv_rs_.*delay\\|void nv_rs_.*stall' kernel-open/nvidia | head -60" in /mnt/6tb/nvdriver
 succeeded in 25ms:
4://! `kernel_gsp.c` `_kgspInitLibosLoggingStructures` / `_setupLogBufferBaremetal` /
14://! LibOS 3 the 64 KiB kernel log `LOGKRNL` (`kgspHasLibosKernelLogging_HAL` is true for
66:/// `logInitValues[]` in `_kgspInitLibosLoggingStructures` order, joined with
199:    pub const GSP_INIT_DONE: u32 = 0x1001;
204:    pub const OS_ERROR_LOG: u32 = 0x1006;
205:    pub const UCODE_LIBOS_PRINT: u32 = 0x100c;
216:    pub const GSP_LOAD_EXEC_GENERIC_BOOTLOADER: u32 = 0x1026;
217:    pub const GSP_LOAD_EXEC_HS_BINARY: u32 = 0x1027;
230:/// `GSP_INIT_DONE` -> `GET_GSP_STATIC_INFO` -> `GSP_INIT_POST_OBJGPU` -> `Ready`).
247:            Self::RegistrySent => None, // waiting for GSP_INIT_DONE event
259:            (Self::RegistrySent, event::GSP_INIT_DONE) => Some(Self::InitDoneReceived),
1654:        // GSP_INIT_DONE event arrives
1655:        phase = phase.advance(event::GSP_INIT_DONE).unwrap();
   193	        }
   194	    }
   195	
   196	    /// Queues a one-byte event whose RPC header carries `version` / `signature`.
   197	    fn inject_raw_header_event(&mut self, function: u32, version: u32, signature: u32) -> u32 {
   198	        let mut rpc = RpcHeader::request(function, 1, 0, 0);
   199	        rpc.header_version = version;
   200	        rpc.signature = signature;
   201	        self.elem.fill(0);
   202	        rpc.encode(&mut self.elem[RPC_OFF..PAYLOAD_OFF]).unwrap();
   203	        let shared = self.mem.clone();
   204	        let mut m = shared.borrow_mut();
   205	        self.q.send(&mut m[..], &mut self.elem).unwrap()
   206	    }
   207	
   208	    fn send_event(&mut self, mem: &mut [u8], function: u32, seq: u32, result: u32, payload: &[u8]) {
   209	        let mut rpc = RpcHeader::request(function, payload.len() as u32, seq, 0);
   210	        rpc.rpc_result = result;
   211	        rpc.rpc_result_private = result;
   212	        self.elem.fill(0);
   213	        rpc.encode(&mut self.elem[RPC_OFF..PAYLOAD_OFF]).unwrap();
   214	        self.elem[PAYLOAD_OFF..PAYLOAD_OFF + payload.len()].copy_from_slice(payload);
   215	        self.q.send(mem, &mut self.elem).unwrap();
   216	    }
   217	}
   218	
   219	struct Host {
   220	    /// Every read returns all ones (surprise removal / PRI error).
   221	    dead_bus: bool,
   222	    /// Every read returns this PRI error code.
   223	    pri_error: Option<u32>,
   224	    /// Halted, but LibOS never sets the "processor suspended" mailbox flag.
   225	    no_suspend_flag: bool,
   226	    regs: BTreeMap<u32, u32>,
   227	    writes: Vec<(u32, u32)>,
   228	    gsp: SimGsp,
   495	#[test]
   496	fn host_service_boot_events_fail_closed() {
   497	    for f in [
   498	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER,
   499	        event::GSP_LOAD_EXEC_HS_BINARY,
   500	    ] {
   501	        let mut r = rig(
   502	            GspFirmwareChipFamily::Tu10x,
   503	            0,
   504	            vec![(f, 0, 0), (event::GSP_INIT_DONE, 0, 0)],
   505	        );
   506	        assert_eq!(
   507	            boot(&mut r, &mut SimBootstrap::default()),
   508	            Err(NvStatus::NOT_SUPPORTED)
   509	        );
   510	    }
   511	}
   512	
   513	#[test]
   514	fn gsp_that_never_starts_times_out_linking() {
   515	    let mut r = rig(GspFirmwareChipFamily::Tu10x, u32::MAX, vec![]);
   516	    assert_eq!(
   517	        boot(&mut r, &mut SimBootstrap::default()),
   518	        Err(NvStatus(0x65))
grep: kernel-open/nvidia/libnv_rs_core.rlib: binary file matches

 succeeded in 106ms:
target/vm-gb202/root/nvidia_rs.ko
35e3961985247aef67679b713a43ef743347c65fa995466b10ecba8981f2310e
0
  2022	}
  2023	
  2024	fn status_errno(status: NvStatus) -> i32 {
  2025	    match status {
  2026	        NvStatus::OK => 0,
  2027	        NvStatus::NOT_SUPPORTED => -95,
  2028	        NvStatus::INVALID_ARGUMENT => -22,
  2029	        NvStatus(0x65) => -110, // ETIMEDOUT
  2030	        _ => -5,
  2031	    }
  2032	}
  2033	
  2034	/// Returns `true` when `boot_id` identifies a Turing–Blackwell GSP-RM architecture.
  2035	pub const fn is_gsp_rm_arch(boot_id: &BootId) -> bool {
  2036	    match boot_id.arch_family() {
  2037	        Some(family) => family.uses_gsp_rm(),
  2038	        None => false,
  2039	    }
  2040	}
  2041	
  2042	/// The R595 shared queue block, reached word by word (`read/write_shared_word`) and entry
  2043	/// by entry (`read/write_backing`): GSP writes other parts of the same coherent block
  2044	/// concurrently, so it is never copied wholesale.
  2045	struct DmaQueueMem<'a> {
  2046	    dma: &'a mut LinuxDma,
  2047	    /// The contiguous block, or `None` when the block is `pages`.
  2048	    buf: Option<&'a DmaBuffer>,
  2049	    pages: &'a [Option<DmaBuffer>],
  2050	    len: usize,
  2051	}
  2052	
  2053	impl DmaQueueMem<'_> {
  2054	    /// The buffer holding byte `off` and the offset inside it.
  2055	    fn at(&self, off: usize) -> Option<(&DmaBuffer, usize)> {
  2056	        match self.buf {
  2057	            Some(b) => Some((b, off)),
  2058	            None => Some((self.pages.get(off / 0x1000)?.as_ref()?, off % 0x1000)),
  2059	        }
  2060	    }
  2061	    /// Bytes from `off` to the end of its buffer.
  2062	    fn run(&self, off: usize) -> usize {
  2063	        match self.buf {
  2064	            Some(_) => self.len - off,
  2065	            None => 0x1000 - off % 0x1000,
  2066	        }
  2067	    }
  2068	}
  2069	
  2070	impl QueueMem for DmaQueueMem<'_> {
  2071	    fn len(&self) -> usize {
  2072	        self.len
  2073	    }
  2074	    fn rd32(&mut self, off: usize) -> Option<u32> {
  2075	        if off + 4 > self.len || off % 4 != 0 {
  2076	            return None;
  2077	        }
  2078	        let (b, o) = self.at(off)?;
  2079	        let (backing, mapping) = (b.backing, b.mapping);
  2080	        unsafe { self.dma.read_shared_word(&backing, &mapping, o as u64) }.ok()
  2081	    }
  2082	    fn wr32(&mut self, off: usize, v: u32) -> Option<()> {
  2083	        if off + 4 > self.len || off % 4 != 0 {
  2084	            return None;
  2085	        }
  2086	        let (b, o) = self.at(off)?;
  2087	        let (backing, mapping) = (b.backing, b.mapping);
  2088	        unsafe { self.dma.write_shared_word(&backing, &mapping, o as u64, v) }.ok()
  2089	    }
  2090	    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {
  2091	        if off + dst.len() > self.len {
  2092	            return None;
  2093	        }
  2094	        let mut done = 0;
  2095	        while done < dst.len() {
  2096	            let n = self.run(off + done).min(dst.len() - done);
  2097	            let (b, o) = self.at(off + done)?;
  2098	            let backing = b.backing;
  2099	            unsafe { self.dma.read_backing(&backing, o as u64, &mut dst[done..done + n]) }.ok()?;
  2100	            done += n;
  2101	        }
  2102	        Some(())
  2103	    }
  2104	    fn write(&mut self, off: usize, src: &[u8]) -> Option<()> {
  2105	        if off + src.len() > self.len {
  2106	            return None;
  2107	        }
  2108	        let mut done = 0;
  2109	        while done < src.len() {
  2110	            let n = self.run(off + done).min(src.len() - done);
  2111	            let (b, o) = self.at(off + done)?;
  2112	            let backing = b.backing;
  2113	            unsafe { self.dma.write_backing(&backing, o as u64, &src[done..done + n]) }.ok()?;
  2114	            done += n;
  2115	        }
  2116	        Some(())
  2117	    }
  2118	    fn fence(&mut self) {
  2119	        match self.buf {
  2120	            Some(b) => {
  2121	                let _ = self.dma.flush_backing(&b.backing);
  2122	            }
  2123	            // Every page: non-coherent ARM64 needs each one cleaned.
  2124	            None => {
  2125	                for b in self.pages.iter().flatten() {
  2126	                    let _ = self.dma.flush_backing(&b.backing);
  2127	                }
  2128	            }
  2129	        }
  2130	    }
  2131	}
  2132	
  2133	/// Register host for the R595 boot: no ring-copy hooks, the queues live in shared memory.
  2134	struct R595Host<'a> {
  2135	    regs: &'a mut LockedGpuRegisters,
  2136	    reg_save_area: [u32; 8],
  2137	}
  2138	
  2139	impl RegisterIo for R595Host<'_> {
  2140	    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
  2141	        self.regs.read32(offset)
  2142	    }
  2143	    fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
  2144	        self.regs.write32(offset, value)
  2145	    }
  2146	}
  2147	
  2148	impl SequencerHost for R595Host<'_> {
  2149	    fn delay_us(&mut self, us: u32) {
  2150	        unsafe { nv_rs_os_busy_us(us) };
  2151	    }
  2152	    fn store_reg(&mut self, index: u32, value: u32) -> Result<(), NvStatus> {
  2153	        let slot = self
  2154	            .reg_save_area
  2155	            .get_mut(index as usize)
  2156	            .ok_or(NvStatus::INVALID_ARGUMENT)?;
  2157	        *slot = value;
  2158	        Ok(())
  2159	    }
  2160	    fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
  2161	        Ok(())
  2162	    }
  2163	    fn now_us(&mut self) -> Option<u64> {
  2164	        Some(crate::clock::LinuxClock.monotonic_ns() / 1000)
  2165	    }
  2166	}
  2167	
  2168	/// Releases every buffer the R595 boot allocated, payloads included. Returns `false` if
kernel-open/nvidia/scheduling_adapter.c:14:void nv_rs_os_busy_ms(u32 ms) { mdelay(ms); }
kernel-open/nvidia/scheduling_adapter.c:15:void nv_rs_os_busy_us(u32 us) { udelay(us); }

exec
/bin/bash -lc "sha256sum target/vm-gb202/root/nvidia_rs.ko && nm -anC target/vm-gb202/root/nvidia_rs.ko | grep -E 'gsp_boot_r595|GspRpcQueue.*receive|RpcHeader.*decode' | head -65; grep -RnE 'read_shared_word|dma_read_word|dma_read_backing' kernel-open/nvidia/dma_adapter.c | head -80; cat target/vm-gb202/root/init | tail -60; grep -nE 'LIBOS_PRINT|LOAD_EXEC_HS_BINARY|GSP_INIT_DONE' tools/oracle_gsp_595.py | head -35" in /mnt/6tb/nvdriver
 succeeded in 0ms:
35e3961985247aef67679b713a43ef743347c65fa995466b10ecba8981f2310e  target/vm-gb202/root/nvidia_rs.ko
0000000000037f40 t nv_rs_core::gpu::gsp_boot_r595::fw_heap_sizes_595
0000000000054be0 t <nv_rs_core::gpu::gsp_msgq::GspRpcQueue>::receive::<nv_rs_kernel::gsp_bringup::DmaQueueMem>
0000000000096980 t nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595::<nv_rs_kernel::gsp_bringup::GspPciHost, nv_rs_kernel::gsp_bringup::DmaQueueMem>
0000000000096ae0 t nv_rs_core::gpu::gsp_boot_r595::issue_rpc_and_wait_r595::<nv_rs_kernel::gsp_bringup::GspPciHost, nv_rs_kernel::gsp_bringup::DmaQueueMem>
0000000000096bd0 t nv_rs_core::gpu::gsp_boot_r595::send_rpc_r595::<nv_rs_kernel::gsp_bringup::GspPciHost, nv_rs_kernel::gsp_bringup::DmaQueueMem>
0000000000096d40 t nv_rs_core::gpu::gsp_boot_r595::wait_reply_raw_r595::<nv_rs_kernel::gsp_bringup::GspPciHost, nv_rs_kernel::gsp_bringup::DmaQueueMem>
0000000000096f50 t nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595::<nv_rs_kernel::gsp_bringup::R595Host, nv_rs_kernel::gsp_bringup::DmaQueueMem>
00000000000970d0 t nv_rs_core::gpu::gsp_boot_r595::issue_rpc_and_wait_r595::<nv_rs_kernel::gsp_bringup::R595Host, nv_rs_kernel::gsp_bringup::DmaQueueMem>
0000000000097370 t nv_rs_core::gpu::gsp_boot_r595::send_rpc_r595::<nv_rs_kernel::gsp_bringup::R595Host, nv_rs_kernel::gsp_bringup::DmaQueueMem>
0000000000097510 t nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595::<nv_rs_kernel::gsp_bringup::R595Host, nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap, nv_rs_kernel::gsp_bringup::DmaQueueMem>
0000000000098940 t nv_rs_core::gpu::gsp_boot_r595::send_rpc_large_r595::<nv_rs_kernel::gsp_bringup::R595Host, nv_rs_kernel::gsp_bringup::DmaQueueMem>
0000000000098a60 t nv_rs_core::gpu::gsp_boot_r595::wait_for_rm_init_done_r595::<nv_rs_kernel::gsp_bringup::R595Host, nv_rs_kernel::gsp_bringup::DmaQueueMem>
0000000000098ce0 t nv_rs_core::gpu::gsp_boot_r595::init_done_event
0000000000098da0 t nv_rs_core::gpu::gsp_boot_r595::issue_rpc_and_wait_large_r595::<nv_rs_kernel::gsp_bringup::GspPciHost, nv_rs_kernel::gsp_bringup::DmaQueueMem>
0000000000098ed0 t nv_rs_core::gpu::gsp_boot_r595::prepare_r595_boot_memory_paged::<nv_rs_kernel::gsp_bringup::DmaQueueMem>
314:int nv_rs_dma_read_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
#!/bin/busybox sh
/bin/busybox --install -s /bin
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs devtmpfs /dev
echo GB202_R595_ATTEMPT_START level=1
verdict=FAIL
bdf=""
for d in /sys/bus/pci/devices/*; do
    [ "$(cat $d/vendor):$(cat $d/device)" = "0x10de:0x2bb1" ] && bdf=$(basename $d) && break
done
if [ -z "$bdf" ]; then
    echo GB202_R595_NO_GPU
elif insmod /nvidia_rs.ko pci_target=$bdf gsp_abi=595 runtime_engines=0 bringup=1; then
    node=/dev/nvidia-rs-$bdf
    i=0; while [ ! -e $node ] && [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done
    if [ -c $node ]; then
        # The single first-open; its result is reported, never retried.
        timeout 120 sh -c "exec 3<$node; exec 3<&-"; rc=$?; echo GB202_R595_OPEN_RC=$rc
        dmesg | grep "bringup note 4753" || true
        # PASS needs a clean open AND the exact stage-3 note for this BDF.
        # Literal match (-F): the BDF's dots are not wildcards.
        if [ $rc -eq 0 ] && dmesg | grep -qF "$bdf: bringup note 47530001 00000003"; then
            verdict=PASS
        fi
    else
        echo GB202_R595_NO_NODE
        dmesg | grep "bringup note 4753" || true
    fi
else
    echo GB202_R595_INSMOD_FAIL
fi
echo GB202_R595_ATTEMPT_$verdict
sync
poweroff -f

exec
/bin/bash -lc "nl -ba src/nvidia/generated/g_kernel_gsp_nvoc.c | sed -n '1534,1553p;1994,2015p'; grep -n -A3 'kgspWaitForProcessorSuspend_5baef9\\|kgspExecuteCoreResume_5baef9' src/nvidia/generated/g_kernel_gsp_nvoc.h | tail -12; nl -ba src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c | sed -n '510,557p'; nl -ba src/nvidia/src/kernel/gpu/fsp/kern_fsp.c | sed -n '697,774p'; grep -nE 'SWAP_RX|rxHdrOff' src/nvidia/src/libraries/msgq/msgq.c | tail -50" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
  1534	    }
  1535	
  1536	    // kgspWaitForProcessorSuspend -- halified (3 hals) body
  1537	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
  1538	    {
  1539	        pThis->__kgspWaitForProcessorSuspend__ = &kgspWaitForProcessorSuspend_5baef9;
  1540	    }
  1541	    else
  1542	    {
  1543	        if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
  1544	        {
  1545	            pThis->__kgspWaitForProcessorSuspend__ = &kgspWaitForProcessorSuspend_5baef9;
  1546	        }
  1547	        else
  1548	        {
  1549	            pThis->__kgspWaitForProcessorSuspend__ = &kgspWaitForProcessorSuspend_TU102;
  1550	        }
  1551	    }
  1552	
  1553	    // kgspPrepareSuspendResumeData -- halified (3 hals) body
  1994	
  1995	    // kgspExecuteCoreResume -- halified (3 hals) body
  1996	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
  1997	    {
  1998	        pThis->__kgspExecuteCoreResume__ = &kgspExecuteCoreResume_5baef9;
  1999	    }
  2000	    else
  2001	    {
  2002	        if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0xbdf0ffe0UL) ) ||
  2003	            ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003f9UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 | GH100 | GB100 | GB102 | GB10B | GB110 | GB112 | GB202 | GB203 | GB205 | GB206 | GB207 | GB20B | GB20C */ 
  2004	        {
  2005	            pThis->__kgspExecuteCoreResume__ = &kgspExecuteCoreResume_TU102;
  2006	        }
  2007	        // default
  2008	        else
  2009	        {
  2010	            pThis->__kgspExecuteCoreResume__ = &kgspExecuteCoreResume_5baef9;
  2011	        }
  2012	    }
  2013	} // End __nvoc_init_funcTable_KernelGsp_1 with approximately 261 basic block(s).
  2014	
  2015	// Vtable initialization 2/2
2026:static inline NV_STATUS kgspWaitForProcessorSuspend_5baef9(struct OBJGPU *pGpu, struct KernelGsp *pKernelGsp){
2027-    NV_ASSERT_OR_RETURN_PRECOMP(0, NV_ERR_NOT_SUPPORTED);
2028-}
2029-
--
2193:static inline NV_STATUS kgspExecuteCoreResume_5baef9(struct OBJGPU *pGpu, struct KernelGsp *pKernelGsp){
2194-    NV_ASSERT_OR_RETURN_PRECOMP(0, NV_ERR_NOT_SUPPORTED);
2195-}
2196-
   510	kfspProcessCommandResponse_GH100
   511	(
   512	    OBJGPU    *pGpu,
   513	    KernelFsp *pKernelFsp,
   514	    NvU8      *pBuffer,
   515	    NvU32      size
   516	)
   517	{
   518	    NVDM_PAYLOAD_COMMAND_RESPONSE *pCmdResponse;
   519	    NvU32 headerSize = sizeof(NvU8); // NVDM type
   520	    NV_STATUS status = NV_OK;
   521	
   522	    if (size < (headerSize + sizeof(NVDM_PAYLOAD_COMMAND_RESPONSE)))
   523	    {
   524	        NV_PRINTF(LEVEL_ERROR, "Expected FSP command response, but packet is not big enough for payload. Size: 0x%0x\n", size);
   525	        return NV_ERR_INVALID_DATA;
   526	    }
   527	
   528	    pCmdResponse = (NVDM_PAYLOAD_COMMAND_RESPONSE *)&(pBuffer[1]);
   529	    NV_PRINTF(LEVEL_INFO, "Received FSP command response. Task ID: 0x%0x Command type: 0x%0x Error code: 0x%0x\n",
   530	              pCmdResponse->taskId, pCmdResponse->commandNvdmType, pCmdResponse->errorCode);
   531	
   532	    status = kfspErrorCode2NvStatusMap_HAL(pGpu, pKernelFsp, pCmdResponse->errorCode);
   533	    if (status == NV_OK)
   534	    {
   535	        NV_PRINTF(LEVEL_INFO, "Last command was processed by FSP successfully!\n");
   536	    }
   537	    else if (status != NV_ERR_OBJECT_NOT_FOUND && status != NV_ERR_INVALID_ARGUMENT)
   538	    {
   539	        NV_PRINTF(LEVEL_ERROR, "FSP response reported error. Task ID: 0x%0x Command type: 0x%0x Error code: 0x%0x\n",
   540	                pCmdResponse->taskId, pCmdResponse->commandNvdmType, pCmdResponse->errorCode);
   541	        kfspDumpDebugState_HAL(pGpu, pKernelFsp);
   542	    }
   543	
   544	    return status;
   545	}
   546	
   547	/*!
   548	 * @brief Configure EMEMC for RM's queue in FSP EMEM
   549	 *
   550	 * @param[in] pGpu       OBJGPU pointer
   551	 * @param[in] pKernelFsp KernelFsp pointer
   552	 * @param[in] offset     Offset to write to EMEMC in DWORDS
   553	 * @param[in] bAincw     Flag to set auto-increment on writes
   554	 * @param[in] bAincr     Flag to set auto-increment on reads
   555	 *
   556	 * @return NV_OK
   557	 */
   697	kfspSendAndReadMessage_IMPL
   698	(
   699	    OBJGPU    *pGpu,
   700	    KernelFsp *pKernelFsp,
   701	    NvU8      *pPayload,
   702	    NvU32      size,
   703	    NvU32      nvdmType,
   704	    NvU8      *pResponsePayload,
   705	    NvU32      responseBufferSize
   706	)
   707	{
   708	    NV_STATUS status;
   709	
   710	    // If we are waiting for an async response, handle that first.
   711	    if (pKernelFsp->bBusy)
   712	    {
   713	        status = kfspWaitForResponse(pGpu, pKernelFsp);
   714	        if (status != NV_OK)
   715	        {
   716	            kfspExecuteAsyncRpcCallback(pKernelFsp, status);
   717	        }
   718	        else
   719	        {
   720	            kfspProcessAsyncResponse(pGpu, pKernelFsp);
   721	        }
   722	    }
   723	
   724	    status = kfspSendMessage(pGpu, pKernelFsp, pPayload, size, nvdmType);
   725	    if (status != NV_OK)
   726	    {
   727	        return status;
   728	    }
   729	
   730	    status = kfspPollForResponse(pGpu, pKernelFsp);
   731	    if (status != NV_OK)
   732	    {
   733	        return status;
   734	    }
   735	
   736	    return kfspReadMessage(pGpu, pKernelFsp, pResponsePayload, responseBufferSize);;
   737	}
   738	
   739	/*!
   740	 * @brief Send a MCTP message to FSP via EMEM, and read response asynchronously
   741	 *        afterwards
   742	 *
   743	 *
   744	 * Response payload buffer is optional if response fits in a single packet.
   745	 *
   746	 * @param[in] pGpu               OBJGPU pointer
   747	 * @param[in] pKernelFsp         KernelFsp pointer
   748	 * @param[in] pPayload           Pointer to message payload
   749	 * @param[in] size               Message payload size
   750	 * @param[in] nvdmType           NVDM type of message being sent
   751	 * @param[in] pResponsePayload   Buffer in which to return response payload
   752	 * @param[in] responseBufferSize Response payload buffer size
   753	 * @param[in] callback           Callback to call for this response
   754	 * @param[in] pCallbackArgs      Args to be passed to the callback
   755	 *
   756	 * @return NV_OK, or NV_ERR_*
   757	 */
   758	NV_STATUS
   759	kfspSendAndReadMessageAsync_IMPL
   760	(
   761	    OBJGPU           *pGpu,
   762	    KernelFsp        *pKernelFsp,
   763	    NvU8             *pPayload,
   764	    NvU32             size,
   765	    NvU32             nvdmType,
   766	    NvU8             *pResponsePayload,
   767	    NvU32             responseBufferSize,
   768	    AsyncRpcCallback  callback,
   769	    void             *pCallbackArgs
   770	)
   771	{
   772	    NV_STATUS status;
   773	
   774	    if (pKernelFsp->bBusy)
237:    pQueue->tx.rxHdrOff = NV_ALIGN_UP(sizeof(msgqTxHeader), 1 << hdrAlign);
238:    pQueue->tx.entryOff = NV_ALIGN_UP(pQueue->tx.rxHdrOff + sizeof(msgqRxHeader),
256:    pQueue->pOurRxHdr   = (msgqRxHeader*)((NvU8*)pBackingStore + pQueue->tx.rxHdrOff);
265:    pQueue->rxSwapped = (flags & MSGQ_FLAGS_SWAP_RX) &&
266:                        (pQueue->rx.flags & MSGQ_FLAGS_SWAP_RX);
401:    if ((pQueue->rx.rxHdrOff < sizeof(msgqTxHeader))                          ||
402:        (pQueue->rx.entryOff < pQueue->tx.rxHdrOff + sizeof(msgqRxHeader))    ||
408:    pQueue->pTheirRxHdr    = (msgqRxHeader*)((NvU8*)pBackingStore + pQueue->rx.rxHdrOff);
412:    pQueue->rxSwapped      = (pQueue->tx.flags & MSGQ_FLAGS_SWAP_RX) &&
413:                             (pQueue->rx.flags & MSGQ_FLAGS_SWAP_RX);

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/dma_adapter.c | sed -n '205,370p'; objdump -dr --start-address=0x98a60 --stop-address=0x98ce0 target/vm-gb202/root/nvidia_rs.ko | grep -E 'cmp|test|call|4350|3000' | cut -c1-190" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   205	    /* dma_alloc_coherent already established the actual mapping. */
   206	    dma_wmb(); /* Publish initialized coherent backing before handing out DMA identity. */
   207	    s->mapped = true;
   208	    *result = (struct nv_rs_dma_mapping){.token = s->token, .address = s->dma, .bytes = s->bytes};
   209	    mutex_unlock(&ctx->lock); return 0;
   210	}
   211	static int sync_range(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   212	                      const struct nv_rs_dma_mapping *mapping, u64 offset, u64 bytes,
   213	                      bool for_device)
   214	{
   215	    struct nv_rs_dma_slot *s;
   216	    u64 end;
   217	    if (!ctx || bytes == 0 || check_add_overflow(offset, bytes, &end)) return -EINVAL;
   218	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   219	    if (!s || !s->mapped || !mapping_matches(s, mapping) || end > s->bytes) {
   220	        mutex_unlock(&ctx->lock); return -EINVAL;
   221	    }
   222	    /* Coherent memory needs no streaming DMA sync, but ordering remains explicit.
   223	     * Neither barrier waits for GPU work; caller must retain in-flight pins. */
   224	    if (for_device) dma_wmb(); else dma_rmb();
   225	    mutex_unlock(&ctx->lock); return 0;
   226	}
   227	int nv_rs_dma_sync_device(struct nv_rs_dma_context *c, const struct nv_rs_dma_backing *b,
   228	                          const struct nv_rs_dma_mapping *m, u64 o, u64 n)
   229	{ return sync_range(c, b, m, o, n, true); }
   230	int nv_rs_dma_sync_cpu(struct nv_rs_dma_context *c, const struct nv_rs_dma_backing *b,
   231	                       const struct nv_rs_dma_mapping *m, u64 o, u64 n)
   232	{ return sync_range(c, b, m, o, n, false); }
   233	int nv_rs_dma_unmap(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   234	                    const struct nv_rs_dma_mapping *mapping)
   235	{
   236	    struct nv_rs_dma_slot *s;
   237	    if (!ctx) return -EINVAL;
   238	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   239	    if (!s || !s->mapped || !mapping_matches(s, mapping)) {
   240	        mutex_unlock(&ctx->lock); return -EINVAL;
   241	    }
   242	    /* Logical unmap only: coherent mapping exists until release. No GPU or IOMMU
   243	     * quiescence is implied. The owner must remove GPU PTEs and drain work first. */
   244	    s->mapped = false;
   245	    mutex_unlock(&ctx->lock); return 0;
   246	}
   247	int nv_rs_dma_release(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b)
   248	{
   249	    struct nv_rs_dma_slot *s;
   250	    if (!ctx) return -EINVAL;
   251	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   252	    if (!s || s->mapped) { mutex_unlock(&ctx->lock); return s ? -EBUSY : -EINVAL; }
   253	    dma_free_coherent(ctx->device, s->allocated, s->cpu, s->dma);
   254	    memset(s, 0, sizeof(*s)); mutex_unlock(&ctx->lock); return 0;
   255	}
   256	
   257	int nv_rs_dma_read(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   258	                    u64 offset, void *destination, u64 bytes)
   259	{
   260	    struct nv_rs_dma_slot *s;
   261	    u64 end;
   262	    if (!ctx || (!destination && bytes) || check_add_overflow(offset, bytes, &end))
   263	        return -EINVAL;
   264	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   265	    if (!s || end > s->bytes) { mutex_unlock(&ctx->lock); return -EINVAL; }
   266	    if (bytes) {
   267	#if defined(CONFIG_ARM64) && !defined(NV_RS_DMA_HOST_FIXTURE)
   268	        dma_sync_single_for_cpu(ctx->device, s->dma + offset, (size_t)bytes, DMA_FROM_DEVICE);
   269	#endif
   270	        dma_rmb();
   271	        memcpy(destination, (char *)s->cpu + offset, (size_t)bytes);
   272	    }
   273	    mutex_unlock(&ctx->lock); return 0;
   274	}
   275	int nv_rs_dma_write(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   276	                     u64 offset, const void *source, u64 bytes)
   277	{
   278	    struct nv_rs_dma_slot *s;
   279	    u64 end;
   280	    if (!ctx || (!source && bytes) || check_add_overflow(offset, bytes, &end))
   281	        return -EINVAL;
   282	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   283	    if (!s || end > s->bytes) { mutex_unlock(&ctx->lock); return -EINVAL; }
   284	    if (bytes) {
   285	        memcpy((char *)s->cpu + offset, source, (size_t)bytes);
   286	        dma_wmb();
   287	#if defined(CONFIG_ARM64) && !defined(NV_RS_DMA_HOST_FIXTURE)
   288	        dma_sync_single_for_device(ctx->device, s->dma + offset, (size_t)bytes, DMA_TO_DEVICE);
   289	#endif
   290	    }
   291	    mutex_unlock(&ctx->lock); return 0;
   292	}
   293	
   294	/* No implicit DMA ordering here: the owner must order valid/payload/GET using
   295	 * sync_cpu/sync_device at the protocol boundaries, not before header reads. */
   296	static int shared_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   297	                       const struct nv_rs_dma_mapping *mapping, u64 offset,
   298	                       u32 *value, bool write)
   299	{
   300	    struct nv_rs_dma_slot *s;
   301	    u64 end;
   302	    if (!ctx || !value || (offset & 3) || check_add_overflow(offset, 4ULL, &end))
   303	        return -EINVAL;
   304	    mutex_lock(&ctx->lock);
   305	    if (nv_rs_pci_is_removed(ctx->pci)) { mutex_unlock(&ctx->lock); return -ENODEV; }
   306	    s = lookup(ctx, b);
   307	    if (!s || !s->mapped || !mapping_matches(s, mapping) || end > s->bytes) {
   308	        mutex_unlock(&ctx->lock); return -EINVAL;
   309	    }
   310	    if (write) WRITE_ONCE(*(u32 *)((char *)s->cpu + offset), *value);
   311	    else *value = READ_ONCE(*(u32 *)((char *)s->cpu + offset));
   312	    mutex_unlock(&ctx->lock); return 0;
   313	}
   314	int nv_rs_dma_read_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   315	                        const struct nv_rs_dma_mapping *m, u64 offset, u32 *value)
   316	{ return shared_word(ctx, b, m, offset, value, false); }
   317	int nv_rs_dma_write_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   318	                         const struct nv_rs_dma_mapping *m, u64 offset, u32 value)
   319	{ return shared_word(ctx, b, m, offset, &value, true); }
   320	
   321	int nv_rs_dma_flush_sysmem(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b)
   322	{
   323	    struct nv_rs_dma_slot *s;
   324	    if (!ctx) return -EINVAL;
   325	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   326	    if (!s || !s->mapped) { mutex_unlock(&ctx->lock); return -EINVAL; }
   327	    /* Exact580 SYSTEM_MEMORY kbusFlushSingle path: full CPU fence, plus explicit
   328	     * cache clean on non-coherent ARM64 SBCs (e.g. RK3588). */
   329	    mb();
   330	#if defined(CONFIG_ARM64) && !defined(NV_RS_DMA_HOST_FIXTURE)
   331	    dma_sync_single_for_device(ctx->device, s->dma, (size_t)s->bytes, DMA_BIDIRECTIONAL);
   332	#endif
   333	    mutex_unlock(&ctx->lock); return 0;
   334	}
   98a96:	e8 00 00 00 00       	call   98a9b <_RINvNtNtCs4wok82BDgti_10nv_rs_core3gpu13gsp_boot_r59526wait_for_rm_init_done_r595NtNtCsasxyZCYDw83_12nv_rs_kernel11gsp_bringup8R595HostNtB1j_11
   98acc:	e8 00 00 00 00       	call   98ad1 <_RINvNtNtCs4wok82BDgti_10nv_rs_core3gpu13gsp_boot_r59526wait_for_rm_init_done_r595NtNtCsasxyZCYDw83_12nv_rs_kernel11gsp_bringup8R595HostNtB1j_11
   98ad5:	48 83 f8 02          	cmp    $0x2,%rax
   98adf:	83 f8 01             	cmp    $0x1,%eax
   98ae8:	41 81 7e 30 00 00 00 	cmpl   $0x3000000,0x30(%r14)
   98afb:	41 81 7e 34 56 52 50 	cmpl   $0x43505256,0x34(%r14)
   98b0d:	83 fa 1f             	cmp    $0x1f,%edx
   98b41:	48 b8 00 00 00 03 56 	movabs $0x4350525603000000,%rax
   98b5f:	e8 00 00 00 00       	call   98b64 <_RINvNtNtCs4wok82BDgti_10nv_rs_core3gpu13gsp_boot_r59526wait_for_rm_init_done_r595NtNtCsasxyZCYDw83_12nv_rs_kernel11gsp_bringup8R595HostNtB1j_11
   98b64:	80 7d ad ff          	cmpb   $0xff,-0x53(%rbp)
   98b6e:	e8 00 00 00 00       	call   98b73 <_RINvNtNtCs4wok82BDgti_10nv_rs_core3gpu13gsp_boot_r59526wait_for_rm_init_done_r595NtNtCsasxyZCYDw83_12nv_rs_kernel11gsp_bringup8R595HostNtB1j_11
   98b88:	4c 39 ea             	cmp    %r13,%rdx
   98ba0:	e8 00 00 00 00       	call   98ba5 <_RINvNtNtCs4wok82BDgti_10nv_rs_core3gpu13gsp_boot_r59526wait_for_rm_init_done_r595NtNtCsasxyZCYDw83_12nv_rs_kernel11gsp_bringup8R595HostNtB1j_11
   98bba:	4c 39 ea             	cmp    %r13,%rdx
   98bc4:	e8 00 00 00 00       	call   98bc9 <_RINvNtNtCs4wok82BDgti_10nv_rs_core3gpu13gsp_boot_r59526wait_for_rm_init_done_r595NtNtCsasxyZCYDw83_12nv_rs_kernel11gsp_bringup8R595HostNtB1j_11
   98bec:	e8 00 00 00 00       	call   98bf1 <_RINvNtNtCs4wok82BDgti_10nv_rs_core3gpu13gsp_boot_r59526wait_for_rm_init_done_r595NtNtCsasxyZCYDw83_12nv_rs_kernel11gsp_bringup8R595HostNtB1j_11
   98bf5:	48 83 f8 02          	cmp    $0x2,%rax
   98bff:	83 f8 01             	cmp    $0x1,%eax
   98c08:	41 81 7e 30 00 00 00 	cmpl   $0x3000000,0x30(%r14)
   98c1b:	41 81 7e 34 56 52 50 	cmpl   $0x43505256,0x34(%r14)
   98c29:	83 fa 20             	cmp    $0x20,%edx
   98c59:	48 b8 00 00 00 03 56 	movabs $0x4350525603000000,%rax
   98c77:	e8 00 00 00 00       	call   98c7c <_RINvNtNtCs4wok82BDgti_10nv_rs_core3gpu13gsp_boot_r59526wait_for_rm_init_done_r595NtNtCsasxyZCYDw83_12nv_rs_kernel11gsp_bringup8R595HostNtB1j_11
   98c7c:	80 7d ad ff          	cmpb   $0xff,-0x53(%rbp)

exec
/bin/bash -lc "grep -Rin '0x102[67]\\|GSP_LOAD_EXEC_HS_BINARY\\|GSP_LOAD_EXEC_GENERIC_BOOTLOADER\\|UCODE_LIBOS_PRINT\\|OS_ERROR_LOG' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc | head -65; grep -nE '0x|Option' src/nvidia/src/gpu/gsp_sysinfo_595.rs | tail -100; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '95,155p'; nl -ba src/nvidia/src/gpu/gsp_rpc.rs | sed -n '198,225p;323,350p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_global_enums.h:258:    E(OS_ERROR_LOG,                                           0x1006)
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_global_enums.h:264:    E(UCODE_LIBOS_PRINT,                                      0x100c)
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_global_enums.h:290:    E(GSP_LOAD_EXEC_GENERIC_BOOTLOADER,                       0x1026)
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_global_enums.h:291:    E(GSP_LOAD_EXEC_HS_BINARY,                                0x1027)
72:    pub b64b_bar0_supported: bool,                    // 0x7e
73:    pub mnoc_available: bool,                         // 0x7f
74:    pub chipset_l1ss_enable: u32,                     // 0x80
75:    pub upstream_l0s_unsupported: bool,               // 0x84
76:    pub upstream_l1_unsupported: bool,                // 0x85
77:    pub upstream_l1_por_supported: bool,              // 0x86
78:    pub upstream_l1_por_mobile_only: bool,            // 0x87
79:    pub system_has_mux: bool,                         // 0x88
80:    pub upstream_address_valid: u8,                   // 0x89
81:    pub fhb_bus_info: BusInfo,                        // 0x8a
82:    pub chipset_id_info: BusInfo,                     // 0x94
83:    pub hypervisor_type: u32,                         // 0x344
84:    pub virtual_config_bits: u16,                     // 0x348
85:    pub is_passthru: bool,                            // 0x34a
86:    pub sys_timer_offset_ns: u64,                     // 0x350
87:    pub vf_info: GspVfInfo,                           // 0x358
88:    pub is_primary: bool,                             // 0x380
89:    pub unix_hdmi_frl_compliance: bool,               // 0x381
90:    pub is_grid_build: bool,                          // 0x382
91:    pub pcie_link_cap: u32,                           // 0x384 pcieConfigReg.linkCap
92:    pub grid_build_csp: u32,                          // 0x388
93:    pub preserve_video_memory_allocations: bool,      // 0x38c
94:    pub tdr_event_supported: bool,                    // 0x38d
95:    pub feature_stretch_vblank_capable: bool,         // 0x38e
96:    pub enable_dynamic_granularity_page_arrays: bool, // 0x38f
97:    pub clock_boost_supported: bool,                  // 0x390
98:    pub host_page_size: u64,                          // 0x398
99:    pub is_cmc_based_hws: bool,                       // 0x3a0
100:    pub gsp_nocat_enabled: bool,                      // 0x3a1
101:    pub s0ix_support: bool,                           // 0x3a2
102:    pub window_channel_always_mapped: bool,           // 0x3a3
103:    pub pcie_power_control_value: u32,                // 0x3a4
104:    pub pcie_power_control_present: bool,             // 0x3a8
105:    pub pf0_device_control2_reg: u32,                 // 0x3ac
127:    /// Writes the whole 0x3b0-byte structure (padding and ACPI data zeroed). Returns the
129:    pub fn encode(&self, out: &mut [u8]) -> Option<usize> {
132:        w64(o, 0x00, self.gpu_phys_addr);
133:        w64(o, 0x08, self.gpu_phys_fb_addr);
134:        w64(o, 0x10, self.gpu_phys_inst_addr);
135:        w64(o, 0x18, self.gpu_phys_io_addr);
136:        w64(o, 0x20, self.nv_domain_bus_device_func);
137:        w64(o, 0x28, self.sim_access_buf_phys_addr);
138:        w64(o, 0x30, self.notify_op_shared_surface_phys_addr);
139:        w64(o, 0x38, self.pcie_atomics_op_mask);
140:        w64(o, 0x40, self.console_mem_size);
141:        w64(o, 0x48, self.max_user_va);
142:        w32(o, 0x50, self.pci_config_mirror_base);
143:        w32(o, 0x54, self.pci_config_mirror_size);
144:        w32(o, 0x58, self.pci_device_id);
145:        w32(o, 0x5c, self.pci_sub_device_id);
146:        w32(o, 0x60, self.pci_revision_id);
147:        w32(o, 0x64, self.pcie_atomics_cpl_device_cap_mask);
148:        o[0x68] = self.oor_arch;
149:        w64(o, 0x70, self.cl_pdb_properties);
150:        w32(o, 0x78, self.chipset);
151:        o[0x7c] = self.gpu_behind_bridge as u8;
152:        o[0x7d] = self.flr_supported as u8;
153:        o[0x7e] = self.b64b_bar0_supported as u8;
154:        o[0x7f] = self.mnoc_available as u8;
155:        w32(o, 0x80, self.chipset_l1ss_enable);
156:        o[0x84] = self.upstream_l0s_unsupported as u8;
157:        o[0x85] = self.upstream_l1_unsupported as u8;
158:        o[0x86] = self.upstream_l1_por_supported as u8;
159:        o[0x87] = self.upstream_l1_por_mobile_only as u8;
160:        o[0x88] = self.system_has_mux as u8;
161:        o[0x89] = self.upstream_address_valid;
162:        bus_info(o, 0x8a, &self.fhb_bus_info);
163:        bus_info(o, 0x94, &self.chipset_id_info);
164:        w32(o, 0x344, self.hypervisor_type);
165:        w16(o, 0x348, self.virtual_config_bits);
166:        o[0x34a] = self.is_passthru as u8;
167:        w64(o, 0x350, self.sys_timer_offset_ns);
169:        w32(o, 0x358, vf.total_vfs);
170:        w32(o, 0x35c, vf.first_vf_offset);
171:        w64(o, 0x360, vf.first_vf_bar0);
172:        w64(o, 0x368, vf.first_vf_bar1);
173:        w64(o, 0x370, vf.first_vf_bar2);
174:        o[0x378] = vf.b64bit_bar0 as u8;
175:        o[0x379] = vf.b64bit_bar1 as u8;
176:        o[0x37a] = vf.b64bit_bar2 as u8;
177:        o[0x380] = self.is_primary as u8;
178:        o[0x381] = self.unix_hdmi_frl_compliance as u8;
179:        o[0x382] = self.is_grid_build as u8;
180:        w32(o, 0x384, self.pcie_link_cap);
181:        w32(o, 0x388, self.grid_build_csp);
182:        o[0x38c] = self.preserve_video_memory_allocations as u8;
183:        o[0x38d] = self.tdr_event_supported as u8;
184:        o[0x38e] = self.feature_stretch_vblank_capable as u8;
185:        o[0x38f] = self.enable_dynamic_granularity_page_arrays as u8;
186:        o[0x390] = self.clock_boost_supported as u8;
187:        w64(o, 0x398, self.host_page_size);
188:        o[0x3a0] = self.is_cmc_based_hws as u8;
189:        o[0x3a1] = self.gsp_nocat_enabled as u8;
190:        o[0x3a2] = self.s0ix_support as u8;
191:        o[0x3a3] = self.window_channel_always_mapped as u8;
192:        w32(o, 0x3a4, self.pcie_power_control_value);
193:        o[0x3a8] = self.pcie_power_control_present as u8;
194:        w32(o, 0x3ac, self.pf0_device_control2_reg);
260:                h.bar0 + 0x70_0000
289:pub const CLOCK_BOOST_SUPPORTED_OFFSET: usize = 0x390;
    95	/// [`prepare_r595_boot_memory`] for a queue block whose pages are not contiguous
    96	/// (`GspMsgQueuesInit` allows a non-contiguous `pQueueMemDesc`): `page_pa(i)` is the bus
    97	/// address of page `i`, and `dma.queue_block` must equal `page_pa(0)`.
    98	#[inline(never)]
    99	#[allow(clippy::too_many_arguments)]
   100	pub fn prepare_r595_boot_memory_paged(
   101	    family: GspFirmwareChipFamily,
   102	    layout: &SharedQueueLayout,
   103	    dma: &R595BootDma,
   104	    gpu_instance: u32,
   105	    queue: &mut (impl QueueMem + ?Sized),
   106	    libos_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
   107	    rmargs_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
   108	    q: &mut GspRpcQueue,
   109	    page_pa: &dyn Fn(u64) -> u64,
   110	) -> Result<(), NvStatus> {
   111	    let v = LibosVersion::for_family(family).ok_or(NvStatus::NOT_SUPPORTED)?;
   112	    if page_pa(0) != dma.queue_block {
   113	        return Err(NvStatus::INVALID_ARGUMENT);
   114	    }
   115	    if (queue.len() as u64) < layout.total_bytes() {
   116	        return Err(NvStatus::INVALID_ARGUMENT);
   117	    }
   118	    // Page table: one bus address per 4 KiB page, `pageTableEntryCount` entries.
   119	    for i in 0..u64::from(layout.page_table_entry_count) {
   120	        let pa = page_pa(i);
   121	        queue
   122	            .write((i * 8) as usize, &pa.to_le_bytes())
   123	            .ok_or(NvStatus::INVALID_ARGUMENT)?;
   124	    }
   125	    q.reset();
   126	    q.msgq
   127	        .tx_create(
   128	            queue,
   129	            layout.cmdq_offset() as usize,
   130	            layout.cmdq_size as u32,
   131	            QUEUE_ELEMENT_SIZE_MIN as u32,
   132	            QUEUE_HEADER_ALIGN_LOG2,
   133	            QUEUE_ELEMENT_ALIGN_LOG2,
   134	            MSGQ_FLAGS_SWAP_RX,
   135	        )
   136	        .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
   137	    zero_bytes_novec(rmargs_page);
   138	    // `gpu_instance` is RM's enumeration index (`pGpu->gpuInstance`), 0 for the first GPU.
   139	    let args = GspArgumentsCached595::normal_boot(
   140	        layout,
   141	        dma.queue_block,
   142	        gpu_instance,
   143	        dma.state_monitor,
   144	    )
   145	    .encode();
   146	    copy_bytes_novec(rmargs_page, &args);
   147	    write_init_args(
   148	        libos_page,
   149	        v,
   150	        |i| dma.logs.get(i).copied().unwrap_or(0),
   151	        dma.rmargs,
   152	    );
   153	    Ok(())
   154	}
   155	
   198	    pub const FIRST_EVENT: u32 = 0x1000;
   199	    pub const GSP_INIT_DONE: u32 = 0x1001;
   200	    pub const GSP_RUN_CPU_SEQUENCER: u32 = 0x1002;
   201	    pub const POST_EVENT: u32 = 0x1003;
   202	    pub const RC_TRIGGERED: u32 = 0x1004;
   203	    pub const MMU_FAULT_QUEUED: u32 = 0x1005;
   204	    pub const OS_ERROR_LOG: u32 = 0x1006;
   205	    pub const UCODE_LIBOS_PRINT: u32 = 0x100c;
   206	    pub const PFM_REQ_HNDLR_STATE_SYNC_CALLBACK: u32 = 0x101a;
   207	    pub const GSP_LOCKDOWN_NOTICE: u32 = 0x101c;
   208	    pub const GSP_POST_NOCAT_RECORD: u32 = 0x1020;
   209	    pub const FECS_ERROR: u32 = 0x1021;
   210	    pub const RECOVERY_ACTION: u32 = 0x1022;
   211	    pub const TRIGGER_BUGCHECK: u32 = 0x1023;
   212	    pub const NUM_EVENTS: u32 = 0x1024;
   213	    // 620.70.06 additions (`rpc_global_enums.h`):
   214	    pub const BIND_BAR2: u32 = 0x1024;
   215	    pub const FORCED_DRIVER_SHUTDOWN: u32 = 0x1025;
   216	    pub const GSP_LOAD_EXEC_GENERIC_BOOTLOADER: u32 = 0x1026;
   217	    pub const GSP_LOAD_EXEC_HS_BINARY: u32 = 0x1027;
   218	    pub const UPDATE_GRID_DISPLAYLESS_PARAMS: u32 = 0x1028;
   219	    pub const PMU_HALTED: u32 = 0x1029;
   220	    pub const ECC_POSSIBLE_ERR_FAST_PATH: u32 = 0x102a;
   221	    pub const NVLINK_TRAFFIC_QUIESCE_NOTIFY: u32 = 0x102b;
   222	    pub const GPU_GFM_STATE_CHANGE: u32 = 0x102c;
   223	    pub const NVLINK_ABM_FABRIC_HEALTH_MASK_UPDATE: u32 = 0x102d;
   224	    pub const NUM_EVENTS_620: u32 = 0x102e;
   225	    /// 595.99.02 ends after `PMU_HALTED` (`0x1029`).
   323	            return Err(Error::BufferTooSmall);
   324	        }
   325	        let rd =
   326	            |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
   327	        let hdr = Self {
   328	            header_version: rd(0),
   329	            signature: rd(4),
   330	            length: rd(8),
   331	            function: rd(12),
   332	            rpc_result: rd(16),
   333	            rpc_result_private: rd(20),
   334	            sequence: rd(24),
   335	            cpu_rm_gfid: rd(28),
   336	        };
   337	        if hdr.header_version != RPC_HEADER_VERSION {
   338	            return Err(Error::BadVersion);
   339	        }
   340	        if hdr.signature != RPC_SIGNATURE {
   341	            return Err(Error::BadSignature);
   342	        }
   343	        if (hdr.length as usize) < RPC_HEADER_BYTES {
   344	            return Err(Error::BadLength);
   345	        }
   346	        Ok(hdr)
   347	    }
   348	
   349	    pub const fn status(&self) -> NvStatus {
   350	        NvStatus(self.rpc_result)

codex
The archived module confirms that attempt 1 enforced both RPC header constants. I also found that every status-queue link rejection is retried, which rules out the report’s proposed fast link error. I’m checking what the new snapshot would preserve in each remaining case.
exec
/bin/bash -lc "nm -anC target/vm-gb202/root/nvidia_rs.ko | grep -E 'boot_gsp_rm_r595|init_done_event|nv_rs_open' | head -30; objdump -d --start-address=0x54be0 --stop-address=0x55200 target/vm-gb202/root/nvidia_rs.ko | grep -E '0x28\\(|0xfff|0x102f|shr.*0xc|0x25,|0x38\\(' | cut -c1-140 | head -35; grep -n 'STATUS_QUEUE\\|CMD_QUEUE\\|QUEUE_ELEMENT_\\|QUEUE_.*BYTES' src/nvidia/src/gpu/gsp_queues.rs | head -65" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_rpc.rs | sed -n '290,310p'; nl -ba src/nvidia/src/gpu/gsp_sysinfo_595.rs | sed -n '225,287p'; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '455,477p'; grep -nE 'healthy|health|fn.*[Dd]eadline' src/nvidia/src/gpu/gsp_boot_r595.rs; grep -nE 'NOTE_GSP_(STATIC|STAGE)|NOTE_GB20X' src/nvidia/kernel/gsp_bringup.rs | head -18; nl -ba reports/blackwell-gb202-r595-attempt-1-analysis.md | sed -n '24,56p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
00000000000006d0 t __pfx_nv_rs_open
00000000000006e0 t nv_rs_open
0000000000098ce0 t nv_rs_core::gpu::gsp_boot_r595::init_done_event
00000000000e04f0 t nv_rs_kernel::gsp_bringup::boot_gsp_rm_r595
00000000000e8d90 t nv_rs_kernel::gsp_bringup::boot_gsp_rm_r595::{closure#5}
00000000000e8f20 t nv_rs_kernel::gsp_bringup::boot_gsp_rm_r595::{closure#6}
00000000000e9bd0 t nv_rs_kernel::gsp_bringup::boot_gsp_rm_r595::{closure#6}::{closure#3}
   54c01:	bb ff ff ff ff       	mov    $0xffffffff,%ebx
   54d3d:	8b 4f 28             	mov    0x28(%rdi),%ecx
   54d43:	83 f8 f0             	cmp    $0xfffffff0,%eax
   54d4c:	44 8b 77 38          	mov    0x38(%rdi),%r14d
   54d50:	49 8d 9e 2f 10 00 00 	lea    0x102f(%r14),%rbx
   54d57:	48 c1 eb 0c          	shr    $0xc,%rbx
   54e7c:	44 8b 77 38          	mov    0x38(%rdi),%r14d
   54e80:	41 bd 25 00 00 00    	mov    $0x25,%r13d
   54ef6:	48 83 e6 f8          	and    $0xfffffffffffffff8,%rsi
   54f13:	48 33 4a 28          	xor    0x28(%rdx),%rcx
   54f1b:	48 33 4a 38          	xor    0x38(%rdx),%rcx
   54f23:	48 83 c6 f8          	add    $0xfffffffffffffff8,%rsi
   54f76:	41 83 ff ff          	cmp    $0xffffffff,%r15d
   54fc9:	c7 40 08 25 00 00 00 	movl   $0x25,0x8(%rax)
   54feb:	b9 ff ff 00 00       	mov    $0xffff,%ecx
   5501c:	b9 ff ff 00 00       	mov    $0xffff,%ecx
   55044:	b9 ff ff 00 00       	mov    $0xffff,%ecx
   550c2:	48 89 75 c8          	mov    %rsi,-0x38(%rbp)
   55105:	48 8b 75 c8          	mov    -0x38(%rbp),%rsi
   55137:	48 89 75 c8          	mov    %rsi,-0x38(%rbp)
   5514f:	48 8b 7d c8          	mov    -0x38(%rbp),%rdi
   551dc:	83 f8 ff             	cmp    $0xffffffff,%eax
   551fc:	83 f8 ff             	cmp    $0xffffffff,%eax
26:pub const QUEUE_ELEMENT_HDR_SIZE: u64 = 0x30;
28:pub const QUEUE_ELEMENT_SIZE_MIN: u64 = RM_PAGE_SIZE;
30:pub const QUEUE_ELEMENT_SIZE_MAX: u64 = RM_PAGE_SIZE * 16;
34:pub const QUEUE_ELEMENT_ALIGN_LOG2: u32 = 12;
210:            QUEUE_ELEMENT_SIZE_MIN as u32,
212:            QUEUE_ELEMENT_ALIGN_LOG2,
295:        put(0x20, &QUEUE_ELEMENT_HDR_SIZE.to_le_bytes());
296:        put(0x28, &QUEUE_ELEMENT_SIZE_MIN.to_le_bytes());
297:        put(0x30, &QUEUE_ELEMENT_SIZE_MAX.to_le_bytes());
299:        put(0x3c, &(QUEUE_ELEMENT_ALIGN_LOG2).to_le_bytes());

 succeeded in 0ms:
   290	
   291	impl RpcHeader {
   292	    /// Constructs a new outbound RPC header matching `_nv054965rm`.
   293	    pub const fn request(function: u32, payload_bytes: u32, sequence: u32, gfid: u32) -> Self {
   294	        Self {
   295	            header_version: RPC_HEADER_VERSION,
   296	            signature: RPC_SIGNATURE,
   297	            length: payload_bytes.saturating_add(RPC_HEADER_BYTES as u32),
   298	            function,
   299	            rpc_result: RPC_RESULT_SENTINEL,
   300	            rpc_result_private: RPC_RESULT_SENTINEL,
   301	            sequence,
   302	            cpu_rm_gfid: gfid,
   303	        }
   304	    }
   305	
   306	    pub fn encode(&self, out: &mut [u8]) -> Result<(), Error> {
   307	        if out.len() < RPC_HEADER_BYTES {
   308	            return Err(Error::BufferTooSmall);
   309	        }
   310	        out[0..4].copy_from_slice(&self.header_version.to_le_bytes());
   225	    pub flr_supported: bool,
   226	    /// The VGA/boot device (`PDB_PROP_GPU_PRIMARY_DEVICE`).
   227	    pub is_primary: bool,
   228	    /// Running as a KVM guest with the GPU passed through (`bIsPassthru`, KVM type).
   229	    pub kvm_passthrough_guest: bool,
   230	    /// `TASK_SIZE` (`os_get_max_user_va`) and `PAGE_SIZE`.
   231	    pub max_user_va: u64,
   232	    pub host_page_size: u64,
   233	    /// `NVreg_PreserveVideoMemoryAllocations != 0` resolved by the caller.
   234	    pub preserve_video_memory_allocations: bool,
   235	}
   236	
   237	/// `OOR_ARCH_X86_64` (`g_gpu_nvoc.h`).
   238	pub const OOR_ARCH_X86_64: u8 = 0;
   239	/// `HYPERVISOR_TYPE` (`nv-hypervisor.h`).
   240	pub const OS_HYPERVISOR_KVM: u32 = 3;
   241	pub const OS_HYPERVISOR_UNKNOWN: u32 = 4;
   242	
   243	impl GspSystemInfo595 {
   244	    /// `_kgspPrepareSystemInfo` for an x86-64 Linux host, from what the host can read
   245	    /// directly. Left at zero, unlike stock, because they need RM's chipset/BIF/ACPI
   246	    /// tables: `clPdbProperties` beyond `PCIE_CONFIG_ACCESSIBLE`, `Chipset`, `FHBBusInfo`,
   247	    /// `chipsetIDInfo`, `chipsetL1ssEnable`, the upstream-port ASPM flags,
   248	    /// `pcieAtomicsOpMask`/`CplDeviceCapMask`, `pciePowerControl*`, `acpiMethodData`,
   249	    /// `consoleMemSize`, `sysTimerOffsetNs`, `bEnableDynamicGranularityPageArrays`,
   250	    /// `bTdrEventSupported`. Blackwell has no PCI config mirror (`kbifGetPciConfigSpacePriMirror`
   251	    /// returns `NV_ERR_NO_SUCH_DOMAIN`), SR-IOV and simulation are off.
   252	    pub fn for_host(h: &HostPciInfo) -> Self {
   253	        Self {
   254	            gpu_phys_addr: h.bar0,
   255	            gpu_phys_fb_addr: h.bar1,
   256	            // gpumgrAttachGpu: no IMEM BAR → the BAR0 PRAMIN window.
   257	            gpu_phys_inst_addr: if h.bar2 != 0 {
   258	                h.bar2
   259	            } else {
   260	                h.bar0 + 0x70_0000
   261	            },
   262	            nv_domain_bus_device_func: encode_domain_bus_device(h.domain, h.bus, h.slot),
   263	            max_user_va: h.max_user_va,
   264	            pci_device_id: (u32::from(h.device_id) << 16) | u32::from(h.vendor_id),
   265	            pci_sub_device_id: (u32::from(h.subsystem_id) << 16) | u32::from(h.subsystem_vendor_id),
   266	            pci_revision_id: h.revision_id.into(),
   267	            oor_arch: OOR_ARCH_X86_64,
   268	            cl_pdb_properties: 1 << cl_pdb::PCIE_CONFIG_ACCESSIBLE,
   269	            flr_supported: h.flr_supported,
   270	            b64b_bar0_supported: h.bar0_is_64bit,
   271	            hypervisor_type: if h.kvm_passthrough_guest {
   272	                OS_HYPERVISOR_KVM
   273	            } else {
   274	                OS_HYPERVISOR_UNKNOWN
   275	            },
   276	            is_passthru: h.kvm_passthrough_guest,
   277	            is_primary: h.is_primary,
   278	            pcie_link_cap: h.link_cap,
   279	            preserve_video_memory_allocations: h.preserve_video_memory_allocations,
   280	            host_page_size: h.host_page_size,
   281	            pf0_device_control2_reg: h.device_control2,
   282	            ..Self::default()
   283	        }
   284	    }
   285	}
   286	
   287	/// Byte offset of `bClockBoostSupported`, for setting it after the FSP capability query
   455	        }
   456	        event::PFM_REQ_HNDLR_STATE_SYNC_CALLBACK => {
   457	            done.pfm_state_sync_events = done.pfm_state_sync_events.saturating_add(1);
   458	        }
   459	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   460	            return Some(Err(NvStatus::NOT_SUPPORTED));
   461	        }
   462	        event::GSP_POST_NOCAT_RECORD => {
   463	            done.nocat_records_seen = done.nocat_records_seen.saturating_add(1);
   464	        }
   465	        f if is_fatal_event(f) => {
   466	            done.reset_required_events = done.reset_required_events.saturating_add(1);
   467	        }
   468	        _ => done.other_events = done.other_events.saturating_add(1),
   469	    }
   470	    None
   471	}
   472	
   473	/// `NV_PFALCON_FALCON_MAILBOX0` of GSP and the LibOS "processor suspended" flag
   474	/// (`INTERRUPT_PROCESSOR_SUSPENDED_VALUE`, `kernel_gsp_tu102.c`).
   475	const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
   476	const PROCESSOR_SUSPENDED: u32 = 0x8000_0000;
   477	/// GSP `NV_PRISCV_RISCV_CPUCTL` and its `HALTED` bit (4:4, ampere `dev_riscv_pri.h`).
77:const NOTE_GSP_STAGE: u32 = 0x4753_0001;
84:const NOTE_GSP_STATIC_INFO: u32 = 0x4753_0020;
86:const NOTE_GB20X_DIAG: u32 = 0x4753_0010;
2441:        unsafe { nv_rs_bringup_note(pci, NOTE_GB20X_DIAG + i as u32, *v) };
2644:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
2732:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
2748:                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
2749:                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
2751:            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
2755:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
2780:            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
2909:        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
3058:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
3079:            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
    24	| 4.4465 | `47530005 dead0001` | teardown chose **Park**: COT was sent and HALTED was not observed. The open returned -EIO |
    25	
    26	These notes are absent: `4753001x` (GB20x diagnostics), `4753002x` (static info) and `47530005 dead0002` (clock-boost disable failure).
    27	
    28	## What this proves about the failure point
    29	
    30	1. **COT was sent.** `dead0001` is only emitted when `r595_teardown(cot_sent = true, halted = false, …)` returns Park.
    31	2. **FSP accepted the COT, and no diagnosed FSP/FMC stage failed.** Every staged failure records a `Gb20xStage` and prints `47530010..17`:
    32	   - SigningMaterial, SecureBoot, ClockBoost, Cot (FSP response), TargetMask timeout
    33	   - Lockdown timeout, FmcError, Mailbox, RiscvInactive
    34	
    35	   None of those notes appeared.
    36	3. **The post-INIT_DONE RPCs never ran.** Both `SET_GUEST_SYSTEM_INFO` and `GET_GSP_STATIC_INFO` print `4753002x` whether they succeed or fail. So `execute_gsp_boot_r595` itself returned an error, or a `?` before it did.
    37	4. **The error was fast, not a timeout.** Only 0.81 s passes from stage 2 to teardown, and that includes the FSP COT exchange. Every timeout on this path is longer:
    38	
    39	   | wait | budget |
    40	   |---|---|
    41	   | target mask | 4 s |
    42	   | lockdown | 4 s |
    43	   | RPC send (queue full) | 1 s |
    44	   | status-queue link | 4 s |
    45	   | INIT_DONE | 6 s (wall-clock deadline) |
    46	
    47	   An expired wait in the FSP stages would also have printed a diagnostic note. So this was an immediate error.
    48	
    49	### Remaining candidates
    50	
    51	Each is an error returned through `?` without a diagnostic note, after the COT was accepted:
    52	
    53	| # | Site | Fast error it can return |
    54	|---|---|---|
    55	| A | `wait_for_rm_init_done_r595`: `recv_rpc_r595` | Malformed or mismatched message-queue element (header, checksum, size or version disagreement between our 595 msgq layout and what GSP-RM wrote) |
    56	| B | `init_done_event` | `GSP_INIT_DONE` carrying a nonzero `rpc_result` (GSP-RM init failed and reported it), or `GSP_LOAD_EXEC_*` (→ NOT_SUPPORTED), or a short INIT_DONE payload (→ INVALID_DATA) |

exec
/bin/bash -lc "grep -RnE 'RPC_MESSAGE_HEADER_VERSION|RPC_MESSAGE_SIGNATURE|NV_VGPU_MSG_SIGNATURE|header_version[[:space:]]*=|signature[[:space:]]*=.*RPC' src/nvidia/{inc/kernel/vgpu,src/kernel/gpu/gsp,src/kernel/vgpu,generated/g_rpc-message-header.h} | head -80; grep -RnE 'rpcGspSetSystemInfo_v|rpcSetRegistry_v|kgspSendInitRpcs_IMPL|_kgspPrepareSystemInfo' src/nvidia/src | head -60; nl -ba src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c | sed -n '71,90p;763,802p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/inc/kernel/vgpu/rpc_headers.h:61:#define NV_VGPU_MSG_SIGNATURE_VALID                             0x43505256 /* RW--V */
src/nvidia/src/kernel/vgpu/rpc.c:10769:NV_STATUS rpcGspSetSystemInfo_v17_00
src/nvidia/src/kernel/vgpu/rpc.c:10814:NV_STATUS rpcSetRegistry_v17_00
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4386:_kgspPrepareSystemInfo
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4599:kgspSendInitRpcs_IMPL
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4975:    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, _kgspPrepareSystemInfo(pGpu, pKernelGsp), done);
    71	    NvU32 regStatusQueueSize;
    72	
    73	    pRmQueueInfo->queueElementHdrSize = NV_OFFSETOF(GSP_MSG_QUEUE_ELEMENT, rpc);
    74	    pRmQueueInfo->queueElementSizeMin = RM_PAGE_SIZE;
    75	    pRmQueueInfo->queueElementSizeMax = RM_PAGE_SIZE * 16;
    76	    pRmQueueInfo->queueHeaderAlign    = 4;
    77	    pRmQueueInfo->queueElementAlign   = RM_PAGE_SHIFT;
    78	
    79	    // RmQueue sizes
    80	    if (IS_SILICON(pGpu))
    81	    {
    82	        pRmQueueInfo->commandQueueSize = defaultCommandQueueSize;
    83	    }
    84	    else
    85	    {
    86	        //
    87	        // Pre-silicon platforms need a large command queue in order to send
    88	        // the VBIOS image via RPC.
    89	        //
    90	        pRmQueueInfo->commandQueueSize = defaultCommandQueueSize * 6;
   763	            // Do not re-try if decryption failed. Decryption failure is considered fatal.
   764	            NV_PRINTF(LEVEL_ERROR, "Fatal error detected in RPC decrypt: 0x%x!\n", nvStatus);
   765	            confComputeSetErrorState(pGpu, pCC);
   766	            return nvStatus;
   767	        }
   768	    }
   769	
   770	    // Sanity check for the given RPC length
   771	    msgLen = pMQI->queueElementHdrSize + pMQI->pCmdQueueElement->rpc.length;
   772	
   773	    if ((msgLen < sizeof(GSP_MSG_QUEUE_ELEMENT)) ||
   774	        (msgLen > pMQI->queueElementSizeMax))
   775	    {
   776	        // The length is not valid.  If we are running without a fence,
   777	        // this could mean that the data is still in flight from the CPU.
   778	        NV_PRINTF(LEVEL_ERROR, "Incorrect message length %u\n",
   779	            pMQI->pCmdQueueElement->rpc.length);
   780	        nvStatus = NV_ERR_INVALID_PARAM_STRUCT;
   781	    }
   782	
   783	exit:
   784	    pMQI->rxSeqNum++;
   785	
   786	    nRet = msgqRxMarkConsumed(pMQI->hQueue, nElements);
   787	    if (nRet < 0)
   788	    {
   789	        NV_PRINTF(LEVEL_ERROR, "msgqRxMarkConsumed failed: %d\n", nRet);
   790	        nvStatus = NV_ERR_GENERIC;
   791	    }
   792	
   793	    return nvStatus;
   794	}

exec
/bin/bash -lc "grep -RIn --include='*.rs' --include='*.c' 'struct LockedGpuRegisters\\|impl RegisterIo for LockedGpuRegisters\\|nv_rs_register_read32_locked\\|nv_rs_gpu_reg_read32_locked' src kernel-open | head -60; grep -nE 'NV_PGSP_QUEUE_HEAD_0|const RPC_RECV_TIMEOUT|RPC_RESULT_SENTINEL' src/nvidia/src/gpu/{gsp_boot_r595,gsp_rpc}.rs; grep -nE '0x00|0x[0-9a-f_]{5,}|fn prepare.*' src/nvidia/src/gpu/gsp_registry_595.rs | head -25" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/gpu.rs:528:pub struct LockedGpuRegisters {
src/nvidia/src/gpu/gsp_boot_r595.rs:33:use super::gsp_rpc::{event, func, RpcHeader, NV_PGSP_QUEUE_HEAD_0, RPC_HEADER_BYTES};
src/nvidia/src/gpu/gsp_boot_r595.rs:38:pub const RPC_RECV_TIMEOUT_US: u64 = 6_000_000;
src/nvidia/src/gpu/gsp_boot_r595.rs:291:    host.write32(NV_PGSP_QUEUE_HEAD_0, 0)?;
src/nvidia/src/gpu/gsp_rpc.rs:15:pub const RPC_RESULT_SENTINEL: u32 = 0xffff_ffff;
src/nvidia/src/gpu/gsp_rpc.rs:27:pub const NV_PGSP_QUEUE_HEAD_0: u32 = 0x0011_0c00;
src/nvidia/src/gpu/gsp_rpc.rs:40:        Some(NV_PGSP_QUEUE_HEAD_0 + queue_id * 8)
src/nvidia/src/gpu/gsp_rpc.rs:299:            rpc_result: RPC_RESULT_SENTINEL,
src/nvidia/src/gpu/gsp_rpc.rs:300:            rpc_result_private: RPC_RESULT_SENTINEL,
src/nvidia/src/gpu/gsp_rpc.rs:1511:            primary_status: RPC_RESULT_SENTINEL,

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/vgpu/rpc.c | sed -n '10769,10862p'; nl -ba src/nvidia/inc/kernel/vgpu/rpc_headers.h | sed -n '48,68p'; nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '4420,4474p;4599,4635p'; grep -RnE 'kgspSetCmdQueueHead_TU102' src/nvidia/src | head -18" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
 10769	NV_STATUS rpcGspSetSystemInfo_v17_00
 10770	(
 10771	    OBJGPU                *pGpu,
 10772	    OBJRPC                *pRpc
 10773	)
 10774	{
 10775	    NV_STATUS status = NV_ERR_NOT_SUPPORTED;
 10776	
 10777	    if (IS_GSP_CLIENT(pGpu))
 10778	    {
 10779	        KernelGsp *pKernelGsp = GPU_GET_KERNEL_GSP(pGpu);
 10780	        GspSystemInfo *rpcInfo = (GspSystemInfo *)&rpc_message->gsp_set_system_info_v17_00.data;
 10781	        const NvU32 messageLength = sizeof(rpc_message_header_v) + sizeof(*rpcInfo);
 10782	
 10783	        if (messageLength > pRpc->maxRpcSize)
 10784	        {
 10785	            NV_PRINTF(LEVEL_ERROR,
 10786	                      "GSP_SET_SYSTEM_INFO parameters size (0x%x) exceed message_buffer size (0x%x)\n",
 10787	                      messageLength, pRpc->maxRpcSize);
 10788	
 10789	            NV_ASSERT(0);
 10790	            return NV_ERR_INSUFFICIENT_RESOURCES;
 10791	        }
 10792	
 10793	        NV_ASSERT_OR_RETURN(pKernelGsp->pSystemInfo != NULL, NV_ERR_INVALID_STATE);
 10794	
 10795	        status = rpcWriteCommonHeader(pGpu, pRpc,
 10796	                                    NV_VGPU_MSG_FUNCTION_GSP_SET_SYSTEM_INFO,
 10797	                                    sizeof(GspSystemInfo));
 10798	        if (status != NV_OK)
 10799	            return status;
 10800	
 10801	        portMemCopy(rpcInfo, sizeof(*rpcInfo), pKernelGsp->pSystemInfo, sizeof(GspSystemInfo));
 10802	
 10803	        status = _issueRpcAsync(pGpu, pRpc);
 10804	    }
 10805	
 10806	    return status;
 10807	}
 10808	
 10809	/*
 10810	 * Transfers registry entries from CPU-RM to GSP-RM during init.
 10811	 *
 10812	 * This is an init RPC for GSP-RM early boot.
 10813	 */
 10814	NV_STATUS rpcSetRegistry_v17_00
 10815	(
 10816	    OBJGPU                *pGpu,
 10817	    OBJRPC                *pRpc
 10818	)
 10819	{
 10820	    NV_STATUS status = NV_ERR_NOT_SUPPORTED;
 10821	
 10822	    if (IS_GSP_CLIENT(pGpu))
 10823	    {
 10824	        KernelGsp *pKernelGsp = GPU_GET_KERNEL_GSP(pGpu);
 10825	        NvU32 regTableSize = pKernelGsp->regTableSize;
 10826	        NvU32 totalSize;
 10827	        NvU32 remainingMessageSize;
 10828	        PACKED_REGISTRY_TABLE *pRegTable;
 10829	        rpc_message_header_v *largeRpcBuffer = NULL;
 10830	
 10831	        NV_ASSERT_OR_RETURN(pKernelGsp->pRegTable != NULL, NV_ERR_INVALID_STATE);
 10832	
 10833	        status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_SET_REGISTRY, 0);
 10834	        if (status != NV_OK)
 10835	            return status;
 10836	
 10837	        remainingMessageSize = pRpc->maxRpcSize - sizeof(rpc_message_header_v);
 10838	
 10839	        //
 10840	        // SET_REGISTRY is async RPC. If registry table exceeds size of
 10841	        // message queue, we won't be able to send complete data and it's
 10842	        // time to evaluate alternate implementations. Some ways to resolve
 10843	        // this issue are use bigger queue, use sync RPC or allocate dedicated
 10844	        // memory for sharing regkey table with GSP-RM.
 10845	        //
 10846	        totalSize = sizeof(rpc_message_header_v) + regTableSize;
 10847	        NV_ASSERT(totalSize < pRpc->pMessageQueueInfo->commandQueueSize);
 10848	
 10849	        // Find out if we need to issue large RPC
 10850	        if (regTableSize > remainingMessageSize)
 10851	        {
 10852	            largeRpcBuffer = portMemAllocNonPaged(totalSize);
 10853	            if (largeRpcBuffer == NULL)
 10854	                return NV_ERR_NO_MEMORY;
 10855	
 10856	            portMemCopy(largeRpcBuffer, totalSize,
 10857	                        vgpu_rpc_message_header_v, sizeof(rpc_message_header_v));
 10858	
 10859	            pRegTable = (PACKED_REGISTRY_TABLE *)(&largeRpcBuffer->rpc_message_data);
 10860	        }
 10861	        else
 10862	        {
    48	 * If message is invalid (bad length or signature), signature and length
    49	 * are forced to be valid (if in range of descriptor) and result is set to
    50	 * NV_VGPU_RESULT_INVALID_MESSAGE_FORMAT.  Otherwise, signature, length, and
    51	 * function are always unchanged and result is always set.
    52	 *
    53	 * The function message header, if defined, immediately follows the main message
    54	 * header.
    55	 */
    56	#define NV_VGPU_MSG_HEADER_VERSION_MAJOR                             31:24 /* R---D */
    57	#define NV_VGPU_MSG_HEADER_VERSION_MINOR                             23:16 /* R---D */
    58	#define NV_VGPU_MSG_HEADER_VERSION_MAJOR_TOT                    0x00000003 /* R---D */
    59	#define NV_VGPU_MSG_HEADER_VERSION_MINOR_TOT                    0x00000000 /* R---D */
    60	/* signature must equal valid value */
    61	#define NV_VGPU_MSG_SIGNATURE_VALID                             0x43505256 /* RW--V */
    62	
    63	#include "rpc_global_enums.h"
    64	
    65	/* result code */
    66	/* codes below 0xFF000000 must match exactly the NV_STATUS codes in nvos.h */
    67	#define NV_VGPU_MSG_RESULT__RM           NV_ERR_GENERIC:0x00000000 /* RW--D */
    68	#define NV_VGPU_MSG_RESULT_SUCCESS                      NV_OK
  4420	        status = kbifGetPciConfigSpacePriMirror_HAL(pGpu, pKernelBif,
  4421	                                                    &rpcInfo->pciConfigMirrorBase,
  4422	                                                    &rpcInfo->pciConfigMirrorSize);
  4423	
  4424	        // PCIe config space mirror is removed on Blackwell+ chips, so NV_ERR_NO_SUCH_DOMAIN is expected.
  4425	        NV_ASSERT(status == NV_OK ||
  4426	                  status == NV_ERR_NO_SUCH_DOMAIN);
  4427	
  4428	        // Cache MNOC interface support
  4429	        rpcInfo->bMnocAvailable = pKernelBif->bMnocAvailable;
  4430	
  4431	        // Cache L1SS enablement from chipset side
  4432	        rpcInfo->chipsetL1ssEnable = pKernelBif->chipsetL1ssEnable;
  4433	
  4434	        // Cache Pcie Power Control Info
  4435	        rpcInfo->pciePowerControlValue    = pKernelBif->pciePowerControlInfo.pciePowerControlValue;
  4436	        rpcInfo->bPciePowerControlPresent = pKernelBif->pciePowerControlInfo.bPciePowerControlPresent;
  4437	
  4438	        // Cache the NV_PF0_DEVICE_CONTROL_2 register
  4439	        rpcInfo->pf0DeviceControl2Reg = pKernelBif->pf0DeviceControl2Reg;
  4440	
  4441	        // Cache FLR and 64b Bar0 support
  4442	        rpcInfo->bFlrSupported     = pKernelBif->getProperty(pKernelBif, PDB_PROP_KBIF_FLR_SUPPORTED);
  4443	        rpcInfo->b64bBar0Supported = pKernelBif->getProperty(pKernelBif, PDB_PROP_KBIF_64BIT_BAR0_SUPPORTED);
  4444	
  4445	        // Cache pcie link capabilities from config space
  4446	        rpcInfo->pcieConfigReg.linkCap = pKernelBif->pcieConfigReg.linkCap;
  4447	    }
  4448	
  4449	    if (IS_SIMULATION(pGpu))
  4450	    {
  4451	        rpcInfo->simAccessBufPhysAddr = memdescGetPhysAddr(pKernelGsp->pMemDesc_simAccessBuf, AT_GPU, 0);
  4452	    }
  4453	    else
  4454	    {
  4455	        rpcInfo->simAccessBufPhysAddr = 0ULL;
  4456	    }
  4457	
  4458	    if (pKernelGsp->pNotifyOpSurfMemDesc != NULL)
  4459	    {
  4460	        rpcInfo->notifyOpSharedSurfacePhysAddr = memdescGetPhysAddr(pKernelGsp->pNotifyOpSurfMemDesc, AT_GPU, 0);
  4461	    }
  4462	    else
  4463	    {
  4464	        rpcInfo->notifyOpSharedSurfacePhysAddr = 0ULL;
  4465	    }
  4466	    rpcInfo->pcieAtomicsOpMask = GPU_GET_KERNEL_BIF(pGpu) ?
  4467	        GPU_GET_KERNEL_BIF(pGpu)->osPcieAtomicsOpMask : 0U;
  4468	    rpcInfo->pcieAtomicsCplDeviceCapMask = GPU_GET_KERNEL_BIF(pGpu) ?
  4469	        GPU_GET_KERNEL_BIF(pGpu)->pcieAtomicsCplDeviceCapMask : 0U;
  4470	    rpcInfo->consoleMemSize = GPU_GET_MEMORY_MANAGER(pGpu)->Ram.ReservedConsoleDispMemSize;
  4471	    rpcInfo->maxUserVa      = osGetMaxUserVa();
  4472	    rpcInfo->bEnableDynamicGranularityPageArrays = pSys->bEnableDynamicGranularityPageArrays;
  4473	
  4474	    OBJCL *pCl = SYS_GET_CL(SYS_GET_INSTANCE());
  4599	kgspSendInitRpcs_IMPL
  4600	(
  4601	    OBJGPU    *pGpu,
  4602	    KernelGsp *pKernelGsp
  4603	)
  4604	{
  4605	    NV_STATUS status = NV_OK;
  4606	
  4607	    NV_RM_RPC_GSP_SET_SYSTEM_INFO(pGpu, status);
  4608	    if (status != NV_OK)
  4609	    {
  4610	        NV_ASSERT_OK_FAILED("NV_RM_RPC_GSP_SET_SYSTEM_INFO", status);
  4611	        return status;
  4612	    }
  4613	
  4614	    NV_RM_RPC_SET_REGISTRY(pGpu, status);
  4615	    if (status != NV_OK)
  4616	    {
  4617	        NV_ASSERT_OK_FAILED("NV_RM_RPC_SET_REGISTRY", status);
  4618	        return status;
  4619	    }
  4620	
  4621	    return NV_OK;
  4622	}
  4623	
  4624	static void
  4625	_kgspSetFwWprLayoutOffset
  4626	(
  4627	    OBJGPU *pGpu
  4628	)
  4629	{
  4630	    if (!pGpu->getProperty(pGpu, PDB_PROP_GPU_FW_WPR_OFFSET_SET_BY_ACR))
  4631	    {
  4632	        return;
  4633	    }
  4634	
  4635	    GspStaticConfigInfo *pGSCI = GPU_GET_GSP_STATIC_INFO(pGpu);
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:327:kgspSetCmdQueueHead_TU102

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gpu.rs | sed -n '528,585p'; objdump -d --start-address=0xe8f20 --stop-address=0xe9bd0 target/vm-gb202/root/nvidia_rs.ko | grep -E '475300|dead000' | cut -c1-90; grep -n -E 'R595|clock_boost' reports/codex-review-r595-round12.md | tail -12" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   528	pub struct LockedGpuRegisters {
   529	    registers: GpuRegisters,
   530	    owner: *mut c_void,
   531	    unlock: unsafe extern "C" fn(*mut c_void),
   532	}
   533	struct PowerReference(NonNull<c_void>);
   534	impl PowerReference {
   535	    unsafe fn acquire(pci: NonNull<c_void>) -> Result<Self, i32> {
   536	        let status = nv_rs_pci_power_get(pci.as_ptr());
   537	        if status != 0 {
   538	            return Err(status);
   539	        }
   540	        Ok(Self(pci))
   541	    }
   542	}
   543	impl Drop for PowerReference {
   544	    fn drop(&mut self) {
   545	        unsafe { nv_rs_pci_power_put(self.0.as_ptr()) };
   546	    }
   547	}
   548	
   549	impl LockedGpuRegisters {
   550	    /// Execute a sleepable adapter operation under a temporary PCI runtime
   551	    /// power reference. The reference is always released before unlocking.
   552	    /// # Safety
   553	    /// The caller has admitted this device for PCI runtime resume. Hardware
   554	    /// callbacks must not reacquire this operation mutex. This does not
   555	    /// establish GPU engine readiness or implement the RM power policy.
   556	    pub unsafe fn with_power<R>(
   557	        &mut self,
   558	        operation: impl FnOnce(&mut Self) -> R,
   559	    ) -> Result<R, i32> {
   560	        self.registers.gpu.identity()?;
   561	        let pci = (*self.registers.gpu.raw.as_ptr()).pci;
   562	        let _power = PowerReference::acquire(pci)?;
   563	        self.registers.gpu.identity()?;
   564	        Ok(operation(self))
   565	    }
   566	
   567	    /// Exact retained owner identity only; this grants no hardware readiness.
   568	    pub fn matches_gpu(&self, gpu: &GpuLease) -> bool {
   569	        self.registers.gpu.same_owner(gpu)
   570	    }
   571	    pub(crate) fn pci_token(&self) -> *mut c_void {
   572	        self.registers.gpu.pci_token()
   573	    }
   574	    pub(crate) fn probe_inputs(&self) -> Result<(PciIdentity, BootRegisters), i32> {
   575	        Ok((
   576	            self.registers.gpu.pci_identity()?,
   577	            self.registers.gpu.boot()?,
   578	        ))
   579	    }
   580	    pub fn read(&mut self, offset: u32) -> Result<u32, i32> {
   581	        self.registers.read(offset)
   582	    }
   583	    pub fn write(&mut self, offset: u32, value: u32) -> Result<(), i32> {
   584	        self.registers.write(offset, value)
   585	    }
   e9420:	be 01 00 53 47       	mov    $0x47530001,%esi
   e97ff:	be 22 00 53 47       	mov    $0x47530022,%esi
   e9824:	be 20 00 53 47       	mov    $0x47530020,%esi
   e9839:	be 21 00 53 47       	mov    $0x47530021,%esi
   e9902:	be 04 00 53 47       	mov    $0x47530004,%esi
   e9912:	be 01 00 53 47       	mov    $0x47530001,%esi
   e9b39:	be 10 00 53 47       	mov    $0x47530010,%esi
   e9b46:	be 11 00 53 47       	mov    $0x47530011,%esi
   e9b56:	be 12 00 53 47       	mov    $0x47530012,%esi
   e9b66:	be 13 00 53 47       	mov    $0x47530013,%esi
   e9b76:	be 14 00 53 47       	mov    $0x47530014,%esi
   e9b86:	be 15 00 53 47       	mov    $0x47530015,%esi
   e9b96:	be 16 00 53 47       	mov    $0x47530016,%esi
   e9ba6:	be 17 00 53 47       	mov    $0x47530017,%esi
8771:245:| K6 | Cleanup failure is recorded as "reset required" rather than "cleanup pending" | **fixed**: `park_r595(.., reset_required)`; cleanup failures park as cleanup-pending without touching `R595_RECOVERY` (no global overflow). A held park slot for the GPU blocks its boots either way. Unchanged when no slot is left (latches) |
9153:reports/blackwell-rtxpro6000-codex-reviews.md:242:| K3 | Park table overflow (5th park) forgets the workspace/context; no reclaim path; live teardown vs boot race on the table | **partly fixed**: an R595 boot is admitted only with a free parking slot (checked under the boot claim before any allocation), so a boot-path park never overflows. Open: reclaim path, and live teardown (level 9, gated) parking outside the boot claim |
9155:reports/blackwell-rtxpro6000-codex-reviews.md:245:| K6 | Cleanup failure is recorded as "reset required" rather than "cleanup pending" | **fixed**: `park_r595(.., reset_required)`; cleanup failures park as cleanup-pending without touching `R595_RECOVERY` (no global overflow). A held park slot for the GPU blocks its boots either way. Unchanged when no slot is left (latches) |
9277:    61	    st: &mut R595Rpc,
9607:121:| F1 | Recovery lookup / park race across entry paths; `static mut` table unsynchronised | **fixed**: `R595BootClaim` (atomic) taken in `boot_gsp_rm` before the firmware request, with the recovery check, held until the boot returns; serialises all R595 boots and the parking table |
9610:187:| I2 | Static-info wait drops fatal events | **fixed**: shared `issue_rpc_and_wait_r595` + `R595Rpc { sequence, fatal }`: `PMU_HALTED`/`FORCED_DRIVER_SHUTDOWN` set fatal and end the wait with RESET_REQUIRED; later RPCs (unload included) are refused without a send, the halt is still awaited |
9614:228:| J11/J12 | Live event dispatch / recovery persistence; live host without monotonic clock | J12 **fixed**: `GspPciHost::now_us` (monotonic), so live R595 waits use wall-clock deadlines; R580 paths count polls and are unchanged. J11 **open** (level 9) |
9615:229:| J13 | Cleanup failures lose the retry owner | **fixed (kernel; unexercised)**: `DmaBuffer::try_release` hands a buffer back on unmap/free failure; `release_r595` leaves failed buffers in their slots and reports it; every R595 release path goes through `retire_r595`, which parks the workspace + DMA context (recovery latched, note `dead0003`) if any buffer or `close_in_place` failed, and the attempt fails with -EIO. A failed BME clear on the park path is noted (`dead0004`); memory stays owned regardless. Audit passes gate on/off. No offline kernel fixture yet (the kernel crate has no host harness for this path) |
10027:Static review. Both the [R595 boot gate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2316) and the [live-session gate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2322) are disabled. The paths below were traced in source. No files were changed and no GPU was accessed.
10036:| Medium | **K6 blocks the correct GPU while its slot is held, but four cleanup-only parks block every R595 GPU.** There is no reclaim path. The fifth GPU receives `-EBUSY` even if all four parked devices had confirmed halt. This is capacity exhaustion without recovery-table overflow. | [Four slots](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1698), [exact GPU lookup](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1765), [cleanup-only park](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2211), [global capacity check](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2513) | Retry host cleanup for cleanup-only slots and release each reservation once its DMA context closes. |
10040:Static review. Both the [R595 boot gate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2316) and the [live-session gate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2322) are disabled. The paths below were traced in source. No files were changed and no GPU was accessed.
10049:| Medium | **K6 blocks the correct GPU while its slot is held, but four cleanup-only parks block every R595 GPU.** There is no reclaim path. The fifth GPU receives `-EBUSY` even if all four parked devices had confirmed halt. This is capacity exhaustion without recovery-table overflow. | [Four slots](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1698), [exact GPU lookup](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1765), [cleanup-only park](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2211), [global capacity check](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2513) | Retry host cleanup for cleanup-only slots and release each reservation once its DMA context closes. |

exec
/bin/bash -lc "nl -ba src/nvidia/inc/kernel/vgpu/rpc_headers.h | sed -n '39,63p'; grep -Rn 'header_version.*=' src/nvidia/src | head -30; nl -ba src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c | sed -n '320,342p'; grep -nE 'nvStatus = _kgspRpcDrainEvents|rpcStatus = _kgspRpcDrainEvents|rpcStatus ==|rpcStatus "'!='"' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | tail -45" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
    39	
    40	#define VGPU_RESERVED_HANDLE_BASE   0xCAF3F000
    41	#define VGPU_RESERVED_HANDLE_RANGE  0x1000
    42	
    43	#define VGPU_CALC_PARAM_OFFSET(prev_offset, prev_params)    (prev_offset + NV_ALIGN_UP(sizeof(prev_params), sizeof(NvU32)))
    44	
    45	/*
    46	 * Message header (in buffer addressed by ring entry)
    47	 *
    48	 * If message is invalid (bad length or signature), signature and length
    49	 * are forced to be valid (if in range of descriptor) and result is set to
    50	 * NV_VGPU_RESULT_INVALID_MESSAGE_FORMAT.  Otherwise, signature, length, and
    51	 * function are always unchanged and result is always set.
    52	 *
    53	 * The function message header, if defined, immediately follows the main message
    54	 * header.
    55	 */
    56	#define NV_VGPU_MSG_HEADER_VERSION_MAJOR                             31:24 /* R---D */
    57	#define NV_VGPU_MSG_HEADER_VERSION_MINOR                             23:16 /* R---D */
    58	#define NV_VGPU_MSG_HEADER_VERSION_MAJOR_TOT                    0x00000003 /* R---D */
    59	#define NV_VGPU_MSG_HEADER_VERSION_MINOR_TOT                    0x00000000 /* R---D */
    60	/* signature must equal valid value */
    61	#define NV_VGPU_MSG_SIGNATURE_VALID                             0x43505256 /* RW--V */
    62	
    63	#include "rpc_global_enums.h"
src/nvidia/src/kernel/gpu/dce_client/dce_client_rpc.c:254:    NV_PRINTF(LEVEL_INFO, "NVRM_RPC_DCE : [msg-buf:0x%p] header_version = 0x%x signature = 0x%x "
src/nvidia/src/kernel/rmapi/rpc_common.c:154:    vgpu_rpc_message_header_v->header_version     = DRF_DEF(_VGPU, _MSG_HEADER_VERSION, _MAJOR, _TOT) |
   320	 * @param[in]   pKernelGsp      KernelGsp object pointer (not used)
   321	 * @param[in]   queueIdx        index
   322	 * @param[in]   value           value to set command queue head to.
   323	 *
   324	 * @return NV_OK if the operation was successful.
   325	 */
   326	NV_STATUS
   327	kgspSetCmdQueueHead_TU102
   328	(
   329	    OBJGPU *pGpu,
   330	    KernelGsp *pKernelGsp,
   331	    NvU32   queueIdx,
   332	    NvU32   value
   333	)
   334	{
   335	    NV_ASSERT_OR_RETURN(queueIdx < NV_PGSP_QUEUE_HEAD__SIZE_1, NV_ERR_INVALID_ARGUMENT);
   336	
   337	    // Write the value to the correct queue head.
   338	    GPU_REG_WR32(pGpu, NV_PGSP_QUEUE_HEAD(queueIdx), value);
   339	
   340	    return NV_OK;
   341	}
   342	
2804:        rpcStatus = _kgspRpcDrainEvents(pGpu, pKernelGsp, expectedFunc, expectedSequence, rpcHandlerContext);
2824:        if (rpcStatus != NV_OK)
5192:    if (rpcStatus != NV_OK)

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_args.rs | sed -n '64,100p'; nl -ba src/nvidia/src/gpu/gsp_msgq.rs | sed -n '550,601p'; grep -n -E 'fn.*(diagn|status|err)|0x30|score' tools/blackwell/vfio_gb202_plan.py | head -50; objdump -d --start-address=0xe8f20 --stop-address=0xe9bd0 target/vm-gb202/root/nvidia_rs.ko | grep '475300' | cut -c1-80" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    64	}
    65	
    66	/// `logInitValues[]` in `_kgspInitLibosLoggingStructures` order, joined with
    67	/// `nv_firmware_get_task_log_infos` for tags and LibOS support.
    68	pub const LOG_REGIONS: [LogRegion; 7] = [
    69	    LogRegion {
    70	        tag: b"LOGINIT",
    71	        size: 0x1_0000,
    72	        libos2: true,
    73	        libos3: true,
    74	    },
    75	    LogRegion {
    76	        tag: b"LOGINTR",
    77	        size: 0x1_0000,
    78	        libos2: false,
    79	        libos3: true,
    80	    },
    81	    LogRegion {
    82	        tag: b"LOGRM",
    83	        size: 0x1_0000,
    84	        libos2: true,
    85	        libos3: true,
    86	    },
    87	    LogRegion {
    88	        tag: b"LOGMNOC",
    89	        size: 0x1_0000,
    90	        libos2: false,
    91	        libos3: true,
    92	    },
    93	    LogRegion {
    94	        tag: b"LOGDBG",
    95	        size: 0x1_0000,
    96	        libos2: false,
    97	        libos3: true,
    98	    },
    99	    LogRegion {
   100	        tag: b"LOGROOT",
   550	            n_elements = 1;
   551	            let mut i = 0u32;
   552	            while i < n_elements {
   553	                let Some(src) = self.msgq.rx_read_buffer(mem, i) else {
   554	                    if i == 0 {
   555	                        return Ok(None);
   556	                    }
   557	                    status = Err(status::NOT_READY);
   558	                    break;
   559	                };
   560	                let o = i as usize * PAGE;
   561	                mem.read(src, &mut elem[o..o + PAGE])
   562	                    .ok_or(status::INVALID_STATE)?;
   563	                if i == 0 {
   564	                    n_elements = rd32(elem, ELEM_COUNT).unwrap_or(0);
   565	                    // Not in the C, which trusts `elemCount`: it must be exactly the pages
   566	                    // the advertised RPC needs. Otherwise the checksum and decoder would read
   567	                    // bytes left from an earlier message (count too small), or consumption
   568	                    // would swallow following records (too large), or zero slots would be
   569	                    // consumed forever. Refuse without consuming; the caller fails the boot.
   570	                    let rpc_len = u64::from(rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0));
   571	                    let need = (QUEUE_ELEMENT_HDR_SIZE + rpc_len).div_ceil(PAGE as u64);
   572	                    if n_elements == 0
   573	                        || u64::from(n_elements) != need
   574	                        || n_elements as usize * PAGE > ELEMENT_BUF_BYTES
   575	                    {
   576	                        return Err(status::INVALID_DATA);
   577	                    }
   578	                }
   579	                i += 1;
   580	            }
   581	            if status.is_ok() {
   582	                let len = QUEUE_ELEMENT_HDR_SIZE as usize
   583	                    + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
   584	                if len > ELEMENT_BUF_BYTES || checksum32(elem, len) != 0 {
   585	                    status = Err(status::INVALID_DATA);
   586	                } else {
   587	                    let seq = rd32(elem, ELEM_SEQ).unwrap_or(0);
   588	                    if seq != self.rx_seq {
   589	                        if seq < self.rx_seq && self.rx_seq - seq < seq_mismatch_diff {
   590	                            seq_mismatch_diff = self.rx_seq - seq;
   591	                            let _ = self.msgq.rx_mark_consumed(mem, n_elements);
   592	                            max_retries += 1;
   593	                        }
   594	                        status = Err(status::INVALID_DATA);
   595	                    } else {
   596	                        break;
   597	                    }
   598	                }
   599	            }
   600	            retries += 1;
   601	        }
83:    bad = 0x30000000
194:        "# 3. Verdict: python3 tools/blackwell/vfio_gb202_plan.py --score "
203:def score(log: Path, rc_file: Path) -> int:
221:    if len(os.sys.argv) == 4 and os.sys.argv[1] == "--score":
222:        return score(Path(os.sys.argv[2]), Path(os.sys.argv[3]))
   e9420:	be 01 00 53 47       	mov    $0x47530001,%esi
   e97ff:	be 22 00 53 47       	mov    $0x47530022,%esi
   e9824:	be 20 00 53 47       	mov    $0x47530020,%esi
   e9839:	be 21 00 53 47       	mov    $0x47530021,%esi
   e9902:	be 04 00 53 47       	mov    $0x47530004,%esi
   e9912:	be 01 00 53 47       	mov    $0x47530001,%esi
   e9b39:	be 10 00 53 47       	mov    $0x47530010,%esi
   e9b46:	be 11 00 53 47       	mov    $0x47530011,%esi
   e9b56:	be 12 00 53 47       	mov    $0x47530012,%esi
   e9b66:	be 13 00 53 47       	mov    $0x47530013,%esi
   e9b76:	be 14 00 53 47       	mov    $0x47530014,%esi
   e9b86:	be 15 00 53 47       	mov    $0x47530015,%esi
   e9b96:	be 16 00 53 47       	mov    $0x47530016,%esi
   e9ba6:	be 17 00 53 47       	mov    $0x47530017,%esi

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/rmapi/rpc_common.c | sed -n '143,179p'; nl -ba src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '602,630p'; grep -RnE 'static.*kgspHealthCheck|kgspHealthCheck_[A-Z]' src/nvidia/src/kernel/gpu/gsp | head -18; grep -nE 'kgsp.*HealthCheck__ =' src/nvidia/generated/g_kernel_gsp_nvoc.c" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   143	        NV_PRINTF(LEVEL_ERROR,
   144	                  "NVRM_RPC: called with NULL pRpc.  Function %d.\n", func);
   145	        NV_ASSERT(0);
   146	        return NV_ERR_INVALID_STATE;
   147	    }
   148	
   149	    if (func == NV_VGPU_MSG_FUNCTION_RM_API_CONTROL)
   150	        portMemSet(pRpc->message_buffer, 0, pRpc->largeRpcSize);
   151	    else
   152	        portMemSet(pRpc->message_buffer, 0, pRpc->maxRpcSize);
   153	
   154	    vgpu_rpc_message_header_v->header_version     = DRF_DEF(_VGPU, _MSG_HEADER_VERSION, _MAJOR, _TOT) |
   155	                                                    DRF_DEF(_VGPU, _MSG_HEADER_VERSION, _MINOR, _TOT);
   156	    vgpu_rpc_message_header_v->signature          = NV_VGPU_MSG_SIGNATURE_VALID;
   157	    vgpu_rpc_message_header_v->rpc_result         = NV_VGPU_MSG_RESULT_RPC_PENDING;
   158	    vgpu_rpc_message_header_v->rpc_result_private = NV_VGPU_MSG_RESULT_RPC_PENDING;
   159	    if (gpuIsSriovEnabled(pGpu) && IS_GSP_CLIENT(pGpu))
   160	    {
   161	        // rpcWriteCommonHeader can be called by NV_RM_RPC_ALLOC_SHARE_DEVICE.
   162	        // In that moment we have Device with NV_DEVICE_ALLOCATION_FLAGS_HOST_VGPU_DEVICE flag
   163	        // but without HOST_VGPU_DEVICE pointer. Get GFID from pDevice manually
   164	        // to avoid HOST_VGPU_DEVICE check in vgpuGetCallingContextHostVgpuDevice.
   165	        Device *pDevice = vgpuGetCallingContextDevice(pGpu);
   166	
   167	        vgpu_rpc_message_header_v->u.cpuRmGfid = 0;
   168	        if (pDevice != NULL)
   169	        {
   170	            if (pDevice->pKernelHostVgpuDevice != NULL)
   171	            {
   172	                NV_ASSERT_OR_RETURN(pDevice->pKernelHostVgpuDevice->bGspPluginTaskInitialized,
   173	                                    NV_ERR_INVALID_STATE);
   174	                vgpu_rpc_message_header_v->u.cpuRmGfid = pDevice->pKernelHostVgpuDevice->gfid;
   175	            }
   176	        }
   177	    }
   178	    else
   179	    {
   602	    KernelGsp *pKernelGsp
   603	)
   604	{
   605	    NV_STATUS     status        = NV_OK;
   606	    KernelFalcon *pKernelFalcon = staticCast(pKernelGsp, KernelFalcon);
   607	    NvU32         requesterId   = NV_SPDM_REQUESTER_ID_NULL;
   608	    NvBool        bCcEnabled    = NV_FALSE;
   609	    Spdm         *pSpdm         = GPU_GET_SPDM(pGpu);
   610	
   611	    ConfidentialCompute *pConfCompute = GPU_GET_CONF_COMPUTE(pGpu);
   612	
   613	    if (pConfCompute->getProperty(pConfCompute, PDB_PROP_CONFCOMPUTE_ENABLED))
   614	    {
   615	        bCcEnabled  = NV_TRUE;
   616	        requesterId = NV_SPDM_REQUESTER_ID_CONF_COMPUTE;
   617	    }
   618	
   619	    // Ensure SPDM Responder has booted before attempting to establish session.
   620	    status = gpuTimeoutCondWait(pGpu, _kgspSpdmBootedOrFmcError, pKernelFalcon, NULL);
   621	    if (status != NV_OK)
   622	    {
   623	        NV_PRINTF(LEVEL_ERROR, "Timeout waiting for SPDM Responder to initialize!\n");
   624	        goto exit;
   625	    }
   626	
   627	    //
   628	    // Check if the terminating condition of the above wait was that SPDM has booted, or
   629	    // if the FMC produced an error code in the mailbox.
   630	    //
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:944:kgspHealthCheck_TU102
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:1080:        (void)kgspHealthCheck_HAL(pGpu, pKernelGsp);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1885:    if (!kgspHealthCheck_HAL(pGpu, pKernelGsp))
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5055:        (void)kgspHealthCheck_HAL(pGpu, pKernelGsp);
src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:382:        if (!kgspHealthCheck_HAL(pGpu, pKernelGsp))
1165:        pThis->__kgspHealthCheck__ = &kgspHealthCheck_86b752;
1171:            pThis->__kgspHealthCheck__ = &kgspHealthCheck_86b752;
1175:            pThis->__kgspHealthCheck__ = &kgspHealthCheck_TU102;

exec
/bin/bash -lc "grep -n 'RPC_PENDING' src/nvidia/inc/kernel/vgpu/rpc_headers.h; nl -ba src/nvidia/src/kernel/rmapi/rpc_common.c | sed -n '176,204p'; grep -RIn 'kgspSetCmdQueueHead__ =' src/nvidia/generated/g_kernel_gsp_nvoc.c; nl -ba src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c | sed -n '944,997p' " in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
148:#define NV_VGPU_MSG_RESULT_RPC_PENDING                   0xFFFFFFFF /* RW--V */
   176	        }
   177	    }
   178	    else
   179	    {
   180	        vgpu_rpc_message_header_v->u.spare        = NV_VGPU_MSG_UNION_INIT;
   181	    }
   182	    vgpu_rpc_message_header_v->function           = func;
   183	    vgpu_rpc_message_header_v->length             = sizeof(rpc_message_header_v) + paramLength;
   184	
   185	    return status;
   186	}
751:        pThis->__kgspSetCmdQueueHead__ = &kgspSetCmdQueueHead_5baef9;
757:            pThis->__kgspSetCmdQueueHead__ = &kgspSetCmdQueueHead_5baef9;
761:            pThis->__kgspSetCmdQueueHead__ = &kgspSetCmdQueueHead_TU102;
   944	kgspHealthCheck_TU102
   945	(
   946	    OBJGPU *pGpu,
   947	    KernelGsp *pKernelGsp
   948	)
   949	{
   950	    KernelRc *pKernelRc = GPU_GET_KERNEL_RC(pGpu);
   951	    NvBool    bHealthy  = NV_TRUE;
   952	
   953	    // CrashCat is the primary reporting interface for GSP issues
   954	    KernelCrashCatEngine *pKernelCrashCatEng = staticCast(pKernelGsp, KernelCrashCatEngine);
   955	    if (kcrashcatEngineConfigured(pKernelCrashCatEng))
   956	    {
   957	        CrashCatEngine *pCrashCatEng = staticCast(pKernelCrashCatEng, CrashCatEngine);
   958	        CrashCatReport *pReport;
   959	
   960	        while ((pReport = crashcatEngineGetNextCrashReport(pCrashCatEng)) != NULL)
   961	        {
   962	            NvU64 errorId = 0;
   963	
   964	            // Watchdog timeouts do not have an XID associated with them
   965	            // as they are not considered as errors
   966	            if (crashcatReportIsWatchdog_HAL(pReport))
   967	            {
   968	                errorId = 0; 
   969	                pKernelGsp->bWatchdogReported = NV_TRUE;
   970	            }
   971	            else
   972	                errorId = GSP_ERROR;
   973	            
   974	            // only errors impact GSP-RM health. Timeouts are not considered as errors
   975	            if (kgspCrashCatReportImpactsGspRm(pReport) && !crashcatReportIsWatchdog_HAL(pReport))
   976	                bHealthy = NV_FALSE;
   977	
   978	            NV_PRINTF(LEVEL_ERROR,
   979	                "****************************** GSP-CrashCat Report *******************************\n");
   980	
   981	            kgspPrintGspBinBuildId(pGpu, pKernelGsp);
   982	
   983	            crashcatReportLog(pReport);
   984	
   985	            kgspPostCrashcatReportToNocat(pGpu, pKernelGsp, pReport, errorId);
   986	
   987	            objDelete(pReport);
   988	        }
   989	    }
   990	
   991	    if (!bHealthy)
   992	    {
   993	        NvBool bFirstFatal = !pKernelGsp->bFatalError;
   994	
   995	        pKernelGsp->bFatalError = NV_TRUE;
   996	
   997	        if (pKernelGsp->pRpc)

exec
/bin/bash -lc "grep -n 'UNION_INIT' src/nvidia/inc/kernel/vgpu/rpc_headers.h; nl -ba src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c | sed -n '582,607p'; grep -nE 'kgspSetCmdQueueHead_HAL' src/nvidia/src/kernel/gpu/gsp/*.c; grep -n 'GSP_FMC_ERROR\\|FALCON_MAILBOX' src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | tail -12" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
150:#define NV_VGPU_MSG_UNION_INIT                           0x00000000 /* RW--V */
   582	    // above portMemCopy data. This is an issue for GSP RM which will read
   583	    // incorrect data because msgq was updated first. This is a typical
   584	    // example of producer consumer problem in memory ordering world. Hence,
   585	    // a store fence is needed here.
   586	    //
   587	    portAtomicMemoryFenceStore();
   588	
   589	    nRet = msgqTxSubmitBuffers(pMQI->hQueue, pCQE->elemCount);
   590	
   591	    if (nRet != 0)
   592	    {
   593	        NV_PRINTF(LEVEL_ERROR, "msgqTxSubmitBuffers failed: %d\n", nRet);
   594	        nvStatus = NV_ERR_INVALID_STATE;
   595	        goto done;
   596	    }
   597	
   598	    // Advance seq num only if we actually used it.
   599	    pMQI->txSeqNum++;
   600	
   601	    nvStatus = NV_OK;
   602	
   603	done:
   604	    return nvStatus;
   605	}
   606	
   607	/*!
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:436:    kgspSetCmdQueueHead_HAL(pGpu, pKernelGsp, pRpc->pMessageQueueInfo->queueIdx, 0);
884:            NvU32 sk_phase = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _SK_PHASE, errorCode);
885:            NvU32 sk_error = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _SK_ERROR, errorCode);
894:        case GSP_FMC_ERROR_VARIANT_GENERIC:
896:            NvU32 err  = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _GENERIC_ERROR_CODE, errorCode);
897:            NvU32 info = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _GENERIC_ADDITIONAL_INFO, errorCode);
1062:        NV_PRINTF(LEVEL_ERROR, "NV_PGSP_FALCON_MAILBOX0 = 0x%x\n",
1063:                  kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX0));
1064:        NV_PRINTF(LEVEL_ERROR, "NV_PGSP_FALCON_MAILBOX1 = 0x%x\n",
1065:                  kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX1));
1073:    else if ((mailbox0 = kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX0)) != 0)
1279:    ccCleanupStatus = kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX1);
1294:    kflcnRegWrite_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX1, NV_SPDM_SECRET_TEARDOWN_ACK);

exec
/bin/bash -lc "grep -nE 'GSP_SET_SYSTEM_INFO|SET_REGISTRY|SET_GUEST_SYSTEM_INFO' src/nvidia/src/gpu/gsp_rpc.rs; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '510,585p'; grep -nE 'NOTE_GSP_UNLOAD|fn stop_gsp_engine' src/nvidia/kernel/gsp_bringup.rs | head -20" in /mnt/6tb/nvdriver
 succeeded in 0ms:
157:    pub const SET_GUEST_SYSTEM_INFO: u32 = 0x01;
179:    pub const GSP_SET_SYSTEM_INFO: u32 = 0x48;
180:    pub const SET_REGISTRY: u32 = 0x49;
229:/// GSP-RM boot RPC phase progression (`GSP_SET_SYSTEM_INFO` -> `SET_REGISTRY` ->
245:            Self::Reset => Some(func::GSP_SET_SYSTEM_INFO),
246:            Self::SystemInfoSent => Some(func::SET_REGISTRY),
257:            (Self::Reset, func::GSP_SET_SYSTEM_INFO) => Some(Self::SystemInfoSent),
258:            (Self::SystemInfoSent, func::SET_REGISTRY) => Some(Self::RegistrySent),
912:/// Fixed payload byte size of `GSP_SET_SYSTEM_INFO` (`func::GSP_SET_SYSTEM_INFO = 0x48`, `_nv054780rm`).
913:pub const GSP_SET_SYSTEM_INFO_BYTES: usize = 0x3a8;
1126:/// Compact representation of `GSP_SET_SYSTEM_INFO` (`func::GSP_SET_SYSTEM_INFO = 0x48`,
1154:        if out.len() < GSP_SET_SYSTEM_INFO_BYTES {
1157:        zero_slice(&mut out[..GSP_SET_SYSTEM_INFO_BYTES]);
1181:        Ok(GSP_SET_SYSTEM_INFO_BYTES)
1185:        if bytes.len() < GSP_SET_SYSTEM_INFO_BYTES {
1223:/// One registry key/value pair for `SET_REGISTRY` (`func::SET_REGISTRY = 0x49`,
1258:/// Encodes `PACKED_REGISTRY_TABLE` for `SET_REGISTRY` (`0x49`) matching `_nv000813rm` + `_nv053902rm` `[A]`.
1307:/// Feature-unlock registry configuration sent to GSP-RM in `SET_REGISTRY` (`0x49`).
1645:        assert_eq!(phase.next_outbound_rpc(), Some(func::GSP_SET_SYSTEM_INFO));
1646:        phase = phase.advance(func::GSP_SET_SYSTEM_INFO).unwrap();
1648:        assert_eq!(phase.next_outbound_rpc(), Some(func::SET_REGISTRY));
1649:        phase = phase.advance(func::SET_REGISTRY).unwrap();
1778:        // 5. GSP_SET_SYSTEM_INFO (0x48, 0x3a8 bytes, _nv054780rm)
1790:        assert_eq!(n, GSP_SET_SYSTEM_INFO_BYTES);
1793:        // 6. SET_REGISTRY (0x49, _nv000813rm + _nv053902rm)
1838:            ContinuationSplitter::new(func::SET_REGISTRY, &payload, 10, 0, 0x80).unwrap();
1841:        let mut asm = ContinuationAssembler::new(func::SET_REGISTRY, 10, payload.len());
1846:                assert_eq!(hdr.function, func::SET_REGISTRY);
   510	/// its reply (events in between are dropped), `kgspWaitForProcessorSuspend_TU102`
   511	/// (`MAILBOX0 & 0x8000_0000`), then `kgspTeardown_GH100` (`kflcnWaitForHaltRiscv_GA102`:
   512	/// `CPUCTL.HALTED`). Stock logs the RPC failure but still waits; so does this.
   513	/// `halted` reports whether `HALTED` was observed, independent of the RPC outcome: only
   514	/// a halted core lets the caller hand its DMA buffers back.
   515	#[inline(never)]
   516	#[allow(clippy::too_many_arguments)]
   517	pub fn unload_gsp_rm_r595<H: SequencerHost>(
   518	    host: &mut H,
   519	    q: &mut GspRpcQueue,
   520	    mem: &mut (impl QueueMem + ?Sized),
   521	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   522	    st: &mut R595Rpc,
   523	    polls: R595UnloadPolls,
   524	) -> R595Unload {
   525	    // bInPMTransition, bGc6Entering, pad, newLevel. `_issueRpcAndWait`: refused without a
   526	    // send once fatal (RESET_REQUIRED), stock result mapping, first matching reply wins.
   527	    let payload = [0u8; 8];
   528	    let rpc_status = issue_rpc_and_wait_r595(
   529	        host,
   530	        q,
   531	        mem,
   532	        elem,
   533	        st,
   534	        func::UNLOADING_GUEST_DRIVER,
   535	        &payload,
   536	        polls.send,
   537	        polls.reply,
   538	    )
   539	    .map(|_| ());
   540	    // An all-ones read is a dead bus or PRI error, never a valid flag.
   541	    let mut suspended = false;
   542	    for _ in 0..polls.suspend.max(1) {
   543	        match host.read32(NV_PGSP_FALCON_MAILBOX0) {
   544	            Ok(v) if valid_reg_read(v) && v & PROCESSOR_SUSPENDED != 0 => {
   545	                suspended = true;
   546	                break;
   547	            }
   548	            Ok(_) => host.delay_us(10),
   549	            Err(_) => break,
   550	        }
   551	    }
   552	    let mut halted = false;
   553	    let mut halt_status = Err(NV_ERR_TIMEOUT);
   554	    for _ in 0..polls.halt.max(1) {
   555	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
   556	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
   557	                halted = true;
   558	                halt_status = Ok(());
   559	                break;
   560	            }
   561	            Ok(_) => host.delay_us(10),
   562	            Err(e) => {
   563	                halt_status = Err(e);
   564	                break;
   565	            }
   566	        }
   567	    }
   568	    R595Unload {
   569	        // kgspUnloadRm returns the RPC status first, then the teardown status; the
   570	        // suspend wait's result is not part of it.
   571	        status: rpc_status.and(halt_status),
   572	        halted,
   573	        suspended,
   574	    }
   575	}
   576	
   577	/// Outcome of [`unload_gsp_rm_r595`].
   578	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   579	pub struct R595Unload {
   580	    pub status: Result<(), NvStatus>,
   581	    /// A valid `CPUCTL.HALTED` read was observed: the core no longer runs and DMA may be
   582	    /// released.
   583	    pub halted: bool,
   584	    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
   585	    pub suspended: bool,
81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
610:fn stop_gsp_engine(lease: &GpuLease, family: ArchFamily) -> bool {
1445:        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
1455:                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
1457:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
1505:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
2210:    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
2809:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
2833:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
2835:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };

exec
/bin/bash -lc "grep -nE 'GSP_SET_SYSTEM_INFO|SET_REGISTRY|SET_GUEST_SYSTEM_INFO' src/nvidia/inc/kernel/vgpu/rpc_global_enums.h; nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '410,439p'; grep -nE 'NV_ERR_TIMEOUT|NV_ERR_NOT_SUPPORTED' src/common/sdk/nvidia/inc/nvstatuscodes.h | head" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
11:    X(RM, SET_GUEST_SYSTEM_INFO,                                  1)
74:    X(RM, SET_GUEST_SYSTEM_INFO_EXT,                              64)
82:    X(RM, GSP_SET_SYSTEM_INFO,                                    72)
83:    X(RM, SET_REGISTRY,                                           73)
   410	
   411	    NV_ASSERT(rmGpuGroupLockIsOwner(pGpu->gpuInstance, GPU_LOCK_GRP_SUBDEVICE, &gpuMaskUnused));
   412	
   413	    pKernelGsp->bWatchdogReported = NV_FALSE;
   414	
   415	    if (pSequence)
   416	        vgpu_rpc_message_header_v->sequence = *pSequence = pRpc->sequence++;
   417	    else
   418	        vgpu_rpc_message_header_v->sequence = 0;
   419	
   420	    NV_CHECK_OK_OR_RETURN(LEVEL_SILENT, _kgspRpcSanityCheck(pGpu, pKernelGsp, pRpc));
   421	
   422	    nvStatus = GspMsgQueueSendCommand(pRpc->pMessageQueueInfo, pGpu);
   423	    if (nvStatus != NV_OK)
   424	    {
   425	        if (nvStatus == NV_ERR_TIMEOUT ||
   426	            nvStatus == NV_ERR_BUSY_RETRY)
   427	        {
   428	            _kgspRpcIncrementTimeoutCountAndRateLimitPrints(pGpu, pRpc);
   429	        }
   430	        NV_PRINTF_COND(pRpc->bQuietPrints, LEVEL_INFO, LEVEL_ERROR,
   431	                       "GspMsgQueueSendCommand failed on GPU%d: 0x%x\n",
   432	                       gpuGetInstance(pGpu), nvStatus);
   433	        return nvStatus;
   434	    }
   435	
   436	    kgspSetCmdQueueHead_HAL(pGpu, pKernelGsp, pRpc->pMessageQueueInfo->queueIdx, 0);
   437	
   438	    _kgspAddRpcHistoryEntry(pRpc, pRpc->rpcHistory, &pRpc->rpcHistoryCurrent);
   439	
115:NV_STATUS_CODE(NV_ERR_NOT_SUPPORTED,                   0x00000056, "Call not supported")
130:NV_STATUS_CODE(NV_ERR_TIMEOUT,                         0x00000065, "Call timed out")
131:NV_STATUS_CODE(NV_ERR_TIMEOUT_RETRY,                   0x00000066, "Call timed out, please retry later")

codex
**Attempt 1 localizes to `execute_gsp_boot_r595` after the COT exchange returned success and before the post-init RPCs.** Stage 2 to Park was **0.807388 s** on the guest clock, including teardown. That rules out expiry of the configured host waits. It does allow firmware to return an error immediately, including a timeout status of its own. Park means halt was unconfirmed. It gives no evidence that the CPU reached the status queue. [Serial log, lines 447–456](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:447) · [Boot error propagation](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2695) · [Post-init success and failure notes](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2745)

**A second attempt can identify an unsupported service request or a firmware-reported `INIT_DONE` status. It cannot reliably identify the cause in one run.** The ranking below reflects fit to the recorded timing and concrete differences from stock. Attempt 1 captured no incoming RPC.

| Rank / severity | Finding | Evidence — Rust or archive · stock 595.99.02 | Fix |
|---|---|---|---|
| 1 · High | **`GSP_LOAD_EXEC_HS_BINARY` (`0x1027`) is the strongest specific fast-fail candidate.** Rust immediately returns `NOT_SUPPORTED`. GB202 stock dispatches the GA102 implementation, which waits for suspend, runs the HS binary and resumes RISC-V. **`GENERIC_BOOTLOADER` (`0x1026`) is different:** the GB202 HAL itself returns unsupported, but stock logs the handler error and continues polling. The simulator explicitly expects both events to abort. Neither event was observed on this card. | [Rust dispatch](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:459) · [Simulator expectation](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595/tests.rs:496) · [Stock HAL bindings](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.c:2029) · [HS implementation](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_falcon_ga102.c:324) · [Stock handler-error policy](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1613) | Implement the GB202 HS service and its completion sequence. Give generic-loader errors stock’s log-and-continue behavior. Step `6`, status `0x56`, and function `0x1027` or `0x1026` would distinguish these cases. |
| 2 · High for attempt 1 | **The archived binary really did reject RPC version and signature.** I verified its SHA-256 against the attempt manifest and found the comparisons at `.text+0x98ae8` and `+0x98afb`. They use the stock *outbound* constants. Stock’s receive path checks the element and matches function/sequence without testing either constant. The new decoder removes a credible immediate rejection, but a successful second boot would leave that explanation unconfirmed. | [Archived module](/mnt/6tb/nvdriver/target/vm-gb202/root/nvidia_rs.ko) · [Strict decoder](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_rpc.rs:337) · [New receive decoder](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:304) · [Stock constants](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_headers.h:56) · [Stock receive dispatch](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1823) | Keep lenient receive. Emit one nonfatal note on the first version/signature mismatch, including both words and the function, **even if boot succeeds**. |
| 3 · Medium–high | **Exact `elemCount` equality is an extra immediate rejection.** Rust requires `ceil((0x30 + rpc.length)/4096)` before checksum or retry. Stock receives the advertised count and checks the non-CC checksum over the logical length. A bounded, padded record could therefore pass stock and fail Rust. Stock’s own sender computes the minimum count, so there is no affirmative evidence that GB202 emitted padding. The simulated peer uses the Rust sender. | [Rust count check](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:564) · [Simulated producer](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595/tests.rs:208) · [Stock sender](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:486) · [Stock receiver](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:663) | Preserve bounds: require 1–16 slots, all advertised slots available, and the complete logical record within them. Test a padded record independently of the Rust sender. Record count, checksum and sequence failures separately. |
| 4 · Medium | **A genuine GSP-RM initialization failure fits equally well in time.** Stock also propagates nonzero `INIT_DONE.rpc_result`. Rust adds a one-byte payload minimum for successful INIT_DONE. One concrete upstream difference is the boot system-info payload: several PCIe, chipset and platform fields are fixed at zero where stock supplies host values. The log does not implicate any particular field. | [Rust INIT_DONE](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:442) · [Rust system-info omissions](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:244) · [Stock INIT_DONE](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:6105) · [Stock system info](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4428) | For step `6` and function `0x1001`, preserve RPC sequence, public/private result, payload length and preceding firmware diagnostics. Compare the staged system-info payload against a matched stock VFIO guest if firmware reports init failure. |
| 5 · Low | **An untagged BAR or DMA-access error remains possible.** Target-mask reads, confirm reads/writes, queue copies and doorbell writes can return directly. Rust propagates a failed doorbell write after publishing the command. Stock calls the doorbell HAL without propagating its return. An ordinary nonzero `MAILBOX0` after lockdown release is a poor explanation: stock GB202 also rejects it, both implementations recognize the boot-argument address echo, and Rust would have emitted the `Mailbox` diagnostic. The same reasoning applies to an observed nonzero FMC scratch value. | [Target-mask read](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:202) · [Confirm and mailbox checks](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:229) · [Rust doorbell](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:290) · [Stock mailbox predicate](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:523) · [Stock final checks](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:1068) · [Stock doorbell call](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:436) | Keep the mailbox and FMC checks. Record the failing access, offset, underlying error and whether the command write pointer had already advanced. |
| Excluded as a fast exit | **Report candidate C is incorrect.** `link_status_queue_r595` swallows *every* `rx_link` error and retries for 400,000 × 10 µs. The extra alignment/range guard can cause a later link timeout. It cannot directly return a malformed-header error in 0.807 s. Stock also retries, but logs the final link reason and checks GSP health between attempts. | [Rust retry loop](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:335) · [Extra bounds check](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:298) · [Stock link and health loop](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:349) | Keep the bounds guard. Retain the last link return code, retry count, peer header and GSP health result. |
| Evidence · High | **COT success is a host-side inference.** `cot_sent` is set before transmission. Any returned exchange error would have emitted `Gb20xStage::Cot`, so the missing note supports a successful helper return. But the response decoder does not correlate `commandNvdmType` with COT, and its second availability check can return success without decoding a packet. Stock records task, command and raw error, then separately checks boot progress. | [COT latch and diagnostic](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:198) · [Response decoder](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_fsp.rs:340) · [Stock response fields](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:528) · [Stock boot-status distinction](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:1568) | Capture response-present, task, echoed command and raw FSP error at receipt. This would establish what FSP actually acknowledged. |
| Instrumentation · High | **Notes `0x47530030..3d` identify the executor step and raw status, but the header is shared TX/RX scratch.** At link failure or an empty receive it can still contain `SET_REGISTRY`. After earlier events it can contain an already-consumed record. `0x38` is the **element** sequence. RPC sequence, signature, expected RX sequence, computed checksum, queue pointers and `FALCON_OS` are absent. Separate failures collapse to `INVALID_DATA`. | [Snapshot layout](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:944) · [Empty read and validation](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:553) · [Consumption](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:612) · [Stock checksum and sequence diagnostics](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:691) | At the rejection site, before consumption, capture TX/RX provenance, validity, the failing predicate, both queues’ producer/consumer pointers with `SWAP_RX` resolved, and the offending slot header. Capture the first unread slot separately when valid. |
| Instrumentation · High | **Earlier firmware explanations disappear.** During `POLL_BOOTUP`, stock handles `UCODE_LIBOS_PRINT` and `OS_ERROR_LOG`, including the Xid and error string. Rust counts them as other events and overwrites the buffer. Consuming either event alone does not cause the fast exit, but it can erase the reason for a subsequent `INIT_DONE` error. Stock also drains GSP logs and checks CrashCat health. | [Rust catch-all](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:462) · [Allocated log buffers](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2244) · [Stock boot allowlist](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1431) · [Xid and string](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:760) · [Stock log drain and health check](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1878) | Retain a bounded boot-event history with Xid/text and LibOS print payloads. Capture `LOGINIT`, `LOGRM`, kernel-log tails and available CrashCat evidence before teardown. |
| Instrumentation · Medium | **Park errno precedence is fixed for the executor failure.** `res.err().unwrap_or(-5)` preserves the mapped errno, although most `NvStatus` values still map to `EIO`. The raw-status note covers only an error returned by the traced executor. Post-init and unload fall outside `R595Step`, and unload failure takes precedence over an earlier post-init error in `res`. | [Snapshot call site](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2690) · [Errno mapping](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2024) · [Unload precedence](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2776) · [Park return](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2837) | Emit distinct raw statuses for guest-info, static-info, unload RPC and halt before cleanup can overwrite the evidence. |
tokens used
114,491
**Attempt 1 localizes to `execute_gsp_boot_r595` after the COT exchange returned success and before the post-init RPCs.** Stage 2 to Park was **0.807388 s** on the guest clock, including teardown. That rules out expiry of the configured host waits. It does allow firmware to return an error immediately, including a timeout status of its own. Park means halt was unconfirmed. It gives no evidence that the CPU reached the status queue. [Serial log, lines 447–456](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:447) · [Boot error propagation](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2695) · [Post-init success and failure notes](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2745)

**A second attempt can identify an unsupported service request or a firmware-reported `INIT_DONE` status. It cannot reliably identify the cause in one run.** The ranking below reflects fit to the recorded timing and concrete differences from stock. Attempt 1 captured no incoming RPC.

| Rank / severity | Finding | Evidence — Rust or archive · stock 595.99.02 | Fix |
|---|---|---|---|
| 1 · High | **`GSP_LOAD_EXEC_HS_BINARY` (`0x1027`) is the strongest specific fast-fail candidate.** Rust immediately returns `NOT_SUPPORTED`. GB202 stock dispatches the GA102 implementation, which waits for suspend, runs the HS binary and resumes RISC-V. **`GENERIC_BOOTLOADER` (`0x1026`) is different:** the GB202 HAL itself returns unsupported, but stock logs the handler error and continues polling. The simulator explicitly expects both events to abort. Neither event was observed on this card. | [Rust dispatch](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:459) · [Simulator expectation](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595/tests.rs:496) · [Stock HAL bindings](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.c:2029) · [HS implementation](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_falcon_ga102.c:324) · [Stock handler-error policy](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1613) | Implement the GB202 HS service and its completion sequence. Give generic-loader errors stock’s log-and-continue behavior. Step `6`, status `0x56`, and function `0x1027` or `0x1026` would distinguish these cases. |
| 2 · High for attempt 1 | **The archived binary really did reject RPC version and signature.** I verified its SHA-256 against the attempt manifest and found the comparisons at `.text+0x98ae8` and `+0x98afb`. They use the stock *outbound* constants. Stock’s receive path checks the element and matches function/sequence without testing either constant. The new decoder removes a credible immediate rejection, but a successful second boot would leave that explanation unconfirmed. | [Archived module](/mnt/6tb/nvdriver/target/vm-gb202/root/nvidia_rs.ko) · [Strict decoder](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_rpc.rs:337) · [New receive decoder](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:304) · [Stock constants](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_headers.h:56) · [Stock receive dispatch](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1823) | Keep lenient receive. Emit one nonfatal note on the first version/signature mismatch, including both words and the function, **even if boot succeeds**. |
| 3 · Medium–high | **Exact `elemCount` equality is an extra immediate rejection.** Rust requires `ceil((0x30 + rpc.length)/4096)` before checksum or retry. Stock receives the advertised count and checks the non-CC checksum over the logical length. A bounded, padded record could therefore pass stock and fail Rust. Stock’s own sender computes the minimum count, so there is no affirmative evidence that GB202 emitted padding. The simulated peer uses the Rust sender. | [Rust count check](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:564) · [Simulated producer](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595/tests.rs:208) · [Stock sender](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:486) · [Stock receiver](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:663) | Preserve bounds: require 1–16 slots, all advertised slots available, and the complete logical record within them. Test a padded record independently of the Rust sender. Record count, checksum and sequence failures separately. |
| 4 · Medium | **A genuine GSP-RM initialization failure fits equally well in time.** Stock also propagates nonzero `INIT_DONE.rpc_result`. Rust adds a one-byte payload minimum for successful INIT_DONE. One concrete upstream difference is the boot system-info payload: several PCIe, chipset and platform fields are fixed at zero where stock supplies host values. The log does not implicate any particular field. | [Rust INIT_DONE](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:442) · [Rust system-info omissions](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:244) · [Stock INIT_DONE](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:6105) · [Stock system info](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4428) | For step `6` and function `0x1001`, preserve RPC sequence, public/private result, payload length and preceding firmware diagnostics. Compare the staged system-info payload against a matched stock VFIO guest if firmware reports init failure. |
| 5 · Low | **An untagged BAR or DMA-access error remains possible.** Target-mask reads, confirm reads/writes, queue copies and doorbell writes can return directly. Rust propagates a failed doorbell write after publishing the command. Stock calls the doorbell HAL without propagating its return. An ordinary nonzero `MAILBOX0` after lockdown release is a poor explanation: stock GB202 also rejects it, both implementations recognize the boot-argument address echo, and Rust would have emitted the `Mailbox` diagnostic. The same reasoning applies to an observed nonzero FMC scratch value. | [Target-mask read](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:202) · [Confirm and mailbox checks](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:229) · [Rust doorbell](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:290) · [Stock mailbox predicate](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:523) · [Stock final checks](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:1068) · [Stock doorbell call](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:436) | Keep the mailbox and FMC checks. Record the failing access, offset, underlying error and whether the command write pointer had already advanced. |
| Excluded as a fast exit | **Report candidate C is incorrect.** `link_status_queue_r595` swallows *every* `rx_link` error and retries for 400,000 × 10 µs. The extra alignment/range guard can cause a later link timeout. It cannot directly return a malformed-header error in 0.807 s. Stock also retries, but logs the final link reason and checks GSP health between attempts. | [Rust retry loop](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:335) · [Extra bounds check](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:298) · [Stock link and health loop](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:349) | Keep the bounds guard. Retain the last link return code, retry count, peer header and GSP health result. |
| Evidence · High | **COT success is a host-side inference.** `cot_sent` is set before transmission. Any returned exchange error would have emitted `Gb20xStage::Cot`, so the missing note supports a successful helper return. But the response decoder does not correlate `commandNvdmType` with COT, and its second availability check can return success without decoding a packet. Stock records task, command and raw error, then separately checks boot progress. | [COT latch and diagnostic](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:198) · [Response decoder](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_fsp.rs:340) · [Stock response fields](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:528) · [Stock boot-status distinction](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:1568) | Capture response-present, task, echoed command and raw FSP error at receipt. This would establish what FSP actually acknowledged. |
| Instrumentation · High | **Notes `0x47530030..3d` identify the executor step and raw status, but the header is shared TX/RX scratch.** At link failure or an empty receive it can still contain `SET_REGISTRY`. After earlier events it can contain an already-consumed record. `0x38` is the **element** sequence. RPC sequence, signature, expected RX sequence, computed checksum, queue pointers and `FALCON_OS` are absent. Separate failures collapse to `INVALID_DATA`. | [Snapshot layout](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:944) · [Empty read and validation](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:553) · [Consumption](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:612) · [Stock checksum and sequence diagnostics](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:691) | At the rejection site, before consumption, capture TX/RX provenance, validity, the failing predicate, both queues’ producer/consumer pointers with `SWAP_RX` resolved, and the offending slot header. Capture the first unread slot separately when valid. |
| Instrumentation · High | **Earlier firmware explanations disappear.** During `POLL_BOOTUP`, stock handles `UCODE_LIBOS_PRINT` and `OS_ERROR_LOG`, including the Xid and error string. Rust counts them as other events and overwrites the buffer. Consuming either event alone does not cause the fast exit, but it can erase the reason for a subsequent `INIT_DONE` error. Stock also drains GSP logs and checks CrashCat health. | [Rust catch-all](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:462) · [Allocated log buffers](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2244) · [Stock boot allowlist](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1431) · [Xid and string](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:760) · [Stock log drain and health check](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1878) | Retain a bounded boot-event history with Xid/text and LibOS print payloads. Capture `LOGINIT`, `LOGRM`, kernel-log tails and available CrashCat evidence before teardown. |
| Instrumentation · Medium | **Park errno precedence is fixed for the executor failure.** `res.err().unwrap_or(-5)` preserves the mapped errno, although most `NvStatus` values still map to `EIO`. The raw-status note covers only an error returned by the traced executor. Post-init and unload fall outside `R595Step`, and unload failure takes precedence over an earlier post-init error in `res`. | [Snapshot call site](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2690) · [Errno mapping](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2024) · [Unload precedence](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2776) · [Park return](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2837) | Emit distinct raw statuses for guest-info, static-info, unload RPC and halt before cleanup can overwrite the evidence. |

exec
/bin/bash -lc 'git status --short' in /mnt/6tb/nvdriver
 succeeded in 0ms:
 M HANDOFF.md
 M kernel-open/nvidia/dma_adapter.c
 M kernel-open/nvidia/pci_adapter.c
 M kernel-open/nvidia/pci_adapter.h
 M kernel-open/nvidia/rmapi_node.c
 M reports/kernel-module-codegen-validation.json
 M reports/vm-adapter-iommu-serial.log
 M reports/vm-adapter-iommu-validation.json
 M reports/vm-adapter-serial.log
 M reports/vm-adapter-validation.json
 M reports/vm-rust-object-validation.json
 M src/nvidia/kernel/gsp_bringup.rs
 M src/nvidia/kernel/pci-fixtures.c
 M src/nvidia/kernel/pci_mock.h
 M src/nvidia/src/gpu.rs
 M src/nvidia/src/gpu/gsp_boot.rs
 M src/nvidia/src/gpu/gsp_image.rs
 M src/nvidia/src/gpu/gsp_rpc.rs
 M src/nvidia/src/gpu/gsp_sequencer.rs
 M src/nvidia/src/gpu/gsp_transport.rs
 M src/nvidia/src/gpu/gsp_ucode.rs
 M tests/dma-mock/fixture.c
 M tools/check_kernel_module.py
 M tools/test_native_compute.sh
 M tools/test_timeout_runtime.sh
 M tools/validate_all.sh
 M tools/vm/build_initramfs.sh
 M tools/vm/run_guest.py
 M tools/vm/verify_rust_guest.py
?? licenses/gsp-gb202-bindata-mit.txt
?? reports/blackwell-gb202-r595-attempt-1-analysis.md
?? reports/blackwell-gb202-r595-attempt-serial.log
?? reports/blackwell-rtxpro6000-bench-quick-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-baseline.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run1-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run1.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run2-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run2.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run3-contended.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt-run3.json
?? reports/blackwell-rtxpro6000-bench-stock595-iommu-pt.json
?? reports/blackwell-rtxpro6000-cloud-trial-plan.md
?? reports/blackwell-rtxpro6000-codex-reviews.md
?? reports/blackwell-rtxpro6000-h2d-sweep-boot3.json
?? reports/blackwell-rtxpro6000-h2d-sweep-idle.json
?? reports/blackwell-rtxpro6000-hymt3-stock595-baseline.json
?? reports/blackwell-rtxpro6000-hymt3-stock595-iommu-pt-contended.json
?? reports/blackwell-rtxpro6000-hymt3-stock595-iommu-pt.json
?? reports/blackwell-rtxpro6000-iommu-pt-comparison-contended.md
?? reports/blackwell-rtxpro6000-iommu-pt-comparison.md
?? reports/blackwell-rtxpro6000-link-watch-boot3.log
?? reports/blackwell-rtxpro6000-link-watch-busy.log
?? reports/blackwell-rtxpro6000-link-watch-idle.log
?? reports/blackwell-rtxpro6000-pcie-gen1-finding.md
?? reports/blackwell-rtxpro6000-phase0.md
?? reports/blackwell-rtxpro6000-resume.md
?? reports/codex-review-r595-round1.md
?? reports/codex-review-r595-round10.md
?? reports/codex-review-r595-round11.md
?? reports/codex-review-r595-round12.md
?? reports/codex-review-r595-round13.md
?? reports/codex-review-r595-round14.md
?? reports/codex-review-r595-round2.md
?? reports/codex-review-r595-round3.md
?? reports/codex-review-r595-round4.md
?? reports/codex-review-r595-round5.md
?? reports/codex-review-r595-round6.md
?? reports/codex-review-r595-round7.md
?? reports/codex-review-r595-round8.md
?? reports/codex-review-r595-round9.md
?? reports/oracle-gsp-595.json
?? run-attempt.sh
?? src/nvidia/src/gpu/gsp_boot_args.rs
?? src/nvidia/src/gpu/gsp_boot_gb20x.rs
?? src/nvidia/src/gpu/gsp_boot_gb20x/
?? src/nvidia/src/gpu/gsp_boot_r595.rs
?? src/nvidia/src/gpu/gsp_boot_r595/
?? src/nvidia/src/gpu/gsp_fsp.rs
?? src/nvidia/src/gpu/gsp_fsp/
?? src/nvidia/src/gpu/gsp_guest_info_595.rs
?? src/nvidia/src/gpu/gsp_msgq.rs
?? src/nvidia/src/gpu/gsp_msgq/
?? src/nvidia/src/gpu/gsp_queues.rs
?? src/nvidia/src/gpu/gsp_registry_595.rs
?? src/nvidia/src/gpu/gsp_static_info_595.rs
?? src/nvidia/src/gpu/gsp_sysinfo_595.rs
?? src/nvidia/src/gpu/gsp_sysinfo_595/
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_hash.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_image.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_pkey.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_sig.bin
?? src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod.bin
?? src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod_desc.bin
?? tools/.validate_nolive.sh
?? tools/blackwell/
?? tools/extract_bindata_595.py
?? tools/oracle_gsp_595.py

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '20,180p;296,630p;827,1120p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba src/nvidia/src/gpu/gsp_msgq.rs' in /mnt/6tb/nvdriver
 succeeded in 0ms:
    20	//! kernel has neither Booter Load nor the FSP path yet, and no real `GspSystemInfo` /
    21	//! registry payloads, so it refuses the R595 boot before allocating anything
    22	//! (`kernel/gsp_bringup.rs::r595_bootstrap_available`). Tests drive this module against
    23	//! a simulated GSP-RM.
    24	
    25	use super::gsp_boot::GspFirmwareChipFamily;
    26	use super::gsp_boot_args::{write_init_args, LibosVersion, LIBOS_INIT_ARGS_BYTES, MAX_LOG_REGIONS};
    27	use super::gsp_msgq::{GspRpcQueue, QueueMem, ELEMENT_BUF_BYTES, RX_HISTORY};
    28	use super::gsp_queues::{
    29	    copy_bytes_novec, zero_bytes_novec, GspArgumentsCached595, SharedQueueLayout,
    30	    MSGQ_FLAGS_SWAP_RX, QUEUE_ELEMENT_ALIGN_LOG2, QUEUE_ELEMENT_HDR_SIZE, QUEUE_ELEMENT_SIZE_MIN,
    31	    QUEUE_HEADER_ALIGN_LOG2, RM_PAGE_SIZE,
    32	};
    33	use super::gsp_rpc::{event, func, RpcHeader, NV_PGSP_QUEUE_HEAD_0, RPC_HEADER_BYTES};
    34	use super::gsp_sequencer::{Deadline, SequencerHost};
    35	
    36	/// `rpcRecvPoll` timeout on silicon: `defaultus + defaultus / 2` with the Linux graphics
    37	/// `defaultus` of 4 s (`osGetTimeoutParams`).
    38	pub const RPC_RECV_TIMEOUT_US: u64 = 6_000_000;
    39	use nv_rs_abi::NvStatus;
    40	
    41	const NV_ERR_TIMEOUT: NvStatus = NvStatus(0x65);
    42	const RPC_OFF: usize = QUEUE_ELEMENT_HDR_SIZE as usize;
    43	const PAYLOAD_OFF: usize = RPC_OFF + RPC_HEADER_BYTES;
    44	/// Offset of an RPC payload in a received element.
    45	pub(crate) const PAYLOAD_OFF_PUB: usize = PAYLOAD_OFF;
    46	
    47	/// Bus addresses of the boot memory (all coherent sysmem).
    48	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    49	pub struct R595BootDma {
    50	    /// Bus address of the shared queue block's first page (`sharedMemPA` in RMARGS: the page
    51	    /// table GSP reads). With [`prepare_r595_boot_memory`] the block is contiguous; with
    52	    /// [`prepare_r595_boot_memory_paged`] each page has its own address.
    53	    pub queue_block: u64,
    54	    /// LibOS init-argument page (`LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX`).
    55	    pub libos_args: u64,
    56	    /// `RMARGS` page (`GSP_ARGUMENTS_CACHED`, 0x1000).
    57	    pub rmargs: u64,
    58	    /// Log buffers in `gsp_boot_args::log_regions` order; unused slots ignored.
    59	    pub logs: [u64; MAX_LOG_REGIONS],
    60	    /// 4 KiB RM state-monitor page (`kgspAllocRmStateMonitorBuffer`), 0 if none.
    61	    pub state_monitor: u64,
    62	}
    63	
    64	/// Fills the boot memory GSP-RM reaches through LibOS and sets up `q`, the CPU queue state
    65	/// (an out-parameter so the kernel can keep it in its heap workspace).
    66	/// `queue` is the zeroed shared block; `libos_page` / `rmargs_page` are the CPU images of
    67	/// those two pages for the caller to place at `dma.libos_args` / `dma.rmargs`. The log
    68	/// buffers are prepared separately with `gsp_boot_args::init_log_buffer`.
    69	#[inline(never)]
    70	#[allow(clippy::too_many_arguments)]
    71	pub fn prepare_r595_boot_memory(
    72	    family: GspFirmwareChipFamily,
    73	    layout: &SharedQueueLayout,
    74	    dma: &R595BootDma,
    75	    gpu_instance: u32,
    76	    queue: &mut (impl QueueMem + ?Sized),
    77	    libos_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
    78	    rmargs_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
    79	    q: &mut GspRpcQueue,
    80	) -> Result<(), NvStatus> {
    81	    let base = dma.queue_block;
    82	    prepare_r595_boot_memory_paged(
    83	        family,
    84	        layout,
    85	        dma,
    86	        gpu_instance,
    87	        queue,
    88	        libos_page,
    89	        rmargs_page,
    90	        q,
    91	        &|i| base + i * RM_PAGE_SIZE,
    92	    )
    93	}
    94	
    95	/// [`prepare_r595_boot_memory`] for a queue block whose pages are not contiguous
    96	/// (`GspMsgQueuesInit` allows a non-contiguous `pQueueMemDesc`): `page_pa(i)` is the bus
    97	/// address of page `i`, and `dma.queue_block` must equal `page_pa(0)`.
    98	#[inline(never)]
    99	#[allow(clippy::too_many_arguments)]
   100	pub fn prepare_r595_boot_memory_paged(
   101	    family: GspFirmwareChipFamily,
   102	    layout: &SharedQueueLayout,
   103	    dma: &R595BootDma,
   104	    gpu_instance: u32,
   105	    queue: &mut (impl QueueMem + ?Sized),
   106	    libos_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
   107	    rmargs_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
   108	    q: &mut GspRpcQueue,
   109	    page_pa: &dyn Fn(u64) -> u64,
   110	) -> Result<(), NvStatus> {
   111	    let v = LibosVersion::for_family(family).ok_or(NvStatus::NOT_SUPPORTED)?;
   112	    if page_pa(0) != dma.queue_block {
   113	        return Err(NvStatus::INVALID_ARGUMENT);
   114	    }
   115	    if (queue.len() as u64) < layout.total_bytes() {
   116	        return Err(NvStatus::INVALID_ARGUMENT);
   117	    }
   118	    // Page table: one bus address per 4 KiB page, `pageTableEntryCount` entries.
   119	    for i in 0..u64::from(layout.page_table_entry_count) {
   120	        let pa = page_pa(i);
   121	        queue
   122	            .write((i * 8) as usize, &pa.to_le_bytes())
   123	            .ok_or(NvStatus::INVALID_ARGUMENT)?;
   124	    }
   125	    q.reset();
   126	    q.msgq
   127	        .tx_create(
   128	            queue,
   129	            layout.cmdq_offset() as usize,
   130	            layout.cmdq_size as u32,
   131	            QUEUE_ELEMENT_SIZE_MIN as u32,
   132	            QUEUE_HEADER_ALIGN_LOG2,
   133	            QUEUE_ELEMENT_ALIGN_LOG2,
   134	            MSGQ_FLAGS_SWAP_RX,
   135	        )
   136	        .map_err(|_| NvStatus::INVALID_ARGUMENT)?;
   137	    zero_bytes_novec(rmargs_page);
   138	    // `gpu_instance` is RM's enumeration index (`pGpu->gpuInstance`), 0 for the first GPU.
   139	    let args = GspArgumentsCached595::normal_boot(
   140	        layout,
   141	        dma.queue_block,
   142	        gpu_instance,
   143	        dma.state_monitor,
   144	    )
   145	    .encode();
   146	    copy_bytes_novec(rmargs_page, &args);
   147	    write_init_args(
   148	        libos_page,
   149	        v,
   150	        |i| dma.logs.get(i).copied().unwrap_or(0),
   151	        dma.rmargs,
   152	    );
   153	    Ok(())
   154	}
   155	
   156	/// `NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE` (pascal/gp102 `dev_fb.h`).
   157	pub const NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE: u32 = 0x0010_0ce0;
   158	/// `NV_USABLE_FB_SIZE_IN_MB` = `NV_PGC6_AON_SECURE_SCRATCH_GROUP_42` (ampere/ga102), MiB
   159	/// published by VBIOS devinit.
   160	pub const NV_USABLE_FB_SIZE_IN_MB: u32 = 0x0011_83a4;
   161	
   162	/// `kmemsysReadUsableFbSize_HAL` as 595 binds it: `_GP102` on TU10x/TU11x/GA100
   163	/// (`LOWER_MAG << (LOWER_SCALE + 20)`, 15/16 with ECC), `_GA102` on GA102 and later,
   164	/// including GB202 (`NV_USABLE_FB_SIZE_IN_MB << 20`). A zero size is an error rather than
   165	/// a guess: the WPR layout is computed from it.
   166	pub fn usable_fb_size_595(
   167	    family: GspFirmwareChipFamily,
   168	    read32: &mut impl FnMut(u32) -> Result<u32, NvStatus>,
   169	) -> Result<u64, NvStatus> {
   170	    let size = match family {
   171	        GspFirmwareChipFamily::Tu10x
   172	        | GspFirmwareChipFamily::Tu11x
   173	        | GspFirmwareChipFamily::Ga100 => {
   174	            let v = read32(NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE)?;
   175	            let scale = v & 0xf;
   176	            let mag = u64::from((v >> 4) & 0x3f);
   177	            let size = mag << (scale + 20);
   178	            if (v >> 30) & 1 == 1 {
   179	                size / 16 * 15
   180	            } else {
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
   345	        {
   346	            return Ok(());
   347	        }
   348	        host.delay_us(10);
   349	    }
   350	    Err(NV_ERR_TIMEOUT)
   351	}
   352	
   353	/// What [`wait_for_rm_init_done_r595`] saw before `GSP_INIT_DONE`.
   354	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   355	pub struct R595InitDone {
   356	    /// `GSP_POST_NOCAT_RECORD` events (not decoded: the 595 record layout differs from
   357	    /// `GspPostNocatRecord`).
   358	    pub nocat_records_seen: u32,
   359	    /// Other events, including `GSP_RUN_CPU_SEQUENCER`, for which 595's
   360	    /// `_kgspProcessRpcEvent` has no handler, and an `INIT_DONE` with a nonzero sequence.
   361	    pub other_events: u32,
   362	    /// `rpc_init_done_v17_00.bIsD3Hot` (stock reports it for GC6 / RTD3 exit).
   363	    pub is_d3hot: bool,
   364	    /// Last `rpc_gsp_lockdown_notice_v17_00.bLockdownEngaging` (`pKernelGsp->bInLockdown`):
   365	    /// while set, some GSP registers (interrupt status/control) are not accessible.
   366	    pub in_lockdown: bool,
   367	    /// `PFM_REQ_HNDLR_STATE_SYNC_CALLBACK` events. Stock forwards platform state (e.g.
   368	    /// SMBPBI sensor limits) to the PFM handler; that handler does not exist here.
   369	    pub pfm_state_sync_events: u32,
   370	    /// `pRpc->sequence` after the init RPCs: the sequence the next `_issueRpcAndWait`
   371	    /// (e.g. `UNLOADING_GUEST_DRIVER`) uses. 0 unless the registry needed continuations.
   372	    pub next_rpc_sequence: u32,
   373	    /// `PMU_HALTED` / `FORCED_DRIVER_SHUTDOWN` seen during the wait. Stock marks the GPU
   374	    /// for reset on these; the wait itself goes on (the caller must keep the reset
   375	    /// requirement even if the later unload halts GSP cleanly).
   376	    pub reset_required_events: u32,
   377	    /// `GSP_LOAD_EXEC_GENERIC_BOOTLOADER` / `GSP_LOAD_EXEC_HS_BINARY` requests seen (not
   378	    /// serviced), and the function of the last one.
   379	    pub load_exec_requests: u32,
   380	    pub last_load_exec: u32,
   381	}
   382	
   383	/// `kgspWaitForRmInitDone` → `rpcRecvPoll(INIT_DONE, sequence 0)`: process events until
   384	/// `GSP_INIT_DONE` with sequence 0. The two host-service boot events
   385	/// (`GSP_LOAD_EXEC_GENERIC_BOOTLOADER`, `GSP_LOAD_EXEC_HS_BINARY`) need ucode loading
   386	/// this driver does not have; they end the wait with `NOT_SUPPORTED` instead of leaving
   387	/// GSP-RM waiting on a host that will never answer.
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
   403	                if let Some(r) = init_done_event(&mut done, rpc, plen, elem) {
   404	                    return r;
   405	                }
   406	            }
   407	            None => {
   408	                if deadline.expired(host) {
   409	                    break;
   410	                }
   411	                host.delay_us(10);
   412	                continue;
   413	            }
   414	        }
   415	        // An event: it spends budget too, so a GSP that only streams events times out.
   416	        if deadline.expired(host) {
   417	            break;
   418	        }
   419	    }
   420	    // Final drain: records already queued at the deadline (e.g. the vCPU was descheduled)
   421	    // are still processed, at most one queue's worth so new arrivals cannot extend it.
   422	    for _ in 0..FINAL_DRAIN_RECORDS {
   423	        match recv_rpc_r595(q, mem, elem)? {
   424	            Some((rpc, plen)) => {
   425	                if let Some(r) = init_done_event(&mut done, rpc, plen, elem) {
   426	                    return r;
   427	                }
   428	            }
   429	            None => break,
   430	        }
   431	    }
   432	    Err(NV_ERR_TIMEOUT)
   433	}
   434	
   435	/// Upper bound of the final drain: the status queue holds at most this many messages.
   436	pub(crate) const FINAL_DRAIN_RECORDS: u32 = 64;
   437	
   438	/// One event during the INIT_DONE wait; `Some` ends the wait.
   439	fn init_done_event(
   440	    done: &mut R595InitDone,
   441	    rpc: RpcHeader,
   442	    plen: usize,
   443	    elem: &[u8; ELEMENT_BUF_BYTES],
   444	) -> Option<Result<R595InitDone, NvStatus>> {
   445	    match rpc.function {
   446	        event::GSP_INIT_DONE if rpc.sequence == 0 => {
   447	            if rpc.rpc_result != 0 {
   448	                return Some(Err(NvStatus(rpc.rpc_result)));
   449	            }
   450	            // A real reply carries `rpc_init_done_v17_00`; stock reads it unchecked.
   451	            if plen < 1 {
   452	                return Some(Err(NvStatus(0x25))); // NV_ERR_INVALID_DATA
   453	            }
   454	            done.is_d3hot = elem[PAYLOAD_OFF] != 0;
   455	            return Some(Ok(*done));
   456	        }
   457	        event::GSP_LOCKDOWN_NOTICE if plen >= 1 => {
   458	            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
   459	        }
   460	        event::PFM_REQ_HNDLR_STATE_SYNC_CALLBACK => {
   461	            done.pfm_state_sync_events = done.pfm_state_sync_events.saturating_add(1);
   462	        }
   463	        // Host-service requests. Stock `_kgspProcessRpcEvent` logs a failed handler and keeps
   464	        // polling ("soldier on"); on GB202 the generic-bootloader handler itself is the
   465	        // unsupported stub. The HS-binary service (`kgspLoadAndExecuteHsBinary_GA102`) is
   466	        // not implemented here: the request is recorded (attempt-1 candidate) and the wait
   467	        // goes on, so a GSP that depends on it ends in the INIT_DONE timeout with evidence.
   468	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   469	            done.load_exec_requests = done.load_exec_requests.saturating_add(1);
   470	            done.last_load_exec = rpc.function;
   471	        }
   472	        event::GSP_POST_NOCAT_RECORD => {
   473	            done.nocat_records_seen = done.nocat_records_seen.saturating_add(1);
   474	        }
   475	        f if is_fatal_event(f) => {
   476	            done.reset_required_events = done.reset_required_events.saturating_add(1);
   477	        }
   478	        _ => done.other_events = done.other_events.saturating_add(1),
   479	    }
   480	    None
   481	}
   482	
   483	/// `NV_PFALCON_FALCON_MAILBOX0` of GSP and the LibOS "processor suspended" flag
   484	/// (`INTERRUPT_PROCESSOR_SUSPENDED_VALUE`, `kernel_gsp_tu102.c`).
   485	const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
   486	const PROCESSOR_SUSPENDED: u32 = 0x8000_0000;
   487	/// GSP `NV_PRISCV_RISCV_CPUCTL` and its `HALTED` bit (4:4, ampere `dev_riscv_pri.h`).
   488	const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
   489	const CPUCTL_HALTED: u32 = 1 << 4;
   490	
   491	/// A register value that is real data: not all ones (dead bus / surprise removal) and not
   492	/// a PRI error code (`0xbadXXXXX`, the family stock's checked reads flag).
   493	pub const fn valid_reg_read(v: u32) -> bool {
   494	    v != u32::MAX && (v & 0xfff0_0000) != 0xbad0_0000
   495	}
   496	
   497	/// Idle-poll budgets (10 µs each) for [`unload_gsp_rm_r595`].
   498	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   499	pub struct R595UnloadPolls {
   500	    pub send: u32,
   501	    pub reply: u32,
   502	    pub suspend: u32,
   503	    pub halt: u32,
   504	}
   505	
   506	impl R595UnloadPolls {
   507	    /// Reply: `_issueRpcAndWait` grants `defaultus + defaultus / 2` (6 s with the Linux
   508	    /// graphics default); suspend and halt: `GPU_TIMEOUT_DEFAULT` (4 s).
   509	    pub const SILICON: Self = Self {
   510	        send: 100_000,
   511	        reply: 600_000,
   512	        suspend: 400_000,
   513	        halt: 400_000,
   514	    };
   515	}
   516	
   517	/// `kgspUnloadRm` (normal unload) for GSP-RM booted by FSP: `UNLOADING_GUEST_DRIVER`
   518	/// (`rpc_unloading_guest_driver_v1F_07` = {bInPMTransition 0, bGc6Entering 0, newLevel 0})
   519	/// sent with `_issueRpcAndWait` (header sequence `sequence`, the RPC counter), wait for
   520	/// its reply (events in between are dropped), `kgspWaitForProcessorSuspend_TU102`
   521	/// (`MAILBOX0 & 0x8000_0000`), then `kgspTeardown_GH100` (`kflcnWaitForHaltRiscv_GA102`:
   522	/// `CPUCTL.HALTED`). Stock logs the RPC failure but still waits; so does this.
   523	/// `halted` reports whether `HALTED` was observed, independent of the RPC outcome: only
   524	/// a halted core lets the caller hand its DMA buffers back.
   525	#[inline(never)]
   526	#[allow(clippy::too_many_arguments)]
   527	pub fn unload_gsp_rm_r595<H: SequencerHost>(
   528	    host: &mut H,
   529	    q: &mut GspRpcQueue,
   530	    mem: &mut (impl QueueMem + ?Sized),
   531	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   532	    st: &mut R595Rpc,
   533	    polls: R595UnloadPolls,
   534	) -> R595Unload {
   535	    // bInPMTransition, bGc6Entering, pad, newLevel. `_issueRpcAndWait`: refused without a
   536	    // send once fatal (RESET_REQUIRED), stock result mapping, first matching reply wins.
   537	    let payload = [0u8; 8];
   538	    let rpc_status = issue_rpc_and_wait_r595(
   539	        host,
   540	        q,
   541	        mem,
   542	        elem,
   543	        st,
   544	        func::UNLOADING_GUEST_DRIVER,
   545	        &payload,
   546	        polls.send,
   547	        polls.reply,
   548	    )
   549	    .map(|_| ());
   550	    // An all-ones read is a dead bus or PRI error, never a valid flag.
   551	    let mut suspended = false;
   552	    for _ in 0..polls.suspend.max(1) {
   553	        match host.read32(NV_PGSP_FALCON_MAILBOX0) {
   554	            Ok(v) if valid_reg_read(v) && v & PROCESSOR_SUSPENDED != 0 => {
   555	                suspended = true;
   556	                break;
   557	            }
   558	            Ok(_) => host.delay_us(10),
   559	            Err(_) => break,
   560	        }
   561	    }
   562	    let mut halted = false;
   563	    let mut halt_status = Err(NV_ERR_TIMEOUT);
   564	    for _ in 0..polls.halt.max(1) {
   565	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
   566	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
   567	                halted = true;
   568	                halt_status = Ok(());
   569	                break;
   570	            }
   571	            Ok(_) => host.delay_us(10),
   572	            Err(e) => {
   573	                halt_status = Err(e);
   574	                break;
   575	            }
   576	        }
   577	    }
   578	    R595Unload {
   579	        // kgspUnloadRm returns the RPC status first, then the teardown status; the
   580	        // suspend wait's result is not part of it.
   581	        status: rpc_status.and(halt_status),
   582	        halted,
   583	        suspended,
   584	    }
   585	}
   586	
   587	/// Outcome of [`unload_gsp_rm_r595`].
   588	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   589	pub struct R595Unload {
   590	    pub status: Result<(), NvStatus>,
   591	    /// A valid `CPUCTL.HALTED` read was observed: the core no longer runs and DMA may be
   592	    /// released.
   593	    pub halted: bool,
   594	    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
   595	    pub suspended: bool,
   596	}
   597	
   598	/// `NV_ERR_GENERIC`, `NV_ERR_RESET_REQUIRED`.
   599	pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xffff);
   600	pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
   601	/// `NV_VGPU_MSG_RESULT_RPC_API_CONTROL_NOT_SUPPORTED` and the VMIOP result range base
   602	/// (`DRF_BASE(NV_VGPU_MSG_RESULT__VMIOP)`).
   603	const RPC_API_CONTROL_NOT_SUPPORTED: u32 = 0xff10_0009;
   604	const VMIOP_RESULT_BASE: u32 = 0xff00_0000;
   605	
   606	/// `_issueRpcAndWait`'s reply mapping: success, the API-control "not supported" result
   607	/// as-is, NV status codes below the VMIOP range as-is, every VMIOP result as generic.
   608	pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
   609	    if r == 0 {
   610	        Ok(())
   611	    } else if r == RPC_API_CONTROL_NOT_SUPPORTED || r < VMIOP_RESULT_BASE {
   612	        Err(NvStatus(r))
   613	    } else {
   614	        Err(NV_ERR_GENERIC)
   615	    }
   616	}
   617	
   618	/// `_issueRpcAndWait`'s send mapping: an exhausted `BUSY_RETRY` becomes generic.
   619	pub fn map_send_error(e: NvStatus) -> NvStatus {
   620	    if e == super::gsp_msgq::status::BUSY_RETRY {
   621	        NV_ERR_GENERIC
   622	    } else {
   623	        e
   624	    }
   625	}
   626	
   627	/// Events after which stock sets `bFatalError` and sends no further RPC
   628	/// (`_kgspRpcGspEventPmuHalted`, `_kgspRpcGspForcedDriverShutdown`).
   629	pub const fn is_fatal_event(function: u32) -> bool {
   630	    function == event::PMU_HALTED || function == event::FORCED_DRIVER_SHUTDOWN
   827	    /// Nothing points the device at the buffers (no COT handed to FSP), or GSP is
   828	    /// confirmed halted by a valid `CPUCTL` read: free them.
   829	    Release,
   830	    /// The COT may have been published and the halt is unconfirmed: contain (clear bus
   831	    /// mastering, whatever its result), keep every buffer owned, latch recovery.
   832	    Park,
   833	}
   834	
   835	/// The ownership decision `boot_gsp_rm_r595` applies after an attempt. `engine_reset`
   836	/// is a confirmed engine reset (never true on Blackwell: an FSP-started GSP cannot be
   837	/// falcon-reset). A failed bus-master clear does not change the decision.
   838	pub const fn r595_teardown(cot_sent: bool, halted: bool, engine_reset: bool) -> R595Teardown {
   839	    if !cot_sent || halted || engine_reset {
   840	        R595Teardown::Release
   841	    } else {
   842	        R595Teardown::Park
   843	    }
   844	}
   845	
   846	/// The architecture-specific part of the boot around the init RPCs.
   847	pub trait R595Bootstrap<H> {
   848	    /// Up to the point where 595 queues the init RPCs: TU10x–AD10x reset into RISC-V,
   849	    /// program the LibOS mailboxes and run Booter Load; GH100+ send the FSP boot commands
   850	    /// and wait for the GSP target mask.
   851	    fn start(&mut self, host: &mut H) -> Result<(), NvStatus>;
   852	    /// After the init RPCs are queued: TU10x–AD10x program `FALCON_OS` and check the
   853	    /// RISC-V core is active; GH100+ wait for lockdown release and check FMC errors.
   854	    fn confirm_running(&mut self, host: &mut H) -> Result<(), NvStatus>;
   855	}
   856	
   857	/// Payloads of the two init RPCs (`GspSystemInfo`, packed registry table).
   858	#[derive(Clone, Copy, Debug)]
   859	pub struct R595InitRpcs<'a> {
   860	    pub system_info: &'a [u8],
   861	    pub registry: &'a [u8],
   862	}
   863	
   864	/// Steps 3–6, after [`prepare_r595_boot_memory`] and the WPR metadata are in place.
   865	#[inline(never)]
   866	#[allow(clippy::too_many_arguments)]
   867	pub fn execute_gsp_boot_r595<H: SequencerHost>(
   868	    host: &mut H,
   869	    bootstrap: &mut impl R595Bootstrap<H>,
   870	    init_rpcs: R595InitRpcs<'_>,
   871	    q: &mut GspRpcQueue,
   872	    mem: &mut (impl QueueMem + ?Sized),
   873	    layout: &SharedQueueLayout,
   874	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   875	    polls: R595Polls,
   876	) -> Result<R595InitDone, NvStatus> {
   877	    let mut step = R595Step::Start;
   878	    execute_gsp_boot_r595_traced(
   879	        host, bootstrap, init_rpcs, q, mem, layout, elem, polls, &mut step,
   880	    )
   881	}
   882	
   883	/// Where [`execute_gsp_boot_r595_traced`] was when it returned (the failing step on error).
   884	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   885	#[repr(u32)]
   886	pub enum R595Step {
   887	    #[default]
   888	    Start = 1,
   889	    SendSystemInfo = 2,
   890	    SendRegistry = 3,
   891	    ConfirmRunning = 4,
   892	    LinkStatusQueue = 5,
   893	    WaitInitDone = 6,
   894	    Done = 7,
   895	}
   896	
   897	/// [`execute_gsp_boot_r595`] that also reports the step it reached, so a failure can be
   898	/// attributed without a debugger (attempt-1 analysis).
   899	#[inline(never)]
   900	#[allow(clippy::too_many_arguments)]
   901	pub fn execute_gsp_boot_r595_traced<H: SequencerHost>(
   902	    host: &mut H,
   903	    bootstrap: &mut impl R595Bootstrap<H>,
   904	    init_rpcs: R595InitRpcs<'_>,
   905	    q: &mut GspRpcQueue,
   906	    mem: &mut (impl QueueMem + ?Sized),
   907	    layout: &SharedQueueLayout,
   908	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   909	    polls: R595Polls,
   910	    step: &mut R595Step,
   911	) -> Result<R595InitDone, NvStatus> {
   912	    *step = R595Step::Start;
   913	    bootstrap.start(host)?;
   914	    *step = R595Step::SendSystemInfo;
   915	    // `kgspSendInitRpcs`: both asynchronous, RPC sequence 0.
   916	    send_rpc_r595(
   917	        host,
   918	        q,
   919	        mem,
   920	        elem,
   921	        func::GSP_SET_SYSTEM_INFO,
   922	        init_rpcs.system_info,
   923	        0,
   924	        polls.send,
   925	    )?;
   926	    // `rpcSetRegistry_v17_00`: a table larger than one RPC goes out as
   927	    // `_issueRpcAsyncLarge` (first record + CONTINUATION_RECORDs, counted sequences).
   928	    let mut rpc_sequence = 0u32;
   929	    *step = R595Step::SendRegistry;
   930	    send_rpc_large_r595(
   931	        host,
   932	        q,
   933	        mem,
   934	        elem,
   935	        func::SET_REGISTRY,
   936	        init_rpcs.registry,
   937	        &mut rpc_sequence,
   938	        polls.send,
   939	    )?;
   940	    *step = R595Step::ConfirmRunning;
   941	    bootstrap.confirm_running(host)?;
   942	    *step = R595Step::LinkStatusQueue;
   943	    link_status_queue_r595(host, q, mem, layout, polls.link)?;
   944	    *step = R595Step::WaitInitDone;
   945	    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
   946	    done.next_rpc_sequence = rpc_sequence;
   947	    *step = R595Step::Done;
   948	    Ok(done)
   949	}
   950	
   951	/// Words of [`r595_failure_snapshot`].
   952	pub const R595_SNAPSHOT_WORDS: usize = 24;
   953	
   954	/// Read-only evidence after a failed R595 boot step, in note order:
   955	/// step, status, MAILBOX0, MAILBOX1, RISCV_CPUCTL, HWCFG2, GSP-FMC error scratch, FSP boot
   956	/// scratch, then the queue element in `elem` (the last one sent or received): element
   957	/// `seqNum`, `elemCount`, RPC `header_version`, `length`, `function`, `rpc_result`
   958	/// (shared TX/RX scratch: it may be the last record sent, or one already consumed), then
   959	/// the queue state: `last_rx_reject`, the four `MsgqEndpoint::pointers`, records received,
   960	/// and the last [`RX_HISTORY`] received RPC functions (oldest first).
   961	/// An unreadable register reads as 0xffff_ffff.
   962	pub fn r595_failure_snapshot<H: SequencerHost>(
   963	    h: &mut H,
   964	    step: R595Step,
   965	    status: NvStatus,
   966	    elem: &[u8; ELEMENT_BUF_BYTES],
   967	    q: &GspRpcQueue,
   968	) -> [u32; R595_SNAPSHOT_WORDS] {
   969	    use super::gsp_boot_gb20x::{NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR, NV_PGSP_FALCON_MAILBOX1};
   970	    let mut rd = |a: u32| h.read32(a).unwrap_or(u32::MAX);
   971	    let w = |o: usize| u32::from_le_bytes([elem[o], elem[o + 1], elem[o + 2], elem[o + 3]]);
   972	    let ptr = q.msgq.pointers();
   973	    // Ring slot of the i-th oldest of the last RX_HISTORY records.
   974	    let hist = |i: usize| (q.rx_records as usize + i) % RX_HISTORY;
   975	    [
   976	        step as u32,
   977	        status.0,
   978	        rd(NV_PGSP_FALCON_MAILBOX0),
   979	        rd(NV_PGSP_FALCON_MAILBOX1),
   980	        rd(NV_PGSP_RISCV_CPUCTL),
   981	        rd(super::gsp_fsp::NV_PGSP_FALCON_HWCFG2),
   982	        rd(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR),
   983	        rd(super::gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202),
   984	        w(0x24),
   985	        w(0x28),
   986	        w(RPC_OFF),
   987	        w(RPC_OFF + 8),
   988	        w(RPC_OFF + 12),
   989	        w(RPC_OFF + 16),
   990	        q.last_rx_reject,
   991	        ptr[0],
   992	        ptr[1],
   993	        ptr[2],
   994	        ptr[3],
   995	        q.rx_records,
   996	        q.rx_history[hist(0)],
   997	        q.rx_history[hist(1)],
   998	        q.rx_history[hist(2)],
   999	        q.rx_history[hist(3)],
  1000	    ]
  1001	}
  1002	
  1003	/// Largest RPC (header + payload) one queue message carries: `gspMsgQueueGetMaxRpcSize`
  1004	/// = `queueElementSizeMax - queueElementHdrSize`.
  1005	pub const MAX_RPC_BYTES: usize = ELEMENT_BUF_BYTES - RPC_OFF;
  1006	
  1007	/// `_issueRpcAsync` / `_issueRpcAsyncLarge`. A payload that fits one message is sent with
  1008	/// RPC sequence 0 (`rpcSendMessage(pSequence = NULL)`) and leaves `sequence` alone.
  1009	/// Otherwise the first record carries `function` and the first `MAX_RPC_BYTES - header`
  1010	/// payload bytes, then `CONTINUATION_RECORD` (71) messages carry the rest; every record
  1011	/// takes `*sequence` and increments it (`pRpc->sequence++`).
  1012	#[inline(never)]
  1013	#[allow(clippy::too_many_arguments)]
  1014	pub fn send_rpc_large_r595<H: SequencerHost>(
  1015	    host: &mut H,
  1016	    q: &mut GspRpcQueue,
  1017	    mem: &mut (impl QueueMem + ?Sized),
  1018	    elem: &mut [u8; ELEMENT_BUF_BYTES],
  1019	    function: u32,
  1020	    payload: &[u8],
  1021	    sequence: &mut u32,
  1022	    polls: u32,
  1023	) -> Result<(), NvStatus> {
  1024	    let chunk = MAX_RPC_BYTES - RPC_HEADER_BYTES;
  1025	    if payload.len() <= chunk {
  1026	        return send_rpc_r595(host, q, mem, elem, function, payload, 0, polls);
  1027	    }
  1028	    let mut f = function;
  1029	    for part in payload.chunks(chunk) {
  1030	        // `_kgspRpcSendMessage` takes `pRpc->sequence++` before it sends, so a failed
  1031	        // record still consumes its sequence.
  1032	        let seq = *sequence;
  1033	        *sequence = sequence.wrapping_add(1);
  1034	        send_rpc_r595(host, q, mem, elem, f, part, seq, polls)?;
  1035	        f = func::CONTINUATION_RECORD;
  1036	    }
  1037	    Ok(())
  1038	}
  1039	
  1040	#[cfg(test)]
  1041	mod tests;

 succeeded in 0ms:
     1	//! LibOS `msgq` shared-memory queues and the GSP-RM message-element layer (595.99.02).
     2	//!
     3	//! Source of truth: NVIDIA `open-gpu-kernel-modules` 595.99.02 —
     4	//! `src/nvidia/src/libraries/msgq/msgq.c` (ported function by function into
     5	//! [`MsgqEndpoint`]) and `message_queue_cpu.c` `GspMsgQueueSendCommand` /
     6	//! `GspMsgQueueReceiveStatus` (non-Confidential-Computing path, [`GspRpcQueue`]).
     7	//! `tools/oracle_gsp_595.py` runs one scripted CPU<->GSP exchange through 595's own
     8	//! `msgq.c` and through this module and compares the whole shared block after every step.
     9	//!
    10	//! All queue state shared with GSP lives in one block reached through [`QueueMem`]
    11	//! (`mem`): offsets below are relative to it. Tests and the oracle use a plain byte
    12	//! slice; the kernel implements it over the coherent DMA block, touching only the
    13	//! words and entries the C touches, because GSP writes other parts of the same block
    14	//! concurrently. In the driver, `mem` is the shared queue block of
    15	//! [`super::gsp_queues::SharedQueueLayout`]; the command queue starts at `cmdq_offset()`
    16	//! and GSP-RM's status queue at `statq_offset()`.
    17	
    18	use super::gsp_queues::{copy_bytes_novec, zero_bytes_novec};
    19	use super::gsp_queues::{
    20	    MsgqTxHeader, MSGQ_FLAGS_SWAP_RX, MSGQ_TX_HEADER_BYTES, MSGQ_VERSION, QUEUE_ELEMENT_HDR_SIZE,
    21	    QUEUE_ELEMENT_SIZE_MAX, QUEUE_ELEMENT_SIZE_MIN,
    22	};
    23	use nv_rs_abi::NvStatus;
    24	
    25	/// `nvstatuscodes.h` values this module returns.
    26	pub mod status {
    27	    use nv_rs_abi::NvStatus;
    28	    pub const BUSY_RETRY: NvStatus = NvStatus(0x03);
    29	    pub const INVALID_DATA: NvStatus = NvStatus(0x25);
    30	    pub const INVALID_PARAM_STRUCT: NvStatus = NvStatus(0x3a);
    31	    pub const INVALID_STATE: NvStatus = NvStatus(0x40);
    32	    pub const NOT_READY: NvStatus = NvStatus(0x55);
    33	    pub const GENERIC: NvStatus = NvStatus(0xffff);
    34	}
    35	
    36	const TX_WRITE_PTR: usize = 16; // offsetof(msgqTxHeader, writePtr)
    37	const MSGQ_MSG_SIZE_MIN: u32 = 16;
    38	const MSGQ_RX_HEADER_BYTES: u32 = 4;
    39	
    40	fn rd32(buf: &[u8], off: usize) -> Option<u32> {
    41	    Some(u32::from_le_bytes(buf.get(off..off + 4)?.try_into().ok()?))
    42	}
    43	
    44	/// The memory block holding both queues, as seen by the CPU. `None` = out of range or
    45	/// an access the backing could not perform.
    46	pub trait QueueMem {
    47	    /// Block size in bytes.
    48	    fn len(&self) -> usize;
    49	    /// One aligned shared 32-bit word (`volatile` access in the C).
    50	    fn rd32(&mut self, off: usize) -> Option<u32>;
    51	    fn wr32(&mut self, off: usize, v: u32) -> Option<()>;
    52	    /// Bulk copies of queue entries and headers.
    53	    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()>;
    54	    fn write(&mut self, off: usize, src: &[u8]) -> Option<()>;
    55	    /// Store fence before publishing a write pointer (`portAtomicMemoryFenceStore`).
    56	    fn fence(&mut self) {}
    57	    fn is_empty(&self) -> bool {
    58	        self.len() == 0
    59	    }
    60	}
    61	
    62	impl QueueMem for [u8] {
    63	    fn len(&self) -> usize {
    64	        <[u8]>::len(self)
    65	    }
    66	    fn rd32(&mut self, off: usize) -> Option<u32> {
    67	        rd32(self, off)
    68	    }
    69	    fn wr32(&mut self, off: usize, v: u32) -> Option<()> {
    70	        self.get_mut(off..off + 4)?
    71	            .copy_from_slice(&v.to_le_bytes());
    72	        Some(())
    73	    }
    74	    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {
    75	        let n = dst.len();
    76	        copy_bytes_novec(dst, self.get(off..off + n)?);
    77	        Some(())
    78	    }
    79	    fn write(&mut self, off: usize, src: &[u8]) -> Option<()> {
    80	        copy_bytes_novec(self.get_mut(off..off + src.len())?, src);
    81	        Some(())
    82	    }
    83	}
    84	
    85	fn read_tx_header(mem: &mut (impl QueueMem + ?Sized), off: usize) -> Option<MsgqTxHeader> {
    86	    let mut b = [0u8; MSGQ_TX_HEADER_BYTES];
    87	    mem.read(off, &mut b)?;
    88	    let f = |i: usize| rd32(&b, 4 * i);
    89	    Some(MsgqTxHeader {
    90	        version: f(0)?,
    91	        size: f(1)?,
    92	        msg_size: f(2)?,
    93	        msg_count: f(3)?,
    94	        write_ptr: f(4)?,
    95	        flags: f(5)?,
    96	        rx_hdr_off: f(6)?,
    97	        entry_off: f(7)?,
    98	    })
    99	}
   100	
   101	/// `Option<MsgqTxHeader>` whose all-zero bit pattern is `None`, so a `GspRpcQueue` in
   102	/// zero-filled kernel heap memory is already the `new()` state.
   103	#[derive(Clone, Copy, Debug, Default)]
   104	struct Linked {
   105	    hdr: MsgqTxHeader,
   106	    linked: bool,
   107	}
   108	
   109	impl Linked {
   110	    const NONE: Self = Self {
   111	        hdr: MsgqTxHeader {
   112	            version: 0,
   113	            size: 0,
   114	            msg_size: 0,
   115	            msg_count: 0,
   116	            write_ptr: 0,
   117	            flags: 0,
   118	            rx_hdr_off: 0,
   119	            entry_off: 0,
   120	        },
   121	        linked: false,
   122	    };
   123	    fn get(&self) -> Option<MsgqTxHeader> {
   124	        self.linked.then_some(self.hdr)
   125	    }
   126	    fn set(&mut self, v: Option<MsgqTxHeader>) {
   127	        match v {
   128	            Some(h) => {
   129	                self.hdr = h;
   130	                self.linked = true;
   131	            }
   132	            None => self.linked = false,
   133	        }
   134	    }
   135	}
   136	
   137	/// A location in the queue block standing in for a C pointer; `None` (NULL) is all-zero
   138	/// (`Option<NonZeroUsize>`). Real locations are never 0: they are header words at
   139	/// offset >= 0x10 inside a queue that itself starts after the page table.
   140	#[derive(Clone, Copy, Debug, Default)]
   141	struct Loc(Option<core::num::NonZeroUsize>);
   142	
   143	impl Loc {
   144	    const NONE: Self = Self(None);
   145	    fn from(v: Option<usize>) -> Self {
   146	        Self(v.and_then(core::num::NonZeroUsize::new))
   147	    }
   148	    fn get(&self) -> Option<usize> {
   149	        self.0.map(core::num::NonZeroUsize::get)
   150	    }
   151	}
   152	
   153	/// One end of a `msgq` pair (`msgqMetadata`): our TX queue plus the peer's TX queue we
   154	/// receive from. `Option<usize>` locations stand in for the C pointers, `None` = NULL.
   155	#[derive(Clone, Copy, Debug, Default)]
   156	pub struct MsgqEndpoint {
   157	    tx: Linked,
   158	    our_tx: usize,
   159	    tx_read_ptr: u32,
   160	    tx_free: u32,
   161	    rx: Linked,
   162	    their_tx: usize,
   163	    rx_read_ptr: u32,
   164	    rx_avail: u32,
   165	    rx_swapped: bool,
   166	    read_incoming: Loc,
   167	    write_incoming: Loc,
   168	    read_outgoing: Loc,
   169	}
   170	
   171	impl MsgqEndpoint {
   172	    pub const fn new() -> Self {
   173	        Self {
   174	            tx: Linked::NONE,
   175	            our_tx: 0,
   176	            tx_read_ptr: 0,
   177	            tx_free: 0,
   178	            rx: Linked::NONE,
   179	            their_tx: 0,
   180	            rx_read_ptr: 0,
   181	            rx_avail: 0,
   182	            rx_swapped: false,
   183	            read_incoming: Loc::NONE,
   184	            write_incoming: Loc::NONE,
   185	            read_outgoing: Loc::NONE,
   186	        }
   187	    }
   188	
   189	    /// Back to the `new()` state, field by field (no bulk store for the kernel gate).
   190	    pub fn reset(&mut self) {
   191	        self.tx.set(None);
   192	        self.our_tx = 0;
   193	        self.tx_read_ptr = 0;
   194	        self.tx_free = 0;
   195	        self.rx.set(None);
   196	        self.their_tx = 0;
   197	        self.rx_read_ptr = 0;
   198	        self.rx_avail = 0;
   199	        self.rx_swapped = false;
   200	        self.read_incoming = Loc::from(None);
   201	        self.write_incoming = Loc::from(None);
   202	        self.read_outgoing = Loc::from(None);
   203	    }
   204	
   205	    fn our_rx_hdr(&self) -> Option<usize> {
   206	        self.tx.get().map(|t| self.our_tx + t.rx_hdr_off as usize)
   207	    }
   208	
   209	    fn their_rx_hdr(&self) -> Option<usize> {
   210	        self.rx.get().map(|r| self.their_tx + r.rx_hdr_off as usize)
   211	    }
   212	
   213	    /// `msgqTxCreate`: our TX queue at `mem[off..off + size]`. `Err` carries the C status.
   214	    /// Arguments follow the C signature one for one.
   215	    #[allow(clippy::too_many_arguments)]
   216	    pub fn tx_create(
   217	        &mut self,
   218	        mem: &mut (impl QueueMem + ?Sized),
   219	        off: usize,
   220	        size: u32,
   221	        msg_size: u32,
   222	        hdr_align: u32,
   223	        entry_align: u32,
   224	        flags: u32,
   225	    ) -> Result<(), i32> {
   226	        if self.tx.get().is_some() {
   227	            return Err(-1);
   228	        }
   229	        if (off as u64) & ((1u64 << hdr_align.min(63)) - 1) != 0 {
   230	            return Err(-1);
   231	        }
   232	        let tx = MsgqTxHeader::create(size, msg_size, hdr_align, entry_align, flags).ok_or(-1)?;
   233	        if QueueMem::len(mem) < off + size as usize {
   234	            return Err(-1);
   235	        }
   236	        // Publish the header first; commit local state only once that worked, so a failed
   237	        // attempt can be retried on the same endpoint.
   238	        mem.write(off, &tx.encode()).ok_or(-1)?;
   239	        self.tx.set(Some(tx));
   240	        self.our_tx = off;
   241	        self.rx_avail = 0;
   242	        self.tx_free = tx.msg_count - 1;
   243	        self.rx_swapped = (flags & MSGQ_FLAGS_SWAP_RX != 0)
   244	            && self
   245	                .rx
   246	                .get()
   247	                .is_some_and(|r| r.flags & MSGQ_FLAGS_SWAP_RX != 0);
   248	        if self.rx_swapped {
   249	            self.read_outgoing = Loc::from(self.our_rx_hdr());
   250	            self.read_incoming = Loc::from(self.their_rx_hdr());
   251	        } else {
   252	            self.read_incoming = Loc::from(self.our_rx_hdr());
   253	            if self.rx.get().is_some() {
   254	                self.read_outgoing = Loc::from(self.their_rx_hdr());
   255	            }
   256	        }
   257	        Ok(())
   258	    }
   259	
   260	    /// `msgqRxLink`: the peer's TX queue at `mem[off..off + size]`.
   261	    pub fn rx_link(
   262	        &mut self,
   263	        mem: &mut (impl QueueMem + ?Sized),
   264	        off: usize,
   265	        size: u32,
   266	        msg_size: u32,
   267	    ) -> Result<(), i32> {
   268	        if self.rx.get().is_some() {
   269	            return Err(-1);
   270	        }
   271	        if msg_size < MSGQ_MSG_SIZE_MIN {
   272	            return Err(-2);
   273	        }
   274	        if msg_size > size {
   275	            return Err(-3);
   276	        }
   277	        let rx = read_tx_header(mem, off).ok_or(-5)?;
   278	        if (size as u64) < rx.entry_off as u64 + msg_size as u64 {
   279	            return Err(-6);
   280	        }
   281	        if rx.size != size {
   282	            return Err(-7);
   283	        }
   284	        if rx.msg_size != msg_size {
   285	            return Err(-8);
   286	        }
   287	        if rx.version != MSGQ_VERSION {
   288	            return Err(-9);
   289	        }
   290	        // Note: like the C, the entryOff bound uses *our* tx.rxHdrOff.
   291	        let our_rx_hdr_off = self.tx.get().map_or(0, |t| t.rx_hdr_off);
   292	        if (rx.rx_hdr_off as usize) < MSGQ_TX_HEADER_BYTES
   293	            || (rx.entry_off as u64) < our_rx_hdr_off as u64 + MSGQ_RX_HEADER_BYTES as u64
   294	            || rx.msg_count != (size - rx.entry_off) / msg_size
   295	        {
   296	            return Err(-10);
   297	        }
   298	        // Not in the C: the peer's read-pointer word must be aligned and lie between its
   299	        // header and its first entry, so a corrupt status-queue header cannot point our
   300	        // pointer reads/writes into message data.
   301	        if rx.rx_hdr_off % 4 != 0
   302	            || u64::from(rx.rx_hdr_off) + u64::from(MSGQ_RX_HEADER_BYTES) > u64::from(rx.entry_off)
   303	        {
   304	            return Err(-10);
   305	        }
   306	        let swapped = self
   307	            .tx
   308	            .get()
   309	            .is_some_and(|t| t.flags & MSGQ_FLAGS_SWAP_RX != 0)
   310	            && (rx.flags & MSGQ_FLAGS_SWAP_RX != 0);
   311	        let their_rx_hdr = off + rx.rx_hdr_off as usize;
   312	        let (read_outgoing, read_incoming) = if swapped {
   313	            (self.our_rx_hdr(), Some(their_rx_hdr))
   314	        } else {
   315	            (
   316	                Some(their_rx_hdr),
   317	                if self.tx.get().is_some() {
   318	                    self.our_rx_hdr()
   319	                } else {
   320	                    self.read_incoming.get()
   321	                },
   322	            )
   323	        };
   324	        // Publish our zero read pointer first; commit the link only if that worked, so a
   325	        // failed attempt can be retried (the C would report "already linked" forever).
   326	        mem.wr32(read_outgoing.ok_or(-12)?, 0).ok_or(-12)?;
   327	        self.rx.set(Some(rx));
   328	        self.their_tx = off;
   329	        self.rx_swapped = swapped;
   330	        self.write_incoming = Loc::from(Some(off + TX_WRITE_PTR));
   331	        self.read_outgoing = Loc::from(read_outgoing);
   332	        self.read_incoming = Loc::from(read_incoming);
   333	        self.rx_read_ptr = 0;
   334	        Ok(())
   335	    }
   336	
   337	    /// `msgqTxGetFreeSpace`.
   338	    pub fn tx_free_space(&mut self, mem: &mut (impl QueueMem + ?Sized)) -> u32 {
   339	        let (Some(tx), Some(ri)) = (self.tx.get(), self.read_incoming.get()) else {
   340	            return 0;
   341	        };
   342	        let Some(rp) = mem.rd32(ri) else { return 0 };
   343	        self.tx_read_ptr = rp;
   344	        if rp >= tx.msg_count {
   345	            return 0;
   346	        }
   347	        let mut free = rp
   348	            .wrapping_add(tx.msg_count)
   349	            .wrapping_sub(tx.write_ptr)
   350	            .wrapping_sub(1);
   351	        if free >= tx.msg_count {
   352	            free -= tx.msg_count;
   353	        }
   354	        self.tx_free = free;
   355	        free
   356	    }
   357	
   358	    /// `msgqTxGetWriteBuffer`: offset of the `n`-th free entry.
   359	    pub fn tx_write_buffer(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Option<usize> {
   360	        let tx = self.tx.get()?;
   361	        if n >= self.tx_free && n >= self.tx_free_space(mem) {
   362	            return None;
   363	        }
   364	        let mut wp = tx.write_ptr + n;
   365	        if wp >= tx.msg_count {
   366	            wp -= tx.msg_count;
   367	        }
   368	        Some(self.our_tx + tx.entry_off as usize + (wp * tx.msg_size) as usize)
   369	    }
   370	
   371	    /// `msgqTxSubmitBuffers`.
   372	    pub fn tx_submit(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Result<(), i32> {
   373	        let Some(mut tx) = self.tx.get() else {
   374	            return Err(-1);
   375	        };
   376	        if n > self.tx_free && n > self.tx_free_space(mem) {
   377	            return Err(-1);
   378	        }
   379	        tx.write_ptr += n;
   380	        if tx.write_ptr >= tx.msg_count {
   381	            tx.write_ptr -= tx.msg_count;
   382	        }
   383	        mem.wr32(self.our_tx + TX_WRITE_PTR, tx.write_ptr)
   384	            .ok_or(-2)?;
   385	        self.tx.set(Some(tx));
   386	        self.tx_free -= n;
   387	        Ok(())
   388	    }
   389	
   390	    /// `msgqRxGetReadAvailable`.
   391	    /// Diagnostics: (our status-queue read pointer, its last observed write pointer, our
   392	    /// command-queue write pointer, GSP's last observed read pointer of it). 0 if unlinked.
   393	    pub fn pointers(&self) -> [u32; 4] {
   394	        [
   395	            self.rx_read_ptr,
   396	            self.rx.get().map_or(0, |h| h.write_ptr),
   397	            self.tx.get().map_or(0, |h| h.write_ptr),
   398	            self.tx_read_ptr,
   399	        ]
   400	    }
   401	
   402	    pub fn rx_available(&mut self, mem: &mut (impl QueueMem + ?Sized)) -> u32 {
   403	        let (Some(mut rx), Some(wi)) = (self.rx.get(), self.write_incoming.get()) else {
   404	            return 0;
   405	        };
   406	        let Some(wp) = mem.rd32(wi) else { return 0 };
   407	        rx.write_ptr = wp;
   408	        self.rx.set(Some(rx));
   409	        if wp >= rx.msg_count {
   410	            return 0;
   411	        }
   412	        let mut avail = wp + rx.msg_count - self.rx_read_ptr;
   413	        if avail >= rx.msg_count {
   414	            avail -= rx.msg_count;
   415	        }
   416	        self.rx_avail = avail;
   417	        avail
   418	    }
   419	
   420	    /// `msgqRxGetReadBuffer`: offset of the `n`-th unread entry.
   421	    pub fn rx_read_buffer(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Option<usize> {
   422	        let rx = self.rx.get()?;
   423	        if n >= self.rx_avail && n >= self.rx_available(mem) {
   424	            return None;
   425	        }
   426	        let mut rp = self.rx_read_ptr + n;
   427	        if rp >= rx.msg_count {
   428	            rp -= rx.msg_count;
   429	        }
   430	        Some(self.their_tx + rx.entry_off as usize + (rp * rx.msg_size) as usize)
   431	    }
   432	
   433	    /// `msgqRxMarkConsumed`.
   434	    pub fn rx_mark_consumed(
   435	        &mut self,
   436	        mem: &mut (impl QueueMem + ?Sized),
   437	        n: u32,
   438	    ) -> Result<(), i32> {
   439	        let Some(rx) = self.rx.get() else {
   440	            return Err(-1);
   441	        };
   442	        if n > self.rx_avail && n > self.rx_available(mem) {
   443	            return Err(-1);
   444	        }
   445	        let mut rp = self.rx_read_ptr + n;
   446	        if rp >= rx.msg_count {
   447	            rp -= rx.msg_count;
   448	        }
   449	        // Our reads of the consumed entries must complete before GSP may reuse them.
   450	        mem.fence();
   451	        mem.wr32(self.read_outgoing.get().ok_or(-2)?, rp)
   452	            .ok_or(-2)?;
   453	        self.rx_read_ptr = rp;
   454	        self.rx_avail -= n;
   455	        Ok(())
   456	    }
   457	}
   458	
   459	/// `GSP_MSG_QUEUE_ELEMENT` field offsets.
   460	const ELEM_CHECKSUM: usize = 0x20;
   461	const ELEM_SEQ: usize = 0x24;
   462	const ELEM_COUNT: usize = 0x28;
   463	/// `offsetof(rpc_message_header_v, length)` within the element.
   464	const ELEM_RPC_LENGTH: usize = QUEUE_ELEMENT_HDR_SIZE as usize + 8;
   465	/// `sizeof(GSP_MSG_QUEUE_ELEMENT)`: element header + 32-byte RPC header.
   466	const ELEM_MIN_LEN: usize = QUEUE_ELEMENT_HDR_SIZE as usize + 0x20;
   467	const PAGE: usize = QUEUE_ELEMENT_SIZE_MIN as usize;
   468	/// Work buffer every send/receive needs (`queueElementSizeMax`).
   469	pub const ELEMENT_BUF_BYTES: usize = QUEUE_ELEMENT_SIZE_MAX as usize;
   470	
   471	/// `_checkSum32` over `len` bytes rounded up to 8 (the C reads the zero padding).
   472	fn checksum32(buf: &[u8], len: usize) -> u32 {
   473	    let mut x = 0u64;
   474	    for w in buf[..len.div_ceil(8) * 8].as_chunks::<8>().0 {
   475	        x ^= u64::from_le_bytes(*w);
   476	    }
   477	    ((x >> 32) as u32) ^ (x as u32)
   478	}
   479	
   480	/// CPU side of the RM RPC queue pair (`MESSAGE_QUEUE_INFO` + its msgq handle).
   481	#[derive(Clone, Copy, Debug, Default)]
   482	pub struct GspRpcQueue {
   483	    pub msgq: MsgqEndpoint,
   484	    pub tx_seq: u32,
   485	    pub rx_seq: u32,
   486	    /// Diagnostics only. Why the last `receive` rejected a record:
   487	    /// `reason << 24 | elemCount << 16 | (seqNum & 0xffff)`, reason 1 = element count,
   488	    /// 2 = incomplete record, 3 = checksum, 4 = sequence, 5 = RPC length, 6 = consume.
   489	    /// 0 = no rejection yet.
   490	    pub last_rx_reject: u32,
   491	    /// RPC functions of the last [`RX_HISTORY`] records received (ring, newest at
   492	    /// `rx_records - 1`), and the count of records received.
   493	    pub rx_history: [u32; RX_HISTORY],
   494	    pub rx_records: u32,
   495	}
   496	
   497	/// Depth of [`GspRpcQueue::rx_history`].
   498	pub const RX_HISTORY: usize = 4;
   499	
   500	/// Reasons recorded in [`GspRpcQueue::last_rx_reject`].
   501	pub mod rx_reject {
   502	    pub const COUNT: u32 = 1;
   503	    pub const INCOMPLETE: u32 = 2;
   504	    pub const CHECKSUM: u32 = 3;
   505	    pub const SEQUENCE: u32 = 4;
   506	    pub const LENGTH: u32 = 5;
   507	    pub const CONSUME: u32 = 6;
   508	}
   509	
   510	impl GspRpcQueue {
   511	    pub const fn new() -> Self {
   512	        Self {
   513	            msgq: MsgqEndpoint::new(),
   514	            tx_seq: 0,
   515	            rx_seq: 0,
   516	            last_rx_reject: 0,
   517	            rx_history: [0; RX_HISTORY],
   518	            rx_records: 0,
   519	        }
   520	    }
   521	
   522	    fn note_reject(&mut self, reason: u32, elem: &[u8]) {
   523	        let count = rd32(elem, ELEM_COUNT).unwrap_or(0) & 0xff;
   524	        let seq = rd32(elem, ELEM_SEQ).unwrap_or(0) & 0xffff;
   525	        self.last_rx_reject = reason << 24 | count << 16 | seq;
   526	    }
   527	
   528	    /// Back to the `new()` state in place.
   529	    pub fn reset(&mut self) {
   530	        // Field by field: a whole-struct assignment lowers to `memset`, which the kernel
   531	        // module gate rejects.
   532	        self.msgq.reset();
   533	        self.tx_seq = 0;
   534	        self.rx_seq = 0;
   535	        self.last_rx_reject = 0;
   536	        for h in self.rx_history.iter_mut() {
   537	            *h = 0;
   538	        }
   539	        self.rx_records = 0;
   540	    }
   541	
   542	    /// `GspMsgQueueSendCommand` (non-CC). `elem` holds the element: bytes `0x30..` are
   543	    /// the RPC (header + payload) the caller wrote; the element header is filled here.
   544	    /// Bytes past the 8-byte-padded message are zeroed (the C leaves the work buffer's
   545	    /// stale contents there; GSP ignores them). After `Ok`, ring the doorbell:
   546	    /// `NV_PGSP_QUEUE_HEAD(0) = 0` (`kgspSetCmdQueueHead_TU102`).
   547	    /// `BUSY_RETRY` = not enough free entries; nothing was submitted, retry later.
   548	    pub fn send(
   549	        &mut self,
   550	        mem: &mut (impl QueueMem + ?Sized),
   551	        elem: &mut [u8; ELEMENT_BUF_BYTES],
   552	    ) -> Result<u32, NvStatus> {
   553	        let rpc_len = rd32(elem, ELEM_RPC_LENGTH).ok_or(status::INVALID_PARAM_STRUCT)? as usize;
   554	        let msg_len = QUEUE_ELEMENT_HDR_SIZE as usize + rpc_len;
   555	        if !(ELEM_MIN_LEN..=ELEMENT_BUF_BYTES).contains(&msg_len) {
   556	            return Err(status::INVALID_PARAM_STRUCT);
   557	        }
   558	        let count = msg_len.div_ceil(PAGE);
   559	        zero_bytes_novec(&mut elem[msg_len..count * PAGE]);
   560	        elem[ELEM_SEQ..ELEM_SEQ + 4].copy_from_slice(&self.tx_seq.to_le_bytes());
   561	        elem[ELEM_COUNT..ELEM_COUNT + 4].copy_from_slice(&(count as u32).to_le_bytes());
   562	        elem[ELEM_CHECKSUM..ELEM_CHECKSUM + 4].copy_from_slice(&0u32.to_le_bytes());
   563	        let sum = checksum32(elem, msg_len);
   564	        elem[ELEM_CHECKSUM..ELEM_CHECKSUM + 4].copy_from_slice(&sum.to_le_bytes());
   565	        // Like the C, copy element by element as slots turn out free; the C spins with a
   566	        // 1 s timeout per slot, this returns at once. On `BUSY_RETRY` the copied slots are
   567	        // not submitted, so GSP never sees them.
   568	        for i in 0..count {
   569	            let dst = self
   570	                .msgq
   571	                .tx_write_buffer(mem, i as u32)
   572	                .ok_or(status::BUSY_RETRY)?;
   573	            mem.write(dst, &elem[i * PAGE..(i + 1) * PAGE])
   574	                .ok_or(status::INVALID_STATE)?;
   575	        }
   576	        // Entries must be visible before the write pointer publishes them.
   577	        mem.fence();
   578	        self.msgq
   579	            .tx_submit(mem, count as u32)
   580	            .map_err(|_| status::INVALID_STATE)?;
   581	        self.tx_seq = self.tx_seq.wrapping_add(1);
   582	        Ok(count as u32)
   583	    }
   584	
   585	    /// `GspMsgQueueReceiveStatus` (non-CC). On `Ok(Some(len))`, `elem[..len]` is the
   586	    /// element (header + RPC). `Ok(None)` = `NV_WARN_NOTHING_TO_DO`.
   587	    pub fn receive(
   588	        &mut self,
   589	        mem: &mut (impl QueueMem + ?Sized),
   590	        elem: &mut [u8; ELEMENT_BUF_BYTES],
   591	    ) -> Result<Option<usize>, NvStatus> {
   592	        let mut max_retries = 3u32;
   593	        let mut retries = 0u32;
   594	        let mut n_elements = 1u32;
   595	        let mut status = Ok(());
   596	        let mut seq_mismatch_diff = u32::MAX;
   597	        while retries < max_retries {
   598	            status = Ok(());
   599	            n_elements = 1;
   600	            let mut i = 0u32;
   601	            while i < n_elements {
   602	                let Some(src) = self.msgq.rx_read_buffer(mem, i) else {
   603	                    if i == 0 {
   604	                        return Ok(None);
   605	                    }
   606	                    self.note_reject(rx_reject::INCOMPLETE, elem);
   607	                    status = Err(status::NOT_READY);
   608	                    break;
   609	                };
   610	                let o = i as usize * PAGE;
   611	                mem.read(src, &mut elem[o..o + PAGE])
   612	                    .ok_or(status::INVALID_STATE)?;
   613	                if i == 0 {
   614	                    n_elements = rd32(elem, ELEM_COUNT).unwrap_or(0);
   615	                    // The C trusts `elemCount` and checksums the logical length. Here it
   616	                    // must at least cover the advertised RPC (else the checksum and decoder
   617	                    // would read bytes left from an earlier message) and fit the staging
   618	                    // buffer, and must not be 0 (no progress); refuse those without
   619	                    // consuming. A padded count (more slots than the RPC needs) is accepted
   620	                    // as in the C, but only once all its slots are published: otherwise it
   621	                    // is a record still in flight, and consuming it would swallow slots of
   622	                    // the next one.
   623	                    let rpc_len = u64::from(rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0));
   624	                    let need = (QUEUE_ELEMENT_HDR_SIZE + rpc_len).div_ceil(PAGE as u64);
   625	                    if n_elements == 0
   626	                        || u64::from(n_elements) < need
   627	                        || n_elements as usize * PAGE > ELEMENT_BUF_BYTES
   628	                    {
   629	                        self.note_reject(rx_reject::COUNT, elem);
   630	                        return Err(status::INVALID_DATA);
   631	                    }
   632	                    if self.msgq.rx_available(mem) < n_elements {
   633	                        return Ok(None);
   634	                    }
   635	                }
   636	                i += 1;
   637	            }
   638	            if status.is_ok() {
   639	                let len = QUEUE_ELEMENT_HDR_SIZE as usize
   640	                    + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
   641	                if len > ELEMENT_BUF_BYTES || checksum32(elem, len) != 0 {
   642	                    self.note_reject(rx_reject::CHECKSUM, elem);
   643	                    status = Err(status::INVALID_DATA);
   644	                } else {
   645	                    let seq = rd32(elem, ELEM_SEQ).unwrap_or(0);
   646	                    if seq != self.rx_seq {
   647	                        if seq < self.rx_seq && self.rx_seq - seq < seq_mismatch_diff {
   648	                            seq_mismatch_diff = self.rx_seq - seq;
   649	                            let _ = self.msgq.rx_mark_consumed(mem, n_elements);
   650	                            max_retries += 1;
   651	                        }
   652	                        self.note_reject(rx_reject::SEQUENCE, elem);
   653	                        status = Err(status::INVALID_DATA);
   654	                    } else {
   655	                        break;
   656	                    }
   657	                }
   658	            }
   659	            retries += 1;
   660	        }
   661	        let mut result = status.map(|_| 0usize);
   662	        if retries == 0 || status.is_ok() {
   663	            let msg_len =
   664	                QUEUE_ELEMENT_HDR_SIZE as usize + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
   665	            result = if !(ELEM_MIN_LEN..=ELEMENT_BUF_BYTES).contains(&msg_len) {
   666	                self.note_reject(rx_reject::LENGTH, elem);
   667	                Err(status::INVALID_PARAM_STRUCT)
   668	            } else {
   669	                Ok(msg_len)
   670	            };
   671	        }
   672	        self.rx_seq = self.rx_seq.wrapping_add(1);
   673	        if self.msgq.rx_mark_consumed(mem, n_elements).is_err() {
   674	            self.note_reject(rx_reject::CONSUME, elem);
   675	            result = Err(status::GENERIC);
   676	        }
   677	        if result.is_ok() {
   678	            let f = rd32(elem, QUEUE_ELEMENT_HDR_SIZE as usize + 12).unwrap_or(0);
   679	            self.rx_history[self.rx_records as usize % RX_HISTORY] = f;
   680	            self.rx_records = self.rx_records.wrapping_add(1);
   681	        }
   682	        result.map(Some)
   683	    }
   684	}
   685	
   686	#[cfg(test)]
   687	mod tests;

exec
/bin/bash -lc "grep -nE 'note_r595_failure|4753_00|475300|r595_failure_snapshot' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
77:const NOTE_GSP_STAGE: u32 = 0x4753_0001;
78:const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
79:const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
80:const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
84:const NOTE_GSP_STATIC_INFO: u32 = 0x4753_0020;
86:const NOTE_GB20X_DIAG: u32 = 0x4753_0010;
2445:/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
2446:/// `r595_failure_snapshot` order.
2447:const NOTE_R595_FAILURE: u32 = 0x4753_0030;
2450:fn note_r595_failure(
2459:        nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(host, step, status, elem, q);
2695:            note_r595_failure(pci, &mut host, step, e, &state.r595_elem, &state.r595_q);

exec
/bin/bash -lc "grep -R -nE 'GspRpcQueue|rpcq\\.receive|\\.rx_records' src/nvidia | cut -c1-220" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/gsp_bringup.rs:46:        gsp_msgq::{GspRpcQueue, QueueMem, ELEMENT_BUF_BYTES},
src/nvidia/kernel/gsp_bringup.rs:266:    r595_q: GspRpcQueue,
src/nvidia/kernel/gsp_bringup.rs:303:        // arrays, integers, `GspRpcQueue`, `R595BootDma`).
src/nvidia/kernel/gsp_bringup.rs:2456:    q: &GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:42:    q: GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:317:    q: GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:330:    let mut q = GspRpcQueue::new();
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:352:            q: GspRpcQueue::new(),
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:756:    let mut q = GspRpcQueue::new();
src/nvidia/src/gpu/gsp_guest_info_595.rs:13:use super::gsp_msgq::{GspRpcQueue, QueueMem, ELEMENT_BUF_BYTES};
src/nvidia/src/gpu/gsp_guest_info_595.rs:58:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_msgq.rs:6://! `GspMsgQueueReceiveStatus` (non-Confidential-Computing path, [`GspRpcQueue`]).
src/nvidia/src/gpu/gsp_msgq.rs:101:/// `Option<MsgqTxHeader>` whose all-zero bit pattern is `None`, so a `GspRpcQueue` in
src/nvidia/src/gpu/gsp_msgq.rs:482:pub struct GspRpcQueue {
src/nvidia/src/gpu/gsp_msgq.rs:497:/// Depth of [`GspRpcQueue::rx_history`].
src/nvidia/src/gpu/gsp_msgq.rs:500:/// Reasons recorded in [`GspRpcQueue::last_rx_reject`].
src/nvidia/src/gpu/gsp_msgq.rs:510:impl GspRpcQueue {
src/nvidia/src/gpu/gsp_msgq.rs:539:        self.rx_records = 0;
src/nvidia/src/gpu/gsp_msgq.rs:679:            self.rx_history[self.rx_records as usize % RX_HISTORY] = f;
src/nvidia/src/gpu/gsp_msgq.rs:680:            self.rx_records = self.rx_records.wrapping_add(1);
src/nvidia/src/gpu/gsp_boot_r595.rs:27:use super::gsp_msgq::{GspRpcQueue, QueueMem, ELEMENT_BUF_BYTES, RX_HISTORY};
src/nvidia/src/gpu/gsp_boot_r595.rs:79:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595.rs:108:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595.rs:259:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595.rs:297:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595.rs:330:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595.rs:391:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595.rs:529:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595.rs:648:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595.rs:677:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595.rs:761:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595.rs:779:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595.rs:871:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595.rs:905:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595.rs:967:    q: &GspRpcQueue,
src/nvidia/src/gpu/gsp_boot_r595.rs:974:    let hist = |i: usize| (q.rx_records as usize + i) % RX_HISTORY;
src/nvidia/src/gpu/gsp_boot_r595.rs:995:        q.rx_records,
src/nvidia/src/gpu/gsp_boot_r595.rs:1016:    q: &mut GspRpcQueue,
src/nvidia/src/gpu/gsp_msgq/tests.rs:82:    cpu: GspRpcQueue,
src/nvidia/src/gpu/gsp_msgq/tests.rs:83:    gsp: GspRpcQueue,
src/nvidia/src/gpu/gsp_msgq/tests.rs:100:            cpu: GspRpcQueue::new(),
src/nvidia/src/gpu/gsp_msgq/tests.rs:101:            gsp: GspRpcQueue::new(),
src/nvidia/src/gpu/gsp_msgq/tests.rs:369:    let mut cpu = GspRpcQueue::new();
src/nvidia/src/gpu/gsp_msgq/tests.rs:370:    let mut gsp = GspRpcQueue::new();
src/nvidia/src/gpu/gsp_msgq/tests.rs:404:    assert_eq!(w.gsp.rx_records, 1);
src/nvidia/src/gpu/gsp_static_info_595.rs:7:use super::gsp_msgq::{GspRpcQueue, QueueMem, ELEMENT_BUF_BYTES};
src/nvidia/src/gpu/gsp_static_info_595.rs:103:    q: &mut GspRpcQueue,

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_msgq/tests.rs | sed -n '380,490p'; grep -nE 'snapshot|load_exec|reject|history|header_version|signature' src/nvidia/src/gpu/gsp_boot_r595/tests.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   380	        assert_eq!(cpu.msgq.rx_link(&mut mem, sq, SIZE, 0x1000), Err(-10));
   381	    }
   382	    mem[sq + 24..sq + 28].copy_from_slice(&0x20u32.to_le_bytes());
   383	    assert_eq!(cpu.msgq.rx_link(&mut mem, sq, SIZE, 0x1000), Ok(()));
   384	}
   385	
   386	#[test]
   387	fn rejections_record_their_reason_and_receipts_their_function() {
   388	    let mut w = World::new();
   389	    let mut elem: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
   390	    let mut got: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
   391	    build_rpc(&mut elem, 0x1000, 0, 5000, 7);
   392	    w.cpu.send(&mut w.mem, &mut elem).unwrap();
   393	    let l = SharedQueueLayout::silicon_default();
   394	    let first = l.cmdq_offset() as usize + 0x1000;
   395	    w.mem[first + 0x28..first + 0x2c].copy_from_slice(&1u32.to_le_bytes());
   396	    assert_eq!(
   397	        w.gsp.receive(&mut w.mem, &mut got),
   398	        Err(status::INVALID_DATA)
   399	    );
   400	    assert_eq!(w.gsp.last_rx_reject >> 24, rx_reject::COUNT);
   401	    assert_eq!((w.gsp.last_rx_reject >> 16) & 0xff, 1);
   402	    w.mem[first + 0x28..first + 0x2c].copy_from_slice(&2u32.to_le_bytes());
   403	    assert!(w.gsp.receive(&mut w.mem, &mut got).unwrap().is_some());
   404	    assert_eq!(w.gsp.rx_records, 1);
   405	    assert_eq!(w.gsp.rx_history[0], 0x1000);
   406	}
196:    /// Queues a one-byte event whose RPC header carries `version` / `signature`.
197:    fn inject_raw_header_event(&mut self, function: u32, version: u32, signature: u32) -> u32 {
199:        rpc.header_version = version;
200:        rpc.signature = signature;
454:            load_exec_requests: 0,
455:            last_load_exec: 0,
510:        assert_eq!(done.load_exec_requests, 1);
511:        assert_eq!(done.last_load_exec, f);
589:fn header_only_init_done_is_rejected() {
1414:fn received_headers_are_not_rejected_on_version_or_signature() {
1426:    assert_eq!(got.0.header_version, 0x0200_0000);
1427:    assert_eq!(got.0.signature, 0);
1431:fn traced_boot_reports_the_failing_step_and_snapshots_the_element() {
1452:    let snap = r595_failure_snapshot(&mut r.host, step, NvStatus(0x55), &r.elem, &r.q);
1458:    assert_eq!(snap[14], 0, "no queue rejection");
1460:    assert_eq!(snap[23], event::GSP_INIT_DONE, "newest in history");

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_msgq.rs | sed -n '95,355p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '870,1048p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    95	        flags: f(5)?,
    96	        rx_hdr_off: f(6)?,
    97	        entry_off: f(7)?,
    98	    })
    99	}
   100	
   101	/// `Option<MsgqTxHeader>` whose all-zero bit pattern is `None`, so a `GspRpcQueue` in
   102	/// zero-filled kernel heap memory is already the `new()` state.
   103	#[derive(Clone, Copy, Debug, Default)]
   104	struct Linked {
   105	    hdr: MsgqTxHeader,
   106	    linked: bool,
   107	}
   108	
   109	impl Linked {
   110	    const NONE: Self = Self {
   111	        hdr: MsgqTxHeader {
   112	            version: 0,
   113	            size: 0,
   114	            msg_size: 0,
   115	            msg_count: 0,
   116	            write_ptr: 0,
   117	            flags: 0,
   118	            rx_hdr_off: 0,
   119	            entry_off: 0,
   120	        },
   121	        linked: false,
   122	    };
   123	    fn get(&self) -> Option<MsgqTxHeader> {
   124	        self.linked.then_some(self.hdr)
   125	    }
   126	    fn set(&mut self, v: Option<MsgqTxHeader>) {
   127	        match v {
   128	            Some(h) => {
   129	                self.hdr = h;
   130	                self.linked = true;
   131	            }
   132	            None => self.linked = false,
   133	        }
   134	    }
   135	}
   136	
   137	/// A location in the queue block standing in for a C pointer; `None` (NULL) is all-zero
   138	/// (`Option<NonZeroUsize>`). Real locations are never 0: they are header words at
   139	/// offset >= 0x10 inside a queue that itself starts after the page table.
   140	#[derive(Clone, Copy, Debug, Default)]
   141	struct Loc(Option<core::num::NonZeroUsize>);
   142	
   143	impl Loc {
   144	    const NONE: Self = Self(None);
   145	    fn from(v: Option<usize>) -> Self {
   146	        Self(v.and_then(core::num::NonZeroUsize::new))
   147	    }
   148	    fn get(&self) -> Option<usize> {
   149	        self.0.map(core::num::NonZeroUsize::get)
   150	    }
   151	}
   152	
   153	/// One end of a `msgq` pair (`msgqMetadata`): our TX queue plus the peer's TX queue we
   154	/// receive from. `Option<usize>` locations stand in for the C pointers, `None` = NULL.
   155	#[derive(Clone, Copy, Debug, Default)]
   156	pub struct MsgqEndpoint {
   157	    tx: Linked,
   158	    our_tx: usize,
   159	    tx_read_ptr: u32,
   160	    tx_free: u32,
   161	    rx: Linked,
   162	    their_tx: usize,
   163	    rx_read_ptr: u32,
   164	    rx_avail: u32,
   165	    rx_swapped: bool,
   166	    read_incoming: Loc,
   167	    write_incoming: Loc,
   168	    read_outgoing: Loc,
   169	}
   170	
   171	impl MsgqEndpoint {
   172	    pub const fn new() -> Self {
   173	        Self {
   174	            tx: Linked::NONE,
   175	            our_tx: 0,
   176	            tx_read_ptr: 0,
   177	            tx_free: 0,
   178	            rx: Linked::NONE,
   179	            their_tx: 0,
   180	            rx_read_ptr: 0,
   181	            rx_avail: 0,
   182	            rx_swapped: false,
   183	            read_incoming: Loc::NONE,
   184	            write_incoming: Loc::NONE,
   185	            read_outgoing: Loc::NONE,
   186	        }
   187	    }
   188	
   189	    /// Back to the `new()` state, field by field (no bulk store for the kernel gate).
   190	    pub fn reset(&mut self) {
   191	        self.tx.set(None);
   192	        self.our_tx = 0;
   193	        self.tx_read_ptr = 0;
   194	        self.tx_free = 0;
   195	        self.rx.set(None);
   196	        self.their_tx = 0;
   197	        self.rx_read_ptr = 0;
   198	        self.rx_avail = 0;
   199	        self.rx_swapped = false;
   200	        self.read_incoming = Loc::from(None);
   201	        self.write_incoming = Loc::from(None);
   202	        self.read_outgoing = Loc::from(None);
   203	    }
   204	
   205	    fn our_rx_hdr(&self) -> Option<usize> {
   206	        self.tx.get().map(|t| self.our_tx + t.rx_hdr_off as usize)
   207	    }
   208	
   209	    fn their_rx_hdr(&self) -> Option<usize> {
   210	        self.rx.get().map(|r| self.their_tx + r.rx_hdr_off as usize)
   211	    }
   212	
   213	    /// `msgqTxCreate`: our TX queue at `mem[off..off + size]`. `Err` carries the C status.
   214	    /// Arguments follow the C signature one for one.
   215	    #[allow(clippy::too_many_arguments)]
   216	    pub fn tx_create(
   217	        &mut self,
   218	        mem: &mut (impl QueueMem + ?Sized),
   219	        off: usize,
   220	        size: u32,
   221	        msg_size: u32,
   222	        hdr_align: u32,
   223	        entry_align: u32,
   224	        flags: u32,
   225	    ) -> Result<(), i32> {
   226	        if self.tx.get().is_some() {
   227	            return Err(-1);
   228	        }
   229	        if (off as u64) & ((1u64 << hdr_align.min(63)) - 1) != 0 {
   230	            return Err(-1);
   231	        }
   232	        let tx = MsgqTxHeader::create(size, msg_size, hdr_align, entry_align, flags).ok_or(-1)?;
   233	        if QueueMem::len(mem) < off + size as usize {
   234	            return Err(-1);
   235	        }
   236	        // Publish the header first; commit local state only once that worked, so a failed
   237	        // attempt can be retried on the same endpoint.
   238	        mem.write(off, &tx.encode()).ok_or(-1)?;
   239	        self.tx.set(Some(tx));
   240	        self.our_tx = off;
   241	        self.rx_avail = 0;
   242	        self.tx_free = tx.msg_count - 1;
   243	        self.rx_swapped = (flags & MSGQ_FLAGS_SWAP_RX != 0)
   244	            && self
   245	                .rx
   246	                .get()
   247	                .is_some_and(|r| r.flags & MSGQ_FLAGS_SWAP_RX != 0);
   248	        if self.rx_swapped {
   249	            self.read_outgoing = Loc::from(self.our_rx_hdr());
   250	            self.read_incoming = Loc::from(self.their_rx_hdr());
   251	        } else {
   252	            self.read_incoming = Loc::from(self.our_rx_hdr());
   253	            if self.rx.get().is_some() {
   254	                self.read_outgoing = Loc::from(self.their_rx_hdr());
   255	            }
   256	        }
   257	        Ok(())
   258	    }
   259	
   260	    /// `msgqRxLink`: the peer's TX queue at `mem[off..off + size]`.
   261	    pub fn rx_link(
   262	        &mut self,
   263	        mem: &mut (impl QueueMem + ?Sized),
   264	        off: usize,
   265	        size: u32,
   266	        msg_size: u32,
   267	    ) -> Result<(), i32> {
   268	        if self.rx.get().is_some() {
   269	            return Err(-1);
   270	        }
   271	        if msg_size < MSGQ_MSG_SIZE_MIN {
   272	            return Err(-2);
   273	        }
   274	        if msg_size > size {
   275	            return Err(-3);
   276	        }
   277	        let rx = read_tx_header(mem, off).ok_or(-5)?;
   278	        if (size as u64) < rx.entry_off as u64 + msg_size as u64 {
   279	            return Err(-6);
   280	        }
   281	        if rx.size != size {
   282	            return Err(-7);
   283	        }
   284	        if rx.msg_size != msg_size {
   285	            return Err(-8);
   286	        }
   287	        if rx.version != MSGQ_VERSION {
   288	            return Err(-9);
   289	        }
   290	        // Note: like the C, the entryOff bound uses *our* tx.rxHdrOff.
   291	        let our_rx_hdr_off = self.tx.get().map_or(0, |t| t.rx_hdr_off);
   292	        if (rx.rx_hdr_off as usize) < MSGQ_TX_HEADER_BYTES
   293	            || (rx.entry_off as u64) < our_rx_hdr_off as u64 + MSGQ_RX_HEADER_BYTES as u64
   294	            || rx.msg_count != (size - rx.entry_off) / msg_size
   295	        {
   296	            return Err(-10);
   297	        }
   298	        // Not in the C: the peer's read-pointer word must be aligned and lie between its
   299	        // header and its first entry, so a corrupt status-queue header cannot point our
   300	        // pointer reads/writes into message data.
   301	        if rx.rx_hdr_off % 4 != 0
   302	            || u64::from(rx.rx_hdr_off) + u64::from(MSGQ_RX_HEADER_BYTES) > u64::from(rx.entry_off)
   303	        {
   304	            return Err(-10);
   305	        }
   306	        let swapped = self
   307	            .tx
   308	            .get()
   309	            .is_some_and(|t| t.flags & MSGQ_FLAGS_SWAP_RX != 0)
   310	            && (rx.flags & MSGQ_FLAGS_SWAP_RX != 0);
   311	        let their_rx_hdr = off + rx.rx_hdr_off as usize;
   312	        let (read_outgoing, read_incoming) = if swapped {
   313	            (self.our_rx_hdr(), Some(their_rx_hdr))
   314	        } else {
   315	            (
   316	                Some(their_rx_hdr),
   317	                if self.tx.get().is_some() {
   318	                    self.our_rx_hdr()
   319	                } else {
   320	                    self.read_incoming.get()
   321	                },
   322	            )
   323	        };
   324	        // Publish our zero read pointer first; commit the link only if that worked, so a
   325	        // failed attempt can be retried (the C would report "already linked" forever).
   326	        mem.wr32(read_outgoing.ok_or(-12)?, 0).ok_or(-12)?;
   327	        self.rx.set(Some(rx));
   328	        self.their_tx = off;
   329	        self.rx_swapped = swapped;
   330	        self.write_incoming = Loc::from(Some(off + TX_WRITE_PTR));
   331	        self.read_outgoing = Loc::from(read_outgoing);
   332	        self.read_incoming = Loc::from(read_incoming);
   333	        self.rx_read_ptr = 0;
   334	        Ok(())
   335	    }
   336	
   337	    /// `msgqTxGetFreeSpace`.
   338	    pub fn tx_free_space(&mut self, mem: &mut (impl QueueMem + ?Sized)) -> u32 {
   339	        let (Some(tx), Some(ri)) = (self.tx.get(), self.read_incoming.get()) else {
   340	            return 0;
   341	        };
   342	        let Some(rp) = mem.rd32(ri) else { return 0 };
   343	        self.tx_read_ptr = rp;
   344	        if rp >= tx.msg_count {
   345	            return 0;
   346	        }
   347	        let mut free = rp
   348	            .wrapping_add(tx.msg_count)
   349	            .wrapping_sub(tx.write_ptr)
   350	            .wrapping_sub(1);
   351	        if free >= tx.msg_count {
   352	            free -= tx.msg_count;
   353	        }
   354	        self.tx_free = free;
   355	        free

 succeeded in 0ms:
   870	    init_rpcs: R595InitRpcs<'_>,
   871	    q: &mut GspRpcQueue,
   872	    mem: &mut (impl QueueMem + ?Sized),
   873	    layout: &SharedQueueLayout,
   874	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   875	    polls: R595Polls,
   876	) -> Result<R595InitDone, NvStatus> {
   877	    let mut step = R595Step::Start;
   878	    execute_gsp_boot_r595_traced(
   879	        host, bootstrap, init_rpcs, q, mem, layout, elem, polls, &mut step,
   880	    )
   881	}
   882	
   883	/// Where [`execute_gsp_boot_r595_traced`] was when it returned (the failing step on error).
   884	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   885	#[repr(u32)]
   886	pub enum R595Step {
   887	    #[default]
   888	    Start = 1,
   889	    SendSystemInfo = 2,
   890	    SendRegistry = 3,
   891	    ConfirmRunning = 4,
   892	    LinkStatusQueue = 5,
   893	    WaitInitDone = 6,
   894	    Done = 7,
   895	}
   896	
   897	/// [`execute_gsp_boot_r595`] that also reports the step it reached, so a failure can be
   898	/// attributed without a debugger (attempt-1 analysis).
   899	#[inline(never)]
   900	#[allow(clippy::too_many_arguments)]
   901	pub fn execute_gsp_boot_r595_traced<H: SequencerHost>(
   902	    host: &mut H,
   903	    bootstrap: &mut impl R595Bootstrap<H>,
   904	    init_rpcs: R595InitRpcs<'_>,
   905	    q: &mut GspRpcQueue,
   906	    mem: &mut (impl QueueMem + ?Sized),
   907	    layout: &SharedQueueLayout,
   908	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   909	    polls: R595Polls,
   910	    step: &mut R595Step,
   911	) -> Result<R595InitDone, NvStatus> {
   912	    *step = R595Step::Start;
   913	    bootstrap.start(host)?;
   914	    *step = R595Step::SendSystemInfo;
   915	    // `kgspSendInitRpcs`: both asynchronous, RPC sequence 0.
   916	    send_rpc_r595(
   917	        host,
   918	        q,
   919	        mem,
   920	        elem,
   921	        func::GSP_SET_SYSTEM_INFO,
   922	        init_rpcs.system_info,
   923	        0,
   924	        polls.send,
   925	    )?;
   926	    // `rpcSetRegistry_v17_00`: a table larger than one RPC goes out as
   927	    // `_issueRpcAsyncLarge` (first record + CONTINUATION_RECORDs, counted sequences).
   928	    let mut rpc_sequence = 0u32;
   929	    *step = R595Step::SendRegistry;
   930	    send_rpc_large_r595(
   931	        host,
   932	        q,
   933	        mem,
   934	        elem,
   935	        func::SET_REGISTRY,
   936	        init_rpcs.registry,
   937	        &mut rpc_sequence,
   938	        polls.send,
   939	    )?;
   940	    *step = R595Step::ConfirmRunning;
   941	    bootstrap.confirm_running(host)?;
   942	    *step = R595Step::LinkStatusQueue;
   943	    link_status_queue_r595(host, q, mem, layout, polls.link)?;
   944	    *step = R595Step::WaitInitDone;
   945	    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
   946	    done.next_rpc_sequence = rpc_sequence;
   947	    *step = R595Step::Done;
   948	    Ok(done)
   949	}
   950	
   951	/// Words of [`r595_failure_snapshot`].
   952	pub const R595_SNAPSHOT_WORDS: usize = 24;
   953	
   954	/// Read-only evidence after a failed R595 boot step, in note order:
   955	/// step, status, MAILBOX0, MAILBOX1, RISCV_CPUCTL, HWCFG2, GSP-FMC error scratch, FSP boot
   956	/// scratch, then the queue element in `elem` (the last one sent or received): element
   957	/// `seqNum`, `elemCount`, RPC `header_version`, `length`, `function`, `rpc_result`
   958	/// (shared TX/RX scratch: it may be the last record sent, or one already consumed), then
   959	/// the queue state: `last_rx_reject`, the four `MsgqEndpoint::pointers`, records received,
   960	/// and the last [`RX_HISTORY`] received RPC functions (oldest first).
   961	/// An unreadable register reads as 0xffff_ffff.
   962	pub fn r595_failure_snapshot<H: SequencerHost>(
   963	    h: &mut H,
   964	    step: R595Step,
   965	    status: NvStatus,
   966	    elem: &[u8; ELEMENT_BUF_BYTES],
   967	    q: &GspRpcQueue,
   968	) -> [u32; R595_SNAPSHOT_WORDS] {
   969	    use super::gsp_boot_gb20x::{NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR, NV_PGSP_FALCON_MAILBOX1};
   970	    let mut rd = |a: u32| h.read32(a).unwrap_or(u32::MAX);
   971	    let w = |o: usize| u32::from_le_bytes([elem[o], elem[o + 1], elem[o + 2], elem[o + 3]]);
   972	    let ptr = q.msgq.pointers();
   973	    // Ring slot of the i-th oldest of the last RX_HISTORY records.
   974	    let hist = |i: usize| (q.rx_records as usize + i) % RX_HISTORY;
   975	    [
   976	        step as u32,
   977	        status.0,
   978	        rd(NV_PGSP_FALCON_MAILBOX0),
   979	        rd(NV_PGSP_FALCON_MAILBOX1),
   980	        rd(NV_PGSP_RISCV_CPUCTL),
   981	        rd(super::gsp_fsp::NV_PGSP_FALCON_HWCFG2),
   982	        rd(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR),
   983	        rd(super::gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202),
   984	        w(0x24),
   985	        w(0x28),
   986	        w(RPC_OFF),
   987	        w(RPC_OFF + 8),
   988	        w(RPC_OFF + 12),
   989	        w(RPC_OFF + 16),
   990	        q.last_rx_reject,
   991	        ptr[0],
   992	        ptr[1],
   993	        ptr[2],
   994	        ptr[3],
   995	        q.rx_records,
   996	        q.rx_history[hist(0)],
   997	        q.rx_history[hist(1)],
   998	        q.rx_history[hist(2)],
   999	        q.rx_history[hist(3)],
  1000	    ]
  1001	}
  1002	
  1003	/// Largest RPC (header + payload) one queue message carries: `gspMsgQueueGetMaxRpcSize`
  1004	/// = `queueElementSizeMax - queueElementHdrSize`.
  1005	pub const MAX_RPC_BYTES: usize = ELEMENT_BUF_BYTES - RPC_OFF;
  1006	
  1007	/// `_issueRpcAsync` / `_issueRpcAsyncLarge`. A payload that fits one message is sent with
  1008	/// RPC sequence 0 (`rpcSendMessage(pSequence = NULL)`) and leaves `sequence` alone.
  1009	/// Otherwise the first record carries `function` and the first `MAX_RPC_BYTES - header`
  1010	/// payload bytes, then `CONTINUATION_RECORD` (71) messages carry the rest; every record
  1011	/// takes `*sequence` and increments it (`pRpc->sequence++`).
  1012	#[inline(never)]
  1013	#[allow(clippy::too_many_arguments)]
  1014	pub fn send_rpc_large_r595<H: SequencerHost>(
  1015	    host: &mut H,
  1016	    q: &mut GspRpcQueue,
  1017	    mem: &mut (impl QueueMem + ?Sized),
  1018	    elem: &mut [u8; ELEMENT_BUF_BYTES],
  1019	    function: u32,
  1020	    payload: &[u8],
  1021	    sequence: &mut u32,
  1022	    polls: u32,
  1023	) -> Result<(), NvStatus> {
  1024	    let chunk = MAX_RPC_BYTES - RPC_HEADER_BYTES;
  1025	    if payload.len() <= chunk {
  1026	        return send_rpc_r595(host, q, mem, elem, function, payload, 0, polls);
  1027	    }
  1028	    let mut f = function;
  1029	    for part in payload.chunks(chunk) {
  1030	        // `_kgspRpcSendMessage` takes `pRpc->sequence++` before it sends, so a failed
  1031	        // record still consumes its sequence.
  1032	        let seq = *sequence;
  1033	        *sequence = sequence.wrapping_add(1);
  1034	        send_rpc_r595(host, q, mem, elem, f, part, seq, polls)?;
  1035	        f = func::CONTINUATION_RECORD;
  1036	    }
  1037	    Ok(())
  1038	}
  1039	
  1040	#[cfg(test)]
  1041	mod tests;

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2445,2479p;2660,2730p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c | sed -n '575,855p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2445	/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
  2446	/// `r595_failure_snapshot` order.
  2447	const NOTE_R595_FAILURE: u32 = 0x4753_0030;
  2448	
  2449	#[inline(never)]
  2450	fn note_r595_failure(
  2451	    pci: *mut core::ffi::c_void,
  2452	    host: &mut R595Host<'_>,
  2453	    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
  2454	    status: NvStatus,
  2455	    elem: &[u8; nv_rs_core::gpu::gsp_msgq::ELEMENT_BUF_BYTES],
  2456	    q: &GspRpcQueue,
  2457	) {
  2458	    let words =
  2459	        nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(host, step, status, elem, q);
  2460	    for (i, v) in words.iter().enumerate() {
  2461	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
  2462	    }
  2463	}
  2464	
  2465	/// FSP start memory (`kgspPrepareForBootstrap_GH100`): the GSP-FMC image (mapped and
  2466	/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
  2467	/// page. No sysmem FRTS: `PF_KERNEL_ONLY` disables it. The params page points pointing at the WPR meta
  2468	/// (cached sysmem → coherent target) and the LibOS init args (uncached → non-coherent),
  2469	/// as `_kgspMemdescToDmaTarget` maps them. `regkeys` is 0: no CC, no NVLink encryption.
  2470	#[inline(never)]
  2471	fn prepare_r595_fsp_dma(
  2472	    ws: &mut GspWorkspace,
  2473	    dma: &mut LinuxDma,
  2474	    fw_family: GspFirmwareChipFamily,
  2475	) -> Result<(), i32> {
  2476	    use nv_rs_core::gpu::gsp_fsp::{GspDmaTarget, GspFmcBootParams};
  2477	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2478	    let image_alloc = (fmc.image.len() as u64).next_multiple_of(0x1000);
  2479	    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
  2660	        };
  2661	        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
  2662	            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
  2663	            fmc_hash384: fmc.hash384,
  2664	            fmc_signature: fmc.signature,
  2665	            fmc_public_key: fmc.public_key,
  2666	            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
  2667	            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
  2668	            app_version: 0,
  2669	            clock_boost_supported: clock_boost,
  2670	            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
  2671	        };
  2672	        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
  2673	            inp,
  2674	            pkt: &mut state.r595_fsp_pkt,
  2675	            cot: &mut state.r595_cot,
  2676	            touched: false,
  2677	            diag: Default::default(),
  2678	            cot_sent: false,
  2679	        };
  2680	        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
  2681	        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
  2682	            &mut host,
  2683	            &mut bootstrap,
  2684	            rpcs,
  2685	            &mut state.r595_q,
  2686	            &mut mem,
  2687	            &layout,
  2688	            &mut state.r595_elem,
  2689	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  2690	            &mut step,
  2691	        );
  2692	        if let Err(e) = ran {
  2693	            // Which step failed, its raw status, the GSP/FSP registers and the queue element
  2694	            // in hand (attempt-1 analysis: a post-COT failure left no other evidence).
  2695	            note_r595_failure(pci, &mut host, step, e, &state.r595_elem, &state.r595_q);
  2696	        }
  2697	        touched = bootstrap.touched;
  2698	        cot_sent = bootstrap.cot_sent;
  2699	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  2700	            note_gb20x_diag(pci, &bootstrap.diag);
  2701	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  2702	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  2703	                r595_latch_recovery(gpu_id);
  2704	            }
  2705	        }
  2706	        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
  2707	            r595_latch_recovery(gpu_id);
  2708	        }
  2709	        let done = ran.map_err(status_errno)?;
  2710	        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
  2711	        if done.reset_required_events != 0 {
  2712	            r595_latch_recovery(gpu_id);
  2713	        }
  2714	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  2715	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  2716	        // rest, as stock does; the unload below runs either way.
  2717	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  2718	            sequence: done.next_rpc_sequence,
  2719	            fatal: false,
  2720	        };
  2721	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  2722	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  2723	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  2724	            &mut host,
  2725	            &mut state.r595_q,
  2726	            &mut mem,
  2727	            &mut state.r595_elem,
  2728	            &mut rpc,
  2729	            &mut state.r595_guest_info,
  2730	            send,

 succeeded in 0ms:
   575	                    pSrc, pMQI->queueElementSizeMin);
   576	        pSrc += pMQI->queueElementSizeMin;
   577	    }
   578	
   579	    //
   580	    // If write after write (WAW) memory ordering is relaxed in a CPU, then
   581	    // it's possible that below msgq update reaches memory first followed by
   582	    // above portMemCopy data. This is an issue for GSP RM which will read
   583	    // incorrect data because msgq was updated first. This is a typical
   584	    // example of producer consumer problem in memory ordering world. Hence,
   585	    // a store fence is needed here.
   586	    //
   587	    portAtomicMemoryFenceStore();
   588	
   589	    nRet = msgqTxSubmitBuffers(pMQI->hQueue, pCQE->elemCount);
   590	
   591	    if (nRet != 0)
   592	    {
   593	        NV_PRINTF(LEVEL_ERROR, "msgqTxSubmitBuffers failed: %d\n", nRet);
   594	        nvStatus = NV_ERR_INVALID_STATE;
   595	        goto done;
   596	    }
   597	
   598	    // Advance seq num only if we actually used it.
   599	    pMQI->txSeqNum++;
   600	
   601	    nvStatus = NV_OK;
   602	
   603	done:
   604	    return nvStatus;
   605	}
   606	
   607	/*!
   608	 * GspMsgQueueReceiveStatus
   609	 *
   610	 * Get a status record from the GSP and move it from the rx queue to our
   611	 * staging area.
   612	 *
   613	 * Returns
   614	 *  NV_OK                       - Record sucessfully read.
   615	 *  NV_ERR_INVALID_PARAM_STRUCT - Bad record length.
   616	 *  NV_ERR_NOT_READY            - Partial read.
   617	 *  NV_ERR_INVALID_STATE        - Something really bad happenned.
   618	 */
   619	NV_STATUS GspMsgQueueReceiveStatus(MESSAGE_QUEUE_INFO *pMQI, OBJGPU *pGpu)
   620	{
   621	    const NvU8 *pNextElement = NULL;
   622	    NvU8       *pTgt         = (NvU8 *)pMQI->pCmdQueueElement;
   623	    int         nRet;
   624	    NvU32       i;
   625	    NvU32       nRetries;
   626	    NvU32       nMaxRetries  = 3;
   627	    NvU32       nElements    = 1;  // Assume record fits in one queue element for now.
   628	    NvU32       msgLen;
   629	    NvU32       checkSum;
   630	    NvU32       seqMismatchDiff = NV_U32_MAX;
   631	    NV_STATUS   nvStatus     = NV_OK;
   632	
   633	    for (nRetries = 0; nRetries < nMaxRetries; nRetries++)
   634	    {
   635	        pTgt      = (NvU8 *)pMQI->pCmdQueueElement;
   636	        nvStatus  = NV_OK;
   637	        nElements = 1;  // Assume record fits in one queue element for now.
   638	
   639	        for (i = 0; i < nElements; i++)
   640	        {
   641	            // Get the pointer to the next queue element.
   642	            pNextElement = msgqRxGetReadBuffer(pMQI->hQueue, i);
   643	            if (pNextElement == NULL)
   644	            {
   645	                // Early exit if this is the first read and there is no data.
   646	                if (i == 0)
   647	                    return NV_WARN_NOTHING_TO_DO;
   648	
   649	                //
   650	                // We already successfully read part of the record, so we are here
   651	                // because the data is in flight (no fence) or the length was wrong.
   652	                //
   653	                NV_PRINTF(LEVEL_ERROR, "Incomplete read.\n");
   654	                nvStatus = NV_ERR_NOT_READY;
   655	                break;
   656	            }
   657	
   658	            // Copy the next element to our staging area.
   659	            portMemCopy(pTgt, pMQI->queueElementSizeMin,
   660	                        pNextElement, pMQI->queueElementSizeMin);
   661	            pTgt += pMQI->queueElementSizeMin;
   662	
   663	            if (i == 0)
   664	            {
   665	                //
   666	                // Special processing for first element of the record.
   667	                // Pull out the element count. This adjusts the loop condition.
   668	                //
   669	                nElements = pMQI->pCmdQueueElement->elemCount;
   670	            }
   671	        }
   672	
   673	        // Retry if there was an error.
   674	        if (nvStatus != NV_OK)
   675	            continue;
   676	
   677	        // Retry if checksum fails.
   678	        if (gpuIsCCFeatureEnabled(pGpu))
   679	        {
   680	            //
   681	            // In the Confidential Compute scenario, the actual message length
   682	            // is inside the encrypted payload, and we can't access it before
   683	            // decryption, therefore the checksum encompasses the whole element
   684	            // range. This makes checksum verification significantly slower
   685	            // because messages are typically much smaller than element size.
   686	            //
   687	            checkSum = _checkSum32(pMQI->pCmdQueueElement,
   688	                                   (nElements * pMQI->queueElementSizeMin));
   689	        } else
   690	        {
   691	            checkSum = _checkSum32(pMQI->pCmdQueueElement,
   692	                                   (pMQI->queueElementHdrSize +
   693	                                    pMQI->pCmdQueueElement->rpc.length));
   694	        }
   695	
   696	        if (checkSum != 0)
   697	        {
   698	            NV_PRINTF(LEVEL_ERROR, "Bad checksum.\n");
   699	            nvStatus = NV_ERR_INVALID_DATA;
   700	            continue;
   701	        }
   702	
   703	        // Retry if sequence number is wrong.
   704	        if (pMQI->pCmdQueueElement->seqNum != pMQI->rxSeqNum)
   705	        {
   706	            NV_PRINTF(LEVEL_ERROR, "Bad sequence number.  Expected %u got %u. Possible memory corruption.\n",
   707	                pMQI->rxSeqNum, pMQI->pCmdQueueElement->seqNum);
   708	
   709	            // If we read an old piece of data, try to ignore it and move on..
   710	            if (pMQI->pCmdQueueElement->seqNum < pMQI->rxSeqNum)
   711	            {
   712	                // Make sure we're converging to the desired pMQI->rxSeqNum
   713	                if ((pMQI->rxSeqNum - pMQI->pCmdQueueElement->seqNum) < seqMismatchDiff)
   714	                {
   715	                    NV_PRINTF(LEVEL_ERROR, "Attempting recovery: ignoring old package with seqNum=%u of %u elements.\n",
   716	                        pMQI->pCmdQueueElement->seqNum, nElements);
   717	
   718	                    seqMismatchDiff = pMQI->rxSeqNum - pMQI->pCmdQueueElement->seqNum;
   719	                    nRet = msgqRxMarkConsumed(pMQI->hQueue, nElements);
   720	                    if (nRet < 0)
   721	                    {
   722	                        NV_PRINTF(LEVEL_ERROR, "msgqRxMarkConsumed failed: %d\n", nRet);
   723	                    }
   724	                    nMaxRetries++;
   725	                }
   726	            }
   727	
   728	            nvStatus = NV_ERR_INVALID_DATA;
   729	            continue;
   730	        }
   731	
   732	        // We have the whole record, so break out of the retry loop.
   733	        break;
   734	    }
   735	
   736	    if (nRetries > 0)
   737	    {
   738	        if (nvStatus == NV_OK)
   739	        {
   740	            NV_PRINTF(LEVEL_ERROR, "Read succeeded with %d retries.\n", nRetries);
   741	        }
   742	        else
   743	        {
   744	            NV_PRINTF(LEVEL_ERROR, "Read failed after %d retries.\n", nRetries);
   745	            goto exit;
   746	        }
   747	    }
   748	
   749	    if (gpuIsCCFeatureEnabled(pGpu))
   750	    {
   751	        ConfidentialCompute *pCC = GPU_GET_CONF_COMPUTE(pGpu);
   752	        nvStatus = ccslDecryptWithRotationChecks(pCC->pRpcCcslCtx,
   753	                               (nElements * pMQI->queueElementSizeMin) - pMQI->queueElementHdrSize,
   754	                               ((NvU8*)pMQI->pCmdQueueElement) + pMQI->queueElementHdrSize,
   755	                               NULL,
   756	                               (NvU8*)pMQI->pCmdQueueElement->aadBuffer,
   757	                               sizeof(pMQI->pCmdQueueElement->aadBuffer),
   758	                               ((NvU8*)pMQI->pCmdQueueElement) + pMQI->queueElementHdrSize,
   759	                               ((NvU8*)pMQI->pCmdQueueElement->authTagBuffer));
   760	
   761	        if (nvStatus != NV_OK)
   762	        {
   763	            // Do not re-try if decryption failed. Decryption failure is considered fatal.
   764	            NV_PRINTF(LEVEL_ERROR, "Fatal error detected in RPC decrypt: 0x%x!\n", nvStatus);
   765	            confComputeSetErrorState(pGpu, pCC);
   766	            return nvStatus;
   767	        }
   768	    }
   769	
   770	    // Sanity check for the given RPC length
   771	    msgLen = pMQI->queueElementHdrSize + pMQI->pCmdQueueElement->rpc.length;
   772	
   773	    if ((msgLen < sizeof(GSP_MSG_QUEUE_ELEMENT)) ||
   774	        (msgLen > pMQI->queueElementSizeMax))
   775	    {
   776	        // The length is not valid.  If we are running without a fence,
   777	        // this could mean that the data is still in flight from the CPU.
   778	        NV_PRINTF(LEVEL_ERROR, "Incorrect message length %u\n",
   779	            pMQI->pCmdQueueElement->rpc.length);
   780	        nvStatus = NV_ERR_INVALID_PARAM_STRUCT;
   781	    }
   782	
   783	exit:
   784	    pMQI->rxSeqNum++;
   785	
   786	    nRet = msgqRxMarkConsumed(pMQI->hQueue, nElements);
   787	    if (nRet < 0)
   788	    {
   789	        NV_PRINTF(LEVEL_ERROR, "msgqRxMarkConsumed failed: %d\n", nRet);
   790	        nvStatus = NV_ERR_GENERIC;
   791	    }
   792	
   793	    return nvStatus;
   794	}

exec
/bin/bash -lc "f=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c; grep -nE 'soldier|LOAD_EXEC|LoadAndExecute|_kgspRpcDrainOneEvent|RecvPoll' \""'$f" | head -90' in /mnt/6tb/nvdriver
 succeeded in 0ms:
152:static NV_STATUS _kgspRpcRecvPoll(OBJGPU *, OBJRPC *, NvU32, NvU32);
444:_kgspRpcLoadAndExecuteGenericBootloader(
454:    return kgspLoadAndExecuteGenericBootloader_HAL(pGpu, pKernelGsp, pParams);
458:_kgspRpcLoadAndExecuteHsBinary
469:    return kgspLoadAndExecuteHsBinary_HAL(pGpu, pKernelGsp, pParams);
1442:            case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_GENERIC_BOOTLOADER:
1443:            case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_HS_BINARY:
1591:        case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_GENERIC_BOOTLOADER:
1592:            nvStatus = _kgspRpcLoadAndExecuteGenericBootloader(pGpu, pRpc);
1595:        case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_HS_BINARY:
1596:            nvStatus = _kgspRpcLoadAndExecuteHsBinary(pGpu, pRpc);
1599:        case NV_VGPU_MSG_EVENT_GSP_INIT_DONE:   // Handled by _kgspRpcRecvPoll.
1617:        // processing events/RPCs, so print the error and soldier on.
1812:_kgspRpcDrainOneEvent
1880:        nvStatus = _kgspRpcDrainOneEvent(pGpu, pRpc, expectedFunc, expectedSequence, rpcHandlerContext);
2682:_kgspRpcRecvPoll
2835:        // Today, we will soldier on if GSP times out. This can cause future issues if the action
3024:    rpcRecvPoll_FNPTR(pRpc)    = _kgspRpcRecvPoll;
6062: * would race with normal RPC flow, _kgspRpcRecvPoll().
6106:        rpcRecvPoll(pGpu, pRpc, NV_VGPU_MSG_EVENT_GSP_INIT_DONE, 0));

exec
/bin/bash -lc "grep -nE 'r595|execute_gsp_boot\\(' src/nvidia/kernel/gsp_bringup.rs | tail -115" in /mnt/6tb/nvdriver
 succeeded in 0ms:
2246:        // Owned by the workspace before anything can fail, so `release_r595` finds it.
2247:        ws.r595_logs[i] = Some(DmaBuffer::allocate(dma, r.size)?);
2248:        let Some(b) = ws.r595_logs[i].as_ref() else {
2255:        ws.r595_addrs.logs[i] = b.mapping.address;
2259:    ws.r595_state_monitor = DmaBuffer::allocate(dma, 0x1000).ok();
2260:    ws.r595_addrs.state_monitor = ws
2261:        .r595_state_monitor
2264:    let (Some(libos), Some(rmargs)) = (ws.r595_libos.as_ref(), ws.r595_rmargs.as_ref()) else {
2267:    let queue = ws.r595_queue.as_ref();
2270:        None => ws.r595_queue_pages[0].as_ref().ok_or(-12)?.mapping.address,
2272:    ws.r595_addrs.queue_block = page0;
2273:    ws.r595_addrs.libos_args = libos.mapping.address;
2274:    ws.r595_addrs.rmargs = rmargs.mapping.address;
2276:        let pages = &ws.r595_queue_pages;
2290:        nv_rs_core::gpu::gsp_boot_r595::prepare_r595_boot_memory_paged(
2293:            &ws.r595_addrs,
2296:            &mut ws.r595_libos_page,
2297:            &mut ws.r595_rmargs_page,
2298:            &mut ws.r595_q,
2305:        dma.write_backing(&libos.backing, 0, &ws.r595_libos_page)
2307:        dma.write_backing(&rmargs.backing, 0, &ws.r595_rmargs_page)
2335:fn r595_bootstrap_available(fw_family: GspFirmwareChipFamily) -> bool {
2379:fn prepare_r595_payloads(
2385:    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
2386:    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
2387:    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
2417:    info.encode(&mut ws.r595_sysinfo).ok_or(-22)?;
2418:    ws.r595_registry_len = gsp_registry_595::encode_stock_registry_595(
2420:        &mut ws.r595_registry,
2446:/// `r595_failure_snapshot` order.
2450:fn note_r595_failure(
2453:    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
2459:        nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(host, step, status, elem, q);
2471:fn prepare_r595_fsp_dma(
2477:    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
2479:    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
2480:    ws.r595_fmc_params = Some(DmaBuffer::allocate(dma, 0x1000)?);
2481:    let img = ws.r595_fmc_image.as_ref().ok_or(-12)?;
2484:    let wpr = ws.r595_wpr.as_ref().ok_or(-12)?.mapping.address;
2485:    let libos = ws.r595_libos.as_ref().ok_or(-12)?.mapping.address;
2494:    .encode(&mut ws.r595_fmc_params_page);
2495:    let params = ws.r595_fmc_params.as_ref().ok_or(-12)?;
2496:    unsafe { dma.write_backing(&params.backing, 0, &ws.r595_fmc_params_page) }.map_err(|e| e.0)?;
2501:/// `gsp_abi=595` boot (`nv_rs_core::gpu::gsp_boot_r595`). Refused with `-EOPNOTSUPP`
2503:/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
2508:fn boot_gsp_rm_r595(
2521:    if !r595_bootstrap_available(fw_family) {
2527:    if r595_recovery_required(gpu_id) {
2533:    if !r595_park_slot_free() {
2548:        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
2549:        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
2550:        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
2552:        let _ = retire_r595(gpu_id, pci, ws, dma);
2556:    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
2572:                r595_latch_recovery(gpu_id);
2578:        let _ = retire_r595(gpu_id, pci, ws, dma);
2584:        let _ = retire_r595(gpu_id, pci, ws, dma);
2590:    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
2604:                &mut st.r595_fsp_pkt,
2607:            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
2613:        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
2616:                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
2623:        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
2649:            buf: state.r595_queue.as_ref(),
2650:            pages: &state.r595_queue_pages,
2657:        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
2658:            system_info: &state.r595_sysinfo,
2659:            registry: &state.r595_registry[..state.r595_registry_len],
2662:            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
2666:            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
2674:            pkt: &mut state.r595_fsp_pkt,
2675:            cot: &mut state.r595_cot,
2680:        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
2681:        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
2685:            &mut state.r595_q,
2688:            &mut state.r595_elem,
2689:            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
2695:            note_r595_failure(pci, &mut host, step, e, &state.r595_elem, &state.r595_q);
2703:                r595_latch_recovery(gpu_id);
2706:        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
2707:            r595_latch_recovery(gpu_id);
2712:            r595_latch_recovery(gpu_id);
2717:        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
2721:        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
2722:        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
2723:        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
2725:            &mut state.r595_q,
2727:            &mut state.r595_elem,
2729:            &mut state.r595_guest_info,
2735:            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
2737:                &mut state.r595_q,
2739:                &mut state.r595_elem,
2743:                &mut state.r595_static_info,
2746:        let info = &state.r595_static_info;
2763:        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
2765:            &mut state.r595_q,
2767:            &mut state.r595_elem,
2769:            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
2774:        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
2776:            r595_latch_recovery(gpu_id);
2792:        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
2806:                &mut ws.as_mut().r595_fsp_pkt,
2818:    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
2824:    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
2827:        if !retire_r595(gpu_id, pci, ws, dma) {
2838:        park_r595(gpu_id, ws, dma, true);
2854:fn install_r595_session(
2860:    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
2866:        park_r595(gpu_id, ws, dma, true);
2880:    slot.engine.r595 = R595Link {
2929:        && !r595_bootstrap_available(fw_family)
2935:    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
2937:        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
2958:        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
3069:        let outcome = gsp_transport::execute_gsp_boot(

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_msgq/tests.rs | sed -n '140,355p'; nl -ba src/nvidia/src/gpu/gsp_boot_r595/tests.rs | sed -n '490,525p;1430,1465p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "grep -nE 'x86_64|i686|aarch64' tools/check_kernel_module.py kernel-open/nvidia/Makefile src/nvidia/kernel/Makefile; ls /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch" in /mnt/6tb/nvdriver
 succeeded in 0ms:
tools/check_kernel_module.py:8:assembly=run('objdump','-dr',str(obj));relocs=run('readelf','-rW',str(module));sections=run('readelf','-SW',str(obj));symbols=run('nm','--defined-only',str(obj));undefined=run('nm','-u',str(module));frames={};fn='';first_instr={};instr_at={};fn_entries=set();cur='';entry=False;machine=run('readelf','-h',str(obj));x86_64='X86-64' in machine
tools/check_kernel_module.py:41:ibt_enforced=x86_64 and (ibt_cfg or any(v=='endbr64' for v in first_instr.values()))
grep: kernel-open/nvidia/Makefile: No such file or directory
grep: src/nvidia/kernel/Makefile: No such file or directory
ada
ampere
blackwell
hopper
turing

 succeeded in 0ms:
   140	        let mut n = 0;
   141	        loop {
   142	            let q = if gsp_side {
   143	                &mut self.gsp
   144	            } else {
   145	                &mut self.cpu
   146	            };
   147	            let got = q.receive(&mut self.mem, elem).unwrap();
   148	            let Some(len) = got else { break };
   149	            // A queue never holds more than 62 messages: anything beyond is a broken ring.
   150	            assert!(n < 64, "drain did not terminate");
   151	            fnv1a(&mut self.received, &elem[..len]);
   152	            self.step();
   153	            n += 1;
   154	            if gsp_side {
   155	                let rpc_len = u32::from_le_bytes(elem[0x38..0x3c].try_into().unwrap()) as usize;
   156	                let seq = u32::from_le_bytes(elem[0x48..0x4c].try_into().unwrap());
   157	                build_rpc(reply, 0x2000, seq, (rpc_len * 7) % 3000, 0x5a);
   158	                self.gsp.send(&mut self.mem, reply).unwrap();
   159	                self.step();
   160	                if seq % 5 == 4 {
   161	                    // A stale duplicate (previous element sequence): the CPU side must
   162	                    // consume and skip it (`GspMsgQueueReceiveStatus` retry path).
   163	                    let saved = self.gsp.tx_seq;
   164	                    self.gsp.tx_seq = saved - 1;
   165	                    self.gsp.send(&mut self.mem, reply).unwrap();
   166	                    self.gsp.tx_seq = saved;
   167	                    self.step();
   168	                }
   169	            }
   170	        }
   171	        n
   172	    }
   173	}
   174	
   175	/// Runs the script; returns (chained digest, steps, received digest, cpu msgs sent,
   176	/// times the command queue was full).
   177	pub(super) fn run_script() -> (u64, u32, u64, u32, u32) {
   178	    run_script_flags(MSGQ_FLAGS_SWAP_RX, MSGQ_FLAGS_SWAP_RX)
   179	}
   180	
   181	pub(super) fn run_script_flags(cpu_flags: u32, gsp_flags: u32) -> (u64, u32, u64, u32, u32) {
   182	    let mut w = World::with_flags(cpu_flags, gsp_flags);
   183	    let mut elem: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
   184	    let mut tmp: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
   185	    let mut reply: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
   186	    let mut rng = Rng(0x1234_5678);
   187	    let mut sent = 0;
   188	    let mut busy = 0;
   189	    for k in 0..120u32 {
   190	        let len = (rng.next() % (3 * 4096 + 500)) as usize;
   191	        build_rpc(&mut elem, 0x1000 + k % 50, k, len, k as u8);
   192	        for attempt in 0.. {
   193	            assert!(attempt < 4, "message {k} never fit in the command queue");
   194	            match w.cpu.send(&mut w.mem, &mut elem) {
   195	                Ok(_) => break,
   196	                Err(s) if s == status::BUSY_RETRY => {
   197	                    busy += 1;
   198	                    // Queue full: GSP-RM catches up, then the CPU collects replies.
   199	                    w.drain(true, &mut tmp, &mut reply);
   200	                    w.drain(false, &mut tmp, &mut reply);
   201	                }
   202	                Err(s) => panic!("send {k}: {s:?}"),
   203	            }
   204	        }
   205	        sent += 1;
   206	        w.step();
   207	        // Early on GSP keeps up; later it lags 40 sends, so the command queue fills and
   208	        // the BUSY path runs.
   209	        if (k < 60 && k % 3 == 2) || (k >= 60 && k % 40 == 39) {
   210	            w.drain(true, &mut tmp, &mut reply);
   211	            w.drain(false, &mut tmp, &mut reply);
   212	        }
   213	    }
   214	    w.drain(true, &mut tmp, &mut reply);
   215	    w.drain(false, &mut tmp, &mut reply);
   216	    (w.chain, w.steps, w.received, sent, busy)
   217	}
   218	
   219	#[test]
   220	fn every_message_arrives_in_order_through_wraparound() {
   221	    let mut w = World::new();
   222	    let mut elem: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
   223	    let mut got: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
   224	    // 63 entries per queue; 3-element messages wrap the ring many times.
   225	    for k in 0..200u32 {
   226	        build_rpc(&mut elem, 0x1000, k, 2 * 4096 + 100, k as u8);
   227	        assert_eq!(w.cpu.send(&mut w.mem, &mut elem), Ok(3));
   228	        let len = w.gsp.receive(&mut w.mem, &mut got).unwrap().unwrap();
   229	        assert_eq!(len, 0x30 + 0x20 + 2 * 4096 + 100);
   230	        assert_eq!(&got[0x30..len], &elem[0x30..len]);
   231	        assert_eq!(u32::from_le_bytes(got[0x24..0x28].try_into().unwrap()), k);
   232	    }
   233	    assert_eq!(w.gsp.receive(&mut w.mem, &mut got), Ok(None));
   234	}
   235	
   236	#[test]
   237	fn full_queue_reports_busy_without_writing() {
   238	    let mut w = World::new();
   239	    let mut elem: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
   240	    build_rpc(&mut elem, 0x1000, 0, 4 * 4096, 1); // 5 elements
   241	    for _ in 0..12 {
   242	        assert_eq!(w.cpu.send(&mut w.mem, &mut elem), Ok(5)); // 60 of 62 usable
   243	    }
   244	    let l = SharedQueueLayout::silicon_default();
   245	    let wp = |m: &[u8]| {
   246	        let o = l.cmdq_offset() as usize + 16;
   247	        u32::from_le_bytes(m[o..o + 4].try_into().unwrap())
   248	    };
   249	    let before = wp(&w.mem);
   250	    assert_eq!(w.cpu.send(&mut w.mem, &mut elem), Err(status::BUSY_RETRY));
   251	    assert_eq!(wp(&w.mem), before, "nothing submitted");
   252	    assert_eq!(w.cpu.tx_seq, 12, "sequence not consumed");
   253	}
   254	
   255	#[test]
   256	fn corrupted_element_is_rejected_and_consumed() {
   257	    let mut w = World::new();
   258	    let mut elem: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
   259	    let mut got: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
   260	    build_rpc(&mut elem, 0x1000, 0, 64, 1);
   261	    w.cpu.send(&mut w.mem, &mut elem).unwrap();
   262	    let l = SharedQueueLayout::silicon_default();
   263	    let first_entry = l.cmdq_offset() as usize + 0x1000;
   264	    w.mem[first_entry + 0x60] ^= 0xff;
   265	    assert_eq!(
   266	        w.gsp.receive(&mut w.mem, &mut got),
   267	        Err(status::INVALID_DATA)
   268	    );
   269	    assert_eq!(w.gsp.receive(&mut w.mem, &mut got), Ok(None));
   270	}
   271	
   272	#[test]
   273	fn script_runs() {
   274	    let (_, steps, _, sent, busy) = run_script();
   275	    assert_eq!(sent, 120);
   276	    assert!(busy > 0, "the script must exercise the full-queue path");
   277	    assert!(steps > 240);
   278	}
   279	
   280	/// Digest for `tools/oracle_gsp_595.py`; silent unless `NV_RS_ORACLE_DUMP=1`.
   281	#[test]
   282	fn dump_for_oracle() {
   283	    if std::env::var("NV_RS_ORACLE_DUMP").as_deref() != Ok("1") {
   284	        return;
   285	    }
   286	    // Every combination of the two endpoints' SWAP_RX flags (595 swaps only when both set
   287	    // it); the unsuffixed keys are the both-swap case the boot uses.
   288	    for (cf, gf) in [(1, 1), (0, 0), (1, 0), (0, 1)] {
   289	        let (chain, steps, received, sent, _) = run_script_flags(cf, gf);
   290	        let sfx = if (cf, gf) == (1, 1) {
   291	            std::string::String::new()
   292	        } else {
   293	            std::format!("_{cf}{gf}")
   294	        };
   295	        std::println!("ORACLE\tmsgq_chain{sfx}\t{chain:016x}");
   296	        std::println!("ORACLE\tmsgq_steps{sfx}\t{steps}");
   297	        std::println!("ORACLE\tmsgq_received{sfx}\t{received:016x}");
   298	        std::println!("ORACLE\tmsgq_sent{sfx}\t{sent}");
   299	    }
   300	}
   301	
   302	#[test]
   303	fn element_count_must_match_rpc_length() {
   304	    let mut w = World::new();
   305	    let mut elem: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
   306	    let mut got: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
   307	    build_rpc(&mut elem, 0x1000, 0, 5000, 7); // 0x30 + 0x20 + 5000 bytes = 2 elements
   308	    w.cpu.send(&mut w.mem, &mut elem).unwrap();
   309	    let l = SharedQueueLayout::silicon_default();
   310	    let first = l.cmdq_offset() as usize + 0x1000;
   311	    // Claim 1 element; fix the checksum so only the count is wrong.
   312	    let fix = |m: &mut Vec<u8>, count: u32| {
   313	        m[first + 0x28..first + 0x2c].copy_from_slice(&count.to_le_bytes());
   314	    };
   315	    for bad in [0u32, 1] {
   316	        fix(&mut w.mem, bad);
   317	        let before_seq = w.gsp.rx_seq;
   318	        assert_eq!(
   319	            w.gsp.receive(&mut w.mem, &mut got),
   320	            Err(status::INVALID_DATA)
   321	        );
   322	        assert_eq!(w.gsp.rx_seq, before_seq, "nothing consumed for count {bad}");
   323	    }
   324	    // More slots than published: a record in flight, nothing read or consumed.
   325	    fix(&mut w.mem, 3);
   326	    let before_seq = w.gsp.rx_seq;
   327	    assert_eq!(w.gsp.receive(&mut w.mem, &mut got), Ok(None));
   328	    assert_eq!(w.gsp.rx_seq, before_seq);
   329	    fix(&mut w.mem, 2);
   330	    assert!(w.gsp.receive(&mut w.mem, &mut got).unwrap().is_some());
   331	}
   332	
   333	#[test]
   334	fn padded_element_count_is_accepted_like_stock() {
   335	    // A peer that advertises 2 slots for an RPC that fits in 1 (stock trusts elemCount and
   336	    // checksums the logical length): both slots are consumed, the record is received.
   337	    let mut w = World::new();
   338	    let mut elem: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
   339	    let mut got: Box<[u8; ELEMENT_BUF_BYTES]> = Box::new([0; ELEMENT_BUF_BYTES]);
   340	    build_rpc(&mut elem, 0x1000, 0, 5000, 7); // 2 slots
   341	    w.cpu.send(&mut w.mem, &mut elem).unwrap();
   342	    let l = SharedQueueLayout::silicon_default();
   343	    let first = l.cmdq_offset() as usize + 0x1000;
   344	    // Shrink the RPC to 64 payload bytes (1 slot needed) and re-checksum the logical
   345	    // record; elemCount stays 2.
   346	    let r = QUEUE_ELEMENT_HDR_SIZE as usize;
   347	    let rpc_len = 0x20u32 + 64;
   348	    w.mem[first + r + 8..first + r + 12].copy_from_slice(&rpc_len.to_le_bytes());
   349	    w.mem[first + 0x20..first + 0x24].copy_from_slice(&0u32.to_le_bytes());
   350	    let len = r + rpc_len as usize;
   351	    let sum = checksum32(&w.mem[first..first + 0x2000], len);
   352	    w.mem[first + 0x20..first + 0x24].copy_from_slice(&sum.to_le_bytes());
   353	    let n = w.gsp.receive(&mut w.mem, &mut got).unwrap().unwrap();
   354	    assert_eq!(n, len);
   355	    assert_eq!(w.gsp.rx_seq, 1);
   490	    );
   491	    assert_eq!(
   492	        boot(&mut r, &mut SimBootstrap::default()),
   493	        Err(NvStatus(0x65))
   494	    );
   495	}
   496	
   497	#[test]
   498	fn host_service_boot_events_are_recorded_and_the_wait_goes_on() {
   499	    // Stock logs a failed event handler and keeps polling.
   500	    for f in [
   501	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER,
   502	        event::GSP_LOAD_EXEC_HS_BINARY,
   503	    ] {
   504	        let mut r = rig(
   505	            GspFirmwareChipFamily::Tu10x,
   506	            0,
   507	            vec![(f, 0, 0), (event::GSP_INIT_DONE, 0, 0)],
   508	        );
   509	        let done = boot(&mut r, &mut SimBootstrap::default()).unwrap();
   510	        assert_eq!(done.load_exec_requests, 1);
   511	        assert_eq!(done.last_load_exec, f);
   512	        assert_eq!(done.other_events, 0);
   513	    }
   514	}
   515	
   516	#[test]
   517	fn gsp_that_never_starts_times_out_linking() {
   518	    let mut r = rig(GspFirmwareChipFamily::Tu10x, u32::MAX, vec![]);
   519	    assert_eq!(
   520	        boot(&mut r, &mut SimBootstrap::default()),
   521	        Err(NvStatus(0x65))
   522	    );
   523	}
   524	
   525	#[test]
  1430	#[test]
  1431	fn traced_boot_reports_the_failing_step_and_snapshots_the_element() {
  1432	    // GSP-RM reports a failed init in INIT_DONE's rpc_result.
  1433	    let mut r = rig(
  1434	        GspFirmwareChipFamily::Gb20x,
  1435	        0,
  1436	        vec![(event::GSP_INIT_DONE, 0, 0x55)],
  1437	    );
  1438	    let mut step = R595Step::Start;
  1439	    let res = execute_gsp_boot_r595_traced(
  1440	        &mut r.host,
  1441	        &mut SimBootstrap::default(),
  1442	        RPCS,
  1443	        &mut r.q,
  1444	        &mut r.cpu,
  1445	        &r.layout,
  1446	        &mut r.elem,
  1447	        POLLS,
  1448	        &mut step,
  1449	    );
  1450	    assert_eq!(res, Err(NvStatus(0x55)));
  1451	    assert_eq!(step, R595Step::WaitInitDone);
  1452	    let snap = r595_failure_snapshot(&mut r.host, step, NvStatus(0x55), &r.elem, &r.q);
  1453	    assert_eq!(snap[0], R595Step::WaitInitDone as u32);
  1454	    assert_eq!(snap[1], 0x55);
  1455	    assert_eq!(snap[12], event::GSP_INIT_DONE); // RPC function
  1456	    assert_eq!(snap[13], 0x55); // rpc_result
  1457	    assert_eq!(snap[10], crate::gpu::gsp_rpc::RPC_HEADER_VERSION);
  1458	    assert_eq!(snap[14], 0, "no queue rejection");
  1459	    assert_eq!(snap[19], 1, "one record received");
  1460	    assert_eq!(snap[23], event::GSP_INIT_DONE, "newest in history");
  1461	}

exec
/bin/bash -lc "grep -R -nE 'fn nv_rs_bringup_note|void nv_rs_bringup_note|load_exec_requests|last_load_exec|struct Deadline|fn now_us\\(' src kernel-open | head -100" in /mnt/6tb/nvdriver
 succeeded in 186ms:
grep: kernel-open/nvidia/libnv_rs_core.rlib: binary file matches
src/nvidia/kernel/rmapi_engine.rs:45:    fn nv_rs_bringup_note(pci: *mut c_void, code: u32, value: u32);
src/nvidia/kernel/timer.rs:24:pub(crate) struct DeadlineFields {
src/nvidia/kernel/timer.rs:39:pub(crate) struct DeadlineState {
src/nvidia/kernel/timer.rs:101:struct DeadlineIo<'a> {
src/nvidia/kernel/timer.rs:161:pub(crate) struct DeadlineTimer<'a> {
src/nvidia/kernel/nvdec_bringup.rs:41:    fn nv_rs_bringup_note(pci: *mut c_void, code: u32, value: u32);
src/nvidia/kernel/gsp_bringup.rs:113:    fn nv_rs_bringup_note(pci: *mut c_void, code: u32, value: u32);
src/nvidia/kernel/gsp_bringup.rs:837:    fn now_us(&mut self) -> Option<u64> {
src/nvidia/kernel/gsp_bringup.rs:2163:    fn now_us(&mut self) -> Option<u64> {
src/nvidia/kernel/devinit_bringup.rs:28:    fn nv_rs_bringup_note(pci: *mut c_void, code: u32, value: u32);
src/nvidia/kernel/bar1_bringup.rs:54:    fn nv_rs_bringup_note(pci: *mut c_void, code: u32, value: u32);
src/nvidia/kernel/fifo_ids.rs:76:struct DeadlineOwner<'a, T, D> {
src/nvidia/kernel/adapter_start.rs:33:    fn nv_rs_bringup_note(pci: *mut core::ffi::c_void, code: u32, value: u32);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:454:            load_exec_requests: 0,
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:455:            last_load_exec: 0,
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:510:        assert_eq!(done.load_exec_requests, 1);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:511:        assert_eq!(done.last_load_exec, f);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:878:    fn now_us(&mut self) -> Option<u64> {
src/nvidia/src/gpu/gsp_boot_r595.rs:379:    pub load_exec_requests: u32,
src/nvidia/src/gpu/gsp_boot_r595.rs:380:    pub last_load_exec: u32,
src/nvidia/src/gpu/gsp_boot_r595.rs:469:            done.load_exec_requests = done.load_exec_requests.saturating_add(1);
src/nvidia/src/gpu/gsp_boot_r595.rs:470:            done.last_load_exec = rpc.function;
src/nvidia/src/gpu/gsp_sequencer.rs:132:    fn now_us(&mut self) -> Option<u64> {
src/nvidia/src/gpu/gsp_sequencer.rs:139:pub struct Deadline {
kernel-open/nvidia/gpu_owner.c:392:void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)
kernel-open/nvidia/gpu_bridge.h:19:void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value);

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_sequencer.rs | sed -n '125,185p'; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2145,2174p;2945,2964p;3058,3076p'; nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '385,417p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   125	/// Platform callbacks for sequencer execution beyond raw BAR0 `RegisterIo`.
   126	pub trait SequencerHost: RegisterIo {
   127	    fn delay_us(&mut self, us: u32);
   128	    fn store_reg(&mut self, index: u32, value: u32) -> Result<(), NvStatus>;
   129	    fn core_op(&mut self, op: u32) -> Result<(), NvStatus>;
   130	    /// Monotonic time in microseconds, when the host has a clock. Waits that know it use
   131	    /// wall-clock deadlines (as stock's `gpuSetTimeout` does); without it they count polls.
   132	    fn now_us(&mut self) -> Option<u64> {
   133	        None
   134	    }
   135	}
   136	
   137	/// A wait budget: wall-clock when the host has a clock, otherwise a count of polls.
   138	#[derive(Clone, Copy, Debug)]
   139	pub struct Deadline {
   140	    end_us: Option<u64>,
   141	    polls_left: u32,
   142	}
   143	
   144	impl Deadline {
   145	    /// `budget_us` of wall time, or `polls` checks when the host has no clock.
   146	    pub fn new(host: &mut impl SequencerHost, budget_us: u64, polls: u32) -> Self {
   147	        Self {
   148	            end_us: host.now_us().map(|t| t.saturating_add(budget_us)),
   149	            polls_left: polls.max(1),
   150	        }
   151	    }
   152	    /// Spends one check; `true` once the budget is gone. A clock-backed deadline ignores
   153	    /// the poll count, so neither event storms nor slow MMIO shorten or stretch it.
   154	    pub fn expired(&mut self, host: &mut impl SequencerHost) -> bool {
   155	        match self.end_us {
   156	            Some(end) => host.now_us().is_none_or(|t| t >= end),
   157	            None => {
   158	                if self.polls_left == 0 {
   159	                    return true;
   160	                }
   161	                self.polls_left -= 1;
   162	                false
   163	            }
   164	        }
   165	    }
   166	}
   167	
   168	/// Executes one decoded sequencer command matching `_nv041260rm` (`kgspRunCpuSequencer`).
   169	fn execute_command(host: &mut impl SequencerHost, cmd: Command) -> Result<(), NvStatus> {
   170	    match cmd {
   171	        Command::RegWrite { addr, val } => host.write32(addr, val)?,
   172	        Command::RegModify { addr, mask, val } => {
   173	            // Exact `_nv041260rm` semantics: `(~mask & cur) | val` (val is not masked).
   174	            let cur = host.read32(addr)?;
   175	            host.write32(addr, (cur & !mask) | val)?;
   176	        }
   177	        Command::RegPoll {
   178	            addr,
   179	            mask,
   180	            val,
   181	            timeout_us,
   182	            error: _,
   183	        } => {
   184	            // Exact `_nv041260rm` semantics: `(mask & cur) == val`; timeout always returns 0x65.
   185	            let max_iters = timeout_us.clamp(1, 1_000_000);
  2145	    }
  2146	}
  2147	
  2148	impl SequencerHost for R595Host<'_> {
  2149	    fn delay_us(&mut self, us: u32) {
  2150	        unsafe { nv_rs_os_busy_us(us) };
  2151	    }
  2152	    fn store_reg(&mut self, index: u32, value: u32) -> Result<(), NvStatus> {
  2153	        let slot = self
  2154	            .reg_save_area
  2155	            .get_mut(index as usize)
  2156	            .ok_or(NvStatus::INVALID_ARGUMENT)?;
  2157	        *slot = value;
  2158	        Ok(())
  2159	    }
  2160	    fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
  2161	        Ok(())
  2162	    }
  2163	    fn now_us(&mut self) -> Option<u64> {
  2164	        Some(crate::clock::LinuxClock.monotonic_ns() / 1000)
  2165	    }
  2166	}
  2167	
  2168	/// Releases every buffer the R595 boot allocated, payloads included. Returns `false` if
  2169	/// any buffer failed to release; those stay in their workspace slots (Codex J13), so the
  2170	/// caller must keep the workspace and its DMA context (`retire_r595`).
  2171	#[inline(never)]
  2172	fn release_r595(ws: &mut GspWorkspace, dma: &mut LinuxDma) -> bool {
  2173	    // One at a time: gathering the `Option<DmaBuffer>`s in an array costs a 1.2 KiB frame
  2174	    // and a `memcpy`.
  2945	    // Request firmware in sleepable process context before locking registers.
  2946	    let loaded = match unsafe { LoadedGspFirmware::request(pci, fw_family) } {
  2947	        Ok(fw) => {
  2948	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
  2949	            fw
  2950	        }
  2951	        Err(err) => {
  2952	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
  2953	            return Err(err);
  2954	        }
  2955	    };
  2956	
  2957	    if gsp_abi() == GspAbiVersion::R595 {
  2958	        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
  2959	    }
  2960	
  2961	    let mut ws = HeapWorkspace::allocate()?;
  2962	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2963	    let wpr_dma = DmaBuffer::allocate(&mut dma, GSP_WPR_META_DMA_BYTES)?;
  2964	    let cmdq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
  3058	        }
  3059	        dma.flush_backing(&wpr_dma.backing).map_err(|e| e.0)?;
  3060	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  3061	
  3062	        let mut host = KernelSequencerHost {
  3063	            regs: &mut guard,
  3064	            reg_save_area: [0; 8],
  3065	            dma: &mut dma,
  3066	            cmdq_dma: &cmdq_dma,
  3067	            msgq_dma: &msgq_dma,
  3068	        };
  3069	        let outcome = gsp_transport::execute_gsp_boot(
  3070	            &mut host,
  3071	            plan,
  3072	            &cfg,
  3073	            &mut state.cmdq,
  3074	            &mut state.msgq,
  3075	            &mut state.scratch,
  3076	        )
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
   396	void nv_rs_hardware_inventory_log(struct nv_rs_pci *pci, u32 offset, u32 value)
   397	{
   398	    dev_info(nv_rs_pci_device(pci), "inventory %06x %08x\n", offset, value);
   399	}
   400	void nv_rs_hardware_inventory_firmware(struct nv_rs_pci *pci, int error, u32 records, u32 bytes)
   401	{
   402	    if (error)
   403	        dev_info(nv_rs_pci_device(pci), "inventory firmware container unavailable: %d\n", error);
   404	    else
   405	        dev_info(nv_rs_pci_device(pci), "inventory firmware container: %u records, %u bytes\n",
   406	                 records, bytes);
   407	}
   408	/* Process context. The loader owns the buffer until the matching release. */
   409	int nv_rs_firmware_request(struct nv_rs_pci *pci, const char *name, const u8 **data,
   410	                           size_t *size, void **handle)
   411	{
   412	    const struct firmware *firmware;
   413	    int error;
   414	    if (!pci || !name || !data || !size || !handle)
   415	        return -EINVAL;
   416	    might_sleep();
   417	    error = request_firmware(&firmware, name, nv_rs_pci_device(pci));

exec
/bin/bash -lc "d=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; grep -n -A95 'kgspLoadAndExecuteHsBinary_GA102' \""'$d/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_ga102.c" | head -100; grep -nE '"'kgspLoadAndExecute(HsBinary|GenericBootloader)_' \""'$d/generated/g_kernel_gsp_nvoc.c" | tail -24; nl -ba "$d/src/kernel/gpu/gsp/kernel_gsp.c" | sed -n '"'1590,1628p;1812,1858p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
2032:        pThis->__kgspLoadAndExecuteGenericBootloader__ = &kgspLoadAndExecuteGenericBootloader_5baef9;
2038:            pThis->__kgspLoadAndExecuteGenericBootloader__ = &kgspLoadAndExecuteGenericBootloader_TU102;
2043:            pThis->__kgspLoadAndExecuteGenericBootloader__ = &kgspLoadAndExecuteGenericBootloader_5baef9;
2050:        pThis->__kgspLoadAndExecuteHsBinary__ = &kgspLoadAndExecuteHsBinary_5baef9;
2057:            pThis->__kgspLoadAndExecuteHsBinary__ = &kgspLoadAndExecuteHsBinary_5baef9;
2061:            pThis->__kgspLoadAndExecuteHsBinary__ = &kgspLoadAndExecuteHsBinary_GA102;
  1590	
  1591	        case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_GENERIC_BOOTLOADER:
  1592	            nvStatus = _kgspRpcLoadAndExecuteGenericBootloader(pGpu, pRpc);
  1593	            break;
  1594	
  1595	        case NV_VGPU_MSG_EVENT_GSP_LOAD_EXEC_HS_BINARY:
  1596	            nvStatus = _kgspRpcLoadAndExecuteHsBinary(pGpu, pRpc);
  1597	            break;
  1598	
  1599	        case NV_VGPU_MSG_EVENT_GSP_INIT_DONE:   // Handled by _kgspRpcRecvPoll.
  1600	        default:
  1601	            //
  1602	            // Log, but otherwise ignore unexpected events.
  1603	            //
  1604	            // We will get here if the previous RPC timed out.  The response
  1605	            // eventually comes in as an unexpected event.  The error handling
  1606	            // for the timeout should have already happened.
  1607	            //
  1608	            NV_PRINTF(LEVEL_ERROR, "Unexpected RPC event from GPU%d: 0x%x (%s), sequence: %u\n",
  1609	                      gpuGetInstance(pGpu), event, _getRpcName(event), pMsgHdr->sequence);
  1610	            break;
  1611	    }
  1612	
  1613	    if (nvStatus != NV_OK)
  1614	    {
  1615	        //
  1616	        // Failing to properly handle a specific event does not mean we should stop
  1617	        // processing events/RPCs, so print the error and soldier on.
  1618	        //
  1619	        NV_PRINTF(LEVEL_ERROR,
  1620	                  "Failed to process received event 0x%x (%s) from GPU%d: status=0x%x\n",
  1621	                  event, _getRpcName(event), gpuGetInstance(pGpu), nvStatus);
  1622	    }
  1623	
  1624	done:
  1625	    _kgspCompleteRpcHistoryEntry(pRpc->rpcEventHistory, pRpc->rpcEventHistoryCurrent);
  1626	}
  1627	
  1628	/*!
  1812	_kgspRpcDrainOneEvent
  1813	(
  1814	    OBJGPU          *pGpu,
  1815	    OBJRPC          *pRpc,
  1816	    NvU32            expectedFunc,
  1817	    NvU32            expectedSequence,
  1818	    KernelGspRpcEventHandlerContext rpcHandlerContext
  1819	)
  1820	{
  1821	    NV_STATUS nvStatus;
  1822	
  1823	    // Issue a memory barrier to ensure we see any queue updates.
  1824	    // Note: Without the fence, the CPU may get stuck in an infinite loop
  1825	    //       waiting for a message that has already arrived.
  1826	    portAtomicMemoryFenceFull();
  1827	
  1828	    nvStatus = GspMsgQueueReceiveStatus(pRpc->pMessageQueueInfo, pGpu);
  1829	
  1830	    if (nvStatus == NV_OK)
  1831	    {
  1832	        rpc_message_header_v *pMsgHdr = RPC_HDR;
  1833	
  1834	        if (pMsgHdr->function == expectedFunc &&
  1835	            pMsgHdr->sequence == expectedSequence)
  1836	        {
  1837	            return NV_WARN_MORE_PROCESSING_REQUIRED;
  1838	        }
  1839	
  1840	        _kgspProcessRpcEvent(pGpu, pRpc, rpcHandlerContext);
  1841	    }
  1842	
  1843	    //
  1844	    // We don't expect NV_WARN_MORE_PROCESSING_REQUIRED here.
  1845	    // If we get it we need to suppress it to avoid confusing our caller, for whom it has special meaning.
  1846	    //
  1847	    NV_ASSERT_OR_ELSE(nvStatus != NV_WARN_MORE_PROCESSING_REQUIRED,
  1848	        nvStatus = NV_ERR_GENERIC);
  1849	
  1850	    return nvStatus;
  1851	}
  1852	
  1853	/*!
  1854	 * Handle RPC events from GSP until the event is [an RPC return for] expectedFunc,
  1855	 * or there are no events available in the buffer.
  1856	 *
  1857	 * Also dump GSP logs, and check for severe errors coming from GSP.
  1858	 *

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '638,738p'; grep -nE 'GspTransport|GspRpcQueue|RpcHeader::decode|receive\\(' src/nvidia/src/gpu/gsp_transport.rs; grep -nE 'pub const RPC_HEADER_BYTES|struct RpcHeader|fn decode' src/nvidia/src/gpu/gsp_rpc.rs; grep -R -nE 'queueElementSizeMax|QUEUE_ELEMENT_SIZE_MAX' src/nvidia/src/gpu/gsp_queues.rs | head" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   638	}
   639	
   640	/// `_issueRpcAndWait`: refuse when fatal (`_kgspRpcSanityCheck` → `RESET_REQUIRED`), send
   641	/// with the next counted sequence, wait for the reply with that function and sequence
   642	/// (fatal events end the wait), bounded final drain, stock result mapping. On success the
   643	/// reply payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`; returns `len`.
   644	#[inline(never)]
   645	#[allow(clippy::too_many_arguments)]
   646	pub fn issue_rpc_and_wait_r595<H: SequencerHost>(
   647	    host: &mut H,
   648	    q: &mut GspRpcQueue,
   649	    mem: &mut (impl QueueMem + ?Sized),
   650	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   651	    st: &mut R595Rpc,
   652	    function: u32,
   653	    payload: &[u8],
   654	    send_polls: u32,
   655	    reply_polls: u32,
   656	) -> Result<usize, NvStatus> {
   657	    if st.fatal {
   658	        return Err(NV_ERR_RESET_REQUIRED);
   659	    }
   660	    let seq = st.sequence;
   661	    st.sequence = st.sequence.wrapping_add(1);
   662	    send_rpc_r595(host, q, mem, elem, function, payload, seq, send_polls)
   663	        .map_err(map_send_error)?;
   664	    wait_reply_r595(host, q, mem, elem, st, function, seq, reply_polls)
   665	}
   666	
   667	/// `_issueRpcAndWaitLarge` with `bBidirectional` (`_issueRpcLarge`): `payload` goes out as
   668	/// one record or, when larger than one RPC, as a first record plus `CONTINUATION_RECORD`s,
   669	/// every record taking a counted sequence. The reply comes back the same way: the record
   670	/// for `(function, first sequence)`, then one `CONTINUATION_RECORD` per extra request
   671	/// record at the following sequences; their payloads are concatenated into `rx_out`.
   672	/// Returns the reply byte count (at most `rx_out.len()`).
   673	#[inline(never)]
   674	#[allow(clippy::too_many_arguments)]
   675	pub fn issue_rpc_and_wait_large_r595<H: SequencerHost>(
   676	    host: &mut H,
   677	    q: &mut GspRpcQueue,
   678	    mem: &mut (impl QueueMem + ?Sized),
   679	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   680	    st: &mut R595Rpc,
   681	    function: u32,
   682	    payload: &[u8],
   683	    rx_out: &mut [u8],
   684	    send_polls: u32,
   685	    reply_polls: u32,
   686	) -> Result<usize, NvStatus> {
   687	    if st.fatal {
   688	        return Err(NV_ERR_RESET_REQUIRED);
   689	    }
   690	    let chunk = MAX_RPC_BYTES - RPC_HEADER_BYTES;
   691	    let first = st.sequence;
   692	    let mut records = 0u32;
   693	    let mut f = function;
   694	    let mut off = 0usize;
   695	    loop {
   696	        // An empty payload is still one record.
   697	        let end = (off + chunk).min(payload.len());
   698	        let seq = st.sequence;
   699	        st.sequence = st.sequence.wrapping_add(1);
   700	        send_rpc_r595(host, q, mem, elem, f, &payload[off..end], seq, send_polls)
   701	            .map_err(map_send_error)?;
   702	        records += 1;
   703	        f = func::CONTINUATION_RECORD;
   704	        off = end;
   705	        if off >= payload.len() {
   706	            break;
   707	        }
   708	    }
   709	    // Reply: the first record, then — after a fragmented request — continuation records
   710	    // while transaction bytes remain (`remainingSize` counts the original request bytes,
   711	    // independent of how much `rx_out` can hold). Per-record results are not evaluated;
   712	    // the status is the last received header's, mapped without the API-control exception.
   713	    let mut got = 0usize;
   714	    let (plen, mut last_result) =
   715	        wait_reply_raw_r595(host, q, mem, elem, st, function, first, reply_polls)?;
   716	    let take = |elem: &[u8; ELEMENT_BUF_BYTES], plen: usize, got: &mut usize, rx: &mut [u8]| {
   717	        let n = plen.min(rx.len() - *got);
   718	        copy_bytes_novec(&mut rx[*got..*got + n], &elem[PAYLOAD_OFF..PAYLOAD_OFF + n]);
   719	        *got += n;
   720	    };
   721	    take(elem, plen, &mut got, rx_out);
   722	    let mut remaining = payload.len().saturating_sub(plen);
   723	    let mut left = records - 1;
   724	    let mut seq = first.wrapping_add(1);
   725	    while remaining > 0 && left > 0 {
   726	        let (plen, result) = wait_reply_raw_r595(
   727	            host,
   728	            q,
   729	            mem,
   730	            elem,
   731	            st,
   732	            func::CONTINUATION_RECORD,
   733	            seq,
   734	            reply_polls,
   735	        )?;
   736	        let plen = plen.min(remaining);
   737	        if plen == 0 {
   738	            return Err(NvStatus(0x25)); // no progress: NV_ERR_INVALID_DATA
9:pub const RPC_HEADER_BYTES: usize = 0x20;
280:pub struct RpcHeader {
321:    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
500:    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
713:    pub fn decode(bytes: &[u8]) -> Result<(Self, &[u8]), Error> {
768:    pub fn decode(bytes: &[u8]) -> Result<(Self, &[u8]), Error> {
841:    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
947:    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
1015:    pub fn decode(bytes: &[u8]) -> Result<(Self, usize), Error> {
1074:    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
1114:    pub fn decode_v1(bytes: &[u8]) -> Result<Self, Error> {
1184:    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
1396:    pub fn decode(payload: &[u8]) -> Result<Self, Error> {
29:/// `queueElementSizeMax` (`RM_PAGE_SIZE * 16`).
30:pub const QUEUE_ELEMENT_SIZE_MAX: u64 = RM_PAGE_SIZE * 16;
297:        put(0x30, &QUEUE_ELEMENT_SIZE_MAX.to_le_bytes());

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2038,2149p;2555,2615p;2780,2846p'; grep -R -n 'struct RegisterGuard\\|fn lock_registers\\|struct RegisterLease' src/nvidia/kernel/" in /mnt/6tb/nvdriver
 exited 1 in 0ms:
  2038	        None => false,
  2039	    }
  2040	}
  2041	
  2042	/// The R595 shared queue block, reached word by word (`read/write_shared_word`) and entry
  2043	/// by entry (`read/write_backing`): GSP writes other parts of the same coherent block
  2044	/// concurrently, so it is never copied wholesale.
  2045	struct DmaQueueMem<'a> {
  2046	    dma: &'a mut LinuxDma,
  2047	    /// The contiguous block, or `None` when the block is `pages`.
  2048	    buf: Option<&'a DmaBuffer>,
  2049	    pages: &'a [Option<DmaBuffer>],
  2050	    len: usize,
  2051	}
  2052	
  2053	impl DmaQueueMem<'_> {
  2054	    /// The buffer holding byte `off` and the offset inside it.
  2055	    fn at(&self, off: usize) -> Option<(&DmaBuffer, usize)> {
  2056	        match self.buf {
  2057	            Some(b) => Some((b, off)),
  2058	            None => Some((self.pages.get(off / 0x1000)?.as_ref()?, off % 0x1000)),
  2059	        }
  2060	    }
  2061	    /// Bytes from `off` to the end of its buffer.
  2062	    fn run(&self, off: usize) -> usize {
  2063	        match self.buf {
  2064	            Some(_) => self.len - off,
  2065	            None => 0x1000 - off % 0x1000,
  2066	        }
  2067	    }
  2068	}
  2069	
  2070	impl QueueMem for DmaQueueMem<'_> {
  2071	    fn len(&self) -> usize {
  2072	        self.len
  2073	    }
  2074	    fn rd32(&mut self, off: usize) -> Option<u32> {
  2075	        if off + 4 > self.len || off % 4 != 0 {
  2076	            return None;
  2077	        }
  2078	        let (b, o) = self.at(off)?;
  2079	        let (backing, mapping) = (b.backing, b.mapping);
  2080	        unsafe { self.dma.read_shared_word(&backing, &mapping, o as u64) }.ok()
  2081	    }
  2082	    fn wr32(&mut self, off: usize, v: u32) -> Option<()> {
  2083	        if off + 4 > self.len || off % 4 != 0 {
  2084	            return None;
  2085	        }
  2086	        let (b, o) = self.at(off)?;
  2087	        let (backing, mapping) = (b.backing, b.mapping);
  2088	        unsafe { self.dma.write_shared_word(&backing, &mapping, o as u64, v) }.ok()
  2089	    }
  2090	    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {
  2091	        if off + dst.len() > self.len {
  2092	            return None;
  2093	        }
  2094	        let mut done = 0;
  2095	        while done < dst.len() {
  2096	            let n = self.run(off + done).min(dst.len() - done);
  2097	            let (b, o) = self.at(off + done)?;
  2098	            let backing = b.backing;
  2099	            unsafe { self.dma.read_backing(&backing, o as u64, &mut dst[done..done + n]) }.ok()?;
  2100	            done += n;
  2101	        }
  2102	        Some(())
  2103	    }
  2104	    fn write(&mut self, off: usize, src: &[u8]) -> Option<()> {
  2105	        if off + src.len() > self.len {
  2106	            return None;
  2107	        }
  2108	        let mut done = 0;
  2109	        while done < src.len() {
  2110	            let n = self.run(off + done).min(src.len() - done);
  2111	            let (b, o) = self.at(off + done)?;
  2112	            let backing = b.backing;
  2113	            unsafe { self.dma.write_backing(&backing, o as u64, &src[done..done + n]) }.ok()?;
  2114	            done += n;
  2115	        }
  2116	        Some(())
  2117	    }
  2118	    fn fence(&mut self) {
  2119	        match self.buf {
  2120	            Some(b) => {
  2121	                let _ = self.dma.flush_backing(&b.backing);
  2122	            }
  2123	            // Every page: non-coherent ARM64 needs each one cleaned.
  2124	            None => {
  2125	                for b in self.pages.iter().flatten() {
  2126	                    let _ = self.dma.flush_backing(&b.backing);
  2127	                }
  2128	            }
  2129	        }
  2130	    }
  2131	}
  2132	
  2133	/// Register host for the R595 boot: no ring-copy hooks, the queues live in shared memory.
  2134	struct R595Host<'a> {
  2135	    regs: &'a mut LockedGpuRegisters,
  2136	    reg_save_area: [u32; 8],
  2137	}
  2138	
  2139	impl RegisterIo for R595Host<'_> {
  2140	    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
  2141	        self.regs.read32(offset)
  2142	    }
  2143	    fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
  2144	        self.regs.write32(offset, value)
  2145	    }
  2146	}
  2147	
  2148	impl SequencerHost for R595Host<'_> {
  2149	    fn delay_us(&mut self, us: u32) {
  2555	
  2556	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2557	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2558	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2559	    // (stock marks it so), so the latch is set even though nothing was published.
  2560	    let admitted = (|| {
  2561	        let mut guard = unsafe { lease.lock_register_io() }?;
  2562	        let mut probe = R595Host {
  2563	            regs: &mut guard,
  2564	            reg_save_area: [0; 8],
  2565	        };
  2566	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2567	            &mut probe,
  2568	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2569	        )
  2570	        .map_err(|e| {
  2571	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2572	                r595_latch_recovery(gpu_id);
  2573	            }
  2574	            status_errno(e)
  2575	        })
  2576	    })();
  2577	    if let Err(e) = admitted {
  2578	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2579	        return Err(e);
  2580	    }
  2581	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2582	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2583	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2584	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2585	        return Err(-5);
  2586	    }
  2587	    let mut touched = false;
  2588	    let mut cot_sent = false;
  2589	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2590	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  2591	    let mut halted = false;
  2592	    let mut clock_boost = false;
  2593	    let res = (|| {
  2594	        let mut guard = unsafe { lease.lock_register_io() }?;
  2595	        {
  2596	            let mut probe = R595Host {
  2597	                regs: &mut guard,
  2598	                reg_save_area: [0; 8],
  2599	            };
  2600	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  2601	            let st = ws.as_mut();
  2602	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  2603	                &mut probe,
  2604	                &mut st.r595_fsp_pkt,
  2605	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2606	            );
  2607	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  2608	                clock_boost as u8;
  2609	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  2610	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  2611	                .map_err(status_errno)?;
  2612	        }
  2613	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  2614	            // An unreadable FB-size register must not size the WPR heap.
  2615	            match guard.read(a) {
  2780	        unsafe {
  2781	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  2782	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  2783	        }
  2784	        Ok(())
  2785	    })();
  2786	
  2787	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  2788	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  2789	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  2790	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  2791	    if let (Some(rpc), Ok(())) = (keep, &res) {
  2792	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  2793	        return Ok(());
  2794	    }
  2795	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  2796	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  2797	    // stock attempts it and only logs a failure.
  2798	    if clock_boost {
  2799	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  2800	            let mut host = R595Host {
  2801	                regs: &mut guard,
  2802	                reg_save_area: [0; 8],
  2803	            };
  2804	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  2805	                &mut host,
  2806	                &mut ws.as_mut().r595_fsp_pkt,
  2807	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2808	            )
  2809	            .is_err()
  2810	            {
  2811	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  2812	            }
  2813	        }
  2814	    }
  2815	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  2816	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  2817	    let _ = touched;
  2818	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  2819	        cot_sent,
  2820	        halted,
  2821	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  2822	        cot_sent && !halted && stop_gsp_engine(lease, family),
  2823	    );
  2824	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  2825	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  2826	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  2827	        if !retire_r595(gpu_id, pci, ws, dma) {
  2828	            return Err(res.err().unwrap_or(-5));
  2829	        }
  2830	    } else {
  2831	        // The COT may have been published and the halt is unconfirmed: contain (no new
  2832	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  2833	        // BME clear is noted; the memory stays owned either way.
  2834	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2835	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2836	        }
  2837	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  2838	        park_r595(gpu_id, ws, dma, true);
  2839	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  2840	        return Err(res.err().unwrap_or(-5));
  2841	    }
  2842	    match res {
  2843	        // Without a live R595 session the boot was torn down again.
  2844	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  2845	        other => other,
  2846	    }

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_rpc.rs | sed -n '279,352p'; grep -nE 'fn fence|impl QueueMem|fn rd32' src/nvidia/kernel/gsp_bringup.rs src/nvidia/src/gpu/gsp_msgq.rs; ls -l reports/kernel-module-codegen-validation.json kernel-open/nvidia/nv_rs_kernel.o; cat reports/kernel-module-codegen-validation.json | head -c 1200" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   279	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   280	pub struct RpcHeader {
   281	    pub header_version: u32,
   282	    pub signature: u32,
   283	    pub length: u32,
   284	    pub function: u32,
   285	    pub rpc_result: u32,
   286	    pub rpc_result_private: u32,
   287	    pub sequence: u32,
   288	    pub cpu_rm_gfid: u32,
   289	}
   290	
   291	impl RpcHeader {
   292	    /// Constructs a new outbound RPC header matching `_nv054965rm`.
   293	    pub const fn request(function: u32, payload_bytes: u32, sequence: u32, gfid: u32) -> Self {
   294	        Self {
   295	            header_version: RPC_HEADER_VERSION,
   296	            signature: RPC_SIGNATURE,
   297	            length: payload_bytes.saturating_add(RPC_HEADER_BYTES as u32),
   298	            function,
   299	            rpc_result: RPC_RESULT_SENTINEL,
   300	            rpc_result_private: RPC_RESULT_SENTINEL,
   301	            sequence,
   302	            cpu_rm_gfid: gfid,
   303	        }
   304	    }
   305	
   306	    pub fn encode(&self, out: &mut [u8]) -> Result<(), Error> {
   307	        if out.len() < RPC_HEADER_BYTES {
   308	            return Err(Error::BufferTooSmall);
   309	        }
   310	        out[0..4].copy_from_slice(&self.header_version.to_le_bytes());
   311	        out[4..8].copy_from_slice(&self.signature.to_le_bytes());
   312	        out[8..12].copy_from_slice(&self.length.to_le_bytes());
   313	        out[12..16].copy_from_slice(&self.function.to_le_bytes());
   314	        out[16..20].copy_from_slice(&self.rpc_result.to_le_bytes());
   315	        out[20..24].copy_from_slice(&self.rpc_result_private.to_le_bytes());
   316	        out[24..28].copy_from_slice(&self.sequence.to_le_bytes());
   317	        out[28..32].copy_from_slice(&self.cpu_rm_gfid.to_le_bytes());
   318	        Ok(())
   319	    }
   320	
   321	    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
   322	        if bytes.len() < RPC_HEADER_BYTES {
   323	            return Err(Error::BufferTooSmall);
   324	        }
   325	        let rd =
   326	            |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
   327	        let hdr = Self {
   328	            header_version: rd(0),
   329	            signature: rd(4),
   330	            length: rd(8),
   331	            function: rd(12),
   332	            rpc_result: rd(16),
   333	            rpc_result_private: rd(20),
   334	            sequence: rd(24),
   335	            cpu_rm_gfid: rd(28),
   336	        };
   337	        if hdr.header_version != RPC_HEADER_VERSION {
   338	            return Err(Error::BadVersion);
   339	        }
   340	        if hdr.signature != RPC_SIGNATURE {
   341	            return Err(Error::BadSignature);
   342	        }
   343	        if (hdr.length as usize) < RPC_HEADER_BYTES {
   344	            return Err(Error::BadLength);
   345	        }
   346	        Ok(hdr)
   347	    }
   348	
   349	    pub const fn status(&self) -> NvStatus {
   350	        NvStatus(self.rpc_result)
   351	    }
   352	}
src/nvidia/kernel/gsp_bringup.rs:2070:impl QueueMem for DmaQueueMem<'_> {
src/nvidia/kernel/gsp_bringup.rs:2074:    fn rd32(&mut self, off: usize) -> Option<u32> {
src/nvidia/kernel/gsp_bringup.rs:2118:    fn fence(&mut self) {
src/nvidia/src/gpu/gsp_msgq.rs:40:fn rd32(buf: &[u8], off: usize) -> Option<u32> {
src/nvidia/src/gpu/gsp_msgq.rs:50:    fn rd32(&mut self, off: usize) -> Option<u32>;
src/nvidia/src/gpu/gsp_msgq.rs:56:    fn fence(&mut self) {}
src/nvidia/src/gpu/gsp_msgq.rs:62:impl QueueMem for [u8] {
src/nvidia/src/gpu/gsp_msgq.rs:66:    fn rd32(&mut self, off: usize) -> Option<u32> {
src/nvidia/src/gpu/gsp_msgq.rs:85:fn read_tx_header(mem: &mut (impl QueueMem + ?Sized), off: usize) -> Option<MsgqTxHeader> {
src/nvidia/src/gpu/gsp_msgq.rs:218:        mem: &mut (impl QueueMem + ?Sized),
src/nvidia/src/gpu/gsp_msgq.rs:263:        mem: &mut (impl QueueMem + ?Sized),
src/nvidia/src/gpu/gsp_msgq.rs:338:    pub fn tx_free_space(&mut self, mem: &mut (impl QueueMem + ?Sized)) -> u32 {
src/nvidia/src/gpu/gsp_msgq.rs:359:    pub fn tx_write_buffer(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Option<usize> {
src/nvidia/src/gpu/gsp_msgq.rs:372:    pub fn tx_submit(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Result<(), i32> {
src/nvidia/src/gpu/gsp_msgq.rs:402:    pub fn rx_available(&mut self, mem: &mut (impl QueueMem + ?Sized)) -> u32 {
src/nvidia/src/gpu/gsp_msgq.rs:421:    pub fn rx_read_buffer(&mut self, mem: &mut (impl QueueMem + ?Sized), n: u32) -> Option<usize> {
src/nvidia/src/gpu/gsp_msgq.rs:436:        mem: &mut (impl QueueMem + ?Sized),
src/nvidia/src/gpu/gsp_msgq.rs:550:        mem: &mut (impl QueueMem + ?Sized),
src/nvidia/src/gpu/gsp_msgq.rs:589:        mem: &mut (impl QueueMem + ?Sized),
ls: cannot access 'kernel-open/nvidia/nv_rs_kernel.o': No such file or directory
-rw-rw-r-- 1 darask darask 10126 Dec  4 09:59 reports/kernel-module-codegen-validation.json
{
  "passed": false,
  "checks": {
    "no_unresolved_private_or_Rust_runtime_symbols": true,
    "no_unsupported_GOT_relocations": false,
    "no_SIMD_x87_registers": true,
    "no_Rust_unwind_sections": true,
    "bounded_fixed_function_stack": true,
    "no_dynamic_RSP_subtraction": true,
    "no_RSP_redzone_reference": true,
    "endbr64_at_data_relocation_targets": true,
    "protocol_exports_present": true,
    "distinct_diagnostic_module_name": true,
    "no_PCI_aliases": true
  },
  "largest_conservative_function_stack_bytes": 1016,
  "ibt_gate_enforced": false,
  "functions_without_endbr": 1788,
  "endbr64_at_every_function_entry_informational": false,
  "data_relocations_to_code": 11028,
  "data_relocation_targets_without_endbr": 11028,
  "data_relocations_pointing_inside_a_function": 10772,
  "elf_machine": "Advanced Micro Devices X86-64",
  "object_sha256": "6429bfa635927b03c51745a87e0a4861708ffac22e777d8ac283df430a3d67b1",
  "module_sha256": "6a7c4f85be1b9280404cc4c5932c30cb25ae7dc7ba58e9f077dcd71c8efc4688",
  "undefined_kernel_symbols": [
    "                 U BUG_func",
    "                 U __SCT__might_resched",
    "                 U __SCT__preempt_schedule",
exec
/bin/bash -lc "grep -R -n 'kgspLoadAndExecuteHsBinary_GA102' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src | head; nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c | sed -n '458,533p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_falcon_ga102.c:311:kgspLoadAndExecuteHsBinary_GA102
   458	 *  NV_ERR_BUSY_RETRY           - No space in the queue.
   459	 *  NV_ERR_INVALID_STATE        - Something really bad happenned.
   460	 */
   461	NV_STATUS GspMsgQueueSendCommand(MESSAGE_QUEUE_INFO *pMQI, OBJGPU *pGpu)
   462	{
   463	    GSP_MSG_QUEUE_ELEMENT *pCQE = pMQI->pCmdQueueElement;
   464	    NvU8      *pSrc             = (NvU8 *)pCQE;
   465	    NvU8      *pNextElement     = NULL;
   466	    int        nRet;
   467	    NvU32      i;
   468	    RMTIMEOUT  timeout;
   469	    NV_STATUS  nvStatus         = NV_OK;
   470	    NvU32      msgLen           = pMQI->queueElementHdrSize +
   471	                                  pMQI->pCmdQueueElement->rpc.length;
   472	
   473	    if ((msgLen < sizeof(GSP_MSG_QUEUE_ELEMENT)) ||
   474	        (msgLen > pMQI->queueElementSizeMax))
   475	    {
   476	        NV_PRINTF(LEVEL_ERROR, "Incorrect message length %u\n",
   477	            pMQI->pCmdQueueElement->rpc.length);
   478	        nvStatus = NV_ERR_INVALID_PARAM_STRUCT;
   479	        goto done;
   480	    }
   481	
   482	    // Make sure the queue element in our working space is zero padded for checksum.
   483	    if ((msgLen & 7) != 0)
   484	        portMemSet(pSrc + msgLen, 0, 8 - (msgLen & 7));
   485	
   486	    pCQE->seqNum    = pMQI->txSeqNum;
   487	    pCQE->elemCount = gspMsgQueueBytesToElements(msgLen, pMQI->queueElementSizeMin);
   488	    pCQE->checkSum  = 0; // The checkSum field is included in the checksum calculation, so zero it.
   489	
   490	    if (gpuIsCCFeatureEnabled(pGpu))
   491	    {
   492	        ConfidentialCompute *pCC = GPU_GET_CONF_COMPUTE(pGpu);
   493	
   494	        // Use sequence number as AAD.
   495	        portMemCopy((NvU8*)pCQE->aadBuffer, sizeof(pCQE->aadBuffer), (NvU8 *)&pCQE->seqNum, sizeof(pCQE->seqNum));
   496	
   497	        // We need to encrypt the full queue elements to obscure the data.
   498	        nvStatus = ccslEncryptWithRotationChecks(pCC->pRpcCcslCtx,
   499	                               (pCQE->elemCount * pMQI->queueElementSizeMin) - pMQI->queueElementHdrSize,
   500	                               pSrc + pMQI->queueElementHdrSize,
   501	                               (NvU8*)pCQE->aadBuffer,
   502	                               sizeof(pCQE->aadBuffer),
   503	                               pSrc + pMQI->queueElementHdrSize,
   504	                               pCQE->authTagBuffer);
   505	
   506	        if (nvStatus != NV_OK)
   507	        {
   508	            // Do not re-try if encryption fails.
   509	            NV_PRINTF(LEVEL_ERROR, "Encryption failed with status = 0x%x.\n", nvStatus);
   510	            if (nvStatus == NV_ERR_INSUFFICIENT_RESOURCES)
   511	            {
   512	                // We hit potential IV overflow, this is fatal.
   513	                NV_PRINTF(LEVEL_ERROR, "Fatal error detected in RPC encrypt: IV overflow!\n");
   514	                confComputeSetErrorState(pGpu, pCC);
   515	            }
   516	            return nvStatus;
   517	        }
   518	
   519	        // Now that encryption covers elements completely, include them in checksum.
   520	        pCQE->checkSum = _checkSum32(pSrc, pCQE->elemCount * pMQI->queueElementSizeMin);
   521	    }
   522	    else
   523	    {
   524	        pCQE->checkSum = _checkSum32(pSrc, msgLen);
   525	    }
   526	
   527	    if (pMQI->bErrorInjectionEnabled)
   528	    {
   529	        NvU32 *pData = (NvU32 *)pSrc;
   530	        *pData = 0xFFFFFFFF;
   531	    }
   532	
   533	    for (i = 0; i < pCQE->elemCount; i++)

exec
/bin/bash -lc "grep -n -F 'n_elements as usize' reports/codex-review-r595-round13.md | head -5; grep -n -F 'max_retries +=' reports/codex-review-r595-round13.md | head -4" in /mnt/6tb/nvdriver
 succeeded in 0ms:
1049:   574	                        || n_elements as usize * PAGE > ELEMENT_BUF_BYTES
2293:   574	                        || n_elements as usize * PAGE > ELEMENT_BUF_BYTES
6524:   574	                        || n_elements as usize * PAGE > ELEMENT_BUF_BYTES
1067:   592	                            max_retries += 1;
2311:   592	                            max_retries += 1;
6542:   592	                            max_retries += 1;

exec
/bin/bash -lc 'f=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_falcon_ga102.c; nl -ba "$f" | sed -n '"'311,417p'; grep -R -n 'read_shared_word' kernel-open/nvidia/*.[ch] src/nvidia/kernel/dma*.rs | head -30" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   311	kgspLoadAndExecuteHsBinary_GA102
   312	(
   313	    OBJGPU    *pGpu,
   314	    KernelGsp *pKernelGsp,
   315	    GspLoadExecHsBinaryParams *pParams
   316	)
   317	{
   318	    NvU32               dmaCmd = 0;
   319	    NvU32               memOff = 0;
   320	    NvU32               data = 0;
   321	    NV_STATUS           status;
   322	    KernelFalcon        *pKernelFlcn = staticCast(pKernelGsp, KernelFalcon);
   323	
   324	    // Wait for the GSP processor suspend to complete.
   325	    status = kgspWaitForProcessorSuspend_HAL(pGpu, pKernelGsp);
   326	    if (status != NV_OK)
   327	    {
   328	        NvU32 mailbox0 = kflcnRegRead_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_MAILBOX0);
   329	        NV_PRINTF(LEVEL_ERROR, "Timeout waiting for falcon to suspend. mailbox0: 0x%x\n", mailbox0);
   330	        return status;
   331	    }
   332	
   333	    // Perform core reset.
   334	    NV_ASSERT_OK_OR_RETURN(kflcnReset_HAL(pGpu, pKernelFlcn));
   335	
   336	    kflcnDisableCtxReq_HAL(pGpu, pKernelFlcn);
   337	
   338	    // Program Transcfg to fetch the DMA data
   339	    data = GPU_REG_RD32(pGpu, pKernelFlcn->fbifBase + NV_PFALCON_FBIF_TRANSCFG(0 /* ctxDma */));
   340	    data = FLD_SET_DRF(_PFALCON, _FBIF_TRANSCFG, _TARGET, _LOCAL_FB, data);
   341	    data = FLD_SET_DRF(_PFALCON, _FBIF_TRANSCFG, _MEM_TYPE, _PHYSICAL, data);
   342	    data = FLD_SET_DRF(_PFALCON, _FBIF_TRANSCFG, _ENGINE_ID_FLAG, _BAR2_FN0, data);
   343	    GPU_REG_WR32(pGpu, pKernelFlcn->fbifBase + NV_PFALCON_FBIF_TRANSCFG(0 /* ctxDma */), data);
   344	
   345	    // Prepare DMA command
   346	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _WRITE, _FALSE, dmaCmd);
   347	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _SIZE, _256B, dmaCmd);
   348	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _CTXDMA, 0, dmaCmd);
   349	
   350	    // Prepare DMA command for IMEM
   351	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _IMEM, _TRUE, dmaCmd);
   352	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _SEC, 0x1, dmaCmd);
   353	
   354	    // Perform DMA for IMEM
   355	    NV_ASSERT_OK_OR_RETURN(
   356	        s_dmaTransfer_GA102(pGpu, pKernelFlcn,
   357	                            pParams->ucodeImemPA,    // dest
   358	                            pParams->ucodeImemVA,    // memOff
   359	                            pParams->imemPhysAddr,   // srcPhysAddr
   360	                            pParams->ucodeImemSize,  // sizeInBytes
   361	                            dmaCmd));
   362	
   363	    // Prepare DMA command for DMEM
   364	    dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _IMEM, _FALSE, dmaCmd);
   365	    dmaCmd = FLD_SET_DRF_NUM(_PFALCON, _FALCON_DMATRFCMD, _SEC, 0x0, dmaCmd);
   366	
   367	    if (pParams->ucodeDmemVA != FLCN_DMEM_VA_INVALID)
   368	    {
   369	        dmaCmd = FLD_SET_DRF(_PFALCON, _FALCON_DMATRFCMD, _SET_DMTAG, _TRUE, dmaCmd);
   370	        memOff = pParams->ucodeDmemVA;
   371	    }
   372	
   373	    NV_ASSERT_OK_OR_RETURN(
   374	        s_dmaTransfer_GA102(pGpu, pKernelFlcn,
   375	                            pParams->ucodeDmemPA,    // dest
   376	                            memOff,                  // memOff
   377	                            pParams->dmemPhysAddr,   // srcPhysAddr
   378	                            pParams->ucodeDmemSize,  // sizeInBytes
   379	                            dmaCmd));
   380	
   381	    // Program BootRom registers for PKC signature validation.
   382	    _kgspSetupPkcParams(pGpu, pKernelFlcn, pParams->hsSigDmemAddr,
   383	                        pParams->engineIdMask, pParams->ucodeId);
   384	
   385	    //
   386	    // Write FLCN_ERR_BINARY_NOT_STARTED in falcon mailbox register
   387	    // For binaries like ACR, which reads MAILBOX0 register to propagate error code, 0 is considered as success
   388	    // If binary fails to start, ACR thinks it has succeeded even it is not. Writing NOT_STARTED help to identify
   389	    // such cases.
   390	    kflcnRegWrite_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_MAILBOX0, FLCN_ERR_BINARY_NOT_STARTED);
   391	
   392	    // Set BOOTVEC to start of secure code.
   393	    kflcnRegWrite_HAL(pGpu, pKernelFlcn, NV_PFALCON_FALCON_BOOTVEC, pParams->ucodeImemVA);
   394	
   395	    // Start CPU now
   396	    kflcnStartCpu_HAL(pGpu, pKernelFlcn);
   397	
   398	    NV_ASSERT_OK_OR_RETURN(kflcnWaitForHalt_HAL(pGpu, pKernelFlcn, GPU_TIMEOUT_DEFAULT, 0));
   399	
   400	    // Resume RISC-V
   401	    return kgspExecuteCoreResume_HAL(pGpu, pKernelGsp);
   402	}
src/nvidia/kernel/dma.rs:186:    pub unsafe fn read_shared_word(
src/nvidia/kernel/dma.rs:203:    /// Same device protocol and retained mapping requirements as read_shared_word.

exec
/bin/bash -lc "stat -c '%y %n' src/nvidia/src/gpu/gsp_{msgq,boot_r595}.rs src/nvidia/kernel/gsp_bringup.rs reports/kernel-module-codegen-validation.json; find . -maxdepth 6 \\( -name 'nvidia_rs.ko' -o -name 'nv_rs.o' -o -name 'nv_rs_kernel*.o' -o -name '*rust*.o' \\) -printf '%TY-%Tm-%Td %TH:%TM:%TS %p\\n' | head -40; head -16 tools/check_kernel_module.py; grep -inE 'GOT|memset|memcpy' reports/kernel-module-codegen-validation.json" in /mnt/6tb/nvdriver
 succeeded in 0ms:
2026-12-04 09:59:44.468424334 +0900 src/nvidia/src/gpu/gsp_msgq.rs
2026-12-04 09:57:57.305752881 +0900 src/nvidia/src/gpu/gsp_boot_r595.rs
2026-12-04 10:00:10.913531194 +0900 src/nvidia/kernel/gsp_bringup.rs
2026-12-04 09:59:31.933708705 +0900 reports/kernel-module-codegen-validation.json
2026-12-04 09:53:17.8699726320 ./target/vm-module/rust_backing.o
2026-12-04 08:30:38.7361325000 ./target/vm-gb202/root/nvidia_rs.ko
2026-12-04 10:00:20.2548976210 ./kernel-open/nvidia_rs.ko
2026-12-04 10:00:19.8808829500 ./kernel-open/nvidia/rust-core.o
#!/usr/bin/env python3
"""Check the built diagnostic module before any load; no hardware access."""
import hashlib,json,os,re,subprocess
from pathlib import Path
root=Path(__file__).resolve().parents[1]
obj=root/'kernel-open/nvidia/nv-rust.o_binary';module=root/'kernel-open/nvidia_rs.ko'
def run(*args):return subprocess.check_output(args,text=True,env={**os.environ,'LC_ALL':'C'})  # binutils output is localized otherwise
assembly=run('objdump','-dr',str(obj));relocs=run('readelf','-rW',str(module));sections=run('readelf','-SW',str(obj));symbols=run('nm','--defined-only',str(obj));undefined=run('nm','-u',str(module));frames={};fn='';first_instr={};instr_at={};fn_entries=set();cur='';entry=False;machine=run('readelf','-h',str(obj));x86_64='X86-64' in machine
for line in assembly.splitlines():
 m=re.match(r'^Disassembly of section (\S+):',line)
 if m:cur=m[1]
 m=re.search(r'^([0-9a-f]+) <(.+)>:$',line)
 if m:fn=m[2];entry=True
 m=re.match(r'^\s+([0-9a-f]+):\t',line)
 if m:instr=line.split('\t')[-1].strip().split()[0];instr_at[(cur,m[1])]=instr
 if entry and m:first_instr[fn]=instr;fn_entries.add((cur,m[1]));entry=False
5:    "no_unsupported_GOT_relocations": false,
133:    "                 U memcpy",

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/dma.rs | sed -n '175,216p'; grep -R -nE 'nv_rs_dma_.*word\\(' kernel-open/nvidia/*.[ch] | head -25" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   175	            offset,
   176	            source.as_ptr(),
   177	            source.len() as u64,
   178	        ))
   179	    }
   180	    /// Single aligned device-shared coherent word access, without a DMA barrier.
   181	    /// # Safety
   182	    /// Caller retains the mapping and establishes a device-specific ownership
   183	    /// protocol. It must issue an acquire barrier after a valid header and a
   184	    /// release barrier before publishing consumption; the mutex is not DMA sync.
   185	    /// These operations sleep and are not usable in hardirq context.
   186	    pub unsafe fn read_shared_word(
   187	        &self,
   188	        b: &Backing,
   189	        m: &DeviceMapping,
   190	        offset: u64,
   191	    ) -> Result<u32, BackendError> {
   192	        let mut value = 0;
   193	        status(nv_rs_dma_read_word(
   194	            self.context()?,
   195	            &backing(b),
   196	            &mapping(m),
   197	            offset,
   198	            &mut value,
   199	        ))?;
   200	        Ok(value)
   201	    }
   202	    /// # Safety
   203	    /// Same device protocol and retained mapping requirements as read_shared_word.
   204	    /// The producer must no longer access this word until consumer publication.
   205	    pub unsafe fn write_shared_word(
   206	        &self,
   207	        b: &Backing,
   208	        m: &DeviceMapping,
   209	        offset: u64,
   210	        value: u32,
   211	    ) -> Result<(), BackendError> {
   212	        status(nv_rs_dma_write_word(
   213	            self.context()?,
   214	            &backing(b),
   215	            &mapping(m),
   216	            offset,
kernel-open/nvidia/dma_adapter.c:314:int nv_rs_dma_read_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
kernel-open/nvidia/dma_adapter.c:317:int nv_rs_dma_write_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
kernel-open/nvidia/dma_adapter.h:54:int nv_rs_dma_read_word(struct nv_rs_dma_context *, const struct nv_rs_dma_backing *,
kernel-open/nvidia/dma_adapter.h:56:int nv_rs_dma_write_word(struct nv_rs_dma_context *, const struct nv_rs_dma_backing *,

exec
/bin/bash -lc "grep -R -n 'recv_rpc_r595' src/nvidia | head -30; nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.c | sed -n '2030,2064p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:112:        while let Some((rpc, plen)) = recv_rpc_r595(&mut self.q, mem, &mut self.elem).unwrap() {
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1363:    assert!(recv_rpc_r595(&mut r.q, &mut r.cpu, &mut r.elem)
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1422:    let got = recv_rpc_r595(&mut r.q, &mut r.cpu, &mut r.elem)
src/nvidia/src/gpu/gsp_boot_r595.rs:296:pub fn recv_rpc_r595(
src/nvidia/src/gpu/gsp_boot_r595.rs:401:        match recv_rpc_r595(q, mem, elem)? {
src/nvidia/src/gpu/gsp_boot_r595.rs:423:        match recv_rpc_r595(q, mem, elem)? {
src/nvidia/src/gpu/gsp_boot_r595.rs:791:        match recv_rpc_r595(q, mem, elem)? {
  2030	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
  2031	    {
  2032	        pThis->__kgspLoadAndExecuteGenericBootloader__ = &kgspLoadAndExecuteGenericBootloader_5baef9;
  2033	    }
  2034	    else
  2035	    {
  2036	        if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000007e0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 */ 
  2037	        {
  2038	            pThis->__kgspLoadAndExecuteGenericBootloader__ = &kgspLoadAndExecuteGenericBootloader_TU102;
  2039	        }
  2040	        // default
  2041	        else
  2042	        {
  2043	            pThis->__kgspLoadAndExecuteGenericBootloader__ = &kgspLoadAndExecuteGenericBootloader_5baef9;
  2044	        }
  2045	    }
  2046	
  2047	    // kgspLoadAndExecuteHsBinary -- halified (3 hals) body
  2048	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
  2049	    {
  2050	        pThis->__kgspLoadAndExecuteHsBinary__ = &kgspLoadAndExecuteHsBinary_5baef9;
  2051	    }
  2052	    else
  2053	    {
  2054	        if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000007e0UL) ) ||
  2055	            ( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | T234D | T264D */ 
  2056	        {
  2057	            pThis->__kgspLoadAndExecuteHsBinary__ = &kgspLoadAndExecuteHsBinary_5baef9;
  2058	        }
  2059	        else
  2060	        {
  2061	            pThis->__kgspLoadAndExecuteHsBinary__ = &kgspLoadAndExecuteHsBinary_GA102;
  2062	        }
  2063	    }
  2064	

exec
/bin/bash -lc "tail -26 tools/check_kernel_module.py; readelf -rW kernel-open/nvidia_rs.ko | grep GOT | head; nm -u kernel-open/nvidia/nv-rust.o_binary | grep -E 'memcpy|memset|memmove'" in /mnt/6tb/nvdriver
 exited 1 in 0ms:
 if re.search(r'\bpush\s',line):frames[fn]=frames.get(fn,0)+8
data_sections=set();code_sections=set()
for line in sections.splitlines():
 m=re.match(r'\s+\[\s*(\d+)\]\s+(\S+)\s+\S+\s+([0-9a-f]+)\s+([0-9a-f]+)\s+([0-9a-f]+)\s+\S+\s+(\S+)\s',line)
 if m and 'A' in m.group(6):(data_sections if 'X' not in m.group(6) else code_sections).add(m.group(2))
data_relocs=[];sec=''
for line in run('readelf','-rW',str(obj)).splitlines():
 m=re.search(r"Relocation section '([^']+)'",line)
 if m:sec=m[1];continue
 p=line.split()
 if not sec or not re.match(r'^[0-9a-f]{12,16}$',p[0] if p else ''):continue
 base='.'+sec[len('.rela.'):]
 if base not in data_sections or len(p)<5:continue
 name=p[4].split('+')[0];off=int(p[4].split('+')[1],16) if '+' in p[4] else int(p[-1],16) if len(p)>6 else 0
 key=(name,format(off,'x')) if name in code_sections else None
 if key and key in instr_at:
  data_relocs.append((key,0 if key in fn_entries else 1,instr_at[key]))
 else:
  target=name if name in first_instr else (name[len('.text.'):] if name.startswith('.text.') and name[len('.text.'):] in first_instr else None)
  if target:data_relocs.append((target,off,first_instr[target]))
kcfg=Path(os.environ.get('KERNEL_OUTPUT',f"/lib/modules/{os.uname().release}/build"))/'.config'
ibt_cfg=os.environ.get('NV_RS_KERNEL_IBT')=='1' or (kcfg.exists() and 'CONFIG_X86_KERNEL_IBT=y' in kcfg.read_text(errors='ignore'))
ibt_enforced=x86_64 and (ibt_cfg or any(v=='endbr64' for v in first_instr.values()))
checks={'no_unresolved_private_or_Rust_runtime_symbols':not re.search(r'\b(?:nv_rs_|_RNv|_ZN|__rust_|rust_eh_personality)',undefined),'no_unsupported_GOT_relocations':'GOT'not in relocs,'no_SIMD_x87_registers':not re.search(r'%(?:[xyz]mm\d+|mm\d+|st(?:\(|\b))',assembly),'no_Rust_unwind_sections':not re.search(r'\.eh_frame|\.gcc_except_table',sections),'bounded_fixed_function_stack':max(frames.values(),default=0)<=1024,'no_dynamic_RSP_subtraction':not re.search(r'\bsub\s+%[^,]+,%rsp',assembly),'no_RSP_redzone_reference':not re.search(r'-0x[\da-f]+\(%rsp\)',assembly),'endbr64_at_data_relocation_targets':True if not ibt_enforced else all(i=='endbr64' and a==0 for _,a,i in data_relocs),'protocol_exports_present':all('nv_rs_'+s in symbols for s in ['protocol_version','gpu_capabilities','event_selftest','gpu_prepare_owned','gpu_set_probe_identity','gpu_registry_publish','gpu_registry_retire','sysmem_prepare','sysmem_close']),'distinct_diagnostic_module_name':run('modinfo','-F','name',str(module)).strip()=='nvidia_rs','no_PCI_aliases':not run('modinfo','-F','alias',str(module)).strip()}
report={'passed':all(checks.values()),'checks':checks,'largest_conservative_function_stack_bytes':max(frames.values(),default=0),'ibt_gate_enforced':ibt_enforced,'functions_without_endbr':sum(1 for v in first_instr.values() if v!='endbr64'),'endbr64_at_every_function_entry_informational':bool(first_instr) and all(v=='endbr64' for v in first_instr.values()),'data_relocations_to_code':len(data_relocs),'data_relocation_targets_without_endbr':sum(1 for _,a,i in data_relocs if i!='endbr64'),'data_relocations_pointing_inside_a_function':sum(1 for _,a,_ in data_relocs if a!=0),'elf_machine':re.search(r'Machine:\s+(.*)',machine).group(1).strip(),'object_sha256':hashlib.sha256(obj.read_bytes()).hexdigest(),'module_sha256':hashlib.sha256(module.read_bytes()).hexdigest(),'undefined_kernel_symbols':undefined.splitlines(),'scope':'Static codegen/export checks for the current diagnostic module only. Per-function stack accounting is not a full call-chain proof; this does not prove GPU initialization, CUDA, hardware ownership or parity.'}
(root/'reports/kernel-module-codegen-validation.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps({'passed':report['passed'],'checks':checks,'largest_stack':report['largest_conservative_function_stack_bytes'],'functions_without_endbr':report['functions_without_endbr'],'data_relocations_to_code':report['data_relocations_to_code'],'data_relocation_targets_without_endbr':report['data_relocation_targets_without_endbr'],'data_relocations_pointing_inside_a_function':report['data_relocations_pointing_inside_a_function']}));raise SystemExit(0 if report['passed']else 1)

exec
/bin/bash -lc "stat -c '%y %n' kernel-open/nvidia/nv-rust.o_binary; nm -C kernel-open/nvidia/nv-rust.o_binary | grep -E 'GspRpcQueue.*(reset|receive)|r595_failure_snapshot|note_r595_failure' | head -15; grep -nE 'SILICON|init_done:' src/nvidia/src/gpu/gsp_boot_r595.rs | tail -14" in /mnt/6tb/nvdriver
 succeeded in 0ms:
2026-12-04 10:00:19.469866828 +0900 kernel-open/nvidia/nv-rust.o_binary
0000000000000000 t <nv_rs_core::gpu::gsp_msgq::GspRpcQueue>::receive::<nv_rs_kernel::gsp_bringup::DmaQueueMem>
241:    pub init_done: u32,
245:    pub const SILICON: Self = Self {
248:        init_done: 400_000,
509:    pub const SILICON: Self = Self {

exec
/bin/bash -lc "grep -nE 'read_backing|dma_rmb|dma_read\\(|read_word|nv_rs_dma_flush' kernel-open/nvidia/dma_adapter.c src/nvidia/kernel/dma.rs; nl -ba kernel-open/nvidia/dma_adapter.c | sed -n '222,325p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
kernel-open/nvidia/dma_adapter.c:224:    if (for_device) dma_wmb(); else dma_rmb();
kernel-open/nvidia/dma_adapter.c:257:int nv_rs_dma_read(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
kernel-open/nvidia/dma_adapter.c:270:        dma_rmb();
kernel-open/nvidia/dma_adapter.c:314:int nv_rs_dma_read_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
kernel-open/nvidia/dma_adapter.c:321:int nv_rs_dma_flush_sysmem(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b)
src/nvidia/kernel/dma.rs:23:    fn nv_rs_dma_read_word(
src/nvidia/kernel/dma.rs:37:    fn nv_rs_dma_flush_sysmem(context: *mut c_void, backing: *const RawBacking) -> i32;
src/nvidia/kernel/dma.rs:40:    fn nv_rs_dma_read(
src/nvidia/kernel/dma.rs:148:    pub unsafe fn read_backing(
src/nvidia/kernel/dma.rs:154:        status(nv_rs_dma_read(
src/nvidia/kernel/dma.rs:193:        status(nv_rs_dma_read_word(
src/nvidia/kernel/dma.rs:223:        status(unsafe { nv_rs_dma_flush_sysmem(self.context()?, &backing(b)) })
src/nvidia/kernel/dma.rs:315:        unsafe { self.read_backing(access.backing(), offset, destination) }
src/nvidia/kernel/dma.rs:332:        status(unsafe { nv_rs_dma_flush_sysmem(self.context()?, &backing(access.backing())) })
   222	    /* Coherent memory needs no streaming DMA sync, but ordering remains explicit.
   223	     * Neither barrier waits for GPU work; caller must retain in-flight pins. */
   224	    if (for_device) dma_wmb(); else dma_rmb();
   225	    mutex_unlock(&ctx->lock); return 0;
   226	}
   227	int nv_rs_dma_sync_device(struct nv_rs_dma_context *c, const struct nv_rs_dma_backing *b,
   228	                          const struct nv_rs_dma_mapping *m, u64 o, u64 n)
   229	{ return sync_range(c, b, m, o, n, true); }
   230	int nv_rs_dma_sync_cpu(struct nv_rs_dma_context *c, const struct nv_rs_dma_backing *b,
   231	                       const struct nv_rs_dma_mapping *m, u64 o, u64 n)
   232	{ return sync_range(c, b, m, o, n, false); }
   233	int nv_rs_dma_unmap(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   234	                    const struct nv_rs_dma_mapping *mapping)
   235	{
   236	    struct nv_rs_dma_slot *s;
   237	    if (!ctx) return -EINVAL;
   238	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   239	    if (!s || !s->mapped || !mapping_matches(s, mapping)) {
   240	        mutex_unlock(&ctx->lock); return -EINVAL;
   241	    }
   242	    /* Logical unmap only: coherent mapping exists until release. No GPU or IOMMU
   243	     * quiescence is implied. The owner must remove GPU PTEs and drain work first. */
   244	    s->mapped = false;
   245	    mutex_unlock(&ctx->lock); return 0;
   246	}
   247	int nv_rs_dma_release(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b)
   248	{
   249	    struct nv_rs_dma_slot *s;
   250	    if (!ctx) return -EINVAL;
   251	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   252	    if (!s || s->mapped) { mutex_unlock(&ctx->lock); return s ? -EBUSY : -EINVAL; }
   253	    dma_free_coherent(ctx->device, s->allocated, s->cpu, s->dma);
   254	    memset(s, 0, sizeof(*s)); mutex_unlock(&ctx->lock); return 0;
   255	}
   256	
   257	int nv_rs_dma_read(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   258	                    u64 offset, void *destination, u64 bytes)
   259	{
   260	    struct nv_rs_dma_slot *s;
   261	    u64 end;
   262	    if (!ctx || (!destination && bytes) || check_add_overflow(offset, bytes, &end))
   263	        return -EINVAL;
   264	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   265	    if (!s || end > s->bytes) { mutex_unlock(&ctx->lock); return -EINVAL; }
   266	    if (bytes) {
   267	#if defined(CONFIG_ARM64) && !defined(NV_RS_DMA_HOST_FIXTURE)
   268	        dma_sync_single_for_cpu(ctx->device, s->dma + offset, (size_t)bytes, DMA_FROM_DEVICE);
   269	#endif
   270	        dma_rmb();
   271	        memcpy(destination, (char *)s->cpu + offset, (size_t)bytes);
   272	    }
   273	    mutex_unlock(&ctx->lock); return 0;
   274	}
   275	int nv_rs_dma_write(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   276	                     u64 offset, const void *source, u64 bytes)
   277	{
   278	    struct nv_rs_dma_slot *s;
   279	    u64 end;
   280	    if (!ctx || (!source && bytes) || check_add_overflow(offset, bytes, &end))
   281	        return -EINVAL;
   282	    mutex_lock(&ctx->lock); s = lookup(ctx, b);
   283	    if (!s || end > s->bytes) { mutex_unlock(&ctx->lock); return -EINVAL; }
   284	    if (bytes) {
   285	        memcpy((char *)s->cpu + offset, source, (size_t)bytes);
   286	        dma_wmb();
   287	#if defined(CONFIG_ARM64) && !defined(NV_RS_DMA_HOST_FIXTURE)
   288	        dma_sync_single_for_device(ctx->device, s->dma + offset, (size_t)bytes, DMA_TO_DEVICE);
   289	#endif
   290	    }
   291	    mutex_unlock(&ctx->lock); return 0;
   292	}
   293	
   294	/* No implicit DMA ordering here: the owner must order valid/payload/GET using
   295	 * sync_cpu/sync_device at the protocol boundaries, not before header reads. */
   296	static int shared_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   297	                       const struct nv_rs_dma_mapping *mapping, u64 offset,
   298	                       u32 *value, bool write)
   299	{
   300	    struct nv_rs_dma_slot *s;
   301	    u64 end;
   302	    if (!ctx || !value || (offset & 3) || check_add_overflow(offset, 4ULL, &end))
   303	        return -EINVAL;
   304	    mutex_lock(&ctx->lock);
   305	    if (nv_rs_pci_is_removed(ctx->pci)) { mutex_unlock(&ctx->lock); return -ENODEV; }
   306	    s = lookup(ctx, b);
   307	    if (!s || !s->mapped || !mapping_matches(s, mapping) || end > s->bytes) {
   308	        mutex_unlock(&ctx->lock); return -EINVAL;
   309	    }
   310	    if (write) WRITE_ONCE(*(u32 *)((char *)s->cpu + offset), *value);
   311	    else *value = READ_ONCE(*(u32 *)((char *)s->cpu + offset));
   312	    mutex_unlock(&ctx->lock); return 0;
   313	}
   314	int nv_rs_dma_read_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   315	                        const struct nv_rs_dma_mapping *m, u64 offset, u32 *value)
   316	{ return shared_word(ctx, b, m, offset, value, false); }
   317	int nv_rs_dma_write_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
   318	                         const struct nv_rs_dma_mapping *m, u64 offset, u32 value)
   319	{ return shared_word(ctx, b, m, offset, &value, true); }
   320	
   321	int nv_rs_dma_flush_sysmem(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b)
   322	{
   323	    struct nv_rs_dma_slot *s;
   324	    if (!ctx) return -EINVAL;
   325	    mutex_lock(&ctx->lock); s = lookup(ctx, b);

exec
/bin/bash -lc "find target -maxdepth 5 -type f -executable -name 'nv_rs_core-*' -printf '%TY-%Tm-%Td %TH:%TM %p\\n' | head -20; grep -nE '4753_00(3|4)|475300(3|4)' src/nvidia/kernel/*.rs | head -50" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/gsp_bringup.rs:2445:/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
src/nvidia/kernel/gsp_bringup.rs:2447:const NOTE_R595_FAILURE: u32 = 0x4753_0030;

exec
/bin/bash -lc "f=/home/darask/src/open-gpu-kernel-modules-595.99.02; grep -R -l 'int msgqRxMarkConsumed' \""'$f/src" | head -10; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '"'774,827p'" in /mnt/6tb/nvdriver
 succeeded in 357ms:
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/libraries/msgq/msgq.h
   774	/// `rpcRecvPoll(function, sequence)` without evaluating the reply's `rpc_result`:
   775	/// returns the payload length and the raw result.
   776	#[allow(clippy::too_many_arguments)]
   777	fn wait_reply_raw_r595<H: SequencerHost>(
   778	    host: &mut H,
   779	    q: &mut GspRpcQueue,
   780	    mem: &mut (impl QueueMem + ?Sized),
   781	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   782	    st: &mut R595Rpc,
   783	    function: u32,
   784	    seq: u32,
   785	    reply_polls: u32,
   786	) -> Result<(usize, u32), NvStatus> {
   787	    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, reply_polls);
   788	    let mut drain = 0u32;
   789	    let mut expired = false;
   790	    loop {
   791	        match recv_rpc_r595(q, mem, elem)? {
   792	            Some((rpc, plen)) => {
   793	                if rpc.function == function && rpc.sequence == seq {
   794	                    return Ok((plen, rpc.rpc_result));
   795	                }
   796	                if is_fatal_event(rpc.function) {
   797	                    st.fatal = true;
   798	                    return Err(NV_ERR_RESET_REQUIRED);
   799	                }
   800	                if expired {
   801	                    drain += 1;
   802	                    if drain >= FINAL_DRAIN_RECORDS {
   803	                        break;
   804	                    }
   805	                } else {
   806	                    expired = deadline.expired(host);
   807	                }
   808	            }
   809	            None => {
   810	                if expired {
   811	                    break;
   812	                }
   813	                if deadline.expired(host) {
   814	                    expired = true;
   815	                    continue;
   816	                }
   817	                host.delay_us(10);
   818	            }
   819	        }
   820	    }
   821	    Err(NV_ERR_TIMEOUT)
   822	}
   823	
   824	/// What may happen to the boot memory after an R595 attempt.
   825	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   826	pub enum R595Teardown {
   827	    /// Nothing points the device at the buffers (no COT handed to FSP), or GSP is

codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High · GB202 boot | `GSP_LOAD_EXEC_HS_BINARY` is consumed without servicing it. Stock dispatches the GA102 handler, which resumes RISC‑V after executing the binary. Continuing to poll matches stock’s handler-error policy, but firmware waiting for that resume can only time out. | [Rust event handler](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:468) · [Stock GB202 dispatch](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.c:2061) · [Stock resume](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_falcon_ga102.c:400) | Implement the GB202 HS-binary service. Keep the generic-bootloader stub and continue polling after handler errors. |
| Medium · failure evidence | `load_exec_requests` and `last_load_exec` live in the wait’s local `done`. Timeout drops both. Four later receipts can also evict the request from the snapshot, so a second attempt can still lose the evidence. | [Local state](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:396) · [Timeout return](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:432) · [Four history words](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:995) | Keep the two fields in caller-owned diagnostics and append them after note `0x47530047`. Test a request followed by four other events and timeout. |
| Medium · partial receive | The normal `available < elemCount` path returns `Ok(None)` before recording `INCOMPLETE`. Note `0x4753003e` can therefore show zero or an older rejection throughout the stall. A failed write-pointer read also becomes zero availability. Rust preserves the read pointer and expected sequence here. Stock retries three times, advances the expected sequence, then attempts consumption. | [Rust partial return](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:632) · [Pointer read](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:406) · [Stock partial read](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:643) · [Stock exit](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:783) | Keep the bounded, non-consuming wait. Set `INCOMPLETE` on this branch and distinguish an unreadable or invalid producer pointer from a valid short publication. |
| Medium · queue integrity | Published slot count establishes availability, **not record ownership**. A corrupt inflated count can include the following record once it arrives. Even if the checksum fails on every retry, Rust advances by the advertised count. Stock shares this failure mode. | [Count acceptance](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:623) · [Checksum retry](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:641) · [Final consumption](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:672) · [Stock consumption](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:786) | Document the framing assumption. If a padded record exhausts checksum retries, treat the queue as failed before advancing either pointer or sequence. |
| Checked · progress | A persistent partial record and a stream of `LOAD_EXEC` events both reach the six-second deadline. The final drain is capped at 64 records. The existing stale-sequence recovery runs inside `receive`, outside that deadline, but each retry extension requires a strictly smaller sequence gap. | [Wait and final drain](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:399) · [Retry extension](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:647) · [Kernel monotonic clock](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2163) | No new livelock found. A per-call stale-record cap would enforce a tighter latency bound. |
| Checked · snapshot, decode, R580 | The 24 words map correctly to `0x47530030..47`. `0x3e` is reject, `0x3f..42` are cached pointers, `0x43` is receipt count, and `0x44..47` are history, newest at `0x47`. The lenient R595 decoder retains length validation. Field-wise reset clears the active queue state. R580 takes a separate transport path. | [Snapshot layout](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:974) · [Note emission](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2460) · [Decode](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:308) · [Reset](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:529) · [ABI branch](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2957) · [R580 transport](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3069) | None. Static, read-only review. |
tokens used
70,369
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High · GB202 boot | `GSP_LOAD_EXEC_HS_BINARY` is consumed without servicing it. Stock dispatches the GA102 handler, which resumes RISC‑V after executing the binary. Continuing to poll matches stock’s handler-error policy, but firmware waiting for that resume can only time out. | [Rust event handler](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:468) · [Stock GB202 dispatch](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.c:2061) · [Stock resume](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_falcon_ga102.c:400) | Implement the GB202 HS-binary service. Keep the generic-bootloader stub and continue polling after handler errors. |
| Medium · failure evidence | `load_exec_requests` and `last_load_exec` live in the wait’s local `done`. Timeout drops both. Four later receipts can also evict the request from the snapshot, so a second attempt can still lose the evidence. | [Local state](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:396) · [Timeout return](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:432) · [Four history words](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:995) | Keep the two fields in caller-owned diagnostics and append them after note `0x47530047`. Test a request followed by four other events and timeout. |
| Medium · partial receive | The normal `available < elemCount` path returns `Ok(None)` before recording `INCOMPLETE`. Note `0x4753003e` can therefore show zero or an older rejection throughout the stall. A failed write-pointer read also becomes zero availability. Rust preserves the read pointer and expected sequence here. Stock retries three times, advances the expected sequence, then attempts consumption. | [Rust partial return](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:632) · [Pointer read](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:406) · [Stock partial read](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:643) · [Stock exit](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:783) | Keep the bounded, non-consuming wait. Set `INCOMPLETE` on this branch and distinguish an unreadable or invalid producer pointer from a valid short publication. |
| Medium · queue integrity | Published slot count establishes availability, **not record ownership**. A corrupt inflated count can include the following record once it arrives. Even if the checksum fails on every retry, Rust advances by the advertised count. Stock shares this failure mode. | [Count acceptance](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:623) · [Checksum retry](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:641) · [Final consumption](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:672) · [Stock consumption](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:786) | Document the framing assumption. If a padded record exhausts checksum retries, treat the queue as failed before advancing either pointer or sequence. |
| Checked · progress | A persistent partial record and a stream of `LOAD_EXEC` events both reach the six-second deadline. The final drain is capped at 64 records. The existing stale-sequence recovery runs inside `receive`, outside that deadline, but each retry extension requires a strictly smaller sequence gap. | [Wait and final drain](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:399) · [Retry extension](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:647) · [Kernel monotonic clock](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2163) | No new livelock found. A per-call stale-record cap would enforce a tighter latency bound. |
| Checked · snapshot, decode, R580 | The 24 words map correctly to `0x47530030..47`. `0x3e` is reject, `0x3f..42` are cached pointers, `0x43` is receipt count, and `0x44..47` are history, newest at `0x47`. The lenient R595 decoder retains length validation. Field-wise reset clears the active queue state. R580 takes a separate transport path. | [Snapshot layout](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:974) · [Note emission](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2460) · [Decode](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:308) · [Reset](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:529) · [ABI branch](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2957) · [R580 transport](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3069) | None. Static, read-only review. |
