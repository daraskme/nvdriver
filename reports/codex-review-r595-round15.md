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
session id: 01a23e9f-66f0-7ff1-bd5f-b7964d07e4d0
--------
user
Adversarial review, round 15, narrow. Review only these new changes, against stock 595.99.02 (/home/darask/src/open-gpu-kernel-modules-595.99.02) and kernel-module safety: (1) gsp_fsp.rs last_response_fields and its use in src/nvidia/kernel/gsp_bringup.rs note_r595_failure (notes after the 25-word snapshot, read via &*bootstrap.pkt) - is the packed NVDM_PAYLOAD_COMMAND_RESPONSE offset right (MCTP 7 bytes?), and is the buffer really the COT response at that point? (2) gsp_boot_r595.rs note_boot_event / diag layout capturing the first OS_ERROR_LOG (rpc_os_error_log_v17_00 offsets: exceptType 0, preemptiveRemovalPreviousXid 4, errString 16) into GspRpcQueue::rpc_diag[20], emitted as notes 0x47530050..63. (3) Boot-path unload: new NOTE_GSP_UNLOAD status + NOTE_GSP_UNLOAD_STATE (0x47530006) notes, and post-init error now taking precedence over the unload error (stock kgspInitRm ordering). (4) tools/blackwell/decode_r595_notes.py correctness vs the note layout (function IDs, indices). Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix.
codex
I’ll trace the four changes through the Rust code and the local 595.99.02 sources, including who last wrote the packet buffer and how the decoder indexes each note.
exec
/bin/bash -lc "rg -n 'last_response_fields|note_r595_failure|note_boot_event|rpc_diag|NOTE_GSP_UNLOAD|475300[056]|post_init' src tools/blackwell/decode_r595_notes.py" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "rg -n 'NVDM_PAYLOAD_COMMAND_RESPONSE|rpc_os_error_log_v17_00|kgspInitRm_IMPL|kgspInitRm\\(' /home/darask/src/open-gpu-kernel-modules-595.99.02 | head -130" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/bin/bash: line 1: rg: command not found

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
?? reports/codex-review-r595-round15.md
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
/bin/bash -lc 'nl -ba tools/blackwell/decode_r595_notes.py' in /mnt/6tb/nvdriver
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
    32	         0x1029: "PMU_HALTED", 0x41: "GET_GSP_STATIC_INFO", 0x48: "GSP_SET_SYSTEM_INFO",
    33	         0x49: "SET_REGISTRY", 0x47: "CONTINUATION_RECORD"}
    34	
    35	
    36	def main(path: str) -> int:
    37	    notes: dict[int, int] = {}
    38	    order: list[int] = []
    39	    unload: list[int] = []
    40	    for m in re.finditer(r"bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})", open(path, errors="replace").read()):
    41	        k, v = int(m.group(1), 16), int(m.group(2), 16)
    42	        if k == 0x47530001:  # stages repeat legitimately; keep them in order
    43	            order.append(v)
    44	        if k == 0x47530005:  # unload status, then teardown verdict (dead000x)
    45	            unload.append(v)
    46	        notes.setdefault(k, v)
    47	    print("stages:", order)
    48	    print("unload/teardown notes:", " ".join(f"0x{v:08x}" for v in unload))
    49	    for k, label in [(0x47530002, "fw family"), (0x47530003, "fw size/err"),
    50	                     (0x47530006, "unload state (b0 halted, b1 suspended)")]:
    51	        if k in notes:
    52	            print(f"{label}: 0x{notes[k]:08x}")
    53	    snap = [notes.get(0x47530030 + i) for i in range(len(SNAPSHOT))]
    54	    if snap[0] is not None:
    55	        print("-- R595 failure snapshot --")
    56	        for name, v in zip(SNAPSHOT, snap):
    57	            if v is None:
    58	                continue
    59	            extra = ""
    60	            if name == "step":
    61	                extra = STEPS.get(v, "?")
    62	            elif name in ("rpc.function",) or name.startswith("rx_hist"):
    63	                extra = FUNCS.get(v, "")
    64	            elif name == "last_rx_reject" and v:
    65	                extra = f"{REJECT.get(v >> 24, '?')}, elemCount {(v >> 16) & 0xff}, seq {v & 0xffff}"
    66	            elif name == "load_exec" and v:
    67	                extra = f"{v >> 16} request(s), last {FUNCS.get(v & 0xffff, hex(v & 0xffff))}"
    68	            print(f"  {name:22} 0x{v:08x} {extra}")
    69	    ev = [notes.get(0x47530050 + i, 0) for i in range(20)]
    70	    if any(ev):
    71	        print("-- boot events --")
    72	        print(f"  OS_ERROR_LOG count {ev[1]}, exceptType/Xid {ev[2]}, prev Xid {ev[3]}")
    73	        text = b"".join(w.to_bytes(4, "little") for w in ev[4:20]).split(b"\0")[0]
    74	        print(f"  first error text: {text.decode(errors='replace')!r}")
    75	    diag = [notes.get(0x47530010 + i) for i in range(8)]
    76	    if diag[0] is not None:
    77	        print("-- GB20x FSP diag --", " ".join(f"{d:08x}" for d in diag if d is not None))
    78	    return 0
    79	
    80	
    81	if __name__ == "__main__":
    82	    sys.exit(main(sys.argv[1]))

exec
/bin/bash -lc "grep -RnE 'last_response_fields|note_r595_failure|note_boot_event|rpc_diag|NOTE_GSP_UNLOAD|475300[056]|post_init' src/nvidia tools/blackwell/decode_r595_notes.py" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/pci.rs:10:        pmu_deferred, pmu_dmem, pmu_init, pmu_irq, pmu_post_init, pmu_queue, pmu_reply,
src/nvidia/kernel/pci.rs:116:    boot: pmu_post_init::Boot,
src/nvidia/kernel/pci.rs:126:    pub(crate) fn boot_phase(&self) -> pmu_post_init::Phase {
src/nvidia/kernel/pci.rs:153:    pub(crate) post_init: &'a mut dyn pmu_post_init::Services,
src/nvidia/kernel/pci.rs:154:    pub(crate) power_route: pmu_post_init::PowerReady,
src/nvidia/kernel/pci.rs:304:fn command_state(boot: &mut pmu_post_init::Boot) -> Result<&mut pmu_init::Init, NvStatus> {
src/nvidia/kernel/pci.rs:310:        if let pmu_post_init::Phase::Failed(status) = self.poll.mailbox.boot_phase() {
src/nvidia/kernel/pci.rs:344:    boot: &'a mut pmu_post_init::Boot,
src/nvidia/kernel/pci.rs:346:    post_init: &'a mut dyn pmu_post_init::Services,
src/nvidia/kernel/pci.rs:347:    power_route: pmu_post_init::PowerReady,
src/nvidia/kernel/pci.rs:422:            .accept(init, self.power_route, self.post_init)
src/nvidia/kernel/pci.rs:516:            post_init: poll.post_init,
src/nvidia/kernel/gsp_bringup.rs:81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
src/nvidia/kernel/gsp_bringup.rs:83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
src/nvidia/kernel/gsp_bringup.rs:1447:        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
src/nvidia/kernel/gsp_bringup.rs:1457:                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
src/nvidia/kernel/gsp_bringup.rs:1459:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
src/nvidia/kernel/gsp_bringup.rs:1507:            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
src/nvidia/kernel/gsp_bringup.rs:2212:    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
src/nvidia/kernel/gsp_bringup.rs:2452:fn note_r595_failure(
src/nvidia/kernel/gsp_bringup.rs:2468:    let fsp = nv_rs_core::gpu::gsp_fsp::last_response_fields(fsp_pkt);
src/nvidia/kernel/gsp_bringup.rs:2474:    // OS_ERROR_LOG with its text, at notes 0x47530050..63.
src/nvidia/kernel/gsp_bringup.rs:2475:    for (i, v) in q.rpc_diag.iter().enumerate() {
src/nvidia/kernel/gsp_bringup.rs:2712:            note_r595_failure(
src/nvidia/kernel/gsp_bringup.rs:2748:        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
src/nvidia/kernel/gsp_bringup.rs:2772:        match &post_init {
src/nvidia/kernel/gsp_bringup.rs:2780:        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
src/nvidia/kernel/gsp_bringup.rs:2800:        if rpc.fatal || post_init == reset || unloaded.status == reset {
src/nvidia/kernel/gsp_bringup.rs:2808:                NOTE_GSP_UNLOAD,
src/nvidia/kernel/gsp_bringup.rs:2816:                NOTE_GSP_UNLOAD_STATE,
src/nvidia/kernel/gsp_bringup.rs:2822:        post_init.map_err(status_errno)?;
src/nvidia/kernel/gsp_bringup.rs:2855:                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
src/nvidia/kernel/gsp_bringup.rs:2879:            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
src/nvidia/kernel/gsp_bringup.rs:2881:        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
src/nvidia/src/gpu.rs:144:pub mod pmu_post_init;
src/nvidia/src/gpu/pmu_post_init_tests.rs:97:fn compare_original_pmu_post_init() {
src/nvidia/src/gpu/gsp_fsp/tests.rs:338:fn last_response_fields_expose_what_fsp_acknowledged() {
src/nvidia/src/gpu/gsp_fsp/tests.rs:343:        last_response_fields(&pkt),
src/nvidia/src/gpu/gsp_fsp/tests.rs:353:    assert_eq!(last_response_fields(&pkt)[3], 0xa1);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1127:fn post_init_sequence_is_guest_info_then_static_info_then_unload() {
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1503:    note_boot_event(&mut r.q, rpc, payload.len(), &elem);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1504:    note_boot_event(&mut r.q, rpc, 0, &elem); // a second one does not overwrite
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1505:    let d = r.q.rpc_diag;
src/nvidia/src/gpu/pmu_post_init.rs:138:#[path = "pmu_post_init_tests.rs"]
src/nvidia/src/gpu/gsp_msgq.rs:497:    pub rpc_diag: [u32; RPC_DIAG_WORDS],
src/nvidia/src/gpu/gsp_msgq.rs:500:/// Length of [`GspRpcQueue::rpc_diag`].
src/nvidia/src/gpu/gsp_msgq.rs:525:            rpc_diag: [0; RPC_DIAG_WORDS],
src/nvidia/src/gpu/gsp_msgq.rs:548:        for d in self.rpc_diag.iter_mut() {
src/nvidia/src/gpu/gsp_boot_r595.rs:404:                note_boot_event(q, rpc, plen, elem);
src/nvidia/src/gpu/gsp_boot_r595.rs:428:                note_boot_event(q, rpc, plen, elem);
src/nvidia/src/gpu/gsp_boot_r595.rs:439:/// Layout of [`GspRpcQueue::rpc_diag`] during the R595 boot wait.
src/nvidia/src/gpu/gsp_boot_r595.rs:457:fn note_boot_event(
src/nvidia/src/gpu/gsp_boot_r595.rs:463:    let d = &mut q.rpc_diag;
src/nvidia/src/gpu/gsp_boot_r595.rs:1057:        q.rpc_diag[diag::LOAD_EXEC],
src/nvidia/src/gpu/gsp_fsp.rs:369:pub fn last_response_fields(pkt: &[u8; FSP_PACKET_BYTES]) -> [u32; 4] {
tools/blackwell/decode_r595_notes.py:8:(NOTE_*), `gsp_boot_r595::r595_failure_snapshot`, `gsp_fsp::last_response_fields`,
tools/blackwell/decode_r595_notes.py:42:        if k == 0x47530001:  # stages repeat legitimately; keep them in order
tools/blackwell/decode_r595_notes.py:44:        if k == 0x47530005:  # unload status, then teardown verdict (dead000x)
tools/blackwell/decode_r595_notes.py:49:    for k, label in [(0x47530002, "fw family"), (0x47530003, "fw size/err"),
tools/blackwell/decode_r595_notes.py:50:                     (0x47530006, "unload state (b0 halted, b1 suspended)")]:
tools/blackwell/decode_r595_notes.py:69:    ev = [notes.get(0x47530050 + i, 0) for i in range(20)]

exec
/bin/bash -lc "grep -RnE 'NVDM_PAYLOAD_COMMAND_RESPONSE|rpc_os_error_log_v17_00|kgspInitRm_IMPL' /home/darask/src/open-gpu-kernel-modules-595.99.02 --include='*.[ch]' | head -100" in /mnt/6tb/nvdriver
 succeeded in 122ms:
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/fsp/fsp_caps_query_rpc.h:45:    NVDM_PAYLOAD_COMMAND_RESPONSE cmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/fsp/fsp_tnvl_rpc.h:52:    NVDM_PAYLOAD_COMMAND_RESPONSE cmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/fsp/fsp_tnvl_rpc.h:73:    NVDM_PAYLOAD_COMMAND_RESPONSE cmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/fsp/fsp_tnvl_rpc.h:102:    NVDM_PAYLOAD_COMMAND_RESPONSE cmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/fsp/fsp_tnvl_rpc.h:128:    NVDM_PAYLOAD_COMMAND_RESPONSE cmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/fsp/nvdm_payload_cmd_response.h:27: *        NVDM_PAYLOAD_COMMAND_RESPONSE structure, which
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/fsp/nvdm_payload_cmd_response.h:41:} NVDM_PAYLOAD_COMMAND_RESPONSE;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/sec2/nvdm_payload_cmd_response.h:27: *        NVDM_PAYLOAD_COMMAND_RESPONSE structure, which
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/common/inc/sec2/nvdm_payload_cmd_response.h:41:} NVDM_PAYLOAD_COMMAND_RESPONSE;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:518:    NVDM_PAYLOAD_COMMAND_RESPONSE *pCmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:522:    if (size < (headerSize + sizeof(NVDM_PAYLOAD_COMMAND_RESPONSE)))
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:528:    pCmdResponse = (NVDM_PAYLOAD_COMMAND_RESPONSE *)&(pBuffer[1]);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4791:kgspInitRm_IMPL
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/sec2/arch/blackwell/kernel_sec2_gb20b.c:398:    NVDM_PAYLOAD_COMMAND_RESPONSE *pCmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/sec2/arch/blackwell/kernel_sec2_gb20b.c:402:    if (size < (headerSize + sizeof(NVDM_PAYLOAD_COMMAND_RESPONSE)))
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/sec2/arch/blackwell/kernel_sec2_gb20b.c:408:    pCmdResponse = (NVDM_PAYLOAD_COMMAND_RESPONSE *)&(pBuffer[1]);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h:682:NV_STATUS kgspInitRm_IMPL(struct OBJGPU *pGpu, struct KernelGsp *pKernelGsp, GSP_FIRMWARE *pGspFw);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h:689:#define kgspInitRm(pGpu, pKernelGsp, pGspFw) kgspInitRm_IMPL(pGpu, pKernelGsp, pGspFw)
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:1622:typedef struct rpc_os_error_log_v17_00
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:1629:} rpc_os_error_log_v17_00;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:1631:typedef rpc_os_error_log_v17_00 rpc_os_error_log_v;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9117:#ifndef SKIP_PRINT_rpc_os_error_log_v17_00
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9118:static vmiopd_fdesc_t vmiopd_fdesc_t_rpc_os_error_log_v17_00[] = {
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9121:        .offset               = NV_OFFSETOF(rpc_os_error_log_v17_00, exceptType),
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9128:        .offset               = NV_OFFSETOF(rpc_os_error_log_v17_00, preemptiveRemovalPreviousXid),
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9135:        .offset               = NV_OFFSETOF(rpc_os_error_log_v17_00, runlistId),
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9142:        .offset               = NV_OFFSETOF(rpc_os_error_log_v17_00, chid),
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9149:        .offset               = NV_OFFSETOF(rpc_os_error_log_v17_00, errString),
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9160:static vmiopd_mdesc_t vmiopd_mdesc_t_rpc_os_error_log_v17_00 = {
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9164:    .header_length = sizeof(rpc_os_error_log_v17_00),
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:9165:    .fdesc = vmiopd_fdesc_t_rpc_os_error_log_v17_00
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:11982:#ifndef SKIP_PRINT_rpc_os_error_log_v17_00
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:11985:    return &vmiopd_mdesc_t_rpc_os_error_log_v17_00;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:12636:    rpc_os_error_log_v17_00 os_error_log_v17_00;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/nvswitch/kernel/ls10/fsprpc_ls10.c:374:    NVDM_PAYLOAD_COMMAND_RESPONSE *pCmdResponse;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/nvswitch/kernel/ls10/fsprpc_ls10.c:378:    if (size < (headerSize + sizeof(NVDM_PAYLOAD_COMMAND_RESPONSE)))
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/nvswitch/kernel/ls10/fsprpc_ls10.c:384:    pCmdResponse = (NVDM_PAYLOAD_COMMAND_RESPONSE *)&(pBuffer[1]);

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_fsp.rs | sed -n '1,470p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	//! FSP (Foundation Security Processor) command channel and the GSP-FMC boot commands for
     2	//! GH100 and Blackwell, as bound for GB202 in 595.99.02.
     3	//!
     4	//! Source of truth: NVIDIA `open-gpu-kernel-modules` 595.99.02 —
     5	//! `src/nvidia/src/kernel/gpu/fsp/kern_fsp.c` (`kfspSendMessage`, `kfspReadMessage`,
     6	//! `kfspSendAndReadMessage_IMPL`), `fsp/arch/hopper/kern_fsp_gh100.c` (EMEM queue
     7	//! transport, MCTP/NVDM headers, response handling, GSP target-mask check),
     8	//! `fsp/arch/blackwell/kern_fsp_gb202.c` (`kfspWaitForSecureBoot_GB202`),
     9	//! `inc/kernel/gpu/fsp/kern_fsp_cot_payload.h`, `arch/nvalloc/common/inc/gsp/gspifpub.h`.
    10	//!
    11	//! GB202's HAL bindings (`g_kern_fsp_nvoc.c`): packet send/read and sizes are `_GB100`,
    12	//! which use the EMEM path below unless the `RmFspUseMnoc` registry key is set (it is not
    13	//! by default); headers, COT and responses are `_GH100`; secure-boot wait is `_GB202`.
    14	//! Register addresses therefore come from the GH100 headers the `_GH100` functions are
    15	//! compiled against, except `NV_THERM_I2CS_SCRATCH`, which is GB202's own.
    16	//! `tools/oracle_gsp_595.py` runs 595's own `kfspSendMessage` / `kfspReadMessage` (cut from
    17	//! the source) against the same simulated EMEM and compares the register traces.
    18	
    19	use super::gsp_queues::{copy_bytes_novec, zero_bytes_novec};
    20	use super::gsp_sequencer::SequencerHost;
    21	use nv_rs_abi::NvStatus;
    22	
    23	/// `NV_PFSP_EMEMC(FSP_EMEM_CHANNEL_RM)` (hopper/gh100 `dev_fsp_pri.h`).
    24	pub const NV_PFSP_EMEMC_RM: u32 = 0x008f_2ac0;
    25	/// `NV_PFSP_EMEMD(FSP_EMEM_CHANNEL_RM)`.
    26	pub const NV_PFSP_EMEMD_RM: u32 = 0x008f_2ac4;
    27	pub const NV_PFSP_QUEUE_HEAD_RM: u32 = 0x008f_2c00;
    28	pub const NV_PFSP_QUEUE_TAIL_RM: u32 = 0x008f_2c04;
    29	pub const NV_PFSP_MSGQ_HEAD_RM: u32 = 0x008f_2c80;
    30	pub const NV_PFSP_MSGQ_TAIL_RM: u32 = 0x008f_2c84;
    31	/// `NV_THERM_I2CS_SCRATCH` on GB202 (blackwell/gb202 `dev_therm.h`; GH100/GB100 use
    32	/// `0x200bc`). FSP writes `0xff` here when its boot is complete.
    33	pub const NV_THERM_I2CS_SCRATCH_GB202: u32 = 0x00ad_00bc;
    34	pub const FSP_BOOT_COMPLETE_SUCCESS: u32 = 0xff;
    35	/// `DRF_BASE(NV_PGSP) + NV_PFALCON_FALCON_HWCFG2`.
    36	pub const NV_PGSP_FALCON_HWCFG2: u32 = 0x0011_00f4;
    37	
    38	/// `FSP_EMEM_CHANNEL_RM_SIZE`: largest packet either way, bytes.
    39	pub const FSP_PACKET_BYTES: usize = 1024;
    40	const DWORDS_PER_EMEM_BLOCK: u32 = 64;
    41	const EMEMC_AINCW: u32 = 1 << 24;
    42	const EMEMC_AINCR: u32 = 1 << 25;
    43	
    44	pub const NVDM_TYPE_HULK: u8 = 0x11;
    45	pub const NVDM_TYPE_COT: u8 = 0x14;
    46	pub const NVDM_TYPE_FSP_RESPONSE: u8 = 0x15;
    47	pub const NVDM_TYPE_INFOROM: u8 = 0x17;
    48	pub const NVDM_TYPE_SMBPBI: u8 = 0x18;
    49	const MCTP_MSG_HEADER_TYPE_VENDOR_PCI: u32 = 0x7e;
    50	const MCTP_MSG_HEADER_VENDOR_ID_NV: u32 = 0x10de;
    51	/// `sizeof(MCTP_HEADER)` (packed: constBlob, msgType, vendorId).
    52	const MCTP_HEADER_BYTES: usize = 7;
    53	
    54	/// `nvstatuscodes.h` values used here.
    55	pub mod status {
    56	    use nv_rs_abi::NvStatus;
    57	    pub const GENERIC: NvStatus = NvStatus(0xffff);
    58	    pub const INSUFFICIENT_RESOURCES: NvStatus = NvStatus(0x1a);
    59	    pub const INVALID_ARGUMENT: NvStatus = NvStatus(0x1f);
    60	    pub const INVALID_DATA: NvStatus = NvStatus(0x25);
    61	    pub const INVALID_STATE: NvStatus = NvStatus(0x40);
    62	    pub const NOT_SUPPORTED: NvStatus = NvStatus(0x56);
    63	    pub const OBJECT_NOT_FOUND: NvStatus = NvStatus(0x57);
    64	    pub const TIMEOUT: NvStatus = NvStatus(0x65);
    65	}
    66	
    67	/// `kfspCreateMctpHeader_GH100`: SOM 31, EOM 30, SEQ 29:28, SEID 23:16.
    68	pub const fn mctp_header(som: bool, eom: bool, seid: u8, seq: u8) -> u32 {
    69	    ((som as u32) << 31) | ((eom as u32) << 30) | (((seq & 3) as u32) << 28) | ((seid as u32) << 16)
    70	}
    71	
    72	/// `kfspCreateNvdmHeader_GH100`: type 6:0, vendor 23:8, NVDM type 31:24.
    73	pub const fn nvdm_header(nvdm_type: u8) -> u32 {
    74	    MCTP_MSG_HEADER_TYPE_VENDOR_PCI
    75	        | (MCTP_MSG_HEADER_VENDOR_ID_NV << 8)
    76	        | ((nvdm_type as u32) << 24)
    77	}
    78	
    79	/// `kfspNvdmToSeid_GH100`.
    80	pub const fn nvdm_to_seid(nvdm_type: u8) -> u8 {
    81	    if nvdm_type == NVDM_TYPE_INFOROM {
    82	        1
    83	    } else {
    84	        0
    85	    }
    86	}
    87	
    88	/// `kfspErrorCode2NvStatusMap_GH100`.
    89	pub const fn fsp_error_to_status(code: u32) -> NvStatus {
    90	    match code {
    91	        0x00 => NvStatus::OK,
    92	        0x9f => status::OBJECT_NOT_FOUND,
    93	        0x9e | 0xa1 => status::INVALID_DATA,
    94	        0x1e3 => status::INVALID_ARGUMENT,
    95	        _ => status::GENERIC,
    96	    }
    97	}
    98	
    99	/// `MCTP_PACKET_STATE`.
   100	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   101	pub enum PacketState {
   102	    Start,
   103	    Intermediate,
   104	    End,
   105	    Single,
   106	}
   107	
   108	/// Poll budgets (each poll waits 10 µs). `GPU_TIMEOUT_DEFAULT` is 4 s on silicon.
   109	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   110	pub struct FspPolls {
   111	    pub can_send: u32,
   112	    pub response: u32,
   113	}
   114	
   115	impl FspPolls {
   116	    pub const SILICON: Self = Self {
   117	        can_send: 400_000,
   118	        response: 400_000,
   119	    };
   120	}
   121	
   122	fn ememc_offset(v: u32) -> u32 {
   123	    ((v >> 2) & 0x3f) + ((v >> 8) & 0xff) * DWORDS_PER_EMEM_BLOCK
   124	}
   125	
   126	/// `_kfspConfigEmemc_GH100` (offset in dwords).
   127	fn config_ememc(
   128	    h: &mut impl SequencerHost,
   129	    offset: u32,
   130	    aincw: bool,
   131	    aincr: bool,
   132	) -> Result<(), NvStatus> {
   133	    let blk = offset / DWORDS_PER_EMEM_BLOCK;
   134	    let offs = offset % DWORDS_PER_EMEM_BLOCK;
   135	    let mut v = ((offs & 0x3f) << 2) | ((blk & 0xff) << 8);
   136	    if aincw {
   137	        v |= EMEMC_AINCW;
   138	    }
   139	    if aincr {
   140	        v |= EMEMC_AINCR;
   141	    }
   142	    h.write32(NV_PFSP_EMEMC_RM, v)
   143	}
   144	
   145	fn le32(b: &[u8], i: usize) -> u32 {
   146	    let mut w = [0u8; 4];
   147	    copy_bytes_novec(&mut w, &b[i * 4..i * 4 + 4]);
   148	    u32::from_le_bytes(w)
   149	}
   150	
   151	/// `kfspCanSendPacket_GH100`: both channel-RM queues empty.
   152	pub fn can_send(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
   153	    let ch = h.read32(NV_PFSP_QUEUE_HEAD_RM)?;
   154	    let ct = h.read32(NV_PFSP_QUEUE_TAIL_RM)?;
   155	    let mh = h.read32(NV_PFSP_MSGQ_HEAD_RM)?;
   156	    let mt = h.read32(NV_PFSP_MSGQ_TAIL_RM)?;
   157	    Ok(ch == ct && mh == mt)
   158	}
   159	
   160	/// `kfspIsResponseAvailable_GH100`.
   161	pub fn response_available(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
   162	    let mh = h.read32(NV_PFSP_MSGQ_HEAD_RM)?;
   163	    let mt = h.read32(NV_PFSP_MSGQ_TAIL_RM)?;
   164	    Ok(mh != mt)
   165	}
   166	
   167	/// `kfspSendPacket_GH100` (with `kfspPollForCanSend`).
   168	pub fn send_packet(
   169	    h: &mut impl SequencerHost,
   170	    packet: &[u8],
   171	    polls: FspPolls,
   172	) -> Result<(), NvStatus> {
   173	    if packet.is_empty() || packet.len() > FSP_PACKET_BYTES {
   174	        return Err(status::INVALID_ARGUMENT);
   175	    }
   176	    let mut ok = false;
   177	    for _ in 0..polls.can_send.max(1) {
   178	        if can_send(h)? {
   179	            ok = true;
   180	            break;
   181	        }
   182	        h.delay_us(10);
   183	    }
   184	    // Final check at expiry, as `gpuTimeoutCondWait` in `kfspPollForCanSend`.
   185	    if !ok {
   186	        ok = can_send(h)?;
   187	    }
   188	    if !ok {
   189	        return Err(status::INSUFFICIENT_RESOURCES);
   190	    }
   191	    config_ememc(h, 0, true, false)?;
   192	    // `_kfspWriteToEmem_GH100`
   193	    let start = ememc_offset(h.read32(NV_PFSP_EMEMC_RM)?);
   194	    let words = packet.len() / 4;
   195	    for i in 0..words {
   196	        h.write32(NV_PFSP_EMEMD_RM, le32(packet, i))?;
   197	    }
   198	    let mut written = words as u32;
   199	    let left = packet.len() % 4;
   200	    if left != 0 {
   201	        let mut w = [0u8; 4];
   202	        copy_bytes_novec(&mut w[..left], &packet[packet.len() - left..]);
   203	        h.write32(NV_PFSP_EMEMD_RM, u32::from_le_bytes(w))?;
   204	        written += 1;
   205	    }
   206	    let end = ememc_offset(h.read32(NV_PFSP_EMEMC_RM)?);
   207	    if end.wrapping_sub(start) != written {
   208	        // The C asserts and returns NV_ERR_INVALID_STATE from the helper; its caller
   209	        // ignores that value and still publishes the packet. Kept: the queue update follows.
   210	    }
   211	    let padded = packet.len().div_ceil(4) * 4;
   212	    // `_kfspUpdateQueueHeadTail_GH100`: tail first, then head.
   213	    h.write32(NV_PFSP_QUEUE_TAIL_RM, (padded - 4) as u32)?;
   214	    h.write32(NV_PFSP_QUEUE_HEAD_RM, 0)?;
   215	    Ok(())
   216	}
   217	
   218	/// `kfspReadPacket_GH100`: one packet from the message queue into `buf`; returns its size.
   219	pub fn read_packet(
   220	    h: &mut impl SequencerHost,
   221	    buf: &mut [u8; FSP_PACKET_BYTES],
   222	) -> Result<usize, NvStatus> {
   223	    let head = h.read32(NV_PFSP_MSGQ_HEAD_RM)?;
   224	    let tail = h.read32(NV_PFSP_MSGQ_TAIL_RM)?;
   225	    let size = tail.wrapping_sub(head).wrapping_add(4) as usize;
   226	    if !(4..=FSP_PACKET_BYTES).contains(&size) {
   227	        return Err(status::INVALID_DATA);
   228	    }
   229	    config_ememc(h, 0, false, true)?;
   230	    for i in 0..size / 4 {
   231	        let v = h.read32(NV_PFSP_EMEMD_RM)?;
   232	        copy_bytes_novec(&mut buf[i * 4..i * 4 + 4], &v.to_le_bytes());
   233	    }
   234	    let end = ememc_offset(h.read32(NV_PFSP_EMEMC_RM)?);
   235	    // `_kfspUpdateMsgQueueHeadTail_GH100(head, head)`: tail first, then head.
   236	    h.write32(NV_PFSP_MSGQ_TAIL_RM, head)?;
   237	    h.write32(NV_PFSP_MSGQ_HEAD_RM, head)?;
   238	    if end != (size / 4) as u32 {
   239	        return Err(status::INVALID_STATE);
   240	    }
   241	    // The C rounds an unaligned size down when reading; the size it reports is unrounded.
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
   272	}
   273	
   274	/// `kfspSendMessage`: `payload` as one or more packets of NVDM type `nvdm_type`.
   275	pub fn send_message(
   276	    h: &mut impl SequencerHost,
   277	    payload: &[u8],
   278	    nvdm_type: u8,
   279	    pkt: &mut [u8; FSP_PACKET_BYTES],
   280	    polls: FspPolls,
   281	) -> Result<(), NvStatus> {
   282	    let header = 8usize;
   283	    let packet_size = (payload.len() + header).min(FSP_PACKET_BYTES);
   284	    let cap = packet_size - header;
   285	    let single = payload.len() <= cap;
   286	    zero_bytes_novec(&mut pkt[..packet_size]);
   287	    let seid = nvdm_to_seid(nvdm_type);
   288	    let mut seq = 0u8;
   289	    copy_bytes_novec(
   290	        &mut pkt[0..4],
   291	        &mctp_header(true, single, seid, seq).to_le_bytes(),
   292	    );
   293	    copy_bytes_novec(&mut pkt[4..8], &nvdm_header(nvdm_type).to_le_bytes());
   294	    let first = payload.len().min(cap);
   295	    copy_bytes_novec(&mut pkt[header..header + first], &payload[..first]);
   296	    send_packet(h, &pkt[..first + header], polls)?;
   297	    if !single {
   298	        let mut sent = first;
   299	        let cap = FSP_PACKET_BYTES - 4;
   300	        while sent < payload.len() {
   301	            let left = payload.len() - sent;
   302	            let last = left <= cap;
   303	            let cur = if last { left } else { cap };
   304	            seq = seq.wrapping_add(1);
   305	            copy_bytes_novec(
   306	                &mut pkt[0..4],
   307	                &mctp_header(false, last, seid, seq % 4).to_le_bytes(),
   308	            );
   309	            copy_bytes_novec(&mut pkt[4..4 + cur], &payload[sent..sent + cur]);
   310	            send_packet(h, &pkt[..cur + 4], polls)?;
   311	            sent += cur;
   312	        }
   313	    }
   314	    Ok(())
   315	}
   316	
   317	/// `kfspWaitForResponse` after `kfspSetResponseTimeout`.
   318	fn wait_response(h: &mut impl SequencerHost, polls: FspPolls) -> Result<(), NvStatus> {
   319	    for _ in 0..polls.response.max(1) {
   320	        if response_available(h)? {
   321	            return Ok(());
   322	        }
   323	        h.delay_us(10);
   324	    }
   325	    if response_available(h)? {
   326	        Ok(())
   327	    } else {
   328	        Err(status::TIMEOUT)
   329	    }
   330	}
   331	
   332	/// `kfspReadMessage` + `kfspProcessNvdmMessage_GH100` with no caller buffer (the boot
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
   366	/// Diagnostics: the fields of the last single-packet response left in `pkt` by
   367	/// [`read_response`]: NVDM type, `taskId`, `commandNvdmType`, `errorCode` (packed
   368	/// `NVDM_PAYLOAD_COMMAND_RESPONSE`). Stale or empty buffers read as whatever they hold.
   369	pub fn last_response_fields(pkt: &[u8; FSP_PACKET_BYTES]) -> [u32; 4] {
   370	    let b = &pkt[MCTP_HEADER_BYTES..];
   371	    let w = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
   372	    [u32::from(b[0]), w(1), w(5), w(9)]
   373	}
   374	
   375	/// `kfspSendAndReadMessage_IMPL(.., pResponsePayload = NULL, 0)` (not busy).
   376	pub fn send_and_read(
   377	    h: &mut impl SequencerHost,
   378	    payload: &[u8],
   379	    nvdm_type: u8,
   380	    pkt: &mut [u8; FSP_PACKET_BYTES],
   381	    polls: FspPolls,
   382	) -> Result<(), NvStatus> {
   383	    send_message(h, payload, nvdm_type, pkt, polls)?;
   384	    wait_response(h, polls)?;
   385	    let st = read_response(h, pkt, polls)?;
   386	    if st == NvStatus::OK {
   387	        Ok(())
   388	    } else {
   389	        Err(st)
   390	    }
   391	}
   392	
   393	/// `kfspWaitForSecureBoot_GB202`: FSP finished its own boot (`I2CS_SCRATCH == 0xff`).
   394	pub fn wait_secure_boot_gb202(h: &mut impl SequencerHost, polls: u32) -> Result<(), NvStatus> {
   395	    for _ in 0..polls.max(1) {
   396	        if h.read32(NV_THERM_I2CS_SCRATCH_GB202)? == FSP_BOOT_COMPLETE_SUCCESS {
   397	            return Ok(());
   398	        }
   399	        h.delay_us(10);
   400	    }
   401	    // `gpuTimeoutCondWait` tests the condition once more when the deadline has passed.
   402	    if h.read32(NV_THERM_I2CS_SCRATCH_GB202)? == FSP_BOOT_COMPLETE_SUCCESS {
   403	        return Ok(());
   404	    }
   405	    Err(status::TIMEOUT)
   406	}
   407	
   408	/// `_kfspIsGspTargetMaskReleased`: GSP's `HWCFG2` reads non-zero and not `0xbadf41xx`.
   409	pub fn gsp_target_mask_released(h: &mut impl SequencerHost) -> Result<bool, NvStatus> {
   410	    let v = h.read32(NV_PGSP_FALCON_HWCFG2)?;
   411	    Ok(v != 0 && (v & 0xffff_ff00) != 0xbadf_4100)
   412	}
   413	
   414	/// FRTS ("firmware runtime security") size: `NV_PGC6_AON_FRTS_INPUT_WPR_SIZE_..._1MB_IN_4K
   415	/// << 12`, used for both the sysmem and the vidmem copy.
   416	pub const FRTS_BYTES: u64 = 0x100 << 12;
   417	
   418	/// `kpmuReservedMemorySizeGet` on a self-init PMU (GB100/GB102/GB11x/GB20x incl.
   419	/// GB20B/GB20C): align128K(backing store 0x900000 + surfaces 0x1000000 + misc 4 KiB).
   420	pub const PMU_RESERVED_SELF_INIT: u64 = (0x90_0000 + 0x100_0000 + 0x1000 + 0x1_ffff) & !0x1_ffff;
   421	
   422	/// `memmgrGetFBEndReserveSizeEstimate_GB100` (GB10x and GB20x).
   423	pub const FB_END_RESERVE_ESTIMATE_GB100: u64 = 0x22_0000;
   424	
   425	/// `NVDM_PAYLOAD_COT.frtsVidmemOffset` for GB20x on a normal boot (no `RmGspWprEndMargin`
   426	/// override, first attempt, so `kgspGetWprEndMargin` is 0; `kfspGetExtraReservedMemorySize`
   427	/// is 0 on GB20x): offset of the vidmem FRTS from the end of FB, 128 KiB aligned.
   428	pub const fn frts_vidmem_offset_gb20x() -> u64 {
   429	    (FB_END_RESERVE_ESTIMATE_GB100 + PMU_RESERVED_SELF_INIT + 0x1_ffff) & !0x1_ffff
   430	}
   431	
   432	/// `NV_PBUS0_PRI_BASE + NV_PBUS_ZB_SW_FRTS_INSECURE_{ADDR_LO32,ADDR_HI32,CONFIG}`
   433	/// (blackwell/gb100 `dev_bus_zb_addendum.h`: SW_SCRATCH 0x3d..0x3f at 0x400).
   434	pub const NV_PBUS0_FRTS_INSECURE_ADDR_LO32: u32 = 0x1000 + 0x400 + 0x3d * 4;
   435	pub const NV_PBUS0_FRTS_INSECURE_ADDR_HI32: u32 = 0x1000 + 0x400 + 0x3e * 4;
   436	pub const NV_PBUS0_FRTS_INSECURE_CONFIG: u32 = 0x1000 + 0x400 + 0x3f * 4;
   437	
   438	/// `kfspFrtsSysmemLocationProgram_GB100`: point FSP at the sysmem FRTS buffer.
   439	/// CONFIG = MEDIA_TYPE_SYSMEM (bit 16) | SIZE_4K (15:0).
   440	pub fn program_frts_sysmem_gb100(
   441	    h: &mut impl SequencerHost,
   442	    addr: u64,
   443	    size: u64,
   444	) -> Result<(), NvStatus> {
   445	    let pages = size >> 12;
   446	    if pages == 0 || pages > 0xffff {
   447	        return Err(status::INVALID_ARGUMENT);
   448	    }
   449	    h.write32(NV_PBUS0_FRTS_INSECURE_ADDR_LO32, addr as u32)?;
   450	    h.write32(NV_PBUS0_FRTS_INSECURE_ADDR_HI32, (addr >> 32) as u32)?;
   451	    h.write32(NV_PBUS0_FRTS_INSECURE_CONFIG, (1 << 16) | pages as u32)
   452	}
   453	
   454	/// `NVDM_PAYLOAD_COT` (`#pragma pack(1)`), as `kfspPrepareBootCommands_GH100` fills it.
   455	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   456	pub struct CotPayload<'a> {
   457	    /// `pKernelFsp->cotPayloadVersion`: 2 on GB10x/GB20x, 1 on GH100.
   458	    pub version: u16,
   459	    pub gsp_fmc_sysmem_offset: u64,
   460	    pub frts_sysmem_offset: u64,
   461	    pub frts_sysmem_size: u32,
   462	    /// Offset from the end of FB.
   463	    pub frts_vidmem_offset: u64,
   464	    pub frts_vidmem_size: u32,
   465	    /// FMC image hash (48 bytes), public key and signature from the FMC bindata.
   466	    pub hash384: &'a [u8],
   467	    pub public_key: &'a [u8],
   468	    pub signature: &'a [u8],
   469	    /// `GSP_FMC_BOOT_PARAMS` bus address (`kfspGetGspBootArgs`, GSP-RM mode).
   470	    pub gsp_boot_args_sysmem_offset: u64,

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '270,545p;875,1070p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
   451	}
   452	
   453	/// Keeps boot-time evidence in the queue's diagnostic words, where it outlives a
   454	/// timed-out wait: unserviced host-service requests, and the first `OS_ERROR_LOG`
   455	/// (`rpc_os_error_log_v17_00`: exceptType, preemptiveRemovalPreviousXid, runlistId, chid,
   456	/// errString[0x100]), which stock logs as the Xid and its text.
   457	fn note_boot_event(
   458	    q: &mut GspRpcQueue,
   459	    rpc: RpcHeader,
   460	    plen: usize,
   461	    elem: &[u8; ELEMENT_BUF_BYTES],
   462	) {
   463	    let d = &mut q.rpc_diag;
   464	    match rpc.function {
   465	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   466	            let n = ((d[diag::LOAD_EXEC] >> 16) + 1).min(0xffff);
   467	            d[diag::LOAD_EXEC] = n << 16 | (rpc.function & 0xffff);
   468	        }
   469	        event::OS_ERROR_LOG => {
   470	            d[diag::OS_ERROR_COUNT] = d[diag::OS_ERROR_COUNT].saturating_add(1);
   471	            if d[diag::OS_ERROR_COUNT] == 1 {
   472	                let p = &elem[PAYLOAD_OFF..];
   473	                let w = |o: usize| {
   474	                    if o + 4 <= plen {
   475	                        u32::from_le_bytes([p[o], p[o + 1], p[o + 2], p[o + 3]])
   476	                    } else {
   477	                        0
   478	                    }
   479	                };
   480	                d[diag::OS_ERROR_EXCEPT] = w(0);
   481	                d[diag::OS_ERROR_PREV_XID] = w(4);
   482	                for i in 0..diag::OS_ERROR_TEXT_WORDS {
   483	                    d[diag::OS_ERROR_TEXT + i] = w(16 + 4 * i);
   484	                }
   485	            }
   486	        }
   487	        _ => {}
   488	    }
   489	}
   490	
   491	/// Upper bound of the final drain: the status queue holds at most this many messages.
   492	pub(crate) const FINAL_DRAIN_RECORDS: u32 = 64;
   493	
   494	/// One event during the INIT_DONE wait; `Some` ends the wait.
   495	fn init_done_event(
   496	    done: &mut R595InitDone,
   497	    rpc: RpcHeader,
   498	    plen: usize,
   499	    elem: &[u8; ELEMENT_BUF_BYTES],
   500	) -> Option<Result<R595InitDone, NvStatus>> {
   501	    match rpc.function {
   502	        event::GSP_INIT_DONE if rpc.sequence == 0 => {
   503	            if rpc.rpc_result != 0 {
   504	                return Some(Err(NvStatus(rpc.rpc_result)));
   505	            }
   506	            // A real reply carries `rpc_init_done_v17_00`; stock reads it unchecked.
   507	            if plen < 1 {
   508	                return Some(Err(NvStatus(0x25))); // NV_ERR_INVALID_DATA
   509	            }
   510	            done.is_d3hot = elem[PAYLOAD_OFF] != 0;
   511	            return Some(Ok(*done));
   512	        }
   513	        event::GSP_LOCKDOWN_NOTICE if plen >= 1 => {
   514	            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
   515	        }
   516	        event::PFM_REQ_HNDLR_STATE_SYNC_CALLBACK => {
   517	            done.pfm_state_sync_events = done.pfm_state_sync_events.saturating_add(1);
   518	        }
   519	        // Host-service requests. Stock `_kgspProcessRpcEvent` logs a failed handler and keeps
   520	        // polling ("soldier on"); on GB202 the generic-bootloader handler itself is the
   521	        // unsupported stub. The HS-binary service (`kgspLoadAndExecuteHsBinary_GA102`) is
   522	        // not implemented here: the request is recorded (attempt-1 candidate) and the wait
   523	        // goes on, so a GSP that depends on it ends in the INIT_DONE timeout with evidence.
   524	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   525	            done.load_exec_requests = done.load_exec_requests.saturating_add(1);
   526	            done.last_load_exec = rpc.function;
   527	        }
   528	        event::GSP_POST_NOCAT_RECORD => {
   529	            done.nocat_records_seen = done.nocat_records_seen.saturating_add(1);
   530	        }
   531	        f if is_fatal_event(f) => {
   532	            done.reset_required_events = done.reset_required_events.saturating_add(1);
   533	        }
   534	        _ => done.other_events = done.other_events.saturating_add(1),
   535	    }
   536	    None
   537	}
   538	
   539	/// `NV_PFALCON_FALCON_MAILBOX0` of GSP and the LibOS "processor suspended" flag
   540	/// (`INTERRUPT_PROCESSOR_SUSPENDED_VALUE`, `kernel_gsp_tu102.c`).
   541	const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
   542	const PROCESSOR_SUSPENDED: u32 = 0x8000_0000;
   543	/// GSP `NV_PRISCV_RISCV_CPUCTL` and its `HALTED` bit (4:4, ampere `dev_riscv_pri.h`).
   544	const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
   545	const CPUCTL_HALTED: u32 = 1 << 4;
   875	        }
   876	    }
   877	    Err(NV_ERR_TIMEOUT)
   878	}
   879	
   880	/// What may happen to the boot memory after an R595 attempt.
   881	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   882	pub enum R595Teardown {
   883	    /// Nothing points the device at the buffers (no COT handed to FSP), or GSP is
   884	    /// confirmed halted by a valid `CPUCTL` read: free them.
   885	    Release,
   886	    /// The COT may have been published and the halt is unconfirmed: contain (clear bus
   887	    /// mastering, whatever its result), keep every buffer owned, latch recovery.
   888	    Park,
   889	}
   890	
   891	/// The ownership decision `boot_gsp_rm_r595` applies after an attempt. `engine_reset`
   892	/// is a confirmed engine reset (never true on Blackwell: an FSP-started GSP cannot be
   893	/// falcon-reset). A failed bus-master clear does not change the decision.
   894	pub const fn r595_teardown(cot_sent: bool, halted: bool, engine_reset: bool) -> R595Teardown {
   895	    if !cot_sent || halted || engine_reset {
   896	        R595Teardown::Release
   897	    } else {
   898	        R595Teardown::Park
   899	    }
   900	}
   901	
   902	/// The architecture-specific part of the boot around the init RPCs.
   903	pub trait R595Bootstrap<H> {
   904	    /// Up to the point where 595 queues the init RPCs: TU10x–AD10x reset into RISC-V,
   905	    /// program the LibOS mailboxes and run Booter Load; GH100+ send the FSP boot commands
   906	    /// and wait for the GSP target mask.
   907	    fn start(&mut self, host: &mut H) -> Result<(), NvStatus>;
   908	    /// After the init RPCs are queued: TU10x–AD10x program `FALCON_OS` and check the
   909	    /// RISC-V core is active; GH100+ wait for lockdown release and check FMC errors.
   910	    fn confirm_running(&mut self, host: &mut H) -> Result<(), NvStatus>;
   911	}
   912	
   913	/// Payloads of the two init RPCs (`GspSystemInfo`, packed registry table).
   914	#[derive(Clone, Copy, Debug)]
   915	pub struct R595InitRpcs<'a> {
   916	    pub system_info: &'a [u8],
   917	    pub registry: &'a [u8],
   918	}
   919	
   920	/// Steps 3–6, after [`prepare_r595_boot_memory`] and the WPR metadata are in place.
   921	#[inline(never)]
   922	#[allow(clippy::too_many_arguments)]
   923	pub fn execute_gsp_boot_r595<H: SequencerHost>(
   924	    host: &mut H,
   925	    bootstrap: &mut impl R595Bootstrap<H>,
   926	    init_rpcs: R595InitRpcs<'_>,
   927	    q: &mut GspRpcQueue,
   928	    mem: &mut (impl QueueMem + ?Sized),
   929	    layout: &SharedQueueLayout,
   930	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   931	    polls: R595Polls,
   932	) -> Result<R595InitDone, NvStatus> {
   933	    let mut step = R595Step::Start;
   934	    execute_gsp_boot_r595_traced(
   935	        host, bootstrap, init_rpcs, q, mem, layout, elem, polls, &mut step,
   936	    )
   937	}
   938	
   939	/// Where [`execute_gsp_boot_r595_traced`] was when it returned (the failing step on error).
   940	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   941	#[repr(u32)]
   942	pub enum R595Step {
   943	    #[default]
   944	    Start = 1,
   945	    SendSystemInfo = 2,
   946	    SendRegistry = 3,
   947	    ConfirmRunning = 4,
   948	    LinkStatusQueue = 5,
   949	    WaitInitDone = 6,
   950	    Done = 7,
   951	}
   952	
   953	/// [`execute_gsp_boot_r595`] that also reports the step it reached, so a failure can be
   954	/// attributed without a debugger (attempt-1 analysis).
   955	#[inline(never)]
   956	#[allow(clippy::too_many_arguments)]
   957	pub fn execute_gsp_boot_r595_traced<H: SequencerHost>(
   958	    host: &mut H,
   959	    bootstrap: &mut impl R595Bootstrap<H>,
   960	    init_rpcs: R595InitRpcs<'_>,
   961	    q: &mut GspRpcQueue,
   962	    mem: &mut (impl QueueMem + ?Sized),
   963	    layout: &SharedQueueLayout,
   964	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   965	    polls: R595Polls,
   966	    step: &mut R595Step,
   967	) -> Result<R595InitDone, NvStatus> {
   968	    *step = R595Step::Start;
   969	    bootstrap.start(host)?;
   970	    *step = R595Step::SendSystemInfo;
   971	    // `kgspSendInitRpcs`: both asynchronous, RPC sequence 0.
   972	    send_rpc_r595(
   973	        host,
   974	        q,
   975	        mem,
   976	        elem,
   977	        func::GSP_SET_SYSTEM_INFO,
   978	        init_rpcs.system_info,
   979	        0,
   980	        polls.send,
   981	    )?;
   982	    // `rpcSetRegistry_v17_00`: a table larger than one RPC goes out as
   983	    // `_issueRpcAsyncLarge` (first record + CONTINUATION_RECORDs, counted sequences).
   984	    let mut rpc_sequence = 0u32;
   985	    *step = R595Step::SendRegistry;
   986	    send_rpc_large_r595(
   987	        host,
   988	        q,
   989	        mem,
   990	        elem,
   991	        func::SET_REGISTRY,
   992	        init_rpcs.registry,
   993	        &mut rpc_sequence,
   994	        polls.send,
   995	    )?;
   996	    *step = R595Step::ConfirmRunning;
   997	    bootstrap.confirm_running(host)?;
   998	    *step = R595Step::LinkStatusQueue;
   999	    link_status_queue_r595(host, q, mem, layout, polls.link)?;
  1000	    *step = R595Step::WaitInitDone;
  1001	    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
  1002	    done.next_rpc_sequence = rpc_sequence;
  1003	    *step = R595Step::Done;
  1004	    Ok(done)
  1005	}
  1006	
  1007	/// Words of [`r595_failure_snapshot`].
  1008	pub const R595_SNAPSHOT_WORDS: usize = 25;
  1009	
  1010	/// Read-only evidence after a failed R595 boot step, in note order:
  1011	/// step, status, MAILBOX0, MAILBOX1, RISCV_CPUCTL, HWCFG2, GSP-FMC error scratch, FSP boot
  1012	/// scratch, then the queue element in `elem` (the last one sent or received): element
  1013	/// `seqNum`, `elemCount`, RPC `header_version`, `length`, `function`, `rpc_result`
  1014	/// (shared TX/RX scratch: it may be the last record sent, or one already consumed), then
  1015	/// the queue state: `last_rx_reject`, the four `MsgqEndpoint::pointers`, records received,
  1016	/// the last [`RX_HISTORY`] received RPC functions (oldest first), and the unserviced
  1017	/// host-service requests (`count << 16 | function`).
  1018	/// An unreadable register reads as 0xffff_ffff.
  1019	pub fn r595_failure_snapshot<H: SequencerHost>(
  1020	    h: &mut H,
  1021	    step: R595Step,
  1022	    status: NvStatus,
  1023	    elem: &[u8; ELEMENT_BUF_BYTES],
  1024	    q: &GspRpcQueue,
  1025	) -> [u32; R595_SNAPSHOT_WORDS] {
  1026	    use super::gsp_boot_gb20x::{NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR, NV_PGSP_FALCON_MAILBOX1};
  1027	    let mut rd = |a: u32| h.read32(a).unwrap_or(u32::MAX);
  1028	    let w = |o: usize| u32::from_le_bytes([elem[o], elem[o + 1], elem[o + 2], elem[o + 3]]);
  1029	    let ptr = q.msgq.pointers();
  1030	    // Ring slot of the i-th oldest of the last RX_HISTORY records.
  1031	    let hist = |i: usize| (q.rx_records as usize + i) % RX_HISTORY;
  1032	    [
  1033	        step as u32,
  1034	        status.0,
  1035	        rd(NV_PGSP_FALCON_MAILBOX0),
  1036	        rd(NV_PGSP_FALCON_MAILBOX1),
  1037	        rd(NV_PGSP_RISCV_CPUCTL),
  1038	        rd(super::gsp_fsp::NV_PGSP_FALCON_HWCFG2),
  1039	        rd(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR),
  1040	        rd(super::gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202),
  1041	        w(0x24),
  1042	        w(0x28),
  1043	        w(RPC_OFF),
  1044	        w(RPC_OFF + 8),
  1045	        w(RPC_OFF + 12),
  1046	        w(RPC_OFF + 16),
  1047	        q.last_rx_reject,
  1048	        ptr[0],
  1049	        ptr[1],
  1050	        ptr[2],
  1051	        ptr[3],
  1052	        q.rx_records,
  1053	        q.rx_history[hist(0)],
  1054	        q.rx_history[hist(1)],
  1055	        q.rx_history[hist(2)],
  1056	        q.rx_history[hist(3)],
  1057	        q.rpc_diag[diag::LOAD_EXEC],
  1058	    ]
  1059	}
  1060	
  1061	/// Largest RPC (header + payload) one queue message carries: `gspMsgQueueGetMaxRpcSize`
  1062	/// = `queueElementSizeMax - queueElementHdrSize`.
  1063	pub const MAX_RPC_BYTES: usize = ELEMENT_BUF_BYTES - RPC_OFF;
  1064	
  1065	/// `_issueRpcAsync` / `_issueRpcAsyncLarge`. A payload that fits one message is sent with
  1066	/// RPC sequence 0 (`rpcSendMessage(pSequence = NULL)`) and leaves `sequence` alone.
  1067	/// Otherwise the first record carries `function` and the first `MAX_RPC_BYTES - header`
  1068	/// payload bytes, then `CONTINUATION_RECORD` (71) messages carry the rest; every record
  1069	/// takes `*sequence` and increments it (`pRpc->sequence++`).
  1070	#[inline(never)]

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '65,105p;2420,2500p;2505,2905p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    65	/// run size is only an allocator choice: this keeps the ~30 MB `.fwimage` from ever needing a
    66	/// single contiguous allocation while staying far below the per-context DMA slot count.
    67	const GSP_RADIX3_CHUNK_BYTES: u64 = 0x20_0000;
    68	/// Runs of firmware data at [`GSP_RADIX3_CHUNK_BYTES`]: 80 MiB. 595.99.02's
    69	/// `gsp_ga10x.bin` carries a 72.8 MB `.fwimage` (35 runs), so the former 32 refused it.
    70	const GSP_RADIX3_MAX_CHUNKS: usize = 40;
    71	const GSP_DEFAULT_FB_SIZE: u64 = 16u64 << 30;
    72	const GSP_BOOT_POLL_ITERS: u32 = 100_000;
    73	const GSP_RPC_POLL_ITERS: u32 = 100_000;
    74	const REG_PFB_CSTATUS: u32 = 0x0010_0ce0;
    75	const MAX_GSP_SESSIONS: usize = 8;
    76	
    77	const NOTE_GSP_STAGE: u32 = 0x4753_0001;
    78	const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
    79	const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
    80	const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
    81	const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
    82	/// R595 boot-path unload: bit 0 HALTED observed, bit 1 processor suspended.
    83	const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
    84	/// Post-INIT_DONE RPCs: +0 FB MiB, +1 internal client handle, +2 failure status,
    85	/// +3 negotiated VGX version (major << 8 | minor).
    86	const NOTE_GSP_STATIC_INFO: u32 = 0x4753_0020;
    87	/// GB20x FSP start failure evidence (`Gb20xDiag`), one note per field.
    88	const NOTE_GB20X_DIAG: u32 = 0x4753_0010;
    89	
    90	static mut GSP_ABI: GspAbiVersion = DEFAULT_GSP_ABI;
    91	
    92	/// Sets the active GSP-RM wire protocol ABI (`620` -> `R620` MCTP+NVDM, `580` -> `R580` legacy).
    93	pub fn set_gsp_abi(abi: GspAbiVersion) {
    94	    unsafe {
    95	        *ptr::addr_of_mut!(GSP_ABI) = abi;
    96	    }
    97	}
    98	
    99	/// Returns the active GSP-RM wire protocol ABI (default: `GspAbiVersion::R620` = `620.70.06`).
   100	pub fn gsp_abi() -> GspAbiVersion {
   101	    unsafe { *ptr::addr_of!(GSP_ABI) }
   102	}
   103	
   104	extern "C" {
   105	    fn nv_rs_firmware_request(
  2420	    ws.r595_registry_len = gsp_registry_595::encode_stock_registry_595(
  2421	        &gsp_registry_595::NV_PARMS_595_DEFAULTS,
  2422	        &mut ws.r595_registry,
  2423	    )
  2424	    .ok_or(-22)?;
  2425	    Ok(())
  2426	}
  2427	
  2428	/// Logs a failed GB20x FSP start: stage, status, then the captured registers. A failure
  2429	/// after the secure-boot stage leaves the GPU needing a function-level reset.
  2430	#[inline(never)]
  2431	fn note_gb20x_diag(pci: *mut core::ffi::c_void, d: &nv_rs_core::gpu::gsp_boot_gb20x::Gb20xDiag) {
  2432	    let fields = [
  2433	        d.stage as u32,
  2434	        d.status,
  2435	        d.fsp_boot_scratch,
  2436	        d.fmc_error,
  2437	        d.mailbox0,
  2438	        d.mailbox1,
  2439	        d.hwcfg2,
  2440	        d.riscv_cpuctl,
  2441	    ];
  2442	    for (i, v) in fields.iter().enumerate() {
  2443	        unsafe { nv_rs_bringup_note(pci, NOTE_GB20X_DIAG + i as u32, *v) };
  2444	    }
  2445	}
  2446	
  2447	/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
  2448	/// `r595_failure_snapshot` order.
  2449	const NOTE_R595_FAILURE: u32 = 0x4753_0030;
  2450	
  2451	#[inline(never)]
  2452	fn note_r595_failure(
  2453	    pci: *mut core::ffi::c_void,
  2454	    host: &mut R595Host<'_>,
  2455	    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
  2456	    status: NvStatus,
  2457	    elem: &[u8; nv_rs_core::gpu::gsp_msgq::ELEMENT_BUF_BYTES],
  2458	    q: &GspRpcQueue,
  2459	    fsp_pkt: &[u8; nv_rs_core::gpu::gsp_fsp::FSP_PACKET_BYTES],
  2460	) {
  2461	    let words =
  2462	        nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(host, step, status, elem, q);
  2463	    for (i, v) in words.iter().enumerate() {
  2464	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
  2465	    }
  2466	    // What FSP last answered (after a successful COT exchange nothing else talks to FSP
  2467	    // before this point): NVDM type, taskId, commandNvdmType, errorCode.
  2468	    let fsp = nv_rs_core::gpu::gsp_fsp::last_response_fields(fsp_pkt);
  2469	    let base = NOTE_R595_FAILURE + words.len() as u32;
  2470	    for (i, v) in fsp.iter().enumerate() {
  2471	        unsafe { nv_rs_bringup_note(pci, base + i as u32, *v) };
  2472	    }
  2473	    // Boot-event evidence (`gsp_boot_r595::diag`): host-service requests and the first
  2474	    // OS_ERROR_LOG with its text, at notes 0x47530050..63.
  2475	    for (i, v) in q.rpc_diag.iter().enumerate() {
  2476	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_BOOT_EVENTS + i as u32, *v) };
  2477	    }
  2478	}
  2479	
  2480	const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
  2481	
  2482	/// FSP start memory (`kgspPrepareForBootstrap_GH100`): the GSP-FMC image (mapped and
  2483	/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
  2484	/// page. No sysmem FRTS: `PF_KERNEL_ONLY` disables it. The params page points pointing at the WPR meta
  2485	/// (cached sysmem → coherent target) and the LibOS init args (uncached → non-coherent),
  2486	/// as `_kgspMemdescToDmaTarget` maps them. `regkeys` is 0: no CC, no NVLink encryption.
  2487	#[inline(never)]
  2488	fn prepare_r595_fsp_dma(
  2489	    ws: &mut GspWorkspace,
  2490	    dma: &mut LinuxDma,
  2491	    fw_family: GspFirmwareChipFamily,
  2492	) -> Result<(), i32> {
  2493	    use nv_rs_core::gpu::gsp_fsp::{GspDmaTarget, GspFmcBootParams};
  2494	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2495	    let image_alloc = (fmc.image.len() as u64).next_multiple_of(0x1000);
  2496	    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
  2497	    ws.r595_fmc_params = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2498	    let img = ws.r595_fmc_image.as_ref().ok_or(-12)?;
  2499	    unsafe { dma.write_backing(&img.backing, 0, fmc.image) }.map_err(|e| e.0)?;
  2500	    dma.flush_backing(&img.backing).map_err(|e| e.0)?;
  2505	        wpr_meta_target: GspDmaTarget::CoherentSystem,
  2506	        wpr_meta_size: 256, // sizeof(GspFwWprMeta)
  2507	        wpr_meta_offset: wpr,
  2508	        libos_args_target: GspDmaTarget::NoncoherentSystem,
  2509	        libos_args_offset: libos,
  2510	    }
  2511	    .encode(&mut ws.r595_fmc_params_page);
  2512	    let params = ws.r595_fmc_params.as_ref().ok_or(-12)?;
  2513	    unsafe { dma.write_backing(&params.backing, 0, &ws.r595_fmc_params_page) }.map_err(|e| e.0)?;
  2514	    dma.flush_backing(&params.backing).map_err(|e| e.0)?;
  2515	    Ok(())
  2516	}
  2517	
  2518	/// `gsp_abi=595` boot (`nv_rs_core::gpu::gsp_boot_r595`). Refused with `-EOPNOTSUPP`
  2519	/// before any allocation while no bootstrap exists for the chip
  2520	/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
  2521	/// because R595 has no live RPC session yet (level >= 9 then reports `-EOPNOTSUPP`). If
  2522	/// the engine cannot be confirmed stopped, the buffers are kept (a device may still DMA
  2523	/// into them) and `-EIO` is returned.
  2524	#[inline(never)]
  2525	fn boot_gsp_rm_r595(
  2526	    lease: &GpuLease,
  2527	    boot_id: BootId,
  2528	    fw_family: GspFirmwareChipFamily,
  2529	    family: ArchFamily,
  2530	    loaded: &LoadedGspFirmware,
  2531	    level: u32,
  2532	) -> Result<(), i32> {
  2533	    let pci = lease.pci_token();
  2534	    let Some(class) = GspBootstrapClass::from_fw_family(fw_family) else {
  2535	        return Err(-95);
  2536	    };
  2537	    let _ = class;
  2538	    if !r595_bootstrap_available(fw_family) {
  2539	        return Err(-95);
  2540	    }
  2541	    // A previous boot left memory the device may still address: never re-enable mastering
  2542	    // or boot again until the GPU has been reset (stock marks it for recovery as well).
  2543	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  2544	    if r595_recovery_required(gpu_id) {
  2545	        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
  2546	    }
  2547	    // Every failure from here on may park the workspace and DMA context. Admit the boot
  2548	    // only if a parking slot is free, so a park never falls into the overflow path that
  2549	    // forgets its owner (Codex K3). The boot claim keeps it free until the boot returns.
  2550	    if !r595_park_slot_free() {
  2551	        return Err(-16);
  2552	    }
  2553	    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
  2554	    // anything is booted (the boot claim keeps it free until install).
  2555	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
  2556	        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
  2557	        if !pool.sessions.iter().any(|s| !s.active) {
  2558	            return Err(-12);
  2559	        }
  2560	    }
  2561	    let layout = SharedQueueLayout::silicon_default();
  2562	    let mut ws = HeapWorkspace::allocate()?;
  2563	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2564	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2565	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2566	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2567	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2568	    if let Err(e) = prepared {
  2569	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2570	        return Err(e);
  2571	    }
  2572	
  2573	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2574	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2575	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2576	    // (stock marks it so), so the latch is set even though nothing was published.
  2577	    let admitted = (|| {
  2578	        let mut guard = unsafe { lease.lock_register_io() }?;
  2579	        let mut probe = R595Host {
  2580	            regs: &mut guard,
  2581	            reg_save_area: [0; 8],
  2582	        };
  2583	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2584	            &mut probe,
  2585	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2586	        )
  2587	        .map_err(|e| {
  2588	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2589	                r595_latch_recovery(gpu_id);
  2590	            }
  2591	            status_errno(e)
  2592	        })
  2593	    })();
  2594	    if let Err(e) = admitted {
  2595	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2596	        return Err(e);
  2597	    }
  2598	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2599	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2600	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2601	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2602	        return Err(-5);
  2603	    }
  2604	    let mut touched = false;
  2605	    let mut cot_sent = false;
  2606	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2607	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  2608	    let mut halted = false;
  2609	    let mut clock_boost = false;
  2610	    let res = (|| {
  2611	        let mut guard = unsafe { lease.lock_register_io() }?;
  2612	        {
  2613	            let mut probe = R595Host {
  2614	                regs: &mut guard,
  2615	                reg_save_area: [0; 8],
  2616	            };
  2617	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  2618	            let st = ws.as_mut();
  2619	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  2620	                &mut probe,
  2621	                &mut st.r595_fsp_pkt,
  2622	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2623	            );
  2624	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  2625	                clock_boost as u8;
  2626	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  2627	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  2628	                .map_err(status_errno)?;
  2629	        }
  2630	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  2631	            // An unreadable FB-size register must not size the WPR heap.
  2632	            match guard.read(a) {
  2633	                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
  2634	                _ => Err(NvStatus(0x40)),
  2635	            }
  2636	        })
  2637	        .map_err(status_errno)?;
  2638	        let state = ws.as_mut();
  2639	        let payload = payload_boot_dma(state)?;
  2640	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  2641	        let cfg = GspBootConfig {
  2642	            boot_id,
  2643	            fb_size,
  2644	            wpr_meta_dma: wpr.mapping.address,
  2645	            radix3_elf_dma: payload.0,
  2646	            bootloader_dma: payload.3 .0,
  2647	            bootloader_size: payload.3 .1,
  2648	            signature_dma: payload.1,
  2649	            crash_report_dma: payload.2,
  2650	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
  2651	            ring_pages: GSP_RING_PAGES,
  2652	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  2653	            confidential_compute: false,
  2654	        };
  2655	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  2656	            .map_err(status_errno)?;
  2657	        state
  2658	            .wpr_meta
  2659	            .write_le_bytes(&mut state.wpr_bytes)
  2660	            .ok_or(-22)?;
  2661	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  2662	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  2663	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  2664	        let mut mem = DmaQueueMem {
  2665	            dma: &mut dma,
  2666	            buf: state.r595_queue.as_ref(),
  2667	            pages: &state.r595_queue_pages,
  2668	            len: layout.total_bytes() as usize,
  2669	        };
  2670	        let mut host = R595Host {
  2671	            regs: &mut guard,
  2672	            reg_save_area: [0; 8],
  2673	        };
  2674	        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
  2675	            system_info: &state.r595_sysinfo,
  2676	            registry: &state.r595_registry[..state.r595_registry_len],
  2677	        };
  2678	        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
  2679	            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
  2680	            fmc_hash384: fmc.hash384,
  2681	            fmc_signature: fmc.signature,
  2682	            fmc_public_key: fmc.public_key,
  2683	            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
  2684	            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
  2685	            app_version: 0,
  2686	            clock_boost_supported: clock_boost,
  2687	            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
  2688	        };
  2689	        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
  2690	            inp,
  2691	            pkt: &mut state.r595_fsp_pkt,
  2692	            cot: &mut state.r595_cot,
  2693	            touched: false,
  2694	            diag: Default::default(),
  2695	            cot_sent: false,
  2696	        };
  2697	        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
  2698	        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
  2699	            &mut host,
  2700	            &mut bootstrap,
  2701	            rpcs,
  2702	            &mut state.r595_q,
  2703	            &mut mem,
  2704	            &layout,
  2705	            &mut state.r595_elem,
  2706	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  2707	            &mut step,
  2708	        );
  2709	        if let Err(e) = ran {
  2710	            // Which step failed, its raw status, the GSP/FSP registers and the queue element
  2711	            // in hand (attempt-1 analysis: a post-COT failure left no other evidence).
  2712	            note_r595_failure(
  2713	                pci,
  2714	                &mut host,
  2715	                step,
  2716	                e,
  2717	                &state.r595_elem,
  2718	                &state.r595_q,
  2719	                &*bootstrap.pkt,
  2720	            );
  2721	        }
  2722	        touched = bootstrap.touched;
  2723	        cot_sent = bootstrap.cot_sent;
  2724	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  2725	            note_gb20x_diag(pci, &bootstrap.diag);
  2726	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  2727	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  2728	                r595_latch_recovery(gpu_id);
  2729	            }
  2730	        }
  2731	        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
  2732	            r595_latch_recovery(gpu_id);
  2733	        }
  2734	        let done = ran.map_err(status_errno)?;
  2735	        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
  2736	        if done.reset_required_events != 0 {
  2737	            r595_latch_recovery(gpu_id);
  2738	        }
  2739	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  2740	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  2741	        // rest, as stock does; the unload below runs either way.
  2742	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  2743	            sequence: done.next_rpc_sequence,
  2744	            fatal: false,
  2745	        };
  2746	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  2747	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  2748	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  2749	            &mut host,
  2750	            &mut state.r595_q,
  2751	            &mut mem,
  2752	            &mut state.r595_elem,
  2753	            &mut rpc,
  2754	            &mut state.r595_guest_info,
  2755	            send,
  2756	            reply,
  2757	        )
  2758	        .and_then(|(major, minor)| {
  2759	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  2760	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  2761	                &mut host,
  2762	                &mut state.r595_q,
  2763	                &mut mem,
  2764	                &mut state.r595_elem,
  2765	                &mut rpc,
  2766	                send,
  2767	                reply,
  2768	                &mut state.r595_static_info,
  2769	            )
  2770	        });
  2771	        let info = &state.r595_static_info;
  2772	        match &post_init {
  2773	            Ok(()) => unsafe {
  2774	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  2775	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  2776	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  2777	            },
  2778	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  2779	        }
  2780	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  2781	            keep = Some(rpc);
  2782	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  2783	            return Ok(());
  2784	        }
  2785	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  2786	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  2787	        // awaited. A clean halt lets the buffers go back.
  2788	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  2789	            &mut host,
  2790	            &mut state.r595_q,
  2791	            &mut mem,
  2792	            &mut state.r595_elem,
  2793	            &mut rpc,
  2794	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  2795	        );
  2796	        halted = unloaded.halted;
  2797	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  2798	        // halt still lets the buffers go, but the reset requirement must outlive them.
  2799	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  2800	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  2801	            r595_latch_recovery(gpu_id);
  2802	        }
  2803	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  2804	        // the suspend / HALTED observations (bit 1 / bit 0).
  2805	        unsafe {
  2806	            nv_rs_bringup_note(
  2807	                pci,
  2808	                NOTE_GSP_UNLOAD,
  2809	                match unloaded.status {
  2810	                    Ok(()) => 0,
  2811	                    Err(s) => 0x8000_0000 | s.0,
  2812	                },
  2813	            );
  2814	            nv_rs_bringup_note(
  2815	                pci,
  2816	                NOTE_GSP_UNLOAD_STATE,
  2817	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  2818	            );
  2819	        }
  2820	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  2821	        // follows does not replace it.
  2822	        post_init.map_err(status_errno)?;
  2823	        unloaded.status.map_err(status_errno)?;
  2824	        unsafe {
  2825	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  2826	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  2827	        }
  2828	        Ok(())
  2829	    })();
  2830	
  2831	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  2832	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  2833	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  2834	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  2835	    if let (Some(rpc), Ok(())) = (keep, &res) {
  2836	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  2837	        return Ok(());
  2838	    }
  2839	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  2840	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  2841	    // stock attempts it and only logs a failure.
  2842	    if clock_boost {
  2843	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  2844	            let mut host = R595Host {
  2845	                regs: &mut guard,
  2846	                reg_save_area: [0; 8],
  2847	            };
  2848	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  2849	                &mut host,
  2850	                &mut ws.as_mut().r595_fsp_pkt,
  2851	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2852	            )
  2853	            .is_err()
  2854	            {
  2855	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  2856	            }
  2857	        }
  2858	    }
  2859	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  2860	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  2861	    let _ = touched;
  2862	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  2863	        cot_sent,
  2864	        halted,
  2865	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  2866	        cot_sent && !halted && stop_gsp_engine(lease, family),
  2867	    );
  2868	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  2869	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  2870	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  2871	        if !retire_r595(gpu_id, pci, ws, dma) {
  2872	            return Err(res.err().unwrap_or(-5));
  2873	        }
  2874	    } else {
  2875	        // The COT may have been published and the halt is unconfirmed: contain (no new
  2876	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  2877	        // BME clear is noted; the memory stays owned either way.
  2878	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2879	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2880	        }
  2881	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  2882	        park_r595(gpu_id, ws, dma, true);
  2883	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  2884	        return Err(res.err().unwrap_or(-5));
  2885	    }
  2886	    match res {
  2887	        // Without a live R595 session the boot was torn down again.
  2888	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  2889	        other => other,
  2890	    }
  2891	}
  2892	
  2893	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  2894	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
  2895	/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
  2896	/// at boot entry under the R595 boot claim.
  2897	#[inline(never)]
  2898	fn install_r595_session(
  2899	    gpu_id: u32,
  2900	    pci: *mut c_void,
  2901	    family: ArchFamily,
  2902	    ws: HeapWorkspace,
  2903	    dma: LinuxDma,
  2904	    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
  2905	    clock_boost: bool,

exec
/bin/bash -lc 'S=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; nl -ba "$S/src/kernel/gpu/gsp/kernel_gsp.c" | sed -n '"'4791,5060p'; nl -ba \""'$S/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c" | sed -n '"'455,575p'; nl -ba \""'$S/arch/nvalloc/common/inc/fsp/nvdm_payload_cmd_response.h" | tail -23; nl -ba "$S/generated/g_rpc-structures.h" | sed -n '"'1620,1632p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
  5021	        //
  5022	        // _kgspBootGspRm() may temporarily release locks to facilitate parallel GSP bootstrap on
  5023	        // other GPUs. It is responsible for reacquiring them in the proper order. If there is a
  5024	        // failure to reacquire locks, it is unsafe to continue, regardless of the initialization
  5025	        // status - so we return immediately here, rather attempting cleanup.
  5026	        //
  5027	        // Note: _kgspBootGspRm() is structured such that gpusLockedMask will always be 0 (no GPU
  5028	        //       locks held) if the API lock is not held upon return.
  5029	        //
  5030	        NV_ASSERT_OR_RETURN(rmapiLockIsOwner() && (gpusLockedMask != 0),
  5031	                            NV_ERR_INVALID_LOCK_STATE);
  5032	    } while (bRetry && (pKernelGsp->bootAttempts < maxGspBootAttempts));
  5033	
  5034	    if (status != NV_OK)
  5035	    {
  5036	        if (status == NV_ERR_INSUFFICIENT_POWER)
  5037	        {
  5038	            OBJSYS *pSys = SYS_GET_INSTANCE();
  5039	            OBJGPUMGR *pGpuMgr = SYS_GET_GPUMGR(pSys);
  5040	
  5041	            pGpuMgr->powerDisconnectedGpuBus[pGpuMgr->powerDisconnectedGpuCount++] = gpuGetBus(pGpu);
  5042	        }
  5043	
  5044	        if (pKernelGsp->bootAttempts >= maxGspBootAttempts)
  5045	        {
  5046	            NV_PRINTF(LEVEL_ERROR, "Max GSP-RM boot attempts exceeded: %u/%u\n",
  5047	                      pKernelGsp->bootAttempts, maxGspBootAttempts);
  5048	        }
  5049	
  5050	        //
  5051	        // Ignore return value - a crash report may have already been consumed,
  5052	        // this is just here as a last attempt to report boot issues that might
  5053	        // have escaped prior checks.
  5054	        //
  5055	        (void)kgspHealthCheck_HAL(pGpu, pKernelGsp);
  5056	        goto done;
  5057	    }
  5058	
  5059	    // at this point we should be able to exchange RPCs with RM offload task
  5060	    NV_RM_RPC_SET_GUEST_SYSTEM_INFO(pGpu, status);
   455	
   456	    return NV_OK;
   457	}
   458	
   459	/*!
   460	 * @brief Process NVDM payload
   461	 *
   462	 * @param[in] pGpu       OBJGPU pointer
   463	 * @param[in] pKernelFsp KernelFsp pointer
   464	 * @param[in] pBuffer    Buffer containing packet data
   465	 * @param[in] Size       Buffer size
   466	 *
   467	 * @return NV_OK or NV_ERR_NOT_SUPPORTED
   468	 */
   469	NV_STATUS
   470	kfspProcessNvdmMessage_GH100
   471	(
   472	    OBJGPU    *pGpu,
   473	    KernelFsp *pKernelFsp,
   474	    NvU8      *pBuffer,
   475	    NvU32      size
   476	)
   477	{
   478	    NvU8 nvdmType;
   479	    NV_STATUS status = NV_OK;
   480	
   481	    nvdmType = pBuffer[0];
   482	
   483	    switch (nvdmType)
   484	    {
   485	        case NVDM_TYPE_FSP_RESPONSE:
   486	        case NVDM_TYPE_SMBPBI:
   487	            status = kfspProcessCommandResponse_HAL(pGpu, pKernelFsp, pBuffer, size);
   488	            break;
   489	        default:
   490	            NV_PRINTF(LEVEL_ERROR, "Unknown or unsupported NVDM type received: 0x%0x\n",
   491	                      nvdmType);
   492	            status = NV_ERR_NOT_SUPPORTED;
   493	            break;
   494	    }
   495	
   496	    return status;
   497	}
   498	
   499	/*!
   500	 * @brief Process FSP command response
   501	 *
   502	 * @param[in] pGpu       OBJGPU pointer
   503	 * @param[in] pKernelFsp KernelFsp pointer
   504	 * @param[in] pBuffer    Buffer containing packet data
   505	 * @param[in] Size       Buffer size
   506	 *
   507	 * @return NV_OK or NV_ERR_INVALID_DATA
   508	 */
   509	NV_STATUS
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
   558	static NV_STATUS
   559	_kfspConfigEmemc_GH100
   560	(
   561	    OBJGPU    *pGpu,
   562	    KernelFsp *pKernelFsp,
   563	    NvU32      offset,
   564	    NvBool     bAincw,
   565	    NvBool     bAincr
   566	)
   567	{
   568	    NvU32 offsetBlks;
   569	    NvU32 offsetDwords;
   570	    NvU32 reg32 = 0;
   571	
   572	    //
   573	    // EMEMC offset is encoded in terms of blocks and DWORD offset
   574	    // within a block, so calculate each.
   575	    //
    22	 */
    23	
    24	/*
    25	 * @file  nvdm_payload_cmd_response.h
    26	 * @brief Header file containing the definition for the
    27	 *        NVDM_PAYLOAD_COMMAND_RESPONSE structure, which
    28	 *        is required for SMBPBI-specific payloads and needs
    29	 *        to be visible by bothe the PMU and the driver sides.
    30	 */
    31	
    32	#ifndef _NVDM_PAYLOAD_CMD_RESPONSE_H
    33	#define _NVDM_PAYLOAD_CMD_RESPONSE_H
    34	
    35	#pragma pack(1)
    36	typedef struct
    37	{
    38	    NvU32 taskId;
    39	    NvU32 commandNvdmType;
    40	    NvU32 errorCode;
    41	} NVDM_PAYLOAD_COMMAND_RESPONSE;
    42	#pragma pack()
    43	
    44	#endif // _NVDM_PAYLOAD_CMD_RESPONSE_H
  1620	typedef rpc_rc_triggered_v17_02 rpc_rc_triggered_v;
  1621	
  1622	typedef struct rpc_os_error_log_v17_00
  1623	{
  1624	    NvU32      exceptType;
  1625	    NvU32      preemptiveRemovalPreviousXid;
  1626	    NvU32      runlistId;
  1627	    NvU32      chid;
  1628	    char       errString[0x100];
  1629	} rpc_os_error_log_v17_00;
  1630	
  1631	typedef rpc_os_error_log_v17_00 rpc_os_error_log_v;
  1632	

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2450,2483p;2645,2840p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2450	
  2451	#[inline(never)]
  2452	fn note_r595_failure(
  2453	    pci: *mut core::ffi::c_void,
  2454	    host: &mut R595Host<'_>,
  2455	    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
  2456	    status: NvStatus,
  2457	    elem: &[u8; nv_rs_core::gpu::gsp_msgq::ELEMENT_BUF_BYTES],
  2458	    q: &GspRpcQueue,
  2459	    fsp_pkt: &[u8; nv_rs_core::gpu::gsp_fsp::FSP_PACKET_BYTES],
  2460	) {
  2461	    let words =
  2462	        nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(host, step, status, elem, q);
  2463	    for (i, v) in words.iter().enumerate() {
  2464	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
  2465	    }
  2466	    // What FSP last answered (after a successful COT exchange nothing else talks to FSP
  2467	    // before this point): NVDM type, taskId, commandNvdmType, errorCode.
  2468	    let fsp = nv_rs_core::gpu::gsp_fsp::last_response_fields(fsp_pkt);
  2469	    let base = NOTE_R595_FAILURE + words.len() as u32;
  2470	    for (i, v) in fsp.iter().enumerate() {
  2471	        unsafe { nv_rs_bringup_note(pci, base + i as u32, *v) };
  2472	    }
  2473	    // Boot-event evidence (`gsp_boot_r595::diag`): host-service requests and the first
  2474	    // OS_ERROR_LOG with its text, at notes 0x47530050..63.
  2475	    for (i, v) in q.rpc_diag.iter().enumerate() {
  2476	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_BOOT_EVENTS + i as u32, *v) };
  2477	    }
  2478	}
  2479	
  2480	const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
  2481	
  2482	/// FSP start memory (`kgspPrepareForBootstrap_GH100`): the GSP-FMC image (mapped and
  2483	/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
  2645	            radix3_elf_dma: payload.0,
  2646	            bootloader_dma: payload.3 .0,
  2647	            bootloader_size: payload.3 .1,
  2648	            signature_dma: payload.1,
  2649	            crash_report_dma: payload.2,
  2650	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
  2651	            ring_pages: GSP_RING_PAGES,
  2652	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  2653	            confidential_compute: false,
  2654	        };
  2655	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  2656	            .map_err(status_errno)?;
  2657	        state
  2658	            .wpr_meta
  2659	            .write_le_bytes(&mut state.wpr_bytes)
  2660	            .ok_or(-22)?;
  2661	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  2662	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  2663	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  2664	        let mut mem = DmaQueueMem {
  2665	            dma: &mut dma,
  2666	            buf: state.r595_queue.as_ref(),
  2667	            pages: &state.r595_queue_pages,
  2668	            len: layout.total_bytes() as usize,
  2669	        };
  2670	        let mut host = R595Host {
  2671	            regs: &mut guard,
  2672	            reg_save_area: [0; 8],
  2673	        };
  2674	        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
  2675	            system_info: &state.r595_sysinfo,
  2676	            registry: &state.r595_registry[..state.r595_registry_len],
  2677	        };
  2678	        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
  2679	            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
  2680	            fmc_hash384: fmc.hash384,
  2681	            fmc_signature: fmc.signature,
  2682	            fmc_public_key: fmc.public_key,
  2683	            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
  2684	            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
  2685	            app_version: 0,
  2686	            clock_boost_supported: clock_boost,
  2687	            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
  2688	        };
  2689	        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
  2690	            inp,
  2691	            pkt: &mut state.r595_fsp_pkt,
  2692	            cot: &mut state.r595_cot,
  2693	            touched: false,
  2694	            diag: Default::default(),
  2695	            cot_sent: false,
  2696	        };
  2697	        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
  2698	        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
  2699	            &mut host,
  2700	            &mut bootstrap,
  2701	            rpcs,
  2702	            &mut state.r595_q,
  2703	            &mut mem,
  2704	            &layout,
  2705	            &mut state.r595_elem,
  2706	            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
  2707	            &mut step,
  2708	        );
  2709	        if let Err(e) = ran {
  2710	            // Which step failed, its raw status, the GSP/FSP registers and the queue element
  2711	            // in hand (attempt-1 analysis: a post-COT failure left no other evidence).
  2712	            note_r595_failure(
  2713	                pci,
  2714	                &mut host,
  2715	                step,
  2716	                e,
  2717	                &state.r595_elem,
  2718	                &state.r595_q,
  2719	                &*bootstrap.pkt,
  2720	            );
  2721	        }
  2722	        touched = bootstrap.touched;
  2723	        cot_sent = bootstrap.cot_sent;
  2724	        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
  2725	            note_gb20x_diag(pci, &bootstrap.diag);
  2726	            // Either secure-boot wait timing out leaves the GPU needing a reset (stock).
  2727	            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
  2728	                r595_latch_recovery(gpu_id);
  2729	            }
  2730	        }
  2731	        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
  2732	            r595_latch_recovery(gpu_id);
  2733	        }
  2734	        let done = ran.map_err(status_errno)?;
  2735	        // A fatal event during the INIT_DONE wait: stock marks the GPU for reset (Codex L1).
  2736	        if done.reset_required_events != 0 {
  2737	            r595_latch_recovery(gpu_id);
  2738	        }
  2739	        // kgspInitRm: `SET_GUEST_SYSTEM_INFO`, then `GET_GSP_STATIC_INFO` (both
  2740	        // `_issueRpcAndWait`, counted sequences, shared fatal state). A failure skips the
  2741	        // rest, as stock does; the unload below runs either way.
  2742	        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
  2743	            sequence: done.next_rpc_sequence,
  2744	            fatal: false,
  2745	        };
  2746	        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
  2747	        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
  2748	        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
  2749	            &mut host,
  2750	            &mut state.r595_q,
  2751	            &mut mem,
  2752	            &mut state.r595_elem,
  2753	            &mut rpc,
  2754	            &mut state.r595_guest_info,
  2755	            send,
  2756	            reply,
  2757	        )
  2758	        .and_then(|(major, minor)| {
  2759	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 3, (major << 8) | minor) };
  2760	            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
  2761	                &mut host,
  2762	                &mut state.r595_q,
  2763	                &mut mem,
  2764	                &mut state.r595_elem,
  2765	                &mut rpc,
  2766	                send,
  2767	                reply,
  2768	                &mut state.r595_static_info,
  2769	            )
  2770	        });
  2771	        let info = &state.r595_static_info;
  2772	        match &post_init {
  2773	            Ok(()) => unsafe {
  2774	                // FB size in MiB and the internal client handle, as evidence of a live RM.
  2775	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO, (info.fb_length >> 20) as u32);
  2776	                nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 1, info.h_internal_client);
  2777	            },
  2778	            Err(e) => unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STATIC_INFO + 2, e.0) },
  2779	        }
  2780	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
  2781	            keep = Some(rpc);
  2782	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 4) }; // live session
  2783	            return Ok(());
  2784	        }
  2785	        // No live R595 session yet: unload right away (`kgspUnloadRm` →
  2786	        // `kgspTeardown_GH100`); after a fatal event no RPC is sent but the halt is still
  2787	        // awaited. A clean halt lets the buffers go back.
  2788	        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  2789	            &mut host,
  2790	            &mut state.r595_q,
  2791	            &mut mem,
  2792	            &mut state.r595_elem,
  2793	            &mut rpc,
  2794	            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  2795	        );
  2796	        halted = unloaded.halted;
  2797	        // PMU_HALTED / FORCED_DRIVER_SHUTDOWN: stock marks the GPU for reset. A confirmed
  2798	        // halt still lets the buffers go, but the reset requirement must outlive them.
  2799	        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
  2800	        if rpc.fatal || post_init == reset || unloaded.status == reset {
  2801	            r595_latch_recovery(gpu_id);
  2802	        }
  2803	        // The unload outcome on its own notes: RPC status (0 or 0x8000_0000 | status) and
  2804	        // the suspend / HALTED observations (bit 1 / bit 0).
  2805	        unsafe {
  2806	            nv_rs_bringup_note(
  2807	                pci,
  2808	                NOTE_GSP_UNLOAD,
  2809	                match unloaded.status {
  2810	                    Ok(()) => 0,
  2811	                    Err(s) => 0x8000_0000 | s.0,
  2812	                },
  2813	            );
  2814	            nv_rs_bringup_note(
  2815	                pci,
  2816	                NOTE_GSP_UNLOAD_STATE,
  2817	                u32::from(unloaded.suspended) << 1 | u32::from(unloaded.halted),
  2818	            );
  2819	        }
  2820	        // Stock (`kgspInitRm`): the post-init failure is the boot's error; the unload that
  2821	        // follows does not replace it.
  2822	        post_init.map_err(status_errno)?;
  2823	        unloaded.status.map_err(status_errno)?;
  2824	        unsafe {
  2825	            nv_rs_bringup_note(pci, NOTE_GSP_SEQ_CMDS, done.other_events);
  2826	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  2827	        }
  2828	        Ok(())
  2829	    })();
  2830	
  2831	    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
  2832	    // GH100+ (`kgspTeardown_GH100`) waits for the RISC-V core to halt after the unload
  2833	    // RPC; a GSP started under FSP COT cannot be falcon-reset, so `stop_gsp_engine` says
  2834	    // "not stopped" for Blackwell and the buffers are kept until a function-level reset.
  2835	    if let (Some(rpc), Ok(())) = (keep, &res) {
  2836	        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
  2837	        return Ok(());
  2838	    }
  2839	    // FSP state destroy: once the capability was reported, clock boost is turned off again
  2840	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '360,535p'; grep -nE 'note_boot_event|wait_for|pkt|diag' src/nvidia/src/gpu/gsp_boot_r595.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
   451	}
   452	
   453	/// Keeps boot-time evidence in the queue's diagnostic words, where it outlives a
   454	/// timed-out wait: unserviced host-service requests, and the first `OS_ERROR_LOG`
   455	/// (`rpc_os_error_log_v17_00`: exceptType, preemptiveRemovalPreviousXid, runlistId, chid,
   456	/// errString[0x100]), which stock logs as the Xid and its text.
   457	fn note_boot_event(
   458	    q: &mut GspRpcQueue,
   459	    rpc: RpcHeader,
   460	    plen: usize,
   461	    elem: &[u8; ELEMENT_BUF_BYTES],
   462	) {
   463	    let d = &mut q.rpc_diag;
   464	    match rpc.function {
   465	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   466	            let n = ((d[diag::LOAD_EXEC] >> 16) + 1).min(0xffff);
   467	            d[diag::LOAD_EXEC] = n << 16 | (rpc.function & 0xffff);
   468	        }
   469	        event::OS_ERROR_LOG => {
   470	            d[diag::OS_ERROR_COUNT] = d[diag::OS_ERROR_COUNT].saturating_add(1);
   471	            if d[diag::OS_ERROR_COUNT] == 1 {
   472	                let p = &elem[PAYLOAD_OFF..];
   473	                let w = |o: usize| {
   474	                    if o + 4 <= plen {
   475	                        u32::from_le_bytes([p[o], p[o + 1], p[o + 2], p[o + 3]])
   476	                    } else {
   477	                        0
   478	                    }
   479	                };
   480	                d[diag::OS_ERROR_EXCEPT] = w(0);
   481	                d[diag::OS_ERROR_PREV_XID] = w(4);
   482	                for i in 0..diag::OS_ERROR_TEXT_WORDS {
   483	                    d[diag::OS_ERROR_TEXT + i] = w(16 + 4 * i);
   484	                }
   485	            }
   486	        }
   487	        _ => {}
   488	    }
   489	}
   490	
   491	/// Upper bound of the final drain: the status queue holds at most this many messages.
   492	pub(crate) const FINAL_DRAIN_RECORDS: u32 = 64;
   493	
   494	/// One event during the INIT_DONE wait; `Some` ends the wait.
   495	fn init_done_event(
   496	    done: &mut R595InitDone,
   497	    rpc: RpcHeader,
   498	    plen: usize,
   499	    elem: &[u8; ELEMENT_BUF_BYTES],
   500	) -> Option<Result<R595InitDone, NvStatus>> {
   501	    match rpc.function {
   502	        event::GSP_INIT_DONE if rpc.sequence == 0 => {
   503	            if rpc.rpc_result != 0 {
   504	                return Some(Err(NvStatus(rpc.rpc_result)));
   505	            }
   506	            // A real reply carries `rpc_init_done_v17_00`; stock reads it unchecked.
   507	            if plen < 1 {
   508	                return Some(Err(NvStatus(0x25))); // NV_ERR_INVALID_DATA
   509	            }
   510	            done.is_d3hot = elem[PAYLOAD_OFF] != 0;
   511	            return Some(Ok(*done));
   512	        }
   513	        event::GSP_LOCKDOWN_NOTICE if plen >= 1 => {
   514	            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
   515	        }
   516	        event::PFM_REQ_HNDLR_STATE_SYNC_CALLBACK => {
   517	            done.pfm_state_sync_events = done.pfm_state_sync_events.saturating_add(1);
   518	        }
   519	        // Host-service requests. Stock `_kgspProcessRpcEvent` logs a failed handler and keeps
   520	        // polling ("soldier on"); on GB202 the generic-bootloader handler itself is the
   521	        // unsupported stub. The HS-binary service (`kgspLoadAndExecuteHsBinary_GA102`) is
   522	        // not implemented here: the request is recorded (attempt-1 candidate) and the wait
   523	        // goes on, so a GSP that depends on it ends in the INIT_DONE timeout with evidence.
   524	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   525	            done.load_exec_requests = done.load_exec_requests.saturating_add(1);
   526	            done.last_load_exec = rpc.function;
   527	        }
   528	        event::GSP_POST_NOCAT_RECORD => {
   529	            done.nocat_records_seen = done.nocat_records_seen.saturating_add(1);
   530	        }
   531	        f if is_fatal_event(f) => {
   532	            done.reset_required_events = done.reset_required_events.saturating_add(1);
   533	        }
   534	        _ => done.other_events = done.other_events.saturating_add(1),
   535	    }
353:/// What [`wait_for_rm_init_done_r595`] saw before `GSP_INIT_DONE`.
389:pub fn wait_for_rm_init_done_r595<H: SequencerHost>(
404:                note_boot_event(q, rpc, plen, elem);
428:                note_boot_event(q, rpc, plen, elem);
439:/// Layout of [`GspRpcQueue::rpc_diag`] during the R595 boot wait.
440:pub mod diag {
453:/// Keeps boot-time evidence in the queue's diagnostic words, where it outlives a
457:fn note_boot_event(
463:    let d = &mut q.rpc_diag;
466:            let n = ((d[diag::LOAD_EXEC] >> 16) + 1).min(0xffff);
467:            d[diag::LOAD_EXEC] = n << 16 | (rpc.function & 0xffff);
470:            d[diag::OS_ERROR_COUNT] = d[diag::OS_ERROR_COUNT].saturating_add(1);
471:            if d[diag::OS_ERROR_COUNT] == 1 {
480:                d[diag::OS_ERROR_EXCEPT] = w(0);
481:                d[diag::OS_ERROR_PREV_XID] = w(4);
482:                for i in 0..diag::OS_ERROR_TEXT_WORDS {
483:                    d[diag::OS_ERROR_TEXT + i] = w(16 + 4 * i);
650:    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
1001:    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
1057:        q.rpc_diag[diag::LOAD_EXEC],

exec
/bin/bash -lc 'S=/home/darask/src/open-gpu-kernel-modules-595.99.02; nl -ba "$S/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c" | sed -n '"'5059,5114p'; grep -Rnl 'GSP_LOAD_EXEC_GENERIC_BOOTLOADER' \""'$S" --include='"'*.h' | head -25; grep -Rn 'MCTP_HEADER;' \""'$S/src/nvidia" | head; grep -nE '"'pkt|send_and_read|COT|cot' src/nvidia/src/gpu/gsp_boot_gb20x.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  5059	    // at this point we should be able to exchange RPCs with RM offload task
  5060	    NV_RM_RPC_SET_GUEST_SYSTEM_INFO(pGpu, status);
  5061	    if (status != NV_OK)
  5062	    {
  5063	        NV_PRINTF(LEVEL_ERROR, "SET_GUEST_SYSTEM_INFO failed: 0x%x\n", status);
  5064	        goto done;
  5065	    }
  5066	
  5067	    NV_RM_RPC_GET_GSP_STATIC_INFO(pGpu, status);
  5068	    if (status != NV_OK)
  5069	    {
  5070	        NV_PRINTF(LEVEL_ERROR, "GET_GSP_STATIC_INFO failed: 0x%x\n", status);
  5071	        goto done;
  5072	    }
  5073	
  5074	    NV_ASSERT_OK_OR_GOTO(status, kgspInitGspTraceCrashBuffer(pGpu, pKernelGsp), done);
  5075	
  5076	    // Set PDB properties as per data from GSP.
  5077	    _kgspInitGpuProperties(pGpu);
  5078	
  5079	    // Set FW WPR layout offset as per data from GSP.
  5080	    _kgspSetFwWprLayoutOffset(pGpu);
  5081	
  5082	    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, kgspStartLogPolling(pGpu, pKernelGsp), done);
  5083	
  5084	done:
  5085	    pKernelGsp->bInInit = NV_FALSE;
  5086	
  5087	    if (status != NV_OK)
  5088	    {
  5089	        KernelPmu *pKernelPmu = GPU_GET_KERNEL_PMU(pGpu);
  5090	
  5091	        // Force sync GSP logs
  5092	        kgspDumpGspLogs(pKernelGsp, NV_TRUE);
  5093	
  5094	        // Preserve any captured GSP-RM logs
  5095	        libosPreserveLogs(&pKernelGsp->logDecode,
  5096	                          /* bPreserveNoWrap = */ NV_TRUE,
  5097	                          /* bPreserveWrap = */   NV_FALSE);
  5098	
  5099	        if (pKernelPmu != NULL)
  5100	        {
  5101	            // If PMU init fails, kgsp init will also fail
  5102	            libosPreserveLogs(&pKernelPmu->logDecode,
  5103	                              /* bPreserveNoWrap = */ NV_TRUE,
  5104	                              /* bPreserveWrap = */   NV_FALSE);
  5105	        }
  5106	    }
  5107	
  5108	    if (gpusLockedMask != 0)
  5109	    {
  5110	        rmGpuGroupLockRelease(gpusLockedMask, GPUS_LOCK_FLAGS_NONE);
  5111	    }
  5112	
  5113	    return status;
  5114	}
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_global_enums.h
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/gpu/fsp/kern_fsp_cot_payload.h:33:} MCTP_HEADER;
6://! sysmem FRTS programming, COT fill) and `kgspBootstrap_GH100` (FMC error reset, COT send,
16:    self, gsp_target_mask_released, send_and_read, wait_secure_boot_gb202, CotPayload, FspPolls,
17:    COT_PAYLOAD_BYTES, FRTS_BYTES, FSP_PACKET_BYTES, NVDM_TYPE_COT,
71:/// The GB20x FSP start. `pkt` is the 1 KiB FSP packet buffer, `cot` the COT staging area
75:    pub pkt: &'a mut [u8; FSP_PACKET_BYTES],
76:    pub cot: &'a mut [u8; COT_PAYLOAD_BYTES],
81:    /// Set right before the COT is handed to FSP: from then on FSP/GSP-FMC may DMA from the
83:    pub cot_sent: bool,
149:        // GB202 `cotPayloadSignatureSize` / `cotPayloadPublicKeySize` (generated FSP HAL)
162:        // first is `gb20x_pre_boot_checks`), then the COT payload. The Linux open driver is
164:        // is true: no sysmem FRTS buffer, no `0x14f4..0x14fc` programming, and the COT's
172:            if let Err(e) = send_and_read(
176:                self.pkt,
183:            version: 2, // cotPayloadVersion on GB10x/GB20x
194:        .encode(self.cot)?;
198:        self.cot_sent = true;
199:        if let Err(e) = send_and_read(h, &self.cot[..], NVDM_TYPE_COT, self.pkt, inp.polls.fsp) {
278:    pkt: &mut [u8; FSP_PACKET_BYTES],
281:    send_and_read(
285:        pkt,
294:    pkt: &mut [u8; FSP_PACKET_BYTES],
297:    send_and_read(
301:        pkt,

exec
/bin/bash -lc "nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_global_enums.h | grep -E 'GSP_INIT_DONE|GSP_RUN_CPU_SEQUENCER|OS_ERROR_LOG|UCODE_LIBOS_PRINT|GSP_LOCKDOWN_NOTICE|GSP_POST_NOCAT_RECORD|FORCED_DRIVER_SHUTDOWN|GSP_LOAD_EXEC_|PMU_HALTED|GET_GSP_STATIC_INFO|GSP_SET_SYSTEM_INFO|SET_REGISTRY|CONTINUATION_RECORD|SET_GUEST_SYSTEM_INFO'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    11	    X(RM, SET_GUEST_SYSTEM_INFO,                                  1)
    74	    X(RM, SET_GUEST_SYSTEM_INFO_EXT,                              64)
    75	    X(GSP, GET_GSP_STATIC_INFO,                                   65)
    81	    X(RM, CONTINUATION_RECORD,                                    71)
    82	    X(RM, GSP_SET_SYSTEM_INFO,                                    72)
    83	    X(RM, SET_REGISTRY,                                           73)
   253	    E(GSP_INIT_DONE,                                          0x1001)
   254	    E(GSP_RUN_CPU_SEQUENCER,                                  0x1002)
   258	    E(OS_ERROR_LOG,                                           0x1006)
   264	    E(UCODE_LIBOS_PRINT,                                      0x100c)
   280	    E(GSP_LOCKDOWN_NOTICE,                                    0x101c)
   284	    E(GSP_POST_NOCAT_RECORD,                                  0x1020)
   289	    E(FORCED_DRIVER_SHUTDOWN,                                 0x1025)
   290	    E(GSP_LOAD_EXEC_GENERIC_BOOTLOADER,                       0x1026)
   291	    E(GSP_LOAD_EXEC_HS_BINARY,                                0x1027)
   293	    E(PMU_HALTED,                                             0x1029)

exec
/bin/bash -lc "nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/gpu/fsp/kern_fsp_cot_payload.h | sed -n '20,39p'; grep -nE 'sizeof\\(MCTP_HEADER\\)|[Gg]et[Nn]vdm[Pp]ayload|sizeof\\(.*[Hh]eader\\)' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/{kern_fsp.c,arch/hopper/kern_fsp_gh100.c}; nl -ba reports/codex-review-r595-round15.md | head -40" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '140,260p'; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '620,813p;876,1010p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
   620	    for _ in 0..polls.halt.max(1) {
   621	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
   622	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
   623	                halted = true;
   624	                halt_status = Ok(());
   625	                break;
   626	            }
   627	            Ok(_) => host.delay_us(10),
   628	            Err(e) => {
   629	                halt_status = Err(e);
   630	                break;
   631	            }
   632	        }
   633	    }
   634	    R595Unload {
   635	        // kgspUnloadRm returns the RPC status first, then the teardown status; the
   636	        // suspend wait's result is not part of it.
   637	        status: rpc_status.and(halt_status),
   638	        halted,
   639	        suspended,
   640	    }
   641	}
   642	
   643	/// Outcome of [`unload_gsp_rm_r595`].
   644	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   645	pub struct R595Unload {
   646	    pub status: Result<(), NvStatus>,
   647	    /// A valid `CPUCTL.HALTED` read was observed: the core no longer runs and DMA may be
   648	    /// released.
   649	    pub halted: bool,
   650	    /// LibOS reported "processor suspended" (diagnostic only, as in stock).
   651	    pub suspended: bool,
   652	}
   653	
   654	/// `NV_ERR_GENERIC`, `NV_ERR_RESET_REQUIRED`.
   655	pub const NV_ERR_GENERIC: NvStatus = NvStatus(0xffff);
   656	pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
   657	/// `NV_VGPU_MSG_RESULT_RPC_API_CONTROL_NOT_SUPPORTED` and the VMIOP result range base
   658	/// (`DRF_BASE(NV_VGPU_MSG_RESULT__VMIOP)`).
   659	const RPC_API_CONTROL_NOT_SUPPORTED: u32 = 0xff10_0009;
   660	const VMIOP_RESULT_BASE: u32 = 0xff00_0000;
   661	
   662	/// `_issueRpcAndWait`'s reply mapping: success, the API-control "not supported" result
   663	/// as-is, NV status codes below the VMIOP range as-is, every VMIOP result as generic.
   664	pub const fn map_rpc_result(r: u32) -> Result<(), NvStatus> {
   665	    if r == 0 {
   666	        Ok(())
   667	    } else if r == RPC_API_CONTROL_NOT_SUPPORTED || r < VMIOP_RESULT_BASE {
   668	        Err(NvStatus(r))
   669	    } else {
   670	        Err(NV_ERR_GENERIC)
   671	    }
   672	}
   673	
   674	/// `_issueRpcAndWait`'s send mapping: an exhausted `BUSY_RETRY` becomes generic.
   675	pub fn map_send_error(e: NvStatus) -> NvStatus {
   676	    if e == super::gsp_msgq::status::BUSY_RETRY {
   677	        NV_ERR_GENERIC
   678	    } else {
   679	        e
   680	    }
   681	}
   682	
   683	/// Events after which stock sets `bFatalError` and sends no further RPC
   684	/// (`_kgspRpcGspEventPmuHalted`, `_kgspRpcGspForcedDriverShutdown`).
   685	pub const fn is_fatal_event(function: u32) -> bool {
   686	    function == event::PMU_HALTED || function == event::FORCED_DRIVER_SHUTDOWN
   687	}
   688	
   689	/// Synchronous-RPC state of one GSP-RM instance: `pRpc->sequence` and `bFatalError`.
   690	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   691	pub struct R595Rpc {
   692	    pub sequence: u32,
   693	    pub fatal: bool,
   694	}
   695	
   696	/// `_issueRpcAndWait`: refuse when fatal (`_kgspRpcSanityCheck` → `RESET_REQUIRED`), send
   697	/// with the next counted sequence, wait for the reply with that function and sequence
   698	/// (fatal events end the wait), bounded final drain, stock result mapping. On success the
   699	/// reply payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`; returns `len`.
   700	#[inline(never)]
   701	#[allow(clippy::too_many_arguments)]
   702	pub fn issue_rpc_and_wait_r595<H: SequencerHost>(
   703	    host: &mut H,
   704	    q: &mut GspRpcQueue,
   705	    mem: &mut (impl QueueMem + ?Sized),
   706	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   707	    st: &mut R595Rpc,
   708	    function: u32,
   709	    payload: &[u8],
   710	    send_polls: u32,
   711	    reply_polls: u32,
   712	) -> Result<usize, NvStatus> {
   713	    if st.fatal {
   714	        return Err(NV_ERR_RESET_REQUIRED);
   715	    }
   716	    let seq = st.sequence;
   717	    st.sequence = st.sequence.wrapping_add(1);
   718	    send_rpc_r595(host, q, mem, elem, function, payload, seq, send_polls)
   719	        .map_err(map_send_error)?;
   720	    wait_reply_r595(host, q, mem, elem, st, function, seq, reply_polls)
   721	}
   722	
   723	/// `_issueRpcAndWaitLarge` with `bBidirectional` (`_issueRpcLarge`): `payload` goes out as
   724	/// one record or, when larger than one RPC, as a first record plus `CONTINUATION_RECORD`s,
   725	/// every record taking a counted sequence. The reply comes back the same way: the record
   726	/// for `(function, first sequence)`, then one `CONTINUATION_RECORD` per extra request
   727	/// record at the following sequences; their payloads are concatenated into `rx_out`.
   728	/// Returns the reply byte count (at most `rx_out.len()`).
   729	#[inline(never)]
   730	#[allow(clippy::too_many_arguments)]
   731	pub fn issue_rpc_and_wait_large_r595<H: SequencerHost>(
   732	    host: &mut H,
   733	    q: &mut GspRpcQueue,
   734	    mem: &mut (impl QueueMem + ?Sized),
   735	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   736	    st: &mut R595Rpc,
   737	    function: u32,
   738	    payload: &[u8],
   739	    rx_out: &mut [u8],
   740	    send_polls: u32,
   741	    reply_polls: u32,
   742	) -> Result<usize, NvStatus> {
   743	    if st.fatal {
   744	        return Err(NV_ERR_RESET_REQUIRED);
   745	    }
   746	    let chunk = MAX_RPC_BYTES - RPC_HEADER_BYTES;
   747	    let first = st.sequence;
   748	    let mut records = 0u32;
   749	    let mut f = function;
   750	    let mut off = 0usize;
   751	    loop {
   752	        // An empty payload is still one record.
   753	        let end = (off + chunk).min(payload.len());
   754	        let seq = st.sequence;
   755	        st.sequence = st.sequence.wrapping_add(1);
   756	        send_rpc_r595(host, q, mem, elem, f, &payload[off..end], seq, send_polls)
   757	            .map_err(map_send_error)?;
   758	        records += 1;
   759	        f = func::CONTINUATION_RECORD;
   760	        off = end;
   761	        if off >= payload.len() {
   762	            break;
   763	        }
   764	    }
   765	    // Reply: the first record, then — after a fragmented request — continuation records
   766	    // while transaction bytes remain (`remainingSize` counts the original request bytes,
   767	    // independent of how much `rx_out` can hold). Per-record results are not evaluated;
   768	    // the status is the last received header's, mapped without the API-control exception.
   769	    let mut got = 0usize;
   770	    let (plen, mut last_result) =
   771	        wait_reply_raw_r595(host, q, mem, elem, st, function, first, reply_polls)?;
   772	    let take = |elem: &[u8; ELEMENT_BUF_BYTES], plen: usize, got: &mut usize, rx: &mut [u8]| {
   773	        let n = plen.min(rx.len() - *got);
   774	        copy_bytes_novec(&mut rx[*got..*got + n], &elem[PAYLOAD_OFF..PAYLOAD_OFF + n]);
   775	        *got += n;
   776	    };
   777	    take(elem, plen, &mut got, rx_out);
   778	    let mut remaining = payload.len().saturating_sub(plen);
   779	    let mut left = records - 1;
   780	    let mut seq = first.wrapping_add(1);
   781	    while remaining > 0 && left > 0 {
   782	        let (plen, result) = wait_reply_raw_r595(
   783	            host,
   784	            q,
   785	            mem,
   786	            elem,
   787	            st,
   788	            func::CONTINUATION_RECORD,
   789	            seq,
   790	            reply_polls,
   791	        )?;
   792	        let plen = plen.min(remaining);
   793	        if plen == 0 {
   794	            return Err(NvStatus(0x25)); // no progress: NV_ERR_INVALID_DATA
   795	        }
   796	        take(elem, plen, &mut got, rx_out);
   797	        remaining -= plen;
   798	        last_result = result;
   799	        left -= 1;
   800	        seq = seq.wrapping_add(1);
   801	    }
   802	    if last_result != 0 {
   803	        return Err(if last_result < VMIOP_RESULT_BASE {
   804	            NvStatus(last_result)
   805	        } else {
   806	            NV_ERR_GENERIC
   807	        });
   808	    }
   809	    Ok(got)
   810	}
   811	
   812	/// `rpcRecvPoll(function, sequence)`: the shared wait of the synchronous RPCs (fatal events
   813	/// end it, bounded final drain, stock result mapping). The payload is left in `elem`.
   876	    }
   877	    Err(NV_ERR_TIMEOUT)
   878	}
   879	
   880	/// What may happen to the boot memory after an R595 attempt.
   881	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   882	pub enum R595Teardown {
   883	    /// Nothing points the device at the buffers (no COT handed to FSP), or GSP is
   884	    /// confirmed halted by a valid `CPUCTL` read: free them.
   885	    Release,
   886	    /// The COT may have been published and the halt is unconfirmed: contain (clear bus
   887	    /// mastering, whatever its result), keep every buffer owned, latch recovery.
   888	    Park,
   889	}
   890	
   891	/// The ownership decision `boot_gsp_rm_r595` applies after an attempt. `engine_reset`
   892	/// is a confirmed engine reset (never true on Blackwell: an FSP-started GSP cannot be
   893	/// falcon-reset). A failed bus-master clear does not change the decision.
   894	pub const fn r595_teardown(cot_sent: bool, halted: bool, engine_reset: bool) -> R595Teardown {
   895	    if !cot_sent || halted || engine_reset {
   896	        R595Teardown::Release
   897	    } else {
   898	        R595Teardown::Park
   899	    }
   900	}
   901	
   902	/// The architecture-specific part of the boot around the init RPCs.
   903	pub trait R595Bootstrap<H> {
   904	    /// Up to the point where 595 queues the init RPCs: TU10x–AD10x reset into RISC-V,
   905	    /// program the LibOS mailboxes and run Booter Load; GH100+ send the FSP boot commands
   906	    /// and wait for the GSP target mask.
   907	    fn start(&mut self, host: &mut H) -> Result<(), NvStatus>;
   908	    /// After the init RPCs are queued: TU10x–AD10x program `FALCON_OS` and check the
   909	    /// RISC-V core is active; GH100+ wait for lockdown release and check FMC errors.
   910	    fn confirm_running(&mut self, host: &mut H) -> Result<(), NvStatus>;
   911	}
   912	
   913	/// Payloads of the two init RPCs (`GspSystemInfo`, packed registry table).
   914	#[derive(Clone, Copy, Debug)]
   915	pub struct R595InitRpcs<'a> {
   916	    pub system_info: &'a [u8],
   917	    pub registry: &'a [u8],
   918	}
   919	
   920	/// Steps 3–6, after [`prepare_r595_boot_memory`] and the WPR metadata are in place.
   921	#[inline(never)]
   922	#[allow(clippy::too_many_arguments)]
   923	pub fn execute_gsp_boot_r595<H: SequencerHost>(
   924	    host: &mut H,
   925	    bootstrap: &mut impl R595Bootstrap<H>,
   926	    init_rpcs: R595InitRpcs<'_>,
   927	    q: &mut GspRpcQueue,
   928	    mem: &mut (impl QueueMem + ?Sized),
   929	    layout: &SharedQueueLayout,
   930	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   931	    polls: R595Polls,
   932	) -> Result<R595InitDone, NvStatus> {
   933	    let mut step = R595Step::Start;
   934	    execute_gsp_boot_r595_traced(
   935	        host, bootstrap, init_rpcs, q, mem, layout, elem, polls, &mut step,
   936	    )
   937	}
   938	
   939	/// Where [`execute_gsp_boot_r595_traced`] was when it returned (the failing step on error).
   940	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   941	#[repr(u32)]
   942	pub enum R595Step {
   943	    #[default]
   944	    Start = 1,
   945	    SendSystemInfo = 2,
   946	    SendRegistry = 3,
   947	    ConfirmRunning = 4,
   948	    LinkStatusQueue = 5,
   949	    WaitInitDone = 6,
   950	    Done = 7,
   951	}
   952	
   953	/// [`execute_gsp_boot_r595`] that also reports the step it reached, so a failure can be
   954	/// attributed without a debugger (attempt-1 analysis).
   955	#[inline(never)]
   956	#[allow(clippy::too_many_arguments)]
   957	pub fn execute_gsp_boot_r595_traced<H: SequencerHost>(
   958	    host: &mut H,
   959	    bootstrap: &mut impl R595Bootstrap<H>,
   960	    init_rpcs: R595InitRpcs<'_>,
   961	    q: &mut GspRpcQueue,
   962	    mem: &mut (impl QueueMem + ?Sized),
   963	    layout: &SharedQueueLayout,
   964	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   965	    polls: R595Polls,
   966	    step: &mut R595Step,
   967	) -> Result<R595InitDone, NvStatus> {
   968	    *step = R595Step::Start;
   969	    bootstrap.start(host)?;
   970	    *step = R595Step::SendSystemInfo;
   971	    // `kgspSendInitRpcs`: both asynchronous, RPC sequence 0.
   972	    send_rpc_r595(
   973	        host,
   974	        q,
   975	        mem,
   976	        elem,
   977	        func::GSP_SET_SYSTEM_INFO,
   978	        init_rpcs.system_info,
   979	        0,
   980	        polls.send,
   981	    )?;
   982	    // `rpcSetRegistry_v17_00`: a table larger than one RPC goes out as
   983	    // `_issueRpcAsyncLarge` (first record + CONTINUATION_RECORDs, counted sequences).
   984	    let mut rpc_sequence = 0u32;
   985	    *step = R595Step::SendRegistry;
   986	    send_rpc_large_r595(
   987	        host,
   988	        q,
   989	        mem,
   990	        elem,
   991	        func::SET_REGISTRY,
   992	        init_rpcs.registry,
   993	        &mut rpc_sequence,
   994	        polls.send,
   995	    )?;
   996	    *step = R595Step::ConfirmRunning;
   997	    bootstrap.confirm_running(host)?;
   998	    *step = R595Step::LinkStatusQueue;
   999	    link_status_queue_r595(host, q, mem, layout, polls.link)?;
  1000	    *step = R595Step::WaitInitDone;
  1001	    let mut done = wait_for_rm_init_done_r595(host, q, mem, elem, polls.init_done)?;
  1002	    done.next_rpc_sequence = rpc_sequence;
  1003	    *step = R595Step::Done;
  1004	    Ok(done)
  1005	}
  1006	
  1007	/// Words of [`r595_failure_snapshot`].
  1008	pub const R595_SNAPSHOT_WORDS: usize = 25;
  1009	
  1010	/// Read-only evidence after a failed R595 boot step, in note order:

 succeeded in 0ms:
    20	 * FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
    21	 * DEALINGS IN THE SOFTWARE.
    22	 */
    23	#pragma once
    24	#ifndef KERN_FSP_COT_PAYLOAD_H
    25	#define KERN_FSP_COT_PAYLOAD_H
    26	
    27	#pragma pack(1)
    28	typedef struct
    29	{
    30	    NvU32 constBlob;
    31	    NvU8 msgType;
    32	    NvU16 vendorId;
    33	} MCTP_HEADER;
    34	
    35	// Needed to remove unnecessary padding
    36	#pragma pack(1)
    37	typedef struct
    38	{
    39	    NvU16 version;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/kern_fsp.c:640:            curHeaderSize = sizeof(MCTP_HEADER);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/kern_fsp.c:671:    NvU8 *pMessagePayload = (pPayloadBuffer == NULL) ? (pPacketBuffer + sizeof(MCTP_HEADER)) : pPayloadBuffer;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:450:    if (size < (sizeof(MCTP_HEADER) + sizeof(NvU8)))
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
    11	session id: 01a23e9f-66f0-7ff1-bd5f-b7964d07e4d0
    12	--------
    13	user
    14	Adversarial review, round 15, narrow. Review only these new changes, against stock 595.99.02 (/home/darask/src/open-gpu-kernel-modules-595.99.02) and kernel-module safety: (1) gsp_fsp.rs last_response_fields and its use in src/nvidia/kernel/gsp_bringup.rs note_r595_failure (notes after the 25-word snapshot, read via &*bootstrap.pkt) - is the packed NVDM_PAYLOAD_COMMAND_RESPONSE offset right (MCTP 7 bytes?), and is the buffer really the COT response at that point? (2) gsp_boot_r595.rs note_boot_event / diag layout capturing the first OS_ERROR_LOG (rpc_os_error_log_v17_00 offsets: exceptType 0, preemptiveRemovalPreviousXid 4, errString 16) into GspRpcQueue::rpc_diag[20], emitted as notes 0x47530050..63. (3) Boot-path unload: new NOTE_GSP_UNLOAD status + NOTE_GSP_UNLOAD_STATE (0x47530006) notes, and post-init error now taking precedence over the unload error (stock kgspInitRm ordering). (4) tools/blackwell/decode_r595_notes.py correctness vs the note layout (function IDs, indices). Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix.
    15	codex
    16	I’ll trace the four changes through the Rust code and the local 595.99.02 sources, including who last wrote the packet buffer and how the decoder indexes each note.
    17	exec
    18	/bin/bash -lc "rg -n 'last_response_fields|note_r595_failure|note_boot_event|rpc_diag|NOTE_GSP_UNLOAD|475300[056]|post_init' src tools/blackwell/decode_r595_notes.py" in /mnt/6tb/nvdriver
    19	 exited 127 in 0ms:
    20	/bin/bash: line 1: rg: command not found
    21	
    22	exec
    23	/bin/bash -lc "rg -n 'NVDM_PAYLOAD_COMMAND_RESPONSE|rpc_os_error_log_v17_00|kgspInitRm_IMPL|kgspInitRm\\(' /home/darask/src/open-gpu-kernel-modules-595.99.02 | head -130" in /mnt/6tb/nvdriver
    24	 succeeded in 0ms:
    25	/bin/bash: line 1: rg: command not found
    26	
    27	exec
    28	/bin/bash -lc 'git status --short' in /mnt/6tb/nvdriver
    29	 succeeded in 0ms:
    30	 M HANDOFF.md
    31	 M kernel-open/nvidia/dma_adapter.c
    32	 M kernel-open/nvidia/pci_adapter.c
    33	 M kernel-open/nvidia/pci_adapter.h
    34	 M kernel-open/nvidia/rmapi_node.c
    35	 M reports/kernel-module-codegen-validation.json
    36	 M reports/vm-adapter-iommu-serial.log
    37	 M reports/vm-adapter-iommu-validation.json
    38	 M reports/vm-adapter-serial.log
    39	 M reports/vm-adapter-validation.json
    40	 M reports/vm-rust-object-validation.json
nl: could not write output: Broken pipe

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '69,105p;1414,1467p;1482,1512p;2840,2894p'; grep -nE 'last_rx_reject|fn pointers|fn recv_rpc|PAYLOAD_OFF|RX_HISTORY|fn reset' src/nvidia/src/gpu/gsp_msgq.rs src/nvidia/src/gpu/gsp_boot_r595.rs; python3 -B tools/blackwell/decode_r595_notes.py reports/blackwell-gb202-r595-attempt-serial.log | head -50" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    69	/// `gsp_ga10x.bin` carries a 72.8 MB `.fwimage` (35 runs), so the former 32 refused it.
    70	const GSP_RADIX3_MAX_CHUNKS: usize = 40;
    71	const GSP_DEFAULT_FB_SIZE: u64 = 16u64 << 30;
    72	const GSP_BOOT_POLL_ITERS: u32 = 100_000;
    73	const GSP_RPC_POLL_ITERS: u32 = 100_000;
    74	const REG_PFB_CSTATUS: u32 = 0x0010_0ce0;
    75	const MAX_GSP_SESSIONS: usize = 8;
    76	
    77	const NOTE_GSP_STAGE: u32 = 0x4753_0001;
    78	const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
    79	const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
    80	const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
    81	const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
    82	/// R595 boot-path unload: bit 0 HALTED observed, bit 1 processor suspended.
    83	const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
    84	/// Post-INIT_DONE RPCs: +0 FB MiB, +1 internal client handle, +2 failure status,
    85	/// +3 negotiated VGX version (major << 8 | minor).
    86	const NOTE_GSP_STATIC_INFO: u32 = 0x4753_0020;
    87	/// GB20x FSP start failure evidence (`Gb20xDiag`), one note per field.
    88	const NOTE_GB20X_DIAG: u32 = 0x4753_0010;
    89	
    90	static mut GSP_ABI: GspAbiVersion = DEFAULT_GSP_ABI;
    91	
    92	/// Sets the active GSP-RM wire protocol ABI (`620` -> `R620` MCTP+NVDM, `580` -> `R580` legacy).
    93	pub fn set_gsp_abi(abi: GspAbiVersion) {
    94	    unsafe {
    95	        *ptr::addr_of_mut!(GSP_ABI) = abi;
    96	    }
    97	}
    98	
    99	/// Returns the active GSP-RM wire protocol ABI (default: `GspAbiVersion::R620` = `620.70.06`).
   100	pub fn gsp_abi() -> GspAbiVersion {
   101	    unsafe { *ptr::addr_of!(GSP_ABI) }
   102	}
   103	
   104	extern "C" {
   105	    fn nv_rs_firmware_request(
  1414	                    (*ws).r595_queue.as_ref(),
  1415	                    &(*ws).r595_queue_pages,
  1416	                )
  1417	            };
  1418	            let mut mem = DmaQueueMem {
  1419	                dma: &mut dma,
  1420	                buf: queue,
  1421	                pages,
  1422	                len: (R595_QUEUE_PAGES as usize) * 0x1000,
  1423	            };
  1424	            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  1425	                &mut host,
  1426	                q,
  1427	                &mut mem,
  1428	                elem,
  1429	                &mut rpc,
  1430	                nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  1431	            )
  1432	        };
  1433	        if link.clock_boost {
  1434	            let _ = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  1435	                &mut host,
  1436	                unsafe { &mut (*ws).r595_fsp_pkt },
  1437	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  1438	            );
  1439	        }
  1440	        if rpc.fatal {
  1441	            r595_latch_recovery(self.gpu_id);
  1442	        }
  1443	        let note_val = match unloaded.status {
  1444	            Ok(()) => 0,
  1445	            Err(s) => 0x8000_0000 | s.0,
  1446	        };
  1447	        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1448	        let decision =
  1449	            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
  1450	        let owned = HeapWorkspace(unsafe { NonNull::new_unchecked(ws) });
  1451	        self.workspace = ptr::null_mut();
  1452	        self.engine.r595 = R595Link::NONE;
  1453	        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  1454	            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
  1455	        } else {
  1456	            if unsafe { nv_rs_bus_master_off(self.pci) } != 0 {
  1457	                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  1458	            }
  1459	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  1460	            park_r595(self.gpu_id, owned, dma, true);
  1461	        }
  1462	        self.active = false;
  1463	        self.gpu_id = 0;
  1464	        self.pci = ptr::null_mut();
  1465	    }
  1466	
  1467	    #[inline(never)]
  1482	                    msgq,
  1483	                }),
  1484	                _ => None,
  1485	            };
  1486	            let mut host = GspPciHost {
  1487	                pci: self.pci,
  1488	                reg_save_area: [0; 8],
  1489	                queue,
  1490	            };
  1491	            let ws = unsafe { &mut *self.workspace };
  1492	            let st = self.engine.unloading_guest_driver(
  1493	                &mut host,
  1494	                &mut ws.cmdq,
  1495	                &mut ws.msgq,
  1496	                &mut ws.scratch,
  1497	                &mut ws.tx_payload,
  1498	                &mut ws.rx_payload,
  1499	                false,
  1500	                false,
  1501	                0,
  1502	            );
  1503	            let note_val = match st {
  1504	                Ok(s) => s.0,
  1505	                Err(s) => 0x8000_0000 | s.0,
  1506	            };
  1507	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1508	        }
  1509	        // `kgspTeardown_TU102` resets the GSP before FWSEC-SB and Booter Unload, so the
  1510	        // engine can no longer write through the addresses it was handed before anything
  1511	        // it addressed is torn down. A failed `UNLOADING_GUEST_DRIVER` leaves GSP-RM
  1512	        // running, which is exactly when that ordering matters.
  2840	    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
  2841	    // stock attempts it and only logs a failure.
  2842	    if clock_boost {
  2843	        if let Ok(mut guard) = unsafe { lease.lock_register_io() } {
  2844	            let mut host = R595Host {
  2845	                regs: &mut guard,
  2846	                reg_save_area: [0; 8],
  2847	            };
  2848	            if nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  2849	                &mut host,
  2850	                &mut ws.as_mut().r595_fsp_pkt,
  2851	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2852	            )
  2853	            .is_err()
  2854	            {
  2855	                unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0002) };
  2856	            }
  2857	        }
  2858	    }
  2859	    // Buffers may be freed when FSP was never handed the COT (nothing points the device
  2860	    // at them), or GSP is confirmed halted. Otherwise they stay allocated.
  2861	    let _ = touched;
  2862	    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
  2863	        cot_sent,
  2864	        halted,
  2865	        // Only consulted when needed; never true on Blackwell (no falcon reset after FSP).
  2866	        cot_sent && !halted && stop_gsp_engine(lease, family),
  2867	    );
  2868	    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  2869	        // A cleanup failure keeps everything owned (parked) and fails the attempt; an
  2870	        // earlier boot/unload error keeps precedence (stock unload error ordering).
  2871	        if !retire_r595(gpu_id, pci, ws, dma) {
  2872	            return Err(res.err().unwrap_or(-5));
  2873	        }
  2874	    } else {
  2875	        // The COT may have been published and the halt is unconfirmed: contain (no new
  2876	        // requests) but keep every buffer owned, and latch recovery for this GPU. A failed
  2877	        // BME clear is noted; the memory stays owned either way.
  2878	        if unsafe { nv_rs_bus_master_off(pci) } != 0 {
  2879	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  2880	        }
  2881	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  2882	        park_r595(gpu_id, ws, dma, true);
  2883	        // The original failure keeps precedence (Codex L4); -EIO only when there was none.
  2884	        return Err(res.err().unwrap_or(-5));
  2885	    }
  2886	    match res {
  2887	        // Without a live R595 session the boot was torn down again.
  2888	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
  2889	        other => other,
  2890	    }
  2891	}
  2892	
  2893	/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
  2894	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
src/nvidia/src/gpu/gsp_msgq.rs:190:    pub fn reset(&mut self) {
src/nvidia/src/gpu/gsp_msgq.rs:393:    pub fn pointers(&self) -> [u32; 4] {
src/nvidia/src/gpu/gsp_msgq.rs:490:    pub last_rx_reject: u32,
src/nvidia/src/gpu/gsp_msgq.rs:491:    /// RPC functions of the last [`RX_HISTORY`] records received (ring, newest at
src/nvidia/src/gpu/gsp_msgq.rs:493:    pub rx_history: [u32; RX_HISTORY],
src/nvidia/src/gpu/gsp_msgq.rs:504:pub const RX_HISTORY: usize = 4;
src/nvidia/src/gpu/gsp_msgq.rs:506:/// Reasons recorded in [`GspRpcQueue::last_rx_reject`].
src/nvidia/src/gpu/gsp_msgq.rs:522:            last_rx_reject: 0,
src/nvidia/src/gpu/gsp_msgq.rs:523:            rx_history: [0; RX_HISTORY],
src/nvidia/src/gpu/gsp_msgq.rs:532:        self.last_rx_reject = reason << 24 | count << 16 | seq;
src/nvidia/src/gpu/gsp_msgq.rs:536:    pub fn reset(&mut self) {
src/nvidia/src/gpu/gsp_msgq.rs:542:        self.last_rx_reject = 0;
src/nvidia/src/gpu/gsp_msgq.rs:691:            self.rx_history[self.rx_records as usize % RX_HISTORY] = f;
src/nvidia/src/gpu/gsp_boot_r595.rs:27:use super::gsp_msgq::{GspRpcQueue, QueueMem, ELEMENT_BUF_BYTES, RX_HISTORY};
src/nvidia/src/gpu/gsp_boot_r595.rs:43:const PAYLOAD_OFF: usize = RPC_OFF + RPC_HEADER_BYTES;
src/nvidia/src/gpu/gsp_boot_r595.rs:45:pub(crate) const PAYLOAD_OFF_PUB: usize = PAYLOAD_OFF;
src/nvidia/src/gpu/gsp_boot_r595.rs:267:    if PAYLOAD_OFF + payload.len() > ELEMENT_BUF_BYTES {
src/nvidia/src/gpu/gsp_boot_r595.rs:273:    let slots = (PAYLOAD_OFF + payload.len()).div_ceil(QUEUE_ELEMENT_SIZE_MIN as usize) as u32;
src/nvidia/src/gpu/gsp_boot_r595.rs:277:        zero_bytes_novec(&mut elem[..PAYLOAD_OFF]);
src/nvidia/src/gpu/gsp_boot_r595.rs:278:        rpc.encode(&mut elem[RPC_OFF..PAYLOAD_OFF])
src/nvidia/src/gpu/gsp_boot_r595.rs:280:        copy_bytes_novec(&mut elem[PAYLOAD_OFF..PAYLOAD_OFF + payload.len()], payload);
src/nvidia/src/gpu/gsp_boot_r595.rs:295:/// Receives one RPC; payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`.
src/nvidia/src/gpu/gsp_boot_r595.rs:296:pub fn recv_rpc_r595(
src/nvidia/src/gpu/gsp_boot_r595.rs:308:    let b = &elem[RPC_OFF..PAYLOAD_OFF];
src/nvidia/src/gpu/gsp_boot_r595.rs:323:    Ok(Some((rpc, len.saturating_sub(PAYLOAD_OFF))))
src/nvidia/src/gpu/gsp_boot_r595.rs:472:                let p = &elem[PAYLOAD_OFF..];
src/nvidia/src/gpu/gsp_boot_r595.rs:510:            done.is_d3hot = elem[PAYLOAD_OFF] != 0;
src/nvidia/src/gpu/gsp_boot_r595.rs:514:            done.in_lockdown = elem[PAYLOAD_OFF] != 0;
src/nvidia/src/gpu/gsp_boot_r595.rs:699:/// reply payload is `elem[PAYLOAD_OFF..PAYLOAD_OFF + len]`; returns `len`.
src/nvidia/src/gpu/gsp_boot_r595.rs:774:        copy_bytes_novec(&mut rx[*got..*got + n], &elem[PAYLOAD_OFF..PAYLOAD_OFF + n]);
src/nvidia/src/gpu/gsp_boot_r595.rs:1015:/// the queue state: `last_rx_reject`, the four `MsgqEndpoint::pointers`, records received,
src/nvidia/src/gpu/gsp_boot_r595.rs:1016:/// the last [`RX_HISTORY`] received RPC functions (oldest first), and the unserviced
src/nvidia/src/gpu/gsp_boot_r595.rs:1030:    // Ring slot of the i-th oldest of the last RX_HISTORY records.
src/nvidia/src/gpu/gsp_boot_r595.rs:1031:    let hist = |i: usize| (q.rx_records as usize + i) % RX_HISTORY;
src/nvidia/src/gpu/gsp_boot_r595.rs:1047:        q.last_rx_reject,
stages: [1, 2, 1, 2]
unload/teardown notes: 0xdead0001 0xdead0001
fw family: 0x00000009
fw size/err: 0x0457f7f0

exec
/bin/bash -lc "grep -n -A27 'fn note_gb20x_diag' src/nvidia/kernel/gsp_bringup.rs; nl -ba src/nvidia/src/gpu/gsp_msgq.rs | sed -n '388,412p;480,554p;633,702p'; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '295,325p;539,623p;825,874p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
2431:fn note_gb20x_diag(pci: *mut core::ffi::c_void, d: &nv_rs_core::gpu::gsp_boot_gb20x::Gb20xDiag) {
2432-    let fields = [
2433-        d.stage as u32,
2434-        d.status,
2435-        d.fsp_boot_scratch,
2436-        d.fmc_error,
2437-        d.mailbox0,
2438-        d.mailbox1,
2439-        d.hwcfg2,
2440-        d.riscv_cpuctl,
2441-    ];
2442-    for (i, v) in fields.iter().enumerate() {
2443-        unsafe { nv_rs_bringup_note(pci, NOTE_GB20X_DIAG + i as u32, *v) };
2444-    }
2445-}
2446-
2447-/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
2448-/// `r595_failure_snapshot` order.
2449-const NOTE_R595_FAILURE: u32 = 0x4753_0030;
2450-
2451-#[inline(never)]
2452-fn note_r595_failure(
2453-    pci: *mut core::ffi::c_void,
2454-    host: &mut R595Host<'_>,
2455-    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
2456-    status: NvStatus,
2457-    elem: &[u8; nv_rs_core::gpu::gsp_msgq::ELEMENT_BUF_BYTES],
2458-    q: &GspRpcQueue,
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
   495	    /// Diagnostic words owned by the RPC layer above (R595: `gsp_boot_r595::diag`); they
   496	    /// survive a timed-out wait.
   497	    pub rpc_diag: [u32; RPC_DIAG_WORDS],
   498	}
   499	
   500	/// Length of [`GspRpcQueue::rpc_diag`].
   501	pub const RPC_DIAG_WORDS: usize = 20;
   502	
   503	/// Depth of [`GspRpcQueue::rx_history`].
   504	pub const RX_HISTORY: usize = 4;
   505	
   506	/// Reasons recorded in [`GspRpcQueue::last_rx_reject`].
   507	pub mod rx_reject {
   508	    pub const COUNT: u32 = 1;
   509	    pub const INCOMPLETE: u32 = 2;
   510	    pub const CHECKSUM: u32 = 3;
   511	    pub const SEQUENCE: u32 = 4;
   512	    pub const LENGTH: u32 = 5;
   513	    pub const CONSUME: u32 = 6;
   514	}
   515	
   516	impl GspRpcQueue {
   517	    pub const fn new() -> Self {
   518	        Self {
   519	            msgq: MsgqEndpoint::new(),
   520	            tx_seq: 0,
   521	            rx_seq: 0,
   522	            last_rx_reject: 0,
   523	            rx_history: [0; RX_HISTORY],
   524	            rx_records: 0,
   525	            rpc_diag: [0; RPC_DIAG_WORDS],
   526	        }
   527	    }
   528	
   529	    fn note_reject(&mut self, reason: u32, elem: &[u8]) {
   530	        let count = rd32(elem, ELEM_COUNT).unwrap_or(0) & 0xff;
   531	        let seq = rd32(elem, ELEM_SEQ).unwrap_or(0) & 0xffff;
   532	        self.last_rx_reject = reason << 24 | count << 16 | seq;
   533	    }
   534	
   535	    /// Back to the `new()` state in place.
   536	    pub fn reset(&mut self) {
   537	        // Field by field: a whole-struct assignment lowers to `memset`, which the kernel
   538	        // module gate rejects.
   539	        self.msgq.reset();
   540	        self.tx_seq = 0;
   541	        self.rx_seq = 0;
   542	        self.last_rx_reject = 0;
   543	        // `black_box` keeps these loops from being lowered to `memset` too.
   544	        for h in self.rx_history.iter_mut() {
   545	            *h = core::hint::black_box(0);
   546	        }
   547	        self.rx_records = 0;
   548	        for d in self.rpc_diag.iter_mut() {
   549	            *d = core::hint::black_box(0);
   550	        }
   551	    }
   552	
   553	    /// `GspMsgQueueSendCommand` (non-CC). `elem` holds the element: bytes `0x30..` are
   554	    /// the RPC (header + payload) the caller wrote; the element header is filled here.
   633	                    // the next one.
   634	                    let rpc_len = u64::from(rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0));
   635	                    let need = (QUEUE_ELEMENT_HDR_SIZE + rpc_len).div_ceil(PAGE as u64);
   636	                    if n_elements == 0
   637	                        || u64::from(n_elements) < need
   638	                        || n_elements as usize * PAGE > ELEMENT_BUF_BYTES
   639	                    {
   640	                        self.note_reject(rx_reject::COUNT, elem);
   641	                        return Err(status::INVALID_DATA);
   642	                    }
   643	                    if self.msgq.rx_available(mem) < n_elements {
   644	                        self.note_reject(rx_reject::INCOMPLETE, elem);
   645	                        return Ok(None);
   646	                    }
   647	                }
   648	                i += 1;
   649	            }
   650	            if status.is_ok() {
   651	                let len = QUEUE_ELEMENT_HDR_SIZE as usize
   652	                    + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
   653	                if len > ELEMENT_BUF_BYTES || checksum32(elem, len) != 0 {
   654	                    self.note_reject(rx_reject::CHECKSUM, elem);
   655	                    status = Err(status::INVALID_DATA);
   656	                } else {
   657	                    let seq = rd32(elem, ELEM_SEQ).unwrap_or(0);
   658	                    if seq != self.rx_seq {
   659	                        if seq < self.rx_seq && self.rx_seq - seq < seq_mismatch_diff {
   660	                            seq_mismatch_diff = self.rx_seq - seq;
   661	                            let _ = self.msgq.rx_mark_consumed(mem, n_elements);
   662	                            max_retries += 1;
   663	                        }
   664	                        self.note_reject(rx_reject::SEQUENCE, elem);
   665	                        status = Err(status::INVALID_DATA);
   666	                    } else {
   667	                        break;
   668	                    }
   669	                }
   670	            }
   671	            retries += 1;
   672	        }
   673	        let mut result = status.map(|_| 0usize);
   674	        if retries == 0 || status.is_ok() {
   675	            let msg_len =
   676	                QUEUE_ELEMENT_HDR_SIZE as usize + rd32(elem, ELEM_RPC_LENGTH).unwrap_or(0) as usize;
   677	            result = if !(ELEM_MIN_LEN..=ELEMENT_BUF_BYTES).contains(&msg_len) {
   678	                self.note_reject(rx_reject::LENGTH, elem);
   679	                Err(status::INVALID_PARAM_STRUCT)
   680	            } else {
   681	                Ok(msg_len)
   682	            };
   683	        }
   684	        self.rx_seq = self.rx_seq.wrapping_add(1);
   685	        if self.msgq.rx_mark_consumed(mem, n_elements).is_err() {
   686	            self.note_reject(rx_reject::CONSUME, elem);
   687	            result = Err(status::GENERIC);
   688	        }
   689	        if result.is_ok() {
   690	            let f = rd32(elem, QUEUE_ELEMENT_HDR_SIZE as usize + 12).unwrap_or(0);
   691	            self.rx_history[self.rx_records as usize % RX_HISTORY] = f;
   692	            self.rx_records = self.rx_records.wrapping_add(1);
   693	        }
   694	        result.map(Some)
   695	    }
   696	}
   697	
   698	#[cfg(test)]
   699	mod tests;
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
   539	/// `NV_PFALCON_FALCON_MAILBOX0` of GSP and the LibOS "processor suspended" flag
   540	/// (`INTERRUPT_PROCESSOR_SUSPENDED_VALUE`, `kernel_gsp_tu102.c`).
   541	const NV_PGSP_FALCON_MAILBOX0: u32 = 0x0011_0040;
   542	const PROCESSOR_SUSPENDED: u32 = 0x8000_0000;
   543	/// GSP `NV_PRISCV_RISCV_CPUCTL` and its `HALTED` bit (4:4, ampere `dev_riscv_pri.h`).
   544	const NV_PGSP_RISCV_CPUCTL: u32 = 0x0011_1388;
   545	const CPUCTL_HALTED: u32 = 1 << 4;
   546	
   547	/// A register value that is real data: not all ones (dead bus / surprise removal) and not
   548	/// a PRI error code (`0xbadXXXXX`, the family stock's checked reads flag).
   549	pub const fn valid_reg_read(v: u32) -> bool {
   550	    v != u32::MAX && (v & 0xfff0_0000) != 0xbad0_0000
   551	}
   552	
   553	/// Idle-poll budgets (10 µs each) for [`unload_gsp_rm_r595`].
   554	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   555	pub struct R595UnloadPolls {
   556	    pub send: u32,
   557	    pub reply: u32,
   558	    pub suspend: u32,
   559	    pub halt: u32,
   560	}
   561	
   562	impl R595UnloadPolls {
   563	    /// Reply: `_issueRpcAndWait` grants `defaultus + defaultus / 2` (6 s with the Linux
   564	    /// graphics default); suspend and halt: `GPU_TIMEOUT_DEFAULT` (4 s).
   565	    pub const SILICON: Self = Self {
   566	        send: 100_000,
   567	        reply: 600_000,
   568	        suspend: 400_000,
   569	        halt: 400_000,
   570	    };
   571	}
   572	
   573	/// `kgspUnloadRm` (normal unload) for GSP-RM booted by FSP: `UNLOADING_GUEST_DRIVER`
   574	/// (`rpc_unloading_guest_driver_v1F_07` = {bInPMTransition 0, bGc6Entering 0, newLevel 0})
   575	/// sent with `_issueRpcAndWait` (header sequence `sequence`, the RPC counter), wait for
   576	/// its reply (events in between are dropped), `kgspWaitForProcessorSuspend_TU102`
   577	/// (`MAILBOX0 & 0x8000_0000`), then `kgspTeardown_GH100` (`kflcnWaitForHaltRiscv_GA102`:
   578	/// `CPUCTL.HALTED`). Stock logs the RPC failure but still waits; so does this.
   579	/// `halted` reports whether `HALTED` was observed, independent of the RPC outcome: only
   580	/// a halted core lets the caller hand its DMA buffers back.
   581	#[inline(never)]
   582	#[allow(clippy::too_many_arguments)]
   583	pub fn unload_gsp_rm_r595<H: SequencerHost>(
   584	    host: &mut H,
   585	    q: &mut GspRpcQueue,
   586	    mem: &mut (impl QueueMem + ?Sized),
   587	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   588	    st: &mut R595Rpc,
   589	    polls: R595UnloadPolls,
   590	) -> R595Unload {
   591	    // bInPMTransition, bGc6Entering, pad, newLevel. `_issueRpcAndWait`: refused without a
   592	    // send once fatal (RESET_REQUIRED), stock result mapping, first matching reply wins.
   593	    let payload = [0u8; 8];
   594	    let rpc_status = issue_rpc_and_wait_r595(
   595	        host,
   596	        q,
   597	        mem,
   598	        elem,
   599	        st,
   600	        func::UNLOADING_GUEST_DRIVER,
   601	        &payload,
   602	        polls.send,
   603	        polls.reply,
   604	    )
   605	    .map(|_| ());
   606	    // An all-ones read is a dead bus or PRI error, never a valid flag.
   607	    let mut suspended = false;
   608	    for _ in 0..polls.suspend.max(1) {
   609	        match host.read32(NV_PGSP_FALCON_MAILBOX0) {
   610	            Ok(v) if valid_reg_read(v) && v & PROCESSOR_SUSPENDED != 0 => {
   611	                suspended = true;
   612	                break;
   613	            }
   614	            Ok(_) => host.delay_us(10),
   615	            Err(_) => break,
   616	        }
   617	    }
   618	    let mut halted = false;
   619	    let mut halt_status = Err(NV_ERR_TIMEOUT);
   620	    for _ in 0..polls.halt.max(1) {
   621	        match host.read32(NV_PGSP_RISCV_CPUCTL) {
   622	            Ok(v) if valid_reg_read(v) && v & CPUCTL_HALTED != 0 => {
   623	                halted = true;
   825	    let (plen, result) = wait_reply_raw_r595(host, q, mem, elem, st, function, seq, reply_polls)?;
   826	    map_rpc_result(result)?;
   827	    Ok(plen)
   828	}
   829	
   830	/// `rpcRecvPoll(function, sequence)` without evaluating the reply's `rpc_result`:
   831	/// returns the payload length and the raw result.
   832	#[allow(clippy::too_many_arguments)]
   833	fn wait_reply_raw_r595<H: SequencerHost>(
   834	    host: &mut H,
   835	    q: &mut GspRpcQueue,
   836	    mem: &mut (impl QueueMem + ?Sized),
   837	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   838	    st: &mut R595Rpc,
   839	    function: u32,
   840	    seq: u32,
   841	    reply_polls: u32,
   842	) -> Result<(usize, u32), NvStatus> {
   843	    let mut deadline = Deadline::new(host, RPC_RECV_TIMEOUT_US, reply_polls);
   844	    let mut drain = 0u32;
   845	    let mut expired = false;
   846	    loop {
   847	        match recv_rpc_r595(q, mem, elem)? {
   848	            Some((rpc, plen)) => {
   849	                if rpc.function == function && rpc.sequence == seq {
   850	                    return Ok((plen, rpc.rpc_result));
   851	                }
   852	                if is_fatal_event(rpc.function) {
   853	                    st.fatal = true;
   854	                    return Err(NV_ERR_RESET_REQUIRED);
   855	                }
   856	                if expired {
   857	                    drain += 1;
   858	                    if drain >= FINAL_DRAIN_RECORDS {
   859	                        break;
   860	                    }
   861	                } else {
   862	                    expired = deadline.expired(host);
   863	                }
   864	            }
   865	            None => {
   866	                if expired {
   867	                    break;
   868	                }
   869	                if deadline.expired(host) {
   870	                    expired = true;
   871	                    continue;
   872	                }
   873	                host.delay_us(10);
   874	            }

exec
/bin/bash -lc "grep -nE 'bringup note 4753000[15]|dmesg' reports/blackwell-gb202-r595-attempt-serial.log | tail -40; nl -ba src/nvidia/src/gpu/gsp_fsp.rs | sed -n '453,540p'; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2560,2645p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
445:[    0.418788] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
447:[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
448:sh: can't open /[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
452:[    0.418788] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
454:[    3.639064] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
455:[    4.446452] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
   453	
   454	/// `NVDM_PAYLOAD_COT` (`#pragma pack(1)`), as `kfspPrepareBootCommands_GH100` fills it.
   455	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   456	pub struct CotPayload<'a> {
   457	    /// `pKernelFsp->cotPayloadVersion`: 2 on GB10x/GB20x, 1 on GH100.
   458	    pub version: u16,
   459	    pub gsp_fmc_sysmem_offset: u64,
   460	    pub frts_sysmem_offset: u64,
   461	    pub frts_sysmem_size: u32,
   462	    /// Offset from the end of FB.
   463	    pub frts_vidmem_offset: u64,
   464	    pub frts_vidmem_size: u32,
   465	    /// FMC image hash (48 bytes), public key and signature from the FMC bindata.
   466	    pub hash384: &'a [u8],
   467	    pub public_key: &'a [u8],
   468	    pub signature: &'a [u8],
   469	    /// `GSP_FMC_BOOT_PARAMS` bus address (`kfspGetGspBootArgs`, GSP-RM mode).
   470	    pub gsp_boot_args_sysmem_offset: u64,
   471	}
   472	
   473	/// `sizeof(NVDM_PAYLOAD_COT)`.
   474	pub const COT_PAYLOAD_BYTES: usize = 2 + 2 + 8 + 8 + 4 + 8 + 4 + 48 + 384 + 384 + 8;
   475	
   476	impl CotPayload<'_> {
   477	    pub fn encode(&self, out: &mut [u8; COT_PAYLOAD_BYTES]) -> Result<(), NvStatus> {
   478	        if self.hash384.len() != 48 || self.public_key.len() > 384 || self.signature.len() > 384 {
   479	            return Err(status::INVALID_ARGUMENT);
   480	        }
   481	        zero_bytes_novec(out);
   482	        let mut o = 0usize;
   483	        let mut put = |b: &[u8], len: usize| {
   484	            copy_bytes_novec(&mut out[o..o + b.len()], b);
   485	            o += len;
   486	        };
   487	        put(&self.version.to_le_bytes(), 2);
   488	        put(&(COT_PAYLOAD_BYTES as u16).to_le_bytes(), 2);
   489	        put(&self.gsp_fmc_sysmem_offset.to_le_bytes(), 8);
   490	        put(&self.frts_sysmem_offset.to_le_bytes(), 8);
   491	        put(&self.frts_sysmem_size.to_le_bytes(), 4);
   492	        put(&self.frts_vidmem_offset.to_le_bytes(), 8);
   493	        put(&self.frts_vidmem_size.to_le_bytes(), 4);
   494	        put(self.hash384, 48);
   495	        put(self.public_key, 384);
   496	        put(self.signature, 384);
   497	        put(&self.gsp_boot_args_sysmem_offset.to_le_bytes(), 8);
   498	        Ok(())
   499	    }
   500	}
   501	
   502	/// `GSP_DMA_TARGET`.
   503	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   504	#[repr(u32)]
   505	pub enum GspDmaTarget {
   506	    LocalFb = 0,
   507	    CoherentSystem = 1,
   508	    NoncoherentSystem = 2,
   509	}
   510	
   511	/// `sizeof(GSP_FMC_BOOT_PARAMS)` (natural alignment; checked by the oracle).
   512	pub const GSP_FMC_BOOT_PARAMS_BYTES: usize = 0x58;
   513	
   514	/// `GSP_FMC_BOOT_PARAMS` as `kgspSetupGspFmcArgs_GH100` fills it for a normal boot with no
   515	/// Confidential Computing, no NVLink proxy keys and no SPDM.
   516	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   517	pub struct GspFmcBootParams {
   518	    pub regkeys: u32,
   519	    pub wpr_meta_target: GspDmaTarget,
   520	    pub wpr_meta_size: u32,
   521	    pub wpr_meta_offset: u64,
   522	    pub libos_args_target: GspDmaTarget,
   523	    pub libos_args_offset: u64,
   524	}
   525	
   526	impl GspFmcBootParams {
   527	    /// Layout (595 `gspifpub.h`, verified by `tools/oracle_gsp_595.py`): initParams 0x00;
   528	    /// bootGspRmParams 0x08 {target, gspRmDescSize 0x0c, gspRmDescOffset 0x10,
   529	    /// wprCarveoutOffset 0x18, wprCarveoutSize 0x20, bIsGspRmBoot 0x24, bInstInSysMode 0x25};
   530	    /// gspRmParams 0x28 {target, bootArgsOffset 0x30}; gspSpdmParams 0x38; gspRmMemParams 0x4c.
   531	    pub fn encode(&self, out: &mut [u8; GSP_FMC_BOOT_PARAMS_BYTES]) {
   532	        zero_bytes_novec(out);
   533	        let mut put = |o: usize, b: &[u8]| copy_bytes_novec(&mut out[o..o + b.len()], b);
   534	        // initParams.regkeys
   535	        put(0x00, &self.regkeys.to_le_bytes());
   536	        // bootGspRmParams: target, gspRmDescSize, gspRmDescOffset, wprCarveoutOffset,
   537	        // wprCarveoutSize, bIsGspRmBoot, bInstInSysMode
   538	        put(0x08, &(self.wpr_meta_target as u32).to_le_bytes());
   539	        put(0x0c, &self.wpr_meta_size.to_le_bytes());
   540	        put(0x10, &self.wpr_meta_offset.to_le_bytes());
  2560	    }
  2561	    let layout = SharedQueueLayout::silicon_default();
  2562	    let mut ws = HeapWorkspace::allocate()?;
  2563	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2564	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2565	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2566	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2567	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2568	    if let Err(e) = prepared {
  2569	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2570	        return Err(e);
  2571	    }
  2572	
  2573	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2574	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2575	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2576	    // (stock marks it so), so the latch is set even though nothing was published.
  2577	    let admitted = (|| {
  2578	        let mut guard = unsafe { lease.lock_register_io() }?;
  2579	        let mut probe = R595Host {
  2580	            regs: &mut guard,
  2581	            reg_save_area: [0; 8],
  2582	        };
  2583	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2584	            &mut probe,
  2585	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2586	        )
  2587	        .map_err(|e| {
  2588	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2589	                r595_latch_recovery(gpu_id);
  2590	            }
  2591	            status_errno(e)
  2592	        })
  2593	    })();
  2594	    if let Err(e) = admitted {
  2595	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2596	        return Err(e);
  2597	    }
  2598	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2599	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2600	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2601	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2602	        return Err(-5);
  2603	    }
  2604	    let mut touched = false;
  2605	    let mut cot_sent = false;
  2606	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2607	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
  2608	    let mut halted = false;
  2609	    let mut clock_boost = false;
  2610	    let res = (|| {
  2611	        let mut guard = unsafe { lease.lock_register_io() }?;
  2612	        {
  2613	            let mut probe = R595Host {
  2614	                regs: &mut guard,
  2615	                reg_save_area: [0; 8],
  2616	            };
  2617	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  2618	            let st = ws.as_mut();
  2619	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  2620	                &mut probe,
  2621	                &mut st.r595_fsp_pkt,
  2622	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2623	            );
  2624	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  2625	                clock_boost as u8;
  2626	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  2627	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  2628	                .map_err(status_errno)?;
  2629	        }
  2630	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  2631	            // An unreadable FB-size register must not size the WPR heap.
  2632	            match guard.read(a) {
  2633	                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
  2634	                _ => Err(NvStatus(0x40)),
  2635	            }
  2636	        })
  2637	        .map_err(status_errno)?;
  2638	        let state = ws.as_mut();
  2639	        let payload = payload_boot_dma(state)?;
  2640	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  2641	        let cfg = GspBootConfig {
  2642	            boot_id,
  2643	            fb_size,
  2644	            wpr_meta_dma: wpr.mapping.address,
  2645	            radix3_elf_dma: payload.0,

exec
/bin/bash -lc "S=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c; grep -nE 'OsErrorLog|OS_ERROR_LOG|preemptiveRemovalPreviousXid|kgspUnloadRm_IMPL' \""'$S"; nl -ba src/nvidia/src/gpu/gsp_boot_r595/tests.rs | sed -n '"'1477,1523p'; grep -Rn 'nv_rs_bringup_note(' kernel-open/nvidia --include='*.c' | head -18; ls -l reports/kernel-module-codegen-validation.json; head -c 1200 reports/kernel-module-codegen-validation.json" in /mnt/6tb/nvdriver
 succeeded in 0ms:
736:_kgspRpcOsErrorLog
763:            .preemptiveRemovalPreviousXid =
764:                rpc_params->preemptiveRemovalPreviousXid
1440:            case NV_VGPU_MSG_EVENT_OS_ERROR_LOG:
1475:        case NV_VGPU_MSG_EVENT_OS_ERROR_LOG:
1476:            _kgspRpcOsErrorLog(pGpu, pRpc);
5120:kgspUnloadRm_IMPL
  1477	        RPCS,
  1478	        &mut r.q,
  1479	        &mut r.cpu,
  1480	        &r.layout,
  1481	        &mut r.elem,
  1482	        POLLS,
  1483	        &mut step,
  1484	    );
  1485	    assert_eq!(res, Err(NvStatus(0x65)));
  1486	    assert_eq!(step, R595Step::WaitInitDone);
  1487	    let snap = r595_failure_snapshot(&mut r.host, step, NvStatus(0x65), &r.elem, &r.q);
  1488	    assert_eq!(snap[24], 1 << 16 | event::GSP_LOAD_EXEC_HS_BINARY);
  1489	    // The request itself has left the 4-deep history.
  1490	    assert!(!snap[20..24].contains(&event::GSP_LOAD_EXEC_HS_BINARY));
  1491	}
  1492	
  1493	#[test]
  1494	fn first_os_error_log_is_kept_for_the_failure_notes() {
  1495	    let mut r = rig(GspFirmwareChipFamily::Tu10x, 0, vec![]);
  1496	    let mut payload = vec![0u8; 16 + 0x100];
  1497	    payload[0..4].copy_from_slice(&79u32.to_le_bytes()); // exceptType (Xid)
  1498	    payload[16..16 + 11].copy_from_slice(b"GSP failure");
  1499	    let mut elem = Box::new([0u8; ELEMENT_BUF_BYTES]);
  1500	    let rpc = RpcHeader::request(event::OS_ERROR_LOG, payload.len() as u32, 0, 0);
  1501	    rpc.encode(&mut elem[RPC_OFF..PAYLOAD_OFF]).unwrap();
  1502	    elem[PAYLOAD_OFF..PAYLOAD_OFF + payload.len()].copy_from_slice(&payload);
  1503	    note_boot_event(&mut r.q, rpc, payload.len(), &elem);
  1504	    note_boot_event(&mut r.q, rpc, 0, &elem); // a second one does not overwrite
  1505	    let d = r.q.rpc_diag;
  1506	    assert_eq!(d[diag::OS_ERROR_COUNT], 2);
  1507	    assert_eq!(d[diag::OS_ERROR_EXCEPT], 79);
  1508	    let text: Vec<u8> = d[diag::OS_ERROR_TEXT..diag::OS_ERROR_TEXT + 3]
  1509	        .iter()
  1510	        .flat_map(|w| w.to_le_bytes())
  1511	        .collect();
  1512	    assert_eq!(&text[..11], b"GSP failure");
  1513	}
kernel-open/nvidia/gpu_owner.c:392:void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)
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
/bin/bash -lc 'S=/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia; nl -ba "$S/src/kernel/gpu/gsp/kernel_gsp.c" | sed -n '"'736,788p;1420,1452p;5120,5235p'; grep -RnE 'bringup note.*\\||dmesg.*grep.*bringup' tools/vm run-attempt.sh tools/blackwell | head -40; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '38,95p'; grep -Rne '4753_00' src/nvidia/kernel | head -80" in /mnt/6tb/nvdriver
exec
/bin/bash -lc "grep -inE 'got|memcpy|memset|memmove|panic|last_response|note_r595|boot_event' reports/kernel-module-codegen-validation.json; find . -name '*.ko' -o -name 'nv_rs_kernel.o' | head -60; nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '388,409p'; ls -la tools/blackwell | head -60" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
   786	    GpuAccounting *pGpuAcct = SYS_GET_GPUACCT(pSys);
   787	    GPUACCT_GPU_INSTANCE_INFO *pGpuInstanceInfo = &pGpuAcct->gpuInstanceInfo[pGpu->gpuInstance];
   788	    RPC_PARAMS(gpuacct_perfmon_util_samples, _v1F_0E);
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
  5120	kgspUnloadRm_IMPL
  5121	(
  5122	    OBJGPU *pGpu,
  5123	    KernelGsp *pKernelGsp,
  5124	    KernelGspUnloadMode unloadMode,
  5125	    NvU32 newPmLevel
  5126	)
  5127	{
  5128	    NV_STATUS rpcStatus = NV_OK;
  5129	    NV_STATUS status;
  5130	    NvBool bInPmTransition = (unloadMode != KGSP_UNLOAD_MODE_NORMAL);
  5131	    NvBool bGc6Entering = (unloadMode == KGSP_UNLOAD_MODE_GC6_ENTER);
  5132	
  5133	    if (pKernelGsp->bGspRmForceUnloaded)
  5134	    {
  5135	        NV_PRINTF(LEVEL_ERROR, "skipping attempt to unload GSP-RM after force unload\n");
  5136	        return NV_OK;
  5137	    }
  5138	
  5139	    NV_PRINTF(LEVEL_INFO, "unloading GSP-RM\n");
  5140	    NV_RM_RPC_UNLOADING_GUEST_DRIVER(pGpu, rpcStatus, bInPmTransition, bGc6Entering, newPmLevel);
  5141	
  5142	    if (gpuIsCCFeatureEnabled(pGpu))
  5143	    {
  5144	        // FIPS: If CC enabled, we need to confirm GSP-RM was able to teardown CC state.
  5145	        kgspCheckGspRmCcCleanup_HAL(pGpu, pKernelGsp);
  5146	    }
  5147	
  5148	    // Wait for GSP-RM processor to suspend
  5149	    kgspWaitForProcessorSuspend_HAL(pGpu, pKernelGsp);
  5150	
  5151	    // Disable heartbeat checking for GSP-RM and Libos
  5152	    _kgspHeartbeatDisable(pGpu, pKernelGsp);
  5153	
  5154	    // Dump GSP-RM logs and reset before proceeding with the rest of teardown
  5155	    kgspDumpGspLogs(pKernelGsp, (pKernelGsp->preserveLogs != NV_REG_STR_RM_GSP_PRESERVE_UNLOAD_LOGS_DISABLE));
  5156	
  5157	    // Without this call, NVLOG buffers don't persist across GPU destruct, so logs would be lost
  5158	    if (pKernelGsp->preserveLogs != NV_REG_STR_RM_GSP_PRESERVE_UNLOAD_LOGS_DISABLE)
  5159	    {
  5160	        //
  5161	        // Debug WAR for Bug 5312623
  5162	        // Wrap buffers preserved here during unload aren't re-used when NVLOG re-initializes during next load.
  5163	        // Instead, a new wrap buffer is allocated and used. If the driver unloads a second/nth time, the old
  5164	        // preserved wrap buffer is deleted and the working wrap buffer becomes preserved. Thus, only the
  5165	        // wrap buffer from the last unload with NV_REG_STR_RM_GSP_PRESERVE_UNLOAD_LOGS set will be preserved.
  5166	        //
  5167	        libosPreserveLogs(&pKernelGsp->logDecode,
  5168	                          ((pKernelGsp->preserveLogs & NV_REG_STR_RM_GSP_PRESERVE_UNLOAD_LOGS_ENABLE_NO_WRAP) != 0),
  5169	                          ((pKernelGsp->preserveLogs & NV_REG_STR_RM_GSP_PRESERVE_UNLOAD_LOGS_ENABLE_WRAP) != 0));
  5170	    }
  5171	
  5172	#if RMCFG_FEATURE_GSPRM_BULLSEYE || defined(GSPRM_BULLSEYE_ENABLE)
  5173	    kgspCollectGspInstrumentation(pGpu, pKernelGsp);
  5174	#endif
  5175	
  5176	    // Teardown remaining GSP state
  5177	    status = kgspTeardown_HAL(pGpu, pKernelGsp, unloadMode);
  5178	
  5179	    //
  5180	    // To fix boot issue after GPU reset on ESXi config:
  5181	    // We still do not have root cause but looks like some sanity is failing during boot after reset is done.
  5182	    // As temp WAR, add delay of 250 ms after gsp rm unload is done.
  5183	    // Limit this to [VGPU-GSP] supported configs only and when we are in GPU RESET path.
  5184	    //
  5185	    if (API_GPU_IN_RESET_SANITY_CHECK(pGpu) &&
  5186	        gpuIsSriovEnabled(pGpu) &&
  5187	        IS_VGPU_GSP_PLUGIN_OFFLOAD_ENABLED(pGpu))
  5188	    {
  5189	        osDelay(250);
  5190	    }
  5191	
  5192	    if (rpcStatus != NV_OK)
  5193	    {
  5194	        return rpcStatus;
  5195	    }
  5196	
  5197	    return status;
  5198	}
  5199	
  5200	/*!
  5201	 * Free RPC infrastructure and KernelGsp object
  5202	 */
  5203	void
  5204	kgspDestruct_IMPL
  5205	(
  5206	    KernelGsp *pKernelGsp
  5207	)
  5208	{
  5209	    OBJGPU *pGpu = ENG_GET_GPU(pKernelGsp);
  5210	
  5211	    if (!IS_GSP_CLIENT(pGpu))
  5212	        return;
  5213	
  5214	    // set VBIOS version string back to "unknown"
  5215	    portStringCopy(pKernelGsp->vbiosVersionStr, sizeof(pKernelGsp->vbiosVersionStr), "unknown", sizeof("unknown"));
  5216	
  5217	    kgspFreeFlcnUcode(pKernelGsp->pFwsecUcode);
  5218	    pKernelGsp->pFwsecUcode = NULL;
  5219	
  5220	    kgspFreeFlcnUcode(pKernelGsp->pBooterLoadUcode);
  5221	    pKernelGsp->pBooterLoadUcode = NULL;
  5222	
  5223	    kgspFreeFlcnUcode(pKernelGsp->pBooterUnloadUcode);
  5224	    pKernelGsp->pBooterUnloadUcode = NULL;
  5225	
  5226	    kgspFreeFlcnUcode(pKernelGsp->pScrubberUcode);
  5227	    pKernelGsp->pScrubberUcode = NULL;
  5228	
  5229	    kgspFreeBootArgs_HAL(pGpu, pKernelGsp);
  5230	
  5231	    portMemFree(pKernelGsp->pSystemInfo);
  5232	    pKernelGsp->pSystemInfo = NULL;
  5233	
  5234	    portMemFree(pKernelGsp->pRegTable);
  5235	    pKernelGsp->pRegTable = NULL;
tools/blackwell/build_gb202_initramfs.sh:55:        dmesg | grep "bringup note 4753" || true
tools/blackwell/build_gb202_initramfs.sh:58:        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
tools/blackwell/build_gb202_initramfs.sh:63:        dmesg | grep "bringup note 4753" || true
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
src/nvidia/kernel/gsp_bringup.rs:77:const NOTE_GSP_STAGE: u32 = 0x4753_0001;
src/nvidia/kernel/gsp_bringup.rs:78:const NOTE_GSP_FAMILY: u32 = 0x4753_0002;
src/nvidia/kernel/gsp_bringup.rs:79:const NOTE_GSP_FW_STATUS: u32 = 0x4753_0003;
src/nvidia/kernel/gsp_bringup.rs:80:const NOTE_GSP_SEQ_CMDS: u32 = 0x4753_0004;
src/nvidia/kernel/gsp_bringup.rs:81:const NOTE_GSP_UNLOAD: u32 = 0x4753_0005;
src/nvidia/kernel/gsp_bringup.rs:83:const NOTE_GSP_UNLOAD_STATE: u32 = 0x4753_0006;
src/nvidia/kernel/gsp_bringup.rs:86:const NOTE_GSP_STATIC_INFO: u32 = 0x4753_0020;
src/nvidia/kernel/gsp_bringup.rs:88:const NOTE_GB20X_DIAG: u32 = 0x4753_0010;
src/nvidia/kernel/gsp_bringup.rs:2449:const NOTE_R595_FAILURE: u32 = 0x4753_0030;
src/nvidia/kernel/gsp_bringup.rs:2480:const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;

 succeeded in 0ms:
5:    "no_unsupported_GOT_relocations": false,
40:    "                 U __fortify_panic",
133:    "                 U memcpy",
./target/vm-module/nv_rs_edu_test.ko
./target/vm-gb202/root/nvidia_rs.ko
./target/vm/root/test.ko
./kernel-open/nvidia_rs.ko
./kernel-open/nvidia_rs_drm.ko
./kernel-open/nvidia_rs_peermem.ko
./kernel-open/nvidia_rs_modeset.ko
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
total 132
drwxrwxr-x 2 darask darask  4096 Dec  4 10:13 .
drwxrwxr-x 4 darask darask 36864 Dec  4 10:16 ..
-rw-rw-r-- 1 darask darask   774 Dec  3 05:59 build.sh
-rw-rw-r-- 1 darask darask  5047 Dec  4 06:22 build_gb202_initramfs.sh
-rw-rw-r-- 1 darask darask  3589 Dec  3 16:49 compare.py
-rw-rw-r-- 1 darask darask  4136 Dec  4 10:13 decode_r595_notes.py
-rw-rw-r-- 1 darask darask  1865 Dec  3 06:02 gpu_busy.c
-rw-rw-r-- 1 darask darask  5581 Dec  3 05:59 h2d_sweep.c
-rw-rw-r-- 1 darask darask  2691 Dec  2 11:50 hymt3_bench.py
-rw-rw-r-- 1 darask darask  2513 Dec  3 17:10 link_watch.sh
-rw-rw-r-- 1 darask darask 14139 Dec  2 10:56 llm_driver_bench.c
-rw-rw-r-- 1 darask darask   790 Dec  2 10:55 llm_kernels.cu
-rw-rw-r-- 1 darask darask  5185 Dec  3 17:11 rerun_after_iommu_pt.sh
-rw-rw-r-- 1 darask darask 12886 Dec  4 06:22 vfio_gb202_plan.py

exec
/bin/bash -lc "nm -C kernel-open/nvidia_rs.ko | grep -E 'note_r595_failure|last_response_fields|note_boot_event' | head -35; nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_global_enums.h | grep -E 'PFM_REQ_HNDLR_STATE_SYNC_CALLBACK|UNLOADING_GUEST_DRIVER' " in /mnt/6tb/nvdriver
 succeeded in 0ms:
    57	    X(RM, UNLOADING_GUEST_DRIVER,                                 47)
   278	    E(PFM_REQ_HNDLR_STATE_SYNC_CALLBACK,                      0x101a)

exec
/bin/bash -lc "stat -c '%y %n' kernel-open/nvidia_rs.ko src/nvidia/kernel/gsp_bringup.rs src/nvidia/src/gpu/gsp_boot_r595.rs src/nvidia/src/gpu/gsp_fsp.rs; ls -l kernel-open/nvidia/*rust*; find target -name '*rust*.o' | head -50; grep -nE 'GOT|memcpy|no_unsupported|--object|--report|default=' tools/check_kernel_module.py | tail -45" in /mnt/6tb/nvdriver
 succeeded in 0ms:
2026-12-04 10:15:45.685198819 +0900 kernel-open/nvidia_rs.ko
2026-12-04 10:15:35.369098019 +0900 src/nvidia/kernel/gsp_bringup.rs
2026-12-04 10:12:51.519366939 +0900 src/nvidia/src/gpu/gsp_boot_r595.rs
2026-12-04 10:11:53.859825688 +0900 src/nvidia/src/gpu/gsp_fsp.rs
-rw-rw-r-- 1 darask darask 12722896 Dec  4 10:15 kernel-open/nvidia/nv-rust.o_binary
-rw-rw-r-- 1 darask darask  3690224 Dec  4 10:15 kernel-open/nvidia/rust-core.o
target/vm-module/rust_backing.o
42:checks={'no_unresolved_private_or_Rust_runtime_symbols':not re.search(r'\b(?:nv_rs_|_RNv|_ZN|__rust_|rust_eh_personality)',undefined),'no_unsupported_GOT_relocations':'GOT'not in relocs,'no_SIMD_x87_registers':not re.search(r'%(?:[xyz]mm\d+|mm\d+|st(?:\(|\b))',assembly),'no_Rust_unwind_sections':not re.search(r'\.eh_frame|\.gcc_except_table',sections),'bounded_fixed_function_stack':max(frames.values(),default=0)<=1024,'no_dynamic_RSP_subtraction':not re.search(r'\bsub\s+%[^,]+,%rsp',assembly),'no_RSP_redzone_reference':not re.search(r'-0x[\da-f]+\(%rsp\)',assembly),'endbr64_at_data_relocation_targets':True if not ibt_enforced else all(i=='endbr64' and a==0 for _,a,i in data_relocs),'protocol_exports_present':all('nv_rs_'+s in symbols for s in ['protocol_version','gpu_capabilities','event_selftest','gpu_prepare_owned','gpu_set_probe_identity','gpu_registry_publish','gpu_registry_retire','sysmem_prepare','sysmem_close']),'distinct_diagnostic_module_name':run('modinfo','-F','name',str(module)).strip()=='nvidia_rs','no_PCI_aliases':not run('modinfo','-F','alias',str(module)).strip()}
43:report={'passed':all(checks.values()),'checks':checks,'largest_conservative_function_stack_bytes':max(frames.values(),default=0),'ibt_gate_enforced':ibt_enforced,'functions_without_endbr':sum(1 for v in first_instr.values() if v!='endbr64'),'endbr64_at_every_function_entry_informational':bool(first_instr) and all(v=='endbr64' for v in first_instr.values()),'data_relocations_to_code':len(data_relocs),'data_relocation_targets_without_endbr':sum(1 for _,a,i in data_relocs if i!='endbr64'),'data_relocations_pointing_inside_a_function':sum(1 for _,a,_ in data_relocs if a!=0),'elf_machine':re.search(r'Machine:\s+(.*)',machine).group(1).strip(),'object_sha256':hashlib.sha256(obj.read_bytes()).hexdigest(),'module_sha256':hashlib.sha256(module.read_bytes()).hexdigest(),'undefined_kernel_symbols':undefined.splitlines(),'scope':'Static codegen/export checks for the current diagnostic module only. Per-function stack accounting is not a full call-chain proof; this does not prove GPU initialization, CUDA, hardware ownership or parity.'}

exec
/bin/bash -lc "nl -ba tools/blackwell/build_gb202_initramfs.sh | sed -n '43,66p'; ls -l kernel-open/nvidia_rs.ko; grep -n 'fn status_errno' -A30 src/nvidia/kernel/gsp_bringup.rs; grep -n 'COT' src/nvidia/src/gpu/gsp_fsp/tests.rs | tail -15" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
    55	        dmesg | grep "bringup note 4753" || true
    56	        # PASS needs a clean open AND the exact stage-3 note for this BDF.
    57	        # Literal match (-F): the BDF's dots are not wildcards.
    58	        if [ \$rc -eq 0 ] && dmesg | grep -qF "\$bdf: bringup note 47530001 00000003"; then
    59	            verdict=PASS
    60	        fi
    61	    else
    62	        echo GB202_R595_NO_NODE
    63	        dmesg | grep "bringup note 4753" || true
    64	    fi
    65	else
    66	    echo GB202_R595_INSMOD_FAIL
-rw-rw-r-- 1 darask darask 8160256 Dec  4 10:15 kernel-open/nvidia_rs.ko
2026:fn status_errno(status: NvStatus) -> i32 {
2027-    match status {
2028-        NvStatus::OK => 0,
2029-        NvStatus::NOT_SUPPORTED => -95,
2030-        NvStatus::INVALID_ARGUMENT => -22,
2031-        NvStatus(0x65) => -110, // ETIMEDOUT
2032-        _ => -5,
2033-    }
2034-}
2035-
2036-/// Returns `true` when `boot_id` identifies a Turing–Blackwell GSP-RM architecture.
2037-pub const fn is_gsp_rm_arch(boot_id: &BootId) -> bool {
2038-    match boot_id.arch_family() {
2039-        Some(family) => family.uses_gsp_rm(),
2040-        None => false,
2041-    }
2042-}
2043-
2044-/// The R595 shared queue block, reached word by word (`read/write_shared_word`) and entry
2045-/// by entry (`read/write_backing`): GSP writes other parts of the same coherent block
2046-/// concurrently, so it is never copied wholesale.
2047-struct DmaQueueMem<'a> {
2048-    dma: &'a mut LinuxDma,
2049-    /// The contiguous block, or `None` when the block is `pages`.
2050-    buf: Option<&'a DmaBuffer>,
2051-    pages: &'a [Option<DmaBuffer>],
2052-    len: usize,
2053-}
2054-
2055-impl DmaQueueMem<'_> {
2056-    /// The buffer holding byte `off` and the offset inside it.
174:pub(crate) fn sample_cot() -> [u8; COT_PAYLOAD_BYTES] {
190:    let mut out = [0u8; COT_PAYLOAD_BYTES];
199:    assert_eq!(nvdm_header(NVDM_TYPE_COT), 0x1410_de7e);
201:    assert_eq!(nvdm_to_seid(NVDM_TYPE_COT), 0);
202:    assert_eq!(COT_PAYLOAD_BYTES, 860);
210:    send_and_read(&mut fsp, &cot, NVDM_TYPE_COT, &mut pkt, POLLS).unwrap();
211:    assert_eq!(fsp.nvdm_type, NVDM_TYPE_COT);
213:    assert_eq!(&fsp.msg[..COT_PAYLOAD_BYTES], &cot[..]);
240:            send_and_read(&mut fsp, &[1, 2, 3], NVDM_TYPE_COT, &mut pkt, POLLS),
252:        send_message(&mut fsp, &[0; 16], NVDM_TYPE_COT, &mut pkt, POLLS),
281:            NVDM_TYPE_COT
301:    let mut cot = [0u8; COT_PAYLOAD_BYTES];
341:    send_and_read(&mut fsp, &[1, 2, 3], NVDM_TYPE_COT, &mut pkt, POLLS).unwrap();
347:            u32::from(NVDM_TYPE_COT),
352:    let _ = send_and_read(&mut fsp, &[1], NVDM_TYPE_COT, &mut pkt, POLLS);

exec
/bin/bash -lc "cat tools/check_kernel_module.py | head -52; nm kernel-open/nvidia/nv-rust.o_binary | grep -E 'note_r595_failure|last_response_fields|note_boot_event' | head -30; readelf -Wr kernel-open/nvidia/nv-rust.o_binary | grep -Em 12 'GOT| (memset|memmove|memcpy) '" in /mnt/6tb/nvdriver
 exited 1 in 0ms:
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
 m=re.search(r'\bsub\s+\$0x([0-9a-f]+),%rsp',line)
 if m:frames[fn]=frames.get(fn,0)+int(m[1],16)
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
/bin/bash -lc "python3 -B tools/blackwell/decode_r595_notes.py /dev/stdin <<'EOF'
bringup note 47530022 00000025
bringup note 47530005 80000065
bringup note 47530006 00000002
EOF
python3 -B tools/blackwell/decode_r595_notes.py /dev/stdin <<'EOF'
bringup note 47530051 00000001
bringup note 47530054 44434241
bringup note 47530056 4c4b4a49
EOF" in /mnt/6tb/nvdriver
 succeeded in 0ms:
stages: []
unload/teardown notes: 0x80000065
unload state (b0 halted, b1 suspended): 0x00000002
stages: []
unload/teardown notes: 
-- boot events --
  OS_ERROR_LOG count 1, exceptType/Xid 0, prev Xid 0
  first error text: 'ABCD'

exec
/bin/bash -lc "readelf -rW kernel-open/nvidia_rs.ko | grep -m 4 GOT; nm -u kernel-open/nvidia/nv-rust.o_binary | grep -E ' (memcpy|memset|memmove)"'$'"'; nm kernel-open/nvidia/nv-rust.o_binary | head -30; grep -n '0x101a\\|PFM_REQ_HNDLR_STATE_SYNC_CALLBACK' src/nvidia/src/gpu/gsp_rpc.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
0000000000000000 t _RINvMNtCsasxyZCYDw83_12nv_rs_kernel11pf_softwareNtB3_10PfSoftware10with_imageNtNtNtCs4wok82BDgti_10nv_rs_core3gpu5stage6SanityNCNCNvXse_NtB5_13adapter_startNtB2a_10StageOwnerNtB1f_8Services6sanity00EB5_
0000000000000000 t _RINvMNtCsasxyZCYDw83_12nv_rs_kernel11pf_softwareNtB3_10PfSoftware10with_imageNtNtNtNtCs4wok82BDgti_10nv_rs_core3gpu5timer4init9SelectionNCNCNvNtB5_13adapter_start17timer_init_locked00EB5_
0000000000000000 t _RINvMNtCsasxyZCYDw83_12nv_rs_kernel11pf_softwareNtB3_10PfSoftware10with_imageTbbbbmmmENCNCNvMsd_NtB5_13adapter_startNtB1w_10StageOwner12run_pre_init00EB5_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu14thread_timeoutNtB3_4Node10initializeINtNtCsasxyZCYDw83_12nv_rs_kernel10scheduling14ThreadServicesNtNtB1i_13adapter_start22UnavailableDiagnosticsEEB1i_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space10drop_levelNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB1b_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space10invalidateNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB1b_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space10levels_forNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB1b_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space10map_systemNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB1b_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space10unmap_keptNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB1b_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space19instance_block_initNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB1k_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space5levelNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB15_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space5unmapNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB15_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space7entriesNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB17_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3gpu8pmu_bar2NtB3_5Space8bar2_mapNtNtCsasxyZCYDw83_12nv_rs_kernel11pmu_bringup5PmuIoEB18_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3mmu6praminNtB3_6Window6selectINtNtB5_10bar2_setup4Bar0NtNtCsasxyZCYDw83_12nv_rs_kernel13adapter_start6Bar2IoEEB1u_
0000000000000000 t _RINvMNtNtCs4wok82BDgti_10nv_rs_core3mmu6praminNtB3_6Window7currentINtNtB5_10bar2_setup4Bar0NtNtCsasxyZCYDw83_12nv_rs_kernel13adapter_start6Bar2IoEEB1v_
0000000000000000 t _RINvMs0_NtCsasxyZCYDw83_12nv_rs_kernel15timeout_runtimeINtB6_9OperationNtNtB8_15device_software14PinnedIdentityE9with_datamNCNCNvNtB8_13adapter_start12bar2_bringups_00EB8_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core3gpu17gv100_irq_serviceNtB6_20StormGuardedServicer14thread_serviceNtNtCsasxyZCYDw83_12nv_rs_kernel12rmapi_engine10LiveEngineEB1I_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core3mmu12engine_cacheINtB6_11EngineCacheKj16_E8discoverNtNtCsasxyZCYDw83_12nv_rs_kernel3gpu18LockedGpuRegistersEB1u_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core5rmapi6clientNtB6_9ShareList13set_inheritedNCINvMs0_NtB8_6serverINtB1q_6ServerKj0_KB1R_NtNtNtCsasxyZCYDw83_12nv_rs_kernel10rmapi_node12kernel_alloc11KernelAllocE7controlINtNtB8_3gpu5BoundKB1R_B1Z_ENtNtB8_4node8NoSystemE0EB25_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core5rmapi6serverINtB6_6ServerKj0_KB11_NtNtNtCsasxyZCYDw83_12nv_rs_kernel10rmapi_node12kernel_alloc11KernelAllocE11free_clientINtNtB8_3gpu5BoundKB11_B19_EEB1f_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core5rmapi6serverINtB6_6ServerKj0_KB11_NtNtNtCsasxyZCYDw83_12nv_rs_kernel10rmapi_node12kernel_alloc11KernelAllocE14destroy_listedINtNtB8_3gpu5BoundKB11_B19_EEB1f_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core5rmapi6serverINtB6_6ServerKj0_KB11_NtNtNtCsasxyZCYDw83_12nv_rs_kernel10rmapi_node12kernel_alloc11KernelAllocE14update_pendingINtNtB8_3gpu5BoundKB11_B19_EEB1f_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core5rmapi6serverINtB6_6ServerKj0_KB11_NtNtNtCsasxyZCYDw83_12nv_rs_kernel10rmapi_node12kernel_alloc11KernelAllocE16build_free_orderINtNtB8_3gpu5BoundKB11_B19_EEB1f_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core5rmapi6serverINtB6_6ServerKj0_KB11_NtNtNtCsasxyZCYDw83_12nv_rs_kernel10rmapi_node12kernel_alloc11KernelAllocE4freeINtNtB8_3gpu5BoundKB11_B19_EEB1f_
0000000000000000 t _RINvMs0_NtNtCs4wok82BDgti_10nv_rs_core5rmapi6serverINtB6_6ServerKj0_KB11_NtNtNtCsasxyZCYDw83_12nv_rs_kernel10rmapi_node12kernel_alloc11KernelAllocE5allocINtNtB8_3gpu5BoundKB11_B19_EEB1f_
0000000000000000 t _RINvMs1_NtCsasxyZCYDw83_12nv_rs_kernel12thread_stateNtB6_8Registry5enterINtNtB8_10scheduling14ThreadServicesNtNtB8_13adapter_start22UnavailableDiagnosticsEEB8_
0000000000000000 t _RINvMs1_NtNtCs4wok82BDgti_10nv_rs_core3gpu8gsp_msgqNtB6_12MsgqEndpoint16rx_mark_consumedNtNtCsasxyZCYDw83_12nv_rs_kernel11gsp_bringup11DmaQueueMemEB1s_
0000000000000000 t _RINvMs1_NtNtCs4wok82BDgti_10nv_rs_core3mmu10bar1_setupNtB6_5Space10invalidateNtNtCsasxyZCYDw83_12nv_rs_kernel12bar1_bringup6Bar1IoEB1h_
0000000000000000 t _RINvMs1_NtNtCs4wok82BDgti_10nv_rs_core3mmu10bar1_setupNtB6_5Space12block_offsetNtNtCsasxyZCYDw83_12nv_rs_kernel12bar1_bringup6Bar1IoEB1j_
206:    pub const PFM_REQ_HNDLR_STATE_SYNC_CALLBACK: u32 = 0x101a;

codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| Medium | The FSP offsets are correct. The packed MCTP header is 7 bytes, the NVDM type is at byte 7, and the three `u32` fields start at 8, 12 and 16. `&*bootstrap.pkt` safely borrows the buffer. A validated COT reply stays there until the snapshot, but a COT receive timeout leaves the **outgoing request** there. The notes then print the FMC DMA address as `commandNvdmType` and `errorCode`. An earlier failure can leave a clock-boost packet. | [Stock MCTP header:27](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/gpu/fsp/kern_fsp_cot_payload.h:27), [stock response parser:528](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:528), [send/wait/read:383](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_fsp.rs:383), [COT address:489](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_fsp.rs:489), [note emission:2468](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2468) | Capture the fields inside `read_response` after type and length validation, before mapping `errorCode`. Emit COT notes only for a captured reply identifying COT. This preserves genuine FSP error replies. |
| Medium | The decoder hides the primary boot error when post-init and unload both fail. The kernel correctly preserves the post-init status in `0x47530022` and returns it first, consistent with stock. The decoder prints only the unload outcome. Its state bits are correct. `0x47530005` carries the combined unload result and can report a halt failure after a successful RPC. | [Post-init status:2778](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2778), [state and precedence:2816](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2816), [combined result:637](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:637), [decoder:49](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:49), [stock init:5060](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5060) | Decode `0x47530022` as the primary post-init failure and label `0x47530005` as the unload result. Keep the kernel return ordering. |
| Low | The `OS_ERROR_LOG` offsets **0, 4, 16** and the 20-word note range **`0x47530050`–`0x47530063`** match. The copy is bounded, but it logs bytes past the first NUL, while stock prints `errString` with `%s`. A short payload also loses its final 1–3 text bytes because the reader requires a complete word. | [Stock layout:1622](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:1622), [stock logging:770](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:770), [text capture:473](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:473), [note emission:2475](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2475) | Pack available bytes up to the first NUL or 64 bytes, zero-padding the remaining note bytes. |
| Low | The decoder double-counts real log output. On the supplied attempt it prints stages `[1, 2, 1, 2]` and two `dead0001` verdicts. The second pair has the same kernel timestamps as the first. | [Decoder:40](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:40), [console records:445](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:445), [dmesg replay:452](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:452) | Deduplicate replayed records by kernel timestamp, BDF, note ID and value. Preserve genuine repeated stages. |
| Low | The listed function IDs and snapshot indices match. On partial logs, however, the decoder substitutes zero for missing event words, which can fabricate Xid `0` or terminate the text early. It also omits the boot event `PFM_REQ_HNDLR_STATE_SYNC_CALLBACK` (`0x101a`) from its name map. | [Decoder IDs:28](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:28), [missing-word handling:69](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:69), [snapshot order:1032](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:1032), [stock event ID:278](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_global_enums.h:278) | Keep missing words distinct from zero, mark incomplete text at the first gap, and add the `0x101a` label. |
tokens used
88,267
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| Medium | The FSP offsets are correct. The packed MCTP header is 7 bytes, the NVDM type is at byte 7, and the three `u32` fields start at 8, 12 and 16. `&*bootstrap.pkt` safely borrows the buffer. A validated COT reply stays there until the snapshot, but a COT receive timeout leaves the **outgoing request** there. The notes then print the FMC DMA address as `commandNvdmType` and `errorCode`. An earlier failure can leave a clock-boost packet. | [Stock MCTP header:27](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/gpu/fsp/kern_fsp_cot_payload.h:27), [stock response parser:528](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/fsp/arch/hopper/kern_fsp_gh100.c:528), [send/wait/read:383](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_fsp.rs:383), [COT address:489](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_fsp.rs:489), [note emission:2468](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2468) | Capture the fields inside `read_response` after type and length validation, before mapping `errorCode`. Emit COT notes only for a captured reply identifying COT. This preserves genuine FSP error replies. |
| Medium | The decoder hides the primary boot error when post-init and unload both fail. The kernel correctly preserves the post-init status in `0x47530022` and returns it first, consistent with stock. The decoder prints only the unload outcome. Its state bits are correct. `0x47530005` carries the combined unload result and can report a halt failure after a successful RPC. | [Post-init status:2778](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2778), [state and precedence:2816](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2816), [combined result:637](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:637), [decoder:49](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:49), [stock init:5060](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5060) | Decode `0x47530022` as the primary post-init failure and label `0x47530005` as the unload result. Keep the kernel return ordering. |
| Low | The `OS_ERROR_LOG` offsets **0, 4, 16** and the 20-word note range **`0x47530050`–`0x47530063`** match. The copy is bounded, but it logs bytes past the first NUL, while stock prints `errString` with `%s`. A short payload also loses its final 1–3 text bytes because the reader requires a complete word. | [Stock layout:1622](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-structures.h:1622), [stock logging:770](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:770), [text capture:473](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:473), [note emission:2475](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2475) | Pack available bytes up to the first NUL or 64 bytes, zero-padding the remaining note bytes. |
| Low | The decoder double-counts real log output. On the supplied attempt it prints stages `[1, 2, 1, 2]` and two `dead0001` verdicts. The second pair has the same kernel timestamps as the first. | [Decoder:40](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:40), [console records:445](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:445), [dmesg replay:452](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:452) | Deduplicate replayed records by kernel timestamp, BDF, note ID and value. Preserve genuine repeated stages. |
| Low | The listed function IDs and snapshot indices match. On partial logs, however, the decoder substitutes zero for missing event words, which can fabricate Xid `0` or terminate the text early. It also omits the boot event `PFM_REQ_HNDLR_STATE_SYNC_CALLBACK` (`0x101a`) from its name map. | [Decoder IDs:28](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:28), [missing-word handling:69](/mnt/6tb/nvdriver/tools/blackwell/decode_r595_notes.py:69), [snapshot order:1032](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:1032), [stock event ID:278](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/vgpu/rpc_global_enums.h:278) | Keep missing words distinct from zero, mark incomplete text at the first gap, and add the `0x101a` label. |
