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
session id: 01a23f60-1d2a-7352-b940-308c50c41c3a
--------
user
Adversarial review, round 30, narrow. Round 29 (reports/codex-review-r595-round29.md) said NO-GO. Verify only: (H1) src/nvidia/kernel/gsp_bringup.rs Release teardown: when the verified (0,0) flush restore fails (readback != (0,0) or error), note dead0006, attempt nv_rs_bus_master_off (dead0004 on failure), park with recovery latched and return the original errno. (M) gb20x_write_sysmem_flush in src/nvidia/src/gpu/gsp_boot_gb20x.rs now returns the single readback sample; the boot path logs notes 0x4753000a/0b from that same sample and fails (-EIO) if it differs from the programmed words; read errors propagate. (M) status-queue read failure in dump_r595_failure_memory emits an 'statq ffffe' line with the first unread offset. (M) oracle v2 prints 'captured N' for each UCODE_LIBOS_PRINT (reports/blackwell-gb202-oracle-patch.diff). Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: GO or NO-GO for preparing the gate-on attempt 4 build.
codex
I’ll check the four round-29 findings against the current source and patch using read-only inspection.
exec
/bin/bash -lc "rg -n 'dead000[46]|nv_rs_bus_master_off|gb20x_write_sysmem_flush|dump_r595_failure_memory|4753000[ab]|statq|UCODE_LIBOS_PRINT|captured' src/nvidia/kernel/gsp_bringup.rs src/nvidia/src/gpu/gsp_boot_gb20x.rs reports/blackwell-gb202-oracle-patch.diff" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc 'cat reports/codex-review-r595-round29.md' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'pwd; git status --short --untracked-files=no' in /mnt/6tb/nvdriver
 succeeded in 0ms:
/mnt/6tb/nvdriver
 M HANDOFF.md
 M kernel-open/nvidia/dma_adapter.c
 M kernel-open/nvidia/gpu_bridge.h
 M kernel-open/nvidia/gpu_owner.c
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
session id: 01a23f5c-f2cc-73e3-a61c-2fde29a4055d
--------
user
Adversarial review, round 29, narrow. Round 28 (reports/codex-review-r595-round28.md) said NO-GO. Verify only these fixes: (H1/H2) src/nvidia/src/gpu/gsp_boot_gb20x.rs now has gb20x_read_sysmem_flush, gb20x_sysmem_flush_words (validation), gb20x_write_sysmem_flush (HI then LO, readback-verified); src/nvidia/kernel/gsp_bringup.rs reads the untouched pair at admission before BME (notes 0x47530008/09) and refuses the boot unless it is 0/0; sets flush_touched before the first write; notes the programmed readback (0x4753000a/0b); on the Release teardown writes back (0,0) with readback and parks with dead0006 on any failure; parked boots keep page and register. (Medium) both guests now dump config space after the open (tools/blackwell/build_gb202_initramfs.sh, build_gb202_oracle_initramfs.sh) to compare the effective PCIe Device Control/LTR; the Rust failure dump now dumps the status queue to 64 KiB, LOGINIT/LOGRM whole when wrapped, with a meta line (offset 0xfffff: put, capacity, bytes, read status) and a read-error line (0xffffe); oracle v2 dumps each UCODE_LIBOS_PRINT at receive (reports/blackwell-gb202-oracle-patch.diff). The live-session path (gate off) is acknowledged as open. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: GO or NO-GO for preparing the gate-on attempt 4 build.
codex
I’ll check the round 28 findings against the current source and guest scripts, then give a verdict limited to preparing the build.
exec
/bin/bash -lc 'cat reports/codex-review-r595-round28.md' in /mnt/6tb/nvdriver
exec
/bin/bash -lc "rg -n 'sysmem_flush|flush_touched|4753000|dead0006|Release|park|ffff[ef]|LOGINIT|LOGRM|status.queue' src/nvidia/{src/gpu/gsp_boot_gb20x.rs,kernel/gsp_bringup.rs}" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "rg -n 'config|lspci|open|LIBOS_PRINT|libosPrint|dump' tools/blackwell/build_gb202{,_oracle}_initramfs.sh reports/blackwell-gb202-oracle-patch.diff" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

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
session id: 01a23f55-6453-7081-8ff1-9994d48f0e41
--------
user
Adversarial review, round 28. Attempt 3 (reports/blackwell-gb202-r595-attempt-3-analysis.md) failed exactly like attempt 2: GSP-RM INIT_DONE rpc_result 0x40 NV_ERR_INVALID_STATE, although GspSystemInfo/registry/WPR meta now match stock byte for byte. New hypothesis: the FB hub sysmem flush buffer. Stock (GSP client) programs NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI (0x8a1d58/0x8a1d5c, gb10b/dev_fbhub.h, kmemsysProgramSysmemFlushBuffer_GB10B, bound for GB202) in kmemsysConstructEngine via kmemsysInitFlushSysmemBuffer_GA100, before GSP boots; GSP-RM only asserts it, and kmemsysAssertSysmemFlushBufferValid_GB10B returns NV_ERR_INVALID_STATE when both are zero. Our R595 path never programmed it. Verify against stock /home/darask/src/open-gpu-kernel-modules-595.99.02: (1) is this hypothesis sound (HAL bindings for GB202 for kmemsysInitFlushSysmemBuffer, kmemsysProgramSysmemFlushBuffer, kmemsysAssertSysmemFlushBufferValid, kmemsysGetFlushSysmemBufferAddrShift; who calls the assert on the GSP-RM side; whether the register is zero after the FLR/bus reset between attempts), and is anything else in kmemsysConstructEngine / early GSP-client init that writes GPU registers before the GSP boot still missing in our path? (2) The fix: src/nvidia/src/gpu/gsp_boot_gb20x.rs gb20x_program_sysmem_flush / gb20x_restore_sysmem_flush, and src/nvidia/kernel/gsp_bringup.rs (r595_flush page allocated in prepare_r595_dma and released in release_r595, programmed after BME and before the FSP boot, restored on the Release teardown with park + dead0006 if the restore fails, kept on park). Register order, masks, alignment (shift 8), lifetime and DMA safety. (3) The paired-capture instrumentation added for the case it is not enough: dump_r595_failure_memory in gsp_bringup.rs (NVDUMP lines via nv_rs_bringup_dump in kernel-open/nvidia/gpu_owner.c) and oracle v2 (reports/blackwell-gb202-oracle-patch.diff). Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: GO or NO-GO for preparing the gate-on attempt 4 build.
codex
I’ll compare the stock HAL bindings and boot sequence with the Rust changes, then trace teardown and both capture paths. I’ll use existing source and logs for the reset question and leave the files and hardware untouched.
exec
/bin/bash -lc "pwd; rg -n 'sysmem_flush|r595_flush|dump_r595_failure_memory|dead0006|release_r595|prepare_r595_dma|nv_rs_bringup_dump' src/nvidia/{src/gpu/gsp_boot_gb20x.rs,kernel/gsp_bringup.rs} kernel-open/nvidia/gpu_owner.c; ls reports/*gb202*" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "rg -n 'kmemsys(InitFlushSysmemBuffer|ProgramSysmemFlushBuffer|AssertSysmemFlushBufferValid|GetFlushSysmemBufferAddrShift|ConstructEngine)_(GA100|GB10B|IMPL|GB202)|kmemsysAssertSysmemFlushBufferValid_HAL' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia | head -170" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/bin/bash: line 1: rg: command not found

 succeeded in 0ms:
/mnt/6tb/nvdriver
/bin/bash: line 1: rg: command not found
reports/blackwell-gb202-oracle-analysis.md
reports/blackwell-gb202-oracle-patch.diff
reports/blackwell-gb202-oracle-serial.log
reports/blackwell-gb202-r595-attempt-1-analysis.md
reports/blackwell-gb202-r595-attempt-1-serial.log
reports/blackwell-gb202-r595-attempt-2-analysis.md
reports/blackwell-gb202-r595-attempt-2-serial.log
reports/blackwell-gb202-r595-attempt-3-analysis.md
reports/blackwell-gb202-r595-attempt-3-serial.log
reports/blackwell-gb202-r595-attempt-serial.log
reports/blackwell-gb202-r595-attempt1-serial.log

exec
/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-3-analysis.md; nl -ba reports/blackwell-gb202-oracle-patch.diff | head -360; git status --short' in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
     1	diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c
     2	--- /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c	2026-12-02 10:56:46.108273755 +0900
     3	+++ src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c	2026-12-04 13:34:45.855617863 +0900
     4	@@ -4726,6 +4726,24 @@
     5	     // Populate WPR meta structure (requires knowing FB size on dGPU, which depends on GFW_BOOT)
     6	     NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, kgspPopulateWprMeta_HAL(pGpu, pKernelGsp, pGspFw));
     7	 
     8	+    // NVORACLE: the populated GspFwWprMeta (256 bytes). Diagnostic build only.
     9	+    {
    10	+        const NvU8 *pM = (const NvU8 *)pKernelGsp->pWprMeta;
    11	+        NvU32 off, j;
    12	+        for (off = 0; off < 256; off += 32)
    13	+        {
    14	+            char line[65];
    15	+            for (j = 0; j < 32; j++)
    16	+            {
    17	+                static const char hx[] = "0123456789abcdef";
    18	+                line[2 * j] = hx[pM[off + j] >> 4];
    19	+                line[2 * j + 1] = hx[pM[off + j] & 15];
    20	+            }
    21	+            line[64] = 0;
    22	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE wpr %03x %s\n", off, line);
    23	+        }
    24	+    }
    25	+
    26	     {
    27	         // If the new FB layout requires a scrubber ucode to scrub additional space, prepare it now
    28	         NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, _kgspPrepareScrubberImageIfNeeded(pGpu, pKernelGsp));
    29	@@ -6084,6 +6102,32 @@
    30	 /*!
    31	  * Wait for GSP-RM initialization to complete.
    32	  */
    33	+// NVORACLE: "NVORACLE dump <tag> <off> <64 hex>", all-zero lines skipped.
    34	+static void _nvOracleDump(const char *tag, NvU64 id8, const NvU8 *p, NvU32 len)
    35	+{
    36	+    NvU32 off, j;
    37	+    if (p == NULL)
    38	+        return;
    39	+    for (off = 0; off < len; off += 32)
    40	+    {
    41	+        static const char hx[] = "0123456789abcdef";
    42	+        char line[65];
    43	+        NvBool nz = NV_FALSE;
    44	+        for (j = 0; j < 32; j++)
    45	+        {
    46	+            NvU8 b = (off + j < len) ? p[off + j] : 0;
    47	+            nz |= (b != 0);
    48	+            line[2 * j] = hx[b >> 4];
    49	+            line[2 * j + 1] = hx[b & 15];
    50	+        }
    51	+        line[64] = 0;
    52	+        if (nz && id8 != 0)
    53	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE dump log.%llx %05x %s\n", id8, off, line);
    54	+        else if (nz)
    55	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE dump %s %05x %s\n", tag, off, line);
    56	+    }
    57	+}
    58	+
    59	 NV_STATUS
    60	 kgspWaitForRmInitDone_IMPL
    61	 (
    62	@@ -6109,6 +6153,35 @@
    63	     // Now check if RPC really succeeded (NV_VGPU_MSG_RESULT_* are defined to
    64	     // equivalent NV_STATUS codes in RM).
    65	     //
    66	+    // NVORACLE: the INIT_DONE verdict GSP-RM gave stock. Diagnostic build only.
    67	+    NV_PRINTF(LEVEL_ERROR, "NVORACLE initdone result 0x%x private 0x%x\n",
    68	+              RPC_HDR->rpc_result, RPC_HDR->rpc_result_private);
    69	+    // NVORACLE v2: what GSP-RM read from memory and logged during init, for the paired
    70	+    // comparison with nvidia-driver-rs (attempt-3 analysis). Zero lines are skipped.
    71	+    {
    72	+        NvU32 i;
    73	+        // FB hub sysmem flush (kmemsysProgramSysmemFlushBuffer_GB10B), as GSP-RM found it.
    74	+        NV_PRINTF(LEVEL_ERROR, "NVORACLE flush lo 0x%x hi 0x%x\n",
    75	+                  GPU_REG_RD32(pGpu, 0x008a1d58), GPU_REG_RD32(pGpu, 0x008a1d5c));
    76	+        _nvOracleDump("rmargs", 0, (const NvU8 *)pKernelGsp->pGspArgumentsCached,
    77	+                      sizeof(GSP_ARGUMENTS_CACHED));
    78	+        _nvOracleDump("libos", 0, (const NvU8 *)pKernelGsp->pLibosInitArgumentsCached, 0x400);
    79	+        if (pKernelGsp->pGspFmcArgumentsCached != NULL)
    80	+            _nvOracleDump("fmcparams", 0, (const NvU8 *)pKernelGsp->pGspFmcArgumentsCached,
    81	+                          sizeof(GSP_FMC_BOOT_PARAMS));
    82	+        for (i = 0; i < NV_ARRAY_ELEMENTS(pKernelGsp->rmLibosLogMem); i++)
    83	+        {
    84	+            RM_LIBOS_LOG_MEM *pLog = &pKernelGsp->rmLibosLogMem[i];
    85	+            NvU64 size, used;
    86	+            if (pLog->pTaskLogBuffer == NULL || pLog->pTaskLogDescriptor == NULL)
    87	+                continue;
    88	+            size = memdescGetSize(pLog->pTaskLogDescriptor);
    89	+            used = (pLog->pTaskLogBuffer[0] + 2) * 8;
    90	+            if (used > size) used = size;
    91	+            if (used > 0x2000) used = 0x2000;
    92	+            _nvOracleDump("log", pLog->id8, (const NvU8 *)pLog->pTaskLogBuffer, (NvU32)used);
    93	+        }
    94	+    }
    95	     NV_ASSERT_OK_OR_RETURN(RPC_HDR->rpc_result);
    96	 
    97	     pGpu->gspRmInitialized = NV_TRUE;
    98	diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c
    99	--- /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c	2026-12-02 10:56:46.108273755 +0900
   100	+++ src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c	2026-12-04 12:38:06.726105181 +0900
   101	@@ -530,6 +530,34 @@
   102	         *pData = 0xFFFFFFFF;
   103	     }
   104	 
   105	+    // NVORACLE: dump the first command-queue messages (init RPCs) as sent, for a byte
   106	+    // diff against nvidia-driver-rs. Diagnostic build only.
   107	+    {
   108	+        static NvU32 nvOracleSent = 0;
   109	+        NvU32 fn = pCQE->rpc.function;
   110	+        // Init RPCs only (GSP_SET_SYSTEM_INFO, SET_REGISTRY, CONTINUATION_RECORD), bounded.
   111	+        if ((fn == 0x48 || fn == 0x49 || fn == 0x47) && nvOracleSent < 16)
   112	+        {
   113	+            NvU32 off, j;
   114	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE tx %u len %u fn 0x%x seq %u gpu %x\n", nvOracleSent,
   115	+                      msgLen, fn, pCQE->seqNum, pGpu->gpuInstance);
   116	+            for (off = 0; off < msgLen; off += 32)
   117	+            {
   118	+                char line[32 * 2 + 1];
   119	+                for (j = 0; j < 32; j++)
   120	+                {
   121	+                    static const char hx[] = "0123456789abcdef";
   122	+                    NvU8 b = (off + j < msgLen) ? pSrc[off + j] : 0;
   123	+                    line[2 * j] = hx[b >> 4];
   124	+                    line[2 * j + 1] = hx[b & 15];
   125	+                }
   126	+                line[64] = 0;
   127	+                NV_PRINTF(LEVEL_ERROR, "NVORACLE %u %05x %s\n", nvOracleSent, off, line);
   128	+            }
   129	+            nvOracleSent++;
   130	+        }
   131	+    }
   132	+
   133	     for (i = 0; i < pCQE->elemCount; i++)
   134	     {
   135	         NvU32 timeoutFlags = 0;
 M HANDOFF.md
 M kernel-open/nvidia/dma_adapter.c
 M kernel-open/nvidia/gpu_bridge.h
 M kernel-open/nvidia/gpu_owner.c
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
?? ATTEMPT2_RESULT.md
?? ATTEMPT3_APPROVED.md
?? ORACLE_RUN_APPROVED.md
?? licenses/gsp-gb202-bindata-mit.txt
?? reports/blackwell-gb202-oracle-analysis.md
?? reports/blackwell-gb202-oracle-patch.diff
?? reports/blackwell-gb202-oracle-serial.log
?? reports/blackwell-gb202-r595-attempt-1-analysis.md
?? reports/blackwell-gb202-r595-attempt-1-serial.log
?? reports/blackwell-gb202-r595-attempt-2-analysis.md
?? reports/blackwell-gb202-r595-attempt-2-serial.log
?? reports/blackwell-gb202-r595-attempt-3-analysis.md
?? reports/blackwell-gb202-r595-attempt-3-serial.log
?? reports/blackwell-gb202-r595-attempt-serial.log
?? reports/blackwell-gb202-r595-attempt1-serial.log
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
?? reports/codex-review-r595-round15.md
?? reports/codex-review-r595-round16.md
?? reports/codex-review-r595-round17.md
?? reports/codex-review-r595-round18.md
?? reports/codex-review-r595-round19.md
?? reports/codex-review-r595-round2.md
?? reports/codex-review-r595-round20.md
?? reports/codex-review-r595-round21.md
?? reports/codex-review-r595-round22.md
?? reports/codex-review-r595-round23.md
?? reports/codex-review-r595-round24.md
?? reports/codex-review-r595-round25.md
?? reports/codex-review-r595-round26.md
?? reports/codex-review-r595-round27.md
?? reports/codex-review-r595-round28.md
?? reports/codex-review-r595-round3.md
?? reports/codex-review-r595-round4.md
?? reports/codex-review-r595-round5.md
?? reports/codex-review-r595-round6.md
?? reports/codex-review-r595-round7.md
?? reports/codex-review-r595-round8.md
?? reports/codex-review-r595-round9.md
?? reports/oracle-gsp-595.json
?? run-attempt.sh
?? run-oracle.sh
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
?? src/nvidia/src/gpu/stock_gb202_wpr_meta.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_hash.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_image.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_pkey.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_sig.bin
?? src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod.bin
?? src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod_desc.bin
?? tools/blackwell/
?? tools/extract_bindata_595.py
?? tools/oracle_gsp_595.py

exec
/bin/bash -lc "grep -nE 'sysmem_flush|r595_flush|dump_r595_failure_memory|dead0006|release_r595|prepare_r595_dma|nv_rs_bringup_dump|Restore|Teardown' src/nvidia/{src/gpu/gsp_boot_gb20x.rs,kernel/gsp_bringup.rs} kernel-open/nvidia/gpu_owner.c; cat reports/codex-review-r595-round28.md" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/gpu/gsp_boot_gb20x.rs:432:pub fn gb20x_program_sysmem_flush(
src/nvidia/src/gpu/gsp_boot_gb20x.rs:449:/// Puts back what [`gb20x_program_sysmem_flush`] replaced, once the page is about to be
src/nvidia/src/gpu/gsp_boot_gb20x.rs:451:pub fn gb20x_restore_sysmem_flush(
src/nvidia/kernel/gsp_bringup.rs:116:    fn nv_rs_bringup_dump(pci: *mut c_void, tag: *const u8, tag_len: u32, offset: u32, line: *const u8);
src/nvidia/kernel/gsp_bringup.rs:266:    r595_flush: Option<DmaBuffer>,
src/nvidia/kernel/gsp_bringup.rs:345:        addr_of_mut!((*ws).r595_flush).write(None);
src/nvidia/kernel/gsp_bringup.rs:604:/// `reset_gsp_falcon` is `kflcnReset_TU102`, the sequence `kgspTeardown_TU102` reaches
src/nvidia/kernel/gsp_bringup.rs:1457:        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
src/nvidia/kernel/gsp_bringup.rs:1513:        // `kgspTeardown_TU102` resets the GSP before FWSEC-SB and Booter Unload, so the
src/nvidia/kernel/gsp_bringup.rs:2178:fn release_r595(ws: &mut GspWorkspace, dma: &mut LinuxDma) -> bool {
src/nvidia/kernel/gsp_bringup.rs:2188:    ok &= release_slot(&mut ws.r595_flush, dma);
src/nvidia/kernel/gsp_bringup.rs:2213:    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
src/nvidia/kernel/gsp_bringup.rs:2226:fn prepare_r595_dma(
src/nvidia/kernel/gsp_bringup.rs:2253:        // Owned by the workspace before anything can fail, so `release_r595` finds it.
src/nvidia/kernel/gsp_bringup.rs:2269:    ws.r595_flush = Some(DmaBuffer::allocate(dma, 0x1000)?);
src/nvidia/kernel/gsp_bringup.rs:2395:    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
src/nvidia/kernel/gsp_bringup.rs:2522:        unsafe { nv_rs_bringup_dump(pci, tag.as_ptr(), tag.len() as u32, (base + 32 * i) as u32, l.as_ptr()) };
src/nvidia/kernel/gsp_bringup.rs:2531:fn dump_r595_failure_memory(
src/nvidia/kernel/gsp_bringup.rs:2656:    /// Teardown: clock-boost disable, release or park.
src/nvidia/kernel/gsp_bringup.rs:2657:    Teardown = 6,
src/nvidia/kernel/gsp_bringup.rs:2705:        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
src/nvidia/kernel/gsp_bringup.rs:2779:            let flush_pa = st.r595_flush.as_ref().ok_or(-12)?.mapping.address;
src/nvidia/kernel/gsp_bringup.rs:2781:                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_program_sysmem_flush(&mut probe, flush_pa)
src/nvidia/kernel/gsp_bringup.rs:2899:                dump_r595_failure_memory(
src/nvidia/kernel/gsp_bringup.rs:2979:        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
src/nvidia/kernel/gsp_bringup.rs:3025:    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
src/nvidia/kernel/gsp_bringup.rs:3033:        *phase = R595Phase::Teardown;
src/nvidia/kernel/gsp_bringup.rs:3067:    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
src/nvidia/kernel/gsp_bringup.rs:3084:                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_restore_sysmem_flush(&mut host, prev).ok()
kernel-open/nvidia/gpu_owner.c:397:void nv_rs_bringup_dump(struct nv_rs_pci *pci, const char *tag, u32 tag_len, u32 offset,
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
session id: 01a23f55-6453-7081-8ff1-9994d48f0e41
--------
user
Adversarial review, round 28. Attempt 3 (reports/blackwell-gb202-r595-attempt-3-analysis.md) failed exactly like attempt 2: GSP-RM INIT_DONE rpc_result 0x40 NV_ERR_INVALID_STATE, although GspSystemInfo/registry/WPR meta now match stock byte for byte. New hypothesis: the FB hub sysmem flush buffer. Stock (GSP client) programs NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI (0x8a1d58/0x8a1d5c, gb10b/dev_fbhub.h, kmemsysProgramSysmemFlushBuffer_GB10B, bound for GB202) in kmemsysConstructEngine via kmemsysInitFlushSysmemBuffer_GA100, before GSP boots; GSP-RM only asserts it, and kmemsysAssertSysmemFlushBufferValid_GB10B returns NV_ERR_INVALID_STATE when both are zero. Our R595 path never programmed it. Verify against stock /home/darask/src/open-gpu-kernel-modules-595.99.02: (1) is this hypothesis sound (HAL bindings for GB202 for kmemsysInitFlushSysmemBuffer, kmemsysProgramSysmemFlushBuffer, kmemsysAssertSysmemFlushBufferValid, kmemsysGetFlushSysmemBufferAddrShift; who calls the assert on the GSP-RM side; whether the register is zero after the FLR/bus reset between attempts), and is anything else in kmemsysConstructEngine / early GSP-client init that writes GPU registers before the GSP boot still missing in our path? (2) The fix: src/nvidia/src/gpu/gsp_boot_gb20x.rs gb20x_program_sysmem_flush / gb20x_restore_sysmem_flush, and src/nvidia/kernel/gsp_bringup.rs (r595_flush page allocated in prepare_r595_dma and released in release_r595, programmed after BME and before the FSP boot, restored on the Release teardown with park + dead0006 if the restore fails, kept on park). Register order, masks, alignment (shift 8), lifetime and DMA safety. (3) The paired-capture instrumentation added for the case it is not enough: dump_r595_failure_memory in gsp_bringup.rs (NVDUMP lines via nv_rs_bringup_dump in kernel-open/nvidia/gpu_owner.c) and oracle v2 (reports/blackwell-gb202-oracle-patch.diff). Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: GO or NO-GO for preparing the gate-on attempt 4 build.
codex
I’ll compare the stock HAL bindings and boot sequence with the Rust changes, then trace teardown and both capture paths. I’ll use existing source and logs for the reset question and leave the files and hardware untouched.
exec
/bin/bash -lc "pwd; rg -n 'sysmem_flush|r595_flush|dump_r595_failure_memory|dead0006|release_r595|prepare_r595_dma|nv_rs_bringup_dump' src/nvidia/{src/gpu/gsp_boot_gb20x.rs,kernel/gsp_bringup.rs} kernel-open/nvidia/gpu_owner.c; ls reports/*gb202*" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "rg -n 'kmemsys(InitFlushSysmemBuffer|ProgramSysmemFlushBuffer|AssertSysmemFlushBufferValid|GetFlushSysmemBufferAddrShift|ConstructEngine)_(GA100|GB10B|IMPL|GB202)|kmemsysAssertSysmemFlushBufferValid_HAL' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia | head -170" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/bin/bash: line 1: rg: command not found

 succeeded in 0ms:
/mnt/6tb/nvdriver
/bin/bash: line 1: rg: command not found
reports/blackwell-gb202-oracle-analysis.md
reports/blackwell-gb202-oracle-patch.diff
reports/blackwell-gb202-oracle-serial.log
reports/blackwell-gb202-r595-attempt-1-analysis.md
reports/blackwell-gb202-r595-attempt-1-serial.log
reports/blackwell-gb202-r595-attempt-2-analysis.md
reports/blackwell-gb202-r595-attempt-2-serial.log
reports/blackwell-gb202-r595-attempt-3-analysis.md
reports/blackwell-gb202-r595-attempt-3-serial.log
reports/blackwell-gb202-r595-attempt-serial.log
reports/blackwell-gb202-r595-attempt1-serial.log

exec
/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-3-analysis.md; nl -ba reports/blackwell-gb202-oracle-patch.diff | head -360; git status --short' in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
     1	diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c
     2	--- /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c	2026-12-02 10:56:46.108273755 +0900
     3	+++ src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c	2026-12-04 13:34:45.855617863 +0900
     4	@@ -4726,6 +4726,24 @@
     5	     // Populate WPR meta structure (requires knowing FB size on dGPU, which depends on GFW_BOOT)
     6	     NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, kgspPopulateWprMeta_HAL(pGpu, pKernelGsp, pGspFw));
     7	 
     8	+    // NVORACLE: the populated GspFwWprMeta (256 bytes). Diagnostic build only.
     9	+    {
    10	+        const NvU8 *pM = (const NvU8 *)pKernelGsp->pWprMeta;
    11	+        NvU32 off, j;
    12	+        for (off = 0; off < 256; off += 32)
    13	+        {
    14	+            char line[65];
    15	+            for (j = 0; j < 32; j++)
    16	+            {
    17	+                static const char hx[] = "0123456789abcdef";
    18	+                line[2 * j] = hx[pM[off + j] >> 4];
    19	+                line[2 * j + 1] = hx[pM[off + j] & 15];
    20	+            }
    21	+            line[64] = 0;
    22	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE wpr %03x %s\n", off, line);
    23	+        }
    24	+    }
    25	+
    26	     {
    27	         // If the new FB layout requires a scrubber ucode to scrub additional space, prepare it now
    28	         NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, _kgspPrepareScrubberImageIfNeeded(pGpu, pKernelGsp));
    29	@@ -6084,6 +6102,32 @@
    30	 /*!
    31	  * Wait for GSP-RM initialization to complete.
    32	  */
    33	+// NVORACLE: "NVORACLE dump <tag> <off> <64 hex>", all-zero lines skipped.
    34	+static void _nvOracleDump(const char *tag, NvU64 id8, const NvU8 *p, NvU32 len)
    35	+{
    36	+    NvU32 off, j;
    37	+    if (p == NULL)
    38	+        return;
    39	+    for (off = 0; off < len; off += 32)
    40	+    {
    41	+        static const char hx[] = "0123456789abcdef";
    42	+        char line[65];
    43	+        NvBool nz = NV_FALSE;
    44	+        for (j = 0; j < 32; j++)
    45	+        {
    46	+            NvU8 b = (off + j < len) ? p[off + j] : 0;
    47	+            nz |= (b != 0);
    48	+            line[2 * j] = hx[b >> 4];
    49	+            line[2 * j + 1] = hx[b & 15];
    50	+        }
    51	+        line[64] = 0;
    52	+        if (nz && id8 != 0)
    53	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE dump log.%llx %05x %s\n", id8, off, line);
    54	+        else if (nz)
    55	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE dump %s %05x %s\n", tag, off, line);
    56	+    }
    57	+}
    58	+
    59	 NV_STATUS
    60	 kgspWaitForRmInitDone_IMPL
    61	 (
    62	@@ -6109,6 +6153,35 @@
    63	     // Now check if RPC really succeeded (NV_VGPU_MSG_RESULT_* are defined to
    64	     // equivalent NV_STATUS codes in RM).
    65	     //
    66	+    // NVORACLE: the INIT_DONE verdict GSP-RM gave stock. Diagnostic build only.
    67	+    NV_PRINTF(LEVEL_ERROR, "NVORACLE initdone result 0x%x private 0x%x\n",
    68	+              RPC_HDR->rpc_result, RPC_HDR->rpc_result_private);
    69	+    // NVORACLE v2: what GSP-RM read from memory and logged during init, for the paired
    70	+    // comparison with nvidia-driver-rs (attempt-3 analysis). Zero lines are skipped.
    71	+    {
    72	+        NvU32 i;
    73	+        // FB hub sysmem flush (kmemsysProgramSysmemFlushBuffer_GB10B), as GSP-RM found it.
    74	+        NV_PRINTF(LEVEL_ERROR, "NVORACLE flush lo 0x%x hi 0x%x\n",
    75	+                  GPU_REG_RD32(pGpu, 0x008a1d58), GPU_REG_RD32(pGpu, 0x008a1d5c));
    76	+        _nvOracleDump("rmargs", 0, (const NvU8 *)pKernelGsp->pGspArgumentsCached,
    77	+                      sizeof(GSP_ARGUMENTS_CACHED));
    78	+        _nvOracleDump("libos", 0, (const NvU8 *)pKernelGsp->pLibosInitArgumentsCached, 0x400);
    79	+        if (pKernelGsp->pGspFmcArgumentsCached != NULL)
    80	+            _nvOracleDump("fmcparams", 0, (const NvU8 *)pKernelGsp->pGspFmcArgumentsCached,
    81	+                          sizeof(GSP_FMC_BOOT_PARAMS));
    82	+        for (i = 0; i < NV_ARRAY_ELEMENTS(pKernelGsp->rmLibosLogMem); i++)
    83	+        {
    84	+            RM_LIBOS_LOG_MEM *pLog = &pKernelGsp->rmLibosLogMem[i];
    85	+            NvU64 size, used;
    86	+            if (pLog->pTaskLogBuffer == NULL || pLog->pTaskLogDescriptor == NULL)
    87	+                continue;
    88	+            size = memdescGetSize(pLog->pTaskLogDescriptor);
    89	+            used = (pLog->pTaskLogBuffer[0] + 2) * 8;
    90	+            if (used > size) used = size;
    91	+            if (used > 0x2000) used = 0x2000;
    92	+            _nvOracleDump("log", pLog->id8, (const NvU8 *)pLog->pTaskLogBuffer, (NvU32)used);
    93	+        }
    94	+    }
    95	     NV_ASSERT_OK_OR_RETURN(RPC_HDR->rpc_result);
    96	 
    97	     pGpu->gspRmInitialized = NV_TRUE;
    98	diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c
    99	--- /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c	2026-12-02 10:56:46.108273755 +0900
   100	+++ src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c	2026-12-04 12:38:06.726105181 +0900
   101	@@ -530,6 +530,34 @@
   102	         *pData = 0xFFFFFFFF;
   103	     }
   104	 
   105	+    // NVORACLE: dump the first command-queue messages (init RPCs) as sent, for a byte
   106	+    // diff against nvidia-driver-rs. Diagnostic build only.
   107	+    {
   108	+        static NvU32 nvOracleSent = 0;
   109	+        NvU32 fn = pCQE->rpc.function;
   110	+        // Init RPCs only (GSP_SET_SYSTEM_INFO, SET_REGISTRY, CONTINUATION_RECORD), bounded.
   111	+        if ((fn == 0x48 || fn == 0x49 || fn == 0x47) && nvOracleSent < 16)
   112	+        {
   113	+            NvU32 off, j;
   114	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE tx %u len %u fn 0x%x seq %u gpu %x\n", nvOracleSent,
   115	+                      msgLen, fn, pCQE->seqNum, pGpu->gpuInstance);
   116	+            for (off = 0; off < msgLen; off += 32)
   117	+            {
   118	+                char line[32 * 2 + 1];
   119	+                for (j = 0; j < 32; j++)
   120	+                {
   121	+                    static const char hx[] = "0123456789abcdef";
   122	+                    NvU8 b = (off + j < msgLen) ? pSrc[off + j] : 0;
   123	+                    line[2 * j] = hx[b >> 4];
   124	+                    line[2 * j + 1] = hx[b & 15];
   125	+                }
   126	+                line[64] = 0;
   127	+                NV_PRINTF(LEVEL_ERROR, "NVORACLE %u %05x %s\n", nvOracleSent, off, line);
   128	+            }
   129	+            nvOracleSent++;
   130	+        }
   131	+    }
   132	+
   133	     for (i = 0; i < pCQE->elemCount; i++)
   134	     {
   135	         NvU32 timeoutFlags = 0;
 M HANDOFF.md
 M kernel-open/nvidia/dma_adapter.c
 M kernel-open/nvidia/gpu_bridge.h
 M kernel-open/nvidia/gpu_owner.c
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
?? ATTEMPT2_RESULT.md
?? ATTEMPT3_APPROVED.md
?? ORACLE_RUN_APPROVED.md
?? licenses/gsp-gb202-bindata-mit.txt
?? reports/blackwell-gb202-oracle-analysis.md
?? reports/blackwell-gb202-oracle-patch.diff
?? reports/blackwell-gb202-oracle-serial.log
?? reports/blackwell-gb202-r595-attempt-1-analysis.md
?? reports/blackwell-gb202-r595-attempt-1-serial.log
?? reports/blackwell-gb202-r595-attempt-2-analysis.md
?? reports/blackwell-gb202-r595-attempt-2-serial.log
?? reports/blackwell-gb202-r595-attempt-3-analysis.md
?? reports/blackwell-gb202-r595-attempt-3-serial.log
?? reports/blackwell-gb202-r595-attempt-serial.log
?? reports/blackwell-gb202-r595-attempt1-serial.log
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
?? reports/codex-review-r595-round15.md
?? reports/codex-review-r595-round16.md
?? reports/codex-review-r595-round17.md
?? reports/codex-review-r595-round18.md
?? reports/codex-review-r595-round19.md
?? reports/codex-review-r595-round2.md
?? reports/codex-review-r595-round20.md
?? reports/codex-review-r595-round21.md
?? reports/codex-review-r595-round22.md
?? reports/codex-review-r595-round23.md
?? reports/codex-review-r595-round24.md
?? reports/codex-review-r595-round25.md
?? reports/codex-review-r595-round26.md
?? reports/codex-review-r595-round27.md
?? reports/codex-review-r595-round28.md
?? reports/codex-review-r595-round3.md
?? reports/codex-review-r595-round4.md
?? reports/codex-review-r595-round5.md
?? reports/codex-review-r595-round6.md
?? reports/codex-review-r595-round7.md
?? reports/codex-review-r595-round8.md
?? reports/codex-review-r595-round9.md
?? reports/oracle-gsp-595.json
?? run-attempt.sh
?? run-oracle.sh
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
?? src/nvidia/src/gpu/stock_gb202_wpr_meta.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_hash.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_image.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_pkey.bin
?? src/nvidia/src/gpu/ucode/gsp_fmc_gb202_prod_sig.bin
?? src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod.bin
?? src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod_desc.bin
?? tools/blackwell/
?? tools/extract_bindata_595.py
?? tools/oracle_gsp_595.py


exec
/bin/bash -lc 'nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | head -300; nl -ba run-attempt.sh | head -140; ls /home/darask/src | head -100' in /mnt/6tb/nvdriver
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
    84	    /// FSP released the GSP PRIV target mask. Until then the GSP falcon registers
    85	    /// (MAILBOX0/1, RISC-V CPUCTL) must not be accessed (`_kgspLockdownReleasedOrFmcError`).
    86	    pub target_mask_released: bool,
    87	}
    88	
    89	/// Diagnostic value of a GSP register deliberately not read (target mask held by FSP).
    90	pub const GSP_REG_NOT_READ: u32 = 0xffff_fffe;
    91	
    92	/// The step that failed, for [`Gb20xDiag::stage`].
    93	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    94	#[repr(u8)]
    95	pub enum Gb20xStage {
    96	    #[default]
    97	    None = 0,
    98	    SigningMaterial = 1,
    99	    SecureBoot = 2,
   100	    ClockBoost = 3,
   101	    Cot = 4,
   102	    TargetMask = 5,
   103	    Lockdown = 6,
   104	    FmcError = 7,
   105	    Mailbox = 8,
   106	    RiscvInactive = 9,
   107	}
   108	
   109	/// Evidence stock prints on these failures (`kfspDumpDebugState_GB100`,
   110	/// `kgspFmcReportErrorCode_GH100`, the lockdown-timeout mailbox dump), captured read-only
   111	/// before the caller cleans up. After any failure past `SecureBoot` the GPU needs a
   112	/// function-level reset before GSP can be started again (stock marks it for recovery).
   113	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   114	pub struct Gb20xDiag {
   115	    pub stage: Gb20xStage,
   116	    pub status: u32,
   117	    pub fsp_boot_scratch: u32,
   118	    pub fmc_error: u32,
   119	    pub mailbox0: u32,
   120	    pub mailbox1: u32,
   121	    pub hwcfg2: u32,
   122	    pub riscv_cpuctl: u32,
   123	}
   124	
   125	impl Gb20xFspBootstrap<'_> {
   126	    /// Records stage and status only: no register access on the failure path, so the
   127	    /// caller can emit its cached evidence before any diagnostic MMIO ([`capture_diag`]).
   128	    ///
   129	    /// [`capture_diag`]: Self::capture_diag
   130	    fn fail<H: SequencerHost>(&mut self, _h: &mut H, stage: Gb20xStage, e: NvStatus) -> NvStatus {
   131	        self.diag = Gb20xDiag {
   132	            stage,
   133	            status: e.0,
   134	            fsp_boot_scratch: GSP_REG_NOT_READ,
   135	            fmc_error: GSP_REG_NOT_READ,
   136	            mailbox0: GSP_REG_NOT_READ,
   137	            mailbox1: GSP_REG_NOT_READ,
   138	            hwcfg2: GSP_REG_NOT_READ,
   139	            riscv_cpuctl: GSP_REG_NOT_READ,
   140	        };
   141	        e
   142	    }
   143	
   144	    /// Fills the register evidence of a recorded failure (best effort: an unreadable
   145	    /// register reads 0). Nothing for a refusal before any GPU access or without a failure.
   146	    /// FSP and PBUS scratch and HWCFG2 (which stock polls for the mask release itself) are
   147	    /// always readable; GSP falcon / RISC-V registers only once FSP released the target
   148	    /// mask (they stay [`GSP_REG_NOT_READ`]).
   149	    pub fn capture_diag(&mut self, h: &mut impl SequencerHost) {
   150	        if matches!(
   151	            self.diag.stage,
   152	            Gb20xStage::None | Gb20xStage::SigningMaterial
   153	        ) {
   154	            return;
   155	        }
   156	        let mut rd = |a: u32| h.read32(a).unwrap_or(0);
   157	        self.diag.fsp_boot_scratch = rd(gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202);
   158	        self.diag.fmc_error = rd(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR);
   159	        self.diag.hwcfg2 = rd(gsp_fsp::NV_PGSP_FALCON_HWCFG2);
   160	        if self.target_mask_released {
   161	            self.diag.mailbox0 = rd(NV_PGSP_FALCON_MAILBOX0);
   162	            self.diag.mailbox1 = rd(NV_PGSP_FALCON_MAILBOX1);
   163	            self.diag.riscv_cpuctl = rd(NV_PGSP_RISCV_CPUCTL);
   164	        }
   165	    }
   166	}
   167	
   168	impl<H: SequencerHost> R595Bootstrap<H> for Gb20xFspBootstrap<'_> {
   169	    fn start(&mut self, h: &mut H) -> Result<(), NvStatus> {
   170	        let inp = self.inp;
   171	        // GB202 `cotPayloadSignatureSize` / `cotPayloadPublicKeySize` (generated FSP HAL)
   172	        // and the 384-bit hash: refuse short or empty signing material before any write.
   173	        if inp.fmc_hash384.len() != 48
   174	            || inp.fmc_signature.len() != 96
   175	            || inp.fmc_public_key.len() != 97
   176	        {
   177	            return Err(self.fail(
   178	                h,
   179	                Gb20xStage::SigningMaterial,
   180	                gsp_fsp::status::INVALID_ARGUMENT,
   181	            ));
   182	        }
   183	        // kfspPrepareBootCommands_GH100: FSP finished its own boot (second wait; the
   184	        // first is `gb20x_pre_boot_checks`), then the COT payload. The Linux open driver is
   185	        // the `PF_KERNEL_ONLY` RM variant, whose generated `PDB_PROP_KFSP_DISABLE_FRTS_SYSMEM`
   186	        // is true: no sysmem FRTS buffer, no `0x14f4..0x14fc` programming, and the COT's
   187	        // sysmem FRTS fields stay zero. Only the vidmem FRTS request is made.
   188	        if let Err(e) = wait_secure_boot_gb202(h, inp.polls.secure_boot) {
   189	            return Err(self.fail(h, Gb20xStage::SecureBoot, e));
   190	        }
   191	        self.touched = true;
   192	        if inp.clock_boost_supported {
   193	            // A failed enable fails boot-command preparation, as in stock.
   194	            if let Err(e) = send_and_read(
   195	                h,
   196	                &[FSP_CLOCK_BOOST_FEATURE_ENABLE],
   197	                NVDM_TYPE_CLOCK_BOOST,
   198	                self.pkt,
   199	                inp.polls.fsp,
   200	            ) {
   201	                return Err(self.fail(h, Gb20xStage::ClockBoost, e));
   202	            }
   203	        }
   204	        CotPayload {
   205	            version: 2, // cotPayloadVersion on GB10x/GB20x
   206	            gsp_fmc_sysmem_offset: inp.fmc_image_dma,
   207	            frts_sysmem_offset: 0,
   208	            frts_sysmem_size: 0,
   209	            frts_vidmem_offset: gsp_fsp::frts_vidmem_offset_gb20x(),
   210	            frts_vidmem_size: FRTS_BYTES as u32,
   211	            hash384: inp.fmc_hash384,
   212	            public_key: inp.fmc_public_key,
   213	            signature: inp.fmc_signature,
   214	            gsp_boot_args_sysmem_offset: inp.fmc_params_dma,
   215	        }
   216	        .encode(self.cot)?;
   217	        // kgspBootstrap_GH100: kgspFmcResetErrorCode, then kfspSendBootCommands (whose
   218	        // kfspResetGspFmcErrorCode_HAL binds to the generated no-op `_d44104` here).
   219	        h.write32(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR, 0)?;
   220	        self.cot_sent = true;
   221	        if let Err(e) = send_and_read(h, &self.cot[..], NVDM_TYPE_COT, self.pkt, inp.polls.fsp) {
   222	            return Err(self.fail(h, Gb20xStage::Cot, e));
   223	        }
   224	        for _ in 0..inp.polls.target_mask.max(1) {
   225	            if gsp_target_mask_released(h)? {
   226	                self.target_mask_released = true;
   227	                return Ok(());
   228	            }
   229	            h.delay_us(10);
   230	        }
   231	        // Final check at expiry (`gpuTimeoutCondWait`).
   232	        if gsp_target_mask_released(h)? {
   233	            self.target_mask_released = true;
   234	            return Ok(());
   235	        }
   236	        Err(self.fail(h, Gb20xStage::TargetMask, gsp_fsp::status::TIMEOUT))
   237	    }
   238	
   239	    fn confirm_running(&mut self, h: &mut H) -> Result<(), NvStatus> {
   240	        let inp = self.inp;
   241	        // _kgspLockdownReleasedOrFmcError, polled with a final check at expiry.
   242	        let mut released = false;
   243	        let budget = inp.polls.lockdown.max(1);
   244	        for i in 0..=budget {
   245	            if lockdown_released_or_fmc_error(h, inp.fmc_params_dma)? {
   246	                released = true;
   247	                break;
   248	            }
   249	            if i < budget {
   250	                h.delay_us(10);
   251	            }
   252	        }
   253	        if !released {
   254	            return Err(self.fail(h, Gb20xStage::Lockdown, gsp_fsp::status::TIMEOUT));
   255	        }
   256	        if h.read32(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR)? != 0 {
   257	            return Err(self.fail(h, Gb20xStage::FmcError, NOT_READY));
   258	        }
   259	        if h.read32(NV_PGSP_FALCON_MAILBOX0)? != 0 {
   260	            return Err(self.fail(h, Gb20xStage::Mailbox, NOT_READY));
   261	        }
   262	        h.write32(NV_PGSP_FALCON_OS, inp.app_version)?;
   263	        let cpuctl = h.read32(NV_PGSP_RISCV_CPUCTL)?;
   264	        if !super::gsp_boot_r595::valid_reg_read(cpuctl) || cpuctl & (1 << 7) == 0 {
   265	            // "Failed to boot GSP"
   266	            return Err(self.fail(h, Gb20xStage::RiscvInactive, NOT_READY));
   267	        }
   268	        Ok(())
   269	    }
   270	}
   271	
   272	const NOT_READY: NvStatus = NvStatus(0x55);
   273	
   274	/// `_kgspLockdownReleasedOrFmcError`: GSP-FMC either released PRIV lockdown or logged an
   275	/// error in MAILBOX0. A MAILBOX0/1 pair that still echoes the boot-args address means the
   276	/// FMC has not consumed it yet (not an error code), so keep waiting.
   277	fn lockdown_released_or_fmc_error(
   278	    h: &mut impl SequencerHost,
   279	    fmc_params_dma: u64,
   280	) -> Result<bool, NvStatus> {
   281	    let mb0 = h.read32(NV_PGSP_FALCON_MAILBOX0)?;
   282	    if mb0 != 0
   283	        && mb0 == fmc_params_dma as u32
   284	        && h.read32(NV_PGSP_FALCON_MAILBOX1)? == (fmc_params_dma >> 32) as u32
   285	    {
   286	        return Ok(false);
   287	    }
   288	    let hwcfg2 = h.read32(gsp_fsp::NV_PGSP_FALCON_HWCFG2)?;
   289	    Ok(hwcfg2 & HWCFG2_RISCV_BR_PRIV_LOCKDOWN == 0 || mb0 != 0)
   290	}
   291	/// `fsp_nvdm_format.h` / `fsp_clock_boost_rpc.h`.
   292	pub const NVDM_TYPE_CAPS_QUERY: u8 = 0x16;
   293	pub const NVDM_TYPE_CLOCK_BOOST: u8 = 0x20;
   294	const FSP_CLOCK_BOOST_FEATURE_DISABLE: u8 = 0;
   295	const FSP_CLOCK_BOOST_FEATURE_ENABLE: u8 = 1;
   296	
   297	/// `kfspCheckForClockBoostCapability_GB100`: `CAPS_QUERY` with sub-message
   298	/// `NVDM_TYPE_CLOCK_BOOST`; supported iff FSP answers success. Any failure means "not
   299	/// supported" (stock only logs it).
   300	pub fn gb20x_query_clock_boost(
     1	#!/bin/bash
     2	cd /mnt/6tb/nvdriver
     3	timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
     4	echo $? > target/vm-gb202/qemu.rc
aichi-inquiry
darask
dsh-integration
nvdriver
open-gpu-kernel-modules-580.178.04
open-gpu-kernel-modules-595.99.02

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && grep -rnE 'kmemsys(InitFlushSysmemBuffer|ProgramSysmemFlushBuffer|AssertSysmemFlushBufferValid|GetFlushSysmemBufferAddrShift|ConstructEngine)_(GA100|GB10B|IMPL|GB202)|kmemsysAssertSysmemFlushBufferValid(_HAL)?\\(' src generated | head -230" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/kernel/gpu/mem_sys/arch/ampere/kern_mem_sys_ga100.c:45:kmemsysProgramSysmemFlushBuffer_GA100
src/kernel/gpu/mem_sys/arch/ampere/kern_mem_sys_ga100.c:81:kmemsysInitFlushSysmemBuffer_GA100
src/kernel/gpu/mem_sys/arch/ampere/kern_mem_sys_ga100.c:142:kmemsysAssertSysmemFlushBufferValid_GA100
src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c:40:kmemsysProgramSysmemFlushBuffer_GB10B
src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c:75:kmemsysAssertSysmemFlushBufferValid_GB10B
src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c:101:kmemsysGetFlushSysmemBufferAddrShift_GB10B
src/kernel/gpu/mem_sys/kern_mem_sys.c:75:kmemsysConstructEngine_IMPL
src/kernel/gpu/mem_sys/kern_mem_sys.c:250:    NV_ASSERT_OK_OR_RETURN(kmemsysAssertSysmemFlushBufferValid_HAL(pGpu, pKernelMemorySystem));
generated/g_kern_mem_sys_nvoc.c:83:    .vtable.__kmemsysConstructEngine__ = &kmemsysConstructEngine_IMPL,    // virtual override (engstate) base (engstate)
generated/g_kern_mem_sys_nvoc.c:505:            pThis->__kmemsysInitFlushSysmemBuffer__ = &kmemsysInitFlushSysmemBuffer_GA100;
generated/g_kern_mem_sys_nvoc.c:530:            pThis->__kmemsysProgramSysmemFlushBuffer__ = &kmemsysProgramSysmemFlushBuffer_GA100;
generated/g_kern_mem_sys_nvoc.c:539:            pThis->__kmemsysProgramSysmemFlushBuffer__ = &kmemsysProgramSysmemFlushBuffer_GB10B;
generated/g_kern_mem_sys_nvoc.c:565:            pThis->__kmemsysGetFlushSysmemBufferAddrShift__ = &kmemsysGetFlushSysmemBufferAddrShift_GB10B;
generated/g_kern_mem_sys_nvoc.h:462:static inline NV_STATUS kmemsysAssertSysmemFlushBufferValid(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem) {
generated/g_kern_mem_sys_nvoc.h:467:#define kmemsysAssertSysmemFlushBufferValid(pGpu, pKernelMemorySystem) kmemsysAssertSysmemFlushBufferValid_ac1694(pGpu, pKernelMemorySystem)
generated/g_kern_mem_sys_nvoc.h:652:#define kmemsysAssertSysmemFlushBufferValid_HAL(pGpu, pKernelMemorySystem) kmemsysAssertSysmemFlushBufferValid(pGpu, pKernelMemorySystem)
generated/g_kern_mem_sys_nvoc.h:954:NV_STATUS kmemsysConstructEngine_IMPL(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem, ENGDESCRIPTOR arg3);
generated/g_kern_mem_sys_nvoc.h:1006:NV_STATUS kmemsysInitFlushSysmemBuffer_GA100(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem);
generated/g_kern_mem_sys_nvoc.h:1012:void kmemsysProgramSysmemFlushBuffer_GA100(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem);
generated/g_kern_mem_sys_nvoc.h:1016:void kmemsysProgramSysmemFlushBuffer_GB10B(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem);
generated/g_kern_mem_sys_nvoc.h:1022:NV_STATUS kmemsysAssertSysmemFlushBufferValid_GA100(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem);
generated/g_kern_mem_sys_nvoc.h:1026:NV_STATUS kmemsysAssertSysmemFlushBufferValid_GB10B(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem);
generated/g_kern_mem_sys_nvoc.h:1032:NvU32 kmemsysGetFlushSysmemBufferAddrShift_GB10B(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem);

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '410,480p'; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2508,2605p;2685,2810p;2872,2930p;3024,3135p'; nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '390,423p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   410	    h.write32(NV_PGC6_SCI_SYS_TIMER_OFFSET_1, (off >> 32) as u32)
   411	        .ok()?;
   412	    h.write32(
   413	        NV_PGC6_SCI_SYS_TIMER_OFFSET_0,
   414	        off as u32 | SYS_TIMER_OFFSET_0_UPDATE_TRIGGER,
   415	    )
   416	    .ok()?;
   417	    Some(off)
   418	}
   419	/// `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI` (`gb10b/dev_fbhub.h`, the header
   420	/// `kmemsysProgramSysmemFlushBuffer_GB10B` uses and GB202 binds). LO holds address bits
   421	/// 31:8 in place (`_LO_ADR_MASK` 0xffffff00, 256-byte alignment), HI bits 51:32.
   422	pub const NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO: u32 = 0x008a_1d58;
   423	pub const NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI: u32 = 0x008a_1d5c;
   424	const FLUSH_SYSMEM_ADDR_HI_MASK: u32 = 0x000f_ffff;
   425	
   426	/// `kmemsysInitFlushSysmemBuffer_GA100` → `kmemsysProgramSysmemFlushBuffer_GB10B`: kernel
   427	/// RM (a GSP client) points the FB hub's sysmem flush at a page of its own in
   428	/// `kmemsysConstructEngine`, long before GSP boots. GSP-RM only *asserts* it
   429	/// (`kmemsysAssertSysmemFlushBufferValid_GB10B`: both registers zero →
   430	/// `NV_ERR_INVALID_STATE`, which it reports in `GSP_INIT_DONE`). Returns the previous
   431	/// (LO, HI) so a released boot can restore them. `pa` must be 256-byte aligned.
   432	pub fn gb20x_program_sysmem_flush(
   433	    h: &mut impl SequencerHost,
   434	    pa: u64,
   435	) -> Result<(u32, u32), NvStatus> {
   436	    if pa == 0 || pa & 0xff != 0 || (pa >> 32) as u32 & !FLUSH_SYSMEM_ADDR_HI_MASK != 0 {
   437	        return Err(INVALID_STATE);
   438	    }
   439	    let prev = (
   440	        h.read32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO)?,
   441	        h.read32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI)?,
   442	    );
   443	    // Stock order: HI, then LO.
   444	    h.write32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI, (pa >> 32) as u32)?;
   445	    h.write32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, pa as u32)?;
   446	    Ok(prev)
   447	}
   448	
   449	/// Puts back what [`gb20x_program_sysmem_flush`] replaced, once the page is about to be
   450	/// freed and nothing on the GPU can address it any more.
   451	pub fn gb20x_restore_sysmem_flush(
   452	    h: &mut impl SequencerHost,
   453	    prev: (u32, u32),
   454	) -> Result<(), NvStatus> {
   455	    h.write32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI, prev.1)?;
   456	    h.write32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, prev.0)
   457	}
   458	
   459	#[cfg(test)]
   460	mod tests;
  2508	/// Prints `bytes` as `NVDUMP <tag> <offset> <hex>` lines, skipping all-zero lines (the
  2509	/// decoder treats missing lines as zero).
  2510	fn dump_r595_bytes(pci: *mut c_void, tag: &[u8], base: usize, bytes: &[u8]) {
  2511	    for (i, line) in bytes.chunks(32).enumerate() {
  2512	        if line.iter().all(|&b| b == 0) {
  2513	            continue;
  2514	        }
  2515	        // No memcpy/memset in the module (GOT audit): a byte loop over a zeroed line.
  2516	        let mut l = [0u8; 32];
  2517	        let mut j = 0usize;
  2518	        while j < 32 {
  2519	            l[j] = core::hint::black_box(if j < line.len() { line[j] } else { 0 });
  2520	            j += 1;
  2521	        }
  2522	        unsafe { nv_rs_bringup_dump(pci, tag.as_ptr(), tag.len() as u32, (base + 32 * i) as u32, l.as_ptr()) };
  2523	    }
  2524	}
  2525	
  2526	/// Paired-capture evidence for an R595 boot that GSP-RM answered (Codex r27 R6, attempt-3
  2527	/// analysis): what GSP-RM read from memory (RMARGS, the LibOS init args, the FMC boot
  2528	/// params), the used part of its LibOS log rings, and the start of the status queue (the
  2529	/// `UCODE_LIBOS_PRINT` payloads). Read-only; nothing here touches GPU registers.
  2530	#[inline(never)]
  2531	fn dump_r595_failure_memory(
  2532	    pci: *mut c_void,
  2533	    mem: &mut DmaQueueMem<'_>,
  2534	    logs: &[Option<DmaBuffer>],
  2535	    log_tags: &[&[u8]],
  2536	    rmargs: &[u8],
  2537	    libos: &[u8],
  2538	    fmc_params: &[u8],
  2539	    statq_offset: usize,
  2540	) {
  2541	    dump_r595_bytes(pci, b"rmargs", 0, rmargs);
  2542	    dump_r595_bytes(pci, b"libos", 0, &libos[..libos.len().min(0x400)]);
  2543	    dump_r595_bytes(pci, b"fmcparams", 0, fmc_params);
  2544	    let mut line = [0u8; 32];
  2545	    for (b, tag) in logs.iter().zip(log_tags.iter()) {
  2546	        let Some(b) = b.as_ref() else { continue };
  2547	        // LIBOS_LOG ring: qword 0 is the monotonic `put` (qwords written after the header).
  2548	        let mut put = [0u8; 8];
  2549	        if unsafe { mem.dma.read_backing(&b.backing, 0, &mut put) }.is_err() {
  2550	            continue;
  2551	        }
  2552	        let used = (u64::from_le_bytes(put).saturating_add(2) * 8).min(R595_DUMP_MAX as u64);
  2553	        let mut off = 0usize;
  2554	        while off < used as usize {
  2555	            if unsafe { mem.dma.read_backing(&b.backing, off as u64, &mut line) }.is_err() {
  2556	                break;
  2557	            }
  2558	            dump_r595_bytes(pci, tag, off, &line);
  2559	            off += 32;
  2560	        }
  2561	    }
  2562	    let mut off = 0usize;
  2563	    while off < R595_DUMP_MAX {
  2564	        if mem.read(statq_offset + off, &mut line).is_none() {
  2565	            break;
  2566	        }
  2567	        dump_r595_bytes(pci, b"statq", off, &line);
  2568	        off += 32;
  2569	    }
  2570	}
  2571	
  2572	/// FSP start memory (`kgspPrepareForBootstrap_GH100`): the GSP-FMC image (mapped and
  2573	/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
  2574	/// page. No sysmem FRTS: `PF_KERNEL_ONLY` disables it. The params page points pointing at the WPR meta
  2575	/// (cached sysmem → coherent target) and the LibOS init args (uncached → non-coherent),
  2576	/// as `_kgspMemdescToDmaTarget` maps them. `regkeys` is 0: no CC, no NVLink encryption.
  2577	#[inline(never)]
  2578	fn prepare_r595_fsp_dma(
  2579	    ws: &mut GspWorkspace,
  2580	    dma: &mut LinuxDma,
  2581	    fw_family: GspFirmwareChipFamily,
  2582	) -> Result<(), i32> {
  2583	    use nv_rs_core::gpu::gsp_fsp::{GspDmaTarget, GspFmcBootParams};
  2584	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2585	    let image_alloc = (fmc.image.len() as u64).next_multiple_of(0x1000);
  2586	    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
  2587	    ws.r595_fmc_params = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2588	    let img = ws.r595_fmc_image.as_ref().ok_or(-12)?;
  2589	    unsafe { dma.write_backing(&img.backing, 0, fmc.image) }.map_err(|e| e.0)?;
  2590	    dma.flush_backing(&img.backing).map_err(|e| e.0)?;
  2591	    let wpr = ws.r595_wpr.as_ref().ok_or(-12)?.mapping.address;
  2592	    let libos = ws.r595_libos.as_ref().ok_or(-12)?.mapping.address;
  2593	    GspFmcBootParams {
  2594	        regkeys: 0,
  2595	        wpr_meta_target: GspDmaTarget::CoherentSystem,
  2596	        wpr_meta_size: 256, // sizeof(GspFwWprMeta)
  2597	        wpr_meta_offset: wpr,
  2598	        libos_args_target: GspDmaTarget::NoncoherentSystem,
  2599	        libos_args_offset: libos,
  2600	    }
  2601	    .encode(&mut ws.r595_fmc_params_page);
  2602	    let params = ws.r595_fmc_params.as_ref().ok_or(-12)?;
  2603	    unsafe { dma.write_backing(&params.backing, 0, &ws.r595_fmc_params_page) }.map_err(|e| e.0)?;
  2604	    dma.flush_backing(&params.backing).map_err(|e| e.0)?;
  2605	    Ok(())
  2685	    }
  2686	    // Every failure from here on may park the workspace and DMA context. Admit the boot
  2687	    // only if a parking slot is free, so a park never falls into the overflow path that
  2688	    // forgets its owner (Codex K3). The boot claim keeps it free until the boot returns.
  2689	    if !r595_park_slot_free() {
  2690	        return Err(-16);
  2691	    }
  2692	    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
  2693	    // anything is booted (the boot claim keeps it free until install).
  2694	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
  2695	        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
  2696	        if !pool.sessions.iter().any(|s| !s.active) {
  2697	            return Err(-12);
  2698	        }
  2699	    }
  2700	    let layout = SharedQueueLayout::silicon_default();
  2701	    *phase = R595Phase::Prepare;
  2702	    let mut ws = HeapWorkspace::allocate()?;
  2703	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2704	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2705	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2706	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2707	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2708	    if let Err(e) = prepared {
  2709	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2710	        return Err(e);
  2711	    }
  2712	
  2713	    *phase = R595Phase::PreBootChecks;
  2714	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2715	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2716	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2717	    // (stock marks it so), so the latch is set even though nothing was published.
  2718	    let admitted = (|| {
  2719	        let mut guard = unsafe { lease.lock_register_io() }?;
  2720	        let mut probe = R595Host {
  2721	            regs: &mut guard,
  2722	            reg_save_area: [0; 8],
  2723	        };
  2724	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2725	            &mut probe,
  2726	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2727	        )
  2728	        .map_err(|e| {
  2729	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2730	                r595_latch_recovery(gpu_id);
  2731	            }
  2732	            status_errno(e)
  2733	        })?;
  2734	        // A live WPR2 means an earlier GSP may still run and DMA: refuse before bus
  2735	        // mastering is enabled (read-only; checked again where stock checks it).
  2736	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe).map_err(status_errno)
  2737	    })();
  2738	    if let Err(e) = admitted {
  2739	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2740	        return Err(e);
  2741	    }
  2742	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2743	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2744	    *phase = R595Phase::BusMaster;
  2745	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2746	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2747	        return Err(-5);
  2748	    }
  2749	    let mut touched = false;
  2750	    let mut cot_sent = false;
  2751	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2752	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  2753	    let mut halted = false;
  2754	    let mut clock_boost = false;
  2755	    // What the FB hub sysmem-flush registers held before this boot pointed them at our page.
  2756	    let mut flush_prev: Option<(u32, u32)> = None;
  2757	    *phase = R595Phase::Boot;
  2758	    let res = (|| {
  2759	        let mut guard = unsafe { lease.lock_register_io() }?;
  2760	        {
  2761	            let mut probe = R595Host {
  2762	                regs: &mut guard,
  2763	                reg_save_area: [0; 8],
  2764	            };
  2765	            let st = ws.as_mut();
  2766	            // kgspInitRm: tmrSetCurrentTime after GFW boot (status ignored, as stock), the
  2767	            // offset published as `sysTimerOffsetNs`.
  2768	            let t = crate::clock::LinuxClock.system_time();
  2769	            let os_ns = (u64::from(t.seconds) * 1_000_000 + u64::from(t.microseconds)) * 1000;
  2770	            let off = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_set_current_time(&mut probe, os_ns)
  2771	                .unwrap_or(0);
  2772	            let o = nv_rs_core::gpu::gsp_sysinfo_595::SYS_TIMER_OFFSET_NS_OFFSET;
  2773	            for (i, b) in off.to_le_bytes().iter().enumerate() {
  2774	                st.r595_sysinfo[o + i] = *b;
  2775	            }
  2776	            // kmemsysConstructEngine (GSP client): the sysmem flush page must be programmed
  2777	            // before GSP-RM starts, which only asserts it (attempts 2 and 3: INIT_DONE
  2778	            // NV_ERR_INVALID_STATE with it unset).
  2779	            let flush_pa = st.r595_flush.as_ref().ok_or(-12)?.mapping.address;
  2780	            flush_prev = Some(
  2781	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_program_sysmem_flush(&mut probe, flush_pa)
  2782	                    .map_err(status_errno)?,
  2783	            );
  2784	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  2785	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  2786	                &mut probe,
  2787	                &mut st.r595_fsp_pkt,
  2788	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2789	            );
  2790	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  2791	                clock_boost as u8;
  2792	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  2793	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  2794	                .map_err(status_errno)?;
  2795	        }
  2796	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  2797	            // An unreadable FB-size register must not size the WPR heap.
  2798	            match guard.read(a) {
  2799	                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
  2800	                _ => Err(NvStatus(0x40)),
  2801	            }
  2802	        })
  2803	        .map_err(status_errno)?;
  2804	        let state = ws.as_mut();
  2805	        let payload = payload_boot_dma(state)?;
  2806	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  2807	        let cfg = GspBootConfig {
  2808	            boot_id,
  2809	            fb_size,
  2810	            wpr_meta_dma: wpr.mapping.address,
  2872	            &mut state.r595_elem,
  2873	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  2874	            &mut step,
  2875	        );
  2876	        if let Err(e) = ran {
  2877	            // Which step failed, its raw status, the GSP/FSP registers and the queue element
  2878	            // in hand (attempt-1 analysis: a post-COT failure left no other evidence).
  2879	            note_r595_failure(
  2880	                pci,
  2881	                &mut host,
  2882	                step,
  2883	                e,
  2884	                &state.r595_elem,
  2885	                &state.r595_q,
  2886	                &*bootstrap.pkt,
  2887	                bootstrap.target_mask_released,
  2888	            );
  2889	            // GSP-RM ran (queues linked): dump what it read and logged, for the paired
  2890	            // comparison with the stock oracle capture.
  2891	            if step as u32 >= nv_rs_core::gpu::gsp_boot_r595::R595Step::LinkStatusQueue as u32 {
  2892	                let mut tags: [&[u8]; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS] =
  2893	                    [b""; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
  2894	                if let Some(v) = LibosVersion::for_family(fw_family) {
  2895	                    for (t, r) in tags.iter_mut().zip(nv_rs_core::gpu::gsp_boot_args::log_regions(v)) {
  2896	                        *t = r.tag;
  2897	                    }
  2898	                }
  2899	                dump_r595_failure_memory(
  2900	                    pci,
  2901	                    &mut mem,
  2902	                    &state.r595_logs,
  2903	                    &tags,
  2904	                    &state.r595_rmargs_page,
  2905	                    &state.r595_libos_page,
  2906	                    &state.r595_fmc_params_page,
  2907	                    layout.statq_offset() as usize,
  2908	                );
  2909	            }
  2910	        }
  2911	        touched = bootstrap.touched;
  2912	        cot_sent = bootstrap.cot_sent;
  2913	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  2914	            // Registers only now, after every cached note was emitted.
  2915	            bootstrap.capture_diag(&mut host);
  2916	            note_gb20x_diag(pci, &bootstrap.diag);
  2917	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  2918	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  2919	                r595_latch_recovery(gpu_id);
  2920	            }
  2921	        }
  2922	        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
  2923	            r595_latch_recovery(gpu_id);
  2924	        }
  2925	        let done = ran.map_err(status_errno)?;
  2926	        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
  2927	        if done.reset_required_events != 0 {
  2928	            r595_latch_recovery(gpu_id);
  2929	        }
  2930	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  3024	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  3025	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  3026	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  3027	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  3028	    if let (Some(rpc), Ok(())) = (keep, &res) {
  3029	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  3030	        return Ok(());
  3031	    }
  3032	    if res.is_ok() {
  3033	        *phase = R595Phase::Teardown;
  3034	    }
  3035	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  3036	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  3037	    // stock attempts it and only logs a failure.
  3038	    if clock_boost {
  3039	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  3040	            let mut host = R595Host {
  3041	                regs: &mut guard,
  3042	                reg_save_area: [0; 8],
  3043	            };
  3044	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  3045	                &mut host,
  3046	                &mut ws.as_mut().r595_fsp_pkt,
  3047	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  3048	            )
  3049	            .is_err()
  3050	            {
  3051	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  3052	            }
  3053	        } else {
  3054	            // The register lock was not available: clock boost was left enabled.
  3055	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  3056	        }
  3057	    }
  3058	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  3059	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  3060	    let _ = touched;
  3061	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  3062	        cot_sent,
  3063	        halted,
  3064	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  3065	        cot_sent && !halted && stop_gsp_engine(lease, family),
  3066	    );
  3067	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  3068	        // A failed boot does not leave bus mastering on (Codex round 17): nothing may
  3069	        // address the buffers about to be freed. A failed clear is noted.
  3070	        if res.is_err() && unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3071	            // Mastering could not be confirmed off: never free what the device might still
  3072	            // address. Keep everything owned and require a reset (Codex round 18).
  3073	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3074	            park_r595(gpu_id, ws, dma, true);
  3075	            return Err(res.err().unwrap_or(-5));
  3076	        }
  3077	        // The flush page is about to be freed: point the FB hub back at what it held.
  3078	        if let Some(prev) = flush_prev {
  3079	            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
  3080	                let mut host = R595Host {
  3081	                    regs: &mut guard,
  3082	                    reg_save_area: [0; 8],
  3083	                };
  3084	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_restore_sysmem_flush(&mut host, prev).ok()
  3085	            });
  3086	            if restored.is_none() {
  3087	                // The register may still name the page: keep it (and everything) owned.
  3088	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  3089	                park_r595(gpu_id, ws, dma, true);
  3090	                return Err(res.err().unwrap_or(-5));
  3091	            }
  3092	        }
  3093	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  3094	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  3095	        if !retire_r595(gpu_id, pci, ws, dma) {
  3096	            return Err(res.err().unwrap_or(-5));
  3097	        }
  3098	    } else {
  3099	        // The COT may have been published and the halt is unconfirmed: contain (no new
  3100	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  3101	        // BME clear is noted; the memory stays owned either way.
  3102	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3103	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3104	        }
  3105	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  3106	        park_r595(gpu_id, ws, dma, true);
  3107	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  3108	        return Err(res.err().unwrap_or(-5));
  3109	    }
  3110	    match res {
  3111	        // Without a live R595 session the boot was torn down again.
  3112	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  3113	        other => other,
  3114	    }
  3115	}
  3116	
  3117	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  3118	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
  3119	/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
  3120	/// at boot entry under the R595 boot claim.
  3121	#[inline(never)]
  3122	fn install_r595_session(
  3123	    gpu_id: u32,
  3124	    pci: *mut c_void,
  3125	    family: ArchFamily,
  3126	    ws: HeapWorkspace,
  3127	    dma: LinuxDma,
  3128	    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
  3129	    clock_boost: bool,
  3130	) {
  3131	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  3132	    let Some(slot) = pool.sessions.iter_mut().find(|s| !s.active) else {
  3133	        // Unreachable: checked at entry. Never free memory a running GSP addresses.
  3134	        park_r595(gpu_id, ws, dma, true);
  3135	        return;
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
   413	                 records, bytes);
   414	}
   415	/* Process context. The loader owns the buffer until the matching release. */
   416	int nv_rs_firmware_request(struct nv_rs_pci *pci, const char *name, const u8 **data,
   417	                           size_t *size, void **handle)
   418	{
   419	    const struct firmware *firmware;
   420	    int error;
   421	    if (!pci || !name || !data || !size || !handle)
   422	        return -EINVAL;
   423	    might_sleep();

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && nl -ba src/kernel/gpu/mem_sys/kern_mem_sys.c | sed -n '75,300p' && nl -ba src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c | sed -n '35,121p' && nl -ba src/kernel/gpu/mem_sys/arch/ampere/kern_mem_sys_ga100.c | sed -n '81,142p' && nl -ba generated/g_kern_mem_sys_nvoc.c | sed -n '478,572p' && nl -ba generated/g_kern_mem_sys_nvoc.h | sed -n '454,473p;1018,1029p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    75	kmemsysConstructEngine_IMPL
    76	(
    77	    OBJGPU             *pGpu,
    78	    KernelMemorySystem *pKernelMemorySystem,
    79	    ENGDESCRIPTOR       engDesc
    80	)
    81	{
    82	    pKernelMemorySystem->memPartitionNumaInfo = NULL;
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
   146	(
   147	    OBJGPU *pGpu,
   148	    KernelMemorySystem *pKernelMemorySystem
   149	)
   150	{
   151	    NV_STATUS status = NV_OK;
   152	    KernelBus *pKernelBus = GPU_GET_KERNEL_BUS(pGpu);
   153	
   154	    NV_ASSERT_OK_OR_GOTO(status, kmemsysEnsureSysmemFlushBufferInitialized(pGpu, pKernelMemorySystem), fail);
   155	
   156	    KernelBif *pKernelBif = GPU_GET_KERNEL_BIF(pGpu);
   157	
   158	    pKernelMemorySystem->memPartitionNumaInfo = portMemAllocNonPaged(sizeof(MEM_PARTITION_NUMA_INFO) * KMIGMGR_MAX_GPU_SWIZZID);
   159	    if (pKernelMemorySystem->memPartitionNumaInfo == NULL)
   160	    {
   161	        NV_PRINTF(LEVEL_ERROR, "Failed to allocate memory for numa information.\n");
   162	        status = NV_ERR_NO_MEMORY;
   163	        NV_ASSERT_OR_GOTO(0, fail);
   164	    }
   165	    portMemSet(pKernelMemorySystem->memPartitionNumaInfo, 0, sizeof(MEM_PARTITION_NUMA_INFO) * KMIGMGR_MAX_GPU_SWIZZID);
   166	
   167	    if (gpuIsSelfHosted(pGpu) &&
   168	        (pKernelBif != NULL) && pKernelBif->getProperty(pKernelBif, PDB_PROP_KBIF_IS_C2C_LINK_UP))
   169	    {
   170	        //
   171	        // memsysSetupCoherentCpuLink should be done only for the self hosted
   172	        // configuration(SHH) where the coherent C2C link connects host CPU(TH500) and GPU
   173	        // and not in the externally hosted(EHH) case where host CPU(say x86) is connected
   174	        // to GPU through PCIe and C2C only connects the TH500 (for EGM memory) and GPU.
   175	        // The gpuIsSelfHosted(pGpu) check here is to distinguish between the SHH
   176	        // and EHH configuration as C2C link is up in both of these cases.
   177	        //
   178	
   179	        if (IS_GSP_CLIENT(pGpu))
   180	        {
   181	            GspStaticConfigInfo *pGSCI = GPU_GET_GSP_STATIC_INFO(pGpu);
   182	
   183	            if (pGSCI->bAtsSupported)
   184	            {
   185	                NV_PRINTF(LEVEL_INFO, "ATS supported\n");
   186	
   187	                pGpu->setProperty(pGpu, PDB_PROP_GPU_ATS_SUPPORTED, NV_TRUE);
   188	            }
   189	        }
   190	        if (IS_GSP_CLIENT(pGpu) || IS_VIRTUAL_WITH_SRIOV(pGpu))
   191	        {
   192	            //
   193	            // PDB_PROP_GPU_C2C_SYSMEM is already set in physical-RM but not in
   194	            // in Kernel-RM/Guest-RM where it is actually consumed. setting PDB_PROP_GPU_C2C_SYSMEM
   195	            // in Kernel-RM/Guest-RM when the platform is self-hosted and the C2C links are up, which
   196	            // indicate the C2C is connected to CPU and Physical-RM would have set up the HSHUB
   197	            // to route sysmem through C2C.
   198	            //
   199	            pGpu->setProperty(pGpu, PDB_PROP_GPU_C2C_SYSMEM, NV_TRUE);
   200	        }
   201	
   202	        //
   203	        // kmemesysSetupCoherentCpuLink should not be called from physical RM as
   204	        // it is intended to be called on kernel side to update
   205	        // KernelMemorySystem for C2C, NUMA functionality.
   206	        //
   207	        NV_ASSERT_OK_OR_GOTO(status, kmemsysSetupCoherentCpuLink(pGpu, pKernelMemorySystem, NV_FALSE), fail);
   208	
   209	        if (gpuIsSelfHosted(pGpu) && pGpu->getProperty(pGpu, PDB_PROP_GPU_COHERENT_CPU_MAPPING))
   210	        {
   211	            //Disable BAR1 only for Hopper as Blackwell+ supports simultaneous BAR1 access to FB.
   212	            if (IsHOPPER(pGpu))
   213	            {
   214	                pKernelBus->bBar1Disabled = NV_TRUE;
   215	            }
   216	            // In self-hosted systems Disable BAR2 when C2C is up.
   217	            pKernelBus->bCpuVisibleBar2Disabled = NV_TRUE;
   218	        }
   219	    }
   220	
   221	    {
   222	        KernelGmmu   *pKernelGmmu   = GPU_GET_KERNEL_GMMU(pGpu);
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
   267	}
   268	
   269	NV_STATUS
   270	kmemsysStatePostLoad_IMPL
   271	(
   272	    OBJGPU *pGpu,
   273	    KernelMemorySystem *pKernelMemorySystem,
   274	    NvU32 flags
   275	)
   276	{
   277	    if (IS_SILICON(pGpu) &&
   278	        osNumaOnliningEnabled(pGpu->pOsGpuInfo))
   279	    {
   280	        NV_ASSERT_OR_RETURN(pGpu->getProperty(pGpu, PDB_PROP_GPU_ATS_SUPPORTED),
   281	                            NV_ERR_INVALID_STATE);
   282	    }
   283	
   284	    //
   285	    // VBIOS programs the peer ATS range register in Nvswitch case.
   286	    //
   287	    // For the SRIOV vGPU, the Guest RM chooses the peer id. Programming
   288	    // by default on the host could potentially create a wrong peer id
   289	    // being set as host has differnt understanding of the peer value
   290	    // than the guest. So skip for vGPU host.
   291	    //
   292	
   293	    if (IS_SILICON(pGpu) && !hypervisorIsVgxHyper() &&
   294	        pGpu->getProperty(pGpu, PDB_PROP_GPU_ATS_SUPPORTED) &&
   295	        GPU_GET_KERNEL_NVLINK(pGpu) != NULL &&
   296	        !GPU_IS_NVSWITCH_DETECTED(pGpu))
   297	    {
   298	        NV_STATUS status = kmemsysSetupAllAtsPeers_HAL(pGpu, pKernelMemorySystem);
   299	
   300	        if (status != NV_OK)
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
    81	kmemsysInitFlushSysmemBuffer_GA100
    82	(
    83	    OBJGPU             *pGpu,
    84	    KernelMemorySystem *pKernelMemorySystem
    85	)
    86	{
    87	    NV_STATUS status;
    88	
    89	    //
    90	    // In case of suspend/resume, the buffer might be already allocated, but
    91	    // the HW still needs to be programmed below.
    92	    //
    93	    if (pKernelMemorySystem->pSysmemFlushBufferMemDesc == NULL)
    94	    {
    95	        NvU64 flags = MEMDESC_FLAGS_NONE;
    96	
    97	            flags |= MEMDESC_FLAGS_ALLOC_IN_UNPROTECTED_MEMORY;
    98	        //
    99	        // Sysmem flush buffer
   100	        // The sysmembar flush does a zero byte read of sysmem if there was a
   101	        // sysmem write since the last flush. The actual memory does have
   102	        // to be valid and allocated at all times because an actual read may
   103	        // be issued.
   104	        //
   105	        status = memdescCreate(&pKernelMemorySystem->pSysmemFlushBufferMemDesc,
   106	                               pGpu, RM_PAGE_SIZE,
   107	                               1 << kmemsysGetFlushSysmemBufferAddrShift_HAL(pGpu, pKernelMemorySystem),
   108	                               NV_TRUE,
   109	                               ADDR_SYSMEM,
   110	                               NV_MEMORY_UNCACHED,
   111	                               flags);
   112	        if (status != NV_OK)
   113	            return status;
   114	
   115	        memdescTagAlloc(status, NV_FB_ALLOC_RM_INTERNAL_OWNER_UNNAMED_TAG_139, 
   116	                        pKernelMemorySystem->pSysmemFlushBufferMemDesc);
   117	
   118	        if (status != NV_OK)
   119	        {
   120	            NV_PRINTF(LEVEL_ERROR,
   121	                      "Could not allocate sysmem flush buffer: %x\n", status);
   122	            DBG_BREAKPOINT();
   123	            return status;
   124	        }
   125	
   126	        pKernelMemorySystem->sysmemFlushBuffer = memdescGetPhysAddr(pKernelMemorySystem->pSysmemFlushBufferMemDesc, AT_GPU, 0);
   127	    }
   128	
   129	    kmemsysProgramSysmemFlushBuffer_HAL(pGpu, pKernelMemorySystem);
   130	    return NV_OK;
   131	}
   132	
   133	/*!
   134	 * @brief Validate the sysmemFlushBuffer val and assert
   135	 *
   136	 * @param[in] pGpu                OBJGPU pointer
   137	 * @param[in[ pKernelMemorySystem KernelMemorySystem pointer
   138	 *
   139	 * @returns NV_STATUS - NV_OK if sysmemFlushBuffer is valid otherwise NV_ERR_INVALID_STATE
   140	 */
   141	NV_STATUS
   142	kmemsysAssertSysmemFlushBufferValid_GA100
   478	        ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003f9UL) )) /* ChipHal: GB100 | GB102 | GB10B | GB110 | GB112 | GB202 | GB203 | GB205 | GB206 | GB207 | GB20B | GB20C */ 
   479	    {
   480	        pThis->__kmemsysDestroyHshub0Aperture__ = &kmemsysDestroyHshub0Aperture_GB100;
   481	    }
   482	    // default
   483	    else
   484	    {
   485	        pThis->__kmemsysDestroyHshub0Aperture__ = &kmemsysDestroyHshub0Aperture_d44104;
   486	    }
   487	
   488	    // kmemsysInitFlushSysmemBuffer -- halified (4 hals) body
   489	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
   490	    {
   491	        pThis->__kmemsysInitFlushSysmemBuffer__ = &kmemsysInitFlushSysmemBuffer_ac1694;
   492	    }
   493	    else
   494	    {
   495	        if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
   496	        {
   497	            pThis->__kmemsysInitFlushSysmemBuffer__ = &kmemsysInitFlushSysmemBuffer_ac1694;
   498	        }
   499	        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003e0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 */ 
   500	        {
   501	            pThis->__kmemsysInitFlushSysmemBuffer__ = &kmemsysInitFlushSysmemBuffer_GM107;
   502	        }
   503	        else
   504	        {
   505	            pThis->__kmemsysInitFlushSysmemBuffer__ = &kmemsysInitFlushSysmemBuffer_GA100;
   506	        }
   507	    }
   508	
   509	    // kmemsysProgramSysmemFlushBuffer -- halified (7 hals) body
   510	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
   511	    {
   512	        pThis->__kmemsysProgramSysmemFlushBuffer__ = &kmemsysProgramSysmemFlushBuffer_d44104;
   513	    }
   514	    else
   515	    {
   516	        if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x04000000UL) )) /* ChipHal: GH100 */ 
   517	        {
   518	            pThis->__kmemsysProgramSysmemFlushBuffer__ = &kmemsysProgramSysmemFlushBuffer_GH100;
   519	        }
   520	        else if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
   521	        {
   522	            pThis->__kmemsysProgramSysmemFlushBuffer__ = &kmemsysProgramSysmemFlushBuffer_d44104;
   523	        }
   524	        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003e0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 */ 
   525	        {
   526	            pThis->__kmemsysProgramSysmemFlushBuffer__ = &kmemsysProgramSysmemFlushBuffer_GM107;
   527	        }
   528	        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x01f0fc00UL) )) /* ChipHal: GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 */ 
   529	        {
   530	            pThis->__kmemsysProgramSysmemFlushBuffer__ = &kmemsysProgramSysmemFlushBuffer_GA100;
   531	        }
   532	        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
   533	                 ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
   534	        {
   535	            pThis->__kmemsysProgramSysmemFlushBuffer__ = &kmemsysProgramSysmemFlushBuffer_GB100;
   536	        }
   537	        else
   538	        {
   539	            pThis->__kmemsysProgramSysmemFlushBuffer__ = &kmemsysProgramSysmemFlushBuffer_GB10B;
   540	        }
   541	    }
   542	
   543	    // kmemsysGetFlushSysmemBufferAddrShift -- halified (5 hals) body
   544	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
   545	    {
   546	        pThis->__kmemsysGetFlushSysmemBufferAddrShift__ = &kmemsysGetFlushSysmemBufferAddrShift_b2b553;
   547	    }
   548	    else
   549	    {
   550	        if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
   551	        {
   552	            pThis->__kmemsysGetFlushSysmemBufferAddrShift__ = &kmemsysGetFlushSysmemBufferAddrShift_b2b553;
   553	        }
   554	        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
   555	                 ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
   556	        {
   557	            pThis->__kmemsysGetFlushSysmemBufferAddrShift__ = &kmemsysGetFlushSysmemBufferAddrShift_GB100;
   558	        }
   559	        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x05f0ffe0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 | GH100 */ 
   560	        {
   561	            pThis->__kmemsysGetFlushSysmemBufferAddrShift__ = &kmemsysGetFlushSysmemBufferAddrShift_GM107;
   562	        }
   563	        else
   564	        {
   565	            pThis->__kmemsysGetFlushSysmemBufferAddrShift__ = &kmemsysGetFlushSysmemBufferAddrShift_GB10B;
   566	        }
   567	    }
   568	
   569	    // kmemsysIsPagePLCable -- halified (4 hals) body
   570	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
   571	    {
   572	        pThis->__kmemsysIsPagePLCable__ = &kmemsysIsPagePLCable_e661f0;
   454	    NV_ASSERT_FAILED_PRECOMP("KernelMemorySystem was disabled!");
   455	    return NV_ERR_NOT_SUPPORTED;
   456	}
   457	#else // __nvoc_kern_mem_sys_h_disabled
   458	#define kmemsysSendFlushL2AllRamsAndCaches(pGpu, pKernelMemorySystem) kmemsysSendFlushL2AllRamsAndCaches_IMPL(pGpu, pKernelMemorySystem)
   459	#endif // __nvoc_kern_mem_sys_h_disabled
   460	
   461	#ifdef __nvoc_kern_mem_sys_h_disabled
   462	static inline NV_STATUS kmemsysAssertSysmemFlushBufferValid(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem) {
   463	    NV_ASSERT_FAILED_PRECOMP("KernelMemorySystem was disabled!");
   464	    return NV_ERR_NOT_SUPPORTED;
   465	}
   466	#else // __nvoc_kern_mem_sys_h_disabled
   467	#define kmemsysAssertSysmemFlushBufferValid(pGpu, pKernelMemorySystem) kmemsysAssertSysmemFlushBufferValid_ac1694(pGpu, pKernelMemorySystem)
   468	#endif // __nvoc_kern_mem_sys_h_disabled
   469	
   470	#ifdef __nvoc_kern_mem_sys_h_disabled
   471	static inline NV_STATUS kmemsysInitStaticConfig(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem, MEMORY_SYSTEM_STATIC_CONFIG *pConfig) {
   472	    NV_ASSERT_FAILED_PRECOMP("KernelMemorySystem was disabled!");
   473	    return NV_ERR_NOT_SUPPORTED;
  1018	NV_STATUS kmemsysAssertSysmemFlushBufferValid_GH100(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem);
  1019	
  1020	NV_STATUS kmemsysAssertSysmemFlushBufferValid_GM107(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem);
  1021	
  1022	NV_STATUS kmemsysAssertSysmemFlushBufferValid_GA100(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem);
  1023	
  1024	NV_STATUS kmemsysAssertSysmemFlushBufferValid_GB100(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem);
  1025	
  1026	NV_STATUS kmemsysAssertSysmemFlushBufferValid_GB10B(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem);
  1027	
  1028	NvU32 kmemsysGetFlushSysmemBufferAddrShift_GB100(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem);
  1029	

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1410,1492p;3054,3127p'; grep -nE 'R595_LIVE_SESSION_ENABLED|R595_DUMP_MAX|fn write32|install_r595_session' src/nvidia/kernel/gsp_bringup.rs; nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '380,420p'; grep -nEi 'statq|elem|print|result|dump' reports/blackwell-gb202-r595-attempt-3-serial.log | tail -55" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
  1473	        if self.active && !self.engine.r595.ws.is_null() && !self.pci.is_null() {
  1474	            self.teardown_r595();
  1475	            return;
  1476	        }
  1477	        if self.active && !self.pci.is_null() && !self.workspace.is_null() {
  1478	            let queue = match (
  1479	                self.dma.as_mut(),
  1480	                self.cmdq_dma.as_ref(),
  1481	                self.msgq_dma.as_ref(),
  1482	            ) {
  1483	                (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
  1484	                    dma,
  1485	                    cmdq,
  1486	                    msgq,
  1487	                }),
  1488	                _ => None,
  1489	            };
  1490	            let mut host = GspPciHost {
  1491	                pci: self.pci,
  1492	                reg_save_area: [0; 8],
  3054	            // The register lock was not available: clock boost was left enabled.
  3055	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  3056	        }
  3057	    }
  3058	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  3059	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  3060	    let _ = touched;
  3061	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  3062	        cot_sent,
  3063	        halted,
  3064	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  3065	        cot_sent && !halted && stop_gsp_engine(lease, family),
  3066	    );
  3067	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  3068	        // A failed boot does not leave bus mastering on (Codex round 17): nothing may
  3069	        // address the buffers about to be freed. A failed clear is noted.
  3070	        if res.is_err() && unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3071	            // Mastering could not be confirmed off: never free what the device might still
  3072	            // address. Keep everything owned and require a reset (Codex round 18).
  3073	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3074	            park_r595(gpu_id, ws, dma, true);
  3075	            return Err(res.err().unwrap_or(-5));
  3076	        }
  3077	        // The flush page is about to be freed: point the FB hub back at what it held.
  3078	        if let Some(prev) = flush_prev {
  3079	            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
  3080	                let mut host = R595Host {
  3081	                    regs: &mut guard,
  3082	                    reg_save_area: [0; 8],
  3083	                };
  3084	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_restore_sysmem_flush(&mut host, prev).ok()
  3085	            });
  3086	            if restored.is_none() {
  3087	                // The register may still name the page: keep it (and everything) owned.
  3088	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  3089	                park_r595(gpu_id, ws, dma, true);
  3090	                return Err(res.err().unwrap_or(-5));
  3091	            }
  3092	        }
  3093	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  3094	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  3095	        if !retire_r595(gpu_id, pci, ws, dma) {
  3096	            return Err(res.err().unwrap_or(-5));
  3097	        }
  3098	    } else {
  3099	        // The COT may have been published and the halt is unconfirmed: contain (no new
  3100	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  3101	        // BME clear is noted; the memory stays owned either way.
  3102	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3103	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3104	        }
  3105	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  3106	        park_r595(gpu_id, ws, dma, true);
  3107	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  3108	        return Err(res.err().unwrap_or(-5));
  3109	    }
  3110	    match res {
  3111	        // Without a live R595 session the boot was torn down again.
  3112	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  3113	        other => other,
  3114	    }
  3115	}
  3116	
  3117	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  3118	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
  3119	/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
  3120	/// at boot entry under the R595 boot claim.
  3121	#[inline(never)]
  3122	fn install_r595_session(
  3123	    gpu_id: u32,
  3124	    pci: *mut c_void,
  3125	    family: ArchFamily,
  3126	    ws: HeapWorkspace,
  3127	    dma: LinuxDma,
712:    fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
802:    fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
2149:    fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
2332:const R595_LIVE_SESSION_ENABLED: bool = false;
2506:const R595_DUMP_MAX: usize = 0x2000;
2552:        let used = (u64::from_le_bytes(put).saturating_add(2) * 8).min(R595_DUMP_MAX as u64);
2563:    while off < R595_DUMP_MAX {
2694:    if level >= 9 && R595_LIVE_SESSION_ENABLED {
2973:        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
3029:        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
3112:        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
3122:fn install_r595_session(
3496:        fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
   380	        return;
   381	    mutex_lock(&owner->runtime_lock);
   382	    if (owner->runtime_started) {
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
   413	                 records, bytes);
   414	}
   415	/* Process context. The loader owns the buffer until the matching release. */
   416	int nv_rs_firmware_request(struct nv_rs_pci *pci, const char *name, const u8 **data,
   417	                           size_t *size, void **handle)
   418	{
   419	    const struct firmware *firmware;
   420	    int error;
112:[    0.011912] printk: log buffer data + meta data: 262144 + 1114112 = 1376256 bytes
137:[    0.048134] printk: console [ttyS0] enabled

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && grep -nE 'kgspInitRm_IMPL|_kgspBootGspRm\\(' src/kernel/gpu/gsp/kernel_gsp.c && grep -rnE 'pTaskLogBuffer\\[0\\]|logPut|logBufferPut' src/kernel/gpu | head -55;" in /mnt/6tb/nvdriver
 succeeded in 0ms:
4709:_kgspBootGspRm(OBJGPU *pGpu, KernelGsp *pKernelGsp, GSP_FIRMWARE *pGspFw, GPU_MASK *pGpusLockedMask, NvU8 *pbRetry)
4791:kgspInitRm_IMPL
5014:        // _kgspBootGspRm() will set bRetry to NV_TRUE if an unhandled error
5019:        status = _kgspBootGspRm(pGpu, pKernelGsp, pGspFw, &gpusLockedMask, &bRetry);
5022:        // _kgspBootGspRm() may temporarily release locks to facilitate parallel GSP bootstrap on
5027:        // Note: _kgspBootGspRm() is structured such that gpusLockedMask will always be 0 (no GPU

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && grep -n 'PCIE_FLUSH_SYSMEM_ADDR' "'$(find . -path '"'*/gb10b/dev_fbhub.h') && grep -rn -A8 '#define GPU_FLD_WR_DRF_NUM(' src/nvidia | head -15 && nl -ba src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c | sed -n '75,150p' && grep -rnE 'pLibosInitArgumentsCached|pGspFmcArgumentsCached|pGspArgumentsCached' src/nvidia/src/kernel/gpu/gsp | head -100" in /mnt/6tb/nvdriver
 succeeded in 0ms:
27:#define NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO                                0x008a1d58 /* RW-4R */
28:#define NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO_ADR                                  31:0 /* RWIVF */
29:#define NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO_ADR_INIT                       0x00000000 /* RWI-V */
30:#define NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO_ADR_MASK                       0xffffff00 /* RW--V */
31:#define NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI                                0x008a1d5c /* RW-4R */
32:#define NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI_ADR                                  31:0 /* RWIVF */
33:#define NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI_ADR_INIT                       0x00000000 /* RWI-V */
34:#define NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI_ADR_MASK                       0x000fffff /* RW--V */
src/nvidia/generated/g_gpu_access_nvoc.h:320:#define GPU_FLD_WR_DRF_NUM(g,d,r,f,n) REG_INST_WR32(g,GPU,0,NV##d##r,(REG_INST_RD32(g,GPU,0,NV##d##r)&~(GPU_DRF_MASK(NV##d##r##f)<<GPU_DRF_SHIFT(NV##d##r##f)))|GPU_DRF_NUM(d,r,f,n))
src/nvidia/generated/g_gpu_access_nvoc.h-321-#define GPU_FLD_WR_DRF_NUM_UC(g,d,r,f,n) GPU_REG_WR32_UC(g, NV##d##r,(GPU_REG_RD32(g,NV##d##r)&~(GPU_DRF_MASK(NV##d##r##f)<<GPU_DRF_SHIFT(NV##d##r##f)))|GPU_DRF_NUM(d,r,f,n))
src/nvidia/generated/g_gpu_access_nvoc.h-322-#define GPU_FLD_WR_DRF_DEF(g,d,r,f,c) GPU_REG_WR32(g, NV##d##r,(GPU_REG_RD32(g,NV##d##r)&~(GPU_DRF_MASK(NV##d##r##f)<<GPU_DRF_SHIFT(NV##d##r##f)))|GPU_DRF_DEF(d,r,f,c))
src/nvidia/generated/g_gpu_access_nvoc.h-323-#define GPU_REG_RD_DRF(g,d,r,f)       (((GPU_REG_RD32(g, NV ## d ## r))>>GPU_DRF_SHIFT(NV ## d ## r ## f))&GPU_DRF_MASK(NV ## d ## r ## f))
src/nvidia/generated/g_gpu_access_nvoc.h-324-#define GPU_FLD_TEST_DRF_DEF(g,d,r,f,c) (GPU_REG_RD_DRF(g, d, r, f) == NV##d##r##f##c)
src/nvidia/generated/g_gpu_access_nvoc.h-325-#define GPU_FLD_TEST_DRF_NUM(g,d,r,f,n) (GPU_REG_RD_DRF(g, d, r, f) == n)
src/nvidia/generated/g_gpu_access_nvoc.h-326-#define GPU_FLD_IDX_TEST_DRF_DEF(g,d,r,f,c,i) (GPU_REG_IDX_RD_DRF(g, d, r, i, f) == NV##d##r##f##c)
src/nvidia/generated/g_gpu_access_nvoc.h-327-#define GPU_FLD_2IDX_TEST_DRF_DEF(g,d,r,f,c,i,j) (GPU_REG_2IDX_RD_DRF(g, d, r, i, j, f) == NV##d##r##f##c)
src/nvidia/generated/g_gpu_access_nvoc.h-328-
    75	kmemsysConstructEngine_IMPL
    76	(
    77	    OBJGPU             *pGpu,
    78	    KernelMemorySystem *pKernelMemorySystem,
    79	    ENGDESCRIPTOR       engDesc
    80	)
    81	{
    82	    pKernelMemorySystem->memPartitionNumaInfo = NULL;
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
   146	(
   147	    OBJGPU *pGpu,
   148	    KernelMemorySystem *pKernelMemorySystem
   149	)
   150	{
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:189:    pKernelGsp->pGspFmcArgumentsCached = (GSP_FMC_BOOT_PARAMS *)NvP64_VALUE(pVa);
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:209:    if (pKernelGsp->pGspFmcArgumentsCached != NULL)
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:213:                     (void *)pKernelGsp->pGspFmcArgumentsCached,
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:215:        pKernelGsp->pGspFmcArgumentsCached = NULL;
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:426:    NV_ASSERT_OR_RETURN(pKernelGsp->pGspFmcArgumentsCached != NULL, NV_ERR_INVALID_STATE);
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:428:    GSP_FMC_BOOT_PARAMS *pGspFmcBootParams = pKernelGsp->pGspFmcArgumentsCached;
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:169:    pKernelGsp->pLibosInitArgumentsCached = (LibosMemoryRegionInitArgument *)NvP64_VALUE(pVa);
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:172:    portMemSet(pKernelGsp->pLibosInitArgumentsCached, 0, LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX);
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:196:    pKernelGsp->pGspArgumentsCached = (GSP_ARGUMENTS_CACHED *)NvP64_VALUE(pVa);
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:199:    portMemSet(pKernelGsp->pGspArgumentsCached, 0, sizeof(*pKernelGsp->pGspArgumentsCached));
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:258:    if (pKernelGsp->pLibosInitArgumentsCached != NULL)
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:262:                     (void *)pKernelGsp->pLibosInitArgumentsCached,
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:264:        pKernelGsp->pLibosInitArgumentsCached = NULL;
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:275:    if (pKernelGsp->pGspArgumentsCached != NULL)
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:279:                     (void *)pKernelGsp->pGspArgumentsCached,
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:281:        pKernelGsp->pGspArgumentsCached = NULL;
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5338:    GSP_ARGUMENTS_CACHED *pGspArgs = pKernelGsp->pGspArgumentsCached;
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:6021:    LibosMemoryRegionInitArgument *pLibosInitArgs = pKernelGsp->pLibosInitArgumentsCached;

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && nl -ba src/kernel/gpu/gsp/kernel_gsp.c | sed -n '4709,5020p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  4709	_kgspBootGspRm(OBJGPU *pGpu, KernelGsp *pKernelGsp, GSP_FIRMWARE *pGspFw, GPU_MASK *pGpusLockedMask, NvU8 *pbRetry)
  4710	{
  4711	    NV_STATUS status;
  4712	    NvBool bEccDisabled = !kmemsysCheckReadoutEccEnablement(pGpu, GPU_GET_KERNEL_MEMORY_SYSTEM(pGpu));
  4713	
  4714	    NV_ASSERT_OR_RETURN(pbRetry != NULL, NV_ERR_INVALID_ARGUMENT);
  4715	    *pbRetry = NV_FALSE;
  4716	
  4717	    // Fail early if WPR2 is up
  4718	    if (kgspIsWpr2Up_HAL(pGpu, pKernelGsp) &&
  4719	        (!pGpu->getProperty(pGpu, PDB_PROP_GPU_PREINITIALIZED_WPR_REGION)))
  4720	    {
  4721	        NV_PRINTF(LEVEL_ERROR, "unexpected WPR2 already up, cannot proceed with booting GSP\n");
  4722	        NV_PRINTF(LEVEL_ERROR, "(the GPU is likely in a bad state and may need to be reset)\n");
  4723	        return NV_ERR_INVALID_STATE;
  4724	    }
  4725	
  4726	    // Populate WPR meta structure (requires knowing FB size on dGPU, which depends on GFW_BOOT)
  4727	    NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, kgspPopulateWprMeta_HAL(pGpu, pKernelGsp, pGspFw));
  4728	
  4729	    {
  4730	        // If the new FB layout requires a scrubber ucode to scrub additional space, prepare it now
  4731	        NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, _kgspPrepareScrubberImageIfNeeded(pGpu, pKernelGsp));
  4732	    }
  4733	
  4734	    // Setup arguments for bootstrapping GSP
  4735	    NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, kgspPrepareForBootstrap_HAL(pGpu, pKernelGsp, KGSP_BOOT_MODE_NORMAL));
  4736	
  4737	    // Release the API lock if relaxed locking for parallel init is enabled
  4738	    NvBool bRelaxedLocking = _kgspShouldRelaxGspInitLocking(pGpu);
  4739	    if (bRelaxedLocking)
  4740	        rmapiLockRelease();
  4741	
  4742	    if ((pKernelGsp->bootAttempts > 0) && bEccDisabled)
  4743	    {
  4744	        NvU32 bScanWprEndMargin;
  4745	        if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_SCAN_WPR_END_MARGIN, &bScanWprEndMargin) != NV_OK)
  4746	            bScanWprEndMargin = NV_REG_STR_RM_GSP_SCAN_WPR_END_MARGIN_DEFAULT;
  4747	
  4748	        if (bScanWprEndMargin)
  4749	            pKernelGsp->pWprMeta->flags |= GSP_FW_FLAGS_SCAN_RECOVERY_MARGIN;
  4750	    }
  4751	
  4752	    // Proceed with GSP boot
  4753	    status = kgspBootstrap_HAL(pGpu, pKernelGsp, KGSP_BOOT_MODE_NORMAL);
  4754	
  4755	    if (status != NV_OK && !pGpu->pGpuArch->bGpuArchIsZeroFb)
  4756	    {
  4757	        // Increment the bootAttempt counter only on failure to boot GSP
  4758	        pKernelGsp->bootAttempts++;
  4759	        if (gpuCheckEccCounts_HAL(pGpu) || bEccDisabled)
  4760	        {
  4761	            *pbRetry = NV_TRUE;
  4762	
  4763	            // Persistently track next attempt so that subsequent boots can pick up where it left off.
  4764	            if (bEccDisabled)
  4765	                osWriteRegistryDword(pGpu, NV_REG_STR_RM_GSP_BOOT_INITIAL_SHIFT, pKernelGsp->bootAttempts);
  4766	        }
  4767	    }
  4768	
  4769	    //
  4770	    // The caller will check that both the API lock and the GPU lock will be held upon return from
  4771	    // this function, regardless of whether GSP bootstrap succeeded.
  4772	    //
  4773	    if (bRelaxedLocking)
  4774	        NV_CHECK_OK_OR_RETURN(LEVEL_ERROR,
  4775	                              _kgspBootReacquireLocks(pGpu, pKernelGsp, pGpusLockedMask));
  4776	
  4777	    return status;
  4778	}
  4779	
  4780	/*!
  4781	 * Initialize GSP-RM
  4782	 *
  4783	 * @param[in]      pGpu          GPU object pointer
  4784	 * @param[in]      pKernelGsp    KernelGsp object pointer
  4785	 * @param[in]      pGspFw        GSP firmware structure pointer
  4786	 *
  4787	 * @return NV_OK if GSP fw RM offload successfully initialized.
  4788	 *         Appropriate NV_ERR_xxx value otherwise.
  4789	 */
  4790	NV_STATUS
  4791	kgspInitRm_IMPL
  4792	(
  4793	    OBJGPU       *pGpu,
  4794	    KernelGsp    *pKernelGsp,
  4795	    GSP_FIRMWARE *pGspFw
  4796	)
  4797	{
  4798	    NV_STATUS  status = NV_OK;
  4799	    OBJTMR    *pTmr = GPU_GET_TIMER(pGpu);
  4800	    GPU_MASK   gpusLockedMask = 0;
  4801	    KernelFsp *pKernelFsp = GPU_GET_KERNEL_FSP(pGpu);
  4802	
  4803	    if (!IS_GSP_CLIENT(pGpu))
  4804	        return NV_OK;
  4805	
  4806	    if ((pGspFw == NULL) || (pGspFw->pBuf == NULL) || (pGspFw->size == 0))
  4807	    {
  4808	        NV_PRINTF(LEVEL_ERROR, "need firmware to initialize GSP\n");
  4809	        return NV_ERR_INVALID_ARGUMENT;
  4810	    }
  4811	
  4812	    pKernelGsp->bInInit = NV_TRUE;
  4813	
  4814	    // Need to hold the GPU instance lock in order to write to the RPC queue
  4815	    NV_ASSERT_OK_OR_GOTO(status,
  4816	        rmGpuGroupLockAcquire(pGpu->gpuInstance, GPU_LOCK_GRP_SUBDEVICE,
  4817	                              GPUS_LOCK_FLAGS_NONE, RM_LOCK_MODULES_INIT, &gpusLockedMask),
  4818	        done);
  4819	
  4820	    /*
  4821	     * For GSP-RM boot, we must trigger FRTS (if it exists for the chip)
  4822	     * before loading GSP-RM so that FRTS data and GSP-RM code/data/heap can coexist
  4823	     * in WPR2. FRTS is triggered by running a VBIOS-provided ucode called FWSEC.
  4824	     *
  4825	     * Here, we extract a VBIOS image from ROM, and parse it for FWSEC.
  4826	     */
  4827	    if (pKernelGsp->pFwsecUcode == NULL)
  4828	    {
  4829	        KernelGspVbiosImg *pVbiosImg = NULL;
  4830	
  4831	        // Start VBIOS version string as "unknown"
  4832	        portStringCopy(pKernelGsp->vbiosVersionStr, sizeof(pKernelGsp->vbiosVersionStr), "unknown", sizeof("unknown"));
  4833	
  4834	        // Try and extract a VBIOS image.
  4835	        status = kgspExtractVbiosFromRom_HAL(pGpu, pKernelGsp, &pVbiosImg);
  4836	
  4837	        if (status == NV_OK)
  4838	        {
  4839	            NvU64 vbiosVersionCombined = 0;
  4840	
  4841	            // Got a VBIOS image, now parse it for FWSEC.
  4842	            status = kgspParseFwsecUcodeFromVbiosImg(pGpu, pKernelGsp, pVbiosImg,
  4843	                                                     &pKernelGsp->pFwsecUcode, &vbiosVersionCombined);
  4844	            kgspFreeVbiosImg(pVbiosImg);
  4845	
  4846	            if (vbiosVersionCombined > 0)
  4847	            {
  4848	                _kgspVbiosVersionToStr(vbiosVersionCombined, pKernelGsp->vbiosVersionStr, sizeof(pKernelGsp->vbiosVersionStr));
  4849	            }
  4850	
  4851	            if (status != NV_OK)
  4852	            {
  4853	                NV_PRINTF(LEVEL_ERROR, "failed to parse FWSEC ucode from VBIOS image (VBIOS version %s): 0x%x\n",
  4854	                          pKernelGsp->vbiosVersionStr, status);
  4855	                goto done;
  4856	            }
  4857	
  4858	            NV_PRINTF(LEVEL_INFO, "parsed VBIOS version %s\n", pKernelGsp->vbiosVersionStr);
  4859	        }
  4860	        else if (status == NV_ERR_NOT_SUPPORTED)
  4861	        {
  4862	            // Extracting VBIOS image from ROM is not supported.
  4863	            status = NV_OK;
  4864	        }
  4865	        else
  4866	        {
  4867	            NV_PRINTF(LEVEL_ERROR, "failed to extract VBIOS image from ROM: 0x%x\n",
  4868	                        status);
  4869	            goto done;
  4870	        }
  4871	
  4872	    }
  4873	
  4874	    /*
  4875	     * We use a set of Booter ucodes to boot GSP-RM as well as manage its lifecycle.
  4876	     *
  4877	     * Booter Load loads, verifies, and boots GSP-RM in WPR2.
  4878	     * Booter Unload tears down WPR2 for driver unload.
  4879	     *
  4880	     * Here we prepare the Booter ucode images in SYSMEM so they may be loaded onto
  4881	     * SEC2 (Load / Unload) and NVDEC0 (Unload).
  4882	     */
  4883	    if (pKernelGsp->bPartitionedFmc)
  4884	    {
  4885	        //
  4886	        // The secure boot ucode is included in the partitioned FMC, no need for
  4887	        // separate Booter ucodes.
  4888	        //
  4889	    }
  4890	    else
  4891	    {
  4892	        if (pKernelGsp->pBooterLoadUcode == NULL)
  4893	        {
  4894	            status = kgspAllocateBooterLoadUcodeImage(pGpu, pKernelGsp,
  4895	                                                      &pKernelGsp->pBooterLoadUcode);
  4896	            if (status != NV_OK)
  4897	            {
  4898	                NV_PRINTF(LEVEL_ERROR, "failed to allocate Booter Load ucode: 0x%x\n", status);
  4899	                goto done;
  4900	            }
  4901	        }
  4902	
  4903	        if (pKernelGsp->pBooterUnloadUcode == NULL)
  4904	        {
  4905	            status = kgspAllocateBooterUnloadUcodeImage(pGpu, pKernelGsp,
  4906	                                                        &pKernelGsp->pBooterUnloadUcode);
  4907	            if (status != NV_OK)
  4908	            {
  4909	                NV_PRINTF(LEVEL_ERROR, "failed to allocate Booter Unload ucode: 0x%x\n", status);
  4910	                goto done;
  4911	            }
  4912	        }
  4913	    }
  4914	
  4915	    // Prepare boot binary image.
  4916	    status = kgspPrepareBootBinaryImage(pGpu, pKernelGsp);
  4917	    if (status != NV_OK)
  4918	    {
  4919	        NV_PRINTF(LEVEL_ERROR, "Error preparing boot binary image\n");
  4920	        goto done;
  4921	    }
  4922	
  4923	    // Prepare GSP-RM image.
  4924	    status = _kgspPrepareGspRmBinaryImage(pGpu, pKernelGsp, pGspFw);
  4925	    if (status != NV_OK)
  4926	    {
  4927	        NV_PRINTF(LEVEL_ERROR, "Error preparing GSP-RM image\n");
  4928	        goto done;
  4929	    }
  4930	
  4931	    // Init logging memory used by GSP
  4932	    status = _kgspInitLibosLoggingStructures(pGpu, pKernelGsp);
  4933	    if (status != NV_OK)
  4934	    {
  4935	        NV_PRINTF(LEVEL_ERROR, "init libos logging structures failed: 0x%x\n", status);
  4936	        goto done;
  4937	    }
  4938	
  4939	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, _kgspInitLibosLogDecoder(pGpu, pKernelGsp, pGspFw), done);
  4940	
  4941	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, nvlogRegisterFlushCb(kgspNvlogFlushCb, pKernelGsp), done);
  4942	
  4943	    // Reset thread state timeout and wait for GFW_BOOT OK status
  4944	    threadStateResetTimeout(pGpu);
  4945	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, kgspWaitForGfwBootOk_HAL(pGpu, pKernelGsp), done);
  4946	
  4947	    //
  4948	    // Set the GPU time to the wall-clock time after GFW boot is complete
  4949	    // (to avoid PLM collisions) but before loading GSP-RM ucode (which
  4950	    // consumes the updated GPU time).
  4951	    //
  4952	    tmrSetCurrentTime_HAL(pGpu, pTmr);
  4953	
  4954	    libosLogUpdateTimerDelta(&pKernelGsp->logDecode, pTmr->sysTimerOffsetNs);
  4955	
  4956	    // Check if FSP has clock boost capability
  4957	    if (pKernelFsp != NULL)
  4958	    {
  4959	        kfspCheckForClockBoostCapability_HAL(pGpu, pKernelFsp);
  4960	    }
  4961	
  4962	    // Allocate rm dump buffer
  4963	    NV_CHECK_OK(status, LEVEL_ERROR, kgspAllocRmStateMonitorBuffer(pGpu, pKernelGsp));
  4964	
  4965	    // Initialize libos init args list
  4966	    kgspSetupLibosInitArgs(pGpu, pKernelGsp);
  4967	
  4968	    // Fill in the GSP-RM message queue init parameters
  4969	    kgspPopulateGspRmInitArgs(pGpu, pKernelGsp, NULL);
  4970	
  4971	    // The init calls are to be send right after gsp boots, which may not have rmapi lock due to
  4972	    // parallel GSP bootstrapping. The data of the init calls require global data structure
  4973	    // so the preparation of the data is done here while still having rmapi lock
  4974	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, _kgspPrepareRegistry(pGpu, pKernelGsp), done);
  4975	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, _kgspPrepareSystemInfo(pGpu, pKernelGsp), done);
  4976	
  4977	    //
  4978	    // Bring up ucode with RM offload task.
  4979	    // If an ECC error occurs which results in the failure of the bootstrap, try again.
  4980	    // Subsequent attempts will shift the GSP region in an attempt to avoid the
  4981	    // unstable memory.
  4982	    //
  4983	    NvU32 maxGspBootAttempts;
  4984	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_BOOT_RETRY_ATTEMPTS, &maxGspBootAttempts) != NV_OK)
  4985	    {
  4986	        maxGspBootAttempts = NV_REG_STR_RM_GSP_BOOT_RETRY_ATTEMPTS_DEFAULT;
  4987	
  4988	    }
  4989	
  4990	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_BOOT_INITIAL_SHIFT, &pKernelGsp->bootAttempts) != NV_OK)
  4991	    {
  4992	        pKernelGsp->bootAttempts = NV_REG_STR_RM_GSP_BOOT_INITIAL_SHIFT_DEFAULT;
  4993	    }
  4994	    else if (pKernelGsp->bootAttempts >= maxGspBootAttempts)
  4995	    {
  4996	        NV_PRINTF(LEVEL_ERROR, "Initial shift, %u, is larger than max allowed [0, %u]. Modulo applied\n",
  4997	                  pKernelGsp->bootAttempts, maxGspBootAttempts - 1);
  4998	        pKernelGsp->bootAttempts = pKernelGsp->bootAttempts % maxGspBootAttempts;
  4999	    }
  5000	
  5001	    NvBool bRetry = NV_FALSE;
  5002	    do
  5003	    {
  5004	        // Reset the thread state timeout after failed attempts to prevent premature timeouts.
  5005	        if (status != NV_OK)
  5006	            threadStateResetTimeout(pGpu);
  5007	
  5008	        if (pKernelGsp->bootAttempts > 0)
  5009	        {
  5010	            NV_PRINTF(LEVEL_WARNING, "GSP-RM boot attempt #%u of %u\n", pKernelGsp->bootAttempts, maxGspBootAttempts);
  5011	        }
  5012	
  5013	        //
  5014	        // _kgspBootGspRm() will set bRetry to NV_TRUE if an unhandled error
  5015	        // results in a failed GSP boot attempt and we are permitted to retry.
  5016	        // Depending on where and when the error occurred, subsequent boot
  5017	        // attempts may fail.
  5018	        //
  5019	        status = _kgspBootGspRm(pGpu, pKernelGsp, pGspFw, &gpusLockedMask, &bRetry);
  5020	

exec
/bin/bash -lc "grep -nEi 'statq|entry_size|elem_size|msg_size|element.*size|page_size' src/nvidia/src/gpu/gsp_msgq.rs | head -120; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2130,2222p;2227,2273p'; grep -rnE 'nv_rs_pci_(write32|write)|writel\\(' kernel-open/nvidia/pci_adapter.c | head -35; ls tools/blackwell; grep -niE '4753|dead0001' reports/blackwell-gb202-r595-attempt-3-serial.log | tail -40" in /mnt/6tb/nvdriver
 succeeded in 0ms:
16://! and GSP-RM's status queue at `statq_offset()`.
20:    MsgqTxHeader, MSGQ_FLAGS_SWAP_RX, MSGQ_TX_HEADER_BYTES, MSGQ_VERSION, QUEUE_ELEMENT_HDR_SIZE,
21:    QUEUE_ELEMENT_SIZE_MAX, QUEUE_ELEMENT_SIZE_MIN,
37:const MSGQ_MSG_SIZE_MIN: u32 = 16;
92:        msg_size: f(2)?,
114:            msg_size: 0,
221:        msg_size: u32,
232:        let tx = MsgqTxHeader::create(size, msg_size, hdr_align, entry_align, flags).ok_or(-1)?;
266:        msg_size: u32,
271:        if msg_size < MSGQ_MSG_SIZE_MIN {
274:        if msg_size > size {
278:        if (size as u64) < rx.entry_off as u64 + msg_size as u64 {
284:        if rx.msg_size != msg_size {
294:            || rx.msg_count != (size - rx.entry_off) / msg_size
368:        Some(self.our_tx + tx.entry_off as usize + (wp * tx.msg_size) as usize)
430:        Some(self.their_tx + rx.entry_off as usize + (rp * rx.msg_size) as usize)
464:const ELEM_RPC_LENGTH: usize = QUEUE_ELEMENT_HDR_SIZE as usize + 8;
466:const ELEM_MIN_LEN: usize = QUEUE_ELEMENT_HDR_SIZE as usize + 0x20;
467:const PAGE: usize = QUEUE_ELEMENT_SIZE_MIN as usize;
468:/// Work buffer every send/receive needs (`queueElementSizeMax`).
469:pub const ELEMENT_BUF_BYTES: usize = QUEUE_ELEMENT_SIZE_MAX as usize;
571:        let msg_len = QUEUE_ELEMENT_HDR_SIZE as usize + rpc_len;
641:                    let need = (QUEUE_ELEMENT_HDR_SIZE + rpc_len).div_ceil(PAGE as u64);
644:                        || n_elements as usize * PAGE > ELEMENT_BUF_BYTES
657:                let len = QUEUE_ELEMENT_HDR_SIZE as usize
682:                QUEUE_ELEMENT_HDR_SIZE as usize + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
696:            let f = rd32(elem, QUEUE_ELEMENT_HDR_SIZE as usize + 12).unwrap_or(0);
  2130	            None => {
  2131	                for b in self.pages.iter().flatten() {
  2132	                    let _ = self.dma.flush_backing(&b.backing);
  2133	                }
  2134	            }
  2135	        }
  2136	    }
  2137	}
  2138	
  2139	/// Register host for the R595 boot: no ring-copy hooks, the queues live in shared memory.
  2140	struct R595Host<'a> {
  2141	    regs: &'a mut LockedGpuRegisters,
  2142	    reg_save_area: [u32; 8],
  2143	}
  2144	
  2145	impl RegisterIo for R595Host<'_> {
  2146	    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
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
  2227	    ws: &mut GspWorkspace,
  2228	    dma: &mut LinuxDma,
  2229	    fw_family: GspFirmwareChipFamily,
  2230	    layout: &SharedQueueLayout,
  2231	) -> Result<(), i32> {
  2232	    let v = LibosVersion::for_family(fw_family).ok_or(-95)?;
  2233	    ws.r595_wpr = Some(DmaBuffer::allocate(dma, GSP_WPR_META_DMA_BYTES)?);
  2234	    if layout.total_bytes() != (R595_QUEUE_PAGES as u64) * 0x1000 {
  2235	        return Err(-22);
  2236	    }
  2237	    // Contiguous first; under DMA32 pressure fall back to single pages, as stock does.
  2238	    match DmaBuffer::allocate(dma, layout.total_bytes()) {
  2239	        Ok(b) => ws.r595_queue = Some(b),
  2240	        Err(_) => {
  2241	            for i in 0..R595_QUEUE_PAGES {
  2242	                ws.r595_queue_pages[i] = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2243	            }
  2244	        }
  2245	    }
  2246	    ws.r595_libos = Some(DmaBuffer::allocate(dma, LIBOS_INIT_ARGS_BYTES as u64)?);
  2247	    ws.r595_rmargs = Some(DmaBuffer::allocate(
  2248	        dma,
  2249	        nv_rs_core::gpu::gsp_boot_args::RMARGS_BYTES,
  2250	    )?);
  2251	    ws.r595_addrs.logs = [0; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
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
351:    else if (write) writel(*value, p->bar0 + offset);
398:    else if (write) writel(*value, p->bar2 + offset);
468:    else if (write) writel(*value, p->bar1 + offset);
485:int nv_rs_pci_write32(struct nv_rs_pci *p, u64 offset, u32 value)
504:    if (write) writel(*value, p->bar0 + offset);
510:int nv_rs_pci_write32_irq(struct nv_rs_pci *p, u64 offset, u32 value)
__pycache__
build.sh
build_gb202_initramfs.sh
build_gb202_oracle_initramfs.sh
compare.py
decode_r595_notes.py
gpu_busy.c
h2d_sweep.c
hymt3_bench.py
link_watch.sh
llm_driver_bench.c
llm_kernels.cu
oracle_diff.py
rerun_after_iommu_pt.sh
vfio_gb202_plan.py
556:[    4.474709] nvidia_rs 0000:00:03.0: bringup note 47530072 00000000
557:[    4.474710] nvidia_rs 0000:00:03.0: bringup note 47530073 00000000
558:[    4.474710] nvidia_rs 0000:00:03.0: bringup note 47530074 00000000
559:[    4.474710] nvidia_rs 0000:00:03.0: bringup note 47530075 00000000
560:[    4.474711] nvidia_rs 0000:00:03.0: bringup note 47530076 00000000
561:[    4.474711] nvidia_rs 0000:00:03.0: bringup note 47530077 00000000
562:[    4.474715] nvidia_rs 0000:00:03.0: bringup note 47530032 00000000
563:[    4.474716] nvidia_rs 0000:00:03.0: bringup note 47530033 00000000
564:[    4.474716] nvidia_rs 0000:00:03.0: bringup note 47530034 00000180
565:[    4.474717] nvidia_rs 0000:00:03.0: bringup note 47530035 818787f7
566:[    4.474717] nvidia_rs 0000:00:03.0: bringup note 47530036 00000000
567:[    4.474717] nvidia_rs 0000:00:03.0: bringup note 47530037 000000ff
568:[    4.474718] nvidia_rs 0000:00:03.0: bringup note 47530038 00000005
569:[    4.474718] nvidia_rs 0000:00:03.0: bringup note 47530039 00000001
570:[    4.474719] nvidia_rs 0000:00:03.0: bringup note 4753003a 03000000
571:[    4.474719] nvidia_rs 0000:00:03.0: bringup note 4753003b 00000021
572:[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
573:[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
574:[    4.474720] nvidia_rs 0000:00:03.0: bringup note 4753003e 00000000
575:[    4.474721] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
576:[    4.474721] nvidia_rs 0000:00:03.0: bringup note 47530040 00000006
577:[    4.474722] nvidia_rs 0000:00:03.0: bringup note 47530041 00000002
578:[    4.474722] nvidia_rs 0000:00:03.0: bringup note 47530042 00000000
579:[    4.474722] nvidia_rs 0000:00:03.0: bringup note 47530043 00000006
580:[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530044 0000100c
581:[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530045 0000100c
582:[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530046 0000100c
583:[    4.474724] nvidia_rs 0000:00:03.0: bringup note 47530047 00001001
584:[    4.474724] nvidia_rs 0000:00:03.0: bringup note 47530048 00000000
585:[    4.475128] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
586:[    4.475129] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
588:e 47530042 00000000
589:[    4.474722] nvidia_rs 0000:00:03.0: bringup note 47530043 00000006
590:[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530044 0000100c
591:[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530045 0000100c
592:[    4.474723] nvidia_rs 0000:00:03.0: bringup note 47530046 0000100c
593:[    4.474724] nvidia_rs 0000:00:03.0: bringup note 47530047 00001001
594:[    4.474724] nvidia_rs 0000:00:03.0: bringup note 47530048 00000000
595:[    4.475128] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
596:[    4.475129] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && grep -rnE 'pTaskLogBuffer|LIBOS_LOG_(PUT|HEADER)|LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX' src/nvidia/src src/common | head -120; grep -rn 'kgspInitRm(' src/nvidia/src | head -40" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:151:                                       LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX,
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:152:                                       LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX,
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:172:    portMemSet(pKernelGsp->pLibosInitArgumentsCached, 0, LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:3077:    if (pLog->pTaskLogBuffer != NULL)
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:3080:        pLog->pTaskLogBuffer = NULL;
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:3179:        pTaskLog->pTaskLogBuffer = pVa;
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:3180:        portMemSet(pTaskLog->pTaskLogBuffer, 0, logVgpuSetupParams.bufSize);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:3194:            pTaskLog->pTaskLogBuffer,
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:3411:        if (pLog->pTaskLogBuffer != NULL)
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:3415:                         (void *)pLog->pTaskLogBuffer,
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:3417:            pLog->pTaskLogBuffer = NULL;
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:3478:    pLog->pTaskLogBuffer = pVa;
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:3480:    portMemSet(pLog->pTaskLogBuffer, 0, memdescGetSize(pLog->pTaskLogDescriptor));
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:3483:    pLog->pTaskLogBuffer[1] = memdescGetPhysAddr(pLog->pTaskLogDescriptor, AT_GPU, 0);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:3493:        pLog->pTaskLogBuffer,
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:6023:    portMemSet(pLibosInitArgs, 0, LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:6035:        pLibosInitArgs[idx].pa   = pKernelGsp->rmLibosLogMem[idx].pTaskLogBuffer[1];
src/common/uproc/os/common/include/libos_init_args.h:31:#define LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX 4096

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && nl -ba src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '390,610p' | grep -E 'WR|HAL|"'^[[:space:]]*[0-9]+[[:space:]]+[a-z][A-Za-z]+'"\\(|[Ii]nterrupt| [Kk]gsp| [Kk]fsp'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   523	    mailbox0 = kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX0);
   534	            (NvU64_HI32(physAddr) == kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX1)))
   538	    hwcfg2 = kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_HWCFG2);
   562	    mailbox0 = kflcnRegRead_HAL(pGpu, (KernelFalcon *)pVoid, NV_PFALCON_FALCON_MAILBOX0);
   573	            (NvU64_HI32(physAddr) == kflcnRegRead_HAL(pGpu, (KernelFalcon *)pVoid, NV_PFALCON_FALCON_MAILBOX1)))
   578	    return (kflcnRegRead_HAL(pGpu, (KernelFalcon *)pVoid, NV_PFALCON_FALCON_MAILBOX0) != 0);
   588	    return (kflcnRegRead_HAL(pGpu, (KernelFalcon *)pVoid, NV_PFALCON_FALCON_MAILBOX0) == 0);

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '335,367p;474,504p'; grep -RnE 'impl (RegisterIo for )?LockedGpuRegisters|struct LockedGpuRegisters' src; grep -nE 'QUEUE_ELEMENT_SIZE_MIN|HEADER_ALIGN|ENTRY_ALIGN|queue_entry|entry_align' src/nvidia/src/gpu/{gsp_queues,gsp_msgq,gsp_boot_r595}.rs; grep -nE 'NVORACLE|NVDUMP|dmesg|LOG' tools/blackwell/build_gb202{,_oracle}_initramfs.sh; grep -nE 'reset|FLR' ATTEMPT{2_RESULT,3_APPROVED}.md" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   335	    if (pci_dev_is_disconnected(target)) error = -ENODEV;
   336	    else if (pci_read_config_dword(target, offset, &result) != PCIBIOS_SUCCESSFUL)
   337	        error = -EIO;
   338	    else *value = result;
   339	    pci_dev_put(target);
   340	unlock:
   341	    mutex_unlock(&p->access);
   342	    return error;
   343	}
   344	static int nv_rs_pci_access(struct nv_rs_pci *p, u64 offset, u32 *value, bool write)
   345	{
   346	    int error = 0;
   347	    if (!p || !value || (offset & 3)) return -EINVAL;
   348	    mutex_lock(&p->access);
   349	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
   350	    else if (p->length < 4 || offset > p->length - 4) error = -ERANGE;
   351	    else if (write) writel(*value, p->bar0 + offset);
   352	    else *value = readl(p->bar0 + offset);
   353	    mutex_unlock(&p->access);
   354	    return error;
   355	}
   356	/* Direct bring-up only: map the first `bytes` of the BAR2 aperture (PCI
   357	 * resource 3 on these GPUs). Uncached, not write-combined, so no flush is
   358	 * needed after a store. The mapping is dropped by unmap or with the lease. */
   359	int nv_rs_pci_bar2_map(struct nv_rs_pci *p, u64 bytes)
   360	{
   361	    int error = 0;
   362	    if (!p || !bytes || (bytes & 0xfff)) return -EINVAL;
   363	#ifdef NV_RS_PCI_TEST_EDU
   364	    return -ENODEV;
   365	#else
   366	    mutex_lock(&p->access);
   367	    if (nv_rs_pci_is_removed(p)) error = -ENODEV;
   474	{
   475	    return nv_rs_pci_bar1_access(p, offset, value, false);
   476	}
   477	int nv_rs_pci_bar1_write32(struct nv_rs_pci *p, u64 offset, u32 value)
   478	{
   479	    return nv_rs_pci_bar1_access(p, offset, &value, true);
   480	}
   481	int nv_rs_pci_read32(struct nv_rs_pci *p, u64 offset, u32 *value)
   482	{
   483	    return nv_rs_pci_access(p, offset, value, false);
   484	}
   485	int nv_rs_pci_write32(struct nv_rs_pci *p, u64 offset, u32 value)
   486	{
   487	    return nv_rs_pci_access(p, offset, &value, true);
   488	}
   489	/* Explicit readback for a caller-selected safe register, never unconditional
   490	 * offset-zero reads after writes: register side effects are chip-specific. */
   491	int nv_rs_pci_flush32(struct nv_rs_pci *p, u64 offset, u32 *value)
   492	{
   493	    return nv_rs_pci_read32(p, offset, value);
   494	}
   495	
   496	/* BAR mappings remain alive under the IRQ owner's lease. Lifecycle contract:
   497	 * mask, synchronize and close IRQs before mark_removed/drop. Control register
   498	 * RMWs still require chip-specific locking by the HAL. */
   499	static int nv_rs_pci_irq_access(struct nv_rs_pci *p, u64 offset, u32 *value, bool write)
   500	{
   501	    if (!p || !value || (offset & 3)) return -EINVAL;
   502	    if (nv_rs_pci_is_removed(p)) return -ENODEV;
   503	    if (p->length < 4 || offset > p->length - 4) return -ERANGE;
   504	    if (write) writel(*value, p->bar0 + offset);
src/nvidia/kernel/gpu.rs:528:pub struct LockedGpuRegisters {
src/nvidia/kernel/gpu.rs:549:impl LockedGpuRegisters {
src/nvidia/src/gpu/gsp_queues.rs:28:pub const QUEUE_ELEMENT_SIZE_MIN: u64 = RM_PAGE_SIZE;
src/nvidia/src/gpu/gsp_queues.rs:32:pub const QUEUE_HEADER_ALIGN_LOG2: u32 = 4;
src/nvidia/src/gpu/gsp_queues.rs:173:        entry_align: u32,
src/nvidia/src/gpu/gsp_queues.rs:182:        if entry_align < MSGQ_META_MIN_ALIGN || entry_align > MSGQ_META_MAX_ALIGN {
src/nvidia/src/gpu/gsp_queues.rs:187:            align_up((rx_hdr_off + MSGQ_RX_HEADER_BYTES) as u64, 1 << entry_align) as u32;
src/nvidia/src/gpu/gsp_queues.rs:210:            QUEUE_ELEMENT_SIZE_MIN as u32,
src/nvidia/src/gpu/gsp_queues.rs:211:            QUEUE_HEADER_ALIGN_LOG2,
src/nvidia/src/gpu/gsp_queues.rs:296:        put(0x28, &QUEUE_ELEMENT_SIZE_MIN.to_le_bytes());
src/nvidia/src/gpu/gsp_queues.rs:298:        put(0x38, &(QUEUE_HEADER_ALIGN_LOG2).to_le_bytes());
src/nvidia/src/gpu/gsp_msgq.rs:21:    QUEUE_ELEMENT_SIZE_MAX, QUEUE_ELEMENT_SIZE_MIN,
src/nvidia/src/gpu/gsp_msgq.rs:223:        entry_align: u32,
src/nvidia/src/gpu/gsp_msgq.rs:232:        let tx = MsgqTxHeader::create(size, msg_size, hdr_align, entry_align, flags).ok_or(-1)?;
src/nvidia/src/gpu/gsp_msgq.rs:467:const PAGE: usize = QUEUE_ELEMENT_SIZE_MIN as usize;
src/nvidia/src/gpu/gsp_boot_r595.rs:30:    MSGQ_FLAGS_SWAP_RX, QUEUE_ELEMENT_ALIGN_LOG2, QUEUE_ELEMENT_HDR_SIZE, QUEUE_ELEMENT_SIZE_MIN,
src/nvidia/src/gpu/gsp_boot_r595.rs:31:    QUEUE_HEADER_ALIGN_LOG2, RM_PAGE_SIZE,
src/nvidia/src/gpu/gsp_boot_r595.rs:131:            QUEUE_ELEMENT_SIZE_MIN as u32,
src/nvidia/src/gpu/gsp_boot_r595.rs:132:            QUEUE_HEADER_ALIGN_LOG2,
src/nvidia/src/gpu/gsp_boot_r595.rs:273:    let slots = (PAYLOAD_OFF + payload.len()).div_ceil(QUEUE_ELEMENT_SIZE_MIN as usize) as u32;
src/nvidia/src/gpu/gsp_boot_r595.rs:342:                QUEUE_ELEMENT_SIZE_MIN as u32,
tools/blackwell/build_gb202_initramfs.sh:55:        dmesg | grep "bringup note 4753" || true
tools/blackwell/build_gb202_initramfs.sh:58:        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
tools/blackwell/build_gb202_initramfs.sh:63:        dmesg | grep "bringup note 4753" || true
tools/blackwell/build_gb202_oracle_initramfs.sh:3:# 595.99.02 nvidia.ko, built from target/ext/ogkm-oracle with NVORACLE dumps (the init-RPC
tools/blackwell/build_gb202_oracle_initramfs.sh:10:# GSP-RM init, INIT_DONE), closes it (stock teardown unloads GSP-RM), prints the NVORACLE
tools/blackwell/build_gb202_oracle_initramfs.sh:14:#   "NVORACLE initdone result" says what GSP-RM answered stock. RMMOD_OK/FAIL is the
tools/blackwell/build_gb202_oracle_initramfs.sh:27:strings "$KO" | grep -q "NVORACLE wpr" || { echo "ERROR: $KO has no NVORACLE dumps" >&2; exit 1; }
tools/blackwell/build_gb202_oracle_initramfs.sh:86:dmesg
ATTEMPT2_RESULT.md:8:- GPU is still on vfio-pci, desktop stopped; operator returns the GPU afterwards by the FLR procedure. No third attempt without separate approval.
ATTEMPT3_APPROVED.md:3:The operator has approved attempt 3 with the round-27 build (module a30dda73). The operator will now run the FLR reset and launch /mnt/6tb/nvdriver/run-attempt.sh with sudo (detached). Preserve the attempt 2 serial log before it is overwritten. When the run finishes, score it with vfio_gb202_plan.py --score and write the analysis to reports/. No further boot attempts without separate approval.

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && grep -rnE 'kgspInitRm(_HAL)?\\(' src/nvidia --include='*.c' | head -50; grep -nEi 'InitRegistryOverrides' src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c; ls src/nvidia/src/kernel/gpu; find . -iname '*libos*log*' | head -60; grep -rn 'kmemsysAssertSysmemFlushBufferValid_ac1694' src/nvidia/generated/g_kern_mem_sys_nvoc.h" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/arch/nvalloc/unix/src/osinit.c:2164:        status.rmStatus = kgspInitRm(pGpu, GPU_GET_KERNEL_GSP(pGpu), &gspFw);
38:kmemsysInitRegistryOverrides
84:    kmemsysInitRegistryOverrides(pGpu, pKernelMemorySystem);
arch
audio
bif
bus
ccu
ce
conf_compute
dbgbuffer.c
dce_client
deferred_api.c
device.c
device_ctrl.c
device_share.c
disp
eng_state.c
external_device
falcon
fifo
fsp
gpu.c
gpu_access.c
gpu_arch.c
gpu_device_mapping.c
gpu_engine_type.c
gpu_fabric_probe.c
gpu_gspclient.c
gpu_protobuf.c
gpu_register_access_map.c
gpu_registry.c
gpu_resource.c
gpu_resource_desc.c
gpu_rmapi.c
gpu_suspend.c
gpu_t234d_kernel.c
gpu_timeout.c
gpu_user_shared_data.c
gpu_uuid.c
gpu_vgpu.c
gpuvideo
gr
gsp
gsplite
hfrp
host_eng
hwpm
i2c
intr
kern_gpu_power.c
mc
mem_mgr
mem_sys
mig_mgr
mmu
nvdec
nvenc
nvjpg
nvlink
ofa
perf
pmu
rc
sec2
spdm
spdm_proxy
subdevice
sw_eng.c
sw_test.c
timed_semaphore.c
timer
uvm
video
./src/common/uproc/os/common/include/libos_log.h
467:#define kmemsysAssertSysmemFlushBufferValid(pGpu, pKernelMemorySystem) kmemsysAssertSysmemFlushBufferValid_ac1694(pGpu, pKernelMemorySystem)
1156:static inline NV_STATUS kmemsysAssertSysmemFlushBufferValid_ac1694(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem){

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && nl -ba src/nvidia/arch/nvalloc/unix/src/osinit.c | sed -n '1910,2180p' && nl -ba src/common/uproc/os/common/include/libos_log.h | head -200" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1910	    if (pRmApi->Alloc(
  1911	                    pRmApi,
  1912	                    nv->rmapi.hClient,
  1913	                    nv->rmapi.hSubDevice,
  1914	                    &nv->rmapi.hI2C,
  1915	                    NV40_I2C,
  1916	                    NULL,
  1917	                    0) != NV_OK)
  1918	    {
  1919	        nv->rmapi.hI2C = 0;
  1920	    }
  1921	
  1922	    //
  1923	    // The NV04_DISPLAY_COMMON allocation expected to fail for displayless
  1924	    // system. nv->rmapi.hDisp value needs to be checked before doing display
  1925	    // related control calls.
  1926	    //
  1927	    if (pRmApi->Alloc(
  1928	                    pRmApi,
  1929	                    nv->rmapi.hClient,
  1930	                    nv->rmapi.hDevice,
  1931	                    &nv->rmapi.hDisp,
  1932	                    NV04_DISPLAY_COMMON,
  1933	                    NULL,
  1934	                    0) != NV_OK)
  1935	    {
  1936	        nv->rmapi.hDisp = 0;
  1937	    }
  1938	
  1939	    // UNLOCK: release GPUs lock
  1940	    rmGpuLocksRelease(GPUS_LOCK_FLAGS_NONE, NULL);
  1941	
  1942	    return NV_TRUE;
  1943	
  1944	fail:
  1945	    // UNLOCK: release GPUs lock
  1946	    rmGpuLocksRelease(GPUS_LOCK_FLAGS_NONE, NULL);
  1947	
  1948	    RmUnixFreeRmApi(nv);
  1949	    return NV_FALSE;
  1950	}
  1951	
  1952	static NV_STATUS RmFetchGspRmImages
  1953	(
  1954	    nv_state_t    *nv,
  1955	    GSP_FIRMWARE  *pGspFw,
  1956	    const void   **gspFwHandle,
  1957	    const void   **gspFwLogHandle
  1958	)
  1959	{
  1960	    nv_firmware_chip_family_t chipFamily;
  1961	    nv_priv_t *nvp = NV_GET_NV_PRIV(nv);
  1962	    NvU32 gpuArch = (decodePmcBoot42Architecture(nvp->pmc_boot_42) <<
  1963	                     GPU_ARCH_SHIFT);
  1964	    NvU32 gpuImpl = DRF_VAL(_PMC, _BOOT_42, _IMPLEMENTATION, nvp->pmc_boot_42);
  1965	
  1966	    chipFamily = nv_firmware_get_chip_family(gpuArch, gpuImpl);
  1967	
  1968	    portMemSet(pGspFw, 0, sizeof(*pGspFw));
  1969	
  1970	    *gspFwHandle = nv_get_firmware(nv, NV_FIRMWARE_TYPE_GSP,
  1971	                                   chipFamily,
  1972	                                   &pGspFw->pBuf,
  1973	                                   &pGspFw->size);
  1974	    if (*gspFwHandle == NULL &&
  1975	        !nv->allow_fallback_to_monolithic_rm)
  1976	    {
  1977	        NV_PRINTF(LEVEL_ERROR, "No firmware image found\n");
  1978	        return NV_ERR_NOT_SUPPORTED;
  1979	    }
  1980	    else if (*gspFwHandle != NULL)
  1981	    {
  1982	#if LIBOS_LOG_DECODE_ENABLE
  1983	        if (nv->enable_firmware_logs)
  1984	        {
  1985	            *gspFwLogHandle = nv_get_firmware(nv, NV_FIRMWARE_TYPE_GSP_LOG,
  1986	                                              chipFamily,
  1987	                                              &pGspFw->pLogElf,
  1988	                                              &pGspFw->logElfSize);
  1989	            if (*gspFwLogHandle == NULL)
  1990	            {
  1991	                NV_PRINTF(LEVEL_ERROR, "Failed to load gsp_log_*.bin, no GSP-RM logs will be printed (non-fatal)\n");
  1992	            }
  1993	        }
  1994	#endif
  1995	        nv->request_fw_client_rm = NV_TRUE;
  1996	    }
  1997	    else
  1998	    {
  1999	        nv->request_fw_client_rm = NV_FALSE;
  2000	    }
  2001	
  2002	    return NV_OK;
  2003	}
  2004	
  2005	static void _checkP2pChipsetSupport(
  2006	    nv_state_t *nv
  2007	)
  2008	{
  2009	    OBJSYS *pSys = SYS_GET_INSTANCE();
  2010	    OBJCL  *pCl  = SYS_GET_CL(pSys);
  2011	
  2012	    // Grace and Ampere Computing chipsets are incapable of PCIe P2P
  2013	    if ((pCl->Chipset == CS_NVIDIA_TH500) ||
  2014	        (pCl->Chipset == CS_AMPERE_ALTRA) ||
  2015	        (pCl->Chipset == CS_AMPERE_AMPEREONE160))
  2016	    {
  2017	        nv->flags |= NV_FLAG_PCI_P2P_UNSUPPORTED_CHIPSET;
  2018	    }
  2019	}
  2020	
  2021	NvBool RmInitAdapter(
  2022	    nv_state_t *nv
  2023	)
  2024	{
  2025	    NvU32           devicereference = 0;
  2026	    UNIX_STATUS     status = INIT_UNIX_STATUS;
  2027	    nv_priv_t      *nvp;
  2028	    NvBool          retVal = NV_FALSE;
  2029	    OBJSYS         *pSys;
  2030	    OBJGPU         *pGpu = NULL;
  2031	    OBJOS          *pOS;
  2032	    KernelDisplay  *pKernelDisplay;
  2033	    const void     *gspFwHandle = NULL;
  2034	    const void     *gspFwLogHandle = NULL;
  2035	
  2036	    GSP_FIRMWARE    gspFw = {0};
  2037	    PORT_UNREFERENCED_VARIABLE(gspFw);
  2038	
  2039	    NV_DEV_PRINTF(NV_DBG_SETUP, nv, "RmInitAdapter\n");
  2040	
  2041	    nv->flags &= ~NV_FLAG_PASSTHRU;
  2042	    nv->flags &= ~NV_FLAG_PCI_P2P_UNSUPPORTED_CHIPSET;
  2043	
  2044	    RmSetupRegisters(nv, &status);
  2045	    if (! RM_INIT_SUCCESS(status.initStatus) )
  2046	        goto failed;
  2047	
  2048	    nvp = NV_GET_NV_PRIV(nv);
  2049	    nvp->status = NV_ERR_OPERATING_SYSTEM;
  2050	
  2051	    status.rmStatus = RmInitDeviceDma(nv);
  2052	    if (status.rmStatus != NV_OK)
  2053	    {
  2054	        NV_PRINTF(LEVEL_ERROR, "Cannot configure the device for DMA\n");
  2055	        RM_SET_ERROR(status, RM_INIT_GPU_DMA_CONFIGURATION_FAILED);
  2056	        goto shutdown;
  2057	    }
  2058	
  2059	    nvp->flags |= NV_INIT_FLAG_DMA;
  2060	
  2061	    pSys = SYS_GET_INSTANCE();
  2062	
  2063	    //
  2064	    // Get firmware from the OS, if requested, and decide if RM will run as a
  2065	    // firmware client.
  2066	    //
  2067	    if (nv->request_firmware)
  2068	    {
  2069	        if (!NV_IS_SOC_DISPLAY_DEVICE(nv))
  2070	        {
  2071	            status.rmStatus = RmFetchGspRmImages(nv, &gspFw, &gspFwHandle, &gspFwLogHandle);
  2072	            if (status.rmStatus != NV_OK)
  2073	            {
  2074	                RM_SET_ERROR(status, RM_INIT_FIRMWARE_FETCH_FAILED);
  2075	                goto shutdown;
  2076	            }
  2077	        }
  2078	        else
  2079	        {
  2080	            nv->request_fw_client_rm = NV_TRUE;
  2081	        }
  2082	    }
  2083	
  2084	    //
  2085	    // Initialization path requires expanded GPU visibility in GPUMGR
  2086	    // in order to access the GPU undergoing initialization.
  2087	    //
  2088	    status.rmStatus = gpumgrThreadEnableExpandedGpuVisibility();
  2089	    if (status.rmStatus != NV_OK)
  2090	    {
  2091	        RM_SET_ERROR(status, RM_INIT_GPU_GPUMGR_EXPANDED_VISIBILITY_FAILED);
  2092	        goto shutdown;
  2093	    }
  2094	
  2095	
  2096	    // initialize the RM device register mapping
  2097	    osInitNvMapping(nv, &devicereference, &status);
  2098	    if (! RM_INIT_SUCCESS(status.initStatus) )
  2099	    {
  2100	        switch (status.rmStatus)
  2101	        {
  2102	            case NV_ERR_NOT_SUPPORTED:
  2103	                nvp->status = NV_ERR_NOT_SUPPORTED;
  2104	                break;
  2105	        }
  2106	        NV_PRINTF(LEVEL_ERROR,
  2107	                  "osInitNvMapping failed, bailing out of RmInitAdapter\n");
  2108	        goto shutdown;
  2109	    }
  2110	
  2111	    //
  2112	    // now we can have a pdev for the first time...
  2113	    //
  2114	    pGpu   = gpumgrGetGpu(devicereference);
  2115	
  2116	    gpumgrSetCurrentGpuInstance(pGpu->gpuInstance);
  2117	
  2118	    pOS    = SYS_GET_OS(pSys);
  2119	
  2120	    status.rmStatus = osInitScalability(pGpu);
  2121	    if (status.rmStatus == NV_OK)
  2122	    {
  2123	        nvp->flags |= NV_INIT_FLAG_SCALABILITY;
  2124	    }
  2125	    else if (status.rmStatus != NV_ERR_NOT_SUPPORTED)
  2126	    {
  2127	        RM_SET_ERROR(status, RM_INIT_SCALABILITY_FAILED);
  2128	        goto shutdown;
  2129	    }
  2130	
  2131	    // Boot GSP-RM proxy through COT command either via FSP or SEC2
  2132	    if (!IS_GSP_CLIENT(pGpu) && !IS_VIRTUAL(pGpu))
  2133	    {
  2134	        status.rmStatus = gpuBootGspRmProxy(pGpu);
  2135	        if (status.rmStatus != NV_OK)
  2136	        {
  2137	            NV_PRINTF(LEVEL_ERROR, "GSP-RM proxy boot command failed.\n");
  2138	            RM_SET_ERROR(status, RM_INIT_FIRMWARE_INIT_FAILED);
  2139	            goto shutdown;
  2140	        }
  2141	    }
  2142	
  2143	    RmDeterminePrimaryDevice(pGpu);
  2144	
  2145	    RmSetConsolePreservationParams(pGpu);
  2146	
  2147	    RmInitAcpiMethods(pOS, pSys, pGpu);
  2148	
  2149	    // This needs to run before GSP-RM is booted, or else it will timeout
  2150	    if (pGpu->getProperty(pGpu, PDB_PROP_GPU_CLKS_IN_TEGRA_SOC))
  2151	    {
  2152	        NV_PRINTF(LEVEL_INFO, "Enable Clocks to Max\n");
  2153	        RmEnableDeviceClks(nv);
  2154	    }
  2155	
  2156	    //
  2157	    // If GSP fw RM support is enabled then start the GSP microcode
  2158	    // (including the task running the full instance of the RM) and
  2159	    // exchange the necessary initial RPC messages before continuing
  2160	    // with GPU initialization here.
  2161	    //
  2162	    if (IS_GSP_CLIENT(pGpu))
  2163	    {
  2164	        status.rmStatus = kgspInitRm(pGpu, GPU_GET_KERNEL_GSP(pGpu), &gspFw);
  2165	        if (status.rmStatus != NV_OK)
  2166	        {
  2167	            NV_PRINTF(LEVEL_ERROR, "Cannot initialize GSP firmware RM\n");
  2168	            RM_SET_ERROR(status, RM_INIT_FIRMWARE_INIT_FAILED);
  2169	            goto shutdown;
  2170	        }
  2171	    }
  2172	    else if (IS_DCE_CLIENT(pGpu))
  2173	    {
  2174	        status.rmStatus = dceclientDceRmInit(pGpu, GPU_GET_DCECLIENTRM(pGpu), NV_TRUE);
  2175	        if (status.rmStatus != NV_OK)
  2176	        {
  2177	            NV_PRINTF(LEVEL_ERROR, "Cannot initialize DCE firmware RM\n");
  2178	            RM_SET_ERROR(status, RM_INIT_FIRMWARE_INIT_FAILED);
  2179	            goto shutdown;
  2180	        }
     1	/*
     2	 * SPDX-FileCopyrightText: Copyright (c) 2018-2025 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
     3	 * SPDX-License-Identifier: MIT
     4	 *
     5	 * Permission is hereby granted, free of charge, to any person obtaining a
     6	 * copy of this software and associated documentation files (the "Software"),
     7	 * to deal in the Software without restriction, including without limitation
     8	 * the rights to use, copy, modify, merge, publish, distribute, sublicense,
     9	 * and/or sell copies of the Software, and to permit persons to whom the
    10	 * Software is furnished to do so, subject to the following conditions:
    11	 *
    12	 * The above copyright notice and this permission notice shall be included in
    13	 * all copies or substantial portions of the Software.
    14	 *
    15	 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    16	 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    17	 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
    18	 * THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    19	 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    20	 * FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    21	 * DEALINGS IN THE SOFTWARE.
    22	 */
    23	
    24	#ifndef LIBOS_LOGGER_H_
    25	#define LIBOS_LOGGER_H_
    26	
    27	#include "nvtypes.h"
    28	#include <stdarg.h>
    29	#include "libos_printf_arg.h"
    30	
    31	#if defined(NVRM)
    32	#include "nvctassert.h"
    33	#include "utils/nvprintf_level.h"
    34	#endif
    35	
    36	/*!
    37	 *  Libos log task id is needed for decoding log entries from
    38	 *  a merged nvlog buffer, which contains entries from different
    39	 *  elfSections
    40	 *
    41	 *  First 16 IDs are reserved for GSP use, non gsp users that wants
    42	 *  merged nvlog feature can use id after LIBOS_LOG_TASK_GSP_MAX_ID
    43	*
    44	 *  Keep GSP task id consistent with nv_firmware_task_t such that
    45	 *  LIBOS_LOG_TASK id = NV_FIRMWARE_TASK number + 2
    46	 */
    47	#define LIBOS_LOG_TASK_UNKNOWN              0x0
    48	#define LIBOS_LOG_TASK_GSP_KERNEL           0x1
    49	#define LIBOS_LOG_TASK_GSP_INIT             0x2
    50	#define LIBOS_LOG_TASK_GSP_RM               0x3
    51	#define LIBOS_LOG_TASK_GSP_INTR             0x4
    52	#define LIBOS_LOG_TASK_GSP_VGPU             0x5
    53	#define LIBOS_LOG_TASK_GSP_MNOC             0x6
    54	#define LIBOS_LOG_TASK_GSP_DEBUG            0x7
    55	#define LIBOS_LOG_TASK_GSP_ROOT             0x8
    56	#define LIBOS_LOG_TASK_GSP_RM_STATE_MONITOR 0x9
    57	#define LIBOS_LOG_TASK_GSP_MAX_ID           0xA
    58	#define LIBOS_LOG_TASK_MAX_ID               LIBOS_LOG_TASK_GSP_MAX_ID
    59	
    60	
    61	/*!
    62	 *  Starting from LIBOS_LOG_NVLOG_BUFFER_VERSION_2, we will pack totalArgs
    63	 *  and taskId with the metadata pointer in the same NvU64. This allow us to
    64	 *  parse the log without gsp_log.bin, and support merged Nvlog decoding
    65	 */
    66	#define LIBOS_LOG_METADATA_VA 47:0
    67	#define LIBOS_LOG_METADATA_TOTAL_ARGS 55:48
    68	#define LIBOS_LOG_METADATA_TASK_ID 63:56
    69	
    70	
    71	/**
    72	 *  @brief The log metadata structures and format strings are stripped
    73	 *         These structures are emitted into the .logging section
    74	 *         which is stripped from the image as the final build step.
    75	 *
    76	 */
    77	typedef struct
    78	{
    79	    NV_DECLARE_ALIGNED(const char *filename, 8);
    80	    NV_DECLARE_ALIGNED(const char *format, 8);
    81	    NV_DECLARE_ALIGNED(NvU32 lineNumber, 8);
    82	    NvU8 argumentCount; //! Count of arguments not including format string.
    83	    NvU8 printLevel;
    84	    NvU8 specialType;
    85	} libosLogMetadata;
    86	
    87	/**
    88	 *  @brief The log metadata structure extended for accomodating remote
    89	 *         task's symbol resolution.
    90	 *         It contains a flag 'version_extended', containing its high bit
    91	 *         set so that this extended struct can be differentiated from
    92	 *         the original struct.
    93	 *
    94	 */
    95	typedef struct
    96	{
    97	    NV_DECLARE_ALIGNED(NvU64 versionExtended, 8);
    98	    NV_DECLARE_ALIGNED(const char *elfSectionName, 8);
    99	    libosLogMetadata meta;
   100	} libosLogMetadata_extended;
   101	
   102	/*!
   103	 *  Count arguments
   104	 *
   105	 */
   106	#define LIBOS_MACRO_GET_COUNT(...)                                                                           \
   107	    LIBOS_MACRO_GET_19TH(__VA_ARGS__, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0)
   108	#define LIBOS_MACRO_GET_19TH(                                                                                \
   109	    _1, _2, _3, _4, _5, _6, _7, _8, _9, _10, _11, _12, _13, _14, _15, _16, _17, _18, N, ...)                 \
   110	    N
   111	
   112	/*!
   113	 *  Utility
   114	 *
   115	 */
   116	#define LIBOS_MACRO_PASTE(fmt, b)             fmt##b
   117	#define LIBOS_MACRO_PASTE_EVAL(fmt, b)        LIBOS_MACRO_PASTE(fmt, b)
   118	#define LIBOS_MACRO_FIRST(format_string, ...) format_string
   119	
   120	/*!
   121	 *  Cast remaining log arguments to integers for storage
   122	 *
   123	 */
   124	static inline LibosPrintfArgument LibosPrintfArgumentU64(NvU64 i) {
   125	    LibosPrintfArgument r;
   126	    r.i = i;
   127	    return r;
   128	}
   129	
   130	static inline LibosPrintfArgument LibosPrintfArgumentS64(NvS64 i) {
   131	    LibosPrintfArgument r;
   132	    r.i = (NvU64)i;
   133	    return r;
   134	}
   135	
   136	#define LIBOS_LOG_BUILD_ARG(a)  (NvU64)(a),
   137	
   138	#define LIBOS_LOG_BUILD_1(fmt)
   139	#define LIBOS_LOG_BUILD_2(fmt, b)       LIBOS_LOG_BUILD_ARG(b)
   140	#define LIBOS_LOG_BUILD_3(fmt, b, c)    LIBOS_LOG_BUILD_ARG(b) LIBOS_LOG_BUILD_ARG(c)
   141	#define LIBOS_LOG_BUILD_4(fmt, b, c, d) LIBOS_LOG_BUILD_ARG(b) LIBOS_LOG_BUILD_ARG(c) LIBOS_LOG_BUILD_ARG(d)
   142	#define LIBOS_LOG_BUILD_5(fmt, b, c, d, e)                                                                   \
   143	    LIBOS_LOG_BUILD_ARG(b) LIBOS_LOG_BUILD_ARG(c) LIBOS_LOG_BUILD_ARG(d) LIBOS_LOG_BUILD_ARG(e)
   144	#define LIBOS_LOG_BUILD_6(fmt, b, c, d, e, f)                                                                \
   145	    LIBOS_LOG_BUILD_ARG(b)                                                                                   \
   146	    LIBOS_LOG_BUILD_ARG(c) LIBOS_LOG_BUILD_ARG(d) LIBOS_LOG_BUILD_ARG(e) LIBOS_LOG_BUILD_ARG(f)
   147	#define LIBOS_LOG_BUILD_7(fmt, b, c, d, e, f, g)                                                             \
   148	    LIBOS_LOG_BUILD_ARG(b)                                                                                   \
   149	    LIBOS_LOG_BUILD_ARG(c) LIBOS_LOG_BUILD_ARG(d) LIBOS_LOG_BUILD_ARG(e) LIBOS_LOG_BUILD_ARG(f)              \
   150	        LIBOS_LOG_BUILD_ARG(g)
   151	#define LIBOS_LOG_BUILD_8(fmt, b, c, d, e, f, g, h)                                                          \
   152	    LIBOS_LOG_BUILD_ARG(b)                                                                                   \
   153	    LIBOS_LOG_BUILD_ARG(c) LIBOS_LOG_BUILD_ARG(d) LIBOS_LOG_BUILD_ARG(e) LIBOS_LOG_BUILD_ARG(f)              \
   154	        LIBOS_LOG_BUILD_ARG(g) LIBOS_LOG_BUILD_ARG(h)
   155	#define LIBOS_LOG_BUILD_9(fmt, b, c, d, e, f, g, h, i)                                                       \
   156	    LIBOS_LOG_BUILD_ARG(b)                                                                                   \
   157	    LIBOS_LOG_BUILD_ARG(c) LIBOS_LOG_BUILD_ARG(d) LIBOS_LOG_BUILD_ARG(e) LIBOS_LOG_BUILD_ARG(f)              \
   158	        LIBOS_LOG_BUILD_ARG(g) LIBOS_LOG_BUILD_ARG(h) LIBOS_LOG_BUILD_ARG(i)
   159	#define LIBOS_LOG_BUILD_10(fmt, b, c, d, e, f, g, h, i, j)                                                   \
   160	    LIBOS_LOG_BUILD_ARG(b)                                                                                   \
   161	    LIBOS_LOG_BUILD_ARG(c) LIBOS_LOG_BUILD_ARG(d) LIBOS_LOG_BUILD_ARG(e) LIBOS_LOG_BUILD_ARG(f)              \
   162	        LIBOS_LOG_BUILD_ARG(g) LIBOS_LOG_BUILD_ARG(h) LIBOS_LOG_BUILD_ARG(i) LIBOS_LOG_BUILD_ARG(j)
   163	#define LIBOS_LOG_BUILD_11(fmt, b, c, d, e, f, g, h, i, j, k)                                                \
   164	    LIBOS_LOG_BUILD_ARG(b)                                                                                   \
   165	    LIBOS_LOG_BUILD_ARG(c) LIBOS_LOG_BUILD_ARG(d) LIBOS_LOG_BUILD_ARG(e) LIBOS_LOG_BUILD_ARG(f)              \
   166	        LIBOS_LOG_BUILD_ARG(g) LIBOS_LOG_BUILD_ARG(h) LIBOS_LOG_BUILD_ARG(i) LIBOS_LOG_BUILD_ARG(j)          \
   167	            LIBOS_LOG_BUILD_ARG(k)
   168	#define LIBOS_LOG_BUILD_12(fmt, b, c, d, e, f, g, h, i, j, k, l)                                             \
   169	    LIBOS_LOG_BUILD_ARG(b)                                                                                   \
   170	    LIBOS_LOG_BUILD_ARG(c) LIBOS_LOG_BUILD_ARG(d) LIBOS_LOG_BUILD_ARG(e) LIBOS_LOG_BUILD_ARG(f)              \
   171	        LIBOS_LOG_BUILD_ARG(g) LIBOS_LOG_BUILD_ARG(h) LIBOS_LOG_BUILD_ARG(i) LIBOS_LOG_BUILD_ARG(j)          \
   172	            LIBOS_LOG_BUILD_ARG(k) LIBOS_LOG_BUILD_ARG(l)
   173	#define LIBOS_LOG_BUILD_13(fmt, b, c, d, e, f, g, h, i, j, k, l, m)                                          \
   174	    LIBOS_LOG_BUILD_ARG(b)                                                                                   \
   175	    LIBOS_LOG_BUILD_ARG(c) LIBOS_LOG_BUILD_ARG(d) LIBOS_LOG_BUILD_ARG(e) LIBOS_LOG_BUILD_ARG(f)              \
   176	        LIBOS_LOG_BUILD_ARG(g) LIBOS_LOG_BUILD_ARG(h) LIBOS_LOG_BUILD_ARG(i) LIBOS_LOG_BUILD_ARG(j)          \
   177	            LIBOS_LOG_BUILD_ARG(k) LIBOS_LOG_BUILD_ARG(l) LIBOS_LOG_BUILD_ARG(m)
   178	#define LIBOS_LOG_BUILD_14(fmt, b, c, d, e, f, g, h, i, j, k, l, m, n)                                       \
   179	    LIBOS_LOG_BUILD_ARG(b)                                                                                   \
   180	    LIBOS_LOG_BUILD_ARG(c) LIBOS_LOG_BUILD_ARG(d) LIBOS_LOG_BUILD_ARG(e) LIBOS_LOG_BUILD_ARG(f)              \
   181	        LIBOS_LOG_BUILD_ARG(g) LIBOS_LOG_BUILD_ARG(h) LIBOS_LOG_BUILD_ARG(i) LIBOS_LOG_BUILD_ARG(j)          \
   182	            LIBOS_LOG_BUILD_ARG(k) LIBOS_LOG_BUILD_ARG(l) LIBOS_LOG_BUILD_ARG(m) LIBOS_LOG_BUILD_ARG(n)
   183	#define LIBOS_LOG_BUILD_15(fmt, b, c, d, e, f, g, h, i, j, k, l, m, n, o)                                    \
   184	    LIBOS_LOG_BUILD_ARG(b)                                                                                   \
   185	    LIBOS_LOG_BUILD_ARG(c) LIBOS_LOG_BUILD_ARG(d) LIBOS_LOG_BUILD_ARG(e) LIBOS_LOG_BUILD_ARG(f)              \
   186	        LIBOS_LOG_BUILD_ARG(g) LIBOS_LOG_BUILD_ARG(h) LIBOS_LOG_BUILD_ARG(i) LIBOS_LOG_BUILD_ARG(j)          \
   187	            LIBOS_LOG_BUILD_ARG(k) LIBOS_LOG_BUILD_ARG(l) LIBOS_LOG_BUILD_ARG(m) LIBOS_LOG_BUILD_ARG(n)      \
   188	                LIBOS_LOG_BUILD_ARG(o)
   189	#define LIBOS_LOG_BUILD_16(fmt, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p)                                 \
   190	    LIBOS_LOG_BUILD_ARG(b)                                                                                   \
   191	    LIBOS_LOG_BUILD_ARG(c) LIBOS_LOG_BUILD_ARG(d) LIBOS_LOG_BUILD_ARG(e) LIBOS_LOG_BUILD_ARG(f)              \
   192	        LIBOS_LOG_BUILD_ARG(g) LIBOS_LOG_BUILD_ARG(h) LIBOS_LOG_BUILD_ARG(i) LIBOS_LOG_BUILD_ARG(j)          \
   193	            LIBOS_LOG_BUILD_ARG(k) LIBOS_LOG_BUILD_ARG(l) LIBOS_LOG_BUILD_ARG(m) LIBOS_LOG_BUILD_ARG(n)      \
   194	                LIBOS_LOG_BUILD_ARG(o) LIBOS_LOG_BUILD_ARG(p)
   195	#define LIBOS_LOG_BUILD_17(fmt, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p, q)                              \
   196	    LIBOS_LOG_BUILD_ARG(b)                                                                                   \
   197	    LIBOS_LOG_BUILD_ARG(c) LIBOS_LOG_BUILD_ARG(d) LIBOS_LOG_BUILD_ARG(e) LIBOS_LOG_BUILD_ARG(f)              \
   198	        LIBOS_LOG_BUILD_ARG(g) LIBOS_LOG_BUILD_ARG(h) LIBOS_LOG_BUILD_ARG(i) LIBOS_LOG_BUILD_ARG(j)          \
   199	            LIBOS_LOG_BUILD_ARG(k) LIBOS_LOG_BUILD_ARG(l) LIBOS_LOG_BUILD_ARG(m) LIBOS_LOG_BUILD_ARG(n)      \
   200	                LIBOS_LOG_BUILD_ARG(o) LIBOS_LOG_BUILD_ARG(p) LIBOS_LOG_BUILD_ARG(q)

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gpu.rs | sed -n '528,605p'; nl -ba src/nvidia/src/gpu/gsp_queues.rs | sed -n '21,47p;178,194p'; grep -nE 'flush|restore' src/nvidia/src/gpu/gsp_boot_gb20x/tests.rs; nl -ba tools/blackwell/build_gb202_oracle_initramfs.sh | sed -n '20,90p'; find /home/darask/src/open-gpu-kernel-modules-595.99.02 -path '*/gb10b/dev_fbhub.h'" in /mnt/6tb/nvdriver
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
   586	}
   587	impl Drop for LockedGpuRegisters {
   588	    fn drop(&mut self) {
   589	        // Rust drops registers afterwards: release the embedded C mutex before
   590	        // the final GPU lease can destroy its containing owner/storage.
   591	        unsafe { (self.unlock)(self.owner) }
   592	    }
   593	}
   594	impl nv_rs_core::gpu::registers::RegisterIo for LockedGpuRegisters {
   595	    fn read32(&mut self, offset: u32) -> Result<u32, nv_rs_abi::NvStatus> {
   596	        self.read(offset).map_err(|_| nv_rs_abi::NvStatus(0xffff))
   597	    }
   598	    fn write32(&mut self, offset: u32, value: u32) -> Result<(), nv_rs_abi::NvStatus> {
   599	        self.write(offset, value)
   600	            .map_err(|_| nv_rs_abi::NvStatus(0xffff))
   601	    }
   602	}
   603	
   604	/// Owns GPU storage, the transitive PCI lease and module code through every
   605	/// process-context MMIO call. No raw PCI pointer or escaping LinuxPci lease is
    21	/// Silicon command-queue size (`defaultCommandQueueSize`).
    22	pub const CMDQ_SIZE: u64 = 0x4_0000;
    23	/// Status-queue size unless `RmGspStatusQueueSize` overrides it (`defaultStatusQueueSize`).
    24	pub const STATQ_SIZE: u64 = 0x4_0000;
    25	/// `offsetof(GSP_MSG_QUEUE_ELEMENT, rpc)`.
    26	pub const QUEUE_ELEMENT_HDR_SIZE: u64 = 0x30;
    27	/// `queueElementSizeMin` (`RM_PAGE_SIZE`): the msgq entry size.
    28	pub const QUEUE_ELEMENT_SIZE_MIN: u64 = RM_PAGE_SIZE;
    29	/// `queueElementSizeMax` (`RM_PAGE_SIZE * 16`).
    30	pub const QUEUE_ELEMENT_SIZE_MAX: u64 = RM_PAGE_SIZE * 16;
    31	/// `queueHeaderAlign` (log2: 16 bytes).
    32	pub const QUEUE_HEADER_ALIGN_LOG2: u32 = 4;
    33	/// `queueElementAlign` (log2 of `RM_PAGE_SIZE`).
    34	pub const QUEUE_ELEMENT_ALIGN_LOG2: u32 = 12;
    35	/// `MSGQ_FLAGS_SWAP_RX`.
    36	pub const MSGQ_FLAGS_SWAP_RX: u32 = 1;
    37	/// `MSGQ_VERSION`.
    38	pub const MSGQ_VERSION: u32 = 0;
    39	const MSGQ_MSG_SIZE_MIN: u32 = 16;
    40	const MSGQ_META_MIN_ALIGN: u32 = 3;
    41	const MSGQ_META_MAX_ALIGN: u32 = 12;
    42	/// `sizeof(msgqTxHeader)`.
    43	pub const MSGQ_TX_HEADER_BYTES: usize = 32;
    44	/// `sizeof(msgqRxHeader)`.
    45	pub const MSGQ_RX_HEADER_BYTES: u32 = 4;
    46	
    47	/// Byte copy that never lowers to `memcpy` (forbidden by the kernel-module codegen gate).
   178	        }
   179	        if hdr_align < MSGQ_META_MIN_ALIGN || hdr_align > MSGQ_META_MAX_ALIGN {
   180	            return None;
   181	        }
   182	        if entry_align < MSGQ_META_MIN_ALIGN || entry_align > MSGQ_META_MAX_ALIGN {
   183	            return None;
   184	        }
   185	        let rx_hdr_off = align_up(MSGQ_TX_HEADER_BYTES as u64, 1 << hdr_align) as u32;
   186	        let entry_off =
   187	            align_up((rx_hdr_off + MSGQ_RX_HEADER_BYTES) as u64, 1 << entry_align) as u32;
   188	        if (size as u64) < entry_off as u64 + msg_size as u64 {
   189	            return None;
   190	        }
   191	        Some(Self {
   192	            version: MSGQ_VERSION,
   193	            size,
   194	            msg_size,
415:fn sysmem_flush_is_programmed_hi_first_and_restorable() {
420:    let prev = gb20x_program_sysmem_flush(&mut h, pa).unwrap();
435:    gb20x_restore_sysmem_flush(&mut h, prev).unwrap();
444:fn sysmem_flush_rejects_unaligned_null_or_too_wide_addresses() {
447:        assert!(gb20x_program_sysmem_flush(&mut h, pa).is_err(), "{pa:#x}");
    20	OUT="$ROOT/target/vm-gb202-oracle"
    21	FS="$OUT/root"
    22	FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
    23	KREL=$(uname -r)
    24	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
    25	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
    26	[ "$(modinfo -F version "$KO")" = 595.99.02 ] || { echo "ERROR: $KO is not 595.99.02" >&2; exit 1; }
    27	strings "$KO" | grep -q "NVORACLE wpr" || { echo "ERROR: $KO has no NVORACLE dumps" >&2; exit 1; }
    28	[ -z "$(modinfo -F depends "$KO")" ] || { echo "ERROR: $KO has module dependencies" >&2; exit 1; }
    29	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
    32	cp /usr/bin/busybox "$FS/bin/busybox"
    33	cp "$KO" "$FS/nvidia.ko"
    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
    35	cat > "$FS/init" <<'INIT'
    36	#!/bin/busybox sh
    37	/bin/busybox --install -s /bin
    38	mount -t proc proc /proc
    39	mount -t sysfs sysfs /sys
    40	mount -t devtmpfs devtmpfs /dev
    41	echo GB202_ORACLE_START
    42	stage=none
    43	bdf=""
    44	for d in /sys/bus/pci/devices/*; do
    45	    [ "$(cat $d/vendor):$(cat $d/device)" = "0x10de:0x2bb1" ] && bdf=$(basename $d) && break
    46	done
    47	if [ -z "$bdf" ]; then
    48	    stage=no_gpu
    49	else
    50	    # The device as this guest presents it: config space (capability chain), resources.
    51	    echo GB202_ORACLE_CONFIG_BEGIN $bdf
    52	    # BusyBox hexdump returns 0 on a read error: copy with a checked cat first.
    53	    if cat /sys/bus/pci/devices/$bdf/config > /tmp/config; then hexdump -C /tmp/config
    54	    else echo GB202_ORACLE_CONFIG_READ_FAIL; fi
    55	    cat /sys/bus/pci/devices/$bdf/resource || echo GB202_ORACLE_RESOURCE_READ_FAIL
    56	    echo GB202_ORACLE_CONFIG_END
    57	    if ! insmod /nvidia.ko; then
    58	        stage=insmod
    59	    else
    60	        drv=$(basename "$(readlink /sys/bus/pci/devices/$bdf/driver)" 2>/dev/null)
    61	        # The stock minor of this BDF: "Device Minor: \t 0" (nv-procfs.c); last field.
    62	        minor=$(awk -F: '/^Device Minor/ {gsub(/[ \t]/, "", $2); print $2}' \
    63	                /proc/driver/nvidia/gpus/$bdf/information 2>/dev/null)
    64	        echo "GB202_ORACLE_BOUND driver=$drv minor=$minor"
    65	        case "$minor" in ''|*[!0-9]*) minor="" ;; esac
    66	        if [ "$drv" != nvidia ] || [ -z "$minor" ]; then
    67	            stage=probe
    68	        else
    69	            node="/dev/nvidia$minor"
    70	            if ! { [ -e /dev/nvidiactl ] || mknod /dev/nvidiactl c 195 255; } ||
    71	               ! { [ -e "$node" ] || mknod "$node" c 195 "$minor"; } || [ ! -c "$node" ]; then
    72	                stage=node
    73	            else
    74	                # One open: stock RmInitAdapter boots GSP-RM; the close lets stock tear down.
    75	                timeout 180 sh -c "exec 3<\"$node\"; exec 3<&-"; rc=$?
    76	                echo GB202_ORACLE_OPEN_RC=$rc
    77	                if [ $rc -eq 0 ]; then stage=open_ok; elif [ $rc -eq 143 ]; then stage=open_timeout; else stage=open_fail; fi
    78	                sleep 2
    79	            fi
    80	        fi
    81	        # Teardown evidence on every path after a successful insmod.
    82	        if rmmod nvidia; then echo GB202_ORACLE_RMMOD_OK; else echo GB202_ORACLE_RMMOD_FAIL; fi
    83	    fi
    84	fi
    85	echo GB202_ORACLE_DMESG_BEGIN
    86	dmesg
    87	echo GB202_ORACLE_DMESG_END
    88	echo GB202_ORACLE_STAGE=$stage
    89	sync
    90	poweroff -f
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/inc/swref/published/blackwell/gb10b/dev_fbhub.h

exec
/bin/bash -lc "grep -nEi 'interrupt|PMC_ENABLE|ringmaster|priv_ring|boot42|boot_42|PMC_INTR|privring|MSI' src/nvidia/kernel/gsp_bringup.rs | head -80; cat tools/blackwell/build_gb202_initramfs.sh | head -90; nl -ba src/nvidia/src/gpu/gsp_boot_gb20x/tests.rs | sed -n '407,457p'; grep -n 'fn write(' src/nvidia/kernel/gpu.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
7://! `BootId::from_pmc_boot(pmc_boot_0, pmc_boot_42)`.
#!/bin/sh
# Builds the disposable-guest initramfs for ONE R595 GSP boot attempt on GB202
# (tools/blackwell/vfio_gb202_plan.py). Offline: touches no GPU, binds nothing.
#
#   build_gb202_initramfs.sh <gate-enabled nvidia_rs.ko> [bringup level 1..8]
#
# The guest loads the module for the single 10de:2bb1 function it sees, opens its node
# exactly once, prints every 4753xxxx bring-up note and one verdict line, and powers off:
#   GB202_R595_ATTEMPT_PASS   only for note 47530001 00000003 (INIT_DONE, unload, HALTED)
#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
KO=${1:?usage: $0 <gate-enabled nvidia_rs.ko> [level]}
LEVEL=${2:-1}
case "$LEVEL" in [1-8]) ;; *) echo "ERROR: level must be 1..8" >&2; exit 1 ;; esac
OUT="$ROOT/target/vm-gb202"
FS="$OUT/root"
FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
KREL=$(uname -r)
[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
    exit 1
fi
rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
cp /usr/bin/busybox "$FS/bin/busybox"
cp "$KO" "$FS/nvidia_rs.ko"
cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
cat > "$FS/init" <<INIT
#!/bin/busybox sh
/bin/busybox --install -s /bin
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs devtmpfs /dev
echo GB202_R595_ATTEMPT_START level=$LEVEL
verdict=FAIL
bdf=""
for d in /sys/bus/pci/devices/*; do
    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
done
if [ -z "\$bdf" ]; then
    echo GB202_R595_NO_GPU
elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
    node=/dev/nvidia-rs-\$bdf
    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
    if [ -c \$node ]; then
        # The single first-open; its result is reported, never retried.
        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
        dmesg | grep "bringup note 4753" || true
        # PASS needs a clean open AND the exact stage-3 note for this BDF.
        # Literal match (-F): the BDF's dots are not wildcards.
        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
            verdict=PASS
        fi
    else
        echo GB202_R595_NO_NODE
        dmesg | grep "bringup note 4753" || true
    fi
else
    echo GB202_R595_INSMOD_FAIL
fi
echo GB202_R595_ATTEMPT_\$verdict
sync
poweroff -f
INIT
chmod +x "$FS/init"
(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
gzip -t "$OUT/initramfs.cpio.gz.tmp"
mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
echo "${GATE:-0}" > "$OUT/gate"
echo "$LEVEL" > "$OUT/level"
# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
# Keep the auditor's full report: it records `module_sha256` of the audited object. The
# tracked copy in reports/ is restored afterwards (the gate owns that file).
rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
    # there (committed or locally edited) and put it back afterwards.
    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
   407	    let mut h = Host::new();
   408	    h.regs.insert(NV_PGC6_SCI_SEC_TIMER_TIME_0, 0xffff_ffff);
   409	    h.regs.insert(NV_PGC6_SCI_SEC_TIMER_TIME_1, 0xffff_ffff);
   410	    assert_eq!(gb20x_set_current_time(&mut h, u64::MAX), None);
   411	    assert!(h.log.iter().all(|e| e.0 == 'R'));
   412	}
   413	
   414	#[test]
   415	fn sysmem_flush_is_programmed_hi_first_and_restorable() {
   416	    let mut h = Host::new();
   417	    h.regs
   418	        .insert(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, 0x1111_1100);
   419	    let pa = 0x0000_0001_2345_6700u64;
   420	    let prev = gb20x_program_sysmem_flush(&mut h, pa).unwrap();
   421	    assert_eq!(prev, (0x1111_1100, 0));
   422	    let w: Vec<_> = h
   423	        .log
   424	        .iter()
   425	        .filter(|e| e.0 == 'W')
   426	        .map(|e| (e.1, e.2))
   427	        .collect();
   428	    assert_eq!(
   429	        w,
   430	        [
   431	            (NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI, 1),
   432	            (NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, 0x2345_6700),
   433	        ]
   434	    );
   435	    gb20x_restore_sysmem_flush(&mut h, prev).unwrap();
   436	    assert_eq!(
   437	        h.regs[&NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO],
   438	        0x1111_1100
   439	    );
   440	    assert_eq!(h.regs[&NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI], 0);
   441	}
   442	
   443	#[test]
   444	fn sysmem_flush_rejects_unaligned_null_or_too_wide_addresses() {
   445	    let mut h = Host::new();
   446	    for pa in [0u64, 0x1000_0080, 1 << 52] {
   447	        assert!(gb20x_program_sysmem_flush(&mut h, pa).is_err(), "{pa:#x}");
   448	    }
   449	    assert!(h.log.iter().all(|e| e.0 != 'W'));
   450	}
583:    pub fn write(&mut self, offset: u32, value: u32) -> Result<(), i32> {
625:    pub fn write(&mut self, offset: u32, value: u32) -> Result<(), i32> {

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && nl -ba src/nvidia/arch/nvalloc/unix/src/osinit.c | sed -n '2127,2168p'; grep -nE 'gpuConstruct|gpuPreInit|REG_WR|FLD_WR|DisableInterrupt|SanityCheck|gpuPost' src/nvidia/src/kernel/gpu/gpu.c | head -170; grep -rn 'osInitNvMapping(' src/nvidia/arch | head -20; grep -nE 'logPut|put|bufferSize' src/common/uproc/os/common/include/libos_log.h | head -40; grep -rn 'libosLog.*Decode\\|libosLogAddLog' src | grep -vE 'kernel_gsp|\\.h:' | head -35" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2127	        RM_SET_ERROR(status, RM_INIT_SCALABILITY_FAILED);
  2128	        goto shutdown;
  2129	    }
  2130	
  2131	    // Boot GSP-RM proxy through COT command either via FSP or SEC2
  2132	    if (!IS_GSP_CLIENT(pGpu) && !IS_VIRTUAL(pGpu))
  2133	    {
  2134	        status.rmStatus = gpuBootGspRmProxy(pGpu);
  2135	        if (status.rmStatus != NV_OK)
  2136	        {
  2137	            NV_PRINTF(LEVEL_ERROR, "GSP-RM proxy boot command failed.\n");
  2138	            RM_SET_ERROR(status, RM_INIT_FIRMWARE_INIT_FAILED);
  2139	            goto shutdown;
  2140	        }
  2141	    }
  2142	
  2143	    RmDeterminePrimaryDevice(pGpu);
  2144	
  2145	    RmSetConsolePreservationParams(pGpu);
  2146	
  2147	    RmInitAcpiMethods(pOS, pSys, pGpu);
  2148	
  2149	    // This needs to run before GSP-RM is booted, or else it will timeout
  2150	    if (pGpu->getProperty(pGpu, PDB_PROP_GPU_CLKS_IN_TEGRA_SOC))
  2151	    {
  2152	        NV_PRINTF(LEVEL_INFO, "Enable Clocks to Max\n");
  2153	        RmEnableDeviceClks(nv);
  2154	    }
  2155	
  2156	    //
  2157	    // If GSP fw RM support is enabled then start the GSP microcode
  2158	    // (including the task running the full instance of the RM) and
  2159	    // exchange the necessary initial RPC messages before continuing
  2160	    // with GPU initialization here.
  2161	    //
  2162	    if (IS_GSP_CLIENT(pGpu))
  2163	    {
  2164	        status.rmStatus = kgspInitRm(pGpu, GPU_GET_KERNEL_GSP(pGpu), &gspFw);
  2165	        if (status.rmStatus != NV_OK)
  2166	        {
  2167	            NV_PRINTF(LEVEL_ERROR, "Cannot initialize GSP firmware RM\n");
  2168	            RM_SET_ERROR(status, RM_INIT_FIRMWARE_INIT_FAILED);
352:// gpuPostConstruct
359:gpuPostConstruct_IMPL
498:    rmStatus = gpuConstructEngineTable(pGpu);
617:NV_STATUS gpuConstruct_IMPL
676:    return gpuConstructPhysical(pGpu);
2064: * @brief Delete an engine from class DB only prior or on gpuPreInit stage.
2180:    NV_ASSERT_OK_OR_RETURN(gpuConstructUserRegisterAccessMap(pGpu));
4958:NV_STATUS gpuConstructEngineTable_IMPL
4972:                  "gpuConstructEngineTable: Could not allocate engine DB\n");
6252:    status = gpuJtVersionSanityCheck_HAL(pGpu);
7598:    NV_ASSERT_OK_OR_RETURN(gpuConstructDeviceInfoTable_HAL(pGpu));
src/nvidia/arch/nvalloc/unix/src/osinit.c:775:osInitNvMapping(
src/nvidia/arch/nvalloc/unix/src/osinit.c:2097:    osInitNvMapping(nv, &devicereference, &status);
262: * Libos print data is split between 4 input sections (all of which
src/nvidia/src/kernel/gpu/gpu_suspend.c:238:            libosLogUpdateTimerDelta(&pKernelGsp->logDecode, pTmr->sysTimerOffsetNs);
src/nvidia/src/kernel/gpu/pmu/kern_pmu.c:196:    libosLogCreateEx(&pKernelPmu->logDecode, "PMU");
src/nvidia/src/kernel/gpu/pmu/kern_pmu.c:199:    libosLogAddLogEx(&pKernelPmu->logDecode, pKernelPmu->pPrintBuf, pKernelPmu->printBufSize,
src/nvidia/src/kernel/gpu/pmu/kern_pmu.c:204:    libosLogInitEx(&pKernelPmu->logDecode, pKernelPmu->pLogElf, NV_TRUE, NV_TRUE, NV_TRUE, pKernelPmu->logElfSize);
src/nvidia/src/kernel/gpu/pmu/kern_pmu.c:227:    libosLogDestroy(&pKernelPmu->logDecode);
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:409:NvBool libosLogSymbolicateAddress(LIBOS_LOG_DECODE *logDecode, char *decodedLine,
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1136:static libosLogMetadata *_getLoggingMetadata(LIBOS_LOG_DECODE *logDecode, LIBOS_LOG_DECODE_LOG *pLog, NvU64 idx, const char **elfSectionName, NvU32 *logEntrySize, NvU32 *taskId)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1575:            if (pLogLocal->libosLogDecodeFlags & LIBOS_LOG_DECODE_LOG_FLAG_NVLOG_DISABLED)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1730:        if (pLog->libosLogDecodeFlags & LIBOS_LOG_DECODE_LOG_FLAG_NVLOG_DISABLED)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1756:                if ((pLog->libosLogDecodeFlags & LIBOS_LOG_DECODE_LOG_FLAG_NVLOG_DISABLED) ||
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1779:        if (pLog->libosLogDecodeFlags & LIBOS_LOG_DECODE_LOG_FLAG_NVLOG_DISABLED)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1842:        if (pLog->libosLogDecodeFlags & LIBOS_LOG_DECODE_LOG_FLAG_NVLOG_DISABLED)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1893: *  libosLogAddLog - Call once for each log buffer.
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1899:static void libosLogCreateGeneric(LIBOS_LOG_DECODE *logDecode)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1910:static void libosLogCreateExGeneric(LIBOS_LOG_DECODE *logDecode, const char *pSourceName)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1923:void libosLogCreate(LIBOS_LOG_DECODE *logDecode, LogPrinter *pLogPrinter)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1925:    libosLogCreateGeneric(logDecode);
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1928:void libosLogCreateEx(LIBOS_LOG_DECODE *logDecode, const char *pSourceName, LogPrinter *pLogPrinter)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1930:    libosLogCreateExGeneric(logDecode, pSourceName);
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1934:void libosLogCreate(LIBOS_LOG_DECODE *logDecode)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1936:    libosLogCreateGeneric(logDecode);
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1938:void libosLogCreateEx(LIBOS_LOG_DECODE *logDecode, const char *pSourceName)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1940:    libosLogCreateExGeneric(logDecode, pSourceName);
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1975: * When nvlog buffer are not merged for different GSP task, libosLogAddLog would initialize the
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1978: * When merge nvlog flag is set, libosLogAddLog will skip nvlog allocation. Instead this function
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:2100:void libosLogAddLogEx(LIBOS_LOG_DECODE *logDecode, void *buffer, NvU64 bufferSize, NvU32 gpuInstance, NvU32 gpuArch, NvU32 gpuImpl, const char *name, const char *elfSectionName, NvU32 libosLogDecodeFlags, void *buildId, NvU32 libosLogNvlogBufferVersion, NvU32 libosLogFlags)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:2120:    pLog->libosLogDecodeFlags  = libosLogDecodeFlags;
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:2134:    if (pLog->libosLogDecodeFlags & LIBOS_LOG_DECODE_LOG_FLAG_NVLOG_DISABLED)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:2226:void libosLogAddLog(LIBOS_LOG_DECODE *logDecode, void *buffer, NvU64 bufferSize, NvU32 gpuInstance, const char *name, const char *elfSectionName, NvU32 libosLogDecodeFlags, NvU32 libosLogNvlogBufferVersion, NvU32 libosLogFlags)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:2229:    libosLogAddLogEx(logDecode, buffer, bufferSize, gpuInstance, 0, 0, name, elfSectionName, libosLogDecodeFlags, NULL, libosLogNvlogBufferVersion, libosLogFlags);
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:2306:void libosLogInitGspMergedLogResolver(LIBOS_LOG_DECODE *logDecode, void *elf, NvU64 elfSize, NvU32 gpuArch, NvU32 gpuImpl)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:2322:        libosLogInitLogBuffer(&logDecode->mergedLogResolver[LIBOS_LOG_TASK_GSP_KERNEL],
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:2329:        libosLogInitLogBuffer(&logDecode->mergedLogResolver[i+2], &image, pTaskLogInfos[i].prefix, pTaskLogInfos[i].elf_section_name);
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:2333:void libosLogInit(LIBOS_LOG_DECODE *logDecode, void *elf, NvU64 elfSize)
src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:2393:            libosLogInitLogBuffer(&logDecode->log[i], &image, NULL, NULL);

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && nl -ba src/nvidia/arch/nvalloc/unix/src/osinit.c | sed -n '775,1045p' | grep -E 'gpu|Gpu|WR32|REG_WR|intr|Interrupt|Mapping|[Ii]nitialize' | head -110; nl -ba src/nvidia/src/kernel/gpu/gpu.c | sed -n '359,616p' | grep -E '\\(|WR32|REG_WR' | head -145; grep -nE 'putPtr|putIndex|buffer\\[0\\]|pBuffer\\[0\\]|bufferSize.*2|pLog->.*[Mm]ask' src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c | head -70" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   775	osInitNvMapping(
   781	    OBJGPU *pGpu;
   783	    GPUATTACHARG *gpuAttachArg;
   790	    NV_PRINTF(LEVEL_INFO, "osInitNvMapping:\n");
   792	    // allocate the next available gpu device number
   793	    status->rmStatus = gpumgrAllocGpuInstance(pDeviceReference);
   796	        NV_PRINTF(LEVEL_ERROR, "*** Cannot get valid gpu instance\n");
   802	    status->rmStatus = rmGpuLockAlloc(*pDeviceReference);
   810	    // attach default single-entry broadcast device for this gpu
   811	    status->rmStatus = gpumgrCreateDevice(&deviceInstance, NVBIT(*pDeviceReference), NULL);
   814	        NV_PRINTF(LEVEL_ERROR, "*** Cannot attach bc gpu\n");
   817	        rmGpuLockFree(*pDeviceReference);
   822	    gpuAttachArg = portMemAllocNonPaged(sizeof(GPUATTACHARG));
   823	    if (gpuAttachArg == NULL)
   825	        NV_PRINTF(LEVEL_ERROR, "*** Cannot allocate gpuAttachArg\n");
   828	        rmGpuLockFree(*pDeviceReference);
   832	    portMemSet(gpuAttachArg, 0, sizeof(GPUATTACHARG));
   836	        gpuAttachArg->socDeviceArgs.specified = NV_TRUE;
   838	        RmSetSocDispDeviceMappings(gpuAttachArg, nv);
   840	        RmSetSocDpauxDeviceMappings(gpuAttachArg, nv);
   842	        RmSetSocHdacodecDeviceMappings(gpuAttachArg, nv);
   844	        RmSetSocMipiCalDeviceMappings(gpuAttachArg, nv);
   846	        gpuAttachArg->socDeviceArgs.socChipId0 = nv->disp_sw_soc_chip_id;
   848	        gpuAttachArg->socDeviceArgs.iovaspaceId = nv->iovaspace_id;
   852	        gpuAttachArg->fbPhysAddr      = nv->fb->cpu_address;
   853	        gpuAttachArg->fbBaseAddr      = (GPUHWREG*) 0; // not mapped
   854	        gpuAttachArg->devPhysAddr     = nv->regs->cpu_address;
   855	        gpuAttachArg->regBaseAddr     = (GPUHWREG*) nv->regs->map;
   856	        gpuAttachArg->intLine         = 0;             // don't know yet
   857	        gpuAttachArg->instPhysAddr    = nv->bars[NV_GPU_BAR_INDEX_IMEM].cpu_address;
   858	        gpuAttachArg->instBaseAddr    = (GPUHWREG*) 0; // not mapped
   860	        gpuAttachArg->regLength       = nv->regs->size;
   861	        gpuAttachArg->fbLength        = nv->fb->size;
   862	        gpuAttachArg->instLength      = nv->bars[NV_GPU_BAR_INDEX_IMEM].size;
   864	        gpuAttachArg->iovaspaceId     = nv->iovaspace_id;
   865	        gpuAttachArg->cpuNumaNodeId   = nv->cpu_numa_node_id;
   877	    // in gpuBindHal function later.
   881	        gpuAttachArg->nvDomainBusDeviceFunc = nv_encode_pci_info(&nv->pci_info);
   884	    gpuAttachArg->bRequestFwClientRm = nv->request_fw_client_rm;
   886	    gpuAttachArg->pOsAttachArg    = (void *)nv;
   888	    // use gpu manager to attach gpu
   889	    status->rmStatus = gpumgrAttachGpu(*pDeviceReference, gpuAttachArg);
   890	    portMemFree(gpuAttachArg);
   893	        gpumgrDestroyDevice(deviceInstance);
   895	        NV_PRINTF(LEVEL_ERROR, "*** Cannot attach gpu\n");
   897	        rmGpuLockFree(*pDeviceReference);
   902	    pGpu = gpumgrGetGpu(*pDeviceReference);
   908	    pGpu->busInfo.IntLine = nv->interrupt_line;
   912	        pGpu->registerAccess.gpuFbAddr = (GPUHWREG*) nv->fb->map;
   913	        pGpu->busInfo.gpuPhysFbAddr = nv->fb->cpu_address;
   916	    // set default parent gpu
   917	    gpumgrSetParentGPU(pGpu, pGpu);
   921	              pGpu->deviceMappings[SOC_DEV_MAPPING_DISP].gpuNvAddr);
   923	              "NV fb using linear address  : 0x%p\n", pGpu->registerAccess.gpuFbAddr);
   925	    pGpu->setProperty(pGpu, PDB_PROP_GPU_ALTERNATE_TREE_HANDLE_LOCKLESS, NV_TRUE);
   927	    if (osReadRegistryDword(pGpu,
   932	            pGpu->setProperty(pGpu, PDB_PROP_GPU_ALTERNATE_TREE_HANDLE_LOCKLESS, NV_FALSE);
   938	        pGpu->setProperty(pGpu, PDB_PROP_GPU_ALLOW_PAGE_RETIREMENT, NV_TRUE);
   943	            pGpu->setProperty(pGpu, PDB_PROP_GPU_ALLOW_PAGE_RETIREMENT, NV_TRUE);
   963	            KernelMemorySystem *pKernelMemorySystem = GPU_GET_KERNEL_MEMORY_SYSTEM(pGpu);
   964	            MemoryManager *pMemoryManager = GPU_GET_MEMORY_MANAGER(pGpu);
   980	        pGpu->setProperty(pGpu, PDB_PROP_GPU_DISP_PB_REQUIRES_SMMU_BYPASS, NV_FALSE);
   984	        pGpu->setProperty(pGpu, PDB_PROP_GPU_DISP_PB_REQUIRES_SMMU_BYPASS, NV_TRUE);
   987	    if (pGpu->getProperty(pGpu, PDB_PROP_GPU_TRIGGER_PCIE_FLR))
   992	    if (pGpu->getProperty(pGpu, PDB_PROP_GPU_IS_SOC_SDM))
  1000	    OBJGPU *pGpu
  1009	        return clInitPcie(pGpu, pCl);
  1019	    OBJGPU *pGpu
  1025	    return clTeardownPcie(pGpu, pCl);
  1035	    OBJGPU             *pGpu      = gpumgrGetGpu(deviceReference);
  1038	    PORT_UNREFERENCED_VARIABLE(pGpu);
   360	(
   367	    gpumgrAddDeviceInstanceToGpus(NVBIT(pGpu->gpuInstance));
   369	    rmStatus = regAccessConstruct(&pGpu->registerAccess, pGpu);
   370	    if (rmStatus != NV_OK)
   372	        NV_PRINTF(LEVEL_ERROR,
   377	    if (IS_VIRTUAL(pGpu))
   383	        NvU32 config = GPU_REG_RD32(pGpu, NV_PMC_BOOT_1);
   384	        if (FLD_TEST_DRF(_PMC, _BOOT_1, _VGPU, _VF, config))
   394	    pGpu->sriovState.virtualRegPhysOffset = gpuGetVirtRegPhysOffset_HAL(pGpu);
   397	    gpuInitChipInfo(pGpu);
   398	    pGpu->setProperty(pGpu, PDB_PROP_GPU_IS_SOC_SDM, gpuIsSocSdmEnabled_HAL(pGpu));
   401	    // gpuInitRegistryOverrides() must be called before the child engines
   406	    gpuInitRegistryOverrides_HAL(pGpu);
   407	    gpuInitInstLocOverrides_HAL(pGpu);
   409	    NV_ASSERT_OK_OR_RETURN(gpuPrivSecInitRegistryOverrides(pGpu));
   415	    rmStatus = gpuDetermineVirtualMode(pGpu);
   416	    if (rmStatus != NV_OK)
   419	    pGpu->setProperty(pGpu, PDB_PROP_GPU_MOVE_CTX_BUFFERS_TO_PMA,
   420	        gpuIsCtxBufAllocInPmaSupported_HAL(pGpu));
   426	    if (pGpu->hPci == NULL && !pGpu->bIsSOC)
   432	        _gpuInitPciHandle(pGpu);
   439	    pGpu->sriovState.virtualRegPhysOffset = gpuGetVirtRegPhysOffset_HAL(pGpu);
   441	    NV_ASSERT_OK_OR_RETURN(
   442	        _gpuChildrenPresentInit(pGpu));
   447	    rmStatus = _gpuCreateEngineOrderList(pGpu);
   448	    if ( rmStatus != NV_OK )
   451	    gpuBuildClassDB(pGpu);
   458	    timeoutInitializeGpuDefault(&pGpu->timeoutData, pGpu);
   461	    if (!IsAMODEL(pGpu))
   466	    if (hypervisorIsVgxHyper() || IS_VIRTUAL(pGpu))
   468	        vgpuInitRegistryOverWrite(pGpu);
   471	    if (hypervisorIsVgxHyper())
   473	        pGpu->setProperty(pGpu, PDB_PROP_GPU_IS_VIRTUALIZATION_MODE_HOST_VGPU, NV_TRUE);
   476	    gpuApplySchedulerPolicy(pGpu);
   478	    // create core objects (i.e. bif)
   479	    rmStatus = gpuCreateChildObjects(pGpu, /* bConstructEarly */ NV_TRUE);
   480	    if (rmStatus != NV_OK)
   483	    gpuGetIdInfo_HAL(pGpu);
   484	    gpuUpdateIdInfo_HAL(pGpu);
   486	    _gpuInitPhysicalRmApi(pGpu);
   490	    gpuDeterminePersistantIllumSettings(pGpu);
   494	    _setPlatformNoHostbridgeDetect(NV_TRUE);
   498	    rmStatus = gpuConstructEngineTable(pGpu);
   499	    if (rmStatus != NV_OK)
   501	    rmStatus = gpuUpdateEngineTable(pGpu);
   502	    if (rmStatus != NV_OK)
   506	    rmStatus = gpuCreateChildObjects(pGpu, /* bConstructEarly */ NV_FALSE);
   507	    if (rmStatus != NV_OK)
   521	    gpuClearFbhubPoisonIntrForBug2924523_HAL(pGpu);
   523	    if (IS_SIMULATION(pGpu) && !IS_VIRTUAL(pGpu))
   527	        // and vgpuCreateObject(for VGPU static info) as the self hosted detection mechanism
   528	        // in VF depends on them. But in SCSIM(SIM_BUILD) it is required to be called
   529	        // before vgpuCreateObject(from where initRpcInfrastructure_VGPU is called) in PF
   533	        gpuDetermineSelfHostedMode_HAL(pGpu);
   536	    if (
   537	        IS_VIRTUAL(pGpu))
   539	        if (IS_VGPU_GSP_PLUGIN_OFFLOAD_ENABLED(pGpu) && IS_VIRTUAL_WITH_SRIOV(pGpu))
   541	            KernelBus *pKernelBus  = GPU_GET_KERNEL_BUS(pGpu);
   543	#if defined(NV_UNIX)
   546	            if (pAttachArg->instLength == 0)
   550	            if (kbusIsPhysicalBar2InitPagetableEnabled(pKernelBus))
   553	                NV_ASSERT_OK_OR_RETURN(kbusBar2BootStrapInPhysicalMode_HAL(pGpu, pKernelBus));
   557	        rmStatus = vgpuCreateObject(pGpu);
   558	        if (rmStatus != NV_OK)
   560	            if (NV_ERR_LIB_RM_VERSION_MISMATCH == rmStatus)
   562	                nvErrorLog_va(pGpu, VGPU_START_ERROR,
   569	    gpuGetHwDefaults(pGpu);
   572	    OBJCL *pCl  = SYS_GET_CL(SYS_GET_INSTANCE());
   573	    if (pCl != NULL)
   575	        clInitPropertiesFromRegistry(pGpu, pCl);
   579	    if (gpuIsCacheOnlyModeEnabled(pGpu))
   581	        gpuSetCacheOnlyModeOverrides_HAL(pGpu);
   585	    gpuDumpCallbackRegister(pGpu);
   590	#if RMCFG_FEATURE_GSPRM_BULLSEYE || defined(GSPRM_BULLSEYE_ENABLE)
   591	    if (IS_GSP_CLIENT(pGpu))
   593	        OBJSYS *pSys = SYS_GET_INSTANCE();
   594	        instrumentationmanagerRegisterBuffer(pSys->pInstrumentationManager, GFID_TASK_RM,
   596	        for (NvU32 gfid = 1; gfid <= MAX_PARTITIONS_WITH_GFID; gfid++)
   598	            instrumentationmanagerRegisterBuffer(pSys->pInstrumentationManager, gfid,
   606	    gpuRefreshRecoveryAction_HAL(pGpu, NV_TRUE);
   608	    ConfidentialCompute  *pCC = GPU_GET_CONF_COMPUTE(pGpu);
   609	    if (pCC != NULL)
   611	        NV_CHECK_OR_RETURN(LEVEL_ERROR, confComputeTestPlatformSupport_HAL(pGpu, pCC) == NV_OK, NV_ERR_INVALID_STATE);
2100:void libosLogAddLogEx(LIBOS_LOG_DECODE *logDecode, void *buffer, NvU64 bufferSize, NvU32 gpuInstance, NvU32 gpuArch, NvU32 gpuImpl, const char *name, const char *elfSectionName, NvU32 libosLogDecodeFlags, void *buildId, NvU32 libosLogNvlogBufferVersion, NvU32 libosLogFlags)
2226:void libosLogAddLog(LIBOS_LOG_DECODE *logDecode, void *buffer, NvU64 bufferSize, NvU32 gpuInstance, const char *name, const char *elfSectionName, NvU32 libosLogDecodeFlags, NvU32 libosLogNvlogBufferVersion, NvU32 libosLogFlags)

exec
/bin/bash -lc "grep -rnE 'UCODE_LIBOS_PRINT|UcodeLibosPrint' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel | head -30; ls -lh target/vm-gb202-oracle/root/nvidia.ko target/ext/ogkm-oracle/kernel-open/nvidia.ko; for f in target/vm-gb202-oracle/root/nvidia.ko target/ext/ogkm-oracle/kernel-open/nvidia.ko; do if test -f \""'$f"; then strings "$f" | grep -m3 '"'NVORACLE flush'; fi; done; grep -nE 'fn allocate\\(|struct DmaBuffer' src/nvidia/kernel/gsp_bringup.rs; ls /lib/firmware/nvidia/595.99.02/" in /mnt/6tb/nvdriver
 succeeded in 186ms:
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1133:_kgspRpcUcodeLibosPrint
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1436:            case NV_VGPU_MSG_EVENT_UCODE_LIBOS_PRINT:
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1531:        case NV_VGPU_MSG_EVENT_UCODE_LIBOS_PRINT:
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1532:            nvStatus = _kgspRpcUcodeLibosPrint(pGpu, pRpc);
-rw-rw-r-- 1 darask darask 36M Dec  4 13:34 target/ext/ogkm-oracle/kernel-open/nvidia.ko
-rw-rw-r-- 1 darask darask 36M Dec  4 13:34 target/vm-gb202-oracle/root/nvidia.ko
NVRM: NVORACLE flush lo 0x%x hi 0x%x
NVRM: NVORACLE flush lo 0x%x hi 0x%x
301:    fn allocate() -> Result<Self, i32> {
361:struct DmaBuffer {
370:    fn allocate(dma: &mut LinuxDma, bytes: u64) -> Result<Self, i32> {
gsp_ga10x.bin
gsp_tu10x.bin

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '360,407p;2064,2136p'; nl -ba src/nvidia/kernel/gpu.rs | sed -n '614,641p'; grep -nEi 'gsp|fbhub' reports/blackwell-rtxpro6000-resume.md | tail -15" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   360	
   361	struct DmaBuffer {
   362	    backing: Backing,
   363	    mapping: DeviceMapping,
   364	    /// Set once `unmap` succeeded, so a buffer handed back after a failed free retries
   365	    /// only the free (the C adapter rejects a second unmap; Codex K5).
   366	    unmapped: bool,
   367	}
   368	
   369	impl DmaBuffer {
   370	    fn allocate(dma: &mut LinuxDma, bytes: u64) -> Result<Self, i32> {
   371	        let backing = dma.allocate(bytes, 0x1000).map_err(|e| e.0)?;
   372	        let mapping = match dma.map(&backing) {
   373	            Ok(m) => m,
   374	            Err(e) => {
   375	                let _ = dma.release(&backing);
   376	                return Err(e.0);
   377	            }
   378	        };
   379	        Ok(Self {
   380	            backing,
   381	            mapping,
   382	            unmapped: false,
   383	        })
   384	    }
   385	
   386	    fn release(self, dma: &mut LinuxDma) {
   387	        let _ = self.try_release(dma);
   388	    }
   389	
   390	    /// Unmaps and frees; on failure hands the buffer back so its owner keeps it (and the
   391	    /// DMA context it belongs to) instead of losing the descriptor.
   392	    fn try_release(mut self, dma: &mut LinuxDma) -> Result<(), Self> {
   393	        if !self.unmapped {
   394	            if dma.unmap(&self.backing, &self.mapping).is_err() {
   395	                return Err(self);
   396	            }
   397	            self.unmapped = true;
   398	        }
   399	        dma.release(&self.backing).map_err(|_| self)
   400	    }
   401	}
   402	
   403	/// Releases the buffer in `slot`, if any. A buffer that fails to release goes back into
   404	/// `slot`; returns whether the slot ended up empty.
   405	#[inline(never)]
   406	fn release_slot(slot: &mut Option<DmaBuffer>, dma: &mut LinuxDma) -> bool {
   407	    match slot.take() {
  2064	            None => Some((self.pages.get(off / 0x1000)?.as_ref()?, off % 0x1000)),
  2065	        }
  2066	    }
  2067	    /// Bytes from `off` to the end of its buffer.
  2068	    fn run(&self, off: usize) -> usize {
  2069	        match self.buf {
  2070	            Some(_) => self.len - off,
  2071	            None => 0x1000 - off % 0x1000,
  2072	        }
  2073	    }
  2074	}
  2075	
  2076	impl QueueMem for DmaQueueMem<'_> {
  2077	    fn len(&self) -> usize {
  2078	        self.len
  2079	    }
  2080	    fn rd32(&mut self, off: usize) -> Option<u32> {
  2081	        if off + 4 > self.len || off % 4 != 0 {
  2082	            return None;
  2083	        }
  2084	        let (b, o) = self.at(off)?;
  2085	        let (backing, mapping) = (b.backing, b.mapping);
  2086	        unsafe { self.dma.read_shared_word(&backing, &mapping, o as u64) }.ok()
  2087	    }
  2088	    fn wr32(&mut self, off: usize, v: u32) -> Option<()> {
  2089	        if off + 4 > self.len || off % 4 != 0 {
  2090	            return None;
  2091	        }
  2092	        let (b, o) = self.at(off)?;
  2093	        let (backing, mapping) = (b.backing, b.mapping);
  2094	        unsafe { self.dma.write_shared_word(&backing, &mapping, o as u64, v) }.ok()
  2095	    }
  2096	    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {
  2097	        if off + dst.len() > self.len {
  2098	            return None;
  2099	        }
  2100	        let mut done = 0;
  2101	        while done < dst.len() {
  2102	            let n = self.run(off + done).min(dst.len() - done);
  2103	            let (b, o) = self.at(off + done)?;
  2104	            let backing = b.backing;
  2105	            unsafe { self.dma.read_backing(&backing, o as u64, &mut dst[done..done + n]) }.ok()?;
  2106	            done += n;
  2107	        }
  2108	        Some(())
  2109	    }
  2110	    fn write(&mut self, off: usize, src: &[u8]) -> Option<()> {
  2111	        if off + src.len() > self.len {
  2112	            return None;
  2113	        }
  2114	        let mut done = 0;
  2115	        while done < src.len() {
  2116	            let n = self.run(off + done).min(src.len() - done);
  2117	            let (b, o) = self.at(off + done)?;
  2118	            let backing = b.backing;
  2119	            unsafe { self.dma.write_backing(&backing, o as u64, &src[done..done + n]) }.ok()?;
  2120	            done += n;
  2121	        }
  2122	        Some(())
  2123	    }
  2124	    fn fence(&mut self) {
  2125	        match self.buf {
  2126	            Some(b) => {
  2127	                let _ = self.dma.flush_backing(&b.backing);
  2128	            }
  2129	            // Every page: non-coherent ARM64 needs each one cleaned.
  2130	            None => {
  2131	                for b in self.pages.iter().flatten() {
  2132	                    let _ = self.dma.flush_backing(&b.backing);
  2133	                }
  2134	            }
  2135	        }
  2136	    }
   614	            return Err(-19);
   615	        }
   616	        let pci = unsafe { (*self.gpu.raw.as_ptr()).pci.as_ptr() };
   617	        let mut value = 0;
   618	        let status = unsafe { nv_rs_pci_read32(pci, u64::from(offset), &mut value) };
   619	        if status == 0 {
   620	            Ok(value)
   621	        } else {
   622	            Err(status)
   623	        }
   624	    }
   625	    pub fn write(&mut self, offset: u32, value: u32) -> Result<(), i32> {
   626	        if self.gpu.removed() {
   627	            return Err(-19);
   628	        }
   629	        let pci = unsafe { (*self.gpu.raw.as_ptr()).pci.as_ptr() };
   630	        match unsafe { nv_rs_pci_write32(pci, u64::from(offset), value) } {
   631	            0 => Ok(()),
   632	            error => Err(error),
   633	        }
   634	    }
   635	}
   636	impl nv_rs_core::gpu::registers::RegisterIo for GpuRegisters {
   637	    fn read32(&mut self, offset: u32) -> Result<u32, nv_rs_abi::NvStatus> {
   638	        self.read(offset).map_err(|_| nv_rs_abi::NvStatus(0xffff))
   639	    }
   640	    fn write32(&mut self, offset: u32, value: u32) -> Result<(), nv_rs_abi::NvStatus> {
   641	        self.write(offset, value)
127:      real `GspSystemInfo`/registry payloads yet). The allocation/teardown code behind the
132:    - Found, not changed: the existing kernel boot calls `gsp_transport::execute_gsp_boot`,
133:      which hard-codes `GspAbiVersion::R580`, so `gsp_abi=620` boots were framed as R580.
134:  - Done 2026-12-03: **FSP channel + boot-command structures** (`gsp_fsp.rs`, offline):
138:    GB202, not GH100's 0x200bc), GSP target-mask check, `NVDM_PAYLOAD_COT` (v2, 860 B,
139:    sig 96 / pkey 97 on GB20x), `GSP_FMC_BOOT_PARAMS` (0x58 B). Oracle: 595's own
145:    margin); (2) GB202 FMC / GSP-RM-boot ucode extraction from 595 bindata
146:    (`kgspGetBinArchiveGspRmFmcGfwProdSigned_GB202`, `..GspRmBoot_GB202`) + licence;
148:    lockdown / FMC-error checks; GH100/GB `kgspResetHw`; (4) real `GspSystemInfo` /
156:  `gsp_rpc.rs`/`gsp_image.rs`/`gsp_transport.rs`/`kernel/gsp_bringup.rs`/`rmapi_node.c`,
157:  new `gsp_queues.rs`, `gsp_boot_args.rs`, `gsp_msgq.rs` (+ `gsp_msgq/tests.rs`),
158:  `gsp_boot_r595.rs` (+ tests), `gsp_fsp.rs` (+ tests), R595 path in `kernel/gsp_bringup.rs`,
159:  `tools/oracle_gsp_595.py`, `reports/oracle-gsp-595.json`, `tools/blackwell/{h2d_sweep.c,gpu_busy.c,link_watch.sh}`.
189:5. Then resume phase 1 (offline): `GspAbiVersion::R595` + `tools/oracle_gsp_595.py`,
190:   FSP COT boot path, GH100/GB `kgspResetHw`, 595 userspace ABI deltas.

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '1130,1167p;1422,1451p;6094,6119p'; grep -nE 'writePointer|writeIndex|logged|pBuffer|->put|->buffer\\[' src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c | head -75; find src -iname '*logdecode*.h'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
  1165	)
  1166	{
  1167	    RPC_PARAMS(vgpu_gsp_plugin_triggered, _v17_00);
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
1209: * pLog->putIter points to the start of the entry last successfully extracted.
1234:        i = pLog->putIter;
1236:        if (pLog->putIter == pLog->previousPut)
1253:        if (previousPut + log_entries < pLog->putCopy)
1254:            previousPut = pLog->putCopy - log_entries;
1292:                pLog->putIter - previousPut, pLog->gpuInstance, logDecode->sourceName,
1293:                pLog->taskPrefix, pLog->putIter, pLog->previousPut);
1300:            pLog->putIter, pLog->previousPut);
1301:        pLog->putIter -= logEntrySize;
1329:    pLog->putIter = i;
1335:        "**** Buffer wrapped. Lost %lld entries from GPU %d %s-%s ****\n", pLog->putIter - pLog->previousPut,
1373:        pLog->putIter = pLog->putCopy;
1440:    NVLOG_BUFFER *pNvLogBuffer = NvLogLogger.pBuffers[pLog->hNvLogNoWrap];
1444:    NvU64 putOffset                    = pLog->putCopy * sizeof(NvU64) + sizeof(NvU64);
1484:    *(NvU64 *)(pNoWrapBuf->data) = pLog->putCopy + (pLog->preservedNoWrapPos-NV_OFFSETOF(LIBOS_LOG_NVLOG_BUFFER, data)-sizeof(NvU64)) / sizeof(NvU64);
1491:    NVLOG_BUFFER *pNvLogBuffer = NvLogLogger.pBuffers[pLog->hNvLogWrap];
1496:    NvU64 putOffset                  = pLog->putCopy * sizeof(NvU64) + sizeof(NvU64);
1500:    NvU64 putOffsetWrapped           = (pLog->putCopy % logEntries) * sizeof(NvU64) + sizeof(NvU64);
1528:    *(NvU64 *)(pWrapBuf->data) = pLog->putCopy;
1535:    NVLOG_BUFFER *pNvLogBuffer = NvLogLogger.pBuffers[pLog->hNvLogWrap];
1539:    NvU64 putOffset                  = pLog->putCopy * sizeof(NvU64) + sizeof(NvU64);
1581:            if (previousPutLocal + numLogEntriesLocal < pLogLocal->putCopy)
1582:                previousPutLocal = pLogLocal->putCopy - numLogEntriesLocal;
1584:            if (pLogLocal->putIter <= previousPutLocal)
1587:            NvU64 lastEntryTimestampIndex = (pLogLocal->putIter - 1) % numLogEntriesLocal + 1;
1602:        NvU64 lastEntryMetaIndex = (pLog->putIter - 2) % numLogEntries + 1;
1617:        pLog->putIter -= logEntrySize;
1619:        if (pLog->putIter <= previousPut)
1624:        NvU64 lastEntryStartOffset = (pLog->putIter % numLogEntries + 1) * sizeof(NvU64);
1735:        pLog->putIter = pLog->putCopy;
1749:        bNvLogNoWrap = libosCopyLogToMergeNvlog_Nowrap(logDecode, NvLogLogger.pBuffers[hNvLogNoWrap], totalNumNewEntries);
1767:        libosCopyLogToMergeNvlog_Wrap(logDecode, NvLogLogger.pBuffers[hNvLogWrap], totalNumNewEntries);
1819:        if (NvLogLogger.pBuffers[i] != NULL)
1821:            NVLOG_BUFFER *pNvLogBuffer = NvLogLogger.pBuffers[i];
1848:            NVLOG_BUFFER *pNvLogBuffer = NvLogLogger.pBuffers[hNvlog];
1867:            NVLOG_BUFFER *pNvLogBuffer = NvLogLogger.pBuffers[hNvlog];
1993:    const NvU32 libosNoWrapBufferFlags =
2000:    const NvU32 libosWrapBufferFlags =
2030:            LIBOS_LOG_NVLOG_BUFFER_SIZE(mergedBufferSize), libosNoWrapBufferFlags,
2037:                (LIBOS_LOG_NVLOG_BUFFER *) NvLogLogger.pBuffers[hNvLogNoWrap]->data,
2045:            NvLogLogger.pBuffers[hNvLogNoWrap]->pos = NV_OFFSETOF(LIBOS_LOG_NVLOG_BUFFER, data) + sizeof(NvU64); // offset to account for LIBOS buffer header and put pointer
2055:        preservedNoWrapPos = NvLogLogger.pBuffers[hNvLogNoWrap]->pos;
2061:        LIBOS_LOG_NVLOG_BUFFER_SIZE(mergedBufferSize), libosWrapBufferFlags,
2067:            (LIBOS_LOG_NVLOG_BUFFER *) NvLogLogger.pBuffers[hNvLogWrap]->data,
2075:        NvLogLogger.pBuffers[hNvLogWrap]->pos = NV_OFFSETOF(LIBOS_LOG_NVLOG_BUFFER, data) + sizeof(NvU64); // offset to account for LIBOS buffer header and put pointer
2118:    pLog->putCopy              = 0;
2119:    pLog->putIter              = 0;
2142:    const NvU32 libosNoWrapBufferFlags =
2149:    const NvU32 libosWrapBufferFlags =
2169:            LIBOS_LOG_NVLOG_BUFFER_SIZE(bufferSize), libosNoWrapBufferFlags,
2176:                (LIBOS_LOG_NVLOG_BUFFER *) NvLogLogger.pBuffers[pLog->hNvLogNoWrap]->data,
2184:            NvLogLogger.pBuffers[pLog->hNvLogNoWrap]->pos = NV_OFFSETOF(LIBOS_LOG_NVLOG_BUFFER, data) + sizeof(NvU64); // offset to account for LIBOS buffer header and put pointer
2196:        pLog->preservedNoWrapPos = NvLogLogger.pBuffers[pLog->hNvLogNoWrap]->pos;
2202:        bufferSize + NV_OFFSETOF(LIBOS_LOG_NVLOG_BUFFER, data), libosWrapBufferFlags,
2208:            (LIBOS_LOG_NVLOG_BUFFER *) NvLogLogger.pBuffers[pLog->hNvLogWrap]->data,
2216:        NvLogLogger.pBuffers[pLog->hNvLogWrap]->pos = NV_OFFSETOF(LIBOS_LOG_NVLOG_BUFFER, data) + sizeof(NvU64); // offset to account for LIBOS buffer header and put pointer
2429:        LIBOS_LOG_NVLOG_BUFFER *pNoWrapBuf = (LIBOS_LOG_NVLOG_BUFFER *) NvLogLogger.pBuffers[logDecode->log[i].hNvLogNoWrap]->data;
2430:        LIBOS_LOG_NVLOG_BUFFER *pWrapBuf = (LIBOS_LOG_NVLOG_BUFFER *) NvLogLogger.pBuffers[logDecode->log[i].hNvLogWrap]->data;
2578:NvU32 libosLogGetDataSize(LIBOS_LOG_NVLOG_BUFFER *pLibosBuf, NVLOG_BUFFER *pBuffer)
2597:    return pBuffer->size - libosLogDataOffset;
src/common/uproc/os/common/include/liblogdecode.h

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && grep -n -A22 '// gpuClearFbhubPoison\\|// gpuRefreshRecoveryAction' generated/g_gpu_nvoc.c | head -70 && grep -rnE '"'^gpuRefreshRecoveryAction_|''^gpuClearFbhubPoisonIntr|''^intrConstructEngine|''^kbifConstructEngine|''^kbusConstructEngine|''^tmrConstructEngine'"' src/kernel/gpu | head -55; grep -rnE 'ConstructEngine_IMPL|ConstructEngine_KERNEL' src/kernel/gpu/intr | head -10" in /mnt/6tb/nvdriver
 succeeded in 0ms:
1126:    // gpuRefreshRecoveryAction -- halified (2 hals) body
1127-    if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
1128-    {
1129-        pThis->__gpuRefreshRecoveryAction__ = &gpuRefreshRecoveryAction_d44104;
1130-    }
1131-    // default
1132-    else
1133-    {
1134-        pThis->__gpuRefreshRecoveryAction__ = &gpuRefreshRecoveryAction_KERNEL;
1135-    }
1136-
1137-    // gpuPowerOff -- halified (3 hals) body
1138-    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
1139-    {
1140-        pThis->__gpuPowerOff__ = &gpuPowerOff_395e98;
1141-    }
1142-    else
1143-    {
1144-        if (( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000300UL) )) /* ChipHal: GB20B | GB20C */ 
1145-        {
1146-            pThis->__gpuPowerOff__ = &gpuPowerOff_GB20B;
1147-        }
1148-        // default
--
2044:    // gpuClearFbhubPoisonIntrForBug2924523 -- halified (2 hals) body
2045-    if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x04000400UL) )) /* ChipHal: GA100 | GH100 */ 
2046-    {
2047-        pThis->__gpuClearFbhubPoisonIntrForBug2924523__ = &gpuClearFbhubPoisonIntrForBug2924523_GA100;
2048-    }
2049-    // default
2050-    else
2051-    {
2052-        pThis->__gpuClearFbhubPoisonIntrForBug2924523__ = &gpuClearFbhubPoisonIntrForBug2924523_ac1694;
2053-    }
2054-
2055-    // gpuCheckIfFbhubPoisonIntrPending -- halified (2 hals) body
2056-    if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x04000400UL) )) /* ChipHal: GA100 | GH100 */ 
2057-    {
2058-        pThis->__gpuCheckIfFbhubPoisonIntrPending__ = &gpuCheckIfFbhubPoisonIntrPending_GA100;
2059-    }
2060-    // default
2061-    else
2062-    {
2063-        pThis->__gpuCheckIfFbhubPoisonIntrPending__ = &gpuCheckIfFbhubPoisonIntrPending_d69453;
2064-    }
2065-
2066-    // gpuGetSriovCaps -- halified (3 hals) body
src/kernel/gpu/arch/ampere/kern_gpu_ga100.c:56:gpuClearFbhubPoisonIntrForBug2924523_GA100
src/kernel/gpu/intr/intr.c:782:intrConstructEngine_IMPL
src/kernel/gpu/bif/kernel_bif.c:68:kbifConstructEngine_IMPL
src/kernel/gpu/bus/kern_bus.c:49:kbusConstructEngine_IMPL(OBJGPU *pGpu, KernelBus *pKernelBus, ENGDESCRIPTOR engDesc)
src/kernel/gpu/timer/timer.c:49:tmrConstructEngine_IMPL
src/kernel/gpu/gpu.c:7285:gpuRefreshRecoveryAction_KERNEL
src/kernel/gpu/intr/intr.c:782:intrConstructEngine_IMPL

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && grep -rn 'gpumgrAttachGpu_IMPL\\|gpumgrAttachGpu(' src/nvidia/src/kernel/gpu_mgr | head; grep -nEi 'read.*Write|pGpu|REG_WR|write' src/nvidia/arch/nvalloc/unix/src/osinit.c | grep -B3 -A10 'RmSetupRegisters' | head -40; grep -n 'nv_pci_probe\\|nv_set_bus_master\\|nv_check_pci_config_space\\|nv_disable_vga\\|nv_init_device' kernel-open/nvidia/nv-pci.c | head -55; grep -nE 'nv_.*interrupt|nv_.*vga|nv_.*msix' kernel-open/nvidia/nv.c | head -85" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/kernel/gpu_mgr/gpu_mgr.c:1512:gpumgrAttachGpu(NvU32 gpuInstance, GPUATTACHARG *pAttachArg)
1771:nv_pci_probe
2058:        NV_DEV_PRINTF(NV_DBG_INFO, nv, "GPU is lost, skipping nv_pci_probe\n");
2190:     * Do not add code after this line which can fail nv_pci_probe().
2758:    .probe     = nv_pci_probe,
1357:    nv_uvm_event_interrupt(nv_get_cached_uuid(nv));
1448:                    nv_init_msix(nv);
1484:            rc = nv_request_msix_irq(nvl);
1576:            nv_free_msix_irq(nvl);
1903:    rc = nv_down_read_interruptible(&nv_system_pm_lock);
2037:        nv_free_msix_irq(nvl);
2265:    rc = nv_wait_open_complete_interruptible(nvlfp);
2268:        rc = nv_down_read_interruptible(&nv_system_pm_lock);
2498:        status = nv_wait_open_complete_interruptible(nvlfp);
2579:    status = nv_down_read_interruptible(&nv_system_pm_lock);
2957:    if (nv_uvm_event_interrupt(nv_get_cached_uuid(nv)) == NV_OK)
3010:                        nv_printf(NV_DBG_ERRORS,"NVRM: Going over RM unhandled interrupt threshold for irq %d\n", irq);
5266:NV_STATUS NV_API_CALL nv_set_primary_vga_status(

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && nl -ba src/kernel/gpu/gpu.c | sed -n '7285,7365p'; nl -ba src/kernel/gpu/intr/intr.c | sed -n '782,888p'; nl -ba src/kernel/gpu/bif/kernel_bif.c | sed -n '68,165p'; nl -ba src/kernel/gpu/bus/kern_bus.c | sed -n '49,140p'; nl -ba src/kernel/gpu/timer/timer.c | sed -n '49,118p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  7285	gpuRefreshRecoveryAction_KERNEL
  7286	(
  7287	    OBJGPU *pGpu,
  7288	    NvBool  inLock
  7289	)
  7290	{
  7291	    NvBool bSquashXid = pGpu->getProperty(pGpu, PDB_PROP_GPU_RECOVERY_SQUASH_XID154);
  7292	
  7293	    if (!inLock)
  7294	    {
  7295	        //
  7296	        // Schedule a workitem to acquire GPUS_LOCK_ALL and perform the refresh
  7297	        // as the current thread could be in any IRQL / lock context.
  7298	        //
  7299	        GPU_REFRESH_RECOVERY_ACTION_PARAMS *pActionParams = portMemAllocNonPaged(sizeof(GPU_REFRESH_RECOVERY_ACTION_PARAMS));
  7300	        if (pActionParams == NULL)
  7301	        {
  7302	            NV_PRINTF(LEVEL_ERROR, "Failed to allocate memory for recovery action params\n");
  7303	            return;
  7304	        }
  7305	
  7306	        pActionParams->bSquashXid = bSquashXid;
  7307	
  7308	        NV_STATUS status = osQueueWorkItem(pGpu,
  7309	                                          _gpuRefreshRecoveryActionInLock,
  7310	                                          pActionParams,
  7311	                                          (OsQueueWorkItemFlags){.bLockGpus = NV_TRUE});
  7312	        if (status != NV_OK)
  7313	        {
  7314	            NV_PRINTF(LEVEL_ERROR, "Failed to queue recovery action work item: 0x%x\n", status);
  7315	            portMemFree(pActionParams);
  7316	        }
  7317	    }
  7318	    else
  7319	    {
  7320	        // Lock requirement is already satisfied, perform the refresh directly.
  7321	        GPU_REFRESH_RECOVERY_ACTION_PARAMS actionParams = { .bSquashXid = bSquashXid };
  7322	        _gpuRefreshRecoveryActionInLock(pGpu->gpuInstance, &actionParams);
  7323	    }
  7324	}
  7325	
  7326	/*!
  7327	 * @brief This function specifies whether the GPU needs all its P2P traffic
  7328	 * drained before it can be used.
  7329	 *
  7330	 * @param[In]   pGpu      The GPU object
  7331	 * @param[In]   bDrainP2P Specifies whether the GPU needs P2P draining
  7332	 *
  7333	 * @return      None.
  7334	 */
  7335	void
  7336	gpuSetRecoveryDrainP2P_KERNEL
  7337	(
  7338	    OBJGPU *pGpu,
  7339	    NvBool  bDrainP2P
  7340	)
  7341	{
  7342	    if (!!pGpu->getProperty(pGpu, PDB_PROP_GPU_RECOVERY_DRAIN_P2P_REQUIRED) != !!bDrainP2P)
  7343	    {
  7344	        pGpu->setProperty(pGpu, PDB_PROP_GPU_RECOVERY_DRAIN_P2P_REQUIRED, bDrainP2P);
  7345	        gpuRefreshRecoveryAction_KERNEL(pGpu, NV_FALSE);
  7346	    }
  7347	}
  7348	
  7349	void
  7350	gpuUnmarkDeviceForDrainP2P_KERNEL
  7351	(
  7352	    OBJGPU *pGpu
  7353	)
  7354	{
  7355	    pGpu->setProperty(pGpu, PDB_PROP_GPU_RECOVERY_DRAIN_P2P_REQUIRED, NV_FALSE);
  7356	    gpuRefreshRecoveryAction_KERNEL(pGpu, NV_FALSE);
  7357	}
  7358	
  7359	/*!
  7360	 * @brief Set partition error attribution
  7361	 *
  7362	 * @param[in] pGpu         OBJGPU pointer
  7363	 * @param[in] errorCode    Error Containment error code
  7364	 * @param[in] loc          Location, SubLocation information
  7365	 * @param[in] rcErrorCode  RC error code
   782	intrConstructEngine_IMPL
   783	(
   784	    OBJGPU *pGpu,
   785	    Intr *pIntr,
   786	    ENGDESCRIPTOR engDesc
   787	)
   788	{
   789	    pIntr->dpcQueue.pFront = NULL;
   790	    pIntr->dpcQueue.pRear  = NULL;
   791	    pIntr->bDpcStarted     = NV_FALSE;
   792	
   793	    if (!RMCFG_FEATURE_PLATFORM_WINDOWS)
   794	    {
   795	        pIntr->setProperty(pIntr, PDB_PROP_INTR_DISABLE_PER_INTR_DPC_QUEUEING, NV_TRUE);
   796	    }
   797	
   798	    NV_ASSERT_OK_OR_RETURN(vectInit(&pIntr->intrTable,
   799	                                    portMemAllocatorGetGlobalNonPaged(),
   800	                                    0 /* capacity */));
   801	
   802	    return NV_OK;
   803	}
   804	
   805	
   806	void
   807	intrDestruct_IMPL
   808	(
   809	    Intr *pIntr
   810	)
   811	{
   812	    OBJGPU   *pGpu = ENG_GET_GPU(pIntr);
   813	    DPCQUEUE *pDPCQueue = &pIntr->dpcQueue;
   814	    DPCNODE  *pNode = NULL;
   815	
   816	    while (!intrIsDpcQueueEmpty(pGpu, pIntr, pDPCQueue))
   817	    {
   818	        pNode = intrDequeueDpc(pGpu, pIntr, pDPCQueue);
   819	        portMemFree(pNode);
   820	    }
   821	
   822	    vectDestroy(&pIntr->intrTable);
   823	
   824	}
   825	
   826	
   827	NV_STATUS
   828	intrStatePreInitLocked_IMPL
   829	(
   830	    OBJGPU *pGpu,
   831	    Intr   *pIntr
   832	)
   833	{
   834	    NV_STATUS status = NV_OK;
   835	
   836	    for (NvU32 i = 0; i < NV_ARRAY_ELEMENTS(pIntr->subtreeMap); i++)
   837	    {
   838	        pIntr->subtreeMap[i].subtreeMask = 0;
   839	    }
   840	
   841	    NV_ASSERT_OK_OR_GOTO(status, intrInitInterruptTable_HAL(pGpu, pIntr), exit);
   842	    _intrInitServiceTable(pGpu, pIntr);
   843	
   844	exit:
   845	
   846	    return status;
   847	}
   848	
   849	NV_STATUS
   850	intrStateInitUnlocked_IMPL
   851	(
   852	    OBJGPU *pGpu,
   853	    Intr   *pIntr
   854	)
   855	{
   856	    NvU32 data = 0;
   857	
   858	    if (osReadRegistryDword(pGpu,
   859	                            NV_REG_STR_RM_INTR_DETAILED_LOGS, &data) == NV_OK)
   860	    {
   861	        if (data == NV_REG_STR_RM_INTR_DETAILED_LOGS_ENABLE)
   862	        {
   863	            pIntr->setProperty(pIntr,
   864	                               PDB_PROP_INTR_ENABLE_DETAILED_LOGS,
   865	                               NV_TRUE);
   866	        }
   867	    }
   868	
   869	    _intrInitRegistryOverrides(pGpu, pIntr);
   870	
   871	    return NV_OK;
   872	}
   873	
   874	
   875	NV_STATUS
   876	intrStateInitLocked_IMPL
   877	(
   878	    OBJGPU   *pGpu,
   879	    Intr     *pIntr
   880	)
   881	{
   882	    // Enable interrupts in the HAL
   883	    pIntr->halIntrEnabled = NV_TRUE;
   884	
   885	    // Enable the interrupt mapping within the chip
   886	    intrSetDefaultIntrEn(pIntr, INTERRUPT_TYPE_HARDWARE);
   887	
   888	    // Initially mask will allow all interrupts.
    68	kbifConstructEngine_IMPL
    69	(
    70	    OBJGPU        *pGpu,
    71	    KernelBif     *pKernelBif,
    72	    ENGDESCRIPTOR  engDesc
    73	)
    74	{
    75	    // Initialize registry overrides
    76	    _kbifInitRegistryOverrides(pGpu, pKernelBif);
    77	
    78	    // Disables P2P on VF
    79	    kbifDisableP2PTransactions_HAL(pGpu, pKernelBif);
    80	
    81	    // Cache MNOC interface support
    82	    kbifCacheMnocSupport_HAL(pGpu, pKernelBif);
    83	
    84	    // Cache FLR support
    85	    kbifCacheFlrSupport_HAL(pGpu, pKernelBif);
    86	
    87	    // Cache 64B BAR0 support
    88	    kbifCache64bBar0Support_HAL(pGpu, pKernelBif);
    89	
    90	    // Cache VF info
    91	    kbifCacheVFInfo_HAL(pGpu, pKernelBif);
    92	
    93	    // Cache GPU link capabilities
    94	    kbifGetGpuLinkCapabilities(pGpu, pKernelBif);
    95	
    96	    // Construct XTL aperture
    97	    kbifConstructXtlAperture_HAL(pGpu, pKernelBif);
    98	
    99	    // Used to track when the link has gone into Recovery, which can cause CEs.
   100	    pKernelBif->EnteredRecoverySinceErrorsLastChecked = NV_FALSE;
   101	
   102	    // Default scale is 1 and could be overriden by registry
   103	    pKernelBif->flrDevInitTimeoutScale = 1;
   104	
   105	    return NV_OK;
   106	}
   107	
   108	/*!
   109	 * @brief KernelBif Constructor
   110	 *
   111	 * @param[in] pGpu        GPU object pointer
   112	 * @param[in] pKernelBif  BIF object pointer
   113	 */
   114	NV_STATUS
   115	kbifStateInitLocked_IMPL
   116	(
   117	    OBJGPU    *pGpu,
   118	    KernelBif *pKernelBif
   119	)
   120	{
   121	    OBJSYS    *pSys   = SYS_GET_INSTANCE();
   122	    OBJCL     *pCl    = SYS_GET_CL(pSys);
   123	
   124	    kbifInitXveRegMap_HAL(pGpu, pKernelBif, 1);
   125	    kbifInitXveRegMap_HAL(pGpu, pKernelBif, 0);
   126	
   127	    // Do the HAL dependent init
   128	    NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, kbifInit_HAL(pGpu, pKernelBif));
   129	
   130	    // Return early if GPU is connected to an unsupported chipset
   131	    if (pCl->getProperty(pCl, PDB_PROP_CL_UNSUPPORTED_CHIPSET))
   132	    {
   133	        return NV_ERR_NOT_COMPATIBLE;
   134	    }
   135	
   136	    // Initialize OS mapping and core logic
   137	    NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, osInitMapping(pGpu));
   138	
   139	    // Initialize BIF static info
   140	    kbifStaticInfoInit(pGpu, pKernelBif);
   141	
   142	    // Initialize DMA caps
   143	    kbifInitDmaCaps(pGpu, pKernelBif);
   144	
   145	    // Check for OS w/o usable PAT support
   146	    if ((gpuGetBusIntfType_HAL(pGpu) == NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS) &&
   147	        pSys->getProperty(pOS, PDB_PROP_SYS_PAT_UNSUPPORTED))
   148	    {
   149	        NV_PRINTF(LEVEL_INFO,
   150	                  "BIF disabling noncoherent on OS w/o usable PAT support\n");
   151	
   152	        pKernelBif->setProperty(pKernelBif, PDB_PROP_KBIF_SUPPORT_NONCOHERENT, NV_FALSE);
   153	    }
   154	
   155	    return NV_OK;
   156	}
   157	
   158	/*!
   159	 * @brief KernelBif state load
   160	 *
   161	 * @param[in] pGpu        GPU object pointer
   162	 * @param[in] pKernelBif  BIF object pointer
   163	 * @param[in] flags       GPU state flag
   164	 */
   165	NV_STATUS
    49	kbusConstructEngine_IMPL(OBJGPU *pGpu, KernelBus *pKernelBus, ENGDESCRIPTOR engDesc)
    50	{
    51	    NV_STATUS  status;
    52	
    53	    if (IsAMPEREorBetter(pGpu) && pGpu->getProperty(pGpu, PDB_PROP_GPU_IS_ALL_INST_IN_SYSMEM))
    54	    {
    55	        pKernelBus->bBar1PhysicalModeEnabled = NV_TRUE;
    56	    }
    57	
    58	    if (IS_VIRTUAL_WITH_SRIOV(pGpu))
    59	    {
    60	        pKernelBus->bUsePhysicalBar2InitPagetable = NV_TRUE;
    61	    }
    62	
    63	    // allocate HAL private info block
    64	    status = kbusConstructHal_HAL(pGpu, pKernelBus);
    65	    if (status != NV_OK)
    66	        return status;
    67	
    68	    kbusInitRegistryOverrides(pGpu, pKernelBus);
    69	
    70	    kbusInitPciBars_HAL(pKernelBus);
    71	
    72	    // Special handle for VGPU.  WAR for bug 3458057, bug 3458029
    73	    if (IS_VIRTUAL(pGpu))
    74	    {
    75	        NV_CHECK_OK_OR_RETURN(LEVEL_ERROR,
    76	            kbusInitBarsSize_HAL(pGpu, pKernelBus));
    77	    }
    78	
    79	    NV_CHECK_OK_OR_RETURN(LEVEL_ERROR,
    80	            kbusInitBarsBaseInfo_HAL(pKernelBus));
    81	
    82	    NV_CHECK_OK_OR_RETURN(LEVEL_ERROR,
    83	            kbusSetBarsApertureSize_HAL(pGpu, pKernelBus, GPU_GFID_PF));
    84	
    85	    NV_CHECK_OK_OR_RETURN(LEVEL_ERROR,
    86	            kbusConstructXalApertures_HAL(pGpu, pKernelBus));
    87	
    88	    return NV_OK;
    89	}
    90	
    91	/*!
    92	 * @brief Initialize all registry overrides for this object
    93	 *
    94	 * @param[in]      pGpu
    95	 * @param[in,out]  pKernelBus
    96	 */
    97	static NV_STATUS
    98	kbusInitRegistryOverrides(OBJGPU *pGpu, KernelBus *pKernelBus)
    99	{
   100	    NvU32 data32;
   101	
   102	    switch (DRF_VAL(_REG_STR_RM, _INST_LOC, _BAR_PTE, pGpu->instLocOverrides))
   103	    {
   104	        default:
   105	        case NV_REG_STR_RM_INST_LOC_BAR_PTE_DEFAULT:
   106	            // Do not override on default..
   107	            break;
   108	        case NV_REG_STR_RM_INST_LOC_BAR_PTE_VID:
   109	            pKernelBus->PTEBAR2Aperture = ADDR_FBMEM;
   110	            pKernelBus->PTEBAR2Attr = NV_MEMORY_WRITECOMBINED;
   111	            break;
   112	
   113	        case NV_REG_STR_RM_INST_LOC_BAR_PTE_COH:
   114	            if (gpuIsBarPteInSysmemSupported(pGpu) || !gpuIsRegUsesGlobalSurfaceOverridesEnabled(pGpu))
   115	            {
   116	                pKernelBus->PTEBAR2Aperture = ADDR_SYSMEM;
   117	                pKernelBus->PTEBAR2Attr = NV_MEMORY_CACHED;
   118	            }
   119	            else
   120	            {
   121	                //
   122	                // BAR PTEs in sysmem is not supported on all hardware.
   123	                // HW bug 415430. Once fixed, this property will be set on supported GPUs.
   124	                // On unsupported GPUs where the GlobalSurfaceOverrides regkey is used, show a warning and don't override.
   125	                //
   126	                NV_PRINTF(LEVEL_WARNING,
   127	                          "BAR PTEs not supported in sysmem. Ignoring global override request.\n");
   128	            }
   129	            break;
   130	
   131	        case NV_REG_STR_RM_INST_LOC_BAR_PTE_NCOH:
   132	            if (gpuIsBarPteInSysmemSupported(pGpu) || !gpuIsRegUsesGlobalSurfaceOverridesEnabled(pGpu))
   133	            {
   134	                pKernelBus->PTEBAR2Aperture = ADDR_SYSMEM;
   135	                pKernelBus->PTEBAR2Attr = NV_MEMORY_UNCACHED;
   136	            }
   137	            else
   138	            {
   139	                // BAR PTEs in sysmem is not supported on current hardware. See above.
   140	                NV_PRINTF(LEVEL_WARNING,
    49	tmrConstructEngine_IMPL
    50	(
    51	    OBJGPU       *pGpu,
    52	    OBJTMR       *pTmr,
    53	    ENGDESCRIPTOR engDesc
    54	)
    55	{
    56	    // Create the Granular lock for SWRL Timer callback
    57	    pTmr->pTmrSwrlLock = portSyncSpinlockCreate(portMemAllocatorGetGlobalNonPaged());
    58	    if (pTmr->pTmrSwrlLock == NULL)
    59	    {
    60	        NV_PRINTF(LEVEL_ERROR, "Alloc spinlock failed\n");
    61	        return NV_ERR_INSUFFICIENT_RESOURCES;
    62	    }
    63	
    64	    tmrInitCallbacks(pTmr);
    65	    osInit1HzCallbacks(pTmr);
    66	
    67	    pTmr->retryTimes = 3;
    68	
    69	    pTmr->errorCount = 0;
    70	
    71	    pTmr->pGrTickFreqRefcnt = NULL;
    72	
    73	    return NV_OK;
    74	}
    75	
    76	static RefcntStateChangeCallback _tmrGrTimeStampFreqStateChange;
    77	static NV_STATUS _tmrGrTimeStampFreqRefcntInit(OBJGPU *, OBJTMR *);
    78	
    79	/*!
    80	 * @brief Initializes the GR timer specific state of OBJTMR.
    81	 *
    82	 * Since this is initialization of client-level structures that won't be
    83	 * touched yet, we can execute without the GPU locks.
    84	 *
    85	 * @param[in] pGpu  - OBJGPU pointer
    86	 * @param[in] pHwpm - OBJTMR pointer
    87	 *
    88	 * @returns NV_OK if the profiler-specific state is successfully initialized
    89	 *          Other errors from _tmrGrTimeStampFreqRefcntInit()
    90	 */
    91	NV_STATUS
    92	tmrStateInitUnlocked_IMPL
    93	(
    94	    OBJGPU  *pGpu,
    95	    OBJTMR  *pTmr
    96	)
    97	{
    98	    NV_STATUS  status;
    99	
   100	    status = _tmrGrTimeStampFreqRefcntInit(pGpu, pTmr);
   101	
   102	    return status;
   103	}
   104	
   105	/*!
   106	 * @brief Creates the reference counters for GR Time Stamp update frequency.
   107	 *
   108	 * @param[in] pGpu  - OBJGPU pointer
   109	 * @param[in] pTmr  - OBJTMR pointer
   110	 *
   111	 * @returns NV_OK if the reference counters are created successfully or the
   112	 *              REFCNT engine is disabled
   113	 *          NV_ERR_INVALID_STATE if one of the reference counters could not
   114	 *              be loaded after creation
   115	 *          Other errors from objCreate() and refcntConstruct()
   116	 */
   117	static NV_STATUS
   118	_tmrGrTimeStampFreqRefcntInit

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && grep -nEi 'disable.*intr|init.*interrupt|msix|rm_init_adapter|rm_enable' kernel-open/nvidia/nv.c | awk -F: '"'$1 >=1350 && $1<1570'"'; grep -n 'RmSetupRegisters' src/nvidia/arch/nvalloc/unix/src/osinit.c; ls src/common/uproc/os; ls target 2>/dev/null" in /mnt/6tb/nvdriver
 exited 2 in 0ms:
1446:                if (nvl->pci_dev->msix_cap && rm_is_msix_allowed(sp, nv))
1448:                    nv_init_msix(nv);
1450:                if (nvl->pci_dev->msi_cap && !(nv->flags & NV_FLAG_USES_MSIX))
1459:    if (((!(nv->flags & NV_FLAG_USES_MSI)) && (!(nv->flags & NV_FLAG_USES_MSIX)))
1475:        else if (!(nv->flags & NV_FLAG_USES_MSIX))
1484:            rc = nv_request_msix_irq(nvl);
1529:    if (!rm_init_adapter(sp, nv))
1532:                      "rm_init_adapter failed, device minor number %d\n",
1564:        if (!(nv->flags & NV_FLAG_USES_MSIX) &&
1512:RmSetupRegisters(
1519:    NV_DEV_PRINTF(NV_DBG_SETUP, nv, "RmSetupRegisters for 0x%x:0x%x\n",
2044:    RmSetupRegisters(nv, &status);
common
libos-v3.1.0

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && grep -rnE '"'^kbus(ConstructXalApertures|SetBarsApertureSize)|''^kgsp(ConstructEngine|ConstructHal)|''^gpuUpdateIdInfo_|''^gpuGetIdInfo_'"' src/kernel/gpu | head -45; nl -ba src/kernel/gpu/bif/kernel_bif.c | sed -n '68,118p'; nl -ba src/kernel/gpu_mgr/gpu_mgr.c | sed -n '1512,1700p' | grep -E 'HAL\\(|[IGg]pu|Construct|init|WR32' | tail -75; grep -nE 'kgspExtractVbiosFromRom' generated/g_kernel_gsp_nvoc.c" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/kernel/gpu/arch/hopper/kern_gpu_gh100.c:121:gpuGetIdInfo_GH100
src/kernel/gpu/arch/blackwell/kern_gpu_gb100.c:948:gpuGetIdInfo_GB100(OBJGPU *pGpu)
src/kernel/gpu/arch/t26x/kern_gpu_t264d.c:39:gpuGetIdInfo_T264D
src/kernel/gpu/arch/maxwell/kern_gpu_gm107.c:399:gpuGetIdInfo_GM107(OBJGPU *pGpu)
src/kernel/gpu/arch/t23x/kern_gpu_t234d.c:56:gpuGetIdInfo_T234D
src/kernel/gpu/gsp/kernel_gsp.c:4241:kgspConstructEngine_IMPL
src/kernel/gpu/bus/arch/hopper/kern_bus_gh100.c:3063:kbusConstructXalApertures_GH100
src/kernel/gpu/bus/arch/blackwell/kern_bus_gb10b.c:116:kbusConstructXalApertures_GB10B
    68	kbifConstructEngine_IMPL
    69	(
    70	    OBJGPU        *pGpu,
    71	    KernelBif     *pKernelBif,
    72	    ENGDESCRIPTOR  engDesc
    73	)
    74	{
    75	    // Initialize registry overrides
    76	    _kbifInitRegistryOverrides(pGpu, pKernelBif);
    77	
    78	    // Disables P2P on VF
    79	    kbifDisableP2PTransactions_HAL(pGpu, pKernelBif);
    80	
    81	    // Cache MNOC interface support
    82	    kbifCacheMnocSupport_HAL(pGpu, pKernelBif);
    83	
    84	    // Cache FLR support
    85	    kbifCacheFlrSupport_HAL(pGpu, pKernelBif);
    86	
    87	    // Cache 64B BAR0 support
    88	    kbifCache64bBar0Support_HAL(pGpu, pKernelBif);
    89	
    90	    // Cache VF info
    91	    kbifCacheVFInfo_HAL(pGpu, pKernelBif);
    92	
    93	    // Cache GPU link capabilities
    94	    kbifGetGpuLinkCapabilities(pGpu, pKernelBif);
    95	
    96	    // Construct XTL aperture
    97	    kbifConstructXtlAperture_HAL(pGpu, pKernelBif);
    98	
    99	    // Used to track when the link has gone into Recovery, which can cause CEs.
   100	    pKernelBif->EnteredRecoverySinceErrorsLastChecked = NV_FALSE;
   101	
   102	    // Default scale is 1 and could be overriden by registry
   103	    pKernelBif->flrDevInitTimeoutScale = 1;
   104	
   105	    return NV_OK;
   106	}
   107	
   108	/*!
   109	 * @brief KernelBif Constructor
   110	 *
   111	 * @param[in] pGpu        GPU object pointer
   112	 * @param[in] pKernelBif  BIF object pointer
   113	 */
   114	NV_STATUS
   115	kbifStateInitLocked_IMPL
   116	(
   117	    OBJGPU    *pGpu,
   118	    KernelBif *pKernelBif
  1523	    if ((status = _gpumgrCreateGpu(gpuInstance, pAttachArg)) != NV_OK)
  1525	        goto gpumgrAttach_error_and_exit;
  1529	    pGpu = gpumgrGetGpu(gpuInstance);
  1531	    prevGpuInst = gpumgrSetCurrentGpuInstance(pGpu->gpuInstance);
  1534	    gpumgrSetAttachInfo(pGpu, pAttachArg);
  1538	    pGpu->busInfo.oorArch = OOR_ARCH_X86_64;
  1540	    pGpu->busInfo.oorArch = OOR_ARCH_PPC64LE;
  1542	    pGpu->busInfo.oorArch = OOR_ARCH_ARM;
  1544	    pGpu->busInfo.oorArch = OOR_ARCH_AARCH64;
  1546	    pGpu->busInfo.oorArch = OOR_ARCH_NONE;
  1549	    pGpu->pOS = SYS_GET_OS(pSys);
  1552	    if ((status = osDpcAttachGpu(pGpu, pAttachArg->pOsAttachArg)) != NV_OK)
  1554	        goto gpumgrAttach_error_and_exit;
  1558	    if ((status = osAttachGpu(pGpu, pAttachArg->pOsAttachArg)) != NV_OK)
  1560	        goto gpumgrAttach_error_and_exit;
  1563	    NV_ASSERT((pGpuMgr->gpuAttachMask & NVBIT(gpuInstance)) == 0);
  1564	    pGpuMgr->gpuAttachMask |= NVBIT(gpuInstance);
  1565	    pGpuMgr->gpuAttachCount++;
  1567	    status = _gpumgrRegisterRmCapsForGpu(pGpu);
  1570	        goto gpumgrAttach_error_and_exit;
  1573	    // finish gpu construction
  1574	    if ((status = gpuPostConstruct(pGpu, pAttachArg)) != NV_OK)
  1576	        goto gpumgrAttach_error_and_exit;
  1579	    _gpumgrGetEncSessionStatsReportingState(pGpu);
  1581	    Intr *pIntr = GPU_GET_INTR(pGpu);
  1583	    // initialize pGpu so that hotplug intrs can be serviced on
  1587	        if (intrGetIntrEnFromHw_HAL(pGpu, pIntr, NULL) != INTERRUPT_TYPE_DISABLED)
  1589	            intrSetIntrEnInHw_HAL(pGpu, pIntr, INTERRUPT_TYPE_DISABLED, NULL);
  1590	            intrSetStall_HAL(pGpu, pIntr, INTERRUPT_TYPE_DISABLED, NULL);
  1595	    gpumgrAddSystemNvlinkTopo(pAttachArg->nvDomainBusDeviceFunc);
  1597	    gpumgrAddSystemMIGInstanceTopo(pAttachArg->nvDomainBusDeviceFunc);
  1600	    NV_ASSERT_OK_OR_RETURN(_gpumgrDetermineConfComputeCapabilities(pGpuMgr, pGpu));
  1602	    if (!IS_FW_CLIENT(pGpu))
  1603	        pGpuMgr->gpuMonolithicRmMask |= NVBIT(gpuInstance);
  1605	    gpumgrSetCurrentGpuInstance(prevGpuInst);
  1609	gpumgrAttach_error_and_exit:
  1610	    if ((pGpuMgr->gpuAttachMask & NVBIT(gpuInstance)) != 0)
  1612	        pGpuMgr->gpuAttachMask &= ~NVBIT(gpuInstance);
  1613	        pGpuMgr->gpuAttachCount--;
  1616	    if (pGpu != NULL)
  1618	        _gpumgrUnregisterRmCapsForGpu(gpuGetDBDF(pGpu));
  1621	    osDpcDetachGpu(pGpu);
  1622	    _gpumgrDestroyGpu(gpuInstance);
  1624	    gpumgrSetCurrentGpuInstance(prevGpuInst);
  1630	// gpumgrDetachGpu
  1632	// This entry point detaches a gpu from the RM.  The corresponding
  1636	gpumgrDetachGpu(NvU32 gpuInstance)
  1639	    OBJGPUMGR *pGpuMgr = SYS_GET_GPUMGR(pSys);
  1640	    OBJGPU *pGpu = gpumgrGetGpu(gpuInstance);
  1641	    NvBool bDelClientResourcesFromGpuMask = !pGpu->getProperty(pGpu, PDB_PROP_GPU_IN_TIMEOUT_RECOVERY);
  1646	    if (bDelClientResourcesFromGpuMask)
  1648	        rmapiSetDelPendingClientResourcesFromGpuMask(NVBIT(gpuInstance));
  1651	    osDpcDetachGpu(pGpu);
  1653	    pGpu->pOsRmCaps = NULL;
  1656	    _gpumgrDestroyGpu(gpuInstance);
  1659	    if (bDelClientResourcesFromGpuMask)
  1661	        rmapiDelPendingDevices(NVBIT(gpuInstance));
  1665	    pGpuMgr->gpuMonolithicRmMask &= ~NVBIT(gpuInstance);
  1666	    NV_ASSERT(pGpuMgr->gpuAttachMask & NVBIT(gpuInstance));
  1667	    pGpuMgr->gpuAttachMask &= ~NVBIT(gpuInstance);
  1668	    pGpuMgr->gpuAttachCount--;
  1674	// gpumgrCreateDevice
  1676	// Create a broadcast device.   The set of one or more gpus
  1677	// comprising the broadcast device is described by gpuMask.
  1680	gpumgrCreateDevice(NvU32 *pDeviceInstance, NvU32 gpuMask, NvU32 *pGpuIdsOrdinal)
  1683	    OBJGPUMGR *pGpuMgr    = SYS_GET_GPUMGR(pSys);
  1684	    OBJGPU    *pParentGpu = NULL;
  1685	    NvU32      gpuInstance;
  1687	    OBJGPUGRP *pGpuGrp    = NULL;
  1689	    pGpuMgr->deviceCount++;
  1691	    NV_ASSERT(gpuMask != 0);
  1693	    // if only 1 gpu in the set, we're done
  1694	    if (gpumgrIsSubDeviceCountOne(gpuMask))
  1697	        status = gpumgrAllocDeviceInstance(pDeviceInstance);
  1700	            goto gpumgrCreateDevice_exit;
1371:    // kgspExtractVbiosFromRom -- halified (4 hals) body
1374:        pThis->__kgspExtractVbiosFromRom__ = &kgspExtractVbiosFromRom_5baef9;
1380:            pThis->__kgspExtractVbiosFromRom__ = &kgspExtractVbiosFromRom_5baef9;
1384:            pThis->__kgspExtractVbiosFromRom__ = &kgspExtractVbiosFromRom_TU102;
1388:            pThis->__kgspExtractVbiosFromRom__ = &kgspExtractVbiosFromRom_395e98;

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && nl -ba src/kernel/gpu_mgr/gpu_mgr.c | sed -n '1556,1596p'; grep -n 'intrSet\\(NonStall\\|Stall\\)__ =\\|intrSetNonStall_HAL\\|intrSetStall_HAL' generated/g_intr_nvoc.{h,c} | head -40; nl -ba generated/g_kernel_gsp_nvoc.c | sed -n '1369,1391p'; grep -rnE '"'^intrSet(Stall|NonStall)_'"' src/kernel/gpu/intr; grep -nEi 'wr32|write|enable|intr|Hal\\(' src/kernel/gpu/gsp/kernel_gsp.c | awk -F: '"'$1>4240 && $1<4380'"'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1556	
  1557	    // let os fill in what it needs before we get into engine construction
  1558	    if ((status = osAttachGpu(pGpu, pAttachArg->pOsAttachArg)) != NV_OK)
  1559	    {
  1560	        goto gpumgrAttach_error_and_exit;
  1561	    }
  1562	
  1563	    NV_ASSERT((pGpuMgr->gpuAttachMask & NVBIT(gpuInstance)) == 0);
  1564	    pGpuMgr->gpuAttachMask |= NVBIT(gpuInstance);
  1565	    pGpuMgr->gpuAttachCount++;
  1566	
  1567	    status = _gpumgrRegisterRmCapsForGpu(pGpu);
  1568	    if (status != NV_OK)
  1569	    {
  1570	        goto gpumgrAttach_error_and_exit;
  1571	    }
  1572	
  1573	    // finish gpu construction
  1574	    if ((status = gpuPostConstruct(pGpu, pAttachArg)) != NV_OK)
  1575	    {
  1576	        goto gpumgrAttach_error_and_exit;
  1577	    }
  1578	
  1579	    _gpumgrGetEncSessionStatsReportingState(pGpu);
  1580	
  1581	    Intr *pIntr = GPU_GET_INTR(pGpu);
  1582	    // On some boards, vbios enables interrupt early before RM
  1583	    // initialize pGpu so that hotplug intrs can be serviced on
  1584	    // the mfg line. Disable interrupt here for this case.
  1585	    if (pIntr != NULL)
  1586	    {
  1587	        if (intrGetIntrEnFromHw_HAL(pGpu, pIntr, NULL) != INTERRUPT_TYPE_DISABLED)
  1588	        {
  1589	            intrSetIntrEnInHw_HAL(pGpu, pIntr, INTERRUPT_TYPE_DISABLED, NULL);
  1590	            intrSetStall_HAL(pGpu, pIntr, INTERRUPT_TYPE_DISABLED, NULL);
  1591	        }
  1592	    }
  1593	
  1594	    // Add entry into system nvlink topo array
  1595	    gpumgrAddSystemNvlinkTopo(pAttachArg->nvDomainBusDeviceFunc);
  1596	    // Add entry into system partition topo array
generated/g_intr_nvoc.h:1086:#define intrSetStall_HAL(pGpu, pIntr, intrType, pThreadState) intrSetStall_DISPATCH(pGpu, pIntr, intrType, pThreadState)
generated/g_intr_nvoc.c:490:        pThis->__intrSetStall__ = &intrSetStall_d44104;
generated/g_intr_nvoc.c:494:        pThis->__intrSetStall__ = &intrSetStall_TU102;
  1369	    }
  1370	
  1371	    // kgspExtractVbiosFromRom -- halified (4 hals) body
  1372	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
  1373	    {
  1374	        pThis->__kgspExtractVbiosFromRom__ = &kgspExtractVbiosFromRom_5baef9;
  1375	    }
  1376	    else
  1377	    {
  1378	        if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
  1379	        {
  1380	            pThis->__kgspExtractVbiosFromRom__ = &kgspExtractVbiosFromRom_5baef9;
  1381	        }
  1382	        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x01f0ffe0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 */ 
  1383	        {
  1384	            pThis->__kgspExtractVbiosFromRom__ = &kgspExtractVbiosFromRom_TU102;
  1385	        }
  1386	        else
  1387	        {
  1388	            pThis->__kgspExtractVbiosFromRom__ = &kgspExtractVbiosFromRom_395e98;
  1389	        }
  1390	    }
  1391	
src/kernel/gpu/intr/arch/turing/intr_tu102.c:381:intrSetStall_TU102
4255:    kgspConfigureFalcon_HAL(pGpu, pKernelGsp);
4265:#if RMCFG_FEATURE_GSPRM_BULLSEYE || defined(GSPRM_BULLSEYE_ENABLE)
4278:    nvStatus = kgspAllocBootArgs_HAL(pGpu, pKernelGsp);
4306:        kgspFreeBootArgs_HAL(pGpu, pKernelGsp);
4307:#if RMCFG_FEATURE_GSPRM_BULLSEYE || defined(GSPRM_BULLSEYE_ENABLE)

exec
/bin/bash -lc "grep -RniE 'intrsetstall|intrsetnonstall|PTOP_EN_CLEAR|TOP_EN_CLEAR|INTR_TOP_EN|intr_top_enable|12018[0-9a-f]|NV_PMC_INTR_EN_0' src/nvidia/kernel src/nvidia/src/gpu kernel-open/nvidia --include='*.rs' --include='*.c' --include='*.h' | head -65; grep -nE 'msix|MSI.?X|MSI enabled|interrupt' reports/blackwell-gb202-oracle-serial.log | tail -33" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/gpu/gv100_data.rs:126: ChildPresence{class_id:0x12018b,concrete_class_id:0x12018b,instances:1,object_bytes:0x188}, // SMDebugger _nv003257rm
src/nvidia/src/gpu/engine_set_tables.rs:1565:        class_id: 0x12018b,
224:[    0.152185] ACPI: Using IOAPIC for interrupt routing
798:[    0.152185] ACPI: Using IOAPIC for interrupt routing

codex
The stock source confirms the GB202 client programs the flush page. The assert is called from `kmemsysStatePreLoad`, and attempt 3 recorded no flush-register sample. I also found a release path where the driver can free the page without confirming the FB hub accepted the restored address.
exec
/bin/bash -lc "grep -nE 'dma_(alloc_coherent|map_page|map_sg)|dma_addr|nv_rs_dma_(read|write|map)|sync_single' kernel-open/nvidia/dma_adapter.c | head -110; grep -nEi 'reset|fbhub|8a1d|flush' reports/blackwell-gb202-r595-attempt-3-serial.log | tail -25; grep -nE 'UCODE_LIBOS_PRINT|poll_init|wait_init' src/nvidia/src/gpu/gsp_boot_r595.rs | head -40; grep -n 'tag:\\|size:' src/nvidia/src/gpu/gsp_boot_args.rs | head -55" in /mnt/6tb/nvdriver
 succeeded in 0ms:
35:    dma_addr_t dma;
65:    BUILD_BUG_ON(sizeof(struct nv_rs_dma_mapping) != 24);
153:                             const struct nv_rs_dma_mapping *mapping)
176:    s->cpu = dma_alloc_coherent(ctx->device, allocated, &s->dma, GFP_KERNEL);
196:int nv_rs_dma_map(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
197:                  struct nv_rs_dma_mapping *result)
205:    /* dma_alloc_coherent already established the actual mapping. */
208:    *result = (struct nv_rs_dma_mapping){.token = s->token, .address = s->dma, .bytes = s->bytes};
212:                      const struct nv_rs_dma_mapping *mapping, u64 offset, u64 bytes,
228:                          const struct nv_rs_dma_mapping *m, u64 o, u64 n)
231:                       const struct nv_rs_dma_mapping *m, u64 o, u64 n)
234:                    const struct nv_rs_dma_mapping *mapping)
257:int nv_rs_dma_read(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
268:        dma_sync_single_for_cpu(ctx->device, s->dma + offset, (size_t)bytes, DMA_FROM_DEVICE);
275:int nv_rs_dma_write(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
288:        dma_sync_single_for_device(ctx->device, s->dma + offset, (size_t)bytes, DMA_TO_DEVICE);
297:                       const struct nv_rs_dma_mapping *mapping, u64 offset,
314:int nv_rs_dma_read_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
315:                        const struct nv_rs_dma_mapping *m, u64 offset, u32 *value)
317:int nv_rs_dma_write_word(struct nv_rs_dma_context *ctx, const struct nv_rs_dma_backing *b,
318:                         const struct nv_rs_dma_mapping *m, u64 offset, u32 value)
331:    dma_sync_single_for_device(ctx->device, s->dma, (size_t)s->bytes, DMA_BIDIRECTIONAL);
84:[    0.002974] kvm-guest: KVM setup pv remote TLB flush
148:[    0.107141] Calibrating delay loop (skipped) preset value.. 6835.20 BogoMIPS (lpj=3417600)
59:    pub tag: &'static [u8],
61:    pub size: u64,
70:        tag: b"LOGINIT",
71:        size: 0x1_0000,
76:        tag: b"LOGINTR",
77:        size: 0x1_0000,
82:        tag: b"LOGRM",
83:        size: 0x1_0000,
88:        tag: b"LOGMNOC",
89:        size: 0x1_0000,
94:        tag: b"LOGDBG",
95:        size: 0x1_0000,
100:        tag: b"LOGROOT",
101:        size: 0x1000,
106:        tag: b"LOGRMON",
107:        size: 0x1000,
115:    tag: b"LOGKRNL",
116:    size: 0x1_0000,

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && nl -ba generated/g_intr_nvoc.c | sed -n '460,500p'; grep -n -A19 '// intrGetIntrEnFromHw\\|// intrSetIntrEnInHw' generated/g_intr_nvoc.c; grep -rnE '"'^intr(GetIntrEnFromHw|SetIntrEnInHw)_'"' src/kernel/gpu/intr | head -25; nl -ba src/kernel/gpu/intr/arch/turing/intr_tu102.c | sed -n '380,444p'; nl -ba src/kernel/gpu/bus/arch/blackwell/kern_bus_gb10b.c | sed -n '116,163p'; grep -rnE 'kmemsysStatePreLoad|engstateStatePreLoad' src/kernel/gpu/gpu.c src/kernel/gpu/gpu_state* src/kernel/gpu/eng_state.c" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && nl -ba src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c | sed -n '1220,1275p;2104,2125p'; grep -rnE '"'^kbusSetBarsApertureSize| kbusSetBarsApertureSize_'"' src/nvidia/src/kernel/gpu/bus | head -18; grep -rnE '"'^RmDeterminePrimaryDevice|''^RmSetConsolePreservationParams'"' src/nvidia/arch | head -16; grep -nEi 'init|disable' kernel-open/nvidia/nv.c | awk -F: '"'$1>=1385 && $1<1535'"'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1220	{
  1221	    NvU64 log_entries = pLog->logBufferSize / sizeof(NvU64) - 1 /* -1 for PUT pointer */;
  1222	    NvU64 previousPut = pLog->previousPut;
  1223	    NvU64 i;
  1224	    NvU64 argCount;
  1225	    NvU64 j;
  1226	    const char *elfSectionName;
  1227	
  1228	    while (1)
  1229	    {
  1230	        // Number of NvU64 entries for this record
  1231	        NvU32 logEntrySize = 0;
  1232	        NvU32 taskId = 0;
  1233	
  1234	        i = pLog->putIter;
  1235	
  1236	        if (pLog->putIter == pLog->previousPut)
  1237	        {
  1238	            pLog->record.timeStamp = LIBOS_LOG_TIMESTAMP_END;
  1239	            return;
  1240	        }
  1241	        if (pLog->elf == NULL) // Can't decode if task ELF isn't initialized
  1242	        {
  1243	#if defined(LIBOS_LOG_OFFLINE_DECODER)
  1244	            if ((pLog->libosLogFlags & LIBOS_LOG_NVLOG_BUFFER_FLAG_MERGED_NVLOG_BUFFER) == 0)
  1245	#endif
  1246	            {
  1247	                pLog->record.timeStamp = LIBOS_LOG_TIMESTAMP_END;
  1248	                return;
  1249	            }
  1250	        }
  1251	
  1252	        // If we wrapped, adjust local copy of previousPut.
  1253	        if (previousPut + log_entries < pLog->putCopy)
  1254	            previousPut = pLog->putCopy - log_entries;
  1255	
  1256	        if (logDecode->bSynchronousBuffer)
  1257	        {
  1258	            // Fake timestamp for sync buffer, marked as different from the "end" timestamp
  1259	            pLog->record.timeStamp = LIBOS_LOG_TIMESTAMP_MAX;
  1260	        }
  1261	        else
  1262	        {
  1263	            // Check whether record goes past previous put (buffer wrapped).
  1264	            if (i < previousPut + 1)
  1265	                goto buffer_wrapped;
  1266	
  1267	            pLog->record.timeStamp = pLog->physicLogBuffer[1 + (--i % log_entries)];
  1268	        }
  1269	
  1270	        // Check whether record goes past previous put (buffer wrapped).
  1271	        if (i < previousPut + 1)
  1272	            goto buffer_wrapped;
  1273	
  1274	        pLog->record.meta = _getLoggingMetadata(logDecode, pLog, 1 + (--i % log_entries), &elfSectionName, &logEntrySize, &taskId);
  1275	
  2104	
  2105	    if (logDecode->numLogBuffers >= LIBOS_LOG_MAX_LOGS)
  2106	    {
  2107	        LIBOS_LOG_DECODE_PRINTF(LEVEL_ERROR, "LIBOS_LOG_DECODE::log array is too small. Increase LIBOS_LOG_MAX_LOGS.\n");
  2108	        return;
  2109	    }
  2110	
  2111	    NV_ASSERT(libosLogNvlogBufferVersion >= LIBOS_LOG_NVLOG_BUFFER_VERSION_2 || libosLogFlags == 0);
  2112	
  2113	    i                          = (NvU32)(logDecode->numLogBuffers++);
  2114	    pLog                       = &logDecode->log[i];
  2115	    pLog->physicLogBuffer      = (volatile NvU64 *)buffer;
  2116	    pLog->logBufferSize        = bufferSize;
  2117	    pLog->previousPut          = 0;
  2118	    pLog->putCopy              = 0;
  2119	    pLog->putIter              = 0;
  2120	    pLog->libosLogDecodeFlags  = libosLogDecodeFlags;
  2121	    pLog->libosLogFlags        = libosLogFlags;
  2122	    pLog->libosLogNvlogBufferVersion = libosLogNvlogBufferVersion;
  2123	    pLog->gpuInstance  = gpuInstance;
  2124	
  2125	    if (name)
src/nvidia/src/kernel/gpu/bus/arch/maxwell/kern_bus_gm107.c:4252:NV_STATUS kbusSetBarsApertureSize_GM107
src/nvidia/src/kernel/gpu/bus/kern_bus.c:83:            kbusSetBarsApertureSize_HAL(pGpu, pKernelBus, GPU_GFID_PF));
src/nvidia/src/kernel/gpu/bus/kern_bus.c:678: * kbusSetBarsApertureSize_HAL is executed.
src/nvidia/src/kernel/gpu/bus/kern_bus.c:707: * Can be safely called only after kbusSetBarsApertureSize_HAL is executed.
src/nvidia/arch/nvalloc/unix/src/osinit.c:1090:RmDeterminePrimaryDevice(OBJGPU *pGpu)
src/nvidia/arch/nvalloc/unix/src/osinit.c:1137:RmSetConsolePreservationParams(OBJGPU *pGpu)
1389:    NvBool kthread_init = NV_FALSE;
1390:    NvBool remove_numa_memory_kthread_init = NV_FALSE;
1448:                    nv_init_msix(nv);
1452:                    nv_init_msi(nv);
1508:        nv_kthread_q_item_init(&nvl->bottom_half_q_item, nvidia_isr_bh_unlocked, (void *)nv);
1509:        rc = nv_kthread_q_init(&nvl->bottom_half_q, nv_device_name);
1512:        kthread_init = NV_TRUE;
1514:        rc = nv_kthread_q_init(&nvl->queue.nvk, "nv_queue");
1521:            rc = nv_kthread_q_init(&nvl->remove_numa_memory_q,
1525:            remove_numa_memory_kthread_init = NV_TRUE;
1529:    if (!rm_init_adapter(sp, nv))
1532:                      "rm_init_adapter failed, device minor number %d\n",

 exited 2 in 0ms:
   460	        pThis->__intrDisableLeaf__ = &intrDisableLeaf_d44104;
   461	    }
   462	    else
   463	    {
   464	        pThis->__intrDisableLeaf__ = &intrDisableLeaf_TU102;
   465	    }
   466	
   467	    // intrEnableTopNonstall -- halified (2 hals) body
   468	    if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
   469	    {
   470	        pThis->__intrEnableTopNonstall__ = &intrEnableTopNonstall_f2d351;
   471	    }
   472	    else
   473	    {
   474	        pThis->__intrEnableTopNonstall__ = &intrEnableTopNonstall_TU102;
   475	    }
   476	
   477	    // intrDisableTopNonstall -- halified (2 hals) body
   478	    if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
   479	    {
   480	        pThis->__intrDisableTopNonstall__ = &intrDisableTopNonstall_f2d351;
   481	    }
   482	    else
   483	    {
   484	        pThis->__intrDisableTopNonstall__ = &intrDisableTopNonstall_TU102;
   485	    }
   486	
   487	    // intrSetStall -- halified (2 hals) body
   488	    if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
   489	    {
   490	        pThis->__intrSetStall__ = &intrSetStall_d44104;
   491	    }
   492	    else
   493	    {
   494	        pThis->__intrSetStall__ = &intrSetStall_TU102;
   495	    }
   496	
   497	    // intrClearLeafVector -- halified (2 hals) body
   498	    if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
   499	    {
   500	        pThis->__intrClearLeafVector__ = &intrClearLeafVector_d44104;
990:    // intrSetIntrEnInHw -- halified (2 hals) body
991-    if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003e0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 */ 
992-    {
993-        pThis->__intrSetIntrEnInHw__ = &intrSetIntrEnInHw_GP100;
994-    }
995-    else
996-    {
997-        pThis->__intrSetIntrEnInHw__ = &intrSetIntrEnInHw_d44104;
998-    }
999-
1000:    // intrGetIntrEnFromHw -- halified (2 hals) body
1001-    if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003e0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 */ 
1002-    {
1003-        pThis->__intrGetIntrEnFromHw__ = &intrGetIntrEnFromHw_GP100;
1004-    }
1005-    else
1006-    {
1007-        pThis->__intrGetIntrEnFromHw__ = &intrGetIntrEnFromHw_b2b553;
1008-    }
1009-
1010-    // intrGetPendingStall -- halified (2 hals) body
1011-    if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
1012-    {
1013-        pThis->__intrGetPendingStall__ = &intrGetPendingStall_5baef9;
1014-    }
1015-    else
1016-    {
1017-        pThis->__intrGetPendingStall__ = &intrGetPendingStall_GM107;
1018-    }
1019-
src/kernel/gpu/intr/arch/pascal/intr_gp100.c:83:intrSetIntrEnInHw_GP100
src/kernel/gpu/intr/arch/pascal/intr_gp100.c:136:intrGetIntrEnFromHw_GP100
   380	void
   381	intrSetStall_TU102
   382	(
   383	    OBJGPU            *pGpu,
   384	    Intr              *pIntr,
   385	    NvU32              intrType,
   386	    THREAD_STATE_NODE *pThreadState
   387	)
   388	{
   389	    // dev_ctrl tree is not used for legacy-vGPU
   390	    if (IS_VIRTUAL_WITHOUT_SRIOV(pGpu))
   391	    {
   392	        return;
   393	    }
   394	
   395	    if (intrType == INTERRUPT_TYPE_DISABLED)
   396	    {
   397	        _intrDisableStall_TU102(pGpu, pIntr, pThreadState);
   398	    }
   399	    else
   400	    {
   401	        _intrEnableStall_TU102(pGpu, pIntr, pThreadState);
   402	    }
   403	}
   404	
   405	/*!
   406	 * @brief Clear all interrupt leaf nodes
   407	 *
   408	 * @param[in]   pGpu          OBJGPU pointer
   409	 * @param[in]   pIntr         Intr pointer
   410	 */
   411	static void _intrClearLeafEnables_TU102
   412	(
   413	    OBJGPU  *pGpu,
   414	    Intr *pIntr
   415	)
   416	{
   417	    NvU32 i;
   418	    NvU32 intrLeafSize = intrGetLeafSize_HAL(pGpu, pIntr);
   419	
   420	    for (i = 0; i < intrLeafSize; i++)
   421	    {
   422	        intrWriteRegLeafEnClear_HAL(pGpu, pIntr, i, 0xFFFFFFFF, NULL);
   423	    }
   424	}
   425	
   426	/*!
   427	 * @brief Enable all stall interrupts in dev_ctrl
   428	 *
   429	 * @param[in]   pGpu          OBJGPU pointer
   430	 * @param[in]   pIntr         Intr pointer
   431	 * @param[in]   pThreadState  thread state node pointer
   432	 */
   433	static void
   434	_intrEnableStall_TU102
   435	(
   436	    OBJGPU            *pGpu,
   437	    Intr              *pIntr,
   438	    THREAD_STATE_NODE *pThreadState
   439	)
   440	{
   441	    NvU32 idx;
   442	
   443	    //
   444	    // 1. Enable the UVM interrupts that RM currently owns at INTR_LEAF
   116	kbusConstructXalApertures_GB10B
   117	(
   118	    OBJGPU *pGpu,
   119	    KernelBus *pKernelBus
   120	)
   121	{
   122	    NvU32 apertureIdx = 0;
   123	    // XAL_P2P is not supported on TEGRA chips
   124	    pKernelBus->xalApertureCount = XAL_BASE_TYPE_COUNT - 1;
   125	    pKernelBus->xalApertures = portMemAllocNonPaged(pKernelBus->xalApertureCount * sizeof(*pKernelBus->xalApertures));
   126	    NV_CHECK_OR_RETURN(LEVEL_ERROR, pKernelBus->xalApertures != NULL, NV_ERR_NO_MEMORY);
   127	    portMemSet(pKernelBus->xalApertures, 0, pKernelBus->xalApertureCount * sizeof(*pKernelBus->xalApertures));
   128	
   129	    ioaprtInit(&(pKernelBus->xalApertures[apertureIdx]), pGpu->pIOApertures[DEVICE_INDEX_GPU],
   130	                 NV_XAL_BASE_ADDRESS, DRF_SIZE(NV_XAL_EP_ZB));
   131	    return NV_OK;
   132	}
   133	
   134	IoAperture*
   135	kbusGetXalAperture_GB10B
   136	(
   137	    OBJGPU *pGpu,
   138	    KernelBus *pKernelBus,
   139	    XAL_BASE_TYPE baseType
   140	)
   141	{
   142	    NV_ASSERT_OR_RETURN(baseType == XAL_BASE, NULL);
   143	    return &(pKernelBus->xalApertures[baseType]);
   144	}
grep: src/kernel/gpu/gpu_state*: No such file or directory
src/kernel/gpu/gpu.c:2446:            rmStatus = engstateStatePreLoad(pGpu, pEngstate, flags);
src/kernel/gpu/eng_state.c:290:engstateStatePreLoad_IMPL

exec
/bin/bash -lc "grep -nEi 'irq|msi' kernel-open/nvidia/{gpu_owner,pci_adapter}.c | head -75; grep -nE 'irq|msi' reports/blackwell-gb202-r595-attempt-3-serial.log |tail -14; grep -n 'LOG' reports/blackwell-gb202-oracle-analysis.md | head -24" in /mnt/6tb/nvdriver
 succeeded in 0ms:
kernel-open/nvidia/gpu_owner.c:67:static bool live_pci_irq = true;
kernel-open/nvidia/gpu_owner.c:68:module_param(live_pci_irq, bool, 0444);
kernel-open/nvidia/gpu_owner.c:69:MODULE_PARM_DESC(live_pci_irq, "Storm-guarded PCI IRQ arming in LiveEngine (default on; pass 0 to disable)");
kernel-open/nvidia/gpu_owner.c:70:bool nv_rs_live_pci_irq(void) { return live_pci_irq; }
kernel-open/nvidia/gpu_owner.c:439:{ unsigned long flags;spin_lock_irqsave(&registry_lock,flags);return flags; }
kernel-open/nvidia/gpu_owner.c:441:{ spin_unlock_irqrestore(&registry_lock,flags); }
kernel-open/nvidia/gpu_owner.c:460:    if (in_interrupt() || irqs_disabled() || in_atomic()) return -EWOULDBLOCK;
kernel-open/nvidia/pci_adapter.c:35:    raw_spinlock_t timer_irq;
kernel-open/nvidia/pci_adapter.c:36:    raw_spinlock_t fifo_irq;
kernel-open/nvidia/pci_adapter.c:37:    raw_spinlock_t fifo_context_irq;
kernel-open/nvidia/pci_adapter.c:38:    raw_spinlock_t pmu_mutex_irq;
kernel-open/nvidia/pci_adapter.c:39:    raw_spinlock_t pmu_dmem_irq;
kernel-open/nvidia/pci_adapter.c:221:    raw_spin_lock_init(&p->timer_irq);
kernel-open/nvidia/pci_adapter.c:222:    raw_spin_lock_init(&p->fifo_irq);
kernel-open/nvidia/pci_adapter.c:223:    raw_spin_lock_init(&p->fifo_context_irq);
kernel-open/nvidia/pci_adapter.c:224:    raw_spin_lock_init(&p->pmu_mutex_irq);
kernel-open/nvidia/pci_adapter.c:225:    raw_spin_lock_init(&p->pmu_dmem_irq);
kernel-open/nvidia/pci_adapter.c:496:/* BAR mappings remain alive under the IRQ owner's lease. Lifecycle contract:
kernel-open/nvidia/pci_adapter.c:497: * mask, synchronize and close IRQs before mark_removed/drop. Control register
kernel-open/nvidia/pci_adapter.c:499:static int nv_rs_pci_irq_access(struct nv_rs_pci *p, u64 offset, u32 *value, bool write)
kernel-open/nvidia/pci_adapter.c:508:int nv_rs_pci_read32_irq(struct nv_rs_pci *p, u64 offset, u32 *value)
kernel-open/nvidia/pci_adapter.c:509:{ return nv_rs_pci_irq_access(p, offset, value, false); }
kernel-open/nvidia/pci_adapter.c:510:int nv_rs_pci_write32_irq(struct nv_rs_pci *p, u64 offset, u32 value)
kernel-open/nvidia/pci_adapter.c:511:{ return nv_rs_pci_irq_access(p, offset, &value, true); }
kernel-open/nvidia/pci_adapter.c:513:unsigned long nv_rs_pci_timer_irq_lock(struct nv_rs_pci *p)
kernel-open/nvidia/pci_adapter.c:517:    raw_spin_lock_irqsave(&p->timer_irq, flags);
kernel-open/nvidia/pci_adapter.c:521:void nv_rs_pci_timer_irq_unlock(struct nv_rs_pci *p, unsigned long flags)
kernel-open/nvidia/pci_adapter.c:523:    raw_spin_unlock_irqrestore(&p->timer_irq, flags);
kernel-open/nvidia/pci_adapter.c:526:unsigned long nv_rs_pci_fifo_irq_lock(struct nv_rs_pci *p)
kernel-open/nvidia/pci_adapter.c:530:    raw_spin_lock_irqsave(&p->fifo_irq, flags);
kernel-open/nvidia/pci_adapter.c:534:void nv_rs_pci_fifo_irq_unlock(struct nv_rs_pci *p, unsigned long flags)
kernel-open/nvidia/pci_adapter.c:536:    raw_spin_unlock_irqrestore(&p->fifo_irq, flags);
kernel-open/nvidia/pci_adapter.c:550:unsigned long nv_rs_pci_context_irq_lock(struct nv_rs_pci *p)
kernel-open/nvidia/pci_adapter.c:554:    raw_spin_lock_irqsave(&p->fifo_context_irq, flags);
kernel-open/nvidia/pci_adapter.c:558:void nv_rs_pci_context_irq_unlock(struct nv_rs_pci *p, unsigned long flags)
kernel-open/nvidia/pci_adapter.c:560:    raw_spin_unlock_irqrestore(&p->fifo_context_irq, flags);
kernel-open/nvidia/pci_adapter.c:567:    raw_spin_lock_irqsave(&p->pmu_mutex_irq, flags);
kernel-open/nvidia/pci_adapter.c:573:    raw_spin_unlock_irqrestore(&p->pmu_mutex_irq, flags);
kernel-open/nvidia/pci_adapter.c:581:    raw_spin_lock_irqsave(&p->pmu_dmem_irq, flags);
kernel-open/nvidia/pci_adapter.c:587:    raw_spin_unlock_irqrestore(&p->pmu_dmem_irq, flags);
66:[    0.002942] ACPI: INT_SRC_OVR (bus 0 bus_irq 0 global_irq 2 dfl dfl)
67:[    0.002943] ACPI: INT_SRC_OVR (bus 0 bus_irq 5 global_irq 5 high level)
68:[    0.002944] ACPI: INT_SRC_OVR (bus 0 bus_irq 9 global_irq 9 high level)
69:[    0.002944] ACPI: INT_SRC_OVR (bus 0 bus_irq 10 global_irq 10 high level)
70:[    0.002945] ACPI: INT_SRC_OVR (bus 0 bus_irq 11 global_irq 11 high level)
133:[    0.041848] NR_IRQS: 524544, nr_irqs: 456, preallocated irqs: 16
361:[    0.333751] 00:03: ttyS0 at I/O 0x3f8 (irq = 4, base_baud = 115200) is a 16550A
367:[    0.337195] i8042: PNP: PS/2 Controller [PNP0303:KBD,PNP0f13:MOU] at 0x60,0x64 irq 1,12
368:[    0.337759] serio: i8042 KBD port at 0x60,0x64 irq 1
369:[    0.337762] serio: i8042 AUX port at 0x60,0x64 irq 12
374:[    0.338362] rtc_cmos PNP0B00:00: alarms up to one day, y3k, 242 bytes nvram, hpet irqs

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && grep -nE '"'^kgsp(Bootstrap|PrepareForBootstrap|ResetHw)_GH100'"' src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c; grep -rn 'kgspPrepareForBootstrap_GH100' src/kernel; nl -ba src/kernel/gpu/bus/arch/maxwell/kern_bus_gm107.c | sed -n '4252,4314p'; nl -ba arch/nvalloc/unix/src/osinit.c | sed -n '1512,1574p;1090,1173p'; grep -nE 'INTERRUPT_TYPE_DISABLED' inc/kernel/gpu/intr/* | head -6" in /mnt/6tb/nvdriver
 succeeded in 0ms:
113:kgspResetHw_GH100
793:kgspPrepareForBootstrap_GH100
935:kgspBootstrap_GH100
src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:793:kgspPrepareForBootstrap_GH100
  4252	NV_STATUS kbusSetBarsApertureSize_GM107
  4253	(
  4254	    OBJGPU    *pGpu,
  4255	    KernelBus *pKernelBus,
  4256	    NvU32      gfid
  4257	)
  4258	{
  4259	    NvU32 data32;
  4260	    NvU32 maxRmAddressibleBar2SizeMb = pKernelBus->bIsEntireBar2RegionVirtuallyAddressible ?
  4261	                                       BUS_BAR2_APERTURE_MB : BUS_BAR2_RM_APERTURE_MB;
  4262	
  4263	    //
  4264	    // Setup BAR1 aperture size only for GFID_VF
  4265	    // GFID_PF is done in StateInit phase
  4266	    //
  4267	    if (IS_GFID_VF(gfid))
  4268	    {
  4269	        kbusDetermineBar1ApertureLength(pKernelBus, gfid);
  4270	    }
  4271	
  4272	    //
  4273	    // Setup BAR2 aperture size
  4274	    // Check to see if a BAR2 aperture size override has been specified.
  4275	    //
  4276	    if (((NV_OK == osReadRegistryDword(pGpu, NV_REG_STR_RM_BAR2_APERTURE_SIZE_MB,
  4277	                        &data32))) && data32 && data32 <= maxRmAddressibleBar2SizeMb)
  4278	    {
  4279	        // Set the BAR2 aperture size based on the override
  4280	        pKernelBus->bar2[gfid].rmApertureLimit = (data32 << 20) - 1;
  4281	        //
  4282	        // This shrinks the bar2 page table and has the side-effect of not
  4283	        // configuring the upper part of bar2 used for VESA access (because we
  4284	        // only apply override if < BUS_BAR2_RM_APERTURE_MB).
  4285	        //
  4286	        pKernelBus->bar2[gfid].cpuVisibleLimit  = (data32 << 20) - 1;
  4287	    }
  4288	    else
  4289	    {
  4290	        //
  4291	        // For simulation mods we limit BAR2 size to decrease PTE init time.
  4292	        // Backdoor fmodel/RTL could use the standard settings, but want to
  4293	        // keep the code path the same for emulation.  With a 8MB BAR2 we do
  4294	        // not expect instance memory to evict a cached mapping.
  4295	        //
  4296	        if ((IS_SIM_MODS(GPU_GET_OS(pGpu)) && IS_SILICON(pGpu) == 0) || (!RMCFG_FEATURE_MODS_FEATURES && IS_SIMULATION(pGpu)))
  4297	        {
  4298	            // Temporarily increasing the RM aperture size to 16MB - Bug 3317956
  4299	            if (gpuIsCCFeatureEnabled(pGpu))
  4300	                pKernelBus->bar2[gfid].rmApertureLimit = (BUS_BAR2_RM_APERTURE_MB << 20) - 1;  // 16MB
  4301	            else
  4302	                pKernelBus->bar2[gfid].rmApertureLimit = ((BUS_BAR2_RM_APERTURE_MB >> 1) << 20) - 1;  // 8MB
  4303	            pKernelBus->bar2[gfid].cpuVisibleLimit = pKernelBus->bar2[gfid].rmApertureLimit;        // No VESA space
  4304	        }
  4305	        else
  4306	        {
  4307	            pKernelBus->bar2[gfid].cpuVisibleLimit = (BUS_BAR2_APERTURE_MB << 20) - 1;
  4308	            pKernelBus->bar2[gfid].rmApertureLimit = (maxRmAddressibleBar2SizeMb << 20) - 1;
  4309	        }
  4310	    }
  4311	
  4312	    return NV_OK;
  4313	}
  4314	
  1090	RmDeterminePrimaryDevice(OBJGPU *pGpu)
  1091	{
  1092	    nv_state_t *nv = NV_GET_NV_STATE(pGpu);
  1093	
  1094	    // Skip updating nv->primary_vga while RM is recovering after GPU reset
  1095	    if (nv->flags & NV_FLAG_IN_RECOVERY)
  1096	    {
  1097	        return;
  1098	    }
  1099	
  1100	    nv->primary_vga = NV_FALSE;
  1101	
  1102	    //
  1103	    // In case of Passthru, GPU will always be secondary
  1104	    //
  1105	    if (IS_PASSTHRU(pGpu))
  1106	    {
  1107	        return;
  1108	    }
  1109	
  1110	    //
  1111	    // In case of VIRTUAL GPU, there is no display, hence it will be secondary
  1112	    //
  1113	    if (IS_VIRTUAL(pGpu))
  1114	    {
  1115	        return;
  1116	    }
  1117	
  1118	    RmAssignPrimaryVga(nv, pGpu);
  1119	
  1120	    NV_DEV_PRINTF(NV_DBG_SETUP, nv, " is %s VGA\n",
  1121	              !!nv->primary_vga ? "primary" : "not primary");
  1122	
  1123	    //
  1124	    // If GPU is driving any frame buffer console(vesafb, efifb etc)
  1125	    // mark the console as client driven and GPU as Primary.
  1126	    //
  1127	    nv->client_managed_console = rm_get_uefi_console_status(nv);
  1128	
  1129	    NV_DEV_PRINTF(NV_DBG_SETUP, nv, " is %s UEFI console device\n",
  1130	              nv->client_managed_console ? "primary" : "not primary");
  1131	
  1132	    pGpu->setProperty(pGpu, PDB_PROP_GPU_PRIMARY_DEVICE,
  1133	                      (nv->client_managed_console || !!nv->primary_vga));
  1134	}
  1135	
  1136	static void
  1137	RmSetConsolePreservationParams(OBJGPU *pGpu)
  1138	{
  1139	    nv_state_t *nv = NV_GET_NV_STATE(pGpu);
  1140	    NvU64 fbBaseAddress = 0;
  1141	    NvU64 fbConsoleSize = 0;
  1142	    MemoryManager *pMemoryManager = GPU_GET_MEMORY_MANAGER(pGpu);
  1143	    KernelBus *pKernelBus = GPU_GET_KERNEL_BUS(pGpu);
  1144	    //
  1145	    // PDB_PROP_GPU_PRIMARY_DEVICE should be NV_FALSE for vGPU configuration so
  1146	    // return early
  1147	    //
  1148	    if (os_is_vgx_hyper() || IS_VIRTUAL(pGpu))
  1149	        return;
  1150	
  1151	    if (!gpuFuseSupportsDisplay_HAL(pGpu))
  1152	    {
  1153	        return;
  1154	    }
  1155	
  1156	    //
  1157	    // If this is the zero FB SOC GPU with a console in system carveout, then
  1158	    // the console memory is not mapped onto the BAR. The kernel can directly
  1159	    // access the console memory, while the GPU accesses system carveout memory
  1160	    // through the SMMU.
  1161	    // The carveout is a reserved region of system memory that doesn’t get used
  1162	    // in standard memory allocation.
  1163	    //
  1164	    // In this scenario, you don’t need to reserve console memory or BAR mapping.
  1165	    //
  1166	    if (NV_HAS_CONSOLE_IN_SYSMEM_CARVEOUT(nv))
  1167	    {
  1168	        return;
  1169	    }
  1170	
  1171	    //
  1172	    // Check the OS layer for any video memory used by a console
  1173	    // driver that should be reserved.
  1512	RmSetupRegisters(
  1513	    nv_state_t *nv,
  1514	    UNIX_STATUS *status
  1515	)
  1516	{
  1517	    NV_STATUS ret;
  1518	
  1519	    NV_DEV_PRINTF(NV_DBG_SETUP, nv, "RmSetupRegisters for 0x%x:0x%x\n",
  1520	              nv->pci_info.vendor_id, nv->pci_info.device_id);
  1521	    NV_DEV_PRINTF(NV_DBG_SETUP, nv, "pci config info:\n");
  1522	    NV_DEV_PRINTF(NV_DBG_SETUP, nv, "   registers look  like: 0x%" NvU64_fmtx " 0x%" NvU64_fmtx,
  1523	              nv->regs->cpu_address, nv->regs->size);
  1524	
  1525	    if (nv->fb != NULL)
  1526	    {
  1527	        NV_DEV_PRINTF(NV_DBG_SETUP, nv, "   fb        looks like: 0x%" NvU64_fmtx " 0x%" NvU64_fmtx "\n",
  1528	                nv->fb->cpu_address, nv->fb->size);
  1529	    }
  1530	
  1531	    nv_os_map_kernel_space(nv, nv->regs);
  1532	
  1533	    if (nv->regs->map == NULL)
  1534	    {
  1535	        NV_DEV_PRINTF(NV_DBG_ERRORS, nv, "Failed to map regs registers!!\n");
  1536	        RM_SET_ERROR(*status, RM_INIT_REG_SETUP_FAILED);
  1537	        status->rmStatus   = NV_ERR_OPERATING_SYSTEM;
  1538	        return;
  1539	    }
  1540	    NV_DEV_PRINTF(NV_DBG_SETUP, nv, "Successfully mapped framebuffer and registers\n");
  1541	    NV_DEV_PRINTF(NV_DBG_SETUP, nv, "final mappings:\n");
  1542	    NV_DEV_PRINTF(NV_DBG_SETUP, nv, "    regs: 0x%" NvU64_fmtx " 0x%" NvU64_fmtx " 0x%p\n",
  1543	              nv->regs->cpu_address, nv->regs->size, nv->regs->map);
  1544	
  1545	    ret = RmSetupDpauxRegisters(nv, status);
  1546	    if (ret != NV_OK)
  1547	        goto err_unmap_disp_regs;
  1548	
  1549	    ret = RmSetupHdacodecRegisters(nv, status);
  1550	    if (ret != NV_OK)
  1551	    {
  1552	        RmTeardownDpauxRegisters(nv);
  1553	        goto err_unmap_disp_regs;
  1554	    }
  1555	
  1556	    ret = RmSetupMipiCalRegisters(nv, status);
  1557	    if (ret != NV_OK)
  1558	    {
  1559	        RmTeardownHdacodecRegisters(nv);
  1560	        RmTeardownDpauxRegisters(nv);
  1561	        goto err_unmap_disp_regs;
  1562	    }
  1563	
  1564	    return;
  1565	
  1566	err_unmap_disp_regs:
  1567	    if (nv->regs && nv->regs->map)
  1568	    {
  1569	        osUnmapKernelSpace(nv->regs->map, nv->regs->size);
  1570	        nv->regs->map = 0;
  1571	    }
  1572	
  1573	    return;
  1574	}

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && python3 - <<'PY'
import re
from pathlib import Path
for p in Path('src/kernel/gpu').rglob('*.c'):
 s=p.read_text(errors='replace')
 for m in re.finditer(r'\\b(\\w+ConstructEngine_\\w+)\\s*\\(["'^;{}]*?'"\\)\\s*\\{',s):
  b=s[m.end():].split('\\n}',1)[0]
  for l in b.splitlines():
   if re.search(r'([Ss]etup|[Ee]nable|[Dd]isable|[Pp]rogram|[Ww]rite|[Rr]eset|[Mm]mio|REG_WR|[Mm]ask|[Ss]cratch|[Ii]nitializeHw)\\w*\\(',l): print(p.name, m[1],l.strip())
PY" in /mnt/6tb/nvdriver
 succeeded in 16ms:
kernel_bif.c kbifConstructEngine_IMPL kbifDisableP2PTransactions_HAL(pGpu, pKernelBif);
kernel_gsp.c kgspConstructEngine_IMPL nvStatus = _kgspSetupTaskRmInstrumentationStructure(pGpu, pKernelGsp, engDesc);
conf_compute.c confComputeConstructEngine_IMPL if (gpuIsCCEnabledInHw_HAL(pGpu))
conf_compute.c confComputeConstructEngine_IMPL else if (gpuIsProtectedPcieEnabledInHw_HAL(pGpu))
conf_compute.c confComputeConstructEngine_IMPL if (gpuIsDevModeEnabledInHw_HAL(pGpu))
conf_compute.c confComputeConstructEngine_IMPL if (gpuIsMultiGpuNvleEnabledInHw_HAL(pGpu)
conf_compute.c confComputeConstructEngine_IMPL if ((sysGetStaticConfig(pSys)->bOsCCEnabled) && !gpuIsCCEnabledInHw_HAL(pGpu) &&
conf_compute.c confComputeConstructEngine_IMPL !gpuIsProtectedPcieEnabledInHw_HAL(pGpu))
conf_compute.c confComputeConstructEngine_IMPL NV_ASSERT_OK_OR_RETURN(confComputeEnableKeyRotationSupport_HAL(pGpu, pConfCompute));
conf_compute.c confComputeConstructEngine_IMPL NV_ASSERT_OK_OR_RETURN(confComputeEnableInternalKeyRotationSupport_HAL(pGpu, pConfCompute));
kern_gmmu.c kgmmuConstructEngine_IMPL if (gpuIsCacheOnlyModeEnabled(pGpu))
kern_gmmu.c kgmmuConstructEngine_IMPL gpuIsUnifiedMemorySpaceEnabled(pGpu));
kern_gmmu.c kgmmuConstructEngine_IMPL (IS_VIRTUAL_WITH_SRIOV(pGpu) && gpuIsWarBug200577889SriovHeavyEnabled(pGpu))))

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && nl -ba src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '793,1068p' | grep -vE '"'^'"\\s*[0-9]+\\s*(//|/\\*|\\*|"'$)'"' ; nl -ba src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c | sed -n '36,74p'; nl -ba src/nvidia/src/kernel/gpu/gpu.c | sed -n '2415,2450p'; grep -n -B1 -A2 'intrGetIntrEnFromHw_b2b553' src/nvidia/generated/g_intr_nvoc.h | tail -5" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   793	kgspPrepareForBootstrap_GH100
   794	(
   795	    OBJGPU *pGpu,
   796	    KernelGsp *pKernelGsp,
   797	    KernelGspBootMode bootMode
   798	)
   799	{
   800	    KernelFsp *pKernelFsp = GPU_GET_KERNEL_FSP(pGpu);
   801	    KernelSec2 *pKernelSec2 = GPU_GET_KERNEL_SEC2(pGpu);
   804	    if (!IS_GSP_CLIENT(pGpu))
   805	    {
   806	        NV_PRINTF(LEVEL_ERROR, "IS_GSP_CLIENT is not set.\n");
   807	        return NV_ERR_NOT_SUPPORTED;
   808	    }
   811	    NV_CHECK_OK_OR_RETURN(LEVEL_ERROR,
   812	            kgspSetupGspFmcArgs_HAL(pGpu, pKernelGsp, bootMode));
   814	    if (pKernelFsp != NULL && !pKernelFsp->getProperty(pKernelFsp, PDB_PROP_KFSP_DISABLE_GSPFMC))
   815	    {
   816	        pKernelFsp->setProperty(pKernelFsp, PDB_PROP_KFSP_GSP_MODE_GSPRM, NV_TRUE);
   817	        NV_CHECK_OK_OR_RETURN(LEVEL_ERROR,
   818	            kfspPrepareBootCommands_HAL(pGpu, pKernelFsp));
   819	    }
   820	    else if (pKernelSec2 != NULL && pKernelSec2->getProperty(pKernelSec2, PDB_PROP_KSEC2_BOOT_GSPFMC))
   821	    {
   822	        NV_PRINTF(LEVEL_INFO, "Sec2 preparing for GSPRM boot\n");
   823	        pKernelSec2->setProperty(pKernelSec2, PDB_PROP_KSEC2_GSP_MODE_GSPRM, NV_TRUE);
   824	        NV_CHECK_OK_OR_RETURN(LEVEL_ERROR,
   825	            ksec2PrepareBootCommands_HAL(pGpu, pKernelSec2));
   826	    }
   828	    return NV_OK;
   829	}
   831	void kgspFmcResetErrorCode_GH100
   832	(
   833	    OBJGPU *pGpu,
   834	    KernelGsp *pKernelGsp
   835	)
   836	{
   837	    GPU_REG_WR32(pGpu, NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR, 0);
   838	}
   840	NvBool kgspFmcCheckForErrorCode_GH100
   841	(
   842	    OBJGPU *pGpu,
   843	    KernelGsp *pKernelGsp
   844	)
   845	{
   846	    NvU32 errorCode = GPU_REG_RD32(pGpu, NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR);
   847	    if (errorCode == 0)
   848	    {
   849	        return NV_FALSE;
   850	    }
   851	    return NV_TRUE;
   852	}
   855	void kgspFmcReportErrorCode_GH100
   856	(
   857	    OBJGPU *pGpu,
   858	    KernelGsp *pKernelGsp
   859	)
   860	{
   861	    NvU32 errorCode = GPU_REG_RD32(pGpu, NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR);
   862	    if (errorCode == 0)
   863	    {
   864	        return;
   865	    }
   868	    NvU32 version = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _VARIANT, errorCode);
   869	    NvU32 encodedPartitionID = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _PARTITION, errorCode);
   871	    if (encodedPartitionID > GSP_FMC_ERROR_CODES_LATEST_IMPL_PART_ID)
   872	    {
   873	        return;
   874	    }
   877	    NvU32 partitionID = (encodedPartitionID - 1) & GSP_FMC_PARTITION_ID_MASK;
   879	    switch (version)
   880	    {
   881	        case GSP_FMC_ERROR_VARIANT_SK:
   882	        {
   884	            NvU32 sk_phase = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _SK_PHASE, errorCode);
   885	            NvU32 sk_error = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _SK_ERROR, errorCode);
   887	            {
   888	            NV_PRINTF(LEVEL_ERROR,
   889	                      "Fatal GSP-FMC Error: SK error code =0x%x, phase 0x%x\n",
   890	                      sk_error, sk_phase);
   891	            }
   892	            break;
   893	        }
   894	        case GSP_FMC_ERROR_VARIANT_GENERIC:
   895	        {
   896	            NvU32 err  = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _GENERIC_ERROR_CODE, errorCode);
   897	            NvU32 info = DRF_VAL(_PBUS, _SW_SCRATCH_GSP_FMC_ERROR, _GENERIC_ADDITIONAL_INFO, errorCode);
   899	            {
   900	                NV_PRINTF(LEVEL_ERROR,
   901	                          "Fatal GSP-FMC Error: version=0x%x, partition=0x%x, error code=0x%x, additional info=0x%x\n",
   902	                          version, partitionID, err, info);
   903	            }
   904	            break;
   905	        }
   906	        default:
   907	        {
   908	            NV_PRINTF(LEVEL_ERROR,
   909	                      "Fatal GSP-FMC Error: Unknown version (0x%x). Full error code: 0x%x\n",
   910	                      version, errorCode);
   911	            break;
   912	        }
   913	    }
   914	}
   934	NV_STATUS
   935	kgspBootstrap_GH100
   936	(
   937	    OBJGPU         *pGpu,
   938	    KernelGsp      *pKernelGsp,
   939	    KernelGspBootMode bootMode
   940	)
   941	{
   942	    KernelFalcon *pKernelFalcon = staticCast(pKernelGsp, KernelFalcon);
   943	    KernelFsp    *pKernelFsp = GPU_GET_KERNEL_FSP(pGpu);
   944	    KernelSec2   *pKernelSec2 = GPU_GET_KERNEL_SEC2(pGpu);
   945	    NV_STATUS     status = NV_OK;
   946	    NvU32         mailbox0;
   949	    kgspFmcResetErrorCode_HAL(pGpu, pKernelGsp);
   955	    kflcnSetRiscvMode(pKernelFalcon, NV_TRUE);
   957	    if (pKernelFsp != NULL && !pKernelFsp->getProperty(pKernelFsp, PDB_PROP_KFSP_DISABLE_GSPFMC))
   958	    {
   964	        if (bootMode != KGSP_BOOT_MODE_NORMAL)
   965	        {
   966	            pKernelFsp->pCotPayload->frtsVidmemOffset = 0;
   967	            pKernelFsp->pCotPayload->frtsVidmemSize = 0;
   968	        }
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
  1024	    Spdm *pSpdm = GPU_GET_SPDM(pGpu);
  1026	    if (pSpdm != NULL && pSpdm->getProperty(pSpdm, PDB_PROP_SPDM_ENABLED))
  1027	    {
  1028	        NV_ASSERT_OR_RETURN(rmapiLockIsOwner(), NV_ERR_INVALID_LOCK_STATE);
  1029	        NV_ASSERT_OK_OR_RETURN(_kgspEstablishSpdmSession(pGpu, pKernelGsp));
  1030	    }
  1038	    if (bootMode == KGSP_BOOT_MODE_NORMAL)
  1039	    {
  1040	        status = kgspSendInitRpcs(pGpu, pKernelGsp);
  1041	        if (status != NV_OK)
  1042	        {
  1043	            NV_PRINTF(LEVEL_ERROR, "kgspSendInitRpcs failed 0x%x!\n", status);
  1044	            return status;
  1045	        }
  1046	    }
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
  1062	        NV_PRINTF(LEVEL_ERROR, "NV_PGSP_FALCON_MAILBOX0 = 0x%x\n",
  1063	                  kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX0));
  1064	        NV_PRINTF(LEVEL_ERROR, "NV_PGSP_FALCON_MAILBOX1 = 0x%x\n",
  1065	                  kflcnRegRead_HAL(pGpu, pKernelFalcon, NV_PFALCON_FALCON_MAILBOX1));
  1066	        return status;
  1067	    }
  1068	    else if (kgspFmcCheckForErrorCode_HAL(pGpu, pKernelGsp) == NV_TRUE)
    36	
    37	static void
    38	kmemsysInitRegistryOverrides
    39	(
    40	    OBJGPU *pGpu,
    41	    KernelMemorySystem *pKernelMemorySystem
    42	)
    43	{
    44	    NvU32 data32;
    45	
    46	    //
    47	    // Bug 1032432. Check regkey for FB pull
    48	    //
    49	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_L2_CLEAN_FB_PULL, &data32) == NV_OK)
    50	    {
    51	        if (data32 == NV_REG_STR_RM_L2_CLEAN_FB_PULL_DISABLED)
    52	            pKernelMemorySystem->bL2CleanFbPull = NV_FALSE;
    53	    }
    54	
    55	    if ((osReadRegistryDword(pGpu, NV_REG_STR_RM_OVERRIDE_TO_GMK, &data32) == NV_OK) &&
    56	        (data32 != NV_REG_STR_RM_OVERRIDE_TO_GMK_DISABLED))
    57	    {
    58	        pKernelMemorySystem->overrideToGMK = data32;
    59	    }
    60	
    61	    if ((osReadRegistryDword(pGpu, NV_REG_STR_RM_OVERRIDE_COHERENT_CPU_FB_BASE, &data32)) == NV_OK)
    62	    {
    63	        pKernelMemorySystem->coherentCpuFbBaseOverride.bEnabled = NV_TRUE;
    64	        pKernelMemorySystem->coherentCpuFbBaseOverride.value = (NvU64)data32 << 32ULL;
    65	    }
    66	
    67	    if ((osReadRegistryDword(pGpu, NV_REG_STR_RM_OVERRIDE_NON_PASID_ATS_SUPPORT, &data32)) == NV_OK)
    68	    {
    69	        pKernelMemorySystem->nonPasIdAtsOverride.bEnabled = NV_TRUE;
    70	        pKernelMemorySystem->nonPasIdAtsOverride.bValue = !!data32;
    71	    }
    72	}
    73	
    74	NV_STATUS
  2415	    OBJGPU *pGpu,
  2416	    NvU32   flags
  2417	)
  2418	{
  2419	    NV_STATUS      rmStatus           = NV_OK;
  2420	    ENGDESCRIPTOR *pEngDescriptorList = gpuGetLoadEngineDescriptors(pGpu);
  2421	    NvU32          numEngDescriptors  = gpuGetNumEngDescriptors(pGpu);
  2422	    NvU32          curEngDescIdx;
  2423	    NvU64          startTimens = 0U;
  2424	
  2425	    NV_ASSERT_OK(
  2426	        osGetPerformanceCounter(&startTimens));
  2427	
  2428	    // Order is determined by gpuGetChildrenOrder_HAL pulling gpuChildOrderList array
  2429	    for (curEngDescIdx = 0; curEngDescIdx < numEngDescriptors; curEngDescIdx++)
  2430	    {
  2431	        ENGSTATE_TRANSITION_DATA engTransitionData;
  2432	        ENGDESCRIPTOR curEngDescriptor = pEngDescriptorList[curEngDescIdx];
  2433	        OBJENGSTATE *pEngstate = gpuGetEngstate(pGpu, curEngDescriptor);
  2434	
  2435	        if (pEngstate == NULL)
  2436	        {
  2437	            continue;
  2438	        }
  2439	
  2440	        rmStatus = gpuLoadFailurePathTest(pGpu, NV_REG_STR_GPU_LOAD_FAILURE_TEST_STAGE_PRELOAD, curEngDescIdx, NV_FALSE);
  2441	        if (rmStatus == NV_OK)
  2442	        {
  2443	            RMTRACE_ENGINE_PROFILE_EVENT("gpuStatePreLoadEngStart", curEngDescriptor, pGpu->registerAccess.regReadCount, pGpu->registerAccess.regWriteCount);
  2444	
  2445	            engstateLogStateTransitionPre(pEngstate, ENGSTATE_STATE_PRE_LOAD, &engTransitionData);
  2446	            rmStatus = engstateStatePreLoad(pGpu, pEngstate, flags);
  2447	            engstateLogStateTransitionPost(pEngstate, ENGSTATE_STATE_PRE_LOAD, &engTransitionData);
  2448	
  2449	            RMTRACE_ENGINE_PROFILE_EVENT("gpuStatePreLoadEngEnd", curEngDescriptor, pGpu->registerAccess.regReadCount, pGpu->registerAccess.regWriteCount);
  2450	        }
2162-
2163:static inline NvU32 intrGetIntrEnFromHw_b2b553(OBJGPU *pGpu, struct Intr *pIntr, struct THREAD_STATE_NODE *arg3){
2164-    return 0;
2165-}

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && grep -rnE 'NV_P.*(SYS_TIMER|TIMER).*OFFSET|tmrSetCurrentTime_' src/nvidia/src/kernel/gpu/timer | head -32; grep -rnE 'nv_init_msix\\(' kernel-open/nvidia | head; grep -nEi 'BAR|MSI' /mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-analysis.md | head -38; grep -n 'EXECUTE_READ' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/kernel/gpu/timer/arch/volta/timer_gv100.c:47:tmrSetCurrentTime_GV100
src/nvidia/src/kernel/gpu/timer/arch/hopper/timer_gh100.c:49:NV_STATUS tmrSetCurrentTime_GH100
src/nvidia/src/kernel/gpu/timer/arch/hopper/timer_gh100.c:91:        GPU_REG_WR32(pGpu, NV_PGC6_SCI_SYS_TIMER_OFFSET_1, NvU64_HI32(sysTimerOffsetNs));
src/nvidia/src/kernel/gpu/timer/arch/hopper/timer_gh100.c:92:        GPU_REG_WR32(pGpu, NV_PGC6_SCI_SYS_TIMER_OFFSET_0, NvU64_LO32(sysTimerOffsetNs) |
src/nvidia/src/kernel/gpu/timer/arch/blackwell/timer_gb10b.c:46:NV_STATUS tmrSetCurrentTime_GB10B
src/nvidia/src/kernel/gpu/timer/arch/maxwell/timer_gm107.c:48:tmrSetCurrentTime_GM107
kernel-open/nvidia/nv-msi.c:67:void NV_API_CALL nv_init_msix(nv_state_t *nv)
kernel-open/nvidia/nv.c:1448:                    nv_init_msix(nv);
55:chain (0x40 PM → 0x48 MSI → 0x9c vendor). Stock does not walk the chain: it reads the fixed
71:    - `clPdbProperties`, now in 595 order (bits 17 and 32 under KVM, 0 and 32 on bare metal);

exec
/bin/bash -lc "grep -n -E 'fn gb20x_pre_boot_checks|fn gb20x_set_current_time|fn r595_teardown|fn .*query' src/nvidia/src/gpu/{gsp_boot_gb20x,gsp_boot_r595}.rs; grep -n 'valid_reg_read' src/nvidia/src/gpu/gsp_boot_r595.rs; grep -rn 'SYS_SCRATCH|SPDM' src/nvidia/src/gpu/gsp_boot_gb20x.rs; cat reports/blackwell-gb202-oracle-analysis.md | sed -n '36,67p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/gpu/gsp_boot_gb20x.rs:300:pub fn gb20x_query_clock_boost(
src/nvidia/src/gpu/gsp_boot_gb20x.rs:348:pub fn gb20x_pre_boot_checks(
src/nvidia/src/gpu/gsp_boot_gb20x.rs:391:pub fn gb20x_set_current_time(h: &mut impl SequencerHost, os_time_ns: u64) -> Option<u64> {
src/nvidia/src/gpu/gsp_boot_r595.rs:924:pub const fn r595_teardown(cot_sent: bool, halted: bool, engine_reset: bool) -> R595Teardown {
579:pub const fn valid_reg_read(v: u32) -> bool {
640:            Ok(v) if valid_reg_read(v) && v & PROCESSOR_SUSPENDED != 0 => {
652:            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
**`GspSystemInfo` (`GSP_SET_SYSTEM_INFO`):** this is where we diverged. Rows marked † were found
from the guest config dump in the oracle log: our attempt-2 values came from Linux capability
helpers, which find no PCIe capability here (see the note below the table).

| Field (offset) | Stock | Attempt 2 (ours) | Stock source |
|---|---|---|---|
| `pciConfigMirrorBase/Size` (0x50/0x54) | 0x92000 / 0x1000 | 0 / 0 | `kbifGetPciConfigSpacePriMirror_GH100` = `NV_EP_PCFGM`. GB202 binds the GH100 HAL. Our "Blackwell has no mirror" was true only for GB100/GB102/GB11x |
| `pcieAtomicsCplDeviceCapMask` (0x64) | 0x3f | 0 | `kbifReadPcieCplCapsFromConfigSpace_GB10B`: DEVCAP2 at config 0x84 (32/64-bit completer) |
| `clPdbProperties` (0x70) | 0x100020000 | 0x1 | `clSyncWithGsp_IMPL` order: IO_COHERENT bit 32 (`clConstruct` default), NOSNOOP_NOT_CAPABLE bit 17 (passthrough). An HVM guest skips host-bridge detection, so bit 0 stays clear |
| `upstreamAddressValid` (0x89) | 1 | 0 | `objClInitGpuPortData`: valid even when no upstream port is found |
| `acpiMethodData` (0xa0..0x344) | bValid 1, DOD status 0xffff with len 0x40, JT and CAPS status 0x59 | all 0 | `_acpiCacheMethodData` with the ACPI methods absent |
| `bIsUnixHdmiFrlComplianceEnabled` (0x381) | 1 | 0 | NVOC default (`g_gpu_nvoc.c`) |
| `bWindowChannelAlwaysMapped` (0x3a3) | 1 | 0 | NVOC default (`g_kern_disp_nvoc.c`) |
| `pcieLinkCap` (0x384) † | 0x457905 | (0) | `kbifGetGpuLinkCapabilities`: fixed `NV_EP_PCFG_GPU_LINK_CAPABILITIES` 0x6c |
| `bFlrSupported` (0x7d) † | 1 | (0) | `kbifCacheFlrSupport_GH100`: config 0x64 bit 28 |
| `pf0DeviceControl2Reg` (0x3ac) | 0 | (DEVCTL2 or 0) | `kbifCacheDeviceControlStatus2Reg` is a no-op stub off GB100/GB11x |

† **Why the capability helpers fail here.** In this guest QEMU presents the GPU as conventional PCI
on the root bus. The PCIe capability at config 0x60 exists but is not linked into the capability
chain (0x40 PM → 0x48 MSI → 0x9c vendor). Stock does not walk the chain: it reads the fixed
`NV_EP_PCFG_GPU_*` offsets. Linux `pcie_capability_read_dword` finds nothing.

Which of these divergences triggered GSP-RM's `INVALID_STATE` cannot be told from the host. The
config mirror, the link capability and the platform flags are the plausible ones. All of them are
now fixed, so the question no longer blocks.

## Fixes (offline, no GPU access)

- **`src/nvidia/src/gpu/gsp_sysinfo_595.rs`.**
  - Field fixes:
    - the GB20x config mirror;
    - the completer-atomics mask from DEVCAP2 (`cpl_atomics_mask`);

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && grep -rn '"'^kgspWaitForGfwBootOk_'"\\|"'^gpuGetIdInfo_GB100'"' src/kernel/gpu; nl -ba src/kernel/gpu/arch/blackwell/kern_gpu_gb100.c | sed -n '948,1008p'; grep -nEi '0x100|PCIE|PMU|_WR32' arch/nvalloc/unix/src/osinit.c | head -48; nl -ba src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '952,1034p'; grep -rn '#define INTERRUPT_TYPE_DISABLED' ../ | head -5" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/kernel/gpu/arch/blackwell/kern_gpu_gb100.c:948:gpuGetIdInfo_GB100(OBJGPU *pGpu)
src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:247:kgspWaitForGfwBootOk_GH100
src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:1167:kgspWaitForGfwBootOk_TU102
   948	gpuGetIdInfo_GB100(OBJGPU *pGpu)
   949	{
   950	    NvU32 data;
   951	    NvU32 deviceId;
   952	
   953	    if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_REVISION_ID_AND_CLASS_CODE, &data) != NV_OK)
   954	    {
   955	        NV_PRINTF(LEVEL_ERROR,
   956	                "unable to read NV_PF0_REVISION_ID_AND_CLASS_CODE\n");
   957	        return;
   958	    }
   959	
   960	    // we only need the FIB and MASK values
   961	    pGpu->idInfo.PCIRevisionID = (data & ~GPU_DRF_SHIFTMASK(NV_PF0_REVISION_ID_AND_CLASS_CODE_PROGRAMMING_INTERFACE)
   962	                                       & ~GPU_DRF_SHIFTMASK(NV_PF0_REVISION_ID_AND_CLASS_CODE_SUB_CLASS_CODE)
   963	                                       & ~GPU_DRF_SHIFTMASK(NV_PF0_REVISION_ID_AND_CLASS_CODE_BASE_CLASS_CODE));
   964	
   965	    if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_SUBSYSTEM_ID_AND_VENDOR_ID, &data) != NV_OK)
   966	    {
   967	        NV_PRINTF(LEVEL_ERROR, "unable to read NV_PF0_SUBSYSTEM_ID_AND_VENDOR_ID\n");
   968	        return;
   969	    }
   970	    pGpu->idInfo.PCISubDeviceID = data;
   971	
   972	    if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_DEVICE_VENDOR_ID, &deviceId) != NV_OK)
   973	    {
   974	        NV_PRINTF(LEVEL_ERROR, "unable to read NV_PF0_DEVICE_VENDOR_ID\n");
   975	        return;
   976	    }
   977	    // For universal GPU use unlatched value
   978	    pGpu->idInfo.PCIDeviceID = deviceId;
   979	
   980	    if (IS_VIRTUAL(pGpu) || IS_GSP_CLIENT(pGpu))
   981	    {
   982	        //
   983	        // In vgpu production environment, RM replaces direct GPU register
   984	        // reads in NV_XTL space w/ OS pci reads when running inside the VF. It
   985	        // therefore gets the correct device id. The same mechanism is not used
   986	        // when running on MODS. Hence, RM gets bogus values of device id on
   987	        // MODS runs. In this case, RM will have to explicitly ask MODS to
   988	        // issue a read of the NV_PF0_DEVICE_VENDOR_ID register from the PF's pci
   989	        // config space.
   990	        //
   991	        if (RMCFG_FEATURE_PLATFORM_MODS && IS_VIRTUAL_WITH_SRIOV(pGpu))
   992	        {
   993	            NV_ASSERT_OR_RETURN_VOID(osReadPFPciConfigInVF(NV_PF0_DEVICE_VENDOR_ID,
   994	                                                &deviceId) == NV_OK);
   995	            pGpu->idInfo.PCIDeviceID = deviceId;
   996	            NV_PRINTF(LEVEL_INFO, "pci_dev_id = 0x%x\n", pGpu->idInfo.PCIDeviceID);
   997	        }
   998	    }
   999	}
  1000	
  1001	//
  1002	// Workaround for Bug 5041782.
  1003	//
  1004	// This function is not created through HAL infrastructure. It needs to be
  1005	// called when OBJGPU is not created. HAL infrastructure can't be used for
  1006	// this case, so it has been added manually. It will be invoked directly by
  1007	// gpumgrWaitForBarFirewall() after checking the GPU devId.
  1008	//
202:                NV_REG_ENABLE_PCIE_GEN3, &data) == NV_OK) &&
205:        data = DRF_DEF(_REG_STR, _RM_PCIE, _LINK_SPEED_ALLOW_GEN3, _ENABLE);
208:                NV_REG_STR_RM_PCIE_LINK_SPEED, data);
249:                NV_REG_ENABLE_PCIE_RELAXED_ORDERING_MODE, &data) == NV_OK) &&
253:                             NV_REG_STR_RM_SET_PCIE_TLP_RELAXED_ORDERING,
254:                             NV_REG_STR_RM_SET_PCIE_TLP_RELAXED_ORDERING_ENABLE);
438:    NvU32 PCIECapPtr;
496:        if (NV_OK != clSetPortPcieCapOffset(pCl, handleUp, &PCIECapPtr))
498:            // PCIE bridge but no cap pointer.
502:        // Get the PCIE capabilities.
503:        pciCaps = osPciReadDword(handleUp, CL_PCIE_CAP - CL_PCIE_BEGIN + PCIECapPtr);
504:        if (CL_PCIE_CAP_SLOT & pciCaps)
507:            slotCaps = osPciReadDword(handleUp, CL_PCIE_SLOT_CAP - CL_PCIE_BEGIN + PCIECapPtr);
509:            if ((CL_PCIE_SLOT_CAP_HOTPLUG_CAPABLE & slotCaps) &&
510:                (CL_PCIE_SLOT_CAP_HOTPLUG_SURPRISE & slotCaps))
524:        // Get port caps to check if PCIE bridge is the root port
525:        portCaps = osPciReadDword(handleUp, CL_PCIE_CAP - CL_PCIE_BEGIN + PCIECapPtr);
869:            // Default - PCIe GPUs are connected via NISO IOMMU
987:    if (pGpu->getProperty(pGpu, PDB_PROP_GPU_TRIGGER_PCIE_FLR))
1009:        return clInitPcie(pGpu, pCl);
1025:    return clTeardownPcie(pGpu, pCl);
1215:        pMemoryManager->Ram.ReservedConsoleDispMemSize = NV_ALIGN_UP(fbConsoleSize, 0x10000);
1396:    GPU_BUS_CFG_WR32(pGpu, NV_CONFIG_PCI_NV_12, 0);
1399:    GPU_BUS_CFG_WR32(pGpu, NV_CONFIG_PCI_NV_3,
2012:    // Grace and Ampere Computing chipsets are incapable of PCIe P2P
2752:    osWriteRegistryDword(pGpu, "RMForcePcieConfigSave", 1);
   952	    // Hopper+ GSP always boots in RISC-V mode. The GSP-FMC blocks RISCV_BCR_CTRL reads via PLM,
   953	    // so override the setting here so KernelFalcon doesn't try to read it from HW.
   954	    //
   955	    kflcnSetRiscvMode(pKernelFalcon, NV_TRUE);
   956	
   957	    if (pKernelFsp != NULL && !pKernelFsp->getProperty(pKernelFsp, PDB_PROP_KFSP_DISABLE_GSPFMC))
   958	    {
   959	        //
   960	        // For resume, ACR will restore FRTS based on what was saved during suspend.
   961	        // For GC6, FRTS will stay alive in WPR2. So, instruct FSP to skip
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
../nvidia/generated/g_intr_nvoc.h:70:#define INTERRUPT_TYPE_DISABLED         0

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '347,419p'; grep -rn 'kfspWaitForSecureBoot_GB202' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu | head; grep -nE 'dma.*slot|SLOTS' kernel-open/nvidia/dma_adapter.c | head -20; grep -n 'NVORACLE\\|NVDUMP' tools/blackwell/{oracle_diff,decode_r595_notes}.py | head -40" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   347	/// this tree does not carry. Read-only. Not reproduced: `tmrSetCurrentTime` after the wait.
   348	pub fn gb20x_pre_boot_checks(
   349	    h: &mut impl SequencerHost,
   350	    secure_boot_polls: u32,
   351	) -> Result<(), NvStatus> {
   352	    wait_secure_boot_gb202(h, secure_boot_polls)?;
   353	    // An unreadable fuse (all ones / PRI error) must not pass as "production".
   354	    let fuse = h.read32(NV_FUSE_OPT_SECURE_GSP_DEBUG_DIS)?;
   355	    if !super::gsp_boot_r595::valid_reg_read(fuse) || fuse & 1 == 0 {
   356	        return Err(NvStatus::NOT_SUPPORTED);
   357	    }
   358	    // `gpuIsCCEnabledInHw_GB100`: a board left in confidential-compute mode needs the CC
   359	    // signature, SPDM and the CC FMC image, none of which this driver provides.
   360	    let cc = h.read32(NV_PMC_ZB_SCRATCH_RESET_2_CC)?;
   361	    if !super::gsp_boot_r595::valid_reg_read(cc) || cc & 1 != 0 {
   362	        return Err(NvStatus::NOT_SUPPORTED);
   363	    }
   364	    Ok(())
   365	}
   366	
   367	/// `_kgspBootGspRm`'s "fail early if WPR2 is up" (`kgspIsWpr2Up_GB100`; GB202 has no
   368	/// `PREINITIALIZED_WPR_REGION`), run where stock runs it: after the clock-boost query and
   369	/// payload preparation, right before the WPR meta is populated. Read-only.
   370	pub fn gb20x_check_wpr2_down(h: &mut impl SequencerHost) -> Result<(), NvStatus> {
   371	    let v = h.read32(NV_HUBMMU_PRI_MMU_WPR2_ADDR_HI)?;
   372	    // A dead bus or PRI error is not a WPR2 address; refuse it too.
   373	    if !super::gsp_boot_r595::valid_reg_read(v) || (v >> 4) != 0 {
   374	        return Err(INVALID_STATE);
   375	    }
   376	    Ok(())
   377	}
   378	/// `NV_PGC6_SCI_SEC_TIMER_TIME_0/1` (`hopper/gh100/dev_gc6_island.h`, used by GB202).
   379	pub const NV_PGC6_SCI_SEC_TIMER_TIME_0: u32 = 0x0011_8f54;
   380	pub const NV_PGC6_SCI_SEC_TIMER_TIME_1: u32 = 0x0011_8f58;
   381	/// `NV_PGC6_SCI_SYS_TIMER_OFFSET_0/1`; bit 0 of `_0` is `_UPDATE_TRIGGER`.
   382	pub const NV_PGC6_SCI_SYS_TIMER_OFFSET_0: u32 = 0x0011_8df4;
   383	pub const NV_PGC6_SCI_SYS_TIMER_OFFSET_1: u32 = 0x0011_8df8;
   384	const SYS_TIMER_OFFSET_0_UPDATE_TRIGGER: u32 = 1;
   385	
   386	/// `tmrSetCurrentTime_GH100`, the HAL GB202 binds (`kfspRequiresBug3957833WAR` is the
   387	/// false stub off GH100, so the offset is programmed). `kgspInitRm` calls it after GFW
   388	/// boot and before the clock-boost query and ignores its status; the offset it leaves in
   389	/// `pTmr->sysTimerOffsetNs` is what `_kgspPrepareSystemInfo` publishes. `None` (stock's
   390	/// NV_ERR_INVALID_STATE assert, or an unreadable timer) leaves the published offset at 0.
   391	pub fn gb20x_set_current_time(h: &mut impl SequencerHost, os_time_ns: u64) -> Option<u64> {
   392	    // Hi-lo-hi read for a consistent 64-bit value. Bounded: stock loops until stable,
   393	    // a dead bus would spin forever.
   394	    let mut hi2 = h.read32(NV_PGC6_SCI_SEC_TIMER_TIME_1).ok()?;
   395	    let mut sec = None;
   396	    for _ in 0..8 {
   397	        let hi = hi2;
   398	        let lo = h.read32(NV_PGC6_SCI_SEC_TIMER_TIME_0).ok()?;
   399	        hi2 = h.read32(NV_PGC6_SCI_SEC_TIMER_TIME_1).ok()?;
   400	        if hi == hi2 {
   401	            sec = Some(u64::from(lo) | (u64::from(hi) << 32));
   402	            break;
   403	        }
   404	    }
   405	    let sec = sec?;
   406	    if !super::gsp_boot_r595::valid_reg_read(hi2) || sec >= os_time_ns {
   407	        return None;
   408	    }
   409	    let off = os_time_ns - sec;
   410	    h.write32(NV_PGC6_SCI_SYS_TIMER_OFFSET_1, (off >> 32) as u32)
   411	        .ok()?;
   412	    h.write32(
   413	        NV_PGC6_SCI_SYS_TIMER_OFFSET_0,
   414	        off as u32 | SYS_TIMER_OFFSET_0_UPDATE_TRIGGER,
   415	    )
   416	    .ok()?;
   417	    Some(off)
   418	}
   419	/// `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI` (`gb10b/dev_fbhub.h`, the header
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/blackwell/kern_fsp_gb202.c:60:kfspWaitForSecureBoot_GB202
20:#define NV_RS_DMA_SLOTS 256
31:struct nv_rs_dma_slot {
43:    struct nv_rs_dma_slot slots[NV_RS_DMA_SLOTS];
93:    for (i = 0; i < NV_RS_DMA_SLOTS; ++i)
106:    for (i = 0; i < NV_RS_DMA_SLOTS; ++i) {
107:        struct nv_rs_dma_slot *s = &ctx->slots[i];
125:    for (i = 0; i < NV_RS_DMA_SLOTS; ++i)
137:static struct nv_rs_dma_slot *lookup(struct nv_rs_dma_context *ctx,
143:    for (i = 0; i < NV_RS_DMA_SLOTS; ++i) {
144:        struct nv_rs_dma_slot *s = &ctx->slots[i];
152:static bool mapping_matches(const struct nv_rs_dma_slot *s,
164:    struct nv_rs_dma_slot *s;
173:    for (i = 0; i < NV_RS_DMA_SLOTS && ctx->slots[i].cpu; ++i) {}
174:    if (i == NV_RS_DMA_SLOTS) { mutex_unlock(&ctx->lock); return -ENOSPC; }
199:    struct nv_rs_dma_slot *s;
215:    struct nv_rs_dma_slot *s;
236:    struct nv_rs_dma_slot *s;
249:    struct nv_rs_dma_slot *s;
260:    struct nv_rs_dma_slot *s;
278:    struct nv_rs_dma_slot *s;
tools/blackwell/oracle_diff.py:2:"""Compare the stock 595.99.02 init payloads (oracle guest, NVORACLE dumps) with ours.
tools/blackwell/oracle_diff.py:7:early command-queue element as sent ("NVORACLE tx <n> len <l> fn <f>" + 32-byte hex lines)
tools/blackwell/oracle_diff.py:8:and the GspFwWprMeta ("NVORACLE wpr <off> <hex>"). This prints:
tools/blackwell/oracle_diff.py:115:    for m in re.finditer(r"NVORACLE tx (\d+) len (\d+) fn 0x([0-9a-f]+) seq (\d+) gpu ([0-9a-f]+)",
tools/blackwell/oracle_diff.py:122:    for m in re.finditer(r"NVORACLE (\d+) ([0-9a-f]{5}) ([0-9a-f]{64})", text):
tools/blackwell/oracle_diff.py:148:    for m in re.finditer(r"NVORACLE wpr ([0-9a-f]{3}) ([0-9a-f]{64})", text):
tools/blackwell/oracle_diff.py:160:    raw_initdone = [l for l in text.split("\n") if "NVORACLE initdone" in l]
tools/blackwell/oracle_diff.py:163:        rec = l[l.index("NVORACLE initdone"):].rstrip("\r")  # serial CRLF only
tools/blackwell/oracle_diff.py:164:        m = re.fullmatch(r"NVORACLE initdone result 0x([0-9a-f]+) private 0x([0-9a-f]+)", rec)
tools/blackwell/oracle_diff.py:165:        if l.count("NVORACLE") != 1 or m is None:

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && nl -ba src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '247,280p;945,974p'; grep -rn 'gpumgrWaitForBarFirewall' src/nvidia | head -25; grep -nE 'nv_.*\\(|pci_.*\\(' kernel-open/nvidia/nv-pci.c | awk -F: '"'$1>=1950 && $1<=2176'"' | head -77; grep -nE 'rm_enable|rm_disable|rm_init_private_state' kernel-open/nvidia/{nv.c,nv-pci.c} | head -40" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   247	kgspWaitForGfwBootOk_GH100
   248	(
   249	    OBJGPU *pGpu,
   250	    KernelGsp *pKernelGsp
   251	)
   252	{
   253	    KernelFsp *pKernelFsp = GPU_GET_KERNEL_FSP(pGpu);
   254	
   255	    if (pKernelFsp != NULL)
   256	    {
   257	        return kfspWaitForSecureBoot_HAL(pGpu, pKernelFsp);
   258	    }
   259	
   260	    return NV_OK;
   261	}
   262	
   263	/*!
   264	 * Populate WPR meta structure. On Hopper, this consists of determining the
   265	 * minimum sizes of various regions that Client RM provides as inputs.
   266	 * The actual offsets are determined by secure ACR ucode and patched
   267	 * into the GspFwWprMeta structure provided to GSP-RM, so most of the
   268	 * structure is 0-initialized here.
   269	 *
   270	 * Firmware scrubs the last 256mb of FB, no memory outside of this region
   271	 * may be used until the FW RM has scrubbed the remainder of memory.
   272	 *
   273	 *   ---------------------------- <- fbSize (end of FB, 1M aligned)
   274	 *   | VGA WORKSPACE            |
   275	 *   ---------------------------- <- vbiosReservedOffset  (64K? aligned)
   276	 *   | (potential align. gap)   |
   277	 *   ---------------------------- <- gspFwWprEnd + frtsSize + pmuReservedSize
   278	 *   | PMU mem reservation      |
   279	 *   ---------------------------- <- gspFwWprEnd (128K aligned) + frtsSize
   280	 *   | FRTS data                |
   945	    NV_STATUS     status = NV_OK;
   946	    NvU32         mailbox0;
   947	
   948	    // Reset the GSP-FMC error code register to prevent reporting stale data
   949	    kgspFmcResetErrorCode_HAL(pGpu, pKernelGsp);
   950	
   951	    //
   952	    // Hopper+ GSP always boots in RISC-V mode. The GSP-FMC blocks RISCV_BCR_CTRL reads via PLM,
   953	    // so override the setting here so KernelFalcon doesn't try to read it from HW.
   954	    //
   955	    kflcnSetRiscvMode(pKernelFalcon, NV_TRUE);
   956	
   957	    if (pKernelFsp != NULL && !pKernelFsp->getProperty(pKernelFsp, PDB_PROP_KFSP_DISABLE_GSPFMC))
   958	    {
   959	        //
   960	        // For resume, ACR will restore FRTS based on what was saved during suspend.
   961	        // For GC6, FRTS will stay alive in WPR2. So, instruct FSP to skip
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
src/nvidia/arch/nvalloc/unix/src/osapi.c:6168:    ret = gpumgrWaitForBarFirewall(domain, bus, device, function, devId, subsystemId);
src/nvidia/src/kernel/gpu_mgr/gpu_mgr.c:4963:NvBool gpumgrWaitForBarFirewall
src/nvidia/src/kernel/gpu/arch/blackwell/kern_gpu_gb100.c:1007:// gpumgrWaitForBarFirewall() after checking the GPU devId.
src/nvidia/src/kernel/gpu/arch/blackwell/kern_gpu_gb100.c:1831:    return gpumgrWaitForBarFirewall(domain, bus, device, function, devId, subsystemId);
src/nvidia/generated/g_gpu_nvoc.h:6027:// It will be invoked directly by gpumgrWaitForBarFirewall().
src/nvidia/generated/g_gpu_mgr_nvoc.h:688:NvBool      gpumgrWaitForBarFirewall(NvU32 domain, NvU8 bus, NvU8 device, NvU8 function, NvU16 devId, NvU16 subsystemId);
1954:        !pci_devid_is_self_hosted(pci_dev->device) &&
1955:        !nv_pci_validate_bars(pci_dev, /* only_bar0 = */ NV_FALSE))
1958:    if (nv_resize_pcie_bars(pci_dev)) {
1959:        nv_printf(NV_DBG_ERRORS,
1998:    nv->ats_support = pci_ats_supported(nvl->pci_dev);
2035:    if (pci_devid_is_self_hosted(pci_dev->device))
2037:        nv_init_coherent_link_info(nv);
2042:    nv_clk_get_handles(nv);
2044:    pci_set_master(pci_dev);
2055:    status = nv_check_gpu_state(nv);
2067:    if (nv_linux_init_open_q(nvl) != 0)
2069:        NV_DEV_PRINTF(NV_DBG_ERRORS, nv, "nv_linux_init_open_q() failed!\n");
2073:    nv_printf(NV_DBG_INFO,
2078:    nv_printf(NV_DBG_INFO,
2092:    nv_init_dynamic_power_management(sp, pci_dev);
2094:    nv_init_tegra_gpu_pg_mask(sp, pci_dev);
2099:    nv_parse_per_device_option_string(sp);
2103:    nv_check_and_exclude_gpu(sp, nv);
2122:    if (nv_pci_tegra_register_devfreq(pci_dev) != 0)
2133:    if (nv_linux_assign_minor_locked(nvl) != 0)
2143:        nv_printf(NV_DBG_SETUP, "NVRM: Starting device %04x:%02x:%02x.%x\n",
2144:            NV_PCI_DOMAIN_NUMBER(pci_dev), NV_PCI_BUS_NUMBER(pci_dev),
2145:            NV_PCI_SLOT_NUMBER(pci_dev), PCI_FUNC(pci_dev->devfn));
2147:        ret = nv_start_device(nv, sp);
2150:            nv_printf(NV_DBG_ERRORS, "NVRM: Device start failed for %04x:%02x:%02x.%x (ret=%d)\n",
2151:                NV_PCI_DOMAIN_NUMBER(pci_dev), NV_PCI_BUS_NUMBER(pci_dev),
2152:                NV_PCI_SLOT_NUMBER(pci_dev), PCI_FUNC(pci_dev->devfn), ret);
2164:    nv_linux_add_device_locked(nvl);
2172:    nv_procfs_add_gpu(nvl);
kernel-open/nvidia/nv.c:2002:    rm_disable_adapter(sp, nv);
kernel-open/nvidia/nv.c:2091:            rm_disable_adapter(sp, nv);
kernel-open/nvidia/nv-pci.c:1947:    if (!rm_init_private_state(sp, nv))
kernel-open/nvidia/nv-pci.c:1949:        NV_DEV_PRINTF(NV_DBG_ERRORS, nv, "rm_init_private_state() failed!\n");
kernel-open/nvidia/nv-pci.c:2202:    rm_enable_dynamic_power_management(sp, nv);
kernel-open/nvidia/nv-pci.c:2418:            rm_disable_gpu_state_persistence(sp, nv);

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && grep -rnE 'NV_P.*(SYSMEM_ADDR|FLUSH_SYSMEM).*' src/nvidia/src/kernel | grep -v kern_mem_sys_ | head -60; grep -nE 'SetCurrentTime|_WR|Timer' src/nvidia/src/kernel/gpu/timer/arch/hopper/timer_gh100.c | head -40; nl -ba src/nvidia/arch/nvalloc/unix/src/osinit.c | sed -n '238,280p'; grep -rnE '"'^nv_init_msi'"\\(' kernel-open | head" in /mnt/6tb/nvdriver
 succeeded in 0ms:
45: *  @param[in] pTmr- Timer Object pointer
49:NV_STATUS tmrSetCurrentTime_GH100
56:    NvU64 osTimeNs, secTimerNs, sysTimerOffsetNs;
57:    NvU32 secTimerLo, secTimerHi, secTimerHi2;
73:    secTimerHi2 = GPU_REG_RD32(pGpu, NV_PGC6_SCI_SEC_TIMER_TIME_1);
76:        secTimerHi  = secTimerHi2;
77:        secTimerLo  = GPU_REG_RD32(pGpu, NV_PGC6_SCI_SEC_TIMER_TIME_0);
78:        secTimerHi2 = GPU_REG_RD32(pGpu, NV_PGC6_SCI_SEC_TIMER_TIME_1);
79:    } while (secTimerHi != secTimerHi2);
80:    secTimerNs = secTimerLo | (((NvU64)secTimerHi) << 32);
82:    NV_ASSERT_OR_RETURN(secTimerNs < osTimeNs, NV_ERR_INVALID_STATE);
83:    sysTimerOffsetNs = osTimeNs - secTimerNs;
91:        GPU_REG_WR32(pGpu, NV_PGC6_SCI_SYS_TIMER_OFFSET_1, NvU64_HI32(sysTimerOffsetNs));
92:        GPU_REG_WR32(pGpu, NV_PGC6_SCI_SYS_TIMER_OFFSET_0, NvU64_LO32(sysTimerOffsetNs) |
102:    pTmr->sysTimerOffsetNs = sysTimerOffsetNs;
119:    GPU_VREG_WR32_EX(pGpu, NV_VIRTUAL_FUNCTION_PRIV_TIMER(tmrId), time, pThreadState);
   238	                NV_REG_ENABLE_USER_NUMA_MANAGEMENT, 0);
   239	    }
   240	
   241	    if ((osReadRegistryDword(NULL,
   242	                NV_REG_NVLINK_DISABLE, &data) == NV_OK) &&
   243	            (data == 1))
   244	    {
   245	        osWriteRegistryDword(NULL, NV_REG_STR_RM_NVLINK_CONTROL, 0x1);
   246	    }
   247	
   248	    if ((osReadRegistryDword(NULL,
   249	                NV_REG_ENABLE_PCIE_RELAXED_ORDERING_MODE, &data) == NV_OK) &&
   250	            (data == 1))
   251	    {
   252	        osWriteRegistryDword(NULL,
   253	                             NV_REG_STR_RM_SET_PCIE_TLP_RELAXED_ORDERING,
   254	                             NV_REG_STR_RM_SET_PCIE_TLP_RELAXED_ORDERING_ENABLE);
   255	    }
   256	
   257	    // init the debug subsystem if necessary
   258	    os_dbg_init();
   259	    nvDbgInitRmMsg(NULL);
   260	
   261	    // Force nvlog reinit since module params are now available
   262	    NVLOG_UPDATE();
   263	
   264	    // Register all supported hals
   265	    status = REGISTER_ALL_HALS();
   266	    if (status != NV_OK)
   267	    {
   268	        RmDestroyRegistry(NULL);
   269	        return status;
   270	    }
   271	
   272	    rm_check_s0ix_regkey_and_platform_support();
   273	
   274	    // Setup any ThreadState defaults
   275	    threadStateInitSetupFlags(THREAD_STATE_SETUP_FLAGS_ENABLED |
   276	                              THREAD_STATE_SETUP_FLAGS_TIMEOUT_ENABLED |
   277	                              THREAD_STATE_SETUP_FLAGS_SLI_LOGIC_ENABLED |
   278	                              THREAD_STATE_SETUP_FLAGS_DO_NOT_INCLUDE_SLEEP_TIME_ENABLED);
   279	
   280	    return NV_OK;

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && nl -ba src/nvidia/arch/nvalloc/unix/src/osinit.c | sed -n '997,1040p'; grep -rnE '"'^clInitPcie|''^objClInitGpuPortData'"\\(' src/nvidia | head -20; nl -ba src/nvidia/src/kernel/gpu_mgr/gpu_mgr.c | sed -n '4963,4999p'; nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '3473,3505p'; nl -ba /mnt/6tb/nvdriver/kernel-open/nvidia/dma_adapter.c | sed -n '254,278p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   997	
   998	static NV_STATUS
   999	osInitScalability(
  1000	    OBJGPU *pGpu
  1001	)
  1002	{
  1003	    OBJSYS *pSys = SYS_GET_INSTANCE();
  1004	    OBJCL *pCl = SYS_GET_CL(pSys);
  1005	
  1006	    // We need PCI-E chipset information very early.
  1007	    if (pCl != NULL)
  1008	    {
  1009	        return clInitPcie(pGpu, pCl);
  1010	    }
  1011	    else
  1012	    {
  1013	        return NV_ERR_NOT_SUPPORTED;
  1014	    }
  1015	}
  1016	
  1017	static NV_STATUS
  1018	osTeardownScalability(
  1019	    OBJGPU *pGpu
  1020	)
  1021	{
  1022	    OBJSYS *pSys = SYS_GET_INSTANCE();
  1023	    OBJCL *pCl = SYS_GET_CL(pSys);
  1024	
  1025	    return clTeardownPcie(pGpu, pCl);
  1026	}
  1027	
  1028	static NV_STATUS
  1029	RmInitNvHal(
  1030	    nv_state_t *nv,
  1031	    NvU32 deviceReference,
  1032	    UNIX_STATUS *status
  1033	)
  1034	{
  1035	    OBJGPU             *pGpu      = gpumgrGetGpu(deviceReference);
  1036	    nv_priv_t          *nvp       = NV_GET_NV_PRIV(nv);
  1037	
  1038	    PORT_UNREFERENCED_VARIABLE(pGpu);
  1039	
  1040	    nvp->flags |= NV_INIT_FLAG_HAL;
  4963	NvBool gpumgrWaitForBarFirewall
  4964	(
  4965	    NvU32 domain,
  4966	    NvU8  bus,
  4967	    NvU8  device,
  4968	    NvU8  function,
  4969	    NvU16 devId,
  4970	    NvU16 subsystemId
  4971	)
  4972	{
  4973	
  4974	    if (
  4975	        (devId >= 0x2900 && devId <= 0x29FF)
  4976	        || (devId >= 0x3180 && devId <= 0x327F)
  4977	        )
  4978	    {
  4979	        //
  4980	        // Skip BAR firewall check for vGPU devices.
  4981	        // GPU: Umbriel-B200, DevId 0x2901
  4982	        // SSIDs: Timesliced vGPU - 0x21EA
  4983	        //        MIG mode vGPU   - 0x21D7 to 0x21DD
  4984	        //
  4985	        if ((devId == 0x2901) && ((subsystemId == 0x21EA) || (subsystemId >= 0x21D7 && subsystemId <= 0x21DD)))
  4986	            return NV_TRUE;
  4987	
  4988	        return gpuWaitForBarFirewall_GB100(domain, bus, device, function);
  4989	    }
  4990	
  4991	    return NV_TRUE;
  4992	}
  4993	
  4994	/**
  4995	 * @brief Checks if the given ALID is present in the ALID-CLID map
  4996	 *
  4997	 * @param[in]   pGpuMgr  OBJGPUMGR pointer
  4998	 * @param[in]   alid     NVLE ALID
  4999	 *
  3473	                    memdescGetSize(pLog->pTaskLogDescriptor),
  3474	                    NV_TRUE, NV_PROTECT_READ_WRITE,
  3475	                    &pVa, &pPriv),
  3476	        exit);
  3477	
  3478	    pLog->pTaskLogBuffer = pVa;
  3479	    pLog->pTaskLogMappingPriv = pPriv;
  3480	    portMemSet(pLog->pTaskLogBuffer, 0, memdescGetSize(pLog->pTaskLogDescriptor));
  3481	
  3482	    // Pass the GPA for the log buffer in the log buffer, after the put pointer.
  3483	    pLog->pTaskLogBuffer[1] = memdescGetPhysAddr(pLog->pTaskLogDescriptor, AT_GPU, 0);
  3484	
  3485	    pLog->id8 = _kgspGenerateInitArgId(szMemoryId);
  3486	
  3487	    NvU32 libosLogDecodeFlags = (bEnableNvlog ? 0 : LIBOS_LOG_DECODE_LOG_FLAG_NVLOG_DISABLED);
  3488	    NvU32 libosLogFlags = LIBOS_LOG_NVLOG_BUFFER_FLAG_PACKED_METADATA;
  3489	
  3490	    ct_assert(NV_FIRMWARE_GPU_ARCH_SHIFT == GPU_ARCH_SHIFT);
  3491	
  3492	    libosLogAddLogEx(&pKernelGsp->logDecode,
  3493	        pLog->pTaskLogBuffer,
  3494	        memdescGetSize(pLog->pTaskLogDescriptor),
  3495	        pGpu->gpuInstance,
  3496	        (gpuGetChipArch(pGpu) >> GPU_ARCH_SHIFT),
  3497	        gpuGetChipImpl(pGpu),
  3498	        szPrefix,
  3499	        elfSectionName,
  3500	        libosLogDecodeFlags,
  3501	        pKernelGsp->pBuildIdSection,
  3502	        LIBOS_LOG_NVLOG_BUFFER_VERSION,
  3503	        libosLogFlags);
  3504	
  3505	exit:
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

exec
/bin/bash -lc "nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '45,58p'; grep -nE 'write32\\(|fn read\\(' src/nvidia/src/gpu/gsp_fsp.rs | tail -30; grep -nEi 'ORACLE|reset|fbhub' run-oracle.sh ATTEMPT3_APPROVED.md; ls -l /lib/firmware/nvidia/595.99.02/gsp_ga10x.bin" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
    55	        dmesg | grep "bringup note 4753" || true
    56	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    57	        # Literal match (-F): the BDF's dots are not wildcards.
    58	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
142:    h.write32(NV_PFSP_EMEMC_RM, v)
196:        h.write32(NV_PFSP_EMEMD_RM, le32(packet, i))?;
203:        h.write32(NV_PFSP_EMEMD_RM, u32::from_le_bytes(w))?;
213:    h.write32(NV_PFSP_QUEUE_TAIL_RM, (padded - 4) as u32)?;
214:    h.write32(NV_PFSP_QUEUE_HEAD_RM, 0)?;
236:    h.write32(NV_PFSP_MSGQ_TAIL_RM, head)?;
237:    h.write32(NV_PFSP_MSGQ_HEAD_RM, head)?;
476:    h.write32(NV_PBUS0_FRTS_INSECURE_ADDR_LO32, addr as u32)?;
477:    h.write32(NV_PBUS0_FRTS_INSECURE_ADDR_HI32, (addr >> 32) as u32)?;
478:    h.write32(NV_PBUS0_FRTS_INSECURE_CONFIG, (1 << 16) | pages as u32)
run-oracle.sh:3:timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202-oracle/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-oracle-serial.log
run-oracle.sh:4:echo $? > target/vm-gb202-oracle/qemu.rc
ATTEMPT3_APPROVED.md:3:The operator has approved attempt 3 with the round-27 build (module a30dda73). The operator will now run the FLR reset and launch /mnt/6tb/nvdriver/run-attempt.sh with sudo (detached). Preserve the attempt 2 serial log before it is overwritten. When the run finishes, score it with vfio_gb202_plan.py --score and write the analysis to reports/. No further boot attempts without separate approval.
-rw-r--r-- 1 nobody nogroup 72873968 Aug 26 13:34 /lib/firmware/nvidia/595.99.02/gsp_ga10x.bin

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && grep -rn 'clInitPcie' src | head -20; nl -ba kernel-open/nvidia/nv.c | sed -n '1416,1461p'; grep -n -A27 'void NV_API_CALL nv_init_msi(' kernel-open/nvidia/nv-msi.c; grep -rnE 'kbifDisableP2PTransactions_G|kbifGetGpuLinkCapabilities_IMPL' src/nvidia/src | head -22; grep -n -A3 'kmemsysAssertSysmemFlushBufferValid_ac1694(' src/nvidia/generated/g_kern_mem_sys_nvoc.h | tail -4" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/arch/nvalloc/unix/src/osinit.c:1009:        return clInitPcie(pGpu, pCl);
src/nvidia/src/kernel/platform/chipset/chipset.c:680:        return clInitPcie(pGpu, pCl);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1134:NV_STATUS clInitPcie_IMPL
src/nvidia/generated/g_chipset_nvoc.h:536:static inline NV_STATUS clInitPcie(struct OBJGPU *arg1, struct OBJCL *arg_this) {
src/nvidia/generated/g_chipset_nvoc.h:541:#define clInitPcie(arg1, arg_this) clInitPcie_IMPL(arg1, arg_this)
src/nvidia/generated/g_chipset_nvoc.h:952:#define clInitPcie_HAL(arg1, arg_this) clInitPcie(arg1, arg_this)
src/nvidia/generated/g_chipset_nvoc.h:1009:NV_STATUS clInitPcie_IMPL(struct OBJGPU *arg1, struct OBJCL *arg_this);
  1416	            rc = -EINVAL;
  1417	            goto failed;
  1418	        }
  1419	        power_ref = NV_TRUE;
  1420	    }
  1421	    else
  1422	    {
  1423	        if (rm_ref_dynamic_power(sp, nv, NV_DYNAMIC_PM_FINE) != NV_OK)
  1424	        {
  1425	            rc = -EINVAL;
  1426	            goto failed;
  1427	        }
  1428	        power_ref = NV_TRUE;
  1429	    }
  1430	
  1431	    if (!(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
  1432	    {
  1433	        rc = nv_dev_alloc_stacks(nvl);
  1434	        if (rc != 0)
  1435	            goto failed;
  1436	    }
  1437	
  1438	#if defined(NV_LINUX_PCIE_MSI_SUPPORTED)
  1439	    if (dev_is_pci(nvl->dev))
  1440	    {
  1441	        if (!(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
  1442	        {
  1443	            rm_read_registry_dword(sp, nv, NV_REG_ENABLE_MSI, &msi_config);
  1444	            if (msi_config == 1)
  1445	            {
  1446	                if (nvl->pci_dev->msix_cap && rm_is_msix_allowed(sp, nv))
  1447	                {
  1448	                    nv_init_msix(nv);
  1449	                }
  1450	                if (nvl->pci_dev->msi_cap && !(nv->flags & NV_FLAG_USES_MSIX))
  1451	                {
  1452	                    nv_init_msi(nv);
  1453	                }
  1454	            }
  1455	        }
  1456	    }
  1457	#endif
  1458	
  1459	    if (((!(nv->flags & NV_FLAG_USES_MSI)) && (!(nv->flags & NV_FLAG_USES_MSIX)))
  1460	        && (nv->interrupt_line == 0) && !(nv->flags & NV_FLAG_SOC_DISPLAY))
  1461	    {
28:void NV_API_CALL nv_init_msi(nv_state_t *nv)
29-{
30-    nv_linux_state_t *nvl = NV_GET_NVL_FROM_NV_STATE(nv);
31-    int rc = 0;
32-
33-    rc = pci_enable_msi(nvl->pci_dev);
34-    if (rc == 0)
35-    {
36-        nv->interrupt_line = nvl->pci_dev->irq;
37-        nv->flags |= NV_FLAG_USES_MSI;
38-        nvl->num_intr = 1;
39-        NV_KZALLOC(nvl->irq_count, sizeof(nv_irq_count_info_t) * nvl->num_intr);
40-
41-        if (nvl->irq_count == NULL)
42-        {
43-            nv->flags &= ~NV_FLAG_USES_MSI;
44-            NV_DEV_PRINTF(NV_DBG_ERRORS, nv,
45-                      "Failed to allocate counter for MSI entry; "
46-                      "falling back to PCIe virtual-wire interrupts.\n");
47-        }
48-        else
49-        {
50-            nvl->current_num_irq_tracked = 0;
51-        }
52-    }
53-    else
54-    {
55-        nv->flags &= ~NV_FLAG_USES_MSI;
src/nvidia/src/kernel/gpu/bif/kernel_bif.c:1287:kbifGetGpuLinkCapabilities_IMPL
1156:static inline NV_STATUS kmemsysAssertSysmemFlushBufferValid_ac1694(OBJGPU *pGpu, struct KernelMemorySystem *pKernelMemorySystem){
1157-    return NV_OK;
1158-}
1159-

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '1134,1265p'; nl -ba src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '426,490p'; grep -n 'gpuStatePreLoad' src/nvidia/src/kernel/gpu/gpu.c | head" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "readelf -SW /lib/firmware/nvidia/595.99.02/gsp_ga10x.bin | head -38; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '575,587p;332,371p'; grep -nEi 'reset|sbr' tools/blackwell/vfio_gb202_plan.py | head -40" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1134	NV_STATUS clInitPcie_IMPL
  1135	(
  1136	    OBJGPU *pGpu,
  1137	    OBJCL  *pCl
  1138	)
  1139	{
  1140	    KernelBif *pKernelBif = GPU_GET_KERNEL_BIF(pGpu);
  1141	    NvU32   busIntfType;
  1142	
  1143	    if (pKernelBif == NULL)
  1144	    {
  1145	        return NV_ERR_NOT_SUPPORTED;
  1146	    }
  1147	
  1148	    busIntfType = gpuGetBusIntfType_HAL(pGpu);
  1149	
  1150	    // verify we're an PCI Express graphics card
  1151	    if (busIntfType != NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS &&
  1152	        busIntfType != NV2080_CTRL_BUS_INFO_TYPE_FPCI)
  1153	    {
  1154	        return NV_ERR_NOT_SUPPORTED;
  1155	    }
  1156	
  1157	    /* enable chipset-specific overrides */
  1158	    clUpdatePcieConfig(pGpu, pCl);
  1159	
  1160	    return NV_OK;
  1161	}
  1162	
  1163	NV_STATUS
  1164	clTeardownPcie_IMPL
  1165	(
  1166	    OBJGPU       *pGpu,
  1167	    OBJCL        *pCl
  1168	)
  1169	{
  1170	    OBJSYS *pSys = SYS_GET_INSTANCE();
  1171	    OBJOS *pOS = SYS_GET_OS(pSys);
  1172	    if (!pOS->getProperty(pOS, PDB_PROP_OS_DOES_NOT_ALLOW_DIRECT_PCIE_MAPPINGS))
  1173	    {
  1174	        objClGpuUnmapRootPort(pGpu);
  1175	        objClGpuUnmapEnhCfgSpace(pGpu);
  1176	    }
  1177	    return NV_OK;
  1178	}
  1179	
  1180	//
  1181	// Return the Bus, Device, Func numbers of the root port for the given GPU.
  1182	//
  1183	static NvBool
  1184	objClInitGpuPortData
  1185	(
  1186	    OBJGPU *pGpu,
  1187	    OBJCL  *pCl
  1188	)
  1189	{
  1190	    void *handle;
  1191	    NvU16 vendorID;
  1192	    NvU16 deviceID;
  1193	    NvU8  bus;
  1194	    NvU8  device;
  1195	    NvU8  func;
  1196	    NvU8  gpuBus;
  1197	    NvU32 domain = 0;
  1198	    NvU32 linkCap;
  1199	
  1200	    // return it, if we've got it already
  1201	    if (pGpu->gpuClData.upstreamPort.addr.valid)
  1202	        return NV_TRUE;
  1203	
  1204	    NV_ASSERT(gpuIsDBDFValid(pGpu));
  1205	
  1206	    domain = gpuGetDomain(pGpu);
  1207	    gpuBus = gpuGetBus(pGpu);
  1208	
  1209	    handle = clFindP2PBrdg(pCl, domain, gpuBus, &bus, &device, &func,
  1210	                           &vendorID, &deviceID);
  1211	
  1212	    if (!handle)
  1213	    {
  1214	        OBJSYS *pSys = SYS_GET_INSTANCE();
  1215	        OBJHYPERVISOR *pHypervisor = SYS_GET_HYPERVISOR(pSys);
  1216	
  1217	        // This is bad, we didn't find the upstream port device (assume
  1218	        // bus0/device0/func0)
  1219	        pGpu->gpuClData.upstreamPort.addr.domain = 0x0;
  1220	        pGpu->gpuClData.upstreamPort.addr.bus    = 0x0;
  1221	        pGpu->gpuClData.upstreamPort.addr.device = 0x0;
  1222	        pGpu->gpuClData.upstreamPort.addr.func   = 0x0;
  1223	        pGpu->gpuClData.upstreamPort.addr.valid  = 0x1;
  1224	        pGpu->gpuClData.upstreamPort.addr.handle = NULL;
  1225	        pGpu->gpuClData.upstreamPort.DeviceID    = PCI_INVALID_DEVICEID;
  1226	        pGpu->gpuClData.upstreamPort.VendorID    = PCI_INVALID_VENDORID;
  1227	
  1228	        //
  1229	        // Hypervisors typically hide the PCI topology from the guest, so we
  1230	        // don't expect to always be able to find an upstream port.
  1231	        //
  1232	        // For MODS debug breakpoints are always fatal and MODS is sometimes run
  1233	        // on systems where the up stream port cannot be determined
  1234	        if ((gpuGetBusIntfType_HAL(pGpu) != NV2080_CTRL_BUS_INFO_TYPE_FPCI) &&
  1235	            (!pHypervisor || !pHypervisor->bDetected) &&
  1236	            !RMCFG_FEATURE_MODS_FEATURES)
  1237	        {
  1238	            DBG_BREAKPOINT();
  1239	            return NV_FALSE;
  1240	        }
  1241	    }
  1242	    else
  1243	    {
  1244	        pGpu->gpuClData.upstreamPort.addr.domain = domain;
  1245	        pGpu->gpuClData.upstreamPort.addr.bus    = bus;
  1246	        pGpu->gpuClData.upstreamPort.addr.device = device;
  1247	        pGpu->gpuClData.upstreamPort.addr.func   = func;
  1248	        pGpu->gpuClData.upstreamPort.addr.valid  = 0x1;
  1249	        pGpu->gpuClData.upstreamPort.addr.handle = handle;
  1250	        pGpu->gpuClData.upstreamPort.DeviceID    = deviceID;
  1251	        pGpu->gpuClData.upstreamPort.VendorID    = vendorID;
  1252	
  1253	        objClSetPortCapsOffsets(pCl, &pGpu->gpuClData.upstreamPort);
  1254	    }
  1255	
  1256	    // Root port
  1257	    handle = objClFindRootPort(pGpu, pCl, domain, gpuBus, &bus, &device, &func, &vendorID, &deviceID);
  1258	    if (handle)
  1259	    {
  1260	        pGpu->gpuClData.rootPort.addr.domain = domain;
  1261	        pGpu->gpuClData.rootPort.addr.bus    = bus;
  1262	        pGpu->gpuClData.rootPort.addr.device = device;
  1263	        pGpu->gpuClData.rootPort.addr.func   = func;
  1264	        pGpu->gpuClData.rootPort.addr.valid  = 0x1;
  1265	        pGpu->gpuClData.rootPort.addr.handle = handle;
   426	    NV_ASSERT_OR_RETURN(pKernelGsp->pGspFmcArgumentsCached != NULL, NV_ERR_INVALID_STATE);
   427	
   428	    GSP_FMC_BOOT_PARAMS *pGspFmcBootParams = pKernelGsp->pGspFmcArgumentsCached;
   429	
   430	    ConfidentialCompute *pCC = GPU_GET_CONF_COMPUTE(pGpu);
   431	    if (pCC != NULL)
   432	    {
   433	        pGspFmcBootParams->initParams.regkeys = pCC->gspProxyRegkeys;
   434	        pGspFmcBootParams->gspRmMemParams.flushSysmemAddrValLo = 0;
   435	        pGspFmcBootParams->gspRmMemParams.flushSysmemAddrValHi = 0;
   436	
   437	        if (pCC->getProperty(pConfCompute, PDB_PROP_CONFCOMPUTE_WAR_5107790_SYSMEM_FLUSH_ADDR))
   438	        {
   439	            KernelMemorySystem *pKernelMemorySystem = GPU_GET_KERNEL_MEMORY_SYSTEM(pGpu);
   440	
   441	            pGspFmcBootParams->gspRmMemParams.flushSysmemAddrValLo = NvU64_LO32(pKernelMemorySystem->sysmemFlushBuffer);
   442	            pGspFmcBootParams->gspRmMemParams.flushSysmemAddrValHi = NvU64_HI32(pKernelMemorySystem->sysmemFlushBuffer);
   443	        }
   444	    }
   445	
   446	    KernelNvlink *pKernelNvlink = GPU_GET_KERNEL_NVLINK(pGpu);
   447	    if (pKernelNvlink != NULL)
   448	    {
   449	        pGspFmcBootParams->initParams.regkeys |= knvlinkGetGSPProxyRegkeys(pGpu, pKernelNvlink);
   450	    }
   451	
   452	    if (bootMode == KGSP_BOOT_MODE_SR_RESUME)
   453	    {
   454	        pGspFmcBootParams->bootGspRmParams.gspRmDescOffset = memdescGetPhysAddr(pKernelGsp->pSRMetaDescriptor, AT_GPU, 0);
   455	        pGspFmcBootParams->bootGspRmParams.gspRmDescSize = sizeof(GspFwSRMeta);
   456	        pGspFmcBootParams->bootGspRmParams.target = _kgspMemdescToDmaTarget(pKernelGsp->pSRMetaDescriptor);
   457	    }
   458	    else
   459	    {
   460	        pGspFmcBootParams->bootGspRmParams.gspRmDescOffset = memdescGetPhysAddr(pKernelGsp->pWprMetaDescriptor, AT_GPU, 0);
   461	        pGspFmcBootParams->bootGspRmParams.gspRmDescSize = sizeof(*pKernelGsp->pWprMeta);
   462	        pGspFmcBootParams->bootGspRmParams.target = _kgspMemdescToDmaTarget(pKernelGsp->pWprMetaDescriptor);
   463	    }
   464	
   465	    pGspFmcBootParams->bootGspRmParams.bIsGspRmBoot = NV_TRUE;
   466	
   467	    pGspFmcBootParams->gspRmParams.bootArgsOffset = memdescGetPhysAddr(pKernelGsp->pLibosInitArgumentsDescriptor, AT_GPU, 0);
   468	    pGspFmcBootParams->gspRmParams.target = _kgspMemdescToDmaTarget(pKernelGsp->pLibosInitArgumentsDescriptor);
   469	
   470	    Spdm *pSpdm = GPU_GET_SPDM(pGpu);
   471	
   472	    if (pSpdm != NULL && pSpdm->getProperty(pSpdm, PDB_PROP_SPDM_ENABLED))
   473	    {
   474	        NV_STATUS  status = NV_OK;
   475	
   476	        // Perform required pre-GSP-RM boot setup that could not be done on Spdm object creation.
   477	        status = spdmSetupCommunicationBuffers(pGpu, pSpdm);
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
129:static NV_STATUS gpuStatePreLoad(OBJGPU *, NvU32);
173:static void _gpuStatePreLoadEngineFailureStore(
175:static void _gpuStatePreLoadUnknownFailureStore(
2413:gpuStatePreLoad
2443:            RMTRACE_ENGINE_PROFILE_EVENT("gpuStatePreLoadEngStart", curEngDescriptor, pGpu->registerAccess.regReadCount, pGpu->registerAccess.regWriteCount);
2449:            RMTRACE_ENGINE_PROFILE_EVENT("gpuStatePreLoadEngEnd", curEngDescriptor, pGpu->registerAccess.regReadCount, pGpu->registerAccess.regWriteCount);
2463:            _gpuStatePreLoadEngineFailureStore(
2486:        _gpuStatePreLoadUnknownFailureStore(pGpu, rmStatus);
2574:    rmStatus = gpuStatePreLoad(pGpu, flags);
2794:_gpuStatePreLoadEngineFailureStore

 succeeded in 0ms:
There are 17 section headers, starting at offset 0x457f3b0:

Section Headers:
  [Nr] Name              Type            Address          Off    Size   ES Flg Lk Inf Al
  [ 0]                   NULL            0000000000000000 000000 000000 00      0   0  0
  [ 1] .fwimage          PROGBITS        0000000000000000 000040 4575000 00  WA  0   0  1
  [ 2] .note.gnu.build-id NOTE            0000000000000000 4575040 000024 00      0   0  1
  [ 3] .fwversion        PROGBITS        0000000000000000 4575064 00000a 00      0   0  1
  [ 4] .fwsignature_gb20y PROGBITS        0000000000000000 457506e 001000 00      0   0  1
  [ 5] .fwsignature_cc_gb20x PROGBITS        0000000000000000 457606e 001000 00      0   0  1
  [ 6] .fwsignature_gb20x PROGBITS        0000000000000000 457706e 001000 00      0   0  1
  [ 7] .fwsignature_cc_gb10x PROGBITS        0000000000000000 457806e 001000 00      0   0  1
  [ 8] .fwsignature_gb10y PROGBITS        0000000000000000 457906e 001000 00      0   0  1
  [ 9] .fwsignature_gb10x PROGBITS        0000000000000000 457a06e 001000 00      0   0  1
  [10] .fwsignature_cc_gh100 PROGBITS        0000000000000000 457b06e 001000 00      0   0  1
  [11] .fwsignature_gh100 PROGBITS        0000000000000000 457c06e 001000 00      0   0  1
  [12] .fwsignature_ad10x PROGBITS        0000000000000000 457d06e 001000 00      0   0  1
  [13] .fwsignature_ga10x PROGBITS        0000000000000000 457e06e 001000 00      0   0  1
  [14] .symtab           SYMTAB          0000000000000000 457f070 000060 18     15   1  8
  [15] .strtab           STRTAB          0000000000000000 457f0d0 0001d2 00      0   0  1
  [16] .shstrtab         STRTAB          0000000000000000 457f2a2 000109 00      0   0  1
Key to Flags:
  W (write), A (alloc), X (execute), M (merge), S (strings), I (info),
  L (link order), O (extra OS processing required), G (group), T (TLS),
  C (compressed), x (unknown), o (OS specific), E (exclude),
  D (mbind), p (processor specific)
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
13:verified function-level reset.
198:        "# 4. Keep the group on vfio-pci until a function-level reset is verified; only then",

exec
/bin/bash -lc "grep -nE 'nv_rs_bus_master_off|nv_rs_pci_bus_master\\(' kernel-open/nvidia/{pci_adapter,gpu_owner}.c; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '393,463p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
kernel-open/nvidia/pci_adapter.c:277:int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)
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
   442	    pub const LOAD_EXEC: usize = 0;
   443	    /// `OS_ERROR_LOG` events seen.
   444	    pub const OS_ERROR_COUNT: usize = 1;
   445	    /// The first one's `exceptType` and `preemptiveRemovalPreviousXid`.
   446	    pub const OS_ERROR_EXCEPT: usize = 2;
   447	    pub const OS_ERROR_PREV_XID: usize = 3;
   448	    /// The first one's `errString`, first 64 bytes (little-endian words).
   449	    pub const OS_ERROR_TEXT: usize = 4;
   450	    pub const OS_ERROR_TEXT_WORDS: usize = 16;
   451	    /// The first `GSP_LOAD_EXEC_HS_BINARY` request's `GspLoadExecHsBinaryParams`
   452	    /// (`rmgspseq.h`, 80 bytes: imemPhysAddr, dmemPhysAddr, reserved64[2], ucodeImemVA/PA/
   453	    /// Size, ucodeDmemVA/PA/Size, hsSigDmemAddr, engineIdMask, ucodeId, reserved32[3]),
   454	    /// as little-endian words: what a GB202 port of `kgspLoadAndExecuteHsBinary_GA102`
   455	    /// would have to execute.
   456	    pub const HS_PARAMS: usize = 20;
   457	    pub const HS_PARAMS_WORDS: usize = 20;
   458	}
   459	
   460	/// Keeps boot-time evidence in the queue's diagnostic words, where it outlives a
   461	/// timed-out wait: unserviced host-service requests, and the first `OS_ERROR_LOG`
   462	/// (`rpc_os_error_log_v17_00`: exceptType, preemptiveRemovalPreviousXid, runlistId, chid,
   463	/// errString[0x100]), which stock logs as the Xid and its text.

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && grep -n 'clUpdatePcieConfig' src/nvidia/src/kernel/platform/chipset/*.c; nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '/clUpdatePcieConfig_IMPL/,/"'^ *[0-9]*[[:space:]]*}/p'"' | head -80; grep -B1 -A3 'kmemsysStatePreLoad_IMPL' src/nvidia/generated/g_kern_mem_sys_nvoc.c | head -10; nl -ba src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c | head -33" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/kernel/platform/chipset/chipset.c:698:        clUpdatePcieConfig(pGpu, pCl);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:962:clUpdatePcieConfig_IMPL(OBJGPU *pGpu, OBJCL *pCl)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1158:    clUpdatePcieConfig(pGpu, pCl);
   962	clUpdatePcieConfig_IMPL(OBJGPU *pGpu, OBJCL *pCl)
   963	{
   964	    OBJSYS    *pSys       = SYS_GET_INSTANCE();
   965	    OBJPFM    *pPfm       = SYS_GET_PFM(pSys);
   966	    KernelBif *pKernelBif = GPU_GET_KERNEL_BIF(pGpu);
   967	    NvBool     bIsMultiGpu;
   968	    NvU32      busIntfType = gpuGetBusIntfType_HAL(pGpu);
   969	
   970	    // verify we're an PCI Express graphics card
   971	    if (busIntfType != NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS &&
   972	        busIntfType != NV2080_CTRL_BUS_INFO_TYPE_FPCI)
   973	    {
   974	        return;
   975	    }
    .metadata__OBJENGSTATE.vtable.__engstateStateInitLocked__ = &__nvoc_down_thunk_KernelMemorySystem_engstateStateInitLocked,    // virtual
    .vtable.__kmemsysStatePreLoad__ = &kmemsysStatePreLoad_IMPL,    // virtual override (engstate) base (engstate)
    .metadata__OBJENGSTATE.vtable.__engstateStatePreLoad__ = &__nvoc_down_thunk_KernelMemorySystem_engstateStatePreLoad,    // virtual
    .vtable.__kmemsysStatePostLoad__ = &kmemsysStatePostLoad_IMPL,    // virtual override (engstate) base (engstate)
    .metadata__OBJENGSTATE.vtable.__engstateStatePostLoad__ = &__nvoc_down_thunk_KernelMemorySystem_engstateStatePostLoad,    // virtual
     1	/*
     2	 * SPDX-FileCopyrightText: Copyright (c) 2023-2025 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
     3	 * SPDX-License-Identifier: MIT
     4	 *
     5	 * Permission is hereby granted, free of charge, to any person obtaining a
     6	 * copy of this software and associated documentation files (the "Software"),
     7	 * to deal in the Software without restriction, including without limitation
     8	 * the rights to use, copy, modify, merge, publish, distribute, sublicense,
     9	 * and/or sell copies of the Software, and to permit persons to whom the
    10	 * Software is furnished to do so, subject to the following conditions:
    11	 *
    12	 * The above copyright notice and this permission notice shall be included in
    13	 * all copies or substantial portions of the Software.
    14	 *
    15	 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    16	 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    17	 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
    18	 * THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    19	 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
    20	 * FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    21	 * DEALINGS IN THE SOFTWARE.
    22	 */
    23	
    24	#include "core/core.h"
    25	#include "gpu/gpu.h"
    26	#include "kernel/gpu/mem_sys/kern_mem_sys.h"
    27	
    28	#include "published/blackwell/gb10b/dev_fbhub.h"
    29	
    30	
    31	/*!
    32	 * @brief Write the sysmemFlushBuffer val into the NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR register
    33	 *

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '977,1129p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   977	    // Find our NV device on the PCI bus and save it's pci bus/device address.
   978	    (void)clInitMappingPciBusDevice(pGpu, pCl);
   979	    NV_PRINTF(LEVEL_INFO,
   980	              "GPU Domain %X Bus %X Device %X Func %X\n",
   981	              gpuGetDomain(pGpu), gpuGetBus(pGpu), gpuGetDevice(pGpu), 0);
   982	
   983	    // Set 3d controller property
   984	    if (objClGpuIs3DController(pGpu) != NV_OK)
   985	    {
   986	        return;
   987	    }
   988	
   989	    // Load PCI Express virtual P2P approval config
   990	    objClLoadPcieVirtualP2PApproval(pGpu);
   991	
   992	    // Load additional configuraiton bits from virtualized cfg space
   993	    objClLoadPcieVirtualConfigBits(pGpu);
   994	
   995	    //
   996	    // Disable NOSNOOP bit for Passthrough.
   997	    //
   998	    if (IS_PASSTHRU(pGpu))
   999	    {
  1000	        pCl->setProperty(pCl, PDB_PROP_CL_NOSNOOP_NOT_CAPABLE, NV_TRUE);
  1001	    }
  1002	
  1003	    objClBuildPcieAtomicsAllowList(pGpu, pCl);
  1004	
  1005	    objClInitPcieChipset(pGpu, pCl);
  1006	
  1007	    _objClIsPciePowerControlPresent(pGpu, pKernelBif);
  1008	
  1009	    //
  1010	    // Now that chipset capabilities have been initialized, configure the
  1011	    // device's config space device control status bits to match. This should
  1012	    // happen before any DMA.
  1013	    //
  1014	    kbifInitPcieDeviceControlStatus(pGpu, pKernelBif);
  1015	
  1016	    // Initialize LTR from config space
  1017	    kbifInitLtr_HAL(pGpu, pKernelBif);
  1018	
  1019	    // Cache the device control status 2 register in the global variable.
  1020	    kbifCacheDeviceControlStatus2Reg_HAL(pGpu, pKernelBif);
  1021	
  1022	    //
  1023	    // Probe root port PCIe atomic capabilities.
  1024	    // kbifProbePcieReqAtomicCaps_HAL should be called from here instead of
  1025	    // kbif construct because of the dependency on the chipset
  1026	    // discovery to build the allow list for enabling PCIe atomics feature.
  1027	    //
  1028	    kbifProbePcieReqAtomicCaps_HAL(pGpu, pKernelBif);
  1029	
  1030	    //
  1031	    // Read device atomic completer capabilities early so they can be
  1032	    // passed to GSP.
  1033	    //
  1034	    kbifProbePcieCplAtomicCaps_HAL(pGpu, pKernelBif);
  1035	
  1036	    //
  1037	    // Passthrough configurations do not typically present the upstream
  1038	    // bridge required for detecting multi-GPU boards. So for hypervisors
  1039	    // with passthrough pretend to separate GPUs.
  1040	    //
  1041	    if (!pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
  1042	    {
  1043	
  1044	        bIsMultiGpu = gpuIsMultiGpuBoard(pGpu);
  1045	
  1046	        // Update the board ID only if the Gpu is a multiGpu board
  1047	        if (bIsMultiGpu)
  1048	        {
  1049	            gpumgrUpdateBoardId(pGpu);
  1050	
  1051	            // All multi-GPU boards are Gemini boards.
  1052	            pGpu->setProperty(pGpu, PDB_PROP_GPU_IS_GEMINI, NV_TRUE);
  1053	        }
  1054	    }
  1055	
  1056	    // Initialize ASPM L1 mask state for Upstream port
  1057	    if (clIsL1SupportedForUpstreamPort(pGpu, pCl))
  1058	    {
  1059	        pCl->setProperty(pCl, PDB_PROP_CL_ASPM_L1_UPSTREAM_PORT_SUPPORTED, NV_TRUE);
  1060	    }
  1061	    else
  1062	    {
  1063	        pCl->setProperty(pCl, PDB_PROP_CL_ASPM_L1_UPSTREAM_PORT_SUPPORTED, NV_FALSE);
  1064	    }
  1065	
  1066	    NV_PRINTF(LEVEL_INFO,
  1067	              "Chipset %X Domain %X Bus %X Device %X Func %X PCIE PTR %X\n",
  1068	              pCl->Chipset,
  1069	              pGpu->gpuClData.upstreamPort.addr.domain,
  1070	              pGpu->gpuClData.upstreamPort.addr.bus,
  1071	              pGpu->gpuClData.upstreamPort.addr.device,
  1072	              pGpu->gpuClData.upstreamPort.addr.func,
  1073	              pGpu->gpuClData.upstreamPort.PCIECapPtr);
  1074	    NV_PRINTF(LEVEL_INFO,
  1075	              "Chipset %X Root Port Domain %X Bus %X Device %X Func %X PCIE PTR %X\n",
  1076	              pCl->Chipset, pGpu->gpuClData.rootPort.addr.domain,
  1077	              pGpu->gpuClData.rootPort.addr.bus,
  1078	              pGpu->gpuClData.rootPort.addr.device,
  1079	              pGpu->gpuClData.rootPort.addr.func,
  1080	              pGpu->gpuClData.rootPort.PCIECapPtr);
  1081	    NV_PRINTF(LEVEL_INFO,
  1082	              "Chipset %X Board Upstream Port Domain %X Bus %X Device %X Func %X PCIE PTR %X\n",
  1083	              pCl->Chipset, pGpu->gpuClData.boardUpstreamPort.addr.domain,
  1084	              pGpu->gpuClData.boardUpstreamPort.addr.bus,
  1085	              pGpu->gpuClData.boardUpstreamPort.addr.device,
  1086	              pGpu->gpuClData.boardUpstreamPort.addr.func,
  1087	              pGpu->gpuClData.boardUpstreamPort.PCIECapPtr);
  1088	    NV_PRINTF(LEVEL_INFO,
  1089	              "Chipset %X Board Downstream Port Domain %X Bus %X Device %X Func %X PCIE PTR %X\n",
  1090	              pCl->Chipset, pGpu->gpuClData.boardDownstreamPort.addr.domain,
  1091	              pGpu->gpuClData.boardDownstreamPort.addr.bus,
  1092	              pGpu->gpuClData.boardDownstreamPort.addr.device,
  1093	              pGpu->gpuClData.boardDownstreamPort.addr.func,
  1094	              pGpu->gpuClData.boardDownstreamPort.PCIECapPtr);
  1095	
  1096	    NV_PRINTF(LEVEL_INFO,
  1097	              "FHB Domain %X Bus %X Device %X Func %X VendorID %X DeviceID %X\n",
  1098	              pCl->FHBAddr.domain, pCl->FHBAddr.bus, pCl->FHBAddr.device,
  1099	              pCl->FHBAddr.func, pCl->FHBBusInfo.vendorID,
  1100	              pCl->FHBBusInfo.deviceID);
  1101	
  1102	    //
  1103	    // Match the GPU TC/VC map to that of the chipset
  1104	    // Some SBIOS revisions do not program the TC/VC map correctly. RM will
  1105	    // always ensure that the GPU TC/VC map is a subset of the RP TC/VC map.
  1106	    // The GPU's map can be more restrictive than the RP, but it can *never*
  1107	    // be larger.
  1108	    //
  1109	    // Virtual channel capability is no longer supported for GH100
  1110	    // Bug 200570282, comment#41
  1111	    //
  1112	    if (pGpu->getProperty(pGpu, PDB_PROP_GPU_VC_CAPABILITY_SUPPORTED))
  1113	    {
  1114	        _objClAdjustTcVcMap(pGpu, pCl, &pGpu->gpuClData.rootPort);
  1115	
  1116	        if (pGpu->getProperty(pGpu, PDB_PROP_GPU_BEHIND_BRIDGE))
  1117	        {
  1118	            //
  1119	            // Match the GPU TC/VC map to that of the parent bridge.
  1120	            // Normally, the SBIOS programs up these mappings during POST.
  1121	            // However, this does not happen when coming out of Zero Power.
  1122	            //
  1123	            _objClAdjustTcVcMap(pGpu, pCl, &pGpu->gpuClData.upstreamPort);
  1124	        }
  1125	    }
  1126	}
  1127	
  1128	//
  1129	// Here's our attempt to configure PCI Express on our own (for NT4?).

exec
/bin/bash -lc "grep -rniE 'relaxed.order|no.snoop|nosnoop|device.control.status|NV_EP_PCFG_GPU_DEVICE_CONTROL|0x0068|0x00068' kernel-open/nvidia/pci_adapter.c src/nvidia/{kernel/gsp_bringup.rs,src/gpu/gsp*rs} |head -50; ls -l target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && grep -rnE 'kbifInitPcieDeviceControlStatus_IMPL|"'^kbifInitLtr_|''^kbif.*(NoSnoop|RelaxedOrdering).*_'"' src/kernel/gpu/bif; grep -nA30 '// kbifInitLtr\\|// kbif.*PcieDev.*Control' generated/g_kernel_bif_nvoc.c | head -63; grep -rnE 'kbifInitPcieDeviceControlStatus\\(' src/kernel/gpu/bif" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/gpu/gsp_sysinfo_595.rs:47:    pub const NOSNOOP_NOT_CAPABLE: u32 = 17;
src/nvidia/src/gpu/gsp_sysinfo_595.rs:317:            // PCIE_CONFIG_ACCESSIBLE; passthrough sets NOSNOOP_NOT_CAPABLE (Codex r21, a
src/nvidia/src/gpu/gsp_sysinfo_595.rs:321:                    1 << cl_pdb::NOSNOOP_NOT_CAPABLE
-rw-rw-r-- 1 darask darask 226715 Dec  4 13:34 target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c

 exited 1 in 0ms:
src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:221:kbifEnableNoSnoop_GH100
src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:264:kbifPcieConfigEnableRelaxedOrdering_GH100
src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:293:kbifPcieConfigDisableRelaxedOrdering_GH100
src/kernel/gpu/bif/arch/ampere/kernel_bif_ga100.c:103:kbifInitRelaxedOrderingFromEmulatedConfigSpace_GA100
src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:172:kbifEnableNoSnoop_GB100
src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:215:kbifPcieConfigEnableRelaxedOrdering_GB100
src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:244:kbifPcieConfigDisableRelaxedOrdering_GB100
src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1431:kbifInitLtr_GB100
src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb202.c:194:kbifInitLtr_GB202
src/kernel/gpu/bif/arch/maxwell/kernel_bif_gm107.c:249:kbifEnableNoSnoop_GM107
src/kernel/gpu/bif/arch/maxwell/kernel_bif_gm107.c:277:kbifPcieConfigEnableRelaxedOrdering_GM107
src/kernel/gpu/bif/arch/maxwell/kernel_bif_gm107.c:305:kbifPcieConfigDisableRelaxedOrdering_GM107
src/kernel/gpu/bif/kernel_bif.c:846:kbifInitPcieDeviceControlStatus_IMPL
414:    // kbifInitLtr -- halified (3 hals) body
415-    if (( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000000f8UL) )) /* ChipHal: GB202 | GB203 | GB205 | GB206 | GB207 */ 
416-    {
417-        pThis->__kbifInitLtr__ = &kbifInitLtr_GB202;
418-    }
419-    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
420-             ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
421-    {
422-        pThis->__kbifInitLtr__ = &kbifInitLtr_GB100;
423-    }
424-    // default
425-    else
426-    {
427-        pThis->__kbifInitLtr__ = &kbifInitLtr_d44104;
428-    }
429-
430-    // kbifGetLtrEnable -- halified (4 hals) body
431-    if (( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000000f8UL) )) /* ChipHal: GB202 | GB203 | GB205 | GB206 | GB207 */ 
432-    {
433-        pThis->__kbifGetLtrEnable__ = &kbifGetLtrEnable_GB202;
434-    }
435-    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x01f0ffe0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 */ 
436-    {
437-        pThis->__kbifGetLtrEnable__ = &kbifGetLtrEnable_GM107;
438-    }
439-    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
440-             ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
441-    {
442-        pThis->__kbifGetLtrEnable__ = &kbifGetLtrEnable_GB100;
443-    }
444-    // default

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && nl -ba src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb202.c | sed -n '166,269p' && nl -ba src/kernel/gpu/bif/kernel_bif.c | sed -n '846,1006p' && nl -ba src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c | sed -n '221,320p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   166	 */
   167	NvBool
   168	kbifIsPciIoAccessEnabled_GB202
   169	(
   170	    OBJGPU    *pGpu,
   171	    KernelBif *pKernelBif
   172	)
   173	{
   174	    NvU32 data = 0;
   175	
   176	    if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_EP_PCFG_GPU_CTRL_CMD_AND_STATUS, &data) == NV_OK)
   177	    {
   178	        if (FLD_TEST_DRF(_EP_PCFG_GPU, _CTRL_CMD_AND_STATUS, _CMD_IO_SPACE, _ENABLE, data))
   179	        {
   180	            return NV_TRUE;
   181	        }
   182	    }
   183	
   184	    return NV_FALSE;
   185	}
   186	
   187	/*!
   188	 * @brief Initialize LTR settings from config space
   189	 *
   190	 * param[in]  pGpu        GPU object pointer
   191	 * param[in]  pKernelBif  Kernel BIF object pointer
   192	 */
   193	void
   194	kbifInitLtr_GB202
   195	(
   196	    OBJGPU    *pGpu,
   197	    KernelBif *pKernelBif
   198	)
   199	{
   200	    OBJSYS    *pSys = SYS_GET_INSTANCE();
   201	    OBJCL     *pCl  = SYS_GET_CL(pSys);
   202	    NV_STATUS  status;
   203	    NvU32      regVal;
   204	
   205	    if (pCl->getProperty(pCl, PDB_PROP_CL_UPSTREAM_LTR_SUPPORTED))
   206	    {
   207	        status = GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS_2, &regVal);
   208	        if (status != NV_OK)
   209	        {
   210	            NV_PRINTF(LEVEL_ERROR,
   211	                      "Unable to read NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS_2\n");
   212	            return;
   213	        }
   214	
   215	        regVal = FLD_SET_DRF_NUM(_EP_PCFG_GPU, _DEVICE_CONTROL_STATUS_2,
   216	                                 _LTR_ENABLE, 0x1, regVal);
   217	
   218	        status = GPU_BUS_CFG_CYCLE_WR32(pGpu, NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS_2, regVal);
   219	        if (status != NV_OK)
   220	        {
   221	            NV_PRINTF(LEVEL_ERROR,
   222	                      "Unable to write NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS_2\n");
   223	            return;
   224	        }
   225	    }
   226	    else
   227	    {
   228	        NV_PRINTF(LEVEL_WARNING, "LTR is disabled in the hierarchy\n");
   229	    }
   230	}
   231	
   232	/*!
   233	 * @brief Get LTR enable state
   234	 *
   235	 * @param[in]  pGpu       GPU object pointer
   236	 * @param[in]  pKernelBif KernelBif object pointer
   237	 * @param[out] pBEnable   True if LTR is enabled
   238	 *
   239	 * @return NV_OK
   240	 */
   241	NV_STATUS
   242	kbifGetLtrEnable_GB202
   243	(
   244	    OBJGPU    *pGpu,
   245	    KernelBif *pKernelBif,
   246	    NvBool    *pBEnable
   247	)
   248	{
   249	    NvU32     regVal = 0;
   250	    NV_STATUS status = NV_OK;
   251	
   252	    status = GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS_2, &regVal);
   253	    if (status != NV_OK)
   254	    {
   255	        NV_PRINTF(LEVEL_ERROR, "Unable to read NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS_2\n");
   256	        status    = NV_ERR_GENERIC;
   257	        *pBEnable = NV_FALSE;
   258	        return status;
   259	    }
   260	
   261	    *pBEnable = (NvBool) FLD_TEST_DRF_NUM(_EP_PCFG_GPU, _DEVICE_CONTROL_STATUS_2, _LTR_ENABLE, 0x1, regVal);
   262	
   263	    return status;
   264	}
   265	
   266	/*!
   267	 * @brief Set LTR enable
   268	 *
   269	 * @param[in] pGpu       GPU object pointer
   846	kbifInitPcieDeviceControlStatus_IMPL
   847	(
   848	    OBJGPU    *pGpu,
   849	    KernelBif *pKernelBif
   850	)
   851	{
   852	    OBJSYS *pSys = SYS_GET_INSTANCE();
   853	    OBJCL  *pCl  = SYS_GET_CL(pSys);
   854	
   855	    kbifEnableExtendedTagSupport_HAL(pGpu, pKernelBif);
   856	
   857	    //
   858	    // Bug 382675 and 482867: Many SBIOSes default to disabling relaxed
   859	    // ordering on GPUs, we want to always force it back on unless
   860	    // the upstream root port is known to be broken with respect to this
   861	    // feature.
   862	    //
   863	    if (!pCl->getProperty(pCl, PDB_PROP_CL_RELAXED_ORDERING_NOT_CAPABLE))
   864	    {
   865	        kbifPcieConfigEnableRelaxedOrdering_HAL(pGpu, pKernelBif);
   866	    }
   867	    else
   868	    {
   869	        kbifPcieConfigDisableRelaxedOrdering_HAL(pGpu, pKernelBif);
   870	    }
   871	
   872	    //
   873	    // WAR for bug 3661529. All GH100 SKUs will need the NoSnoop WAR.
   874	    // But currently GSP-RM does not detect this correctly,
   875	    //
   876	    if (IsGH100(pGpu))
   877	    {
   878	        pCl->setProperty(pCl, PDB_PROP_CL_ROOTPORT_NEEDS_NOSNOOP_WAR, NV_TRUE);
   879	    }
   880	
   881	    if (!pCl->getProperty(pCl, PDB_PROP_CL_NOSNOOP_NOT_CAPABLE) &&
   882	        !pCl->getProperty(pCl, PDB_PROP_CL_ROOTPORT_NEEDS_NOSNOOP_WAR))
   883	    {
   884	        // Bug 393398 - Re-enable DEVICE_CONTROL_STATUS_ENABLE_NO_SNOOP
   885	        kbifEnableNoSnoop_HAL(pGpu, pKernelBif, NV_TRUE);
   886	    }
   887	    else
   888	    {
   889	        //
   890	        // Check for NO_SNOOP P2P bug on specific chipset.  More info in bug 332764.
   891	        // Check for NO_SNOOP enabled by default on specific CPU. Refer bug 1511622.
   892	        //
   893	        kbifEnableNoSnoop_HAL(pGpu, pKernelBif, NV_FALSE);
   894	    }
   895	}
   896	
   897	/*!
   898	 * @brief Check and rearm MSI
   899	 *
   900	 * @param[in]   pGpu          GPU object pointer
   901	 * @param[in]   pKernelBif    BIF object pointer
   902	 *
   903	 * @return NV_TRUE   if MSI is enabled
   904	 *         NV_FALSE  if MSI is disabled
   905	 */
   906	void
   907	kbifCheckAndRearmMSI_IMPL
   908	(
   909	    OBJGPU    *pGpu,
   910	    KernelBif *pKernelBif
   911	)
   912	{
   913	    Intr *pIntr = GPU_GET_INTR(pGpu);
   914	
   915	    if (kbifIsMSIEnabled(pGpu, pKernelBif))
   916	    {
   917	        if (!IS_VIRTUAL(pGpu) ||
   918	            pKernelBif->getProperty(pKernelBif, PDB_PROP_KBIF_ALLOW_REARM_MSI_FOR_VF))
   919	        {
   920	            // Send EOI to rearm
   921	            if (pKernelBif->getProperty(pKernelBif, PDB_PROP_KBIF_USE_CONFIG_SPACE_TO_REARM_MSI))
   922	            {
   923	                kbifRearmMSI_HAL(pGpu, pKernelBif);
   924	            }
   925	            else
   926	            {
   927	                intrRetriggerTopLevel_HAL(pGpu, pIntr);
   928	            }
   929	        }
   930	    }
   931	    else if (kbifIsMSIXEnabled(pGpu, pKernelBif))
   932	    {
   933	        intrRetriggerTopLevel_HAL(pGpu, pIntr);
   934	    }
   935	}
   936	
   937	/*!
   938	 * @brief Checks if MSI is enabled. Prefers to check the SW cache, but if
   939	 * uncached, checks HW state and updates the SW cache for future use
   940	 *
   941	 * @param[in]   pGpu          GPU object pointer
   942	 * @param[in]   pKernelBif    BIF object pointer
   943	 *
   944	 * @return NV_TRUE   if MSI is enabled
   945	 *         NV_FALSE  if MSI is disabled
   946	 */
   947	NvBool
   948	kbifIsMSIEnabled_IMPL
   949	(
   950	    OBJGPU    *pGpu,
   951	    KernelBif *pKernelBif
   952	)
   953	{
   954	    //
   955	    // Bug 418883: We shall rely upon value cached at boot, for the value
   956	    // should not change during execution. If however, we must ever change
   957	    // this back to be read at every ISR, we *must* read the value through
   958	    // PCI CFG cycles.
   959	    //
   960	    if (!pKernelBif->getProperty(pKernelBif, PDB_PROP_KBIF_IS_MSI_CACHED))
   961	    {
   962	        if (kbifIsMSIEnabledInHW_HAL(pGpu, pKernelBif))
   963	        {
   964	            pKernelBif->setProperty(pKernelBif, PDB_PROP_KBIF_IS_MSI_ENABLED, NV_TRUE);
   965	
   966	            if (IS_VIRTUAL(pGpu))
   967	            {
   968	                // vGPU guests want an FYI print that re-arming is not required
   969	                NV_PRINTF(LEVEL_WARNING,
   970	                          "MSI is enabled for vGPU, but no need to re-ARM\n");
   971	            }
   972	        }
   973	        else
   974	        {
   975	            pKernelBif->setProperty(pKernelBif, PDB_PROP_KBIF_IS_MSI_ENABLED, NV_FALSE);
   976	        }
   977	        pKernelBif->setProperty(pKernelBif, PDB_PROP_KBIF_IS_MSI_CACHED, NV_TRUE);
   978	    }
   979	
   980	    return pKernelBif->getProperty(pKernelBif, PDB_PROP_KBIF_IS_MSI_ENABLED);
   981	}
   982	
   983	/*!
   984	 * @brief Checks if MSI-X is enabled. Prefers to check the SW cache, but if
   985	 * uncached, checks HW state and updates the SW cache for future use
   986	 *
   987	 * @param[in]   pGpu          GPU object pointer
   988	 * @param[in]   pKernelBif    BIF object pointer
   989	 *
   990	 * @return NV_TRUE   if MSI is enabled
   991	 *         NV_FALSE  if MSI is disabled
   992	 */
   993	NvBool
   994	kbifIsMSIXEnabled_IMPL
   995	(
   996	    OBJGPU    *pGpu,
   997	    KernelBif *pKernelBif
   998	)
   999	{
  1000	    if (!pKernelBif->getProperty(pKernelBif, PDB_PROP_KBIF_IS_MSIX_CACHED))
  1001	    {
  1002	        if (kbifIsMSIXEnabledInHW_HAL(pGpu, pKernelBif))
  1003	        {
  1004	            pKernelBif->setProperty(pKernelBif, PDB_PROP_KBIF_IS_MSIX_ENABLED, NV_TRUE);
  1005	        }
  1006	        else
   221	kbifEnableNoSnoop_GH100
   222	(
   223	    OBJGPU    *pGpu,
   224	    KernelBif *pKernelBif,
   225	    NvBool     bEnable
   226	)
   227	{
   228	    NvU8  fieldVal;
   229	    NvU32 regVal;
   230	    NvU32 status = NV_OK;
   231	
   232	    status = GPU_BUS_CFG_CYCLE_RD32(pGpu,
   233	                NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS, &regVal);
   234	    if (status != NV_OK)
   235	    {
   236	        NV_PRINTF(LEVEL_ERROR,
   237	            "Failed to read NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS.\n");
   238	        goto _kbifEnableNoSnoop_GH100_exit;
   239	    }
   240	
   241	    fieldVal = bEnable ? 1 : 0;
   242	    regVal   = FLD_SET_DRF_NUM(_EP_PCFG_GPU, _DEVICE_CONTROL_STATUS,
   243	                               _ENABLE_NO_SNOOP, fieldVal, regVal);
   244	    status   = GPU_BUS_CFG_CYCLE_WR32(pGpu,
   245	                                    NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS, regVal);
   246	    if (status != NV_OK)
   247	    {
   248	        NV_PRINTF(LEVEL_ERROR,
   249	            "Failed to write NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS.\n");
   250	        goto _kbifEnableNoSnoop_GH100_exit;
   251	    }
   252	
   253	_kbifEnableNoSnoop_GH100_exit:
   254	    return status;
   255	}
   256	
   257	/*!
   258	 * @brief Enables Relaxed Ordering PCI-E Capability in the PCI Config Space
   259	 *
   260	 * @param[in]  pGpu        GPU object pointer
   261	 * @param[in]  pKernelBif  Kernel BIF object pointer
   262	 */
   263	void
   264	kbifPcieConfigEnableRelaxedOrdering_GH100
   265	(
   266	    OBJGPU    *pGpu,
   267	    KernelBif *pKernelBif
   268	)
   269	{
   270	    NvU32 xveDevCtrlStatus;
   271	
   272	    if (GPU_BUS_CFG_CYCLE_RD32(pGpu,
   273	                             NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS,
   274	                             &xveDevCtrlStatus) == NV_ERR_GENERIC)
   275	    {
   276	        NV_PRINTF(LEVEL_ERROR,
   277	                  "Unable to read NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS!\n");
   278	    }
   279	    else
   280	    {
   281	        GPU_BUS_CFG_CYCLE_FLD_WR_DRF_DEF(pGpu, xveDevCtrlStatus, _EP_PCFG_GPU,
   282	                                   _DEVICE_CONTROL_STATUS, _ENABLE_RELAXED_ORDERING, _INIT);
   283	    }
   284	}
   285	
   286	/*!
   287	 * @brief Disables Relaxed Ordering PCI-E Capability in the PCI Config Space
   288	 *
   289	 * @param[in]  pGpu        GPU object pointer
   290	 * @param[in]  pKernelBif  Kernel BIF object pointer
   291	 */
   292	void
   293	kbifPcieConfigDisableRelaxedOrdering_GH100
   294	(
   295	    OBJGPU    *pGpu,
   296	    KernelBif *pKernelBif
   297	)
   298	{
   299	    NvU32 xtlDevCtrlStatus;
   300	
   301	    if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS,
   302	                             &xtlDevCtrlStatus) == NV_ERR_GENERIC)
   303	    {
   304	        NV_PRINTF(LEVEL_ERROR,
   305	                  "Unable to read NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS!\n");
   306	    }
   307	    else
   308	    {
   309	        xtlDevCtrlStatus = FLD_SET_DRF_NUM(_EP_PCFG_GPU, _DEVICE_CONTROL_STATUS,
   310	                                           _ENABLE_RELAXED_ORDERING, 0, xtlDevCtrlStatus);
   311	        GPU_BUS_CFG_CYCLE_WR32(pGpu, NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS,
   312	                             xtlDevCtrlStatus);
   313	    }
   314	}
   315	
   316	/*!
   317	 * @brief  Get the status of XTL
   318	 *         (Function name ideally should be bifGetXtlStatusBits)
   319	 *
   320	 * @param[in]  pGpu        GPU object pointer

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia && grep -n -A22 '// kbifEnableExtendedTagSupport\\|// kbifEnableNoSnoop\\|// kbifPcieConfigEnableRelaxedOrdering' generated/g_kernel_bif_nvoc.c | head -94; grep -rnE 'kbifEnableExtendedTagSupport_' src/kernel/gpu/bif | head -10; grep -n 'kbifInitPcieDeviceControlStatus\\(' generated/g_kernel_bif_nvoc.h 2>/dev/null | head" in /mnt/6tb/nvdriver
 succeeded in 0ms:
765:    // kbifEnableExtendedTagSupport -- halified (3 hals) body
766-    if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
767-        ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
768-    {
769-        pThis->__kbifEnableExtendedTagSupport__ = &kbifEnableExtendedTagSupport_GB100;
770-    }
771-    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x24000000UL) ) ||
772-             ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003f8UL) )) /* ChipHal: GH100 | GB10B | GB202 | GB203 | GB205 | GB206 | GB207 | GB20B | GB20C */ 
773-    {
774-        pThis->__kbifEnableExtendedTagSupport__ = &kbifEnableExtendedTagSupport_GH100;
775-    }
776-    // default
777-    else
778-    {
779-        pThis->__kbifEnableExtendedTagSupport__ = &kbifEnableExtendedTagSupport_d44104;
780-    }
781-
782:    // kbifPcieConfigEnableRelaxedOrdering -- halified (4 hals) body
783-    if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
784-    {
785-        pThis->__kbifPcieConfigEnableRelaxedOrdering__ = &kbifPcieConfigEnableRelaxedOrdering_d44104;
786-    }
787-    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x01f0ffe0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 */ 
788-    {
789-        pThis->__kbifPcieConfigEnableRelaxedOrdering__ = &kbifPcieConfigEnableRelaxedOrdering_GM107;
790-    }
791-    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
792-             ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
793-    {
794-        pThis->__kbifPcieConfigEnableRelaxedOrdering__ = &kbifPcieConfigEnableRelaxedOrdering_GB100;
795-    }
796-    else
797-    {
798-        pThis->__kbifPcieConfigEnableRelaxedOrdering__ = &kbifPcieConfigEnableRelaxedOrdering_GH100;
799-    }
800-
801-    // kbifPcieConfigDisableRelaxedOrdering -- halified (4 hals) body
802-    if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
803-    {
804-        pThis->__kbifPcieConfigDisableRelaxedOrdering__ = &kbifPcieConfigDisableRelaxedOrdering_d44104;
--
838:    // kbifEnableNoSnoop -- halified (4 hals) body
839-    if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
840-    {
841-        pThis->__kbifEnableNoSnoop__ = &kbifEnableNoSnoop_395e98;
842-    }
843-    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x01f0ffe0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 */ 
844-    {
845-        pThis->__kbifEnableNoSnoop__ = &kbifEnableNoSnoop_GM107;
846-    }
847-    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
848-             ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
849-    {
850-        pThis->__kbifEnableNoSnoop__ = &kbifEnableNoSnoop_GB100;
851-    }
852-    else
853-    {
854-        pThis->__kbifEnableNoSnoop__ = &kbifEnableNoSnoop_GH100;
855-    }
856-
857-    // kbifDisableP2PTransactions -- halified (2 hals) body
858-    if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
859-    {
860-        pThis->__kbifDisableP2PTransactions__ = &kbifDisableP2PTransactions_d44104;
src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:165:kbifEnableExtendedTagSupport_GH100
src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:180:        goto _kbifEnableExtendedTagSupport_GH100_exit;
src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:193:            goto _kbifEnableExtendedTagSupport_GH100_exit;
src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:203:            goto _kbifEnableExtendedTagSupport_GH100_exit;
src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:207:_kbifEnableExtendedTagSupport_GH100_exit:
src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:117:kbifEnableExtendedTagSupport_GB100
src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:131:        goto _kbifEnableExtendedTagSupport_GB100_exit;
src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:144:            goto _kbifEnableExtendedTagSupport_GB100_exit;
src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:154:            goto _kbifEnableExtendedTagSupport_GB100_exit;
src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:158:_kbifEnableExtendedTagSupport_GB100_exit:

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02 && grep -rnE '"'^kbifProbePcieReqAtomicCaps_'"' src/nvidia/src; grep -nA28 '// kbifProbePcieReqAtomicCaps' src/nvidia/generated/g_kernel_bif_nvoc.c | head -30; nl -ba src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c | sed -n '175,203p'; grep -n 'UPSTREAM_LTR_SUPPORTED' /mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs; grep -n -E 'LOGINIT|GspSystemInfo|NVORACLE initdone' /mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-serial.log |tail -5" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:623:kbifProbePcieReqAtomicCaps_GH100
877:    // kbifProbePcieReqAtomicCaps -- halified (3 hals) body
878-    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
879-    {
880-        pThis->__kbifProbePcieReqAtomicCaps__ = &kbifProbePcieReqAtomicCaps_d44104;
881-    }
882-    else
883-    {
884-        if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0xbc000000UL) ) ||
885-            ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003f9UL) )) /* ChipHal: GH100 | GB100 | GB102 | GB10B | GB110 | GB112 | GB202 | GB203 | GB205 | GB206 | GB207 | GB20B | GB20C */ 
886-        {
887-            pThis->__kbifProbePcieReqAtomicCaps__ = &kbifProbePcieReqAtomicCaps_GH100;
888-        }
889-        // default
890-        else
891-        {
892-            pThis->__kbifProbePcieReqAtomicCaps__ = &kbifProbePcieReqAtomicCaps_d44104;
893-        }
894-    }
895-
896-    // kbifEnablePcieAtomics -- halified (3 hals) body
897-    if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
898-        ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
899-    {
900-        pThis->__kbifEnablePcieAtomics__ = &kbifEnablePcieAtomics_GB100;
901-    }
902-    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x24000000UL) ) ||
903-             ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003f8UL) )) /* ChipHal: GH100 | GB10B | GB202 | GB203 | GB205 | GB206 | GB207 | GB20B | GB20C */ 
904-    {
905-        pThis->__kbifEnablePcieAtomics__ = &kbifEnablePcieAtomics_GH100;
   175	    if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_EP_PCFG_GPU_DEVICE_CAPABILITIES,
   176	                             &reg) != NV_OK)
   177	    {
   178	        NV_PRINTF(LEVEL_ERROR,
   179	                  "Unable to read NV_EP_PCFG_GPU_DEVICE_CAPABILITIES\n");
   180	        goto _kbifEnableExtendedTagSupport_GH100_exit;
   181	    }
   182	
   183	    reg = GPU_DRF_VAL(_EP_PCFG_GPU, _DEVICE_CAPABILITIES,
   184	                      _EXTENDED_TAG_FIELD_SUPPORTED, reg);
   185	    if ((reg != 0) &&
   186	        !pCl->getProperty(pCl, PDB_PROP_CL_EXTENDED_TAG_FIELD_NOT_CAPABLE))
   187	    {
   188	        if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS,
   189	                                 &reg) != NV_OK)
   190	        {
   191	            NV_PRINTF(LEVEL_ERROR,
   192	                      "Unable to read NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS\n");
   193	            goto _kbifEnableExtendedTagSupport_GH100_exit;
   194	        }
   195	        reg = FLD_SET_DRF(_EP_PCFG_GPU, _DEVICE_CONTROL_STATUS,
   196	                          _EXTENDED_TAG_FIELD_ENABLE, _INIT, reg);
   197	
   198	        if (GPU_BUS_CFG_CYCLE_WR32(pGpu, NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS,
   199	                                 reg) != NV_OK)
   200	        {
   201	            NV_PRINTF(LEVEL_ERROR,
   202	                      "Unable to write NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS\n");
   203	            goto _kbifEnableExtendedTagSupport_GH100_exit;
48:    pub const UPSTREAM_LTR_SUPPORTED: u32 = 27;
566:[    4.741253] NVRM: GPU0 kgspWaitForRmInitDone_IMPL: NVORACLE initdone result 0x0 private 0x0
1117:[    4.741253] NVRM: GPU0 kgspWaitForRmInitDone_IMPL: NVORACLE initdone result 0x0 private 0x0

codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| **High** | Release can free a page the FB hub still addresses. `writel()` success only confirms a posted write. The restore has no readback, and a successful unload leaves bus mastering enabled. `dead0006` misses a dropped restore write. A nonzero saved address can also refer to a stale or reused DMA mapping. | [PCI write](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:351), [restore](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:455), [release decision](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3067), [page release](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2188) | On cold attach, require a known-safe prior target. Read back both words after programming and restoring. On an unreadable or mismatched restore, contain DMA and park the page. |
| **High** | A successful HI write followed by a failed LO write loses the rollback state. `flush_prev` is assigned only after both writes succeed. A failure before COT can therefore take Release with a mixed register pair and skip restoration. | [two writes](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:439), [rollback assignment](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2779), [conditional restore](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3078) | Save the pair and mark it potentially modified before issuing HI. Test failure on the second write and require verified rollback or park. |
| **Medium** | The flush hypothesis is sound but unconfirmed. GB202 PF binds **GA100 init, GB10B program, GB10B shift**. The assert caller is `kmemsysStatePreLoad_IMPL`. The open client binds the assert to `NV_OK`. The GB10B checker returns `0x40` for zero/zero, but the open tree does not establish that the shipped GSP took that branch. Both register defaults are zero. Attempt 3 recorded the RPC result only, and oracle v2 samples after INIT_DONE. | [init binding](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kern_mem_sys_nvoc.c:505), [program and shift bindings](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kern_mem_sys_nvoc.c:539), [preload caller](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c:245), [client binding](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kern_mem_sys_nvoc.h:467), [checker](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c:81), [reset defaults](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/inc/swref/published/blackwell/gb10b/dev_fbhub.h:27), [attempt 3](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-3-serial.log:573), [oracle sample](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:73) | Record the untouched pair before BME, the programmed readback before COT, and the INIT_DONE result. Leave the historical post-reset value and failing firmware call site marked unknown. |
| **Medium** | The flush pair is the only GPU register write I found in `kmemsysConstructEngine`. Elsewhere before GSP boot, stock also configures PCIe Device Control for extended tags, relaxed ordering and No Snoop, and conditionally enables LTR. The Rust path sets BME and publishes chipset properties without reproducing those configuration writes. | [constructor](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c:84), [early PCIe setup](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1010), [Device Control policy](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/kernel_bif.c:855), [GB202 LTR condition](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb202.c:205), [Rust BME](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2745) | Compare the effective Device Control words at the same pre-COT point. Apply stock’s predicates to any divergence. |
| **Medium** | The paired capture misses the three `UCODE_LIBOS_PRINT` payloads as a set. The 8 KiB Rust dump covers one 4 KiB header page and one entry. Attempt 3 consumed six entries. Oracle v2 has no receive-side payload dump. Neither side captures the preboot queue page table and headers as a pair, and Rust dumps argument staging copies. | [queue geometry](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_queues.rs:27), [dump bound](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2506), [staging copies](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2904), [six entries](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-3-serial.log:575), [oracle fields](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:76) | Capture each print RPC at dequeue on both sides with sequence and length. Snapshot the DMA-backed arguments, queue page table and headers before COT. |
| **Medium** | Both log dumps take the first 8 KiB. A larger or wrapped ring can place the failing record outside that prefix. Stock’s decoder uses one put-pointer word and modulo indexing. Sparse output also makes a failed read indistinguishable from zeros. | [Rust ring dump](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2547), [oracle cap](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:88), [stock wrap logic](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1252) | Capture a wrap-aware window ending at the sampled put pointer. Emit capacity, logical range, truncation and read status on both sides. |
| **Latent high** | Live-session teardown directly retires the workspace after halt and loses the saved register pair. The live-session gate is currently off, so this path is outside attempt 4. | [gate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2332), [session handoff](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3028), [live release](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1457) | Keep the saved pair with the workspace and use the same verified release path before enabling live sessions. |
| **Verified** | The new target uses the device DMA address of a 4 KiB page. The helper enforces 256-byte alignment and a 52-bit address, writes HI then unshifted LO, and runs after BME and before FSP boot. The park path retains the mapping. | [stock allocation and GPU address](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/mem_sys/arch/ampere/kern_mem_sys_ga100.c:105), [stock writes](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c:57), [Rust encoding](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:436), [DMA address](/mnt/6tb/nvdriver/kernel-open/nvidia/dma_adapter.c:208), [park](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3102) | Keep the encoding, allocation and park ownership. |

**NO-GO for preparing the gate-on attempt 4 build.**
tokens used
142,923
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| **High** | Release can free a page the FB hub still addresses. `writel()` success only confirms a posted write. The restore has no readback, and a successful unload leaves bus mastering enabled. `dead0006` misses a dropped restore write. A nonzero saved address can also refer to a stale or reused DMA mapping. | [PCI write](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:351), [restore](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:455), [release decision](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3067), [page release](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2188) | On cold attach, require a known-safe prior target. Read back both words after programming and restoring. On an unreadable or mismatched restore, contain DMA and park the page. |
| **High** | A successful HI write followed by a failed LO write loses the rollback state. `flush_prev` is assigned only after both writes succeed. A failure before COT can therefore take Release with a mixed register pair and skip restoration. | [two writes](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:439), [rollback assignment](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2779), [conditional restore](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3078) | Save the pair and mark it potentially modified before issuing HI. Test failure on the second write and require verified rollback or park. |
| **Medium** | The flush hypothesis is sound but unconfirmed. GB202 PF binds **GA100 init, GB10B program, GB10B shift**. The assert caller is `kmemsysStatePreLoad_IMPL`. The open client binds the assert to `NV_OK`. The GB10B checker returns `0x40` for zero/zero, but the open tree does not establish that the shipped GSP took that branch. Both register defaults are zero. Attempt 3 recorded the RPC result only, and oracle v2 samples after INIT_DONE. | [init binding](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kern_mem_sys_nvoc.c:505), [program and shift bindings](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kern_mem_sys_nvoc.c:539), [preload caller](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c:245), [client binding](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kern_mem_sys_nvoc.h:467), [checker](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c:81), [reset defaults](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/inc/swref/published/blackwell/gb10b/dev_fbhub.h:27), [attempt 3](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-3-serial.log:573), [oracle sample](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:73) | Record the untouched pair before BME, the programmed readback before COT, and the INIT_DONE result. Leave the historical post-reset value and failing firmware call site marked unknown. |
| **Medium** | The flush pair is the only GPU register write I found in `kmemsysConstructEngine`. Elsewhere before GSP boot, stock also configures PCIe Device Control for extended tags, relaxed ordering and No Snoop, and conditionally enables LTR. The Rust path sets BME and publishes chipset properties without reproducing those configuration writes. | [constructor](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/mem_sys/kern_mem_sys.c:84), [early PCIe setup](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1010), [Device Control policy](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/kernel_bif.c:855), [GB202 LTR condition](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb202.c:205), [Rust BME](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2745) | Compare the effective Device Control words at the same pre-COT point. Apply stock’s predicates to any divergence. |
| **Medium** | The paired capture misses the three `UCODE_LIBOS_PRINT` payloads as a set. The 8 KiB Rust dump covers one 4 KiB header page and one entry. Attempt 3 consumed six entries. Oracle v2 has no receive-side payload dump. Neither side captures the preboot queue page table and headers as a pair, and Rust dumps argument staging copies. | [queue geometry](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_queues.rs:27), [dump bound](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2506), [staging copies](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2904), [six entries](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-3-serial.log:575), [oracle fields](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:76) | Capture each print RPC at dequeue on both sides with sequence and length. Snapshot the DMA-backed arguments, queue page table and headers before COT. |
| **Medium** | Both log dumps take the first 8 KiB. A larger or wrapped ring can place the failing record outside that prefix. Stock’s decoder uses one put-pointer word and modulo indexing. Sparse output also makes a failed read indistinguishable from zeros. | [Rust ring dump](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2547), [oracle cap](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:88), [stock wrap logic](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c:1252) | Capture a wrap-aware window ending at the sampled put pointer. Emit capacity, logical range, truncation and read status on both sides. |
| **Latent high** | Live-session teardown directly retires the workspace after halt and loses the saved register pair. The live-session gate is currently off, so this path is outside attempt 4. | [gate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2332), [session handoff](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3028), [live release](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1457) | Keep the saved pair with the workspace and use the same verified release path before enabling live sessions. |
| **Verified** | The new target uses the device DMA address of a 4 KiB page. The helper enforces 256-byte alignment and a 52-bit address, writes HI then unshifted LO, and runs after BME and before FSP boot. The park path retains the mapping. | [stock allocation and GPU address](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/mem_sys/arch/ampere/kern_mem_sys_ga100.c:105), [stock writes](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/mem_sys/arch/blackwell/kern_mem_sys_gb10b.c:57), [Rust encoding](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:436), [DMA address](/mnt/6tb/nvdriver/kernel-open/nvidia/dma_adapter.c:208), [park](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3102) | Keep the encoding, allocation and park ownership. |

**NO-GO for preparing the gate-on attempt 4 build.**

exec
/bin/bash -lc "grep -nE 'sysmem_flush|flush_touched|4753_000|dead_0006|Release|ffff[ef]|LOGINIT|LOGRM|statusq|dump_r595|LIVE_SESSION' src/nvidia/{src/gpu/gsp_boot_gb20x.rs,kernel/gsp_bringup.rs}" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/gpu/gsp_boot_gb20x.rs:57:    /// `kfspWaitForGspTargetMaskReleased_GH100` / lockdown release (`GPU_TIMEOUT_DEFAULT`).
src/nvidia/src/gpu/gsp_boot_gb20x.rs:85:    /// (MAILBOX0/1, RISC-V CPUCTL) must not be accessed (`_kgspLockdownReleasedOrFmcError`).
src/nvidia/src/gpu/gsp_boot_gb20x.rs:241:        // _kgspLockdownReleasedOrFmcError, polled with a final check at expiry.
src/nvidia/src/gpu/gsp_boot_gb20x.rs:274:/// `_kgspLockdownReleasedOrFmcError`: GSP-FMC either released PRIV lockdown or logged an
src/nvidia/src/gpu/gsp_boot_gb20x.rs:421:/// 31:8 in place (`_LO_ADR_MASK` 0xffffff00, 256-byte alignment), HI bits 51:32.
src/nvidia/src/gpu/gsp_boot_gb20x.rs:427:pub fn gb20x_read_sysmem_flush(h: &mut impl SequencerHost) -> Result<(u32, u32), NvStatus> {
src/nvidia/src/gpu/gsp_boot_gb20x.rs:436:pub fn gb20x_sysmem_flush_words(pa: u64) -> Result<(u32, u32), NvStatus> {
src/nvidia/src/gpu/gsp_boot_gb20x.rs:452:pub fn gb20x_write_sysmem_flush(
src/nvidia/src/gpu/gsp_boot_gb20x.rs:458:    if gb20x_read_sysmem_flush(h)? != pair {
src/nvidia/kernel/gsp_bringup.rs:77:const NOTE_GSP_STAGE: u32 = 0x4753_0001;
src/nvidia/kernel/gsp_bringup.rs:78:const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
src/nvidia/kernel/gsp_bringup.rs:79:const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
src/nvidia/kernel/gsp_bringup.rs:80:const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
src/nvidia/kernel/gsp_bringup.rs:81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
src/nvidia/kernel/gsp_bringup.rs:83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
src/nvidia/kernel/gsp_bringup.rs:403:/// Releases the buffer in `slot`, if any. A buffer that fails to release goes back into
src/nvidia/kernel/gsp_bringup.rs:419:/// Releases the scattered firmware-data pages.
src/nvidia/kernel/gsp_bringup.rs:1457:        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
src/nvidia/kernel/gsp_bringup.rs:1740:        R595_BOOT_BUSY.store(false, core::sync::atomic::Ordering::Release);
src/nvidia/kernel/gsp_bringup.rs:1756:    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
src/nvidia/kernel/gsp_bringup.rs:2174:/// Releases every buffer the R595 boot allocated, payloads included. Returns `false` if
src/nvidia/kernel/gsp_bringup.rs:2332:const R595_LIVE_SESSION_ENABLED: bool = false;
src/nvidia/kernel/gsp_bringup.rs:2512:fn dump_r595_bytes(pci: *mut c_void, tag: &[u8], base: usize, bytes: &[u8]) {
src/nvidia/kernel/gsp_bringup.rs:2533:fn dump_r595_failure_memory(
src/nvidia/kernel/gsp_bringup.rs:2543:    dump_r595_bytes(pci, b"rmargs", 0, rmargs);
src/nvidia/kernel/gsp_bringup.rs:2544:    dump_r595_bytes(pci, b"libos", 0, &libos[..libos.len().min(0x400)]);
src/nvidia/kernel/gsp_bringup.rs:2545:    dump_r595_bytes(pci, b"fmcparams", 0, fmc_params);
src/nvidia/kernel/gsp_bringup.rs:2556:        let whole = *tag == b"LOGINIT" || *tag == b"LOGRM";
src/nvidia/kernel/gsp_bringup.rs:2560:        // Meta line at the reserved offset 0xfffff: put, capacity, bytes dumped, read status
src/nvidia/kernel/gsp_bringup.rs:2567:        unsafe { nv_rs_bringup_dump(pci, tag.as_ptr(), tag.len() as u32, 0xfffff, meta.as_ptr()) };
src/nvidia/kernel/gsp_bringup.rs:2574:                unsafe { nv_rs_bringup_dump(pci, tag.as_ptr(), tag.len() as u32, 0xffffe, bad.as_ptr()) };
src/nvidia/kernel/gsp_bringup.rs:2577:            dump_r595_bytes(pci, tag, off, &line);
src/nvidia/kernel/gsp_bringup.rs:2587:        dump_r595_bytes(pci, b"statq", off, &line);
src/nvidia/kernel/gsp_bringup.rs:2680:const NOTE_R595_EXIT: u32 = 0x4753_0007;
src/nvidia/kernel/gsp_bringup.rs:2683:const NOTE_R595_FLUSH: u32 = 0x4753_0008;
src/nvidia/kernel/gsp_bringup.rs:2717:    if level >= 9 && R595_LIVE_SESSION_ENABLED {
src/nvidia/kernel/gsp_bringup.rs:2762:        let flush = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_read_sysmem_flush(&mut probe)
src/nvidia/kernel/gsp_bringup.rs:2792:    let mut flush_touched = false;
src/nvidia/kernel/gsp_bringup.rs:2816:            let words = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_sysmem_flush_words(flush_pa)
src/nvidia/kernel/gsp_bringup.rs:2818:            flush_touched = true;
src/nvidia/kernel/gsp_bringup.rs:2819:            let wrote = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut probe, words);
src/nvidia/kernel/gsp_bringup.rs:2821:            if let Ok(rb) = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_read_sysmem_flush(&mut probe) {
src/nvidia/kernel/gsp_bringup.rs:2943:                dump_r595_failure_memory(
src/nvidia/kernel/gsp_bringup.rs:3017:        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
src/nvidia/kernel/gsp_bringup.rs:3111:    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
src/nvidia/kernel/gsp_bringup.rs:3123:        if flush_touched {
src/nvidia/kernel/gsp_bringup.rs:3129:                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
src/nvidia/kernel/gsp_bringup.rs:3133:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
src/nvidia/kernel/gsp_bringup.rs:3157:        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),

exec
/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_initramfs.sh | tail -165' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_oracle_initramfs.sh | tail -150' in /mnt/6tb/nvdriver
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

 succeeded in 0ms:
     1	#!/bin/sh
     2	# Builds the disposable-guest initramfs for the GB202 *oracle* run: the stock open
     3	# 595.99.02 nvidia.ko, built from target/ext/ogkm-oracle with NVORACLE dumps (the init-RPC
     4	# command-queue elements as sent, and GspFwWprMeta), in the same VFIO guest as the R595
     5	# attempts. Offline: touches no GPU, binds nothing.
     6	#
     7	#   build_gb202_oracle_initramfs.sh [path/to/oracle/nvidia.ko]
     8	#
     9	# The guest loads nvidia.ko, opens /dev/nvidia0 once (stock RmInitAdapter: FSP/COT boot,
    10	# GSP-RM init, INIT_DONE), closes it (stock teardown unloads GSP-RM), prints the NVORACLE
    11	# and NVRM lines and one verdict line, and powers off:
    12	#   GB202_ORACLE_STAGE=open_ok       the stock open succeeded (GSP-RM initialised here)
    13	#   GB202_ORACLE_STAGE=open_fail|open_timeout|node|probe|insmod|no_gpu   where it stopped;
    14	#   "NVORACLE initdone result" says what GSP-RM answered stock. RMMOD_OK/FAIL is the
    15	#   teardown evidence; it does not prove GSP halted, so keep the group on vfio-pci until
    16	#   the operator's reset procedure has run.
    17	set -eu
    18	ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
    19	KO=${1:-$ROOT/target/ext/ogkm-oracle/kernel-open/nvidia.ko}
    20	OUT="$ROOT/target/vm-gb202-oracle"
    21	FS="$OUT/root"
    22	FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
    23	KREL=$(uname -r)
    24	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
    25	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
    26	[ "$(modinfo -F version "$KO")" = 595.99.02 ] || { echo "ERROR: $KO is not 595.99.02" >&2; exit 1; }
    27	strings "$KO" | grep -q "NVORACLE wpr" || { echo "ERROR: $KO has no NVORACLE dumps" >&2; exit 1; }
    28	[ -z "$(modinfo -F depends "$KO")" ] || { echo "ERROR: $KO has module dependencies" >&2; exit 1; }
    29	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
    30	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
    31	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
    32	cp /usr/bin/busybox "$FS/bin/busybox"
    33	cp "$KO" "$FS/nvidia.ko"
    34	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
    35	cat > "$FS/init" <<'INIT'
    36	#!/bin/busybox sh
    37	/bin/busybox --install -s /bin
    38	mount -t proc proc /proc
    39	mount -t sysfs sysfs /sys
    40	mount -t devtmpfs devtmpfs /dev
    41	echo GB202_ORACLE_START
    42	stage=none
    43	bdf=""
    44	for d in /sys/bus/pci/devices/*; do
    45	    [ "$(cat $d/vendor):$(cat $d/device)" = "0x10de:0x2bb1" ] && bdf=$(basename $d) && break
    46	done
    47	if [ -z "$bdf" ]; then
    48	    stage=no_gpu
    49	else
    50	    # The device as this guest presents it: config space (capability chain), resources.
    51	    echo GB202_ORACLE_CONFIG_BEGIN $bdf
    52	    # BusyBox hexdump returns 0 on a read error: copy with a checked cat first.
    53	    if cat /sys/bus/pci/devices/$bdf/config > /tmp/config; then hexdump -C /tmp/config
    54	    else echo GB202_ORACLE_CONFIG_READ_FAIL; fi
    55	    cat /sys/bus/pci/devices/$bdf/resource || echo GB202_ORACLE_RESOURCE_READ_FAIL
    56	    echo GB202_ORACLE_CONFIG_END
    57	    if ! insmod /nvidia.ko; then
    58	        stage=insmod
    59	    else
    60	        drv=$(basename "$(readlink /sys/bus/pci/devices/$bdf/driver)" 2>/dev/null)
    61	        # The stock minor of this BDF: "Device Minor: \t 0" (nv-procfs.c); last field.
    62	        minor=$(awk -F: '/^Device Minor/ {gsub(/[ \t]/, "", $2); print $2}' \
    63	                /proc/driver/nvidia/gpus/$bdf/information 2>/dev/null)
    64	        echo "GB202_ORACLE_BOUND driver=$drv minor=$minor"
    65	        case "$minor" in ''|*[!0-9]*) minor="" ;; esac
    66	        if [ "$drv" != nvidia ] || [ -z "$minor" ]; then
    67	            stage=probe
    68	        else
    69	            node="/dev/nvidia$minor"
    70	            if ! { [ -e /dev/nvidiactl ] || mknod /dev/nvidiactl c 195 255; } ||
    71	               ! { [ -e "$node" ] || mknod "$node" c 195 "$minor"; } || [ ! -c "$node" ]; then
    72	                stage=node
    73	            else
    74	                # One open: stock RmInitAdapter boots GSP-RM; the close lets stock tear down.
    75	                timeout 180 sh -c "exec 3<\"$node\"; exec 3<&-"; rc=$?
    76	                echo GB202_ORACLE_OPEN_RC=$rc
    77	                # Effective config space after stock's open (PCIe Device Control / LTR).
    78	                echo GB202_ORACLE_CONFIG_AFTER_BEGIN
    79	                if cat /sys/bus/pci/devices/$bdf/config > /tmp/config2; then hexdump -C /tmp/config2
    80	                else echo GB202_ORACLE_CONFIG_READ_FAIL; fi
    81	                echo GB202_ORACLE_CONFIG_AFTER_END
    82	                if [ $rc -eq 0 ]; then stage=open_ok; elif [ $rc -eq 143 ]; then stage=open_timeout; else stage=open_fail; fi
    83	                sleep 2
    84	            fi
    85	        fi
    86	        # Teardown evidence on every path after a successful insmod.
    87	        if rmmod nvidia; then echo GB202_ORACLE_RMMOD_OK; else echo GB202_ORACLE_RMMOD_FAIL; fi
    88	    fi
    89	fi
    90	echo GB202_ORACLE_DMESG_BEGIN
    91	dmesg
    92	echo GB202_ORACLE_DMESG_END
    93	echo GB202_ORACLE_STAGE=$stage
    94	sync
    95	poweroff -f
    96	INIT
    97	chmod +x "$FS/init"
    98	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
    99	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
   100	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
   101	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
   102	gzip -t "$OUT/initramfs.cpio.gz.tmp"
   103	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
   104	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
   105	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
   106	echo "built $OUT/initramfs.cpio.gz (oracle module $(cat "$OUT/module.sha256"))"

exec
/bin/bash -lc "nl -ba reports/blackwell-gb202-oracle-patch.diff | sed -n '58,250p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    58	 /*!
    59	  * Wait for GSP-RM initialization to complete.
    60	  */
    61	+// NVORACLE: "NVORACLE dump <tag> <off> <64 hex>", all-zero lines skipped.
    62	+static void _nvOracleDump(const char *tag, NvU64 id8, const NvU8 *p, NvU32 len)
    63	+{
    64	+    NvU32 off, j;
    65	+    if (p == NULL)
    66	+        return;
    67	+    for (off = 0; off < len; off += 32)
    68	+    {
    69	+        static const char hx[] = "0123456789abcdef";
    70	+        char line[65];
    71	+        NvBool nz = NV_FALSE;
    72	+        for (j = 0; j < 32; j++)
    73	+        {
    74	+            NvU8 b = (off + j < len) ? p[off + j] : 0;
    75	+            nz |= (b != 0);
    76	+            line[2 * j] = hx[b >> 4];
    77	+            line[2 * j + 1] = hx[b & 15];
    78	+        }
    79	+        line[64] = 0;
    80	+        if (nz && id8 != 0)
    81	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE dump log.%llx %05x %s\n", id8, off, line);
    82	+        else if (nz)
    83	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE dump %s %05x %s\n", tag, off, line);
    84	+    }
    85	+}
    86	+
    87	 NV_STATUS
    88	 kgspWaitForRmInitDone_IMPL
    89	 (
    90	@@ -6109,6 +6167,35 @@
    91	     // Now check if RPC really succeeded (NV_VGPU_MSG_RESULT_* are defined to
    92	     // equivalent NV_STATUS codes in RM).
    93	     //
    94	+    // NVORACLE: the INIT_DONE verdict GSP-RM gave stock. Diagnostic build only.
    95	+    NV_PRINTF(LEVEL_ERROR, "NVORACLE initdone result 0x%x private 0x%x\n",
    96	+              RPC_HDR->rpc_result, RPC_HDR->rpc_result_private);
    97	+    // NVORACLE v2: what GSP-RM read from memory and logged during init, for the paired
    98	+    // comparison with nvidia-driver-rs (attempt-3 analysis). Zero lines are skipped.
    99	+    {
   100	+        NvU32 i;
   101	+        // FB hub sysmem flush (kmemsysProgramSysmemFlushBuffer_GB10B), as GSP-RM found it.
   102	+        NV_PRINTF(LEVEL_ERROR, "NVORACLE flush lo 0x%x hi 0x%x\n",
   103	+                  GPU_REG_RD32(pGpu, 0x008a1d58), GPU_REG_RD32(pGpu, 0x008a1d5c));
   104	+        _nvOracleDump("rmargs", 0, (const NvU8 *)pKernelGsp->pGspArgumentsCached,
   105	+                      sizeof(GSP_ARGUMENTS_CACHED));
   106	+        _nvOracleDump("libos", 0, (const NvU8 *)pKernelGsp->pLibosInitArgumentsCached, 0x400);
   107	+        if (pKernelGsp->pGspFmcArgumentsCached != NULL)
   108	+            _nvOracleDump("fmcparams", 0, (const NvU8 *)pKernelGsp->pGspFmcArgumentsCached,
   109	+                          sizeof(GSP_FMC_BOOT_PARAMS));
   110	+        for (i = 0; i < NV_ARRAY_ELEMENTS(pKernelGsp->rmLibosLogMem); i++)
   111	+        {
   112	+            RM_LIBOS_LOG_MEM *pLog = &pKernelGsp->rmLibosLogMem[i];
   113	+            NvU64 size, used;
   114	+            if (pLog->pTaskLogBuffer == NULL || pLog->pTaskLogDescriptor == NULL)
   115	+                continue;
   116	+            size = memdescGetSize(pLog->pTaskLogDescriptor);
   117	+            used = (pLog->pTaskLogBuffer[0] + 2) * 8;
   118	+            if (used > size) used = size;
   119	+            if (used > 0x2000) used = 0x2000;
   120	+            _nvOracleDump("log", pLog->id8, (const NvU8 *)pLog->pTaskLogBuffer, (NvU32)used);
   121	+        }
   122	+    }
   123	     NV_ASSERT_OK_OR_RETURN(RPC_HDR->rpc_result);
   124	 
   125	     pGpu->gspRmInitialized = NV_TRUE;
   126	diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c
   127	--- /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c	2026-12-02 10:56:46.108273755 +0900
   128	+++ src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c	2026-12-04 12:38:06.726105181 +0900
   129	@@ -530,6 +530,34 @@
   130	         *pData = 0xFFFFFFFF;
   131	     }
   132	 
   133	+    // NVORACLE: dump the first command-queue messages (init RPCs) as sent, for a byte
   134	+    // diff against nvidia-driver-rs. Diagnostic build only.
   135	+    {
   136	+        static NvU32 nvOracleSent = 0;
   137	+        NvU32 fn = pCQE->rpc.function;
   138	+        // Init RPCs only (GSP_SET_SYSTEM_INFO, SET_REGISTRY, CONTINUATION_RECORD), bounded.
   139	+        if ((fn == 0x48 || fn == 0x49 || fn == 0x47) && nvOracleSent < 16)
   140	+        {
   141	+            NvU32 off, j;
   142	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE tx %u len %u fn 0x%x seq %u gpu %x\n", nvOracleSent,
   143	+                      msgLen, fn, pCQE->seqNum, pGpu->gpuInstance);
   144	+            for (off = 0; off < msgLen; off += 32)
   145	+            {
   146	+                char line[32 * 2 + 1];
   147	+                for (j = 0; j < 32; j++)
   148	+                {
   149	+                    static const char hx[] = "0123456789abcdef";
   150	+                    NvU8 b = (off + j < msgLen) ? pSrc[off + j] : 0;
   151	+                    line[2 * j] = hx[b >> 4];
   152	+                    line[2 * j + 1] = hx[b & 15];
   153	+                }
   154	+                line[64] = 0;
   155	+                NV_PRINTF(LEVEL_ERROR, "NVORACLE %u %05x %s\n", nvOracleSent, off, line);
   156	+            }
   157	+            nvOracleSent++;
   158	+        }
   159	+    }
   160	+
   161	     for (i = 0; i < pCQE->elemCount; i++)
   162	     {
   163	         NvU32 timeoutFlags = 0;

exec
/bin/bash -lc 'nl -ba reports/blackwell-gb202-oracle-patch.diff | head -59' in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2680,2840p;2910,2959p;3030,3165p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c
     2	--- /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c	2026-12-02 10:56:46.108273755 +0900
     3	+++ src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c	2026-12-04 13:42:46.147482733 +0900
     4	@@ -1129,6 +1129,8 @@
     5	 }
     6	 
     7	 
     8	+static void _nvOracleDump(const char *tag, NvU64 id8, const NvU8 *p, NvU32 len);
     9	+
    10	 static NV_STATUS
    11	 _kgspRpcUcodeLibosPrint
    12	 (
    13	@@ -1138,6 +1140,18 @@
    14	 {
    15	     RPC_PARAMS(ucode_libos_print, _v1E_08);
    16	 
    17	+    // NVORACLE: each UCODE_LIBOS_PRINT as received, for the paired comparison.
    18	+    {
    19	+        static NvU32 nvOraclePrints = 0;
    20	+        NvU32 n = rpc_params->libosPrintBufSize;
    21	+        NV_PRINTF(LEVEL_ERROR, "NVORACLE ucodeprint %u eng 0x%x size %u\n", nvOraclePrints,
    22	+                  rpc_params->ucodeEngDesc, n);
    23	+        if (nvOraclePrints < 8)
    24	+            _nvOracleDump("ucodeprint", 0, (const NvU8 *)rpc_params->libosPrintBuf,
    25	+                          n > 0x800 ? 0x800 : n);
    26	+        nvOraclePrints++;
    27	+    }
    28	+
    29	     // Check ucodes registered with the libos print mechanism
    30	     switch (rpc_params->ucodeEngDesc)
    31	     {
    32	@@ -4726,6 +4740,24 @@
    33	     // Populate WPR meta structure (requires knowing FB size on dGPU, which depends on GFW_BOOT)
    34	     NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, kgspPopulateWprMeta_HAL(pGpu, pKernelGsp, pGspFw));
    35	 
    36	+    // NVORACLE: the populated GspFwWprMeta (256 bytes). Diagnostic build only.
    37	+    {
    38	+        const NvU8 *pM = (const NvU8 *)pKernelGsp->pWprMeta;
    39	+        NvU32 off, j;
    40	+        for (off = 0; off < 256; off += 32)
    41	+        {
    42	+            char line[65];
    43	+            for (j = 0; j < 32; j++)
    44	+            {
    45	+                static const char hx[] = "0123456789abcdef";
    46	+                line[2 * j] = hx[pM[off + j] >> 4];
    47	+                line[2 * j + 1] = hx[pM[off + j] & 15];
    48	+            }
    49	+            line[64] = 0;
    50	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE wpr %03x %s\n", off, line);
    51	+        }
    52	+    }
    53	+
    54	     {
    55	         // If the new FB layout requires a scrubber ucode to scrub additional space, prepare it now
    56	         NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, _kgspPrepareScrubberImageIfNeeded(pGpu, pKernelGsp));
    57	@@ -6084,6 +6116,32 @@
    58	 /*!
    59	  * Wait for GSP-RM initialization to complete.

 succeeded in 0ms:
  2680	const NOTE_R595_EXIT: u32 = 0x4753_0007;
  2681	/// FB hub sysmem flush: the pair at admission (0x08 LO, 0x09 HI, must be 0/0) and the
  2682	/// readback after programming (0x0a LO, 0x0b HI).
  2683	const NOTE_R595_FLUSH: u32 = 0x4753_0008;
  2684	
  2685	#[inline(never)]
  2686	fn boot_gsp_rm_r595_phased(
  2687	    lease: &GpuLease,
  2688	    boot_id: BootId,
  2689	    fw_family: GspFirmwareChipFamily,
  2690	    family: ArchFamily,
  2691	    loaded: &LoadedGspFirmware,
  2692	    level: u32,
  2693	    phase: &mut R595Phase,
  2694	) -> Result<(), i32> {
  2695	    let pci = lease.pci_token();
  2696	    let Some(class) = GspBootstrapClass::from_fw_family(fw_family) else {
  2697	        return Err(-95);
  2698	    };
  2699	    let _ = class;
  2700	    if !r595_bootstrap_available(fw_family) {
  2701	        return Err(-95);
  2702	    }
  2703	    // A previous boot left memory the device may still address: never re-enable mastering
  2704	    // or boot again until the GPU has been reset (stock marks it for recovery as well).
  2705	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  2706	    if r595_recovery_required(gpu_id) {
  2707	        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
  2708	    }
  2709	    // Every failure from here on may park the workspace and DMA context. Admit the boot
  2710	    // only if a parking slot is free, so a park never falls into the overflow path that
  2711	    // forgets its owner (Codex K3). The boot claim keeps it free until the boot returns.
  2712	    if !r595_park_slot_free() {
  2713	        return Err(-16);
  2714	    }
  2715	    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
  2716	    // anything is booted (the boot claim keeps it free until install).
  2717	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
  2718	        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
  2719	        if !pool.sessions.iter().any(|s| !s.active) {
  2720	            return Err(-12);
  2721	        }
  2722	    }
  2723	    let layout = SharedQueueLayout::silicon_default();
  2724	    *phase = R595Phase::Prepare;
  2725	    let mut ws = HeapWorkspace::allocate()?;
  2726	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2727	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2728	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2729	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2730	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2731	    if let Err(e) = prepared {
  2732	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2733	        return Err(e);
  2734	    }
  2735	
  2736	    *phase = R595Phase::PreBootChecks;
  2737	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2738	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2739	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2740	    // (stock marks it so), so the latch is set even though nothing was published.
  2741	    let admitted = (|| {
  2742	        let mut guard = unsafe { lease.lock_register_io() }?;
  2743	        let mut probe = R595Host {
  2744	            regs: &mut guard,
  2745	            reg_save_area: [0; 8],
  2746	        };
  2747	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2748	            &mut probe,
  2749	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2750	        )
  2751	        .map_err(|e| {
  2752	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2753	                r595_latch_recovery(gpu_id);
  2754	            }
  2755	            status_errno(e)
  2756	        })?;
  2757	        // A live WPR2 means an earlier GSP may still run and DMA: refuse before bus
  2758	        // mastering is enabled (read-only; checked again where stock checks it).
  2759	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe).map_err(status_errno)?;
  2760	        // The FB hub sysmem-flush pair must be the reset value: anything else may name a
  2761	        // stale mapping, which this boot could neither safely keep nor restore.
  2762	        let flush = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_read_sysmem_flush(&mut probe)
  2763	            .map_err(status_errno)?;
  2764	        unsafe {
  2765	            nv_rs_bringup_note(pci, NOTE_R595_FLUSH, flush.0);
  2766	            nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 1, flush.1);
  2767	        }
  2768	        if flush != (0, 0) {
  2769	            return Err(-16);
  2770	        }
  2771	        Ok(())
  2772	    })();
  2773	    if let Err(e) = admitted {
  2774	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2775	        return Err(e);
  2776	    }
  2777	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2778	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2779	    *phase = R595Phase::BusMaster;
  2780	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2781	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2782	        return Err(-5);
  2783	    }
  2784	    let mut touched = false;
  2785	    let mut cot_sent = false;
  2786	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2787	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  2788	    let mut halted = false;
  2789	    let mut clock_boost = false;
  2790	    // Set before the first FB hub sysmem-flush write: from then on the registers may name
  2791	    // our page, and the page may only go once they verifiably hold the reset pair again.
  2792	    let mut flush_touched = false;
  2793	    *phase = R595Phase::Boot;
  2794	    let res = (|| {
  2795	        let mut guard = unsafe { lease.lock_register_io() }?;
  2796	        {
  2797	            let mut probe = R595Host {
  2798	                regs: &mut guard,
  2799	                reg_save_area: [0; 8],
  2800	            };
  2801	            let st = ws.as_mut();
  2802	            // kgspInitRm: tmrSetCurrentTime after GFW boot (status ignored, as stock), the
  2803	            // offset published as `sysTimerOffsetNs`.
  2804	            let t = crate::clock::LinuxClock.system_time();
  2805	            let os_ns = (u64::from(t.seconds) * 1_000_000 + u64::from(t.microseconds)) * 1000;
  2806	            let off = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_set_current_time(&mut probe, os_ns)
  2807	                .unwrap_or(0);
  2808	            let o = nv_rs_core::gpu::gsp_sysinfo_595::SYS_TIMER_OFFSET_NS_OFFSET;
  2809	            for (i, b) in off.to_le_bytes().iter().enumerate() {
  2810	                st.r595_sysinfo[o + i] = *b;
  2811	            }
  2812	            // kmemsysConstructEngine (GSP client): the sysmem flush page must be programmed
  2813	            // before GSP-RM starts, which only asserts it (attempts 2 and 3: INIT_DONE
  2814	            // NV_ERR_INVALID_STATE with it unset).
  2815	            let flush_pa = st.r595_flush.as_ref().ok_or(-12)?.mapping.address;
  2816	            let words = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_sysmem_flush_words(flush_pa)
  2817	                .map_err(status_errno)?;
  2818	            flush_touched = true;
  2819	            let wrote = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut probe, words);
  2820	            // What GSP-RM will find (readback), whether or not it verified.
  2821	            if let Ok(rb) = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_read_sysmem_flush(&mut probe) {
  2822	                unsafe {
  2823	                    nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 2, rb.0);
  2824	                    nv_rs_bringup_note(pci, NOTE_R595_FLUSH + 3, rb.1);
  2825	                }
  2826	            }
  2827	            wrote.map_err(status_errno)?;
  2828	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  2829	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  2830	                &mut probe,
  2831	                &mut st.r595_fsp_pkt,
  2832	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2833	            );
  2834	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  2835	                clock_boost as u8;
  2836	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  2837	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  2838	                .map_err(status_errno)?;
  2839	        }
  2840	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  2910	            &mut host,
  2911	            &mut bootstrap,
  2912	            rpcs,
  2913	            &mut state.r595_q,
  2914	            &mut mem,
  2915	            &layout,
  2916	            &mut state.r595_elem,
  2917	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  2918	            &mut step,
  2919	        );
  2920	        if let Err(e) = ran {
  2921	            // Which step failed, its raw status, the GSP/FSP registers and the queue element
  2922	            // in hand (attempt-1 analysis: a post-COT failure left no other evidence).
  2923	            note_r595_failure(
  2924	                pci,
  2925	                &mut host,
  2926	                step,
  2927	                e,
  2928	                &state.r595_elem,
  2929	                &state.r595_q,
  2930	                &*bootstrap.pkt,
  2931	                bootstrap.target_mask_released,
  2932	            );
  2933	            // GSP-RM ran (queues linked): dump what it read and logged, for the paired
  2934	            // comparison with the stock oracle capture.
  2935	            if step as u32 >= nv_rs_core::gpu::gsp_boot_r595::R595Step::LinkStatusQueue as u32 {
  2936	                let mut tags: [&[u8]; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS] =
  2937	                    [b""; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
  2938	                if let Some(v) = LibosVersion::for_family(fw_family) {
  2939	                    for (t, r) in tags.iter_mut().zip(nv_rs_core::gpu::gsp_boot_args::log_regions(v)) {
  2940	                        *t = r.tag;
  2941	                    }
  2942	                }
  2943	                dump_r595_failure_memory(
  2944	                    pci,
  2945	                    &mut mem,
  2946	                    &state.r595_logs,
  2947	                    &tags,
  2948	                    &state.r595_rmargs_page,
  2949	                    &state.r595_libos_page,
  2950	                    &state.r595_fmc_params_page,
  2951	                    layout.statq_offset() as usize,
  2952	                );
  2953	            }
  2954	        }
  2955	        touched = bootstrap.touched;
  2956	        cot_sent = bootstrap.cot_sent;
  2957	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  2958	            // Registers only now, after every cached note was emitted.
  2959	            bootstrap.capture_diag(&mut host);
  3030	            &mut rpc,
  3031	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  3032	        );
  3033	        halted = unloaded.halted;
  3034	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  3035	        // halt still lets the buffers go, but the reset requirement must outlive them.
  3036	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  3037	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  3038	            r595_latch_recovery(gpu_id);
  3039	        }
  3040	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  3041	        // the suspend / HALTED observations (bit 1 / bit 0).
  3042	        unsafe {
  3043	            nv_rs_bringup_note(
  3044	                pci,
  3045	                NOTE_GSP_UNLOAD,
  3046	                match unloaded.status {
  3047	                    Ok(()) => 0,
  3048	                    Err(s) => 0x8000_0000 | s.0,
  3049	                },
  3050	            );
  3051	            nv_rs_bringup_note(
  3052	                pci,
  3053	                NOTE_GSP_UNLOAD_STATE,
  3054	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  3055	            );
  3056	        }
  3057	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  3058	        // follows does not replace it.
  3059	        post_init.map_err(status_errno)?;
  3060	        unloaded.status.map_err(status_errno)?;
  3061	        unsafe {
  3062	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  3063	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  3064	        }
  3065	        Ok(())
  3066	    })();
  3067	
  3068	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  3069	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  3070	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  3071	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  3072	    if let (Some(rpc), Ok(())) = (keep, &res) {
  3073	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  3074	        return Ok(());
  3075	    }
  3076	    if res.is_ok() {
  3077	        *phase = R595Phase::Teardown;
  3078	    }
  3079	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  3080	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  3081	    // stock attempts it and only logs a failure.
  3082	    if clock_boost {
  3083	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  3084	            let mut host = R595Host {
  3085	                regs: &mut guard,
  3086	                reg_save_area: [0; 8],
  3087	            };
  3088	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  3089	                &mut host,
  3090	                &mut ws.as_mut().r595_fsp_pkt,
  3091	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  3092	            )
  3093	            .is_err()
  3094	            {
  3095	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  3096	            }
  3097	        } else {
  3098	            // The register lock was not available: clock boost was left enabled.
  3099	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0005) };
  3100	        }
  3101	    }
  3102	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  3103	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  3104	    let _ = touched;
  3105	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  3106	        cot_sent,
  3107	        halted,
  3108	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  3109	        cot_sent && !halted && stop_gsp_engine(lease, family),
  3110	    );
  3111	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  3112	        // A failed boot does not leave bus mastering on (Codex round 17): nothing may
  3113	        // address the buffers about to be freed. A failed clear is noted.
  3114	        if res.is_err() && unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3115	            // Mastering could not be confirmed off: never free what the device might still
  3116	            // address. Keep everything owned and require a reset (Codex round 18).
  3117	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3118	            park_r595(gpu_id, ws, dma, true);
  3119	            return Err(res.err().unwrap_or(-5));
  3120	        }
  3121	        // The flush page is about to be freed: the FB hub must verifiably name nothing again
  3122	        // (the reset pair this boot was admitted with).
  3123	        if flush_touched {
  3124	            let restored = unsafe { lease.lock_register_io() }.ok().and_then(|mut guard| {
  3125	                let mut host = R595Host {
  3126	                    regs: &mut guard,
  3127	                    reg_save_area: [0; 8],
  3128	                };
  3129	                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
  3130	            });
  3131	            if restored.is_none() {
  3132	                // The register may still name the page: keep it (and everything) owned.
  3133	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0006) };
  3134	                park_r595(gpu_id, ws, dma, true);
  3135	                return Err(res.err().unwrap_or(-5));
  3136	            }
  3137	        }
  3138	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  3139	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  3140	        if !retire_r595(gpu_id, pci, ws, dma) {
  3141	            return Err(res.err().unwrap_or(-5));
  3142	        }
  3143	    } else {
  3144	        // The COT may have been published and the halt is unconfirmed: contain (no new
  3145	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  3146	        // BME clear is noted; the memory stays owned either way.
  3147	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  3148	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  3149	        }
  3150	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  3151	        park_r595(gpu_id, ws, dma, true);
  3152	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  3153	        return Err(res.err().unwrap_or(-5));
  3154	    }
  3155	    match res {
  3156	        // Without a live R595 session the boot was torn down again.
  3157	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  3158	        other => other,
  3159	    }
  3160	}
  3161	
  3162	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  3163	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
  3164	/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
  3165	/// at boot entry under the R595 boot claim.

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2485,2595p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '416,465p'; grep -RInE 'gb20x_(write_sysmem_flush|sysmem_flush_words|read_sysmem_flush)' src tests --exclude-dir=target | head -100" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   416	    .ok()?;
   417	    Some(off)
   418	}
   419	/// `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI` (`gb10b/dev_fbhub.h`, the header
   420	/// `kmemsysProgramSysmemFlushBuffer_GB10B` uses and GB202 binds). LO holds address bits
   421	/// 31:8 in place (`_LO_ADR_MASK` 0xffffff00, 256-byte alignment), HI bits 51:32.
   422	pub const NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO: u32 = 0x008a_1d58;
   423	pub const NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI: u32 = 0x008a_1d5c;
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
   449	/// Writes `pair` HI then LO (stock order) and verifies it by readback. The caller must
   450	/// treat the registers as possibly modified from before the first write, whatever this
   451	/// returns.
   452	pub fn gb20x_write_sysmem_flush(
   453	    h: &mut impl SequencerHost,
   454	    pair: (u32, u32),
   455	) -> Result<(), NvStatus> {
   456	    h.write32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI, pair.1)?;
   457	    h.write32(NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, pair.0)?;
   458	    if gb20x_read_sysmem_flush(h)? != pair {
   459	        return Err(INVALID_STATE);
   460	    }
   461	    Ok(())
   462	}
   463	
   464	#[cfg(test)]
   465	mod tests;
src/nvidia/kernel/gsp_bringup.rs:2762:        let flush = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_read_sysmem_flush(&mut probe)
src/nvidia/kernel/gsp_bringup.rs:2816:            let words = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_sysmem_flush_words(flush_pa)
src/nvidia/kernel/gsp_bringup.rs:2819:            let wrote = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut probe, words);
src/nvidia/kernel/gsp_bringup.rs:2821:            if let Ok(rb) = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_read_sysmem_flush(&mut probe) {
src/nvidia/kernel/gsp_bringup.rs:3129:                nv_rs_core::gpu::gsp_boot_gb20x::gb20x_write_sysmem_flush(&mut host, (0, 0)).ok()
src/nvidia/src/gpu/gsp_boot_gb20x/tests.rs:417:    assert_eq!(gb20x_read_sysmem_flush(&mut h).unwrap(), (0, 0));
src/nvidia/src/gpu/gsp_boot_gb20x/tests.rs:418:    let pair = gb20x_sysmem_flush_words(0x0000_0001_2345_6700).unwrap();
src/nvidia/src/gpu/gsp_boot_gb20x/tests.rs:420:    gb20x_write_sysmem_flush(&mut h, pair).unwrap();
src/nvidia/src/gpu/gsp_boot_gb20x/tests.rs:435:    gb20x_write_sysmem_flush(&mut h, (0, 0)).unwrap();
src/nvidia/src/gpu/gsp_boot_gb20x/tests.rs:436:    assert_eq!(gb20x_read_sysmem_flush(&mut h).unwrap(), (0, 0));
src/nvidia/src/gpu/gsp_boot_gb20x/tests.rs:442:        assert!(gb20x_sysmem_flush_words(pa).is_err(), "{pa:#x}");
src/nvidia/src/gpu/gsp_boot_gb20x/tests.rs:470:    assert!(gb20x_write_sysmem_flush(&mut h, (0x2345_6700, 1)).is_err());
src/nvidia/src/gpu/gsp_boot_gb20x.rs:427:pub fn gb20x_read_sysmem_flush(h: &mut impl SequencerHost) -> Result<(u32, u32), NvStatus> {
src/nvidia/src/gpu/gsp_boot_gb20x.rs:436:pub fn gb20x_sysmem_flush_words(pa: u64) -> Result<(u32, u32), NvStatus> {
src/nvidia/src/gpu/gsp_boot_gb20x.rs:452:pub fn gb20x_write_sysmem_flush(
src/nvidia/src/gpu/gsp_boot_gb20x.rs:458:    if gb20x_read_sysmem_flush(h)? != pair {

 succeeded in 0ms:
  2485	    // the first HS-binary request's parameters, at notes 0x47530050..77.
  2486	    for (i, v) in q.rpc_diag.iter().enumerate() {
  2487	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_BOOT_EVENTS + i as u32, *v) };
  2488	    }
  2489	    // Registers last; GSP falcon registers only once FSP released the target mask.
  2490	    let words = nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(
  2491	        host,
  2492	        step,
  2493	        status,
  2494	        elem,
  2495	        q,
  2496	        gsp_regs_accessible,
  2497	    );
  2498	    for (i, v) in words.iter().enumerate().skip(2) {
  2499	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
  2500	    }
  2501	}
  2502	
  2503	const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
  2504	
  2505	/// Largest prefix of one buffer dumped on an R595 failure (LibOS log rings, status queue).
  2506	const R595_DUMP_MAX: usize = 0x2000;
  2507	/// Status-queue prefix dumped on an R595 failure: its header page and the records after it.
  2508	const R595_STATQ_DUMP: usize = 0x1_0000;
  2509	
  2510	/// Prints `bytes` as `NVDUMP <tag> <offset> <hex>` lines, skipping all-zero lines (the
  2511	/// decoder treats missing lines as zero).
  2512	fn dump_r595_bytes(pci: *mut c_void, tag: &[u8], base: usize, bytes: &[u8]) {
  2513	    for (i, line) in bytes.chunks(32).enumerate() {
  2514	        if line.iter().all(|&b| b == 0) {
  2515	            continue;
  2516	        }
  2517	        // No memcpy/memset in the module (GOT audit): a byte loop over a zeroed line.
  2518	        let mut l = [0u8; 32];
  2519	        let mut j = 0usize;
  2520	        while j < 32 {
  2521	            l[j] = core::hint::black_box(if j < line.len() { line[j] } else { 0 });
  2522	            j += 1;
  2523	        }
  2524	        unsafe { nv_rs_bringup_dump(pci, tag.as_ptr(), tag.len() as u32, (base + 32 * i) as u32, l.as_ptr()) };
  2525	    }
  2526	}
  2527	
  2528	/// Paired-capture evidence for an R595 boot that GSP-RM answered (Codex r27 R6, attempt-3
  2529	/// analysis): what GSP-RM read from memory (RMARGS, the LibOS init args, the FMC boot
  2530	/// params), the used part of its LibOS log rings, and the start of the status queue (the
  2531	/// `UCODE_LIBOS_PRINT` payloads). Read-only; nothing here touches GPU registers.
  2532	#[inline(never)]
  2533	fn dump_r595_failure_memory(
  2534	    pci: *mut c_void,
  2535	    mem: &mut DmaQueueMem<'_>,
  2536	    logs: &[Option<DmaBuffer>],
  2537	    log_tags: &[&[u8]],
  2538	    rmargs: &[u8],
  2539	    libos: &[u8],
  2540	    fmc_params: &[u8],
  2541	    statq_offset: usize,
  2542	) {
  2543	    dump_r595_bytes(pci, b"rmargs", 0, rmargs);
  2544	    dump_r595_bytes(pci, b"libos", 0, &libos[..libos.len().min(0x400)]);
  2545	    dump_r595_bytes(pci, b"fmcparams", 0, fmc_params);
  2546	    let mut line = [0u8; 32];
  2547	    for (b, tag) in logs.iter().zip(log_tags.iter()) {
  2548	        let Some(b) = b.as_ref() else { continue };
  2549	        let cap = b.backing.bytes as usize;
  2550	        // LIBOS_LOG ring: qword 0 is the monotonic `put` (qwords written after the header).
  2551	        let mut put = [0u8; 8];
  2552	        let ok = unsafe { mem.dma.read_backing(&b.backing, 0, &mut put) }.is_ok();
  2553	        let put = u64::from_le_bytes(put);
  2554	        // GSP-RM's init rings are dumped whole once they wrapped (stock's decoder walks
  2555	        // back from `put` modulo the capacity); the others, and unwrapped rings, up to `put`.
  2556	        let whole = *tag == b"LOGINIT" || *tag == b"LOGRM";
  2557	        let wanted = (put.saturating_add(2) * 8) as usize;
  2558	        let limit = if whole { cap } else { R595_DUMP_MAX.min(cap) };
  2559	        let used = if ok { wanted.min(limit) } else { 0 };
  2560	        // Meta line at the reserved offset 0xfffff: put, capacity, bytes dumped, read status
  2561	        // (1 = put readable).
  2562	        let mut meta = [0u8; 32];
  2563	        wr_u64_le(&mut meta, 0, put);
  2564	        wr_u64_le(&mut meta, 8, cap as u64);
  2565	        wr_u64_le(&mut meta, 16, used as u64);
  2566	        wr_u64_le(&mut meta, 24, ok as u64);
  2567	        unsafe { nv_rs_bringup_dump(pci, tag.as_ptr(), tag.len() as u32, 0xfffff, meta.as_ptr()) };
  2568	        let mut off = 0usize;
  2569	        while off < used {
  2570	            if unsafe { mem.dma.read_backing(&b.backing, off as u64, &mut line) }.is_err() {
  2571	                // A failed read must not look like zeros.
  2572	                let mut bad = [0xeeu8; 32];
  2573	                wr_u64_le(&mut bad, 0, off as u64);
  2574	                unsafe { nv_rs_bringup_dump(pci, tag.as_ptr(), tag.len() as u32, 0xffffe, bad.as_ptr()) };
  2575	                break;
  2576	            }
  2577	            dump_r595_bytes(pci, tag, off, &line);
  2578	            off += 32;
  2579	        }
  2580	    }
  2581	    // Header page plus the records GSP-RM sent (attempts 2/3: six, each at least 4 KiB).
  2582	    let mut off = 0usize;
  2583	    while off < R595_STATQ_DUMP {
  2584	        if mem.read(statq_offset + off, &mut line).is_none() {
  2585	            break;
  2586	        }
  2587	        dump_r595_bytes(pci, b"statq", off, &line);
  2588	        off += 32;
  2589	    }
  2590	}
  2591	
  2592	/// FSP start memory (`kgspPrepareForBootstrap_GH100`): the GSP-FMC image (mapped and
  2593	/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
  2594	/// page. No sysmem FRTS: `PF_KERNEL_ONLY` disables it. The params page points pointing at the WPR meta
  2595	/// (cached sysmem → coherent target) and the LibOS init args (uncached → non-coherent),

exec
/bin/bash -lc "grep -nE 'fn park_r595|fn retire_r595|nv_rs_bus_master_off|r595_release|R595Parked|r595_flush' src/nvidia/kernel/gsp_bringup.rs; grep -nE 'LOGINIT|LOGRM|tag:' src/nvidia/src/gpu/gsp_boot_args.rs; nl -ba src/nvidia/src/gpu/gsp_boot_gb20x/tests.rs | sed -n '403,480p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "grep -A20 -n 'void nv_rs_bringup_dump' kernel-open/nvidia/gpu_owner.c; grep -nE 'console|loglevel' tools/blackwell/* 2>/dev/null | head -60; grep -nE 'fn read\\(|impl.*QueueMem' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
397:void nv_rs_bringup_dump(struct nv_rs_pci *pci, const char *tag, u32 tag_len, u32 offset,
398-                        const u8 *line)
399-{
400-    dev_info(nv_rs_pci_device(pci), "NVDUMP %.*s %05x %32phN\n", (int)tag_len, tag, offset,
401-             line);
402-}
403-void nv_rs_hardware_inventory_log(struct nv_rs_pci *pci, u32 offset, u32 value)
404-{
405-    dev_info(nv_rs_pci_device(pci), "inventory %06x %08x\n", offset, value);
406-}
407-void nv_rs_hardware_inventory_firmware(struct nv_rs_pci *pci, int error, u32 records, u32 bytes)
408-{
409-    if (error)
410-        dev_info(nv_rs_pci_device(pci), "inventory firmware container unavailable: %d\n", error);
411-    else
412-        dev_info(nv_rs_pci_device(pci), "inventory firmware container: %u records, %u bytes\n",
413-                 records, bytes);
414-}
415-/* Process context. The loader owns the buffer until the matching release. */
416-int nv_rs_firmware_request(struct nv_rs_pci *pci, const char *name, const u8 **data,
417-                           size_t *size, void **handle)
tools/blackwell/build_gb202_initramfs.sh:78:(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
tools/blackwell/build_gb202_initramfs.sh:80:grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
tools/blackwell/build_gb202_oracle_initramfs.sh:98:(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
tools/blackwell/build_gb202_oracle_initramfs.sh:100:grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
tools/blackwell/decode_r595_notes.py:6:Read-only. Each note appears twice in an attempt log (console + the guest's dmesg grep);
tools/blackwell/oracle_diff.py:32:    (0x38, 8, "pcieAtomicsOpMask"), (0x40, 8, "consoleMemSize"), (0x48, 8, "maxUserVa"),
tools/blackwell/oracle_diff.py:96:    """The guest's dmesg block: exactly one copy of every kernel line (the serial console
tools/blackwell/vfio_gb202_plan.py:190:          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "
2059:impl DmaQueueMem<'_> {
2076:impl QueueMem for DmaQueueMem<'_> {
2096:    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {

 succeeded in 0ms:
266:    r595_flush: Option<DmaBuffer>,
345:        addr_of_mut!((*ws).r595_flush).write(None);
1460:            if unsafe { nv_rs_bus_master_off(self.pci) } != 0 {
1782:fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
2188:    ok &= release_slot(&mut ws.r595_flush, dma);
2212:fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
2269:    ws.r595_flush = Some(DmaBuffer::allocate(dma, 0x1000)?);
2381:unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
2815:            let flush_pa = st.r595_flush.as_ref().ok_or(-12)?.mapping.address;
3114:        if res.is_err() && unsafe { nv_rs_bus_master_off(pci) } != 0 {
3147:        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
59:    pub tag: &'static [u8],
70:        tag: b"LOGINIT",
76:        tag: b"LOGINTR",
82:        tag: b"LOGRM",
88:        tag: b"LOGMNOC",
94:        tag: b"LOGDBG",
100:        tag: b"LOGROOT",
106:        tag: b"LOGRMON",
115:    tag: b"LOGKRNL",
218:        let v2: [&[u8]; 2] = [b"LOGINIT", b"LOGRM"];
233:        assert_eq!(u64_at(0), encode_libos_id8(b"LOGINIT"));
   403	fn current_time_ahead_of_the_host_clock_or_dead_bus_publishes_nothing() {
   404	    let mut h = Host::new();
   405	    h.regs.insert(NV_PGC6_SCI_SEC_TIMER_TIME_1, 0x10);
   406	    assert_eq!(gb20x_set_current_time(&mut h, 0x5_0000_0000), None);
   407	    let mut h = Host::new();
   408	    h.regs.insert(NV_PGC6_SCI_SEC_TIMER_TIME_0, 0xffff_ffff);
   409	    h.regs.insert(NV_PGC6_SCI_SEC_TIMER_TIME_1, 0xffff_ffff);
   410	    assert_eq!(gb20x_set_current_time(&mut h, u64::MAX), None);
   411	    assert!(h.log.iter().all(|e| e.0 == 'R'));
   412	}
   413	
   414	#[test]
   415	fn sysmem_flush_is_written_hi_first_and_verified() {
   416	    let mut h = Host::new();
   417	    assert_eq!(gb20x_read_sysmem_flush(&mut h).unwrap(), (0, 0));
   418	    let pair = gb20x_sysmem_flush_words(0x0000_0001_2345_6700).unwrap();
   419	    assert_eq!(pair, (0x2345_6700, 1));
   420	    gb20x_write_sysmem_flush(&mut h, pair).unwrap();
   421	    let w: Vec<_> = h
   422	        .log
   423	        .iter()
   424	        .filter(|e| e.0 == 'W')
   425	        .map(|e| (e.1, e.2))
   426	        .collect();
   427	    assert_eq!(
   428	        w,
   429	        [
   430	            (NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI, 1),
   431	            (NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO, 0x2345_6700),
   432	        ]
   433	    );
   434	    // Restoring the reset pair reads back as zero.
   435	    gb20x_write_sysmem_flush(&mut h, (0, 0)).unwrap();
   436	    assert_eq!(gb20x_read_sysmem_flush(&mut h).unwrap(), (0, 0));
   437	}
   438	
   439	#[test]
   440	fn sysmem_flush_rejects_unaligned_null_or_too_wide_addresses() {
   441	    for pa in [0u64, 0x1000_0080, 1 << 52] {
   442	        assert!(gb20x_sysmem_flush_words(pa).is_err(), "{pa:#x}");
   443	    }
   444	}
   445	
   446	#[test]
   447	fn a_dropped_flush_write_fails_the_readback() {
   448	    struct Drop1(Host);
   449	    impl RegisterIo for Drop1 {
   450	        fn read32(&mut self, a: u32) -> Result<u32, NvStatus> {
   451	            self.0.read32(a)
   452	        }
   453	        fn write32(&mut self, a: u32, v: u32) -> Result<(), NvStatus> {
   454	            if a == NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO {
   455	                return Ok(()); // posted write lost
   456	            }
   457	            self.0.write32(a, v)
   458	        }
   459	    }
   460	    impl SequencerHost for Drop1 {
   461	        fn delay_us(&mut self, _us: u32) {}
   462	        fn store_reg(&mut self, _i: u32, _v: u32) -> Result<(), NvStatus> {
   463	            Ok(())
   464	        }
   465	        fn core_op(&mut self, _op: u32) -> Result<(), NvStatus> {
   466	            Ok(())
   467	        }
   468	    }
   469	    let mut h = Drop1(Host::new());
   470	    assert!(gb20x_write_sysmem_flush(&mut h, (0x2345_6700, 1)).is_err());
   471	}

exec
/bin/bash -lc "grep -RIn -m2 -e 'libosPrintBuf\\[' -e 'libosPrintBufSize;' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/{inc,generated} | head -35; grep -nE '475300(4|5|6)|UCODE|len' reports/blackwell-gb202-r595-attempt-3-analysis.md | tail -18" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:1705:    NvU32      libosPrintBufSize;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:1706:    NvU8       libosPrintBuf[];
21:| Status queue | 6 records: `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | same |
59:6. **The three `UCODE_LIBOS_PRINT` payloads** we receive just before INIT_DONE. We discard
101:  `UCODE_LIBOS_PRINT` payloads). Each is printed as `NVDUMP` lines.

exec
/bin/bash -lc "nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '1131,1189p'; nl -ba src/nvidia/src/gpu/gsp_boot_args.rs | sed -n '62,125p'; grep -nE '475300(50|51|52|53|54|55|56|57|58|59|5a|5b|5c|5d|5e|5f)' reports/blackwell-gb202-r595-attempt-3-serial.log | head -16" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
  1165	)
  1166	{
  1167	    RPC_PARAMS(vgpu_gsp_plugin_triggered, _v17_00);
  1168	
  1169	    if (!IS_VGPU_GSP_PLUGIN_OFFLOAD_ENABLED(pGpu))
  1170	        return NV_ERR_NOT_SUPPORTED;
  1171	
  1172	    gpuGspPluginTriggeredEvent(pGpu, rpc_params->gfid, rpc_params->notifyIndex);
  1173	    return NV_OK;
  1174	}
  1175	
  1176	static NV_STATUS
  1177	_kgspRpcGspVgpuConfig
  1178	(
  1179	    OBJGPU *pGpu,
  1180	    OBJRPC *pRpc
  1181	)
  1182	{
  1183	    RPC_PARAMS(vgpu_config_event, _v17_00);
  1184	
  1185	    NV_ASSERT_OR_RETURN(rpc_params->notifyIndex < NVA081_NOTIFIERS_MAXCOUNT,
  1186	                        NV_ERR_INVALID_ARGUMENT);
  1187	
  1188	    CliNotifyVgpuConfigEvent(pGpu, rpc_params->notifyIndex);
  1189	
    62	    libos2: bool,
    63	    libos3: bool,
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
   101	        size: 0x1000,
   102	        libos2: false,
   103	        libos3: true,
   104	    },
   105	    LogRegion {
   106	        tag: b"LOGRMON",
   107	        size: 0x1000,
   108	        libos2: false,
   109	        libos3: true,
   110	    },
   111	];
   112	
   113	/// `NV_FIRMWARE_KERNEL_LOG_MEMORY_ID`, appended after the task logs on LibOS 3.
   114	pub const KERNEL_LOG: LogRegion = LogRegion {
   115	    tag: b"LOGKRNL",
   116	    size: 0x1_0000,
   117	    libos2: false,
   118	    libos3: true,
   119	};
   120	
   121	/// Most log buffers any LibOS version registers (7 task logs + `LOGKRNL`).
   122	pub const MAX_LOG_REGIONS: usize = 8;
   123	
   124	impl LogRegion {
   125	    pub const fn used_by(&self, v: LibosVersion) -> bool {
466:[    4.474697] nvidia_rs 0000:00:03.0: bringup note 47530050 00000000
467:[    4.474698] nvidia_rs 0000:00:03.0: bringup note 47530051 00000000
468:[    4.474698] nvidia_rs 0000:00:03.0: bringup note 47530052 00000000
469:[    4.474698] nvidia_rs 0000:00:03.0: bringup note 47530053 00000000
470:[    4.474699] nvidia_rs 0000:00:03.0: bringup note 47530054 00000000
471:[    4.474699] nvidia_rs 0000:00:03.0: bringup note 47530055 00000000
472:[    4.474699] nvidia_rs 0000:00:03.0: bringup note 47530056 00000000
473:[    4.474700] nvidia_rs 0000:00:03.0: bringup note 47530057 00000000
474:[    4.474700] nvidia_rs 0000:00:03.0: bringup note 47530058 00000000
475:[    4.474701] nvidia_rs 0000:00:03.0: bringup note 47530059 00000000
476:[    4.474701] nvidia_rs 0000:00:03.0: bringup note 4753005a 00000000
477:[    4.474701] nvidia_rs 0000:00:03.0: bringup note 4753005b 00000000
478:[    4.474702] nvidia_rs 0000:00:03.0: bringup note 4753005c 00000000
479:[    4.474702] nvidia_rs 0000:00:03.0: bringup note 4753005d 00000000
480:[    4.474702] nvidia_rs 0000:00:03.0: bringup note 4753005e 00000000
481:[    4.474703] nvidia_rs 0000:00:03.0: bringup note 4753005f 00000000

exec
/bin/bash -lc "grep -RnE 'boot_gsp_rm\\(|r595_recovery_required\\(|fn .*first_open' src/nvidia/kernel | head -70; ls -l target/ext/ogkm-oracle/kernel-open/nvidia.ko 2>/dev/null; grep -nE 'rx|UCODE_LIBOS_PRINT' src/nvidia/src/gpu/gsp_rpc.rs | head -40; sh -n tools/blackwell/build_gb202_initramfs.sh && sh -n tools/blackwell/build_gb202_oracle_initramfs.sh" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/gsp_bringup.rs:1760:fn r595_recovery_required(gpu_id: u32) -> bool {
src/nvidia/kernel/gsp_bringup.rs:2706:    if r595_recovery_required(gpu_id) {
src/nvidia/kernel/gsp_bringup.rs:3212:pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
src/nvidia/kernel/gsp_bringup.rs:3254:        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
src/nvidia/kernel/adapter_start.rs:1552:fn run_first_open_stages(
src/nvidia/kernel/adapter_start.rs:1711:pub unsafe extern "C" fn nv_rs_gpu_first_open(key: *const gpu_registry::Key) -> i32 {
src/nvidia/kernel/adapter_start.rs:1731:                return crate::gsp_bringup::boot_gsp_rm(&lease, boot_id, level);
-rw-rw-r-- 1 darask darask 36776520 Dec  4 13:42 target/ext/ogkm-oracle/kernel-open/nvidia.ko
205:    pub const UCODE_LIBOS_PRINT: u32 = 0x100c;

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1748,1825p;2200,2238p;2374,2398p'; grep -RnE 'nv_rs_pci_bus_master\\(|pci_(set|clear)_master\\(' kernel-open/nvidia src/nvidia/kernel | head -95" in /mnt/6tb/nvdriver
 succeeded in 59ms:
  1748	    if R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key) {
  1749	        return;
  1750	    }
  1751	    for s in R595_RECOVERY.iter() {
  1752	        if s.compare_exchange(0, key, Ordering::AcqRel, Ordering::Acquire).is_ok() {
  1753	            return;
  1754	        }
  1755	    }
  1756	    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
  1757	}
  1758	
  1759	/// Whether `gpu_id` needs a reset before any new R595 boot.
  1760	fn r595_recovery_required(gpu_id: u32) -> bool {
  1761	    use core::sync::atomic::Ordering;
  1762	    let key = gpu_id.wrapping_add(1);
  1763	    R595_RECOVERY_OVERFLOW.load(Ordering::Acquire)
  1764	        || R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key)
  1765	        || r595_cleanup_pending(gpu_id)
  1766	}
  1767	
  1768	/// Whether `gpu_id` still has parked R595 memory (either reason). Callers hold the R595
  1769	/// boot claim.
  1770	fn r595_cleanup_pending(gpu_id: u32) -> bool {
  1771	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| p.active && p.gpu_id == gpu_id) }
  1772	}
  1773	
  1774	/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
  1775	fn r595_park_slot_free() -> bool {
  1776	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| !p.active) }
  1777	}
  1778	
  1779	/// Keeps `ws` and `dma` alive for `gpu_id`. With no free slot they are leaked on purpose
  1780	/// (still never freed under a possibly live device).
  1781	#[inline(never)]
  1782	fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
  1783	    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
  1784	    let slot = parked.iter_mut().find(|p| !p.active);
  1785	    if reset_required || slot.is_none() {
  1786	        // With no slot left nothing else would block a new boot of this GPU.
  1787	        r595_latch_recovery(gpu_id);
  1788	    }
  1789	    match slot {
  1790	        Some(slot) => {
  1791	            slot.gpu_id = gpu_id;
  1792	            slot.active = true;
  1793	            slot.reset_required = reset_required;
  1794	            slot.workspace = ws.into_raw();
  1795	            slot.dma = Some(dma);
  1796	        }
  1797	        None => {
  1798	            let _ = ws.into_raw();
  1799	            mem::forget(dma);
  1800	        }
  1801	    }
  1802	}
  1803	
  1804	/// Returns `true` if `gpu_id` (or any GPU when `gpu_id == 0`) has an active live GSP-RM RPC session.
  1805	pub fn has_active_session(gpu_id: u32) -> bool {
  1806	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_active(gpu_id) }
  1807	}
  1808	
  1809	/// Returns `true` if `gpu_id` (exact match, `0` included) has an active live GSP-RM
  1810	/// session. `nv_rs_gpu_first_open` uses it to reuse a session instead of booting GSP a
  1811	/// second time for a GPU that already owns one.
  1812	pub fn has_session_for(gpu_id: u32) -> bool {
  1813	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_session(gpu_id) }
  1814	}
  1815	
  1816	/// Returns `true` if any Turing–Blackwell GPU has an active live GSP-RM RPC session.
  1817	pub fn any_active_session() -> bool {
  1818	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).any_active() }
  1819	}
  1820	
  1821	/// Sends `UNLOADING_GUEST_DRIVER` (`0x2f`) and tears down the live GSP-RM session for `gpu_id`.
  1822	#[inline(never)]
  1823	pub fn teardown_gsp_rm(gpu_id: u32) {
  1824	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1825	    if let Some(session) = pool.by_gpu_mut(gpu_id) {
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
  2236	    }
  2237	    // Contiguous first; under DMA32 pressure fall back to single pages, as stock does.
  2238	    match DmaBuffer::allocate(dma, layout.total_bytes()) {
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
kernel-open/nvidia/pci_adapter.c:48:    pci_clear_master(p->pdev);
kernel-open/nvidia/pci_adapter.c:277:int nv_rs_pci_bus_master(struct nv_rs_pci *p, bool enable)
kernel-open/nvidia/pci_adapter.c:285:        if (enable) pci_set_master(p->pdev);
kernel-open/nvidia/pci_adapter.c:286:        else pci_clear_master(p->pdev);
kernel-open/nvidia/pci_adapter.h:27:int nv_rs_pci_bus_master(struct nv_rs_pci *pci, bool enable);
kernel-open/nvidia/pci_driver.c:194:    pci_set_master(pdev);
kernel-open/nvidia/pci_driver.c:304:        pci_set_master(pdev);
src/nvidia/kernel/pci_mock.h:88:static void pci_set_master(struct pci_dev*p){p->master=true;}
src/nvidia/kernel/pci_mock.h:89:static void pci_clear_master(struct pci_dev*p){if(!p->bme_stuck)p->master=false;}
src/nvidia/kernel/pci.rs:46:    fn nv_rs_pci_bus_master(pci: *mut c_void, enabled: bool) -> i32;
src/nvidia/kernel/pci.rs:784:        status(nv_rs_pci_bus_master(self.raw.as_ptr(), enabled))
src/nvidia/kernel/gsp_bringup.rs:2377:    fn nv_rs_pci_bus_master(pci: *mut core::ffi::c_void, enabled: bool) -> i32;
src/nvidia/kernel/gsp_bringup.rs:2382:    unsafe { nv_rs_pci_bus_master(pci, false) }
src/nvidia/kernel/gsp_bringup.rs:2780:    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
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

exec
/bin/bash -lc "grep -RiInE 'kbif(Disable|Restore).*(ExtendedTag|RelaxedOrdering|Ltr|NoSnoop)' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif | head -40" in /mnt/6tb/nvdriver
 succeeded in 0ms:
exec
/bin/bash -lc "grep -n 'ucodeprint' target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c; ls target/debug/deps | head -40; grep -n 'struct R595Host\\|impl RegisterIo for R595Host' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
1147:        NV_PRINTF(LEVEL_ERROR, "NVORACLE ucodeprint %u eng 0x%x size %u\n", nvOraclePrints,
1150:            _nvOracleDump("ucodeprint", 0, (const NvU8 *)rpc_params->libosPrintBuf,
ls: cannot access 'target/debug/deps': No such file or directory
2140:struct R595Host<'a> {
2145:impl RegisterIo for R595Host<'_> {

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/pci_driver.c | sed -n '140,215p;275,319p'; nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '34,86p;270,303p'; nl -ba src/nvidia/kernel/adapter_start.rs | sed -n '1706,1742p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   140	    u32 gpu_id = 0;
   141	    int decision;
   142	
   143	    if (!owner)
   144	        return 0;
   145	    gpu = nv_rs_gpu_owner_state(owner);
   146	    decision = nv_rs_gpu_pm_suspend_begin(gpu, action,
   147	                                          nv_rs_runtime_engines(), &gpu_id);
   148	    if (decision < 0)
   149	        return -EIO;
   150	    if (decision == 0) {
   151	        if (action == NV_RS_PM_ACTION_STANDBY)
   152	            pci_save_state(pdev);
   153	        return 0;
   154	    }
   155	
   156	    /* Notify modeset first (nv.c:4527), then quiesce runtime engines/channels. */
   157	    nv_rs_modeset_notify_suspend(gpu_id);
   158	    if (nv_rs_gpu_pm_verify_alive(gpu) == 0)
   159	        nv_rs_gpu_owner_runtime_stop(owner);
   160	    else
   161	        dev_warn(dev, "GPU appears lost during PM suspend; skipping engine teardown\n");
   162	
   163	    pci_save_state(pdev);
   164	    pci_disable_device(pdev);
   165	    pci_set_power_state(pdev, PCI_D3hot);
   166	    return 0;
   167	}
   168	
   169	static int nv_rs_pm_do_resume(struct device *dev)
   170	{
   171	    struct pci_dev *pdev = to_pci_dev(dev);
   172	    struct nv_rs_gpu_owner *owner = pci_get_drvdata(pdev);
   173	    void *gpu;
   174	    u32 flags = 0;
   175	    u32 gpu_id = 0;
   176	    int decision, error;
   177	
   178	    if (!owner)
   179	        return 0;
   180	    gpu = nv_rs_gpu_owner_state(owner);
   181	    decision = nv_rs_gpu_pm_resume_begin(gpu, &flags, &gpu_id);
   182	    if (decision < 0)
   183	        return -EIO;
   184	    if (decision == 0)
   185	        return 0;
   186	
   187	    pci_set_power_state(pdev, PCI_D0);
   188	    pci_restore_state(pdev);
   189	    error = pci_enable_device_mem(pdev);
   190	    if (error) {
   191	        dev_err(dev, "pci_enable_device_mem failed on PM resume (%d)\n", error);
   192	        return -EIO;
   193	    }
   194	    pci_set_master(pdev);
   195	
   196	    error = nv_rs_gpu_pm_verify_alive(gpu);
   197	    if (error) {
   198	        dev_err(dev, "GPU BAR0 PMC_BOOT_0 verification failed on PM resume (%d)\n", error);
   199	        return -EIO;
   200	    }
   201	    if ((flags & NV_RS_PM_RESUME_RESTART_RUNTIME) && nv_rs_runtime_engines()) {
   202	        error = nv_rs_gpu_owner_runtime_start(owner);
   203	        if (error) {
   204	            dev_err(dev, "runtime engine bring-up failed on PM resume (%d)\n", error);
   205	            return -EIO;
   206	        }
   207	    }
   208	
   209	    nv_rs_gpu_pm_resume_finish(gpu);
   210	    /* Notify modeset after GPU and runtime engines are restored (nv.c:4590). */
   211	    nv_rs_modeset_notify_resume(gpu_id);
   212	    return 0;
   213	}
   214	
   215	static int nv_rs_pmops_suspend(struct device *dev)
   275	    if (decision == 1) {
   276	        nv_rs_gpu_owner_runtime_stop(owner);
   277	        pci_save_state(pdev);
   278	        pci_disable_device(pdev);
   279	        pci_set_power_state(pdev, PCI_D3hot);
   280	    }
   281	    return 0;
   282	}
   283	
   284	static int nv_rs_pmops_runtime_resume(struct device *dev)
   285	{
   286	    struct pci_dev *pdev = to_pci_dev(dev);
   287	    struct nv_rs_gpu_owner *owner = pci_get_drvdata(pdev);
   288	    void *gpu;
   289	    u32 flags = 0;
   290	    int decision, error;
   291	
   292	    if (!owner)
   293	        return 0;
   294	    gpu = nv_rs_gpu_owner_state(owner);
   295	    decision = nv_rs_gpu_pm_runtime_resume(gpu, &flags);
   296	    if (decision < 0)
   297	        return -EIO;
   298	    if (decision == 1) {
   299	        pci_set_power_state(pdev, PCI_D0);
   300	        pci_restore_state(pdev);
   301	        error = pci_enable_device_mem(pdev);
   302	        if (error)
   303	            return -EIO;
   304	        pci_set_master(pdev);
   305	        if (nv_rs_gpu_pm_verify_alive(gpu))
   306	            return -EIO;
   307	        if ((flags & NV_RS_PM_RESUME_RESTART_RUNTIME) && nv_rs_runtime_engines()) {
   308	            if (nv_rs_gpu_owner_runtime_start(owner))
   309	                return -EIO;
   310	        }
   311	    }
   312	    return 0;
   313	}
   314	
   315	static const struct dev_pm_ops nv_rs_pm_ops = {
   316	    .suspend         = nv_rs_pmops_suspend,
   317	    .resume          = nv_rs_pmops_resume,
   318	    .freeze          = nv_rs_pmops_freeze,
   319	    .thaw            = nv_rs_pmops_thaw,
    34	    struct mutex access;
    35	    raw_spinlock_t timer_irq;
    36	    raw_spinlock_t fifo_irq;
    37	    raw_spinlock_t fifo_context_irq;
    38	    raw_spinlock_t pmu_mutex_irq;
    39	    raw_spinlock_t pmu_dmem_irq;
    40	    struct kref refs;
    41	    bool removed;
    42	    unsigned int dma_bits;
    43	    unsigned int dma_users;
    44	};
    45	static void nv_rs_pci_release(struct kref *ref)
    46	{
    47	    struct nv_rs_pci *p = container_of(ref, struct nv_rs_pci, refs);
    48	    pci_clear_master(p->pdev);
    49	    if (p->bar2) pci_iounmap(p->pdev, p->bar2);
    50	    if (p->bar1) pci_iounmap(p->pdev, p->bar1);
    51	    pci_iounmap(p->pdev, p->bar0);
    52	    pci_release_region(p->pdev, 0);
    53	    pci_disable_device(p->pdev);
    54	    pci_dev_put(p->pdev);
    55	    kfree(p);
    56	}
    57	bool nv_rs_pci_get(struct nv_rs_pci *p)
    58	{
    59	    return p && kref_get_unless_zero(&p->refs);
    60	}
    61	void nv_rs_pci_put(struct nv_rs_pci *p)
    62	{
    63	    if (p) kref_put(&p->refs, nv_rs_pci_release);
    64	}
    65	struct device *nv_rs_pci_device(struct nv_rs_pci *p)
    66	{
    67	    return p ? &p->pdev->dev : NULL;
    68	}
    69	void *nv_rs_pci_pdev(struct nv_rs_pci *p)
    70	{
    71	    return p ? (void *)p->pdev : NULL;
    72	}
    73	bool nv_rs_pci_is_removed(struct nv_rs_pci *p)
    74	{
    75	    return !p || READ_ONCE(p->removed) || pci_dev_is_disconnected(p->pdev);
    76	}
    77	int nv_rs_pci_bar0_info(struct nv_rs_pci *p,u64 *mapped,u64 *physical,u64 *bytes)
    78	{
    79	    if (!p || !mapped || !physical || !bytes) return -EINVAL;
    80	    if (nv_rs_pci_is_removed(p)) return -ENODEV;
    81	    *mapped=(u64)(unsigned long)p->bar0;
    82	    *physical=pci_resource_start(p->pdev,0);
    83	    *bytes=p->length;
    84	    return 0;
    85	}
    86	#ifndef NV_RS_PCI_HOST_FIXTURE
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
  1706	
  1707	/// # Safety
  1708	/// A published owner serializes device-node access against destruction of
  1709	/// the key storage. This entry runs in sleepable VFS context.
  1710	#[no_mangle]
  1711	pub unsafe extern "C" fn nv_rs_gpu_first_open(key: *const gpu_registry::Key) -> i32 {
  1712	    if key.is_null() || !(key as usize).is_multiple_of(core::mem::align_of::<gpu_registry::Key>()) {
  1713	        return -22;
  1714	    }
  1715	    let result: Result<(), i32> = (|| {
  1716	        let lease = gpu_registry::acquire(key.read())?;
  1717	        lease.with_open_power(|| {
  1718	            // Detect architecture from (PMC_BOOT_0, PMC_BOOT_42):
  1719	            // - Turing / Ampere / Ada / Hopper / Blackwell -> GSP-RM firmware loader & live RPC session.
  1720	            // - Maxwell (GM107-GM206) / Pascal (GP100-GP108) -> pre-GSP legacy_hal bring-up & runtime.
  1721	            // - Volta (GV100) -> existing pre-GSP faithful first-open path (100% unchanged).
  1722	            let boot = lease.boot()?;
  1723	            let boot_id = nv_rs_core::gpu::chip_arch::BootId::from_pmc_boot(boot.boot0, boot.boot42);
  1724	            if crate::gsp_bringup::is_gsp_rm_arch(&boot_id) {
  1725	                let runtime = unsafe { nv_rs_runtime_engines() };
  1726	                let level = if runtime {
  1727	                    9
  1728	                } else {
  1729	                    unsafe { nv_rs_bringup_level() }
  1730	                };
  1731	                return crate::gsp_bringup::boot_gsp_rm(&lease, boot_id, level);
  1732	            }
  1733	            if let Some(legacy_profile) =
  1734	                nv_rs_core::gpu::legacy_hal::chip::profile_for_pmc_boot(boot.boot0, boot.boot42)
  1735	            {
  1736	                let runtime = unsafe { nv_rs_runtime_engines() };
  1737	                let level = if runtime {
  1738	                    9
  1739	                } else {
  1740	                    unsafe { nv_rs_bringup_level() }
  1741	                };
  1742	                return boot_maxwell_pascal_pre_gsp(&lease, legacy_profile, level, runtime);

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2090,2172p;3210,3286p'; grep -RInE 'fn with_open_power\\(' src/nvidia/kernel; grep -nE 'fn .*log|log_regions\\(' src/nvidia/src/gpu/gsp_boot_args.rs | head -30" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2090	            return None;
  2091	        }
  2092	        let (b, o) = self.at(off)?;
  2093	        let (backing, mapping) = (b.backing, b.mapping);
  2094	        unsafe { self.dma.write_shared_word(&backing, &mapping, o as u64, v) }.ok()
  2095	    }
  2096	    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {
  2097	        if off + dst.len() > self.len {
  2098	            return None;
  2099	        }
  2100	        let mut done = 0;
  2101	        while done < dst.len() {
  2102	            let n = self.run(off + done).min(dst.len() - done);
  2103	            let (b, o) = self.at(off + done)?;
  2104	            let backing = b.backing;
  2105	            unsafe { self.dma.read_backing(&backing, o as u64, &mut dst[done..done + n]) }.ok()?;
  2106	            done += n;
  2107	        }
  2108	        Some(())
  2109	    }
  2110	    fn write(&mut self, off: usize, src: &[u8]) -> Option<()> {
  2111	        if off + src.len() > self.len {
  2112	            return None;
  2113	        }
  2114	        let mut done = 0;
  2115	        while done < src.len() {
  2116	            let n = self.run(off + done).min(src.len() - done);
  2117	            let (b, o) = self.at(off + done)?;
  2118	            let backing = b.backing;
  2119	            unsafe { self.dma.write_backing(&backing, o as u64, &src[done..done + n]) }.ok()?;
  2120	            done += n;
  2121	        }
  2122	        Some(())
  2123	    }
  2124	    fn fence(&mut self) {
  2125	        match self.buf {
  2126	            Some(b) => {
  2127	                let _ = self.dma.flush_backing(&b.backing);
  2128	            }
  2129	            // Every page: non-coherent ARM64 needs each one cleaned.
  2130	            None => {
  2131	                for b in self.pages.iter().flatten() {
  2132	                    let _ = self.dma.flush_backing(&b.backing);
  2133	                }
  2134	            }
  2135	        }
  2136	    }
  2137	}
  2138	
  2139	/// Register host for the R595 boot: no ring-copy hooks, the queues live in shared memory.
  2140	struct R595Host<'a> {
  2141	    regs: &'a mut LockedGpuRegisters,
  2142	    reg_save_area: [u32; 8],
  2143	}
  2144	
  2145	impl RegisterIo for R595Host<'_> {
  2146	    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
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
  2167	        Ok(())
  2168	    }
  2169	    fn now_us(&mut self) -> Option<u64> {
  2170	        Some(crate::clock::LinuxClock.monotonic_ns() / 1000)
  2171	    }
  2172	}
  3210	///    RM ioctls forward over the GSP command queue until teardown sends `UNLOADING_GUEST_DRIVER`.
  3211	#[inline(never)]
  3212	pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
  3213	    let family = boot_id.arch_family().ok_or(-95)?;
  3214	    if !family.uses_gsp_rm() {
  3215	        return Err(-95);
  3216	    }
  3217	    let fw_family = GspFirmwareChipFamily::from_boot_id(&boot_id);
  3218	    if fw_family == GspFirmwareChipFamily::Null {
  3219	        return Err(-95);
  3220	    }
  3221	    let pci = lease.pci_token();
  3222	    unsafe {
  3223	        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
  3224	        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
  3225	    }
  3226	    // Preserve software-only no-write gate when bringup=0.
  3227	    if level == 0 {
  3228	        return Err(-95);
  3229	    }
  3230	
  3231	    // A live session already owns this GPU's GSP, so a second open of the node must reuse
  3232	    // it. Booting again would hand GSP a second set of payload addresses, and
  3233	    // `GspSessionPool::install` would then tear down (reset included) the session it had
  3234	    // just created, publishing a session whose engine is stopped.
  3235	    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3236	        return Ok(());
  3237	    }
  3238	
  3239	    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
  3240	    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
  3241	    if gsp_abi() == GspAbiVersion::R595
  3242	        && !r595_bootstrap_available(fw_family)
  3243	    {
  3244	        note_r595_exit(pci, 0, Err(-95));
  3245	        return Err(-95);
  3246	    }
  3247	    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
  3248	    // decided before the firmware request and held until the boot returns.
  3249	    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
  3250	        let Some(claim) = R595BootClaim::take() else {
  3251	            note_r595_exit(pci, 0, Err(-16));
  3252	            return Err(-16);
  3253	        };
  3254	        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3255	            note_r595_exit(pci, 0, Err(-16));
  3256	            return Err(-16);
  3257	        }
  3258	        Some(claim)
  3259	    } else {
  3260	        None
  3261	    };
  3262	
  3263	    // Request firmware in sleepable process context before locking registers.
  3264	    let loaded = match unsafe { LoadedGspFirmware::request(pci, fw_family) } {
  3265	        Ok(fw) => {
  3266	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
  3267	            fw
  3268	        }
  3269	        Err(err) => {
  3270	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
  3271	            if gsp_abi() == GspAbiVersion::R595 {
  3272	                note_r595_exit(pci, 0, Err(err));
  3273	            }
  3274	            return Err(err);
  3275	        }
  3276	    };
  3277	
  3278	    if gsp_abi() == GspAbiVersion::R595 {
  3279	        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
  3280	    }
  3281	
  3282	    let mut ws = HeapWorkspace::allocate()?;
  3283	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  3284	    let wpr_dma = DmaBuffer::allocate(&mut dma, GSP_WPR_META_DMA_BYTES)?;
  3285	    let cmdq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
  3286	        Ok(b) => b,
140:pub fn log_regions(v: LibosVersion) -> impl Iterator<Item = &'static LogRegion> {
149:    log_regions(v).count() + 1
154:pub fn init_log_buffer(buf: &mut [u8], bus_addr: u64) -> Option<()> {
160:/// `log_pa(i)` is the bus address of the `i`-th log buffer of `log_regions(v)`.
179:    for r in log_regions(v) {
207:    fn gb202_uses_libos3_with_eight_logs() {
219:        assert!(log_regions(LibosVersion::V2).map(|r| r.tag).eq(v2));
246:    fn log_buffer_carries_its_own_address() {

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_args.rs | sed -n '147,162p'; nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/uproc/os/libos-v3.1.0/lib/liblogdecode.c | sed -n '1235,1287p'; grep -Rn 'overflow-checks' Cargo.toml src/nvidia/Cargo.toml kernel-open/ Makefile --include='*akefile*' --include='*.toml' --include='Kbuild*' 2>/dev/null | head -30; grep -n -E 'flush|475300' tools/blackwell/decode_r595_notes.py | head -35" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   147	/// Number of init arguments: the log buffers plus `RMARGS`.
   148	pub fn init_arg_count(v: LibosVersion) -> usize {
   149	    log_regions(v).count() + 1
   150	}
   151	
   152	/// Prepares a freshly allocated, zeroed log buffer the way `_setupLogBufferBaremetal`
   153	/// does: the second `u64` (after the put pointer) holds the buffer's own bus address.
   154	pub fn init_log_buffer(buf: &mut [u8], bus_addr: u64) -> Option<()> {
   155	    buf.get_mut(8..16)?.copy_from_slice(&bus_addr.to_le_bytes());
   156	    Some(())
   157	}
   158	
   159	/// Fills the 4 KiB init-argument page (`kgspSetupLibosInitArgs_IMPL`).
   160	/// `log_pa(i)` is the bus address of the `i`-th log buffer of `log_regions(v)`.
   161	/// Returns the number of entries written.
   162	pub fn write_init_args(
  1235	
  1236	        if (pLog->putIter == pLog->previousPut)
  1237	        {
  1238	            pLog->record.timeStamp = LIBOS_LOG_TIMESTAMP_END;
  1239	            return;
  1240	        }
  1241	        if (pLog->elf == NULL) // Can't decode if task ELF isn't initialized
  1242	        {
  1243	#if defined(LIBOS_LOG_OFFLINE_DECODER)
  1244	            if ((pLog->libosLogFlags & LIBOS_LOG_NVLOG_BUFFER_FLAG_MERGED_NVLOG_BUFFER) == 0)
  1245	#endif
  1246	            {
  1247	                pLog->record.timeStamp = LIBOS_LOG_TIMESTAMP_END;
  1248	                return;
  1249	            }
  1250	        }
  1251	
  1252	        // If we wrapped, adjust local copy of previousPut.
  1253	        if (previousPut + log_entries < pLog->putCopy)
  1254	            previousPut = pLog->putCopy - log_entries;
  1255	
  1256	        if (logDecode->bSynchronousBuffer)
  1257	        {
  1258	            // Fake timestamp for sync buffer, marked as different from the "end" timestamp
  1259	            pLog->record.timeStamp = LIBOS_LOG_TIMESTAMP_MAX;
  1260	        }
  1261	        else
  1262	        {
  1263	            // Check whether record goes past previous put (buffer wrapped).
  1264	            if (i < previousPut + 1)
  1265	                goto buffer_wrapped;
  1266	
  1267	            pLog->record.timeStamp = pLog->physicLogBuffer[1 + (--i % log_entries)];
  1268	        }
  1269	
  1270	        // Check whether record goes past previous put (buffer wrapped).
  1271	        if (i < previousPut + 1)
  1272	            goto buffer_wrapped;
  1273	
  1274	        pLog->record.meta = _getLoggingMetadata(logDecode, pLog, 1 + (--i % log_entries), &elfSectionName, &logEntrySize, &taskId);
  1275	
  1276	        pLog->record.log = pLog;
  1277	        pLog->record.taskId = taskId;
  1278	
  1279	        // Sanity check meta data.
  1280	        if (pLog->record.meta != NULL && 
  1281	            pLog->record.meta->argumentCount <= LIBOS_LOG_MAX_ARGS &&
  1282	            ((taskId == LIBOS_LOG_TASK_UNKNOWN) || (pLog->record.meta->argumentCount == logEntrySize - 2)))
  1283	        {
  1284	            // Found valid record
  1285	            break;
  1286	        }
  1287	
Cargo.toml:15:overflow-checks = true
49:        if k == 0x47530001:  # stages repeat legitimately; keep them in order
51:        if k == 0x47530005:  # unload status, then teardown verdict (dead000x)
55:    print("unload result / teardown verdict notes (0x47530005):",
57:    for k, label in [(0x47530002, "fw family"), (0x47530003, "fw size/err"),
58:                     (0x47530023, "guest-info version (major<<8|minor)"),
59:                     (0x47530020, "static info: FB MiB"),
60:                     (0x47530021, "static info: hInternalClient"),
61:                     (0x47530022, "POST-INIT FAILURE status (primary boot error)"),
62:                     (0x47530006, "unload state (b0 halted, b1 suspended)")]:
65:    if 0x47530007 in notes:
66:        v = notes[0x47530007]
69:        print("boot exit (0x47530007):", "success" if v == 0 else
72:        print("boot exit (0x47530007): missing (the boot never returned, or an older module)")
73:    fl = [notes.get(0x47530008 + i) for i in range(4)]
76:        print(f"FB hub sysmem flush: at admission LO {f(fl[0])} HI {f(fl[1])} (must be 0/0); "
81:                0xdead0006: "sysmem-flush registers not restored (parked)"}
85:    snap = [notes.get(0x47530030 + i) for i in range(len(SNAPSHOT))]
105:    ev = [notes.get(0x47530050 + i) for i in range(40)]
131:    diag = [notes.get(0x47530010 + i) for i in range(8)]

exec
/bin/bash -lc "ls -d target/* | head -90
grep -nE 'kbif.*(Restore|Disable)|LTR' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb202.c | head -60
grep -nE 'RUSTFLAGS|overflow-checks' kernel-open/nvidia/Kbuild* kernel-open/*akefile* kernel-open/Kbuild* 2>/dev/null | head -60" in /mnt/6tb/nvdriver
 succeeded in 0ms:
target/CACHEDIR.TAG
target/blackwell
target/build-product
target/clock-store
target/codegen
target/debug
target/device-software
target/dma-bridge
target/doc
target/ext
target/file-cleanup
target/gpu-arch-codegen
target/gpu-registry
target/native-compute
target/pci-bridge
target/pf-software
target/registry
target/rom-capture-bridge
target/software-manager
target/system-memory-bridge
target/thread-state
target/timeout-runtime
target/tmp
target/validate-logs
target/vm
target/vm-gb202
target/vm-gb202-oracle
target/vm-module
target/wpr-shadow-owner
123:kbifRestorePcieConfigRegistersFn1_GB202
188: * @brief Initialize LTR settings from config space
205:    if (pCl->getProperty(pCl, PDB_PROP_CL_UPSTREAM_LTR_SUPPORTED))
216:                                 _LTR_ENABLE, 0x1, regVal);
228:        NV_PRINTF(LEVEL_WARNING, "LTR is disabled in the hierarchy\n");
233: * @brief Get LTR enable state
237: * @param[out] pBEnable   True if LTR is enabled
261:    *pBEnable = (NvBool) FLD_TEST_DRF_NUM(_EP_PCFG_GPU, _DEVICE_CONTROL_STATUS_2, _LTR_ENABLE, 0x1, regVal);
267: * @brief Set LTR enable
271: * @param[in] bEnable    Enable/disable LTR
293:        regVal = FLD_SET_DRF_NUM(_EP_PCFG_GPU, _DEVICE_CONTROL_STATUS_2, _LTR_ENABLE, 0x1, regVal);
297:        regVal = FLD_SET_DRF(_EP_PCFG_GPU, _DEVICE_CONTROL_STATUS_2, _LTR_ENABLE, _DEFAULT, regVal);

codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| **High — H1 partially open** | If unload succeeds and the flush restore then fails, `res` is still `Ok`, so teardown skips the BME clear. `dead0006` parks the page and DMA mapping, but the function can still bus-master with an unverified flush target. | [BME condition](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3114), [restore-failure branch](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3129), [park implementation](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1782) | On `dead0006`, attempt the readback-verified BME clear. Emit `dead0004` if it fails and retain all mappings either way. |
| **Verified — H2 and admission** | Admission records `0x47530008/09` and requires `0/0` before enabling BME. The encoder rejects zero, misalignment and addresses wider than 52 bits. `flush_touched` precedes the HI-then-LO write, and the helper checks both words. Release uses the same helper for `0/0`. The ordinary Park path retains the programmed pair and page. | [Admission](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2762), [encoding and write](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:436), [touch ordering](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2818), [ordinary Park](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3144) | Keep this ordering. |
| **Medium** | Notes `0x4753000a/0b` use a second read. If the first read matches, a mismatch on the second is logged and boot continues. A second-read error silently omits both notes. | [Verification](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:458), [notes and boot decision](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2819) | Log and compare the same sampled pair. Propagate a read error before boot proceeds. |
| **Medium** | Rust requests 64 KiB of status queue and the full wrapped `LOGINIT`/`LOGRM` rings. Ring metadata at `0xfffff` reports the planned byte count and put-read status. A ring data-read failure emits `0xffffe`, but a status-queue read failure silently truncates the capture. | [Queue bound](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2508), [ring metadata and error marker](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2556), [silent queue exit](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2583) | Emit `statq 0xffffe` with the first unread offset so a missing tail is distinguishable from zeros. |
| **Medium** | Oracle v2 logs every `UCODE_LIBOS_PRINT` event at receipt. It dumps payload bytes only for the first eight events, up to 2 KiB each. | [Receive hook and both limits](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:19) | Capture each payload through its validated received length, or explicitly record truncation and captured length. |
| **Verified — PCIe capture** | Both guests dump config space after the open and close. The dumps support a post-close Device Control/LTR comparison. The pre-COT values remain unmeasured. | [Rust guest](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:54), [oracle guest](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_oracle_initramfs.sh:75) | Use these dumps for the post-close comparison only. |

**NO-GO for preparing the gate-on attempt 4 build.**
tokens used
60,652
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| **High — H1 partially open** | If unload succeeds and the flush restore then fails, `res` is still `Ok`, so teardown skips the BME clear. `dead0006` parks the page and DMA mapping, but the function can still bus-master with an unverified flush target. | [BME condition](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3114), [restore-failure branch](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3129), [park implementation](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1782) | On `dead0006`, attempt the readback-verified BME clear. Emit `dead0004` if it fails and retain all mappings either way. |
| **Verified — H2 and admission** | Admission records `0x47530008/09` and requires `0/0` before enabling BME. The encoder rejects zero, misalignment and addresses wider than 52 bits. `flush_touched` precedes the HI-then-LO write, and the helper checks both words. Release uses the same helper for `0/0`. The ordinary Park path retains the programmed pair and page. | [Admission](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2762), [encoding and write](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:436), [touch ordering](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2818), [ordinary Park](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3144) | Keep this ordering. |
| **Medium** | Notes `0x4753000a/0b` use a second read. If the first read matches, a mismatch on the second is logged and boot continues. A second-read error silently omits both notes. | [Verification](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:458), [notes and boot decision](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2819) | Log and compare the same sampled pair. Propagate a read error before boot proceeds. |
| **Medium** | Rust requests 64 KiB of status queue and the full wrapped `LOGINIT`/`LOGRM` rings. Ring metadata at `0xfffff` reports the planned byte count and put-read status. A ring data-read failure emits `0xffffe`, but a status-queue read failure silently truncates the capture. | [Queue bound](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2508), [ring metadata and error marker](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2556), [silent queue exit](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2583) | Emit `statq 0xffffe` with the first unread offset so a missing tail is distinguishable from zeros. |
| **Medium** | Oracle v2 logs every `UCODE_LIBOS_PRINT` event at receipt. It dumps payload bytes only for the first eight events, up to 2 KiB each. | [Receive hook and both limits](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:19) | Capture each payload through its validated received length, or explicitly record truncation and captured length. |
| **Verified — PCIe capture** | Both guests dump config space after the open and close. The dumps support a post-close Device Control/LTR comparison. The pre-COT values remain unmeasured. | [Rust guest](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_initramfs.sh:54), [oracle guest](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_oracle_initramfs.sh:75) | Use these dumps for the post-close comparison only. |

**NO-GO for preparing the gate-on attempt 4 build.**

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1770,1810p;2490,2615p;2804,2852p;3075,3195p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1770	fn r595_cleanup_pending(gpu_id: u32) -> bool {
  1771	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| p.active && p.gpu_id == gpu_id) }
  1772	}
  1773	
  1774	/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
  1775	fn r595_park_slot_free() -> bool {
  1776	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| !p.active) }
  1777	}
  1778	
  1779	/// Keeps `ws` and `dma` alive for `gpu_id`. With no free slot they are leaked on purpose
  1780	/// (still never freed under a possibly live device).
  1781	#[inline(never)]
  1782	fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
  1783	    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
  1784	    let slot = parked.iter_mut().find(|p| !p.active);
  1785	    if reset_required || slot.is_none() {
  1786	        // With no slot left nothing else would block a new boot of this GPU.
  1787	        r595_latch_recovery(gpu_id);
  1788	    }
  1789	    match slot {
  1790	        Some(slot) => {
  1791	            slot.gpu_id = gpu_id;
  1792	            slot.active = true;
  1793	            slot.reset_required = reset_required;
  1794	            slot.workspace = ws.into_raw();
  1795	            slot.dma = Some(dma);
  1796	        }
  1797	        None => {
  1798	            let _ = ws.into_raw();
  1799	            mem::forget(dma);
  1800	        }
  1801	    }
  1802	}
  1803	
  1804	/// Returns `true` if `gpu_id` (or any GPU when `gpu_id == 0`) has an active live GSP-RM RPC session.
  1805	pub fn has_active_session(gpu_id: u32) -> bool {
  1806	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_active(gpu_id) }
  1807	}
  1808	
  1809	/// Returns `true` if `gpu_id` (exact match, `0` included) has an active live GSP-RM
  1810	/// session. `nv_rs_gpu_first_open` uses it to reuse a session instead of booting GSP a
  2490	    let words = nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(
  2491	        host,
  2492	        step,
  2493	        status,
  2494	        elem,
  2495	        q,
  2496	        gsp_regs_accessible,
  2497	    );
  2498	    for (i, v) in words.iter().enumerate().skip(2) {
  2499	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
  2500	    }
  2501	}
  2502	
  2503	const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
  2504	
  2505	/// Largest prefix of one buffer dumped on an R595 failure (LibOS log rings, status queue).
  2506	const R595_DUMP_MAX: usize = 0x2000;
  2507	/// Status-queue prefix dumped on an R595 failure: its header page and the records after it.
  2508	const R595_STATQ_DUMP: usize = 0x1_0000;
  2509	
  2510	/// Prints `bytes` as `NVDUMP <tag> <offset> <hex>` lines, skipping all-zero lines (the
  2511	/// decoder treats missing lines as zero).
  2512	fn dump_r595_bytes(pci: *mut c_void, tag: &[u8], base: usize, bytes: &[u8]) {
  2513	    for (i, line) in bytes.chunks(32).enumerate() {
  2514	        if line.iter().all(|&b| b == 0) {
  2515	            continue;
  2516	        }
  2517	        // No memcpy/memset in the module (GOT audit): a byte loop over a zeroed line.
  2518	        let mut l = [0u8; 32];
  2519	        let mut j = 0usize;
  2520	        while j < 32 {
  2521	            l[j] = core::hint::black_box(if j < line.len() { line[j] } else { 0 });
  2522	            j += 1;
  2523	        }
  2524	        unsafe { nv_rs_bringup_dump(pci, tag.as_ptr(), tag.len() as u32, (base + 32 * i) as u32, l.as_ptr()) };
  2525	    }
  2526	}
  2527	
  2528	/// Paired-capture evidence for an R595 boot that GSP-RM answered (Codex r27 R6, attempt-3
  2529	/// analysis): what GSP-RM read from memory (RMARGS, the LibOS init args, the FMC boot
  2530	/// params), the used part of its LibOS log rings, and the start of the status queue (the
  2531	/// `UCODE_LIBOS_PRINT` payloads). Read-only; nothing here touches GPU registers.
  2532	#[inline(never)]
  2533	fn dump_r595_failure_memory(
  2534	    pci: *mut c_void,
  2535	    mem: &mut DmaQueueMem<'_>,
  2536	    logs: &[Option<DmaBuffer>],
  2537	    log_tags: &[&[u8]],
  2538	    rmargs: &[u8],
  2539	    libos: &[u8],
  2540	    fmc_params: &[u8],
  2541	    statq_offset: usize,
  2542	) {
  2543	    dump_r595_bytes(pci, b"rmargs", 0, rmargs);
  2544	    dump_r595_bytes(pci, b"libos", 0, &libos[..libos.len().min(0x400)]);
  2545	    dump_r595_bytes(pci, b"fmcparams", 0, fmc_params);
  2546	    let mut line = [0u8; 32];
  2547	    for (b, tag) in logs.iter().zip(log_tags.iter()) {
  2548	        let Some(b) = b.as_ref() else { continue };
  2549	        let cap = b.backing.bytes as usize;
  2550	        // LIBOS_LOG ring: qword 0 is the monotonic `put` (qwords written after the header).
  2551	        let mut put = [0u8; 8];
  2552	        let ok = unsafe { mem.dma.read_backing(&b.backing, 0, &mut put) }.is_ok();
  2553	        let put = u64::from_le_bytes(put);
  2554	        // GSP-RM's init rings are dumped whole once they wrapped (stock's decoder walks
  2555	        // back from `put` modulo the capacity); the others, and unwrapped rings, up to `put`.
  2556	        let whole = *tag == b"LOGINIT" || *tag == b"LOGRM";
  2557	        let wanted = (put.saturating_add(2) * 8) as usize;
  2558	        let limit = if whole { cap } else { R595_DUMP_MAX.min(cap) };
  2559	        let used = if ok { wanted.min(limit) } else { 0 };
  2560	        // Meta line at the reserved offset 0xfffff: put, capacity, bytes dumped, read status
  2561	        // (1 = put readable).
  2562	        let mut meta = [0u8; 32];
  2563	        wr_u64_le(&mut meta, 0, put);
  2564	        wr_u64_le(&mut meta, 8, cap as u64);
  2565	        wr_u64_le(&mut meta, 16, used as u64);
  2566	        wr_u64_le(&mut meta, 24, ok as u64);
  2567	        unsafe { nv_rs_bringup_dump(pci, tag.as_ptr(), tag.len() as u32, 0xfffff, meta.as_ptr()) };
  2568	        let mut off = 0usize;
  2569	        while off < used {
  2570	            if unsafe { mem.dma.read_backing(&b.backing, off as u64, &mut line) }.is_err() {
  2571	                // A failed read must not look like zeros.
  2572	                let mut bad = [0xeeu8; 32];
  2573	                wr_u64_le(&mut bad, 0, off as u64);
  2574	                unsafe { nv_rs_bringup_dump(pci, tag.as_ptr(), tag.len() as u32, 0xffffe, bad.as_ptr()) };
  2575	                break;
  2576	            }
  2577	            dump_r595_bytes(pci, tag, off, &line);
  2578	            off += 32;
  2579	        }
  2580	    }
  2581	    // Header page plus the records GSP-RM sent (attempts 2/3: six, each at least 4 KiB).
  2582	    let mut off = 0usize;
  2583	    while off < R595_STATQ_DUMP {
  2584	        if mem.read(statq_offset + off, &mut line).is_none() {
  2585	            // A missing tail must not look like zeros: mark the first unread offset.
  2586	            let mut bad = [0xeeu8; 32];
  2587	            wr_u64_le(&mut bad, 0, off as u64);
  2588	            unsafe { nv_rs_bringup_dump(pci, b"statq".as_ptr(), 5, 0xffffe, bad.as_ptr()) };
  2589	            break;
  2590	        }
  2591	        dump_r595_bytes(pci, b"statq", off, &line);
  2592	        off += 32;
  2593	    }
  2594	}
  2595	
  2596	/// FSP start memory (`kgspPrepareForBootstrap_GH100`): the GSP-FMC image (mapped and
  2597	/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
  2598	/// page. No sysmem FRTS: `PF_KERNEL_ONLY` disables it. The params page points pointing at the WPR meta
  2599	/// (cached sysmem → coherent target) and the LibOS init args (uncached → non-coherent),
  2600	/// as `_kgspMemdescToDmaTarget` maps them. `regkeys` is 0: no CC, no NVLink encryption.
  2601	#[inline(never)]
  2602	fn prepare_r595_fsp_dma(
  2603	    ws: &mut GspWorkspace,
  2604	    dma: &mut LinuxDma,
  2605	    fw_family: GspFirmwareChipFamily,
  2606	) -> Result<(), i32> {
  2607	    use nv_rs_core::gpu::gsp_fsp::{GspDmaTarget, GspFmcBootParams};
  2608	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2609	    let image_alloc = (fmc.image.len() as u64).next_multiple_of(0x1000);
  2610	    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
  2611	    ws.r595_fmc_params = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2612	    let img = ws.r595_fmc_image.as_ref().ok_or(-12)?;
  2613	    unsafe { dma.write_backing(&img.backing, 0, fmc.image) }.map_err(|e| e.0)?;
  2614	    dma.flush_backing(&img.backing).map_err(|e| e.0)?;
  2615	    let wpr = ws.r595_wpr.as_ref().ok_or(-12)?.mapping.address;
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
  3173	/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
  3174	/// at boot entry under the R595 boot claim.
  3175	#[inline(never)]
  3176	fn install_r595_session(
  3177	    gpu_id: u32,
  3178	    pci: *mut c_void,
  3179	    family: ArchFamily,
  3180	    ws: HeapWorkspace,
  3181	    dma: LinuxDma,
  3182	    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
  3183	    clock_boost: bool,
  3184	) {
  3185	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  3186	    let Some(slot) = pool.sessions.iter_mut().find(|s| !s.active) else {
  3187	        // Unreachable: checked at entry. Never free memory a running GSP addresses.
  3188	        park_r595(gpu_id, ws, dma, true);
  3189	        return;
  3190	    };
  3191	    slot.active = true;
  3192	    slot.gpu_id = gpu_id;
  3193	    slot.pci = pci;
  3194	    slot.family = family;
  3195	    slot.engine = GspRpcEngine::new(RingIndices::new(GSP_RING_PAGES), GSP_RPC_POLL_ITERS);

exec
/bin/bash -lc "grep -nE 'nv_rs_bringup_dump|statq|bus_master_off' kernel-open/nvidia/{gpu_owner,pci_adapter}.c" in /mnt/6tb/nvdriver
 succeeded in 0ms:
kernel-open/nvidia/gpu_owner.c:397:void nv_rs_bringup_dump(struct nv_rs_pci *pci, const char *tag, u32 tag_len, u32 offset,

exec
/bin/bash -lc 'nl -ba reports/blackwell-gb202-oracle-patch.diff | head -100' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c
     2	--- /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c	2026-12-02 10:56:46.108273755 +0900
     3	+++ src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c	2026-12-04 13:45:02.971534897 +0900
     4	@@ -1129,6 +1129,8 @@
     5	 }
     6	 
     7	 
     8	+static void _nvOracleDump(const char *tag, NvU64 id8, const NvU8 *p, NvU32 len);
     9	+
    10	 static NV_STATUS
    11	 _kgspRpcUcodeLibosPrint
    12	 (
    13	@@ -1138,6 +1140,18 @@
    14	 {
    15	     RPC_PARAMS(ucode_libos_print, _v1E_08);
    16	 
    17	+    // NVORACLE: each UCODE_LIBOS_PRINT as received, for the paired comparison.
    18	+    {
    19	+        static NvU32 nvOraclePrints = 0;
    20	+        NvU32 n = rpc_params->libosPrintBufSize;
    21	+        NvU32 captured = (nvOraclePrints < 8) ? (n > 0x800 ? 0x800 : n) : 0;
    22	+        NV_PRINTF(LEVEL_ERROR, "NVORACLE ucodeprint %u eng 0x%x size %u captured %u\n",
    23	+                  nvOraclePrints, rpc_params->ucodeEngDesc, n, captured);
    24	+        if (captured != 0)
    25	+            _nvOracleDump("ucodeprint", 0, (const NvU8 *)rpc_params->libosPrintBuf, captured);
    26	+        nvOraclePrints++;
    27	+    }
    28	+
    29	     // Check ucodes registered with the libos print mechanism
    30	     switch (rpc_params->ucodeEngDesc)
    31	     {
    32	@@ -4726,6 +4740,24 @@
    33	     // Populate WPR meta structure (requires knowing FB size on dGPU, which depends on GFW_BOOT)
    34	     NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, kgspPopulateWprMeta_HAL(pGpu, pKernelGsp, pGspFw));
    35	 
    36	+    // NVORACLE: the populated GspFwWprMeta (256 bytes). Diagnostic build only.
    37	+    {
    38	+        const NvU8 *pM = (const NvU8 *)pKernelGsp->pWprMeta;
    39	+        NvU32 off, j;
    40	+        for (off = 0; off < 256; off += 32)
    41	+        {
    42	+            char line[65];
    43	+            for (j = 0; j < 32; j++)
    44	+            {
    45	+                static const char hx[] = "0123456789abcdef";
    46	+                line[2 * j] = hx[pM[off + j] >> 4];
    47	+                line[2 * j + 1] = hx[pM[off + j] & 15];
    48	+            }
    49	+            line[64] = 0;
    50	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE wpr %03x %s\n", off, line);
    51	+        }
    52	+    }
    53	+
    54	     {
    55	         // If the new FB layout requires a scrubber ucode to scrub additional space, prepare it now
    56	         NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, _kgspPrepareScrubberImageIfNeeded(pGpu, pKernelGsp));
    57	@@ -6084,6 +6116,32 @@
    58	 /*!
    59	  * Wait for GSP-RM initialization to complete.
    60	  */
    61	+// NVORACLE: "NVORACLE dump <tag> <off> <64 hex>", all-zero lines skipped.
    62	+static void _nvOracleDump(const char *tag, NvU64 id8, const NvU8 *p, NvU32 len)
    63	+{
    64	+    NvU32 off, j;
    65	+    if (p == NULL)
    66	+        return;
    67	+    for (off = 0; off < len; off += 32)
    68	+    {
    69	+        static const char hx[] = "0123456789abcdef";
    70	+        char line[65];
    71	+        NvBool nz = NV_FALSE;
    72	+        for (j = 0; j < 32; j++)
    73	+        {
    74	+            NvU8 b = (off + j < len) ? p[off + j] : 0;
    75	+            nz |= (b != 0);
    76	+            line[2 * j] = hx[b >> 4];
    77	+            line[2 * j + 1] = hx[b & 15];
    78	+        }
    79	+        line[64] = 0;
    80	+        if (nz && id8 != 0)
    81	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE dump log.%llx %05x %s\n", id8, off, line);
    82	+        else if (nz)
    83	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE dump %s %05x %s\n", tag, off, line);
    84	+    }
    85	+}
    86	+
    87	 NV_STATUS
    88	 kgspWaitForRmInitDone_IMPL
    89	 (
    90	@@ -6109,6 +6167,35 @@
    91	     // Now check if RPC really succeeded (NV_VGPU_MSG_RESULT_* are defined to
    92	     // equivalent NV_STATUS codes in RM).
    93	     //
    94	+    // NVORACLE: the INIT_DONE verdict GSP-RM gave stock. Diagnostic build only.
    95	+    NV_PRINTF(LEVEL_ERROR, "NVORACLE initdone result 0x%x private 0x%x\n",
    96	+              RPC_HDR->rpc_result, RPC_HDR->rpc_result_private);
    97	+    // NVORACLE v2: what GSP-RM read from memory and logged during init, for the paired
    98	+    // comparison with nvidia-driver-rs (attempt-3 analysis). Zero lines are skipped.
    99	+    {
   100	+        NvU32 i;

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '418,475p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   418	}
   419	/// `NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO/HI` (`gb10b/dev_fbhub.h`, the header
   420	/// `kmemsysProgramSysmemFlushBuffer_GB10B` uses and GB202 binds). LO holds address bits
   421	/// 31:8 in place (`_LO_ADR_MASK` 0xffffff00, 256-byte alignment), HI bits 51:32.
   422	pub const NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_LO: u32 = 0x008a_1d58;
   423	pub const NV_PFB_FBHUB0_PCIE_FLUSH_SYSMEM_ADDR_HI: u32 = 0x008a_1d5c;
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
   462	#[cfg(test)]
   463	mod tests;

exec
/bin/bash -lc 'git apply --stat < reports/blackwell-gb202-oracle-patch.diff' in /mnt/6tb/nvdriver
 succeeded in 0ms:
 nvidia/src/kernel/gpu/gsp/kernel_gsp.c        |   87 +++++++++++++++++++++++++
 nvidia/src/kernel/gpu/gsp/message_queue_cpu.c |   28 ++++++++
 2 files changed, 115 insertions(+)

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '389,425p'" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "grep -nE 'fn status_errno|impl .*SequencerHost for R595Host|fn read32|const NOTE_R595_FLUSH|fn read\\(&' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
   413	                 records, bytes);
   414	}
   415	/* Process context. The loader owns the buffer until the matching release. */
   416	int nv_rs_firmware_request(struct nv_rs_pci *pci, const char *name, const u8 **data,
   417	                           size_t *size, void **handle)
   418	{
   419	    const struct firmware *firmware;
   420	    int error;
   421	    if (!pci || !name || !data || !size || !handle)
   422	        return -EINVAL;
   423	    might_sleep();
   424	    error = request_firmware(&firmware, name, nv_rs_pci_device(pci));
   425	    if (error)

 succeeded in 0ms:
709:    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
789:    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
2030:fn status_errno(status: NvStatus) -> i32 {
2096:    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {
2146:    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
2154:impl SequencerHost for R595Host<'_> {
2687:const NOTE_R595_FLUSH: u32 = 0x4753_0008;
3546:        fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {

exec
/bin/bash -lc "grep -R -nE 'fn lock_register_io|int nv_rs_bus_master_off\\(' src/nvidia/kernel kernel-open/nvidia | head -45" in /mnt/6tb/nvdriver
 succeeded in 56ms:
src/nvidia/kernel/gpu.rs:507:    pub unsafe fn lock_register_io(&self) -> Result<LockedGpuRegisters, i32> {

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gpu.rs | sed -n '502,525p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   502	    /// register_io. The mutex serializes this owner's operations only; it is
   503	    /// not the original RM global/multi-GPU lock hierarchy or a readiness token.
   504	    /// Must run in sleepable context, with no spinlock or RCU read-side section.
   505	    /// Drop must occur on the acquiring task. Registry/operation/PCI lock order
   506	    /// must be consistent; do not acquire a removal-held registry lock inside.
   507	    pub unsafe fn lock_register_io(&self) -> Result<LockedGpuRegisters, i32> {
   508	        let registers = self.register_io()?;
   509	        let cleanup = (*registers.gpu.raw.as_ptr()).cleanup.ok_or(-95)?;
   510	        let operation = cleanup.operation.ok_or(-95)?;
   511	        let status = (operation.lock)(cleanup.owner);
   512	        if status != 0 {
   513	            return Err(status);
   514	        }
   515	        // Acquisition may have slept while removal marked GPU removed.
   516	        if registers.gpu.removed() {
   517	            (operation.unlock)(cleanup.owner);
   518	            return Err(-19);
   519	        }
   520	        Ok(LockedGpuRegisters {
   521	            registers,
   522	            owner: cleanup.owner,
   523	            unlock: operation.unlock,
   524	        })
   525	    }

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2028,2047p;2090,2115p;2140,2165p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2028	}
  2029	
  2030	fn status_errno(status: NvStatus) -> i32 {
  2031	    match status {
  2032	        NvStatus::OK => 0,
  2033	        NvStatus::NOT_SUPPORTED => -95,
  2034	        NvStatus::INVALID_ARGUMENT => -22,
  2035	        NvStatus(0x65) => -110, // ETIMEDOUT
  2036	        _ => -5,
  2037	    }
  2038	}
  2039	
  2040	/// Returns `true` when `boot_id` identifies a Turing–Blackwell GSP-RM architecture.
  2041	pub const fn is_gsp_rm_arch(boot_id: &BootId) -> bool {
  2042	    match boot_id.arch_family() {
  2043	        Some(family) => family.uses_gsp_rm(),
  2044	        None => false,
  2045	    }
  2046	}
  2047	
  2090	            return None;
  2091	        }
  2092	        let (b, o) = self.at(off)?;
  2093	        let (backing, mapping) = (b.backing, b.mapping);
  2094	        unsafe { self.dma.write_shared_word(&backing, &mapping, o as u64, v) }.ok()
  2095	    }
  2096	    fn read(&mut self, off: usize, dst: &mut [u8]) -> Option<()> {
  2097	        if off + dst.len() > self.len {
  2098	            return None;
  2099	        }
  2100	        let mut done = 0;
  2101	        while done < dst.len() {
  2102	            let n = self.run(off + done).min(dst.len() - done);
  2103	            let (b, o) = self.at(off + done)?;
  2104	            let backing = b.backing;
  2105	            unsafe { self.dma.read_backing(&backing, o as u64, &mut dst[done..done + n]) }.ok()?;
  2106	            done += n;
  2107	        }
  2108	        Some(())
  2109	    }
  2110	    fn write(&mut self, off: usize, src: &[u8]) -> Option<()> {
  2111	        if off + src.len() > self.len {
  2112	            return None;
  2113	        }
  2114	        let mut done = 0;
  2115	        while done < src.len() {
  2140	struct R595Host<'a> {
  2141	    regs: &'a mut LockedGpuRegisters,
  2142	    reg_save_area: [u32; 8],
  2143	}
  2144	
  2145	impl RegisterIo for R595Host<'_> {
  2146	    fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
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

exec
/bin/bash -lc 'ls -d /home/darask/src/open-gpu-kernel-modules-595.99.02; head -1 reports/blackwell-gb202-oracle-patch.diff' in /mnt/6tb/nvdriver
 succeeded in 0ms:
/home/darask/src/open-gpu-kernel-modules-595.99.02
diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c

exec
/bin/bash -lc 'git -C /home/darask/src/open-gpu-kernel-modules-595.99.02 apply --check -p0 /mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff' in /mnt/6tb/nvdriver
 succeeded in 0ms:
codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High · closed | On a restore error or nonzero readback, Release records `dead0006`, attempts `nv_rs_bus_master_off`, and records `dead0004` if that fails. Either way it parks with recovery latched. It returns the original boot/unload errno, or `-EIO` if restore was the first failure. | [gsp_bringup.rs:3129](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3129), [gsp_bringup.rs:1785](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1785) | None |
| Medium · closed | The helper returns one `(LO, HI)` sample. Boot logs that pair in `0x4753000a/0b`, returns `-EIO` on mismatch, and propagates read errors through `status_errno`. | [gsp_boot_gb20x.rs:427](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:427), [gsp_boot_gb20x.rs:457](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:457), [gsp_bringup.rs:2824](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2824) | None |
| Medium · closed | The first failed status-queue read emits `NVDUMP statq ffffe` with the queue-relative byte offset in the first eight payload bytes, little-endian, then stops. | [gsp_bringup.rs:2584](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2584), [gpu_owner.c:400](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:400) | None |
| Medium · closed | Every `UCODE_LIBOS_PRINT` logs `captured N`. The first eight report up to 2 KiB each. Later events report `captured 0`. | [blackwell-gb202-oracle-patch.diff:19](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:19) | None |

**GO for preparing the gate-on attempt 4 build.**
tokens used
26,369
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High · closed | On a restore error or nonzero readback, Release records `dead0006`, attempts `nv_rs_bus_master_off`, and records `dead0004` if that fails. Either way it parks with recovery latched. It returns the original boot/unload errno, or `-EIO` if restore was the first failure. | [gsp_bringup.rs:3129](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3129), [gsp_bringup.rs:1785](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1785) | None |
| Medium · closed | The helper returns one `(LO, HI)` sample. Boot logs that pair in `0x4753000a/0b`, returns `-EIO` on mismatch, and propagates read errors through `status_errno`. | [gsp_boot_gb20x.rs:427](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:427), [gsp_boot_gb20x.rs:457](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_gb20x.rs:457), [gsp_bringup.rs:2824](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2824) | None |
| Medium · closed | The first failed status-queue read emits `NVDUMP statq ffffe` with the queue-relative byte offset in the first eight payload bytes, little-endian, then stops. | [gsp_bringup.rs:2584](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2584), [gpu_owner.c:400](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:400) | None |
| Medium · closed | Every `UCODE_LIBOS_PRINT` logs `captured N`. The first eight report up to 2 KiB each. Later events report `captured 0`. | [blackwell-gb202-oracle-patch.diff:19](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:19) | None |

**GO for preparing the gate-on attempt 4 build.**
