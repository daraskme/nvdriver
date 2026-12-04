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
session id: 01a23f25-0244-7ec0-895c-613fbb682d53
--------
user
Adversarial review, round 21, narrow. Round 20 (reports/codex-review-r595-round20.md) findings were addressed; verify only these against stock /home/darask/src/open-gpu-kernel-modules-595.99.02: (1) src/nvidia/src/gpu/gsp_sysinfo_595.rs: cl_pdb constants now in 595 clSyncWithGsp_IMPL order (NOSNOOP_NOT_CAPABLE 17, UPSTREAM_LTR 27, UNSUPPORTED 31, IO_COHERENT 32); for_host sets bits 0|32 (+17 under KVM passthrough) and upstream_address_valid=1. Are these exactly what stock sets for a KVM passthrough guest with no upstream port found, or are other CL bits/fields (e.g. from objClInitPcieChipset with an unknown chipset, UNSUPPORTED_CHIPSET, ASPM flags, bGpuBehindBridge) also set by stock there? (2) The oracle patch reports/blackwell-gb202-oracle-patch.diff (init RPCs 0x48/0x49/0x47 only, seq and gpu tagged, INIT_DONE result print). (3) tools/blackwell/build_gb202_oracle_initramfs.sh guest init (stages, config dump, minor from /proc/driver/nvidia/gpus/<bdf>/information, rmmod evidence). (4) tools/blackwell/oracle_diff.py: strict completeness (exit 2), header/length checks, continuation reassembly, ordered registry comparison, policy-field comparison with OURS. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: oracle run READY or NOT READY to propose to the operator.
codex
I’ll check the four round-20 fixes against the local 595.99.02 source and exercise the comparator with in-memory fixtures. I’ll keep the review read-only and offline.
exec
/bin/bash -lc "rg -n 'clSyncWithGsp_IMPL|objClInitPcieChipset|bGpuBehindBridge|upstreamAddressValid' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src | head -160" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc 'nl -ba tools/blackwell/oracle_diff.py' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'cat reports/codex-review-r595-round20.md; nl -ba src/nvidia/src/gpu/gsp_sysinfo_595.rs' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	#!/usr/bin/env python3
     2	"""Compare the stock 595.99.02 init payloads (oracle guest, NVORACLE dumps) with ours.
     3	
     4	    oracle_diff.py reports/blackwell-gb202-oracle-serial.log
     5	
     6	Read-only. The oracle module (tools/blackwell/build_gb202_oracle_initramfs.sh) dumps every
     7	early command-queue element as sent ("NVORACLE tx <n> len <l> fn <f>" + 32-byte hex lines)
     8	and the GspFwWprMeta ("NVORACLE wpr <off> <hex>"). This prints:
     9	  - the init RPCs stock sends, in order (ours: GSP_SET_SYSTEM_INFO 0x48, SET_REGISTRY 0x49);
    10	  - GspSystemInfo (595 layout, src/nvidia/src/gpu/gsp_sysinfo_595.rs) field by field,
    11	    flagging fields stock sets non-zero that `GspSystemInfo595::for_host` leaves at zero;
    12	  - the packed registry, against NV_PARMS_595 + defaults (src/nvidia/src/gpu/gsp_registry_595.rs);
    13	  - the WPR meta hex.
    14	"""
    15	from __future__ import annotations
    16	
    17	import re
    18	import struct
    19	import sys
    20	from pathlib import Path
    21	
    22	ROOT = Path(__file__).resolve().parents[2]
    23	ELEM_HDR = 0x30   # GSP_MSG_QUEUE_ELEMENT header (gsp_queues::QUEUE_ELEMENT_HDR_SIZE)
    24	RPC_HDR = 0x20    # rpc_message_header_v
    25	FUNCS = {0x48: "GSP_SET_SYSTEM_INFO", 0x49: "SET_REGISTRY", 0x47: "CONTINUATION_RECORD"}
    26	
    27	# (offset, size, name) in GspSystemInfo (595), from GspSystemInfo595::encode.
    28	SYSINFO = [
    29	    (0x00, 8, "gpuPhysAddr"), (0x08, 8, "gpuPhysFbAddr"), (0x10, 8, "gpuPhysInstAddr"),
    30	    (0x18, 8, "gpuPhysIoAddr"), (0x20, 8, "nvDomainBusDeviceFunc"),
    31	    (0x28, 8, "simAccessBufPhysAddr"), (0x30, 8, "notifyOpSharedSurfacePhysAddr"),
    32	    (0x38, 8, "pcieAtomicsOpMask"), (0x40, 8, "consoleMemSize"), (0x48, 8, "maxUserVa"),
    33	    (0x50, 4, "pciConfigMirrorBase"), (0x54, 4, "pciConfigMirrorSize"),
    34	    (0x58, 4, "PCIDeviceID"), (0x5c, 4, "PCISubDeviceID"), (0x60, 4, "PCIRevisionID"),
    35	    (0x64, 4, "pcieAtomicsCplDeviceCapMask"), (0x68, 1, "oorArch"),
    36	    (0x70, 8, "clPdbProperties"), (0x78, 4, "Chipset"), (0x7c, 1, "bGpuBehindBridge"),
    37	    (0x7d, 1, "bFlrSupported"), (0x7e, 1, "b64bBar0Supported"), (0x7f, 1, "bMnocAvailable"),
    38	    (0x80, 4, "chipsetL1ssEnable"), (0x84, 1, "bUpstreamL0sUnsupported"),
    39	    (0x85, 1, "bUpstreamL1Unsupported"), (0x86, 1, "bUpstreamL1PorSupported"),
    40	    (0x87, 1, "bUpstreamL1PorMobileOnly"), (0x88, 1, "bSystemHasMux"),
    41	    (0x89, 1, "upstreamAddressValid"),
    42	    (0x8a, 2, "FHBBusInfo.deviceID"), (0x8c, 2, "FHBBusInfo.vendorID"),
    43	    (0x8e, 2, "FHBBusInfo.subdeviceID"), (0x90, 2, "FHBBusInfo.subvendorID"),
    44	    (0x92, 1, "FHBBusInfo.revisionID"),
    45	    (0x94, 2, "chipsetIDInfo.deviceID"), (0x96, 2, "chipsetIDInfo.vendorID"),
    46	    (0x98, 2, "chipsetIDInfo.subdeviceID"), (0x9a, 2, "chipsetIDInfo.subvendorID"),
    47	    (0x9c, 1, "chipsetIDInfo.revisionID"),
    48	    (0x344, 4, "hypervisorType"), (0x348, 2, "virtualConfigBits"), (0x34a, 1, "bIsPassthru"),
    49	    (0x350, 8, "sysTimerOffsetNs"), (0x358, 4, "gspVFInfo.totalVFs"),
    50	    (0x35c, 4, "gspVFInfo.firstVFOffset"), (0x360, 8, "gspVFInfo.FirstVFBar0Address"),
    51	    (0x368, 8, "gspVFInfo.FirstVFBar1Address"), (0x370, 8, "gspVFInfo.FirstVFBar2Address"),
    52	    (0x378, 1, "gspVFInfo.b64bitBar0"), (0x379, 1, "gspVFInfo.b64bitBar1"),
    53	    (0x37a, 1, "gspVFInfo.b64bitBar2"), (0x380, 1, "bIsPrimary"),
    54	    (0x381, 1, "bIsUnixHdmiFrlComplianceEnabled"), (0x382, 1, "isGridBuild"),
    55	    (0x384, 4, "pcieLinkCap"), (0x388, 4, "gridBuildCsp"),
    56	    (0x38c, 1, "bPreserveVideoMemoryAllocations"), (0x38d, 1, "bTdrEventSupported"),
    57	    (0x38e, 1, "bFeatureStretchVblankCapable"),
    58	    (0x38f, 1, "bEnableDynamicGranularityPageArrays"), (0x390, 1, "bClockBoostSupported"),
    59	    (0x398, 8, "hostPageSize"), (0x3a0, 1, "bIsCmcBasedHws"), (0x3a1, 1, "bGspNocatEnabled"),
    60	    (0x3a2, 1, "bS0ixSupport"), (0x3a3, 1, "bWindowChannelAlwaysMapped"),
    61	    (0x3a4, 4, "pciePowerControlValue"), (0x3a8, 1, "bPciePowerControlPresent"),
    62	    (0x3ac, 4, "pf0DeviceControl2Reg"),
    63	]
    64	SYSINFO_BYTES = 0x3b0
    65	ACPI = (0x9e, 0x344)  # acpiMethodData and padding: always zero in ours
    66	# Our value for each field (GspSystemInfo595::for_host + the boot path in a KVM guest):
    67	# an int is a fixed policy value (compared with stock), "host" is derived from the
    68	# device/OS (shown, compared by eye with the guest config dump), anything else is 0.
    69	OURS = {
    70	    "gpuPhysAddr": "host", "gpuPhysFbAddr": "host", "gpuPhysInstAddr": "host",
    71	    "nvDomainBusDeviceFunc": "host", "maxUserVa": "host",
    72	    "notifyOpSharedSurfacePhysAddr": "host", "PCIDeviceID": "host",
    73	    "PCISubDeviceID": "host", "PCIRevisionID": "host", "bFlrSupported": "host",
    74	    "b64bBar0Supported": "host", "sysTimerOffsetNs": "host", "bIsPrimary": "host",
    75	    "pcieLinkCap": "host", "bPreserveVideoMemoryAllocations": "host",
    76	    "bClockBoostSupported": "host", "hostPageSize": "host", "pf0DeviceControl2Reg": "host",
    77	    "oorArch": 0, "clPdbProperties": 1 | (1 << 17) | (1 << 32), "upstreamAddressValid": 1,
    78	    "hypervisorType": 3, "bIsPassthru": 1,
    79	}
    80	# The registry we send, in packed order: nv_parms reversed, then the per-GPU Unix keys.
    81	PER_GPU = [("RMForcePcieConfigSave", 1), ("RMSecBusResetEnable", 1)]
    82	
    83	
    84	class Incomplete(Exception):
    85	    pass
    86	
    87	
    88	def parse(path: str):
    89	    text = open(path, errors="replace").read()
    90	    msgs: dict[int, dict] = {}
    91	    for m in re.finditer(r"NVORACLE tx (\d+) len (\d+) fn 0x([0-9a-f]+)", text):
    92	        msgs.setdefault(int(m.group(1)), {"len": int(m.group(2)), "fn": int(m.group(3), 16),
    93	                                          "data": {}})
    94	    for m in re.finditer(r"NVORACLE (\d+) ([0-9a-f]{5}) ([0-9a-f]{64})", text):
    95	        n = int(m.group(1))
    96	        if n not in msgs:
    97	            raise Incomplete(f"dump line for unannounced message {n}")
    98	        msgs[n]["data"][int(m.group(2), 16)] = bytes.fromhex(m.group(3))
    99	    out = []
   100	    for n in sorted(msgs):
   101	        m = msgs[n]
   102	        want = range(0, m["len"], 32)
   103	        missing = [o for o in want if o not in m["data"]]
   104	        if missing:
   105	            raise Incomplete(f"message {n}: {len(missing)} of {len(want)} dump lines missing")
   106	        buf = b"".join(m["data"][o] for o in want)[:m["len"]]
   107	        # The wire header must agree with the dump: rpc.function and ELEM_HDR + rpc.length.
   108	        fn_hdr, length = struct.unpack_from("<II", buf, ELEM_HDR + 8)
   109	        if fn_hdr != m["fn"] or ELEM_HDR + length != m["len"]:
   110	            raise Incomplete(f"message {n}: header fn 0x{fn_hdr:x}/len {length} "
   111	                             f"disagree with the dump (fn 0x{m['fn']:x}, len {m['len']})")
   112	        out.append((n, m["fn"], buf))
   113	    wpr_lines = {int(m.group(1), 16): bytes.fromhex(m.group(2))
   114	                 for m in re.finditer(r"NVORACLE wpr ([0-9a-f]{3}) ([0-9a-f]{64})", text)}
   115	    wpr = None
   116	    if wpr_lines:
   117	        if sorted(wpr_lines) != list(range(0, 256, 32)):
   118	            raise Incomplete(f"WPR meta: {len(wpr_lines)} of 8 lines")
   119	        wpr = b"".join(wpr_lines[o] for o in range(0, 256, 32))
   120	    initdone = re.search(r"NVORACLE initdone result 0x([0-9a-f]+) private 0x([0-9a-f]+)", text)
   121	    stage = re.search(r"GB202_ORACLE_STAGE=(\w+)", text)
   122	    return out, wpr, initdone, stage
   123	
   124	
   125	def payloads(msgs):
   126	    """Each init RPC's full payload, with following CONTINUATION_RECORDs appended."""
   127	    full: list[list] = []
   128	    for n, fn, buf in msgs:
   129	        body = buf[ELEM_HDR + RPC_HDR:]
   130	        if fn == 0x47:
   131	            if not full:
   132	                raise Incomplete(f"continuation {n} without a preceding init RPC")
   133	            full[-1][1] += body
   134	        else:
   135	            full.append([fn, bytearray(body)])
   136	    return [(fn, bytes(b)) for fn, b in full]
   137	
   138	
   139	def registry_ours() -> list[tuple[str, int]]:
   140	    src = (ROOT / "src/nvidia/src/gpu/gsp_registry_595.rs").read_text()
   141	    names = re.findall(r'^\s+"(\w+)",$', src.split("NV_PARMS_595_DEFAULTS")[0], re.M)
   142	    vals_src = src.split("NV_PARMS_595_DEFAULTS: [u32; 37] = [")[1].split("];")[0]
   143	    vals = [0xffffffff if v.strip() == "!0" else int(v.strip(), 0)
   144	            for v in re.findall(r"^\s+([^,]+),", vals_src, re.M)]
   145	    if len(names) != 37 or len(vals) != 37:
   146	        raise SystemExit("could not read NV_PARMS_595 / defaults from the Rust source")
   147	    return list(reversed(list(zip(names, vals)))) + PER_GPU
   148	
   149	
   150	def registry_stock(r: bytes) -> list[tuple[str, int, int, int]]:
   151	    if len(r) < 8:
   152	        raise Incomplete("registry shorter than its header")
   153	    size, count = struct.unpack_from("<II", r, 0)
   154	    if size > len(r) or 8 + 16 * count > size:
   155	        raise Incomplete(f"registry header size {size}/count {count} vs {len(r)} bytes sent")
   156	    out = []
   157	    for i in range(count):
   158	        name_off, typ, val, length = struct.unpack_from("<IB3xII", r, 8 + 16 * i)
   159	        end = r.find(b"\0", name_off, size)
   160	        if not 8 + 16 * count <= name_off < size or end < 0:
   161	            raise Incomplete(f"registry entry {i}: name offset 0x{name_off:x} out of bounds")
   162	        out.append((r[name_off:end].decode(errors="replace"), typ, val, length))
   163	    return out
   164	
   165	
   166	def main(path: str) -> int:
   167	    try:
   168	        msgs, wpr, initdone, stage = parse(path)
   169	        if not msgs:
   170	            raise Incomplete("no NVORACLE messages")
   171	        full = payloads(msgs)
   172	        fns = [fn for fn, _ in full]
   173	        for need in (0x48, 0x49):
   174	            if need not in fns:
   175	                raise Incomplete(f"init RPC 0x{need:x} ({FUNCS[need]}) not captured")
   176	        if wpr is None:
   177	            raise Incomplete("no WPR meta dump")
   178	    except Incomplete as e:
   179	        print("INCOMPLETE ORACLE EVIDENCE:", e)
   180	        return 2
   181	    print("stage:", stage.group(1) if stage else "missing",
   182	          "| stock INIT_DONE:", f"result 0x{initdone.group(1)} private 0x{initdone.group(2)}"
   183	          if initdone else "missing (boot did not reach it, or no dump)")
   184	    print("init RPCs stock sent:", ", ".join(f"0x{fn:x} {FUNCS.get(fn, '?')} ({len(b)} B)"
   185	                                                 for fn, b in full))
   186	    diffs = 0
   187	    for fn, body in full:
   188	        if fn == 0x48:
   189	            if len(body) < SYSINFO_BYTES:
   190	                print(f"INCOMPLETE: GspSystemInfo {len(body)} < {SYSINFO_BYTES} bytes")
   191	                return 2
   192	            print("\n-- GspSystemInfo: stock vs ours (* = differs from our policy value) --")
   193	            for off, size, name in SYSINFO:
   194	                v = int.from_bytes(body[off:off + size], "little")
   195	                ours = OURS.get(name, 0)
   196	                if ours == "host":
   197	                    print(f"   0x{off:03x} {name:38} 0x{v:x}   ours: host-derived")
   198	                    continue
   199	                mark = "*" if v != ours else " "
   200	                diffs += mark == "*"
   201	                print(f" {mark} 0x{off:03x} {name:38} 0x{v:x}   ours: 0x{ours:x}")
   202	                if name == "clPdbProperties" and v != ours:
   203	                    print(f"      bits stock only: {[b for b in range(64) if (v & ~ours) >> b & 1]},"
   204	                          f" ours only: {[b for b in range(64) if (ours & ~v) >> b & 1]}")
   205	            acpi = body[ACPI[0]:ACPI[1]]
   206	            nz = [i for i, b in enumerate(acpi) if b]
   207	            if nz:
   208	                diffs += 1
   209	                print(f" * 0x{ACPI[0]:03x}..0x{ACPI[1]:03x} acpiMethodData: stock non-zero "
   210	                      f"at +{nz[0]:#x}..+{nz[-1]:#x}: {acpi[:nz[-1] + 1].hex()}   ours: all 0")
   211	        if fn == 0x49:
   212	            stock = registry_stock(body)
   213	            ours = registry_ours()
   214	            print(f"\n-- registry, packed order: stock {len(stock)} entries, ours {len(ours)} --")
   215	            for i in range(max(len(stock), len(ours))):
   216	                st = stock[i] if i < len(stock) else None
   217	                ou = ours[i] if i < len(ours) else None
   218	                s_txt = "-" if st is None else (
   219	                    f"{st[0]}=0x{st[2]:x}" if st[1] == 1 and st[3] == 4
   220	                    else f"{st[0]} type {st[1]} len {st[3]} val/off 0x{st[2]:x}")
   221	                o_txt = "-" if ou is None else f"{ou[0]}=0x{ou[1]:x}"
   222	                same = st is not None and ou is not None and st[1] == 1 and st[3] == 4 \
   223	                    and (st[0], st[2]) == ou
   224	                diffs += not same
   225	                print(f" {' ' if same else '*'} {i:2} stock {s_txt:52} ours {o_txt}")
   226	    print("\n-- GspFwWprMeta (stock; compare with ours at the same handoff) --")
   227	    for off in range(0, 256, 8):
   228	        print(f"  0x{off:02x} 0x{int.from_bytes(wpr[off:off + 8], 'little'):016x}")
   229	    print(f"\n{diffs} difference(s) in policy fields and registry")
   230	    return 1 if diffs else 0
   231	
   232	
   233	if __name__ == "__main__":
   234	    sys.exit(main(sys.argv[1]))

exec
/bin/bash -lc 'nl -ba reports/blackwell-gb202-oracle-patch.diff; nl -ba tools/blackwell/build_gb202_oracle_initramfs.sh' in /mnt/6tb/nvdriver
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
session id: 01a23f16-e2b6-74b3-a373-9d1be2a75180
--------
user
Adversarial review, round 20. Context: GB202 attempt 2 (reports/blackwell-gb202-r595-attempt-2-analysis.md, log reports/blackwell-gb202-r595-attempt-serial.log) reached GSP_INIT_DONE with rpc_result 0x40 (NV_ERR_INVALID_STATE) from GSP-RM. Review (1) that analysis: is the conclusion right (host transport fine, GSP-RM rejected its inputs), what else could make GSP-RM 595 report INVALID_STATE in INIT_DONE on GB202 in a KVM/VFIO q35 guest with the GPU on the root bus without a pcie-root-port, and which of our inputs (src/nvidia/src/gpu/gsp_sysinfo_595.rs for_host zero fields, gsp_registry_595.rs, the GspFwWprMeta/libos args for R595 in src/nvidia/kernel/gsp_bringup.rs and src/nvidia/src/gpu/gsp_boot_r595.rs) diverge from stock /home/darask/src/open-gpu-kernel-modules-595.99.02 in ways GSP-RM would reject; rank them. (2) The proposed oracle run: reports/blackwell-gb202-oracle-patch.diff applied to a copy of stock, tools/blackwell/build_gb202_oracle_initramfs.sh and tools/blackwell/oracle_diff.py. Will it capture the right bytes (element layout 0x30 header + 0x20 rpc header, continuation records, registry layout), is anything in the guest init unsafe or likely to make stock fail for reasons unrelated to inputs (device nodes, firmware path, modeset absence), and is oracle_diff.py correct. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then a ranked list of the top 5 INVALID_STATE suspects.
codex
I’ll trace the failure through the serial log, the replacement driver, and stock 595.99.02, then check whether the oracle captures enough of each message to distinguish the leading causes. I’ll keep the review read-only.
exec
/bin/bash -lc 'nl -ba src/nvidia/src/gpu/gsp_sysinfo_595.rs; nl -ba src/nvidia/src/gpu/gsp_registry_595.rs' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	//! `GspSystemInfo` for the 595.99.02 `GSP_SET_SYSTEM_INFO` init RPC (`0x48`).
     2	//!
     3	//! Source of truth: `src/nvidia/inc/kernel/gpu/gsp/gsp_static_config.h` (layout, 0x3b0
     4	//! bytes, offsets checked by `tools/oracle_gsp_595.py`) and `_kgspPrepareSystemInfo` /
     5	//! `clSyncWithGsp_IMPL` in 595 (what stock fills). The 580 encoder in `gsp_rpc` has a
     6	//! different layout and must not be used for R595.
     7	//!
     8	//! `acpiMethodData` (0xa0..0x344) is left zero, i.e. `bValid = NV_FALSE`: this driver does
     9	//! not evaluate ACPI `_DOD`/`_DSM` methods, so GSP-RM sees no cached ACPI data.
    10	
    11	/// `sizeof(GspSystemInfo)` in 595.99.02.
    12	pub const GSP_SYSTEM_INFO_595_BYTES: usize = 0x3b0;
    13	
    14	/// `BUSINFO` (`g_chipset_nvoc.h`), 10 bytes, 2-byte aligned.
    15	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    16	pub struct BusInfo {
    17	    pub device_id: u16,
    18	    pub vendor_id: u16,
    19	    pub subdevice_id: u16,
    20	    pub subvendor_id: u16,
    21	    pub revision_id: u8,
    22	}
    23	
    24	/// `GSP_VF_INFO` (SR-IOV), all zero when SR-IOV is off.
    25	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    26	pub struct GspVfInfo {
    27	    pub total_vfs: u32,
    28	    pub first_vf_offset: u32,
    29	    pub first_vf_bar0: u64,
    30	    pub first_vf_bar1: u64,
    31	    pub first_vf_bar2: u64,
    32	    pub b64bit_bar0: bool,
    33	    pub b64bit_bar1: bool,
    34	    pub b64bit_bar2: bool,
    35	}
    36	
    37	/// Bit positions of `clPdbProperties` in `clSyncWithGsp_IMPL` order (the ones a plain
    38	/// x86 desktop host can set; the rest stay zero).
    39	pub mod cl_pdb {
    40	    pub const PCIE_CONFIG_ACCESSIBLE: u32 = 0;
    41	    pub const IS_CHIPSET_IN_ASPM_POR_LIST: u32 = 7;
    42	    pub const ASPM_L1_UPSTREAM_PORT_SUPPORTED: u32 = 13;
    43	    pub const UPSTREAM_LTR_SUPPORTED: u32 = 26;
    44	    pub const UNSUPPORTED_CHIPSET: u32 = 30;
    45	    pub const IS_CHIPSET_IO_COHERENT: u32 = 31;
    46	}
    47	
    48	/// Every scalar `GspSystemInfo` field stock 595 fills; anything not listed is zero.
    49	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    50	pub struct GspSystemInfo595 {
    51	    pub gpu_phys_addr: u64,                           // 0x00 BAR0 bus address
    52	    pub gpu_phys_fb_addr: u64,                        // 0x08 BAR1
    53	    pub gpu_phys_inst_addr: u64,                      // 0x10 BAR2/3
    54	    pub gpu_phys_io_addr: u64,                        // 0x18
    55	    pub nv_domain_bus_device_func: u64,               // 0x20 gpuEncodeDomainBusDevice
    56	    pub sim_access_buf_phys_addr: u64,                // 0x28 simulation only
    57	    pub notify_op_shared_surface_phys_addr: u64,      // 0x30
    58	    pub pcie_atomics_op_mask: u64,                    // 0x38
    59	    pub console_mem_size: u64,                        // 0x40
    60	    pub max_user_va: u64,                             // 0x48
    61	    pub pci_config_mirror_base: u32,                  // 0x50 (Blackwell: none)
    62	    pub pci_config_mirror_size: u32,                  // 0x54
    63	    pub pci_device_id: u32,                           // 0x58 (device << 16) | vendor
    64	    pub pci_sub_device_id: u32,                       // 0x5c (subdevice << 16) | subvendor
    65	    pub pci_revision_id: u32,                         // 0x60
    66	    pub pcie_atomics_cpl_device_cap_mask: u32,        // 0x64
    67	    pub oor_arch: u8,                                 // 0x68
    68	    pub cl_pdb_properties: u64,                       // 0x70
    69	    pub chipset: u32,                                 // 0x78
    70	    pub gpu_behind_bridge: bool,                      // 0x7c
    71	    pub flr_supported: bool,                          // 0x7d
    72	    pub b64b_bar0_supported: bool,                    // 0x7e
    73	    pub mnoc_available: bool,                         // 0x7f
    74	    pub chipset_l1ss_enable: u32,                     // 0x80
    75	    pub upstream_l0s_unsupported: bool,               // 0x84
    76	    pub upstream_l1_unsupported: bool,                // 0x85
    77	    pub upstream_l1_por_supported: bool,              // 0x86
    78	    pub upstream_l1_por_mobile_only: bool,            // 0x87
    79	    pub system_has_mux: bool,                         // 0x88
    80	    pub upstream_address_valid: u8,                   // 0x89
    81	    pub fhb_bus_info: BusInfo,                        // 0x8a
    82	    pub chipset_id_info: BusInfo,                     // 0x94
    83	    pub hypervisor_type: u32,                         // 0x344
    84	    pub virtual_config_bits: u16,                     // 0x348
    85	    pub is_passthru: bool,                            // 0x34a
    86	    pub sys_timer_offset_ns: u64,                     // 0x350
    87	    pub vf_info: GspVfInfo,                           // 0x358
    88	    pub is_primary: bool,                             // 0x380
    89	    pub unix_hdmi_frl_compliance: bool,               // 0x381
    90	    pub is_grid_build: bool,                          // 0x382
    91	    pub pcie_link_cap: u32,                           // 0x384 pcieConfigReg.linkCap
    92	    pub grid_build_csp: u32,                          // 0x388
    93	    pub preserve_video_memory_allocations: bool,      // 0x38c
    94	    pub tdr_event_supported: bool,                    // 0x38d
    95	    pub feature_stretch_vblank_capable: bool,         // 0x38e
    96	    pub enable_dynamic_granularity_page_arrays: bool, // 0x38f
    97	    pub clock_boost_supported: bool,                  // 0x390
    98	    pub host_page_size: u64,                          // 0x398
    99	    pub is_cmc_based_hws: bool,                       // 0x3a0
   100	    pub gsp_nocat_enabled: bool,                      // 0x3a1
   101	    pub s0ix_support: bool,                           // 0x3a2
   102	    pub window_channel_always_mapped: bool,           // 0x3a3
   103	    pub pcie_power_control_value: u32,                // 0x3a4
   104	    pub pcie_power_control_present: bool,             // 0x3a8
   105	    pub pf0_device_control2_reg: u32,                 // 0x3ac
   106	}
   107	
   108	fn w16(o: &mut [u8], at: usize, v: u16) {
   109	    o[at..at + 2].copy_from_slice(&v.to_le_bytes());
   110	}
   111	fn w32(o: &mut [u8], at: usize, v: u32) {
   112	    o[at..at + 4].copy_from_slice(&v.to_le_bytes());
   113	}
   114	fn w64(o: &mut [u8], at: usize, v: u64) {
   115	    o[at..at + 8].copy_from_slice(&v.to_le_bytes());
   116	}
   117	
   118	fn bus_info(o: &mut [u8], at: usize, b: &BusInfo) {
   119	    w16(o, at, b.device_id);
   120	    w16(o, at + 2, b.vendor_id);
   121	    w16(o, at + 4, b.subdevice_id);
   122	    w16(o, at + 6, b.subvendor_id);
   123	    o[at + 8] = b.revision_id;
   124	}
   125	
   126	impl GspSystemInfo595 {
   127	    /// Writes the whole 0x3b0-byte structure (padding and ACPI data zeroed). Returns the
   128	    /// byte count, `None` if `out` is too small.
   129	    pub fn encode(&self, out: &mut [u8]) -> Option<usize> {
   130	        let o = out.get_mut(..GSP_SYSTEM_INFO_595_BYTES)?;
   131	        crate::gpu::gsp_queues::zero_bytes_novec(o);
   132	        w64(o, 0x00, self.gpu_phys_addr);
   133	        w64(o, 0x08, self.gpu_phys_fb_addr);
   134	        w64(o, 0x10, self.gpu_phys_inst_addr);
   135	        w64(o, 0x18, self.gpu_phys_io_addr);
   136	        w64(o, 0x20, self.nv_domain_bus_device_func);
   137	        w64(o, 0x28, self.sim_access_buf_phys_addr);
   138	        w64(o, 0x30, self.notify_op_shared_surface_phys_addr);
   139	        w64(o, 0x38, self.pcie_atomics_op_mask);
   140	        w64(o, 0x40, self.console_mem_size);
   141	        w64(o, 0x48, self.max_user_va);
   142	        w32(o, 0x50, self.pci_config_mirror_base);
   143	        w32(o, 0x54, self.pci_config_mirror_size);
   144	        w32(o, 0x58, self.pci_device_id);
   145	        w32(o, 0x5c, self.pci_sub_device_id);
   146	        w32(o, 0x60, self.pci_revision_id);
   147	        w32(o, 0x64, self.pcie_atomics_cpl_device_cap_mask);
   148	        o[0x68] = self.oor_arch;
   149	        w64(o, 0x70, self.cl_pdb_properties);
   150	        w32(o, 0x78, self.chipset);
   151	        o[0x7c] = self.gpu_behind_bridge as u8;
   152	        o[0x7d] = self.flr_supported as u8;
   153	        o[0x7e] = self.b64b_bar0_supported as u8;
   154	        o[0x7f] = self.mnoc_available as u8;
   155	        w32(o, 0x80, self.chipset_l1ss_enable);
   156	        o[0x84] = self.upstream_l0s_unsupported as u8;
   157	        o[0x85] = self.upstream_l1_unsupported as u8;
   158	        o[0x86] = self.upstream_l1_por_supported as u8;
   159	        o[0x87] = self.upstream_l1_por_mobile_only as u8;
   160	        o[0x88] = self.system_has_mux as u8;
   161	        o[0x89] = self.upstream_address_valid;
   162	        bus_info(o, 0x8a, &self.fhb_bus_info);
   163	        bus_info(o, 0x94, &self.chipset_id_info);
   164	        w32(o, 0x344, self.hypervisor_type);
   165	        w16(o, 0x348, self.virtual_config_bits);
   166	        o[0x34a] = self.is_passthru as u8;
   167	        w64(o, 0x350, self.sys_timer_offset_ns);
   168	        let vf = &self.vf_info;
   169	        w32(o, 0x358, vf.total_vfs);
   170	        w32(o, 0x35c, vf.first_vf_offset);
   171	        w64(o, 0x360, vf.first_vf_bar0);
   172	        w64(o, 0x368, vf.first_vf_bar1);
   173	        w64(o, 0x370, vf.first_vf_bar2);
   174	        o[0x378] = vf.b64bit_bar0 as u8;
   175	        o[0x379] = vf.b64bit_bar1 as u8;
   176	        o[0x37a] = vf.b64bit_bar2 as u8;
   177	        o[0x380] = self.is_primary as u8;
   178	        o[0x381] = self.unix_hdmi_frl_compliance as u8;
   179	        o[0x382] = self.is_grid_build as u8;
   180	        w32(o, 0x384, self.pcie_link_cap);
   181	        w32(o, 0x388, self.grid_build_csp);
   182	        o[0x38c] = self.preserve_video_memory_allocations as u8;
   183	        o[0x38d] = self.tdr_event_supported as u8;
   184	        o[0x38e] = self.feature_stretch_vblank_capable as u8;
   185	        o[0x38f] = self.enable_dynamic_granularity_page_arrays as u8;
   186	        o[0x390] = self.clock_boost_supported as u8;
   187	        w64(o, 0x398, self.host_page_size);
   188	        o[0x3a0] = self.is_cmc_based_hws as u8;
   189	        o[0x3a1] = self.gsp_nocat_enabled as u8;
   190	        o[0x3a2] = self.s0ix_support as u8;
   191	        o[0x3a3] = self.window_channel_always_mapped as u8;
   192	        w32(o, 0x3a4, self.pcie_power_control_value);
   193	        o[0x3a8] = self.pcie_power_control_present as u8;
   194	        w32(o, 0x3ac, self.pf0_device_control2_reg);
   195	        Some(GSP_SYSTEM_INFO_595_BYTES)
   196	    }
   197	}
   198	
   199	/// `gpuEncodeDomainBusDevice` (`g_gpu_nvoc.h`: `NVGPU_BUSDEVICE_DOMAIN 63:32`, `_BUS 15:8`,
   200	/// `_DEVICE 7:0`), fed from `nv_encode_pci_info` with the PCI *slot* (no function bits).
   201	pub const fn encode_domain_bus_device(domain: u32, bus: u8, slot: u8) -> u64 {
   202	    ((domain as u64) << 32) | ((bus as u64) << 8) | slot as u64
   203	}
   204	
   205	/// What the host knows about the GPU's PCI function, as stock reads it at attach time.
   206	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   207	pub struct HostPciInfo {
   208	    /// CPU physical addresses of NV BAR0 (regs), BAR1 (FB) and BAR2 (IMEM: OS BAR 3 for
   209	    /// 64-bit BARs), as `nv->bars[NV_GPU_BAR_INDEX_*].cpu_address`.
   210	    pub bar0: u64,
   211	    pub bar1: u64,
   212	    pub bar2: u64,
   213	    pub bar0_is_64bit: bool,
   214	    pub domain: u32,
   215	    pub bus: u8,
   216	    pub slot: u8,
   217	    pub vendor_id: u16,
   218	    pub device_id: u16,
   219	    pub subsystem_vendor_id: u16,
   220	    pub subsystem_id: u16,
   221	    pub revision_id: u8,
   222	    /// PCIe capability `LNKCAP` (`kbifCacheLinkCap`) and `DEVCTL2` (`pf0DeviceControl2Reg`).
   223	    pub link_cap: u32,
   224	    pub device_control2: u32,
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
   249	    /// `consoleMemSize`, `bEnableDynamicGranularityPageArrays`,
   250	    /// `bTdrEventSupported`. Blackwell has no PCI config mirror (`kbifGetPciConfigSpacePriMirror`
   251	    /// returns `NV_ERR_NO_SUCH_DOMAIN`), SR-IOV and simulation are off. `sysTimerOffsetNs`
   252	    /// is patched in at boot (`SYS_TIMER_OFFSET_NS_OFFSET`), as stock sets it after GFW boot.
   253	    pub fn for_host(h: &HostPciInfo) -> Self {
   254	        Self {
   255	            gpu_phys_addr: h.bar0,
   256	            gpu_phys_fb_addr: h.bar1,
   257	            // gpumgrAttachGpu: no IMEM BAR → the BAR0 PRAMIN window.
   258	            gpu_phys_inst_addr: if h.bar2 != 0 {
   259	                h.bar2
   260	            } else {
   261	                h.bar0 + 0x70_0000
   262	            },
   263	            nv_domain_bus_device_func: encode_domain_bus_device(h.domain, h.bus, h.slot),
   264	            max_user_va: h.max_user_va,
   265	            pci_device_id: (u32::from(h.device_id) << 16) | u32::from(h.vendor_id),
   266	            pci_sub_device_id: (u32::from(h.subsystem_id) << 16) | u32::from(h.subsystem_vendor_id),
   267	            pci_revision_id: h.revision_id.into(),
   268	            oor_arch: OOR_ARCH_X86_64,
   269	            cl_pdb_properties: 1 << cl_pdb::PCIE_CONFIG_ACCESSIBLE,
   270	            flr_supported: h.flr_supported,
   271	            b64b_bar0_supported: h.bar0_is_64bit,
   272	            hypervisor_type: if h.kvm_passthrough_guest {
   273	                OS_HYPERVISOR_KVM
   274	            } else {
   275	                OS_HYPERVISOR_UNKNOWN
   276	            },
   277	            is_passthru: h.kvm_passthrough_guest,
   278	            is_primary: h.is_primary,
   279	            pcie_link_cap: h.link_cap,
   280	            preserve_video_memory_allocations: h.preserve_video_memory_allocations,
   281	            host_page_size: h.host_page_size,
   282	            pf0_device_control2_reg: h.device_control2,
   283	            ..Self::default()
   284	        }
   285	    }
   286	}
   287	
   288	/// Byte offset of `bClockBoostSupported`, for setting it after the FSP capability query
   289	/// (which runs once registers are reachable, after the payload was built).
   290	pub const CLOCK_BOOST_SUPPORTED_OFFSET: usize = 0x390;
   291	
   292	/// Byte offset of `sysTimerOffsetNs` (u64, little-endian), set from
   293	/// `gsp_boot_gb20x::gb20x_set_current_time` once registers are reachable.
   294	pub const SYS_TIMER_OFFSET_NS_OFFSET: usize = 0x350;
   295	
   296	#[cfg(test)]
   297	mod tests;
     1	//! The `SET_REGISTRY` init-RPC table a stock 595.99.02 Linux driver sends.
     2	//!
     3	//! Source of truth (595.99.02): `os_registry_init` (`kernel-open/nvidia/os-registry.c`)
     4	//! writes every `nv_parms[]` entry (`kernel-open/nvidia/nv-reg.h`) as a global DWORD;
     5	//! `initUnixSpecificRegistry` (`osinit.c`) adds `RMSecBusResetEnable` and
     6	//! `RMForcePcieConfigSave` (= 1) to the per-GPU registry. `regCreateNewRegistryKey`
     7	//! *prepends*, and `RmPackageRegistry` packs the global list then the per-GPU list, so the
     8	//! packed order is: `nv_parms` reversed, then `RMForcePcieConfigSave`, `RMSecBusResetEnable`.
     9	//! DWORD entries carry no data bytes (`len == 0`), so the table is
    10	//! `8 + 16·n + Σ(strlen(name) + 1)` bytes.
    11	//!
    12	//! Not reproduced: the conditional keys `RmInitRegistry`'s caller writes when
    13	//! `EnablePCIeGen3`, `EnableStreamMemOPs`, `RmForceBarPath`, `NvLinkDisable` or
    14	//! `EnablePCIERelaxedOrderingMode` are set (all off by default), `RegistryDwords` /
    15	//! `RmMsg` / `RmNvlinkBandwidth` strings (empty by default) and the notebook
    16	//! `nb_reg_table` keys (not a notebook GPU).
    17	
    18	/// `nv_parms[]` names in table order.
    19	pub const NV_PARMS_595: [&str; 37] = [
    20	    "ResmanDebugLevel",
    21	    "RmLogonRC",
    22	    "ModifyDeviceFiles",
    23	    "DeviceFileUID",
    24	    "DeviceFileGID",
    25	    "DeviceFileMode",
    26	    "InitializeSystemMemoryAllocations",
    27	    "UsePageAttributeTable",
    28	    "EnableMSI",
    29	    "EnablePCIeGen3",
    30	    "MemoryPoolSize",
    31	    "KMallocHeapMaxSize",
    32	    "VMallocHeapMaxSize",
    33	    "IgnoreMMIOCheck",
    34	    "EnableStreamMemOPs",
    35	    "EnableUserNUMAManagement",
    36	    "NvLinkDisable",
    37	    "RmProfilingAdminOnly",
    38	    "PreserveVideoMemoryAllocations",
    39	    "UseKernelSuspendNotifiers",
    40	    "EnableS0ixPowerManagement",
    41	    "S0ixPowerManagementVideoMemoryThreshold",
    42	    "DynamicPowerManagement",
    43	    "DynamicPowerManagementVideoMemoryThreshold",
    44	    "TegraGpuPgMask",
    45	    "RegisterPCIDriver",
    46	    "EnablePCIERelaxedOrderingMode",
    47	    "EnableResizableBar",
    48	    "EnableGpuFirmware",
    49	    "EnableGpuFirmwareLogs",
    50	    "RmNvlinkBandwidthLinkCount",
    51	    "EnableDbgBreakpoint",
    52	    "OpenRmEnableUnsupportedGpus",
    53	    "DmaRemapPeerMmio",
    54	    "ImexChannelCount",
    55	    "CreateImexChannel0",
    56	    "EnableSystemMemoryPools",
    57	];
    58	
    59	/// `nv-reg.h` defaults, index-matched to [`NV_PARMS_595`].
    60	pub const NV_PARMS_595_DEFAULTS: [u32; 37] = [
    61	    !0,    // ResmanDebugLevel
    62	    1,     // RmLogonRC
    63	    1,     // ModifyDeviceFiles
    64	    0,     // DeviceFileUID
    65	    0,     // DeviceFileGID
    66	    0o666, // DeviceFileMode
    67	    1,     // InitializeSystemMemoryAllocations
    68	    !0,    // UsePageAttributeTable
    69	    1,     // EnableMSI
    70	    0,     // EnablePCIeGen3
    71	    0,     // MemoryPoolSize
    72	    0,     // KMallocHeapMaxSize
    73	    0,     // VMallocHeapMaxSize
    74	    0,     // IgnoreMMIOCheck
    75	    0,     // EnableStreamMemOPs
    76	    1,     // EnableUserNUMAManagement
    77	    0,     // NvLinkDisable
    78	    1,     // RmProfilingAdminOnly
    79	    2,     // PreserveVideoMemoryAllocations (_AUTO)
    80	    0,     // UseKernelSuspendNotifiers
    81	    0,     // EnableS0ixPowerManagement
    82	    256,   // S0ixPowerManagementVideoMemoryThreshold
    83	    3,     // DynamicPowerManagement
    84	    200,   // DynamicPowerManagementVideoMemoryThreshold
    85	    !0,    // TegraGpuPgMask
    86	    1,     // RegisterPCIDriver
    87	    0,     // EnablePCIERelaxedOrderingMode
    88	    0,     // EnableResizableBar
    89	    0x12,  // EnableGpuFirmware (_DEFAULT_VALUE)
    90	    2,     // EnableGpuFirmwareLogs (_ENABLE_ON_DEBUG)
    91	    0,     // RmNvlinkBandwidthLinkCount
    92	    0,     // EnableDbgBreakpoint
    93	    1,     // OpenRmEnableUnsupportedGpus
    94	    1,     // DmaRemapPeerMmio (_ENABLE)
    95	    2048,  // ImexChannelCount
    96	    0,     // CreateImexChannel0
    97	    0x211, // EnableSystemMemoryPools (_DEFAULT)
    98	];
    99	
   100	/// Per-GPU keys from `initUnixSpecificRegistry`, in packed (reverse-write) order.
   101	pub const UNIX_PER_GPU_KEYS_595: [&str; 2] = ["RMForcePcieConfigSave", "RMSecBusResetEnable"];
   102	
   103	const ENTRY_COUNT: usize = NV_PARMS_595.len() + UNIX_PER_GPU_KEYS_595.len();
   104	/// `REGISTRY_TABLE_ENTRY_TYPE_DWORD`.
   105	const TYPE_DWORD: u8 = 1;
   106	
   107	/// The `(name, value)` of packed entry `i` (no allocation; kernel-stack friendly).
   108	fn entry(values: &[u32; 37], i: usize) -> (&'static str, u32) {
   109	    if i < NV_PARMS_595.len() {
   110	        let j = NV_PARMS_595.len() - 1 - i;
   111	        (NV_PARMS_595[j], values[j])
   112	    } else {
   113	        (UNIX_PER_GPU_KEYS_595[i - NV_PARMS_595.len()], 1)
   114	    }
   115	}
   116	
   117	/// Exact packed size for any `values`.
   118	pub fn stock_registry_size_595() -> usize {
   119	    let mut n = 8 + 16 * ENTRY_COUNT;
   120	    let mut i = 0;
   121	    while i < ENTRY_COUNT {
   122	        n += entry(&NV_PARMS_595_DEFAULTS, i).0.len() + 1;
   123	        i += 1;
   124	    }
   125	    n
   126	}
   127	
   128	/// Writes the packed table (`PACKED_REGISTRY_TABLE`) for `values` (index-matched to
   129	/// [`NV_PARMS_595`]). Returns the size, `None` if `out` is too small.
   130	pub fn encode_stock_registry_595(values: &[u32; 37], out: &mut [u8]) -> Option<usize> {
   131	    let total = stock_registry_size_595();
   132	    let o = out.get_mut(..total)?;
   133	    crate::gpu::gsp_queues::zero_bytes_novec(o);
   134	    o[0..4].copy_from_slice(&(total as u32).to_le_bytes());
   135	    o[4..8].copy_from_slice(&(ENTRY_COUNT as u32).to_le_bytes());
   136	    let mut name_at = 8 + 16 * ENTRY_COUNT;
   137	    for i in 0..ENTRY_COUNT {
   138	        let (name, value) = entry(values, i);
   139	        let e = 8 + 16 * i;
   140	        o[e..e + 4].copy_from_slice(&(name_at as u32).to_le_bytes());
   141	        o[e + 4] = TYPE_DWORD;
   142	        o[e + 8..e + 12].copy_from_slice(&value.to_le_bytes());
   143	        o[e + 12..e + 16].copy_from_slice(&4u32.to_le_bytes());
   144	        crate::gpu::gsp_queues::copy_bytes_novec(
   145	            &mut o[name_at..name_at + name.len()],
   146	            name.as_bytes(),
   147	        );
   148	        name_at += name.len() + 1; // NUL already zeroed
   149	    }
   150	    Some(total)
   151	}
   152	
   153	#[cfg(test)]
   154	mod tests {
   155	    extern crate std;
   156	    use super::*;
   157	    use crate::gpu::gsp_rpc::{encode_packed_registry, RegistryEntry, RegistryValue};
   158	    use std::vec::Vec;
   159	
   160	    #[test]
   161	    fn matches_generic_packer_in_stock_order() {
   162	        let mut v = NV_PARMS_595_DEFAULTS;
   163	        v[18] = 1; // PreserveVideoMemoryAllocations=1, as modprobe.d sets it on this host
   164	        let mut entries: Vec<RegistryEntry<'_>> = NV_PARMS_595
   165	            .iter()
   166	            .zip(v.iter())
   167	            .rev()
   168	            .map(|(n, d)| RegistryEntry {
   169	                name: n,
   170	                value: RegistryValue::Dword(*d),
   171	            })
   172	            .collect();
   173	        for n in UNIX_PER_GPU_KEYS_595 {
   174	            entries.push(RegistryEntry {
   175	                name: n,
   176	                value: RegistryValue::Dword(1),
   177	            });
   178	        }
   179	        let mut a = [0u8; 4096];
   180	        let mut b = [0u8; 4096];
   181	        let na = encode_packed_registry(&entries, &mut a).unwrap();
   182	        let nb = encode_stock_registry_595(&v, &mut b).unwrap();
   183	        assert_eq!(na, nb);
   184	        assert_eq!(&a[..na], &b[..nb]);
   185	        // First packed entry is the last nv_parms key; the per-GPU keys close the table.
   186	        let name_of = |i: usize| {
   187	            let off = u32::from_le_bytes(b[8 + 16 * i..12 + 16 * i].try_into().unwrap()) as usize;
   188	            let end = off + b[off..].iter().position(|&c| c == 0).unwrap();
   189	            std::string::String::from(std::str::from_utf8(&b[off..end]).unwrap())
   190	        };
   191	        assert_eq!(name_of(0), "EnableSystemMemoryPools");
   192	        assert_eq!(name_of(36), "ResmanDebugLevel");
   193	        assert_eq!(name_of(38), "RMSecBusResetEnable");
   194	        assert!(nb < 2048, "fits one RPC without CONTINUATION_RECORD: {nb}");
   195	        assert_eq!(encode_stock_registry_595(&v, &mut [0u8; 100]), None);
   196	    }
   197	}

exec
/bin/bash -lc 'nl -ba reports/blackwell-gb202-r595-attempt-2-analysis.md; nl -ba reports/blackwell-gb202-oracle-patch.diff' in /mnt/6tb/nvdriver
exec
/bin/bash -lc 'nl -ba tools/blackwell/build_gb202_oracle_initramfs.sh; nl -ba tools/blackwell/oracle_diff.py' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	# GB202 R595 attempt 2: analysis (2026-12-04)
     2	
     3	The operator ran attempt 2 at 12:19 JST. Inputs:
     4	- module `e431b9bf…`, gate 1, `bringup=1`
     5	- Codex round 19 GO
     6	- QEMU exit 0, guest powered off
     7	
     8	Verdict: **FAIL** (`GB202_R595_ATTEMPT_FAIL`, `OPEN_RC=1`). The run got much further than
     9	attempt 1.
    10	
    11	- Log: `reports/blackwell-gb202-r595-attempt-serial.log`
    12	- Attempt 1 log: `reports/blackwell-gb202-r595-attempt-1-serial.log`
    13	- Decoded with `tools/blackwell/decode_r595_notes.py`.
    14	
    15	## What happened
    16	
    17	| t (s) | Evidence | Meaning |
    18	|---|---|---|
    19	| 0.438 | `47530002 9`, `47530001 1` | GB20x family, R595 boot entered |
    20	| 0.481 | `47530003 0457f7f0` | Firmware loaded (72,875,504 bytes) |
    21	| 3.593 | `47530001 2` | Staging done, WPR meta written |
    22	| ≈3.6–4.4 | FSP fields: type 0x15 (`FSP_RESPONSE`), command 0x14 (COT), errorCode 0 | **FSP accepted the chain of trust** |
    23	| | `FSP_BOOT_SCRATCH 0xff`, `GSP_FMC_ERROR 0`, `MAILBOX0 0`, `RISCV_CPUCTL 0x180` (active) | GSP-FMC started GSP-RM without an error. The lockdown and mailbox checks passed |
    24	| | `rx_records 6` (statq `read_ptr` = `write_ptr` = 6): history `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | **GSP-RM ran, linked the queues and sent messages** |
    25	| | INIT_DONE record: `header_version 0x03000000`, `length 0x21`, **`rpc_result 0x40`** | **GSP-RM reports its own init failed: `NV_ERR_INVALID_STATE`** |
    26	| | Snapshot step 6 (wait INIT_DONE), status 0x40, no reject (`last_rx_reject 0`), no `LOAD_EXEC` request, no `OS_ERROR_LOG` | Not a transport, queue or host-service problem |
    27	| 4.403 | `47530005 dead0001`, `47530007 00050005` | Boot phase failed with −EIO; parked (COT sent, HALTED not observed) |
    28	
    29	`cmdq.read_ptr(GSP) 0` is not evidence. That field is refreshed only when the host next checks for
    30	send space, which never happened after boot.
    31	
    32	## Conclusions
    33	
    34	1. **The chain of trust works.** The FSP COT, GSP-FMC, WPR2, GSP-RM start, queue linking and the
    35	   R595 message transport all ran on real GB202 hardware.
    36	2. **Attempt 1 was most likely the same failure.** Attempt 1 failed the same way about 0.8 s after
    37	   stage 2. Its strict header-version check (since removed) rejected the INIT_DONE record before its
    38	   result could be read.
    39	3. **GSP-RM's initialisation fails internally with `NV_ERR_INVALID_STATE`.** Stock handles this the
    40	   same way: `kgspWaitForRmInitDone_IMPL` returns `rpc_result` through `NV_ASSERT_OK_OR_RETURN`. The
    41	   host side behaved correctly. GSP-RM rejected something it was given or found.
    42	4. **Ruled out:** `GSP_LOAD_EXEC_HS_BINARY` (never requested), queue or header strictness (no
    43	   rejects), and an `OS_ERROR_LOG` crash (none). **Not ruled out:** the GSP-RM inputs.
    44	   - **Most likely:** `GspSystemInfo` fields left at zero, unlike stock. These are the chipset IDs,
    45	     `FHBBusInfo`, the ASPM and PCIe atomics masks, `acpiMethodData` and `consoleMemSize`.
    46	   - **Also possible:** the registry content, or `GspFwWprMeta` and heap sizing.
    47	5. **The cause cannot be determined from the host side.** GSP-RM writes the reason into its LibOS
    48	   log buffers (`LOGINIT`, `LOGRM`), which we allocate but never read. The three
    49	   `UCODE_LIBOS_PRINT` records are also discarded.
    50	
    51	## GPU state and safe return
    52	
    53	GSP-RM is still running (`CPUCTL` active) and was not unloaded, so the buffers were parked as
    54	designed. The guest is gone. Keep the group on vfio-pci until the function-level reset has been
    55	verified. The operator procedure in `reports/blackwell-gb202-r595-attempt-1-analysis.md` applies
    56	unchanged:
    57	1. Reset 01:00.0 through sysfs while it is on vfio-pci, and check with lspci.
    58	2. Unbind both functions and clear `driver_override`.
    59	3. Bind 01:00.0 to `nvidia` and 01:00.1 to `snd_hda_intel`, then check `nvidia-smi`.
    60	4. If that fails, the operator reboots.
    61	
    62	## Next step: an oracle run with the stock driver (needs separate approval)
    63	
    64	The stock driver cannot decode GSP-RM's log on Linux: `pLogElf` is NULL and the format strings
    65	are not in `.fwimage`. So the decisive next step is to run **stock** 595.99.02 in the **same**
    66	VFIO guest and capture the exact inputs it gives GSP-RM. This is prepared offline:
    67	
    68	- `target/ext/ogkm-oracle`: a copy of the stock open source. Only one thing is added: an
    69	  `NVORACLE` hex dump of the first six command-queue elements as sent
    70	  (`message_queue_cpu.c`) and of `GspFwWprMeta` (`kernel_gsp.c`). The build gives
    71	  `nvidia.ko`, 595.99.02, the same vermagic as the guest kernel, no dependencies.
    72	- `tools/blackwell/build_gb202_oracle_initramfs.sh` → `target/vm-gb202-oracle/initramfs.cpio.gz`.
    73	  The guest loads `nvidia.ko` and opens `/dev/nvidia0` once (stock `RmInitAdapter`: FSP/COT,
    74	  GSP-RM, INIT_DONE). It then closes the device, which makes stock unload GSP-RM. Finally it
    75	  prints the dumps and `GB202_ORACLE_OPEN_OK` or `_FAIL`, and powers off.
    76	- `tools/blackwell/oracle_diff.py <log>` diffs the stock `GspSystemInfo`, registry and WPR meta
    77	  against ours, and flags every field that stock sets and we leave at 0.
    78	
    79	The run answers two questions at once:
    80	- **Stock fails the same way:** the guest topology is the problem. The GPU sits on the q35 root
    81	  bus without a PCIe root port, so the next attempt should put it behind
    82	  `-device pcie-root-port`.
    83	- **Stock succeeds:** the diff names the inputs to fix.
    84	
    85	It is lower risk than our attempts, because stock tears GSP-RM down cleanly on close.
    86	
    87	Operator procedure: steps 0–1 are the same as `vfio_gb202_plan.py`. Start from a GPU reset and
    88	the group bound to vfio-pci. Then:
    89	
    90	    timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 \
    91	      -global q35-pcihost.pci-hole64-size=512G \
    92	      -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 \
    93	      -kernel target/vm/vmlinuz -initrd target/vm-gb202-oracle/initramfs.cpio.gz \
    94	      -append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio \
    95	      > reports/blackwell-gb202-oracle-serial.log 2>&1; echo $? > target/vm-gb202-oracle/qemu.rc
    96	
    97	Then run `python3 tools/blackwell/oracle_diff.py reports/blackwell-gb202-oracle-serial.log`.
    98	Fix the inputs, run a Codex review, build gate-on, archive, reach READY, and only then make an
    99	approved attempt 3.
   100	
   101	The source gate is back to `R595_GB20X_FSP_BOOT_ENABLED = false`, as planned (module marker
   102	`GATE=0`, audit passed).
     1	diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c
     2	--- /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c	2026-12-02 10:56:46.108273755 +0900
     3	+++ src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c	2026-12-04 12:24:18.463614835 +0900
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
    29	diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c
    30	--- /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c	2026-12-02 10:56:46.108273755 +0900
    31	+++ src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c	2026-12-04 12:24:05.067061368 +0900
    32	@@ -530,6 +530,32 @@
    33	         *pData = 0xFFFFFFFF;
    34	     }
    35	 
    36	+    // NVORACLE: dump the first command-queue messages (init RPCs) as sent, for a byte
    37	+    // diff against nvidia-driver-rs. Diagnostic build only.
    38	+    {
    39	+        static NvU32 nvOracleSent = 0;
    40	+        if (nvOracleSent < 6)
    41	+        {
    42	+            NvU32 off, j;
    43	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE tx %u len %u fn 0x%x\n", nvOracleSent, msgLen,
    44	+                      pCQE->rpc.function);
    45	+            for (off = 0; off < msgLen; off += 32)
    46	+            {
    47	+                char line[32 * 2 + 1];
    48	+                for (j = 0; j < 32; j++)
    49	+                {
    50	+                    static const char hx[] = "0123456789abcdef";
    51	+                    NvU8 b = (off + j < msgLen) ? pSrc[off + j] : 0;
    52	+                    line[2 * j] = hx[b >> 4];
    53	+                    line[2 * j + 1] = hx[b & 15];
    54	+                }
    55	+                line[64] = 0;
    56	+                NV_PRINTF(LEVEL_ERROR, "NVORACLE %u %05x %s\n", nvOracleSent, off, line);
    57	+            }
    58	+            nvOracleSent++;
    59	+        }
    60	+    }
    61	+
    62	     for (i = 0; i < pCQE->elemCount; i++)
    63	     {
    64	         NvU32 timeoutFlags = 0;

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
    12	#   GB202_ORACLE_OPEN_OK    the stock open succeeded (GSP-RM initialised in this guest)
    13	#   GB202_ORACLE_OPEN_FAIL  it did not (the guest topology alone may break GSP-RM init)
    14	set -eu
    15	ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
    16	KO=${1:-$ROOT/target/ext/ogkm-oracle/kernel-open/nvidia.ko}
    17	OUT="$ROOT/target/vm-gb202-oracle"
    18	FS="$OUT/root"
    19	FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
    20	KREL=$(uname -r)
    21	[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
    22	modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
    23	[ "$(modinfo -F version "$KO")" = 595.99.02 ] || { echo "ERROR: $KO is not 595.99.02" >&2; exit 1; }
    24	strings "$KO" | grep -q "NVORACLE wpr" || { echo "ERROR: $KO has no NVORACLE dumps" >&2; exit 1; }
    25	[ -z "$(modinfo -F depends "$KO")" ] || { echo "ERROR: $KO has module dependencies" >&2; exit 1; }
    26	[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
    27	rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
    28	mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
    29	cp /usr/bin/busybox "$FS/bin/busybox"
    30	cp "$KO" "$FS/nvidia.ko"
    31	cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
    32	cat > "$FS/init" <<'INIT'
    33	#!/bin/busybox sh
    34	/bin/busybox --install -s /bin
    35	mount -t proc proc /proc
    36	mount -t sysfs sysfs /sys
    37	mount -t devtmpfs devtmpfs /dev
    38	echo GB202_ORACLE_START
    39	verdict=FAIL
    40	bdf=""
    41	for d in /sys/bus/pci/devices/*; do
    42	    [ "$(cat $d/vendor):$(cat $d/device)" = "0x10de:0x2bb1" ] && bdf=$(basename $d) && break
    43	done
    44	if [ -z "$bdf" ]; then
    45	    echo GB202_ORACLE_NO_GPU
    46	elif insmod /nvidia.ko; then
    47	    [ -e /dev/nvidiactl ] || mknod /dev/nvidiactl c 195 255
    48	    [ -e /dev/nvidia0 ] || mknod /dev/nvidia0 c 195 0
    49	    # One open: stock RmInitAdapter boots GSP-RM; the close lets stock unload it again.
    50	    timeout 180 sh -c "exec 3</dev/nvidia0; exec 3<&-"; rc=$?; echo GB202_ORACLE_OPEN_RC=$rc
    51	    [ $rc -eq 0 ] && verdict=OK
    52	    sleep 2
    53	    echo GB202_ORACLE_DMESG_BEGIN
    54	    dmesg | grep -E "NVORACLE|NVRM|nvidia" || true
    55	    echo GB202_ORACLE_DMESG_END
    56	else
    57	    echo GB202_ORACLE_INSMOD_FAIL
    58	    dmesg | tail -40
    59	fi
    60	if [ $verdict = OK ]; then echo GB202_ORACLE_OPEN_OK; else echo GB202_ORACLE_OPEN_FAIL; fi
    61	sync
    62	poweroff -f
    63	INIT
    64	chmod +x "$FS/init"
    65	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
    66	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
    67	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
    68	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
    69	gzip -t "$OUT/initramfs.cpio.gz.tmp"
    70	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
    71	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
    72	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
    73	echo "built $OUT/initramfs.cpio.gz (oracle module $(cat "$OUT/module.sha256"))"
     1	#!/usr/bin/env python3
     2	"""Compare the stock 595.99.02 init payloads (oracle guest, NVORACLE dumps) with ours.
     3	
     4	    oracle_diff.py reports/blackwell-gb202-oracle-serial.log
     5	
     6	Read-only. The oracle module (tools/blackwell/build_gb202_oracle_initramfs.sh) dumps every
     7	early command-queue element as sent ("NVORACLE tx <n> len <l> fn <f>" + 32-byte hex lines)
     8	and the GspFwWprMeta ("NVORACLE wpr <off> <hex>"). This prints:
     9	  - the init RPCs stock sends, in order (ours: GSP_SET_SYSTEM_INFO 0x48, SET_REGISTRY 0x49);
    10	  - GspSystemInfo (595 layout, src/nvidia/src/gpu/gsp_sysinfo_595.rs) field by field,
    11	    flagging fields stock sets non-zero that `GspSystemInfo595::for_host` leaves at zero;
    12	  - the packed registry, against NV_PARMS_595 + defaults (src/nvidia/src/gpu/gsp_registry_595.rs);
    13	  - the WPR meta hex.
    14	"""
    15	from __future__ import annotations
    16	
    17	import re
    18	import struct
    19	import sys
    20	from pathlib import Path
    21	
    22	ROOT = Path(__file__).resolve().parents[2]
    23	ELEM_HDR = 0x30   # GSP_MSG_QUEUE_ELEMENT header (gsp_queues::QUEUE_ELEMENT_HDR_SIZE)
    24	RPC_HDR = 0x20    # rpc_message_header_v
    25	FUNCS = {0x48: "GSP_SET_SYSTEM_INFO", 0x49: "SET_REGISTRY", 0x47: "CONTINUATION_RECORD"}
    26	
    27	# (offset, size, name) in GspSystemInfo (595), from GspSystemInfo595::encode.
    28	SYSINFO = [
    29	    (0x00, 8, "gpuPhysAddr"), (0x08, 8, "gpuPhysFbAddr"), (0x10, 8, "gpuPhysInstAddr"),
    30	    (0x18, 8, "gpuPhysIoAddr"), (0x20, 8, "nvDomainBusDeviceFunc"),
    31	    (0x28, 8, "simAccessBufPhysAddr"), (0x30, 8, "notifyOpSharedSurfacePhysAddr"),
    32	    (0x38, 8, "pcieAtomicsOpMask"), (0x40, 8, "consoleMemSize"), (0x48, 8, "maxUserVa"),
    33	    (0x50, 4, "pciConfigMirrorBase"), (0x54, 4, "pciConfigMirrorSize"),
    34	    (0x58, 4, "PCIDeviceID"), (0x5c, 4, "PCISubDeviceID"), (0x60, 4, "PCIRevisionID"),
    35	    (0x64, 4, "pcieAtomicsCplDeviceCapMask"), (0x68, 1, "oorArch"),
    36	    (0x70, 8, "clPdbProperties"), (0x78, 4, "Chipset"), (0x7c, 1, "bGpuBehindBridge"),
    37	    (0x7d, 1, "bFlrSupported"), (0x7e, 1, "b64bBar0Supported"), (0x7f, 1, "bMnocAvailable"),
    38	    (0x80, 4, "chipsetL1ssEnable"), (0x84, 1, "bUpstreamL0sUnsupported"),
    39	    (0x85, 1, "bUpstreamL1Unsupported"), (0x86, 1, "bUpstreamL1PorSupported"),
    40	    (0x87, 1, "bUpstreamL1PorMobileOnly"), (0x88, 1, "bSystemHasMux"),
    41	    (0x89, 1, "upstreamAddressValid"),
    42	    (0x8a, 2, "FHBBusInfo.deviceID"), (0x8c, 2, "FHBBusInfo.vendorID"),
    43	    (0x8e, 2, "FHBBusInfo.subdeviceID"), (0x90, 2, "FHBBusInfo.subvendorID"),
    44	    (0x92, 1, "FHBBusInfo.revisionID"),
    45	    (0x94, 2, "chipsetIDInfo.deviceID"), (0x96, 2, "chipsetIDInfo.vendorID"),
    46	    (0x98, 2, "chipsetIDInfo.subdeviceID"), (0x9a, 2, "chipsetIDInfo.subvendorID"),
    47	    (0x9c, 1, "chipsetIDInfo.revisionID"),
    48	    (0x344, 4, "hypervisorType"), (0x348, 2, "virtualConfigBits"), (0x34a, 1, "bIsPassthru"),
    49	    (0x350, 8, "sysTimerOffsetNs"), (0x358, 4, "gspVFInfo.totalVFs"),
    50	    (0x35c, 4, "gspVFInfo.firstVFOffset"), (0x360, 8, "gspVFInfo.FirstVFBar0Address"),
    51	    (0x368, 8, "gspVFInfo.FirstVFBar1Address"), (0x370, 8, "gspVFInfo.FirstVFBar2Address"),
    52	    (0x378, 1, "gspVFInfo.b64bitBar0"), (0x379, 1, "gspVFInfo.b64bitBar1"),
    53	    (0x37a, 1, "gspVFInfo.b64bitBar2"), (0x380, 1, "bIsPrimary"),
    54	    (0x381, 1, "bIsUnixHdmiFrlComplianceEnabled"), (0x382, 1, "isGridBuild"),
    55	    (0x384, 4, "pcieLinkCap"), (0x388, 4, "gridBuildCsp"),
    56	    (0x38c, 1, "bPreserveVideoMemoryAllocations"), (0x38d, 1, "bTdrEventSupported"),
    57	    (0x38e, 1, "bFeatureStretchVblankCapable"),
    58	    (0x38f, 1, "bEnableDynamicGranularityPageArrays"), (0x390, 1, "bClockBoostSupported"),
    59	    (0x398, 8, "hostPageSize"), (0x3a0, 1, "bIsCmcBasedHws"), (0x3a1, 1, "bGspNocatEnabled"),
    60	    (0x3a2, 1, "bS0ixSupport"), (0x3a3, 1, "bWindowChannelAlwaysMapped"),
    61	    (0x3a4, 4, "pciePowerControlValue"), (0x3a8, 1, "bPciePowerControlPresent"),
    62	    (0x3ac, 4, "pf0DeviceControl2Reg"),
    63	]
    64	SYSINFO_BYTES = 0x3b0
    65	ACPI = (0x9e, 0x344)  # acpiMethodData and padding: always zero in ours
    66	# Fields GspSystemInfo595::for_host (or the boot path) can set; every other one is 0 in ours.
    67	OURS_SET = {
    68	    "gpuPhysAddr", "gpuPhysFbAddr", "gpuPhysInstAddr", "nvDomainBusDeviceFunc", "maxUserVa",
    69	    "notifyOpSharedSurfacePhysAddr", "PCIDeviceID", "PCISubDeviceID", "PCIRevisionID",
    70	    "oorArch", "clPdbProperties", "bFlrSupported", "b64bBar0Supported", "hypervisorType",
    71	    "bIsPassthru", "sysTimerOffsetNs", "bIsPrimary", "pcieLinkCap",
    72	    "bPreserveVideoMemoryAllocations", "bClockBoostSupported", "hostPageSize",
    73	    "pf0DeviceControl2Reg",
    74	}
    75	
    76	
    77	def parse(path: str):
    78	    text = open(path, errors="replace").read()
    79	    msgs: dict[int, dict] = {}
    80	    wpr = bytearray(256)
    81	    wpr_seen = False
    82	    for m in re.finditer(r"NVORACLE tx (\d+) len (\d+) fn 0x([0-9a-f]+)", text):
    83	        msgs.setdefault(int(m.group(1)), {"len": int(m.group(2)), "fn": int(m.group(3), 16),
    84	                                          "data": {}})
    85	    for m in re.finditer(r"NVORACLE (\d+) ([0-9a-f]{5}) ([0-9a-f]{64})", text):
    86	        msgs[int(m.group(1))]["data"][int(m.group(2), 16)] = bytes.fromhex(m.group(3))
    87	    for m in re.finditer(r"NVORACLE wpr ([0-9a-f]{3}) ([0-9a-f]{64})", text):
    88	        off = int(m.group(1), 16)
    89	        wpr[off:off + 32] = bytes.fromhex(m.group(2))
    90	        wpr_seen = True
    91	    out = []
    92	    for n in sorted(msgs):
    93	        m = msgs[n]
    94	        buf = bytearray(m["len"] + 32)
    95	        missing = 0
    96	        for off in range(0, m["len"], 32):
    97	            if off in m["data"]:
    98	                buf[off:off + 32] = m["data"][off]
    99	            else:
   100	                missing += 1
   101	        out.append((n, m["fn"], bytes(buf[:m["len"]]), missing))
   102	    return out, (bytes(wpr) if wpr_seen else None)
   103	
   104	
   105	def registry_ours() -> dict[str, int]:
   106	    src = (ROOT / "src/nvidia/src/gpu/gsp_registry_595.rs").read_text()
   107	    names = re.findall(r'^\s+"(\w+)",$', src.split("NV_PARMS_595_DEFAULTS")[0], re.M)
   108	    vals_src = src.split("NV_PARMS_595_DEFAULTS: [u32; 37] = [")[1].split("];")[0]
   109	    vals = []
   110	    for v in re.findall(r"^\s+([^,]+),", vals_src, re.M):
   111	        v = v.strip()
   112	        vals.append(0xffffffff if v == "!0" else int(v.replace("0o", "0o"), 0))
   113	    reg = dict(zip(names, vals))
   114	    reg.update({"RMForcePcieConfigSave": 1, "RMSecBusResetEnable": None})
   115	    return reg
   116	
   117	
   118	def main(path: str) -> int:
   119	    msgs, wpr = parse(path)
   120	    if not msgs:
   121	        print("no NVORACLE messages in", path)
   122	        return 1
   123	    print("init RPCs stock sent:")
   124	    for n, fn, data, missing in msgs:
   125	        print(f"  tx {n}: fn 0x{fn:x} {FUNCS.get(fn, '?')}, {len(data)} bytes"
   126	              + (f", {missing} dump lines missing" if missing else ""))
   127	    pay = ELEM_HDR + RPC_HDR
   128	    for n, fn, data, _ in msgs:
   129	        if fn == 0x48:
   130	            s = data[pay:pay + SYSINFO_BYTES]
   131	            print("\n-- GspSystemInfo (stock) --  * = stock non-zero, ours always 0")
   132	            for off, size, name in SYSINFO:
   133	                v = int.from_bytes(s[off:off + size], "little")
   134	                flag = "*" if v and name not in OURS_SET else " "
   135	                print(f" {flag} 0x{off:03x} {name:38} 0x{v:x}")
   136	            acpi = s[ACPI[0]:ACPI[1]]
   137	            nz = sum(1 for b in acpi if b)
   138	            print(f" {'*' if nz else ' '} 0x{ACPI[0]:03x}..0x{ACPI[1]:03x} acpiMethodData: "
   139	                  f"{nz} non-zero bytes" + (f": {acpi.rstrip(bytes(1)).hex()}" if nz else ""))
   140	        if fn == 0x49:
   141	            r = data[pay:]
   142	            size, count = struct.unpack_from("<II", r, 0)
   143	            ours = registry_ours()
   144	            print(f"\n-- registry (stock): {count} entries, {size} bytes; ours "
   145	                  f"{len(ours)} entries --")
   146	            seen = set()
   147	            for i in range(count):
   148	                name_off, typ, val, length = struct.unpack_from("<IB3xII", r, 8 + 16 * i)
   149	                name = r[name_off:r.index(b"\0", name_off)].decode(errors="replace")
   150	                seen.add(name)
   151	                if typ == 1:
   152	                    shown = f"0x{val:x}"
   153	                else:
   154	                    shown = f"type {typ}, len {length}, data @0x{val:x}: " \
   155	                            f"{r[val:val + length].hex()}"
   156	                o = ours.get(name, "MISSING")
   157	                same = (o == val) if (typ == 1 and isinstance(o, int)) else None
   158	                mark = " " if same or (o is None and typ == 1) else "*"
   159	                print(f" {mark} {name:44} {shown}   ours: "
   160	                      + (o if isinstance(o, str) else ("(dword)" if o is None else f"0x{o:x}")))
   161	            for name in ours:
   162	                if name not in seen:
   163	                    print(f" * {name:44} not sent by stock   ours: 0x{ours[name] or 0:x}")
   164	    if wpr:
   165	        print("\n-- GspFwWprMeta (stock) --")
   166	        for off in range(0, 256, 8):
   167	            print(f"  0x{off:02x} 0x{int.from_bytes(wpr[off:off + 8], 'little'):016x}")
   168	    return 0
   169	
   170	
   171	if __name__ == "__main__":
   172	    sys.exit(main(sys.argv[1]))

exec
/bin/bash -lc 'pwd; git status --short; ls -d /home/darask/src/open-gpu-kernel-modules-595.99.02' in /mnt/6tb/nvdriver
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
?? ATTEMPT2_RESULT.md
?? licenses/gsp-gb202-bindata-mit.txt
?? reports/blackwell-gb202-oracle-patch.diff
?? reports/blackwell-gb202-r595-attempt-1-analysis.md
?? reports/blackwell-gb202-r595-attempt-1-serial.log
?? reports/blackwell-gb202-r595-attempt-2-analysis.md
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
?? tools/blackwell/
?? tools/extract_bindata_595.py
?? tools/oracle_gsp_595.py
/home/darask/src/open-gpu-kernel-modules-595.99.02

exec
/bin/bash -lc "rg -n '4753|BAR |root bus|2bb1|OPEN_RC|NVRM|IOMMU' reports/blackwell-gb202-r595-attempt-serial.log | tail -125" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "rg -n '595|[Ww]pr|[Ll]ibos|registry|[Gg]uest|[Hh]eap' src/nvidia/kernel/gsp_bringup.rs; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | head -360" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/bin/bash: line 1: rg: command not found
     1	//! GSP-RM boot over 595.99.02 shared memory: LibOS init arguments, `RMARGS`, and the
     2	//! `msgq` RPC queues (`gsp_boot_args`, `gsp_queues`, `gsp_msgq`).
     3	//!
     4	//! Order follows 595's `kgspInitRm_IMPL` → `kgspBootstrap_{TU102,GH100}`:
     5	//! 1. `GspMsgQueuesInit`: shared queue block, its page table, CPU command queue
     6	//!    (`msgqTxCreate`) — [`prepare_r595_boot_memory`];
     7	//! 2. `kgspSetupLibosInitArgs` + `kgspPopulateGspRmInitArgs` — same function;
     8	//! 3. architecture start ([`R595Bootstrap::start`]): TU10x–AD10x reset into RISC-V,
     9	//!    program the LibOS mailboxes and run Booter Load; GH100+ send the FSP COT commands
    10	//!    and wait for the GSP target mask;
    11	//! 4. `kgspSendInitRpcs`: `GSP_SET_SYSTEM_INFO`, `SET_REGISTRY`, asynchronous (RPC
    12	//!    sequence 0), doorbell `QUEUE_HEAD(0) = 0` after each;
    13	//! 5. [`R595Bootstrap::confirm_running`]: `FALCON_OS` / lockdown release, RISC-V active;
    14	//! 6. `GspStatusQueueInit`: link GSP-RM's status queue (4 s, fence per attempt);
    15	//! 7. `kgspWaitForRmInitDone`: `GSP_INIT_DONE` with sequence 0. 595 has no CPU
    16	//!    sequencer: `GSP_RUN_CPU_SEQUENCER` is not executed; the host-service events
    17	//!    `GSP_LOAD_EXEC_{GENERIC_BOOTLOADER,HS_BINARY}` fail the boot (not implemented).
    18	//!
    19	//! The architecture start and the init-RPC payloads are supplied by the caller. The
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
   181	                size
   182	            }
   183	        }
   184	        GspFirmwareChipFamily::Null => return Err(NvStatus::NOT_SUPPORTED),
   185	        _ => u64::from(read32(NV_USABLE_FB_SIZE_IN_MB)?) << 20,
   186	    };
   187	    if size == 0 {
   188	        return Err(NvStatus(0x40)); // NV_ERR_INVALID_STATE
   189	    }
   190	    Ok(size)
   191	}
   192	
   193	/// `(gspFwHeapSize, nonWprHeapSize)` as 595 computes them on bare metal with no
   194	/// `RmGspFirmwareHeapSizeMB` override (`kgspGetFwHeapSize_IMPL` →
   195	/// `_kgspCalculateFwHeapSize`, `gsp_fw_heap.h`, per-chip HALs):
   196	///
   197	/// heap = OS carveout + base + align1M(96 KiB × ceil(fb GiB)) + align1M(48 KiB × 2048),
   198	/// at least the LibOS minimum. The LibOS maximum is only applied to an override; the only
   199	/// default-path upper bound is the pre-scrubbed FB limit, which applies when the scrubber
   200	/// ucode is not supported — not modelled here (assumed unlimited).
   201	///
   202	/// | chips | OS carveout | base | min | non-WPR |
   203	/// |---|---|---|---|---|
   204	/// | TU10x, TU11x, GA100 (LibOS 2) | 0 | 8 MiB | 64 MiB | 1 MiB |
   205	/// | GA10x, AD10x (LibOS 3) | 22 MiB | 8 MiB | 88 MiB | 1 MiB |
   206	/// | GH100, GB10x/GB10B | 22 MiB | 14 MiB | 88 MiB | 2 MiB |
   207	/// | GB20x incl. GB20B/GB20C | 22 MiB | 14 MiB | 88 MiB | 3 MiB |
   208	pub fn fw_heap_sizes_595(family: GspFirmwareChipFamily, fb_size: u64) -> Option<(u64, u64)> {
   209	    const MIB: u64 = 1 << 20;
   210	    let (os, base, min, non_wpr) = match family {
   211	        GspFirmwareChipFamily::Tu10x
   212	        | GspFirmwareChipFamily::Tu11x
   213	        | GspFirmwareChipFamily::Ga100 => (0, 8 * MIB, 64 * MIB, MIB),
   214	        GspFirmwareChipFamily::Ga10x | GspFirmwareChipFamily::Ad10x => {
   215	            (22 * MIB, 8 * MIB, 88 * MIB, MIB)
   216	        }
   217	        GspFirmwareChipFamily::Gh100
   218	        | GspFirmwareChipFamily::Gb10x
   219	        | GspFirmwareChipFamily::Gb10y => (22 * MIB, 14 * MIB, 88 * MIB, 2 * MIB),
   220	        GspFirmwareChipFamily::Gb20x | GspFirmwareChipFamily::Gb20y => {
   221	            (22 * MIB, 14 * MIB, 88 * MIB, 3 * MIB)
   222	        }
   223	        GspFirmwareChipFamily::Null => return None,
   224	    };
   225	    let gb = fb_size.div_ceil(1 << 30);
   226	    let per_gb = (96 * 1024 * gb).div_ceil(MIB) * MIB;
   227	    let client = (48 * 1024 * 2048u64).div_ceil(MIB) * MIB;
   228	    Some(((os + base + per_gb + client).max(min), non_wpr))
   229	}
   230	
   231	/// Idle-poll budgets; each idle poll waits 10 µs.
   232	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   233	pub struct R595Polls {
   234	    /// Command queue full: `GspMsgQueueSendCommand` waits up to 1 s per slot (applied per
   235	    /// slot of the message being sent).
   236	    pub send: u32,
   237	    /// `GspStatusQueueInit`: 4 s on silicon.
   238	    pub link: u32,
   239	    /// Empty status queue while waiting for `GSP_INIT_DONE`. Messages that do arrive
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

exec
/bin/bash -lc 'nl -ba tools/blackwell/oracle_diff.py; cat reports/codex-review-r595-round20.md | head -100' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	#!/usr/bin/env python3
     2	"""Compare the stock 595.99.02 init payloads (oracle guest, NVORACLE dumps) with ours.
     3	
     4	    oracle_diff.py reports/blackwell-gb202-oracle-serial.log
     5	
     6	Read-only. The oracle module (tools/blackwell/build_gb202_oracle_initramfs.sh) dumps every
     7	early command-queue element as sent ("NVORACLE tx <n> len <l> fn <f>" + 32-byte hex lines)
     8	and the GspFwWprMeta ("NVORACLE wpr <off> <hex>"). This prints:
     9	  - the init RPCs stock sends, in order (ours: GSP_SET_SYSTEM_INFO 0x48, SET_REGISTRY 0x49);
    10	  - GspSystemInfo (595 layout, src/nvidia/src/gpu/gsp_sysinfo_595.rs) field by field,
    11	    flagging fields stock sets non-zero that `GspSystemInfo595::for_host` leaves at zero;
    12	  - the packed registry, against NV_PARMS_595 + defaults (src/nvidia/src/gpu/gsp_registry_595.rs);
    13	  - the WPR meta hex.
    14	"""
    15	from __future__ import annotations
    16	
    17	import re
    18	import struct
    19	import sys
    20	from pathlib import Path
    21	
    22	ROOT = Path(__file__).resolve().parents[2]
    23	ELEM_HDR = 0x30   # GSP_MSG_QUEUE_ELEMENT header (gsp_queues::QUEUE_ELEMENT_HDR_SIZE)
    24	RPC_HDR = 0x20    # rpc_message_header_v
    25	FUNCS = {0x48: "GSP_SET_SYSTEM_INFO", 0x49: "SET_REGISTRY", 0x47: "CONTINUATION_RECORD"}
    26	
    27	# (offset, size, name) in GspSystemInfo (595), from GspSystemInfo595::encode.
    28	SYSINFO = [
    29	    (0x00, 8, "gpuPhysAddr"), (0x08, 8, "gpuPhysFbAddr"), (0x10, 8, "gpuPhysInstAddr"),
    30	    (0x18, 8, "gpuPhysIoAddr"), (0x20, 8, "nvDomainBusDeviceFunc"),
    31	    (0x28, 8, "simAccessBufPhysAddr"), (0x30, 8, "notifyOpSharedSurfacePhysAddr"),
    32	    (0x38, 8, "pcieAtomicsOpMask"), (0x40, 8, "consoleMemSize"), (0x48, 8, "maxUserVa"),
    33	    (0x50, 4, "pciConfigMirrorBase"), (0x54, 4, "pciConfigMirrorSize"),
    34	    (0x58, 4, "PCIDeviceID"), (0x5c, 4, "PCISubDeviceID"), (0x60, 4, "PCIRevisionID"),
    35	    (0x64, 4, "pcieAtomicsCplDeviceCapMask"), (0x68, 1, "oorArch"),
    36	    (0x70, 8, "clPdbProperties"), (0x78, 4, "Chipset"), (0x7c, 1, "bGpuBehindBridge"),
    37	    (0x7d, 1, "bFlrSupported"), (0x7e, 1, "b64bBar0Supported"), (0x7f, 1, "bMnocAvailable"),
    38	    (0x80, 4, "chipsetL1ssEnable"), (0x84, 1, "bUpstreamL0sUnsupported"),
    39	    (0x85, 1, "bUpstreamL1Unsupported"), (0x86, 1, "bUpstreamL1PorSupported"),
    40	    (0x87, 1, "bUpstreamL1PorMobileOnly"), (0x88, 1, "bSystemHasMux"),
    41	    (0x89, 1, "upstreamAddressValid"),
    42	    (0x8a, 2, "FHBBusInfo.deviceID"), (0x8c, 2, "FHBBusInfo.vendorID"),
    43	    (0x8e, 2, "FHBBusInfo.subdeviceID"), (0x90, 2, "FHBBusInfo.subvendorID"),
    44	    (0x92, 1, "FHBBusInfo.revisionID"),
    45	    (0x94, 2, "chipsetIDInfo.deviceID"), (0x96, 2, "chipsetIDInfo.vendorID"),
    46	    (0x98, 2, "chipsetIDInfo.subdeviceID"), (0x9a, 2, "chipsetIDInfo.subvendorID"),
    47	    (0x9c, 1, "chipsetIDInfo.revisionID"),
    48	    (0x344, 4, "hypervisorType"), (0x348, 2, "virtualConfigBits"), (0x34a, 1, "bIsPassthru"),
    49	    (0x350, 8, "sysTimerOffsetNs"), (0x358, 4, "gspVFInfo.totalVFs"),
    50	    (0x35c, 4, "gspVFInfo.firstVFOffset"), (0x360, 8, "gspVFInfo.FirstVFBar0Address"),
    51	    (0x368, 8, "gspVFInfo.FirstVFBar1Address"), (0x370, 8, "gspVFInfo.FirstVFBar2Address"),
    52	    (0x378, 1, "gspVFInfo.b64bitBar0"), (0x379, 1, "gspVFInfo.b64bitBar1"),
    53	    (0x37a, 1, "gspVFInfo.b64bitBar2"), (0x380, 1, "bIsPrimary"),
    54	    (0x381, 1, "bIsUnixHdmiFrlComplianceEnabled"), (0x382, 1, "isGridBuild"),
    55	    (0x384, 4, "pcieLinkCap"), (0x388, 4, "gridBuildCsp"),
    56	    (0x38c, 1, "bPreserveVideoMemoryAllocations"), (0x38d, 1, "bTdrEventSupported"),
    57	    (0x38e, 1, "bFeatureStretchVblankCapable"),
    58	    (0x38f, 1, "bEnableDynamicGranularityPageArrays"), (0x390, 1, "bClockBoostSupported"),
    59	    (0x398, 8, "hostPageSize"), (0x3a0, 1, "bIsCmcBasedHws"), (0x3a1, 1, "bGspNocatEnabled"),
    60	    (0x3a2, 1, "bS0ixSupport"), (0x3a3, 1, "bWindowChannelAlwaysMapped"),
    61	    (0x3a4, 4, "pciePowerControlValue"), (0x3a8, 1, "bPciePowerControlPresent"),
    62	    (0x3ac, 4, "pf0DeviceControl2Reg"),
    63	]
    64	SYSINFO_BYTES = 0x3b0
    65	ACPI = (0x9e, 0x344)  # acpiMethodData and padding: always zero in ours
    66	# Fields GspSystemInfo595::for_host (or the boot path) can set; every other one is 0 in ours.
    67	OURS_SET = {
    68	    "gpuPhysAddr", "gpuPhysFbAddr", "gpuPhysInstAddr", "nvDomainBusDeviceFunc", "maxUserVa",
    69	    "notifyOpSharedSurfacePhysAddr", "PCIDeviceID", "PCISubDeviceID", "PCIRevisionID",
    70	    "oorArch", "clPdbProperties", "bFlrSupported", "b64bBar0Supported", "hypervisorType",
    71	    "bIsPassthru", "sysTimerOffsetNs", "bIsPrimary", "pcieLinkCap",
    72	    "bPreserveVideoMemoryAllocations", "bClockBoostSupported", "hostPageSize",
    73	    "pf0DeviceControl2Reg",
    74	}
    75	
    76	
    77	def parse(path: str):
    78	    text = open(path, errors="replace").read()
    79	    msgs: dict[int, dict] = {}
    80	    wpr = bytearray(256)
    81	    wpr_seen = False
    82	    for m in re.finditer(r"NVORACLE tx (\d+) len (\d+) fn 0x([0-9a-f]+)", text):
    83	        msgs.setdefault(int(m.group(1)), {"len": int(m.group(2)), "fn": int(m.group(3), 16),
    84	                                          "data": {}})
    85	    for m in re.finditer(r"NVORACLE (\d+) ([0-9a-f]{5}) ([0-9a-f]{64})", text):
    86	        msgs[int(m.group(1))]["data"][int(m.group(2), 16)] = bytes.fromhex(m.group(3))
    87	    for m in re.finditer(r"NVORACLE wpr ([0-9a-f]{3}) ([0-9a-f]{64})", text):
    88	        off = int(m.group(1), 16)
    89	        wpr[off:off + 32] = bytes.fromhex(m.group(2))
    90	        wpr_seen = True
    91	    out = []
    92	    for n in sorted(msgs):
    93	        m = msgs[n]
    94	        buf = bytearray(m["len"] + 32)
    95	        missing = 0
    96	        for off in range(0, m["len"], 32):
    97	            if off in m["data"]:
    98	                buf[off:off + 32] = m["data"][off]
    99	            else:
   100	                missing += 1
   101	        out.append((n, m["fn"], bytes(buf[:m["len"]]), missing))
   102	    return out, (bytes(wpr) if wpr_seen else None)
   103	
   104	
   105	def registry_ours() -> dict[str, int]:
   106	    src = (ROOT / "src/nvidia/src/gpu/gsp_registry_595.rs").read_text()
   107	    names = re.findall(r'^\s+"(\w+)",$', src.split("NV_PARMS_595_DEFAULTS")[0], re.M)
   108	    vals_src = src.split("NV_PARMS_595_DEFAULTS: [u32; 37] = [")[1].split("];")[0]
   109	    vals = []
   110	    for v in re.findall(r"^\s+([^,]+),", vals_src, re.M):
   111	        v = v.strip()
   112	        vals.append(0xffffffff if v == "!0" else int(v.replace("0o", "0o"), 0))
   113	    reg = dict(zip(names, vals))
   114	    reg.update({"RMForcePcieConfigSave": 1, "RMSecBusResetEnable": None})
   115	    return reg
   116	
   117	
   118	def main(path: str) -> int:
   119	    msgs, wpr = parse(path)
   120	    if not msgs:
   121	        print("no NVORACLE messages in", path)
   122	        return 1
   123	    print("init RPCs stock sent:")
   124	    for n, fn, data, missing in msgs:
   125	        print(f"  tx {n}: fn 0x{fn:x} {FUNCS.get(fn, '?')}, {len(data)} bytes"
   126	              + (f", {missing} dump lines missing" if missing else ""))
   127	    pay = ELEM_HDR + RPC_HDR
   128	    for n, fn, data, _ in msgs:
   129	        if fn == 0x48:
   130	            s = data[pay:pay + SYSINFO_BYTES]
   131	            print("\n-- GspSystemInfo (stock) --  * = stock non-zero, ours always 0")
   132	            for off, size, name in SYSINFO:
   133	                v = int.from_bytes(s[off:off + size], "little")
   134	                flag = "*" if v and name not in OURS_SET else " "
   135	                print(f" {flag} 0x{off:03x} {name:38} 0x{v:x}")
   136	            acpi = s[ACPI[0]:ACPI[1]]
   137	            nz = sum(1 for b in acpi if b)
   138	            print(f" {'*' if nz else ' '} 0x{ACPI[0]:03x}..0x{ACPI[1]:03x} acpiMethodData: "
   139	                  f"{nz} non-zero bytes" + (f": {acpi.rstrip(bytes(1)).hex()}" if nz else ""))
   140	        if fn == 0x49:
   141	            r = data[pay:]
   142	            size, count = struct.unpack_from("<II", r, 0)
   143	            ours = registry_ours()
   144	            print(f"\n-- registry (stock): {count} entries, {size} bytes; ours "
   145	                  f"{len(ours)} entries --")
   146	            seen = set()
   147	            for i in range(count):
   148	                name_off, typ, val, length = struct.unpack_from("<IB3xII", r, 8 + 16 * i)
   149	                name = r[name_off:r.index(b"\0", name_off)].decode(errors="replace")
   150	                seen.add(name)
   151	                if typ == 1:
   152	                    shown = f"0x{val:x}"
   153	                else:
   154	                    shown = f"type {typ}, len {length}, data @0x{val:x}: " \
   155	                            f"{r[val:val + length].hex()}"
   156	                o = ours.get(name, "MISSING")
   157	                same = (o == val) if (typ == 1 and isinstance(o, int)) else None
   158	                mark = " " if same or (o is None and typ == 1) else "*"
   159	                print(f" {mark} {name:44} {shown}   ours: "
   160	                      + (o if isinstance(o, str) else ("(dword)" if o is None else f"0x{o:x}")))
   161	            for name in ours:
   162	                if name not in seen:
   163	                    print(f" * {name:44} not sent by stock   ours: 0x{ours[name] or 0:x}")
   164	    if wpr:
   165	        print("\n-- GspFwWprMeta (stock) --")
   166	        for off in range(0, 256, 8):
   167	            print(f"  0x{off:02x} 0x{int.from_bytes(wpr[off:off + 8], 'little'):016x}")
   168	    return 0
   169	
   170	
   171	if __name__ == "__main__":
   172	    sys.exit(main(sys.argv[1]))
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
session id: 01a23f16-e2b6-74b3-a373-9d1be2a75180
--------
user
Adversarial review, round 20. Context: GB202 attempt 2 (reports/blackwell-gb202-r595-attempt-2-analysis.md, log reports/blackwell-gb202-r595-attempt-serial.log) reached GSP_INIT_DONE with rpc_result 0x40 (NV_ERR_INVALID_STATE) from GSP-RM. Review (1) that analysis: is the conclusion right (host transport fine, GSP-RM rejected its inputs), what else could make GSP-RM 595 report INVALID_STATE in INIT_DONE on GB202 in a KVM/VFIO q35 guest with the GPU on the root bus without a pcie-root-port, and which of our inputs (src/nvidia/src/gpu/gsp_sysinfo_595.rs for_host zero fields, gsp_registry_595.rs, the GspFwWprMeta/libos args for R595 in src/nvidia/kernel/gsp_bringup.rs and src/nvidia/src/gpu/gsp_boot_r595.rs) diverge from stock /home/darask/src/open-gpu-kernel-modules-595.99.02 in ways GSP-RM would reject; rank them. (2) The proposed oracle run: reports/blackwell-gb202-oracle-patch.diff applied to a copy of stock, tools/blackwell/build_gb202_oracle_initramfs.sh and tools/blackwell/oracle_diff.py. Will it capture the right bytes (element layout 0x30 header + 0x20 rpc header, continuation records, registry layout), is anything in the guest init unsafe or likely to make stock fail for reasons unrelated to inputs (device nodes, firmware path, modeset absence), and is oracle_diff.py correct. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then a ranked list of the top 5 INVALID_STATE suspects.
codex
I’ll trace the failure through the serial log, the replacement driver, and stock 595.99.02, then check whether the oracle captures enough of each message to distinguish the leading causes. I’ll keep the review read-only.
exec
/bin/bash -lc 'nl -ba src/nvidia/src/gpu/gsp_sysinfo_595.rs; nl -ba src/nvidia/src/gpu/gsp_registry_595.rs' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	//! `GspSystemInfo` for the 595.99.02 `GSP_SET_SYSTEM_INFO` init RPC (`0x48`).
     2	//!
     3	//! Source of truth: `src/nvidia/inc/kernel/gpu/gsp/gsp_static_config.h` (layout, 0x3b0
     4	//! bytes, offsets checked by `tools/oracle_gsp_595.py`) and `_kgspPrepareSystemInfo` /
     5	//! `clSyncWithGsp_IMPL` in 595 (what stock fills). The 580 encoder in `gsp_rpc` has a
     6	//! different layout and must not be used for R595.
     7	//!
     8	//! `acpiMethodData` (0xa0..0x344) is left zero, i.e. `bValid = NV_FALSE`: this driver does
     9	//! not evaluate ACPI `_DOD`/`_DSM` methods, so GSP-RM sees no cached ACPI data.
    10	
    11	/// `sizeof(GspSystemInfo)` in 595.99.02.
    12	pub const GSP_SYSTEM_INFO_595_BYTES: usize = 0x3b0;
    13	
    14	/// `BUSINFO` (`g_chipset_nvoc.h`), 10 bytes, 2-byte aligned.
    15	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    16	pub struct BusInfo {
    17	    pub device_id: u16,
    18	    pub vendor_id: u16,
    19	    pub subdevice_id: u16,
    20	    pub subvendor_id: u16,
    21	    pub revision_id: u8,
    22	}
    23	
    24	/// `GSP_VF_INFO` (SR-IOV), all zero when SR-IOV is off.
    25	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    26	pub struct GspVfInfo {
    27	    pub total_vfs: u32,
    28	    pub first_vf_offset: u32,
    29	    pub first_vf_bar0: u64,
    30	    pub first_vf_bar1: u64,
    31	    pub first_vf_bar2: u64,
    32	    pub b64bit_bar0: bool,
    33	    pub b64bit_bar1: bool,
    34	    pub b64bit_bar2: bool,
    35	}
    36	
    37	/// Bit positions of `clPdbProperties` in `clSyncWithGsp_IMPL` order (the ones a plain
    38	/// x86 desktop host can set; the rest stay zero).
    39	pub mod cl_pdb {
    40	    pub const PCIE_CONFIG_ACCESSIBLE: u32 = 0;
    41	    pub const IS_CHIPSET_IN_ASPM_POR_LIST: u32 = 7;
    42	    pub const ASPM_L1_UPSTREAM_PORT_SUPPORTED: u32 = 13;
    43	    pub const UPSTREAM_LTR_SUPPORTED: u32 = 26;
    44	    pub const UNSUPPORTED_CHIPSET: u32 = 30;
    45	    pub const IS_CHIPSET_IO_COHERENT: u32 = 31;
    46	}
    47	
    48	/// Every scalar `GspSystemInfo` field stock 595 fills; anything not listed is zero.
    49	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    50	pub struct GspSystemInfo595 {
    51	    pub gpu_phys_addr: u64,                           // 0x00 BAR0 bus address
    52	    pub gpu_phys_fb_addr: u64,                        // 0x08 BAR1
    53	    pub gpu_phys_inst_addr: u64,                      // 0x10 BAR2/3
    54	    pub gpu_phys_io_addr: u64,                        // 0x18
    55	    pub nv_domain_bus_device_func: u64,               // 0x20 gpuEncodeDomainBusDevice
    56	    pub sim_access_buf_phys_addr: u64,                // 0x28 simulation only
    57	    pub notify_op_shared_surface_phys_addr: u64,      // 0x30
    58	    pub pcie_atomics_op_mask: u64,                    // 0x38
    59	    pub console_mem_size: u64,                        // 0x40
    60	    pub max_user_va: u64,                             // 0x48
    61	    pub pci_config_mirror_base: u32,                  // 0x50 (Blackwell: none)
    62	    pub pci_config_mirror_size: u32,                  // 0x54
    63	    pub pci_device_id: u32,                           // 0x58 (device << 16) | vendor
    64	    pub pci_sub_device_id: u32,                       // 0x5c (subdevice << 16) | subvendor
    65	    pub pci_revision_id: u32,                         // 0x60
    66	    pub pcie_atomics_cpl_device_cap_mask: u32,        // 0x64
    67	    pub oor_arch: u8,                                 // 0x68
    68	    pub cl_pdb_properties: u64,                       // 0x70
    69	    pub chipset: u32,                                 // 0x78
    70	    pub gpu_behind_bridge: bool,                      // 0x7c
    71	    pub flr_supported: bool,                          // 0x7d
    72	    pub b64b_bar0_supported: bool,                    // 0x7e
    73	    pub mnoc_available: bool,                         // 0x7f
    74	    pub chipset_l1ss_enable: u32,                     // 0x80
    75	    pub upstream_l0s_unsupported: bool,               // 0x84
    76	    pub upstream_l1_unsupported: bool,                // 0x85
    77	    pub upstream_l1_por_supported: bool,              // 0x86
    78	    pub upstream_l1_por_mobile_only: bool,            // 0x87
    79	    pub system_has_mux: bool,                         // 0x88
    80	    pub upstream_address_valid: u8,                   // 0x89
    81	    pub fhb_bus_info: BusInfo,                        // 0x8a

exec
/bin/bash -lc "grep -nEi '595|wpr|libos|registry|heap|scrub' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
33:            GspFirmwareChipFamily, GspFwWprMeta, GspRadix3Layout, PageRun,
44:        gsp_boot_args::{log_regions, LibosVersion, LIBOS_INIT_ARGS_BYTES},
45:        gsp_boot_r595::{execute_gsp_boot_r595, R595BootDma},
57:/// Maximum payload bytes buffered in the heap-allocated `GspWorkspace` per RPC call.
62:const GSP_WPR_META_DMA_BYTES: u64 = 0x1000;
68:/// Runs of firmware data at [`GSP_RADIX3_CHUNK_BYTES`]: 80 MiB. 595.99.02's
82:/// R595 boot-path unload: bit 0 HALTED observed, bit 1 processor suspended.
232:/// Heap-allocated workspace keeping kernel stack frames well below 1,024 bytes.
234:    wpr_meta: GspFwWprMeta,
235:    wpr_bytes: [u8; 256],
240:    // Boot payload buffers live on the heap so `boot_gsp_rm`'s frame stays under 1 KiB.
254:    // `gsp_abi=595` boot memory (`boot_gsp_rm_r595`). The `Option`s are set to `None` by
256:    r595_wpr: Option<DmaBuffer>,
257:    r595_queue: Option<DmaBuffer>,
260:    r595_queue_pages: [Option<DmaBuffer>; R595_QUEUE_PAGES],
261:    r595_libos: Option<DmaBuffer>,
262:    r595_rmargs: Option<DmaBuffer>,
263:    r595_state_monitor: Option<DmaBuffer>,
264:    r595_logs: [Option<DmaBuffer>; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS],
265:    r595_libos_page: [u8; LIBOS_INIT_ARGS_BYTES],
266:    r595_rmargs_page: [u8; LIBOS_INIT_ARGS_BYTES],
267:    r595_elem: [u8; ELEMENT_BUF_BYTES],
268:    r595_q: GspRpcQueue,
269:    r595_addrs: R595BootDma,
271:    r595_fmc_image: Option<DmaBuffer>,
272:    r595_fmc_params: Option<DmaBuffer>,
274:    r595_notify: Option<DmaBuffer>,
275:    r595_fsp_pkt: [u8; nv_rs_core::gpu::gsp_fsp::FSP_PACKET_BYTES],
276:    r595_cot: [u8; nv_rs_core::gpu::gsp_fsp::COT_PAYLOAD_BYTES],
277:    r595_fmc_params_page: [u8; nv_rs_core::gpu::gsp_fsp::GSP_FMC_BOOT_PARAMS_BYTES],
278:    // Init-RPC payloads (`GspSystemInfo`, packed registry).
279:    r595_sysinfo: [u8; nv_rs_core::gpu::gsp_sysinfo_595::GSP_SYSTEM_INFO_595_BYTES],
280:    r595_registry: [u8; R595_REGISTRY_BYTES],
281:    r595_registry_len: usize,
283:    r595_guest_info: [u8; nv_rs_core::gpu::gsp_guest_info_595::SET_GUEST_SYSTEM_INFO_595_BYTES],
285:    r595_static_info: nv_rs_core::gpu::gsp_static_info_595::GspStaticInfo595,
290:const R595_QUEUE_PAGES: usize = 129;
292:/// Room for the stock registry table (`gsp_registry_595`, ~1.6 KiB).
293:const R595_REGISTRY_BYTES: usize = 2048;
295:struct HeapWorkspace(NonNull<GspWorkspace>);
297:impl HeapWorkspace {
305:        // arrays, integers, `GspRpcQueue`, `R595BootDma`).
334:        addr_of_mut!((*ws).r595_wpr).write(None);
335:        addr_of_mut!((*ws).r595_queue).write(None);
336:        for i in 0..R595_QUEUE_PAGES {
337:            addr_of_mut!((*ws).r595_queue_pages[i]).write(None);
339:        addr_of_mut!((*ws).r595_libos).write(None);
340:        addr_of_mut!((*ws).r595_rmargs).write(None);
341:        addr_of_mut!((*ws).r595_state_monitor).write(None);
343:            addr_of_mut!((*ws).r595_logs[i]).write(None);
345:        addr_of_mut!((*ws).r595_fmc_image).write(None);
346:        addr_of_mut!((*ws).r595_fmc_params).write(None);
347:        addr_of_mut!((*ws).r595_notify).write(None);
351:impl Drop for HeapWorkspace {
425:/// Allocates the radix3, signature, crash-report and bootloader buffers into the heap
440:    let ucode = if gsp_abi() == GspAbiVersion::R595 {
441:        nv_rs_core::gpu::gsp_ucode::r595_bootloader_for(fw_family)
454:    // The run list lives in the heap workspace: 32 entries on this frame would blow the
603:/// `ENGINE.RESET` toggle and the IMEM/DMEM scrubbers all completed before the caller
854:    /// R595 transport of a live session (null workspace for the R580/R620 page rings).
855:    r595: R595Link,
861:/// What an R595 live session's engine needs to reach its `msgq` transport. The pointers
862:/// address the session's own heap workspace (only its `r595_*` queue fields, disjoint from
865:struct R595Link {
868:    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
872:impl R595Link {
876:        rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
889:            r595: R595Link::NONE,
930:    fn rpc_call_r595<H: SequencerHost>(
938:        let link = &mut self.r595;
943:        // workspace's `r595_*` fields are touched here, which no caller borrows.
948:                &mut (*ws).r595_q,
949:                &mut (*ws).r595_elem,
950:                (*ws).r595_queue.as_ref(),
951:                &(*ws).r595_queue_pages,
958:            len: (R595_QUEUE_PAGES as usize) * 0x1000,
960:        let n = nv_rs_core::gpu::gsp_boot_r595::issue_rpc_and_wait_large_r595(
969:            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send,
970:            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply,
988:        // R595 talks over `msgq` shared memory (`gsp_boot_r595`), not this page ring.
989:        if abi == GspAbiVersion::R595 {
991:            return self.rpc_call_r595(host, function, tx_payload, rx_out, expected_rx_len);
1005:            GspAbiVersion::R580 | GspAbiVersion::R595 => gsp_transport::send_rpc_fragmented(
1022:            GspAbiVersion::R580 | GspAbiVersion::R595 => MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES,
1034:                GspAbiVersion::R580 | GspAbiVersion::R595 => gsp_transport::recv_rpc(
1065:                        // Other async GSP notification events (e.g. POST_EVENT, UCODE_LIBOS_PRINT)
1358:    wpr_dma: Option<DmaBuffer>,
1382:            wpr_dma: None,
1393:    /// R595 live session: `kgspUnloadRm` over `msgq` (no RPC once fatal), FSP clock-boost
1397:    fn teardown_r595(&mut self) {
1398:        let link = self.engine.r595;
1412:                    &mut (*ws).r595_q,
1413:                    &mut (*ws).r595_elem,
1414:                    (*ws).r595_queue.as_ref(),
1415:                    &(*ws).r595_queue_pages,
1422:                len: (R595_QUEUE_PAGES as usize) * 0x1000,
1424:            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
1430:                nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
1436:                unsafe { &mut (*ws).r595_fsp_pkt },
1441:            r595_latch_recovery(self.gpu_id);
1449:            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
1450:        let owned = HeapWorkspace(unsafe { NonNull::new_unchecked(ws) });
1452:        self.engine.r595 = R595Link::NONE;
1453:        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
1454:            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
1460:            park_r595(self.gpu_id, owned, dma, true);
1469:        if self.active && !self.engine.r595.ws.is_null() && !self.pci.is_null() {
1470:            self.teardown_r595();
1544:                if let Some(b) = self.wpr_dma.take() {
1608:        wpr_dma: DmaBuffer,
1611:        mut workspace: HeapWorkspace,
1652:                wpr_dma.release(&mut dma);
1674:        slot.wpr_dma = Some(wpr_dma);
1683:/// R595 boot memory that FSP / GSP-FMC may still address after a failed boot whose stop
1688:struct ParkedR595 {
1692:    /// required, latched in `R595_RECOVERY`); `false` = host cleanup failed after the
1700:const MAX_PARKED_R595: usize = 4;
1701:static mut R595_PARKED: [ParkedR595; MAX_PARKED_R595] = [const {
1702:    ParkedR595 {
1709:}; MAX_PARKED_R595];
1711:/// GPUs that need a reset before another R595 boot (`gpu_id + 1`; 0 = free slot). Kept
1713:/// an overflow refuses every R595 boot.
1714:static R595_RECOVERY: [core::sync::atomic::AtomicU32; 16] =
1716:static R595_RECOVERY_OVERFLOW: core::sync::atomic::AtomicBool =
1718:/// One R595 boot at a time, claimed before the firmware request: serialises the latch
1719:/// check, the boot and `R595_PARKED` across GPUs and entry paths.
1720:static R595_BOOT_BUSY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
1722:struct R595BootClaim;
1724:impl R595BootClaim {
1727:        R595_BOOT_BUSY
1734:impl Drop for R595BootClaim {
1736:        R595_BOOT_BUSY.store(false, core::sync::atomic::Ordering::Release);
1741:fn r595_latch_recovery(gpu_id: u32) {
1744:    if R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key) {
1747:    for s in R595_RECOVERY.iter() {
1752:    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
1755:/// Whether `gpu_id` needs a reset before any new R595 boot.
1756:fn r595_recovery_required(gpu_id: u32) -> bool {
1759:    R595_RECOVERY_OVERFLOW.load(Ordering::Acquire)
1760:        || R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key)
1761:        || r595_cleanup_pending(gpu_id)
1764:/// Whether `gpu_id` still has parked R595 memory (either reason). Callers hold the R595
1766:fn r595_cleanup_pending(gpu_id: u32) -> bool {
1767:    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| p.active && p.gpu_id == gpu_id) }
1770:/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
1771:fn r595_park_slot_free() -> bool {
1772:    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| !p.active) }
1778:fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
1779:    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
1783:        r595_latch_recovery(gpu_id);
2044:/// The R595 shared queue block, reached word by word (`read/write_shared_word`) and entry
2135:/// Register host for the R595 boot: no ring-copy hooks, the queues live in shared memory.
2136:struct R595Host<'a> {
2141:impl RegisterIo for R595Host<'_> {
2150:impl SequencerHost for R595Host<'_> {
2170:/// Releases every buffer the R595 boot allocated, payloads included. Returns `false` if
2172:/// caller must keep the workspace and its DMA context (`retire_r595`).
2174:fn release_r595(ws: &mut GspWorkspace, dma: &mut LinuxDma) -> bool {
2177:    let mut ok = release_slot(&mut ws.r595_queue, dma);
2178:    for slot in ws.r595_queue_pages.iter_mut() {
2181:    ok &= release_slot(&mut ws.r595_libos, dma);
2182:    ok &= release_slot(&mut ws.r595_rmargs, dma);
2183:    ok &= release_slot(&mut ws.r595_state_monitor, dma);
2184:    ok &= release_slot(&mut ws.r595_wpr, dma);
2185:    ok &= release_slot(&mut ws.r595_fmc_image, dma);
2186:    ok &= release_slot(&mut ws.r595_fmc_params, dma);
2187:    ok &= release_slot(&mut ws.r595_notify, dma);
2192:    for slot in ws.r595_logs.iter_mut() {
2201:/// Frees an R595 boot's memory once nothing on the device can address it (COT never sent,
2207:fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
2208:    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
2213:    park_r595(gpu_id, ws, dma, false);
2217:/// Allocates and fills the R595 boot memory (steps 1–2 of `gsp_boot_r595`): queue block,
2218:/// LibOS init arguments, `RMARGS`, log buffers. Leaves the CPU queue state in
2219:/// `ws.r595_q` and the bus addresses in `ws.r595_addrs`.
2221:fn prepare_r595_dma(
2227:    let v = LibosVersion::for_family(fw_family).ok_or(-95)?;
2228:    ws.r595_wpr = Some(DmaBuffer::allocate(dma, GSP_WPR_META_DMA_BYTES)?);
2229:    if layout.total_bytes() != (R595_QUEUE_PAGES as u64) * 0x1000 {
2234:        Ok(b) => ws.r595_queue = Some(b),
2236:            for i in 0..R595_QUEUE_PAGES {
2237:                ws.r595_queue_pages[i] = Some(DmaBuffer::allocate(dma, 0x1000)?);
2241:    ws.r595_libos = Some(DmaBuffer::allocate(dma, LIBOS_INIT_ARGS_BYTES as u64)?);
2242:    ws.r595_rmargs = Some(DmaBuffer::allocate(
2246:    ws.r595_addrs.logs = [0; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
2248:        // Owned by the workspace before anything can fail, so `release_r595` finds it.
2249:        ws.r595_logs[i] = Some(DmaBuffer::allocate(dma, r.size)?);
2250:        let Some(b) = ws.r595_logs[i].as_ref() else {
2257:        ws.r595_addrs.logs[i] = b.mapping.address;
2261:    ws.r595_state_monitor = DmaBuffer::allocate(dma, 0x1000).ok();
2262:    ws.r595_addrs.state_monitor = ws
2263:        .r595_state_monitor
2266:    let (Some(libos), Some(rmargs)) = (ws.r595_libos.as_ref(), ws.r595_rmargs.as_ref()) else {
2269:    let queue = ws.r595_queue.as_ref();
2272:        None => ws.r595_queue_pages[0].as_ref().ok_or(-12)?.mapping.address,
2274:    ws.r595_addrs.queue_block = page0;
2275:    ws.r595_addrs.libos_args = libos.mapping.address;
2276:    ws.r595_addrs.rmargs = rmargs.mapping.address;
2278:        let pages = &ws.r595_queue_pages;
2292:        nv_rs_core::gpu::gsp_boot_r595::prepare_r595_boot_memory_paged(
2295:            &ws.r595_addrs,
2298:            &mut ws.r595_libos_page,
2299:            &mut ws.r595_rmargs_page,
2300:            &mut ws.r595_q,
2307:        dma.write_backing(&libos.backing, 0, &ws.r595_libos_page)
2309:        dma.write_backing(&rmargs.backing, 0, &ws.r595_rmargs_page)
2317:/// Booter Load (TU10x–AD10x) and GH100/GB10x are not implemented for R595.
2318:const R595_GB20X_FSP_BOOT_ENABLED: bool = false;
2320:/// R595 live session (level >= 9) is held back (Codex round 10): the forwarding layer it
2324:const R595_LIVE_SESSION_ENABLED: bool = false;
2327:/// binary itself (`strings nvidia_rs.ko | grep NV_RS_R595_GB20X_GATE=`), not the source.
2329:static R595_GATE_MARKER: [u8; 24] = if R595_GB20X_FSP_BOOT_ENABLED {
2330:    *b"NV_RS_R595_GB20X_GATE=1\0"
2332:    *b"NV_RS_R595_GB20X_GATE=0\0"
2335:/// Whether a real R595 bootstrap exists for `fw_family`. Until then the R595 path
2337:fn r595_bootstrap_available(fw_family: GspFirmwareChipFamily) -> bool {
2338:    R595_GB20X_FSP_BOOT_ENABLED && fw_family == GspFirmwareChipFamily::Gb20x
2378:/// function (`_kgspPrepareSystemInfo`) and the stock registry table
2379:/// (`_kgspPrepareRegistry`, `nv-reg.h` defaults).
2381:fn prepare_r595_payloads(
2386:    use nv_rs_core::gpu::{gsp_registry_595, gsp_sysinfo_595};
2387:    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
2388:    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
2389:    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
2395:    let h = gsp_sysinfo_595::HostPciInfo {
2417:    let mut info = gsp_sysinfo_595::GspSystemInfo595::for_host(&h);
2419:    info.encode(&mut ws.r595_sysinfo).ok_or(-22)?;
2420:    ws.r595_registry_len = gsp_registry_595::encode_stock_registry_595(
2421:        &gsp_registry_595::NV_PARMS_595_DEFAULTS,
2422:        &mut ws.r595_registry,
2447:/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
2448:/// `r595_failure_snapshot` order.
2449:const NOTE_R595_FAILURE: u32 = 0x4753_0030;
2453:fn note_r595_failure(
2455:    host: &mut R595Host<'_>,
2456:    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
2467:        nv_rs_bringup_note(pci, NOTE_R595_FAILURE, step as u32);
2468:        nv_rs_bringup_note(pci, NOTE_R595_FAILURE + 1, status.0);
2472:    let base = NOTE_R595_FAILURE + nv_rs_core::gpu::gsp_boot_r595::R595_SNAPSHOT_WORDS as u32;
2476:    // `gsp_boot_r595::diag`: host-service requests, the first OS_ERROR_LOG with its text,
2479:        unsafe { nv_rs_bringup_note(pci, NOTE_R595_BOOT_EVENTS + i as u32, *v) };
2482:    let words = nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(
2491:        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
2495:const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
2499:/// page. No sysmem FRTS: `PF_KERNEL_ONLY` disables it. The params page points pointing at the WPR meta
2500:/// (cached sysmem → coherent target) and the LibOS init args (uncached → non-coherent),
2503:fn prepare_r595_fsp_dma(
2509:    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
2511:    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
2512:    ws.r595_fmc_params = Some(DmaBuffer::allocate(dma, 0x1000)?);
2513:    let img = ws.r595_fmc_image.as_ref().ok_or(-12)?;
2516:    let wpr = ws.r595_wpr.as_ref().ok_or(-12)?.mapping.address;
2517:    let libos = ws.r595_libos.as_ref().ok_or(-12)?.mapping.address;
2520:        wpr_meta_target: GspDmaTarget::CoherentSystem,
2521:        wpr_meta_size: 256, // sizeof(GspFwWprMeta)
2522:        wpr_meta_offset: wpr,
2523:        libos_args_target: GspDmaTarget::NoncoherentSystem,
2524:        libos_args_offset: libos,
2526:    .encode(&mut ws.r595_fmc_params_page);
2527:    let params = ws.r595_fmc_params.as_ref().ok_or(-12)?;
2528:    unsafe { dma.write_backing(&params.backing, 0, &ws.r595_fmc_params_page) }.map_err(|e| e.0)?;
2533:/// `gsp_abi=595` boot (`nv_rs_core::gpu::gsp_boot_r595`). Refused with `-EOPNOTSUPP`
2535:/// ([`r595_bootstrap_available`]). A boot that reaches `GSP_INIT_DONE` is torn down again
2536:/// because R595 has no live RPC session yet (level >= 9 then reports `-EOPNOTSUPP`). If
2540:fn boot_gsp_rm_r595(
2548:    let mut phase = R595Phase::Admission;
2549:    let r = boot_gsp_rm_r595_phased(lease, boot_id, fw_family, family, loaded, level, &mut phase);
2552:    note_r595_exit(lease.pci_token(), phase as u32, r);
2556:/// `NOTE_R595_EXIT`: 0 on success, else `phase << 16 | -errno`. Phase 0 is the R595 entry
2557:/// before `boot_gsp_rm_r595` (bootstrap availability, boot claim, recovery latch,
2559:fn note_r595_exit(pci: *mut c_void, phase: u32, r: Result<(), i32>) {
2564:    unsafe { nv_rs_bringup_note(pci, NOTE_R595_EXIT, v) };
2567:/// Where a `gsp_abi=595` boot was when it returned (`NOTE_R595_EXIT` bits 16..).
2570:enum R595Phase {
2573:    /// Workspace/DMA allocation and staging (`prepare_r595_*`).
2579:    /// Clock boost, WPR2, FB size, FSP/COT, INIT_DONE, post-init RPCs and unload.
2585:const NOTE_R595_EXIT: u32 = 0x4753_0007;
2588:fn boot_gsp_rm_r595_phased(
2595:    phase: &mut R595Phase,
2602:    if !r595_bootstrap_available(fw_family) {
2608:    if r595_recovery_required(gpu_id) {
2614:    if !r595_park_slot_free() {
2619:    if level >= 9 && R595_LIVE_SESSION_ENABLED {
2626:    *phase = R595Phase::Prepare;
2627:    let mut ws = HeapWorkspace::allocate()?;
2630:        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
2631:        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
2632:        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
2634:        let _ = retire_r595(gpu_id, pci, ws, dma);
2638:    *phase = R595Phase::PreBootChecks;
2639:    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
2645:        let mut probe = R595Host {
2655:                r595_latch_recovery(gpu_id);
2659:        // A live WPR2 means an earlier GSP may still run and DMA: refuse before bus
2661:        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe).map_err(status_errno)
2664:        let _ = retire_r595(gpu_id, pci, ws, dma);
2669:    *phase = R595Phase::BusMaster;
2671:        let _ = retire_r595(gpu_id, pci, ws, dma);
2677:    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
2680:    *phase = R595Phase::Boot;
2684:            let mut probe = R595Host {
2695:            let o = nv_rs_core::gpu::gsp_sysinfo_595::SYS_TIMER_OFFSET_NS_OFFSET;
2697:                st.r595_sysinfo[o + i] = *b;
2702:                &mut st.r595_fsp_pkt,
2705:            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
2707:            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
2708:            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
2711:        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
2712:            // An unreadable FB-size register must not size the WPR heap.
2714:                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
2721:        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
2725:            wpr_meta_dma: wpr.mapping.address,
2736:        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
2739:            .wpr_meta
2740:            .write_le_bytes(&mut state.wpr_bytes)
2742:        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
2743:        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
2747:            buf: state.r595_queue.as_ref(),
2748:            pages: &state.r595_queue_pages,
2751:        let mut host = R595Host {
2755:        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
2756:            system_info: &state.r595_sysinfo,
2757:            registry: &state.r595_registry[..state.r595_registry_len],
2760:            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
2764:            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
2772:            pkt: &mut state.r595_fsp_pkt,
2773:            cot: &mut state.r595_cot,
2779:        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
2780:        let ran = nv_rs_core::gpu::gsp_boot_r595::execute_gsp_boot_r595_traced(
2784:            &mut state.r595_q,
2787:            &mut state.r595_elem,
2788:            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
2794:            note_r595_failure(
2799:                &state.r595_elem,
2800:                &state.r595_q,
2813:                r595_latch_recovery(gpu_id);
2816:        if ran == Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED) {
2817:            r595_latch_recovery(gpu_id);
2822:            r595_latch_recovery(gpu_id);
2827:        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
2833:        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
2834:        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
2835:        let post_init = nv_rs_core::gpu::gsp_guest_info_595::set_guest_system_info_r595(
2837:            &mut state.r595_q,
2839:            &mut state.r595_elem,
2841:            &mut state.r595_guest_info,
2847:            nv_rs_core::gpu::gsp_static_info_595::get_gsp_static_info_r595(
2849:                &mut state.r595_q,
2851:                &mut state.r595_elem,
2855:                &mut state.r595_static_info,
2858:        let info = &state.r595_static_info;
2867:        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
2872:        // No live R595 session yet: unload right away (`kgspUnloadRm` →
2875:        let unloaded = nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
2877:            &mut state.r595_q,
2879:            &mut state.r595_elem,
2881:            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
2886:        let reset = Err(nv_rs_core::gpu::gsp_boot_r595::NV_ERR_RESET_REQUIRED);
2888:            r595_latch_recovery(gpu_id);
2918:    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
2923:        install_r595_session(gpu_id, pci, family, ws, dma, rpc, clock_boost);
2927:        *phase = R595Phase::Teardown;
2930:    // after the unload or after any failure (WPR2, FB size, WPR preparation, COT, boot);
2934:            let mut host = R595Host {
2940:                &mut ws.as_mut().r595_fsp_pkt,
2955:    let decision = nv_rs_core::gpu::gsp_boot_r595::r595_teardown(
2961:    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
2968:            park_r595(gpu_id, ws, dma, true);
2973:        if !retire_r595(gpu_id, pci, ws, dma) {
2984:        park_r595(gpu_id, ws, dma, true);
2989:        // Without a live R595 session the boot was torn down again.
2990:        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
2995:/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
2997:/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
2998:/// at boot entry under the R595 boot claim.
3000:fn install_r595_session(
3004:    ws: HeapWorkspace,
3006:    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
3012:        park_r595(gpu_id, ws, dma, true);
3026:    slot.engine.r595 = R595Link {
3038:///    and builds architecture-exact 256-byte `GspFwWprMeta`.
3039:/// 4. Allocates DMA-coherent WPR2 metadata and `cmdq`/`msgq` page rings.
3072:    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
3074:    if gsp_abi() == GspAbiVersion::R595
3075:        && !r595_bootstrap_available(fw_family)
3077:        note_r595_exit(pci, 0, Err(-95));
3080:    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
3082:    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
3083:        let Some(claim) = R595BootClaim::take() else {
3084:            note_r595_exit(pci, 0, Err(-16));
3087:        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
3088:            note_r595_exit(pci, 0, Err(-16));
3104:            if gsp_abi() == GspAbiVersion::R595 {
3105:                note_r595_exit(pci, 0, Err(err));
3111:    if gsp_abi() == GspAbiVersion::R595 {
3112:        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
3115:    let mut ws = HeapWorkspace::allocate()?;
3117:    let wpr_dma = DmaBuffer::allocate(&mut dma, GSP_WPR_META_DMA_BYTES)?;
3121:            wpr_dma.release(&mut dma);
3130:            wpr_dma.release(&mut dma);
3138:    // owned by the heap workspace, which also keeps this frame small.
3142:        wpr_dma.release(&mut dma);
3189:            wpr_meta_dma: wpr_dma.mapping.address,
3203:        let plan = gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, gsp_abi())
3206:            .wpr_meta
3207:            .write_le_bytes(&mut state.wpr_bytes)
3210:            dma.write_backing(&wpr_dma.backing, 0, &state.wpr_bytes)
3213:        dma.flush_backing(&wpr_dma.backing).map_err(|e| e.0)?;
3250:                wpr_dma,
3257:            // Push Dynamic BAR1 P2P + unprivileged profiling + optional ECC disable registry table.
3265:                    let reg_cfg = nv_rs_core::gpu::gsp_rpc::GspUnlockRegistryConfig {
3271:                    if let Ok(reg_len) = nv_rs_core::gpu::gsp_rpc::pack_unlock_registry(
3297:                            func::SET_REGISTRY,
3331:                wpr_dma.release(&mut dma);

exec
/bin/bash -lc 'tail -130 reports/blackwell-gb202-r595-attempt-serial.log | cat -n; wc -l reports/blackwell-gb202-r595-attempt-serial.log' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	[    4.402629] nvidia_rs 0000:00:03.0: bringup note 47530030 00000006
     2	[    4.402632] nvidia_rs 0000:00:03.0: bringup note 47530031 00000040
     3	[    4.402633] nvidia_rs 0000:00:03.0: bringup note 47530049 00000015
     4	[    4.402634] nvidia_rs 0000:00:03.0: bringup note 4753004a 00000001
     5	[    4.402634] nvidia_rs 0000:00:03.0: bringup note 4753004b 00000014
     6	[    4.402634] nvidia_rs 0000:00:03.0: bringup note 4753004c 00000000
     7	[    4.402635] nvidia_rs 0000:00:03.0: bringup note 47530050 00000000
     8	[    4.402635] nvidia_rs 0000:00:03.0: bringup note 47530051 00000000
     9	[    4.402636] nvidia_rs 0000:00:03.0: bringup note 47530052 00000000
    10	[    4.402636] nvidia_rs 0000:00:03.0: bringup note 47530053 00000000
    11	[    4.402636] nvidia_rs 0000:00:03.0: bringup note 47530054 00000000
    12	[    4.402644] nvidia_rs 0000:00:03.0: bringup note 47530055 00000000
    13	[    4.402645] nvidia_rs 0000:00:03.0: bringup note 47530056 00000000
    14	[    4.402645] nvidia_rs 0000:00:03.0: bringup note 47530057 00000000
    15	[    4.402645] nvidia_rs 0000:00:03.0: bringup note 47530058 00000000
    16	[    4.402646] nvidia_rs 0000:00:03.0: bringup note 47530059 00000000
    17	[    4.402646] nvidia_rs 0000:00:03.0: bringup note 4753005a 00000000
    18	[    4.402647] nvidia_rs 0000:00:03.0: bringup note 4753005b 00000000
    19	[    4.402647] nvidia_rs 0000:00:03.0: bringup note 4753005c 00000000
    20	[    4.402647] nvidia_rs 0000:00:03.0: bringup note 4753005d 00000000
    21	[    4.402648] nvidia_rs 0000:00:03.0: bringup note 4753005e 00000000
    22	[    4.402649] nvidia_rs 0000:00:03.0: bringup note 4753005f 00000000
    23	[    4.402650] nvidia_rs 0000:00:03.0: bringup note 47530060 00000000
    24	[    4.402650] nvidia_rs 0000:00:03.0: bringup note 47530061 00000000
    25	[    4.402651] nvidia_rs 0000:00:03.0: bringup note 47530062 00000000
    26	[    4.402651] nvidia_rs 0000:00:03.0: bringup note 47530063 00000000
    27	[    4.402651] nvidia_rs 0000:00:03.0: bringup note 47530064 00000000
    28	[    4.402652] nvidia_rs 0000:00:03.0: bringup note 47530065 00000000
    29	[    4.402652] nvidia_rs 0000:00:03.0: bringup note 47530066 00000000
    30	[    4.402652] nvidia_rs 0000:00:03.0: bringup note 47530067 00000000
    31	[    4.402653] nvidia_rs 0000:00:03.0: bringup note 47530068 00000000
    32	[    4.402653] nvidia_rs 0000:00:03.0: bringup note 47530069 00000000
    33	[    4.402653] nvidia_rs 0000:00:03.0: bringup note 4753006a 00000000
    34	[    4.402654] nvidia_rs 0000:00:03.0: bringup note 4753006b 00000000
    35	[    4.402654] nvidia_rs 0000:00:03.0: bringup note 4753006c 00000000
    36	[    4.402655] nvidia_rs 0000:00:03.0: bringup note 4753006d 00000000
    37	[    4.402655] nvidia_rs 0000:00:03.0: bringup note 4753006e 00000000
    38	[    4.402655] nvidia_rs 0000:00:03.0: bringup note 4753006f 00000000
    39	[    4.402656] nvidia_rs 0000:00:03.0: bringup note 47530070 00000000
    40	[    4.402656] nvidia_rs 0000:00:03.0: bringup note 47530071 00000000
    41	[    4.402656] nvidia_rs 0000:00:03.0: bringup note 47530072 00000000
    42	[    4.402657] nvidia_rs 0000:00:03.0: bringup note 47530073 00000000
    43	[    4.402657] nvidia_rs 0000:00:03.0: bringup note 47530074 00000000
    44	[    4.402657] nvidia_rs 0000:00:03.0: bringup note 47530075 00000000
    45	[    4.402658] nvidia_rs 0000:00:03.0: bringup note 47530076 00000000
    46	[    4.402658] nvidia_rs 0000:00:03.0: bringup note 47530077 00000000
    47	[    4.402663] nvidia_rs 0000:00:03.0: bringup note 47530032 00000000
    48	[    4.402664] nvidia_rs 0000:00:03.0: bringup note 47530033 00000000
    49	[    4.402664] nvidia_rs 0000:00:03.0: bringup note 47530034 00000180
    50	[    4.402665] nvidia_rs 0000:00:03.0: bringup note 47530035 818787f7
    51	[    4.402665] nvidia_rs 0000:00:03.0: bringup note 47530036 00000000
    52	[    4.402666] nvidia_rs 0000:00:03.0: bringup note 47530037 000000ff
    53	[    4.402666] nvidia_rs 0000:00:03.0: bringup note 47530038 00000005
    54	[    4.402667] nvidia_rs 0000:00:03.0: bringup note 47530039 00000001
    55	[    4.402667] nvidia_rs 0000:00:03.0: bringup note 4753003a 03000000
    56	[    4.402669] nvidia_rs 0000:00:03.0: bringup note 4753003b 00000021
    57	[    4.402669] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
    58	[    4.402670] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
    59	[    4.402670] nvidia_rs 0000:00:03.0: bringup note 4753003e 00000000
    60	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
    61	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 47530040 00000006
    62	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 47530041 00000002
    63	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530042 00000000
    64	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530043 00000006
    65	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530044 0000100[    4.402646] nvidia_rs 0000:00:03.0: bringup note 47530059 00000000
    66	[    4.402646] nvidia_rs 0000:00:03.0: bringup note 4753005a 00000000
    67	[    4.402647] nvidia_rs 0000:00:03.0: bringup note 4753005b 00000000
    68	[    4.402647] nvidia_rs 0000:00:03.0: bringup note 4753005c 00000000
    69	[    4.402647] nvidia_rs 0000:00:03.0: bringup note 4753005d 00000000
    70	[    4.402648] nvidia_rs 0000:00:03.0: bringup note 4753005e 00000000
    71	[    4.402649] nvidia_rs 0000:00:03.0: bringup note 4753005f 00000000
    72	[    4.402650] nvidia_rs 0000:00:03.0: bringup note 47530060 00000000
    73	[    4.402650] nvidia_rs 0000:00:03.0: bringup note 47530061 00000000
    74	[    4.402651] nvidia_rs 0000:00:03.0: bringup note 47530062 00000000
    75	[    4.402651] nvidia_rs 0000:00:03.0: bringup note 47530063 00000000
    76	[    4.402651] nvidia_rs 0000:00:03.0: bringup note 47530064 00000000
    77	[    4.402652] nvidia_rs 0000:00:03.0: bringup note 47530065 00000000
    78	[    4.402652] nvidia_rs 0000:00:03.0: bringup note 47530066 00000000
    79	[    4.402652] nvidia_rs 0000:00:03.0: bringup note 47530067 00000000
    80	[    4.402653] nvidia_rs 0000:00:03.0: bringup note 47530068 00000000
    81	[    4.402653] nvidia_rs 0000:00:03.0: bringup note 47530069 00000000
    82	[    4.402653] nvidia_rs 0000:00:03.0: bringup note 4753006a 00000000
    83	[    4.402654] nvidia_rs 0000:00:03.0: bringup note 4753006b 00000000
    84	[    4.402654] nvidia_rs 0000:00:03.0: bringup note 4753006c 00000000
    85	[    4.402655] nvidia_rs 0000:00:03.0: bringup note 4753006d 00000000
    86	[    4.402655] nvidia_rs 0000:00:03.0: bringup note 4753006e 00000000
    87	[    4.402655] nvidia_rs 0000:00:03.0: bringup note 4753006f 00000000
    88	[    4.402656] nvidia_rs 0000:00:03.0: bringup note 47530070 00000000
    89	[    4.402656] nvidia_rs 0000:00:03.0: bringup note 47530071 00000000
    90	[    4.402656] nvidia_rs 0000:00:03.0: bringup note 47530072 00000000
    91	[    4.402657] nvidia_rs 0000:00:03.0: bringup note 47530073 00000000
    92	[    4.402657] nvidia_rs 0000:00:03.0: bringup note 47530074 00000000
    93	[    4.402657] nvidia_rs 0000:00:03.0: bringup note 47530075 00000000
    94	[    4.402658] nvidia_rs 0000:00:03.0: bringup note 47530076 00000000
    95	[    4.402658] nvidia_rs 0000:00:03.0: bringup note 47530077 00000000
    96	[    4.402663] nvidia_rs 0000:00:03.0: bringup note 47530032 00000000
    97	[    4.402664] nvidia_rs 0000:00:03.0: bringup note 47530033 00000000
    98	[    4.402664] nvidia_rs 0000:00:03.0: bringup note 47530034 00000180
    99	[    4.402665] nvidia_rs 0000:00:03.0: bringup note 47530035 818787f7
   100	[    4.402665] nvidia_rs 0000:00:03.0: bringup note 47530036 00000000
   101	[    4.402666] nvidia_rs 0000:00:03.0: bringup note 47530037 000000ff
   102	[    4.402666] nvidia_rs 0000:00:03.0: bringup note 47530038 00000005
   103	[    4.402667] nvidia_rs 0000:00:03.0: bringup note 47530039 00000001
   104	[    4.402667] nvidia_rs 0000:00:03.0: bringup note 4753003a 03000000
   105	[    4.402669] nvidia_rs 0000:00:03.0: bringup note 4753003b 00000021
   106	[    4.402669] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
   107	[    4.402670] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
   108	[    4.402670] nvidia_rs 0000:00:03.0: bringup note 4753003e 00000000
   109	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
   110	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 47530040 00000006
   111	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 47530041 00000002
   112	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530042 00000000
   113	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530043 00000006
   114	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530044 0000100c
   115	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530045 0000100c
   116	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530046 0000100c
   117	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530047 00001001
   118	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530048 00000000
   119	[    4.403149] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
   120	[    4.403151] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
   121	[    4.429306] ACPI: PM: Preparing to enter system sleep state S5
   122	c
   123	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530045 0000100c
   124	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530046 0000100c
   125	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530047 00001001
   126	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530048 00000000
   127	[    4.403149] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
   128	[    4.403151] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005
   129	GB202_R595_ATTEMPT_FAIL
   130	[    4.448453] reboot: Power down
599 reports/blackwell-gb202-r595-attempt-serial.log

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02; f=src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c; grep -nE '_kgspPrepareSystemInfo|kgspWaitForRmInitDone|kgspSendInitRpcs|kgspSetupLibosInitArgs|kgspPopulateGspRmInitArgs|pWprMeta->|_kgspCalculateFwHeapSize' \""'$f"; nl -ba src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c | sed -n '"'445,615p'; grep -Rnl 'RmPackageRegistry\\|kgspPopulateWprMeta_GB\\|clSyncWithGsp_IMPL' src/nvidia/src | head -40" in /mnt/6tb/nvdriver
 succeeded in 0ms:
4364:    NvU64 neededSize = pKernelGsp->pWprMeta->fbSize - pKernelGsp->pWprMeta->gspFwRsvdStart;
4386:_kgspPrepareSystemInfo
4599:kgspSendInitRpcs_IMPL
4639:    pWprMeta->nonWprHeapOffset   = pGSCI->fwWprLayoutOffset.nonWprHeapOffset;
4640:    pWprMeta->frtsOffset         = pGSCI->fwWprLayoutOffset.frtsOffset;
4749:            pKernelGsp->pWprMeta->flags |= GSP_FW_FLAGS_SCAN_RECOVERY_MARGIN;
4966:    kgspSetupLibosInitArgs(pGpu, pKernelGsp);
4969:    kgspPopulateGspRmInitArgs(pGpu, pKernelGsp, NULL);
4975:    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, _kgspPrepareSystemInfo(pGpu, pKernelGsp), done);
5331:kgspPopulateGspRmInitArgs_IMPL
6015:kgspSetupLibosInitArgs_IMPL
6088:kgspWaitForRmInitDone_IMPL
6242:_kgspCalculateFwHeapSize
6374:    return _kgspCalculateFwHeapSize(pGpu, pKernelGsp, maxScrubbedHeapSizeMB);
6389:        // This needs to be called after pWprMeta->sizeOfRadix3Elf has been initialized,
6392:        NV_ASSERT(pWprMeta->sizeOfRadix3Elf > 0);
6398:        if (pWprMeta->gspFwWprEnd > pWprMeta->nonWprHeapOffset)
6401:            wprEndMargin = pWprMeta->gspFwWprEnd - pWprMeta->nonWprHeapOffset;
6412:            wprEndMargin += pWprMeta->sizeOfRadix3Elf;
6426:        pWprMeta->flags |= GSP_FW_FLAGS_RECOVERY_MARGIN_PRESENT;
6431:    pWprMeta->flags &= ~GSP_FW_FLAGS_RECOVERY_MARGIN_PRESENT;
   445	
   446	    portMemFree(pMQCollection);
   447	    *ppMQCollection = NULL;
   448	}
   449	
   450	/*!
   451	 * GspMsgQueueSendCommand
   452	 *
   453	 * Move a command record from our staging area to the command queue.
   454	 *
   455	 * Returns
   456	 *  NV_OK                       - Record sucessfully sent.
   457	 *  NV_ERR_INVALID_PARAM_STRUCT - Bad record length.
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
   534	    {
   535	        NvU32 timeoutFlags = 0;
   536	
   537	        if (pMQI->txBufferFull)
   538	            timeoutFlags |= GPU_TIMEOUT_FLAGS_BYPASS_JOURNAL_LOG;
   539	
   540	        // Set a timeout of 1 sec
   541	        gpuSetTimeout(pGpu, 1000000, &timeout, timeoutFlags);
   542	
   543	        // Wait for space to put the next element.
   544	        while (NV_TRUE)
   545	        {
   546	            // Must get the buffers one at a time, since they could wrap.
   547	            pNextElement = (NvU8 *)msgqTxGetWriteBuffer(pMQI->hQueue, i);
   548	
   549	            if (pNextElement != NULL)
   550	                break;
   551	
   552	            if (gpuCheckTimeout(pGpu, &timeout) != NV_OK)
   553	                break;
   554	
   555	            portAtomicMemoryFenceFull();
   556	
   557	            osSpinLoop();
   558	        }
   559	
   560	        if (pNextElement == NULL)
   561	        {
   562	            pMQI->txBufferFull++;
   563	            NV_PRINTF_COND(pMQI->txBufferFull == 1, LEVEL_ERROR, LEVEL_INFO,
   564	                           "buffer is full (waiting for %d free elements, got %d)\n",
   565	                           pCQE->elemCount, i);
   566	            nvStatus = NV_ERR_BUSY_RETRY;
   567	            goto done;
   568	        }
   569	        else
   570	        {
   571	            pMQI->txBufferFull = 0;
   572	        }
   573	
   574	        portMemCopy(pNextElement, pMQI->queueElementSizeMin,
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
src/nvidia/src/kernel/platform/chipset/chipset.c
src/nvidia/src/kernel/gpu/gsp/arch/blackwell/kernel_gsp_gb10b.c

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '4382,4632p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
  4382	 *
  4383	 * @return NV_OK if successful
  4384	 */
  4385	static NV_STATUS
  4386	_kgspPrepareSystemInfo
  4387	(
  4388	    OBJGPU                *pGpu,
  4389	    KernelGsp             *pKernelGsp
  4390	)
  4391	{
  4392	    NV_STATUS status;
  4393	
  4394	    NV_ASSERT_OR_RETURN(rmapiLockIsOwner(), NV_ERR_INVALID_LOCK_STATE);
  4395	
  4396	    OBJSYS *pSys = SYS_GET_INSTANCE();
  4397	    OBJHYPERVISOR *pHypervisor = SYS_GET_HYPERVISOR(pSys);
  4398	    GspSystemInfo *rpcInfo = portMemAllocPaged(sizeof(GspSystemInfo));
  4399	
  4400	    if (rpcInfo == NULL)
  4401	        return NV_ERR_NO_MEMORY;
  4402	
  4403	    portMemSet(rpcInfo, 0, sizeof(GspSystemInfo));
  4404	
  4405	    rpcInfo->gpuPhysAddr           = pGpu->busInfo.gpuPhysAddr;
  4406	    rpcInfo->gpuPhysFbAddr         = pGpu->busInfo.gpuPhysFbAddr;
  4407	    rpcInfo->gpuPhysInstAddr       = pGpu->busInfo.gpuPhysInstAddr;
  4408	    rpcInfo->gpuPhysIoAddr         = pGpu->busInfo.gpuPhysIoAddr;
  4409	    rpcInfo->nvDomainBusDeviceFunc = pGpu->busInfo.nvDomainBusDeviceFunc;
  4410	    rpcInfo->oorArch               = (NvU8)pGpu->busInfo.oorArch;
  4411	
  4412	    // Cache GPU SSID info
  4413	    rpcInfo->PCIDeviceID           = pGpu->idInfo.PCIDeviceID;
  4414	    rpcInfo->PCISubDeviceID        = pGpu->idInfo.PCISubDeviceID;
  4415	    rpcInfo->PCIRevisionID         = pGpu->idInfo.PCIRevisionID;
  4416	
  4417	    KernelBif *pKernelBif = GPU_GET_KERNEL_BIF(pGpu);
  4418	    if (pKernelBif != NULL)
  4419	    {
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
  4475	    if (pCl != NULL)
  4476	    {
  4477	        clSyncWithGsp(pCl, rpcInfo);
  4478	    }
  4479	
  4480	    rpcInfo->hostPageSize = osGetPageSize();
  4481	
  4482	    // Fill in the cached ACPI method data
  4483	    rpcInfo->acpiMethodData = pGpu->acpiMethodData;
  4484	    rpcInfo->bSystemHasMux = pGpu->bSystemHasMux;
  4485	
  4486	    // Fill in ASPM related GPU flags
  4487	    rpcInfo->bGpuBehindBridge         = pGpu->getProperty(pGpu, PDB_PROP_GPU_BEHIND_BRIDGE);
  4488	    rpcInfo->bUpstreamL0sUnsupported  = pGpu->getProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L0S_UNSUPPORTED);
  4489	    rpcInfo->bUpstreamL1Unsupported   = pGpu->getProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_UNSUPPORTED);
  4490	    rpcInfo->bUpstreamL1PorSupported  = pGpu->getProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_POR_SUPPORTED);
  4491	    rpcInfo->bUpstreamL1PorMobileOnly = pGpu->getProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_POR_MOBILE_ONLY);
  4492	    rpcInfo->upstreamAddressValid     = pGpu->gpuClData.upstreamPort.addr.valid;
  4493	
  4494	    rpcInfo->hypervisorType           = hypervisorGetHypervisorType(pHypervisor);
  4495	    rpcInfo->virtualConfigBits        = pGpu->virtualConfigBits;
  4496	    rpcInfo->bIsPassthru              = pGpu->bIsPassthru;
  4497	
  4498	    // Fill in VF related GPU flags
  4499	    rpcInfo->gspVFInfo.totalVFs           = pGpu->sriovState.totalVFs;
  4500	    rpcInfo->gspVFInfo.firstVFOffset      = pGpu->sriovState.firstVFOffset;
  4501	    rpcInfo->gspVFInfo.FirstVFBar0Address = pGpu->sriovState.firstVFBarAddress[0];
  4502	    rpcInfo->gspVFInfo.FirstVFBar1Address = pGpu->sriovState.firstVFBarAddress[1];
  4503	    rpcInfo->gspVFInfo.FirstVFBar2Address = pGpu->sriovState.firstVFBarAddress[2];
  4504	    rpcInfo->gspVFInfo.b64bitBar0         = pGpu->sriovState.b64bitVFBar0;
  4505	    rpcInfo->gspVFInfo.b64bitBar1         = pGpu->sriovState.b64bitVFBar1;
  4506	    rpcInfo->gspVFInfo.b64bitBar2         = pGpu->sriovState.b64bitVFBar2;
  4507	
  4508	    OBJTMR *pTmr = GPU_GET_TIMER(pGpu);
  4509	    rpcInfo->sysTimerOffsetNs = pTmr->sysTimerOffsetNs;
  4510	
  4511	    rpcInfo->bIsPrimary = pGpu->getProperty(pGpu, PDB_PROP_GPU_PRIMARY_DEVICE);
  4512	
  4513	    rpcInfo->bIsUnixHdmiFrlComplianceEnabled =
  4514	        pGpu->getProperty(pGpu, PDB_PROP_GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED);
  4515	
  4516	    rpcInfo->bS0ixSupport = pSys->getProperty(pSys, PDB_PROP_SYS_SUPPORTS_S0IX);
  4517	#if defined(NV_UNIX) && !RMCFG_FEATURE_MODS_FEATURES
  4518	    rpcInfo->isGridBuild = os_is_grid_supported();
  4519	#endif
  4520	    rpcInfo->gridBuildCsp = osGetGridCspSupport();
  4521	    rpcInfo->bPreserveVideoMemoryAllocations = GPU_GET_KERNEL_MEMORY_SYSTEM(pGpu)->bPreserveComptagBackingStoreOnSuspend;
  4522	
  4523	    // Indicate whether the driver supports NV2080_NOTIFIERS_UCODE_RESET event.
  4524	    rpcInfo->bTdrEventSupported = pGpu->getProperty(pGpu, PDB_PROP_GPU_SUPPORTS_TDR_EVENT);
  4525	
  4526	    KernelDisplay *pKernelDisplay = GPU_GET_KERNEL_DISPLAY(pGpu);
  4527	    if (pKernelDisplay != NULL)
  4528	    {
  4529	        rpcInfo->bFeatureStretchVblankCapable = pKernelDisplay->getProperty(pKernelDisplay, PDB_PROP_KDISP_FEATURE_STRETCH_VBLANK_CAPABLE);
  4530	        rpcInfo->bWindowChannelAlwaysMapped = pKernelDisplay->getProperty(pKernelDisplay, PDB_PROP_KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED);
  4531	    }
  4532	
  4533	    KernelFsp *pKernelFsp = GPU_GET_KERNEL_FSP(pGpu);
  4534	    if (pKernelFsp != NULL)
  4535	    {
  4536	        rpcInfo->bClockBoostSupported = pKernelFsp->bClockBoostSupported;
  4537	    }
  4538	
  4539	    if (RMCFG_FEATURE_PLATFORM_WINDOWS)
  4540	    {
  4541	        rpcInfo->bGspNocatEnabled = NV_TRUE;
  4542	    }
  4543	
  4544	    pKernelGsp->pSystemInfo = rpcInfo;
  4545	
  4546	    return NV_OK;
  4547	}
  4548	
  4549	/*!
  4550	 * Prepare data for the init RPC SetRegistry
  4551	 *
  4552	 * @param[in] pGpu        GPU object pointer
  4553	 * @param[in] pKernelGsp  KernelGsp object pointer
  4554	 *
  4555	 * @return NV_OK if successful
  4556	 */
  4557	static NV_STATUS
  4558	_kgspPrepareRegistry
  4559	(
  4560	    OBJGPU                *pGpu,
  4561	    KernelGsp             *pKernelGsp
  4562	)
  4563	{
  4564	    NV_STATUS status = NV_ERR_NOT_SUPPORTED;
  4565	
  4566	    NV_ASSERT_OR_RETURN(rmapiLockIsOwner(), NV_ERR_INVALID_LOCK_STATE);
  4567	
  4568	    // Compute size of registry table
  4569	    status = osPackageRegistry(pGpu, NULL, &pKernelGsp->regTableSize);
  4570	    if (status != NV_OK)
  4571	        return status;
  4572	
  4573	    pKernelGsp->pRegTable = portMemAllocPaged(pKernelGsp->regTableSize);
  4574	    if (pKernelGsp->pRegTable == NULL)
  4575	        return NV_ERR_NO_MEMORY;
  4576	
  4577	    status = osPackageRegistry(pGpu, pKernelGsp->pRegTable, &pKernelGsp->regTableSize);
  4578	    if (status != NV_OK)
  4579	    {
  4580	        portMemFree(pKernelGsp->pRegTable);
  4581	        pKernelGsp->pRegTable = NULL;
  4582	        return status;
  4583	    }
  4584	
  4585	    return status;
  4586	}
  4587	
  4588	/*!
  4589	 * Send init RPCs necessary for GSP-RM early boot before OBJGPU is created.
  4590	 * GSP-RM will keep polling until these messages are sent.
  4591	 *
  4592	 * @param[in] pGpu        GPU object pointer
  4593	 * @param[in] pKernelGsp  KernelGsp object pointer
  4594	 *
  4595	 * @return NV_OK if RPCs queued successfully.
  4596	 *         Appropriate NV_ERR_xxx value otherwise.
  4597	 */
  4598	NV_STATUS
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

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '4721,4778p;5325,5388p;6015,6145p;6242,6376p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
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
  5325	#endif
  5326	
  5327	/*!
  5328	 * Populate GSP-RM init arguments.
  5329	 */
  5330	void
  5331	kgspPopulateGspRmInitArgs_IMPL
  5332	(
  5333	    OBJGPU    *pGpu,
  5334	    KernelGsp *pKernelGsp,
  5335	    GSP_SR_INIT_ARGUMENTS *pGspInitArgs
  5336	)
  5337	{
  5338	    GSP_ARGUMENTS_CACHED *pGspArgs = pKernelGsp->pGspArgumentsCached;
  5339	    MESSAGE_QUEUE_INIT_ARGUMENTS *pMQInitArgs = &pGspArgs->messageQueueInitArguments;
  5340	    MESSAGE_QUEUE_COLLECTION *pMQCollection = pKernelGsp->pMQCollection;
  5341	    MESSAGE_QUEUE_INFO *pMQInfo = &pMQCollection->rpcQueues[RPC_TASK_RM_QUEUE_IDX];
  5342	    GSP_SR_INIT_ARGUMENTS *pSrInitArgs = &pGspArgs->srInitArguments;
  5343	
  5344	    // Setup the message queue arguments
  5345	    pMQInitArgs->sharedMemPhysAddr      = pMQCollection->sharedMemPA;
  5346	    pMQInitArgs->pageTableEntryCount    = pMQCollection->pageTableEntryCount;
  5347	    pMQInitArgs->cmdQueueOffset         = pMQCollection->pageTableSize;
  5348	    pMQInitArgs->statQueueOffset        = pMQInitArgs->cmdQueueOffset + pMQInfo->commandQueueSize;
  5349	    pMQInitArgs->queueElementHdrSize    = pMQInfo->queueElementHdrSize;
  5350	    pMQInitArgs->queueElementSizeMin    = pMQInfo->queueElementSizeMin;
  5351	    pMQInitArgs->queueElementSizeMax    = pMQInfo->queueElementSizeMax;
  5352	    pMQInitArgs->queueHeaderAlign       = pMQInfo->queueHeaderAlign;
  5353	    pMQInitArgs->queueElementAlign      = pMQInfo->queueElementAlign;
  5354	
  5355	    if (pGspInitArgs == NULL)
  5356	    {
  5357	        NvU32 stackReg;
  5358	
  5359	        // For normal boot, determine whether to use dmem stack
  5360	        if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_STACK_PLACEMENT, &stackReg) != NV_OK)
  5361	        {
  5362	            stackReg = NV_REG_STR_RM_GSP_STACK_PLACEMENT_DEFAULT;
  5363	        }
  5364	
  5365	        pGspArgs->bDmemStack = ((stackReg == NV_REG_STR_RM_GSP_STACK_PLACEMENT_DEFAULT) ||
  5366	                                (stackReg == NV_REG_STR_RM_GSP_STACK_PLACEMENT_DMEM));
  5367	
  5368	        pSrInitArgs->bInPMTransition     = NV_FALSE;
  5369	        pSrInitArgs->oldLevel            = 0;
  5370	        pSrInitArgs->flags               = 0;
  5371	    }
  5372	    else
  5373	    {
  5374	        pSrInitArgs->bInPMTransition     = NV_TRUE;
  5375	        pSrInitArgs->oldLevel            = pGspInitArgs->oldLevel;
  5376	        pSrInitArgs->flags               = pGspInitArgs->flags;
  5377	    }
  5378	
  5379	    pGspArgs->gpuInstance = pGpu->gpuInstance;
  5380	
  5381	    portMemSet(&pGspArgs->profilerArgs, 0, sizeof(pGspArgs->profilerArgs));
  5382	
  5383	    if (pKernelGsp->pProfilerSamples != NULL &&
  5384	        pKernelGsp->pProfilerSamplesMD != NULL)
  5385	    {
  5386	        pGspArgs->profilerArgs.pa = memdescGetPhysAddr(pKernelGsp->pProfilerSamplesMD, AT_GPU, 0);
  5387	        pGspArgs->profilerArgs.size = memdescGetSize(pKernelGsp->pProfilerSamplesMD);
  5388	    }
  6015	kgspSetupLibosInitArgs_IMPL
  6016	(
  6017	    OBJGPU         *pGpu,
  6018	    KernelGsp *pKernelGsp
  6019	)
  6020	{
  6021	    LibosMemoryRegionInitArgument *pLibosInitArgs = pKernelGsp->pLibosInitArgumentsCached;
  6022	    NvU8 idx;
  6023	    portMemSet(pLibosInitArgs, 0, LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX);
  6024	
  6025	
  6026	    // Add memory areas for logging each LIBOS task.
  6027	    // @note LOGINIT must be first for early init logging to work.
  6028	    // @note: These should be switched to radix regions to remove the need
  6029	    //        for large apertures in the RM task for logging.
  6030	    for (idx = 0; idx < kgspGetLogCount(pKernelGsp); idx++)
  6031	    {
  6032	        pLibosInitArgs[idx].kind = LIBOS_MEMORY_REGION_CONTIGUOUS;
  6033	        pLibosInitArgs[idx].loc  = LIBOS_MEMORY_REGION_LOC_SYSMEM;
  6034	        pLibosInitArgs[idx].id8  = pKernelGsp->rmLibosLogMem[idx].id8;
  6035	        pLibosInitArgs[idx].pa   = pKernelGsp->rmLibosLogMem[idx].pTaskLogBuffer[1];
  6036	        pLibosInitArgs[idx].size = memdescGetSize(pKernelGsp->rmLibosLogMem[idx].pTaskLogDescriptor);
  6037	    }
  6038	
  6039	    // insert GSP-RM ELF args address; id must match libos-config.py entry
  6040	    pLibosInitArgs[idx].kind = LIBOS_MEMORY_REGION_CONTIGUOUS;
  6041	    pLibosInitArgs[idx].loc  = LIBOS_MEMORY_REGION_LOC_SYSMEM;
  6042	    pLibosInitArgs[idx].id8  = _kgspGenerateInitArgId("RMARGS");
  6043	    pLibosInitArgs[idx].pa   = memdescGetPhysAddr(pKernelGsp->pGspArgumentsDescriptor, AT_GPU, 0);
  6044	    pLibosInitArgs[idx].size = memdescGetSize(pKernelGsp->pGspArgumentsDescriptor);
  6045	    ++idx;
  6046	#if RMCFG_FEATURE_GSPRM_BULLSEYE || defined(GSPRM_BULLSEYE_ENABLE)
  6047	    pLibosInitArgs[idx].kind = LIBOS_MEMORY_REGION_CONTIGUOUS;
  6048	    pLibosInitArgs[idx].loc  = LIBOS_MEMORY_REGION_LOC_SYSMEM;
  6049	    pLibosInitArgs[idx].id8  = pKernelGsp->taskRmInstrumentation.id8;
  6050	    pLibosInitArgs[idx].pa   = memdescGetPhysAddr(pKernelGsp->taskRmInstrumentation.pTaskInstrumentationDescriptor, AT_GPU, 0);
  6051	    pLibosInitArgs[idx].size = memdescGetSize(pKernelGsp->taskRmInstrumentation.pTaskInstrumentationDescriptor);
  6052	    ++idx;
  6053	#endif
  6054	
  6055	    portAtomicMemoryFenceFull();
  6056	}
  6057	
  6058	/*!
  6059	 * Receive and process RPC event from GSP-RM.
  6060	 *
  6061	 * This function is called from interrupt bottom-half handler (DPC) and
  6062	 * would race with normal RPC flow, _kgspRpcRecvPoll().
  6063	 * This race is currently avoided only because DPC is executed under
  6064	 * gpus lock, so RPC and Bottom-half handler are mutually exclusive
  6065	 * control flows.
  6066	 */
  6067	void
  6068	kgspRpcRecvEvents_IMPL
  6069	(
  6070	    OBJGPU *pGpu,
  6071	    KernelGsp  *pKernelGsp
  6072	)
  6073	{
  6074	    NvU32 gpuMaskUnused;
  6075	    NV_ASSERT(rmGpuGroupLockIsOwner(pGpu->gpuInstance, GPU_LOCK_GRP_SUBDEVICE, &gpuMaskUnused));
  6076	    //
  6077	    // We should never have an event with code NV_VGPU_MSG_FUNCTION_NUM_FUNCTIONS.
  6078	    // If we do the assert will fail on NV_WARN_MORE_PROCESSING_REQUIRED,
  6079	    // in addition to general error codes.
  6080	    //
  6081	    NV_ASSERT_OK(_kgspRpcDrainEvents(pGpu, pKernelGsp, NV_VGPU_MSG_FUNCTION_NUM_FUNCTIONS, 0, KGSP_RPC_EVENT_HANDLER_CONTEXT_INTERRUPT));
  6082	}
  6083	
  6084	/*!
  6085	 * Wait for GSP-RM initialization to complete.
  6086	 */
  6087	NV_STATUS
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
  6125	
  6126	    if (IS_GPU_GC6_STATE_EXITING(pGpu))
  6127	    {
  6128	        // Kernel-RM reports this info in _gpuGc6ExitStateLoad
  6129	        pGpu->bIsRTD3Gc6D3HotTransition = rpc_params->bIsD3Hot;
  6130	    }
  6131	    else
  6132	    {
  6133	        // Kernel-RM reports this info in RmSetPowerStateEx
  6134	        pGpu->bIsRTD3GcoffD3HotTransition = rpc_params->bIsD3Hot;
  6135	    }
  6136	
  6137	    return NV_OK;
  6138	}
  6139	
  6140	#if LIBOS_LOG_DECODE_ENABLE
  6141	static void
  6142	_kgspLogPollingCallback
  6143	(
  6144	    OBJGPU *pGpu,
  6145	    void   *data
  6242	_kgspCalculateFwHeapSize
  6243	(
  6244	    OBJGPU *pGpu,
  6245	    KernelGsp *pKernelGsp,
  6246	    NvU32 maxGspFwHeapSizeMB
  6247	)
  6248	{
  6249	    KernelMemorySystem *pKernelMemorySystem;
  6250	    NvU32               memSizeGB;
  6251	
  6252	    // For VGPU, use the static pre-calculated size
  6253	    if (pGpu->bVgpuGspPluginOffloadEnabled)
  6254	        return kgspVgpuFwHeapSize_HAL(pGpu, pKernelGsp);
  6255	
  6256	    //
  6257	    // The baremetal heap calculation is a function of the architecture, FB
  6258	    // size, and a chunk for backing client allocations (pre-calibrated for the
  6259	    // architecture through rough profiling).
  6260	    //
  6261	    pKernelMemorySystem = GPU_GET_KERNEL_MEMORY_SYSTEM(pGpu);
  6262	
  6263	    if (pGpu->pGpuArch->bGpuArchIsZeroFb)
  6264	    {
  6265	        // Bug 4898452 - Hardcode this size for now, will come out to 134MB on GB10b
  6266	        memSizeGB = 1;
  6267	    }
  6268	    else
  6269	    {
  6270	        NvU64 fbSize = 0;
  6271	        NV_ASSERT_OK(kmemsysGetUsableFbSize_HAL(pGpu, pKernelMemorySystem, &fbSize));
  6272	        memSizeGB = (NvU32)(NV_ALIGN_UP64(fbSize, 1 << 30) >> 30);
  6273	    }
  6274	
  6275	    //
  6276	    // Reclaimable binary data will end up padding the heap (in some cases,
  6277	    // significantly), but due to memory fragmentation we can't rely on it to
  6278	    // linearly reduce the amount needed in the primary heap, so it is not a
  6279	    // factor here. Instead, it's just extra margin to keep us from exhausting
  6280	    // the heap at runtime.
  6281	    //
  6282	    NvU64 heapSize = kgspGetFwHeapParamOsCarveoutSize_HAL(pGpu, pKernelGsp) +
  6283	                     pKernelGsp->fwHeapParamBaseSize +
  6284	                     NV_ALIGN_UP(GSP_FW_HEAP_PARAM_SIZE_PER_GB * memSizeGB, 1 << 20);
  6285	
  6286	    {
  6287	        heapSize += NV_ALIGN_UP(GSP_FW_HEAP_PARAM_CLIENT_ALLOC_SIZE, 1 << 20);
  6288	    }
  6289	
  6290	    // Clamp to the minimum, even if the calculations say we can do with less
  6291	    const NvU32 minGspFwHeapSizeMB = kgspGetMinWprHeapSizeMB_HAL(pGpu, pKernelGsp);
  6292	    heapSize = NV_MAX(heapSize, (NvU64)minGspFwHeapSizeMB << 20);
  6293	
  6294	    // Clamp to the maximum heap size, if necessary
  6295	    heapSize = NV_MIN(heapSize, (NvU64)maxGspFwHeapSizeMB << 20);
  6296	
  6297	    NV_PRINTF(LEVEL_INFO, "GSP FW heap %lluMB of %uGB\n",
  6298	              heapSize >> 20, memSizeGB);
  6299	
  6300	    return heapSize;
  6301	}
  6302	
  6303	/*!
  6304	 * Returns the size in bytes of the GSP FW heap:
  6305	 *  - the registry override, if present
  6306	 *  - otherwise, calculate the FW heap size for this GPU, limiting it to stay
  6307	 *    within the pre-scrubbed area at the end of FB, if needed
  6308	 *
  6309	 * @param[in] anteriorFbSize  - size in bytes of the memory reserved in front of
  6310	 *                              the GSP FW heap, or 0 to disable limiting of the
  6311	 *                              heap range to within the pre-scrubbed area at
  6312	 *                              the end of FB
  6313	 * @param[in] posteriorFbSize - size in bytes of the memory reserved between the
  6314	 *                              end of the GSP FW heap and the end of FB, or 0
  6315	 *                              to disable limiting of the heap range to within
  6316	 *                              the pre-scrubbed area at the end of FB
  6317	 */
  6318	NvU64
  6319	kgspGetFwHeapSize_IMPL
  6320	(
  6321	    OBJGPU *pGpu,
  6322	    KernelGsp *pKernelGsp,
  6323	    NvU64 anteriorFbSize,
  6324	    NvU64 posteriorFbSize
  6325	)
  6326	{
  6327	    NvU32 maxScrubbedHeapSizeMB = NV_U32_MAX;
  6328	
  6329	    //
  6330	    // The pre-scrubbed region at the end of FB may limit the heap size, if no
  6331	    // scrubber ucode is supported to unlock the rest of memory prior to booting
  6332	    // GSP-RM.
  6333	    //
  6334	    if (!pKernelGsp->bScrubberUcodeSupported && ((anteriorFbSize != 0) || (posteriorFbSize != 0)))
  6335	    {
  6336	        const NvU64 prescrubbedSize = kgspGetPrescrubbedTopFbSize(pGpu, pKernelGsp);
  6337	        if (prescrubbedSize < NV_U64_MAX)
  6338	        {
  6339	            const NvU64 maxScrubbedHeapSize = prescrubbedSize - (anteriorFbSize + posteriorFbSize);
  6340	            maxScrubbedHeapSizeMB = (NvU32)(maxScrubbedHeapSize >> 20);
  6341	        }
  6342	    }
  6343	
  6344	    // Get the heap size override from the registry, if any
  6345	    if (pKernelGsp->heapSizeMBOverride != NV_REG_STR_GSP_FIRMWARE_HEAP_SIZE_MB_DEFAULT)
  6346	    {
  6347	        const NvU32 minGspFwHeapSizeMB = kgspGetMinWprHeapSizeMB_HAL(pGpu, pKernelGsp);
  6348	        const NvU32 maxGspFwHeapSizeMB = NV_MIN(kgspGetMaxWprHeapSizeMB_HAL(pGpu, pKernelGsp),
  6349	                                                maxScrubbedHeapSizeMB);
  6350	
  6351	        NV_ASSERT(minGspFwHeapSizeMB < maxGspFwHeapSizeMB);
  6352	
  6353	        if (pKernelGsp->heapSizeMBOverride > maxGspFwHeapSizeMB)
  6354	        {
  6355	            NV_PRINTF(LEVEL_WARNING, "Firmware heap size clamped to maximum (%uMB)\n",
  6356	                      maxGspFwHeapSizeMB);
  6357	            pKernelGsp->heapSizeMBOverride = maxGspFwHeapSizeMB;
  6358	        }
  6359	        else if (pKernelGsp->heapSizeMBOverride < minGspFwHeapSizeMB)
  6360	        {
  6361	            NV_PRINTF(LEVEL_WARNING, "Firmware heap size clamped to minimum (%uMB)\n",
  6362	                      minGspFwHeapSizeMB);
  6363	            pKernelGsp->heapSizeMBOverride = minGspFwHeapSizeMB;
  6364	        }
  6365	        else
  6366	        {
  6367	            NV_PRINTF(LEVEL_WARNING, "Firmware heap size overridden (%uMB)\n",
  6368	                      pKernelGsp->heapSizeMBOverride);
  6369	        }
  6370	
  6371	        return ((NvU64)pKernelGsp->heapSizeMBOverride) << 20;
  6372	    }
  6373	
  6374	    return _kgspCalculateFwHeapSize(pGpu, pKernelGsp, maxScrubbedHeapSizeMB);
  6375	}
  6376	

exec
/bin/bash -lc "grep -RnE 'RmPackageRegistry\\(|rpc.*SetRegistry|rpc.*SetSystemInfo|CONTINUATION_RECORD' src/nvidia/{src,interface,arch} 2>/dev/null | head -85; grep -nE 'clSyncWithGsp_IMPL|FHBBusInfo|chipsetIDInfo|upstreamAddressValid' src/nvidia/src/kernel/platform/chipset/chipset.c; grep -RIn 'kgspPopulateWprMeta_' src/nvidia/src/kernel/gpu/gsp/arch" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/src/kernel/vgpu/rpc.c:2119:        vgpu_rpc_message_header_v->function = NV_VGPU_MSG_FUNCTION_CONTINUATION_RECORD;
src/nvidia/src/kernel/vgpu/rpc.c:2187:            nvStatus = rpcRecvPoll(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CONTINUATION_RECORD, waitSequence);
src/nvidia/src/kernel/vgpu/rpc.c:10769:NV_STATUS rpcGspSetSystemInfo_v17_00
src/nvidia/src/kernel/vgpu/rpc.c:10814:NV_STATUS rpcSetRegistry_v17_00
src/nvidia/arch/nvalloc/unix/src/registry.c:629:NV_STATUS RmPackageRegistry(
src/nvidia/arch/nvalloc/unix/src/os.c:2095:    return RmPackageRegistry(nv, pRegTable, pSize);
292:    pCl->chipsetIDInfo.deviceID    = PCI_INVALID_DEVICEID;
293:    pCl->chipsetIDInfo.vendorID    = PCI_INVALID_VENDORID;
294:    pCl->chipsetIDInfo.subdeviceID = PCI_INVALID_SUBDEVICEID;
295:    pCl->chipsetIDInfo.subvendorID = PCI_INVALID_SUBVENDORID;
335:                pCl->FHBBusInfo.deviceID    = pBusTopologyInfo->busInfo.deviceID;
336:                pCl->FHBBusInfo.vendorID    = pBusTopologyInfo->busInfo.vendorID;
337:                pCl->FHBBusInfo.subdeviceID = pBusTopologyInfo->busInfo.subdeviceID;
338:                pCl->FHBBusInfo.subvendorID = pBusTopologyInfo->busInfo.subvendorID;
339:                pCl->FHBBusInfo.revisionID  = pBusTopologyInfo->busInfo.revisionID;
349:                pCl->chipsetIDInfo.deviceID    = pBusTopologyInfo->busInfo.deviceID;
350:                pCl->chipsetIDInfo.vendorID    = pBusTopologyInfo->busInfo.vendorID;
351:                pCl->chipsetIDInfo.subdeviceID = pBusTopologyInfo->busInfo.subdeviceID;
352:                pCl->chipsetIDInfo.subvendorID = pBusTopologyInfo->busInfo.subvendorID;
365:                pCl->chipsetIDInfo.deviceID    = pBusTopologyInfo->busInfo.deviceID;
366:                pCl->chipsetIDInfo.vendorID    = pBusTopologyInfo->busInfo.vendorID;
367:                pCl->chipsetIDInfo.subdeviceID = pBusTopologyInfo->busInfo.subdeviceID;
368:                pCl->chipsetIDInfo.subvendorID = pBusTopologyInfo->busInfo.subvendorID;
370:                if (pCl->chipsetIDInfo.subvendorID == 0)
376:                                                     &pCl->chipsetIDInfo.subvendorID,
377:                                                     &pCl->chipsetIDInfo.subdeviceID);
411:                pCl->FHBBusInfo.deviceID    = pBusTopologyInfo->busInfo.deviceID;
412:                pCl->FHBBusInfo.vendorID    = pBusTopologyInfo->busInfo.vendorID;
413:                pCl->FHBBusInfo.subdeviceID = pBusTopologyInfo->busInfo.subdeviceID;
414:                pCl->FHBBusInfo.subvendorID = pBusTopologyInfo->busInfo.subvendorID;
415:                pCl->FHBBusInfo.revisionID  = pBusTopologyInfo->busInfo.revisionID;
427:                    pCl->chipsetIDInfo.deviceID    = pBusTopologyInfo->busInfo.deviceID;
428:                    pCl->chipsetIDInfo.vendorID    = pBusTopologyInfo->busInfo.vendorID;
429:                    pCl->chipsetIDInfo.subdeviceID = pBusTopologyInfo->busInfo.subdeviceID;
430:                    pCl->chipsetIDInfo.subvendorID = pBusTopologyInfo->busInfo.subvendorID;
432:                    if (pCl->chipsetIDInfo.subvendorID == 0)
438:                                                         &pCl->chipsetIDInfo.subvendorID,
439:                                                         &pCl->chipsetIDInfo.subdeviceID);
517:                pCl->FHBBusInfo.deviceID    = deviceID;
518:                pCl->FHBBusInfo.vendorID    = vendorID;
519:                pCl->FHBBusInfo.subdeviceID = subdeviceID;
520:                pCl->FHBBusInfo.subvendorID = subvendorID;
521:                pCl->FHBBusInfo.revisionID  = revisionID;
533:                    pCl->chipsetIDInfo.deviceID    = deviceID;
534:                    pCl->chipsetIDInfo.vendorID    = vendorID;
535:                    pCl->chipsetIDInfo.subdeviceID = subdeviceID;
536:                    pCl->chipsetIDInfo.subvendorID = subvendorID;
550:    pCl->FHBBusInfo.deviceID    = PCI_INVALID_DEVICEID;
551:    pCl->FHBBusInfo.vendorID    = PCI_INVALID_VENDORID;
552:    pCl->FHBBusInfo.subdeviceID = PCI_INVALID_SUBDEVICEID;
553:    pCl->FHBBusInfo.subvendorID = PCI_INVALID_SUBVENDORID;
727:void clSyncWithGsp_IMPL(OBJCL *pCl, GspSystemInfo *pGSI)
782:    pGSI->FHBBusInfo = pCl->FHBBusInfo;
783:    pGSI->chipsetIDInfo = pCl->chipsetIDInfo;
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:302:kgspPopulateWprMeta_GH100
src/nvidia/src/kernel/gpu/gsp/arch/blackwell/kernel_gsp_gb10b.c:62:kgspPopulateWprMeta_GB10B
src/nvidia/src/kernel/gpu/gsp/arch/blackwell/kernel_gsp_gb10b.c:72:    NV_ASSERT_OK_OR_RETURN(kgspPopulateWprMeta_GH100(pGpu, pKernelGsp, pGspFw));
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:368: * in the appropriate places by kgspPopulateWprMeta_HAL().
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:462: * in the appropriate places by kgspPopulateWprMeta_HAL().
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:710:kgspPopulateWprMeta_TU102

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2240,2425p;2678,2745p'; grep -nEi 'R595|frts|vga|heap|offset|recovery' src/nvidia/src/gpu/gsp_transport.rs | head -105; nl -ba src/nvidia/src/gpu/gsp_boot_args.rs | head -220" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2240	    }
  2241	    ws.r595_libos = Some(DmaBuffer::allocate(dma, LIBOS_INIT_ARGS_BYTES as u64)?);
  2242	    ws.r595_rmargs = Some(DmaBuffer::allocate(
  2243	        dma,
  2244	        nv_rs_core::gpu::gsp_boot_args::RMARGS_BYTES,
  2245	    )?);
  2246	    ws.r595_addrs.logs = [0; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
  2247	    for (i, r) in log_regions(v).enumerate() {
  2248	        // Owned by the workspace before anything can fail, so `release_r595` finds it.
  2249	        ws.r595_logs[i] = Some(DmaBuffer::allocate(dma, r.size)?);
  2250	        let Some(b) = ws.r595_logs[i].as_ref() else {
  2251	            return Err(-12);
  2252	        };
  2253	        // `_setupLogBufferBaremetal`: word 1 holds the buffer's own bus address.
  2254	        let mut head = [0u8; 16];
  2255	        head[8..16].copy_from_slice(&b.mapping.address.to_le_bytes());
  2256	        unsafe { dma.write_backing(&b.backing, 0, &head) }.map_err(|e| e.0)?;
  2257	        ws.r595_addrs.logs[i] = b.mapping.address;
  2258	    }
  2259	    // `kgspAllocRmStateMonitorBuffer`: one 4 KiB page, described in RMARGS. Stock only
  2260	    // logs an allocation failure and boots with (0, 0) in RMARGS; so does this.
  2261	    ws.r595_state_monitor = DmaBuffer::allocate(dma, 0x1000).ok();
  2262	    ws.r595_addrs.state_monitor = ws
  2263	        .r595_state_monitor
  2264	        .as_ref()
  2265	        .map_or(0, |b| b.mapping.address);
  2266	    let (Some(libos), Some(rmargs)) = (ws.r595_libos.as_ref(), ws.r595_rmargs.as_ref()) else {
  2267	        return Err(-12);
  2268	    };
  2269	    let queue = ws.r595_queue.as_ref();
  2270	    let page0 = match queue {
  2271	        Some(q) => q.mapping.address,
  2272	        None => ws.r595_queue_pages[0].as_ref().ok_or(-12)?.mapping.address,
  2273	    };
  2274	    ws.r595_addrs.queue_block = page0;
  2275	    ws.r595_addrs.libos_args = libos.mapping.address;
  2276	    ws.r595_addrs.rmargs = rmargs.mapping.address;
  2277	    {
  2278	        let pages = &ws.r595_queue_pages;
  2279	        let page_pa = |i: u64| match queue {
  2280	            Some(q) => q.mapping.address + i * 0x1000,
  2281	            None => pages
  2282	                .get(i as usize)
  2283	                .and_then(|p| p.as_ref())
  2284	                .map_or(0, |p| p.mapping.address),
  2285	        };
  2286	        let mut mem = DmaQueueMem {
  2287	            dma,
  2288	            buf: queue,
  2289	            pages,
  2290	            len: layout.total_bytes() as usize,
  2291	        };
  2292	        nv_rs_core::gpu::gsp_boot_r595::prepare_r595_boot_memory_paged(
  2293	            fw_family,
  2294	            layout,
  2295	            &ws.r595_addrs,
  2296	            0,
  2297	            &mut mem,
  2298	            &mut ws.r595_libos_page,
  2299	            &mut ws.r595_rmargs_page,
  2300	            &mut ws.r595_q,
  2301	            &page_pa,
  2302	        )
  2303	        .map_err(status_errno)?;
  2304	        mem.fence();
  2305	    }
  2306	    unsafe {
  2307	        dma.write_backing(&libos.backing, 0, &ws.r595_libos_page)
  2308	            .map_err(|e| e.0)?;
  2309	        dma.write_backing(&rmargs.backing, 0, &ws.r595_rmargs_page)
  2310	            .map_err(|e| e.0)?;
  2311	    }
  2312	    Ok(())
  2313	}
  2314	
  2315	/// The GB20x FSP chain-of-trust start (`gsp_boot_gb20x`) is wired end to end but stays
  2316	/// off until a hardware bring-up session (VFIO guest, explicit approval) turns it on.
  2317	/// Booter Load (TU10x–AD10x) and GH100/GB10x are not implemented for R595.
  2318	const R595_GB20X_FSP_BOOT_ENABLED: bool = false;
  2319	
  2320	/// R595 live session (level >= 9) is held back (Codex round 10): the forwarding layer it
  2321	/// plugs into needs a common session lock, a guarded session reference, the runtime-worker
  2322	/// success path, last-close/PCI-removal teardown, and the stock CONTROL/ALLOC contracts
  2323	/// first. Until then level >= 9 boots, unloads and returns `-EOPNOTSUPP` as before.
  2324	const R595_LIVE_SESSION_ENABLED: bool = false;
  2325	
  2326	/// The gate's value as a string in the built module, so the trial tooling can check the
  2327	/// binary itself (`strings nvidia_rs.ko | grep NV_RS_R595_GB20X_GATE=`), not the source.
  2328	#[used]
  2329	static R595_GATE_MARKER: [u8; 24] = if R595_GB20X_FSP_BOOT_ENABLED {
  2330	    *b"NV_RS_R595_GB20X_GATE=1\0"
  2331	} else {
  2332	    *b"NV_RS_R595_GB20X_GATE=0\0"
  2333	};
  2334	
  2335	/// Whether a real R595 bootstrap exists for `fw_family`. Until then the R595 path
  2336	/// allocates nothing and writes no register.
  2337	fn r595_bootstrap_available(fw_family: GspFirmwareChipFamily) -> bool {
  2338	    R595_GB20X_FSP_BOOT_ENABLED && fw_family == GspFirmwareChipFamily::Gb20x
  2339	}
  2340	
  2341	/// `struct nv_rs_host_pci_info` (`pci_adapter.c`).
  2342	#[repr(C)]
  2343	#[derive(Default)]
  2344	struct HostPciInfoFfi {
  2345	    bar0: u64,
  2346	    bar1: u64,
  2347	    bar2: u64,
  2348	    max_user_va: u64,
  2349	    page_size: u64,
  2350	    domain: u32,
  2351	    link_cap: u32,
  2352	    device_control2: u32,
  2353	    vendor: u16,
  2354	    device: u16,
  2355	    subsystem_vendor: u16,
  2356	    subsystem_device: u16,
  2357	    bus: u8,
  2358	    slot: u8,
  2359	    revision: u8,
  2360	    bar0_is_64bit: u8,
  2361	    flr_supported: u8,
  2362	    is_primary: u8,
  2363	    kvm_guest: u8,
  2364	    pad: u8,
  2365	}
  2366	
  2367	extern "C" {
  2368	    fn nv_rs_pci_host_info(pci: *mut core::ffi::c_void, out: *mut HostPciInfoFfi) -> i32;
  2369	    fn nv_rs_pci_bus_master(pci: *mut core::ffi::c_void, enabled: bool) -> i32;
  2370	}
  2371	
  2372	/// Containment only: stops new requests from the function.
  2373	unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
  2374	    unsafe { nv_rs_pci_bus_master(pci, false) }
  2375	}
  2376	
  2377	/// Builds the two init-RPC payloads into the workspace: `GspSystemInfo` from the PCI
  2378	/// function (`_kgspPrepareSystemInfo`) and the stock registry table
  2379	/// (`_kgspPrepareRegistry`, `nv-reg.h` defaults).
  2380	#[inline(never)]
  2381	fn prepare_r595_payloads(
  2382	    ws: &mut GspWorkspace,
  2383	    dma: &mut LinuxDma,
  2384	    pci: *mut core::ffi::c_void,
  2385	) -> Result<(), i32> {
  2386	    use nv_rs_core::gpu::{gsp_registry_595, gsp_sysinfo_595};
  2387	    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
  2388	    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2389	    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
  2390	    let mut f = HostPciInfoFfi::default();
  2391	    let rc = unsafe { nv_rs_pci_host_info(pci, &mut f) };
  2392	    if rc != 0 {
  2393	        return Err(rc);
  2394	    }
  2395	    let h = gsp_sysinfo_595::HostPciInfo {
  2396	        bar0: f.bar0,
  2397	        bar1: f.bar1,
  2398	        bar2: f.bar2,
  2399	        bar0_is_64bit: f.bar0_is_64bit != 0,
  2400	        domain: f.domain,
  2401	        bus: f.bus,
  2402	        slot: f.slot,
  2403	        vendor_id: f.vendor,
  2404	        device_id: f.device,
  2405	        subsystem_vendor_id: f.subsystem_vendor,
  2406	        subsystem_id: f.subsystem_device,
  2407	        revision_id: f.revision,
  2408	        link_cap: f.link_cap,
  2409	        device_control2: f.device_control2,
  2410	        flr_supported: f.flr_supported != 0,
  2411	        is_primary: f.is_primary != 0,
  2412	        kvm_passthrough_guest: f.kvm_guest != 0,
  2413	        max_user_va: f.max_user_va,
  2414	        host_page_size: f.page_size,
  2415	        preserve_video_memory_allocations: false,
  2416	    };
  2417	    let mut info = gsp_sysinfo_595::GspSystemInfo595::for_host(&h);
  2418	    info.notify_op_shared_surface_phys_addr = notify;
  2419	    info.encode(&mut ws.r595_sysinfo).ok_or(-22)?;
  2420	    ws.r595_registry_len = gsp_registry_595::encode_stock_registry_595(
  2421	        &gsp_registry_595::NV_PARMS_595_DEFAULTS,
  2422	        &mut ws.r595_registry,
  2423	    )
  2424	    .ok_or(-22)?;
  2425	    Ok(())
  2678	    let mut halted = false;
  2679	    let mut clock_boost = false;
  2680	    *phase = R595Phase::Boot;
  2681	    let res = (|| {
  2682	        let mut guard = unsafe { lease.lock_register_io() }?;
  2683	        {
  2684	            let mut probe = R595Host {
  2685	                regs: &mut guard,
  2686	                reg_save_area: [0; 8],
  2687	            };
  2688	            let st = ws.as_mut();
  2689	            // kgspInitRm: tmrSetCurrentTime after GFW boot (status ignored, as stock), the
  2690	            // offset published as `sysTimerOffsetNs`.
  2691	            let t = crate::clock::LinuxClock.system_time();
  2692	            let os_ns = (u64::from(t.seconds) * 1_000_000 + u64::from(t.microseconds)) * 1000;
  2693	            let off = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_set_current_time(&mut probe, os_ns)
  2694	                .unwrap_or(0);
  2695	            let o = nv_rs_core::gpu::gsp_sysinfo_595::SYS_TIMER_OFFSET_NS_OFFSET;
  2696	            for (i, b) in off.to_le_bytes().iter().enumerate() {
  2697	                st.r595_sysinfo[o + i] = *b;
  2698	            }
  2699	            // kgspInitRm: FSP clock-boost capability, published in `GspSystemInfo`.
  2700	            clock_boost = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_query_clock_boost(
  2701	                &mut probe,
  2702	                &mut st.r595_fsp_pkt,
  2703	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  2704	            );
  2705	            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
  2706	                clock_boost as u8;
  2707	            // _kgspBootGspRm: no live WPR2, checked right before the WPR meta is populated.
  2708	            nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe)
  2709	                .map_err(status_errno)?;
  2710	        }
  2711	        let fb_size = nv_rs_core::gpu::gsp_boot_r595::usable_fb_size_595(fw_family, &mut |a| {
  2712	            // An unreadable FB-size register must not size the WPR heap.
  2713	            match guard.read(a) {
  2714	                Ok(v) if nv_rs_core::gpu::gsp_boot_r595::valid_reg_read(v) => Ok(v),
  2715	                _ => Err(NvStatus(0x40)),
  2716	            }
  2717	        })
  2718	        .map_err(status_errno)?;
  2719	        let state = ws.as_mut();
  2720	        let payload = payload_boot_dma(state)?;
  2721	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  2722	        let cfg = GspBootConfig {
  2723	            boot_id,
  2724	            fb_size,
  2725	            wpr_meta_dma: wpr.mapping.address,
  2726	            radix3_elf_dma: payload.0,
  2727	            bootloader_dma: payload.3 .0,
  2728	            bootloader_size: payload.3 .1,
  2729	            signature_dma: payload.1,
  2730	            crash_report_dma: payload.2,
  2731	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
  2732	            ring_pages: GSP_RING_PAGES,
  2733	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  2734	            confidential_compute: false,
  2735	        };
  2736	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  2737	            .map_err(status_errno)?;
  2738	        state
  2739	            .wpr_meta
  2740	            .write_le_bytes(&mut state.wpr_bytes)
  2741	            .ok_or(-22)?;
  2742	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  2743	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  2744	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
  2745	        let mut mem = DmaQueueMem {
10:    bootstrap_riscv_os_early, calculate_wpr_heap_size, init_wpr_meta_gb10b, init_wpr_meta_gh100,
469:    if abi == GspAbiVersion::R595 {
470:        // R595 uses `msgq` shared memory: `gsp_boot_r595::wait_for_rm_init_done_r595`.
479:        GspAbiVersion::R580 | GspAbiVersion::R595 => MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES,
485:            GspAbiVersion::R580 | GspAbiVersion::R595 => {
579:    if abi == GspAbiVersion::R595 && profile.family == ArchFamily::Rubin {
605:    /// Page tables only (`pt_bytes` at offset 0): levels 0-2 directories.
616:/// buffers without staging the whole image in memory. `offset` is relative to the
622:        offset: u64,
678:                layout.level_offset(level) + page * 0x1000,
685:    let tail = sizes.radix3_total_bytes - layout.data_offset() - sizes.fwimage_bytes;
767:    if abi == GspAbiVersion::R595 && profile.family == ArchFamily::Rubin {
774:    let bootloader = if abi == GspAbiVersion::R595 {
775:        crate::gpu::gsp_ucode::r595_bootloader_for(fw_family)
779:    // R595: `kgspPrepareBootBinaryImage` requires the image and its descriptor, and the
781:    // caller size that does not match it instead of publishing zero offsets.
782:    if abi == GspAbiVersion::R595 {
799:    // R595 `kgspGetFrtsSize_HAL`: `_b2b553` (0) on GA100, GB10B, GB20B and GB20C,
801:    let frts_size: u64 = if abi == GspAbiVersion::R595
811:    // R595 sizes the firmware heaps with 595's formula and per-chip HALs; the other ABIs
813:    let (gsp_fw_heap_size, non_wpr_heap_size) = if abi == GspAbiVersion::R595 {
814:        crate::gpu::gsp_boot_r595::fw_heap_sizes_595(fw_family, cfg.fb_size)
818:            calculate_wpr_heap_size(cfg.fb_size, 0, 64, 512, u32::MAX, 0, 0),
827:                vga_workspace_offset: None,
828:                fb_cap_offset: None,
830:                frts_size,
835:                bootloader_code_offset: bootloader.map_or(0, |u| u64::from(u.code_offset)),
836:                bootloader_data_offset: bootloader.map_or(0, |u| u64::from(u.data_offset)),
837:                bootloader_manifest_offset: bootloader.map_or(0, |u| u64::from(u.manifest_offset)),
840:                non_wpr_heap_size,
841:                gsp_fw_heap_size,
853:            // R595: `kpmuReservedMemorySizeGet` — self-init PMU on GB100/GB102/GB11x and all
855:            let pmu_reserved_size = if abi == GspAbiVersion::R595 {
868:            // R595: `memdescGetSize(pSignatureMemdesc)`, the 256-byte aligned allocation.
869:            let size_of_signature = if abi == GspAbiVersion::R595 {
880:                bootloader_code_offset: bootloader.map_or(0, |u| u64::from(u.code_offset)),
881:                bootloader_data_offset: bootloader.map_or(0, |u| u64::from(u.data_offset)),
882:                bootloader_manifest_offset: bootloader.map_or(0, |u| u64::from(u.manifest_offset)),
885:                non_wpr_heap_size,
886:                gsp_fw_heap_size,
887:                frts_size,
954:    if abi == GspAbiVersion::R595 {
955:        // R595 uses `msgq` shared memory: `gsp_boot_r595::execute_gsp_boot_r595`.
975:        bootloader_code_offset: bootloader.map_or(0, |u| u.code_offset),
976:        bootloader_data_offset: bootloader.map_or(0, |u| u.data_offset),
977:        bootloader_manifest_offset: bootloader.map_or(0, |u| u.manifest_offset),
1001:            GspAbiVersion::R580 | GspAbiVersion::R595 => send_rpc(
1124:        fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
1125:            Ok(*self.regs.get(&offset).unwrap_or(&0))
1127:        fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
1128:            self.regs.insert(offset, value);
1174:        fn read32(&mut self, offset: u32) -> Result<u32, NvStatus> {
1175:            Ok(*self.regs.get(&offset).unwrap_or(&0))
1177:        fn write32(&mut self, offset: u32, value: u32) -> Result<(), NvStatus> {
1178:            if offset == NV_PGSP_QUEUE_HEAD_0 {
1184:            self.regs.insert(offset, value);
1550:            offset: u64,
1560:            let at = offset as usize;
1585:            base + layout.data_offset(),
1642:            0x2_0000_0000 + layout.data_offset(),
1744:        expected_vga_ws: u64,
1828:        assert_eq!(wpr_meta.vga_workspace_size, expected_vga_ws);
1887:        // Turing TU102 (arch 0x16, impl 0x2) -> gsp_tu10x.bin, 1 MiB VGA workspace
1896:        // Ampere GA102 (arch 0x17, impl 0x2) -> gsp_ga10x.bin, 1 MiB VGA workspace
1905:        // Ada AD102 (arch 0x19, impl 0x2) -> gsp_ga10x.bin, 1 MiB VGA workspace
1914:        // Hopper GH100 (arch 0x18, impl 0x0) -> gsp_ga10x.bin, 128 KiB VGA workspace
1923:        // Blackwell GB100 (arch 0x1a, impl 0x0) -> gsp_ga10x.bin, 128 KiB VGA workspace
1932:        // Blackwell GB202 (arch 0x1b, impl 0x2) -> gsp_ga10x.bin, 128 KiB VGA workspace
1941:        // Blackwell SoC GB20B (arch 0x1b, impl 0xb) -> gsp_ga10x.bin, 0 VGA workspace (`_nv041390rm`).
1954:    fn r595_gb202_wpr_meta_uses_595_sizes() {
1973:        prepare_gsp_boot(&elf, &cfg, &mut m, GspAbiVersion::R595).unwrap();
1974:        assert_eq!(m.gsp_fw_heap_size, 141 << 20);
1975:        assert_eq!(m.non_wpr_heap_size, 3 << 20);
1977:        assert_eq!(m.vga_workspace_size, 128 * 1024);
1978:        assert_eq!(m.frts_size, 0x10_0000);
1982:        assert_eq!(m.bootloader_code_offset, 61_952);
1983:        assert_eq!(m.bootloader_data_offset, 2_560);
1984:        // A truncated bootloader size is refused for R595.
1987:            prepare_gsp_boot(&elf, &cfg, &mut GspFwWprMeta::zeroed(), GspAbiVersion::R595),
     1	//! LibOS init-argument array for GSP-RM boot (595.99.02).
     2	//!
     3	//! Source of truth: NVIDIA `open-gpu-kernel-modules` 595.99.02 —
     4	//! `kernel_gsp.c` `_kgspInitLibosLoggingStructures` / `_setupLogBufferBaremetal` /
     5	//! `kgspSetupLibosInitArgs_IMPL` / `_kgspGenerateInitArgId`,
     6	//! `nv-firmware-chip-family-select.h` `nv_firmware_get_task_log_infos`,
     7	//! `kernel_gsp_tu102.c` `kgspAllocBootArgs_TU102`, `nvrm_registry.h` (release defaults),
     8	//! `libos_init_args.h`. Checked byte-for-byte by `tools/oracle_gsp_595.py`.
     9	//!
    10	//! The array lives in its own 4 KiB sysmem page (`LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX`).
    11	//! Its bus address goes to GSP as `GSP_FMC_BOOT_PARAMS.gspRmParams.bootArgsOffset`
    12	//! (GH100+) or `NV_PGSP_FALCON_MAILBOX0/1` (TU10x–AD10x). Entries, in order: one
    13	//! contiguous sysmem log buffer per LibOS task the firmware's LibOS version runs, on
    14	//! LibOS 3 the 64 KiB kernel log `LOGKRNL` (`kgspHasLibosKernelLogging_HAL` is true for
    15	//! exactly the LibOS 3 chips, and every one of them has a `.fwlogging_kernel_*` section),
    16	//! then `RMARGS` (the page holding `GSP_ARGUMENTS_CACHED`, see `gsp_queues`).
    17	
    18	use super::gsp_boot::{
    19	    encode_libos_id8, GspFirmwareChipFamily, LibosMemoryRegionInitArgument, LibosMemoryRegionKind,
    20	    LibosMemoryRegionLoc,
    21	};
    22	
    23	/// `LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX`: bytes in the init-argument page.
    24	pub const LIBOS_INIT_ARGS_BYTES: usize = 4096;
    25	/// Size of the `RMARGS` allocation (`kgspAllocBootArgs_TU102`: 0x1000).
    26	pub const RMARGS_BYTES: u64 = 0x1000;
    27	
    28	/// `kgspGetLibosVersion_HAL`.
    29	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    30	pub enum LibosVersion {
    31	    /// TU10x, TU11x, GA100.
    32	    V2,
    33	    /// GA10x, AD10x, GH100, GB10x, GB20x (incl. GB202).
    34	    V3,
    35	}
    36	
    37	impl LibosVersion {
    38	    pub const fn for_family(family: GspFirmwareChipFamily) -> Option<Self> {
    39	        match family {
    40	            GspFirmwareChipFamily::Tu10x
    41	            | GspFirmwareChipFamily::Tu11x
    42	            | GspFirmwareChipFamily::Ga100 => Some(Self::V2),
    43	            GspFirmwareChipFamily::Ga10x
    44	            | GspFirmwareChipFamily::Ad10x
    45	            | GspFirmwareChipFamily::Gh100
    46	            | GspFirmwareChipFamily::Gb10x
    47	            | GspFirmwareChipFamily::Gb20x
    48	            | GspFirmwareChipFamily::Gb10y
    49	            | GspFirmwareChipFamily::Gb20y => Some(Self::V3),
    50	            GspFirmwareChipFamily::Null => None,
    51	        }
    52	    }
    53	}
    54	
    55	/// One LibOS task log buffer.
    56	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    57	pub struct LogRegion {
    58	    /// `memory_id`, the init-argument tag.
    59	    pub tag: &'static [u8],
    60	    /// Buffer bytes (release-build registry defaults).
    61	    pub size: u64,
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
   126	        match v {
   127	            LibosVersion::V2 => self.libos2,
   128	            LibosVersion::V3 => self.libos3,
   129	        }
   130	    }
   131	
   132	    /// `_kgspGenerateInitArgId(memory_id)`.
   133	    pub const fn id8(&self) -> u64 {
   134	        encode_libos_id8(self.tag)
   135	    }
   136	}
   137	
   138	/// The log buffers `v` registers, in init-argument order (`registeredIdx`): the task
   139	/// logs, then `LOGKRNL` on LibOS 3.
   140	pub fn log_regions(v: LibosVersion) -> impl Iterator<Item = &'static LogRegion> {
   141	    LOG_REGIONS
   142	        .iter()
   143	        .chain(core::iter::once(&KERNEL_LOG))
   144	        .filter(move |r| r.used_by(v))
   145	}
   146	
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
   163	    page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
   164	    v: LibosVersion,
   165	    mut log_pa: impl FnMut(usize) -> u64,
   166	    rmargs_pa: u64,
   167	) -> usize {
   168	    super::gsp_queues::zero_bytes_novec(page);
   169	    let mut idx = 0usize;
   170	    let put =
   171	        |page: &mut [u8; LIBOS_INIT_ARGS_BYTES], idx: usize, a: LibosMemoryRegionInitArgument| {
   172	            let o = idx * 32;
   173	            page[o..o + 8].copy_from_slice(&a.id8.to_le_bytes());
   174	            page[o + 8..o + 16].copy_from_slice(&a.pa.to_le_bytes());
   175	            page[o + 16..o + 24].copy_from_slice(&a.size.to_le_bytes());
   176	            page[o + 24] = a.kind;
   177	            page[o + 25] = a.loc;
   178	        };
   179	    for r in log_regions(v) {
   180	        let mut a = LibosMemoryRegionInitArgument::new(
   181	            [0; 8],
   182	            log_pa(idx),
   183	            r.size,
   184	            LibosMemoryRegionKind::Contiguous,
   185	            LibosMemoryRegionLoc::Sysmem,
   186	        );
   187	        a.id8 = r.id8();
   188	        put(page, idx, a);
   189	        idx += 1;
   190	    }
   191	    let rmargs = LibosMemoryRegionInitArgument::new(
   192	        *b"RMARGS\0\0",
   193	        rmargs_pa,
   194	        RMARGS_BYTES,
   195	        LibosMemoryRegionKind::Contiguous,
   196	        LibosMemoryRegionLoc::Sysmem,
   197	    );
   198	    put(page, idx, rmargs);
   199	    idx + 1
   200	}
   201	
   202	#[cfg(test)]
   203	mod tests {
   204	    use super::*;
   205	
   206	    #[test]
   207	    fn gb202_uses_libos3_with_eight_logs() {
   208	        assert_eq!(
   209	            LibosVersion::for_family(GspFirmwareChipFamily::Gb20x),
   210	            Some(LibosVersion::V3)
   211	        );
   212	        assert_eq!(
   213	            LibosVersion::for_family(GspFirmwareChipFamily::Tu10x),
   214	            Some(LibosVersion::V2)
   215	        );
   216	        assert_eq!(init_arg_count(LibosVersion::V3), 9);
   217	        assert_eq!(init_arg_count(LibosVersion::V2), 3);
   218	        let v2: [&[u8]; 2] = [b"LOGINIT", b"LOGRM"];
   219	        assert!(log_regions(LibosVersion::V2).map(|r| r.tag).eq(v2));
   220	    }

exec
/bin/bash -lc "python3 -B -c 'import runpy; d=runpy.run_path(\"tools/blackwell/oracle_diff.py\"); print(d[\"registry_ours\"]())'; nl -ba reports/blackwell-gb202-r595-attempt-serial.log | grep -Ei '00:03.0.*(BAR |\\[10de|PCIe)|root bus|PCI host bridge|BAR .*failed' | head -32; file /usr/bin/busybox target/vm/vmlinuz; ls -l target/vm-gb202-oracle/; grep -n 'preserve_video\\|guest_pci\\|hypervisor\\|DEVCTL2' kernel-open/nvidia/pci_adapter.c" in /mnt/6tb/nvdriver
 succeeded in 0ms:
{'ResmanDebugLevel': 4294967295, 'RmLogonRC': 1, 'ModifyDeviceFiles': 1, 'DeviceFileUID': 0, 'DeviceFileGID': 0, 'DeviceFileMode': 438, 'InitializeSystemMemoryAllocations': 1, 'UsePageAttributeTable': 4294967295, 'EnableMSI': 1, 'EnablePCIeGen3': 0, 'MemoryPoolSize': 0, 'KMallocHeapMaxSize': 0, 'VMallocHeapMaxSize': 0, 'IgnoreMMIOCheck': 0, 'EnableStreamMemOPs': 0, 'EnableUserNUMAManagement': 1, 'NvLinkDisable': 0, 'RmProfilingAdminOnly': 1, 'PreserveVideoMemoryAllocations': 2, 'UseKernelSuspendNotifiers': 0, 'EnableS0ixPowerManagement': 0, 'S0ixPowerManagementVideoMemoryThreshold': 256, 'DynamicPowerManagement': 3, 'DynamicPowerManagementVideoMemoryThreshold': 200, 'TegraGpuPgMask': 4294967295, 'RegisterPCIDriver': 1, 'EnablePCIERelaxedOrderingMode': 0, 'EnableResizableBar': 0, 'EnableGpuFirmware': 18, 'EnableGpuFirmwareLogs': 2, 'RmNvlinkBandwidthLinkCount': 0, 'EnableDbgBreakpoint': 0, 'OpenRmEnableUnsupportedGpus': 1, 'DmaRemapPeerMmio': 1, 'ImexChannelCount': 2048, 'CreateImexChannel0': 0, 'EnableSystemMemoryPools': 529, 'RMForcePcieConfigSave': 1, 'RMSecBusResetEnable': None}
   232	[    0.184369] PCI host bridge to bus 0000:00
   233	[    0.184371] pci_bus 0000:00: root bus resource [io  0x0000-0x0cf7 window]
   234	[    0.184372] pci_bus 0000:00: root bus resource [io  0x0d00-0xffff window]
   235	[    0.184372] pci_bus 0000:00: root bus resource [mem 0x000a0000-0x000bffff window]
   236	[    0.184373] pci_bus 0000:00: root bus resource [mem 0x80000000-0xafffffff window]
   237	[    0.184373] pci_bus 0000:00: root bus resource [mem 0xc0000000-0xfebfffff window]
   238	[    0.184374] pci_bus 0000:00: root bus resource [mem 0xe0000000000-0xe7fffffffff window]
   239	[    0.184375] pci_bus 0000:00: root bus resource [bus 00-ff]
   253	[    0.185899] pci 0000:00:03.0: [10de:2bb1] type 00 class 0x030000 conventional PCI endpoint
   254	[    0.187823] pci 0000:00:03.0: BAR 0 [mem 0xf8000000-0xfbffffff]
   255	[    0.187899] pci 0000:00:03.0: BAR 1 [mem 0xe0000000000-0xe1fffffffff 64bit pref]
   256	[    0.187899] pci 0000:00:03.0: BAR 3 [mem 0xe2000000000-0xe2001ffffff 64bit pref]
   257	[    0.187899] pci 0000:00:03.0: BAR 5 [io  0xc000-0xc07f]
/usr/bin/busybox:  ELF 64-bit LSB executable, x86-64, version 1 (GNU/Linux), statically linked, BuildID[sha1]=45585fa7eea9146e74dd8d23ba506c66b4d1b809, for GNU/Linux 3.2.0, stripped
target/vm/vmlinuz: Linux kernel x86 boot executable, bzImage, version 7.0.0-44-generic (buildd@lcy02-amd64-068) #44-Ubuntu SMP PREEMPT_DYNAMIC Fri Nov  6 02:38:04 UTC 2026, RO-rootFS, Normal VGA, setup size 512*39, syssize 0x108820, jump 0x26c 0x8cd88ec0fc8cd239 instruction, protocol 2.15, from protected-mode code at offset 0x2cc 0x104eb74 bytes ZST compressed, relocatable, handover offset 0x107b9b0, legacy 64-bit entry point, can be above 4G, 32-bit EFI handoff entry point, 64-bit EFI handoff entry point, EFI kexec boot support, xloadflags bit 5, max cmdline size 2047, init_size 0x44c2000
total 77980
-rw-rw-r-- 1 darask darask 79840566 Dec  4 12:25 initramfs.cpio.gz
-rw-rw-r-- 1 darask darask       65 Dec  4 12:25 module.sha256
drwxrwxr-x 8 darask darask     4096 Dec  4 12:25 root
602:#include <asm/hypervisor.h>
648:    /* NV_PF0_DEVICE_CONTROL_2 is the DEVCTL2/DEVSTA2 dword. */
649:    if (pcie_capability_read_dword(d, PCI_EXP_DEVCTL2, &v) == 0) out->device_control2 = v;
656:    out->kvm_guest = hypervisor_is_type(X86_HYPER_KVM);

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/vgpu/rpc.c | sed -n '2055,2153p;10764,10910p'; nl -ba src/nvidia/arch/nvalloc/unix/src/registry.c | sed -n '550,745p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
  2055	(
  2056	    OBJGPU *pGpu,
  2057	    OBJRPC *pRpc,
  2058	    NvU32 bufSize,
  2059	    const void *pBuffer,
  2060	    NvBool bBidirectional,
  2061	    NvBool bWait
  2062	)
  2063	{
  2064	    NvU8      *pBuf8         = (NvU8 *)pBuffer;
  2065	    NV_STATUS  nvStatus      = NV_OK;
  2066	    NvU32      expectedFunc  = vgpu_rpc_message_header_v->function;
  2067	    NvU32      firstSequence = pRpc->sequence;
  2068	    NvU32      lastSequence, waitSequence;
  2069	    NvU32      entryLength;
  2070	    NvU32      remainingSize = bufSize;
  2071	    NvU32      recordCount   = 0;
  2072	
  2073	    // should not be called in broadcast mode
  2074	    NV_ASSERT_OR_RETURN(!gpumgrGetBcEnabledStatus(pGpu), NV_ERR_INVALID_STATE);
  2075	
  2076	    // Copy the initial buffer
  2077	    entryLength = NV_MIN(bufSize, pRpc->maxRpcSize);
  2078	
  2079	    if ((NvU8 *)vgpu_rpc_message_header_v != pBuf8)
  2080	        portMemCopy(vgpu_rpc_message_header_v, entryLength, pBuf8, entryLength);
  2081	
  2082	    // Set the correct length for this queue entry.
  2083	    vgpu_rpc_message_header_v->length = entryLength;
  2084	
  2085	    nvStatus = rpcSendMessage(pGpu, pRpc, &lastSequence);
  2086	    if (nvStatus != NV_OK)
  2087	    {
  2088	        NV_PRINTF(LEVEL_ERROR, "rpcSendMessage failed with status 0x%08x for fn %d!\n",
  2089	                  nvStatus, expectedFunc);
  2090	        NV_ASSERT(0);
  2091	        //
  2092	        // It has been observed that returning NV_ERR_BUSY_RETRY in a bad state (RPC
  2093	        // buffers full and not being serviced) can make things worse, i.e. turn RPC
  2094	        // failures into app hangs such that even nvidia-bug-report.sh gets stuck.
  2095	        // Avoid this for now while still returning the correct error in other cases.
  2096	        //
  2097	        return (nvStatus == NV_ERR_BUSY_RETRY) ? NV_ERR_GENERIC : nvStatus;
  2098	    }
  2099	    remainingSize -= entryLength;
  2100	    pBuf8   += entryLength;
  2101	
  2102	    // Copy the remaining buffers
  2103	    entryLength = pRpc->maxRpcSize - sizeof(rpc_message_header_v);
  2104	    while (remainingSize != 0)
  2105	    {
  2106	        if (entryLength > remainingSize)
  2107	            entryLength = remainingSize;
  2108	
  2109	        if (gpuIsCCFeatureEnabled(pGpu))
  2110	        {
  2111	            // Zero out the entire RPC message header to clear the state of previous chunk.
  2112	            portMemSet(vgpu_rpc_message_header_v, 0, sizeof(rpc_message_header_v));
  2113	        }
  2114	
  2115	        portMemCopy(rpc_message, entryLength, pBuf8, entryLength);
  2116	
  2117	        // Set the correct length for this queue entry.
  2118	        vgpu_rpc_message_header_v->length   = entryLength + sizeof(rpc_message_header_v);
  2119	        vgpu_rpc_message_header_v->function = NV_VGPU_MSG_FUNCTION_CONTINUATION_RECORD;
  2120	
  2121	        nvStatus = rpcSendMessage(pGpu, pRpc, &lastSequence);
  2122	        if (nvStatus != NV_OK)
  2123	        {
  2124	            NV_PRINTF(LEVEL_ERROR,
  2125	                      "rpcSendMessage failed with status 0x%08x for fn %d continuation record (remainingSize=0x%x)!\n",
  2126	                      nvStatus, expectedFunc, remainingSize);
  2127	            NV_ASSERT(0);
  2128	            //
  2129	            // It has been observed that returning NV_ERR_BUSY_RETRY in a bad state (RPC
  2130	            // buffers full and not being serviced) can make things worse, i.e. turn RPC
  2131	            // failures into app hangs such that even nvidia-bug-report.sh gets stuck.
  2132	            // Avoid this for now while still returning the correct error in other cases.
  2133	            //
  2134	            return (nvStatus == NV_ERR_BUSY_RETRY) ? NV_ERR_GENERIC : nvStatus;
  2135	        }
  2136	
  2137	        remainingSize -= entryLength;
  2138	        pBuf8         += entryLength;
  2139	        recordCount++;
  2140	    }
  2141	
  2142	    NV_ASSERT(lastSequence == (firstSequence + recordCount));
  2143	
  2144	    if (!bWait)
  2145	    {
  2146	        // In case of Async RPC, we are done here.
  2147	        return nvStatus;
  2148	    }
  2149	
  2150	    // Always receive at least one..
  2151	    waitSequence = firstSequence;
  2152	
  2153	    nvStatus = rpcRecvPoll(pGpu, pRpc, expectedFunc, waitSequence);
 10764	 * Tells GSP-RM about the overall system environment, such as what physical
 10765	 * memory addresses to use.
 10766	 *
 10767	 * This is an init RPC for GSP-RM early boot.
 10768	 */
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
 10863	            pRegTable = (PACKED_REGISTRY_TABLE *)&rpc_message;
 10864	        }
 10865	
 10866	        portMemCopy(pRegTable, regTableSize, pKernelGsp->pRegTable, regTableSize);
 10867	
 10868	        if (largeRpcBuffer != NULL)
 10869	        {
 10870	            status = _issueRpcAsyncLarge(pGpu, pRpc, totalSize, largeRpcBuffer);
 10871	        }
 10872	        else
 10873	        {
 10874	            vgpu_rpc_message_header_v->length = totalSize;
 10875	            status = _issueRpcAsync(pGpu, pRpc);
 10876	        }
 10877	
 10878	        portMemFree(largeRpcBuffer);
 10879	    }
 10880	
 10881	    return status;
 10882	}
 10883	
 10884	NV_STATUS rpcDumpProtobufComponent_v18_12
 10885	(
 10886	    OBJGPU                *pGpu,
 10887	    OBJRPC                *pRpc,
 10888	    PRB_ENCODER           *pPrbEnc,
 10889	    NVD_STATE             *pNvDumpState,
 10890	    NVDUMP_COMPONENT       component
 10891	)
 10892	{
 10893	    NV_STATUS status = NV_ERR_NOT_SUPPORTED;
 10894	
 10895	    if (IS_GSP_CLIENT(pGpu))
 10896	    {
 10897	        rpc_dump_protobuf_component_v18_12 *rpc_params = &rpc_message->dump_protobuf_component_v18_12;
 10898	        const NvU32 fixed_param_size = sizeof(rpc_message_header_v) + sizeof(*rpc_params);
 10899	        NV_ASSERT_OR_RETURN(fixed_param_size <= pRpc->maxRpcSize, NV_ERR_INVALID_STATE);
 10900	
 10901	        status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_DUMP_PROTOBUF_COMPONENT,
 10902	                                    sizeof(*rpc_params));
 10903	        if (status != NV_OK)
 10904	            return status;
 10905	
 10906	        rpc_params->component    = component;
 10907	        rpc_params->nvDumpType   = pNvDumpState->nvDumpType;
 10908	        rpc_params->countOnly    = ((pPrbEnc->flags & PRB_COUNT_ONLY) != 0);
 10909	        rpc_params->bugCheckCode = pNvDumpState->bugCheckCode;
 10910	        rpc_params->internalCode = pNvDumpState->internalCode;
   550	static NV_STATUS regCopyEntriesToPackedBuffer(
   551	    PACKED_REGISTRY_TABLE  *pRegTable,        // Pointer to packed record
   552	    nv_reg_entry_t         *pRegEntry,        // Pointer local or global registry
   553	    NvU32                  *pEntryIndex,      // Pointer to next index
   554	    NvU32                  *pDataOffset       // Pointer to offset of next data byte.
   555	)
   556	{
   557	    NvU8      *pByte      = (NvU8 *)pRegTable; // Byte version of record pointer.
   558	    NV_STATUS  nvStatus   = NV_OK;
   559	    NvU32      entryIndex = *pEntryIndex;
   560	    NvU32      dataOffset = *pDataOffset;
   561	
   562	    // Walk the records and copy the data.
   563	    while ((pRegEntry != NULL) && (pRegEntry->regParmStr != NULL))
   564	    {
   565	        PACKED_REGISTRY_ENTRY *pEntry = &pRegTable->entries[entryIndex];
   566	        NvU32 slen = portStringLength(pRegEntry->regParmStr) + 1;
   567	
   568	        // Sanity check the data offset and index against counted totals.
   569	        if ((dataOffset + slen + pRegEntry->len > pRegTable->size) ||
   570	            (entryIndex >= pRegTable->numEntries))
   571	        {
   572	            // Something has changed since we counted them?
   573	            NV_PRINTF(LEVEL_ERROR, "Registry entry record is full\n");
   574	            nvStatus = NV_ERR_INVALID_STATE;
   575	            break;
   576	        }
   577	
   578	        // Copy registry entry name to data blob.
   579	        pEntry->nameOffset = dataOffset;
   580	        portMemCopy(&pByte[dataOffset], slen, pRegEntry->regParmStr, slen);
   581	        dataOffset += slen;
   582	
   583	        switch (pRegEntry->type)
   584	        {
   585	            case NV_REGISTRY_ENTRY_TYPE_DWORD:
   586	                pEntry->type   = REGISTRY_TABLE_ENTRY_TYPE_DWORD;
   587	                pEntry->length = sizeof(NvU32);
   588	                pEntry->data   = pRegEntry->data;
   589	                break;
   590	
   591	            case NV_REGISTRY_ENTRY_TYPE_BINARY:
   592	            case NV_REGISTRY_ENTRY_TYPE_STRING:
   593	                pEntry->type = REGISTRY_TABLE_ENTRY_TYPE_STRING;
   594	                if (pRegEntry->type == NV_REGISTRY_ENTRY_TYPE_BINARY)
   595	                    pEntry->type = REGISTRY_TABLE_ENTRY_TYPE_BINARY;
   596	
   597	                if (pRegEntry->len == 0)
   598	                {
   599	                    NV_PRINTF(LEVEL_WARNING,
   600	                                "Registry Key not sent to GSP-RM because it has 0 DataLength\n");
   601	                    break;
   602	                }
   603	                pEntry->length   = pRegEntry->len;
   604	                pEntry->data     = dataOffset;
   605	                portMemCopy(&pByte[dataOffset], pEntry->length,
   606	                            pRegEntry->pdata, pRegEntry->len);
   607	                dataOffset += pRegEntry->len;
   608	                break;
   609	
   610	            default:
   611	                // We should never get here.
   612	                pEntry->type   = REGISTRY_TABLE_ENTRY_TYPE_UNKNOWN;
   613	                pEntry->length = 0;
   614	                pEntry->data   = 0;
   615	                DBG_BREAKPOINT();
   616	                break;
   617	        }
   618	
   619	        pRegEntry = pRegEntry->next;
   620	        entryIndex++;
   621	    }
   622	
   623	    *pEntryIndex = entryIndex;
   624	    *pDataOffset = dataOffset;
   625	    return nvStatus;
   626	}
   627	
   628	// Package registry entries
   629	NV_STATUS RmPackageRegistry(
   630	    nv_state_t            *nv,
   631	    PACKED_REGISTRY_TABLE *pRegTable,
   632	    NvU32                 *pSize
   633	)
   634	{
   635	    nv_priv_t             *nvp             = NV_GET_NV_PRIV(nv);
   636	    nv_reg_entry_t        *pLocalRegistry  = NULL;
   637	    NV_STATUS              nvStatus        = NV_OK;
   638	    NvU32                  totalSize;
   639	    NvU32                  numEntries;
   640	
   641	    if (pSize == NULL)
   642	        return NV_ERR_INVALID_ARGUMENT;
   643	
   644	    // Use the local (per-device) registry if we have one.
   645	    if (nvp != NULL)
   646	        pLocalRegistry = nvp->pRegistry;
   647	
   648	    numEntries = 0;
   649	    totalSize  = NV_OFFSETOF(PACKED_REGISTRY_TABLE, entries);
   650	
   651	    // Count the number of global entries and total size.
   652	    regCountEntriesAndSize(&numEntries, &totalSize, the_registry);
   653	
   654	    // Count the number of local entries and total size.
   655	    regCountEntriesAndSize(&numEntries, &totalSize, pLocalRegistry);
   656	
   657	    // Add table record size into total size.
   658	    totalSize += sizeof(PACKED_REGISTRY_ENTRY) * numEntries;
   659	
   660	    //
   661	    // If this function is called to only compute total size of registry table,
   662	    // then we are done here.
   663	    //
   664	    if (pRegTable == NULL)
   665	    {
   666	        *pSize = totalSize;
   667	        return NV_OK;
   668	    }
   669	
   670	    // Return warning if there are no registry entries.
   671	    if (numEntries == 0)
   672	        return NV_WARN_NOTHING_TO_DO;
   673	
   674	    if (totalSize > *pSize)
   675	    {
   676	        NV_PRINTF(LEVEL_ERROR, "Registry entries overflow RPC record\n");
   677	        return NV_ERR_BUFFER_TOO_SMALL;
   678	    }
   679	
   680	    // Fill in our new structure with the first pass (counting) values.
   681	    pRegTable->size       = totalSize;
   682	    *pSize                = totalSize;
   683	    pRegTable->numEntries = numEntries;
   684	
   685	    // Offset of first byte after the registry entry table.
   686	    totalSize  = NV_OFFSETOF(PACKED_REGISTRY_TABLE, entries) +
   687	                 (sizeof(PACKED_REGISTRY_ENTRY) * numEntries);
   688	
   689	    // Starting index in the registry entry table.
   690	    numEntries = 0;
   691	
   692	    // Walk the global registry and copy the data.
   693	    nvStatus = regCopyEntriesToPackedBuffer(pRegTable,
   694	        the_registry, &numEntries, &totalSize);
   695	
   696	    // Walk the local registry and copy the data.
   697	    if (nvStatus == NV_OK)
   698	    {
   699	        nvStatus = regCopyEntriesToPackedBuffer(pRegTable,
   700	            pLocalRegistry, &numEntries, &totalSize);
   701	    }
   702	
   703	    // Sanity check second pass against first pass.
   704	    if ((numEntries != pRegTable->numEntries) || (totalSize != pRegTable->size))
   705	    {
   706	        NV_PRINTF(LEVEL_ERROR, "First/second pass mismatch\n");
   707	        nvStatus = NV_ERR_INVALID_STATE;
   708	    }
   709	
   710	    return nvStatus;
   711	}
   712	

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '285,535p'; nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '5380,5420p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   285	 *   ---------------------------- <- gspFwOffset
   286	 *   | GSP FW (WPR) HEAP        |
   287	 *   ---------------------------- <- gspFwHeapOffset
   288	 *   | ACR-placed metadata      |
   289	 *   | (struct GspFwWprMeta)    |
   290	 *   ---------------------------- <- gspFwWprStart (128K aligned)
   291	 *   | WPR and LSB Header       |
   292	 *   ---------------------------- <- WPR2 Start
   293	 *   | GSP FW (non-WPR) HEAP    |
   294	 *   ---------------------------- <- nonWprHeapOffset, gspFwRsvdStart
   295	 *
   296	 * @param       pGpu          GPU object pointer
   297	 * @param       pKernelGsp    KernelGsp object pointer
   298	 * @param       pGspFw        Pointer to GSP-RM fw image.
   299	 * @param       pFbRegionInfo Pointer to fb region table to fill in.
   300	 */
   301	NV_STATUS
   302	kgspPopulateWprMeta_GH100
   303	(
   304	    OBJGPU         *pGpu,
   305	    KernelGsp      *pKernelGsp,
   306	    GSP_FIRMWARE   *pGspFw
   307	)
   308	{
   309	    GspFwWprMeta        *pWprMeta = pKernelGsp->pWprMeta;
   310	    RM_RISCV_UCODE_DESC *pRiscvDesc = pKernelGsp->pGspRmBootUcodeDesc;
   311	
   312	    ct_assert(sizeof(*pWprMeta) == 256);
   313	
   314	    NV_ASSERT_OR_RETURN(IS_GSP_CLIENT(pGpu), NV_ERR_NOT_SUPPORTED);
   315	
   316	    NV_ASSERT_OR_RETURN(pKernelGsp->pGspRmBootUcodeImage != NULL, NV_ERR_INVALID_STATE);
   317	    NV_ASSERT_OR_RETURN(pKernelGsp->gspRmBootUcodeSize != 0, NV_ERR_INVALID_STATE);
   318	    NV_ASSERT_OR_RETURN(pRiscvDesc != NULL, NV_ERR_INVALID_STATE);
   319	
   320	    //
   321	    // We send these to FSP as the size to reserve above FRTS.
   322	    // The actual offsets get filled in by ACR ucode when it sets up WPR2.
   323	    //
   324	    pWprMeta->vgaWorkspaceSize = 128 * 1024;
   325	    pWprMeta->pmuReservedSize = kpmuReservedMemorySizeGet(GPU_GET_KERNEL_PMU(pGpu));
   326	
   327	    // Physical address and size of GSP-FMC ucode in system memory
   328	    pWprMeta->sizeOfBootloader = pKernelGsp->gspRmBootUcodeSize;
   329	    pWprMeta->sysmemAddrOfBootloader =
   330	        memdescGetPhysAddr(pKernelGsp->pGspRmBootUcodeMemdesc, AT_GPU, 0);
   331	
   332	    // Physical address and size of GSP-RM firmware in system memory
   333	    pWprMeta->sizeOfRadix3Elf = pGspFw->imageSize;
   334	    pWprMeta->sysmemAddrOfRadix3Elf =
   335	        memdescGetPhysAddr(pKernelGsp->pGspUCodeRadix3Descriptor, AT_GPU, 0);
   336	
   337	    // Set necessary info from the GSP-FMC desc
   338	    pWprMeta->bootloaderCodeOffset = pRiscvDesc->monitorCodeOffset;
   339	    pWprMeta->bootloaderDataOffset = pRiscvDesc->monitorDataOffset;
   340	    pWprMeta->bootloaderManifestOffset = pRiscvDesc->manifestOffset;
   341	
   342	    if (pKernelGsp->pSignatureMemdesc != NULL)
   343	    {
   344	        pWprMeta->sysmemAddrOfSignature = memdescGetPhysAddr(pKernelGsp->pSignatureMemdesc, AT_GPU, 0);
   345	        pWprMeta->sizeOfSignature = memdescGetSize(pKernelGsp->pSignatureMemdesc);
   346	    }
   347	
   348	    // The non-WPR heap lives in front of the WPR region
   349	    pWprMeta->nonWprHeapSize = kgspGetNonWprHeapSize(pGpu, pKernelGsp);
   350	
   351	    //
   352	    // The WPR heap size (gspFwHeapSize) is variable to also get any padding needed
   353	    // in the carveout to align the WPR start. This is a minimum size request to
   354	    // the GSP-FMC.
   355	    //
   356	    // We won't know the exact size of everything that comes after the heap until
   357	    // after the GSP-FMC lays it all out during boot. At any rate, this value isn't
   358	    // needed on Hopper+, since the GSP-FMC can scrub/unlock anything we would need
   359	    // before GSP-RM boots, so we pass 0 to allow the heap to extend outside the
   360	    // pre-scrubbed area at the end of FB, if needed.
   361	    //
   362	    pWprMeta->gspFwHeapSize = kgspGetFwHeapSize(pGpu, pKernelGsp, 0, 0);
   363	
   364	    // Fill in the FRTS size
   365	    pWprMeta->frtsSize = kgspGetFrtsSize_HAL(pGpu, pKernelGsp);
   366	
   367	    // Number of VF partitions allocating sub-heaps from the WPR heap
   368	    pWprMeta->gspFwHeapVfPartitionCount =
   369	        pGpu->bVgpuGspPluginOffloadEnabled ? kgspVgpuNumVgpuPartitions_HAL(pGpu, pKernelGsp) : 0;
   370	
   371	    // CrashCat queue (if allocated in sysmem)
   372	    KernelCrashCatEngine *pKernelCrashCatEng = staticCast(pKernelGsp, KernelCrashCatEngine);
   373	    MEMORY_DESCRIPTOR *pCrashCatQueueMemDesc = kcrashcatEngineGetQueueMemDesc(pKernelCrashCatEng);
   374	    if (pCrashCatQueueMemDesc != NULL)
   375	    {
   376	        NV_ASSERT_CHECKED(memdescGetAddressSpace(pCrashCatQueueMemDesc) == ADDR_SYSMEM);
   377	        pWprMeta->sysmemAddrOfCrashReportQueue = memdescGetPhysAddr(pCrashCatQueueMemDesc, AT_GPU, 0);
   378	        pWprMeta->sizeOfCrashReportQueue = (NvU32)memdescGetSize(pCrashCatQueueMemDesc);
   379	    }
   380	
   381	    // Fill in the meta-metadata
   382	    pWprMeta->revision = GSP_FW_WPR_META_REVISION;
   383	    pWprMeta->magic = GSP_FW_WPR_META_MAGIC;
   384	
   385	    if (gpuIsCCMultiGpuProtectedPcieModeEnabled(pGpu))
   386	    {
   387	        pWprMeta->flags |= GSP_FW_FLAGS_PPCIE_ENABLED;
   388	    }
   389	    else
   390	    {
   391	        pWprMeta->flags &= ~GSP_FW_FLAGS_PPCIE_ENABLED;
   392	    }
   393	
   394	    return NV_OK;
   395	}
   396	
   397	static GSP_DMA_TARGET _kgspMemdescToDmaTarget
   398	(
   399	    MEMORY_DESCRIPTOR *pMemDesc
   400	)
   401	{
   402	    switch (memdescGetAddressSpace(pMemDesc))
   403	    {
   404	        case ADDR_SYSMEM:
   405	            return (NV_MEMORY_CACHED == memdescGetCpuCacheAttrib(pMemDesc)) ? GSP_DMA_TARGET_COHERENT_SYSTEM
   406	                                                                            : GSP_DMA_TARGET_NONCOHERENT_SYSTEM;
   407	        case ADDR_FBMEM:
   408	            return GSP_DMA_TARGET_LOCAL_FB;
   409	        default:
   410	            return GSP_DMA_TARGET_COUNT;
   411	    }
   412	}
   413	
   414	/*!
   415	 * @brief Creates and populates the GSP-FMC/ACR arguments for booting GSP-RM.
   416	 */
   417	NV_STATUS
   418	kgspSetupGspFmcArgs_GH100
   419	(
   420	    OBJGPU *pGpu,
   421	    KernelGsp *pKernelGsp,
   422	    KernelGspBootMode bootMode
   423	)
   424	{
   425	    NV_ASSERT_OR_RETURN(IS_GSP_CLIENT(pGpu), NV_ERR_NOT_SUPPORTED);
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
  5380	
  5381	    portMemSet(&pGspArgs->profilerArgs, 0, sizeof(pGspArgs->profilerArgs));
  5382	
  5383	    if (pKernelGsp->pProfilerSamples != NULL &&
  5384	        pKernelGsp->pProfilerSamplesMD != NULL)
  5385	    {
  5386	        pGspArgs->profilerArgs.pa = memdescGetPhysAddr(pKernelGsp->pProfilerSamplesMD, AT_GPU, 0);
  5387	        pGspArgs->profilerArgs.size = memdescGetSize(pKernelGsp->pProfilerSamplesMD);
  5388	    }
  5389	
  5390	    if (pGpu->pGpuArch->bGpuArchIsZeroFb)
  5391	    {
  5392	        pGspArgs->sysmemHeapArgs.pa = memdescGetPhysAddr(pKernelGsp->pSysmemHeapDescriptor, AT_GPU, 0);
  5393	        pGspArgs->sysmemHeapArgs.size = pKernelGsp->pSysmemHeapDescriptor->Size;
  5394	    }
  5395	    else
  5396	    {
  5397	        pGspArgs->sysmemHeapArgs.pa = 0;
  5398	        pGspArgs->sysmemHeapArgs.size = 0;
  5399	    }
  5400	
  5401	    // Setup the rm state monitor buffer arguments
  5402	    portMemSet(&pGspArgs->rmStateMonitorBufferArgs, 0, sizeof(pGspArgs->rmStateMonitorBufferArgs));
  5403	
  5404	    if (pKernelGsp->pRmStateMonitorBuffer != NULL &&
  5405	        pKernelGsp->pRmStateMonitorBufferMD != NULL)
  5406	    {
  5407	        pGspArgs->rmStateMonitorBufferArgs.pa = memdescGetPhysAddr(pKernelGsp->pRmStateMonitorBufferMD, AT_GPU, 0);
  5408	        pGspArgs->rmStateMonitorBufferArgs.size = memdescGetSize(pKernelGsp->pRmStateMonitorBufferMD);
  5409	    }
  5410	}
  5411	
  5412	/*!
  5413	 * Prepare boot binary image for GSP-RM boot.
  5414	 *
  5415	 * @return NV_OK if boot binary image prepared successfully.
  5416	 *         Appropriate NV_ERR_xxx value otherwise.
  5417	 */
  5418	NV_STATUS
  5419	kgspPrepareBootBinaryImage_IMPL
  5420	(

exec
/bin/bash -lc "grep -nEi 'fw_heap_sizes_595|prepare_gsp_boot\\(|pmu_reserved|frts_size' src/nvidia/src/gpu/gsp_transport.rs | head -30; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2718,2744p'; nl -ba kernel-open/nvidia/pci_adapter.c | grep -A58 'int nv_rs_pci_host_info'; nl -ba reports/blackwell-gb202-r595-attempt-serial.log | grep -Ei '00:03.0.*(BAR |\\[10de|PCIe)|root bus|PCI host bridge|BAR .*failed' | head -30; file /usr/bin/busybox target/vm/vmlinuz; ls -lh target/vm-gb202-oracle" in /mnt/6tb/nvdriver
 succeeded in 0ms:
757:pub fn prepare_gsp_boot(
801:    let frts_size: u64 = if abi == GspAbiVersion::R595
814:        crate::gpu::gsp_boot_r595::fw_heap_sizes_595(fw_family, cfg.fb_size)
830:                frts_size,
855:            let pmu_reserved_size = if abi == GspAbiVersion::R595 {
861:                    crate::gpu::gsp_fsp::PMU_RESERVED_SELF_INIT as u32 // 0x192_0000 fits
875:                pmu_reserved_size,
887:                frts_size,
1095:    let plan = prepare_gsp_boot(fw_bytes, cfg, wpr_meta_out, abi)?;
1334:        let plan = prepare_gsp_boot(&elf, &cfg, &mut wpr_meta, GspAbiVersion::R580)
1973:        prepare_gsp_boot(&elf, &cfg, &mut m, GspAbiVersion::R595).unwrap();
1976:        assert_eq!(m.pmu_reserved_size, 0x192_0000);
1978:        assert_eq!(m.frts_size, 0x10_0000);
1987:            prepare_gsp_boot(&elf, &cfg, &mut GspFwWprMeta::zeroed(), GspAbiVersion::R595),
1991:        prepare_gsp_boot(&elf580, &cfg, &mut m580, GspAbiVersion::R580).unwrap();
1992:        assert_eq!(m580.pmu_reserved_size, 0x40_0000);
  2718	        .map_err(status_errno)?;
  2719	        let state = ws.as_mut();
  2720	        let payload = payload_boot_dma(state)?;
  2721	        let wpr = state.r595_wpr.as_ref().ok_or(-12)?;
  2722	        let cfg = GspBootConfig {
  2723	            boot_id,
  2724	            fb_size,
  2725	            wpr_meta_dma: wpr.mapping.address,
  2726	            radix3_elf_dma: payload.0,
  2727	            bootloader_dma: payload.3 .0,
  2728	            bootloader_size: payload.3 .1,
  2729	            signature_dma: payload.1,
  2730	            crash_report_dma: payload.2,
  2731	            crash_report_size: gsp_transport::GSP_CRASH_REPORT_BYTES as u32,
  2732	            ring_pages: GSP_RING_PAGES,
  2733	            max_poll_iters: GSP_BOOT_POLL_ITERS,
  2734	            confidential_compute: false,
  2735	        };
  2736	        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
  2737	            .map_err(status_errno)?;
  2738	        state
  2739	            .wpr_meta
  2740	            .write_le_bytes(&mut state.wpr_bytes)
  2741	            .ok_or(-22)?;
  2742	        unsafe { dma.write_backing(&wpr.backing, 0, &state.wpr_bytes) }.map_err(|e| e.0)?;
  2743	        dma.flush_backing(&wpr.backing).map_err(|e| e.0)?;
  2744	        unsafe { nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 2) };
   604	int nv_rs_pci_host_info(struct nv_rs_pci *p, struct nv_rs_host_pci_info *out)
   605	{
   606	    struct pci_dev *d;
   607	    u32 v = 0;
   608	    if (!p || !out) return -EINVAL;
   609	    if (nv_rs_pci_is_removed(p)) return -ENODEV;
   610	    d = p->pdev;
   611	    memset(out, 0, sizeof(*out));
   612	    /* nv->bars[NV_GPU_BAR_INDEX_{REGS,FB,IMEM}].cpu_address as nv_pci_probe fills them:
   613	     * REGS is the first valid memory BAR; FB and IMEM are the following valid memory BARs
   614	     * from OS BAR 1 on (a 64-bit BAR's upper half is empty, hence invalid, and skipped;
   615	     * I/O BARs are skipped). NV_PCI_RESOURCE_VALID: non-zero start and size. */
   616	    {
   617	        u64 *dst[3] = { &out->bar0, &out->bar1, &out->bar2 };
   618	        unsigned int i, j = 0;
   619	#define NV_RS_BAR_OK(n) (pci_resource_start(d, n) != 0 && pci_resource_len(d, n) != 0 && \
   620	                         (pci_resource_flags(d, n) & PCI_BASE_ADDRESS_SPACE) == \
   621	                             PCI_BASE_ADDRESS_SPACE_MEMORY)
   622	        for (i = 0; i < PCI_STD_NUM_BARS; i++) {
   623	            if (NV_RS_BAR_OK(i)) {
   624	                out->bar0 = pci_resource_start(d, i);
   625	                break;
   626	            }
   627	        }
   628	        for (i = 0, j = 0; i < PCI_STD_NUM_BARS && j < 3; i++) {
   629	            if (j == 0) { j++; continue; } /* REGS slot, as in nv_pci_probe */
   630	            if (NV_RS_BAR_OK(i))
   631	                *dst[j++] = pci_resource_start(d, i);
   632	        }
   633	#undef NV_RS_BAR_OK
   634	    }
   635	    out->bar0_is_64bit = !!(pci_resource_flags(d, 0) & PCI_BASE_ADDRESS_MEM_TYPE_64);
   636	    out->max_user_va = TASK_SIZE;
   637	    out->page_size = PAGE_SIZE;
   638	    out->domain = pci_domain_nr(d->bus);
   639	    out->bus = d->bus->number;
   640	    out->slot = PCI_SLOT(d->devfn);
   641	    out->vendor = d->vendor;
   642	    out->device = d->device;
   643	    out->subsystem_vendor = d->subsystem_vendor;
   644	    out->subsystem_device = d->subsystem_device;
   645	    out->revision = d->revision;
   646	    if (pcie_capability_read_dword(d, PCI_EXP_LNKCAP, &v) == 0) out->link_cap = v;
   647	    v = 0;
   648	    /* NV_PF0_DEVICE_CONTROL_2 is the DEVCTL2/DEVSTA2 dword. */
   649	    if (pcie_capability_read_dword(d, PCI_EXP_DEVCTL2, &v) == 0) out->device_control2 = v;
   650	    v = 0;
   651	    /* pcie_has_flr() is not exported; its core test is DEVCAP.FLR. */
   652	    if (pcie_capability_read_dword(d, PCI_EXP_DEVCAP, &v) == 0)
   653	        out->flr_supported = !!(v & PCI_EXP_DEVCAP_FLR);
   654	    out->is_primary = (vga_default_device() == d);
   655	#ifdef CONFIG_X86
   656	    out->kvm_guest = hypervisor_is_type(X86_HYPER_KVM);
   657	#endif
   658	    return 0;
   659	}
   660	#else
   661	int nv_rs_pci_host_info(struct nv_rs_pci *p, struct nv_rs_host_pci_info *out)
   662	{
   663	    (void)p; (void)out;
   664	    return -ENODEV;
   665	}
   666	#endif
   232	[    0.184369] PCI host bridge to bus 0000:00
   233	[    0.184371] pci_bus 0000:00: root bus resource [io  0x0000-0x0cf7 window]
   234	[    0.184372] pci_bus 0000:00: root bus resource [io  0x0d00-0xffff window]
   235	[    0.184372] pci_bus 0000:00: root bus resource [mem 0x000a0000-0x000bffff window]
   236	[    0.184373] pci_bus 0000:00: root bus resource [mem 0x80000000-0xafffffff window]
   237	[    0.184373] pci_bus 0000:00: root bus resource [mem 0xc0000000-0xfebfffff window]
   238	[    0.184374] pci_bus 0000:00: root bus resource [mem 0xe0000000000-0xe7fffffffff window]
   239	[    0.184375] pci_bus 0000:00: root bus resource [bus 00-ff]
   253	[    0.185899] pci 0000:00:03.0: [10de:2bb1] type 00 class 0x030000 conventional PCI endpoint
   254	[    0.187823] pci 0000:00:03.0: BAR 0 [mem 0xf8000000-0xfbffffff]
   255	[    0.187899] pci 0000:00:03.0: BAR 1 [mem 0xe0000000000-0xe1fffffffff 64bit pref]
   256	[    0.187899] pci 0000:00:03.0: BAR 3 [mem 0xe2000000000-0xe2001ffffff 64bit pref]
   257	[    0.187899] pci 0000:00:03.0: BAR 5 [io  0xc000-0xc07f]
/usr/bin/busybox:  ELF 64-bit LSB executable, x86-64, version 1 (GNU/Linux), statically linked, BuildID[sha1]=45585fa7eea9146e74dd8d23ba506c66b4d1b809, for GNU/Linux 3.2.0, stripped
target/vm/vmlinuz: Linux kernel x86 boot executable, bzImage, version 7.0.0-44-generic (buildd@lcy02-amd64-068) #44-Ubuntu SMP PREEMPT_DYNAMIC Fri Nov  6 02:38:04 UTC 2026, RO-rootFS, Normal VGA, setup size 512*39, syssize 0x108820, jump 0x26c 0x8cd88ec0fc8cd239 instruction, protocol 2.15, from protected-mode code at offset 0x2cc 0x104eb74 bytes ZST compressed, relocatable, handover offset 0x107b9b0, legacy 64-bit entry point, can be above 4G, 32-bit EFI handoff entry point, 64-bit EFI handoff entry point, EFI kexec boot support, xloadflags bit 5, max cmdline size 2047, init_size 0x44c2000
total 77M
-rw-rw-r-- 1 darask darask  77M Dec  4 12:25 initramfs.cpio.gz
-rw-rw-r-- 1 darask darask   65 Dec  4 12:25 module.sha256
drwxrwxr-x 8 darask darask 4.0K Dec  4 12:25 root

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/vgpu/rpc.c | sed -n '2070,2137p;10768,10883p'; grep -RInE 'virtualConfigBits\\s*(\\|?=)|bIsPassthru\\s*=' src/nvidia/{src,arch} | head -80" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
  2070	    NvU32      remainingSize = bufSize;
  2071	    NvU32      recordCount   = 0;
  2072	
  2073	    // should not be called in broadcast mode
  2074	    NV_ASSERT_OR_RETURN(!gpumgrGetBcEnabledStatus(pGpu), NV_ERR_INVALID_STATE);
  2075	
  2076	    // Copy the initial buffer
  2077	    entryLength = NV_MIN(bufSize, pRpc->maxRpcSize);
  2078	
  2079	    if ((NvU8 *)vgpu_rpc_message_header_v != pBuf8)
  2080	        portMemCopy(vgpu_rpc_message_header_v, entryLength, pBuf8, entryLength);
  2081	
  2082	    // Set the correct length for this queue entry.
  2083	    vgpu_rpc_message_header_v->length = entryLength;
  2084	
  2085	    nvStatus = rpcSendMessage(pGpu, pRpc, &lastSequence);
  2086	    if (nvStatus != NV_OK)
  2087	    {
  2088	        NV_PRINTF(LEVEL_ERROR, "rpcSendMessage failed with status 0x%08x for fn %d!\n",
  2089	                  nvStatus, expectedFunc);
  2090	        NV_ASSERT(0);
  2091	        //
  2092	        // It has been observed that returning NV_ERR_BUSY_RETRY in a bad state (RPC
  2093	        // buffers full and not being serviced) can make things worse, i.e. turn RPC
  2094	        // failures into app hangs such that even nvidia-bug-report.sh gets stuck.
  2095	        // Avoid this for now while still returning the correct error in other cases.
  2096	        //
  2097	        return (nvStatus == NV_ERR_BUSY_RETRY) ? NV_ERR_GENERIC : nvStatus;
  2098	    }
  2099	    remainingSize -= entryLength;
  2100	    pBuf8   += entryLength;
  2101	
  2102	    // Copy the remaining buffers
  2103	    entryLength = pRpc->maxRpcSize - sizeof(rpc_message_header_v);
  2104	    while (remainingSize != 0)
  2105	    {
  2106	        if (entryLength > remainingSize)
  2107	            entryLength = remainingSize;
  2108	
  2109	        if (gpuIsCCFeatureEnabled(pGpu))
  2110	        {
  2111	            // Zero out the entire RPC message header to clear the state of previous chunk.
  2112	            portMemSet(vgpu_rpc_message_header_v, 0, sizeof(rpc_message_header_v));
  2113	        }
  2114	
  2115	        portMemCopy(rpc_message, entryLength, pBuf8, entryLength);
  2116	
  2117	        // Set the correct length for this queue entry.
  2118	        vgpu_rpc_message_header_v->length   = entryLength + sizeof(rpc_message_header_v);
  2119	        vgpu_rpc_message_header_v->function = NV_VGPU_MSG_FUNCTION_CONTINUATION_RECORD;
  2120	
  2121	        nvStatus = rpcSendMessage(pGpu, pRpc, &lastSequence);
  2122	        if (nvStatus != NV_OK)
  2123	        {
  2124	            NV_PRINTF(LEVEL_ERROR,
  2125	                      "rpcSendMessage failed with status 0x%08x for fn %d continuation record (remainingSize=0x%x)!\n",
  2126	                      nvStatus, expectedFunc, remainingSize);
  2127	            NV_ASSERT(0);
  2128	            //
  2129	            // It has been observed that returning NV_ERR_BUSY_RETRY in a bad state (RPC
  2130	            // buffers full and not being serviced) can make things worse, i.e. turn RPC
  2131	            // failures into app hangs such that even nvidia-bug-report.sh gets stuck.
  2132	            // Avoid this for now while still returning the correct error in other cases.
  2133	            //
  2134	            return (nvStatus == NV_ERR_BUSY_RETRY) ? NV_ERR_GENERIC : nvStatus;
  2135	        }
  2136	
  2137	        remainingSize -= entryLength;
 10768	 */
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
 10863	            pRegTable = (PACKED_REGISTRY_TABLE *)&rpc_message;
 10864	        }
 10865	
 10866	        portMemCopy(pRegTable, regTableSize, pKernelGsp->pRegTable, regTableSize);
 10867	
 10868	        if (largeRpcBuffer != NULL)
 10869	        {
 10870	            status = _issueRpcAsyncLarge(pGpu, pRpc, totalSize, largeRpcBuffer);
 10871	        }
 10872	        else
 10873	        {
 10874	            vgpu_rpc_message_header_v->length = totalSize;
 10875	            status = _issueRpcAsync(pGpu, pRpc);
 10876	        }
 10877	
 10878	        portMemFree(largeRpcBuffer);
 10879	    }
 10880	
 10881	    return status;
 10882	}
 10883	
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:4474:        pGpu->virtualConfigBits =
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4495:    rpcInfo->virtualConfigBits        = pGpu->virtualConfigBits;
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4496:    rpcInfo->bIsPassthru              = pGpu->bIsPassthru;
src/nvidia/src/kernel/gpu/gpu.c:4373:                pGpu->bIsPassthru = NV_FALSE;
src/nvidia/src/kernel/gpu/gpu.c:4880:        pGpu->bIsPassthru = NV_TRUE;

exec
/bin/bash -lc "grep -RInE 'REGISTRY_TABLE_ENTRY_TYPE_DWORD|SET_REGISTRY.*(73|0x49)|CONTINUATION_RECORD.*(71|0x47)|GSP_SET_SYSTEM_INFO.*(72|0x48)' src/{common,nvidia} | head -32; grep -RInE 'RMSecBusResetEnable|NV_REG_STR_RM_SEC_BUS_RESET_ENABLE|RMForcePcieConfigSave' src/nvidia/arch/nvalloc/unix; grep -nE 'NV_PCI|PCIe|PCIEXPRESS' src/nvidia/src/kernel/platform/chipset/chipset.c | tail -32" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 5ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/inc/kernel/vgpu/rpc_global_enums.h:81:    X(RM, CONTINUATION_RECORD,                                    71)
src/nvidia/inc/kernel/vgpu/rpc_global_enums.h:82:    X(RM, GSP_SET_SYSTEM_INFO,                                    72)
src/nvidia/inc/kernel/vgpu/rpc_global_enums.h:83:    X(RM, SET_REGISTRY,                                           73)
src/nvidia/arch/nvalloc/unix/src/registry.c:586:                pEntry->type   = REGISTRY_TABLE_ENTRY_TYPE_DWORD;
src/nvidia/generated/g_os_nvoc.h:242:#define REGISTRY_TABLE_ENTRY_TYPE_DWORD    1
src/nvidia/arch/nvalloc/unix/src/osinit.c:2751:    osWriteRegistryDword(pGpu, "RMSecBusResetEnable", 1);
src/nvidia/arch/nvalloc/unix/src/osinit.c:2752:    osWriteRegistryDword(pGpu, "RMForcePcieConfigSave", 1);
272:    // See bug 1547160 comment#17 for more details (dGPU connected with Tegra device through PCIe).
274:    // Tegra iGPUs and PCIe-RC. Tegra iGPUs are directly connected to endpoint.

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_transport.rs | sed -n '758,901p'; grep -n -E 'fn request|HEADER_VERSION|SIGNATURE|RESULT_PENDING' src/nvidia/src/gpu/gsp_rpc.rs | head -40; nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | grep -Ei 'skip|TODO|stock|missing|unsupported|not |clocks|interrupt|reset' | head -75; cat target/vm-gb202-oracle/module.sha256; modinfo target/vm-gb202-oracle/root/nvidia.ko | grep -E 'firmware:|depends:|vermagic:|version:' | head -12" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   758	    fw_bytes: &[u8],
   759	    cfg: &GspBootConfig,
   760	    wpr_meta_out: &mut GspFwWprMeta,
   761	    abi: GspAbiVersion,
   762	) -> Result<GspBootPlan, NvStatus> {
   763	    let profile = cfg.boot_id.profile().ok_or(NvStatus::NOT_SUPPORTED)?;
   764	    if !profile.family.uses_gsp_rm() || !profile.gsp_supported {
   765	        return Err(NvStatus::NOT_SUPPORTED);
   766	    }
   767	    if abi == GspAbiVersion::R595 && profile.family == ArchFamily::Rubin {
   768	        return Err(NvStatus::NOT_SUPPORTED); // no Rubin in 595
   769	    }
   770	    let fw_family = GspFirmwareChipFamily::from_boot_id(&cfg.boot_id);
   771	    if fw_family == GspFirmwareChipFamily::Null {
   772	        return Err(NvStatus::NOT_SUPPORTED);
   773	    }
   774	    let bootloader = if abi == GspAbiVersion::R595 {
   775	        crate::gpu::gsp_ucode::r595_bootloader_for(fw_family)
   776	    } else {
   777	        crate::gpu::gsp_ucode::bootloader_for(fw_family)
   778	    };
   779	    // R595: `kgspPrepareBootBinaryImage` requires the image and its descriptor, and the
   780	    // WPR meta's size comes from the staged image itself. Refuse a missing image or a
   781	    // caller size that does not match it instead of publishing zero offsets.
   782	    if abi == GspAbiVersion::R595 {
   783	        let u = bootloader.ok_or(NvStatus::NOT_SUPPORTED)?;
   784	        if cfg.bootloader_size != u.image.len() as u64 {
   785	            return Err(NvStatus::INVALID_ARGUMENT);
   786	        }
   787	    }
   788	    let fw = GspFirmware::parse(fw_bytes).map_err(|_| NvStatus(0x25))?;
   789	    if !fw.validate_version_any(accepted_fw_versions(abi)) {
   790	        return Err(NvStatus(0x25)); // NV_ERR_INVALID_DATA
   791	    }
   792	    let fwimage = fw.fwimage().ok_or(NvStatus(0x25))?;
   793	    let signature = fw
   794	        .signature_for(&profile, cfg.confidential_compute)
   795	        .ok_or(NvStatus(0x25))?;
   796	    let fwimage_bytes = fwimage.len() as u64;
   797	    let signature_bytes = signature.len() as u64;
   798	    let radix3 = GspRadix3Layout::compute(fwimage_bytes).ok_or(NvStatus(0x5b))?;
   799	    // R595 `kgspGetFrtsSize_HAL`: `_b2b553` (0) on GA100, GB10B, GB20B and GB20C,
   800	    // `_TU102` (1 MiB) elsewhere. Other ABIs keep 1 MiB.
   801	    let frts_size: u64 = if abi == GspAbiVersion::R595
   802	        && (fw_family == GspFirmwareChipFamily::Ga100
   803	            || matches!(
   804	                (profile.family, profile.boot42_impl),
   805	                (ArchFamily::Blackwell1, 0xb) | (ArchFamily::Blackwell2, 0xb | 0xc)
   806	            )) {
   807	        0
   808	    } else {
   809	        0x10_0000
   810	    };
   811	    // R595 sizes the firmware heaps with 595's formula and per-chip HALs; the other ABIs
   812	    // keep their existing sizing.
   813	    let (gsp_fw_heap_size, non_wpr_heap_size) = if abi == GspAbiVersion::R595 {
   814	        crate::gpu::gsp_boot_r595::fw_heap_sizes_595(fw_family, cfg.fb_size)
   815	            .ok_or(NvStatus::NOT_SUPPORTED)?
   816	    } else {
   817	        (
   818	            calculate_wpr_heap_size(cfg.fb_size, 0, 64, 512, u32::MAX, 0, 0),
   819	            0x10_0000,
   820	        )
   821	    };
   822	
   823	    *wpr_meta_out = match profile.family {
   824	        ArchFamily::Turing | ArchFamily::Ampere | ArchFamily::Ada => {
   825	            let inp = Tu102WprInputs {
   826	                fb_size: cfg.fb_size,
   827	                vga_workspace_offset: None,
   828	                fb_cap_offset: None,
   829	                top_reserved_size: 0,
   830	                frts_size,
   831	                sysmem_addr_of_radix3_elf: cfg.radix3_elf_dma,
   832	                size_of_radix3_elf: fwimage_bytes,
   833	                sysmem_addr_of_bootloader: cfg.bootloader_dma,
   834	                size_of_bootloader: cfg.bootloader_size,
   835	                bootloader_code_offset: bootloader.map_or(0, |u| u64::from(u.code_offset)),
   836	                bootloader_data_offset: bootloader.map_or(0, |u| u64::from(u.data_offset)),
   837	                bootloader_manifest_offset: bootloader.map_or(0, |u| u64::from(u.manifest_offset)),
   838	                sysmem_addr_of_signature: cfg.signature_dma,
   839	                size_of_signature: signature_bytes,
   840	                non_wpr_heap_size,
   841	                gsp_fw_heap_size,
   842	                sysmem_addr_of_crash_report: cfg.crash_report_dma,
   843	                size_of_crash_report: cfg.crash_report_size,
   844	                vgpu_host: false,
   845	                boost_clocks: false,
   846	            };
   847	            init_wpr_meta_tu102(&inp).ok_or(NvStatus(0x25))?
   848	        }
   849	        ArchFamily::Hopper
   850	        | ArchFamily::Blackwell1
   851	        | ArchFamily::Blackwell2
   852	        | ArchFamily::Rubin => {
   853	            // R595: `kpmuReservedMemorySizeGet` — self-init PMU on GB100/GB102/GB11x and all
   854	            // GB20x (incl. GB20B/GB20C), none on GH100 or GB10B. Other ABIs keep 4 MiB.
   855	            let pmu_reserved_size = if abi == GspAbiVersion::R595 {
   856	                let self_init = matches!(
   857	                    (profile.family, profile.boot42_impl),
   858	                    (ArchFamily::Blackwell2, _) | (ArchFamily::Blackwell1, 0..=0xa | 0xc..)
   859	                );
   860	                if self_init {
   861	                    crate::gpu::gsp_fsp::PMU_RESERVED_SELF_INIT as u32 // 0x192_0000 fits
   862	                } else {
   863	                    0
   864	                }
   865	            } else {
   866	                0x40_0000
   867	            };
   868	            // R595: `memdescGetSize(pSignatureMemdesc)`, the 256-byte aligned allocation.
   869	            let size_of_signature = if abi == GspAbiVersion::R595 {
   870	                align_up(signature_bytes, GSP_SIGNATURE_DMA_ALIGN)
   871	            } else {
   872	                signature_bytes
   873	            };
   874	            let inp = Gh100WprInputs {
   875	                pmu_reserved_size,
   876	                sysmem_addr_of_radix3_elf: cfg.radix3_elf_dma,
   877	                size_of_radix3_elf: fwimage_bytes,
   878	                sysmem_addr_of_bootloader: cfg.bootloader_dma,
   879	                size_of_bootloader: cfg.bootloader_size,
   880	                bootloader_code_offset: bootloader.map_or(0, |u| u64::from(u.code_offset)),
   881	                bootloader_data_offset: bootloader.map_or(0, |u| u64::from(u.data_offset)),
   882	                bootloader_manifest_offset: bootloader.map_or(0, |u| u64::from(u.manifest_offset)),
   883	                sysmem_addr_of_signature: cfg.signature_dma,
   884	                size_of_signature,
   885	                non_wpr_heap_size,
   886	                gsp_fw_heap_size,
   887	                frts_size,
   888	                vf_partition_count: 0,
   889	                sysmem_addr_of_crash_report: cfg.crash_report_dma,
   890	                size_of_crash_report: cfg.crash_report_size,
   891	                sriov_enabled: false,
   892	            };
   893	            // `kgspPopulateWprMeta_GB10B` is bound for GB10B, GB20B and GB20C only.
   894	            if matches!(
   895	                (profile.family, profile.boot42_impl),
   896	                (ArchFamily::Blackwell1, 0xb) | (ArchFamily::Blackwell2, 0xb | 0xc)
   897	            ) {
   898	                init_wpr_meta_gb10b(&inp)
   899	            } else {
   900	                init_wpr_meta_gh100(&inp)
   901	            }
11:pub const RPC_HEADER_VERSION: u32 = 0x0300_0000;
13:pub const RPC_SIGNATURE: u32 = 0x4350_5256;
92:pub const MCTP_HEADER_VERSION_1: u32 = 0x1;
120:    (MCTP_HEADER_VERSION_1 & 0xf)
136:/// Extracts `MCTP_HEADER_VERSION` (bits `3:0`).
293:    pub const fn request(function: u32, payload_bytes: u32, sequence: u32, gfid: u32) -> Self {
295:            header_version: RPC_HEADER_VERSION,
296:            signature: RPC_SIGNATURE,
337:        if hdr.header_version != RPC_HEADER_VERSION {
340:        if hdr.signature != RPC_SIGNATURE {
459:    pub const fn request(command: u32, size: u32, sequence: u64, max_response_size: u32) -> Self {
598:    if mctp_header_version(mctp_hdr) != MCTP_HEADER_VERSION_1 as u8 {
     6	//! sysmem FRTS programming, COT fill) and `kgspBootstrap_GH100` (FMC error reset, COT send,
     8	//! active). Clock boost follows stock GSP-client RM: `kgspInitRm` queries the capability
    11	//! `RmBootGspRmWithBoostClocks` override is not set); FSP state destroy disables it
    12	//! ([`gb20x_disable_clock_boost`]). SPDM is not enabled on a non-CC boot.
    82	    /// staged buffers, so they must not be freed without a confirmed halt or a reset.
    85	    /// (MAILBOX0/1, RISC-V CPUCTL) must not be accessed (`_kgspLockdownReleasedOrFmcError`).
    89	/// Diagnostic value of a GSP register deliberately not read (target mask held by FSP).
   109	/// Evidence stock prints on these failures (`kfspDumpDebugState_GB100`,
   112	/// function-level reset before GSP can be started again (stock marks it for recovery).
   146	    /// FSP and PBUS scratch and HWCFG2 (which stock polls for the mask release itself) are
   193	            // A failed enable fails boot-command preparation, as in stock.
   217	        // kgspBootstrap_GH100: kgspFmcResetErrorCode, then kfspSendBootCommands (whose
   218	        // kfspResetGspFmcErrorCode_HAL binds to the generated no-op `_d44104` here).
   276	/// FMC has not consumed it yet (not an error code), so keep waiting.
   299	/// supported" (stock only logs it).
   334	/// `NV_PMC0_PRI_BASE` (0) + `NV_PMC_ZB_SCRATCH_RESET_2(4)` (gb100 `dev_boot_zb.h`);
   336	pub const NV_PMC_ZB_SCRATCH_RESET_2_CC: u32 = 0x580 + 4 * 4;
   347	/// this tree does not carry. Read-only. Not reproduced: `tmrSetCurrentTime` after the wait.
   353	    // An unreadable fuse (all ones / PRI error) must not pass as "production".
   360	    let cc = h.read32(NV_PMC_ZB_SCRATCH_RESET_2_CC)?;
   368	/// `PREINITIALIZED_WPR_REGION`), run where stock runs it: after the clock-boost query and
   372	    // A dead bus or PRI error is not a WPR2 address; refuse it too.
   389	/// `pTmr->sysTimerOffsetNs` is what `_kgspPrepareSystemInfo` publishes. `None` (stock's
   392	    // Hi-lo-hi read for a consistent 64-bit value. Bounded: stock loops until stable,
cc436bf66d9ffbb255e232418637f7413a66c9e75b56dc9c9724eefcb0ec146f
version:        595.99.02
firmware:       nvidia/595.99.02/gsp_tu10x.bin
firmware:       nvidia/595.99.02/gsp_ga10x.bin
srcversion:     919309EF6954372EFADD77E
depends:        
vermagic:       7.0.0-44-generic SMP preempt mod_unload modversions 

exec
/bin/bash -lc "grep -nE 'rpcWriteCommonHeader|header_version|rpc_result_private|cpuRmGfid' src/nvidia/src/kernel/vgpu/rpc.c | head -52; nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '4410,4510p'; nl -ba src/nvidia/src/kernel/gpu/gpu.c | sed -n '4335,4383p;4850,4905p'; nl -ba src/nvidia/src/kernel/platform/chipset/chipset.c | sed -n '720,787p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
3026:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_LOG, sizeof(rpc_log_v03_00) + length);
3365:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_FREE, sizeof(rpc_free_v03_00));
3387:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_ALLOC_ROOT, sizeof(rpc_alloc_root_v07_00));
3463:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_ALLOC_SHARE_DEVICE,
3494:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_ALLOC_MEMORY, sizeof(rpc_alloc_memory_v13_01));
3536:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_ALLOC_CHANNEL_DMA, sizeof(rpc_alloc_channel_dma_v1F_04));
3976:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_ALLOC_OBJECT, sizeof(rpc_alloc_object_v));
4032:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_ALLOC_OBJECT, sizeof(rpc_alloc_object_v));
4088:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_ALLOC_OBJECT, sizeof(rpc_alloc_object_v26_00));
4144:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_ALLOC_OBJECT, sizeof(rpc_alloc_object_v27_00));
4200:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_ALLOC_OBJECT, sizeof(rpc_alloc_object_v29_06));
4255:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_ALLOC_OBJECT, sizeof(rpc_alloc_object_v2B_04));
4310:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_ALLOC_OBJECT, sizeof(rpc_alloc_object_v2C_01));
4351:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_MAP_MEMORY_DMA, sizeof(rpc_map_memory_dma_v03_00));
4379:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_MAP_MEMORY_DMA, sizeof(rpc_map_memory_dma_v2C_05));
4408:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_UNMAP_MEMORY_DMA, sizeof(rpc_unmap_memory_dma_v03_00));
4428:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_UNMAP_MEMORY_DMA, sizeof(rpc_unmap_memory_dma_v2C_05));
4450:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_ALLOC_SUBDEVICE, sizeof(rpc_alloc_subdevice_v08_01));
4513:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_DUP_OBJECT, sizeof(rpc_dup_object_v03_00));
4547:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_IDLE_CHANNELS,
4605:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_ALLOC_EVENT, sizeof(rpc_alloc_event_v03_00));
4982:    status = rpcWriteCommonHeader(pGpu,
5010:    status = rpcWriteCommonHeader(pGpu,
5038:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_FB_GET_FS_INFO,
5071:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_FB_GET_FS_INFO,
5104:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_FB_GET_FS_INFO,
5137:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_GRMGR_GET_GR_FS_INFO,
5170:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_GRMGR_GET_GR_FS_INFO,
5210:    status = rpcWriteCommonHeader(pGpu,
5240:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_GET_TOTAL_HS_CREDITS,
5269:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_GET_HS_CREDITS,
5298:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_RESERVE_HES,
5325:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_RELEASE_HES,
5352:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_RESERVE_CCU_PROF,
5380:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_RELEASE_CCU_PROF,
5405:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_CMD_GET_CHIPLET_HS_CREDIT_POOL,
5438:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_CMD_GET_HS_CREDITS_MAPPING,
5473:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_SET_HS_CREDITS,
5501:    status = rpcWriteCommonHeader(pGpu, pRpc, NV_VGPU_MSG_FUNCTION_CTRL_PM_AREA_PC_SAMPLER,
5533:    status = rpcWriteCommonHeader(pGpu,
5666:    status = rpcWriteCommonHeader(pGpu,
5727:    status = rpcWriteCommonHeader(pGpu,
5756:    status = rpcWriteCommonHeader(pGpu,
5788:    status = rpcWriteCommonHeader(pGpu,
5820:    status = rpcWriteCommonHeader(pGpu,
5852:    status = rpcWriteCommonHeader(pGpu,
5884:    status = rpcWriteCommonHeader(pGpu,
5916:    status = rpcWriteCommonHeader(pGpu,
5948:    status = rpcWriteCommonHeader(pGpu,
5980:    status = rpcWriteCommonHeader(pGpu,
6012:    status = rpcWriteCommonHeader(pGpu,
6044:    status = rpcWriteCommonHeader(pGpu,
  4410	    }
  4411	
  4412	    // data32 now contains the second dword of the capability structure.
  4413	    version = (NvU8)DRF_VAL(_PCI, _VIRTUAL_P2P_APPROVAL_CAP_1, _VERSION,
  4414	                            data32);
  4415	    if (version != 0)
  4416	    {
  4417	        NV_PRINTF(LEVEL_WARNING,
  4418	                  "Unable to handle virtual P2P approval capability version %u on GPU%u\n",
  4419	                  version, gpuGetInstance(pGpu));
  4420	        return;
  4421	    }
  4422	
  4423	    pGpu->pciePeerClique.id = (NvU8)DRF_VAL(_PCI, _VIRTUAL_P2P_APPROVAL_CAP_1,
  4424	                                            _PEER_CLIQUE_ID, data32);
  4425	    pGpu->pciePeerClique.bValid = NV_TRUE;
  4426	
  4427	    NV_PRINTF(LEVEL_INFO,
  4428	              "Hypervisor has assigned GPU%u to peer clique %u\n",
  4429	              gpuGetInstance(pGpu), pGpu->pciePeerClique.id);
  4430	}
  4431	
  4432	static void
  4433	objClLoadPcieVirtualConfigBits(OBJGPU *pGpu)
  4434	{
  4435	    void *handle;
  4436	    NvU32 data32;
  4437	    NvU8  cap;
  4438	    NvU8  bus    = gpuGetBus(pGpu);
  4439	    NvU8  device = gpuGetDevice(pGpu);
  4440	    NvU32 domain = gpuGetDomain(pGpu);
  4441	    NvU32 offset = 0;
  4442	    NvU32 sig    = 0;
  4443	
  4444	    if (!IS_PASSTHRU(pGpu))
  4445	    {
  4446	        NV_PRINTF(LEVEL_INFO,
  4447	                  "Skipping non-pass-through GPU%u\n", gpuGetInstance(pGpu));
  4448	        return;
  4449	    }
  4450	
  4451	    handle = osPciInitHandle(domain, bus, device, 0, NULL, NULL);
  4452	
  4453	    //
  4454	    // Walk the list and find enable bits
  4455	    //
  4456	    cap = osPciReadByte(handle, PCI_CAPABILITY_LIST);
  4457	    while ((cap != 0) && (sig != NV_PCI_VIRTUAL_CONFIG_BITS_SIGNATURE))
  4458	    {
  4459	        offset = cap;
  4460	        data32 = osPciReadDword(handle, offset);
  4461	        cap = (NvU8)((data32 >> 8) & 0xFF);
  4462	
  4463	        if ((data32 & CAP_ID_MASK) != CAP_ID_VENDOR_SPECIFIC)
  4464	            continue;
  4465	
  4466	        sig = DRF_VAL(_PCI, _VIRTUAL_CONFIG_BITS_CAP_0, _SIG_LO, data32);
  4467	        data32 = osPciReadDword(handle, offset + 4);
  4468	        sig |= (DRF_VAL(_PCI, _VIRTUAL_CONFIG_BITS_CAP_1, _SIG_HI, data32) << 8);
  4469	    }
  4470	
  4471	    if (sig == NV_PCI_VIRTUAL_CONFIG_BITS_SIGNATURE)
  4472	    {
  4473	        // data32 now contains the second dword of the capability structure.
  4474	        pGpu->virtualConfigBits =
  4475	            (NvU16) DRF_VAL(_PCI, _VIRTUAL_CONFIG_BITS_CAP_1, _VALUE, data32);
  4476	
  4477	        NV_PRINTF(LEVEL_INFO,
  4478	                  "Hypervisor has specified config bits %u for GPU%u\n",
  4479	                  pGpu->virtualConfigBits, gpuGetInstance(pGpu));
  4480	    }
  4481	}
  4482	
  4483	/*!
  4484	 * @brief : Enable L0s and L1 support for GPU's upstream port
  4485	 * Refer Section 7.8.7. Link Control Register of PCIE Spec 3.
  4486	 * Note: This function is used for force enabling ASPM and shouldn't be used for normal driver operations
  4487	 */
  4488	NV_STATUS
  4489	clControlL0sL1LinkControlUpstreamPort_IMPL
  4490	(
  4491	    OBJGPU *pGpu,
  4492	    OBJCL  *pCl,
  4493	    NvBool  bEnable
  4494	)
  4495	{
  4496	    void  *handle              = pGpu->gpuClData.upstreamPort.addr.handle;
  4497	    NvU32 PCIECapPtr           = pGpu->gpuClData.upstreamPort.PCIECapPtr;
  4498	    NvU32 linkControlRegOffset = PCIECapPtr + 0x10;
  4499	    NvU16 regVal;
  4500	
  4501	    regVal = osPciReadWord(handle, linkControlRegOffset);
  4502	    if (regVal == 0xFFFF)
  4503	    {
  4504	        NV_PRINTF(LEVEL_ERROR,
  4505	                  "Link Control register read failed for upstream port\n");
  4506	        return NV_ERR_GENERIC;
  4507	    }
  4508	
  4509	    if(bEnable)
  4510	    {
  4335	        hypervisorDetection(pHypervisor, pOS);
  4336	
  4337	    gpumgrGetGpuAttachInfo(NULL, &gpuAttachMask);
  4338	    gpuInstance = 0;
  4339	
  4340	    config = GPU_REG_RD32(pGpu, NV_PMC_BOOT_1);
  4341	
  4342	    if (FLD_TEST_DRF(_PMC, _BOOT_1, _VGPU, _VF, config))
  4343	    {
  4344	        NV_ASSERT(pGpu->bIsVirtualWithSriov);
  4345	
  4346	        bIsVirtual = NV_TRUE;
  4347	        pGpu->bPipelinedPteMemEnabled = NV_TRUE;
  4348	    }
  4349	    else
  4350	    {
  4351	        bNoHostBridgeDetected = NV_FALSE;
  4352	    }
  4353	
  4354	    _setPlatformNoHostbridgeDetect(bNoHostBridgeDetected);
  4355	
  4356	    if (!pGpu->bSriovEnabled && !IS_VIRTUAL_WITH_SRIOV(pGpu))
  4357	    {
  4358	        pGpu->bWarBug200577889SriovHeavyEnabled = NV_FALSE;
  4359	    }
  4360	
  4361	    gpuSetupVirtualGuestOwnedHW(pHypervisor, pGpu);
  4362	
  4363	    // Checking if the VM is already vGPU enabled.
  4364	    // NMOS and vGPU cannot be simultaneously enabled on a VM.
  4365	    if (pGpu->bIsPassthru)
  4366	    {
  4367	        while ((pGpuTemp = gpumgrGetNextGpu(gpuAttachMask, &gpuInstance)) != NULL)
  4368	        {
  4369	            if (IS_VIRTUAL(pGpuTemp))
  4370	            {
  4371	                NV_PRINTF(LEVEL_ERROR,
  4372	                          "vGPU and Passthrough not supported simultaneously on the same VM.\n");
  4373	                pGpu->bIsPassthru = NV_FALSE;
  4374	                return NV_ERR_NOT_SUPPORTED;
  4375	            }
  4376	        }
  4377	    }
  4378	
  4379	    // Early detection at GPU creation time should be consistent to the real detection
  4380	    NV_ASSERT_OR_RETURN(pGpu->isVirtual == bIsVirtual, NV_ERR_INVALID_STATE);
  4381	
  4382	    return NV_OK;
  4383	}
  4850	    if (handle == NULL)
  4851	    {
  4852	        return;
  4853	    }
  4854	
  4855	    pGpu->hPci = handle;
  4856	
  4857	    if (!IS_VIRTUAL_WITH_SRIOV(pGpu) && !IS_VIRTUAL(pGpu))
  4858	    {
  4859	        cfgBaseAddressLow = osPciReadDword(handle, NV_CONFIG_PCI_NV_5);
  4860	
  4861	        if (!IS_BAR_64(cfgBaseAddressLow))
  4862	        {
  4863	            if (osPciReadDword(handle, NV_CONFIG_PCI_NV_6) != 0)
  4864	            {
  4865	                // We can access the BAR2 from 0x18, so the BAR2 is moved by host.
  4866	                pGpu->bBar2MovedByVtd = NV_TRUE;
  4867	                NV_PRINTF(LEVEL_INFO, "VT-d moved BAR2 to 0x18.\n");
  4868	            }
  4869	            else
  4870	            {
  4871	                NV_PRINTF(LEVEL_INFO, "VT-d still keeps BAR2 at 0x1C.\n");
  4872	            }
  4873	        }
  4874	        else
  4875	        {
  4876	            pGpu->bBar1Is64Bit = NV_TRUE;
  4877	            NV_PRINTF(LEVEL_INFO, "VT-d is using a 64bit BAR1.\n");
  4878	        }
  4879	
  4880	        pGpu->bIsPassthru = NV_TRUE;
  4881	
  4882	        NV_PRINTF(LEVEL_INFO,
  4883	                  "GPU at domain: %d bus: %d, device: %d is virtual (HW passthrough mode).\n",
  4884	                  domain, bus, device);
  4885	    }
  4886	}
  4887	
  4888	// =============== Engine Database ==============================
  4889	
  4890	typedef struct {
  4891	    RM_ENGINE_TYPE clientEngineId;
  4892	    NVOC_CLASS_ID class;
  4893	    NvU32         instance;
  4894	    NvBool        bHostEngine;
  4895	} EXTERN_TO_INTERNAL_ENGINE_ID;
  4896	
  4897	static const EXTERN_TO_INTERNAL_ENGINE_ID rmClientEngineTable[] =
  4898	{
  4899	    { RM_ENGINE_TYPE_GR0,        classId(Graphics)   , 0,  NV_TRUE },
  4900	    { RM_ENGINE_TYPE_GR1,        classId(Graphics)   , 1,  NV_TRUE },
  4901	    { RM_ENGINE_TYPE_GR2,        classId(Graphics)   , 2,  NV_TRUE },
  4902	    { RM_ENGINE_TYPE_GR3,        classId(Graphics)   , 3,  NV_TRUE },
  4903	    { RM_ENGINE_TYPE_GR4,        classId(Graphics)   , 4,  NV_TRUE },
  4904	    { RM_ENGINE_TYPE_GR5,        classId(Graphics)   , 5,  NV_TRUE },
  4905	    { RM_ENGINE_TYPE_GR6,        classId(Graphics)   , 6,  NV_TRUE },
   720	            return NV_OK;
   721	
   722	        default:
   723	            return NV_ERR_GENERIC;
   724	    }
   725	}
   726	
   727	void clSyncWithGsp_IMPL(OBJCL *pCl, GspSystemInfo *pGSI)
   728	{
   729	    NvU32 idx = 0;
   730	    pGSI->clPdbProperties = 0;
   731	
   732	#define CL_SYNC_PDB(prop)                                                       \
   733	    do {                                                                        \
   734	        pGSI->clPdbProperties |= pCl->getProperty(pCl, prop) ? NVBIT64(idx) : 0;\
   735	        idx++;                                                                  \
   736	    } while (0)
   737	
   738	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE);
   739	    CL_SYNC_PDB(PDB_PROP_CL_FORCE_SNOOP_READS_AND_WRITES_WAR_BUG_410390);
   740	    CL_SYNC_PDB(PDB_PROP_CL_DISABLE_BR03_FLOW_CONTROL);
   741	    CL_SYNC_PDB(PDB_PROP_CL_ASLM_SUPPORTS_NV_LINK_UPGRADE);
   742	    CL_SYNC_PDB(PDB_PROP_CL_ASLM_SUPPORTS_FAST_LINK_UPGRADE);
   743	    CL_SYNC_PDB(PDB_PROP_CL_ASLM_SUPPORTS_HOT_RESET);
   744	    CL_SYNC_PDB(PDB_PROP_CL_ASLM_SUPPORTS_GEN2_LINK_UPGRADE);
   745	    CL_SYNC_PDB(PDB_PROP_CL_IS_CHIPSET_IN_ASPM_POR_LIST);
   746	    CL_SYNC_PDB(PDB_PROP_CL_ASPM_L0S_CHIPSET_DISABLED);
   747	    CL_SYNC_PDB(PDB_PROP_CL_ASPM_L1_CHIPSET_DISABLED);
   748	    CL_SYNC_PDB(PDB_PROP_CL_WAR_4802761_ENABLED);
   749	    CL_SYNC_PDB(PDB_PROP_CL_ASPM_L0S_CHIPSET_ENABLED_MOBILE_ONLY);
   750	    CL_SYNC_PDB(PDB_PROP_CL_ASPM_L1_CHIPSET_ENABLED_MOBILE_ONLY);
   751	    CL_SYNC_PDB(PDB_PROP_CL_ASPM_L1_UPSTREAM_PORT_SUPPORTED);
   752	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_GEN1_GEN2_SWITCH_CHIPSET_DISABLED);
   753	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_GEN1_GEN2_SWITCH_CHIPSET_DISABLED_GEFORCE);
   754	    CL_SYNC_PDB(PDB_PROP_CL_EXTENDED_TAG_FIELD_NOT_CAPABLE);
   755	    CL_SYNC_PDB(PDB_PROP_CL_NOSNOOP_NOT_CAPABLE);
   756	    CL_SYNC_PDB(PDB_PROP_CL_RELAXED_ORDERING_NOT_CAPABLE);
   757	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_FORCE_GEN2_ENABLE);
   758	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_GEN2_AT_LESS_THAN_X16_DISABLED);
   759	    CL_SYNC_PDB(PDB_PROP_CL_ROOTPORT_NEEDS_NOSNOOP_WAR);
   760	    CL_SYNC_PDB(PDB_PROP_CL_INTEL_CPU_ROOTPORT1_NEEDS_H57_WAR);
   761	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ);
   762	    CL_SYNC_PDB(PDB_PROP_CL_ON_PCIE_GEN3_PATSBURG);
   763	    CL_SYNC_PDB(PDB_PROP_CL_ALLOW_PCIE_GEN3_ON_PATSBURG_WITH_IVBE_CPU);
   764	    CL_SYNC_PDB(PDB_PROP_CL_BUG_999673_P2P_ARBITRARY_SPLIT_WAR);
   765	    CL_SYNC_PDB(PDB_PROP_CL_UPSTREAM_LTR_SUPPORTED);
   766	    CL_SYNC_PDB(PDB_PROP_CL_BUG_1340801_DISABLE_GEN3_ON_GIGABYTE_SNIPER_3);
   767	    CL_SYNC_PDB(PDB_PROP_CL_BUG_1681803_WAR_DISABLE_MSCG);
   768	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_NON_COHERENT_USE_TC0_ONLY);
   769	    CL_SYNC_PDB(PDB_PROP_CL_UNSUPPORTED_CHIPSET);
   770	    CL_SYNC_PDB(PDB_PROP_CL_IS_CHIPSET_IO_COHERENT);
   771	    CL_SYNC_PDB(PDB_PROP_CL_DISABLE_IOMAP_WC);
   772	    CL_SYNC_PDB(PDB_PROP_CL_HAS_RESIZABLE_BAR_ISSUE);
   773	    CL_SYNC_PDB(PDB_PROP_CL_BUG_3751839_GEN_SPEED_WAR);
   774	    CL_SYNC_PDB(PDB_PROP_CL_BUG_3562968_WAR_ALLOW_PCIE_ATOMICS);
   775	    CL_SYNC_PDB(PDB_PROP_CL_WAR_AMD_5107271);
   776	
   777	#undef CL_SYNC_PDB
   778	
   779	    NV_ASSERT(idx < (sizeof(pGSI->clPdbProperties) * 8));
   780	
   781	    pGSI->Chipset = pCl->Chipset;
   782	    pGSI->FHBBusInfo = pCl->FHBBusInfo;
   783	    pGSI->chipsetIDInfo = pCl->chipsetIDInfo;
   784	
   785	}

exec
/bin/bash -lc "grep -nEi 'nv_open\\(|nv_open_device\\(|rm_init_adapter|nv_start_device|nv_stop_device|persisten|NV_PCI_RESOURCE_VALID' kernel-open/nvidia/nv.c | head -85; grep -nE 'config space|PCI Express Capability|pcie_cap|pci_is_pcie|upstream_bridge' kernel-open/nvidia/nv-pci.c | head -60; grep -RIn 'gsp_ga10x.bin\\|NV_FIRMWARE_CHIP_FAMILY_GB20' kernel-open/nvidia src/nvidia/inc/kernel/gpu/gsp | head -35; grep -nEi 'print|log' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | grep -Ei 'libosprint|ucodelibos|libos_print' | head -25" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
1232: *    its UUID (for example because rm_init_adapter has not run on it yet),
1382:int nv_start_device(nv_state_t *nv, nvidia_stack_t *sp)
1412:    if (!(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
1431:    if (!(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
1441:        if (!(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
1469:    if (!(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
1503:    if (!(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
1529:    if (!rm_init_adapter(sp, nv))
1532:                      "rm_init_adapter failed, device minor number %d\n",
1541:    if (!(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
1555:     * nv_stop_device().
1562:    if (!(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
1605:    if (nv->queue && !(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
1611:    if (kthread_init && !(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
1615:        !(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
1652:static int nv_open_device(nv_state_t *nv, nvidia_stack_t *sp)
1694:         * NV_FLAG_INITIALIZED will always be set at end of nv_start_device()
1709:        rc = nv_start_device(nv, sp);
1764:    nvlfp->open_rc = nv_open_device(nv, sp);
2075:void nv_stop_device(nv_state_t *nv, nvidia_stack_t *sp)
2078:    static int persistence_mode_notice_logged;
2082:     * This balances the FINE unref at the end of nv_start_device().
2089:        if (nv->flags & NV_FLAG_PERSISTENT_SW_STATE)
2100:    if (!(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
2105:    if ((nv->flags & NV_FLAG_PERSISTENT_SW_STATE) &&
2106:        (!persistence_mode_notice_logged) && (!os_is_vgx_hyper()))
2108:        nv_printf(NV_DBG_ERRORS, "NVRM: Persistence mode is deprecated and"
2110:                  " nvidia-persistenced instead.\n");
2111:        persistence_mode_notice_logged  = 1;
2117:    if (!(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
2123:        /* If in legacy persistence mode, only unref FINE refcount. */
2150:            nv_stop_device(nv, sp);
4679:        ((nv->flags & NV_FLAG_PERSISTENT_SW_STATE) == 0))
5105:    if ((nv->flags & (NV_FLAG_INITIALIZED | NV_FLAG_PERSISTENT_SW_STATE)) == 0)
5359:    rc = nv_open_device(NV_STATE_PTR(nvl), sp);
5419:        rc = nv_open_device(nv, sp);
6531:    if (!nv->is_tegra_pci_igpu_rg_enabled || (nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
2703:    pci_dev0 = pci_upstream_bridge(to_pci_dev(nv->dma_dev->dev));
2707:        pci_dev1 = pci_upstream_bridge(peer);
2714:            pci_dev1 = pci_upstream_bridge(pci_dev1);
2717:        pci_dev0 = pci_upstream_bridge(pci_dev0);
1133:_kgspRpcUcodeLibosPrint
1139:    RPC_PARAMS(ucode_libos_print, _v1E_08);
1150:                       rpc_params->libosPrintBuf, rpc_params->libosPrintBufSize);
1436:            case NV_VGPU_MSG_EVENT_UCODE_LIBOS_PRINT:
1531:        case NV_VGPU_MSG_EVENT_UCODE_LIBOS_PRINT:
1532:            nvStatus = _kgspRpcUcodeLibosPrint(pGpu, pRpc);

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_rpc.rs | sed -n '290,310p'; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | grep -nE 'INIT_DONE|UCODE_LIBOS_PRINT|OS_ERROR_LOG' | head -30; grep -nE 'firmware|nvidiactl|exec 3|timeout|insmod|initrd|qemu' tools/blackwell/*sh | tail -65; ls target/vm-gb202-oracle/root/lib/firmware/nvidia/595.99.02/; /usr/bin/busybox sh -c 'exec 3</dev/this-device-does-not-exist; exec 3<&-'; echo \""'$?"' in /mnt/6tb/nvdriver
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
15:    15	//! 7. `kgspWaitForRmInitDone`: `GSP_INIT_DONE` with sequence 0. 595 has no CPU
239:   239	    /// Empty status queue while waiting for `GSP_INIT_DONE`. Messages that do arrive
353:   353	/// What [`wait_for_rm_init_done_r595`] saw before `GSP_INIT_DONE`.
360:   360	    /// `_kgspProcessRpcEvent` has no handler, and an `INIT_DONE` with a nonzero sequence.
383:   383	/// `kgspWaitForRmInitDone` → `rpcRecvPoll(INIT_DONE, sequence 0)`: process events until
384:   384	/// `GSP_INIT_DONE` with sequence 0. The two host-service boot events
443:   443	    /// `OS_ERROR_LOG` events seen.
461:   461	/// timed-out wait: unserviced host-service requests, and the first `OS_ERROR_LOG`
491:   491	        event::OS_ERROR_LOG => {
524:   524	/// One event during the INIT_DONE wait; `Some` ends the wait.
532:   532	        event::GSP_INIT_DONE if rpc.sequence == 0 => {
553:   553	        // goes on, so a GSP that depends on it ends in the INIT_DONE timeout with evidence.
tools/blackwell/build_gb202_initramfs.sh:10:#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
tools/blackwell/build_gb202_initramfs.sh:18:FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
tools/blackwell/build_gb202_initramfs.sh:31:mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
tools/blackwell/build_gb202_initramfs.sh:34:cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
tools/blackwell/build_gb202_initramfs.sh:49:elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
tools/blackwell/build_gb202_initramfs.sh:54:        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
tools/blackwell/build_gb202_initramfs.sh:80:sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
tools/blackwell/build_gb202_oracle_initramfs.sh:19:FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
tools/blackwell/build_gb202_oracle_initramfs.sh:28:mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
tools/blackwell/build_gb202_oracle_initramfs.sh:31:cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
tools/blackwell/build_gb202_oracle_initramfs.sh:46:elif insmod /nvidia.ko; then
tools/blackwell/build_gb202_oracle_initramfs.sh:47:    [ -e /dev/nvidiactl ] || mknod /dev/nvidiactl c 195 255
tools/blackwell/build_gb202_oracle_initramfs.sh:50:    timeout 180 sh -c "exec 3</dev/nvidia0; exec 3<&-"; rc=$?; echo GB202_ORACLE_OPEN_RC=$rc
tools/blackwell/link_watch.sh:15:    if ! smi=$(timeout 5 nvidia-smi --query-gpu=pcie.link.gen.current,pcie.link.gen.gpucurrent,pcie.link.gen.hostmax,pcie.link.width.current \
tools/blackwell/link_watch.sh:39:timeout $((secs + 30)) target/blackwell/h2d_sweep sustain "$secs" > "$bwlog" &
tools/blackwell/link_watch.sh:49:    # 124 = the workload hit its timeout: treat as a stop signal, no further opens.
tools/blackwell/rerun_after_iommu_pt.sh:26:q=$(timeout 15 nvidia-smi --query-gpu=utilization.gpu,memory.used,pcie.link.gen.max,pcie.link.width.current \
tools/blackwell/rerun_after_iommu_pt.sh:33:timeout 2 curl -s "127.0.0.1:$PORT/health" >/dev/null && die "port $PORT already in use"
tools/blackwell/rerun_after_iommu_pt.sh:48:    timeout 300 target/blackwell/llm_driver_bench target/blackwell/llm_kernels.ptx > "$out.tmp" \
tools/blackwell/rerun_after_iommu_pt.sh:67:    if timeout 2 curl -sf "127.0.0.1:$PORT/health" >/dev/null; then ready=$(echo "$(date +%s.%N) - $t0" | bc); break; fi
gsp_ga10x.bin
sh: can't open /dev/this-device-does-not-exist: no such file
1

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/nv.c | sed -n '1810,2050p'; nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '1128,1156p'; grep -RInE 'rpcWriteCommonHeader.*\\(|header_version\\s*=' src/nvidia/src/kernel/gpu/gsp | head -30; grep -nEi 'pcie_config_accessible|extended config space' src/nvidia/src/kernel/platform/chipset/{chipset.c,chipset_pcie.c} | head -45" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
  1810	/*
  1811	 * Tries to prepare (by taking nvl->ldata_lock) for an open in the foreground
  1812	 * for the given file and device.
  1813	 *
  1814	 * This succeeds if:
  1815	 * - O_NONBLOCK is not passed (or non-blocking opens are disabled), or
  1816	 * - O_NONBLOCK is passed, but we are able to determine (without blocking)
  1817	 *   that the device is already initialized
  1818	 *
  1819	 * Returns 0 with nvl->ldata_lock taken if open can occur in the foreground.
  1820	 * Otherwise, returns non-zero (without nvl->ldata_lock taken).
  1821	 */
  1822	static int nv_try_lock_foreground_open(
  1823	    struct file *file,
  1824	    nv_linux_state_t *nvl
  1825	)
  1826	{
  1827	    nv_state_t *nv = NV_STATE_PTR(nvl);
  1828	
  1829	    if (NVreg_EnableNonblockingOpen && (file->f_flags & O_NONBLOCK))
  1830	    {
  1831	        if (down_trylock(&nvl->ldata_lock) == 0)
  1832	        {
  1833	            if (nv->flags & NV_FLAG_INITIALIZED)
  1834	            {
  1835	                /* device already initialized */
  1836	                return 0;
  1837	            }
  1838	            else
  1839	            {
  1840	                /* device not initialized yet */
  1841	                up(&nvl->ldata_lock);
  1842	                return -EWOULDBLOCK;
  1843	            }
  1844	        }
  1845	        else
  1846	        {
  1847	            /* unable to check nv->flags safely without blocking */
  1848	            return -EWOULDBLOCK;
  1849	        }
  1850	    }
  1851	
  1852	    /* O_NONBLOCK not passed or non-blocking opens are disabled */
  1853	    down(&nvl->ldata_lock);
  1854	    return 0;
  1855	}
  1856	
  1857	/*
  1858	** nvidia_open
  1859	**
  1860	** nv driver open entry point.  Sessions are created here.
  1861	*/
  1862	int
  1863	nvidia_open(
  1864	    struct inode *inode,
  1865	    struct file *file
  1866	)
  1867	{
  1868	    nv_state_t *nv = NULL;
  1869	    nv_linux_state_t *nvl = NULL;
  1870	    int rc = 0;
  1871	    nv_linux_file_private_t *nvlfp = NULL;
  1872	    nvidia_stack_t *sp = NULL;
  1873	
  1874	    nv_printf(NV_DBG_INFO, "NVRM: nvidia_open...\n");
  1875	
  1876	    nvlfp = nv_alloc_file_private();
  1877	    if (nvlfp == NULL)
  1878	    {
  1879	        nv_printf(NV_DBG_ERRORS, "NVRM: failed to allocate file private!\n");
  1880	        return -ENOMEM;
  1881	    }
  1882	
  1883	    rc = nv_kmem_cache_alloc_stack(&sp);
  1884	    if (rc != 0)
  1885	    {
  1886	        nv_free_file_private(nvlfp);
  1887	        return rc;
  1888	    }
  1889	
  1890	    NV_SET_FILE_PRIVATE(file, nvlfp);
  1891	    nvlfp->sp = sp;
  1892	
  1893	    /* for control device, just jump to its open routine */
  1894	    /* after setting up the private data */
  1895	    if (nv_is_control_device(inode))
  1896	    {
  1897	        rc = nvidia_ctl_open(inode, file);
  1898	        if (rc != 0)
  1899	            goto failed;
  1900	        return rc;
  1901	    }
  1902	
  1903	    rc = nv_down_read_interruptible(&nv_system_pm_lock);
  1904	    if (rc < 0)
  1905	        goto failed;
  1906	
  1907	    /* nvptr will get set to actual nvl upon successful open */
  1908	    nvlfp->nvptr = NULL;
  1909	
  1910	    init_completion(&nvlfp->open_complete);
  1911	
  1912	    LOCK_NV_LINUX_DEVICES();
  1913	
  1914	    nvl = find_minor_locked(NV_DEVICE_MINOR_NUMBER(inode));
  1915	    if (nvl == NULL)
  1916	    {
  1917	        rc = -ENODEV;
  1918	        UNLOCK_NV_LINUX_DEVICES();
  1919	        up_read(&nv_system_pm_lock);
  1920	        goto failed;
  1921	    }
  1922	
  1923	    nv = NV_STATE_PTR(nvl);
  1924	    nv_init_mapping_revocation(nvl, file, nvlfp, inode);
  1925	
  1926	    if (nv_try_lock_foreground_open(file, nvl) == 0)
  1927	    {
  1928	        /* Proceed in foreground */
  1929	        /* nvl->ldata_lock is already taken at this point */
  1930	
  1931	        UNLOCK_NV_LINUX_DEVICES();
  1932	
  1933	        rc = nv_open_device_for_nvlfp(nv, nvlfp->sp, nvlfp);
  1934	
  1935	        /* Only add open file tracking where nvl->usage_count is incremented */
  1936	        if (rc == 0)
  1937	            nv_add_open_file(nvl, nvlfp);
  1938	
  1939	        up(&nvl->ldata_lock);
  1940	
  1941	        complete_all(&nvlfp->open_complete);
  1942	    }
  1943	    else
  1944	    {
  1945	        /* Defer to background kthread */
  1946	        int item_scheduled = 0;
  1947	
  1948	        /*
  1949	         * Take nvl->open_q_lock in order to check nvl->is_accepting_opens and
  1950	         * schedule work items on nvl->open_q.
  1951	         *
  1952	         * Continue holding nv_linux_devices_lock (LOCK_NV_LINUX_DEVICES)
  1953	         * until the work item gets onto nvl->open_q in order to ensure the
  1954	         * lifetime of nvl.
  1955	         */
  1956	        down(&nvl->open_q_lock);
  1957	
  1958	        if (!nvl->is_accepting_opens)
  1959	        {
  1960	            /* Background kthread is not accepting opens, bail! */
  1961	            rc = -EBUSY;
  1962	            goto nonblock_end;
  1963	        }
  1964	
  1965	        nvlfp->deferred_open_nvl = nvl;
  1966	        nv_kthread_q_item_init(&nvlfp->open_q_item,
  1967	                               nvidia_open_deferred,
  1968	                               nvlfp);
  1969	
  1970	        item_scheduled = nv_kthread_q_schedule_q_item(
  1971	                &nvl->open_q, &nvlfp->open_q_item);
  1972	
  1973	        if (!item_scheduled)
  1974	        {
  1975	            WARN_ON(!item_scheduled);
  1976	            rc = -EBUSY;
  1977	        }
  1978	
  1979	nonblock_end:
  1980	        up(&nvl->open_q_lock);
  1981	        UNLOCK_NV_LINUX_DEVICES();
  1982	    }
  1983	
  1984	    up_read(&nv_system_pm_lock);
  1985	failed:
  1986	    if (rc != 0)
  1987	    {
  1988	        if (nvlfp != NULL)
  1989	        {
  1990	            nv_free_file_private(nvlfp);
  1991	            NV_SET_FILE_PRIVATE(file, NULL);
  1992	        }
  1993	    }
  1994	
  1995	    return rc;
  1996	}
  1997	
  1998	void nv_shutdown_adapter(nvidia_stack_t *sp,
  1999	                         nv_state_t *nv,
  2000	                         nv_linux_state_t *nvl)
  2001	{
  2002	    rm_disable_adapter(sp, nv);
  2003	
  2004	    // It's safe to call nv_kthread_q_stop even if queue is not initialized
  2005	    nv_kthread_q_stop(&nvl->bottom_half_q);
  2006	
  2007	    if (nv->queue != NULL)
  2008	    {
  2009	        nv->queue = NULL;
  2010	        nv_kthread_q_stop(&nvl->queue.nvk);
  2011	    }
  2012	
  2013	    if (nvl->isr_bh_unlocked_mutex)
  2014	    {
  2015	        os_free_mutex(nvl->isr_bh_unlocked_mutex);
  2016	        nvl->isr_bh_unlocked_mutex = NULL;
  2017	    }
  2018	
  2019	    if (!(nv->flags & NV_FLAG_USES_MSIX) &&
  2020	        !(nv->flags & NV_FLAG_SOC_DISPLAY))
  2021	    {
  2022	        free_irq(nv->interrupt_line, (void *)nvl);
  2023	        if (nv->flags & NV_FLAG_USES_MSI)
  2024	        {
  2025	            NV_PCI_DISABLE_MSI(nvl->pci_dev);
  2026	            if(nvl->irq_count)
  2027	                NV_KFREE(nvl->irq_count, nvl->num_intr * sizeof(nv_irq_count_info_t));
  2028	        }
  2029	    }
  2030	    else if (nv->flags & NV_FLAG_SOC_DISPLAY)
  2031	    {
  2032	        nv_soc_free_irqs(nv);
  2033	    }
  2034	#if defined(NV_LINUX_PCIE_MSI_SUPPORTED)
  2035	    else
  2036	    {
  2037	        nv_free_msix_irq(nvl);
  2038	        pci_disable_msix(nvl->pci_dev);
  2039	        nv->flags &= ~NV_FLAG_USES_MSIX;
  2040	        NV_KFREE(nvl->msix_entries, nvl->num_intr*sizeof(struct msix_entry));
  2041	        NV_KFREE(nvl->irq_count, nvl->num_intr*sizeof(nv_irq_count_info_t));
  2042	    }
  2043	#endif
  2044	
  2045	    if (nvl->msix_bh_mutex)
  2046	    {
  2047	        os_free_mutex(nvl->msix_bh_mutex);
  2048	        nvl->msix_bh_mutex = NULL;
  2049	    }
  2050	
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
src/nvidia/src/kernel/platform/chipset/chipset.c:738:    CL_SYNC_PDB(PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:313:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:350:        if (!(pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE)       &&
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:356:                pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:369:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:383:                pCl->setProperty(pCl,PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:469:    if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) &&
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:482:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:585:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1548:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1612:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) ||
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1734:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) ||
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1799:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pPort->PCIEErrorCapPtr)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1811:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pPort->PCIEVCCapPtr)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1823:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pPort->PCIEL1SsCapPtr)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1835:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pPort->PCIEAcsCapPtr)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:2751:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pGpu->gpuClData.rootPort.PCIEErrorCapPtr)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:2764:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pGpu->gpuClData.rootPort.PCIEVCCapPtr)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:2777:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pGpu->gpuClData.rootPort.PCIEL1SsCapPtr)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3103:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) ||
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3146:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) ||
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3190:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) ||
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3234:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) ||
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3270:    if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3345:            pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3362:                    pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:4118:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:5491:    // This could be faster if RM implemented caching of extended config space.

exec
/bin/bash -lc "grep -nE 'Registry|nv_parms|NVreg_|~0|0xffffffff' kernel-open/nvidia/os-registry.c | tail -105; grep -nE 'EnableUserNUMAManagement|EnableMSI|EnableResizableBar|ResmanDebugLevel|PreserveVideoMemoryAllocations|UseKernelSuspendNotifiers' kernel-open/nvidia/nv-reg.h | tail -50; grep -nEi 'PACKED_REGISTRY_(TABLE|ENTRY)|nameOffset' src/nvidia/generated/g_os_nvoc.h | head -30; grep -RInE 'osPci(Read|Init).*|kbifCacheLinkCap|pf0DeviceControl2Reg\\s*=' src/nvidia/src/kernel/gpu/bif | grep -E 'kbifCacheLinkCap|pf0DeviceControl2Reg' | head -25" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
193:    if (NVreg_RegistryDwordsPerDevice != NULL)
195:        if ((option_string = rm_remove_spaces(NVreg_RegistryDwordsPerDevice)) == NULL)
282:    // When both NVreg_GpuBlacklist and NVreg_ExcludedGpus are defined
283:    // NVreg_ExcludedGpus takes precedence.
285:    if (NVreg_ExcludedGpus != NULL)
286:        input = NVreg_ExcludedGpus;
287:    else if (NVreg_GpuBlacklist != NULL)
288:        input = NVreg_GpuBlacklist;
320:    if (NVreg_RmNvlinkBandwidth != NULL)
324:                                 NVreg_RmNvlinkBandwidth,
325:                                 strlen(NVreg_RmNvlinkBandwidth));
328:    if (NVreg_RmMsg != NULL)
331:                "RmMsg", NVreg_RmMsg, strlen(NVreg_RmMsg));
338:    if (NVreg_CoherentGPUMemoryMode != NULL)
340:        if (strcmp(NVreg_CoherentGPUMemoryMode, "driver") == 0)
342:            NVreg_EnableUserNUMAManagement = 0;
346:    rm_parse_option_string(sp, NVreg_RegistryDwords);
348:    for (i = 0; (entry = &nv_parms[i])->name != NULL; i++)
163: * Option: ResmanDebugLevel
168:#define __NV_RESMAN_DEBUG_LEVEL ResmanDebugLevel
291: * Option: EnableMSI
306:#define __NV_ENABLE_MSI EnableMSI
433: * Option: EnableUserNUMAManagement
450:#define __NV_ENABLE_USER_NUMA_MANAGEMENT EnableUserNUMAManagement
568: * Option: PreserveVideoMemoryAllocations
580: *     NVreg_UseKernelSuspendNotifiers is enabled (default)
582:#define __NV_PRESERVE_VIDEO_MEMORY_ALLOCATIONS PreserveVideoMemoryAllocations
591: * Option: UseKernelSuspendNotifiers
595: * power management cycles if PreserveVideoMemoryAllocations is enabled.
603:#define __NV_USE_KERNEL_SUSPEND_NOTIFIERS UseKernelSuspendNotifiers
768: * Option: EnableResizableBar
780:#define __NV_ENABLE_RESIZABLE_BAR EnableResizableBar
222:typedef struct PACKED_REGISTRY_ENTRY
224:    NvU32                   nameOffset;
228:} PACKED_REGISTRY_ENTRY;
230:typedef struct PACKED_REGISTRY_TABLE
234:    PACKED_REGISTRY_ENTRY   entries[0];
235:} PACKED_REGISTRY_TABLE;
239:// Values for PACKED_REGISTRY_ENTRY::type
323:NV_STATUS  osPackageRegistry(OBJGPU *, PACKED_REGISTRY_TABLE *, NvU32 *);
324:NV_STATUS  osUnpackageRegistry(PACKED_REGISTRY_TABLE *);
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1570:    pKernelBif->pf0DeviceControl2Reg = regVal;

exec
/bin/bash -lc "nl -ba AGENTS.md | grep -E 'reset a GPU|oopsed|host|Never run a hardware' | head -18; nl -ba reports/blackwell-gb202-r595-attempt-serial.log | sed -n '245,270p;569,588p'; nl -ba src/nvidia/src/gpu/gsp_boot.rs | grep -A55 -B4 'fn init_wpr_meta_gh100'; nl -ba tools/blackwell/build_gb202_oracle_initramfs.sh | tail -20; nl -ba src/nvidia/src/gpu/gsp_fsp.rs | grep -A45 'struct GspFmcBoot' | head -52" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    24	7. **Keep all 8 V100s productive via VFIO VMs & `--no-rebind`:** All 8 Tesla V100s on `geodd03` sit in isolated single-device IOMMU groups (`40, 41, 76, 77, 129, 130, 165, 166` with `intel_iommu=on iommu=pt`), allowing parallel disposable QEMU/KVM VFIO VMs (`tools/vm/run_vfio_guest.py --bdf <bdf>`) so a kernel bug or hang costs a ~10-second VM restart instead of a bare-metal host reboot. Never rebind a GPU back to stock `nvidia.ko` after `nvidia_rs.ko` or `vfio-pci` has touched it unless explicitly required and verified clean.
    64	- Never reset a GPU through sysfs (`.../reset`, `.../remove` + rescan) or with `setpci` bridge resets. The original driver cannot recover from it on this board.
    67	- Never run a hardware experiment whose failure mode is "the original driver cannot initialize this GPU afterwards" without first telling the user that the cost of failure is a reboot that may hang, and getting a yes for that specific experiment. The standing approval for bring-up levels on `0000:b3:00.0` does not cover this.
    76	### If the original driver has oopsed or its opens hang
    98	- **BMC access.** `ipmitool` is installed. `sudo ipmitool chassis power reset` works from the machine itself even when systemd is hung. Power control from another host needs the BMC's network address and credentials, which only the user has.
   245	[    0.185892] pci 0000:00:01.0: Video device with shadowed ROM at [mem 0x000c0000-0x000dffff]
   246	[    0.185892] pci 0000:00:02.0: [8086:10d3] type 00 class 0x020000 PCIe Root Complex Integrated Endpoint
   247	[    0.185899] pci 0000:00:02.0: BAR 0 [mem 0xfc100000-0xfc11ffff]
   248	[    0.185899] pci 0000:00:02.0: BAR 1 [mem 0xfc120000-0xfc13ffff]
   249	[    0.185899] pci 0000:00:02.0: BAR 2 [io  0xc0c0-0xc0df]
   250	[    0.185899] pci 0000:00:02.0: BAR 3 [mem 0xfc150000-0xfc153fff]
   251	[    0.185899] pci 0000:00:02.0: ROM [mem 0xfc000000-0xfc07ffff pref]
   252	[    0.185899] pci 0000:00:02.0: enabling Extended Tags
   253	[    0.185899] pci 0000:00:03.0: [10de:2bb1] type 00 class 0x030000 conventional PCI endpoint
   254	[    0.187823] pci 0000:00:03.0: BAR 0 [mem 0xf8000000-0xfbffffff]
   255	[    0.187899] pci 0000:00:03.0: BAR 1 [mem 0xe0000000000-0xe1fffffffff 64bit pref]
   256	[    0.187899] pci 0000:00:03.0: BAR 3 [mem 0xe2000000000-0xe2001ffffff 64bit pref]
   257	[    0.187899] pci 0000:00:03.0: BAR 5 [io  0xc000-0xc07f]
   258	[    0.187899] pci 0000:00:03.0: ROM [mem 0xfc080000-0xfc0fffff pref]
   259	[    0.187899] pci 0000:00:03.0: Enabling HDA controller
   260	[    0.187899] pci 0000:00:03.0: Video device with shadowed ROM at [mem 0x000c0000-0x000dffff]
   261	[    0.187899] pci 0000:00:04.0: [10de:22e8] type 00 class 0x040300 PCIe Root Complex Integrated Endpoint
   262	[    0.188236] pci 0000:00:04.0: BAR 0 [mem 0xfc154000-0xfc157fff]
   263	[    0.192016] pci 0000:00:1f.0: [8086:2918] type 00 class 0x060100 conventional PCI endpoint
   264	[    0.192298] pci 0000:00:1f.0: quirk: [io  0x0600-0x067f] claimed by ICH6 ACPI/GPIO/TCO
   265	[    0.192468] pci 0000:00:1f.2: [8086:2922] type 00 class 0x010601 conventional PCI endpoint
   266	[    0.192938] pci 0000:00:1f.2: BAR 4 [io  0xc0e0-0xc0ff]
   267	[    0.192945] pci 0000:00:1f.2: BAR 5 [mem 0xfc159000-0xfc159fff]
   268	[    0.193198] pci 0000:00:1f.3: [8086:2930] type 00 class 0x0c0500 conventional PCI endpoint
   269	[    0.193642] pci 0000:00:1f.3: BAR 4 [io  0x0700-0x073f]
   270	[    0.194931] ACPI: PCI: Interrupt link LNKA configured for IRQ 10
   569	[    4.402665] nvidia_rs 0000:00:03.0: bringup note 47530036 00000000
   570	[    4.402666] nvidia_rs 0000:00:03.0: bringup note 47530037 000000ff
   571	[    4.402666] nvidia_rs 0000:00:03.0: bringup note 47530038 00000005
   572	[    4.402667] nvidia_rs 0000:00:03.0: bringup note 47530039 00000001
   573	[    4.402667] nvidia_rs 0000:00:03.0: bringup note 4753003a 03000000
   574	[    4.402669] nvidia_rs 0000:00:03.0: bringup note 4753003b 00000021
   575	[    4.402669] nvidia_rs 0000:00:03.0: bringup note 4753003c 00001001
   576	[    4.402670] nvidia_rs 0000:00:03.0: bringup note 4753003d 00000040
   577	[    4.402670] nvidia_rs 0000:00:03.0: bringup note 4753003e 00000000
   578	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 4753003f 00000006
   579	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 47530040 00000006
   580	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 47530041 00000002
   581	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530042 00000000
   582	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530043 00000006
   583	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530044 0000100c
   584	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530045 0000100c
   585	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530046 0000100c
   586	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530047 00001001
   587	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530048 00000000
   588	[    4.403149] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
   307	    pub sriov_enabled: bool,
   308	}
   309	
   310	/// Exact Hopper/Blackwell WPR2 metadata initializer matching `_nv041391rm`.
   311	pub fn init_wpr_meta_gh100(inp: &Gh100WprInputs) -> GspFwWprMeta {
   312	    let mut m = GspFwWprMeta::zeroed();
   313	    m.vga_workspace_size = GH100_VGA_WORKSPACE_SIZE;
   314	    m.pmu_reserved_size = inp.pmu_reserved_size;
   315	    m.size_of_bootloader = inp.size_of_bootloader;
   316	    m.sysmem_addr_of_bootloader = inp.sysmem_addr_of_bootloader;
   317	    m.size_of_radix3_elf = inp.size_of_radix3_elf;
   318	    m.sysmem_addr_of_radix3_elf = inp.sysmem_addr_of_radix3_elf;
   319	    m.bootloader_code_offset = inp.bootloader_code_offset;
   320	    m.bootloader_data_offset = inp.bootloader_data_offset;
   321	    m.bootloader_manifest_offset = inp.bootloader_manifest_offset;
   322	    m.sysmem_addr_of_signature = inp.sysmem_addr_of_signature;
   323	    m.size_of_signature = inp.size_of_signature;
   324	    m.non_wpr_heap_size = inp.non_wpr_heap_size;
   325	    m.gsp_fw_heap_size = inp.gsp_fw_heap_size;
   326	    m.frts_size = inp.frts_size;
   327	    m.gsp_fw_heap_vf_partition_count = inp.vf_partition_count;
   328	    m.sysmem_addr_of_crash_report = inp.sysmem_addr_of_crash_report;
   329	    m.size_of_crash_report = inp.size_of_crash_report;
   330	    m.revision = GSP_FW_WPR_META_REVISION;
   331	    m.magic = GSP_FW_WPR_META_MAGIC;
   332	    if inp.sriov_enabled {
   333	        m.flags |= GSP_FW_WPR_META_FLAG_SRIOV_ENABLED;
   334	    }
   335	    m
   336	}
   337	
   338	/// Exact Blackwell SoC (`GB10B` / `GB20B`) WPR2 metadata initializer matching `_nv041390rm`.
   339	///
   340	/// Calls `init_wpr_meta_gh100` (`_nv041391rm`) and then zeroes `vga_workspace_size` (`+0xc0`),
   341	/// `pmu_reserved_size` (`+0xf4`), and `non_wpr_heap_size` (`+0x68`).
   342	pub fn init_wpr_meta_gb10b(inp: &Gh100WprInputs) -> GspFwWprMeta {
   343	    let mut m = init_wpr_meta_gh100(inp);
   344	    m.vga_workspace_size = 0;
   345	    m.pmu_reserved_size = 0;
   346	    m.non_wpr_heap_size = 0;
   347	    m
   348	}
   349	
   350	/// Exact GSP-RM WPR heap size calculation matching `_nv041332rm` (`kgspCalculateWprHeapSize`).
   351	///
   352	/// When `override_mb != 0`, clamps `override_mb` into `[min_mb, min(max_mb, cap_mb)]` and returns
   353	/// bytes (`<< 20`). Otherwise computes:
   354	/// `fb_scale = (((fb_size + 0x3fff_ffff) >> 30) * 0x18000 + 0xf_ffff) & !0xf_ffff`,
   355	/// adds `0x600_0000 + extra_bytes + vgpu_extra_bytes`, and clamps to `[min_mb << 20, cap_mb << 20]`.
   356	pub const fn calculate_wpr_heap_size(
   357	    fb_size: u64,
   358	    override_mb: u32,
   359	    min_mb: u32,
   360	    max_mb: u32,
   361	    cap_mb: u32,
   362	    extra_bytes: u32,
   363	    vgpu_extra_bytes: u32,
   364	) -> u64 {
   365	    if override_mb != 0 {
   366	        let upper = if (max_mb as u64) < (cap_mb as u64) {
    54	    dmesg | grep -E "NVORACLE|NVRM|nvidia" || true
    55	    echo GB202_ORACLE_DMESG_END
    56	else
    57	    echo GB202_ORACLE_INSMOD_FAIL
    58	    dmesg | tail -40
    59	fi
    60	if [ $verdict = OK ]; then echo GB202_ORACLE_OPEN_OK; else echo GB202_ORACLE_OPEN_FAIL; fi
    61	sync
    62	poweroff -f
    63	INIT
    64	chmod +x "$FS/init"
    65	(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
    66	cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
    67	grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
    68	gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
    69	gzip -t "$OUT/initramfs.cpio.gz.tmp"
    70	mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
    71	sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
    72	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
    73	echo "built $OUT/initramfs.cpio.gz (oracle module $(cat "$OUT/module.sha256"))"
   544	pub struct GspFmcBootParams {
   545	    pub regkeys: u32,
   546	    pub wpr_meta_target: GspDmaTarget,
   547	    pub wpr_meta_size: u32,
   548	    pub wpr_meta_offset: u64,
   549	    pub libos_args_target: GspDmaTarget,
   550	    pub libos_args_offset: u64,
   551	}
   552	
   553	impl GspFmcBootParams {
   554	    /// Layout (595 `gspifpub.h`, verified by `tools/oracle_gsp_595.py`): initParams 0x00;
   555	    /// bootGspRmParams 0x08 {target, gspRmDescSize 0x0c, gspRmDescOffset 0x10,
   556	    /// wprCarveoutOffset 0x18, wprCarveoutSize 0x20, bIsGspRmBoot 0x24, bInstInSysMode 0x25};
   557	    /// gspRmParams 0x28 {target, bootArgsOffset 0x30}; gspSpdmParams 0x38; gspRmMemParams 0x4c.
   558	    pub fn encode(&self, out: &mut [u8; GSP_FMC_BOOT_PARAMS_BYTES]) {
   559	        zero_bytes_novec(out);
   560	        let mut put = |o: usize, b: &[u8]| copy_bytes_novec(&mut out[o..o + b.len()], b);
   561	        // initParams.regkeys
   562	        put(0x00, &self.regkeys.to_le_bytes());
   563	        // bootGspRmParams: target, gspRmDescSize, gspRmDescOffset, wprCarveoutOffset,
   564	        // wprCarveoutSize, bIsGspRmBoot, bInstInSysMode
   565	        put(0x08, &(self.wpr_meta_target as u32).to_le_bytes());
   566	        put(0x0c, &self.wpr_meta_size.to_le_bytes());
   567	        put(0x10, &self.wpr_meta_offset.to_le_bytes());
   568	        put(0x24, &[1]); // bIsGspRmBoot
   569	                         // gspRmParams: target, bootArgsOffset
   570	        put(0x28, &(self.libos_args_target as u32).to_le_bytes());
   571	        put(0x30, &self.libos_args_offset.to_le_bytes());
   572	    }
   573	}
   574	
   575	#[cfg(test)]
   576	pub(crate) mod tests;

exec
/bin/bash -lc "nl -ba kernel-open/nvidia/nv-reg.h | sed -n '565,623p;1510,1630p'; nl -ba kernel-open/nvidia/os-registry.c | sed -n '309,369p'; nl -ba src/nvidia/generated/g_os_nvoc.h | sed -n '219,249p'; nl -ba src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c | sed -n '1530,1574p'; grep -RInE 'os_get_max_user_va|bPreserveComptagBackingStoreOnSuspend\\s*=|kgspAllocNotifyOp|PF0_DEVICE_CONTROL_2' src/nvidia/src/kernel/gpu/{gsp,mem_sys,bif} kernel-open/nvidia/os-interface.c | head -42" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   565	#define NV_REG_TEMPORARY_FILE_PATH NV_REG_STRING(__NV_TEMPORARY_FILE_PATH)
   566	
   567	/*
   568	 * Option: PreserveVideoMemoryAllocations
   569	 *
   570	 * If enabled, this option prompts the NVIDIA kernel module to save and
   571	 * restore all video memory allocations across system power management
   572	 * cycles, i.e. suspend/resume and hibernate/restore.  Otherwise,
   573	 * only select allocations are preserved.
   574	 *
   575	 * Possible Values:
   576	 *
   577	 *  0: Preserve only select video memory allocations
   578	 *  1: Preserve all video memory allocations
   579	 *  2: Automatically enable video memory allocations when
   580	 *     NVreg_UseKernelSuspendNotifiers is enabled (default)
   581	 */
   582	#define __NV_PRESERVE_VIDEO_MEMORY_ALLOCATIONS PreserveVideoMemoryAllocations
   583	#define NV_REG_PRESERVE_VIDEO_MEMORY_ALLOCATIONS \
   584	    NV_REG_STRING(__NV_PRESERVE_VIDEO_MEMORY_ALLOCATIONS)
   585	
   586	#define NV_REG_PRESERVE_VIDEO_MEMORY_ALLOCATIONS_DISABLED    0
   587	#define NV_REG_PRESERVE_VIDEO_MEMORY_ALLOCATIONS_ENABLED     1
   588	#define NV_REG_PRESERVE_VIDEO_MEMORY_ALLOCATIONS_AUTO        2
   589	
   590	/*
   591	 * Option: UseKernelSuspendNotifiers
   592	 *
   593	 * If enabled, this option prompts the NVIDIA kernel module to register a
   594	 * notifier that saves and restores all video memory allocations across system
   595	 * power management cycles if PreserveVideoMemoryAllocations is enabled.
   596	 *
   597	 * Possible Values:
   598	 *
   599	 *  0: Suspend notifiers are not used (default)
   600	 *  1: Suspend notifiers are used when available
   601	 */
   602	
   603	#define __NV_USE_KERNEL_SUSPEND_NOTIFIERS UseKernelSuspendNotifiers
   604	#define NV_REG_USE_KERNEL_SUSPEND_NOTIFIERS \
   605	    NV_REG_STRING(__NV_USE_KERNEL_SUSPEND_NOTIFIERS)
   606	
   607	/*
   608	 * Option: EnableS0ixPowerManagement
   609	 *
   610	 * When this option is enabled, the NVIDIA driver will use S0ix-based
   611	 * power management for system suspend/resume, if both the platform and
   612	 * the GPU support S0ix.
   613	 *
   614	 * During system suspend, if S0ix is enabled and
   615	 * video memory usage is above the threshold configured by
   616	 * 'S0ixPowerManagementVideoMemoryThreshold', video memory will be kept
   617	 * in self-refresh mode while the rest of the GPU is powered down.
   618	 *
   619	 * Otherwise, the driver will copy video memory contents to system memory
   620	 * and power off the video memory along with the GPU.
   621	 *
   622	 * Possible Values:
   623	 *
   309	NV_STATUS NV_API_CALL os_registry_init(void)
   310	{
   311	    nv_parm_t *entry;
   312	    unsigned int i;
   313	    nvidia_stack_t *sp = NULL;
   314	
   315	    if (nv_kmem_cache_alloc_stack(&sp) != 0)
   316	    {
   317	        return NV_ERR_NO_MEMORY;
   318	    }
   319	
   320	    if (NVreg_RmNvlinkBandwidth != NULL)
   321	    {
   322	        rm_write_registry_string(sp, NULL,
   323	                                 "RmNvlinkBandwidth",
   324	                                 NVreg_RmNvlinkBandwidth,
   325	                                 strlen(NVreg_RmNvlinkBandwidth));
   326	    }
   327	
   328	    if (NVreg_RmMsg != NULL)
   329	    {
   330	        rm_write_registry_string(sp, NULL,
   331	                "RmMsg", NVreg_RmMsg, strlen(NVreg_RmMsg));
   332	    }
   333	
   334	    //
   335	    // CoherentGPUMemoryMode=driver just implies the older 
   336	    // EnableUserNUMAManagement=0 option
   337	    //
   338	    if (NVreg_CoherentGPUMemoryMode != NULL)
   339	    {
   340	        if (strcmp(NVreg_CoherentGPUMemoryMode, "driver") == 0)
   341	        {
   342	            NVreg_EnableUserNUMAManagement = 0;
   343	        }
   344	    }
   345	
   346	    rm_parse_option_string(sp, NVreg_RegistryDwords);
   347	
   348	    for (i = 0; (entry = &nv_parms[i])->name != NULL; i++)
   349	    {
   350	        rm_write_registry_dword(sp, NULL, entry->name, *entry->data);
   351	    }
   352	
   353	    nv_kmem_cache_free_stack(sp);
   354	
   355	    return NV_OK;
   356	}
   219	//
   220	// Structures for osPackageRegistry and osUnpackageRegistry
   221	//
   222	typedef struct PACKED_REGISTRY_ENTRY
   223	{
   224	    NvU32                   nameOffset;
   225	    NvU8                    type;
   226	    NvU32                   data;
   227	    NvU32                   length;
   228	} PACKED_REGISTRY_ENTRY;
   229	
   230	typedef struct PACKED_REGISTRY_TABLE
   231	{
   232	    NvU32                   size;
   233	    NvU32                   numEntries;
   234	    PACKED_REGISTRY_ENTRY   entries[0];
   235	} PACKED_REGISTRY_TABLE;
   236	
   237	// TODO: Merge with NV_REGISTRY_ENTRY_TYPE
   238	//
   239	// Values for PACKED_REGISTRY_ENTRY::type
   240	//
   241	#define REGISTRY_TABLE_ENTRY_TYPE_UNKNOWN  0
   242	#define REGISTRY_TABLE_ENTRY_TYPE_DWORD    1
   243	#define REGISTRY_TABLE_ENTRY_TYPE_BINARY   2
   244	#define REGISTRY_TABLE_ENTRY_TYPE_STRING   3
   245	
   246	typedef enum
   247	{
   248	    NV_REGISTRY_ENTRY_TYPE_UNKNOWN = 0,
   249	    NV_REGISTRY_ENTRY_TYPE_DWORD,
  1530	        regVal = FLD_SET_DRF_NUM(_PF0, _DEVICE_CONTROL_2, _LTR_MECHANISM_ENABLE, 0x1, regVal);
  1531	    }
  1532	    else
  1533	    {
  1534	        regVal = FLD_SET_DRF(_PF0, _DEVICE_CONTROL_2, _LTR_MECHANISM_ENABLE, _DEFAULT, regVal);
  1535	    }
  1536	
  1537	    status = GPU_BUS_CFG_CYCLE_WR32(pGpu, NV_PF0_DEVICE_CONTROL_2, regVal);
  1538	    if (status != NV_OK)
  1539	    {
  1540	        NV_PRINTF(LEVEL_ERROR, "Unable to write NV_PF0_DEVICE_CONTROL_2\n");
  1541	        return NV_ERR_GENERIC;
  1542	    }
  1543	
  1544	    return status;
  1545	}
  1546	
  1547	/*!
  1548	 * @brief Cache the device control status 2 register in the global variable.
  1549	 *
  1550	 * param[in]  pGpu        GPU object pointer
  1551	 * param[in]  pKernelBif  Kernel BIF object pointer
  1552	 */
  1553	void
  1554	kbifCacheDeviceControlStatus2Reg_GB100
  1555	(
  1556	    OBJGPU    *pGpu,
  1557	    KernelBif *pKernelBif
  1558	)
  1559	{
  1560	    NV_STATUS  status;
  1561	    NvU32      regVal;
  1562	
  1563	    status = GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_DEVICE_CONTROL_2, &regVal);
  1564	    if (status != NV_OK)
  1565	    {
  1566	        NV_PRINTF(LEVEL_ERROR, "Unable to read NV_PF0_DEVICE_CONTROL_2\n");
  1567	        return;
  1568	    }
  1569	
  1570	    pKernelBif->pf0DeviceControl2Reg = regVal;
  1571	}
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:159:static NV_STATUS _kgspAllocNotifyOpSharedSurface(OBJGPU *pGpu, KernelGsp *pKernelGsp);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4057:_kgspAllocNotifyOpSharedSurface(OBJGPU *pGpu, KernelGsp *pKernelGsp)
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4295:    nvStatus = _kgspAllocNotifyOpSharedSurface(pGpu, pKernelGsp);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4438:        // Cache the NV_PF0_DEVICE_CONTROL_2 register
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:833:            *pAddrReg = NV_PF0_DEVICE_CONTROL_2;
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:868:    if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_DEVICE_CONTROL_2, &regVal) != NV_OK)
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:870:        NV_PRINTF(LEVEL_INFO, "Read of NV_PF0_DEVICE_CONTROL_2 failed.\n");
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:876:    if (GPU_BUS_CFG_CYCLE_WR32(pGpu, NV_PF0_DEVICE_CONTROL_2, regVal) != NV_OK)
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:878:        NV_PRINTF(LEVEL_INFO, "Write of NV_PF0_DEVICE_CONTROL_2 failed.\n");
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1444:        status = GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_DEVICE_CONTROL_2, &regVal);
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1447:            NV_PRINTF(LEVEL_ERROR, "Unable to read NV_PF0_DEVICE_CONTROL_2\n");
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1453:        status = GPU_BUS_CFG_CYCLE_WR32(pGpu, NV_PF0_DEVICE_CONTROL_2, regVal);
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1456:            NV_PRINTF(LEVEL_ERROR, "Unable to write NV_PF0_DEVICE_CONTROL_2\n");
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1486:  status = GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_DEVICE_CONTROL_2, &regVal);
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1489:      NV_PRINTF(LEVEL_ERROR, "Unable to read NV_PF0_DEVICE_CONTROL_2\n");
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1521:    status = GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_DEVICE_CONTROL_2, &regVal);
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1524:        NV_PRINTF(LEVEL_ERROR, "Unable to read NV_PF0_DEVICE_CONTROL_2\n");
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1537:    status = GPU_BUS_CFG_CYCLE_WR32(pGpu, NV_PF0_DEVICE_CONTROL_2, regVal);
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1540:        NV_PRINTF(LEVEL_ERROR, "Unable to write NV_PF0_DEVICE_CONTROL_2\n");
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1563:    status = GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_DEVICE_CONTROL_2, &regVal);
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1566:        NV_PRINTF(LEVEL_ERROR, "Unable to read NV_PF0_DEVICE_CONTROL_2\n");
kernel-open/nvidia/os-interface.c:1132:NvU64 NV_API_CALL os_get_max_user_va(void)

exec
/bin/bash -lc "grep -RInE 'gsp_ga10x|NV_FIRMWARE_CHIP_FAMILY_GB20' src/{common,nvidia} kernel-open/common | grep -v -E 'bindata|\\.o:' | head -25; grep -nE 'bootInit|Preserve|KERNEL_SUSPEND_NOTIFIERS' kernel-open/nvidia/nv.c | tail -25; grep -RInE 'gpuPhysIoAddr\\s*=' src/nvidia | head -24; grep -RInE 'kbifCacheLinkCap|kbifGetPcieCap' src/nvidia/src/kernel/gpu/bif | head -30" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 50ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/arch/nvalloc/common/inc/nv-firmware-chip-family-select.h:66:                return NV_FIRMWARE_CHIP_FAMILY_GB20Y;
src/nvidia/arch/nvalloc/common/inc/nv-firmware-chip-family-select.h:68:                return NV_FIRMWARE_CHIP_FAMILY_GB20X;
src/nvidia/arch/nvalloc/common/inc/nv-firmware.h:48:    NV_FIRMWARE_CHIP_FAMILY_GB20X = 9,
src/nvidia/arch/nvalloc/common/inc/nv-firmware.h:50:    NV_FIRMWARE_CHIP_FAMILY_GB20Y = 12,
src/nvidia/arch/nvalloc/common/inc/nv-firmware.h:61:        case NV_FIRMWARE_CHIP_FAMILY_GB20Y: return "gb20y";
src/nvidia/arch/nvalloc/common/inc/nv-firmware.h:62:        case NV_FIRMWARE_CHIP_FAMILY_GB20X: return "gb20x";
src/nvidia/arch/nvalloc/common/inc/nv-firmware.h:94:            case NV_FIRMWARE_CHIP_FAMILY_GB20Y:  // fall through
src/nvidia/arch/nvalloc/common/inc/nv-firmware.h:95:            case NV_FIRMWARE_CHIP_FAMILY_GB20X:  // fall through
src/nvidia/arch/nvalloc/common/inc/nv-firmware.h:99:                return NV_FIRMWARE_FOR_NAME("gsp_ga10x");
src/nvidia/arch/nvalloc/common/inc/nv-firmware.h:117:            case NV_FIRMWARE_CHIP_FAMILY_GB20Y:  // fall through
src/nvidia/arch/nvalloc/common/inc/nv-firmware.h:118:            case NV_FIRMWARE_CHIP_FAMILY_GB20X:  // fall through
src/nvidia/arch/nvalloc/common/inc/nv-firmware.h:143:NV_FIRMWARE_DECLARE_GSP("gsp_ga10x")
kernel-open/common/inc/nv-firmware.h:51:    NV_FIRMWARE_CHIP_FAMILY_GB20X = 9,
kernel-open/common/inc/nv-firmware.h:53:    NV_FIRMWARE_CHIP_FAMILY_GB20Y = 12,
kernel-open/common/inc/nv-firmware.h:64:        case NV_FIRMWARE_CHIP_FAMILY_GB20Y: return "gb20y";
kernel-open/common/inc/nv-firmware.h:65:        case NV_FIRMWARE_CHIP_FAMILY_GB20X: return "gb20x";
kernel-open/common/inc/nv-firmware.h:97:            case NV_FIRMWARE_CHIP_FAMILY_GB20Y:  // fall through
kernel-open/common/inc/nv-firmware.h:98:            case NV_FIRMWARE_CHIP_FAMILY_GB20X:  // fall through
kernel-open/common/inc/nv-firmware.h:102:                return NV_FIRMWARE_FOR_NAME("gsp_ga10x");
kernel-open/common/inc/nv-firmware.h:120:            case NV_FIRMWARE_CHIP_FAMILY_GB20Y:  // fall through
kernel-open/common/inc/nv-firmware.h:121:            case NV_FIRMWARE_CHIP_FAMILY_GB20X:  // fall through
kernel-open/common/inc/nv-firmware.h:152:NV_FIRMWARE_DECLARE_GSP("gsp_ga10x")
4701:                      "PreserveVideoMemoryAllocations module parameter is set. "
src/nvidia/src/kernel/gpu_mgr/gpu_mgr.c:1966:        pGpu->busInfo.gpuPhysIoAddr   = pAttachArg->ioPhysAddr;
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4408:    rpcInfo->gpuPhysIoAddr         = pGpu->busInfo.gpuPhysIoAddr;

codex
The serial log identifies the GPU as a conventional PCI endpoint, even though its memory BARs were assigned. I also found that the oracle dumps commands before submission and that the decoder can silently turn missing bytes into zeros. I’m checking which stock inputs and guest-open checks can distinguish those cases.
exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot.rs | sed -n '20,180p'; grep -nEi 'HEADER_VERSION|version.*strict|VERSION(_OLD)?|0x030' reports/blackwell-gb202-r595-attempt-1-analysis.md reports/codex-review-r595-round19.md | head -15 | cut -c 1-320; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '525,565p'; ls -l target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/{kernel_gsp.c,message_queue_cpu.c}" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    20	pub const DEFAULT_VGA_WORKSPACE_SIZE: u64 = 0x10_0000;
    21	/// Hopper/Blackwell VGA workspace reservation (128 KiB, `_nv041391rm` `puVar1[0x18] = 0x20000`).
    22	pub const GH100_VGA_WORKSPACE_SIZE: u64 = 0x2_0000;
    23	/// Fixed 1 MiB WPR2 metadata / alignment guard below `gsp_fw_heap_offset` (`_nv041392rm`).
    24	pub const WPR2_META_GUARD_SIZE: u64 = 0x10_0000;
    25	
    26	/// 256-byte `GspFwWprMeta` handoff structure shared between CPU-RM, Booter/FSP, and GSP-RM.
    27	///
    28	/// Field offsets match `puVar1[0..32]` in `_nv041392rm` and `_nv041391rm`.
    29	#[repr(C)]
    30	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    31	pub struct GspFwWprMeta {
    32	    pub magic: u64,                         // +0x00
    33	    pub revision: u64,                      // +0x08
    34	    pub sysmem_addr_of_radix3_elf: u64,     // +0x10
    35	    pub size_of_radix3_elf: u64,            // +0x18
    36	    pub sysmem_addr_of_bootloader: u64,     // +0x20
    37	    pub size_of_bootloader: u64,            // +0x28
    38	    pub bootloader_code_offset: u64,        // +0x30
    39	    pub bootloader_data_offset: u64,        // +0x38
    40	    pub bootloader_manifest_offset: u64,    // +0x40
    41	    pub sysmem_addr_of_signature: u64,      // +0x48
    42	    pub size_of_signature: u64,             // +0x50
    43	    pub gsp_fw_rsvd_start: u64,             // +0x58
    44	    pub non_wpr_heap_offset: u64,           // +0x60
    45	    pub non_wpr_heap_size: u64,             // +0x68
    46	    pub gsp_fw_wpr_start: u64,              // +0x70
    47	    pub gsp_fw_heap_offset: u64,            // +0x78
    48	    pub gsp_fw_heap_size: u64,              // +0x80
    49	    pub gsp_fw_offset: u64,                 // +0x88
    50	    pub boot_bin_offset: u64,               // +0x90
    51	    pub frts_offset: u64,                   // +0x98
    52	    pub frts_size: u64,                     // +0xa0
    53	    pub gsp_fw_wpr_end: u64,                // +0xa8
    54	    pub fb_size: u64,                       // +0xb0
    55	    pub vga_workspace_offset: u64,          // +0xb8
    56	    pub vga_workspace_size: u64,            // +0xc0
    57	    pub boot_count: u64,                    // +0xc8
    58	    pub partition_rpc_padding: [u32; 4],    // +0xd0
    59	    pub sysmem_addr_of_crash_report: u64,   // +0xe0
    60	    pub size_of_crash_report: u32,          // +0xe8
    61	    pub ls_ucode_version: u32,              // +0xec
    62	    pub gsp_fw_heap_vf_partition_count: u8, // +0xf0
    63	    pub flags: u8,                          // +0xf1
    64	    pub padding: [u8; 2],                   // +0xf2
    65	    pub pmu_reserved_size: u32,             // +0xf4
    66	    pub verified: u64,                      // +0xf8
    67	}
    68	
    69	const _: () = assert!(core::mem::size_of::<GspFwWprMeta>() == 256);
    70	
    71	impl GspFwWprMeta {
    72	    pub const fn zeroed() -> Self {
    73	        Self {
    74	            magic: 0,
    75	            revision: 0,
    76	            sysmem_addr_of_radix3_elf: 0,
    77	            size_of_radix3_elf: 0,
    78	            sysmem_addr_of_bootloader: 0,
    79	            size_of_bootloader: 0,
    80	            bootloader_code_offset: 0,
    81	            bootloader_data_offset: 0,
    82	            bootloader_manifest_offset: 0,
    83	            sysmem_addr_of_signature: 0,
    84	            size_of_signature: 0,
    85	            gsp_fw_rsvd_start: 0,
    86	            non_wpr_heap_offset: 0,
    87	            non_wpr_heap_size: 0,
    88	            gsp_fw_wpr_start: 0,
    89	            gsp_fw_heap_offset: 0,
    90	            gsp_fw_heap_size: 0,
    91	            gsp_fw_offset: 0,
    92	            boot_bin_offset: 0,
    93	            frts_offset: 0,
    94	            frts_size: 0,
    95	            gsp_fw_wpr_end: 0,
    96	            fb_size: 0,
    97	            vga_workspace_offset: 0,
    98	            vga_workspace_size: 0,
    99	            boot_count: 0,
   100	            partition_rpc_padding: [0; 4],
   101	            sysmem_addr_of_crash_report: 0,
   102	            size_of_crash_report: 0,
   103	            ls_ucode_version: 0,
   104	            gsp_fw_heap_vf_partition_count: 0,
   105	            flags: 0,
   106	            padding: [0; 2],
   107	            pmu_reserved_size: 0,
   108	            verified: 0,
   109	        }
   110	    }
   111	
   112	    pub const fn is_verified(&self) -> bool {
   113	        self.magic == GSP_FW_WPR_META_MAGIC
   114	            && self.revision == GSP_FW_WPR_META_REVISION
   115	            && self.verified == GSP_FW_WPR_META_VERIFIED
   116	    }
   117	
   118	    /// Reads 620.70.06 `pagingConfig` (`+0xf2..+0xf4`, `NV_REG_STR_RM_GSP_PAGING_CONFIG`).
   119	    pub const fn paging_config(&self) -> u16 {
   120	        u16::from_le_bytes(self.padding)
   121	    }
   122	
   123	    /// Sets 620.70.06 `pagingConfig` (`+0xf2..+0xf4`, `NV_REG_STR_RM_GSP_PAGING_CONFIG`).
   124	    pub fn set_paging_config(&mut self, cfg: u16) {
   125	        self.padding = cfg.to_le_bytes();
   126	    }
   127	
   128	    /// Serializes this 256-byte `GspFwWprMeta` in little-endian wire layout into `out`.
   129	    pub fn write_le_bytes(&self, out: &mut [u8]) -> Option<usize> {
   130	        if out.len() < 256 {
   131	            return None;
   132	        }
   133	        let put64 = |buf: &mut [u8], off: usize, v: u64| {
   134	            buf[off..off + 8].copy_from_slice(&v.to_le_bytes());
   135	        };
   136	        let put32 = |buf: &mut [u8], off: usize, v: u32| {
   137	            buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
   138	        };
   139	        put64(out, 0x00, self.magic);
   140	        put64(out, 0x08, self.revision);
   141	        put64(out, 0x10, self.sysmem_addr_of_radix3_elf);
   142	        put64(out, 0x18, self.size_of_radix3_elf);
   143	        put64(out, 0x20, self.sysmem_addr_of_bootloader);
   144	        put64(out, 0x28, self.size_of_bootloader);
   145	        put64(out, 0x30, self.bootloader_code_offset);
   146	        put64(out, 0x38, self.bootloader_data_offset);
   147	        put64(out, 0x40, self.bootloader_manifest_offset);
   148	        put64(out, 0x48, self.sysmem_addr_of_signature);
   149	        put64(out, 0x50, self.size_of_signature);
   150	        put64(out, 0x58, self.gsp_fw_rsvd_start);
   151	        put64(out, 0x60, self.non_wpr_heap_offset);
   152	        put64(out, 0x68, self.non_wpr_heap_size);
   153	        put64(out, 0x70, self.gsp_fw_wpr_start);
   154	        put64(out, 0x78, self.gsp_fw_heap_offset);
   155	        put64(out, 0x80, self.gsp_fw_heap_size);
   156	        put64(out, 0x88, self.gsp_fw_offset);
   157	        put64(out, 0x90, self.boot_bin_offset);
   158	        put64(out, 0x98, self.frts_offset);
   159	        put64(out, 0xa0, self.frts_size);
   160	        put64(out, 0xa8, self.gsp_fw_wpr_end);
   161	        put64(out, 0xb0, self.fb_size);
   162	        put64(out, 0xb8, self.vga_workspace_offset);
   163	        put64(out, 0xc0, self.vga_workspace_size);
   164	        put64(out, 0xc8, self.boot_count);
   165	        put32(out, 0xd0, self.partition_rpc_padding[0]);
   166	        put32(out, 0xd4, self.partition_rpc_padding[1]);
   167	        put32(out, 0xd8, self.partition_rpc_padding[2]);
   168	        put32(out, 0xdc, self.partition_rpc_padding[3]);
   169	        put64(out, 0xe0, self.sysmem_addr_of_crash_report);
   170	        put32(out, 0xe8, self.size_of_crash_report);
   171	        put32(out, 0xec, self.ls_ucode_version);
   172	        out[0xf0] = self.gsp_fw_heap_vf_partition_count;
   173	        out[0xf1] = self.flags;
   174	        out[0xf2] = self.padding[0];
   175	        out[0xf3] = self.padding[1];
   176	        put32(out, 0xf4, self.pmu_reserved_size);
   177	        put64(out, 0xf8, self.verified);
   178	        Some(256)
   179	    }
   180	}
reports/blackwell-gb202-r595-attempt-1-analysis.md:55:| A | `wait_for_rm_init_done_r595`: `recv_rpc_r595` | Malformed or mismatched message-queue element (header, checksum, size or version disagreement between our 595 msgq layout and what GSP-RM wrote) |
reports/blackwell-gb202-r595-attempt-1-analysis.md:126:   - msgq element version and header size, checksum, `rxHdrOff`;
reports/blackwell-gb202-r595-attempt-1-analysis.md:144:| 2 | Strict received RPC header check: the archived module rejects any GSP message whose `header_version` / `signature` differ from the outbound constants (Codex verified this in the archived binary). Stock never checks these on receive | **fixed in tree**: lenien
reports/blackwell-gb202-r595-attempt-1-analysis.md:151:- Notes `0x47530030..3d` carry the step, the raw `NvStatus`, MAILBOX0/1, CPUCTL, HWCFG2, the FMC error scratch, the FSP scratch, and the element `seqNum` / `elemCount` plus RPC `header_version` / `length` / `function` / `rpc_result`.
reports/blackwell-gb202-r595-attempt-1-analysis.md:167:Candidate 2 alone may already be the cause: a GSP-sent header with a different version would have failed exactly like this.
reports/codex-review-r595-round19.md:274:| A | `wait_for_rm_init_done_r595`: `recv_rpc_r595` | Malformed or mismatched message-queue element (header, checksum, size or version disagreement between our 595 msgq layout and what GSP-RM wrote) |
reports/codex-review-r595-round19.md:345:   - msgq element version and header size, checksum, `rxHdrOff`;
reports/codex-review-r595-round19.md:363:| 2 | Strict received RPC header check: the archived module rejects any GSP message whose `header_version` / `signature` differ from the outbound constants (Codex verified this in the archived binary). Stock never checks these on receive | **fixed in tree**: lenient receive deco
reports/codex-review-r595-round19.md:370:- Notes `0x47530030..3d` carry the step, the raw `NvStatus`, MAILBOX0/1, CPUCTL, HWCFG2, the FMC error scratch, the FSP scratch, and the element `seqNum` / `elemCount` plus RPC `header_version` / `length` / `function` / `rpc_result`.
reports/codex-review-r595-round19.md:386:Candidate 2 alone may already be the cause: a GSP-sent header with a different version would have failed exactly like this.
reports/codex-review-r595-round19.md:461:440:    let ucode = if gsp_abi() == GspAbiVersion::R595 {
reports/codex-review-r595-round19.md:484:989:        if abi == GspAbiVersion::R595 {
reports/codex-review-r595-round19.md:486:1005:            GspAbiVersion::R580 | GspAbiVersion::R595 => gsp_transport::send_rpc_fragmented(
reports/codex-review-r595-round19.md:487:1022:            GspAbiVersion::R580 | GspAbiVersion::R595 => MSG_ELEM_HEADER_BYTES + RPC_HEADER_BYTES,
reports/codex-review-r595-round19.md:488:1034:                GspAbiVersion::R580 | GspAbiVersion::R595 => gsp_transport::recv_rpc(
grep: write error: Broken pipe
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
-rw-rw-r-- 1 darask darask 224189 Dec  4 12:24 target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c
-rw-rw-r-- 1 darask darask  27742 Dec  4 12:24 target/ext/ogkm-oracle/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c

exec
/bin/bash -lc "grep -nEi 'nv_parms|NV_DEFINE_REG_ENTRY|RmMsg|UseKernelSuspendNotifiers' kernel-open/nvidia/nv-reg.h | tail -115; nl -ba src/nvidia/arch/nvalloc/unix/src/osinit.c | sed -n '2725,2782p'; grep -nEi 'printbuf|kpmuLogBuf|PMU_RESERVED' src/nvidia/src/kernel/gpu/pmu/*.c | head -45; grep -nE 'pRpc->maxRpcSize|queueElementSizeMax|queueElementSizeMin|queueElementHdrSize' src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c | head -35" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
42: * use NV_DEFINE_REG_ENTRY and NV_DEFINE_PARAMS_TABLE_ENTRY to simplify definition
49:#define NV_DEFINE_REG_ENTRY(regkey, default_value)        \
52:#define NV_DEFINE_REG_ENTRY_GLOBAL(regkey, default_value) \
56:#define NV_DEFINE_REG_ENTRY(regkey, default_value)        \
58:#define NV_DEFINE_REG_ENTRY_GLOBAL(regkey, default_value) \
78: * this name that must be used in the NV_DEFINE_REG_ENTRY() macro.
257:#define __NV_RM_MSG RmMsg
580: *     NVreg_UseKernelSuspendNotifiers is enabled (default)
591: * Option: UseKernelSuspendNotifiers
603:#define __NV_USE_KERNEL_SUSPEND_NOTIFIERS UseKernelSuspendNotifiers
1018:NV_DEFINE_REG_ENTRY(__NV_RESMAN_DEBUG_LEVEL, ~0);
1019:NV_DEFINE_REG_ENTRY(__NV_RM_LOGON_RC, 1);
1020:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_MODIFY_DEVICE_FILES, 1);
1021:NV_DEFINE_REG_ENTRY(__NV_DEVICE_FILE_UID, 0);
1022:NV_DEFINE_REG_ENTRY(__NV_DEVICE_FILE_GID, 0);
1023:NV_DEFINE_REG_ENTRY(__NV_DEVICE_FILE_MODE, 0666);
1024:NV_DEFINE_REG_ENTRY(__NV_INITIALIZE_SYSTEM_MEMORY_ALLOCATIONS, 1);
1025:NV_DEFINE_REG_ENTRY(__NV_USE_PAGE_ATTRIBUTE_TABLE, ~0);
1026:NV_DEFINE_REG_ENTRY(__NV_ENABLE_PCIE_GEN3, 0);
1027:NV_DEFINE_REG_ENTRY(__NV_ENABLE_MSI, 1);
1028:NV_DEFINE_REG_ENTRY(__NV_ENABLE_STREAM_MEMOPS, 0);
1029:NV_DEFINE_REG_ENTRY(__NV_RM_PROFILING_ADMIN_ONLY_PARAMETER, 1);
1030:NV_DEFINE_REG_ENTRY(__NV_PRESERVE_VIDEO_MEMORY_ALLOCATIONS,
1032:NV_DEFINE_REG_ENTRY(__NV_ENABLE_S0IX_POWER_MANAGEMENT, 0);
1033:NV_DEFINE_REG_ENTRY(__NV_S0IX_POWER_MANAGEMENT_VIDEO_MEMORY_THRESHOLD, 256);
1034:NV_DEFINE_REG_ENTRY(__NV_DYNAMIC_POWER_MANAGEMENT, 3);
1035:NV_DEFINE_REG_ENTRY(__NV_DYNAMIC_POWER_MANAGEMENT_VIDEO_MEMORY_THRESHOLD, 200);
1036:NV_DEFINE_REG_ENTRY(__NV_ENABLE_GPU_FIRMWARE, NV_REG_ENABLE_GPU_FIRMWARE_DEFAULT_VALUE);
1037:NV_DEFINE_REG_ENTRY(__NV_ENABLE_GPU_FIRMWARE_LOGS, NV_REG_ENABLE_GPU_FIRMWARE_LOGS_ENABLE_ON_DEBUG);
1038:NV_DEFINE_REG_ENTRY(__NV_OPENRM_ENABLE_UNSUPPORTED_GPUS, 1);
1040:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_ENABLE_USER_NUMA_MANAGEMENT, 1);
1041:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_MEMORY_POOL_SIZE, 0);
1042:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_KMALLOC_HEAP_MAX_SIZE, 0);
1043:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_VMALLOC_HEAP_MAX_SIZE, 0);
1044:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_IGNORE_MMIO_CHECK, 0);
1045:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_NVLINK_DISABLE, 0);
1046:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_ENABLE_PCIE_RELAXED_ORDERING_MODE, 0);
1047:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_REGISTER_PCI_DRIVER, 1);
1048:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_REGISTER_PLATFORM_DEVICE_DRIVER, 1);
1049:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_ENABLE_RESIZABLE_BAR, 0);
1050:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_ENABLE_DBG_BREAKPOINT, 0);
1051:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_TEGRA_GPU_PG_MASK, ~0);
1052:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_ENABLE_NONBLOCKING_OPEN, 1);
1053:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_EXCLUDE_ALL_GPUS, NV_EXCLUDE_ALL_GPUS_DEFAULT);
1054:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_GPU_INIT_ON_PROBE, NV_GPU_INIT_ON_PROBE_DEFAULT);
1063:NV_DEFINE_REG_ENTRY(__NV_DMA_REMAP_PEER_MMIO, NV_DMA_REMAP_PEER_MMIO_ENABLE);
1065:NV_DEFINE_REG_ENTRY(__NV_RM_NVLINK_BW_LINK_COUNT, 0);
1066:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_IMEX_CHANNEL_COUNT, 2048);
1067:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_CREATE_IMEX_CHANNEL_0, 0);
1068:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_ENABLE_SYSTEM_MEMORY_POOLS, NV_ENABLE_SYSTEM_MEMORY_POOLS_DEFAULT);
1069:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_USE_KERNEL_SUSPEND_NOTIFIERS, 0);
1082:nv_parm_t nv_parms[] = {
1126:extern nv_parm_t nv_parms[];
  2725	            (nb_id_table[i].subsystem_device_id == subsystem_device_id) &&
  2726	            (nb_id_table[i].gpu_device_id == device_id))
  2727	        {
  2728	            vendor_id = subsystem_vendor_id;
  2729	            break;
  2730	        }
  2731	    }
  2732	
  2733	    if (vendor_id != 0)
  2734	    {
  2735	        for (i = 0; nb_reg_table[i].vendor_id != 0; i++)
  2736	        {
  2737	            if (nb_reg_table[i].vendor_id == vendor_id)
  2738	            {
  2739	                osWriteRegistryDword(pGpu, nb_reg_table[i].name,
  2740	                        nb_reg_table[i].data);
  2741	            }
  2742	        }
  2743	    }
  2744	}
  2745	
  2746	static void initUnixSpecificRegistry(
  2747	    OBJGPU *pGpu
  2748	)
  2749	{
  2750	    // By default, enable GPU reset on Unix
  2751	    osWriteRegistryDword(pGpu, "RMSecBusResetEnable", 1);
  2752	    osWriteRegistryDword(pGpu, "RMForcePcieConfigSave", 1);
  2753	
  2754	}
  2755	
  2756	void
  2757	osRemoveGpu(
  2758	    NvU32 domain,
  2759	    NvU8 bus,
  2760	    NvU8 device
  2761	)
  2762	{
  2763	    void   *handle;
  2764	
  2765	    handle = os_pci_init_handle(domain, bus, device, 0, NULL, NULL);
  2766	    if (handle != NULL)
  2767	    {
  2768	        os_pci_remove(handle);
  2769	    }
  2770	}
  2771	
  2772	/*
  2773	 * Check to see if this board supports GPU exclusion.
  2774	 */
  2775	static NvBool RmIsExcludingAllowed(
  2776	    nv_state_t *pNv
  2777	)
  2778	{
  2779	    NvU32 feature = 0;
  2780	    NvU32 brand;
  2781	
  2782	    // DGX-2/HGX-2 systems pre-date the PBI call
75:            KPMU_RESERVED_MEMORY_ALIGNMENT);
104:        return PMU_RESERVED_MEMORY_SURFACES_SIZE;
187:    NV_ASSERT_OR_RETURN(pKernelPmu->pPrintBuf == NULL, NV_ERR_INVALID_STATE);
192:    pKernelPmu->printBufSize = PMU_LOG_BUFFER_MAX_SIZE;
193:    pKernelPmu->pPrintBuf = portMemAllocNonPaged(pKernelPmu->printBufSize);
199:    libosLogAddLogEx(&pKernelPmu->logDecode, pKernelPmu->pPrintBuf, pKernelPmu->printBufSize,
228:    portMemFree(pKernelPmu->pPrintBuf);
229:    pKernelPmu->pPrintBuf = NULL;
238:kpmuLogBuf_IMPL
246:    NV_ASSERT_OR_RETURN_VOID(pKernelPmu->pPrintBuf != NULL);
248:    portMemCopy(pKernelPmu->pPrintBuf, pKernelPmu->printBufSize,
73:    pRmQueueInfo->queueElementHdrSize = NV_OFFSETOF(GSP_MSG_QUEUE_ELEMENT, rpc);
74:    pRmQueueInfo->queueElementSizeMin = RM_PAGE_SIZE;
75:    pRmQueueInfo->queueElementSizeMax = RM_PAGE_SIZE * 16;
97:        regStatusQueueSize = NV_MAX(pRmQueueInfo->queueElementSizeMax, regStatusQueueSize);
138:                   pMQI->queueElementSizeMax + msgqGetMetaSize();
150:    pMQI->pMetaData = (void *)((NvUPtr)pMQI->pCmdQueueElement + pMQI->queueElementSizeMax);
163:                pMQI->queueElementSizeMin,
358:                          (*ppMQI)->statusQueueSize, (*ppMQI)->queueElementSizeMin);
470:    NvU32      msgLen           = pMQI->queueElementHdrSize +
474:        (msgLen > pMQI->queueElementSizeMax))
487:    pCQE->elemCount = gspMsgQueueBytesToElements(msgLen, pMQI->queueElementSizeMin);
499:                               (pCQE->elemCount * pMQI->queueElementSizeMin) - pMQI->queueElementHdrSize,
500:                               pSrc + pMQI->queueElementHdrSize,
503:                               pSrc + pMQI->queueElementHdrSize,
520:        pCQE->checkSum = _checkSum32(pSrc, pCQE->elemCount * pMQI->queueElementSizeMin);
574:        portMemCopy(pNextElement, pMQI->queueElementSizeMin,
575:                    pSrc, pMQI->queueElementSizeMin);
576:        pSrc += pMQI->queueElementSizeMin;
659:            portMemCopy(pTgt, pMQI->queueElementSizeMin,
660:                        pNextElement, pMQI->queueElementSizeMin);
661:            pTgt += pMQI->queueElementSizeMin;
688:                                   (nElements * pMQI->queueElementSizeMin));
692:                                   (pMQI->queueElementHdrSize +
753:                               (nElements * pMQI->queueElementSizeMin) - pMQI->queueElementHdrSize,
754:                               ((NvU8*)pMQI->pCmdQueueElement) + pMQI->queueElementHdrSize,
758:                               ((NvU8*)pMQI->pCmdQueueElement) + pMQI->queueElementHdrSize,
771:    msgLen = pMQI->queueElementHdrSize + pMQI->pCmdQueueElement->rpc.length;
774:        (msgLen > pMQI->queueElementSizeMax))

exec
/bin/bash -lc "find . -name '*wpr*' -o -name 'gsp_fw_heap.h'; nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '4049,4110p;4840,5005p'; grep -RInE 'ioPhysAddr\\s*=|NotifyOpSharedSurface|AllocRmStateMonitorBuffer' src/nvidia/arch/nvalloc/unix src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -30" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
./src/nvidia/inc/kernel/gpu/gsp/gsp_fw_heap.h
./src/nvidia/arch/nvalloc/common/inc/gsp/gsp_fw_wpr_meta.h
./src/common/inc/swref/published/hopper/gh100/hwproject.h
./src/common/inc/swref/published/ampere/ga100/hwproject.h
./src/common/inc/swref/published/blackwell/gb202/hwproject.h
./src/common/inc/swref/published/blackwell/gb10b/hwproject.h
./src/common/inc/swref/published/blackwell/gb20b/hwproject.h
./src/common/inc/swref/published/blackwell/gb100/hwproject.h
./src/common/inc/swref/published/turing/tu102/hwproject.h
  4049	    }
  4050	
  4051	    pKernelGsp->pMemDesc_simAccessBuf = NULL;
  4052	    pKernelGsp->pSimAccessBuf         = NULL;
  4053	    pKernelGsp->pSimAccessBufPriv     = NULL;
  4054	}
  4055	
  4056	static NV_STATUS
  4057	_kgspAllocNotifyOpSharedSurface(OBJGPU *pGpu, KernelGsp *pKernelGsp)
  4058	{
  4059	    NvP64 pVa   = NvP64_NULL;
  4060	    NvP64 pPriv = NvP64_NULL;
  4061	    NV_STATUS nvStatus;
  4062	    NvU64 flags = MEMDESC_FLAGS_NONE;
  4063	
  4064	    //
  4065	    // On systems with SEV enabled, the fault buffer flush sequence memory should be allocated
  4066	    // in unprotected sysmem as GSP will be writing to this location to let the guest
  4067	    // know a the issued notify op has finished as well as the status of the operation.
  4068	    //
  4069	    flags |= MEMDESC_FLAGS_ALLOC_IN_UNPROTECTED_MEMORY;
  4070	
  4071	    NV_ASSERT_OK_OR_GOTO(nvStatus,
  4072	        memdescCreate(&pKernelGsp->pNotifyOpSurfMemDesc,
  4073	                      pGpu,
  4074	                      sizeof(NotifyOpSharedSurface),
  4075	                      RM_PAGE_SIZE,
  4076	                      NV_FALSE, ADDR_SYSMEM, NV_MEMORY_UNCACHED,
  4077	                      flags),
  4078	        error_cleanup);
  4079	
  4080	        memdescTagAlloc(nvStatus,
  4081	                NV_FB_ALLOC_RM_INTERNAL_OWNER_GSP_NOTIFY_OP_SURFACE, pKernelGsp->pNotifyOpSurfMemDesc);
  4082	        NV_ASSERT_OK_OR_GOTO(nvStatus, nvStatus, error_cleanup);
  4083	
  4084	    NV_ASSERT_OK_OR_GOTO(nvStatus,
  4085	        memdescMap(pKernelGsp->pNotifyOpSurfMemDesc, 0,
  4086	                   memdescGetSize(pKernelGsp->pNotifyOpSurfMemDesc),
  4087	                   NV_TRUE, NV_PROTECT_READ_WRITE,
  4088	                   &pVa, &pPriv),
  4089	        error_cleanup);
  4090	
  4091	    pKernelGsp->pNotifyOpSurf = (NotifyOpSharedSurface*)pVa;
  4092	    pKernelGsp->pNotifyOpSurfPriv = pPriv;
  4093	
  4094	    portMemSet(pKernelGsp->pNotifyOpSurf, 0, memdescGetSize(pKernelGsp->pNotifyOpSurfMemDesc));
  4095	
  4096	error_cleanup:
  4097	    if (nvStatus != NV_OK)
  4098	        _kgspFreeNotifyOpSharedSurface(pGpu, pKernelGsp);
  4099	
  4100	    return nvStatus;
  4101	}
  4102	
  4103	static void
  4104	_kgspFreeNotifyOpSharedSurface(OBJGPU *pGpu, KernelGsp *pKernelGsp)
  4105	{
  4106	    if (pKernelGsp->pNotifyOpSurfMemDesc != NULL)
  4107	    {
  4108	        memdescUnmap(pKernelGsp->pNotifyOpSurfMemDesc,
  4109	                     NV_TRUE,
  4110	                     pKernelGsp->pNotifyOpSurf,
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
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:159:static NV_STATUS _kgspAllocNotifyOpSharedSurface(OBJGPU *pGpu, KernelGsp *pKernelGsp);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:160:static void _kgspFreeNotifyOpSharedSurface(OBJGPU *pGpu, KernelGsp *pKernelGsp);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:3880:kgspAllocRmStateMonitorBuffer(OBJGPU *pGpu, KernelGsp *pKernelGsp)
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4057:_kgspAllocNotifyOpSharedSurface(OBJGPU *pGpu, KernelGsp *pKernelGsp)
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4074:                      sizeof(NotifyOpSharedSurface),
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4091:    pKernelGsp->pNotifyOpSurf = (NotifyOpSharedSurface*)pVa;
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4098:        _kgspFreeNotifyOpSharedSurface(pGpu, pKernelGsp);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4104:_kgspFreeNotifyOpSharedSurface(OBJGPU *pGpu, KernelGsp *pKernelGsp)
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4295:    nvStatus = _kgspAllocNotifyOpSharedSurface(pGpu, pKernelGsp);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4963:    NV_CHECK_OK(status, LEVEL_ERROR, kgspAllocRmStateMonitorBuffer(pGpu, pKernelGsp));
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:5244:    _kgspFreeNotifyOpSharedSurface(pGpu, pKernelGsp);

exec
/bin/bash -lc "gzip -cd target/vm-gb202-oracle/initramfs.cpio.gz | cpio -itv --quiet; grep -nEi 'qemu|timeout|append|device|accel|smp|nographic|rtc' run-attempt.sh | tail -35; ls -a reports/*oracle* | tail -22" in /mnt/6tb/nvdriver
 succeeded in 124ms:
drwxrwxr-x   8 root     root            0 Dec  4 12:25 .
-rwxrwxr-x   1 root     root         1018 Dec  4 12:25 init
drwxrwxr-x   2 root     root            0 Dec  4 12:25 sys
drwxrwxr-x   3 root     root            0 Dec  4 12:25 lib
drwxrwxr-x   3 root     root            0 Dec  4 12:25 lib/firmware
drwxrwxr-x   3 root     root            0 Dec  4 12:25 lib/firmware/nvidia
drwxrwxr-x   2 root     root            0 Dec  4 12:25 lib/firmware/nvidia/595.99.02
-rw-r--r--   1 root     root     72873968 Dec  4 12:25 lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
drwxrwxr-x   2 root     root            0 Dec  4 12:25 tmp
drwxrwxr-x   2 root     root            0 Dec  4 12:25 proc
-rw-rw-r--   1 root     root     36773896 Dec  4 12:25 nvidia.ko
drwxrwxr-x   2 root     root            0 Dec  4 12:25 bin
-rwxr-xr-x   1 root     root      2190672 Dec  4 12:25 bin/busybox
drwxrwxr-x   2 root     root            0 Dec  4 12:25 dev
crw-rw-r--   1 root     root       5,   1 Dec  4 12:25 dev/console
3:timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 -global q35-pcihost.pci-hole64-size=512G -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 -kernel target/vm/vmlinuz -initrd target/vm-gb202/initramfs.cpio.gz -append "console=ttyS0 panic=-1" -display none -monitor none -serial file:reports/blackwell-gb202-r595-attempt-serial.log
4:echo $? > target/vm-gb202/qemu.rc
reports/mmu-oracle.json
reports/native-fifo-init-oracle.json
reports/native-fifo-method-size-oracle.json
reports/native-fifo-oracle.json
reports/native-fifo-reset-oracle.json
reports/native-fifo-runlist-header-oracle.json
reports/native-vram-pramin-oracle.json
reports/native-vram-pramin-read-oracle.json
reports/native-vram-size-oracle.json
reports/oracle-gsp-595.json
reports/ramin-oracle.json
reports/registry-string-nbsi-oracle.json
reports/rm-device-controls-oracle.json
reports/rom-oracle-check-validation.json
reports/root-migration-oracle.json
reports/timeout-config-oracle-check.log
reports/timeout-config-oracle.log
reports/timeout-registry-oracle-check.log
reports/timeout-registry-oracle.log
reports/timer-alarm-oracle-check.log
reports/timer-state-load-oracle-check.log
reports/timer-state-load-oracle.json

exec
/bin/bash -lc "grep -nEi 'NV_GPU_INIT_ON_PROBE_DEFAULT|GpuInitOnProbe' kernel-open/nvidia/{nv-reg.h,nv-pci.c,nv.c}; nl -ba src/nvidia/src/kernel/gpu/pmu/kernel_pmu.c | sed -n '51,113p;173,254p'; grep -nE 'REGION|flags|pmuReserved|paging|verified|REVISION' src/nvidia/arch/nvalloc/common/inc/gsp/gsp_fw_wpr_meta.h | tail -45; nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '292,318p;351,386p;465,485p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
kernel-open/nvidia/nv-reg.h:998: * Option: NVreg_GpuInitOnProbe
kernel-open/nvidia/nv-reg.h:1008: #define __NV_GPU_INIT_ON_PROBE GpuInitOnProbe
kernel-open/nvidia/nv-reg.h:1010: #define NV_GPU_INIT_ON_PROBE_DEFAULT 0
kernel-open/nvidia/nv-reg.h:1054:NV_DEFINE_REG_ENTRY_GLOBAL(__NV_GPU_INIT_ON_PROBE, NV_GPU_INIT_ON_PROBE_DEFAULT);
kernel-open/nvidia/nv-pci.c:2064:    /* Initialize per-device init_on_probe from registry value NVreg_GpuInitOnProbe */
kernel-open/nvidia/nv-pci.c:2065:    nvl->init_on_probe = (NVreg_GpuInitOnProbe != 0);
nl: src/nvidia/src/kernel/gpu/pmu/kernel_pmu.c: No such file or directory
42: *   ---------------------------- <- gspFwWprEnd + frtsSize + pmuReservedSize
193:    NvU8 flags;
204:    NvU32 pmuReservedSize;
207:    NvU64 verified;  // 0x0 -> unverified, 0xa0a0a0a0a0a0a0a0 -> verified
211:#define GSP_FW_WPR_META_REVISION  1
214:#define GSP_FW_WPR_HEAP_FREE_REGION_COUNT 128
230:    GspFwHeapFreeRegion regions[GSP_FW_WPR_HEAP_FREE_REGION_COUNT];
   292	        }
   293	        // Find the first host bridge
   294	        if (clFindFHBAndGetChipsetInfoIndex(pCl, &chipsetInfoIndex) == NV_OK)
   295	        {
   296	            pCl->Chipset = chipsetInfo[chipsetInfoIndex].chipset;
   297	            // If the chipset info is not found, chipsetInfo[chipsetInfoIndex].setupFunc = NULL
   298	            if ((chipsetInfo[chipsetInfoIndex].setupFunc != NULL) &&
   299	                (chipsetInfo[chipsetInfoIndex].setupFunc(pCl) != NV_OK))
   300	            {
   301	                NV_PRINTF(LEVEL_ERROR, "*** Chipset Setup Function Error!\n");
   302	            }
   303	        }
   304	        else
   305	        {
   306	            NV_PRINTF(LEVEL_WARNING,
   307	                      "*** Chipset has no definition! (vendor ID 0x%04x, device ID 0x%04x)\n",
   308	                      pCl->FHBBusInfo.vendorID, pCl->FHBBusInfo.deviceID);
   309	        }
   310	        if (pOS->getProperty(pOS, PDB_PROP_OS_DOES_NOT_ALLOW_DIRECT_PCIE_MAPPINGS))
   311	        {
   312	            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ, NV_TRUE);
   313	            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
   314	        }
   315	
   316	        if (NVCPU_IS_FAMILY_ARM)
   317	        {
   318	            for (i=0; armChipsetAllowListInfo[i].vendorID; i++)
   351	             (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ))) &&
   352	             !(IS_SIM_MODS(GPU_GET_OS(pGpu))))
   353	        {
   354	            if (clStorePcieConfigSpaceBaseFromMcfg(pCl) == NV_OK)
   355	            {
   356	                pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
   357	            }
   358	        }
   359	#endif // !defined(NVCPU_PPC64LE)
   360	
   361	        _objClPostSetupFuncRegkeyOverrides(pGpu, pCl);
   362	        pCl->ChipsetInitialized = NV_TRUE;
   363	
   364	        //
   365	        // Verify PCI Express Enhanced configuration space of First Host Bridge
   366	        // through vendor ID and device ID
   367	        //
   368	
   369	        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
   370	        {
   371	            if (clPcieReadDword(pCl,
   372	                                pCl->FHBAddr.domain,
   373	                                pCl->FHBAddr.bus,
   374	                                pCl->FHBAddr.device,
   375	                                pCl->FHBAddr.func,
   376	                                0)
   377	               != (NvU32)(pCl->FHBBusInfo.vendorID | pCl->FHBBusInfo.deviceID << 16))
   378	            {
   379	                NV_PRINTF(LEVEL_ERROR,
   380	                          "*** PCI-E config space not consistent with PCI config space, FHB vendor ID and device ID not equal!\n");
   381	                NV_PRINTF(LEVEL_ERROR,
   382	                          "*** Setting PCI-E config space inaccessible!\n");
   383	                pCl->setProperty(pCl,PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
   384	                clFreePcieConfigSpaceBase(pCl);
   385	            }
   386	        }
   465	        }
   466	    }
   467	
   468	    // Verify PCI Express Enhanced configuration space through vendor ID and device ID
   469	    if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) &&
   470	        pGpu->gpuClData.rootPort.addr.valid)
   471	    {
   472	        if (clPcieReadDword(pCl,
   473	               pGpu->gpuClData.rootPort.addr.domain,
   474	               pGpu->gpuClData.rootPort.addr.bus,
   475	               pGpu->gpuClData.rootPort.addr.device,
   476	               pGpu->gpuClData.rootPort.addr.func,
   477	               0)
   478	           != (NvU32)(pGpu->gpuClData.rootPort.VendorID | pGpu->gpuClData.rootPort.DeviceID << 16))
   479	        {
   480	            NV_PRINTF(LEVEL_ERROR,
   481	                      "*** PCI-E config space not consistent with PCI config space, root port vendor ID and device ID not equal!\n");
   482	            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
   483	            clFreePcieConfigSpaceBase(pCl);
   484	        }
   485	    }

exec
/bin/bash -lc "grep -RInE 'osWriteRegistryDword\\(pGpu|osWriteRegistryDword\\(NULL' src/nvidia/arch/nvalloc/unix/src/osinit.c | head -80; grep -RInE 'PDB_PROP_CL_IS_CHIPSET_IO_COHERENT|PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE' src/nvidia/src/kernel/platform/chipset | grep -E 'setProperty' | head -25; grep -nE 'ioPhysAddr|gpuPhysInstAddr|pAttachArg->regPhysAddr' src/nvidia/src/kernel/gpu_mgr/gpu_mgr.c | head -30; grep -RInE 'ioPhysAddr[[:space:]]*=' src/nvidia | head -25; grep -n 'DEVICE_MINOR\\|Device Minor' kernel-open/nvidia/nv-procfs.c | head -10" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
207:        osWriteRegistryDword(NULL,
225:        osWriteRegistryDword(NULL, NV_REG_STR_RM_STREAM_MEMOPS, data);
237:        osWriteRegistryDword(NULL,
245:        osWriteRegistryDword(NULL, NV_REG_STR_RM_NVLINK_CONTROL, 0x1);
252:        osWriteRegistryDword(NULL,
2739:                osWriteRegistryDword(pGpu, nb_reg_table[i].name,
2751:    osWriteRegistryDword(pGpu, "RMSecBusResetEnable", 1);
2752:    osWriteRegistryDword(pGpu, "RMForcePcieConfigSave", 1);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:150:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:182:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:238:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:329:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:350:        pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:376:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:403:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:425:        pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:442:    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:466:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:509:    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:559:                pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:945:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:956:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:974:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:989:        pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:994:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1024:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1209:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1225:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1237:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1253:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1265:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1290:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1302:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_TRUE);
1965:        pGpu->busInfo.gpuPhysInstAddr = pAttachArg->instPhysAddr;
1966:        pGpu->busInfo.gpuPhysIoAddr   = pAttachArg->ioPhysAddr;
1984:            if (!pGpu->busInfo.gpuPhysInstAddr)
1990:                pGpu->busInfo.gpuPhysInstAddr = pGpu->busInfo.gpuPhysAddr + 0x00700000;  // aka NV_PRAMIN
158:    seq_printf(s, "Device Minor: \t %u\n", nvl->minor_num);

exec
/bin/bash -lc "nl -ba target/vm-gb202-oracle/root/init; gzip -cd target/vm-gb202-oracle/initramfs.cpio.gz | cpio --quiet -i --to-stdout init | nl -ba; sha256sum target/vm-gb202{,-oracle}/root/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin; grep -nEi 'SBDF|boot.*mode|VG|GB202' reports/blackwell-gb202-r595-attempt-1-analysis.md | head -20; cat target/vm-gb202/firmware.sha256" in /mnt/6tb/nvdriver
 succeeded in 199ms:
     1	#!/bin/busybox sh
     2	/bin/busybox --install -s /bin
     3	mount -t proc proc /proc
     4	mount -t sysfs sysfs /sys
     5	mount -t devtmpfs devtmpfs /dev
     6	echo GB202_ORACLE_START
     7	verdict=FAIL
     8	bdf=""
     9	for d in /sys/bus/pci/devices/*; do
    10	    [ "$(cat $d/vendor):$(cat $d/device)" = "0x10de:0x2bb1" ] && bdf=$(basename $d) && break
    11	done
    12	if [ -z "$bdf" ]; then
    13	    echo GB202_ORACLE_NO_GPU
    14	elif insmod /nvidia.ko; then
    15	    [ -e /dev/nvidiactl ] || mknod /dev/nvidiactl c 195 255
    16	    [ -e /dev/nvidia0 ] || mknod /dev/nvidia0 c 195 0
    17	    # One open: stock RmInitAdapter boots GSP-RM; the close lets stock unload it again.
    18	    timeout 180 sh -c "exec 3</dev/nvidia0; exec 3<&-"; rc=$?; echo GB202_ORACLE_OPEN_RC=$rc
    19	    [ $rc -eq 0 ] && verdict=OK
    20	    sleep 2
    21	    echo GB202_ORACLE_DMESG_BEGIN
    22	    dmesg | grep -E "NVORACLE|NVRM|nvidia" || true
    23	    echo GB202_ORACLE_DMESG_END
    24	else
    25	    echo GB202_ORACLE_INSMOD_FAIL
    26	    dmesg | tail -40
    27	fi
    28	if [ $verdict = OK ]; then echo GB202_ORACLE_OPEN_OK; else echo GB202_ORACLE_OPEN_FAIL; fi
    29	sync
    30	poweroff -f
     1	#!/bin/busybox sh
     2	/bin/busybox --install -s /bin
     3	mount -t proc proc /proc
     4	mount -t sysfs sysfs /sys
     5	mount -t devtmpfs devtmpfs /dev
     6	echo GB202_ORACLE_START
     7	verdict=FAIL
     8	bdf=""
     9	for d in /sys/bus/pci/devices/*; do
    10	    [ "$(cat $d/vendor):$(cat $d/device)" = "0x10de:0x2bb1" ] && bdf=$(basename $d) && break
    11	done
    12	if [ -z "$bdf" ]; then
    13	    echo GB202_ORACLE_NO_GPU
    14	elif insmod /nvidia.ko; then
    15	    [ -e /dev/nvidiactl ] || mknod /dev/nvidiactl c 195 255
    16	    [ -e /dev/nvidia0 ] || mknod /dev/nvidia0 c 195 0
    17	    # One open: stock RmInitAdapter boots GSP-RM; the close lets stock unload it again.
    18	    timeout 180 sh -c "exec 3</dev/nvidia0; exec 3<&-"; rc=$?; echo GB202_ORACLE_OPEN_RC=$rc
    19	    [ $rc -eq 0 ] && verdict=OK
    20	    sleep 2
    21	    echo GB202_ORACLE_DMESG_BEGIN
    22	    dmesg | grep -E "NVORACLE|NVRM|nvidia" || true
    23	    echo GB202_ORACLE_DMESG_END
    24	else
    25	    echo GB202_ORACLE_INSMOD_FAIL
    26	    dmesg | tail -40
    27	fi
    28	if [ $verdict = OK ]; then echo GB202_ORACLE_OPEN_OK; else echo GB202_ORACLE_OPEN_FAIL; fi
    29	sync
    30	poweroff -f
f2848c5da315a636a4b03945b9edebb762eda2140df750ce2cf140b9d4b19fc3  target/vm-gb202/root/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
f2848c5da315a636a4b03945b9edebb762eda2140df750ce2cf140b9d4b19fc3  target/vm-gb202-oracle/root/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
1:# GB202 R595 VFIO attempt 1: failure analysis (2026-12-04)
4:- `reports/blackwell-gb202-r595-attempt-serial.log`
5:- `target/vm-gb202/qemu.rc` (0)
8:`vfio_gb202_plan.py --score` reports **FAIL**:
10:- One open returned EIO (`GB202_R595_OPEN_RC=1`).
11:- The guest's verdict line was `GB202_R595_ATTEMPT_FAIL`.
143:| 1 | `GSP_LOAD_EXEC_HS_BINARY` (0x1027): GB202 stock runs `kgspLoadAndExecuteHsBinary_GA102` (suspend, falcon DMA + PKC, resume). We return NOT_SUPPORTED at once. `GENERIC_BOOTLOADER` (0x1026) is unsupported on GB202 in stock too, but stock logs and keeps polling, where we abort | **open**: needs the HS service (or log-and-continue for 0x1026) |
173:| Candidate 1 (`GSP_LOAD_EXEC_*`) | Recorded rather than aborting: the wait continues, as stock does after a failed handler. The count and last function are kept in `GspRpcQueue::rpc_diag`, which survives a timeout (snapshot word 24 / note `0x47530048`). The HS-binary service itself is **not implemented**. If GSP-RM on GB202 needs it, attempt 2 ends in the 6 s INIT_DONE timeout with this word set. That is a diagnosis, not a pass. |
190:| Boot events | `GspRpcQueue::rpc_diag` (`gsp_boot_r595::diag`) holds the unserviced LOAD_EXEC requests and the first `OS_ERROR_LOG`: Xid (`exceptType`), the previous Xid, and up to 64 bytes of `errString` (up to its NUL). These survive a timeout. The first `GSP_LOAD_EXEC_HS_BINARY` request's 80-byte `GspLoadExecHsBinaryParams` is also kept, as the input a GB202 port of `kgspLoadAndExecuteHsBinary_GA102` would need (GB202 binds the real handler and the real `kgspExecuteCoreResume_TU102`). Noted at `0x47530050..77` |
f2848c5da315a636a4b03945b9edebb762eda2140df750ce2cf140b9d4b19fc3

exec
/bin/bash -lc "grep -nE 'normal_boot|QUEUE_ELEMENT|CMD_QUEUE|STATUS_QUEUE|profiler' src/nvidia/src/gpu/gsp_queues.rs | head -58; nl -ba reports/blackwell-gb202-r595-attempt-serial.log | grep -Em4 '29c0|MCFG|Q35'; grep -nE 'IS_CHIPSET_IN_ASPM|UPSTREAM_LTR|UNSUPPORTED_CHIPSET|CHIPSET_IO_COHERENT' src/nvidia/src/gpu/gsp_sysinfo_595.rs; nl -ba reports/blackwell-rtxpro6000-resume.md | head -37" in /mnt/6tb/nvdriver
 succeeded in 0ms:
25:/// `offsetof(GSP_MSG_QUEUE_ELEMENT, rpc)`.
26:pub const QUEUE_ELEMENT_HDR_SIZE: u64 = 0x30;
28:pub const QUEUE_ELEMENT_SIZE_MIN: u64 = RM_PAGE_SIZE;
30:pub const QUEUE_ELEMENT_SIZE_MAX: u64 = RM_PAGE_SIZE * 16;
34:pub const QUEUE_ELEMENT_ALIGN_LOG2: u32 = 12;
210:            QUEUE_ELEMENT_SIZE_MIN as u32,
212:            QUEUE_ELEMENT_ALIGN_LOG2,
251:    pub profiler: (u64, u64),
258:    /// profiler buffer and the default `RmGspStackPlacement` (DMEM stack).
260:    pub const fn normal_boot(
276:            profiler: (0, 0),
295:        put(0x20, &QUEUE_ELEMENT_HDR_SIZE.to_le_bytes());
296:        put(0x28, &QUEUE_ELEMENT_SIZE_MIN.to_le_bytes());
297:        put(0x30, &QUEUE_ELEMENT_SIZE_MAX.to_le_bytes());
299:        put(0x3c, &(QUEUE_ELEMENT_ALIGN_LOG2).to_le_bytes());
306:        put(0x58, &self.profiler.0.to_le_bytes());
307:        put(0x60, &self.profiler.1.to_le_bytes());
390:            hex(&GspArgumentsCached595::normal_boot(&l, 0x0000_0012_3456_7000, 3, 0).encode())
397:        let a = GspArgumentsCached595::normal_boot(&l, 0xdead_b000, 0, 0x7000).encode();
    28	[    0.000000] DMI: QEMU Standard PC (Q35 + ICH9, 2009), BIOS 1.17.0-debian-1.17.0-1ubuntu1 04/01/2014
    51	[    0.003655] ACPI: MCFG 0x000000007FFE2426 00003C (v01 BOCHS  BXPC     00000001 BXPC 00000001)
    58	[    0.003661] ACPI: Reserving MCFG table memory at [mem 0x7ffe2426-0x7ffe2461]
   240	[    0.184412] pci 0000:00:00.0: [8086:29c0] type 00 class 0x060000 conventional PCI endpoint
41:    pub const IS_CHIPSET_IN_ASPM_POR_LIST: u32 = 7;
43:    pub const UPSTREAM_LTR_SUPPORTED: u32 = 26;
44:    pub const UNSUPPORTED_CHIPSET: u32 = 30;
45:    pub const IS_CHIPSET_IO_COHERENT: u32 = 31;
     1	# RTX PRO 6000 Blackwell work — paused for the `iommu=pt` reboot (2026-12-02)
     2	
     3	## Status 2026-12-04 — VM validation unblocked
     4	
     5	- `target/vm/vmlinuz` supplied by the operator (verified: size, sha256, build string = running
     6	  kernel). Guest boots with `kho=off`; `guest`, `guest_iommu`, `result_gate` pass. Gate 28/29
     7	  (`test_native_compute` waits for an open-gpu-doc checkout).
     8	- GB202 preflight: only the gate-enabled build is missing, by design. The hardware attempt
     9	  needs its own approval (user + Muse, desktop handoff).
    10	
    11	## Status 2026-12-03 ~22:00 local — Codex round 6 addressed
    12	
    13	- Boot claim + separate recovery latch (checked before the firmware request), GFW/fuse/CC
    14	  admission before bus mastering, BME readback, validity checks on fuse/FB/CPUCTL, final
    15	  drain in reply waits, single clock-boost cleanup point, stricter VM tooling.
    16	- First hardware attempt: `python3 tools/blackwell/vfio_gb202_plan.py` (read-only) must say
    17	  READY apart from the gate; then build with `R595_GB20X_FSP_BOOT_ENABLED = true` only for
    18	  the approved session and follow its printed steps.
    19	
    20	## Status 2026-12-03 ~21:00 local — Codex rounds 4–5 addressed, round 6 running
    21	
    22	- Fixed since round 3: bus mastering before COT; never free after a possible COT without a
    23	  valid halt (park + recovery latch, -EBUSY on re-open); PRI/all-ones reads never count as
    24	  halted; HW CC-mode and debug-fuse refusal; clock-boost query/enable/disable incl. failures;
    25	  WPR2 check at stock position; paged queue fallback (+ DMA slots 256); CONTINUATION_RECORD
    26	  with stock sequence accounting; wall-clock deadlines for INIT_DONE / unload; notify page;
    27	  stock BAR enumeration + PRAMIN fallback.
    28	- Gate (no `live`): 24/29 pass. Remaining 5 need the operator: target/vm/vmlinuz (root-only
    29	  /boot image: `sudo cat /boot/vmlinuz-$(uname -r) > target/vm/vmlinuz`) for the 4 VM steps,
    30	  and an open-gpu-doc checkout (`NV_OPEN_GPU_DOC`) for native_compute.
    31	- `R595_GB20X_FSP_BOOT_ENABLED` is still **false**. Opening it needs a VFIO guest session
    32	  approved by the user and Muse (the GPU drives the desktop).
    33	
    34	## Status 2026-12-03 ~19:00 local — R595 GB202 boot path wired (gate off)
    35	
    36	- Core: GB202 GspRmBoot + GSP-FMC images from 595 bindata (`tools/extract_bindata_595.py`,
    37	  `licenses/gsp-gb202-bindata-mit.txt`); `gsp_boot_gb20x` (FSP COT start, pre-boot GFW/WPR2

exec
/bin/bash -lc "grep -nE '_kgspRpcSendMessage|pSequence\\s*==|RPC_HDR->sequence|rpc_result_private' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -50; nl -ba src/nvidia/arch/nvalloc/common/inc/gsp/gsp_fw_wpr_meta.h | sed -n '120,214p'; grep -RInE '(NV_GPU_BAR_INDEX_IO|ioPhysAddr)' src/nvidia/arch/nvalloc/unix src/nvidia/src/kernel/gpu_mgr | head -22" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
151:static NV_STATUS _kgspRpcSendMessage(OBJGPU *, OBJRPC *, NvU32 *);
346:    NvU32 sequence = RPC_HDR->sequence;
400:_kgspRpcSendMessage
3023:    rpcSendMessage_FNPTR(pRpc) = _kgspRpcSendMessage;
   120	    // Size is sizeOfRadix3Elf above.
   121	
   122	    NvU64 bootBinOffset;
   123	    // Size is sizeOfBootloader above.
   124	
   125	    NvU64 frtsOffset;
   126	    NvU64 frtsSize;
   127	
   128	    NvU64 gspFwWprEnd;
   129	
   130	    // GSP-RM to use for fbRegionInfo?
   131	    NvU64 fbSize;
   132	
   133	    // ---- Other members -----------------------------------------------
   134	
   135	    // GSP-RM to use for fbRegionInfo?
   136	    NvU64 vgaWorkspaceOffset;
   137	    NvU64 vgaWorkspaceSize;
   138	
   139	    // Boot count.  Used to determine whether to load the firmware image.
   140	    NvU64 bootCount;
   141	
   142	    // This union is organized the way it is to start at an 8-byte boundary and achieve natural
   143	    // packing of the internal struct fields.
   144	    union
   145	    {
   146	        struct
   147	        {
   148	            // TODO: the partitionRpc* fields below do not really belong in this
   149	            //       structure. The values are patched in by the partition bootstrapper
   150	            //       when GSP-RM is booted in a partition, and this structure was a
   151	            //       convenient place for the bootstrapper to access them. These should
   152	            //       be moved to a different comm. mechanism between the bootstrapper
   153	            //       and the GSP-RM tasks.
   154	
   155	            // Shared partition RPC memory (physical address)
   156	            NvU64 partitionRpcAddr;
   157	
   158	            // Offsets relative to partitionRpcAddr
   159	            NvU16 partitionRpcRequestOffset;
   160	            NvU16 partitionRpcReplyOffset;
   161	
   162	            // Code section and dataSection offset and size.
   163	            NvU32 elfCodeOffset;
   164	            NvU32 elfDataOffset;
   165	            NvU32 elfCodeSize;
   166	            NvU32 elfDataSize;
   167	
   168	            // Used during GSP-RM resume to check for revocation
   169	            NvU32 lsUcodeVersion;
   170	        };
   171	
   172	        struct
   173	        {
   174	            // Pad for the partitionRpc* fields, plus 4 bytes
   175	            NvU32 partitionRpcPadding[4];
   176	
   177	            // CrashCat (contiguous) buffer size/location - occupies same bytes as the
   178	            // elf(Code|Data)(Offset|Size) fields above.
   179	            // TODO: move to GSP_FMC_INIT_PARAMS
   180	            NvU64 sysmemAddrOfCrashReportQueue;
   181	            NvU32 sizeOfCrashReportQueue;
   182	
   183	            // Pad for the lsUcodeVersion field
   184	            NvU32 lsUcodeVersionPadding[1];
   185	        };
   186	    };
   187	
   188	    // Number of VF partitions allocating sub-heaps from the WPR heap
   189	    // Used during boot to ensure the heap is adequately sized
   190	    NvU8 gspFwHeapVfPartitionCount;
   191	
   192	    // Flags to help decide GSP-FW flow.
   193	    NvU8 flags;
   194	
   195	    // Pad structure to exactly 256 bytes.  Can replace padding with additional
   196	    // fields without incrementing revision.  Padding initialized to 0.
   197	    NvU8 padding[2];
   198	
   199	    //
   200	    // Starts at gspFwWprEnd+frtsSize b/c FRTS is positioned
   201	    // to end where this allocation starts (when RM requests FSP to create
   202	    // FRTS).
   203	    //
   204	    NvU32 pmuReservedSize;
   205	
   206	    // BL to use for verification (i.e. Booter says OK to boot)
   207	    NvU64 verified;  // 0x0 -> unverified, 0xa0a0a0a0a0a0a0a0 -> verified
   208	} GspFwWprMeta;
   209	
   210	#define GSP_FW_WPR_META_VERIFIED  0xa0a0a0a0a0a0a0a0ULL
   211	#define GSP_FW_WPR_META_REVISION  1
   212	#define GSP_FW_WPR_META_MAGIC     0xdc3aae21371a60b3ULL
   213	
   214	#define GSP_FW_WPR_HEAP_FREE_REGION_COUNT 128
src/nvidia/src/kernel/gpu_mgr/gpu_mgr.c:1966:        pGpu->busInfo.gpuPhysIoAddr   = pAttachArg->ioPhysAddr;

exec
/bin/bash -lc "grep -nEi 'GSP_RPC_HEADER|header_version[[:space:]]*=|cpuRmGfid[[:space:]]*=|rpc_result_private[[:space:]]*=' src/nvidia/src/kernel/{gpu/gsp/*.c,vgpu/rpc.c} | tail -45; grep -nEi 'nvPci.*|gpuPhysAddr' src/nvidia/src/kernel/gpu_mgr/gpu_mgr.c | grep -E '196|195|197'; grep -nE 'NV_PCI_DEV_PCI_EXPRESS|kbifCacheLinkCap|PCI_EXP_LNKCAP' src/nvidia/src/kernel/gpu/bif/arch/*/*.c | head -12; grep -RInE 'bIs64BitBar0|64BIT_BAR0_SUPPORTED' src/nvidia/src/kernel/gpu/bif | head -22" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
1963:        pGpu->busInfo.gpuPhysAddr     = pAttachArg->devPhysAddr;
src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:1174:        pKernelBif->setProperty(pKernelBif, PDB_PROP_KBIF_64BIT_BAR0_SUPPORTED, NV_TRUE);
src/nvidia/src/kernel/gpu/bif/arch/ampere/kernel_bif_ga100.c:147:        pKernelBif->setProperty(pKernelBif, PDB_PROP_KBIF_64BIT_BAR0_SUPPORTED, NV_TRUE);
src/nvidia/src/kernel/gpu/bif/arch/ampere/kernel_bif_ga100.c:185:    if (pKernelBif->getProperty(pKernelBif, PDB_PROP_KBIF_64BIT_BAR0_SUPPORTED))
src/nvidia/src/kernel/gpu/bif/arch/ampere/kernel_bif_ga100.c:236:    if (pKernelBif->getProperty(pKernelBif, PDB_PROP_KBIF_64BIT_BAR0_SUPPORTED))
src/nvidia/src/kernel/gpu/bif/arch/ampere/kernel_bif_ga100.c:358:            pKernelBif->getProperty(pKernelBif, PDB_PROP_KBIF_64BIT_BAR0_SUPPORTED))
src/nvidia/src/kernel/gpu/bif/arch/ampere/kernel_bif_ga100.c:366:            pKernelBif->getProperty(pKernelBif, PDB_PROP_KBIF_64BIT_BAR0_SUPPORTED))
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:987:        pKernelBif->setProperty(pKernelBif, PDB_PROP_KBIF_64BIT_BAR0_SUPPORTED, NV_TRUE);

exec
/bin/bash -lc 'ls src/nvidia/src/kernel/gpu/pmu; f=$(grep -Rl kpmuReservedMemorySizeGet_IMPL src/nvidia/src/kernel/gpu/pmu | head -1); nl -ba "$f" | sed -n '"'44,115p;160,263p'; nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '3877,3928p'; grep -nE 'InitLibosLogDecoder|pLogElf|logSection|pLog.*Data' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -45; grep -RInE 'NV_SUBDEV_MASTER_INDEX_PMU|NvF32|KPMU_RESERVED_MEMORY' src/nvidia/inc/kernel/gpu/pmu | head -25" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
kern_pmu.c
    44	
    45	    return kpmuInitLibosLoggingStructures(pGpu, pKernelPmu);
    46	}
    47	
    48	void
    49	kpmuStateDestroy_IMPL
    50	(
    51	    OBJGPU *pGpu,
    52	    KernelPmu *pKernelPmu
    53	)
    54	{
    55	}
    56	
    57	void
    58	kpmuDestruct_IMPL(KernelPmu *pKernelPmu)
    59	{
    60	    OBJGPU *pGpu = ENG_GET_GPU(pKernelPmu);
    61	
    62	    kpmuFreeLibosLoggingStructures(pGpu, pKernelPmu);
    63	}
    64	
    65	NvU32
    66	kpmuReservedMemorySizeGet_IMPL
    67	(
    68	    KernelPmu *pKernelPmu
    69	)
    70	{
    71	    return NV_ALIGN_UP64(
    72	            kpmuReservedMemoryBackingStoreSizeGet(pKernelPmu) +
    73	                kpmuReservedMemorySurfacesSizeGet(pKernelPmu) +
    74	                kpmuReservedMemoryMiscSizeGet(pKernelPmu),
    75	            KPMU_RESERVED_MEMORY_ALIGNMENT);
    76	}
    77	
    78	NvU32
    79	kpmuReservedMemoryBackingStoreSizeGet_IMPL
    80	(
    81	    KernelPmu *pKernelPmu
    82	)
    83	{
    84	    if (kpmuGetIsSelfInit(pKernelPmu))
    85	    {
    86	        //
    87	        // MMINTS-TODO: cross-reference with this when reserving memory
    88	        // in pmu_20.c
    89	        //
    90	        return 0x900000;
    91	    }
    92	
    93	    return 0U;
    94	}
    95	
    96	NvU32
    97	kpmuReservedMemorySurfacesSizeGet_IMPL
    98	(
    99	    KernelPmu *pKernelPmu
   100	)
   101	{
   102	    if (kpmuGetIsSelfInit(pKernelPmu))
   103	    {
   104	        return PMU_RESERVED_MEMORY_SURFACES_SIZE;
   105	    }
   106	
   107	    return 0U;
   108	}
   109	
   110	NvU32
   111	kpmuReservedMemoryMiscSizeGet_IMPL
   112	(
   113	    KernelPmu *pKernelPmu
   114	)
   115	{
   160	        {
   161	            const NvU64 pmuRsvdOffset = fbTotalMemSize -
   162	                memmgrGetFBEndReserveSizeEstimate_HAL(pGpu, pMemoryManager) -
   163	                kpmuReservedMemorySizeGet(pKernelPmu);
   164	            return pmuRsvdOffset;
   165	        }
   166	    }
   167	    return 0U;
   168	}
   169	
   170	/*!
   171	 * Init libos PMU logging
   172	 */
   173	NV_STATUS
   174	kpmuInitLibosLoggingStructures_IMPL
   175	(
   176	    OBJGPU *pGpu,
   177	    KernelPmu *pKernelPmu
   178	)
   179	{
   180	    NV_STATUS nvStatus = NV_OK;
   181	
   182	    if (!IS_GSP_CLIENT(pGpu))
   183	    {
   184	        return NV_OK;
   185	    }
   186	
   187	    NV_ASSERT_OR_RETURN(pKernelPmu->pPrintBuf == NULL, NV_ERR_INVALID_STATE);
   188	
   189	    pKernelPmu->pLogElf = NULL;
   190	
   191	    // Allocate print buffer
   192	    pKernelPmu->printBufSize = PMU_LOG_BUFFER_MAX_SIZE;
   193	    pKernelPmu->pPrintBuf = portMemAllocNonPaged(pKernelPmu->printBufSize);
   194	
   195	    // Create PMU log
   196	    libosLogCreateEx(&pKernelPmu->logDecode, "PMU");
   197	
   198	    // Add PMU log buffer (use a fake "task name" - NVRISCV)
   199	    libosLogAddLogEx(&pKernelPmu->logDecode, pKernelPmu->pPrintBuf, pKernelPmu->printBufSize,
   200	                     pGpu->gpuInstance, (gpuGetChipArch(pGpu) >> GPU_ARCH_SHIFT), gpuGetChipImpl(pGpu),
   201	                     "NVRISCV", NULL, 0, NULL, LIBOS_LOG_NVLOG_BUFFER_VERSION, 0);
   202	
   203	    // Finish PMU log init (setting the lossless-print flag and resolve-pointers flag)
   204	    libosLogInitEx(&pKernelPmu->logDecode, pKernelPmu->pLogElf, NV_TRUE, NV_TRUE, NV_TRUE, pKernelPmu->logElfSize);
   205	
   206	    if (nvStatus != NV_OK)
   207	        kpmuFreeLibosLoggingStructures(pGpu, pKernelPmu);
   208	    return nvStatus;
   209	}
   210	
   211	/*!
   212	 * Free libos PMU logging
   213	 */
   214	void
   215	kpmuFreeLibosLoggingStructures_IMPL
   216	(
   217	    OBJGPU *pGpu,
   218	    KernelPmu *pKernelPmu
   219	)
   220	{
   221	    if (!IS_GSP_CLIENT(pGpu))
   222	    {
   223	        return;
   224	    }
   225	
   226	    // Destroy PMU log
   227	    libosLogDestroy(&pKernelPmu->logDecode);
   228	    portMemFree(pKernelPmu->pPrintBuf);
   229	    pKernelPmu->pPrintBuf = NULL;
   230	    portMemFree(pKernelPmu->pLogElf);
   231	    pKernelPmu->pLogElf = NULL;
   232	}
   233	
   234	/*!
   235	 * Log a PMU libos log buffer coming from GSP-RM
   236	 */
   237	void
   238	kpmuLogBuf_IMPL
   239	(
   240	    OBJGPU *pGpu,
   241	    KernelPmu *pKernelPmu,
   242	    NvU8 *pBuf,
   243	    NvU32 bufSize
   244	)
   245	{
   246	    NV_ASSERT_OR_RETURN_VOID(pKernelPmu->pPrintBuf != NULL);
   247	
   248	    portMemCopy(pKernelPmu->pPrintBuf, pKernelPmu->printBufSize,
   249	                pBuf, bufSize);
   250	    libosExtractLogs(&pKernelPmu->logDecode, NV_FALSE);
   251	}
   252	
   253	NV_STATUS kpmuStateInitLocked_IMPL
   254	(
   255	    OBJGPU *pGpu,
   256	    KernelPmu *pKernelPmu
   257	)
   258	{
   259	    NV_STATUS status = NV_OK;
   260	
   261	    return status;
   262	}
  3877	}
  3878	
  3879	static NV_STATUS
  3880	kgspAllocRmStateMonitorBuffer(OBJGPU *pGpu, KernelGsp *pKernelGsp)
  3881	{
  3882	    NV_STATUS status;
  3883	
  3884	    NvU64 bufferSize = RM_PAGE_SIZE; // allocate 4kb
  3885	
  3886	    NvU64 flags = MEMDESC_FLAGS_USER_READ_ONLY; 
  3887	
  3888	    flags |= MEMDESC_FLAGS_ALLOC_IN_UNPROTECTED_MEMORY;
  3889	
  3890	    NV_ASSERT_OK_OR_GOTO(status,
  3891	        memdescCreate(&pKernelGsp->pRmStateMonitorBufferMD,
  3892	                      pGpu,
  3893	                      bufferSize,
  3894	                      RM_PAGE_SIZE,
  3895	                      NV_TRUE,
  3896	                      ADDR_SYSMEM, NV_MEMORY_UNCACHED,
  3897	                      flags),
  3898	        done);
  3899	
  3900	    memdescTagAlloc(status,
  3901	                NV_FB_ALLOC_RM_INTERNAL_OWNER_UNNAMED_TAG_14, pKernelGsp->pRmStateMonitorBufferMD);
  3902	    NV_ASSERT_OK_OR_GOTO(status, status, done);
  3903	
  3904	    NV_ASSERT_OK_OR_GOTO(status,
  3905	                memdescMap(pKernelGsp->pRmStateMonitorBufferMD, 0,
  3906	                   memdescGetSize(pKernelGsp->pRmStateMonitorBufferMD),
  3907	                   NV_TRUE, NV_PROTECT_READ_WRITE,
  3908	                   &pKernelGsp->pRmStateMonitorBuffer, &pKernelGsp->pRmStateMonitorBufferMDPriv),
  3909	        done);
  3910	
  3911	    NV_PRINTF(LEVEL_INFO, "Mapped rm state monitor buffer: %p\n", pKernelGsp->pRmStateMonitorBuffer);
  3912	    NV_PRINTF(LEVEL_INFO, "bufferSize %llu memdesc size %llu\n",
  3913	        bufferSize, memdescGetSize(pKernelGsp->pRmStateMonitorBufferMD));
  3914	
  3915	    if (pKernelGsp->pRmStateMonitorBuffer != NULL)
  3916	    {
  3917	        portMemSet(pKernelGsp->pRmStateMonitorBuffer, 0, memdescGetSize(pKernelGsp->pRmStateMonitorBufferMD));
  3918	    }
  3919	
  3920	done:
  3921	    if (status != NV_OK)
  3922	        kgspFreeRmStateMonitorBuffer(pGpu, pKernelGsp);
  3923	
  3924	    return status;
  3925	}
  3926	
  3927	static void _kgspDumpRmState(OBJGPU *pGpu, KernelGsp *pKernelGsp)
  3928	{
2426:    kgspLogRpcDebugInfoToProtobuf(pGpu, pRpc, pKernelGsp, &pKernelGsp->nocatData.nocatBuffer);
3330:                     pKernelGsp->pLogElf,
3429:    portMemFree(pKernelGsp->pLogElf);
3430:    pKernelGsp->pLogElf = NULL;
3641:_kgspInitLibosLogDecoder
3649:    if ((pGspFw->pLogElf == NULL) || (pKernelGsp->pLogElf != NULL))
3653:    const void *pLogData = NULL;
3658:            pGspFw->pLogElf,
3664:            pGspFw->pLogElf,
3667:            &pLogData,
3670:    pKernelGsp->pLogElf = portMemAllocNonPaged(logSize);
3673:    NV_ASSERT_OR_RETURN(pKernelGsp->pLogElf != NULL, NV_ERR_NO_MEMORY);
3675:    portMemCopy(pKernelGsp->pLogElf, logSize, pLogData, logSize);
3677:    libosLogInit(&pKernelGsp->logDecode, pKernelGsp->pLogElf, logSize);
4939:    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, _kgspInitLibosLogDecoder(pGpu, pKernelGsp, pGspFw), done);
5287:        pKernelGsp->bInInit || pKernelGsp->pLogElf || bSyncNvLog ||

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c | sed -n '930,1011p'; nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '402,478p;3927,3961p'; grep -RInE '29[cC]0|PCI_DEVICE_ID_INTEL.*(Q35|BEARLAKE)|ICH9' src/nvidia/src/kernel/platform/chipset | head -30; grep -RInE 'rm_init_adapter|init_on_probe.*= NV_TRUE|init_on_probe = true' kernel-open/nvidia/nv-pci.c | head -20; grep -nE 'bGpuLost|NV_PCI.*irq|nv_request_irq|irq == 0' kernel-open/nvidia/nv.c | head -22" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   930	 * @param[in]  pGpu        GPU object pointer
   931	 * @param[in]  pKernelBif  Kernel BIF object pointer
   932	 *
   933	 */
   934	void
   935	kbifCacheFlrSupport_GB100
   936	(
   937	    OBJGPU    *pGpu,
   938	    KernelBif *pKernelBif
   939	)
   940	{
   941	    NvU32 regVal = 0;
   942	
   943	    // Read config register
   944	    if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_DEVICE_CAPABILITIES,
   945	                               &regVal) != NV_OK)
   946	    {
   947	        NV_PRINTF(LEVEL_ERROR, "Unable to read NV_PF0_DEVICE_CAPABILITIES\n");
   948	        return;
   949	    }
   950	
   951	    // Check if FLR is supported
   952	    if (FLD_TEST_DRF(_PF0, _DEVICE_CAPABILITIES, _FUNCTION_LEVEL_RESET_CAPABILITY,
   953	                     _DEFAULT, regVal))
   954	    {
   955	        pKernelBif->setProperty(pKernelBif, PDB_PROP_KBIF_FLR_SUPPORTED, NV_TRUE);
   956	    }
   957	}
   958	
   959	/*!
   960	 * @brief Check and cache 64b BAR0 support
   961	 *
   962	 * @param[in]  pGpu        GPU object pointer
   963	 * @param[in]  pKernelBif  Kernel BIF object pointer
   964	 *
   965	 */
   966	void
   967	kbifCache64bBar0Support_GB100
   968	(
   969	    OBJGPU    *pGpu,
   970	    KernelBif *pKernelBif
   971	)
   972	{
   973	    NvU32 regVal = 0;
   974	
   975	    // Read config register
   976	    if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_BASE_ADDRESS_REGISTERS_0,
   977	                               &regVal) != NV_OK)
   978	    {
   979	        NV_PRINTF(LEVEL_ERROR, "Unable to read NV_PF0_BASE_ADDRESS_REGISTERS_0\n");
   980	        return;
   981	    }
   982	
   983	    // Check if 64b BAR0 is supported
   984	    if (FLD_TEST_DRF(_PF0_BASE_ADDRESS, _REGISTERS_0, _ADDR_TYPE,
   985	                     _64BIT, regVal))
   986	    {
   987	        pKernelBif->setProperty(pKernelBif, PDB_PROP_KBIF_64BIT_BAR0_SUPPORTED, NV_TRUE);
   988	    }
   989	}
   990	
   991	/*!
   992	 * @brief Check and cache MNOC interface support
   993	 *
   994	 * @param[in]  pGpu        GPU object pointer
   995	 * @param[in]  pKernelBif  Kernel BIF object pointer
   996	 *
   997	 */
   998	void
   999	kbifCacheMnocSupport_GB100
  1000	(
  1001	    OBJGPU    *pGpu,
  1002	    KernelBif *pKernelBif
  1003	)
  1004	{
  1005	    NvU32 regVal = 0;
  1006	
  1007	    pKernelBif->bMnocAvailable = NV_FALSE;
  1008	
  1009	    if (IS_PASSTHRU(pGpu))
  1010	    {
  1011	        //
   402	    OBJGPU *pGpu,
   403	    OBJRPC *pRpc,
   404	    NvU32 *pSequence
   405	)
   406	{
   407	    NV_STATUS nvStatus;
   408	    KernelGsp *pKernelGsp = GPU_GET_KERNEL_GSP(pGpu);
   409	    NvU32 gpuMaskUnused;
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
   440	    return NV_OK;
   441	}
   442	
   443	static NV_STATUS
   444	_kgspRpcLoadAndExecuteGenericBootloader(
   445	    OBJGPU *pGpu,
   446	    OBJRPC *pRpc
   447	)
   448	{
   449	    KernelGsp *pKernelGsp = GPU_GET_KERNEL_GSP(pGpu);
   450	    RPC_PARAMS(load_exec_generic_bootloader, _v1_00);
   451	
   452	    GspLoadExecGenericBootloaderParams *pParams = (GspLoadExecGenericBootloaderParams *)&rpc_params->data;
   453	
   454	    return kgspLoadAndExecuteGenericBootloader_HAL(pGpu, pKernelGsp, pParams);
   455	}
   456	
   457	static NV_STATUS
   458	_kgspRpcLoadAndExecuteHsBinary
   459	(
   460	    OBJGPU *pGpu,
   461	    OBJRPC *pRpc
   462	)
   463	{
   464	    KernelGsp *pKernelGsp = GPU_GET_KERNEL_GSP(pGpu);
   465	    RPC_PARAMS(load_exec_hs_binary, _v1_00);
   466	
   467	    GspLoadExecHsBinaryParams *pParams = (GspLoadExecHsBinaryParams *)&rpc_params->data;
   468	
   469	    return kgspLoadAndExecuteHsBinary_HAL(pGpu, pKernelGsp, pParams);
   470	}
   471	
   472	static void
   473	_kgspProcessEccNotifier
   474	(
   475	    OBJGPU *pGpu,
   476	    void   *eventData
   477	)
   478	{
  3927	static void _kgspDumpRmState(OBJGPU *pGpu, KernelGsp *pKernelGsp)
  3928	{
  3929	    // skip dump for CC mode
  3930	    if (gpuIsCCFeatureEnabled(pGpu))
  3931	        return; 
  3932	
  3933	    // if state monitor is disabled via regkey, skip 
  3934	    if (pKernelGsp->stateMonitorEnabled == NV_REG_STR_RM_ENABLE_STATE_MONITOR_DISABLE)
  3935	    {
  3936	        return;
  3937	    }
  3938	
  3939	    if (pKernelGsp->pRmStateMonitorBuffer == NULL)
  3940	    {
  3941	        NV_PRINTF(LEVEL_ERROR, "Failed to dump RM state, RM state monitor buffer not allocated\n");
  3942	        return;
  3943	    }
  3944	
  3945	    RM_STATE_MONITOR_BUFFER_LAYOUT *pRmStateMonitorBufferLayout = (RM_STATE_MONITOR_BUFFER_LAYOUT *)pKernelGsp->pRmStateMonitorBuffer;
  3946	
  3947	    pRmStateMonitorBufferLayout->requestSequenceNumber++;
  3948	
  3949	    RMTIMEOUT timeout; 
  3950	    NV_STATUS status = NV_OK;
  3951	    NvU32 i = 0; 
  3952	    NvU64 timeoutUs = pGpu->timeoutData.defaultus / 10;
  3953	
  3954	
  3955	    gpuSetTimeout(pGpu, timeoutUs, &timeout, GPU_TIMEOUT_FLAGS_BYPASS_THREAD_STATE);
  3956	    while (pRmStateMonitorBufferLayout->requestSequenceNumber != pRmStateMonitorBufferLayout->responseSequenceNumber)
  3957	    {
  3958	        status = gpuCheckTimeout(pGpu, &timeout);
  3959	        if (status == NV_ERR_TIMEOUT)
  3960	        {
  3961	            NV_PRINTF(LEVEL_ERROR, "Failed to get RM state, timeout\n");

exec
/bin/bash -lc "grep -nEi 'bLogEnabled|[Ll]ogInitValues|logLevel|[Ll]og[Ss]ize|[Ll]og[Kk]ernel|registeredIdx|pTaskLogBuffer\\[1\\]|LOG_COUNT' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | grep -E '"'^3[0-9]{3}:'"' | head -88; grep -RInE 'GPU_BUS_CFG_CYCLE_RD32|kbifCacheLinkCap_' src/nvidia/{inc,kernel,src} 2>/dev/null | grep -Ei 'define GPU_BUS|kbifCacheLinkCap_' | head -18; nl -ba src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | grep -E 'kgspSendInitRpcs|kgspWaitForRmInitDone|GspStatusQueueInit'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
3240:    } logInitValues[] =
3245:    ct_assert(NV_ARRAY_ELEMENTS(logInitValues) <= LIBOS_LOG_MAX_LOGS);
3266:    for (NvU32 i = 0; i < NV_ARRAY_ELEMENTS(logInitValues); ++i)
3268:        const nv_firmware_task_log_info_t* pInfo = nv_firmware_log_info_for_task(logInitValues[i].taskId);
3277:                                                    logInitValues[i].bufOffset, logInitValues[i].bufSize,
3278:                                                    logInitValues[i].taskLogArr, bMergeNvlog};
3483:    pLog->pTaskLogBuffer[1] = memdescGetPhysAddr(pLog->pTaskLogDescriptor, AT_GPU, 0);
3520:    NvU32 taskInitLogSize;
3521:    NvU32 taskIntrLogSize;
3522:    NvU32 taskRmLogSize;
3523:    NvU32 taskMnocLogSize;
3525:    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_INIT, &taskInitLogSize) != NV_OK)
3527:        taskInitLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_INIT_DEFAULT;
3529:    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_INTR, &taskIntrLogSize) != NV_OK)
3531:        taskIntrLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_INTR_DEFAULT;
3533:    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_RM, &taskRmLogSize) != NV_OK)
3535:        taskRmLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_RM_DEFAULT;
3537:    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_MNOC, &taskMnocLogSize) != NV_OK)
3539:        taskMnocLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_MNOC_DEFAULT;
3547:    } logInitValues[] =
3549:        {NV_FIRMWARE_TASK_INIT,  taskInitLogSize, NV_TRUE},
3550:        {NV_FIRMWARE_TASK_INTR,  taskIntrLogSize, NV_TRUE},
3551:        {NV_FIRMWARE_TASK_RM,    taskRmLogSize, NV_TRUE},
3552:        {NV_FIRMWARE_TASK_MNOC,  taskMnocLogSize, NV_TRUE},
3558:    ct_assert(NV_ARRAY_ELEMENTS(logInitValues) <= LIBOS_LOG_MAX_LOGS);
3559:    ct_assert(NV_ARRAY_ELEMENTS(logInitValues) + 1 /* LOGKRNL */ <= LOGIDX_SIZE);
3562:    NvU32      registeredIdx = 0;
3569:    for (NvU32 idx = 0; idx < NV_ARRAY_ELEMENTS(logInitValues); idx++)
3571:        const nv_firmware_task_log_info_t* pInfo = nv_firmware_log_info_for_task(logInitValues[idx].taskId);
3590:            registeredIdx,
3593:            logInitValues[idx].size,
3595:            logInitValues[idx].bEnableNvlog,
3599:        registeredIdx++;
3614:                    registeredIdx,
3623:            registeredIdx++;
3654:    NvU64 logSize = 0;
3668:            &logSize));
3670:    pKernelGsp->pLogElf = portMemAllocNonPaged(logSize);
3671:    pKernelGsp->logElfDataSize = logSize;
3675:    portMemCopy(pKernelGsp->pLogElf, logSize, pLogData, logSize);
3677:    libosLogInit(&pKernelGsp->logDecode, pKernelGsp->pLogElf, logSize);
  1040	        status = kgspSendInitRpcs(pGpu, pKernelGsp);
  1043	            NV_PRINTF(LEVEL_ERROR, "kgspSendInitRpcs failed 0x%x!\n", status);
  1104	        NV_ASSERT_OK_OR_RETURN(GspStatusQueueInit(pGpu, &pKernelGsp->pRpc->pMessageQueueInfo));
  1107	    NV_ASSERT_OK_OR_RETURN(kgspWaitForRmInitDone(pGpu, pKernelGsp));

exec
/bin/bash -lc "ls -la tools/blackwell/ | head -60; nl -ba src/nvidia/src/gpu/gsp_msgq.rs | grep -A21 -B5 -E 'fn send\\(|pub fn receive\\(' | head -92; strings target/vm-gb202-oracle/root/nvidia.ko | grep 'NVORACLE' | head -8; grep -nE 'log_buf_len|console|open_rc' tools/blackwell/vfio_gb202_plan.py | tail -26; grep -n 'nv_rs_host_info\\|DEVICE_CONTROL\\|cache' src/nvidia/src/gpu/gsp_sysinfo_595/tests.rs | head -25" in /mnt/6tb/nvdriver
 succeeded in 19ms:
total 152
drwxrwxr-x 3 darask darask  4096 Dec  4 12:25 .
drwxrwxr-x 4 darask darask 36864 Dec  4 10:28 ..
drwxrwxr-x 2 darask darask  4096 Dec  4 11:55 __pycache__
-rw-rw-r-- 1 darask darask   774 Dec  3 05:59 build.sh
-rw-rw-r-- 1 darask darask  5047 Dec  4 06:22 build_gb202_initramfs.sh
-rwxrwxr-x 1 darask darask  3650 Dec  4 12:24 build_gb202_oracle_initramfs.sh
-rw-rw-r-- 1 darask darask  3589 Dec  3 16:49 compare.py
-rw-rw-r-- 1 darask darask  7629 Dec  4 11:55 decode_r595_notes.py
-rw-rw-r-- 1 darask darask  1865 Dec  3 06:02 gpu_busy.c
-rw-rw-r-- 1 darask darask  5581 Dec  3 05:59 h2d_sweep.c
-rw-rw-r-- 1 darask darask  2691 Dec  2 11:50 hymt3_bench.py
-rw-rw-r-- 1 darask darask  2513 Dec  3 17:10 link_watch.sh
-rw-rw-r-- 1 darask darask 14139 Dec  2 10:56 llm_driver_bench.c
-rw-rw-r-- 1 darask darask   790 Dec  2 10:55 llm_kernels.cu
-rw-rw-r-- 1 darask darask  8779 Dec  4 12:25 oracle_diff.py
-rw-rw-r-- 1 darask darask  5185 Dec  3 17:11 rerun_after_iommu_pt.sh
-rw-rw-r-- 1 darask darask 12886 Dec  4 06:22 vfio_gb202_plan.py
   560	    /// the RPC (header + payload) the caller wrote; the element header is filled here.
   561	    /// Bytes past the 8-byte-padded message are zeroed (the C leaves the work buffer's
   562	    /// stale contents there; GSP ignores them). After `Ok`, ring the doorbell:
   563	    /// `NV_PGSP_QUEUE_HEAD(0) = 0` (`kgspSetCmdQueueHead_TU102`).
   564	    /// `BUSY_RETRY` = not enough free entries; nothing was submitted, retry later.
   565	    pub fn send(
   566	        &mut self,
   567	        mem: &mut (impl QueueMem + ?Sized),
   568	        elem: &mut [u8; ELEMENT_BUF_BYTES],
   569	    ) -> Result<u32, NvStatus> {
   570	        let rpc_len = rd32(elem, ELEM_RPC_LENGTH).ok_or(status::INVALID_PARAM_STRUCT)? as usize;
   571	        let msg_len = QUEUE_ELEMENT_HDR_SIZE as usize + rpc_len;
   572	        if !(ELEM_MIN_LEN..=ELEMENT_BUF_BYTES).contains(&msg_len) {
   573	            return Err(status::INVALID_PARAM_STRUCT);
   574	        }
   575	        let count = msg_len.div_ceil(PAGE);
   576	        zero_bytes_novec(&mut elem[msg_len..count * PAGE]);
   577	        elem[ELEM_SEQ..ELEM_SEQ + 4].copy_from_slice(&self.tx_seq.to_le_bytes());
   578	        elem[ELEM_COUNT..ELEM_COUNT + 4].copy_from_slice(&(count as u32).to_le_bytes());
   579	        elem[ELEM_CHECKSUM..ELEM_CHECKSUM + 4].copy_from_slice(&0u32.to_le_bytes());
   580	        let sum = checksum32(elem, msg_len);
   581	        elem[ELEM_CHECKSUM..ELEM_CHECKSUM + 4].copy_from_slice(&sum.to_le_bytes());
   582	        // Like the C, copy element by element as slots turn out free; the C spins with a
   583	        // 1 s timeout per slot, this returns at once. On `BUSY_RETRY` the copied slots are
   584	        // not submitted, so GSP never sees them.
   585	        for i in 0..count {
   586	            let dst = self
--
   599	        Ok(count as u32)
   600	    }
   601	
   602	    /// `GspMsgQueueReceiveStatus` (non-CC). On `Ok(Some(len))`, `elem[..len]` is the
   603	    /// element (header + RPC). `Ok(None)` = `NV_WARN_NOTHING_TO_DO`.
   604	    pub fn receive(
   605	        &mut self,
   606	        mem: &mut (impl QueueMem + ?Sized),
   607	        elem: &mut [u8; ELEMENT_BUF_BYTES],
   608	    ) -> Result<Option<usize>, NvStatus> {
   609	        let mut max_retries = 3u32;
   610	        let mut retries = 0u32;
   611	        let mut n_elements = 1u32;
   612	        let mut status = Ok(());
   613	        let mut seq_mismatch_diff = u32::MAX;
   614	        while retries < max_retries {
   615	            status = Ok(());
   616	            n_elements = 1;
   617	            let mut i = 0u32;
   618	            while i < n_elements {
   619	                let Some(src) = self.msgq.rx_read_buffer(mem, i) else {
   620	                    if i == 0 {
   621	                        return Ok(None);
   622	                    }
   623	                    self.note_reject(rx_reject::INCOMPLETE, elem);
   624	                    status = Err(status::NOT_READY);
   625	                    break;
NVRM: NVORACLE wpr %03x %s
NVRM: NVORACLE tx %u len %u fn 0x%x
NVRM: NVORACLE %u %05x %s
190:          "-append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio "

exec
/bin/bash -lc "python3 -B - <<'PY'
import io, runpy, contextlib, unittest.mock as m
x=runpy.run_path('tools/blackwell/oracle_diff.py'); a=io.StringIO()
with m.patch('builtins.open', lambda *args, **kwargs:io.StringIO('NVORACLE tx 0 len 1024 fn 0x48\\nNVORACLE wpr 000 '+ '11'*32+'\\n')),contextlib.redirect_stdout(a): rc=x['main']('in-memory')
print('partial capture rc',rc); print('\\n'.join(a.getvalue().splitlines()[:5])); print('ours size',8+39*16+sum(len(k)+1 for k in x['registry_ours']()))
PY
nl -ba tools/blackwell/decode_r595_notes.py | grep -Ei 'cmdq|history|reject|version|rx_record'; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | grep -A43 'pub fn r595_failure_snapshot' | head -46; nl -ba reports/blackwell-gb202-r595-attempt-1-analysis.md | sed -n '38,58p'; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | grep -A12 'fn is_fatal_event'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
partial capture rc 0
init RPCs stock sent:
  tx 0: fn 0x48 GSP_SET_SYSTEM_INFO, 1024 bytes, 32 dump lines missing

-- GspSystemInfo (stock) --  * = stock non-zero, ours always 0
   0x000 gpuPhysAddr                            0x0
ours size 1454
    21	            "rpc.header_version", "rpc.length", "rpc.function", "rpc.rpc_result",
    22	            "last_rx_reject", "statq.read_ptr", "statq.write_ptr", "cmdq.write_ptr",
    23	            "cmdq.read_ptr(GSP)", "rx_records", "rx_hist[-4]", "rx_hist[-3]", "rx_hist[-2]",
    26	REJECT = {1: "element count", 2: "incomplete record", 3: "checksum", 4: "sequence",
    58	                     (0x47530023, "guest-info version (major<<8|minor)"),
    92	            elif name == "last_rx_reject" and v:
    93	                extra = f"{REJECT.get(v >> 24, '?')}, elemCount {(v >> 16) & 0xff}, seq {v & 0xffff}"
  1049	pub fn r595_failure_snapshot<H: SequencerHost>(
  1050	    h: &mut H,
  1051	    step: R595Step,
  1052	    status: NvStatus,
  1053	    elem: &[u8; ELEMENT_BUF_BYTES],
  1054	    q: &GspRpcQueue,
  1055	    gsp_regs_accessible: bool,
  1056	) -> [u32; R595_SNAPSHOT_WORDS] {
  1057	    use super::gsp_boot_gb20x::{
  1058	        GSP_REG_NOT_READ, NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR, NV_PGSP_FALCON_MAILBOX1,
  1059	    };
  1060	    let mut any = |a: u32| h.read32(a).unwrap_or(u32::MAX);
  1061	    let fmc_error = any(NV_PBUS_SW_SCRATCH_GSP_FMC_ERROR);
  1062	    let fsp_scratch = any(super::gsp_fsp::NV_THERM_I2CS_SCRATCH_GB202);
  1063	    let hwcfg2 = any(super::gsp_fsp::NV_PGSP_FALCON_HWCFG2);
  1064	    // GSP falcon / RISC-V registers only once FSP released the PRIV target mask.
  1065	    let mut rd = |a: u32| {
  1066	        if gsp_regs_accessible {
  1067	            h.read32(a).unwrap_or(u32::MAX)
  1068	        } else {
  1069	            GSP_REG_NOT_READ
  1070	        }
  1071	    };
  1072	    let w = |o: usize| u32::from_le_bytes([elem[o], elem[o + 1], elem[o + 2], elem[o + 3]]);
  1073	    let ptr = q.msgq.pointers();
  1074	    // Ring slot of the i-th oldest of the last RX_HISTORY records.
  1075	    let hist = |i: usize| (q.rx_records as usize + i) % RX_HISTORY;
  1076	    [
  1077	        step as u32,
  1078	        status.0,
  1079	        rd(NV_PGSP_FALCON_MAILBOX0),
  1080	        rd(NV_PGSP_FALCON_MAILBOX1),
  1081	        rd(NV_PGSP_RISCV_CPUCTL),
  1082	        hwcfg2,
  1083	        fmc_error,
  1084	        fsp_scratch,
  1085	        w(0x24),
  1086	        w(0x28),
  1087	        w(RPC_OFF),
  1088	        w(RPC_OFF + 8),
  1089	        w(RPC_OFF + 12),
  1090	        w(RPC_OFF + 16),
  1091	        q.last_rx_reject,
  1092	        ptr[0],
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
    57	| C | `link_status_queue_r595` | A status-queue header written by GSP that our checks reject |
    58	| D | `send_rpc_r595` (sysinfo / registry) | DMA write failure, or a queue state rejected before the doorbell |
   715	pub const fn is_fatal_event(function: u32) -> bool {
   716	    function == event::PMU_HALTED || function == event::FORCED_DRIVER_SHUTDOWN
   717	}
   718	
   719	/// Synchronous-RPC state of one GSP-RM instance: `pRpc->sequence` and `bFatalError`.
   720	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   721	pub struct R595Rpc {
   722	    pub sequence: u32,
   723	    pub fatal: bool,
   724	}
   725	
   726	/// `_issueRpcAndWait`: refuse when fatal (`_kgspRpcSanityCheck` → `RESET_REQUIRED`), send
   727	/// with the next counted sequence, wait for the reply with that function and sequence

exec
/bin/bash -lc "grep -RInE 'acpiMethodData\\.(dod|dsm)|acpiMethodData.*0x[Ff]+|acpiMethodData.*NV_ERR|bValid.*NV_FALSE' src/nvidia/src/kernel/platform src/nvidia/arch/nvalloc/unix/src | grep -iE 'acpi|dod|dsm' | head -40; grep -RIn 'OS_HYPERVISOR_KVM' src/common/inc kernel-open/common/inc | head -12; grep -nE 'bIsPassthru|PDB_PROP_GPU_IS_|hypervisorIs|hypervisorGet' src/nvidia/src/kernel/gpu/gpu.c | grep -E '"'^48[0-8]'"'; nl -ba src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c | sed -n '1005,1032p'; grep -nE 'signature|size|ID8' src/nvidia/inc/kernel/gpu/gsp/gsp_static_config.h | head -20; grep -RIn 'GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_LINK_CAPABILITIES' src/nvidia | head -8" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/src/kernel/platform/acpi_common.c:1134:    pGpu->acpiMethodData.dodMethodData.acpiIdListLen = sizeof(pGpu->acpiMethodData.dodMethodData.acpiIdList);
src/nvidia/src/kernel/platform/acpi_common.c:1136:    status = osCallACPI_DOD(pGpu, pGpu->acpiMethodData.dodMethodData.acpiIdList, &pGpu->acpiMethodData.dodMethodData.acpiIdListLen);
src/nvidia/src/kernel/platform/acpi_common.c:1138:    pGpu->acpiMethodData.dodMethodData.status = status;
src/nvidia/src/kernel/platform/acpi_common.c:1152:    if (pGpu->acpiMethodData.dodMethodData.status == NV_OK)
src/nvidia/src/kernel/platform/acpi_common.c:1154:        tableLen = pGpu->acpiMethodData.dodMethodData.acpiIdListLen / sizeof(NvU32);
src/nvidia/src/kernel/platform/acpi_common.c:1158:            status = osCallACPI_MXDM(pGpu, pGpu->acpiMethodData.dodMethodData.acpiIdList[acpiidIndex], &mode);
src/nvidia/src/kernel/platform/acpi_common.c:1159:            pGpu->acpiMethodData.muxMethodData.acpiIdMuxModeTable[acpiidIndex].acpiId = pGpu->acpiMethodData.dodMethodData.acpiIdList[acpiidIndex];
src/nvidia/src/kernel/platform/acpi_common.c:1163:            status = osCallACPI_MXID(pGpu, pGpu->acpiMethodData.dodMethodData.acpiIdList[acpiidIndex], &muxPartId);
src/nvidia/src/kernel/platform/acpi_common.c:1164:            pGpu->acpiMethodData.muxMethodData.acpiIdMuxPartTable[acpiidIndex].acpiId = pGpu->acpiMethodData.dodMethodData.acpiIdList[acpiidIndex];
src/nvidia/src/kernel/platform/acpi_common.c:1168:            status = osCallACPI_MXDS(pGpu, pGpu->acpiMethodData.dodMethodData.acpiIdList[acpiidIndex], &state);
src/nvidia/src/kernel/platform/acpi_common.c:1169:            pGpu->acpiMethodData.muxMethodData.acpiIdMuxStateTable[acpiidIndex].acpiId = pGpu->acpiMethodData.dodMethodData.acpiIdList[acpiidIndex];
kernel-open/common/inc/nv-hypervisor.h:36:    OS_HYPERVISOR_KVM,
4880:        pGpu->bIsPassthru = NV_TRUE;
  1005	    NvU32 regVal = 0;
  1006	
  1007	    pKernelBif->bMnocAvailable = NV_FALSE;
  1008	
  1009	    if (IS_PASSTHRU(pGpu))
  1010	    {
  1011	        //
  1012	        // Long story short, when in recovery mode, RM will never come into picture
  1013	        // Conversely, if RM is up, that means we have the valid boot ROM image
  1014	        // and thus MNOC capability will always be available
  1015	        //
  1016	        pKernelBif->bMnocAvailable = NV_TRUE;
  1017	        return;
  1018	    }
  1019	
  1020	    // Read vendorID from DVSEC
  1021	    if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_DESIGNATED_VENDOR_SPECIFIC_0_HEADER_1,
  1022	                               &regVal) != NV_OK)
  1023	    {
  1024	        NV_PRINTF(LEVEL_ERROR, "Unable to read NV_PF0_DESIGNATED_VENDOR_SPECIFIC_0_HEADER_1\n");
  1025	        return;
  1026	    }
  1027	
  1028	    if (!FLD_TEST_DRF(_PF0_DESIGNATED, _VENDOR_SPECIFIC_0_HEADER_1,
  1029	                     _NV_DVSEC0_VENDOR_ID, _DEFAULT, regVal))
  1030	    {
  1031	        // Return early if this is not GPU (for eg., it could be CXL)
  1032	        return;

exec
/bin/bash -lc "grep -RInE 'pciConfigReg.linkCap\\s*=|&pKernelBif->pcieConfigReg.linkCap|NV_PF0_LINK_CAPABILITIES, &.*' src/nvidia/src | head -28; grep -RIn 'PDB_PROP_OS_DOES_NOT_ALLOW_DIRECT_PCIE_MAPPINGS' src/nvidia/arch/nvalloc/unix | head -10; grep -RInE 'ReservedConsoleDispMemSize\\s*=' src/nvidia/src | head -20; grep -RInE 'PDB_PROP_GPU_SUPPORTS_TDR_EVENT, NV_TRUE|bEnableDynamicGranularityPageArrays\\s*=' src/nvidia/src | head -25; grep -RInE 'PCI_DEVICE_ID_INTEL.*29C0|0x29[Cc]0\\b' src | grep -v -E 'bindata|class/' | head -14" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 58ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/src/kernel/mem_mgr/video_mem.c:1347:        if (SYS_GET_INSTANCE()->bEnableDynamicGranularityPageArrays == NV_TRUE && !memdescGetContiguity(pMemDesc, AT_CPU))
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4472:    rpcInfo->bEnableDynamicGranularityPageArrays = pSys->bEnableDynamicGranularityPageArrays;
src/nvidia/arch/nvalloc/common/inc/nvcst.h:116:    {PCI_VENDOR_ID_INTEL,       0x29C0, CS_INTEL_29X0,      "BearlakeB",    Intel_29X0_setupFunc},

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '3546,3632p'; nl -ba src/nvidia/arch/nvalloc/unix/src/osinit.c | sed -n '180,262p'; grep -nEi 'GSP_CRASH|CRASHCAT_QUEUE|setup.*queue|FB.*queue' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -20" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
  3546	        NvBool      bEnableNvlog;
  3547	    } logInitValues[] =
  3548	    {
  3549	        {NV_FIRMWARE_TASK_INIT,  taskInitLogSize, NV_TRUE},
  3550	        {NV_FIRMWARE_TASK_INTR,  taskIntrLogSize, NV_TRUE},
  3551	        {NV_FIRMWARE_TASK_RM,    taskRmLogSize, NV_TRUE},
  3552	        {NV_FIRMWARE_TASK_MNOC,  taskMnocLogSize, NV_TRUE},
  3553	        {NV_FIRMWARE_TASK_DEBUG, 0x10000, NV_FALSE}, // 64KB task debugger debug log
  3554	        {NV_FIRMWARE_TASK_ROOT,             0x1000,  NV_TRUE},
  3555	        {NV_FIRMWARE_TASK_RM_STATE_MONITOR, 0x1000,  NV_TRUE},  // 64KB RM state monitor log on release builds
  3556	    };
  3557	
  3558	    ct_assert(NV_ARRAY_ELEMENTS(logInitValues) <= LIBOS_LOG_MAX_LOGS);
  3559	    ct_assert(NV_ARRAY_ELEMENTS(logInitValues) + 1 /* LOGKRNL */ <= LOGIDX_SIZE);
  3560	
  3561	    NV_STATUS nvStatus = NV_OK;
  3562	    NvU32      registeredIdx = 0;
  3563	    NvU64 flags = MEMDESC_FLAGS_NONE;
  3564	
  3565	    libosLogCreate(&pKernelGsp->logDecode);
  3566	
  3567	    flags |= MEMDESC_FLAGS_ALLOC_IN_UNPROTECTED_MEMORY;
  3568	
  3569	    for (NvU32 idx = 0; idx < NV_ARRAY_ELEMENTS(logInitValues); idx++)
  3570	    {
  3571	        const nv_firmware_task_log_info_t* pInfo = nv_firmware_log_info_for_task(logInitValues[idx].taskId);
  3572	
  3573	        if (pInfo == NULL)
  3574	        {
  3575	            nvStatus = NV_ERR_INVALID_STATE;
  3576	            goto exit;
  3577	        }
  3578	
  3579	        // skip LIBOS2 mappings on non-libos2 chips
  3580	        if (!(pInfo->supported_os & NV_FIRMWARE_LIBOS2_SUPPORTED) && kgspGetLibosVersion(pKernelGsp) == KGSP_LIBOS_VERSION_2)
  3581	            continue;
  3582	
  3583	        // skip LIBOS3 mappings on non-libos3 chips
  3584	        if (!(pInfo->supported_os & NV_FIRMWARE_LIBOS3_SUPPORTED) && kgspGetLibosVersion(pKernelGsp) == KGSP_LIBOS_VERSION_3)
  3585	            continue;
  3586	
  3587	        nvStatus = _setupLogBufferBaremetal(
  3588	            pGpu,
  3589	            pKernelGsp,
  3590	            registeredIdx,
  3591	            pInfo->memory_id,
  3592	            pInfo->prefix,
  3593	            logInitValues[idx].size,
  3594	            pInfo->elf_section_name,
  3595	            logInitValues[idx].bEnableNvlog,
  3596	            flags
  3597	        );
  3598	
  3599	        registeredIdx++;
  3600	        if(nvStatus != NV_OK)
  3601	            goto exit;
  3602	    }
  3603	
  3604	    // Determine which kernel is online, and add the according buffer
  3605	    if (kgspHasLibosKernelLogging_HAL(pGpu))
  3606	    {
  3607	        const nv_firmware_kernel_log_info_t *pInfo = nv_firmware_kernel_log_info_for_gpu(gpuGetChipArch(pGpu), gpuGetChipImpl(pGpu));
  3608	
  3609	        if (pInfo->elf_section_name != NULL)
  3610	        {
  3611	            nvStatus = _setupLogBufferBaremetal(
  3612	                    pGpu,
  3613	                    pKernelGsp,
  3614	                    registeredIdx,
  3615	                    NV_FIRMWARE_KERNEL_LOG_MEMORY_ID,
  3616	                    NV_FIRMWARE_KERNEL_LOG_PREFIX,
  3617	                    0x10000,
  3618	                    pInfo->elf_section_name,
  3619	                    NV_TRUE,
  3620	                    flags
  3621	                );
  3622	
  3623	            registeredIdx++;
  3624	            if (nvStatus != NV_OK)
  3625	                goto exit;
  3626	        }
  3627	        else
  3628	        {
  3629	            NV_PRINTF(LEVEL_WARNING, "Unknown chip for libos kernel logging (non-fatal)\n");
  3630	        }
  3631	    }
  3632	
   180	// local prototypes
   181	static NV_STATUS   initCoreLogic(OBJGPU *);
   182	static void        initVendorSpecificRegistry(OBJGPU *, NvU16);
   183	static NV_STATUS   teardownCoreLogic(OBJOS *, OBJGPU *);
   184	static void        initUnixSpecificRegistry(OBJGPU *);
   185	
   186	NV_STATUS osRmInitRm(void)
   187	{
   188	    OBJSYS    *pSys = SYS_GET_INSTANCE();
   189	    NV_STATUS  status;
   190	
   191	    if (os_is_efi_enabled())
   192	    {
   193	        pSys->setProperty(pSys, PDB_PROP_SYS_IS_UEFI, NV_TRUE);
   194	    }
   195	
   196	    // have to init this before the debug subsystem, which will
   197	    // try to check the value of ResmanDebugLevel
   198	    RmInitRegistry();
   199	
   200	    NvU32 data = 0;
   201	    if ((osReadRegistryDword(NULL,
   202	                NV_REG_ENABLE_PCIE_GEN3, &data) == NV_OK) &&
   203	            (data != 0))
   204	    {
   205	        data = DRF_DEF(_REG_STR, _RM_PCIE, _LINK_SPEED_ALLOW_GEN3, _ENABLE);
   206	
   207	        osWriteRegistryDword(NULL,
   208	                NV_REG_STR_RM_PCIE_LINK_SPEED, data);
   209	    }
   210	
   211	    if (!(osReadRegistryDword(NULL,
   212	                NV_REG_INITIALIZE_SYSTEM_MEMORY_ALLOCATIONS,
   213	                &data) == NV_OK) || data)
   214	    {
   215	        pSys->setProperty(pSys,
   216	                PDB_PROP_SYS_INITIALIZE_SYSTEM_MEMORY_ALLOCATIONS,
   217	                NV_TRUE);
   218	    }
   219	
   220	    if ((osReadRegistryDword(NULL,
   221	                NV_REG_ENABLE_STREAM_MEMOPS,
   222	                &data) == NV_OK) && (data != 0))
   223	    {
   224	        data = DRF_DEF(_REG_STR, _RM_STREAM_MEMOPS, _ENABLE, _YES);
   225	        osWriteRegistryDword(NULL, NV_REG_STR_RM_STREAM_MEMOPS, data);
   226	    }
   227	
   228	    if ((osReadRegistryDword(NULL,
   229	                NV_REG_STR_RM_FORCE_BAR_PATH,
   230	                &data) == NV_OK) && (data == 1))
   231	    {
   232	        //
   233	        // Exposing the GPU memory as NUMA node memory requires coherent CPU
   234	        // mappings over NVLink. If those mappings are disabled, also disable
   235	        // NUMA-onlining of the device memory.
   236	        //
   237	        osWriteRegistryDword(NULL,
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
5344:    // Setup the message queue arguments

exec
/bin/bash -lc "grep -RIn 'kbifCacheMnocSupport' src/nvidia/{src,generated} | head -38; grep -RIn 'Intel_29X0_setupFunc' src/nvidia/{src,arch} | head -14; nl -ba src/nvidia/src/kernel/platform/acpi_common.c | sed -n '1100,1160p;1172,1230p'; grep -nE 'getProperty|IS_PASSTHRU|NV_ERR' src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c | sed -n '64,94p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:999:kbifCacheMnocSupport_GB100
src/nvidia/src/kernel/gpu/bif/kernel_bif.c:82:    kbifCacheMnocSupport_HAL(pGpu, pKernelBif);
src/nvidia/generated/g_kernel_bif_nvoc.h:316:    void (*__kbifCacheMnocSupport__)(struct OBJGPU *, struct KernelBif * /*this*/);  // halified (3 hals) body
src/nvidia/generated/g_kernel_bif_nvoc.h:854:#define kbifCacheMnocSupport_FNPTR(pKernelBif) pKernelBif->__kbifCacheMnocSupport__
src/nvidia/generated/g_kernel_bif_nvoc.h:855:#define kbifCacheMnocSupport(pGpu, pKernelBif) kbifCacheMnocSupport_DISPATCH(pGpu, pKernelBif)
src/nvidia/generated/g_kernel_bif_nvoc.h:856:#define kbifCacheMnocSupport_HAL(pGpu, pKernelBif) kbifCacheMnocSupport_DISPATCH(pGpu, pKernelBif)
src/nvidia/generated/g_kernel_bif_nvoc.h:1156:static inline void kbifCacheMnocSupport_DISPATCH(struct OBJGPU *pGpu, struct KernelBif *pKernelBif) {
src/nvidia/generated/g_kernel_bif_nvoc.h:1157:    pKernelBif->__kbifCacheMnocSupport__(pGpu, pKernelBif);
src/nvidia/generated/g_kernel_bif_nvoc.h:1505:void kbifCacheMnocSupport_GB100(struct OBJGPU *pGpu, struct KernelBif *pKernelBif);
src/nvidia/generated/g_kernel_bif_nvoc.h:1792:static inline void kbifCacheMnocSupport_d44104(struct OBJGPU *pGpu, struct KernelBif *pKernelBif){
src/nvidia/generated/g_kernel_bif_nvoc.c:1202:    // kbifCacheMnocSupport -- halified (3 hals) body
src/nvidia/generated/g_kernel_bif_nvoc.c:1205:        pThis->__kbifCacheMnocSupport__ = &kbifCacheMnocSupport_d44104;
src/nvidia/generated/g_kernel_bif_nvoc.c:1212:            pThis->__kbifCacheMnocSupport__ = &kbifCacheMnocSupport_GB100;
src/nvidia/generated/g_kernel_bif_nvoc.c:1217:            pThis->__kbifCacheMnocSupport__ = &kbifCacheMnocSupport_d44104;
src/nvidia/src/kernel/platform/chipset/chipset_info.c:252:Intel_29X0_setupFunc
src/nvidia/arch/nvalloc/common/inc/nvcst.h:41:CHIPSET_SETUP_FUNC(Intel_29X0_setupFunc)
src/nvidia/arch/nvalloc/common/inc/nvcst.h:115:    {PCI_VENDOR_ID_INTEL,       0x29B0, CS_INTEL_29X0,      "IntelQ35",     Intel_29X0_setupFunc},
src/nvidia/arch/nvalloc/common/inc/nvcst.h:116:    {PCI_VENDOR_ID_INTEL,       0x29C0, CS_INTEL_29X0,      "BearlakeB",    Intel_29X0_setupFunc},
src/nvidia/arch/nvalloc/common/inc/nvcst.h:117:    {PCI_VENDOR_ID_INTEL,       0x29D0, CS_INTEL_29X0,      "IntelQ33",     Intel_29X0_setupFunc},
  1100	        // The mdtl feature requires both mdtl and displaystatus subfunctions supported.
  1101	        // We could add verify more validity checks like...
  1102	        // 1) Read in the MDTL table and confirming the contents are valid
  1103	        // 2) Try the displaystatus status command and see it returns valid data.
  1104	        // For now, we trust the SBIOS ASL. If it tells us this is supported then
  1105	        // the rest will work as well.
  1106	        //
  1107	        if ((testIfDsmSubFunctionEnabled(pGpu, ACPI_DSM_FUNCTION_CURRENT, NV_ACPI_GENERIC_FUNC_MDTL) == NV_OK) &&
  1108	            (testIfDsmSubFunctionEnabled(pGpu, ACPI_DSM_FUNCTION_CURRENT, NV_ACPI_GENERIC_FUNC_DISPLAYSTATUS) == NV_OK))
  1109	        {
  1110	            pGpu->acpi.MDTLFeatureSupport = DSM_FUNC_STATUS_SUCCESS;
  1111	        }
  1112	        else
  1113	        {
  1114	            pGpu->acpi.MDTLFeatureSupport = DSM_FUNC_STATUS_FAILED;
  1115	        }
  1116	    }
  1117	}
  1118	
  1119	static void
  1120	_acpiCacheMethodData
  1121	(
  1122	    OBJGPU *pGpu
  1123	)
  1124	{
  1125	    NV_STATUS status;
  1126	    NvU32 inOut = 0;
  1127	    NvU16 rtnSize = sizeof(inOut);
  1128	    NvU32 tableLen = 0, acpiidIndex = 0, mode = 0, muxPartId = 0, state = 0;
  1129	
  1130	    // This bit is used for checking if pGpu::acpiMethodData need to be used or not.
  1131	    pGpu->acpiMethodData.bValid = NV_TRUE;
  1132	
  1133	    // Fill in the DOD Method Data.
  1134	    pGpu->acpiMethodData.dodMethodData.acpiIdListLen = sizeof(pGpu->acpiMethodData.dodMethodData.acpiIdList);
  1135	
  1136	    status = osCallACPI_DOD(pGpu, pGpu->acpiMethodData.dodMethodData.acpiIdList, &pGpu->acpiMethodData.dodMethodData.acpiIdListLen);
  1137	
  1138	    pGpu->acpiMethodData.dodMethodData.status = status;
  1139	
  1140	    // Fill in the JT Method Data.
  1141	    status = osCallACPI_DSM(pGpu, ACPI_DSM_FUNCTION_JT, JT_FUNC_CAPS, &inOut, &rtnSize);
  1142	
  1143	    pGpu->acpiMethodData.jtMethodData.status  = status;
  1144	    pGpu->acpiMethodData.jtMethodData.jtCaps  = inOut;
  1145	    pGpu->acpiMethodData.jtMethodData.jtRevId = (NvU16)DRF_VAL(_JT_FUNC, _CAPS, _REVISION_ID, inOut);
  1146	    gpuSetGC6SBIOSCapabilities(pGpu);
  1147	
  1148	    // Fill in the MUX Method Data.
  1149	    portMemSet(pGpu->acpiMethodData.muxMethodData.acpiIdMuxModeTable, 0, sizeof(pGpu->acpiMethodData.muxMethodData.acpiIdMuxModeTable));
  1150	    portMemSet(pGpu->acpiMethodData.muxMethodData.acpiIdMuxPartTable, 0, sizeof(pGpu->acpiMethodData.muxMethodData.acpiIdMuxPartTable));
  1151	    portMemSet(pGpu->acpiMethodData.muxMethodData.acpiIdMuxStateTable, 0, sizeof(pGpu->acpiMethodData.muxMethodData.acpiIdMuxStateTable));    
  1152	    if (pGpu->acpiMethodData.dodMethodData.status == NV_OK)
  1153	    {
  1154	        tableLen = pGpu->acpiMethodData.dodMethodData.acpiIdListLen / sizeof(NvU32);
  1155	        pGpu->acpiMethodData.muxMethodData.tableLen = tableLen;
  1156	        for (acpiidIndex = 0; acpiidIndex < tableLen; acpiidIndex++)
  1157	        {
  1158	            status = osCallACPI_MXDM(pGpu, pGpu->acpiMethodData.dodMethodData.acpiIdList[acpiidIndex], &mode);
  1159	            pGpu->acpiMethodData.muxMethodData.acpiIdMuxModeTable[acpiidIndex].acpiId = pGpu->acpiMethodData.dodMethodData.acpiIdList[acpiidIndex];
  1160	            pGpu->acpiMethodData.muxMethodData.acpiIdMuxModeTable[acpiidIndex].mode = mode;
  1172	            mode = muxPartId = state = 0;
  1173	        }
  1174	    }
  1175	
  1176	    // Fill in the Optimus caps Method Data.
  1177	    status = osCallACPI_DSM(pGpu, ACPI_DSM_FUNCTION_NVOP, NVOP_FUNC_OPTIMUSCAPS,
  1178	                            &pGpu->acpiMethodData.capsMethodData.optimusCaps, &rtnSize);
  1179	    pGpu->acpiMethodData.capsMethodData.status = status;
  1180	}
  1181	
  1182	/*
  1183	 * @brief Initialize the ACPI Device Specific Methods
  1184	 *
  1185	 * @param[in] pGpu     OBJGPU pointer
  1186	 *
  1187	 * @returns
  1188	 */
  1189	
  1190	void acpiDsmInit
  1191	(
  1192	    OBJGPU *pGpu
  1193	)
  1194	{
  1195	    // initialize the cache of the supported Functions list.
  1196	    _acpiDsmSupportedFuncCacheInit(pGpu);
  1197	    _acpiGenFuncCacheInit(pGpu);
  1198	    _acpiDsmCallbackInit(pGpu);
  1199	    _acpiDsmCapsInit(pGpu);
  1200	    _acpiDsmFeatureInit(pGpu);
  1201	    _acpiCacheMethodData(pGpu);
  1202	}
  1203	
  1204	/*!
  1205	 * @brief Get NBSI object data accordingly by global source through ACPI function
  1206	 *
  1207	 * @param[in]  pGpu              OBJGPU pointer
  1208	 * @param[out] pNbsiObjData      NBSI object data
  1209	 * @param[in]  pSzOfpNbsiObjData Size of NBSI object data
  1210	 * @param[in]  acpiFunction      ACPI function
  1211	 * @param[in]  objType           NBSI global object type
  1212	 * @param[in]  validateOption    NBSI valitation option
  1213	 *
  1214	 * @returns NV_OK All processing is complete.
  1215	 * @returns NV_ERR_NOT_SUPPORTED NBSI function not supported.
  1216	 * @returns NV_ERR_BUFFER_TOO_SMALL pNbsiObjData is too small to return cached data.
  1217	 * @returns NV_ERR_GENERIC Otherwise.
  1218	 */
  1219	NV_STATUS
  1220	getAcpiDsmObjectData
  1221	(
  1222	    OBJGPU             *pGpu,
  1223	    NvU8              **pNbsiObjData,
  1224	    NvU32              *pSzOfpNbsiObjData,
  1225	    ACPI_DSM_FUNCTION   acpiFunction,
  1226	    NBSI_GLOB_TYPE      objType,
  1227	    NBSI_VALIDATE       validateOption
  1228	)
  1229	{
  1230	    NV_STATUS       status;

exec
/bin/bash -lc "grep -RInE 'acpiMethodData.bValid|acpiMethodData.*NV_TRUE' src/nvidia | head -28; nl -ba src/nvidia/src/kernel/platform/chipset/chipset.c | sed -n '460,557p'; nl -ba kernel-open/common/inc/nv-hypervisor.h | sed -n '29,45p'; grep -RInE 'NV_PCI_ATOMICS|osPcieAtomicsOpMask\\s*=|pcieAtomicsCplDeviceCapMask\\s*=' src/nvidia/{arch,src} | head -30; grep -n 'NV_PF0_LINK_CAP' src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c | head -14" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/src/kernel/platform/acpi_common.c:1131:    pGpu->acpiMethodData.bValid = NV_TRUE;
src/nvidia/src/kernel/gpu/gpu.c:6245:    if ((!pGpu->acpiMethodData.bValid) ||
src/nvidia/src/kernel/gpu/gpu.c:6263:        pGpu->acpiMethodData.jtMethodData.bSBIOSCaps = NV_TRUE;
   460	
   461	    // HB/P2P/3DCTRL is not present in cached bus topology.
   462	    NV_ASSERT(0);
   463	
   464	    //
   465	    // Don't bother scanning all domains, which takes approximately forever.
   466	    // If we can't find it in domain 0, we're probably not going to anyway
   467	    // (and something is already wrong).
   468	    //
   469	    domain = 0;
   470	
   471	    for (bus = 0; bus < PCI_MAX_BUSES; bus++)
   472	    {
   473	        for (device = 0; device < PCI_MAX_DEVICES; device++)
   474	        {
   475	            for (func = 0; func < PCI_MAX_FUNCTION; func++)
   476	            {
   477	                // read at domain, bus, device, func
   478	                handle = osPciInitHandle(domain, (NvU8)bus, device, func, &vendorID, &deviceID);
   479	                if (!handle)
   480	                {
   481	                    if (func == 0)
   482	                    {
   483	                        // If a read to function zero of a specified bus/device master aborts,
   484	                        // then it is assumed that no such device exists on the bus since
   485	                        // devices are required to implement function number zero.
   486	                        // In this case reads to the remaining functions are not necessary.
   487	                        break;
   488	                    }
   489	                    else
   490	                    {
   491	                        continue;
   492	                    }
   493	                }
   494	
   495	                if (!PCI_IS_VENDORID_VALID(vendorID))
   496	                    break;           // skip to the next device
   497	
   498	                if ((osPciReadByte(handle, PCI_HEADER_TYPE0_BASECLASS)) != PCI_CLASS_BRIDGE_DEV)
   499	                    break;           // not a bridge device
   500	
   501	                if ((osPciReadByte(handle, PCI_HEADER_TYPE0_SUBCLASS))  != PCI_SUBCLASS_BR_HOST)
   502	                    break;           // not a host bridge
   503	
   504	                subdeviceID = osPciReadWord(handle, PCI_HEADER_TYPE0_SUBSYS_ID);
   505	                subvendorID = osPciReadWord(handle, PCI_HEADER_TYPE0_SUBSYS_VEN_ID);
   506	                revisionID  = osPciReadByte(handle, PCI_HEADER_TYPE0_REVISION_ID);
   507	
   508	                // Found it
   509	                pCl->FHBAddr.domain = domain;
   510	                pCl->FHBAddr.bus    = (NvU8)bus;
   511	                pCl->FHBAddr.device = device;
   512	                pCl->FHBAddr.func   = func;
   513	                pCl->FHBAddr.valid  = 0x1;
   514	                pCl->FHBAddr.handle = handle;
   515	
   516	                // Store a copy of deviceID,  vendorID, subdeviceID and subvendorID;
   517	                pCl->FHBBusInfo.deviceID    = deviceID;
   518	                pCl->FHBBusInfo.vendorID    = vendorID;
   519	                pCl->FHBBusInfo.subdeviceID = subdeviceID;
   520	                pCl->FHBBusInfo.subvendorID = subvendorID;
   521	                pCl->FHBBusInfo.revisionID  = revisionID;
   522	
   523	                if (!matchFound)
   524	                {
   525	                    pCl->chipsetIDBusAddr.domain = domain;
   526	                    pCl->chipsetIDBusAddr.bus    = (NvU8)bus;
   527	                    pCl->chipsetIDBusAddr.device = device;
   528	                    pCl->chipsetIDBusAddr.func   = func;
   529	                    pCl->chipsetIDBusAddr.valid  = 0x1;
   530	                    pCl->chipsetIDBusAddr.handle = handle;
   531	
   532	                    // Store a copy of deviceID,  vendorID, subdeviceID and subvendorID;
   533	                    pCl->chipsetIDInfo.deviceID    = deviceID;
   534	                    pCl->chipsetIDInfo.vendorID    = vendorID;
   535	                    pCl->chipsetIDInfo.subdeviceID = subdeviceID;
   536	                    pCl->chipsetIDInfo.subvendorID = subvendorID;
   537	                }
   538	                return NV_OK;
   539	            }
   540	        }
   541	    }
   542	
   543	    // This is bad, we didn't find the First Host Bridge device (assume domain0/bus0/device0/func0)
   544	    pCl->FHBAddr.domain = 0x0;
   545	    pCl->FHBAddr.bus    = 0x0;
   546	    pCl->FHBAddr.device = 0x0;
   547	    pCl->FHBAddr.func   = 0x0;
   548	    pCl->FHBAddr.valid  = 0x1;
   549	    pCl->FHBAddr.handle = NULL;
   550	    pCl->FHBBusInfo.deviceID    = PCI_INVALID_DEVICEID;
   551	    pCl->FHBBusInfo.vendorID    = PCI_INVALID_VENDORID;
   552	    pCl->FHBBusInfo.subdeviceID = PCI_INVALID_SUBDEVICEID;
   553	    pCl->FHBBusInfo.subvendorID = PCI_INVALID_SUBVENDORID;
   554	
   555	    DBG_BREAKPOINT();
   556	
   557	    NV_ASSERT(0); //We can't find a host bridge, bad!
    29	// Enums for supported hypervisor types.
    30	// New hypervisor type should be added before OS_HYPERVISOR_UNKNOWN
    31	typedef enum _HYPERVISOR_TYPE
    32	{
    33	    OS_HYPERVISOR_XEN = 0,
    34	    OS_HYPERVISOR_VMWARE,
    35	    OS_HYPERVISOR_HYPERV,
    36	    OS_HYPERVISOR_KVM,
    37	    OS_HYPERVISOR_UNKNOWN
    38	} HYPERVISOR_TYPE;
    39	
    40	#define CMD_VFIO_WAKE_REMOVE_GPU              1
    41	#define CMD_VGPU_VFIO_PRESENT                 2
    42	#define CMD_VFIO_PCI_CORE_PRESENT             3
    43	
    44	#define MAX_VF_COUNT_PER_GPU                  64
    45	
src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:645:    pKernelBif->osPcieAtomicsOpMask = osAtomicsMask;
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4468:    rpcInfo->pcieAtomicsCplDeviceCapMask = GPU_GET_KERNEL_BIF(pGpu) ?
839:            *pAddrReg = NV_PF0_LINK_CAPABILITIES;

exec
/bin/bash -lc "grep -RInE 'InitAdapter failed|RmInitAdapter failed|kgspWaitForRmInitDone\\(' src/nvidia/arch/nvalloc/unix/src src/nvidia/src/kernel/gpu/gsp/arch/hopper | head -18; grep -RInE 'NV_GSP.*CRASH.*SIZE|CRASHCAT.*(SIZE|ENTRIES)|crash.*queue.*size' src/nvidia/src/kernel/gpu/{gsp,falcon,crashcat} src/nvidia/inc/kernel/gpu/crashcat 2>/dev/null | head -30; grep -nEi 'pmu|fatal_event|rm_state' /mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs | tail -18; grep -n 'bIsPassthru\\|IS_PASSTHRU' src/nvidia/src/kernel/gpu/gpu.c | grep -E '"'^48[0-9][0-9]'"'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/arch/nvalloc/unix/src/osinit.c:2417:    NV_DEV_PRINTF(NV_DBG_ERRORS, nv, "RmInitAdapter failed! (0x%x:0x%x:%d)\n",
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:1107:    NV_ASSERT_OK_OR_RETURN(kgspWaitForRmInitDone(pGpu, pKernelGsp));
373:    /// `PMU_HALTED` / `FORCED_DRIVER_SHUTDOWN` seen during the wait. Stock marks the GPU
561:        f if is_fatal_event(f) => {
714:/// (`_kgspRpcGspEventPmuHalted`, `_kgspRpcGspForcedDriverShutdown`).
715:pub const fn is_fatal_event(function: u32) -> bool {
716:    function == event::PMU_HALTED || function == event::FORCED_DRIVER_SHUTDOWN
882:                if is_fatal_event(rpc.function) {
4880:        pGpu->bIsPassthru = NV_TRUE;

exec
/bin/bash -lc "nl -ba src/nvidia/generated/g_kernel_bif_nvoc.c | sed -n '1200,1221p'; nl -ba src/nvidia/src/kernel/platform/chipset/chipset_info.c | sed -n '249,279p'; nl -ba src/nvidia/src/kernel/gpu/bif/kernel_bif.c | sed -n '56,104p'; grep -n 'acpiDsmInit(' src/nvidia/{arch/nvalloc/unix/src,src/kernel/gpu,src/kernel/platform}/*.c | head -12; grep -nE 'stats|bMnocAvailable' src/nvidia/src/kernel/gpu/bif/kernel_bif.c | head -15" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
  1200	    }
  1201	
  1202	    // kbifCacheMnocSupport -- halified (3 hals) body
  1203	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
  1204	    {
  1205	        pThis->__kbifCacheMnocSupport__ = &kbifCacheMnocSupport_d44104;
  1206	    }
  1207	    else
  1208	    {
  1209	        if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
  1210	            ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
  1211	        {
  1212	            pThis->__kbifCacheMnocSupport__ = &kbifCacheMnocSupport_GB100;
  1213	        }
  1214	        // default
  1215	        else
  1216	        {
  1217	            pThis->__kbifCacheMnocSupport__ = &kbifCacheMnocSupport_d44104;
  1218	        }
  1219	    }
  1220	
  1221	    // kbifCacheVFInfo -- halified (5 hals) body
   249	
   250	// Q35/BearlakeB/IntelQ33
   251	static NV_STATUS
   252	Intel_29X0_setupFunc
   253	(
   254	    OBJCL *pCl
   255	)
   256	{
   257	    NV_STATUS  rmStatus;
   258	
   259	    rmStatus = Intel_29XX_setupFunc(pCl);
   260	
   261	    // Set ASPM L0S\L1 properties
   262	    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_TRUE);
   263	
   264	    return rmStatus;
   265	}
   266	
   267	static NV_STATUS
   268	Intel_29E0_setupFunc
   269	(
   270	    OBJCL *pCl
   271	)
   272	{
   273	    NV_STATUS  rmStatus;
   274	    NvU32      capId;
   275	
   276	    rmStatus = Intel_29XX_setupFunc(pCl);
   277	    //
   278	    // Both X48 & X38 chipset share the same device ID and bit 89
   279	    // of pci capability register is used to differentiate between two
    56	
    57	extern const GUID NV_GUID_UEFI_VARIABLE;
    58	/* ------------------------ Public Functions -------------------------------- */
    59	
    60	/*!
    61	 * @brief KernelBif Constructor
    62	 *
    63	 * @param[in] pGpu        GPU object pointer
    64	 * @param[in] pKernelBif  BIF object pointer
    65	 * @param[in] engDesc     Engine descriptor
    66	 */
    67	NV_STATUS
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
src/nvidia/arch/nvalloc/unix/src/osapi.c:5209:    acpiDsmInit(pGpu);

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '248,299p;402,456p'; nl -ba src/nvidia/arch/nvalloc/unix/src/osapi.c | sed -n '5186,5216p'; nl -ba src/nvidia/src/kernel/platform/chipset/chipset_info.c | sed -n '185,250p'; nl -ba src/nvidia/generated/g_kernel_bif_nvoc.c | grep -B4 -E '= &kbif(CacheDeviceControlStatus2Reg|CacheFlrSupport)_GB100'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   248	// and initialize chipset-specific functions
   249	//
   250	NV_STATUS
   251	objClInitPcieChipset(OBJGPU *pGpu, OBJCL *pCl)
   252	{
   253	    OBJSYS    *pSys       = SYS_GET_INSTANCE();
   254	    OBJOS     *pOS        = SYS_GET_OS(pSys);
   255	    OBJPFM    *pPfm       = SYS_GET_PFM(pSys);
   256	    KernelBif *pKernelBif = GPU_GET_KERNEL_BIF(pGpu);
   257	    NvU32      i;
   258	    NvU32      domain;
   259	    NvU16      chipsetInfoIndex;
   260	    NvU32      devCap2;
   261	    NvU32      devCtrl2;
   262	    NvBool     rootPortLtrSupported;
   263	    NvBool     tempLtrSupported;
   264	    NvBool     needsNosnoopWAR = NV_FALSE;
   265	    NV_STATUS  status;
   266	
   267	    if (pGpu != NULL)
   268	    {
   269	        domain = gpuGetDomain(pGpu);
   270	
   271	        if (clStoreBusTopologyCache(pGpu, pCl, domain, PCI_MAX_BUSES) != NV_OK)
   272	        {
   273	            return NV_ERR_GENERIC;
   274	        }
   275	    }
   276	    else
   277	    {
   278	        return NV_ERR_INVALID_ARGUMENT;
   279	    }
   280	
   281	    if (!pCl->ChipsetInitialized &&
   282	        !pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
   283	    {
   284	        needsNosnoopWAR = clRootportNeedsNosnoopWAR_HAL(pGpu, pCl);
   285	
   286	        if (needsNosnoopWAR)
   287	            pCl->setProperty(pCl, PDB_PROP_CL_ROOTPORT_NEEDS_NOSNOOP_WAR, NV_TRUE);
   288	
   289	        if (hypervisorIsVgxHyper())
   290	        {
   291	            pCl->setProperty(pCl, PDB_PROP_CL_NOSNOOP_NOT_CAPABLE, NV_TRUE);
   292	        }
   293	        // Find the first host bridge
   294	        if (clFindFHBAndGetChipsetInfoIndex(pCl, &chipsetInfoIndex) == NV_OK)
   295	        {
   296	            pCl->Chipset = chipsetInfo[chipsetInfoIndex].chipset;
   297	            // If the chipset info is not found, chipsetInfo[chipsetInfoIndex].setupFunc = NULL
   298	            if ((chipsetInfo[chipsetInfoIndex].setupFunc != NULL) &&
   299	                (chipsetInfo[chipsetInfoIndex].setupFunc(pCl) != NV_OK))
   402	    {
   403	        objClGpuMapEnhCfgSpace(pGpu, pCl);
   404	        objClGpuMapRootPort(pGpu, pCl);
   405	    }
   406	
   407	    domain = pGpu->gpuClData.upstreamPort.addr.domain;
   408	
   409	    OBJHWBC *pHWBC = pCl->pHWBC;
   410	    NvU8 childBus = pGpu->gpuClData.upstreamPort.addr.bus;
   411	
   412	    while (pHWBC != NULL)
   413	    {
   414	        if ((pHWBC->domain == domain) && (pHWBC->minBus <= childBus) && (pHWBC->maxBus >= childBus))
   415	        {
   416	            if (HWBC_PLX_PEX8747 == pHWBC->bcRes)
   417	            {
   418	                plxPex8747GetFirmwareInfo(pCl, pGpu, pHWBC);
   419	
   420	                //
   421	                // Check to avoid unsetting the flag when GPU has more than
   422	                // 1 PLX in its upstream. This happens when motherboard has
   423	                // a plx bridge.
   424	                //
   425	                if (!pGpu->getProperty(pGpu, PDB_PROP_GPU_IS_PLX_PRESENT))
   426	                {
   427	                    // Set property only if the PLX has our firmware flashed.
   428	                    pGpu->setProperty(pGpu, PDB_PROP_GPU_IS_PLX_PRESENT,
   429	                                                        pHWBC->hasPlxFirmwareInfo);
   430	                }
   431	            }
   432	            NV_ASSERT_OK_OR_RETURN(addHwbcToList(pGpu, pHWBC));
   433	            pHWBC = pHWBC->pFirstChild;
   434	        }
   435	        else
   436	            pHWBC = pHWBC->pSibling;
   437	    }
   438	
   439	    for (i=0; rootPortInfo[i].vendorID; i++)
   440	        if (pGpu->gpuClData.rootPort.VendorID == rootPortInfo[i].vendorID &&
   441	            pGpu->gpuClData.rootPort.DeviceID == rootPortInfo[i].deviceID)
   442	            break;
   443	
   444	    if (rootPortInfo[i].setupFunc)
   445	    {
   446	        if (NV_OK != rootPortInfo[i].setupFunc(pGpu, pCl)) {
   447	            NV_PRINTF(LEVEL_ERROR, "*** Root Port Setup Function Error\n");
   448	        }
   449	    }
   450	
   451	    for (i = 0; upstreamPortInfo[i].vendorID; i++)
   452	    {
   453	        if (pGpu->gpuClData.upstreamPort.VendorID == upstreamPortInfo[i].vendorID &&
   454	            pGpu->gpuClData.upstreamPort.DeviceID == upstreamPortInfo[i].deviceID)
   455	        {
   456	            break;
  5186	            Nv04ShareKernel(&ops->params.share);
  5187	            break;
  5188	
  5189	        case NV04_ADD_VBLANK_CALLBACK:
  5190	            Nv04AddVblankCallbackKernel(&ops->params.addVblankCallback);
  5191	            break;
  5192	    }
  5193	
  5194	    NV_EXIT_RM_RUNTIME(sp,fp);
  5195	}
  5196	
  5197	//
  5198	// ACPI method (NVIF/_DSM/WMMX/MXM*/etc.) initialization
  5199	//
  5200	void RmInitAcpiMethods(OBJOS *pOS, OBJSYS *pSys, OBJGPU *pGpu)
  5201	{
  5202	    NvU32 handlesPresent;
  5203	
  5204	    if (pSys->getProperty(pSys, PDB_PROP_SYS_NVIF_INIT_DONE))
  5205	        return;
  5206	
  5207	    nv_acpi_methods_init(&handlesPresent);
  5208	
  5209	    acpiDsmInit(pGpu);
  5210	}
  5211	
  5212	//
  5213	// ACPI method (NVIF/_DSM/WMMX/MXM*/etc.) teardown
  5214	//
  5215	void RmUnInitAcpiMethods(OBJSYS *pSys)
  5216	{
   185	            // ALSM.  Note that the initial Montevina boards do not support ASLM.
   186	            //
   187	            if (pCl->FHBBusInfo.revisionID >= INTEL_2A40_ASLM_CAPABLE_REVID)
   188	            {
   189	                // Supports ASLM
   190	                pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_NV_LINK_UPGRADE, NV_TRUE);
   191	            }
   192	        }
   193	    }
   194	
   195	    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ, NV_TRUE);
   196	
   197	    return NV_OK;
   198	}
   199	
   200	// Calpella - Arrandale
   201	static NV_STATUS
   202	Intel_0040_setupFunc
   203	(
   204	    OBJCL *pCl
   205	)
   206	{
   207	    pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_GEN2_LINK_UPGRADE, NV_TRUE);
   208	
   209	    return Intel_Core_Nehalem_Processor_setupFunc(pCl);
   210	}
   211	
   212	// Eaglelake
   213	static NV_STATUS
   214	Intel_2E00_setupFunc
   215	(
   216	    OBJCL *pCl
   217	)
   218	{
   219	    RmPhysAddr baseAddress;
   220	
   221	    if (!pCl->FHBAddr.valid)
   222	    {
   223	        return NV_ERR_GENERIC;
   224	    }
   225	
   226	    baseAddress = (RmPhysAddr)(osPciReadDword(pCl->FHBAddr.handle,
   227	                                              INTEL_2E00_CONFIG_SPACE_BASE));
   228	
   229	    //
   230	    // PCI-E v1.1 enhanced config space is aligned between 1M and 256M,
   231	    // depending on # of buses (see PCIE v1.1, section 7.2.2)
   232	    //
   233	    baseAddress &= ( ~ 0x000fffff);
   234	
   235	    if (baseAddress)
   236	    {
   237	        if (clInsertPcieConfigSpaceBase(pCl, baseAddress, 0, 0, (NvU8)(PCI_MAX_BUSES - 1)) == NV_OK)
   238	            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
   239	    }
   240	
   241	    // Set ASPM L0S\L1 properties
   242	    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_FALSE);
   243	
   244	    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ, NV_TRUE);
   245	
   246	    return NV_OK;
   247	}
   248	
   249	
   250	// Q35/BearlakeB/IntelQ33
   470	    // kbifCacheDeviceControlStatus2Reg -- halified (2 hals) body
   471	    if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
   472	        ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
   473	    {
   474	        pThis->__kbifCacheDeviceControlStatus2Reg__ = &kbifCacheDeviceControlStatus2Reg_GB100;
--
  1163	        }
  1164	        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
  1165	                 ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
  1166	        {
  1167	            pThis->__kbifCacheFlrSupport__ = &kbifCacheFlrSupport_GB100;

exec
/bin/bash -lc "grep -nE 'gpuGet.*Pcie|kbifCache.*LinkCap|kbifGetGpuLinkCapabilities_IMPL' src/nvidia/src/kernel/gpu/bif/kernel_bif.c | head -28; grep -RInE 'bEnableDynamicGranularityPageArrays =|bEnableDynamicGranularityPageArrays\\s*=' src/nvidia --exclude-dir=generated | head -22; grep -n 'nv_gpu_init_on_probe\\|init_on_probe\\|nvidia_modeset' kernel-open/nvidia/nv.c | head -28; grep -n 'compare\\|gsp' /mnt/6tb/nvdriver/reports/oracle-gsp-595.json | head -16 | cut -c 1-160" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
1287:kbifGetGpuLinkCapabilities_IMPL
src/nvidia/src/kernel/mem_mgr/video_mem.c:1347:        if (SYS_GET_INSTANCE()->bEnableDynamicGranularityPageArrays == NV_TRUE && !memdescGetContiguity(pMemDesc, AT_CPU))
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4472:    rpcInfo->bEnableDynamicGranularityPageArrays = pSys->bEnableDynamicGranularityPageArrays;
1693:         * No need to early return here when init_on_probe is enabled since
1697:         BUG_ON(nvl->init_on_probe); // This should never occur
2149:        if (!nvl->init_on_probe)
4708:    nvidia_modeset_suspend(nv->gpu_id);
4803:            nvidia_modeset_resume(nv->gpu_id);
4868:    nvidia_modeset_resume(0);
4883:    nvidia_modeset_suspend(0);
4960:        nvidia_modeset_resume(0);
2:  "name": "gsp_595_99_02_c_header_parity",

exec
/bin/bash -lc "nl -ba tools/blackwell/decode_r595_notes.py | sed -n '12,43p'; nl -ba reports/blackwell-gb202-r595-attempt-serial.log | sed -n '463,488p'; grep -nE 'UCODE_LIBOS_PRINT|rpc_result_private|RESET_REQUIRED' src/nvidia/src/gpu/gsp_boot_r595.rs | head -30; grep -nE 'crash_report_size|GSP_CRASH_REPORT_BYTES' src/nvidia/src/gpu/gsp_transport.rs | head -10; grep -RInE 'NV_PCIE.*REG|pcieConfigReg.*linkCap' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel |grep -i 'linkcap' | head -25" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
   463	[    4.402645] nvidia_rs 0000:00:03.0: bringup note 47530056 00000000
   464	[    4.402645] nvidia_rs 0000:00:03.0: bringup note 47530057 00000000
   465	[    0.438050] n[    4.402645] nvidia_rs 0000:00:03.0: bringup note 47530058 00000000
   466	vidia_rs 0000:00:03.0: bringup note 47530002 00000009
   467	[    0.438052] nvidia_rs 0000:00:03.0: bringup note 47530001 00000001
   468	[    0.480549] nvidia_rs 0000:00:03.0: bringup note 47530003 0457f7f0
   469	[    3.592711] nvidia_rs 0000:00:03.0: bringup note 47530001 00000002
   470	[    4.402629] nvidia_rs 0000:00:03.0: bringup note 47530030 00000006
   471	[    4.402632] nvidia_rs 0000:00:03.0: bringup note 47530031 00000040
   472	[    4.402633] nvidia_rs 0000:00:03.0: bringup note 47530049 00000015
   473	[    4.402634] nvidia_rs 0000:00:03.0: bringup note 4753004a 00000001
   474	[    4.402634] nvidia_rs 0000:00:03.0: bringup note 4753004b 00000014
   475	[    4.402634] nvidia_rs 0000:00:03.0: bringup note 4753004c 00000000
   476	[    4.402635] nvidia_rs 0000:00:03.0: bringup note 47530050 00000000
   477	[    4.402635] nvidia_rs 0000:00:03.0: bringup note 47530051 00000000
   478	[    4.402636] nvidia_rs 0000:00:03.0: bringup note 47530052 00000000
   479	[    4.402636] nvidia_rs 0000:00:03.0: bringup note 47530053 00000000
   480	[    4.402636] nvidia_rs 0000:00:03.0: bringup note 47530054 00000000
   481	[    4.402644] nvidia_rs 0000:00:03.0: bringup note 47530055 00000000
   482	[    4.402645] nvidia_rs 0000:00:03.0: bringup note 47530056 00000000
   483	[    4.402645] nvidia_rs 0000:00:03.0: bringup note 47530057 00000000
   484	[    4.402645] nvidia_rs 0000:00:03.0: bringup note 47530058 00000000
   485	[    4.402646] nvidia_rs 0000:00:03.0: bringup note 47530059 00000000
   486	[    4.402646] nvidia_rs 0000:00:03.0: bringup note 4753005a 00000000
   487	[    4.402647] nvidia_rs 0000:00:03.0: bringup note 4753005b 00000000
   488	[    4.402647] nvidia_rs 0000:00:03.0: bringup note 4753005c 00000000
316:        rpc_result_private: rd(20),
622:    // send once fatal (RESET_REQUIRED), stock result mapping, first matching reply wins.
684:/// `NV_ERR_GENERIC`, `NV_ERR_RESET_REQUIRED`.
686:pub const NV_ERR_RESET_REQUIRED: NvStatus = NvStatus(0x62);
726:/// `_issueRpcAndWait`: refuse when fatal (`_kgspRpcSanityCheck` → `RESET_REQUIRED`), send
744:        return Err(NV_ERR_RESET_REQUIRED);
774:        return Err(NV_ERR_RESET_REQUIRED);
884:                    return Err(NV_ERR_RESET_REQUIRED);
543:    pub crash_report_size: u32,
554:pub const GSP_CRASH_REPORT_BYTES: u64 = 0x1000;
708:        &scratch[..GSP_CRASH_REPORT_BYTES as usize],
843:                size_of_crash_report: cfg.crash_report_size,
890:                size_of_crash_report: cfg.crash_report_size,
1329:            crash_report_size: 0x1000,
1628:        assert_eq!(sink.crash, vec![0u8; GSP_CRASH_REPORT_BYTES as usize]);
1808:            crash_report_size: 0x4000,
1967:            crash_report_size: 0x1000,
2015:            crash_report_size: 0x4000,
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/kernel_bif.c:1308:    pKernelBif->pcieConfigReg.linkCap = data;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4446:        rpcInfo->pcieConfigReg.linkCap = pKernelBif->pcieConfigReg.linkCap;

exec
/bin/bash -lc "nl -ba src/nvidia/generated/g_kernel_bif_nvoc.c | sed -n '468,482p;1148,1201p;1220,1257p'; nl -ba src/nvidia/src/kernel/gpu/bif/kernel_bif.c | sed -n '1280,1337p'; nl -ba src/nvidia/src/kernel/platform/chipset/chipset_info.c | sed -n '125,166p'; grep -nE 'NO_HOSTBRIDGE_DETECT' src/nvidia/src/kernel/platform/*.c src/nvidia/arch/nvalloc/unix/src/*.c | head -18" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   468	    }
   469	
   470	    // kbifCacheDeviceControlStatus2Reg -- halified (2 hals) body
   471	    if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
   472	        ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
   473	    {
   474	        pThis->__kbifCacheDeviceControlStatus2Reg__ = &kbifCacheDeviceControlStatus2Reg_GB100;
   475	    }
   476	    // default
   477	    else
   478	    {
   479	        pThis->__kbifCacheDeviceControlStatus2Reg__ = &kbifCacheDeviceControlStatus2Reg_d44104;
   480	    }
   481	
   482	    // kbifInitDmaCaps -- halified (2 hals)
  1148	    else
  1149	    {
  1150	        pThis->__kbifTriggerFlr__ = &kbifTriggerFlr_395e98;
  1151	    }
  1152	
  1153	    // kbifCacheFlrSupport -- halified (5 hals) body
  1154	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
  1155	    {
  1156	        pThis->__kbifCacheFlrSupport__ = &kbifCacheFlrSupport_d44104;
  1157	    }
  1158	    else
  1159	    {
  1160	        if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x01f0ffe0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 */ 
  1161	        {
  1162	            pThis->__kbifCacheFlrSupport__ = &kbifCacheFlrSupport_TU102;
  1163	        }
  1164	        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
  1165	                 ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
  1166	        {
  1167	            pThis->__kbifCacheFlrSupport__ = &kbifCacheFlrSupport_GB100;
  1168	        }
  1169	        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x24000000UL) ) ||
  1170	                 ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003f8UL) )) /* ChipHal: GH100 | GB10B | GB202 | GB203 | GB205 | GB206 | GB207 | GB20B | GB20C */ 
  1171	        {
  1172	            pThis->__kbifCacheFlrSupport__ = &kbifCacheFlrSupport_GH100;
  1173	        }
  1174	        // default
  1175	        else
  1176	        {
  1177	            pThis->__kbifCacheFlrSupport__ = &kbifCacheFlrSupport_d44104;
  1178	        }
  1179	    }
  1180	
  1181	    // kbifCache64bBar0Support -- halified (4 hals) body
  1182	    if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x01f0fc00UL) )) /* ChipHal: GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 */ 
  1183	    {
  1184	        pThis->__kbifCache64bBar0Support__ = &kbifCache64bBar0Support_GA100;
  1185	    }
  1186	    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
  1187	             ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
  1188	    {
  1189	        pThis->__kbifCache64bBar0Support__ = &kbifCache64bBar0Support_GB100;
  1190	    }
  1191	    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x24000000UL) ) ||
  1192	             ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003f8UL) )) /* ChipHal: GH100 | GB10B | GB202 | GB203 | GB205 | GB206 | GB207 | GB20B | GB20C */ 
  1193	    {
  1194	        pThis->__kbifCache64bBar0Support__ = &kbifCache64bBar0Support_GH100;
  1195	    }
  1196	    // default
  1197	    else
  1198	    {
  1199	        pThis->__kbifCache64bBar0Support__ = &kbifCache64bBar0Support_d44104;
  1200	    }
  1201	
  1220	
  1221	    // kbifCacheVFInfo -- halified (5 hals) body
  1222	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
  1223	    {
  1224	        pThis->__kbifCacheVFInfo__ = &kbifCacheVFInfo_d44104;
  1225	    }
  1226	    else
  1227	    {
  1228	        if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x01f0ffe0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 */ 
  1229	        {
  1230	            pThis->__kbifCacheVFInfo__ = &kbifCacheVFInfo_TU102;
  1231	        }
  1232	        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
  1233	                 ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
  1234	        {
  1235	            pThis->__kbifCacheVFInfo__ = &kbifCacheVFInfo_GB100;
  1236	        }
  1237	        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x24000000UL) ) ||
  1238	                 ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003f8UL) )) /* ChipHal: GH100 | GB10B | GB202 | GB203 | GB205 | GB206 | GB207 | GB20B | GB20C */ 
  1239	        {
  1240	            pThis->__kbifCacheVFInfo__ = &kbifCacheVFInfo_GH100;
  1241	        }
  1242	        // default
  1243	        else
  1244	        {
  1245	            pThis->__kbifCacheVFInfo__ = &kbifCacheVFInfo_d44104;
  1246	        }
  1247	    }
  1248	
  1249	    // kbifRestoreBar0 -- halified (3 hals) body
  1250	    if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003e0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 */ 
  1251	    {
  1252	        pThis->__kbifRestoreBar0__ = &kbifRestoreBar0_GM107;
  1253	    }
  1254	    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x25f0fc00UL) ) ||
  1255	             ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003f8UL) )) /* ChipHal: GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 | GH100 | GB10B | GB202 | GB203 | GB205 | GB206 | GB207 | GB20B | GB20C */ 
  1256	    {
  1257	        pThis->__kbifRestoreBar0__ = &kbifRestoreBar0_GA100;
  1280	 *
  1281	 * @param[in] pGpu       GPU object pointer
  1282	 * @param[in] pKernelBif KernelBif object pointer
  1283	 *
  1284	 * @return    Register value
  1285	 */
  1286	NvU32
  1287	kbifGetGpuLinkCapabilities_IMPL
  1288	(
  1289	    OBJGPU    *pGpu,
  1290	    KernelBif *pKernelBif
  1291	)
  1292	{
  1293	    NvU32 addrLinkCap = 0;
  1294	    NvU32 data        = 0;
  1295	
  1296	    if (NV_OK != kbifGetBusOptionsAddr_HAL(pGpu, pKernelBif, BUS_OPTIONS_LINK_CAPABILITIES, &addrLinkCap))
  1297	    {
  1298	        return 0;
  1299	    }
  1300	
  1301	    if (NV_OK != GPU_BUS_CFG_RD32(pGpu, addrLinkCap, &data))
  1302	    {
  1303	        NV_PRINTF(LEVEL_ERROR, "Unable to read %x\n", addrLinkCap);
  1304	        data = 0;
  1305	    }
  1306	
  1307	    // Cache link capabilities here to be used by GSP-RM
  1308	    pKernelBif->pcieConfigReg.linkCap = data;
  1309	
  1310	    return data;
  1311	}
  1312	
  1313	/*!
  1314	 * @brief Get link control status register value
  1315	 *
  1316	 * @param[in] pGpu       GPU object pointer
  1317	 * @param[in] pKernelBif KernelBif object pointer
  1318	 *
  1319	 * @return    Register value
  1320	 */
  1321	NvU32
  1322	kbifGetGpuLinkControlStatus_IMPL
  1323	(
  1324	    OBJGPU    *pGpu,
  1325	    KernelBif *pKernelBif
  1326	)
  1327	{
  1328	    NvU32 addrLinkControlStatus = 0;
  1329	    NvU32 data                  = 0;
  1330	
  1331	    if (NV_OK != kbifGetBusOptionsAddr_HAL(pGpu, pKernelBif, BUS_OPTIONS_LINK_CONTROL_STATUS, &addrLinkControlStatus))
  1332	    {
  1333	        return 0;
  1334	    }
  1335	
  1336	    if (NV_OK != GPU_BUS_CFG_RD32(pGpu, addrLinkControlStatus, &data ))
  1337	    {
   125	{
   126	    pCl->setProperty(pCl, PDB_PROP_CL_WAR_4802761_ENABLED, NV_TRUE);
   127	
   128	    return NV_OK;
   129	}
   130	
   131	static NV_STATUS
   132	Intel_25XX_setupFunc
   133	(
   134	    OBJCL *pCl
   135	)
   136	{
   137	    RmPhysAddr baseAddress;
   138	
   139	    if (!pCl->FHBAddr.valid)
   140	        return NV_ERR_GENERIC;
   141	    baseAddress = (RmPhysAddr)(osPciReadDword(pCl->FHBAddr.handle,
   142	                                              INTEL_25XX_CONFIG_SPACE_BASE));
   143	
   144	    // PCI-E enhanced config space is 256M aligned
   145	    baseAddress &= ( ~ 0x0fffffff);
   146	
   147	    if (baseAddress)
   148	    {
   149	        if (clInsertPcieConfigSpaceBase(pCl, baseAddress, 0, 0, (NvU8)(PCI_MAX_BUSES - 1)) == NV_OK)
   150	            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
   151	    }
   152	
   153	    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ, NV_TRUE);
   154	
   155	    return NV_OK;
   156	}
   157	
   158	// Montevina
   159	static NV_STATUS
   160	Intel_2A40_setupFunc
   161	(
   162	    OBJCL *pCl
   163	)
   164	{
   165	    RmPhysAddr baseAddress;
   166	

exec
/bin/bash -lc "head -110 reports/oracle-gsp-595.json | cut -c 1-170; grep -nE 'PREINIT|RX_HISTORY|cmdq.*ptr|pointers' src/nvidia/src/gpu/gsp_msgq.rs | head -22; grep -nEi 'VBIOS|FLR|geodd|workstation|GPU state' reports/blackwell-gb202-r595-attempt-1-analysis.md | head -30" in /mnt/6tb/nvdriver
 succeeded in 0ms:
{
  "name": "gsp_595_99_02_c_header_parity",
  "open_gpu_root": "/home/darask/src/open-gpu-kernel-modules-595.99.02",
  "passed": true,
  "checked_fields": 57,
  "absent_in_595": [
    "func::CTRL_GPU_SET_MIGRATION_BLOCK",
    "func::CTRL_FIFO_VGPU_SWRUNLIST_SUBMIT",
    "func::CTRL_FIFO_VGPU_SWRUNLIST_CHANNEL_UPDATE",
    "func::SEND_GUEST_STUN_COMPLETION",
    "event::ECC_POSSIBLE_ERR_FAST_PATH",
    "event::NVLINK_TRAFFIC_QUIESCE_NOTIFY",
    "event::GPU_GFM_STATE_CHANGE",
    "event::NVLINK_ABM_FABRIC_HEALTH_MASK_UPDATE"
  ],
  "diffs": [],
  "layout_595": {
    "sizeof(MESSAGE_QUEUE_INIT_ARGUMENTS)": 64,
    "offsetof(MESSAGE_QUEUE_INIT_ARGUMENTS, queueElementHdrSize)": 32,
    "offsetof(MESSAGE_QUEUE_INIT_ARGUMENTS, queueElementAlign)": 60,
    "sizeof(GSP_SR_INIT_ARGUMENTS)": 12,
    "sizeof(GSP_ARGUMENTS_CACHED)": 136,
    "offsetof(GSP_ARGUMENTS_CACHED, srInitArguments)": 64,
    "offsetof(GSP_ARGUMENTS_CACHED, gpuInstance)": 76,
    "offsetof(GSP_ARGUMENTS_CACHED, profilerArgs)": 88,
    "offsetof(GSP_ARGUMENTS_CACHED, sysmemHeapArgs)": 104,
    "offsetof(GSP_ARGUMENTS_CACHED, rmStateMonitorBufferArgs)": 120
  },
  "shared_queue_595": {
    "checked": [
      "msgq_tx_header",
      "page_table_entry_count",
      "page_table_size",
      "rmargs"
    ],
    "c_595": {
      "page_table_entry_count": "129",
      "page_table_size": "4096",
      "msgq_tx_header": "0000000000000400001000003f00000000000000010000002000000000100000",
      "rmargs": "0070563412000000810000000000000000100000000000000010040000000000300000000000000000100000000000000000010000000000040000000c0000000000000000000000000000000
    },
    "libos_init_args": {
      "checked": [
        "libos_init_args_v2",
        "libos_init_args_v3"
      ],
      "entries_c_595": {
        "libos_init_args_v2": 3,
        "libos_init_args_v3": 9
      }
    },
    "msgq_exchange": {
      "c_595": {
        "msgq_chain": "77510ff4535ac323",
        "msgq_steps": "508",
        "msgq_received": "df297ee98c547b75",
        "msgq_sent": "120",
        "msgq_chain_00": "660567734836482d",
        "msgq_steps_00": "508",
        "msgq_received_00": "df297ee98c547b75",
        "msgq_sent_00": "120",
        "msgq_chain_10": "bb8952f947a411ab",
        "msgq_steps_10": "508",
        "msgq_received_10": "df297ee98c547b75",
        "msgq_sent_10": "120",
        "msgq_chain_01": "e14e46a52cdb5b33",
        "msgq_steps_01": "508",
        "msgq_received_01": "df297ee98c547b75",
        "msgq_sent_01": "120"
      }
    },
    "fsp": {
      "checked": [
        "cot_payload",
        "fmc_boot_params",
        "fsp_big_trace",
        "fsp_cot_trace"
      ],
      "traces": {
        "fsp_cot_trace": "5dd60862d5536f0b:243:true",
        "fsp_big_trace": "d411e0f736943da7:673:true"
      }
    },
    "system_info": {
      "sizeof": 944,
      "members_checked": 70,
      "acpiMethodData": "zero (not evaluated)"
    },
    "static_info": {
      "sizeof": 1592,
      "fields_checked": 16,
      "size_checks": 1
    }
  }
}
154:/// receive from. `Option<usize>` locations stand in for the C pointers, `None` = NULL.
393:    pub fn pointers(&self) -> [u32; 4] {
491:    /// RPC functions of the last [`RX_HISTORY`] records received (ring, newest at
493:    pub rx_history: [u32; RX_HISTORY],
504:pub const RX_HISTORY: usize = 4;
529:            rx_history: [0; RX_HISTORY],
697:            self.rx_history[self.rx_records as usize % RX_HISTORY] = f;
71:- `reset_method` is `flr bus`.
84:   It uses FLR, then bus reset. Check that it returns without error and that `dmesg` shows no AER or reset failure.
108:**Fallback:** if the stock driver reports that the GPU needs a reset, or the probe fails, the reliable recovery is a full host reboot by the operator. FSP-booted GSP state is not always cleared by FLR. Do not retry the bind in a loop.

exec
/bin/bash -lc "grep -nE 'CachePcie|OS_DECLARE|GPU_BUS_CFG_RD32' src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c | tail -32; grep -RInE 'PF0_DEVICE_CAPABILITIES_ATOMIC_OP|kbifGetPcieAtomicsMask_|CachePcieAtomics' src/nvidia/src/kernel/gpu/bif | head -24; grep -nE 'PMU_HALTED|INIT_DONE' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -15; grep -RInE 'pGpu->busInfo.gpuPhysIoAddr.*|ATTACH.*ioPhysAddr' src/nvidia/arch | head -12" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
1439:            case NV_VGPU_MSG_EVENT_GSP_INIT_DONE:
1571:        case NV_VGPU_MSG_EVENT_PMU_HALTED:
1599:        case NV_VGPU_MSG_EVENT_GSP_INIT_DONE:   // Handled by _kgspRpcRecvPoll.
2706:        || (expectedFunc == NV_VGPU_MSG_EVENT_GSP_INIT_DONE)
2711:    if (expectedFunc == NV_VGPU_MSG_EVENT_GSP_INIT_DONE)
2735:    // for the INIT_DONE event.
6106:        rpcRecvPoll(pGpu, pRpc, NV_VGPU_MSG_EVENT_GSP_INIT_DONE, 0));

exec
/bin/bash -lc "grep -RInE 'NVreg_(PreserveVideoMemoryAllocations|UseKernelSuspendNotifiers|EnableGpuFirmware|EnableGpuFirmwareLogs|EnableResizableBar|DmaRemapPeerMmio)\\s*=["'^=]'"' kernel-open/nvidia | head -45; nl -ba src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c | sed -n '1105,1177p'; grep -nEi 'pLogElf = NULL|bEnableDynamicGranularityPageArrays|osPackageRegistry\\(' src/nvidia/arch/nvalloc/unix/src/osinit.c | head -22; grep -RIn 'PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT' src/nvidia/src | head -15; grep -n 'crashcat.*Queue\\|crashCat.*Queue\\|Configure.*Crash' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -16" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
  1105	kbifGetMSIXTableVectorControlSize_GH100
  1106	(
  1107	    OBJGPU *pGpu,
  1108	    KernelBif *pKernelBif
  1109	)
  1110	{
  1111	    return NV_VIRTUAL_FUNCTION_PRIV_MSIX_TABLE_VECTOR_CONTROL__SIZE_1;
  1112	}
  1113	
  1114	/*!
  1115	 * @brief Check and cache Function level reset support
  1116	 *
  1117	 * @param[in]  pGpu        GPU object pointer
  1118	 * @param[in]  pKernelBif  Kernel BIF object pointer
  1119	 *
  1120	 */
  1121	void
  1122	kbifCacheFlrSupport_GH100
  1123	(
  1124	    OBJGPU    *pGpu,
  1125	    KernelBif *pKernelBif
  1126	)
  1127	{
  1128	    NvU32 regVal = 0;
  1129	
  1130	    // Read config register
  1131	    if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_EP_PCFG_GPU_DEVICE_CAPABILITIES,
  1132	                               &regVal) != NV_OK)
  1133	    {
  1134	        NV_PRINTF(LEVEL_ERROR, "Unable to read NV_EP_PCFG_GPU_DEVICE_CAPABILITIES\n");
  1135	        return;
  1136	    }
  1137	
  1138	    // Check if FLR is supported
  1139	    if (FLD_TEST_DRF(_EP_PCFG_GPU, _DEVICE_CAPABILITIES, _FUNCTION_LEVEL_RESET_CAPABILITY,
  1140	                     _SUPPORTED, regVal))
  1141	    {
  1142	        pKernelBif->setProperty(pKernelBif, PDB_PROP_KBIF_FLR_SUPPORTED, NV_TRUE);
  1143	    }
  1144	}
  1145	
  1146	/*!
  1147	 * @brief Check and cache 64b BAR0 support
  1148	 *
  1149	 * @param[in]  pGpu        GPU object pointer
  1150	 * @param[in]  pKernelBif  Kernel BIF object pointer
  1151	 *
  1152	 */
  1153	void
  1154	kbifCache64bBar0Support_GH100
  1155	(
  1156	    OBJGPU    *pGpu,
  1157	    KernelBif *pKernelBif
  1158	)
  1159	{
  1160	    NvU32 regVal = 0;
  1161	
  1162	    // Read config register
  1163	    if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_EP_PCFG_GPU_BARREG0,
  1164	                               &regVal) != NV_OK)
  1165	    {
  1166	        NV_PRINTF(LEVEL_ERROR, "Unable to read NV_EP_PCFG_GPU_BARREG0\n");
  1167	        return;
  1168	    }
  1169	
  1170	    // Check if 64b BAR0 is supported
  1171	    if (FLD_TEST_DRF(_EP_PCFG_GPU, _BARREG0, _REG_ADDR_TYPE,
  1172	                     _64BIT, regVal))
  1173	    {
  1174	        pKernelBif->setProperty(pKernelBif, PDB_PROP_KBIF_64BIT_BAR0_SUPPORTED, NV_TRUE);
  1175	    }
  1176	}
  1177	
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:282:        !pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:388:    else if (pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1041:    if (!pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
src/nvidia/src/kernel/gpu/gpu.c:168:    pPfm->setProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT, bValue);

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '402,442p;462,502p'; nl -ba src/nvidia/src/gpu/gsp_msgq.rs | sed -n '388,401p'; nl -ba reports/blackwell-gb202-r595-attempt-serial.log | grep -m3 -i 'taint\\|oops'; nl -ba reports/blackwell-gb202-r595-attempt-1-analysis.md | sed -n '62,87p'; nl -ba tools/blackwell/vfio_gb202_plan.py | sed -n '160,182p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
   462	/// (`rpc_os_error_log_v17_00`: exceptType, preemptiveRemovalPreviousXid, runlistId, chid,
   463	/// errString[0x100]), which stock logs as the Xid and its text.
   464	fn note_boot_event(
   465	    q: &mut GspRpcQueue,
   466	    rpc: RpcHeader,
   467	    plen: usize,
   468	    elem: &[u8; ELEMENT_BUF_BYTES],
   469	) {
   470	    let d = &mut q.rpc_diag;
   471	    match rpc.function {
   472	        event::GSP_LOAD_EXEC_GENERIC_BOOTLOADER | event::GSP_LOAD_EXEC_HS_BINARY => {
   473	            let first_hs = rpc.function == event::GSP_LOAD_EXEC_HS_BINARY
   474	                && d[diag::HS_PARAMS..diag::HS_PARAMS + diag::HS_PARAMS_WORDS]
   475	                    .iter()
   476	                    .all(|&w| w == 0);
   477	            let n = ((d[diag::LOAD_EXEC] >> 16) + 1).min(0xffff);
   478	            d[diag::LOAD_EXEC] = n << 16 | (rpc.function & 0xffff);
   479	            if first_hs {
   480	                let p = &elem[PAYLOAD_OFF..];
   481	                for i in 0..diag::HS_PARAMS_WORDS {
   482	                    let o = 4 * i;
   483	                    d[diag::HS_PARAMS + i] = if o + 4 <= plen {
   484	                        u32::from_le_bytes([p[o], p[o + 1], p[o + 2], p[o + 3]])
   485	                    } else {
   486	                        0
   487	                    };
   488	                }
   489	            }
   490	        }
   491	        event::OS_ERROR_LOG => {
   492	            d[diag::OS_ERROR_COUNT] = d[diag::OS_ERROR_COUNT].saturating_add(1);
   493	            if d[diag::OS_ERROR_COUNT] == 1 {
   494	                let p = &elem[PAYLOAD_OFF..];
   495	                let w = |o: usize| {
   496	                    if o + 4 <= plen {
   497	                        u32::from_le_bytes([p[o], p[o + 1], p[o + 2], p[o + 3]])
   498	                    } else {
   499	                        0
   500	                    }
   501	                };
   502	                d[diag::OS_ERROR_EXCEPT] = w(0);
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
   440	[    0.434573] nvidia_rs: loading out-of-tree module taints kernel.
   441	[    0.434580] nvidia_rs: module verification failed: signature and/or required key missing - tainting kernel
    62	
    63	- **The original error code is discarded.** The park path returns a fixed -EIO (Codex round-12 finding L4, still open), and no note carries the `NvStatus` or the failing step.
    64	- **No GSP state is captured on a post-COT failure** that does not go through `Gb20xFspBootstrap::fail`: no MAILBOX0/1, CPUCTL, FMC error scratch, or queue read/write pointers and first message header.
    65	
    66	So the root cause is **not determined**. The attempt did not show any defect in the FSP/COT chain of trust; it localised the failure to the GSP-RM handshake after the COT was accepted.
    67	
    68	## Device state after the attempt
    69	
    70	- Both functions (01:00.0 and 01:00.1) are bound to `vfio-pci` (`driver_override=vfio-pci`), the guest is gone, and the GPU is in D3hot.
    71	- `reset_method` is `flr bus`.
    72	- GSP may have been left running or crashed: HALTED was never seen. The guest's DMA memory went away with the guest, and the host VFIO type1 mappings were torn down when QEMU exited.
    73	- Per the plan, the GPU must not go back to the stock driver before a verified reset.
    74	
    75	## Next step 1: safe return of the GPU (operator, root)
    76	
    77	1. Keep the desktop stopped and nothing on `/dev/nvidia*`.
    78	2. Verified function reset while still on vfio-pci:
    79	
    80	   ```sh
    81	   echo 1 | sudo tee /sys/bus/pci/devices/0000:01:00.0/reset
    82	   ```
    83	
    84	   It uses FLR, then bus reset. Check that it returns without error and that `dmesg` shows no AER or reset failure.
    85	3. Read-only sanity check of the config space:
    86	
    87	   ```sh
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

exec
/bin/bash -lc "grep -RnE 'GetQueueSize|QUEUE_SIZE|queueSize|CrashCatQueue' src/nvidia/src/kernel/gpu/falcon/kernel_crashcat_engine.c src/nvidia/src/kernel/gpu/gsp/arch/*/* src/nvidia/inc/kernel/gpu/falcon | grep -iE 'crashcat|crashreport' | head -40; grep -RInE 'bCrashCatQueue|crashcatEngineAlloc.*Queue|kcrashcatEngineAlloc.*Queue' src/nvidia/src/kernel | head -20; grep -RIn 'RmInitAcpiMethods(' src/nvidia/arch/nvalloc/unix/src | head -8; nl -ba src/nvidia/src/kernel/gpu/gpu.c | sed -n '145,175p'; grep -RInE 'gpuSet.*HostBridge|NO_HOSTBRIDGE_DETECT' src/nvidia/arch src/nvidia/src/kernel | head -20" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:373:    MEMORY_DESCRIPTOR *pCrashCatQueueMemDesc = kcrashcatEngineGetQueueMemDesc(pKernelCrashCatEng);
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:374:    if (pCrashCatQueueMemDesc != NULL)
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:376:        NV_ASSERT_CHECKED(memdescGetAddressSpace(pCrashCatQueueMemDesc) == ADDR_SYSMEM);
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:377:        pWprMeta->sysmemAddrOfCrashReportQueue = memdescGetPhysAddr(pCrashCatQueueMemDesc, AT_GPU, 0);
src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:378:        pWprMeta->sizeOfCrashReportQueue = (NvU32)memdescGetSize(pCrashCatQueueMemDesc);
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:839:    MEMORY_DESCRIPTOR *pCrashCatQueueMemDesc = kcrashcatEngineGetQueueMemDesc(pKernelCrashCatEng);
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:840:    if (pCrashCatQueueMemDesc != NULL)
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:842:        NV_ASSERT_CHECKED(memdescGetAddressSpace(pCrashCatQueueMemDesc) == ADDR_SYSMEM);
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:843:        pWprMeta->sysmemAddrOfCrashReportQueue = memdescGetPhysAddr(pCrashCatQueueMemDesc, AT_GPU, 0);
src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c:844:        pWprMeta->sizeOfCrashReportQueue = (NvU32)memdescGetSize(pCrashCatQueueMemDesc);
src/nvidia/arch/nvalloc/unix/src/osapi.c:5200:void RmInitAcpiMethods(OBJOS *pOS, OBJSYS *pSys, OBJGPU *pGpu)
src/nvidia/arch/nvalloc/unix/src/osinit.c:2147:    RmInitAcpiMethods(pOS, pSys, pGpu);
   145	static void _gpuInitPhysicalRmApi(OBJGPU *pGpu);
   146	static NV_STATUS _gpuAllocateInternalObjects(OBJGPU *pGpu);
   147	static void _gpuFreeInternalObjects(OBJGPU *pGpu);
   148	static NV_STATUS _gpuSetResetRequiredState(OBJGPU *pGpu, NvBool newState);
   149	
   150	typedef struct
   151	{
   152	    NvS32   childOrderIndex;
   153	    NvS32   instanceID;
   154	    NvU32   flags;
   155	    NvBool  bStarted;
   156	} ENGLIST_ITER, *PENGLIST_ITER;
   157	
   158	typedef struct _GPU_REFRESH_RECOVERY_ACTION_PARAMS {
   159	    NvBool bSquashXid;
   160	} GPU_REFRESH_RECOVERY_ACTION_PARAMS;
   161	
   162	static ENGLIST_ITER gpuGetEngineOrderListIter(OBJGPU *pGpu, NvU32 flags);
   163	static NvBool gpuGetNextInEngineOrderList(OBJGPU *pGpu, ENGLIST_ITER *pIt, ENGDESCRIPTOR *pEngDesc);
   164	
   165	static inline void _setPlatformNoHostbridgeDetect(NvBool bValue)
   166	{
   167	    OBJPFM *pPfm = SYS_GET_PFM(SYS_GET_INSTANCE());
   168	    pPfm->setProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT, bValue);
   169	}
   170	
   171	static NV_STATUS       _gpuChildNvocClassInfoGet(OBJGPU *pGpu, NVOC_CLASS_ID classId, const NVOC_CLASS_INFO **ppClassInfo);
   172	
   173	static void _gpuStatePreLoadEngineFailureStore(
   174	    OBJGPU *pGpu, NV_STATUS status, const OBJENGSTATE *pEngstate, NvU64 startTimens, const ENGDESCRIPTOR *pEngDescriptorList, NvU32 curEngDescIdx);
   175	static void _gpuStatePreLoadUnknownFailureStore(
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:282:        !pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:388:    else if (pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1041:    if (!pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
src/nvidia/src/kernel/gpu/gpu.c:168:    pPfm->setProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT, bValue);

exec
/bin/bash -lc "grep -nE 'crashcat|CrashCat|Crashcat' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -65; find src/nvidia/src/kernel -iname '*crashcat*'; grep -nE '_setPlatformNoHostbridgeDetect' src/nvidia/src/kernel/gpu/gpu.c; nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '388,404p'; grep -nE 'gpuSetSysmemAddr|gpuSetDomain|IS_PASSTHRU' src/nvidia/src/kernel/gpu/gpu.c | grep -E '48[0-5]|"'^[0-9]*:'"' | head -16; grep -n 'PCI_POSSIBLE_ERROR\\|newDev' src/nvidia/src/kernel/platform/chipset/chipset.c | head -5" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
100:#include "crashcat/crashcat_report.h"
6650:* @brief Helper function for logging crashcat report to NOCAT
6655:kgspPostCrashcatReportToNocat_IMPL
6659:    CrashCatReport *pReport,
6669:    // Build id string can be used by offline decoder to decode crashcat data/addresses to symbols
6689:    pKernelGsp->nocatData.errorCode |= (crashcatReportRa_HAL(pReport) >> 63) & 1;
6690:    pKernelGsp->nocatData.errorCode |= crashcatReportRa_HAL(pReport) & 0xFFFFFFE;
6691:    pKernelGsp->nocatData.errorCode |= (crashcatReportXcause_HAL(pReport) & 0xF) << 28;
6692:    pKernelGsp->nocatData.errorCode |= (crashcatReportXtval_HAL(pReport) & 0xFFFFFFFF) << 32;
6696:    crashcatReportLogToProtobuf_HAL(pReport, &pKernelGsp->nocatData.nocatBuffer);
src/nvidia/src/kernel/gpu/falcon/arch/turing/kernel_crashcat_engine_tu102.c
src/nvidia/src/kernel/gpu/falcon/kernel_crashcat_engine.c
165:static inline void _setPlatformNoHostbridgeDetect(NvBool bValue)
494:    _setPlatformNoHostbridgeDetect(NV_TRUE);
4354:    _setPlatformNoHostbridgeDetect(bNoHostBridgeDetected);
4848:    _setPlatformNoHostbridgeDetect((handle == NULL) ? NV_FALSE : NV_TRUE);
   388	    else if (pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
   389	    {
   390	        NV_PRINTF(LEVEL_INFO,
   391	                  "Skipping PCI Express host bridge initialization\n");
   392	    }
   393	
   394	    // handles for ports
   395	    if (!objClInitGpuPortData(pGpu, pCl))
   396	    {
   397	        NV_PRINTF(LEVEL_ERROR, "*** Unable to get PCI port handles\n");
   398	        return NV_ERR_OPERATING_SYSTEM;
   399	    }
   400	
   401	    if (!pOS->getProperty(pOS, PDB_PROP_OS_DOES_NOT_ALLOW_DIRECT_PCIE_MAPPINGS))
   402	    {
   403	        objClGpuMapEnhCfgSpace(pGpu, pCl);
   404	        objClGpuMapRootPort(pGpu, pCl);

exec
/bin/bash -lc "grep -RInE 'Crashcat.*Size|CrashCat.*(SIZE|Size)|crashcat.*QUEUE_SIZE|pCrashcatQueueMemDesc|crashcatQueueSize' src/nvidia/src/kernel/gpu src/nvidia/inc/kernel/gpu | head -42; nl -ba src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '1024,1057p;1095,1118p'; grep -nE 'fwHeapParamBaseSize\\s*=' src/nvidia/src/kernel/gpu/gsp/*.c src/nvidia/generated/g_kernel_gsp_nvoc.c | head -14" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_ga102.c:73:        falconConfig.crashcatEngConfig.allocQueueSize = kgspGetCrashcatSysmemBufferSize(pKernelGsp);
src/nvidia/src/kernel/gpu/falcon/kernel_crashcat_engine.c:188:    portStringCat(pKernelCrashCatEng->fmtBuffer, newFmtSize, newline, newlineSize);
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
src/nvidia/generated/g_kernel_gsp_nvoc.c:490:        pThis->fwHeapParamBaseSize = (8 << 20);
src/nvidia/generated/g_kernel_gsp_nvoc.c:495:        pThis->fwHeapParamBaseSize = (14 << 20);
src/nvidia/generated/g_kernel_gsp_nvoc.c:500:        pThis->fwHeapParamBaseSize = 0;

exec
/bin/bash -lc "grep -n -E 'bNoHostBridgeDetected|gpuDetermineVirtualizationSupport|_gpu.*Vt|gpuDetectVtd' src/nvidia/src/kernel/gpu/gpu.c | head -36; grep -n 'objClInitPcieChipset\\|initCoreLogic' src/nvidia/arch/nvalloc/unix/src/osinit.c; grep -n 'GetCrashcatSysmemBufferSize\\|crashcatSysmem' src/nvidia/generated/g_kernel_gsp_nvoc.c | head -20; grep -nEi 'PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT|IS_PASSTHRU' src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | head -35" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
4326:    NvBool bNoHostBridgeDetected = NV_TRUE;
4351:        bNoHostBridgeDetected = NV_FALSE;
4354:    _setPlatformNoHostbridgeDetect(bNoHostBridgeDetected);
181:static NV_STATUS   initCoreLogic(OBJGPU *);
1404:        initCoreLogic(pGpu);
1413:initCoreLogic(
1946:    // kgspGetCrashcatSysmemBufferSize -- halified (2 hals) body
1949:        pThis->__kgspGetCrashcatSysmemBufferSize__ = &kgspGetCrashcatSysmemBufferSize_3eaa85;
1954:        pThis->__kgspGetCrashcatSysmemBufferSize__ = &kgspGetCrashcatSysmemBufferSize_b2b553;
282:        !pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
388:    else if (pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
998:    if (IS_PASSTHRU(pGpu))
1041:    if (!pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
4374:    if (!IS_PASSTHRU(pGpu))
4444:    if (!IS_PASSTHRU(pGpu))

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/gpu/gpu.c | sed -n '4327,4364p;4813,4856p'; grep -n 'objClInitGpuPortData\\|gpuPort.*valid\\|upstreamPort.addr.valid' src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | head -35; grep -nE 'crashcatSysmemBufferSize|GetCrashcatSysmemBufferSize' src/nvidia/generated/g_kernel_gsp_nvoc.{c,h} src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_ga102.c | head -22; nl -ba src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_ga102.c | sed -n '52,83p'; grep -nE 'cs|Chipset' src/nvidia/src/kernel/platform/chipset/chipset.c | head -16" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
  4327	
  4328	    if (pGpu->bIsSOC || pGpu->getProperty(pGpu, PDB_PROP_GPU_TEGRA_SOC_NVDISPLAY))
  4329	    {
  4330	        return NV_OK;
  4331	    }
  4332	
  4333	    // Using Hypervisor native interface to detect
  4334	    if (pHypervisor && (!pHypervisor->bDetected))
  4335	        hypervisorDetection(pHypervisor, pOS);
  4336	
  4337	    gpumgrGetGpuAttachInfo(NULL, &gpuAttachMask);
  4338	    gpuInstance = 0;
  4339	
  4340	    config = GPU_REG_RD32(pGpu, NV_PMC_BOOT_1);
  4341	
  4342	    if (FLD_TEST_DRF(_PMC, _BOOT_1, _VGPU, _VF, config))
  4343	    {
  4344	        NV_ASSERT(pGpu->bIsVirtualWithSriov);
  4345	
  4346	        bIsVirtual = NV_TRUE;
  4347	        pGpu->bPipelinedPteMemEnabled = NV_TRUE;
  4348	    }
  4349	    else
  4350	    {
  4351	        bNoHostBridgeDetected = NV_FALSE;
  4352	    }
  4353	
  4354	    _setPlatformNoHostbridgeDetect(bNoHostBridgeDetected);
  4355	
  4356	    if (!pGpu->bSriovEnabled && !IS_VIRTUAL_WITH_SRIOV(pGpu))
  4357	    {
  4358	        pGpu->bWarBug200577889SriovHeavyEnabled = NV_FALSE;
  4359	    }
  4360	
  4361	    gpuSetupVirtualGuestOwnedHW(pHypervisor, pGpu);
  4362	
  4363	    // Checking if the VM is already vGPU enabled.
  4364	    // NMOS and vGPU cannot be simultaneously enabled on a VM.
  4813	            result = (chipImpl >= halImpl);
  4814	
  4815	            break;
  4816	        }
  4817	    }
  4818	
  4819	    return result;
  4820	}
  4821	
  4822	static void
  4823	gpuSetupVirtualGuestOwnedHW
  4824	(
  4825	    OBJHYPERVISOR *pHypervisor,
  4826	    OBJGPU *pGpu
  4827	)
  4828	{
  4829	    if (RMCFG_FEATURE_PLATFORM_MODS || IS_SIMULATION(pGpu))
  4830	    {
  4831	        // platform lacks method to issue PCI config read cycles (so, not detected).
  4832	        return;
  4833	    }
  4834	
  4835	    NvU32 cfgBaseAddressLow, domain;
  4836	    NvU8 bus = 0, device = 0;
  4837	    void *handle = NULL;
  4838	
  4839	    if ((pHypervisor == NULL) || !pHypervisor->bDetected || !pHypervisor->bIsHVMGuest)
  4840	        return;
  4841	
  4842	    domain = gpuGetDomain(pGpu);
  4843	    bus = gpuGetBus(pGpu);
  4844	    device = gpuGetDevice(pGpu);
  4845	
  4846	    handle = osPciInitHandle(domain, bus, device, 0, NULL, NULL);
  4847	
  4848	    _setPlatformNoHostbridgeDetect((handle == NULL) ? NV_FALSE : NV_TRUE);
  4849	
  4850	    if (handle == NULL)
  4851	    {
  4852	        return;
  4853	    }
  4854	
  4855	    pGpu->hPci = handle;
  4856	
60:static NvBool    objClInitGpuPortData(OBJGPU *, OBJCL *pCl);
105:    if (!objClInitGpuPortData(pGpu, pCl))
395:    if (!objClInitGpuPortData(pGpu, pCl))
1184:objClInitGpuPortData
1201:    if (pGpu->gpuClData.upstreamPort.addr.valid)
1223:        pGpu->gpuClData.upstreamPort.addr.valid  = 0x1;
1248:        pGpu->gpuClData.upstreamPort.addr.valid  = 0x1;
1333:        pGpu->gpuClData.boardUpstreamPort.addr.valid  = pGpu->gpuClData.upstreamPort.addr.valid;
1352:    if (pGpu->gpuClData.rootPort.addr.valid && pGpu->gpuClData.upstreamPort.addr.valid)
1369:        if (pGpu->gpuClData.upstreamPort.addr.valid)
1410:        if (pGpu->gpuClData.upstreamPort.addr.valid)
1890:        !pGpu->gpuClData.upstreamPort.addr.valid)
1929:        !pGpu->gpuClData.upstreamPort.addr.valid)
1975:        !pGpu->gpuClData.upstreamPort.addr.valid)
src/nvidia/generated/g_kernel_gsp_nvoc.c:1946:    // kgspGetCrashcatSysmemBufferSize -- halified (2 hals) body
src/nvidia/generated/g_kernel_gsp_nvoc.c:1949:        pThis->__kgspGetCrashcatSysmemBufferSize__ = &kgspGetCrashcatSysmemBufferSize_3eaa85;
src/nvidia/generated/g_kernel_gsp_nvoc.c:1954:        pThis->__kgspGetCrashcatSysmemBufferSize__ = &kgspGetCrashcatSysmemBufferSize_b2b553;
src/nvidia/generated/g_kernel_gsp_nvoc.h:494:    NvU64 (*__kgspGetCrashcatSysmemBufferSize__)(struct KernelGsp * /*this*/);  // halified (2 hals) body
src/nvidia/generated/g_kernel_gsp_nvoc.h:1078:#define kgspGetCrashcatSysmemBufferSize_FNPTR(pKernelGsp) pKernelGsp->__kgspGetCrashcatSysmemBufferSize__
src/nvidia/generated/g_kernel_gsp_nvoc.h:1079:#define kgspGetCrashcatSysmemBufferSize(pKernelGsp) kgspGetCrashcatSysmemBufferSize_DISPATCH(pKernelGsp)
src/nvidia/generated/g_kernel_gsp_nvoc.h:1080:#define kgspGetCrashcatSysmemBufferSize_HAL(pKernelGsp) kgspGetCrashcatSysmemBufferSize_DISPATCH(pKernelGsp)
src/nvidia/generated/g_kernel_gsp_nvoc.h:1426:static inline NvU64 kgspGetCrashcatSysmemBufferSize_DISPATCH(struct KernelGsp *pKernelGsp) {
src/nvidia/generated/g_kernel_gsp_nvoc.h:1427:    return pKernelGsp->__kgspGetCrashcatSysmemBufferSize__(pKernelGsp);
src/nvidia/generated/g_kernel_gsp_nvoc.h:2177:static inline NvU64 kgspGetCrashcatSysmemBufferSize_3eaa85(struct KernelGsp *pKernelGsp){
src/nvidia/generated/g_kernel_gsp_nvoc.h:2181:static inline NvU64 kgspGetCrashcatSysmemBufferSize_b2b553(struct KernelGsp *pKernelGsp){
src/nvidia/src/kernel/gpu/gsp/arch/ampere/kernel_gsp_ga102.c:73:        falconConfig.crashcatEngConfig.allocQueueSize = kgspGetCrashcatSysmemBufferSize(pKernelGsp);
    52	
    53	    falconConfig.registerBase       = DRF_BASE(NV_PGSP);
    54	    falconConfig.riscvRegisterBase  = NV_FALCON2_GSP_BASE;
    55	    falconConfig.fbifBase           = NV_PGSP_FBIF_BASE;
    56	    falconConfig.bBootFromHs        = NV_TRUE;
    57	    falconConfig.pmcEnableMask      = 0;
    58	    falconConfig.bIsPmcDeviceEngine = NV_FALSE;
    59	    falconConfig.physEngDesc        = ENG_GSP;
    60	
    61	    ConfidentialCompute *pCC = GPU_GET_CONF_COMPUTE(pGpu);
    62	
    63	    //
    64	    // No CrashCat queue when CC is enabled, as it's not encrypted.
    65	    // Don't bother enabling the host-side decoding either.
    66	    //
    67	    if (pCC == NULL || !pCC->getProperty(pCC, PDB_PROP_CONFCOMPUTE_CC_FEATURE_ENABLED))
    68	    {
    69	        // Enable CrashCat monitoring
    70	        falconConfig.crashcatEngConfig.bEnable = NV_TRUE;
    71	        falconConfig.crashcatEngConfig.pName = MAKE_NV_PRINTF_STR("GSP");
    72	        falconConfig.crashcatEngConfig.errorId = GSP_ERROR;
    73	        falconConfig.crashcatEngConfig.allocQueueSize = kgspGetCrashcatSysmemBufferSize(pKernelGsp);
    74	    }
    75	
    76	    kflcnConfigureEngine(pGpu, staticCast(pKernelGsp, KernelFalcon), &falconConfig);
    77	}
    78	
    79	void
    80	kgspGetGspRmBootUcodeStorage_GA102
    81	(
    82	    OBJGPU *pGpu,
    83	    KernelGsp *pKernelGsp,
42:// local static funcs
55:    // Chipset setup function can override this.
146:        // we're checking all the device/funcs for the first 10 buses!
253:clFindFHBAndGetChipsetInfoIndex_IMPL
256:    NvU16 *pChipsetInfoIndex
313:            if  (pChipsetInfoIndex != NULL)
315:                *pChipsetInfoIndex = (NvU16) i;
384:    if ((!matchFound) && (pChipsetInfoIndex != NULL))
388:        *pChipsetInfoIndex = (NvU16) i;
781:    pGSI->Chipset = pCl->Chipset;

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '78,141p'; nl -ba src/nvidia/arch/nvalloc/unix/src/osinit.c | sed -n '1380,1454p'; grep -RInE 'GetCrashcatSysmemBufferSize_3eaa85|NV_CRASHCAT.*QUEUE' src/nvidia/generated/g_kernel_gsp_nvoc.h | tail -5; grep -n 'pKernelGsp->bCrashcat\\|queueElementSizeMax -' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -15" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
    78	static void      _objClGetUpstreamAtomicRoutingCap(void  *, NvU32, NvBool *);
    79	static void      _objClGetDownstreamAtomicRoutingCap(void  *, NvU32, NvBool *);
    80	static void      _objClIsPciePowerControlPresent(OBJGPU *, KernelBif *);
    81	
    82	extern void _Set_ASPM_L0S_L1(OBJCL *, NvBool, NvBool);
    83	
    84	static NV_STATUS addHwbcToList(OBJGPU *, OBJHWBC *);
    85	
    86	#define INTEL_HASWELL_POWER_CONTROL_UNIT_DEVICE_ID 0x2FC0
    87	#define HASWELL_CPU_CAPID4_OFFSET 0x94
    88	#define INTEL_C0_OR_C1_CPUID 0x306f2
    89	
    90	#define NV_ACPI_TABLE_SIGNATURE_GFCM NvU32_BUILD('G','F','C','M')
    91	#define NV_ACPI_TABLE_SIGNATURE_TDSR NvU32_BUILD('T','D','S','R')
    92	#define NV_ACPI_TABLE_SIGNATURE_TDSX NvU32_BUILD('T','D','S','X')
    93	
    94	NV_STATUS
    95	clInitDeviceInfo_IMPL(OBJCL *pCl, OBJGPU *pGpu)
    96	{
    97	    NvU32 gpuId;
    98	
    99	    // Find our NV device on the PCI bus and save it's pci bus/device address.
   100	    gpuId = clInitMappingPciBusDevice(pGpu, pCl);
   101	    if (gpuId == NV0000_CTRL_GPU_INVALID_ID)
   102	        return NV_ERR_INVALID_DEVICE;
   103	
   104	    // Now find our ports
   105	    if (!objClInitGpuPortData(pGpu, pCl))
   106	        return NV_ERR_OPERATING_SYSTEM;
   107	
   108	    return NV_OK;
   109	}
   110	
   111	static void
   112	_objClPostSetupFuncRegkeyOverrides(OBJGPU *pGpu, OBJCL *pCl)
   113	{
   114	    NvU32 data;
   115	
   116	    if (osReadRegistryDword(pGpu, NV_REG_STR_CL_ASLM_CFG, &data) == NV_OK)
   117	    {
   118	        switch(DRF_VAL(_REG_STR, _CL_ASLM_CFG, _NV_LINK_UPGRADE, data))
   119	        {
   120	            case NV_REG_STR_CL_ASLM_CFG_NV_LINK_UPGRADE_YES:
   121	                pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_NV_LINK_UPGRADE, NV_TRUE);
   122	                break;
   123	            case NV_REG_STR_CL_ASLM_CFG_NV_LINK_UPGRADE_NO:
   124	                pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_NV_LINK_UPGRADE, NV_FALSE);
   125	                break;
   126	            default:
   127	                break;
   128	        }
   129	
   130	        switch(DRF_VAL(_REG_STR, _CL_ASLM_CFG, _HOT_RESET, data))
   131	        {
   132	            case NV_REG_STR_CL_ASLM_CFG_HOT_RESET_YES:
   133	                pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_HOT_RESET, NV_TRUE);
   134	                break;
   135	            case NV_REG_STR_CL_ASLM_CFG_HOT_RESET_NO:
   136	                pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_HOT_RESET, NV_FALSE);
   137	                break;
   138	            default:
   139	                break;
   140	        }
   141	
  1380	
  1381	    return;
  1382	}
  1383	
  1384	NV_STATUS osInitMapping(
  1385	    OBJGPU *pGpu
  1386	)
  1387	{
  1388	    OBJSYS     *pSys = SYS_GET_INSTANCE();
  1389	    OBJCL      *pCl = SYS_GET_CL(pSys);
  1390	    nv_state_t *nv = NV_GET_NV_STATE(pGpu);
  1391	    nv_priv_t  *nvp = NV_GET_NV_PRIV(nv);
  1392	
  1393	    NV_PRINTF(LEVEL_INFO, "osInitMapping:\n");
  1394	
  1395	    // Some PCI BIOSs leave the ROM mapped.  This causes problems if it overlays system RAM.  Just disable it.
  1396	    GPU_BUS_CFG_WR32(pGpu, NV_CONFIG_PCI_NV_12, 0);
  1397	
  1398	    // make sure our PCI latency timer is sufficient (max it out)
  1399	    GPU_BUS_CFG_WR32(pGpu, NV_CONFIG_PCI_NV_3,
  1400	        DRF_DEF(_CONFIG, _PCI_NV_3, _LATENCY_TIMER, _248_CLOCKS));
  1401	
  1402	    if (pCl != NULL)
  1403	    {
  1404	        initCoreLogic(pGpu);
  1405	    }
  1406	    nvp->flags |= NV_INIT_FLAG_CORE_LOGIC;
  1407	
  1408	    return NV_OK;
  1409	
  1410	} // end of osInitMapping()
  1411	
  1412	static NV_STATUS
  1413	initCoreLogic(
  1414	    OBJGPU *pGpu
  1415	)
  1416	{
  1417	    OBJSYS *pSys = SYS_GET_INSTANCE();
  1418	    OBJCL *pCl = SYS_GET_CL(pSys);
  1419	
  1420	#if defined(NVCPU_X86_64)
  1421	    if (!os_pat_supported())
  1422	        pSys->setProperty(pSys, PDB_PROP_SYS_PAT_UNSUPPORTED, NV_TRUE);
  1423	#endif
  1424	
  1425	    return clInit(pGpu, pCl);
  1426	}
  1427	
  1428	static NV_STATUS
  1429	teardownCoreLogic(
  1430	    OBJOS  *pOS,
  1431	    OBJGPU *pGpu
  1432	)
  1433	{
  1434	    OBJSYS *pSys = SYS_GET_INSTANCE();
  1435	    OBJCL *pCl = SYS_GET_CL(pSys);
  1436	
  1437	    return clTeardown(pGpu, pCl);
  1438	}
  1439	
  1440	static void RmTeardownDpauxRegisters(
  1441	    nv_state_t *nv
  1442	)
  1443	{
  1444	}
  1445	
  1446	static void RmTeardownHdacodecRegisters(
  1447	    nv_state_t *nv
  1448	)
  1449	{
  1450	}
  1451	
  1452	static void RmTeardownMipiCalRegisters(
  1453	    nv_state_t *nv
  1454	)
2177:static inline NvU64 kgspGetCrashcatSysmemBufferSize_3eaa85(struct KernelGsp *pKernelGsp){

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '955,1080p'; nl -ba src/nvidia/src/kernel/platform/chipset/chipset.c | sed -n '48,91p'; nl -ba src/nvidia/generated/g_kernel_gsp_nvoc.{c,h} | head -1; sed -n '1946,1956p' src/nvidia/generated/g_kernel_gsp_nvoc.c; sed -n '2177,2184p' src/nvidia/generated/g_kernel_gsp_nvoc.h; grep -RInE 'bIsHVMGuest\\s*=|OS_HYPERVISOR_KVM' src/nvidia/src/kernel/virtualization src/nvidia/src/kernel/virtualization* src/nvidia/src/kernel/platform/hypervisor* kernel-open/nvidia/os* 2>/dev/null | head -27" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   955	}
   956	
   957	
   958	//
   959	// Determine if any updates are needed to the PCI Express
   960	//
   961	void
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
   976	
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
    48	    // Used to track when the link has gone into Recovery, which can cause CEs.
    49	    pCl->EnteredRecoverySinceErrorsLastChecked = NV_FALSE;
    50	
    51	    pCl->pPcieConfigSpaceBase = NULL;
    52	
    53	    //
    54	    // We set this property by default.
    55	    // Chipset setup function can override this.
    56	    // Right now only Tegra chipsets overide this setting.
    57	    //
    58	    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_TRUE);
    59	
    60	    return NV_OK;
    61	}
    62	
    63	
    64	void
    65	clInitPropertiesFromRegistry_IMPL(OBJGPU *pGpu, OBJCL *pCl)
    66	{
    67	    NvU32  data32;
    68	
    69	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_DISABLE_BR03_FLOW_CONTROL, &data32) == NV_OK
    70	            && data32)
    71	    {
    72	        pCl->setProperty(pCl, PDB_PROP_CL_DISABLE_BR03_FLOW_CONTROL, NV_TRUE);
    73	    }
    74	
    75	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_FORCE_ENABLE_GEN2, &data32) == NV_OK)
    76	    {
    77	        if (NV_REG_STR_RM_FORCE_ENABLE_GEN2_YES == data32)
    78	        {
    79	            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_FORCE_GEN2_ENABLE, NV_TRUE);
    80	        }
    81	    }
    82	
    83	    if ((osReadRegistryDword(pGpu, NV_REG_STR_RM_FORCE_DISABLE_IOMAP_WC, &data32) == NV_OK)
    84	            && (data32 == NV_REG_STR_RM_FORCE_DISABLE_IOMAP_WC_YES))
    85	    {
    86	        pCl->setProperty(pCl, PDB_PROP_CL_DISABLE_IOMAP_WC, NV_TRUE);
    87	    }
    88	
    89	    osQADbgRegistryInit();
    90	}
    91	
     1	#define NVOC_KERNEL_GSP_H_PRIVATE_ACCESS_ALLOWED
nl: could not write output: Broken pipe
    // kgspGetCrashcatSysmemBufferSize -- halified (2 hals) body
    if (( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003f8UL) )) /* ChipHal: GB202 | GB203 | GB205 | GB206 | GB207 | GB20B | GB20C */ 
    {
        pThis->__kgspGetCrashcatSysmemBufferSize__ = &kgspGetCrashcatSysmemBufferSize_3eaa85;
    }
    // default
    else
    {
        pThis->__kgspGetCrashcatSysmemBufferSize__ = &kgspGetCrashcatSysmemBufferSize_b2b553;
    }

static inline NvU64 kgspGetCrashcatSysmemBufferSize_3eaa85(struct KernelGsp *pKernelGsp){
    return 4096;
}

static inline NvU64 kgspGetCrashcatSysmemBufferSize_b2b553(struct KernelGsp *pKernelGsp){
    return 0;
}

src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:45:    _hypervisorOps[OS_HYPERVISOR_KVM]    = kvmHypervisorOps;
src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:253:        pHypervisor->type = OS_HYPERVISOR_KVM;
src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:45:    _hypervisorOps[OS_HYPERVISOR_KVM]    = kvmHypervisorOps;
src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:253:        pHypervisor->type = OS_HYPERVISOR_KVM;

web search: 
web search: QEMU vfio pci.c vfio_setup_pcie_cap root bus hide PCIe capability PCI_EXP_TYPE_ENDPOINT pcie root bus site:gitlab.com/qemu-project/qemu
exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot_gb20x.rs | sed -n '210,277p'; nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | grep -E 'rpcs.system_info|rpcs.registry|confirm_running' | head -18; grep -n 'GSP_FW_HEAP_PARAM_CLIENT_ALLOC_SIZE\\|SIZE_PER_GB' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/inc/kernel/gpu/gsp/gsp_fw_heap.h; echo "'$((0x457f7f0))' in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
    13	//! 5. [`R595Bootstrap::confirm_running`]: `FALCON_OS` / lockdown release, RISC-V active;
   940	    fn confirm_running(&mut self, host: &mut H) -> Result<(), NvStatus>;
  1008	        init_rpcs.system_info,
  1022	        init_rpcs.registry,
  1027	    bootstrap.confirm_running(host)?;
50:#define GSP_FW_HEAP_PARAM_SIZE_PER_GB                    (96 << 10)   // All architectures
70:#define GSP_FW_HEAP_PARAM_CLIENT_ALLOC_SIZE      ((48 << 10) * 2048)   // Support 2048 channels
72873968

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '1057,1099p'; grep -n 'objClInitGpuPortData' src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | tail -4; grep -n 'Chipset\\s*=\\|PDB_PROP_CL_IS_CHIPSET_IO_COHERENT' src/nvidia/generated/g_chipset_nvoc.c | head -10; grep -RInE 'bIsHVMGuest' src/nvidia/src/kernel/virtualization/hypervisor | head -24; grep -nE 'queueElementSizeMax.*queueElementHdrSize|maxRpcSize\\s*=' src/nvidia/src/kernel/{gpu/gsp/kernel_gsp.c,vgpu/rpc.c,gpu/gsp/message_queue_cpu.c} | head -16; grep -nE 'osGetMaxUserVa|os_get_max_user_va' kernel-open/nvidia/os-interface.c src/nvidia/arch/nvalloc/unix/src/os.c | head -15" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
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
60:static NvBool    objClInitGpuPortData(OBJGPU *, OBJCL *pCl);
105:    if (!objClInitGpuPortData(pGpu, pCl))
395:    if (!objClInitGpuPortData(pGpu, pCl))
1184:objClInitGpuPortData
src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:96:    if ((rmStatus = _hypervisorOps[pHypervisor->type].hypervisorPostDetection(pOS, &pHypervisor->bIsHVMGuest)) != NV_OK)
src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:99:    if (pHypervisor->type == OS_HYPERVISOR_HYPERV && !pHypervisor->bIsHVMGuest)
src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:119:    if (pHypervisor->bIsHVMGuest)
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:3020:    pRpc->maxRpcSize = gspMsgQueueGetMaxRpcSize(pRpc->pMessageQueueInfo->queueElementSizeMax,
src/nvidia/src/kernel/vgpu/rpc.c:1002:    pRpc->maxRpcSize = RM_PAGE_SIZE;
kernel-open/nvidia/os-interface.c:1132:NvU64 NV_API_CALL os_get_max_user_va(void)
src/nvidia/arch/nvalloc/unix/src/os.c:758:NvU64 osGetMaxUserVa(void)
src/nvidia/arch/nvalloc/unix/src/os.c:760:    return os_get_max_user_va();

exec
/bin/bash -lc "nl -ba reports/blackwell-gb202-r595-attempt-2-analysis.md | sed -n '50,95p'; nl -ba reports/blackwell-gb202-oracle-patch.diff | tail -38; grep -nE 'r595_m.*|kpmu' src/nvidia/src/gpu/gsp_boot_r595.rs | head -5" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    50	
    51	## GPU state and safe return
    52	
    53	GSP-RM is still running (`CPUCTL` active) and was not unloaded, so the buffers were parked as
    54	designed. The guest is gone. Keep the group on vfio-pci until the function-level reset has been
    55	verified. The operator procedure in `reports/blackwell-gb202-r595-attempt-1-analysis.md` applies
    56	unchanged:
    57	1. Reset 01:00.0 through sysfs while it is on vfio-pci, and check with lspci.
    58	2. Unbind both functions and clear `driver_override`.
    59	3. Bind 01:00.0 to `nvidia` and 01:00.1 to `snd_hda_intel`, then check `nvidia-smi`.
    60	4. If that fails, the operator reboots.
    61	
    62	## Next step: an oracle run with the stock driver (needs separate approval)
    63	
    64	The stock driver cannot decode GSP-RM's log on Linux: `pLogElf` is NULL and the format strings
    65	are not in `.fwimage`. So the decisive next step is to run **stock** 595.99.02 in the **same**
    66	VFIO guest and capture the exact inputs it gives GSP-RM. This is prepared offline:
    67	
    68	- `target/ext/ogkm-oracle`: a copy of the stock open source. Only one thing is added: an
    69	  `NVORACLE` hex dump of the first six command-queue elements as sent
    70	  (`message_queue_cpu.c`) and of `GspFwWprMeta` (`kernel_gsp.c`). The build gives
    71	  `nvidia.ko`, 595.99.02, the same vermagic as the guest kernel, no dependencies.
    72	- `tools/blackwell/build_gb202_oracle_initramfs.sh` → `target/vm-gb202-oracle/initramfs.cpio.gz`.
    73	  The guest loads `nvidia.ko` and opens `/dev/nvidia0` once (stock `RmInitAdapter`: FSP/COT,
    74	  GSP-RM, INIT_DONE). It then closes the device, which makes stock unload GSP-RM. Finally it
    75	  prints the dumps and `GB202_ORACLE_OPEN_OK` or `_FAIL`, and powers off.
    76	- `tools/blackwell/oracle_diff.py <log>` diffs the stock `GspSystemInfo`, registry and WPR meta
    77	  against ours, and flags every field that stock sets and we leave at 0.
    78	
    79	The run answers two questions at once:
    80	- **Stock fails the same way:** the guest topology is the problem. The GPU sits on the q35 root
    81	  bus without a PCIe root port, so the next attempt should put it behind
    82	  `-device pcie-root-port`.
    83	- **Stock succeeds:** the diff names the inputs to fix.
    84	
    85	It is lower risk than our attempts, because stock tears GSP-RM down cleanly on close.
    86	
    87	Operator procedure: steps 0–1 are the same as `vfio_gb202_plan.py`. Start from a GPU reset and
    88	the group bound to vfio-pci. Then:
    89	
    90	    timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 \
    91	      -global q35-pcihost.pci-hole64-size=512G \
    92	      -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 \
    93	      -kernel target/vm/vmlinuz -initrd target/vm-gb202-oracle/initramfs.cpio.gz \
    94	      -append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio \
    95	      > reports/blackwell-gb202-oracle-serial.log 2>&1; echo $? > target/vm-gb202-oracle/qemu.rc
    27	         // If the new FB layout requires a scrubber ucode to scrub additional space, prepare it now
    28	         NV_CHECK_OK_OR_RETURN(LEVEL_ERROR, _kgspPrepareScrubberImageIfNeeded(pGpu, pKernelGsp));
    29	diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c
    30	--- /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c	2026-12-02 10:56:46.108273755 +0900
    31	+++ src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c	2026-12-04 12:24:05.067061368 +0900
    32	@@ -530,6 +530,32 @@
    33	         *pData = 0xFFFFFFFF;
    34	     }
    35	 
    36	+    // NVORACLE: dump the first command-queue messages (init RPCs) as sent, for a byte
    37	+    // diff against nvidia-driver-rs. Diagnostic build only.
    38	+    {
    39	+        static NvU32 nvOracleSent = 0;
    40	+        if (nvOracleSent < 6)
    41	+        {
    42	+            NvU32 off, j;
    43	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE tx %u len %u fn 0x%x\n", nvOracleSent, msgLen,
    44	+                      pCQE->rpc.function);
    45	+            for (off = 0; off < msgLen; off += 32)
    46	+            {
    47	+                char line[32 * 2 + 1];
    48	+                for (j = 0; j < 32; j++)
    49	+                {
    50	+                    static const char hx[] = "0123456789abcdef";
    51	+                    NvU8 b = (off + j < msgLen) ? pSrc[off + j] : 0;
    52	+                    line[2 * j] = hx[b >> 4];
    53	+                    line[2 * j + 1] = hx[b & 15];
    54	+                }
    55	+                line[64] = 0;
    56	+                NV_PRINTF(LEVEL_ERROR, "NVORACLE %u %05x %s\n", nvOracleSent, off, line);
    57	+            }
    58	+            nvOracleSent++;
    59	+        }
    60	+    }
    61	+
    62	     for (i = 0; i < pCQE->elemCount; i++)
    63	     {
    64	         NvU32 timeoutFlags = 0;

exec
/bin/bash -lc "ls -l target/vm-gb202*/firmware.sha256; sed -n '20,27p' src/nvidia/src/gpu/gsp_boot_r595.rs; grep -n 'VM\\|bare\\|PCIe' reports/blackwell-gb202-r595-attempt-1-analysis.md | head -10; head -22 reports/blackwell-gb202-r595-attempt-serial.log" in /mnt/6tb/nvdriver
 succeeded in 0ms:
-rw-rw-r-- 1 darask darask 65 Dec  4 11:54 target/vm-gb202/firmware.sha256
//! kernel has neither Booter Load nor the FSP path yet, and no real `GspSystemInfo` /
//! registry payloads, so it refuses the R595 boot before allocating anything
//! (`kernel/gsp_bringup.rs::r595_bootstrap_available`). Tests drive this module against
//! a simulated GSP-RM.

use super::gsp_boot::GspFirmwareChipFamily;
use super::gsp_boot_args::{write_init_args, LibosVersion, LIBOS_INIT_ARGS_BYTES, MAX_LOG_REGIONS};
use super::gsp_msgq::{GspRpcQueue, QueueMem, ELEMENT_BUF_BYTES, RX_HISTORY};
[    0.000000] Linux version 7.0.0-44-generic (buildd@lcy02-amd64-068) (x86_64-linux-gnu-gcc (Ubuntu 15.2.0-16ubuntu1) 15.2.0, GNU ld (GNU Binutils for Ubuntu) 2.46) #44-Ubuntu SMP PREEMPT_DYNAMIC Fri Nov  6 02:38:04 UTC 2026 (Ubuntu 7.0.0-44.44-generic 7.0.14)
[    0.000000] Command line: console=ttyS0 panic=-1
[    0.000000] KERNEL supported cpus:
[    0.000000]   Intel GenuineIntel
[    0.000000]   AMD AuthenticAMD
[    0.000000]   Hygon HygonGenuine
[    0.000000]   Centaur CentaurHauls
[    0.000000]   zhaoxin   Shanghai  
[    0.000000] BIOS-provided physical RAM map:
[    0.000000] BIOS-e820: [mem 0x0000000000000000-0x000000000009fbff]  System RAM
[    0.000000] BIOS-e820: [mem 0x000000000009fc00-0x000000000009ffff]  device reserved
[    0.000000] BIOS-e820: [gap 0x00000000000a0000-0x00000000000effff]
[    0.000000] BIOS-e820: [mem 0x00000000000f0000-0x00000000000fffff]  device reserved
[    0.000000] BIOS-e820: [mem 0x0000000000100000-0x000000007ffdefff]  System RAM
[    0.000000] BIOS-e820: [mem 0x000000007ffdf000-0x000000007fffffff]  device reserved
[    0.000000] BIOS-e820: [gap 0x0000000080000000-0x00000000afffffff]
[    0.000000] BIOS-e820: [mem 0x00000000b0000000-0x00000000bfffffff]  device reserved
[    0.000000] BIOS-e820: [gap 0x00000000c0000000-0x00000000fed1bfff]
[    0.000000] BIOS-e820: [mem 0x00000000fed1c000-0x00000000fed1ffff]  device reserved
[    0.000000] BIOS-e820: [gap 0x00000000fed20000-0x00000000feffbfff]
[    0.000000] BIOS-e820: [mem 0x00000000feffc000-0x00000000feffffff]  device reserved
[    0.000000] BIOS-e820: [gap 0x00000000ff000000-0x00000000fffbffff]

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '1254,1315p'; grep -RInE 'RmDeterminePrimaryDevice\\(|RmSetConsolePreservationParams\\(' src/nvidia/arch/nvalloc/unix/src | head -14; grep -n 'HVMGuest\\|bIsHvm' src/nvidia/src/kernel/virtualization/hypervisor/kvm/*; grep -n 'NV_EP_PCFG_GPU_LINK_CAPABILITIES\\|BUS_OPTIONS_LINK_CAPABILITIES' src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c | head -6; grep -RInE 'GetPciConfigSpacePriMirror_GB202|gpuBusCfgRd.*_GB202' src/nvidia/src | head -16" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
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
  1266	        pGpu->gpuClData.rootPort.DeviceID    = deviceID;
  1267	        pGpu->gpuClData.rootPort.VendorID    = vendorID;
  1268	
  1269	        objClSetPortCapsOffsets(pCl, &pGpu->gpuClData.rootPort);
  1270	    }
  1271	    else
  1272	    {
  1273	        // This is a valid topology if a PCIe-to-PCI bridge chip is being used.
  1274	        pGpu->gpuClData.rootPort.DeviceID  = PCI_INVALID_DEVICEID;
  1275	        pGpu->gpuClData.rootPort.VendorID  = PCI_INVALID_VENDORID;
  1276	    }
  1277	
  1278	    // Assuming that both BR03 and BR04 can exist on the same system
  1279	    pGpu->setProperty(pGpu, PDB_PROP_GPU_IS_BR03_PRESENT, objClBR03Exists(pGpu, pCl));
  1280	    pGpu->setProperty(pGpu, PDB_PROP_GPU_IS_BR04_PRESENT, objClBR04Exists(pGpu, pCl));
  1281	
  1282	    // board downstream port
  1283	    domain = gpuGetDomain(pGpu);
  1284	    handle = clFindBrdgUpstreamPort(pGpu, pCl, NV_FALSE, &bus, &device, &func, &vendorID, &deviceID, NULL);
  1285	    if (handle)
  1286	    {
  1287	        pGpu->gpuClData.boardDownstreamPort.addr.domain = domain;
  1288	        pGpu->gpuClData.boardDownstreamPort.addr.bus    = bus;
  1289	        pGpu->gpuClData.boardDownstreamPort.addr.device = device;
  1290	        pGpu->gpuClData.boardDownstreamPort.addr.func   = func;
  1291	        pGpu->gpuClData.boardDownstreamPort.addr.valid  = 0x1;
  1292	        pGpu->gpuClData.boardDownstreamPort.addr.handle = handle;
  1293	        pGpu->gpuClData.boardDownstreamPort.DeviceID    = deviceID;
  1294	        pGpu->gpuClData.boardDownstreamPort.VendorID    = vendorID;
  1295	
  1296	        objClSetPortCapsOffsets(pCl, &pGpu->gpuClData.boardDownstreamPort);
  1297	    }
  1298	    else if ( pGpu->getProperty(pGpu, PDB_PROP_GPU_IS_BR03_PRESENT) ||
  1299	              pGpu->getProperty(pGpu, PDB_PROP_GPU_IS_BR04_PRESENT) ) // Error
  1300	    {
  1301	        pGpu->gpuClData.boardDownstreamPort.DeviceID  = PCI_INVALID_DEVICEID;
  1302	        pGpu->gpuClData.boardDownstreamPort.VendorID  = PCI_INVALID_VENDORID;
  1303	        DBG_BREAKPOINT();
  1304	        return NV_FALSE;
  1305	    }
  1306	    // else: boardDownstreamPort data is not initialized, as it would
  1307	    // represent the GPU.  We do not access the PCIE config space of the GPU.
  1308	
  1309	    // board upstream port
  1310	    domain = gpuGetDomain(pGpu);
  1311	    handle = clFindBrdgUpstreamPort(pGpu, pCl, NV_TRUE, &bus, &device, &func, &vendorID, &deviceID, NULL);
  1312	    if (handle)
  1313	    {
  1314	        pGpu->gpuClData.boardUpstreamPort.addr.domain = domain;
  1315	        pGpu->gpuClData.boardUpstreamPort.addr.bus    = bus;
src/nvidia/arch/nvalloc/unix/src/osinit.c:1090:RmDeterminePrimaryDevice(OBJGPU *pGpu)
src/nvidia/arch/nvalloc/unix/src/osinit.c:1137:RmSetConsolePreservationParams(OBJGPU *pGpu)
src/nvidia/arch/nvalloc/unix/src/osinit.c:2143:    RmDeterminePrimaryDevice(pGpu);
src/nvidia/arch/nvalloc/unix/src/osinit.c:2145:    RmSetConsolePreservationParams(pGpu);
720:        case BUS_OPTIONS_LINK_CAPABILITIES:
721:            *pAddrReg = NV_EP_PCFG_GPU_LINK_CAPABILITIES;

exec
/bin/bash -lc "grep -nE 'FSP_FRTS|FRTS_BYTES|PMU_RESERVED_SELF_INIT|app_version|regkeys:' src/nvidia/kernel/gsp_bringup.rs src/nvidia/src/gpu/gsp_boot_gb20x.rs | head -28; ls -l reports/blackwell-gb202-oracle-serial.log 2>/dev/null || true; find /home/darask/src -maxdepth 1 -iname '*qemu*'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/gsp_bringup.rs:2519:        regkeys: 0,
src/nvidia/kernel/gsp_bringup.rs:2766:            app_version: 0,
src/nvidia/src/gpu/gsp_boot_gb20x.rs:17:    COT_PAYLOAD_BYTES, FRTS_BYTES, FSP_PACKET_BYTES, NVDM_TYPE_COT,
src/nvidia/src/gpu/gsp_boot_gb20x.rs:45:    pub app_version: u32,
src/nvidia/src/gpu/gsp_boot_gb20x.rs:210:            frts_vidmem_size: FRTS_BYTES as u32,
src/nvidia/src/gpu/gsp_boot_gb20x.rs:262:        h.write32(NV_PGSP_FALCON_OS, inp.app_version)?;

exec
/bin/bash -lc "ls src/nvidia/src/gpu/ucode/*gb202*desc*; grep -nE 'appVersion|app_version' tools/extract_bindata_595.py src/nvidia/kernel/gsp_bringup.rs | head -20; grep -nEi 'verdict|stock|qemu' reports/blackwell-gb202-r595-attempt-2-analysis.md | tail -12" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod_desc.bin
src/nvidia/kernel/gsp_bringup.rs:2765:            // `RM_RISCV_UCODE_DESC.appVersion` of the GB202 GspRmBoot image (desc word 7).
src/nvidia/kernel/gsp_bringup.rs:2766:            app_version: 0,
64:The stock driver cannot decode GSP-RM's log on Linux: `pLogElf` is NULL and the format strings
65:are not in `.fwimage`. So the decisive next step is to run **stock** 595.99.02 in the **same**
68:- `target/ext/ogkm-oracle`: a copy of the stock open source. Only one thing is added: an
73:  The guest loads `nvidia.ko` and opens `/dev/nvidia0` once (stock `RmInitAdapter`: FSP/COT,
74:  GSP-RM, INIT_DONE). It then closes the device, which makes stock unload GSP-RM. Finally it
76:- `tools/blackwell/oracle_diff.py <log>` diffs the stock `GspSystemInfo`, registry and WPR meta
77:  against ours, and flags every field that stock sets and we leave at 0.
80:- **Stock fails the same way:** the guest topology is the problem. The GPU sits on the q35 root
83:- **Stock succeeds:** the diff names the inputs to fix.
85:It is lower risk than our attempts, because stock tears GSP-RM down cleanly on close.
90:    timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 \
95:      > reports/blackwell-gb202-oracle-serial.log 2>&1; echo $? > target/vm-gb202-oracle/qemu.rc

exec
/bin/bash -lc "grep -RInE 'knvlinkGetGSPProxyRegkeys_IMPL|gspProxyRegkeys\\s*[|=]|bGspRm' src/nvidia/src/kernel/gpu/{nvlink,conf_compute} | head -36; grep -nE 'setup|escape' src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | grep -i 'intr\\|fmc' | head -8; nl -ba kernel-open/nvidia/nv.c | sed -n '1470,1536p'; nl -ba src/nvidia/arch/nvalloc/unix/src/osinit.c | sed -n '1146,1159p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/src/kernel/gpu/nvlink/kernel_nvlinkoverrides.c:313:                pKernelNvlink->gspProxyRegkeys = DRF_DEF(GSP, _PROXY_REG, _NVLINK_ENCRYPTION, _ENABLE);
src/nvidia/src/kernel/gpu/nvlink/kernel_nvlinkoverrides.c:329:                        pKernelNvlink->gspProxyRegkeys = DRF_DEF(GSP, _PROXY_REG, _NVLINK_ENCRYPTION, _ENABLE);
src/nvidia/src/kernel/gpu/nvlink/kernel_nvlinkoverrides.c:337:                    pKernelNvlink->gspProxyRegkeys = DRF_DEF(GSP, _PROXY_REG, _NVLINK_ENCRYPTION, _ENABLE);
src/nvidia/src/kernel/gpu/nvlink/kernel_nvlinkoverrides.c:373:                    pKernelNvlink->gspProxyRegkeys = DRF_DEF(GSP, _PROXY_REG, _NVLINK_ENCRYPTION, _ENABLE);
src/nvidia/src/kernel/gpu/conf_compute/conf_compute.c:88:    pConfCompute->gspProxyRegkeys = 0;
src/nvidia/src/kernel/gpu/conf_compute/conf_compute.c:112:        pConfCompute->gspProxyRegkeys |= DRF_DEF(GSP, _PROXY_REG, _CONF_COMPUTE_MULTI_GPU_MODE, _PROTECTED_PCIE);
src/nvidia/src/kernel/gpu/conf_compute/conf_compute.c:177:            pConfCompute->gspProxyRegkeys |= DRF_DEF(GSP, _PROXY_REG, _CONF_COMPUTE_DEV_MODE, _DISABLE);
src/nvidia/src/kernel/gpu/conf_compute/conf_compute.c:241:        pConfCompute->gspProxyRegkeys |= DRF_DEF(GSP, _PROXY_REG, _CONFIDENTIAL_COMPUTE, _ENABLE);
src/nvidia/src/kernel/gpu/conf_compute/conf_compute.c:252:            pConfCompute->gspProxyRegkeys |= DRF_DEF(GSP, _PROXY_REG, _CONF_COMPUTE_DEV_MODE, _ENABLE);
src/nvidia/src/kernel/gpu/conf_compute/conf_compute.c:263:        pConfCompute->gspProxyRegkeys |=
  1470	    {
  1471	        if (nv->flags & NV_FLAG_SOC_DISPLAY)
  1472	        {
  1473	            rc = nv_soc_register_irqs(nv);
  1474	        }
  1475	        else if (!(nv->flags & NV_FLAG_USES_MSIX))
  1476	        {
  1477	            rc = request_threaded_irq(nv->interrupt_line, nvidia_isr,
  1478	                                  nvidia_isr_kthread_bh, nv_default_irq_flags(nv),
  1479	                                  nv_device_name, (void *)nvl);
  1480	        }
  1481	#if defined(NV_LINUX_PCIE_MSI_SUPPORTED)
  1482	        else
  1483	        {
  1484	            rc = nv_request_msix_irq(nvl);
  1485	        }
  1486	#endif
  1487	    }
  1488	    if (rc != 0)
  1489	    {
  1490	        if ((nv->interrupt_line != 0) && (rc == -EBUSY))
  1491	        {
  1492	            NV_DEV_PRINTF(NV_DBG_ERRORS, nv,
  1493	                "Tried to get IRQ %d, but another driver\n",
  1494	                (unsigned int) nv->interrupt_line);
  1495	            nv_printf(NV_DBG_ERRORS, "NVRM: has it and is not sharing it.\n");
  1496	            nv_printf(NV_DBG_ERRORS, "NVRM: You may want to verify that no audio driver");
  1497	            nv_printf(NV_DBG_ERRORS, " is using the IRQ.\n");
  1498	        }
  1499	        NV_DEV_PRINTF(NV_DBG_ERRORS, nv, "request_irq() failed (%d)\n", rc);
  1500	        goto failed;
  1501	    }
  1502	
  1503	    if (!(nv->flags & NV_FLAG_PERSISTENT_SW_STATE))
  1504	    {
  1505	        rc = os_alloc_mutex(&nvl->isr_bh_unlocked_mutex);
  1506	        if (rc != 0)
  1507	            goto failed_release_irq;
  1508	        nv_kthread_q_item_init(&nvl->bottom_half_q_item, nvidia_isr_bh_unlocked, (void *)nv);
  1509	        rc = nv_kthread_q_init(&nvl->bottom_half_q, nv_device_name);
  1510	        if (rc != 0)
  1511	            goto failed_release_irq;
  1512	        kthread_init = NV_TRUE;
  1513	
  1514	        rc = nv_kthread_q_init(&nvl->queue.nvk, "nv_queue");
  1515	        if (rc)
  1516	            goto failed_release_irq;
  1517	        nv->queue = &nvl->queue;
  1518	
  1519	        if (nv_platform_use_auto_online(nvl))
  1520	        {
  1521	            rc = nv_kthread_q_init(&nvl->remove_numa_memory_q,
  1522	                                   "nv_remove_numa_memory");
  1523	            if (rc)
  1524	                goto failed_release_irq;
  1525	            remove_numa_memory_kthread_init = NV_TRUE;
  1526	        }
  1527	    }
  1528	
  1529	    if (!rm_init_adapter(sp, nv))
  1530	    {
  1531	        NV_DEV_PRINTF(NV_DBG_ERRORS, nv,
  1532	                      "rm_init_adapter failed, device minor number %d\n",
  1533	                      nvl->minor_num);
  1534	        rc = -EIO;
  1535	        goto failed_release_irq;
  1536	    }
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

exec
/bin/bash -lc "grep -nE 'o\\[4..8\\]|ENTRY_COUNT' src/nvidia/src/gpu/gsp_registry_595.rs | head -8; nl -ba src/nvidia/src/gpu/gsp_rpc.rs | sed -n '7,23p'; nl -ba src/nvidia/src/gpu/gsp_msgq.rs | sed -n '384,403p'; nl -ba reports/blackwell-gb202-r595-attempt-serial.log | sed -n '580,589p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
103:const ENTRY_COUNT: usize = NV_PARMS_595.len() + UNIX_PER_GPU_KEYS_595.len();
119:    let mut n = 8 + 16 * ENTRY_COUNT;
121:    while i < ENTRY_COUNT {
135:    o[4..8].copy_from_slice(&(ENTRY_COUNT as u32).to_le_bytes());
136:    let mut name_at = 8 + 16 * ENTRY_COUNT;
137:    for i in 0..ENTRY_COUNT {
     7	
     8	/// `rpc_message_header_v` byte size (`0x20`).
     9	pub const RPC_HEADER_BYTES: usize = 0x20;
    10	/// `header_version` written by `_nv054965rm` (`3 << 24`).
    11	pub const RPC_HEADER_VERSION: u32 = 0x0300_0000;
    12	/// `signature` written by `_nv054965rm` (`"VRPC"` little-endian).
    13	pub const RPC_SIGNATURE: u32 = 0x4350_5256;
    14	/// Sentinel stored in `rpc_result` and `rpc_result_private` before dispatch.
    15	pub const RPC_RESULT_SENTINEL: u32 = 0xffff_ffff;
    16	
    17	/// `GSP_MSG_QUEUE_ELEMENT` header size (`0x30` bytes: 16B `authTagBuffer`, 16B `aadBuffer`,
    18	/// 4B `checkSum`, 4B `seqNum`, 4B `elemCount`, 4B `reserved`; verified in `_nv000343rm`
    19	/// and `_nv000342rm` `[A]`).
    20	pub const MSG_ELEM_HEADER_BYTES: usize = 0x30;
    21	/// Maximum `rpc_message_header_v.length` accepted by `_nv000343rm` / `_nv000342rm` (`0xffd0`,
    22	/// so `MSG_ELEM_HEADER_BYTES + rpc.length <= 0x10000` = 64 KiB = 16 pages `[A]`).
    23	pub const RPC_MAX_LENGTH: usize = 0xffd0;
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
   580	[    4.402671] nvidia_rs 0000:00:03.0: bringup note 47530041 00000002
   581	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530042 00000000
   582	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530043 00000006
   583	[    4.402672] nvidia_rs 0000:00:03.0: bringup note 47530044 0000100c
   584	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530045 0000100c
   585	[    4.402673] nvidia_rs 0000:00:03.0: bringup note 47530046 0000100c
   586	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530047 00001001
   587	[    4.402674] nvidia_rs 0000:00:03.0: bringup note 47530048 00000000
   588	[    4.403149] nvidia_rs 0000:00:03.0: bringup note 47530005 dead0001
   589	[    4.403151] nvidia_rs 0000:00:03.0: bringup note 47530007 00050005

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/gpu/conf_compute/conf_compute.c | sed -n '144,188p;240,270p'; nl -ba src/nvidia/src/kernel/platform/chipset/chipset.c | sed -n '725,775p' | awk '/CL_SYNC_PDB\\(PDB/ { if ("'$0 ~ /COHERENT|NOSNOOP|CONFIG_ACCESSIBLE|UPSTREAM_LTR/) print n,$0; n++}'"'; grep -RInE 'bIsHVM|bIsHvm|pIsHVM' src/nvidia/src/kernel/virtualization/hypervisor/kvm | head -12; grep -RIn 'NV_VGPU_MSG_RESULT_RPC_PENDING\\|rpc_result_private.*NV_VGPU' src/nvidia/src/kernel/vgpu src/nvidia/src/kernel/gpu | head -10" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   144	        else
   145	        {
   146	            NV_PRINTF(LEVEL_ERROR, "GPU does not support confidential compute.\n");
   147	        }
   148	
   149	        NV_ASSERT_OR_RETURN(0, NV_ERR_INVALID_REQUEST);
   150	    }
   151	
   152	    if (pConfCompute->getProperty(pConfCompute, PDB_PROP_CONFCOMPUTE_ENABLED))
   153	    {
   154	        bForceEnableCC = (osReadRegistryDword(pGpu, NV_REG_STR_RM_CONFIDENTIAL_COMPUTE, &data) == NV_OK) &&
   155	         FLD_TEST_DRF(_REG_STR, _RM_CONFIDENTIAL_COMPUTE, _ENABLED, _YES, data);
   156	
   157	        if (!RMCFG_FEATURE_PLATFORM_GSP && !RMCFG_FEATURE_MODS_FEATURES && !bForceEnableCC)
   158	        {
   159	            if (!(sysGetStaticConfig(pSys)->bOsCCEnabled))
   160	            {
   161	                NV_PRINTF(LEVEL_ERROR, "CPU does not support confidential compute.\n");
   162	                NV_ASSERT(0);
   163	                pConfCompute->setProperty(pConfCompute, PDB_PROP_CONFCOMPUTE_ENABLED, NV_FALSE);
   164	                return NV_ERR_INVALID_OPERATION;
   165	            }
   166	        }
   167	
   168	        NV_CHECK_OR_RETURN(LEVEL_ERROR, confComputeIsGpuCcCapable_HAL(pGpu, pConfCompute), NV_ERR_INVALID_OPERATION);
   169	
   170	        if (pGpu->getProperty(pGpu, PDB_PROP_GPU_APM_FEATURE_CAPABLE))
   171	        {
   172	            pConfCompute->setProperty(pConfCompute, PDB_PROP_CONFCOMPUTE_APM_FEATURE_ENABLED, NV_TRUE);
   173	
   174	            // Forcing DEV_MODE to False for APM
   175	            NV_PRINTF(LEVEL_INFO, "Confidential Compute devtools mode DISABLED in APM.\n");
   176	            pConfCompute->setProperty(pConfCompute, PDB_PROP_CONFCOMPUTE_DEVTOOLS_MODE_ENABLED, NV_FALSE);
   177	            pConfCompute->gspProxyRegkeys |= DRF_DEF(GSP, _PROXY_REG, _CONF_COMPUTE_DEV_MODE, _DISABLE);
   178	        }
   179	        else if (pGpu->getProperty(pGpu, PDB_PROP_GPU_CC_FEATURE_CAPABLE))
   180	        {
   181	            pConfCompute->setProperty(pConfCompute, PDB_PROP_CONFCOMPUTE_CC_FEATURE_ENABLED, NV_TRUE);
   182	            pGpu->setProperty(pGpu, PDB_PROP_GPU_FASTPATH_SEQ_ENABLED, NV_TRUE);
   183	        }
   184	        else
   185	        {
   186	            NV_PRINTF(LEVEL_ERROR, "GPU does not support confidential compute.\n");
   187	            NV_ASSERT(0);
   188	            return NV_ERR_INVALID_OPERATION;
   240	        pConfCompute->setProperty(pConfCompute, PDB_PROP_CONFCOMPUTE_ENABLED, NV_TRUE);
   241	        pConfCompute->gspProxyRegkeys |= DRF_DEF(GSP, _PROXY_REG, _CONFIDENTIAL_COMPUTE, _ENABLE);
   242	
   243	        if (FLD_TEST_DRF(_REG_STR, _RM_CONFIDENTIAL_COMPUTE, _GPUS_READY_CHECK, _DISABLED, data))
   244	        {
   245	            pConfCompute->setProperty(pConfCompute, PDB_PROP_CONFCOMPUTE_GPUS_READY_CHECK_ENABLED, NV_FALSE);
   246	        }
   247	
   248	        if (FLD_TEST_DRF(_REG_STR, _RM_CONFIDENTIAL_COMPUTE, _DEV_MODE_ENABLED, _YES, data))
   249	        {
   250	            NV_PRINTF(LEVEL_INFO, "Confidential Compute dev mode enabled via regkey override.\n");
   251	            pConfCompute->setProperty(pConfCompute, PDB_PROP_CONFCOMPUTE_DEVTOOLS_MODE_ENABLED, NV_TRUE);
   252	            pConfCompute->gspProxyRegkeys |= DRF_DEF(GSP, _PROXY_REG, _CONF_COMPUTE_DEV_MODE, _ENABLE);
   253	        }
   254	    }
   255	
   256	    if ((osReadRegistryDword(pGpu, NV_REG_STR_RM_CC_MULTI_GPU_NVLE_MODE_ENABLED, &data) == NV_OK) &&
   257	        (data == NV_REG_STR_RM_CC_MULTI_GPU_NVLE_MODE_ENABLED_YES))
   258	    {
   259	        NV_PRINTF(LEVEL_ERROR, "Enabling NVlink encryption via regkey override. \n");
   260	        pConfCompute->setProperty(pConfCompute, PDB_PROP_CONFCOMPUTE_ENABLED, NV_TRUE);
   261	        pConfCompute->setProperty(pConfCompute,
   262	             PDB_PROP_CONFCOMPUTE_MULTI_GPU_NVLE_MODE_ENABLED, NV_TRUE);
   263	        pConfCompute->gspProxyRegkeys |=
   264	            DRF_DEF(GSP, _PROXY_REG, _CONF_COMPUTE_MULTI_GPU_MODE, _NVLE);
   265	    }
   266	
   267	    if (pConfCompute->getProperty(pConfCompute, PDB_PROP_CONFCOMPUTE_ENABLED)
   268	        )
   269	    {
   270	        // Only CC is enabled we just need to enable SPDM
    738	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE);
17    755	    CL_SYNC_PDB(PDB_PROP_CL_NOSNOOP_NOT_CAPABLE);
21    759	    CL_SYNC_PDB(PDB_PROP_CL_ROOTPORT_NEEDS_NOSNOOP_WAR);
27    765	    CL_SYNC_PDB(PDB_PROP_CL_UPSTREAM_LTR_SUPPORTED);
30    768	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_NON_COHERENT_USE_TC0_ONLY);
32    770	    CL_SYNC_PDB(PDB_PROP_CL_IS_CHIPSET_IO_COHERENT);

exec
/bin/bash -lc "grep -nEi 'bridge|asp[mM]|link|nvlink|PCIe' reports/blackwell-gb202-r595-attempt-serial.log | tail -16; ls -lh target/ext/ogkm-oracle/kernel-open/nvidia.ko" in /mnt/6tb/nvdriver
 succeeded in 0ms:
272:[    0.195016] ACPI: PCI: Interrupt link LNKC configured for IRQ 11
273:[    0.195055] ACPI: PCI: Interrupt link LNKD configured for IRQ 11
274:[    0.195093] ACPI: PCI: Interrupt link LNKE configured for IRQ 10
275:[    0.195132] ACPI: PCI: Interrupt link LNKF configured for IRQ 10
276:[    0.195249] ACPI: PCI: Interrupt link LNKG configured for IRQ 11
277:[    0.195283] ACPI: PCI: Interrupt link LNKH configured for IRQ 11
278:[    0.195326] ACPI: PCI: Interrupt link GSIA configured for IRQ 16
279:[    0.195329] ACPI: PCI: Interrupt link GSIB configured for IRQ 17
280:[    0.195332] ACPI: PCI: Interrupt link GSIC configured for IRQ 18
281:[    0.195335] ACPI: PCI: Interrupt link GSID configured for IRQ 19
282:[    0.195338] ACPI: PCI: Interrupt link GSIE configured for IRQ 20
283:[    0.195343] ACPI: PCI: Interrupt link GSIF configured for IRQ 21
284:[    0.195346] ACPI: PCI: Interrupt link GSIG configured for IRQ 22
285:[    0.195349] ACPI: PCI: Interrupt link GSIH configured for IRQ 23
307:[    0.265353] pci 0000:00:01.0: vgaarb: bridge control possible
309:[    0.265353] pci 0000:00:03.0: vgaarb: bridge control possible
-rw-rw-r-- 1 darask darask 36M Dec  4 12:24 target/ext/ogkm-oracle/kernel-open/nvidia.ko

exec
/bin/bash -lc "sed -n '1220,1248p' src/nvidia/generated/g_kernel_bif_nvoc.c; grep -RInE 'FirstVFBar0Address|firstVFBarAddress\\[0\\]|sriovState.totalVFs\\s*=' src/nvidia/src/kernel | head -25; nl -ba src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '320,326p'; grep -RIn 'GetGspFwImageInfo\\|GSP_FIRMWARE_HEAP_SIZE_MB_DEFAULT' src/nvidia/inc/kernel/gpu/gsp | head -10; grep -nE 'pcieCapPtr\\s*==|pcieCapOffset\\s*==|= 0xff|isBarConfig|data32 == 0xffffffff' src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | head -12" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted

    // kbifCacheVFInfo -- halified (5 hals) body
    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
    {
        pThis->__kbifCacheVFInfo__ = &kbifCacheVFInfo_d44104;
    }
    else
    {
        if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x01f0ffe0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 */ 
        {
            pThis->__kbifCacheVFInfo__ = &kbifCacheVFInfo_TU102;
        }
        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
                 ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
        {
            pThis->__kbifCacheVFInfo__ = &kbifCacheVFInfo_GB100;
        }
        else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x24000000UL) ) ||
                 ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003f8UL) )) /* ChipHal: GH100 | GB10B | GB202 | GB203 | GB205 | GB206 | GB207 | GB20B | GB20C */ 
        {
            pThis->__kbifCacheVFInfo__ = &kbifCacheVFInfo_GH100;
        }
        // default
        else
        {
            pThis->__kbifCacheVFInfo__ = &kbifCacheVFInfo_d44104;
        }
    }

src/nvidia/src/kernel/gpu/arch/turing/kern_gpu_tu102.c:67:    pParams->FirstVFBar0Address                    = pGpu->sriovState.firstVFBarAddress[0];
src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:1281:    pGpu->sriovState.totalVFs = GPU_DRF_VAL(_EP_PCFG_GPU, _SRIOV_INIT_TOT_VF,
src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:1298:    pGpu->sriovState.firstVFBarAddress[0] = barAddr;
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1160:    pGpu->sriovState.totalVFs = GPU_DRF_VAL(_PF0, _INITIAL_AND_TOTAL_VFS,
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1177:    pGpu->sriovState.firstVFBarAddress[0] = barAddr;
src/nvidia/src/kernel/gpu/bif/arch/turing/kernel_bif_tu102.c:249:    pGpu->sriovState.totalVFs = GPU_DRF_VAL(_XVE, _SRIOV_CAP_HDR3,
src/nvidia/src/kernel/gpu/bif/arch/turing/kernel_bif_tu102.c:261:    pGpu->sriovState.firstVFBarAddress[0] = saveLo & 0xFFFFFFF0;
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4501:    rpcInfo->gspVFInfo.FirstVFBar0Address = pGpu->sriovState.firstVFBarAddress[0];
   320	    //
   321	    // We send these to FSP as the size to reserve above FRTS.
   322	    // The actual offsets get filled in by ACR ucode when it sets up WPR2.
   323	    //
   324	    pWprMeta->vgaWorkspaceSize = 128 * 1024;
   325	    pWprMeta->pmuReservedSize = kpmuReservedMemorySizeGet(GPU_GET_KERNEL_PMU(pGpu));
   326	
2093:    NvU8 bus = 0xff, busUp, deviceUp, funcUp;
2263:    NvU8 bus1 = 0xff, busUp1, deviceUp1, funcUp1, bus2 = 0xff, busUp2, deviceUp2, funcUp2;
2360:    NvU8 bus1 = 0xff, busUp1, deviceUp1, funcUp1;
2361:    NvU8 bus2 = 0xff, busUp2, deviceUp2, funcUp2;
2461:    NvU8 bus = 0xff, busUp, deviceUp, funcUp;

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c | sed -n '1247,1328p'; nl -ba src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '962,985p'; grep -nEi 'nvidia.ko|seccomp' /mnt/6tb/nvdriver/tools/blackwell/build_gb202_oracle_initramfs.sh | head -8" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
  1247	
  1248	    if (pIs64BitBar != NULL)
  1249	    {
  1250	        *pIs64BitBar = barIs64Bit;
  1251	    }
  1252	
  1253	    return NV_OK;
  1254	}
  1255	
  1256	
  1257	/*! @brief Fetch VF details such as no. of VFs, First VF offset etc
  1258	 *
  1259	 * @param[in]  pGpu        GPU object pointer
  1260	 * @param[in]  pKernelBif  Kernel BIF object pointer
  1261	*/
  1262	void
  1263	kbifCacheVFInfo_GH100
  1264	(
  1265	    OBJGPU    *pGpu,
  1266	    KernelBif *pKernelBif
  1267	)
  1268	{
  1269	    NV_STATUS status     = NV_OK;
  1270	    NvU32     regVal     = 0;
  1271	    NvU64     barAddr    = 0;
  1272	    NvBool    barIs64Bit = NV_FALSE;
  1273	
  1274	    // Get total VF count
  1275	    status = GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_EP_PCFG_GPU_SRIOV_INIT_TOT_VF, &regVal);
  1276	    if (status != NV_OK)
  1277	    {
  1278	        NV_PRINTF(LEVEL_ERROR, "Unable to read NV_EP_PCFG_GPU_SRIOV_INIT_TOT_VF\n");
  1279	        return;
  1280	    }
  1281	    pGpu->sriovState.totalVFs = GPU_DRF_VAL(_EP_PCFG_GPU, _SRIOV_INIT_TOT_VF,
  1282	                                            _TOTAL_VFS, regVal);
  1283	
  1284	    // Get first VF offset
  1285	    status = GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_EP_PCFG_GPU_SRIOV_FIRST_VF_STRIDE, &regVal);
  1286	    if (status != NV_OK)
  1287	    {
  1288	        NV_PRINTF(LEVEL_ERROR, "Unable to read NV_EP_PCFG_GPU_SRIOV_FIRST_VF_STRIDE\n");
  1289	        return;
  1290	    }
  1291	    pGpu->sriovState.firstVFOffset = GPU_DRF_VAL(_EP_PCFG_GPU, _SRIOV_FIRST_VF_STRIDE,
  1292	                                                 _FIRST_VF_OFFSET, regVal);
  1293	
  1294	    // Get VF BAR0 info
  1295	    status = _kbifGetBarInfo_GH100(pGpu, NV_EP_PCFG_GPU_VF_BAR0, 0, &barAddr, &barIs64Bit);
  1296	    NV_ASSERT(status == NV_OK);
  1297	
  1298	    pGpu->sriovState.firstVFBarAddress[0] = barAddr;
  1299	    pGpu->sriovState.b64bitVFBar0         = barIs64Bit;
  1300	
  1301	    // Get VF BAR1 info
  1302	    status = _kbifGetBarInfo_GH100(pGpu, NV_EP_PCFG_GPU_VF_BAR0, 1, &barAddr, &barIs64Bit);
  1303	    NV_ASSERT(status == NV_OK);
  1304	
  1305	    pGpu->sriovState.firstVFBarAddress[1] = barAddr;
  1306	    pGpu->sriovState.b64bitVFBar1         = barIs64Bit;
  1307	
  1308	    // Get VF BAR2 info
  1309	    status = _kbifGetBarInfo_GH100(pGpu, NV_EP_PCFG_GPU_VF_BAR0, 2, &barAddr, &barIs64Bit);
  1310	    NV_ASSERT(status == NV_OK);
  1311	
  1312	    pGpu->sriovState.firstVFBarAddress[2] = barAddr;
  1313	    pGpu->sriovState.b64bitVFBar2         = barIs64Bit;
  1314	}
  1315	
  1316	/*!
  1317	 * @brief Clears Bus Master Enable bit in command register, disabling
  1318	 *  Function 0 - from issuing any new requests to sysmem.
  1319	 *
  1320	 * @param[in] pGpu        GPU object pointer
  1321	 * @param[in] pKernelBif  KernelBif object pointer
  1322	 *
  1323	 * @return NV_OK
  1324	 */
  1325	NV_STATUS
  1326	kbifStopSysMemRequests_GH100
  1327	(
  1328	    OBJGPU    *pGpu,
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
3:# 595.99.02 nvidia.ko, built from target/ext/ogkm-oracle with NVORACLE dumps (the init-RPC
7:#   build_gb202_oracle_initramfs.sh [path/to/oracle/nvidia.ko]
9:# The guest loads nvidia.ko, opens /dev/nvidia0 once (stock RmInitAdapter: FSP/COT boot,
16:KO=${1:-$ROOT/target/ext/ogkm-oracle/kernel-open/nvidia.ko}
30:cp "$KO" "$FS/nvidia.ko"
46:elif insmod /nvidia.ko; then

exec
/bin/bash -lc "grep -n 'pProfilerSamples' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -22; grep -n 'kbif.*Atomics' src/nvidia/generated/g_kernel_bif_nvoc.c | head -26; nl -ba src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c | sed -n '588,649p' | tail -42; grep -n 'RmInitAcpiMethods\\|InitUnixSpecificRegistry' src/nvidia/arch/nvalloc/unix/src/osinit.c; find src/nvidia/src/kernel/virtualization/hypervisor/kvm -type f | head -4" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
5383:    if (pKernelGsp->pProfilerSamples != NULL &&
5384:        pKernelGsp->pProfilerSamplesMD != NULL)
5386:        pGspArgs->profilerArgs.pa = memdescGetPhysAddr(pKernelGsp->pProfilerSamplesMD, AT_GPU, 0);
5387:        pGspArgs->profilerArgs.size = memdescGetSize(pKernelGsp->pProfilerSamplesMD);
896:    // kbifEnablePcieAtomics -- halified (3 hals) body
900:        pThis->__kbifEnablePcieAtomics__ = &kbifEnablePcieAtomics_GB100;
905:        pThis->__kbifEnablePcieAtomics__ = &kbifEnablePcieAtomics_GH100;
910:        pThis->__kbifEnablePcieAtomics__ = &kbifEnablePcieAtomics_d44104;
1451:    // kbifAllowGpuReqPcieAtomics -- halified (4 hals) body
1454:        pThis->__kbifAllowGpuReqPcieAtomics__ = &kbifAllowGpuReqPcieAtomics_GH100;
1458:        pThis->__kbifAllowGpuReqPcieAtomics__ = &kbifAllowGpuReqPcieAtomics_GB202;
1463:        pThis->__kbifAllowGpuReqPcieAtomics__ = &kbifAllowGpuReqPcieAtomics_e661f0;
1468:        pThis->__kbifAllowGpuReqPcieAtomics__ = &kbifAllowGpuReqPcieAtomics_d69453;
1471:    // kbifAllowGpuCplPcieAtomics -- halified (2 hals) body
1475:        pThis->__kbifAllowGpuCplPcieAtomics__ = &kbifAllowGpuCplPcieAtomics_e661f0;
1480:        pThis->__kbifAllowGpuCplPcieAtomics__ = &kbifAllowGpuCplPcieAtomics_d69453;
   608	
   609	/*!
   610	 * Kernel-RM only function to enable PCIe requester atomics by
   611	 * using OS HAL interface and to cache the completer side capabilities returned
   612	 * by the OS HAL interface. RM regkeys "RMSysmemSelectAtomicsConfig" and
   613	 * "RMSysmemOverridePcieReqAtomicOps" can be used to force override the
   614	 * settings.
   615	 *
   616	 *
   617	 * @param[in]       pGpu        OBJGPU pointer
   618	 * @param[in/out]   pKernelBif  Kernel BIF object pointer, PCIe requester atomics details
   619	 *                              are cached in here.
   620	 * @returns None
   621	 */
   622	void
   623	kbifProbePcieReqAtomicCaps_GH100
   624	(
   625	    OBJGPU    *pGpu,
   626	    KernelBif *pKernelBif
   627	)
   628	{
   629	    NvU32   osAtomicsMask    = 0;
   630	
   631	    if (!kbifAllowGpuReqPcieAtomics_HAL(pGpu, pKernelBif))
   632	    {
   633	        NV_PRINTF(LEVEL_INFO, "PCIe atomics not supported in this platform!\n");
   634	        return;
   635	    }
   636	
   637	    if (osConfigurePcieReqAtomics(pGpu->pOsGpuInfo, &osAtomicsMask) != NV_OK ||
   638	        osAtomicsMask == 0)
   639	    {
   640	        NV_PRINTF(LEVEL_INFO, "PCIe requester atomics not enabled since "
   641	                  "completer is not capable!\n");
   642	        return;
   643	    }
   644	
   645	    pKernelBif->osPcieAtomicsOpMask = osAtomicsMask;
   646	
   647	    // Program PCIe atomics register settings
   648	    kbifEnablePcieAtomics_HAL(pGpu, pKernelBif);
   649	
2147:    RmInitAcpiMethods(pOS, pSys, pGpu);
src/nvidia/src/kernel/virtualization/hypervisor/kvm/kvm.c

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/virtualization/hypervisor/kvm/kvm.c | sed -n '25,108p'; grep -n 'CC_CHIPSET\\|RmInitRegistry\\|CS_INTEL_29X0' src/nvidia/arch/nvalloc/common/inc/nvcst.h | head -4; grep -nEi 'is_pcie|\\[bios.*|boot VGA' /mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log | tail -6; grep -nEi 'allowGpuReqPcieAtomics' src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb202.c; grep -n 'NV_EP_PCFG_GPU_DEVICE_CAPABILITIES' src/common/inc/swref/published/hopper/gh100/dev_nv_xve.h | head -2" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
    25	 * @file
    26	 * @brief KVM hypervisor support
    27	 */
    28	
    29	#include "virtualization/hypervisor/hypervisor.h"
    30	
    31	static NvBool _dummyKvmIsP2PSupported(NvU32 gpuMask)
    32	{
    33	    return NV_FALSE;
    34	}
    35	
    36	//
    37	// For hypervisors other than HyperV we support, we do not need special detection
    38	// for identification of Child partition. Just to keep consistency in
    39	// _hypervisor_ops structure, we keep this function which always returns true
    40	// for Child partition.
    41	//
    42	static NV_STATUS _dummyKvmChildPartitionDetection(OBJOS *pOS, NvBool *result)
    43	{
    44	    *result = NV_TRUE;
    45	    return NV_OK;
    46	}
    47	
    48	HYPERVISOR_OPS kvmHypervisorOps =
    49	{
    50	    SFINIT(.hypervisorName, "KVM"),
    51	    SFINIT(.hypervisorSig, "KVMKVMKVM\0\0\0"),
    52	    SFINIT(.hypervisorPostDetection, _dummyKvmChildPartitionDetection),
    53	    SFINIT(.hypervisorIsPcieP2PSupported, _dummyKvmIsP2PSupported),
    54	};
    55	
115:    {PCI_VENDOR_ID_INTEL,       0x29B0, CS_INTEL_29X0,      "IntelQ35",     Intel_29X0_setupFunc},
116:    {PCI_VENDOR_ID_INTEL,       0x29C0, CS_INTEL_29X0,      "BearlakeB",    Intel_29X0_setupFunc},
117:    {PCI_VENDOR_ID_INTEL,       0x29D0, CS_INTEL_29X0,      "IntelQ33",     Intel_29X0_setupFunc},
306:[    0.265353] pci 0000:00:01.0: vgaarb: setting as boot VGA device
381:NvBool kbifAllowGpuReqPcieAtomics_GB202
grep: src/common/inc/swref/published/hopper/gh100/dev_nv_xve.h: No such file or directory

web search: 
web search: 'vfio_setup_pcie_cap' in https://raw.githubusercontent.com/qemu/qemu/v10.2.0/hw/vfio/pci.c
codex
**Attempt 2 reached GSP-RM, and GSP-RM returned `NV_ERR_INVALID_STATE`.** The FSP response, status-queue delivery, and host handling of `INIT_DONE` all worked. The status does not identify a rejected input or prove that GSP consumed both command payloads intact. The strongest concrete input mismatch is the PCIe platform state in `GspSystemInfo`. The proposed oracle can capture the two usual init requests, but its decoder can report success with their bytes missing. [Attempt 2 serial log:573](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:573) · [stock kernel_gsp.c:6105](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:6105)

| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **The report overstates what the trace proves.** The host submitted two commands. The reported GSP read pointer is cached. Six RX records arrived, but only the last four function IDs survived. Attempt 1’s alleged version rejection is also unproven: attempt 2’s `0x03000000` matches the old expected version. | [serial:580](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:580) · [gsp_msgq.rs:390](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:390) · [gsp_rpc.rs:11](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_rpc.rs:11) | Capture the live shared command read pointer, all six RX headers, `rpc_result_private`, and bounded print payloads. Stock routes `UCODE_LIBOS_PRINT` by engine to the PMU decoder. [stock kernel_gsp.c:1139](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1139) |
| High | **The q35 guest presents a materially different PCI device.** Linux enumerated the GPU as *conventional PCI*, with BAR0/1/3 assigned. Audio appeared separately at `00:04.0`. Stock explicitly tolerates a missing upstream port under a hypervisor and sets `upstreamAddressValid=1` even with a null port handle. Rust sends zero. | [serial:253](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:253) · [stock chipset_pcie.c:1209](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1209) · [gsp_sysinfo_595.rs:283](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:283) | Keep the original topology for the stock control. Record the guest capability chain, BARs, IRQ mode and actual `INIT_DONE` result. A subsequent controlled root-port comparison can isolate topology. QEMU’s VFIO code can suppress a legacy endpoint’s PCIe capability on the root bus. [QEMU pci.c:2096](https://github.com/qemu/qemu/blob/v10.2.0/hw/vfio/pci.c#L2096) |
| High | **The TX byte offset is correct, but “as sent” is too strong.** In this non-CC path the patch dumps the logical message after checksum, before slot copies and submission. Payload begins at `0x50` (`0x30 + 0x20`). A multi-slot message is covered through `msgLen`. A `0x47` continuation is a separate record, and retries or later boots share the six-record counter. | [patch:39](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:39) · [stock message_queue_cpu.c:470](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:470) · [stock rpc.c:2115](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/vgpu/rpc.c:2115) | Tag GPU, boot attempt, element sequence and submission result. Capture both init functions and their continuations through completion. Buffer the dump for printing after the timed boot path. |
| High | **`oracle_diff.py` accepts incomplete evidence.** An in-memory test with all 32 system-info dump lines missing and only one WPR line returned exit **0** and printed zero-valued fields. The parser also ignores continuations and trusts registry counts, offsets and terminators. | [oracle_diff.py:77](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:77) · [oracle_diff.py:128](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:128) · [oracle_diff.py:148](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:148) | Require both init RPCs, complete consistent chunks, matching wire headers and lengths, all 256 WPR bytes, and a recorded boot outcome. Reassemble continuation payloads to the declared table size before decoding. |
| High | **The tool does not compare the actual two drivers’ inputs.** `OURS_SET` hides wrong nonzero values and missing bits in `clPdbProperties`. WPR is printed as stock-only `u64`s. The patch omits FMC parameters, LibOS descriptors and `RMARGS`, and samples WPR before stock can set a retry flag. | [oracle_diff.py:67](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:67) · [oracle_diff.py:164](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:164) · [patch:5](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:5) · [stock kernel_gsp.c:4742](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4742) | Capture both drivers at equivalent handoff points. Compare fields and bits, checking DMA addresses by target, alignment, size and referenced allocation. |
| Medium | **The registry wire layout is correct.** The table has an 8-byte header and 16-byte entries. DWORD type is 1, data is inline, and length is 4. Rust’s 39 entries total 1,454 bytes and fit one slot. The decoder masks any DWORD value for `RMSecBusResetEnable`, although Rust and stock Unix initialization both write **1**. Its dictionary comparison also loses duplicate-key precedence and ordering. | [stock registry.c:578](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/unix/src/registry.c:578) · [stock osinit.c:2751](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/unix/src/osinit.c:2751) · [gsp_registry_595.rs:108](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_registry_595.rs:108) · [oracle_diff.py:114](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:114) | Compare the ordered entries, including type, length, value and duplicates. Rank registry content low for this plain `insmod` guest. |
| Medium | **The guest image is suitable for a first open, but `OPEN_FAIL` is ambiguous.** I verified the archive has static BusyBox, `/dev/console`, matching module vermagic, and the same firmware digest as the attempt image. GB202 uses `gsp_ga10x.bin`. A blocking GPU-node open reaches `rm_init_adapter` with `nvidia.ko` alone. The script finds the BDF but assumes minor 0, then collapses probe, node, open and timeout failures into one verdict. | [guest init:40](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_oracle_initramfs.sh:40) · [stock nv-firmware.h:98](/home/darask/src/open-gpu-kernel-modules-595.99.02/kernel-open/common/inc/nv-firmware.h:98) · [stock nv.c:1529](/home/darask/src/open-gpu-kernel-modules-595.99.02/kernel-open/nvidia/nv.c:1529) · [stock nv-procfs.c:158](/home/darask/src/open-gpu-kernel-modules-595.99.02/kernel-open/nvidia/nv-procfs.c:158) | Verify the bound driver and BDF-specific minor. Emit distinct failure stages and the stock RX result. Preserve full guest dmesg and host VFIO/IOMMU errors. Modeset, UVM and a prior control-node open are unnecessary here. |
| High | **Close and guest poweroff do not establish safe physical teardown.** The report prescribes sysfs reset and stock rebind after an unconfirmed halt. A readable PCI header cannot establish that GSP stopped DMA. The documented reset procedure also conflicts with the explicit geodd03 rule if reused there. | [analysis:53](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-2-analysis.md:53) · [attempt 1 analysis:70](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-1-analysis.md:70) · [AGENTS.md:64](/mnt/6tb/nvdriver/AGENTS.md:64) | Record stock unload/halt separately from open success. Treat a timeout or missing teardown evidence as an unknown device state and retain VFIO isolation pending operator recovery. |

**Top five `INVALID_STATE` suspects**, ranked by diagnostic priority. The firmware-side failing check remains unidentified.

1. **Inconsistent PCIe platform policy in `GspSystemInfo`.** Rust sends `clPdbProperties=1`. Stock defaults chipset I/O coherency on and serializes it at **bit 32**. On its PCIe passthrough path it also sets no-snoop-not-capable at **bit 17**. Rust’s unused coherency constant says bit 31. Together with the upstream-valid discrepancy, these are stronger candidates than copying q35 chipset IDs: stock can explicitly suppress host-bridge detection in an HVM guest. [Rust encoder:269](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:269) · [stock chipset.c:58](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset.c:58) · [stock bit ordering:738](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset.c:738) · [stock passthrough policy:998](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:998) · [stock gpu.c:4848](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gpu.c:4848)
2. **Guest PCIe capability exposure versus the physical GB202.** Rust sources link capability and FLR from Linux PCIe helpers. Stock uses its bus-register path for link capability and fixed configuration offsets for FLR and VF capability data. Zero enabled VFs does not establish zero *total* VFs. Conversely, stock tolerates unavailable requester atomics, so a zero atomics mask alone is weak evidence. [pci_adapter.c:646](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:646) · [stock link capability:1296](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/kernel_bif.c:1296) · [stock VF probe:1274](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:1274) · [stock atomics fallback:631](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:631)
3. **PMU or board initialization state, including state carried across attempts.** The last three pre-failure events use the PMU print mechanism. They could be routine or contain the first failure. FSP accepting COT establishes an earlier milestone. Equivalent starting power/reset state matters even if stock returns the same `0x40`. [serial:583](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:583) · [stock PMU handler:1142](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1142)
4. **ACPI cache semantics.** Rust supplies an entirely invalid cache. Stock marks the cache valid and records each method’s status, including a failed `_DOD` or `_DSM`. A guest without those methods can therefore produce a real byte-level difference. `consoleMemSize` is a weaker candidate because the guest selected another adapter as boot VGA. [stock acpi_common.c:1131](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/acpi_common.c:1131) · [Rust ACPI encoding:8](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:8) · [serial:306](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:306)
5. **A later-used WPR/FMC/LibOS region or DMA mapping.** Compare PMU reservation, actual FB-derived heap size, DMA targets and referenced buffers. A generic pre-scrub heap-clamp theory ranks low: stock’s GB202-family WPR path explicitly passes `(0,0)` to disable that limit. The existing offline oracle checked LibOS 3’s nine descriptors and `RMARGS`, and live queue traffic supports the basic mapping. Neither verifies every runtime address. [stock kernel_gsp_gh100.c:351](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:351) · [Rust FMC targets:2519](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2519) · [offline oracle:29](/mnt/6tb/nvdriver/reports/oracle-gsp-595.json:29)
tokens used
202,522
**Attempt 2 reached GSP-RM, and GSP-RM returned `NV_ERR_INVALID_STATE`.** The FSP response, status-queue delivery, and host handling of `INIT_DONE` all worked. The status does not identify a rejected input or prove that GSP consumed both command payloads intact. The strongest concrete input mismatch is the PCIe platform state in `GspSystemInfo`. The proposed oracle can capture the two usual init requests, but its decoder can report success with their bytes missing. [Attempt 2 serial log:573](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:573) · [stock kernel_gsp.c:6105](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:6105)

| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| High | **The report overstates what the trace proves.** The host submitted two commands. The reported GSP read pointer is cached. Six RX records arrived, but only the last four function IDs survived. Attempt 1’s alleged version rejection is also unproven: attempt 2’s `0x03000000` matches the old expected version. | [serial:580](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:580) · [gsp_msgq.rs:390](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:390) · [gsp_rpc.rs:11](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_rpc.rs:11) | Capture the live shared command read pointer, all six RX headers, `rpc_result_private`, and bounded print payloads. Stock routes `UCODE_LIBOS_PRINT` by engine to the PMU decoder. [stock kernel_gsp.c:1139](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1139) |
| High | **The q35 guest presents a materially different PCI device.** Linux enumerated the GPU as *conventional PCI*, with BAR0/1/3 assigned. Audio appeared separately at `00:04.0`. Stock explicitly tolerates a missing upstream port under a hypervisor and sets `upstreamAddressValid=1` even with a null port handle. Rust sends zero. | [serial:253](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:253) · [stock chipset_pcie.c:1209](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1209) · [gsp_sysinfo_595.rs:283](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:283) | Keep the original topology for the stock control. Record the guest capability chain, BARs, IRQ mode and actual `INIT_DONE` result. A subsequent controlled root-port comparison can isolate topology. QEMU’s VFIO code can suppress a legacy endpoint’s PCIe capability on the root bus. [QEMU pci.c:2096](https://github.com/qemu/qemu/blob/v10.2.0/hw/vfio/pci.c#L2096) |
| High | **The TX byte offset is correct, but “as sent” is too strong.** In this non-CC path the patch dumps the logical message after checksum, before slot copies and submission. Payload begins at `0x50` (`0x30 + 0x20`). A multi-slot message is covered through `msgLen`. A `0x47` continuation is a separate record, and retries or later boots share the six-record counter. | [patch:39](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:39) · [stock message_queue_cpu.c:470](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:470) · [stock rpc.c:2115](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/vgpu/rpc.c:2115) | Tag GPU, boot attempt, element sequence and submission result. Capture both init functions and their continuations through completion. Buffer the dump for printing after the timed boot path. |
| High | **`oracle_diff.py` accepts incomplete evidence.** An in-memory test with all 32 system-info dump lines missing and only one WPR line returned exit **0** and printed zero-valued fields. The parser also ignores continuations and trusts registry counts, offsets and terminators. | [oracle_diff.py:77](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:77) · [oracle_diff.py:128](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:128) · [oracle_diff.py:148](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:148) | Require both init RPCs, complete consistent chunks, matching wire headers and lengths, all 256 WPR bytes, and a recorded boot outcome. Reassemble continuation payloads to the declared table size before decoding. |
| High | **The tool does not compare the actual two drivers’ inputs.** `OURS_SET` hides wrong nonzero values and missing bits in `clPdbProperties`. WPR is printed as stock-only `u64`s. The patch omits FMC parameters, LibOS descriptors and `RMARGS`, and samples WPR before stock can set a retry flag. | [oracle_diff.py:67](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:67) · [oracle_diff.py:164](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:164) · [patch:5](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:5) · [stock kernel_gsp.c:4742](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4742) | Capture both drivers at equivalent handoff points. Compare fields and bits, checking DMA addresses by target, alignment, size and referenced allocation. |
| Medium | **The registry wire layout is correct.** The table has an 8-byte header and 16-byte entries. DWORD type is 1, data is inline, and length is 4. Rust’s 39 entries total 1,454 bytes and fit one slot. The decoder masks any DWORD value for `RMSecBusResetEnable`, although Rust and stock Unix initialization both write **1**. Its dictionary comparison also loses duplicate-key precedence and ordering. | [stock registry.c:578](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/unix/src/registry.c:578) · [stock osinit.c:2751](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/unix/src/osinit.c:2751) · [gsp_registry_595.rs:108](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_registry_595.rs:108) · [oracle_diff.py:114](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:114) | Compare the ordered entries, including type, length, value and duplicates. Rank registry content low for this plain `insmod` guest. |
| Medium | **The guest image is suitable for a first open, but `OPEN_FAIL` is ambiguous.** I verified the archive has static BusyBox, `/dev/console`, matching module vermagic, and the same firmware digest as the attempt image. GB202 uses `gsp_ga10x.bin`. A blocking GPU-node open reaches `rm_init_adapter` with `nvidia.ko` alone. The script finds the BDF but assumes minor 0, then collapses probe, node, open and timeout failures into one verdict. | [guest init:40](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_oracle_initramfs.sh:40) · [stock nv-firmware.h:98](/home/darask/src/open-gpu-kernel-modules-595.99.02/kernel-open/common/inc/nv-firmware.h:98) · [stock nv.c:1529](/home/darask/src/open-gpu-kernel-modules-595.99.02/kernel-open/nvidia/nv.c:1529) · [stock nv-procfs.c:158](/home/darask/src/open-gpu-kernel-modules-595.99.02/kernel-open/nvidia/nv-procfs.c:158) | Verify the bound driver and BDF-specific minor. Emit distinct failure stages and the stock RX result. Preserve full guest dmesg and host VFIO/IOMMU errors. Modeset, UVM and a prior control-node open are unnecessary here. |
| High | **Close and guest poweroff do not establish safe physical teardown.** The report prescribes sysfs reset and stock rebind after an unconfirmed halt. A readable PCI header cannot establish that GSP stopped DMA. The documented reset procedure also conflicts with the explicit geodd03 rule if reused there. | [analysis:53](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-2-analysis.md:53) · [attempt 1 analysis:70](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-1-analysis.md:70) · [AGENTS.md:64](/mnt/6tb/nvdriver/AGENTS.md:64) | Record stock unload/halt separately from open success. Treat a timeout or missing teardown evidence as an unknown device state and retain VFIO isolation pending operator recovery. |

**Top five `INVALID_STATE` suspects**, ranked by diagnostic priority. The firmware-side failing check remains unidentified.

1. **Inconsistent PCIe platform policy in `GspSystemInfo`.** Rust sends `clPdbProperties=1`. Stock defaults chipset I/O coherency on and serializes it at **bit 32**. On its PCIe passthrough path it also sets no-snoop-not-capable at **bit 17**. Rust’s unused coherency constant says bit 31. Together with the upstream-valid discrepancy, these are stronger candidates than copying q35 chipset IDs: stock can explicitly suppress host-bridge detection in an HVM guest. [Rust encoder:269](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:269) · [stock chipset.c:58](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset.c:58) · [stock bit ordering:738](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset.c:738) · [stock passthrough policy:998](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:998) · [stock gpu.c:4848](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gpu.c:4848)
2. **Guest PCIe capability exposure versus the physical GB202.** Rust sources link capability and FLR from Linux PCIe helpers. Stock uses its bus-register path for link capability and fixed configuration offsets for FLR and VF capability data. Zero enabled VFs does not establish zero *total* VFs. Conversely, stock tolerates unavailable requester atomics, so a zero atomics mask alone is weak evidence. [pci_adapter.c:646](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:646) · [stock link capability:1296](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/kernel_bif.c:1296) · [stock VF probe:1274](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:1274) · [stock atomics fallback:631](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:631)
3. **PMU or board initialization state, including state carried across attempts.** The last three pre-failure events use the PMU print mechanism. They could be routine or contain the first failure. FSP accepting COT establishes an earlier milestone. Equivalent starting power/reset state matters even if stock returns the same `0x40`. [serial:583](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:583) · [stock PMU handler:1142](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1142)
4. **ACPI cache semantics.** Rust supplies an entirely invalid cache. Stock marks the cache valid and records each method’s status, including a failed `_DOD` or `_DSM`. A guest without those methods can therefore produce a real byte-level difference. `consoleMemSize` is a weaker candidate because the guest selected another adapter as boot VGA. [stock acpi_common.c:1131](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/acpi_common.c:1131) · [Rust ACPI encoding:8](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:8) · [serial:306](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:306)
5. **A later-used WPR/FMC/LibOS region or DMA mapping.** Compare PMU reservation, actual FB-derived heap size, DMA targets and referenced buffers. A generic pre-scrub heap-clamp theory ranks low: stock’s GB202-family WPR path explicitly passes `(0,0)` to disable that limit. The existing offline oracle checked LibOS 3’s nine descriptors and `RMARGS`, and live queue traffic supports the basic mapping. Neither verifies every runtime address. [stock kernel_gsp_gh100.c:351](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:351) · [Rust FMC targets:2519](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2519) · [offline oracle:29](/mnt/6tb/nvdriver/reports/oracle-gsp-595.json:29)
     1	//! `GspSystemInfo` for the 595.99.02 `GSP_SET_SYSTEM_INFO` init RPC (`0x48`).
     2	//!
     3	//! Source of truth: `src/nvidia/inc/kernel/gpu/gsp/gsp_static_config.h` (layout, 0x3b0
     4	//! bytes, offsets checked by `tools/oracle_gsp_595.py`) and `_kgspPrepareSystemInfo` /
     5	//! `clSyncWithGsp_IMPL` in 595 (what stock fills). The 580 encoder in `gsp_rpc` has a
     6	//! different layout and must not be used for R595.
     7	//!
     8	//! `acpiMethodData` (0xa0..0x344) is left zero, i.e. `bValid = NV_FALSE`: this driver does
     9	//! not evaluate ACPI `_DOD`/`_DSM` methods, so GSP-RM sees no cached ACPI data.
    10	
    11	/// `sizeof(GspSystemInfo)` in 595.99.02.
    12	pub const GSP_SYSTEM_INFO_595_BYTES: usize = 0x3b0;
    13	
    14	/// `BUSINFO` (`g_chipset_nvoc.h`), 10 bytes, 2-byte aligned.
    15	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    16	pub struct BusInfo {
    17	    pub device_id: u16,
    18	    pub vendor_id: u16,
    19	    pub subdevice_id: u16,
    20	    pub subvendor_id: u16,
    21	    pub revision_id: u8,
    22	}
    23	
    24	/// `GSP_VF_INFO` (SR-IOV), all zero when SR-IOV is off.
    25	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    26	pub struct GspVfInfo {
    27	    pub total_vfs: u32,
    28	    pub first_vf_offset: u32,
    29	    pub first_vf_bar0: u64,
    30	    pub first_vf_bar1: u64,
    31	    pub first_vf_bar2: u64,
    32	    pub b64bit_bar0: bool,
    33	    pub b64bit_bar1: bool,
    34	    pub b64bit_bar2: bool,
    35	}
    36	
    37	/// Bit positions of `clPdbProperties`: the `CL_SYNC_PDB` order of 595.99.02
    38	/// `clSyncWithGsp_IMPL` (`chipset.c`), which added `WAR_4802761_ENABLED` at 10 (Codex r20:
    39	/// the 580-era 26/30/31 were stale).
    40	pub mod cl_pdb {
    41	    pub const PCIE_CONFIG_ACCESSIBLE: u32 = 0;
    42	    pub const IS_CHIPSET_IN_ASPM_POR_LIST: u32 = 7;
    43	    pub const ASPM_L1_UPSTREAM_PORT_SUPPORTED: u32 = 13;
    44	    pub const NOSNOOP_NOT_CAPABLE: u32 = 17;
    45	    pub const UPSTREAM_LTR_SUPPORTED: u32 = 27;
    46	    pub const UNSUPPORTED_CHIPSET: u32 = 31;
    47	    pub const IS_CHIPSET_IO_COHERENT: u32 = 32;
    48	}
    49	
    50	/// Every scalar `GspSystemInfo` field stock 595 fills; anything not listed is zero.
    51	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    52	pub struct GspSystemInfo595 {
    53	    pub gpu_phys_addr: u64,                           // 0x00 BAR0 bus address
    54	    pub gpu_phys_fb_addr: u64,                        // 0x08 BAR1
    55	    pub gpu_phys_inst_addr: u64,                      // 0x10 BAR2/3
    56	    pub gpu_phys_io_addr: u64,                        // 0x18
    57	    pub nv_domain_bus_device_func: u64,               // 0x20 gpuEncodeDomainBusDevice
    58	    pub sim_access_buf_phys_addr: u64,                // 0x28 simulation only
    59	    pub notify_op_shared_surface_phys_addr: u64,      // 0x30
    60	    pub pcie_atomics_op_mask: u64,                    // 0x38
    61	    pub console_mem_size: u64,                        // 0x40
    62	    pub max_user_va: u64,                             // 0x48
    63	    pub pci_config_mirror_base: u32,                  // 0x50 (Blackwell: none)
    64	    pub pci_config_mirror_size: u32,                  // 0x54
    65	    pub pci_device_id: u32,                           // 0x58 (device << 16) | vendor
    66	    pub pci_sub_device_id: u32,                       // 0x5c (subdevice << 16) | subvendor
    67	    pub pci_revision_id: u32,                         // 0x60
    68	    pub pcie_atomics_cpl_device_cap_mask: u32,        // 0x64
    69	    pub oor_arch: u8,                                 // 0x68
    70	    pub cl_pdb_properties: u64,                       // 0x70
    71	    pub chipset: u32,                                 // 0x78
    72	    pub gpu_behind_bridge: bool,                      // 0x7c
    73	    pub flr_supported: bool,                          // 0x7d
    74	    pub b64b_bar0_supported: bool,                    // 0x7e
    75	    pub mnoc_available: bool,                         // 0x7f
    76	    pub chipset_l1ss_enable: u32,                     // 0x80
    77	    pub upstream_l0s_unsupported: bool,               // 0x84
    78	    pub upstream_l1_unsupported: bool,                // 0x85
    79	    pub upstream_l1_por_supported: bool,              // 0x86
    80	    pub upstream_l1_por_mobile_only: bool,            // 0x87
    81	    pub system_has_mux: bool,                         // 0x88
    82	    pub upstream_address_valid: u8,                   // 0x89
    83	    pub fhb_bus_info: BusInfo,                        // 0x8a
    84	    pub chipset_id_info: BusInfo,                     // 0x94
    85	    pub hypervisor_type: u32,                         // 0x344
    86	    pub virtual_config_bits: u16,                     // 0x348
    87	    pub is_passthru: bool,                            // 0x34a
    88	    pub sys_timer_offset_ns: u64,                     // 0x350
    89	    pub vf_info: GspVfInfo,                           // 0x358
    90	    pub is_primary: bool,                             // 0x380
    91	    pub unix_hdmi_frl_compliance: bool,               // 0x381
    92	    pub is_grid_build: bool,                          // 0x382
    93	    pub pcie_link_cap: u32,                           // 0x384 pcieConfigReg.linkCap
    94	    pub grid_build_csp: u32,                          // 0x388
    95	    pub preserve_video_memory_allocations: bool,      // 0x38c
    96	    pub tdr_event_supported: bool,                    // 0x38d
    97	    pub feature_stretch_vblank_capable: bool,         // 0x38e
    98	    pub enable_dynamic_granularity_page_arrays: bool, // 0x38f
    99	    pub clock_boost_supported: bool,                  // 0x390
   100	    pub host_page_size: u64,                          // 0x398
   101	    pub is_cmc_based_hws: bool,                       // 0x3a0
   102	    pub gsp_nocat_enabled: bool,                      // 0x3a1
   103	    pub s0ix_support: bool,                           // 0x3a2
   104	    pub window_channel_always_mapped: bool,           // 0x3a3
   105	    pub pcie_power_control_value: u32,                // 0x3a4
   106	    pub pcie_power_control_present: bool,             // 0x3a8
   107	    pub pf0_device_control2_reg: u32,                 // 0x3ac
   108	}
   109	
   110	fn w16(o: &mut [u8], at: usize, v: u16) {
   111	    o[at..at + 2].copy_from_slice(&v.to_le_bytes());
   112	}
   113	fn w32(o: &mut [u8], at: usize, v: u32) {
   114	    o[at..at + 4].copy_from_slice(&v.to_le_bytes());
   115	}
   116	fn w64(o: &mut [u8], at: usize, v: u64) {
   117	    o[at..at + 8].copy_from_slice(&v.to_le_bytes());
   118	}
   119	
   120	fn bus_info(o: &mut [u8], at: usize, b: &BusInfo) {
   121	    w16(o, at, b.device_id);
   122	    w16(o, at + 2, b.vendor_id);
   123	    w16(o, at + 4, b.subdevice_id);
   124	    w16(o, at + 6, b.subvendor_id);
   125	    o[at + 8] = b.revision_id;
   126	}
   127	
   128	impl GspSystemInfo595 {
   129	    /// Writes the whole 0x3b0-byte structure (padding and ACPI data zeroed). Returns the
   130	    /// byte count, `None` if `out` is too small.
   131	    pub fn encode(&self, out: &mut [u8]) -> Option<usize> {
   132	        let o = out.get_mut(..GSP_SYSTEM_INFO_595_BYTES)?;
   133	        crate::gpu::gsp_queues::zero_bytes_novec(o);
   134	        w64(o, 0x00, self.gpu_phys_addr);
   135	        w64(o, 0x08, self.gpu_phys_fb_addr);
   136	        w64(o, 0x10, self.gpu_phys_inst_addr);
   137	        w64(o, 0x18, self.gpu_phys_io_addr);
   138	        w64(o, 0x20, self.nv_domain_bus_device_func);
   139	        w64(o, 0x28, self.sim_access_buf_phys_addr);
   140	        w64(o, 0x30, self.notify_op_shared_surface_phys_addr);
   141	        w64(o, 0x38, self.pcie_atomics_op_mask);
   142	        w64(o, 0x40, self.console_mem_size);
   143	        w64(o, 0x48, self.max_user_va);
   144	        w32(o, 0x50, self.pci_config_mirror_base);
   145	        w32(o, 0x54, self.pci_config_mirror_size);
   146	        w32(o, 0x58, self.pci_device_id);
   147	        w32(o, 0x5c, self.pci_sub_device_id);
   148	        w32(o, 0x60, self.pci_revision_id);
   149	        w32(o, 0x64, self.pcie_atomics_cpl_device_cap_mask);
   150	        o[0x68] = self.oor_arch;
   151	        w64(o, 0x70, self.cl_pdb_properties);
   152	        w32(o, 0x78, self.chipset);
   153	        o[0x7c] = self.gpu_behind_bridge as u8;
   154	        o[0x7d] = self.flr_supported as u8;
   155	        o[0x7e] = self.b64b_bar0_supported as u8;
   156	        o[0x7f] = self.mnoc_available as u8;
   157	        w32(o, 0x80, self.chipset_l1ss_enable);
   158	        o[0x84] = self.upstream_l0s_unsupported as u8;
   159	        o[0x85] = self.upstream_l1_unsupported as u8;
   160	        o[0x86] = self.upstream_l1_por_supported as u8;
   161	        o[0x87] = self.upstream_l1_por_mobile_only as u8;
   162	        o[0x88] = self.system_has_mux as u8;
   163	        o[0x89] = self.upstream_address_valid;
   164	        bus_info(o, 0x8a, &self.fhb_bus_info);
   165	        bus_info(o, 0x94, &self.chipset_id_info);
   166	        w32(o, 0x344, self.hypervisor_type);
   167	        w16(o, 0x348, self.virtual_config_bits);
   168	        o[0x34a] = self.is_passthru as u8;
   169	        w64(o, 0x350, self.sys_timer_offset_ns);
   170	        let vf = &self.vf_info;
   171	        w32(o, 0x358, vf.total_vfs);
   172	        w32(o, 0x35c, vf.first_vf_offset);
   173	        w64(o, 0x360, vf.first_vf_bar0);
   174	        w64(o, 0x368, vf.first_vf_bar1);
   175	        w64(o, 0x370, vf.first_vf_bar2);
   176	        o[0x378] = vf.b64bit_bar0 as u8;
   177	        o[0x379] = vf.b64bit_bar1 as u8;
   178	        o[0x37a] = vf.b64bit_bar2 as u8;
   179	        o[0x380] = self.is_primary as u8;
   180	        o[0x381] = self.unix_hdmi_frl_compliance as u8;
   181	        o[0x382] = self.is_grid_build as u8;
   182	        w32(o, 0x384, self.pcie_link_cap);
   183	        w32(o, 0x388, self.grid_build_csp);
   184	        o[0x38c] = self.preserve_video_memory_allocations as u8;
   185	        o[0x38d] = self.tdr_event_supported as u8;
   186	        o[0x38e] = self.feature_stretch_vblank_capable as u8;
   187	        o[0x38f] = self.enable_dynamic_granularity_page_arrays as u8;
   188	        o[0x390] = self.clock_boost_supported as u8;
   189	        w64(o, 0x398, self.host_page_size);
   190	        o[0x3a0] = self.is_cmc_based_hws as u8;
   191	        o[0x3a1] = self.gsp_nocat_enabled as u8;
   192	        o[0x3a2] = self.s0ix_support as u8;
   193	        o[0x3a3] = self.window_channel_always_mapped as u8;
   194	        w32(o, 0x3a4, self.pcie_power_control_value);
   195	        o[0x3a8] = self.pcie_power_control_present as u8;
   196	        w32(o, 0x3ac, self.pf0_device_control2_reg);
   197	        Some(GSP_SYSTEM_INFO_595_BYTES)
   198	    }
   199	}
   200	
   201	/// `gpuEncodeDomainBusDevice` (`g_gpu_nvoc.h`: `NVGPU_BUSDEVICE_DOMAIN 63:32`, `_BUS 15:8`,
   202	/// `_DEVICE 7:0`), fed from `nv_encode_pci_info` with the PCI *slot* (no function bits).
   203	pub const fn encode_domain_bus_device(domain: u32, bus: u8, slot: u8) -> u64 {
   204	    ((domain as u64) << 32) | ((bus as u64) << 8) | slot as u64
   205	}
   206	
   207	/// What the host knows about the GPU's PCI function, as stock reads it at attach time.
   208	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   209	pub struct HostPciInfo {
   210	    /// CPU physical addresses of NV BAR0 (regs), BAR1 (FB) and BAR2 (IMEM: OS BAR 3 for
   211	    /// 64-bit BARs), as `nv->bars[NV_GPU_BAR_INDEX_*].cpu_address`.
   212	    pub bar0: u64,
   213	    pub bar1: u64,
   214	    pub bar2: u64,
   215	    pub bar0_is_64bit: bool,
   216	    pub domain: u32,
   217	    pub bus: u8,
   218	    pub slot: u8,
   219	    pub vendor_id: u16,
   220	    pub device_id: u16,
   221	    pub subsystem_vendor_id: u16,
   222	    pub subsystem_id: u16,
   223	    pub revision_id: u8,
   224	    /// PCIe capability `LNKCAP` (`kbifCacheLinkCap`) and `DEVCTL2` (`pf0DeviceControl2Reg`).
   225	    pub link_cap: u32,
   226	    pub device_control2: u32,
   227	    pub flr_supported: bool,
   228	    /// The VGA/boot device (`PDB_PROP_GPU_PRIMARY_DEVICE`).
   229	    pub is_primary: bool,
   230	    /// Running as a KVM guest with the GPU passed through (`bIsPassthru`, KVM type).
   231	    pub kvm_passthrough_guest: bool,
   232	    /// `TASK_SIZE` (`os_get_max_user_va`) and `PAGE_SIZE`.
   233	    pub max_user_va: u64,
   234	    pub host_page_size: u64,
   235	    /// `NVreg_PreserveVideoMemoryAllocations != 0` resolved by the caller.
   236	    pub preserve_video_memory_allocations: bool,
   237	}
   238	
   239	/// `OOR_ARCH_X86_64` (`g_gpu_nvoc.h`).
   240	pub const OOR_ARCH_X86_64: u8 = 0;
   241	/// `HYPERVISOR_TYPE` (`nv-hypervisor.h`).
   242	pub const OS_HYPERVISOR_KVM: u32 = 3;
   243	pub const OS_HYPERVISOR_UNKNOWN: u32 = 4;
   244	
   245	impl GspSystemInfo595 {
   246	    /// `_kgspPrepareSystemInfo` for an x86-64 Linux host, from what the host can read
   247	    /// directly. Left at zero, unlike stock, because they need RM's chipset/BIF/ACPI
   248	    /// tables: `clPdbProperties` beyond `PCIE_CONFIG_ACCESSIBLE`, `Chipset`, `FHBBusInfo`,
   249	    /// `chipsetIDInfo`, `chipsetL1ssEnable`, the upstream-port ASPM flags,
   250	    /// `pcieAtomicsOpMask`/`CplDeviceCapMask`, `pciePowerControl*`, `acpiMethodData`,
   251	    /// `consoleMemSize`, `bEnableDynamicGranularityPageArrays`,
   252	    /// `bTdrEventSupported`. Blackwell has no PCI config mirror (`kbifGetPciConfigSpacePriMirror`
   253	    /// returns `NV_ERR_NO_SUCH_DOMAIN`), SR-IOV and simulation are off. `sysTimerOffsetNs`
   254	    /// is patched in at boot (`SYS_TIMER_OFFSET_NS_OFFSET`), as stock sets it after GFW boot.
   255	    pub fn for_host(h: &HostPciInfo) -> Self {
   256	        Self {
   257	            gpu_phys_addr: h.bar0,
   258	            gpu_phys_fb_addr: h.bar1,
   259	            // gpumgrAttachGpu: no IMEM BAR → the BAR0 PRAMIN window.
   260	            gpu_phys_inst_addr: if h.bar2 != 0 {
   261	                h.bar2
   262	            } else {
   263	                h.bar0 + 0x70_0000
   264	            },
   265	            nv_domain_bus_device_func: encode_domain_bus_device(h.domain, h.bus, h.slot),
   266	            max_user_va: h.max_user_va,
   267	            pci_device_id: (u32::from(h.device_id) << 16) | u32::from(h.vendor_id),
   268	            pci_sub_device_id: (u32::from(h.subsystem_id) << 16) | u32::from(h.subsystem_vendor_id),
   269	            pci_revision_id: h.revision_id.into(),
   270	            oor_arch: OOR_ARCH_X86_64,
   271	            // `clConstruct_IMPL` sets IO coherency by default (only Tegra clears it);
   272	            // `objClInitPcieChipset`'s caller sets NOSNOOP_NOT_CAPABLE under passthrough.
   273	            cl_pdb_properties: (1 << cl_pdb::PCIE_CONFIG_ACCESSIBLE)
   274	                | (1 << cl_pdb::IS_CHIPSET_IO_COHERENT)
   275	                | if h.kvm_passthrough_guest {
   276	                    1 << cl_pdb::NOSNOOP_NOT_CAPABLE
   277	                } else {
   278	                    0
   279	                },
   280	            // `objClInitGpuPortData`: valid either for the found upstream port or, when none
   281	            // is found (hypervisor), for the assumed 0:0.0.
   282	            upstream_address_valid: 1,
   283	            flr_supported: h.flr_supported,
   284	            b64b_bar0_supported: h.bar0_is_64bit,
   285	            hypervisor_type: if h.kvm_passthrough_guest {
   286	                OS_HYPERVISOR_KVM
   287	            } else {
   288	                OS_HYPERVISOR_UNKNOWN
   289	            },
   290	            is_passthru: h.kvm_passthrough_guest,
   291	            is_primary: h.is_primary,
   292	            pcie_link_cap: h.link_cap,
   293	            preserve_video_memory_allocations: h.preserve_video_memory_allocations,
   294	            host_page_size: h.host_page_size,
   295	            pf0_device_control2_reg: h.device_control2,
   296	            ..Self::default()
   297	        }
   298	    }
   299	}
   300	
   301	/// Byte offset of `bClockBoostSupported`, for setting it after the FSP capability query
   302	/// (which runs once registers are reachable, after the payload was built).
   303	pub const CLOCK_BOOST_SUPPORTED_OFFSET: usize = 0x390;
   304	
   305	/// Byte offset of `sysTimerOffsetNs` (u64, little-endian), set from
   306	/// `gsp_boot_gb20x::gb20x_set_current_time` once registers are reachable.
   307	pub const SYS_TIMER_OFFSET_NS_OFFSET: usize = 0x350;
   308	
   309	#[cfg(test)]
   310	mod tests;

 succeeded in 0ms:
     1	diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c
     2	--- /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c	2026-12-02 10:56:46.108273755 +0900
     3	+++ src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c	2026-12-04 12:38:06.726114608 +0900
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
    29	@@ -6109,6 +6127,9 @@
    30	     // Now check if RPC really succeeded (NV_VGPU_MSG_RESULT_* are defined to
    31	     // equivalent NV_STATUS codes in RM).
    32	     //
    33	+    // NVORACLE: the INIT_DONE verdict GSP-RM gave stock. Diagnostic build only.
    34	+    NV_PRINTF(LEVEL_ERROR, "NVORACLE initdone result 0x%x private 0x%x\n",
    35	+              RPC_HDR->rpc_result, RPC_HDR->rpc_result_private);
    36	     NV_ASSERT_OK_OR_RETURN(RPC_HDR->rpc_result);
    37	 
    38	     pGpu->gspRmInitialized = NV_TRUE;
    39	diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c
    40	--- /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c	2026-12-02 10:56:46.108273755 +0900
    41	+++ src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c	2026-12-04 12:38:06.726105181 +0900
    42	@@ -530,6 +530,34 @@
    43	         *pData = 0xFFFFFFFF;
    44	     }
    45	 
    46	+    // NVORACLE: dump the first command-queue messages (init RPCs) as sent, for a byte
    47	+    // diff against nvidia-driver-rs. Diagnostic build only.
    48	+    {
    49	+        static NvU32 nvOracleSent = 0;
    50	+        NvU32 fn = pCQE->rpc.function;
    51	+        // Init RPCs only (GSP_SET_SYSTEM_INFO, SET_REGISTRY, CONTINUATION_RECORD), bounded.
    52	+        if ((fn == 0x48 || fn == 0x49 || fn == 0x47) && nvOracleSent < 16)
    53	+        {
    54	+            NvU32 off, j;
    55	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE tx %u len %u fn 0x%x seq %u gpu %x\n", nvOracleSent,
    56	+                      msgLen, fn, pCQE->seqNum, pGpu->gpuInstance);
    57	+            for (off = 0; off < msgLen; off += 32)
    58	+            {
    59	+                char line[32 * 2 + 1];
    60	+                for (j = 0; j < 32; j++)
    61	+                {
    62	+                    static const char hx[] = "0123456789abcdef";
    63	+                    NvU8 b = (off + j < msgLen) ? pSrc[off + j] : 0;
    64	+                    line[2 * j] = hx[b >> 4];
    65	+                    line[2 * j + 1] = hx[b & 15];
    66	+                }
    67	+                line[64] = 0;
    68	+                NV_PRINTF(LEVEL_ERROR, "NVORACLE %u %05x %s\n", nvOracleSent, off, line);
    69	+            }
    70	+            nvOracleSent++;
    71	+        }
    72	+    }
    73	+
    74	     for (i = 0; i < pCQE->elemCount; i++)
    75	     {
    76	         NvU32 timeoutFlags = 0;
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
    13	#   GB202_ORACLE_STAGE=open_fail|open_timeout|probe|insmod|no_gpu   where it stopped;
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
    52	    hexdump -C /sys/bus/pci/devices/$bdf/config
    53	    cat /sys/bus/pci/devices/$bdf/resource
    54	    echo GB202_ORACLE_CONFIG_END
    55	    if ! insmod /nvidia.ko; then
    56	        stage=insmod
    57	    else
    58	        drv=$(basename "$(readlink /sys/bus/pci/devices/$bdf/driver)" 2>/dev/null)
    59	        # The stock minor of this BDF (/proc/driver/nvidia/gpus/<bdf>/information).
    60	        minor=$(sed -n 's/^Device Minor: *//p' /proc/driver/nvidia/gpus/$bdf/information 2>/dev/null)
    61	        echo GB202_ORACLE_BOUND driver=$drv minor=$minor
    62	        if [ "$drv" != nvidia ] || [ -z "$minor" ]; then
    63	            stage=probe
    64	        else
    65	            [ -e /dev/nvidiactl ] || mknod /dev/nvidiactl c 195 255
    66	            [ -e /dev/nvidia$minor ] || mknod /dev/nvidia$minor c 195 $minor
    67	            # One open: stock RmInitAdapter boots GSP-RM; the close lets stock tear down.
    68	            timeout 180 sh -c "exec 3</dev/nvidia$minor; exec 3<&-"; rc=$?
    69	            echo GB202_ORACLE_OPEN_RC=$rc
    70	            if [ $rc -eq 0 ]; then stage=open_ok; elif [ $rc -eq 143 ]; then stage=open_timeout; else stage=open_fail; fi
    71	            sleep 2
    72	            # Teardown evidence, separate from the open verdict.
    73	            if rmmod nvidia; then echo GB202_ORACLE_RMMOD_OK; else echo GB202_ORACLE_RMMOD_FAIL; fi
    74	        fi
    75	    fi
    76	fi
    77	echo GB202_ORACLE_DMESG_BEGIN
    78	dmesg
    79	echo GB202_ORACLE_DMESG_END
    80	echo GB202_ORACLE_STAGE=$stage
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
    92	rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
    93	echo "built $OUT/initramfs.cpio.gz (oracle module $(cat "$OUT/module.sha256"))"

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_sysinfo_595.rs | sed -n '37,50p;210,345p'; grep -nE 'for_host|sysinfo\\.' src/nvidia/kernel/gsp_bringup.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    37	/// Bit positions of `clPdbProperties`: the `CL_SYNC_PDB` order of 595.99.02
    38	/// `clSyncWithGsp_IMPL` (`chipset.c`), which added `WAR_4802761_ENABLED` at 10 (Codex r20:
    39	/// the 580-era 26/30/31 were stale).
    40	pub mod cl_pdb {
    41	    pub const PCIE_CONFIG_ACCESSIBLE: u32 = 0;
    42	    pub const IS_CHIPSET_IN_ASPM_POR_LIST: u32 = 7;
    43	    pub const ASPM_L1_UPSTREAM_PORT_SUPPORTED: u32 = 13;
    44	    pub const NOSNOOP_NOT_CAPABLE: u32 = 17;
    45	    pub const UPSTREAM_LTR_SUPPORTED: u32 = 27;
    46	    pub const UNSUPPORTED_CHIPSET: u32 = 31;
    47	    pub const IS_CHIPSET_IO_COHERENT: u32 = 32;
    48	}
    49	
    50	/// Every scalar `GspSystemInfo` field stock 595 fills; anything not listed is zero.
   210	    /// CPU physical addresses of NV BAR0 (regs), BAR1 (FB) and BAR2 (IMEM: OS BAR 3 for
   211	    /// 64-bit BARs), as `nv->bars[NV_GPU_BAR_INDEX_*].cpu_address`.
   212	    pub bar0: u64,
   213	    pub bar1: u64,
   214	    pub bar2: u64,
   215	    pub bar0_is_64bit: bool,
   216	    pub domain: u32,
   217	    pub bus: u8,
   218	    pub slot: u8,
   219	    pub vendor_id: u16,
   220	    pub device_id: u16,
   221	    pub subsystem_vendor_id: u16,
   222	    pub subsystem_id: u16,
   223	    pub revision_id: u8,
   224	    /// PCIe capability `LNKCAP` (`kbifCacheLinkCap`) and `DEVCTL2` (`pf0DeviceControl2Reg`).
   225	    pub link_cap: u32,
   226	    pub device_control2: u32,
   227	    pub flr_supported: bool,
   228	    /// The VGA/boot device (`PDB_PROP_GPU_PRIMARY_DEVICE`).
   229	    pub is_primary: bool,
   230	    /// Running as a KVM guest with the GPU passed through (`bIsPassthru`, KVM type).
   231	    pub kvm_passthrough_guest: bool,
   232	    /// `TASK_SIZE` (`os_get_max_user_va`) and `PAGE_SIZE`.
   233	    pub max_user_va: u64,
   234	    pub host_page_size: u64,
   235	    /// `NVreg_PreserveVideoMemoryAllocations != 0` resolved by the caller.
   236	    pub preserve_video_memory_allocations: bool,
   237	}
   238	
   239	/// `OOR_ARCH_X86_64` (`g_gpu_nvoc.h`).
   240	pub const OOR_ARCH_X86_64: u8 = 0;
   241	/// `HYPERVISOR_TYPE` (`nv-hypervisor.h`).
   242	pub const OS_HYPERVISOR_KVM: u32 = 3;
   243	pub const OS_HYPERVISOR_UNKNOWN: u32 = 4;
   244	
   245	impl GspSystemInfo595 {
   246	    /// `_kgspPrepareSystemInfo` for an x86-64 Linux host, from what the host can read
   247	    /// directly. Left at zero, unlike stock, because they need RM's chipset/BIF/ACPI
   248	    /// tables: `clPdbProperties` beyond `PCIE_CONFIG_ACCESSIBLE`, `Chipset`, `FHBBusInfo`,
   249	    /// `chipsetIDInfo`, `chipsetL1ssEnable`, the upstream-port ASPM flags,
   250	    /// `pcieAtomicsOpMask`/`CplDeviceCapMask`, `pciePowerControl*`, `acpiMethodData`,
   251	    /// `consoleMemSize`, `bEnableDynamicGranularityPageArrays`,
   252	    /// `bTdrEventSupported`. Blackwell has no PCI config mirror (`kbifGetPciConfigSpacePriMirror`
   253	    /// returns `NV_ERR_NO_SUCH_DOMAIN`), SR-IOV and simulation are off. `sysTimerOffsetNs`
   254	    /// is patched in at boot (`SYS_TIMER_OFFSET_NS_OFFSET`), as stock sets it after GFW boot.
   255	    pub fn for_host(h: &HostPciInfo) -> Self {
   256	        Self {
   257	            gpu_phys_addr: h.bar0,
   258	            gpu_phys_fb_addr: h.bar1,
   259	            // gpumgrAttachGpu: no IMEM BAR → the BAR0 PRAMIN window.
   260	            gpu_phys_inst_addr: if h.bar2 != 0 {
   261	                h.bar2
   262	            } else {
   263	                h.bar0 + 0x70_0000
   264	            },
   265	            nv_domain_bus_device_func: encode_domain_bus_device(h.domain, h.bus, h.slot),
   266	            max_user_va: h.max_user_va,
   267	            pci_device_id: (u32::from(h.device_id) << 16) | u32::from(h.vendor_id),
   268	            pci_sub_device_id: (u32::from(h.subsystem_id) << 16) | u32::from(h.subsystem_vendor_id),
   269	            pci_revision_id: h.revision_id.into(),
   270	            oor_arch: OOR_ARCH_X86_64,
   271	            // `clConstruct_IMPL` sets IO coherency by default (only Tegra clears it);
   272	            // `objClInitPcieChipset`'s caller sets NOSNOOP_NOT_CAPABLE under passthrough.
   273	            cl_pdb_properties: (1 << cl_pdb::PCIE_CONFIG_ACCESSIBLE)
   274	                | (1 << cl_pdb::IS_CHIPSET_IO_COHERENT)
   275	                | if h.kvm_passthrough_guest {
   276	                    1 << cl_pdb::NOSNOOP_NOT_CAPABLE
   277	                } else {
   278	                    0
   279	                },
   280	            // `objClInitGpuPortData`: valid either for the found upstream port or, when none
   281	            // is found (hypervisor), for the assumed 0:0.0.
   282	            upstream_address_valid: 1,
   283	            flr_supported: h.flr_supported,
   284	            b64b_bar0_supported: h.bar0_is_64bit,
   285	            hypervisor_type: if h.kvm_passthrough_guest {
   286	                OS_HYPERVISOR_KVM
   287	            } else {
   288	                OS_HYPERVISOR_UNKNOWN
   289	            },
   290	            is_passthru: h.kvm_passthrough_guest,
   291	            is_primary: h.is_primary,
   292	            pcie_link_cap: h.link_cap,
   293	            preserve_video_memory_allocations: h.preserve_video_memory_allocations,
   294	            host_page_size: h.host_page_size,
   295	            pf0_device_control2_reg: h.device_control2,
   296	            ..Self::default()
   297	        }
   298	    }
   299	}
   300	
   301	/// Byte offset of `bClockBoostSupported`, for setting it after the FSP capability query
   302	/// (which runs once registers are reachable, after the payload was built).
   303	pub const CLOCK_BOOST_SUPPORTED_OFFSET: usize = 0x390;
   304	
   305	/// Byte offset of `sysTimerOffsetNs` (u64, little-endian), set from
   306	/// `gsp_boot_gb20x::gb20x_set_current_time` once registers are reachable.
   307	pub const SYS_TIMER_OFFSET_NS_OFFSET: usize = 0x350;
   308	
   309	#[cfg(test)]
   310	mod tests;
2417:    let mut info = gsp_sysinfo_595::GspSystemInfo595::for_host(&h);

exec
/bin/bash -lc 'nl -ba reports/blackwell-gb202-oracle-patch.diff; tail -17 reports/codex-review-r595-round20.md' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c
     2	--- /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c	2026-12-02 10:56:46.108273755 +0900
     3	+++ src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c	2026-12-04 12:38:06.726114608 +0900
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
    29	@@ -6109,6 +6127,9 @@
    30	     // Now check if RPC really succeeded (NV_VGPU_MSG_RESULT_* are defined to
    31	     // equivalent NV_STATUS codes in RM).
    32	     //
    33	+    // NVORACLE: the INIT_DONE verdict GSP-RM gave stock. Diagnostic build only.
    34	+    NV_PRINTF(LEVEL_ERROR, "NVORACLE initdone result 0x%x private 0x%x\n",
    35	+              RPC_HDR->rpc_result, RPC_HDR->rpc_result_private);
    36	     NV_ASSERT_OK_OR_RETURN(RPC_HDR->rpc_result);
    37	 
    38	     pGpu->gspRmInitialized = NV_TRUE;
    39	diff -ru /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c
    40	--- /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c	2026-12-02 10:56:46.108273755 +0900
    41	+++ src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c	2026-12-04 12:38:06.726105181 +0900
    42	@@ -530,6 +530,34 @@
    43	         *pData = 0xFFFFFFFF;
    44	     }
    45	 
    46	+    // NVORACLE: dump the first command-queue messages (init RPCs) as sent, for a byte
    47	+    // diff against nvidia-driver-rs. Diagnostic build only.
    48	+    {
    49	+        static NvU32 nvOracleSent = 0;
    50	+        NvU32 fn = pCQE->rpc.function;
    51	+        // Init RPCs only (GSP_SET_SYSTEM_INFO, SET_REGISTRY, CONTINUATION_RECORD), bounded.
    52	+        if ((fn == 0x48 || fn == 0x49 || fn == 0x47) && nvOracleSent < 16)
    53	+        {
    54	+            NvU32 off, j;
    55	+            NV_PRINTF(LEVEL_ERROR, "NVORACLE tx %u len %u fn 0x%x seq %u gpu %x\n", nvOracleSent,
    56	+                      msgLen, fn, pCQE->seqNum, pGpu->gpuInstance);
    57	+            for (off = 0; off < msgLen; off += 32)
    58	+            {
    59	+                char line[32 * 2 + 1];
    60	+                for (j = 0; j < 32; j++)
    61	+                {
    62	+                    static const char hx[] = "0123456789abcdef";
    63	+                    NvU8 b = (off + j < msgLen) ? pSrc[off + j] : 0;
    64	+                    line[2 * j] = hx[b >> 4];
    65	+                    line[2 * j + 1] = hx[b & 15];
    66	+                }
    67	+                line[64] = 0;
    68	+                NV_PRINTF(LEVEL_ERROR, "NVORACLE %u %05x %s\n", nvOracleSent, off, line);
    69	+            }
    70	+            nvOracleSent++;
    71	+        }
    72	+    }
    73	+
    74	     for (i = 0; i < pCQE->elemCount; i++)
    75	     {
    76	         NvU32 timeoutFlags = 0;
|---|---|---|---|
| High | **The report overstates what the trace proves.** The host submitted two commands. The reported GSP read pointer is cached. Six RX records arrived, but only the last four function IDs survived. Attempt 1’s alleged version rejection is also unproven: attempt 2’s `0x03000000` matches the old expected version. | [serial:580](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:580) · [gsp_msgq.rs:390](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_msgq.rs:390) · [gsp_rpc.rs:11](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_rpc.rs:11) | Capture the live shared command read pointer, all six RX headers, `rpc_result_private`, and bounded print payloads. Stock routes `UCODE_LIBOS_PRINT` by engine to the PMU decoder. [stock kernel_gsp.c:1139](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1139) |
| High | **The q35 guest presents a materially different PCI device.** Linux enumerated the GPU as *conventional PCI*, with BAR0/1/3 assigned. Audio appeared separately at `00:04.0`. Stock explicitly tolerates a missing upstream port under a hypervisor and sets `upstreamAddressValid=1` even with a null port handle. Rust sends zero. | [serial:253](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:253) · [stock chipset_pcie.c:1209](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1209) · [gsp_sysinfo_595.rs:283](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:283) | Keep the original topology for the stock control. Record the guest capability chain, BARs, IRQ mode and actual `INIT_DONE` result. A subsequent controlled root-port comparison can isolate topology. QEMU’s VFIO code can suppress a legacy endpoint’s PCIe capability on the root bus. [QEMU pci.c:2096](https://github.com/qemu/qemu/blob/v10.2.0/hw/vfio/pci.c#L2096) |
| High | **The TX byte offset is correct, but “as sent” is too strong.** In this non-CC path the patch dumps the logical message after checksum, before slot copies and submission. Payload begins at `0x50` (`0x30 + 0x20`). A multi-slot message is covered through `msgLen`. A `0x47` continuation is a separate record, and retries or later boots share the six-record counter. | [patch:39](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:39) · [stock message_queue_cpu.c:470](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:470) · [stock rpc.c:2115](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/vgpu/rpc.c:2115) | Tag GPU, boot attempt, element sequence and submission result. Capture both init functions and their continuations through completion. Buffer the dump for printing after the timed boot path. |
| High | **`oracle_diff.py` accepts incomplete evidence.** An in-memory test with all 32 system-info dump lines missing and only one WPR line returned exit **0** and printed zero-valued fields. The parser also ignores continuations and trusts registry counts, offsets and terminators. | [oracle_diff.py:77](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:77) · [oracle_diff.py:128](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:128) · [oracle_diff.py:148](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:148) | Require both init RPCs, complete consistent chunks, matching wire headers and lengths, all 256 WPR bytes, and a recorded boot outcome. Reassemble continuation payloads to the declared table size before decoding. |
| High | **The tool does not compare the actual two drivers’ inputs.** `OURS_SET` hides wrong nonzero values and missing bits in `clPdbProperties`. WPR is printed as stock-only `u64`s. The patch omits FMC parameters, LibOS descriptors and `RMARGS`, and samples WPR before stock can set a retry flag. | [oracle_diff.py:67](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:67) · [oracle_diff.py:164](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:164) · [patch:5](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:5) · [stock kernel_gsp.c:4742](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4742) | Capture both drivers at equivalent handoff points. Compare fields and bits, checking DMA addresses by target, alignment, size and referenced allocation. |
| Medium | **The registry wire layout is correct.** The table has an 8-byte header and 16-byte entries. DWORD type is 1, data is inline, and length is 4. Rust’s 39 entries total 1,454 bytes and fit one slot. The decoder masks any DWORD value for `RMSecBusResetEnable`, although Rust and stock Unix initialization both write **1**. Its dictionary comparison also loses duplicate-key precedence and ordering. | [stock registry.c:578](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/unix/src/registry.c:578) · [stock osinit.c:2751](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/arch/nvalloc/unix/src/osinit.c:2751) · [gsp_registry_595.rs:108](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_registry_595.rs:108) · [oracle_diff.py:114](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:114) | Compare the ordered entries, including type, length, value and duplicates. Rank registry content low for this plain `insmod` guest. |
| Medium | **The guest image is suitable for a first open, but `OPEN_FAIL` is ambiguous.** I verified the archive has static BusyBox, `/dev/console`, matching module vermagic, and the same firmware digest as the attempt image. GB202 uses `gsp_ga10x.bin`. A blocking GPU-node open reaches `rm_init_adapter` with `nvidia.ko` alone. The script finds the BDF but assumes minor 0, then collapses probe, node, open and timeout failures into one verdict. | [guest init:40](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_oracle_initramfs.sh:40) · [stock nv-firmware.h:98](/home/darask/src/open-gpu-kernel-modules-595.99.02/kernel-open/common/inc/nv-firmware.h:98) · [stock nv.c:1529](/home/darask/src/open-gpu-kernel-modules-595.99.02/kernel-open/nvidia/nv.c:1529) · [stock nv-procfs.c:158](/home/darask/src/open-gpu-kernel-modules-595.99.02/kernel-open/nvidia/nv-procfs.c:158) | Verify the bound driver and BDF-specific minor. Emit distinct failure stages and the stock RX result. Preserve full guest dmesg and host VFIO/IOMMU errors. Modeset, UVM and a prior control-node open are unnecessary here. |
| High | **Close and guest poweroff do not establish safe physical teardown.** The report prescribes sysfs reset and stock rebind after an unconfirmed halt. A readable PCI header cannot establish that GSP stopped DMA. The documented reset procedure also conflicts with the explicit geodd03 rule if reused there. | [analysis:53](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-2-analysis.md:53) · [attempt 1 analysis:70](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-1-analysis.md:70) · [AGENTS.md:64](/mnt/6tb/nvdriver/AGENTS.md:64) | Record stock unload/halt separately from open success. Treat a timeout or missing teardown evidence as an unknown device state and retain VFIO isolation pending operator recovery. |

**Top five `INVALID_STATE` suspects**, ranked by diagnostic priority. The firmware-side failing check remains unidentified.

1. **Inconsistent PCIe platform policy in `GspSystemInfo`.** Rust sends `clPdbProperties=1`. Stock defaults chipset I/O coherency on and serializes it at **bit 32**. On its PCIe passthrough path it also sets no-snoop-not-capable at **bit 17**. Rust’s unused coherency constant says bit 31. Together with the upstream-valid discrepancy, these are stronger candidates than copying q35 chipset IDs: stock can explicitly suppress host-bridge detection in an HVM guest. [Rust encoder:269](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:269) · [stock chipset.c:58](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset.c:58) · [stock bit ordering:738](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset.c:738) · [stock passthrough policy:998](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:998) · [stock gpu.c:4848](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gpu.c:4848)
2. **Guest PCIe capability exposure versus the physical GB202.** Rust sources link capability and FLR from Linux PCIe helpers. Stock uses its bus-register path for link capability and fixed configuration offsets for FLR and VF capability data. Zero enabled VFs does not establish zero *total* VFs. Conversely, stock tolerates unavailable requester atomics, so a zero atomics mask alone is weak evidence. [pci_adapter.c:646](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:646) · [stock link capability:1296](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/kernel_bif.c:1296) · [stock VF probe:1274](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:1274) · [stock atomics fallback:631](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:631)
3. **PMU or board initialization state, including state carried across attempts.** The last three pre-failure events use the PMU print mechanism. They could be routine or contain the first failure. FSP accepting COT establishes an earlier milestone. Equivalent starting power/reset state matters even if stock returns the same `0x40`. [serial:583](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:583) · [stock PMU handler:1142](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:1142)
4. **ACPI cache semantics.** Rust supplies an entirely invalid cache. Stock marks the cache valid and records each method’s status, including a failed `_DOD` or `_DSM`. A guest without those methods can therefore produce a real byte-level difference. `consoleMemSize` is a weaker candidate because the guest selected another adapter as boot VGA. [stock acpi_common.c:1131](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/acpi_common.c:1131) · [Rust ACPI encoding:8](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:8) · [serial:306](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:306)
5. **A later-used WPR/FMC/LibOS region or DMA mapping.** Compare PMU reservation, actual FB-derived heap size, DMA targets and referenced buffers. A generic pre-scrub heap-clamp theory ranks low: stock’s GB202-family WPR path explicitly passes `(0,0)` to disable that limit. The existing offline oracle checked LibOS 3’s nine descriptors and `RMARGS`, and live queue traffic supports the basic mapping. Neither verifies every runtime address. [stock kernel_gsp_gh100.c:351](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c:351) · [Rust FMC targets:2519](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2519) · [offline oracle:29](/mnt/6tb/nvdriver/reports/oracle-gsp-595.json:29)

exec
/bin/bash -lc "grep -RnE 'clSyncWithGsp_IMPL|objClInitPcieChipset|bGpuBehindBridge|upstreamAddressValid' src/nvidia/src" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
src/nvidia/src/kernel/platform/chipset/chipset.c:727:void clSyncWithGsp_IMPL(OBJCL *pCl, GspSystemInfo *pGSI)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:58:static NV_STATUS objClInitPcieChipset(OBJGPU *, OBJCL *);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:251:objClInitPcieChipset(OBJGPU *pGpu, OBJCL *pCl)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1005:    objClInitPcieChipset(pGpu, pCl);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4487:    rpcInfo->bGpuBehindBridge         = pGpu->getProperty(pGpu, PDB_PROP_GPU_BEHIND_BRIDGE);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4492:    rpcInfo->upstreamAddressValid     = pGpu->gpuClData.upstreamPort.addr.valid;

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '70,425p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
    70	static void      objClGpuUnmapRootPort(OBJGPU *);
    71	static void      objClGpuMapEnhCfgSpace(OBJGPU *, OBJCL *);
    72	static void      objClGpuUnmapEnhCfgSpace(OBJGPU *);
    73	static NV_STATUS objClGpuIs3DController(OBJGPU *);
    74	static void      objClLoadPcieVirtualP2PApproval(OBJGPU *);
    75	static void      objClLoadPcieVirtualConfigBits(OBJGPU *);
    76	static void      _objClAdjustTcVcMap(OBJGPU *, OBJCL *, PORTDATA *);
    77	static void      _objClGetDownstreamAtomicsEnabledMask(void  *, NvU32, NvU32 *);
    78	static void      _objClGetUpstreamAtomicRoutingCap(void  *, NvU32, NvBool *);
    79	static void      _objClGetDownstreamAtomicRoutingCap(void  *, NvU32, NvBool *);
    80	static void      _objClIsPciePowerControlPresent(OBJGPU *, KernelBif *);
    81	
    82	extern void _Set_ASPM_L0S_L1(OBJCL *, NvBool, NvBool);
    83	
    84	static NV_STATUS addHwbcToList(OBJGPU *, OBJHWBC *);
    85	
    86	#define INTEL_HASWELL_POWER_CONTROL_UNIT_DEVICE_ID 0x2FC0
    87	#define HASWELL_CPU_CAPID4_OFFSET 0x94
    88	#define INTEL_C0_OR_C1_CPUID 0x306f2
    89	
    90	#define NV_ACPI_TABLE_SIGNATURE_GFCM NvU32_BUILD('G','F','C','M')
    91	#define NV_ACPI_TABLE_SIGNATURE_TDSR NvU32_BUILD('T','D','S','R')
    92	#define NV_ACPI_TABLE_SIGNATURE_TDSX NvU32_BUILD('T','D','S','X')
    93	
    94	NV_STATUS
    95	clInitDeviceInfo_IMPL(OBJCL *pCl, OBJGPU *pGpu)
    96	{
    97	    NvU32 gpuId;
    98	
    99	    // Find our NV device on the PCI bus and save it's pci bus/device address.
   100	    gpuId = clInitMappingPciBusDevice(pGpu, pCl);
   101	    if (gpuId == NV0000_CTRL_GPU_INVALID_ID)
   102	        return NV_ERR_INVALID_DEVICE;
   103	
   104	    // Now find our ports
   105	    if (!objClInitGpuPortData(pGpu, pCl))
   106	        return NV_ERR_OPERATING_SYSTEM;
   107	
   108	    return NV_OK;
   109	}
   110	
   111	static void
   112	_objClPostSetupFuncRegkeyOverrides(OBJGPU *pGpu, OBJCL *pCl)
   113	{
   114	    NvU32 data;
   115	
   116	    if (osReadRegistryDword(pGpu, NV_REG_STR_CL_ASLM_CFG, &data) == NV_OK)
   117	    {
   118	        switch(DRF_VAL(_REG_STR, _CL_ASLM_CFG, _NV_LINK_UPGRADE, data))
   119	        {
   120	            case NV_REG_STR_CL_ASLM_CFG_NV_LINK_UPGRADE_YES:
   121	                pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_NV_LINK_UPGRADE, NV_TRUE);
   122	                break;
   123	            case NV_REG_STR_CL_ASLM_CFG_NV_LINK_UPGRADE_NO:
   124	                pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_NV_LINK_UPGRADE, NV_FALSE);
   125	                break;
   126	            default:
   127	                break;
   128	        }
   129	
   130	        switch(DRF_VAL(_REG_STR, _CL_ASLM_CFG, _HOT_RESET, data))
   131	        {
   132	            case NV_REG_STR_CL_ASLM_CFG_HOT_RESET_YES:
   133	                pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_HOT_RESET, NV_TRUE);
   134	                break;
   135	            case NV_REG_STR_CL_ASLM_CFG_HOT_RESET_NO:
   136	                pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_HOT_RESET, NV_FALSE);
   137	                break;
   138	            default:
   139	                break;
   140	        }
   141	
   142	        switch(DRF_VAL(_REG_STR, _CL_ASLM_CFG, _FAST_UPGRADE, data))
   143	        {
   144	            case NV_REG_STR_CL_ASLM_CFG_FAST_UPGRADE_YES:
   145	                pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_FAST_LINK_UPGRADE, NV_TRUE);
   146	                break;
   147	            case NV_REG_STR_CL_ASLM_CFG_FAST_UPGRADE_NO:
   148	                pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_FAST_LINK_UPGRADE, NV_FALSE);
   149	                break;
   150	            default:
   151	                break;
   152	        }
   153	
   154	        switch(DRF_VAL(_REG_STR, _CL_ASLM_CFG, _GEN2_LINK_UPGRADE, data))
   155	        {
   156	            case NV_REG_STR_CL_ASLM_CFG_GEN2_LINK_UPGRADE_YES:
   157	                pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_GEN2_LINK_UPGRADE, NV_TRUE);
   158	                break;
   159	            case NV_REG_STR_CL_ASLM_CFG_GEN2_LINK_UPGRADE_NO:
   160	                pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_GEN2_LINK_UPGRADE, NV_FALSE);
   161	                break;
   162	            default:
   163	                break;
   164	        }
   165	    }
   166	}
   167	
   168	NV_STATUS
   169	addHwbcToList (OBJGPU *pGpu, OBJHWBC *pHWBC)
   170	{
   171	    HWBC_LIST *pHWBCList;
   172	    HWBC_LIST *pGpuHWBCList;
   173	
   174	    pHWBCList = portMemAllocNonPaged(sizeof(HWBC_LIST));
   175	    if (NULL == pHWBCList)
   176	    {
   177	        return NV_ERR_INSUFFICIENT_RESOURCES;
   178	    }
   179	    portMemSet(pHWBCList, 0, sizeof(HWBC_LIST));
   180	    pHWBCList->pHWBC = pHWBC;
   181	    if (NULL == pGpu->pHWBCList)
   182	    {
   183	        pGpu->pHWBCList = pHWBCList;
   184	    }
   185	    else
   186	    {
   187	        pGpuHWBCList = pGpu->pHWBCList;
   188	        while (pGpuHWBCList->pNext)
   189	        {
   190	            pGpuHWBCList = pGpuHWBCList->pNext;
   191	        }
   192	        pGpuHWBCList->pNext = pHWBCList;
   193	    }
   194	    return NV_OK;
   195	}
   196	
   197	/*! @brief Build PCIe atomics allow list for x86 CPUs
   198	 *         using CPU model and family.
   199	 *         
   200	 * Building allow list using only CPU model and family helps with
   201	 * passthrough virtualization where the host and passthrough VM
   202	 * has the same CPU model and family unlike the chipset.
   203	 * For non-x86 CPUs, allow list is built only during chipset discovery.
   204	 *
   205	 * @param[in]   pGpu              GPU object pointer
   206	 * @param[in]   pCl               Core logic object pointer
   207	 * @return None
   208	 */
   209	static
   210	void
   211	objClBuildPcieAtomicsAllowList(OBJGPU *pGpu, OBJCL *pCl)
   212	{
   213	    OBJSYS *pSys = SYS_GET_INSTANCE();
   214	
   215	    // For non-x86 CPUs, allow list is built during chipset discovery.
   216	
   217	    // Intel IceLake
   218	    if ((pSys->cpuInfo.family == 0x6) &&
   219	        (pSys->cpuInfo.model == 0x6a) &&
   220	        (pSys->cpuInfo.stepping == 0x6))
   221	    {
   222	        pCl->setProperty(pCl, PDB_PROP_CL_BUG_3562968_WAR_ALLOW_PCIE_ATOMICS, NV_TRUE);
   223	    }
   224	    // Intel SapphireRapids
   225	    else if ((pSys->cpuInfo.family == 0x6) &&
   226	             (pSys->cpuInfo.model == 0x8f))
   227	    {
   228	        pCl->setProperty(pCl, PDB_PROP_CL_BUG_3562968_WAR_ALLOW_PCIE_ATOMICS, NV_TRUE);
   229	    }
   230	    // AMD Milan
   231	    else if (pSys->cpuInfo.family == 0x19 &&
   232	             pSys->cpuInfo.model == 0x1 &&
   233	             pSys->cpuInfo.stepping == 0x1)
   234	    {
   235	        pCl->setProperty(pCl, PDB_PROP_CL_BUG_3562968_WAR_ALLOW_PCIE_ATOMICS, NV_TRUE);
   236	    }
   237	    // AMD Genoa
   238	    else if (pSys->cpuInfo.family == 0x19 &&
   239	             pSys->cpuInfo.model == 0x11)
   240	    {
   241	        pCl->setProperty(pCl, PDB_PROP_CL_BUG_3562968_WAR_ALLOW_PCIE_ATOMICS, NV_TRUE);
   242	    }
   243	    return;
   244	}
   245	
   246	//
   247	// Determine which chipset we're using (from available options)
   248	// and initialize chipset-specific functions
   249	//
   250	NV_STATUS
   251	objClInitPcieChipset(OBJGPU *pGpu, OBJCL *pCl)
   252	{
   253	    OBJSYS    *pSys       = SYS_GET_INSTANCE();
   254	    OBJOS     *pOS        = SYS_GET_OS(pSys);
   255	    OBJPFM    *pPfm       = SYS_GET_PFM(pSys);
   256	    KernelBif *pKernelBif = GPU_GET_KERNEL_BIF(pGpu);
   257	    NvU32      i;
   258	    NvU32      domain;
   259	    NvU16      chipsetInfoIndex;
   260	    NvU32      devCap2;
   261	    NvU32      devCtrl2;
   262	    NvBool     rootPortLtrSupported;
   263	    NvBool     tempLtrSupported;
   264	    NvBool     needsNosnoopWAR = NV_FALSE;
   265	    NV_STATUS  status;
   266	
   267	    if (pGpu != NULL)
   268	    {
   269	        domain = gpuGetDomain(pGpu);
   270	
   271	        if (clStoreBusTopologyCache(pGpu, pCl, domain, PCI_MAX_BUSES) != NV_OK)
   272	        {
   273	            return NV_ERR_GENERIC;
   274	        }
   275	    }
   276	    else
   277	    {
   278	        return NV_ERR_INVALID_ARGUMENT;
   279	    }
   280	
   281	    if (!pCl->ChipsetInitialized &&
   282	        !pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
   283	    {
   284	        needsNosnoopWAR = clRootportNeedsNosnoopWAR_HAL(pGpu, pCl);
   285	
   286	        if (needsNosnoopWAR)
   287	            pCl->setProperty(pCl, PDB_PROP_CL_ROOTPORT_NEEDS_NOSNOOP_WAR, NV_TRUE);
   288	
   289	        if (hypervisorIsVgxHyper())
   290	        {
   291	            pCl->setProperty(pCl, PDB_PROP_CL_NOSNOOP_NOT_CAPABLE, NV_TRUE);
   292	        }
   293	        // Find the first host bridge
   294	        if (clFindFHBAndGetChipsetInfoIndex(pCl, &chipsetInfoIndex) == NV_OK)
   295	        {
   296	            pCl->Chipset = chipsetInfo[chipsetInfoIndex].chipset;
   297	            // If the chipset info is not found, chipsetInfo[chipsetInfoIndex].setupFunc = NULL
   298	            if ((chipsetInfo[chipsetInfoIndex].setupFunc != NULL) &&
   299	                (chipsetInfo[chipsetInfoIndex].setupFunc(pCl) != NV_OK))
   300	            {
   301	                NV_PRINTF(LEVEL_ERROR, "*** Chipset Setup Function Error!\n");
   302	            }
   303	        }
   304	        else
   305	        {
   306	            NV_PRINTF(LEVEL_WARNING,
   307	                      "*** Chipset has no definition! (vendor ID 0x%04x, device ID 0x%04x)\n",
   308	                      pCl->FHBBusInfo.vendorID, pCl->FHBBusInfo.deviceID);
   309	        }
   310	        if (pOS->getProperty(pOS, PDB_PROP_OS_DOES_NOT_ALLOW_DIRECT_PCIE_MAPPINGS))
   311	        {
   312	            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ, NV_TRUE);
   313	            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
   314	        }
   315	
   316	        if (NVCPU_IS_FAMILY_ARM)
   317	        {
   318	            for (i=0; armChipsetAllowListInfo[i].vendorID; i++)
   319	            {
   320	                if (pCl->FHBBusInfo.vendorID == armChipsetAllowListInfo[i].vendorID &&
   321	                    pCl->FHBBusInfo.deviceID == armChipsetAllowListInfo[i].deviceID)
   322	                {
   323	                    break;
   324	                }
   325	            }
   326	
   327	            if (armChipsetAllowListInfo[i].vendorID == 0)
   328	            {
   329	                portDbgPrintf(
   330	                    "NVRM: Chipset not recognized (vendor ID 0x%04x, device ID 0x%04x)\n",
   331	                    pCl->FHBBusInfo.vendorID, pCl->FHBBusInfo.deviceID);
   332	
   333	                // Allow the driver to run on AARCH64 even when the chipset is not matched,
   334	                // but we need a disclaimer message printed...
   335	                portDbgPrintf(
   336	                    "The NVIDIA GPU driver for AArch64 has not been qualified on this platform\n"
   337	                    "and therefore it is not recommended or intended for use in any production\n"
   338	                    "environment.\n");
   339	            }
   340	        }
   341	
   342	#if !defined(NVCPU_PPC64LE)
   343	        //
   344	        // If PCIe config space base addresses are not found through chipset specific
   345	        // setup functions, read pcie config space addresses from the MCFG table and
   346	        // update pCl->pPcieConfigSpaceBase linked-list.
   347	        // Skip reading MCFG table for old SLI chipsets.
   348	        //
   349	
   350	        if (!(pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE)       &&
   351	             (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ))) &&
   352	             !(IS_SIM_MODS(GPU_GET_OS(pGpu))))
   353	        {
   354	            if (clStorePcieConfigSpaceBaseFromMcfg(pCl) == NV_OK)
   355	            {
   356	                pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
   357	            }
   358	        }
   359	#endif // !defined(NVCPU_PPC64LE)
   360	
   361	        _objClPostSetupFuncRegkeyOverrides(pGpu, pCl);
   362	        pCl->ChipsetInitialized = NV_TRUE;
   363	
   364	        //
   365	        // Verify PCI Express Enhanced configuration space of First Host Bridge
   366	        // through vendor ID and device ID
   367	        //
   368	
   369	        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
   370	        {
   371	            if (clPcieReadDword(pCl,
   372	                                pCl->FHBAddr.domain,
   373	                                pCl->FHBAddr.bus,
   374	                                pCl->FHBAddr.device,
   375	                                pCl->FHBAddr.func,
   376	                                0)
   377	               != (NvU32)(pCl->FHBBusInfo.vendorID | pCl->FHBBusInfo.deviceID << 16))
   378	            {
   379	                NV_PRINTF(LEVEL_ERROR,
   380	                          "*** PCI-E config space not consistent with PCI config space, FHB vendor ID and device ID not equal!\n");
   381	                NV_PRINTF(LEVEL_ERROR,
   382	                          "*** Setting PCI-E config space inaccessible!\n");
   383	                pCl->setProperty(pCl,PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
   384	                clFreePcieConfigSpaceBase(pCl);
   385	            }
   386	        }
   387	    }
   388	    else if (pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
   389	    {
   390	        NV_PRINTF(LEVEL_INFO,
   391	                  "Skipping PCI Express host bridge initialization\n");
   392	    }
   393	
   394	    // handles for ports
   395	    if (!objClInitGpuPortData(pGpu, pCl))
   396	    {
   397	        NV_PRINTF(LEVEL_ERROR, "*** Unable to get PCI port handles\n");
   398	        return NV_ERR_OPERATING_SYSTEM;
   399	    }
   400	
   401	    if (!pOS->getProperty(pOS, PDB_PROP_OS_DOES_NOT_ALLOW_DIRECT_PCIE_MAPPINGS))
   402	    {
   403	        objClGpuMapEnhCfgSpace(pGpu, pCl);
   404	        objClGpuMapRootPort(pGpu, pCl);
   405	    }
   406	
   407	    domain = pGpu->gpuClData.upstreamPort.addr.domain;
   408	
   409	    OBJHWBC *pHWBC = pCl->pHWBC;
   410	    NvU8 childBus = pGpu->gpuClData.upstreamPort.addr.bus;
   411	
   412	    while (pHWBC != NULL)
   413	    {
   414	        if ((pHWBC->domain == domain) && (pHWBC->minBus <= childBus) && (pHWBC->maxBus >= childBus))
   415	        {
   416	            if (HWBC_PLX_PEX8747 == pHWBC->bcRes)
   417	            {
   418	                plxPex8747GetFirmwareInfo(pCl, pGpu, pHWBC);
   419	
   420	                //
   421	                // Check to avoid unsetting the flag when GPU has more than
   422	                // 1 PLX in its upstream. This happens when motherboard has
   423	                // a plx bridge.
   424	                //
   425	                if (!pGpu->getProperty(pGpu, PDB_PROP_GPU_IS_PLX_PRESENT))

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '815,1275p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   815	
   816	    devCap2  = osPciReadDword(pHandle,
   817	                              CL_PCIE_DEV_CAP_2  - CL_PCIE_BEGIN + PCIECapPtr);
   818	
   819	    if (!CL_IS_ATOMICS_SUPPORTED(devCap2))
   820	    {
   821	        *pbRoutingCap = NV_FALSE;
   822	    }
   823	}
   824	
   825	static void
   826	_objClAdjustTcVcMap(OBJGPU *pGpu, OBJCL *pCl, PORTDATA *pPort)
   827	{
   828	    NvU32 epVcCtrl0, epTcVcMap, upTcVcMap, upVcCtrl0, subsetTcVcMap;
   829	
   830	    // read port TC/VC map
   831	    if (NV_OK != clPcieReadPortConfigReg(pGpu, pCl, pPort,
   832	                                            CL_VC_RESOURCE_CTRL_0, &upVcCtrl0))
   833	    {
   834	        NV_PRINTF(LEVEL_INFO,
   835	                  "NVPCIE: Can not read VC resource control 0 on port %04x:%02x:%02x.%1x (bug 1048498).\n",
   836	                  pPort->addr.domain, pPort->addr.bus, pPort->addr.device,
   837	                  pPort->addr.func);
   838	    }
   839	    else
   840	    {
   841	        upTcVcMap = DRF_VAL(_XVE, _VCCAP_CTRL0, _MAP, upVcCtrl0);
   842	
   843	        // read NVIDIA TC/VC map
   844	        if (NV_OK != GPU_BUS_CFG_RD32(pGpu, NV_XVE_VCCAP_CTRL0, &epVcCtrl0))
   845	        {
   846	             NV_PRINTF(LEVEL_ERROR, "Cannot read NV_XVE_VCCAP_CTRL0\n");
   847	             return;
   848	        }
   849	        epTcVcMap = DRF_VAL(_XVE, _VCCAP_CTRL0, _MAP, epVcCtrl0);
   850	
   851	        subsetTcVcMap = epTcVcMap & upTcVcMap;
   852	        if (epTcVcMap != subsetTcVcMap)
   853	        {
   854	            NV_PRINTF(LEVEL_INFO,
   855	                      "NVPCIE: TC/VC map is inconsistent (Port %04x:%02x:%02x.%1x 0x%02x, GPU 0x%02x)!\n",
   856	                      pPort->addr.domain, pPort->addr.bus, pPort->addr.device,
   857	                      pPort->addr.func, (upTcVcMap << 1) | 1,
   858	                      (epTcVcMap << 1) | 1);
   859	
   860	            NV_PRINTF(LEVEL_INFO,
   861	                      "NVPCIE: Fixing TC/VC map to common subset 0x%02x.\n",
   862	                      (subsetTcVcMap << 1) | 1);
   863	
   864	            epVcCtrl0 = FLD_SET_DRF_NUM(_XVE, _VCCAP_CTRL0, _MAP, subsetTcVcMap,
   865	                                            epVcCtrl0);
   866	            GPU_BUS_CFG_WR32(pGpu, NV_XVE_VCCAP_CTRL0, epVcCtrl0);
   867	        }
   868	    }
   869	}
   870	
   871	
   872	#define MAX_MULTI_GPU_BOARD_IDS   4
   873	typedef struct
   874	{
   875	    NvU16 gpuDevIds[MAX_MULTI_GPU_BOARD_IDS];
   876	    NvU16 gpuSubVenIds[MAX_MULTI_GPU_BOARD_IDS];
   877	    NvU16 gpuSubDevIds[MAX_MULTI_GPU_BOARD_IDS];
   878	} NV_MULTI_GPU_BOARD_CONFIGS;
   879	
   880	static const NV_MULTI_GPU_BOARD_CONFIGS multiGpuBoards[] =
   881	{
   882	// gpuDevIds,                       gpuSubVenIds,                   gpuSubDevIds
   883	
   884	// A16 GPUs are 4xGPU boards with no nvlink
   885	{{NV_PCI_DEVID_DEVICE_PG171_SKU200_PG179_SKU220, 0},
   886	                                    {NV_PCI_SUBID_VENDOR_NVIDIA,
   887	                                     0},                            {NV_PCI_SUBID_DEVICE_PG171_SKU200,
   888	                                                                     0}},
   889	};
   890	
   891	/*!
   892	 * Searches through multiGpuBoards[] for the specified DEVID and possibly the
   893	 * SSVID and SSDID to determine if the GPU is in a multi GPU board.
   894	 *
   895	 * @param[in]  gpuDevId    DEVID of the GPU
   896	 * @param[in]  gpuSubVenId The subdevice VENID of the GPU
   897	 * @param[in]  gpuSubDevId The sbudevice DEVID of the GPU
   898	 *
   899	 * @return NV_TRUE if the GPU is in a multigpu board, NV_FALSE otherwise
   900	 */
   901	static NvBool
   902	gpuDevIdIsMultiGpuBoard
   903	(
   904	    NvU16   gpuDevId,
   905	    NvU16   gpuSubVenId,
   906	    NvU16   gpuSubDevId
   907	)
   908	{
   909	    NvU32 i, j;
   910	    NvBool bFound = NV_FALSE, bInvalidSubIds = NV_FALSE;
   911	
   912	    for (i = 0; i < NV_ARRAY_ELEMENTS(multiGpuBoards);
   913	         i++)
   914	    {
   915	        bInvalidSubIds = NV_FALSE;
   916	
   917	        for (j = 0; j < MAX_MULTI_GPU_BOARD_IDS; j++)
   918	        {
   919	            //
   920	            // As soon as we see a NULL subvenid or subdevid, we stop checking them
   921	            // for this entry
   922	            //
   923	            if ((multiGpuBoards[i].gpuSubVenIds[j] == 0) ||
   924	                (multiGpuBoards[i].gpuSubDevIds[j] == 0))
   925	            {
   926	                bInvalidSubIds = NV_TRUE;
   927	            }
   928	
   929	            // Arrays are NULL terminated
   930	            if (multiGpuBoards[i].gpuDevIds[j] == 0)
   931	            {
   932	                break;
   933	            }
   934	            // If the devid matches we might have a match
   935	            else if (multiGpuBoards[i].gpuDevIds[j] == gpuDevId)
   936	            {
   937	                // Do we need to also compare the subdevice ids?
   938	                if ((bInvalidSubIds) ||
   939	                    ((multiGpuBoards[i].gpuSubVenIds[j] == gpuSubVenId) &&
   940	                     (multiGpuBoards[i].gpuSubDevIds[j] == gpuSubDevId)))
   941	                {
   942	                    bFound = NV_TRUE;
   943	                    break;
   944	                }
   945	            }
   946	        }
   947	
   948	        if (bFound)
   949	        {
   950	            break;
   951	        }
   952	    }
   953	
   954	    return bFound;
   955	}
   956	
   957	
   958	//
   959	// Determine if any updates are needed to the PCI Express
   960	//
   961	void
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
   976	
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
  1130	//
  1131	// First, we'll attempt to recognize the chipset to determine if we know how to
  1132	// program it.
  1133	//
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
  1266	        pGpu->gpuClData.rootPort.DeviceID    = deviceID;
  1267	        pGpu->gpuClData.rootPort.VendorID    = vendorID;
  1268	
  1269	        objClSetPortCapsOffsets(pCl, &pGpu->gpuClData.rootPort);
  1270	    }
  1271	    else
  1272	    {
  1273	        // This is a valid topology if a PCIe-to-PCI bridge chip is being used.
  1274	        pGpu->gpuClData.rootPort.DeviceID  = PCI_INVALID_DEVICEID;
  1275	        pGpu->gpuClData.rootPort.VendorID  = PCI_INVALID_VENDORID;

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/vgpu/rpc.c | sed -n '2015,2185p'; nl -ba kernel-open/nvidia/nv-procfs.c | sed -n '123,175p'; nl -ba src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c | sed -n '450,565p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
  2015	                           vgpu_rpc_message_header_v->rpc_result,
  2016	                           expectedFunc);
  2017	        }
  2018	
  2019	        if (vgpu_rpc_message_header_v->rpc_result < DRF_BASE(NV_VGPU_MSG_RESULT__VMIOP))
  2020	            return vgpu_rpc_message_header_v->rpc_result;
  2021	
  2022	        return NV_ERR_GENERIC;
  2023	    }
  2024	
  2025	    return NV_OK;
  2026	}
  2027	
  2028	static NV_STATUS _issueRpcAsync(OBJGPU *pGpu, OBJRPC *pRpc)
  2029	{
  2030	    NV_STATUS status;
  2031	    NvU32     expectedFunc  = vgpu_rpc_message_header_v->function;
  2032	
  2033	    // should not be called in broadcast mode
  2034	    NV_ASSERT_OR_RETURN(!gpumgrGetBcEnabledStatus(pGpu), NV_ERR_INVALID_STATE);
  2035	
  2036	    status = rpcSendMessage(pGpu, pRpc, NULL);
  2037	    if (status != NV_OK)
  2038	    {
  2039	        NV_PRINTF(LEVEL_ERROR, "rpcSendMessage async failed with status 0x%08x for fn %d!\n",
  2040	                  status, expectedFunc);
  2041	        NV_ASSERT(0);
  2042	        //
  2043	        // It has been observed that returning NV_ERR_BUSY_RETRY in a bad state (RPC
  2044	        // buffers full and not being serviced) can make things worse, i.e. turn RPC
  2045	        // failures into app hangs such that even nvidia-bug-report.sh gets stuck.
  2046	        // Avoid this for now while still returning the correct error in other cases.
  2047	        //
  2048	        return (status == NV_ERR_BUSY_RETRY) ? NV_ERR_GENERIC : status;
  2049	    }
  2050	
  2051	    return NV_OK;
  2052	}
  2053	
  2054	static NV_STATUS _issueRpcLarge
  2055	(
  2056	    OBJGPU *pGpu,
  2057	    OBJRPC *pRpc,
  2058	    NvU32 bufSize,
  2059	    const void *pBuffer,
  2060	    NvBool bBidirectional,
  2061	    NvBool bWait
  2062	)
  2063	{
  2064	    NvU8      *pBuf8         = (NvU8 *)pBuffer;
  2065	    NV_STATUS  nvStatus      = NV_OK;
  2066	    NvU32      expectedFunc  = vgpu_rpc_message_header_v->function;
  2067	    NvU32      firstSequence = pRpc->sequence;
  2068	    NvU32      lastSequence, waitSequence;
  2069	    NvU32      entryLength;
  2070	    NvU32      remainingSize = bufSize;
  2071	    NvU32      recordCount   = 0;
  2072	
  2073	    // should not be called in broadcast mode
  2074	    NV_ASSERT_OR_RETURN(!gpumgrGetBcEnabledStatus(pGpu), NV_ERR_INVALID_STATE);
  2075	
  2076	    // Copy the initial buffer
  2077	    entryLength = NV_MIN(bufSize, pRpc->maxRpcSize);
  2078	
  2079	    if ((NvU8 *)vgpu_rpc_message_header_v != pBuf8)
  2080	        portMemCopy(vgpu_rpc_message_header_v, entryLength, pBuf8, entryLength);
  2081	
  2082	    // Set the correct length for this queue entry.
  2083	    vgpu_rpc_message_header_v->length = entryLength;
  2084	
  2085	    nvStatus = rpcSendMessage(pGpu, pRpc, &lastSequence);
  2086	    if (nvStatus != NV_OK)
  2087	    {
  2088	        NV_PRINTF(LEVEL_ERROR, "rpcSendMessage failed with status 0x%08x for fn %d!\n",
  2089	                  nvStatus, expectedFunc);
  2090	        NV_ASSERT(0);
  2091	        //
  2092	        // It has been observed that returning NV_ERR_BUSY_RETRY in a bad state (RPC
  2093	        // buffers full and not being serviced) can make things worse, i.e. turn RPC
  2094	        // failures into app hangs such that even nvidia-bug-report.sh gets stuck.
  2095	        // Avoid this for now while still returning the correct error in other cases.
  2096	        //
  2097	        return (nvStatus == NV_ERR_BUSY_RETRY) ? NV_ERR_GENERIC : nvStatus;
  2098	    }
  2099	    remainingSize -= entryLength;
  2100	    pBuf8   += entryLength;
  2101	
  2102	    // Copy the remaining buffers
  2103	    entryLength = pRpc->maxRpcSize - sizeof(rpc_message_header_v);
  2104	    while (remainingSize != 0)
  2105	    {
  2106	        if (entryLength > remainingSize)
  2107	            entryLength = remainingSize;
  2108	
  2109	        if (gpuIsCCFeatureEnabled(pGpu))
  2110	        {
  2111	            // Zero out the entire RPC message header to clear the state of previous chunk.
  2112	            portMemSet(vgpu_rpc_message_header_v, 0, sizeof(rpc_message_header_v));
  2113	        }
  2114	
  2115	        portMemCopy(rpc_message, entryLength, pBuf8, entryLength);
  2116	
  2117	        // Set the correct length for this queue entry.
  2118	        vgpu_rpc_message_header_v->length   = entryLength + sizeof(rpc_message_header_v);
  2119	        vgpu_rpc_message_header_v->function = NV_VGPU_MSG_FUNCTION_CONTINUATION_RECORD;
  2120	
  2121	        nvStatus = rpcSendMessage(pGpu, pRpc, &lastSequence);
  2122	        if (nvStatus != NV_OK)
  2123	        {
  2124	            NV_PRINTF(LEVEL_ERROR,
  2125	                      "rpcSendMessage failed with status 0x%08x for fn %d continuation record (remainingSize=0x%x)!\n",
  2126	                      nvStatus, expectedFunc, remainingSize);
  2127	            NV_ASSERT(0);
  2128	            //
  2129	            // It has been observed that returning NV_ERR_BUSY_RETRY in a bad state (RPC
  2130	            // buffers full and not being serviced) can make things worse, i.e. turn RPC
  2131	            // failures into app hangs such that even nvidia-bug-report.sh gets stuck.
  2132	            // Avoid this for now while still returning the correct error in other cases.
  2133	            //
  2134	            return (nvStatus == NV_ERR_BUSY_RETRY) ? NV_ERR_GENERIC : nvStatus;
  2135	        }
  2136	
  2137	        remainingSize -= entryLength;
  2138	        pBuf8         += entryLength;
  2139	        recordCount++;
  2140	    }
  2141	
  2142	    NV_ASSERT(lastSequence == (firstSequence + recordCount));
  2143	
  2144	    if (!bWait)
  2145	    {
  2146	        // In case of Async RPC, we are done here.
  2147	        return nvStatus;
  2148	    }
  2149	
  2150	    // Always receive at least one..
  2151	    waitSequence = firstSequence;
  2152	
  2153	    nvStatus = rpcRecvPoll(pGpu, pRpc, expectedFunc, waitSequence);
  2154	    if (nvStatus != NV_OK)
  2155	    {
  2156	        if (nvStatus == NV_ERR_TIMEOUT)
  2157	        {
  2158	            NV_PRINTF(LEVEL_ERROR, "rpcRecvPoll timedout for fn %d sequence %d!\n",
  2159	                      expectedFunc, waitSequence);
  2160	        }
  2161	        else
  2162	        {
  2163	            NV_PRINTF(LEVEL_ERROR, "rpcRecvPoll failed with status 0x%08x for fn %d sequence %d!\n",
  2164	                      nvStatus, expectedFunc, waitSequence);
  2165	        }
  2166	        NV_ASSERT(0);
  2167	        return nvStatus;
  2168	    }
  2169	
  2170	    pBuf8 = (NvU8 *)pBuffer;
  2171	    remainingSize = bufSize;
  2172	    entryLength = NV_MIN(bufSize, vgpu_rpc_message_header_v->length);
  2173	    NV_CHECK_OR_RETURN(LEVEL_ERROR, entryLength <= pRpc->maxRpcSize, NV_ERR_INVALID_STATE);
  2174	
  2175	    if (((NvU8 *)vgpu_rpc_message_header_v != pBuf8) && bBidirectional)
  2176	      portMemCopy(pBuf8, entryLength, vgpu_rpc_message_header_v, entryLength);
  2177	
  2178	    remainingSize -= entryLength;
  2179	    pBuf8   += entryLength;
  2180	    waitSequence++;
  2181	
  2182	    // For bidirectional transfer messages, need to receive all other frames as well
  2183	    if (bBidirectional && (recordCount > 0))
  2184	    {
  2185	        while (remainingSize > 0)
   123	                              pci_dev->subsystem_device);
   124	
   125	    seq_printf(s, "Model: \t\t %s\n", name);
   126	    seq_printf(s, "IRQ:   \t\t %d\n", nv->interrupt_line);
   127	
   128	    if (nv->nv_uuid_cache.valid)
   129	    {
   130	        uuid = rm_get_gpu_uuid(sp, nv);
   131	
   132	        if (uuid != NULL)
   133	        {
   134	            seq_printf(s, "GPU UUID: \t %s\n", uuid);
   135	            os_free_mem(uuid);
   136	            uuid = NULL;
   137	        }
   138	    }
   139	    else
   140	    {
   141	        nv_printf(NV_DBG_ERRORS, "GPU UUID cache not valid!\n");
   142	    }
   143	
   144	    seq_printf(s, "Video BIOS: \t %s\n", nv->cached_gpu_info.vbios_version);
   145	
   146	    if (nv_find_pci_capability(pci_dev, PCI_CAP_ID_EXP))
   147	        type = "PCIe";
   148	    else
   149	        type = "PCI";
   150	    seq_printf(s, "Bus Type: \t %s\n", type);
   151	
   152	    seq_printf(s, "DMA Size: \t %d bits\n",
   153	     nv_count_bits(pci_dev->dma_mask));
   154	    seq_printf(s, "DMA Mask: \t 0x%llx\n", pci_dev->dma_mask);
   155	    seq_printf(s, "Bus Location: \t %04x:%02x:%02x.%x\n",
   156	                   nv->pci_info.domain, nv->pci_info.bus,
   157	                   nv->pci_info.slot, PCI_FUNC(pci_dev->devfn));
   158	    seq_printf(s, "Device Minor: \t %u\n", nvl->minor_num);
   159	
   160	    if (nv->cached_gpu_info.firmware_version[0] == '\0')
   161	    {
   162	        seq_printf(s, "GPU Firmware: \t N/A\n");
   163	    }
   164	    else
   165	    {
   166	        seq_printf(s, "GPU Firmware: \t %s\n", nv->cached_gpu_info.firmware_version);
   167	    }
   168	
   169	#if defined(DEBUG)
   170	    do
   171	    {
   172	        int j;
   173	        for (j = 0; j < NV_GPU_NUM_BARS; j++)
   174	        {
   175	            seq_printf(s, "BAR%u: \t\t 0x%llx (%lluMB)\n",
   450	/*!
   451	 * GspMsgQueueSendCommand
   452	 *
   453	 * Move a command record from our staging area to the command queue.
   454	 *
   455	 * Returns
   456	 *  NV_OK                       - Record sucessfully sent.
   457	 *  NV_ERR_INVALID_PARAM_STRUCT - Bad record length.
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
   534	    {
   535	        NvU32 timeoutFlags = 0;
   536	
   537	        if (pMQI->txBufferFull)
   538	            timeoutFlags |= GPU_TIMEOUT_FLAGS_BYPASS_JOURNAL_LOG;
   539	
   540	        // Set a timeout of 1 sec
   541	        gpuSetTimeout(pGpu, 1000000, &timeout, timeoutFlags);
   542	
   543	        // Wait for space to put the next element.
   544	        while (NV_TRUE)
   545	        {
   546	            // Must get the buffers one at a time, since they could wrap.
   547	            pNextElement = (NvU8 *)msgqTxGetWriteBuffer(pMQI->hQueue, i);
   548	
   549	            if (pNextElement != NULL)
   550	                break;
   551	
   552	            if (gpuCheckTimeout(pGpu, &timeout) != NV_OK)
   553	                break;
   554	
   555	            portAtomicMemoryFenceFull();
   556	
   557	            osSpinLoop();
   558	        }
   559	
   560	        if (pNextElement == NULL)
   561	        {
   562	            pMQI->txBufferFull++;
   563	            NV_PRINTF_COND(pMQI->txBufferFull == 1, LEVEL_ERROR, LEVEL_INFO,
   564	                           "buffer is full (waiting for %d free elements, got %d)\n",
   565	                           pCQE->elemCount, i);

exec
/bin/bash -lc "nl -ba src/nvidia/src/kernel/platform/chipset/chipset.c | sed -n '42,105p;727,784p'; grep -RnE 'PDB_PROP_GPU_BEHIND_BRIDGE|objClInitGpuPortData\\(|clInitPcie\\(|objClInitPcie\\(|PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE' src/nvidia/src" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
    42	// local static funcs
    43	static void clDestructHWBC(OBJHWBC *pHWBC);
    44	
    45	NV_STATUS
    46	clConstruct_IMPL(OBJCL *pCl)
    47	{
    48	    // Used to track when the link has gone into Recovery, which can cause CEs.
    49	    pCl->EnteredRecoverySinceErrorsLastChecked = NV_FALSE;
    50	
    51	    pCl->pPcieConfigSpaceBase = NULL;
    52	
    53	    //
    54	    // We set this property by default.
    55	    // Chipset setup function can override this.
    56	    // Right now only Tegra chipsets overide this setting.
    57	    //
    58	    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_TRUE);
    59	
    60	    return NV_OK;
    61	}
    62	
    63	
    64	void
    65	clInitPropertiesFromRegistry_IMPL(OBJGPU *pGpu, OBJCL *pCl)
    66	{
    67	    NvU32  data32;
    68	
    69	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_DISABLE_BR03_FLOW_CONTROL, &data32) == NV_OK
    70	            && data32)
    71	    {
    72	        pCl->setProperty(pCl, PDB_PROP_CL_DISABLE_BR03_FLOW_CONTROL, NV_TRUE);
    73	    }
    74	
    75	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_FORCE_ENABLE_GEN2, &data32) == NV_OK)
    76	    {
    77	        if (NV_REG_STR_RM_FORCE_ENABLE_GEN2_YES == data32)
    78	        {
    79	            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_FORCE_GEN2_ENABLE, NV_TRUE);
    80	        }
    81	    }
    82	
    83	    if ((osReadRegistryDword(pGpu, NV_REG_STR_RM_FORCE_DISABLE_IOMAP_WC, &data32) == NV_OK)
    84	            && (data32 == NV_REG_STR_RM_FORCE_DISABLE_IOMAP_WC_YES))
    85	    {
    86	        pCl->setProperty(pCl, PDB_PROP_CL_DISABLE_IOMAP_WC, NV_TRUE);
    87	    }
    88	
    89	    osQADbgRegistryInit();
    90	}
    91	
    92	static void
    93	clDestructHWBC(OBJHWBC *pHWBC)
    94	{
    95	    if (pHWBC->pSibling)
    96	    {
    97	        clDestructHWBC(pHWBC->pSibling);
    98	        pHWBC->pSibling = NULL;
    99	    }
   100	    if (pHWBC->pFirstChild)
   101	    {
   102	        clDestructHWBC(pHWBC->pFirstChild);
   103	        pHWBC->pFirstChild = NULL;
   104	    }
   105	
   727	void clSyncWithGsp_IMPL(OBJCL *pCl, GspSystemInfo *pGSI)
   728	{
   729	    NvU32 idx = 0;
   730	    pGSI->clPdbProperties = 0;
   731	
   732	#define CL_SYNC_PDB(prop)                                                       \
   733	    do {                                                                        \
   734	        pGSI->clPdbProperties |= pCl->getProperty(pCl, prop) ? NVBIT64(idx) : 0;\
   735	        idx++;                                                                  \
   736	    } while (0)
   737	
   738	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE);
   739	    CL_SYNC_PDB(PDB_PROP_CL_FORCE_SNOOP_READS_AND_WRITES_WAR_BUG_410390);
   740	    CL_SYNC_PDB(PDB_PROP_CL_DISABLE_BR03_FLOW_CONTROL);
   741	    CL_SYNC_PDB(PDB_PROP_CL_ASLM_SUPPORTS_NV_LINK_UPGRADE);
   742	    CL_SYNC_PDB(PDB_PROP_CL_ASLM_SUPPORTS_FAST_LINK_UPGRADE);
   743	    CL_SYNC_PDB(PDB_PROP_CL_ASLM_SUPPORTS_HOT_RESET);
   744	    CL_SYNC_PDB(PDB_PROP_CL_ASLM_SUPPORTS_GEN2_LINK_UPGRADE);
   745	    CL_SYNC_PDB(PDB_PROP_CL_IS_CHIPSET_IN_ASPM_POR_LIST);
   746	    CL_SYNC_PDB(PDB_PROP_CL_ASPM_L0S_CHIPSET_DISABLED);
   747	    CL_SYNC_PDB(PDB_PROP_CL_ASPM_L1_CHIPSET_DISABLED);
   748	    CL_SYNC_PDB(PDB_PROP_CL_WAR_4802761_ENABLED);
   749	    CL_SYNC_PDB(PDB_PROP_CL_ASPM_L0S_CHIPSET_ENABLED_MOBILE_ONLY);
   750	    CL_SYNC_PDB(PDB_PROP_CL_ASPM_L1_CHIPSET_ENABLED_MOBILE_ONLY);
   751	    CL_SYNC_PDB(PDB_PROP_CL_ASPM_L1_UPSTREAM_PORT_SUPPORTED);
   752	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_GEN1_GEN2_SWITCH_CHIPSET_DISABLED);
   753	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_GEN1_GEN2_SWITCH_CHIPSET_DISABLED_GEFORCE);
   754	    CL_SYNC_PDB(PDB_PROP_CL_EXTENDED_TAG_FIELD_NOT_CAPABLE);
   755	    CL_SYNC_PDB(PDB_PROP_CL_NOSNOOP_NOT_CAPABLE);
   756	    CL_SYNC_PDB(PDB_PROP_CL_RELAXED_ORDERING_NOT_CAPABLE);
   757	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_FORCE_GEN2_ENABLE);
   758	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_GEN2_AT_LESS_THAN_X16_DISABLED);
   759	    CL_SYNC_PDB(PDB_PROP_CL_ROOTPORT_NEEDS_NOSNOOP_WAR);
   760	    CL_SYNC_PDB(PDB_PROP_CL_INTEL_CPU_ROOTPORT1_NEEDS_H57_WAR);
   761	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ);
   762	    CL_SYNC_PDB(PDB_PROP_CL_ON_PCIE_GEN3_PATSBURG);
   763	    CL_SYNC_PDB(PDB_PROP_CL_ALLOW_PCIE_GEN3_ON_PATSBURG_WITH_IVBE_CPU);
   764	    CL_SYNC_PDB(PDB_PROP_CL_BUG_999673_P2P_ARBITRARY_SPLIT_WAR);
   765	    CL_SYNC_PDB(PDB_PROP_CL_UPSTREAM_LTR_SUPPORTED);
   766	    CL_SYNC_PDB(PDB_PROP_CL_BUG_1340801_DISABLE_GEN3_ON_GIGABYTE_SNIPER_3);
   767	    CL_SYNC_PDB(PDB_PROP_CL_BUG_1681803_WAR_DISABLE_MSCG);
   768	    CL_SYNC_PDB(PDB_PROP_CL_PCIE_NON_COHERENT_USE_TC0_ONLY);
   769	    CL_SYNC_PDB(PDB_PROP_CL_UNSUPPORTED_CHIPSET);
   770	    CL_SYNC_PDB(PDB_PROP_CL_IS_CHIPSET_IO_COHERENT);
   771	    CL_SYNC_PDB(PDB_PROP_CL_DISABLE_IOMAP_WC);
   772	    CL_SYNC_PDB(PDB_PROP_CL_HAS_RESIZABLE_BAR_ISSUE);
   773	    CL_SYNC_PDB(PDB_PROP_CL_BUG_3751839_GEN_SPEED_WAR);
   774	    CL_SYNC_PDB(PDB_PROP_CL_BUG_3562968_WAR_ALLOW_PCIE_ATOMICS);
   775	    CL_SYNC_PDB(PDB_PROP_CL_WAR_AMD_5107271);
   776	
   777	#undef CL_SYNC_PDB
   778	
   779	    NV_ASSERT(idx < (sizeof(pGSI->clPdbProperties) * 8));
   780	
   781	    pGSI->Chipset = pCl->Chipset;
   782	    pGSI->FHBBusInfo = pCl->FHBBusInfo;
   783	    pGSI->chipsetIDInfo = pCl->chipsetIDInfo;
   784	
src/nvidia/src/kernel/platform/hwbc.c:544:         pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) &&
src/nvidia/src/kernel/platform/hwbc.c:626:         pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) &&
src/nvidia/src/kernel/platform/hwbc.c:1327:    if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) &&
src/nvidia/src/kernel/platform/chipset/chipset_info.c:150:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:182:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:238:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:329:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:350:        pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:376:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:403:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:425:        pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:442:    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:466:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:509:    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:559:                pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:945:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:989:        pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1024:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset.c:680:        return clInitPcie(pGpu, pCl);
src/nvidia/src/kernel/platform/chipset/chipset.c:738:    CL_SYNC_PDB(PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:60:static NvBool    objClInitGpuPortData(OBJGPU *, OBJCL *pCl);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:105:    if (!objClInitGpuPortData(pGpu, pCl))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:313:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:350:        if (!(pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE)       &&
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:356:                pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:369:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:383:                pCl->setProperty(pCl,PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:395:    if (!objClInitGpuPortData(pGpu, pCl))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:469:    if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) &&
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:482:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:585:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1116:        if (pGpu->getProperty(pGpu, PDB_PROP_GPU_BEHIND_BRIDGE))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1359:            pGpu->setProperty(pGpu, PDB_PROP_GPU_BEHIND_BRIDGE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1367:    if (pGpu->getProperty(pGpu, PDB_PROP_GPU_BEHIND_BRIDGE))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1548:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1612:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) ||
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1734:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) ||
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1799:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pPort->PCIEErrorCapPtr)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1811:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pPort->PCIEVCCapPtr)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1823:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pPort->PCIEL1SsCapPtr)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1835:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pPort->PCIEAcsCapPtr)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:2751:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pGpu->gpuClData.rootPort.PCIEErrorCapPtr)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:2764:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pGpu->gpuClData.rootPort.PCIEVCCapPtr)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:2777:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pGpu->gpuClData.rootPort.PCIEL1SsCapPtr)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3103:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) ||
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3146:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) ||
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3190:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) ||
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3234:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) ||
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3270:    if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3273:        if (!pGpu->getProperty(pGpu, PDB_PROP_GPU_BEHIND_BRIDGE))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3345:            pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3362:                    pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:4118:        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
src/nvidia/src/kernel/gpu_mgr/gpu_mgr.c:2823:    if (!pGpu->getProperty(pGpu, PDB_PROP_GPU_BEHIND_BRIDGE))
src/nvidia/src/kernel/gpu/bif/arch/ampere/kernel_bif_ga100.c:469:    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE)
src/nvidia/src/kernel/gpu/bif/arch/pascal/kernel_bif_gp10X.c:108:     if (pCl && !pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE)
src/nvidia/src/kernel/gpu/bif/arch/pascal/kernel_bif_gp10X.c:158:        if (pCl && !pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE)
src/nvidia/src/kernel/gpu/bif/kernel_bif.c:2021:        (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE)
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4487:    rpcInfo->bGpuBehindBridge         = pGpu->getProperty(pGpu, PDB_PROP_GPU_BEHIND_BRIDGE);

exec
/bin/bash -c "nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '1150,1393p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
exec
/bin/bash -c "nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '460,693p;965,1058p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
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
  1266	        pGpu->gpuClData.rootPort.DeviceID    = deviceID;
  1267	        pGpu->gpuClData.rootPort.VendorID    = vendorID;
  1268	
  1269	        objClSetPortCapsOffsets(pCl, &pGpu->gpuClData.rootPort);
  1270	    }
  1271	    else
  1272	    {
  1273	        // This is a valid topology if a PCIe-to-PCI bridge chip is being used.
  1274	        pGpu->gpuClData.rootPort.DeviceID  = PCI_INVALID_DEVICEID;
  1275	        pGpu->gpuClData.rootPort.VendorID  = PCI_INVALID_VENDORID;
  1276	    }
  1277	
  1278	    // Assuming that both BR03 and BR04 can exist on the same system
  1279	    pGpu->setProperty(pGpu, PDB_PROP_GPU_IS_BR03_PRESENT, objClBR03Exists(pGpu, pCl));
  1280	    pGpu->setProperty(pGpu, PDB_PROP_GPU_IS_BR04_PRESENT, objClBR04Exists(pGpu, pCl));
  1281	
  1282	    // board downstream port
  1283	    domain = gpuGetDomain(pGpu);
  1284	    handle = clFindBrdgUpstreamPort(pGpu, pCl, NV_FALSE, &bus, &device, &func, &vendorID, &deviceID, NULL);
  1285	    if (handle)
  1286	    {
  1287	        pGpu->gpuClData.boardDownstreamPort.addr.domain = domain;
  1288	        pGpu->gpuClData.boardDownstreamPort.addr.bus    = bus;
  1289	        pGpu->gpuClData.boardDownstreamPort.addr.device = device;
  1290	        pGpu->gpuClData.boardDownstreamPort.addr.func   = func;
  1291	        pGpu->gpuClData.boardDownstreamPort.addr.valid  = 0x1;
  1292	        pGpu->gpuClData.boardDownstreamPort.addr.handle = handle;
  1293	        pGpu->gpuClData.boardDownstreamPort.DeviceID    = deviceID;
  1294	        pGpu->gpuClData.boardDownstreamPort.VendorID    = vendorID;
  1295	
  1296	        objClSetPortCapsOffsets(pCl, &pGpu->gpuClData.boardDownstreamPort);
  1297	    }
  1298	    else if ( pGpu->getProperty(pGpu, PDB_PROP_GPU_IS_BR03_PRESENT) ||
  1299	              pGpu->getProperty(pGpu, PDB_PROP_GPU_IS_BR04_PRESENT) ) // Error
  1300	    {
  1301	        pGpu->gpuClData.boardDownstreamPort.DeviceID  = PCI_INVALID_DEVICEID;
  1302	        pGpu->gpuClData.boardDownstreamPort.VendorID  = PCI_INVALID_VENDORID;
  1303	        DBG_BREAKPOINT();
  1304	        return NV_FALSE;
  1305	    }
  1306	    // else: boardDownstreamPort data is not initialized, as it would
  1307	    // represent the GPU.  We do not access the PCIE config space of the GPU.
  1308	
  1309	    // board upstream port
  1310	    domain = gpuGetDomain(pGpu);
  1311	    handle = clFindBrdgUpstreamPort(pGpu, pCl, NV_TRUE, &bus, &device, &func, &vendorID, &deviceID, NULL);
  1312	    if (handle)
  1313	    {
  1314	        pGpu->gpuClData.boardUpstreamPort.addr.domain = domain;
  1315	        pGpu->gpuClData.boardUpstreamPort.addr.bus    = bus;
  1316	        pGpu->gpuClData.boardUpstreamPort.addr.device = device;
  1317	        pGpu->gpuClData.boardUpstreamPort.addr.func   = func;
  1318	        pGpu->gpuClData.boardUpstreamPort.addr.valid  = 0x1;
  1319	        pGpu->gpuClData.boardUpstreamPort.addr.handle = handle;
  1320	        pGpu->gpuClData.boardUpstreamPort.DeviceID    = deviceID;
  1321	        pGpu->gpuClData.boardUpstreamPort.VendorID    = vendorID;
  1322	
  1323	        objClSetPortCapsOffsets(pCl, &pGpu->gpuClData.boardUpstreamPort);
  1324	    }
  1325	    else if ( (!pGpu->getProperty(pGpu, PDB_PROP_GPU_IS_BR03_PRESENT)) &&
  1326	              (!pGpu->getProperty(pGpu, PDB_PROP_GPU_IS_BR04_PRESENT)) )
  1327	    {
  1328	        // No BR03, same as upstream port
  1329	        pGpu->gpuClData.boardUpstreamPort.addr.domain = pGpu->gpuClData.upstreamPort.addr.domain;
  1330	        pGpu->gpuClData.boardUpstreamPort.addr.bus    = pGpu->gpuClData.upstreamPort.addr.bus;
  1331	        pGpu->gpuClData.boardUpstreamPort.addr.device = pGpu->gpuClData.upstreamPort.addr.device;
  1332	        pGpu->gpuClData.boardUpstreamPort.addr.func   = pGpu->gpuClData.upstreamPort.addr.func;
  1333	        pGpu->gpuClData.boardUpstreamPort.addr.valid  = pGpu->gpuClData.upstreamPort.addr.valid;
  1334	        pGpu->gpuClData.boardUpstreamPort.addr.handle = pGpu->gpuClData.upstreamPort.addr.handle;
  1335	        pGpu->gpuClData.boardUpstreamPort.DeviceID    = pGpu->gpuClData.upstreamPort.DeviceID;
  1336	        pGpu->gpuClData.boardUpstreamPort.VendorID    = pGpu->gpuClData.upstreamPort.VendorID;
  1337	
  1338	        pGpu->gpuClData.boardUpstreamPort.PCIECapPtr       = pGpu->gpuClData.upstreamPort.PCIECapPtr;
  1339	        pGpu->gpuClData.boardUpstreamPort.PCIEErrorCapPtr  = pGpu->gpuClData.upstreamPort.PCIEErrorCapPtr;
  1340	        pGpu->gpuClData.boardUpstreamPort.PCIEVCCapPtr     = pGpu->gpuClData.upstreamPort.PCIEVCCapPtr;
  1341	        pGpu->gpuClData.boardUpstreamPort.PCIEL1SsCapPtr   = pGpu->gpuClData.upstreamPort.PCIEL1SsCapPtr;
  1342	    }
  1343	    else //Error
  1344	    {
  1345	        DBG_BREAKPOINT();
  1346	        return NV_FALSE;
  1347	    }
  1348	
  1349	    objClSetPcieHWBC(pGpu, pCl);
  1350	
  1351	    // set property to indicate whether the GPU is behind any bridge
  1352	    if (pGpu->gpuClData.rootPort.addr.valid && pGpu->gpuClData.upstreamPort.addr.valid)
  1353	    {
  1354	        if ((pGpu->gpuClData.rootPort.addr.domain != pGpu->gpuClData.upstreamPort.addr.domain) ||
  1355	            (pGpu->gpuClData.rootPort.addr.bus    != pGpu->gpuClData.upstreamPort.addr.bus) ||
  1356	            (pGpu->gpuClData.rootPort.addr.device != pGpu->gpuClData.upstreamPort.addr.device) ||
  1357	            (pGpu->gpuClData.rootPort.addr.func   != pGpu->gpuClData.upstreamPort.addr.func))
  1358	        {
  1359	            pGpu->setProperty(pGpu, PDB_PROP_GPU_BEHIND_BRIDGE, NV_TRUE);
  1360	        }
  1361	    }
  1362	    //
  1363	    // If GPU is behind bridge then to enable\disable ASPM L0S\L1 should
  1364	    // be decided based upon the link capability of the immediate bridge
  1365	    // with which GPU is connected (Bug 540109)
  1366	    //
  1367	    if (pGpu->getProperty(pGpu, PDB_PROP_GPU_BEHIND_BRIDGE))
  1368	    {
  1369	        if (pGpu->gpuClData.upstreamPort.addr.valid)
  1370	        {
  1371	            if (clPcieReadPortConfigReg(pGpu, pCl, &pGpu->gpuClData.upstreamPort,
  1372	                                           CL_PCIE_LINK_CAP, &linkCap) == NV_OK)
  1373	            {
  1374	                if (!CL_IS_L0_SUPPORTED(linkCap))
  1375	                {
  1376	                    pGpu->setProperty(pGpu,
  1377	                                      PDB_PROP_GPU_UPSTREAM_PORT_L0S_UNSUPPORTED,
  1378	                                      NV_TRUE);
  1379	                }
  1380	                if (!CL_IS_L1_SUPPORTED(linkCap))
  1381	                {
  1382	                    pGpu->setProperty(pGpu,
  1383	                                      PDB_PROP_GPU_UPSTREAM_PORT_L1_UNSUPPORTED,
  1384	                                      NV_TRUE);
  1385	                }
  1386	            }
  1387	            else
  1388	            {
  1389	                NV_PRINTF(LEVEL_ERROR,
  1390	                          "Error reading pcie link control status of upstream port\n");
  1391	                // disable L0\L1 support by default
  1392	                pGpu->setProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L0S_UNSUPPORTED, NV_TRUE);
  1393	                pGpu->setProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_UNSUPPORTED, NV_TRUE);

 succeeded in 0ms:
   460	    if (upstreamPortInfo[i].setupFunc)
   461	    {
   462	        if (NV_OK != upstreamPortInfo[i].setupFunc(pGpu, pCl))
   463	        {
   464	            NV_PRINTF(LEVEL_ERROR, "Upstream port Setup Function Error\n");
   465	        }
   466	    }
   467	
   468	    // Verify PCI Express Enhanced configuration space through vendor ID and device ID
   469	    if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) &&
   470	        pGpu->gpuClData.rootPort.addr.valid)
   471	    {
   472	        if (clPcieReadDword(pCl,
   473	               pGpu->gpuClData.rootPort.addr.domain,
   474	               pGpu->gpuClData.rootPort.addr.bus,
   475	               pGpu->gpuClData.rootPort.addr.device,
   476	               pGpu->gpuClData.rootPort.addr.func,
   477	               0)
   478	           != (NvU32)(pGpu->gpuClData.rootPort.VendorID | pGpu->gpuClData.rootPort.DeviceID << 16))
   479	        {
   480	            NV_PRINTF(LEVEL_ERROR,
   481	                      "*** PCI-E config space not consistent with PCI config space, root port vendor ID and device ID not equal!\n");
   482	            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
   483	            clFreePcieConfigSpaceBase(pCl);
   484	        }
   485	    }
   486	
   487	    rootPortLtrSupported = NV_FALSE;
   488	    pCl->setProperty(pCl, PDB_PROP_CL_UPSTREAM_LTR_SUPPORTED, NV_FALSE);
   489	
   490	    if (pGpu->gpuClData.rootPort.addr.valid)
   491	    {
   492	        if ((NV_OK == clPcieReadPortConfigReg(pGpu, pCl, &pGpu->gpuClData.rootPort,
   493	                                                CL_PCIE_DEV_CAP_2, &devCap2)) &&
   494	            (NV_OK == clPcieReadPortConfigReg(pGpu, pCl, &pGpu->gpuClData.rootPort,
   495	                                                CL_PCIE_DEV_CTRL_2, &devCtrl2)))
   496	        {
   497	            if (CL_IS_LTR_PORT_SUPPORTED(devCap2) && CL_IS_LTR_PORT_ENABLED(devCtrl2))
   498	            {
   499	                rootPortLtrSupported = NV_TRUE;
   500	            }
   501	        }
   502	    }
   503	
   504	    //
   505	    // No need to check upstream components' LTR support if root port
   506	    // does not support LTR
   507	    //
   508	    if (rootPortLtrSupported)
   509	    {
   510	        status = clCheckUpstreamLtrSupport(pGpu, pCl, &tempLtrSupported);
   511	        if (status == NV_OK && tempLtrSupported == NV_TRUE)
   512	        {
   513	            pCl->setProperty(pCl, PDB_PROP_CL_UPSTREAM_LTR_SUPPORTED, NV_TRUE);
   514	        }
   515	        else
   516	        {
   517	            NV_PRINTF(LEVEL_INFO, "LTR capability not supported.\n");
   518	        }
   519	    }
   520	
   521	    // Cache L1SS enablement info from chipset side
   522	    kbifCacheChipsetL1SubstatesEnable(pGpu, pKernelBif);
   523	
   524	    return NV_OK;
   525	}
   526	
   527	/*! @brief Check if we have PciePowerControl present and 
   528	 *         cache it for ASPM override
   529	 *
   530	 * @param[in]   pGpu       GPU object pointer
   531	 * @param[in]   pKernelBif KernelBif object pointer
   532	 */
   533	static void
   534	_objClIsPciePowerControlPresent
   535	(
   536	    OBJGPU    *pGpu,
   537	    KernelBif *pKernelBif
   538	)
   539	{
   540	    NvU32      pciePowerControlMask = 0;
   541	    NV_STATUS  status;
   542	
   543	    // Cache PCIe Power Control variable for ASPM override
   544	    status = kbifGetPciePowerControlValue(pGpu, pKernelBif, &pciePowerControlMask);
   545	    if (status != NV_OK)
   546	    {
   547	        pKernelBif->pciePowerControlInfo.bPciePowerControlPresent = NV_FALSE;
   548	        pKernelBif->pciePowerControlInfo.pciePowerControlValue    = 0;
   549	        NV_PRINTF(LEVEL_INFO, "None of the PCIe Power Control for ASPM override are available\n");
   550	    }
   551	    else
   552	    {
   553	        pKernelBif->pciePowerControlInfo.bPciePowerControlPresent = NV_TRUE;
   554	        pKernelBif->pciePowerControlInfo.pciePowerControlValue    = pciePowerControlMask;
   555	    }    
   556	}
   557	
   558	/*! @brief Check LTR capability throughout the hierarchy of
   559	 *         switches in between root port and endpoint.
   560	 *
   561	 * @param[i]   pGpu              GPU object pointer
   562	 * @param[i]   pCl               Core logic object pointer
   563	 * @param[out] pTempLtrSupported True if LTR is supported
   564	 */
   565	NV_STATUS
   566	clCheckUpstreamLtrSupport_IMPL
   567	(
   568	    OBJGPU  *pGpu,
   569	    OBJCL   *pCl,
   570	    NvBool  *pTempLtrSupported
   571	)
   572	{
   573	    NvU32      portCaps   = 0;
   574	    NvU32      domain     = gpuGetDomain(pGpu);
   575	    NvU8       bus        = gpuGetBus(pGpu);
   576	    NvU32      PCIECapPtr;
   577	    void      *pHandleUp;
   578	    NvU8       busUp, devUp, funcUp;
   579	    NvU16      vendorIDUp, deviceIDUp;
   580	    NvU32      devCap2;
   581	    NvU32      devCtrl2;
   582	    NV_STATUS  status  = NV_OK;
   583	    *pTempLtrSupported = NV_FALSE;
   584	
   585	    if (!pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
   586	    {
   587	        {
   588	            NV_PRINTF(LEVEL_NOTICE, "PCIE config space is inaccessible!\n");
   589	            status = NV_ERR_NOT_SUPPORTED;
   590	            goto clCheckUpstreamLtrSupport_exit;
   591	        }
   592	    }
   593	
   594	    do
   595	    {
   596	        // find upstream port
   597	        pHandleUp = clFindP2PBrdg(pCl, domain, bus,
   598	                                  &busUp, &devUp, &funcUp,
   599	                                  &vendorIDUp, &deviceIDUp);
   600	
   601	        // make sure handle was found
   602	        if (!pHandleUp)
   603	        {
   604	            status = NV_ERR_NOT_SUPPORTED;
   605	            goto clCheckUpstreamLtrSupport_exit;
   606	        }
   607	
   608	        status = clSetPortPcieCapOffset(pCl, pHandleUp, &PCIECapPtr);
   609	        if (status != NV_OK)
   610	        {
   611	            NV_PRINTF(LEVEL_INFO, "Capability pointer not found.\n");
   612	            status = NV_ERR_NOT_SUPPORTED;
   613	            goto clCheckUpstreamLtrSupport_exit;
   614	        }
   615	
   616	        devCap2  = osPciReadDword(pHandleUp,
   617	                                  CL_PCIE_DEV_CAP_2  - CL_PCIE_BEGIN + PCIECapPtr);
   618	        devCtrl2 = osPciReadDword(pHandleUp,
   619	                                  CL_PCIE_DEV_CTRL_2 - CL_PCIE_BEGIN + PCIECapPtr);
   620	
   621	        if ((!CL_IS_LTR_PORT_SUPPORTED(devCap2)) ||
   622	            (!CL_IS_LTR_PORT_ENABLED(devCtrl2)))
   623	        {
   624	            //
   625	            // Even if a single switch in the hierarchy doesn't support
   626	            // LTR, it has to be disabled. No need to check further.
   627	            //
   628	            *pTempLtrSupported = NV_FALSE;
   629	            status = NV_ERR_NOT_SUPPORTED;
   630	            goto clCheckUpstreamLtrSupport_exit;
   631	        }
   632	        portCaps = osPciReadDword(pHandleUp,
   633	                                  CL_PCIE_CAP - CL_PCIE_BEGIN + PCIECapPtr);
   634	
   635	        bus = busUp;
   636	    } while (!CL_IS_ROOT_PORT(portCaps));
   637	    *pTempLtrSupported = NV_TRUE;
   638	    status = NV_OK;
   639	
   640	clCheckUpstreamLtrSupport_exit:
   641	    return status;
   642	}
   643	
   644	/*! @brief Check PCIe Atomics capability throughout the hierarchy of
   645	 *         switches in between root port and endpoint.
   646	 *
   647	 * @param[in]  pGpu        GPU object pointer
   648	 * @param[in]  pCl         Core logic object pointer
   649	 * @param[out] pAtomicMask Mask of supported atomic size, including one or more of:
   650	 *                         OS_PCIE_CAP_MASK_REQ_ATOMICS_32
   651	 *                         OS_PCIE_CAP_MASK_REQ_ATOMICS_64
   652	 *                         OS_PCIE_CAP_MASK_REQ_ATOMICS_128
   653	 *
   654	 * @return NV_OK if PCIe Atomics is supported throughout the hierarchy, else
   655	 *         NV_ERR_NOT_SUPPORTED
   656	 */
   657	NV_STATUS
   658	clGetAtomicTypesSupported_IMPL
   659	(
   660	    NvU32  domain,
   661	    NvU8   bus,
   662	    OBJCL *pCl,
   663	    NvU32 *pAtomicMask
   664	)
   665	{
   666	    NvU32      portCaps    = 0;
   667	    NvBool     bRoutingCap = NV_TRUE;
   668	    NV_STATUS  status      = NV_OK;
   669	    NvU32      PCIECapPtr;
   670	    void      *pHandleUp;
   671	    NvU8       busUp, devUp, funcUp;
   672	    NvU16      vendorIDUp, deviceIDUp;
   673	
   674	    do
   675	    {
   676	        // find virtual P2P bridge
   677	        pHandleUp = clFindP2PBrdg(pCl, domain, bus,
   678	                                  &busUp, &devUp, &funcUp,
   679	                                  &vendorIDUp, &deviceIDUp);
   680	
   681	        // make sure handle was found
   682	        if (!pHandleUp)
   683	        {
   684	            status = NV_ERR_NOT_SUPPORTED;
   685	            goto clGetAtomicTypesSupported_exit;
   686	        }
   687	
   688	        status = clSetPortPcieCapOffset(pCl, pHandleUp, &PCIECapPtr);
   689	        if (status != NV_OK)
   690	        {
   691	            NV_PRINTF(LEVEL_INFO, "Capability pointer not found.\n");
   692	            status = NV_ERR_NOT_SUPPORTED;
   693	            goto clGetAtomicTypesSupported_exit;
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
   976	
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

exec
/bin/bash -c "nl -ba src/nvidia/src/kernel/platform/chipset/chipset.c | sed -n '644,686p'; nl -ba src/nvidia/src/kernel/gpu/gpu.c | sed -n '4822,4882p'; grep -RnE 'PDB_PROP_CL_UNSUPPORTED_CHIPSET|PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT' src/nvidia/src src/nvidia/arch | head -80" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
   644	                }
   645	            }
   646	        }
   647	    }
   648	    else
   649	    {
   650	        if (clPcieReadPortConfigReg(pGpu, pCl, &pGpu->gpuClData.upstreamPort,
   651	            CL_PCIE_LINK_CTRL_STATUS, &linkCtrl) != NV_OK)
   652	        {
   653	            bEnable = NV_TRUE;
   654	        }
   655	        else
   656	        {
   657	            if (!(linkCtrl & CL_PCIE_LINK_CTRL_STATUS_ASPM_L0S_BIT))
   658	            {
   659	                bEnable = NV_TRUE;
   660	            }
   661	        }
   662	    }
   663	
   664	    return bEnable;
   665	}
   666	
   667	NV_STATUS
   668	clInit_IMPL(
   669	    OBJGPU *pGpu,
   670	    OBJCL  *pCl
   671	)
   672	{
   673	    //
   674	    // Common code for all buses
   675	    //
   676	    (void)clInitMappingPciBusDevice(pGpu, pCl);
   677	
   678	    if (gpuGetBusIntfType_HAL(pGpu) == NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS)
   679	    {
   680	        return clInitPcie(pGpu, pCl);
   681	    }
   682	
   683	    return NV_OK; // no Init is needed for PCI
   684	}
   685	
   686	void
  4822	static void
  4823	gpuSetupVirtualGuestOwnedHW
  4824	(
  4825	    OBJHYPERVISOR *pHypervisor,
  4826	    OBJGPU *pGpu
  4827	)
  4828	{
  4829	    if (RMCFG_FEATURE_PLATFORM_MODS || IS_SIMULATION(pGpu))
  4830	    {
  4831	        // platform lacks method to issue PCI config read cycles (so, not detected).
  4832	        return;
  4833	    }
  4834	
  4835	    NvU32 cfgBaseAddressLow, domain;
  4836	    NvU8 bus = 0, device = 0;
  4837	    void *handle = NULL;
  4838	
  4839	    if ((pHypervisor == NULL) || !pHypervisor->bDetected || !pHypervisor->bIsHVMGuest)
  4840	        return;
  4841	
  4842	    domain = gpuGetDomain(pGpu);
  4843	    bus = gpuGetBus(pGpu);
  4844	    device = gpuGetDevice(pGpu);
  4845	
  4846	    handle = osPciInitHandle(domain, bus, device, 0, NULL, NULL);
  4847	
  4848	    _setPlatformNoHostbridgeDetect((handle == NULL) ? NV_FALSE : NV_TRUE);
  4849	
  4850	    if (handle == NULL)
  4851	    {
  4852	        return;
  4853	    }
  4854	
  4855	    pGpu->hPci = handle;
  4856	
  4857	    if (!IS_VIRTUAL_WITH_SRIOV(pGpu) && !IS_VIRTUAL(pGpu))
  4858	    {
  4859	        cfgBaseAddressLow = osPciReadDword(handle, NV_CONFIG_PCI_NV_5);
  4860	
  4861	        if (!IS_BAR_64(cfgBaseAddressLow))
  4862	        {
  4863	            if (osPciReadDword(handle, NV_CONFIG_PCI_NV_6) != 0)
  4864	            {
  4865	                // We can access the BAR2 from 0x18, so the BAR2 is moved by host.
  4866	                pGpu->bBar2MovedByVtd = NV_TRUE;
  4867	                NV_PRINTF(LEVEL_INFO, "VT-d moved BAR2 to 0x18.\n");
  4868	            }
  4869	            else
  4870	            {
  4871	                NV_PRINTF(LEVEL_INFO, "VT-d still keeps BAR2 at 0x1C.\n");
  4872	            }
  4873	        }
  4874	        else
  4875	        {
  4876	            pGpu->bBar1Is64Bit = NV_TRUE;
  4877	            NV_PRINTF(LEVEL_INFO, "VT-d is using a 64bit BAR1.\n");
  4878	        }
  4879	
  4880	        pGpu->bIsPassthru = NV_TRUE;
  4881	
  4882	        NV_PRINTF(LEVEL_INFO,
src/nvidia/src/kernel/platform/chipset/chipset.c:769:    CL_SYNC_PDB(PDB_PROP_CL_UNSUPPORTED_CHIPSET);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:282:        !pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:388:    else if (pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1041:    if (!pPfm->getProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT))
src/nvidia/src/kernel/gpu/bif/kernel_bif.c:131:    if (pCl->getProperty(pCl, PDB_PROP_CL_UNSUPPORTED_CHIPSET))
src/nvidia/src/kernel/gpu/gpu.c:168:    pPfm->setProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT, bValue);

exec
/bin/bash -c "grep -Rn 'typedef struct rpc_message_header\\|typedef struct.*GSP_MSG_QUEUE_ELEMENT' src | head -20; nl -ba src/nvidia/src/kernel/vgpu/rpc.c | sed -n '2080,2162p'; nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '6084,6120p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
src/nvidia/inc/kernel/gpu/gsp/message_queue_priv.h:43:typedef struct GSP_MSG_QUEUE_ELEMENT
src/nvidia/generated/g_rpc-message-header.h:41:typedef struct rpc_message_header_v03_00
  2080	        portMemCopy(vgpu_rpc_message_header_v, entryLength, pBuf8, entryLength);
  2081	
  2082	    // Set the correct length for this queue entry.
  2083	    vgpu_rpc_message_header_v->length = entryLength;
  2084	
  2085	    nvStatus = rpcSendMessage(pGpu, pRpc, &lastSequence);
  2086	    if (nvStatus != NV_OK)
  2087	    {
  2088	        NV_PRINTF(LEVEL_ERROR, "rpcSendMessage failed with status 0x%08x for fn %d!\n",
  2089	                  nvStatus, expectedFunc);
  2090	        NV_ASSERT(0);
  2091	        //
  2092	        // It has been observed that returning NV_ERR_BUSY_RETRY in a bad state (RPC
  2093	        // buffers full and not being serviced) can make things worse, i.e. turn RPC
  2094	        // failures into app hangs such that even nvidia-bug-report.sh gets stuck.
  2095	        // Avoid this for now while still returning the correct error in other cases.
  2096	        //
  2097	        return (nvStatus == NV_ERR_BUSY_RETRY) ? NV_ERR_GENERIC : nvStatus;
  2098	    }
  2099	    remainingSize -= entryLength;
  2100	    pBuf8   += entryLength;
  2101	
  2102	    // Copy the remaining buffers
  2103	    entryLength = pRpc->maxRpcSize - sizeof(rpc_message_header_v);
  2104	    while (remainingSize != 0)
  2105	    {
  2106	        if (entryLength > remainingSize)
  2107	            entryLength = remainingSize;
  2108	
  2109	        if (gpuIsCCFeatureEnabled(pGpu))
  2110	        {
  2111	            // Zero out the entire RPC message header to clear the state of previous chunk.
  2112	            portMemSet(vgpu_rpc_message_header_v, 0, sizeof(rpc_message_header_v));
  2113	        }
  2114	
  2115	        portMemCopy(rpc_message, entryLength, pBuf8, entryLength);
  2116	
  2117	        // Set the correct length for this queue entry.
  2118	        vgpu_rpc_message_header_v->length   = entryLength + sizeof(rpc_message_header_v);
  2119	        vgpu_rpc_message_header_v->function = NV_VGPU_MSG_FUNCTION_CONTINUATION_RECORD;
  2120	
  2121	        nvStatus = rpcSendMessage(pGpu, pRpc, &lastSequence);
  2122	        if (nvStatus != NV_OK)
  2123	        {
  2124	            NV_PRINTF(LEVEL_ERROR,
  2125	                      "rpcSendMessage failed with status 0x%08x for fn %d continuation record (remainingSize=0x%x)!\n",
  2126	                      nvStatus, expectedFunc, remainingSize);
  2127	            NV_ASSERT(0);
  2128	            //
  2129	            // It has been observed that returning NV_ERR_BUSY_RETRY in a bad state (RPC
  2130	            // buffers full and not being serviced) can make things worse, i.e. turn RPC
  2131	            // failures into app hangs such that even nvidia-bug-report.sh gets stuck.
  2132	            // Avoid this for now while still returning the correct error in other cases.
  2133	            //
  2134	            return (nvStatus == NV_ERR_BUSY_RETRY) ? NV_ERR_GENERIC : nvStatus;
  2135	        }
  2136	
  2137	        remainingSize -= entryLength;
  2138	        pBuf8         += entryLength;
  2139	        recordCount++;
  2140	    }
  2141	
  2142	    NV_ASSERT(lastSequence == (firstSequence + recordCount));
  2143	
  2144	    if (!bWait)
  2145	    {
  2146	        // In case of Async RPC, we are done here.
  2147	        return nvStatus;
  2148	    }
  2149	
  2150	    // Always receive at least one..
  2151	    waitSequence = firstSequence;
  2152	
  2153	    nvStatus = rpcRecvPoll(pGpu, pRpc, expectedFunc, waitSequence);
  2154	    if (nvStatus != NV_OK)
  2155	    {
  2156	        if (nvStatus == NV_ERR_TIMEOUT)
  2157	        {
  2158	            NV_PRINTF(LEVEL_ERROR, "rpcRecvPoll timedout for fn %d sequence %d!\n",
  2159	                      expectedFunc, waitSequence);
  2160	        }
  2161	        else
  2162	        {
  6084	/*!
  6085	 * Wait for GSP-RM initialization to complete.
  6086	 */
  6087	NV_STATUS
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

exec
/bin/bash -c "nl -ba src/nvidia/generated/g_rpc-message-header.h | sed -n '40,65p'; nl -ba src/nvidia/inc/kernel/gpu/gsp/message_queue_priv.h | sed -n '40,68p'; grep -n 'CL_PCIE_CONFIG_ACCESSIBLE\\|CL_UNSUPPORTED_CHIPSET\\|CL_ASPM_L1_UPSTREAM_PORT_SUPPORTED' src/nvidia/generated/g_chipset_nvoc.*; grep -n 'clIsL1SupportedForUpstreamPort\\|_Set_ASPM\\|_PORT_L1_POR_SUPPORTED' src/nvidia/src/kernel/platform/chipset/chipset*.c | head -80" in /home/darask/src/open-gpu-kernel-modules-595.99.02
exec
/bin/bash -c "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2370,2444p'; nl -ba src/nvidia/src/gpu/gsp_registry_595.rs | sed -n '16,165p'; grep -inE 'CPU0:|smpboot: CPU|model name|Hypervisor detected|PCI: [Cc]onventional' reports/blackwell-gb202-r595-attempt-serial.log; ls -l target/vm-gb202-oracle/ target/ext/ogkm-oracle/kernel-open/nvidia.ko; command -v busybox" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    40	
    41	typedef struct rpc_message_header_v03_00
    42	{
    43	    NvU32      header_version;
    44	    NvU32      signature;
    45	    NvU32      length;
    46	    NvU32      function;
    47	    NvU32      rpc_result;
    48	    NvU32      rpc_result_private;
    49	    NvU32      sequence;
    50	    rpc_message_rpc_union_field_v u;
    51	    rpc_generic_union rpc_message_data[];
    52	} rpc_message_header_v03_00;
    53	
    54	typedef rpc_message_header_v03_00 rpc_message_header_v;
    55	
    56	
    57	#endif
    58	
    59	#ifdef RPC_MESSAGE_GENERIC_UNION
    60	// This is a generic union, that will be used for the communication between the vmioplugin & guest RM.
    61	typedef union rpc_message_generic_union {
    62	    rpc_message_rpc_union_field_v03_00 rpc_union_field_v03_00;
    63	    rpc_message_rpc_union_field_v rpc_union_field_v;
    64	    rpc_message_header_v03_00 header_v03_00;
    65	    rpc_message_header_v header_v;
    40	//   Status queue header
    41	//   Status queue entries
    42	
    43	typedef struct GSP_MSG_QUEUE_ELEMENT
    44	{
    45	    NvU8  authTagBuffer[16];         // Authentication tag buffer.
    46	    NvU8  aadBuffer[16];             // AAD buffer.
    47	    NvU32 checkSum;                  // Set to value needed to make checksum always zero.
    48	    NvU32 seqNum;                    // Sequence number maintained by the message queue.
    49	    NvU32 elemCount;                 // Number of message queue elements this message has.
    50	    NV_DECLARE_ALIGNED(rpc_message_header_v rpc, 8);
    51	} GSP_MSG_QUEUE_ELEMENT;
    52	
    53	typedef struct _message_queue_info
    54	{
    55	    // Parameters
    56	    NvLength               commandQueueSize;
    57	    NvLength               statusQueueSize;
    58	    NvLength               queueElementHdrSize;
    59	    NvLength               queueElementSizeMin;
    60	    NvLength               queueElementSizeMax;
    61	    NvU32                  queueHeaderAlign;
    62	    NvU32                  queueElementAlign;
    63	
    64	    // Shared memory area.
    65	    void                  *pCommandQueue;
    66	    void                  *pStatusQueue;
    67	    rpc_message_header_v  *pRpcMsgBuf;    // RPC message buffer VA.
    68	
src/nvidia/generated/g_chipset_nvoc.h:310:    NvBool PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE;
src/nvidia/generated/g_chipset_nvoc.h:323:    NvBool PDB_PROP_CL_ASPM_L1_UPSTREAM_PORT_SUPPORTED;
src/nvidia/generated/g_chipset_nvoc.h:341:    NvBool PDB_PROP_CL_UNSUPPORTED_CHIPSET;
src/nvidia/generated/g_chipset_nvoc.h:391:#define PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE_BASE_CAST
src/nvidia/generated/g_chipset_nvoc.h:392:#define PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE_BASE_NAME PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE
src/nvidia/generated/g_chipset_nvoc.h:417:#define PDB_PROP_CL_ASPM_L1_UPSTREAM_PORT_SUPPORTED_BASE_CAST
src/nvidia/generated/g_chipset_nvoc.h:418:#define PDB_PROP_CL_ASPM_L1_UPSTREAM_PORT_SUPPORTED_BASE_NAME PDB_PROP_CL_ASPM_L1_UPSTREAM_PORT_SUPPORTED
src/nvidia/generated/g_chipset_nvoc.h:453:#define PDB_PROP_CL_UNSUPPORTED_CHIPSET_BASE_CAST
src/nvidia/generated/g_chipset_nvoc.h:454:#define PDB_PROP_CL_UNSUPPORTED_CHIPSET_BASE_NAME PDB_PROP_CL_UNSUPPORTED_CHIPSET
src/nvidia/src/kernel/platform/chipset/chipset.c:572:clIsL1SupportedForUpstreamPort_IMPL
src/nvidia/src/kernel/platform/chipset/chipset_info.c:52:void _Set_ASPM_L0S_L1(OBJCL *pCl, NvBool bDisableL0S, NvBool bDisableL1);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:242:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:262:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:299:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:574:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:619:            _Set_ASPM_L0S_L1(pCl, NV_FALSE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:639:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:705:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:723:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:744:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:760:    _Set_ASPM_L0S_L1(pCl, NV_FALSE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:788:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:958:    _Set_ASPM_L0S_L1(pCl, NV_FALSE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:998:    _Set_ASPM_L0S_L1(pCl, NV_FALSE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1085:    _Set_ASPM_L0S_L1(pCl, NV_FALSE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1098:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1127:    _Set_ASPM_L0S_L1(pCl, NV_FALSE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1142:    _Set_ASPM_L0S_L1(pCl, NV_FALSE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1160:    _Set_ASPM_L0S_L1(pCl, NV_FALSE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_info.c:1470:_Set_ASPM_L0S_L1
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:82:extern void _Set_ASPM_L0S_L1(OBJCL *, NvBool, NvBool);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1057:    if (clIsL1SupportedForUpstreamPort(pGpu, pCl))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1444:                        pGpu->setProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_POR_SUPPORTED, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3394:                _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3405:            _Set_ASPM_L0S_L1(pCl, NV_FALSE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3427:            _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3438:            _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3446:            _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3467:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3469:    pGpu->setProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_POR_SUPPORTED, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3485:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3487:    pGpu->setProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_POR_SUPPORTED, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3500:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_TRUE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3517:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3532:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_FALSE);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3547:    _Set_ASPM_L0S_L1(pCl, NV_TRUE, NV_FALSE);

 succeeded in 0ms:
  2370	}
  2371	
  2372	/// Containment only: stops new requests from the function.
  2373	unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
  2374	    unsafe { nv_rs_pci_bus_master(pci, false) }
  2375	}
  2376	
  2377	/// Builds the two init-RPC payloads into the workspace: `GspSystemInfo` from the PCI
  2378	/// function (`_kgspPrepareSystemInfo`) and the stock registry table
  2379	/// (`_kgspPrepareRegistry`, `nv-reg.h` defaults).
  2380	#[inline(never)]
  2381	fn prepare_r595_payloads(
  2382	    ws: &mut GspWorkspace,
  2383	    dma: &mut LinuxDma,
  2384	    pci: *mut core::ffi::c_void,
  2385	) -> Result<(), i32> {
  2386	    use nv_rs_core::gpu::{gsp_registry_595, gsp_sysinfo_595};
  2387	    // Allocated (zeroed) by the DMA adapter; owned by the workspace until release_r595.
  2388	    ws.r595_notify = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2389	    let notify = ws.r595_notify.as_ref().ok_or(-12)?.mapping.address;
  2390	    let mut f = HostPciInfoFfi::default();
  2391	    let rc = unsafe { nv_rs_pci_host_info(pci, &mut f) };
  2392	    if rc != 0 {
  2393	        return Err(rc);
  2394	    }
  2395	    let h = gsp_sysinfo_595::HostPciInfo {
  2396	        bar0: f.bar0,
  2397	        bar1: f.bar1,
  2398	        bar2: f.bar2,
  2399	        bar0_is_64bit: f.bar0_is_64bit != 0,
  2400	        domain: f.domain,
  2401	        bus: f.bus,
  2402	        slot: f.slot,
  2403	        vendor_id: f.vendor,
  2404	        device_id: f.device,
  2405	        subsystem_vendor_id: f.subsystem_vendor,
  2406	        subsystem_id: f.subsystem_device,
  2407	        revision_id: f.revision,
  2408	        link_cap: f.link_cap,
  2409	        device_control2: f.device_control2,
  2410	        flr_supported: f.flr_supported != 0,
  2411	        is_primary: f.is_primary != 0,
  2412	        kvm_passthrough_guest: f.kvm_guest != 0,
  2413	        max_user_va: f.max_user_va,
  2414	        host_page_size: f.page_size,
  2415	        preserve_video_memory_allocations: false,
  2416	    };
  2417	    let mut info = gsp_sysinfo_595::GspSystemInfo595::for_host(&h);
  2418	    info.notify_op_shared_surface_phys_addr = notify;
  2419	    info.encode(&mut ws.r595_sysinfo).ok_or(-22)?;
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
    16	//! `nb_reg_table` keys (not a notebook GPU).
    17	
    18	/// `nv_parms[]` names in table order.
    19	pub const NV_PARMS_595: [&str; 37] = [
    20	    "ResmanDebugLevel",
    21	    "RmLogonRC",
    22	    "ModifyDeviceFiles",
    23	    "DeviceFileUID",
    24	    "DeviceFileGID",
    25	    "DeviceFileMode",
    26	    "InitializeSystemMemoryAllocations",
    27	    "UsePageAttributeTable",
    28	    "EnableMSI",
    29	    "EnablePCIeGen3",
    30	    "MemoryPoolSize",
    31	    "KMallocHeapMaxSize",
    32	    "VMallocHeapMaxSize",
    33	    "IgnoreMMIOCheck",
    34	    "EnableStreamMemOPs",
    35	    "EnableUserNUMAManagement",
    36	    "NvLinkDisable",
    37	    "RmProfilingAdminOnly",
    38	    "PreserveVideoMemoryAllocations",
    39	    "UseKernelSuspendNotifiers",
    40	    "EnableS0ixPowerManagement",
    41	    "S0ixPowerManagementVideoMemoryThreshold",
    42	    "DynamicPowerManagement",
    43	    "DynamicPowerManagementVideoMemoryThreshold",
    44	    "TegraGpuPgMask",
    45	    "RegisterPCIDriver",
    46	    "EnablePCIERelaxedOrderingMode",
    47	    "EnableResizableBar",
    48	    "EnableGpuFirmware",
    49	    "EnableGpuFirmwareLogs",
    50	    "RmNvlinkBandwidthLinkCount",
    51	    "EnableDbgBreakpoint",
    52	    "OpenRmEnableUnsupportedGpus",
    53	    "DmaRemapPeerMmio",
    54	    "ImexChannelCount",
    55	    "CreateImexChannel0",
    56	    "EnableSystemMemoryPools",
    57	];
    58	
    59	/// `nv-reg.h` defaults, index-matched to [`NV_PARMS_595`].
    60	pub const NV_PARMS_595_DEFAULTS: [u32; 37] = [
    61	    !0,    // ResmanDebugLevel
    62	    1,     // RmLogonRC
    63	    1,     // ModifyDeviceFiles
    64	    0,     // DeviceFileUID
    65	    0,     // DeviceFileGID
    66	    0o666, // DeviceFileMode
    67	    1,     // InitializeSystemMemoryAllocations
    68	    !0,    // UsePageAttributeTable
    69	    1,     // EnableMSI
    70	    0,     // EnablePCIeGen3
    71	    0,     // MemoryPoolSize
    72	    0,     // KMallocHeapMaxSize
    73	    0,     // VMallocHeapMaxSize
    74	    0,     // IgnoreMMIOCheck
    75	    0,     // EnableStreamMemOPs
    76	    1,     // EnableUserNUMAManagement
    77	    0,     // NvLinkDisable
    78	    1,     // RmProfilingAdminOnly
    79	    2,     // PreserveVideoMemoryAllocations (_AUTO)
    80	    0,     // UseKernelSuspendNotifiers
    81	    0,     // EnableS0ixPowerManagement
    82	    256,   // S0ixPowerManagementVideoMemoryThreshold
    83	    3,     // DynamicPowerManagement
    84	    200,   // DynamicPowerManagementVideoMemoryThreshold
    85	    !0,    // TegraGpuPgMask
    86	    1,     // RegisterPCIDriver
    87	    0,     // EnablePCIERelaxedOrderingMode
    88	    0,     // EnableResizableBar
    89	    0x12,  // EnableGpuFirmware (_DEFAULT_VALUE)
    90	    2,     // EnableGpuFirmwareLogs (_ENABLE_ON_DEBUG)
    91	    0,     // RmNvlinkBandwidthLinkCount
    92	    0,     // EnableDbgBreakpoint
    93	    1,     // OpenRmEnableUnsupportedGpus
    94	    1,     // DmaRemapPeerMmio (_ENABLE)
    95	    2048,  // ImexChannelCount
    96	    0,     // CreateImexChannel0
    97	    0x211, // EnableSystemMemoryPools (_DEFAULT)
    98	];
    99	
   100	/// Per-GPU keys from `initUnixSpecificRegistry`, in packed (reverse-write) order.
   101	pub const UNIX_PER_GPU_KEYS_595: [&str; 2] = ["RMForcePcieConfigSave", "RMSecBusResetEnable"];
   102	
   103	const ENTRY_COUNT: usize = NV_PARMS_595.len() + UNIX_PER_GPU_KEYS_595.len();
   104	/// `REGISTRY_TABLE_ENTRY_TYPE_DWORD`.
   105	const TYPE_DWORD: u8 = 1;
   106	
   107	/// The `(name, value)` of packed entry `i` (no allocation; kernel-stack friendly).
   108	fn entry(values: &[u32; 37], i: usize) -> (&'static str, u32) {
   109	    if i < NV_PARMS_595.len() {
   110	        let j = NV_PARMS_595.len() - 1 - i;
   111	        (NV_PARMS_595[j], values[j])
   112	    } else {
   113	        (UNIX_PER_GPU_KEYS_595[i - NV_PARMS_595.len()], 1)
   114	    }
   115	}
   116	
   117	/// Exact packed size for any `values`.
   118	pub fn stock_registry_size_595() -> usize {
   119	    let mut n = 8 + 16 * ENTRY_COUNT;
   120	    let mut i = 0;
   121	    while i < ENTRY_COUNT {
   122	        n += entry(&NV_PARMS_595_DEFAULTS, i).0.len() + 1;
   123	        i += 1;
   124	    }
   125	    n
   126	}
   127	
   128	/// Writes the packed table (`PACKED_REGISTRY_TABLE`) for `values` (index-matched to
   129	/// [`NV_PARMS_595`]). Returns the size, `None` if `out` is too small.
   130	pub fn encode_stock_registry_595(values: &[u32; 37], out: &mut [u8]) -> Option<usize> {
   131	    let total = stock_registry_size_595();
   132	    let o = out.get_mut(..total)?;
   133	    crate::gpu::gsp_queues::zero_bytes_novec(o);
   134	    o[0..4].copy_from_slice(&(total as u32).to_le_bytes());
   135	    o[4..8].copy_from_slice(&(ENTRY_COUNT as u32).to_le_bytes());
   136	    let mut name_at = 8 + 16 * ENTRY_COUNT;
   137	    for i in 0..ENTRY_COUNT {
   138	        let (name, value) = entry(values, i);
   139	        let e = 8 + 16 * i;
   140	        o[e..e + 4].copy_from_slice(&(name_at as u32).to_le_bytes());
   141	        o[e + 4] = TYPE_DWORD;
   142	        o[e + 8..e + 12].copy_from_slice(&value.to_le_bytes());
   143	        o[e + 12..e + 16].copy_from_slice(&4u32.to_le_bytes());
   144	        crate::gpu::gsp_queues::copy_bytes_novec(
   145	            &mut o[name_at..name_at + name.len()],
   146	            name.as_bytes(),
   147	        );
   148	        name_at += name.len() + 1; // NUL already zeroed
   149	    }
   150	    Some(total)
   151	}
   152	
   153	#[cfg(test)]
   154	mod tests {
   155	    extern crate std;
   156	    use super::*;
   157	    use crate::gpu::gsp_rpc::{encode_packed_registry, RegistryEntry, RegistryValue};
   158	    use std::vec::Vec;
   159	
   160	    #[test]
   161	    fn matches_generic_packer_in_stock_order() {
   162	        let mut v = NV_PARMS_595_DEFAULTS;
   163	        v[18] = 1; // PreserveVideoMemoryAllocations=1, as modprobe.d sets it on this host
   164	        let mut entries: Vec<RegistryEntry<'_>> = NV_PARMS_595
   165	            .iter()
30:[    0.000000] Hypervisor detected: KVM
177:[    0.158448] smpboot: CPU0: 12th Gen Intel(R) Core(TM) i9-12900KS (family: 0x6, model: 0x97, stepping: 0x2)
-rw-rw-r-- 1 darask darask 36774144 Dec  4 12:38 target/ext/ogkm-oracle/kernel-open/nvidia.ko

target/vm-gb202-oracle/:
total 77980
-rw-rw-r-- 1 darask darask 79840675 Dec  4 12:40 initramfs.cpio.gz
-rw-rw-r-- 1 darask darask       65 Dec  4 12:40 module.sha256
drwxrwxr-x 8 darask darask     4096 Dec  4 12:40 root
/usr/bin/busybox

exec
/bin/bash -c "nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '1055,1128p;1391,1433p'; nl -ba kernel-open/nvidia/nv-procfs.c | sed -n '78,128p'; grep -RnE 'gpuGetBusIntfType_[A-Z]|bIsHVMGuest = ' src/nvidia/src/kernel | head -70" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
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
  1391	                // disable L0\L1 support by default
  1392	                pGpu->setProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L0S_UNSUPPORTED, NV_TRUE);
  1393	                pGpu->setProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_UNSUPPORTED, NV_TRUE);
  1394	            }
  1395	        }
  1396	    }
  1397	
  1398	    //
  1399	    // We must check for specific ports on which we should always support ASPM L1.
  1400	    // This allows us to include ASPM L1 support on specific ports, such as PEX
  1401	    // slots coming off the CPU rather than the chipset.  POR for which to support
  1402	    // is generally determined by HW.  SW then adds it here.
  1403	    //
  1404	
  1405	    if (!pGpu->getProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_UNSUPPORTED))
  1406	    {
  1407	        NvU16 vendorID;
  1408	        NvU16 deviceID;
  1409	
  1410	        if (pGpu->gpuClData.upstreamPort.addr.valid)
  1411	        {
  1412	            vendorID = pGpu->gpuClData.upstreamPort.VendorID;
  1413	            deviceID = pGpu->gpuClData.upstreamPort.DeviceID;
  1414	        }
  1415	        else if (pGpu->gpuClData.rootPort.addr.valid)
  1416	        {
  1417	            vendorID = pGpu->gpuClData.rootPort.VendorID;
  1418	            deviceID = pGpu->gpuClData.rootPort.DeviceID;
  1419	        }
  1420	        else
  1421	        {
  1422	            vendorID = PCI_INVALID_VENDORID;
  1423	            deviceID = PCI_INVALID_DEVICEID;
  1424	        }
  1425	
  1426	        //
  1427	        // Any root ports not in our list remains off the supported list.  That
  1428	        // means ASPM L1 support will be dictated by the chipset POR as a whole,
  1429	        // and not on a per-root-port basis.
  1430	        //
  1431	
  1432	        switch(vendorID)
  1433	        {
    78	{
    79	    nvidia_stack_t *sp;
    80	    struct semaphore sp_lock;
    81	
    82	    nv_state_t *nv;
    83	
    84	    void *data;
    85	    off_t off;
    86	} nv_procfs_private_t;
    87	
    88	/*
    89	 * Status messages directly corresponding to states in nv_numa_states_t.
    90	 */
    91	static const char *nv_numa_status_messages[] =
    92	{
    93	    "disabled",
    94	    "offline",
    95	    "online_in_progress",
    96	    "online",
    97	    "online_failed",
    98	    "offline_in_progress",
    99	    "offline_failed",
   100	};
   101	
   102	static int
   103	nv_procfs_read_gpu_info(
   104	    struct seq_file *s,
   105	    void *v
   106	)
   107	{
   108	    nv_state_t *nv = s->private;
   109	    nv_linux_state_t *nvl = NV_GET_NVL_FROM_NV_STATE(nv);
   110	    struct pci_dev *pci_dev = nvl->pci_dev;
   111	    char *type;
   112	    const char *name;
   113	    char *uuid;
   114	    nvidia_stack_t *sp = NULL;
   115	
   116	    if (nv_kmem_cache_alloc_stack(&sp) != 0)
   117	    {
   118	        return 0;
   119	    }
   120	
   121	    name = rm_get_device_name(pci_dev->device,
   122	                              pci_dev->subsystem_vendor,
   123	                              pci_dev->subsystem_device);
   124	
   125	    seq_printf(s, "Model: \t\t %s\n", name);
   126	    seq_printf(s, "IRQ:   \t\t %d\n", nv->interrupt_line);
   127	
   128	    if (nv->nv_uuid_cache.valid)
src/nvidia/src/kernel/platform/chipset/chipset.c:678:    if (gpuGetBusIntfType_HAL(pGpu) == NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS)
src/nvidia/src/kernel/platform/chipset/chipset.c:696:    if (gpuGetBusIntfType_HAL(pGpu) == NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS)
src/nvidia/src/kernel/platform/chipset/chipset.c:713:    switch (gpuGetBusIntfType_HAL(pGpu))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:968:    NvU32      busIntfType = gpuGetBusIntfType_HAL(pGpu);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1148:    busIntfType = gpuGetBusIntfType_HAL(pGpu);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1234:        if ((gpuGetBusIntfType_HAL(pGpu) != NV2080_CTRL_BUS_INFO_TYPE_FPCI) &&
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1782:    if ((gpuGetBusIntfType_HAL(pGpu) !=
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1888:    if ((gpuGetBusIntfType_HAL(pGpu) !=
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1927:    if ((gpuGetBusIntfType_HAL(pGpu) !=
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1973:    if ((gpuGetBusIntfType_HAL(pGpu) !=
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:2735:    if ((gpuGetBusIntfType_HAL(pGpu) !=
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3604:    if ((gpuGetBusIntfType_HAL(pGpu) ==
src/nvidia/src/kernel/gpu/bif/kernel_bif.c:146:    if ((gpuGetBusIntfType_HAL(pGpu) == NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS) &&
src/nvidia/src/kernel/gpu/bif/kernel_bif.c:1471:    if (gpuGetBusIntfType_HAL(pGpu) != NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS)
src/nvidia/src/kernel/gpu/rc/kernel_rc.c:470:    if (pKernelBif == NULL || gpuGetBusIntfType_HAL(pGpu) !=
src/nvidia/src/kernel/gpu/bus/kern_bus_ctrl.c:265:                pBusInfos[i].data = gpuGetBusIntfType_HAL(pGpu);
src/nvidia/src/kernel/gpu/bus/kern_bus_ctrl.c:470:                pBusInfos[i].data = gpuGetBusIntfType_HAL(pGpu);
src/nvidia/src/kernel/gpu/mc/kernel_mc.c:205:        gpuGetBusIntfType_HAL(pGpu) != NV2080_CTRL_BUS_INFO_TYPE_AXI)
src/nvidia/src/kernel/gpu/gpu.c:721:    NvU32 busType = gpuGetBusIntfType_HAL(pGpu);

exec
/bin/bash -c "patch --dry-run --batch -p0 -i /mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff; nl -ba src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c | sed -n '567,602p'; grep -nE 'PrepareRegistry|SET_REGISTRY|GSP_SET_SYSTEM_INFO' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
Ignoring potentially dangerous file name /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c
File src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c is read-only; trying to patch anyway
patch: **** Can't create temporary file /tmp/poN1scEU : Read-only file system
   567	            goto done;
   568	        }
   569	        else
   570	        {
   571	            pMQI->txBufferFull = 0;
   572	        }
   573	
   574	        portMemCopy(pNextElement, pMQI->queueElementSizeMin,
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
4558:_kgspPrepareRegistry
4607:    NV_RM_RPC_GSP_SET_SYSTEM_INFO(pGpu, status);
4610:        NV_ASSERT_OK_FAILED("NV_RM_RPC_GSP_SET_SYSTEM_INFO", status);
4614:    NV_RM_RPC_SET_REGISTRY(pGpu, status);
4617:        NV_ASSERT_OK_FAILED("NV_RM_RPC_SET_REGISTRY", status);
4974:    NV_CHECK_OK_OR_GOTO(status, LEVEL_ERROR, _kgspPrepareRegistry(pGpu, pKernelGsp), done);

exec
/bin/bash -c "nl -ba src/nvidia/src/kernel/gpu/gpu.c | sed -n '143,175p'; nl -ba src/nvidia/src/kernel/platform/chipset/chipset.c | sed -n '564,621p'; grep -RnE 'bIsHVMGuest|define gpuGetBusIntfType|gpuGetBusIntfType_[A-Za-z0-9]+\\(' src/nvidia/generated/g_gpu_nvoc.h src/nvidia/src/kernel/virtualization src/nvidia/src/kernel/hypervisor src/nvidia/arch/nvalloc/unix 2>/dev/null | head -100; grep -n 'objClGpuIs3DController' src/nvidia/src/kernel/platform/chipset/chipset_pcie.c; grep -Rn 'PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE.*NV_TRUE' src/nvidia --exclude='*chipset*' | head -35" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
   143	
   144	static void _gpuInitPciHandle(OBJGPU *pGpu);
   145	static void _gpuInitPhysicalRmApi(OBJGPU *pGpu);
   146	static NV_STATUS _gpuAllocateInternalObjects(OBJGPU *pGpu);
   147	static void _gpuFreeInternalObjects(OBJGPU *pGpu);
   148	static NV_STATUS _gpuSetResetRequiredState(OBJGPU *pGpu, NvBool newState);
   149	
   150	typedef struct
   151	{
   152	    NvS32   childOrderIndex;
   153	    NvS32   instanceID;
   154	    NvU32   flags;
   155	    NvBool  bStarted;
   156	} ENGLIST_ITER, *PENGLIST_ITER;
   157	
   158	typedef struct _GPU_REFRESH_RECOVERY_ACTION_PARAMS {
   159	    NvBool bSquashXid;
   160	} GPU_REFRESH_RECOVERY_ACTION_PARAMS;
   161	
   162	static ENGLIST_ITER gpuGetEngineOrderListIter(OBJGPU *pGpu, NvU32 flags);
   163	static NvBool gpuGetNextInEngineOrderList(OBJGPU *pGpu, ENGLIST_ITER *pIt, ENGDESCRIPTOR *pEngDesc);
   164	
   165	static inline void _setPlatformNoHostbridgeDetect(NvBool bValue)
   166	{
   167	    OBJPFM *pPfm = SYS_GET_PFM(SYS_GET_INSTANCE());
   168	    pPfm->setProperty(pPfm, PDB_PROP_PFM_NO_HOSTBRIDGE_DETECT, bValue);
   169	}
   170	
   171	static NV_STATUS       _gpuChildNvocClassInfoGet(OBJGPU *pGpu, NVOC_CLASS_ID classId, const NVOC_CLASS_INFO **ppClassInfo);
   172	
   173	static void _gpuStatePreLoadEngineFailureStore(
   174	    OBJGPU *pGpu, NV_STATUS status, const OBJENGSTATE *pEngstate, NvU64 startTimens, const ENGDESCRIPTOR *pEngDescriptorList, NvU32 curEngDescIdx);
   175	static void _gpuStatePreLoadUnknownFailureStore(
   564	 * @brief Check if ASPM L1 is supported from upstream component
   565	 *
   566	 * @param[in] pGpu GPU object pointer
   567	 * @param[in] pCl  CL  object pointer
   568	 *
   569	 * @return NV_TRUE if L1 is supported
   570	 */
   571	NvBool
   572	clIsL1SupportedForUpstreamPort_IMPL
   573	(
   574	    OBJGPU *pGpu,
   575	    OBJCL  *pCl
   576	)
   577	{
   578	    NvU32     linkCap;
   579	    NvBool    bSupported = NV_FALSE;
   580	    NV_STATUS status     = NV_OK;
   581	
   582	    if (pGpu->gpuClData.upstreamPort.addr.valid)
   583	    {
   584	        status = clPcieReadPortConfigReg(pGpu, pCl, &pGpu->gpuClData.upstreamPort, CL_PCIE_LINK_CAP, &linkCap);
   585	        if (status == NV_OK)
   586	        {
   587	            if ((CL_IS_L1_SUPPORTED(linkCap)))
   588	            {
   589	                bSupported = NV_TRUE;
   590	            }
   591	        }
   592	    }
   593	    else if (pGpu->gpuClData.rootPort.addr.valid)
   594	    {
   595	        status = clPcieReadPortConfigReg(pGpu, pCl, &pGpu->gpuClData.rootPort, CL_PCIE_LINK_CAP, &linkCap);
   596	        if (status == NV_OK)
   597	        {
   598	            if ((CL_IS_L1_SUPPORTED(linkCap)))
   599	            {
   600	                bSupported = NV_TRUE;
   601	            }
   602	        }
   603	    }
   604	
   605	    return bSupported;
   606	}
   607	
   608	/*!
   609	 * @brief Check if L0s mask is enabled for upstream component
   610	 *
   611	 * @param[in] pGpu GPU object pointer
   612	 * @param[in] pCl  CL  object pointer
   613	 *
   614	 * @return NV_TRUE if mask is enabled (implies L0s is disabled)
   615	 */
   616	NvBool
   617	clIsL0sMaskEnabledForUpstreamPort_IMPL
   618	(
   619	    OBJGPU *pGpu,
   620	    OBJCL  *pCl
   621	)
src/nvidia/generated/g_gpu_nvoc.h:3514:#define gpuGetBusIntfType_FNPTR(pGpu) pGpu->__gpuGetBusIntfType__
src/nvidia/generated/g_gpu_nvoc.h:3515:#define gpuGetBusIntfType(pGpu) gpuGetBusIntfType_DISPATCH(pGpu)
src/nvidia/generated/g_gpu_nvoc.h:3516:#define gpuGetBusIntfType_HAL(pGpu) gpuGetBusIntfType_DISPATCH(pGpu)
src/nvidia/generated/g_gpu_nvoc.h:3919:static inline NvU32 gpuGetBusIntfType_DISPATCH(struct OBJGPU *pGpu) {
src/nvidia/generated/g_gpu_nvoc.h:5013:static inline NvU32 gpuGetBusIntfType_28ceda(struct OBJGPU *pGpu){
src/nvidia/generated/g_gpu_nvoc.h:5017:static inline NvU32 gpuGetBusIntfType_f222ee(struct OBJGPU *pGpu){
src/nvidia/generated/g_gpu_nvoc.h:5021:static inline NvU32 gpuGetBusIntfType_2f2c74(struct OBJGPU *pGpu){
src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:96:    if ((rmStatus = _hypervisorOps[pHypervisor->type].hypervisorPostDetection(pOS, &pHypervisor->bIsHVMGuest)) != NV_OK)
src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:99:    if (pHypervisor->type == OS_HYPERVISOR_HYPERV && !pHypervisor->bIsHVMGuest)
src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:119:    if (pHypervisor->bIsHVMGuest)
src/nvidia/arch/nvalloc/unix/src/os-hypervisor.c:961:    if (!(pHypervisor && pHypervisor->bIsHVMGuest &&
src/nvidia/arch/nvalloc/unix/src/osapi.c:5050:    if ((pHypervisor != NULL) && pHypervisor->bIsHVMGuest)
src/nvidia/arch/nvalloc/unix/src/os.c:3456:    if (pKernelBif == NULL || gpuGetBusIntfType_HAL(pGpu) !=
73:static NV_STATUS objClGpuIs3DController(OBJGPU *);
984:    if (objClGpuIs3DController(pGpu) != NV_OK)
3563:objClGpuIs3DController(OBJGPU *pGpu)

exec
/bin/bash -c "grep -RnE 'bIsHVMGuest|UNSUPPORTED_CHIPSET.*(NV_TRUE|=)|chipsetL1ssEnable[[:space:]]*=' src/nvidia/src src/nvidia/generated | head -85; grep -nE 'bIsHVMGuest|clUpdatePcieConfig\\(|clInit\\(pGpu|gpuSetupVirtualGuestOwnedHW\\(' src/nvidia/src/kernel/gpu/gpu.c; nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '434,462p'; grep -Rn 'PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE' src/nvidia/arch || true" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:3332:    if (pHypervisor && pHypervisor->bIsHVMGuest)
src/nvidia/src/kernel/gpu/bif/kernel_bif.c:713:            pKernelBif->chipsetL1ssEnable = L1SsCap.Control1Reg;
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4432:        rpcInfo->chipsetL1ssEnable = pKernelBif->chipsetL1ssEnable;
src/nvidia/src/kernel/gpu/gpu.c:4839:    if ((pHypervisor == NULL) || !pHypervisor->bDetected || !pHypervisor->bIsHVMGuest)
src/nvidia/src/kernel/os/os_init.c:255:        (!IS_VIRTUAL(pGpu) && !(pHypervisor && pHypervisor->bDetected && pHypervisor->bIsHVMGuest)))
src/nvidia/src/kernel/os/os_init.c:334:        (!IS_VIRTUAL(pGpu) && !(pHypervisor && pHypervisor->bDetected && pHypervisor->bIsHVMGuest)))
src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:96:    if ((rmStatus = _hypervisorOps[pHypervisor->type].hypervisorPostDetection(pOS, &pHypervisor->bIsHVMGuest)) != NV_OK)
src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:99:    if (pHypervisor->type == OS_HYPERVISOR_HYPERV && !pHypervisor->bIsHVMGuest)
src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:119:    if (pHypervisor->bIsHVMGuest)
src/nvidia/generated/g_hypervisor_nvoc.h:105:    NvBool bIsHVMGuest;
98:static void      gpuSetupVirtualGuestOwnedHW(OBJHYPERVISOR *, OBJGPU *);
4361:    gpuSetupVirtualGuestOwnedHW(pHypervisor, pGpu);
4839:    if ((pHypervisor == NULL) || !pHypervisor->bDetected || !pHypervisor->bIsHVMGuest)
   434	        }
   435	        else
   436	            pHWBC = pHWBC->pSibling;
   437	    }
   438	
   439	    for (i=0; rootPortInfo[i].vendorID; i++)
   440	        if (pGpu->gpuClData.rootPort.VendorID == rootPortInfo[i].vendorID &&
   441	            pGpu->gpuClData.rootPort.DeviceID == rootPortInfo[i].deviceID)
   442	            break;
   443	
   444	    if (rootPortInfo[i].setupFunc)
   445	    {
   446	        if (NV_OK != rootPortInfo[i].setupFunc(pGpu, pCl)) {
   447	            NV_PRINTF(LEVEL_ERROR, "*** Root Port Setup Function Error\n");
   448	        }
   449	    }
   450	
   451	    for (i = 0; upstreamPortInfo[i].vendorID; i++)
   452	    {
   453	        if (pGpu->gpuClData.upstreamPort.VendorID == upstreamPortInfo[i].vendorID &&
   454	            pGpu->gpuClData.upstreamPort.DeviceID == upstreamPortInfo[i].deviceID)
   455	        {
   456	            break;
   457	        }
   458	    }
   459	
   460	    if (upstreamPortInfo[i].setupFunc)
   461	    {
   462	        if (NV_OK != upstreamPortInfo[i].setupFunc(pGpu, pCl))

exec
/bin/bash -c "strings target/ext/ogkm-oracle/kernel-open/nvidia.ko | grep -F NVORACLE | head -12; busybox sh -c 'minor="'$(printf "Device Minor: '"\\t 0\\n\" | sed -n \"s/"'^Device Minor: *//p"); printf "%s" "$minor" | od -An -tx1; set -- /dev/nvidia$minor; printf "argc=%s args=<%s><%s>'"\\n\" \""'$#" "$1" "$2"'"'; busybox sh -c 'timeout 1 sh -c \"sleep 3\"; echo rc="'$?'"' " in /mnt/6tb/nvdriver
 succeeded in 1012ms:
NVRM: NVORACLE wpr %03x %s
NVRM: NVORACLE initdone result 0x%x private 0x%x
NVRM: NVORACLE tx %u len %u fn 0x%x seq %u gpu %x
NVRM: NVORACLE %u %05x %s
 09 20 30
argc=2 args=</dev/nvidia><0>
Terminated
rc=143

exec
/bin/bash -c "nl -ba src/nvidia/src/kernel/gpu/bif/kernel_bif.c | sed -n '687,721p'; nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '1763,1799p;3308,3345p'; grep -ni 'KVM' src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c; grep -nE 'rpc.*SetRegistry|rpc.*GspSetSystemInfo' src/nvidia/src/kernel/vgpu/rpc.c" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
   687	
   688	/*!
   689	 * @brief Cache L1substates info from chipset or bridge behind the GPUs.
   690	 *
   691	 * @param[in]  pGpu       GPU object pointer
   692	 * @param[in]  pKernelBif Kernel BIF object pointer
   693	 */
   694	void
   695	kbifCacheChipsetL1SubstatesEnable_IMPL
   696	(
   697	    OBJGPU    *pGpu,
   698	    KernelBif *pKernelBif
   699	)
   700	{
   701	    OBJSYS                  *pSys = SYS_GET_INSTANCE();
   702	    OBJCL                   *pCl  = SYS_GET_CL(pSys);
   703	    PexL1SubstateCapability  L1SsCap;
   704	    NvBool                   bChipsetPcipmL12Enabled;
   705	    NvBool                   bChipsetPcipmL11Enabled;
   706	    NvBool                   bChipsetAspmL12Enabled;
   707	    NvBool                   bChipsetAspmL11Enabled;
   708	
   709	    if (pGpu->gpuClData.upstreamPort.addr.valid)
   710	    {
   711	        if (pCl && (clPcieReadL1SsCapability(pGpu, pCl, &L1SsCap) == NV_OK))
   712	        {
   713	            pKernelBif->chipsetL1ssEnable = L1SsCap.Control1Reg;
   714	
   715	            bChipsetPcipmL12Enabled = FLD_TEST_DRF(2080, _CTRL_BUS_INFO_PCIE_L1_SS_CTRL1, _PCIPM_L1_2_ENABLED, _YES, L1SsCap.Control1Reg);
   716	            bChipsetPcipmL11Enabled = FLD_TEST_DRF(2080, _CTRL_BUS_INFO_PCIE_L1_SS_CTRL1, _PCIPM_L1_1_ENABLED, _YES, L1SsCap.Control1Reg);
   717	            bChipsetAspmL12Enabled  = FLD_TEST_DRF(2080, _CTRL_BUS_INFO_PCIE_L1_SS_CTRL1, _ASPM_L1_2_ENABLED,  _YES, L1SsCap.Control1Reg);
   718	            bChipsetAspmL11Enabled  = FLD_TEST_DRF(2080, _CTRL_BUS_INFO_PCIE_L1_SS_CTRL1, _ASPM_L1_1_ENABLED,  _YES, L1SsCap.Control1Reg);
   719	
   720	            //
   721	            // L1 PM substates can be done with ASPM or PCI-PM
  1763	                pPort->PCIEAcsCapPtr = cap_next;
  1764	                break;
  1765	        }
  1766	        cap_next = REF_VAL(PCIE_CAP_HEADER_NEXT, value);
  1767	    }
  1768	
  1769	    return NV_OK;
  1770	}
  1771	
  1772	NV_STATUS
  1773	clPcieReadPortConfigReg_IMPL
  1774	(
  1775	    OBJGPU   *pGpu,
  1776	    OBJCL    *pCl,
  1777	    PORTDATA *pPort,
  1778	    NvU32     offset,
  1779	    NvU32    *value
  1780	)
  1781	{
  1782	    if ((gpuGetBusIntfType_HAL(pGpu) !=
  1783	         NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS) ||
  1784	        !pPort->addr.valid)
  1785	    {
  1786	        return NV_ERR_GENERIC;
  1787	    }
  1788	
  1789	    if ((offset >= CL_PCIE_BEGIN) && (offset <= CL_PCIE_END))
  1790	    {
  1791	        if (pPort->PCIECapPtr)
  1792	            *value = osPciReadDword(pPort->addr.handle,
  1793	                                    offset - CL_PCIE_BEGIN + pPort->PCIECapPtr);
  1794	        else
  1795	            return NV_ERR_GENERIC;
  1796	    }
  1797	    else if ((offset >= CL_AER_BEGIN) && (offset <= CL_AER_END))
  1798	    {
  1799	        if (pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE) && pPort->PCIEErrorCapPtr)
  3308	    // Socket 0 default PCIE location is bus = 0x7f, device = 0x1e, func = 0x3
  3309	    NvU16 bus = 0x7f;
  3310	    NvU8 device = 0x1e;
  3311	    NvU8 func = 3;
  3312	    void *handle;
  3313	    NvU16 vendorID, deviceID;
  3314	    NvU32 val;
  3315	    NvU32 eax, ebx, ecx, edx;
  3316	    NvBool bC0orC1CPUID = NV_FALSE;
  3317	
  3318	    // Determine if CPU is C0/C1 Stepping by CPUID
  3319	    if (osNv_cpuid(1, 0, &eax, &ebx, &ecx, &edx))
  3320	    {
  3321	        // CPUID is returned to eax
  3322	        bC0orC1CPUID = (eax == INTEL_C0_OR_C1_CPUID);
  3323	    }
  3324	
  3325	    pCl->setProperty(pCl, PDB_PROP_CL_ROOTPORT_NEEDS_NOSNOOP_WAR, NV_TRUE);
  3326	
  3327	    if (pGpu == NULL)
  3328	    {
  3329	        return NV_ERR_GENERIC;
  3330	    }
  3331	    // For GPU passthrough case, bail out and remain on Gen3.
  3332	    if (pHypervisor && pHypervisor->bIsHVMGuest)
  3333	    {
  3334	        return NV_OK;
  3335	    }
  3336	    // The CAPID logic only works for detecting C0 vs C1 CPU
  3337	    // So we need to rule out other CPUs first and apply this logic only for C0/C1 CPU (Bug 1694363)
  3338	    if (bC0orC1CPUID)
  3339	    {
  3340	        domain = gpuGetDomain(pGpu);
  3341	        handle = osPciInitHandle(domain, (NvU8)bus, device, func,
  3342	                                        &vendorID, &deviceID);
  3343	        if (handle && (vendorID == 0x8086) &&
  3344	            ((deviceID & 0xfff0) == INTEL_HASWELL_POWER_CONTROL_UNIT_DEVICE_ID) &&
  3345	            pCl->getProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE))
45:    _hypervisorOps[OS_HYPERVISOR_KVM]    = kvmHypervisorOps;
253:        pHypervisor->type = OS_HYPERVISOR_KVM;
10769:NV_STATUS rpcGspSetSystemInfo_v17_00
10814:NV_STATUS rpcSetRegistry_v17_00

exec
/bin/bash -c "nl -ba tools/blackwell/build_gb202_oracle_initramfs.sh | head -81; python3 -B -c \"import runpy; d=runpy.run_path('tools/blackwell/oracle_diff.py'); print('registry',len(d['registry_ours']()))\"; git -C /home/darask/src/open-gpu-kernel-modules-595.99.02 apply --check -p0 /mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff" in /mnt/6tb/nvdriver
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
    13	#   GB202_ORACLE_STAGE=open_fail|open_timeout|probe|insmod|no_gpu   where it stopped;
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
    52	    hexdump -C /sys/bus/pci/devices/$bdf/config
    53	    cat /sys/bus/pci/devices/$bdf/resource
    54	    echo GB202_ORACLE_CONFIG_END
    55	    if ! insmod /nvidia.ko; then
    56	        stage=insmod
    57	    else
    58	        drv=$(basename "$(readlink /sys/bus/pci/devices/$bdf/driver)" 2>/dev/null)
    59	        # The stock minor of this BDF (/proc/driver/nvidia/gpus/<bdf>/information).
    60	        minor=$(sed -n 's/^Device Minor: *//p' /proc/driver/nvidia/gpus/$bdf/information 2>/dev/null)
    61	        echo GB202_ORACLE_BOUND driver=$drv minor=$minor
    62	        if [ "$drv" != nvidia ] || [ -z "$minor" ]; then
    63	            stage=probe
    64	        else
    65	            [ -e /dev/nvidiactl ] || mknod /dev/nvidiactl c 195 255
    66	            [ -e /dev/nvidia$minor ] || mknod /dev/nvidia$minor c 195 $minor
    67	            # One open: stock RmInitAdapter boots GSP-RM; the close lets stock tear down.
    68	            timeout 180 sh -c "exec 3</dev/nvidia$minor; exec 3<&-"; rc=$?
    69	            echo GB202_ORACLE_OPEN_RC=$rc
    70	            if [ $rc -eq 0 ]; then stage=open_ok; elif [ $rc -eq 143 ]; then stage=open_timeout; else stage=open_fail; fi
    71	            sleep 2
    72	            # Teardown evidence, separate from the open verdict.
    73	            if rmmod nvidia; then echo GB202_ORACLE_RMMOD_OK; else echo GB202_ORACLE_RMMOD_FAIL; fi
    74	        fi
    75	    fi
    76	fi
    77	echo GB202_ORACLE_DMESG_BEGIN
    78	dmesg
    79	echo GB202_ORACLE_DMESG_END
    80	echo GB202_ORACLE_STAGE=$stage
    81	sync
registry 39

exec
/bin/bash -c "nl -ba src/nvidia/generated/g_gpu_nvoc.h | sed -n '5010,5026p'; grep -n '__gpuGetBusIntfType__ =' src/nvidia/generated/g_gpu_nvoc.c; grep -RnwE 'clInit\\(pGpu, pCl\\)|clInitDeviceInfo\\(pCl, pGpu\\)|clInitDeviceInfo\\(pGpu, pCl\\)|clInitPropertiesFromRegistry\\(pGpu, pCl\\)' src/nvidia; nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '3562,3594p'; grep -n 'PCIE_CONFIG_ACCESSIBLE\\|UNSUPPORTED_CHIPSET' src/nvidia/generated/g_chipset_nvoc.c; grep -RnE 'clUpdatePcieConfig\\(pGpu|clInitPcie\\(pGpu' src/nvidia | head -30" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
  5010	    return NV_ERR_NOT_SUPPORTED;
  5011	}
  5012	
  5013	static inline NvU32 gpuGetBusIntfType_28ceda(struct OBJGPU *pGpu){
  5014	    return (1);
  5015	}
  5016	
  5017	static inline NvU32 gpuGetBusIntfType_f222ee(struct OBJGPU *pGpu){
  5018	    return (8);
  5019	}
  5020	
  5021	static inline NvU32 gpuGetBusIntfType_2f2c74(struct OBJGPU *pGpu){
  5022	    return (3);
  5023	}
  5024	
  5025	static inline NV_STATUS gpuWriteBusConfigReg_395e98(struct OBJGPU *pGpu, NvU32 index, NvU32 value){
  5026	    return NV_ERR_NOT_SUPPORTED;
1212:        pThis->__gpuGetBusIntfType__ = &gpuGetBusIntfType_28ceda;
1218:            pThis->__gpuGetBusIntfType__ = &gpuGetBusIntfType_f222ee;
1222:            pThis->__gpuGetBusIntfType__ = &gpuGetBusIntfType_2f2c74;
src/nvidia/arch/nvalloc/unix/src/osinit.c:1425:    return clInit(pGpu, pCl);
src/nvidia/src/kernel/gpu/gpu.c:575:        clInitPropertiesFromRegistry(pGpu, pCl);
  3562	static NV_STATUS
  3563	objClGpuIs3DController(OBJGPU *pGpu)
  3564	{
  3565	    NvU8 bus, dev;
  3566	    NvU32 domain;
  3567	    NvU16 vendorID, deviceID;
  3568	    void *handle;
  3569	
  3570	    domain = gpuGetDomain(pGpu);
  3571	    bus    = gpuGetBus(pGpu);
  3572	    dev    = gpuGetDevice(pGpu);
  3573	
  3574	    // read at bus, device (we're always function 0)
  3575	    handle = osPciInitHandle(domain, bus, dev, 0, &vendorID, &deviceID);
  3576	    if (!handle)
  3577	    {
  3578	        NV_PRINTF(LEVEL_ERROR, "GPU Config Space not accessible \n");
  3579	        return NV_ERR_GENERIC;
  3580	    }
  3581	
  3582	    if (osPciReadWord(handle, PCI_COMMON_CLASS_SUBCLASS) == PCI_COMMON_CLASS_SUBBASECLASS_3DCTRL)
  3583	    {
  3584	        pGpu->setProperty(pGpu, PDB_PROP_GPU_3D_CONTROLLER, NV_TRUE);
  3585	    }
  3586	
  3587	    return NV_OK;
  3588	}
  3589	
  3590	NV_STATUS
  3591	clPcieGetMaxCapableLinkWidth_IMPL
  3592	(
  3593	    OBJCL  *pCl,
  3594	    OBJGPU *pGpu,
src/nvidia/arch/nvalloc/unix/src/osinit.c:1009:        return clInitPcie(pGpu, pCl);
src/nvidia/src/kernel/platform/chipset/chipset.c:680:        return clInitPcie(pGpu, pCl);
src/nvidia/src/kernel/platform/chipset/chipset.c:698:        clUpdatePcieConfig(pGpu, pCl);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1158:    clUpdatePcieConfig(pGpu, pCl);

exec
/bin/bash -c "nl -ba src/nvidia/src/kernel/vgpu/rpc.c | sed -n '10765,10885p'; grep -RinE 'default.*chipset|PCIE_CONFIG_ACCESSIBLE' src/nvidia/inc/kernel/platform/chipset src/nvidia/generated/g_chipset_nvoc.c | head -40; grep -n 'PDB_PROP_CL_\\|__nvoc_init_dataField' src/nvidia/generated/g_chipset_nvoc.c | head -95; grep -Rnw 'CHIPSET_UNKNOWN\\|CL_UNKNOWN' src/nvidia/src/kernel/platform/chipset | head -22" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
 10765	 * memory addresses to use.
 10766	 *
 10767	 * This is an init RPC for GSP-RM early boot.
 10768	 */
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
 10863	            pRegTable = (PACKED_REGISTRY_TABLE *)&rpc_message;
 10864	        }
 10865	
 10866	        portMemCopy(pRegTable, regTableSize, pKernelGsp->pRegTable, regTableSize);
 10867	
 10868	        if (largeRpcBuffer != NULL)
 10869	        {
 10870	            status = _issueRpcAsyncLarge(pGpu, pRpc, totalSize, largeRpcBuffer);
 10871	        }
 10872	        else
 10873	        {
 10874	            vgpu_rpc_message_header_v->length = totalSize;
 10875	            status = _issueRpcAsync(pGpu, pRpc);
 10876	        }
 10877	
 10878	        portMemFree(largeRpcBuffer);
 10879	    }
 10880	
 10881	    return status;
 10882	}
 10883	
 10884	NV_STATUS rpcDumpProtobufComponent_v18_12
 10885	(
30:void __nvoc_init_dataField_OBJCL(OBJCL*);
96:void __nvoc_init_dataField_OBJCL(OBJCL *pThis) {
98:    pThis->setProperty(pThis, PDB_PROP_CL_HAS_RESIZABLE_BAR_ISSUE, NV_FALSE);
99:    pThis->setProperty(pThis, PDB_PROP_CL_BUG_3751839_GEN_SPEED_WAR, NV_FALSE);
113:    __nvoc_init_dataField_OBJCL(pCl);

exec
/bin/bash -c "nl -ba src/nvidia/arch/nvalloc/unix/src/osinit.c | sed -n '966,1016p;1390,1430p'; nl -ba src/nvidia/src/kernel/gpu/gpu.c | sed -n '4326,4378p'; nl -ba src/nvidia/generated/g_gpu_nvoc.c | sed -n '1205,1228p'; grep -n 'NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS' src/common/sdk/nvidia/inc/ctrl/ctrl2080/ctrl2080bus.h; grep -Rn 'kvmPostDetection\\|kvmHypervisorPostDetection' src/nvidia" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 exited 1 in 0ms:
   966	            memmgrSetPmaForcePersistence(pMemoryManager, NV_TRUE);
   967	
   968	            // Monolithic uses Fifolite channel which doesn't support Virtual mode
   969	            if (!pMemoryManager->bUseVirtualCopyOnSuspend)
   970	            {
   971	                pKernelMemorySystem->bPreserveComptagBackingStoreOnSuspend = NV_TRUE;
   972	            }
   973	        }
   974	    }
   975	
   976	    // Check if SMMU can be enabled on PushBuffer Aperture
   977	    nv_get_disp_smmu_stream_ids(nv, &dispIsoStreamId, &dispNisoStreamId);
   978	    if (dispNisoStreamId != NV_U32_MAX)
   979	    {
   980	        pGpu->setProperty(pGpu, PDB_PROP_GPU_DISP_PB_REQUIRES_SMMU_BYPASS, NV_FALSE);
   981	    }
   982	    else
   983	    {
   984	        pGpu->setProperty(pGpu, PDB_PROP_GPU_DISP_PB_REQUIRES_SMMU_BYPASS, NV_TRUE);
   985	    }
   986	
   987	    if (pGpu->getProperty(pGpu, PDB_PROP_GPU_TRIGGER_PCIE_FLR))
   988	    {
   989	        nv->flags |= NV_FLAG_TRIGGER_FLR;
   990	    }
   991	
   992	    if (pGpu->getProperty(pGpu, PDB_PROP_GPU_IS_SOC_SDM))
   993	    {
   994	        nv->flags |= NV_FLAG_HAS_CONSOLE_IN_SYSMEM_CARVEOUT;
   995	    }
   996	}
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
  1390	    nv_state_t *nv = NV_GET_NV_STATE(pGpu);
  1391	    nv_priv_t  *nvp = NV_GET_NV_PRIV(nv);
  1392	
  1393	    NV_PRINTF(LEVEL_INFO, "osInitMapping:\n");
  1394	
  1395	    // Some PCI BIOSs leave the ROM mapped.  This causes problems if it overlays system RAM.  Just disable it.
  1396	    GPU_BUS_CFG_WR32(pGpu, NV_CONFIG_PCI_NV_12, 0);
  1397	
  1398	    // make sure our PCI latency timer is sufficient (max it out)
  1399	    GPU_BUS_CFG_WR32(pGpu, NV_CONFIG_PCI_NV_3,
  1400	        DRF_DEF(_CONFIG, _PCI_NV_3, _LATENCY_TIMER, _248_CLOCKS));
  1401	
  1402	    if (pCl != NULL)
  1403	    {
  1404	        initCoreLogic(pGpu);
  1405	    }
  1406	    nvp->flags |= NV_INIT_FLAG_CORE_LOGIC;
  1407	
  1408	    return NV_OK;
  1409	
  1410	} // end of osInitMapping()
  1411	
  1412	static NV_STATUS
  1413	initCoreLogic(
  1414	    OBJGPU *pGpu
  1415	)
  1416	{
  1417	    OBJSYS *pSys = SYS_GET_INSTANCE();
  1418	    OBJCL *pCl = SYS_GET_CL(pSys);
  1419	
  1420	#if defined(NVCPU_X86_64)
  1421	    if (!os_pat_supported())
  1422	        pSys->setProperty(pSys, PDB_PROP_SYS_PAT_UNSUPPORTED, NV_TRUE);
  1423	#endif
  1424	
  1425	    return clInit(pGpu, pCl);
  1426	}
  1427	
  1428	static NV_STATUS
  1429	teardownCoreLogic(
  1430	    OBJOS  *pOS,
  4326	    NvBool bNoHostBridgeDetected = NV_TRUE;
  4327	
  4328	    if (pGpu->bIsSOC || pGpu->getProperty(pGpu, PDB_PROP_GPU_TEGRA_SOC_NVDISPLAY))
  4329	    {
  4330	        return NV_OK;
  4331	    }
  4332	
  4333	    // Using Hypervisor native interface to detect
  4334	    if (pHypervisor && (!pHypervisor->bDetected))
  4335	        hypervisorDetection(pHypervisor, pOS);
  4336	
  4337	    gpumgrGetGpuAttachInfo(NULL, &gpuAttachMask);
  4338	    gpuInstance = 0;
  4339	
  4340	    config = GPU_REG_RD32(pGpu, NV_PMC_BOOT_1);
  4341	
  4342	    if (FLD_TEST_DRF(_PMC, _BOOT_1, _VGPU, _VF, config))
  4343	    {
  4344	        NV_ASSERT(pGpu->bIsVirtualWithSriov);
  4345	
  4346	        bIsVirtual = NV_TRUE;
  4347	        pGpu->bPipelinedPteMemEnabled = NV_TRUE;
  4348	    }
  4349	    else
  4350	    {
  4351	        bNoHostBridgeDetected = NV_FALSE;
  4352	    }
  4353	
  4354	    _setPlatformNoHostbridgeDetect(bNoHostBridgeDetected);
  4355	
  4356	    if (!pGpu->bSriovEnabled && !IS_VIRTUAL_WITH_SRIOV(pGpu))
  4357	    {
  4358	        pGpu->bWarBug200577889SriovHeavyEnabled = NV_FALSE;
  4359	    }
  4360	
  4361	    gpuSetupVirtualGuestOwnedHW(pHypervisor, pGpu);
  4362	
  4363	    // Checking if the VM is already vGPU enabled.
  4364	    // NMOS and vGPU cannot be simultaneously enabled on a VM.
  4365	    if (pGpu->bIsPassthru)
  4366	    {
  4367	        while ((pGpuTemp = gpumgrGetNextGpu(gpuAttachMask, &gpuInstance)) != NULL)
  4368	        {
  4369	            if (IS_VIRTUAL(pGpuTemp))
  4370	            {
  4371	                NV_PRINTF(LEVEL_ERROR,
  4372	                          "vGPU and Passthrough not supported simultaneously on the same VM.\n");
  4373	                pGpu->bIsPassthru = NV_FALSE;
  4374	                return NV_ERR_NOT_SUPPORTED;
  4375	            }
  4376	        }
  4377	    }
  4378	
  1205	            pThis->__gpuPowerOnHda__ = &gpuPowerOnHda_395e98;
  1206	        }
  1207	    }
  1208	
  1209	    // gpuGetBusIntfType -- halified (3 hals) body
  1210	    if (( ((rmVariantHal_HalVarIdx >> 5) == 0UL) && ((1UL << (rmVariantHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* RmVariantHal: VF */ 
  1211	    {
  1212	        pThis->__gpuGetBusIntfType__ = &gpuGetBusIntfType_28ceda;
  1213	    }
  1214	    else
  1215	    {
  1216	        if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
  1217	        {
  1218	            pThis->__gpuGetBusIntfType__ = &gpuGetBusIntfType_f222ee;
  1219	        }
  1220	        else
  1221	        {
  1222	            pThis->__gpuGetBusIntfType__ = &gpuGetBusIntfType_2f2c74;
  1223	        }
  1224	    }
  1225	
  1226	    // gpuWriteBusConfigReg -- halified (3 hals) body
  1227	    if (( ((chipHal_HalVarIdx >> 5) == 3UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x0000a000UL) )) /* ChipHal: T234D | T264D */ 
  1228	    {
86: *       NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS
151: *       NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS
237: *       NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS
255: *    NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS
345:#define NV2080_CTRL_BUS_INFO_TYPE_PCI_EXPRESS                               (0x00000003)

exec
/bin/bash -c "nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '4455,4510p'; grep -nE '(\\*p.*gpu\\.|pGpu->).*UPSTREAM_PORT_L.*|UNSUPPORTED_CHIPSET' src/nvidia/generated/g_gpu_nvoc.c | head -30; grep -inE 'PCIE_CONFIG_ACCESSIBLE|ASPM_POR|UNSUPPORTED_CHIPSET' src/nvidia/generated/g_chipset_nvoc.h | head -25" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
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
  4475	    if (pCl != NULL)
  4476	    {
  4477	        clSyncWithGsp(pCl, rpcInfo);
  4478	    }
  4479	
  4480	    rpcInfo->hostPageSize = osGetPageSize();
  4481	
  4482	    // Fill in the cached ACPI method data
  4483	    rpcInfo->acpiMethodData = pGpu->acpiMethodData;
  4484	    rpcInfo->bSystemHasMux = pGpu->bSystemHasMux;
  4485	
  4486	    // Fill in ASPM related GPU flags
  4487	    rpcInfo->bGpuBehindBridge         = pGpu->getProperty(pGpu, PDB_PROP_GPU_BEHIND_BRIDGE);
  4488	    rpcInfo->bUpstreamL0sUnsupported  = pGpu->getProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L0S_UNSUPPORTED);
  4489	    rpcInfo->bUpstreamL1Unsupported   = pGpu->getProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_UNSUPPORTED);
  4490	    rpcInfo->bUpstreamL1PorSupported  = pGpu->getProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_POR_SUPPORTED);
  4491	    rpcInfo->bUpstreamL1PorMobileOnly = pGpu->getProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_POR_MOBILE_ONLY);
  4492	    rpcInfo->upstreamAddressValid     = pGpu->gpuClData.upstreamPort.addr.valid;
  4493	
  4494	    rpcInfo->hypervisorType           = hypervisorGetHypervisorType(pHypervisor);
  4495	    rpcInfo->virtualConfigBits        = pGpu->virtualConfigBits;
  4496	    rpcInfo->bIsPassthru              = pGpu->bIsPassthru;
  4497	
  4498	    // Fill in VF related GPU flags
  4499	    rpcInfo->gspVFInfo.totalVFs           = pGpu->sriovState.totalVFs;
  4500	    rpcInfo->gspVFInfo.firstVFOffset      = pGpu->sriovState.firstVFOffset;
  4501	    rpcInfo->gspVFInfo.FirstVFBar0Address = pGpu->sriovState.firstVFBarAddress[0];
  4502	    rpcInfo->gspVFInfo.FirstVFBar1Address = pGpu->sriovState.firstVFBarAddress[1];
  4503	    rpcInfo->gspVFInfo.FirstVFBar2Address = pGpu->sriovState.firstVFBarAddress[2];
  4504	    rpcInfo->gspVFInfo.b64bitBar0         = pGpu->sriovState.b64bitVFBar0;
  4505	    rpcInfo->gspVFInfo.b64bitBar1         = pGpu->sriovState.b64bitVFBar1;
  4506	    rpcInfo->gspVFInfo.b64bitBar2         = pGpu->sriovState.b64bitVFBar2;
  4507	
  4508	    OBJTMR *pTmr = GPU_GET_TIMER(pGpu);
  4509	    rpcInfo->sysTimerOffsetNs = pTmr->sysTimerOffsetNs;
  4510	
310:    NvBool PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE;
317:    NvBool PDB_PROP_CL_IS_CHIPSET_IN_ASPM_POR_LIST;
341:    NvBool PDB_PROP_CL_UNSUPPORTED_CHIPSET;
391:#define PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE_BASE_CAST
392:#define PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE_BASE_NAME PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE
405:#define PDB_PROP_CL_IS_CHIPSET_IN_ASPM_POR_LIST_BASE_CAST
406:#define PDB_PROP_CL_IS_CHIPSET_IN_ASPM_POR_LIST_BASE_NAME PDB_PROP_CL_IS_CHIPSET_IN_ASPM_POR_LIST
453:#define PDB_PROP_CL_UNSUPPORTED_CHIPSET_BASE_CAST
454:#define PDB_PROP_CL_UNSUPPORTED_CHIPSET_BASE_NAME PDB_PROP_CL_UNSUPPORTED_CHIPSET

exec
/bin/bash -c "df -h .; ls reports/blackwell*oracle*; sed -n '1,80p' reports/blackwell-gb202-r595-attempt-2-analysis.md | tail -32; /usr/bin/busybox --list | grep -E 'timeout|hexdump|awk|mknod|rmmod' " in /mnt/6tb/nvdriver
 succeeded in 0ms:
Filesystem                Size  Used Avail Use% Mounted on
/dev/mapper/nvme6tb-data  5.6T  2.1T  3.6T  37% /mnt/6tb
reports/blackwell-gb202-oracle-patch.diff
   `UCODE_LIBOS_PRINT` records are also discarded.

## GPU state and safe return

GSP-RM is still running (`CPUCTL` active) and was not unloaded, so the buffers were parked as
designed. The guest is gone. Keep the group on vfio-pci until the function-level reset has been
verified. The operator procedure in `reports/blackwell-gb202-r595-attempt-1-analysis.md` applies
unchanged:
1. Reset 01:00.0 through sysfs while it is on vfio-pci, and check with lspci.
2. Unbind both functions and clear `driver_override`.
3. Bind 01:00.0 to `nvidia` and 01:00.1 to `snd_hda_intel`, then check `nvidia-smi`.
4. If that fails, the operator reboots.

## Next step: an oracle run with the stock driver (needs separate approval)

The stock driver cannot decode GSP-RM's log on Linux: `pLogElf` is NULL and the format strings
are not in `.fwimage`. So the decisive next step is to run **stock** 595.99.02 in the **same**
VFIO guest and capture the exact inputs it gives GSP-RM. This is prepared offline:

- `target/ext/ogkm-oracle`: a copy of the stock open source. Only one thing is added: an
  `NVORACLE` hex dump of the first six command-queue elements as sent
  (`message_queue_cpu.c`) and of `GspFwWprMeta` (`kernel_gsp.c`). The build gives
  `nvidia.ko`, 595.99.02, the same vermagic as the guest kernel, no dependencies.
- `tools/blackwell/build_gb202_oracle_initramfs.sh` → `target/vm-gb202-oracle/initramfs.cpio.gz`.
  The guest loads `nvidia.ko` and opens `/dev/nvidia0` once (stock `RmInitAdapter`: FSP/COT,
  GSP-RM, INIT_DONE). It then closes the device, which makes stock unload GSP-RM. Finally it
  prints the dumps and `GB202_ORACLE_OPEN_OK` or `_FAIL`, and powers off.
- `tools/blackwell/oracle_diff.py <log>` diffs the stock `GspSystemInfo`, registry and WPR meta
  against ours, and flags every field that stock sets and we leave at 0.

The run answers two questions at once:
- **Stock fails the same way:** the guest topology is the problem. The GPU sits on the q35 root
awk
hexdump
mknod
rmmod
timeout

exec
/bin/bash -c "grep -Rn 'kvmHypervisorOps\\|osInitScalability(pGpu)\\|gpuDetectVirtualization\\|gpuDetectHypervisor' src/nvidia/src/kernel src/nvidia/arch/nvalloc/unix; ls src/nvidia/src/kernel/virtualization/hypervisor; grep -n 'pci.*addr\\|Device Minor:' kernel-open/nvidia/nv-procfs.c | tail -15; nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '1133,1162p'; grep -n 'objClLoadPcieVirtualConfigBits' src/nvidia/src/kernel/platform/chipset/chipset_pcie.c" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
src/nvidia/src/kernel/virtualization/hypervisor/kvm/kvm.c:48:HYPERVISOR_OPS kvmHypervisorOps =
src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:45:    _hypervisorOps[OS_HYPERVISOR_KVM]    = kvmHypervisorOps;
src/nvidia/arch/nvalloc/unix/src/osinit.c:2120:    status.rmStatus = osInitScalability(pGpu);
hyperv
hypervisor.c
hypervisor_access.c
kvm
vmware
xen
158:    seq_printf(s, "Device Minor: \t %u\n", nvl->minor_num);
  1133	//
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
75:static void      objClLoadPcieVirtualConfigBits(OBJGPU *);
993:    objClLoadPcieVirtualConfigBits(pGpu);
4433:objClLoadPcieVirtualConfigBits(OBJGPU *pGpu)

exec
/bin/bash -c "nl -ba src/nvidia/arch/nvalloc/unix/src/registry.c | sed -n '540,665p'; grep -nE 'p.*->size|regTableSize|tableSize' src/nvidia/arch/nvalloc/unix/src/registry.c; grep -n 'gpu.*Virtual\\|osInitScalability\\|osInitMapping\\|RmInit.*Gpu' src/nvidia/arch/nvalloc/unix/src/osinit.c | tail -42" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
   540	    {
   541	        size += portStringLength(pRegEntry->regParmStr) + 1 + pRegEntry->len;
   542	        numEntries++;
   543	        pRegEntry = pRegEntry->next;
   544	    }
   545	
   546	    *pNumEntries = numEntries;
   547	    *pSize       = size;
   548	}
   549	
   550	static NV_STATUS regCopyEntriesToPackedBuffer(
   551	    PACKED_REGISTRY_TABLE  *pRegTable,        // Pointer to packed record
   552	    nv_reg_entry_t         *pRegEntry,        // Pointer local or global registry
   553	    NvU32                  *pEntryIndex,      // Pointer to next index
   554	    NvU32                  *pDataOffset       // Pointer to offset of next data byte.
   555	)
   556	{
   557	    NvU8      *pByte      = (NvU8 *)pRegTable; // Byte version of record pointer.
   558	    NV_STATUS  nvStatus   = NV_OK;
   559	    NvU32      entryIndex = *pEntryIndex;
   560	    NvU32      dataOffset = *pDataOffset;
   561	
   562	    // Walk the records and copy the data.
   563	    while ((pRegEntry != NULL) && (pRegEntry->regParmStr != NULL))
   564	    {
   565	        PACKED_REGISTRY_ENTRY *pEntry = &pRegTable->entries[entryIndex];
   566	        NvU32 slen = portStringLength(pRegEntry->regParmStr) + 1;
   567	
   568	        // Sanity check the data offset and index against counted totals.
   569	        if ((dataOffset + slen + pRegEntry->len > pRegTable->size) ||
   570	            (entryIndex >= pRegTable->numEntries))
   571	        {
   572	            // Something has changed since we counted them?
   573	            NV_PRINTF(LEVEL_ERROR, "Registry entry record is full\n");
   574	            nvStatus = NV_ERR_INVALID_STATE;
   575	            break;
   576	        }
   577	
   578	        // Copy registry entry name to data blob.
   579	        pEntry->nameOffset = dataOffset;
   580	        portMemCopy(&pByte[dataOffset], slen, pRegEntry->regParmStr, slen);
   581	        dataOffset += slen;
   582	
   583	        switch (pRegEntry->type)
   584	        {
   585	            case NV_REGISTRY_ENTRY_TYPE_DWORD:
   586	                pEntry->type   = REGISTRY_TABLE_ENTRY_TYPE_DWORD;
   587	                pEntry->length = sizeof(NvU32);
   588	                pEntry->data   = pRegEntry->data;
   589	                break;
   590	
   591	            case NV_REGISTRY_ENTRY_TYPE_BINARY:
   592	            case NV_REGISTRY_ENTRY_TYPE_STRING:
   593	                pEntry->type = REGISTRY_TABLE_ENTRY_TYPE_STRING;
   594	                if (pRegEntry->type == NV_REGISTRY_ENTRY_TYPE_BINARY)
   595	                    pEntry->type = REGISTRY_TABLE_ENTRY_TYPE_BINARY;
   596	
   597	                if (pRegEntry->len == 0)
   598	                {
   599	                    NV_PRINTF(LEVEL_WARNING,
   600	                                "Registry Key not sent to GSP-RM because it has 0 DataLength\n");
   601	                    break;
   602	                }
   603	                pEntry->length   = pRegEntry->len;
   604	                pEntry->data     = dataOffset;
   605	                portMemCopy(&pByte[dataOffset], pEntry->length,
   606	                            pRegEntry->pdata, pRegEntry->len);
   607	                dataOffset += pRegEntry->len;
   608	                break;
   609	
   610	            default:
   611	                // We should never get here.
   612	                pEntry->type   = REGISTRY_TABLE_ENTRY_TYPE_UNKNOWN;
   613	                pEntry->length = 0;
   614	                pEntry->data   = 0;
   615	                DBG_BREAKPOINT();
   616	                break;
   617	        }
   618	
   619	        pRegEntry = pRegEntry->next;
   620	        entryIndex++;
   621	    }
   622	
   623	    *pEntryIndex = entryIndex;
   624	    *pDataOffset = dataOffset;
   625	    return nvStatus;
   626	}
   627	
   628	// Package registry entries
   629	NV_STATUS RmPackageRegistry(
   630	    nv_state_t            *nv,
   631	    PACKED_REGISTRY_TABLE *pRegTable,
   632	    NvU32                 *pSize
   633	)
   634	{
   635	    nv_priv_t             *nvp             = NV_GET_NV_PRIV(nv);
   636	    nv_reg_entry_t        *pLocalRegistry  = NULL;
   637	    NV_STATUS              nvStatus        = NV_OK;
   638	    NvU32                  totalSize;
   639	    NvU32                  numEntries;
   640	
   641	    if (pSize == NULL)
   642	        return NV_ERR_INVALID_ARGUMENT;
   643	
   644	    // Use the local (per-device) registry if we have one.
   645	    if (nvp != NULL)
   646	        pLocalRegistry = nvp->pRegistry;
   647	
   648	    numEntries = 0;
   649	    totalSize  = NV_OFFSETOF(PACKED_REGISTRY_TABLE, entries);
   650	
   651	    // Count the number of global entries and total size.
   652	    regCountEntriesAndSize(&numEntries, &totalSize, the_registry);
   653	
   654	    // Count the number of local entries and total size.
   655	    regCountEntriesAndSize(&numEntries, &totalSize, pLocalRegistry);
   656	
   657	    // Add table record size into total size.
   658	    totalSize += sizeof(PACKED_REGISTRY_ENTRY) * numEntries;
   659	
   660	    //
   661	    // If this function is called to only compute total size of registry table,
   662	    // then we are done here.
   663	    //
   664	    if (pRegTable == NULL)
   665	    {
569:        if ((dataOffset + slen + pRegEntry->len > pRegTable->size) ||
681:    pRegTable->size       = totalSize;
704:    if ((numEntries != pRegTable->numEntries) || (totalSize != pRegTable->size))
625:RmInitGpuInfoWithRmApi
999:osInitScalability(
1325:    // initialize all engines -- calls back osInitMapping()
1379:    (void) RmInitScalability(pGpu);
1384:NV_STATUS osInitMapping(
1393:    NV_PRINTF(LEVEL_INFO, "osInitMapping:\n");
1410:} // end of osInitMapping()
1794:    status = RmInitX86EmuState(pGpu);
2120:    status.rmStatus = osInitScalability(pGpu);
2147:    RmInitAcpiMethods(pOS, pSys, pGpu);
2174:        status.rmStatus = dceclientDceRmInit(pGpu, GPU_GET_DCECLIENTRM(pGpu), NV_TRUE);
2213:    status.rmStatus = RmInitX86Emu(pGpu);
2331:        status.rmStatus = RmInitGpuInfoWithRmApi(pGpu);
2506:                    rmStatus = dceclientDceRmInit(pGpu, GPU_GET_DCECLIENTRM(pGpu), NV_FALSE);

exec
/bin/bash -c "grep -RnhE 'setProperty\\(pCl, *PDB_PROP_CL_' src/nvidia | grep -v 'chipsetInfo' | sort -u | tail -60; grep -RInE 'setProperty\\(pCl, *PDB_PROP_CL_' src/nvidia | grep -vE 'chipset|hwbc' | head -80; cat src/nvidia/src/kernel/virtualization/hypervisor/kvm/kvm.c | tail -54; nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '4419,4483p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
3464:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IN_ASPM_POR_LIST, NV_TRUE);
3474:    pCl->setProperty(pCl, PDB_PROP_CL_ROOTPORT_NEEDS_NOSNOOP_WAR, NV_TRUE);
3482:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IN_ASPM_POR_LIST, NV_TRUE);
3489:    pCl->setProperty(pCl, PDB_PROP_CL_ROOTPORT_NEEDS_NOSNOOP_WAR, NV_TRUE);
3497:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IN_ASPM_POR_LIST, NV_TRUE);
3503:    pCl->setProperty(pCl, PDB_PROP_CL_ASPM_L1_CHIPSET_ENABLED_MOBILE_ONLY, NV_TRUE);
3505:    pCl->setProperty(pCl, PDB_PROP_CL_ROOTPORT_NEEDS_NOSNOOP_WAR, NV_TRUE);
350:        pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
352:    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ, NV_TRUE);
356:                pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
376:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
379:    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ, NV_TRUE);
383:                pCl->setProperty(pCl,PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
403:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
406:    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ, NV_TRUE);
425:        pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
427:    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ, NV_TRUE);
442:    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
466:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
482:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
485:    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ, NV_TRUE);
488:    pCl->setProperty(pCl, PDB_PROP_CL_UPSTREAM_LTR_SUPPORTED, NV_FALSE);
509:    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_FALSE);
513:            pCl->setProperty(pCl, PDB_PROP_CL_UPSTREAM_LTR_SUPPORTED, NV_TRUE);
559:                pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
58:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_TRUE);
602:       pCl->setProperty(pCl, PDB_PROP_CL_INTEL_CPU_ROOTPORT1_NEEDS_H57_WAR, NV_TRUE);
634:    pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_GEN2_LINK_UPGRADE, NV_TRUE);
636:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IN_ASPM_POR_LIST, NV_TRUE);
642:    pCl->setProperty(pCl, PDB_PROP_CL_ASPM_L0S_CHIPSET_ENABLED_MOBILE_ONLY, NV_TRUE);
643:    pCl->setProperty(pCl, PDB_PROP_CL_ASPM_L1_CHIPSET_ENABLED_MOBILE_ONLY, NV_TRUE);
695:    pCl->setProperty(pCl, PDB_PROP_CL_ON_PCIE_GEN3_PATSBURG, NV_TRUE);
699:        pCl->setProperty(pCl, PDB_PROP_CL_ALLOW_PCIE_GEN3_ON_PATSBURG_WITH_IVBE_CPU, NV_TRUE);
702:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IN_ASPM_POR_LIST, NV_TRUE);
708:    pCl->setProperty(pCl, PDB_PROP_CL_ASPM_L0S_CHIPSET_ENABLED_MOBILE_ONLY, NV_TRUE);
720:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IN_ASPM_POR_LIST, NV_TRUE);
726:    pCl->setProperty(pCl, PDB_PROP_CL_ASPM_L0S_CHIPSET_ENABLED_MOBILE_ONLY, NV_TRUE);
729:    pCl->setProperty(pCl, PDB_PROP_CL_BUG_1681803_WAR_DISABLE_MSCG, NV_TRUE);
72:        pCl->setProperty(pCl, PDB_PROP_CL_DISABLE_BR03_FLOW_CONTROL, NV_TRUE);
741:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IN_ASPM_POR_LIST, NV_TRUE);
747:    pCl->setProperty(pCl, PDB_PROP_CL_ASPM_L0S_CHIPSET_ENABLED_MOBILE_ONLY, NV_TRUE);
769:                pCl->setProperty(pCl, PDB_PROP_CL_BUG_1340801_DISABLE_GEN3_ON_GIGABYTE_SNIPER_3, NV_TRUE);
791:    pCl->setProperty(pCl, PDB_PROP_CL_ASPM_L0S_CHIPSET_ENABLED_MOBILE_ONLY, NV_TRUE);
79:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_FORCE_GEN2_ENABLE, NV_TRUE);
86:        pCl->setProperty(pCl, PDB_PROP_CL_DISABLE_IOMAP_WC, NV_TRUE);
878:        pCl->setProperty(pCl, PDB_PROP_CL_ROOTPORT_NEEDS_NOSNOOP_WAR, NV_TRUE);
883:    pCl->setProperty(pCl, PDB_PROP_CL_HAS_RESIZABLE_BAR_ISSUE, NV_TRUE);
892:        pCl->setProperty(pCl, PDB_PROP_CL_BUG_3751839_GEN_SPEED_WAR, NV_TRUE);
905:    pCl->setProperty(pCl, PDB_PROP_CL_HAS_RESIZABLE_BAR_ISSUE, NV_TRUE);
917:    pCl->setProperty(pCl, PDB_PROP_CL_HAS_RESIZABLE_BAR_ISSUE, NV_TRUE);
930:    pCl->setProperty(pCl, PDB_PROP_CL_HAS_RESIZABLE_BAR_ISSUE, NV_TRUE);
945:            pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
951:    pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_SKIP_MCFG_READ, NV_TRUE);
954:    pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_GEN2_LINK_UPGRADE, NV_TRUE);
956:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_FALSE);
974:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_TRUE);
989:        pCl->setProperty(pCl, PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE, NV_TRUE);
992:    pCl->setProperty(pCl, PDB_PROP_CL_ASLM_SUPPORTS_GEN2_LINK_UPGRADE, NV_TRUE);
994:    pCl->setProperty(pCl, PDB_PROP_CL_IS_CHIPSET_IO_COHERENT, NV_TRUE);
996:    pCl->setProperty(pCl, PDB_PROP_CL_BUG_3562968_WAR_ALLOW_PCIE_ATOMICS, NV_TRUE);
src/nvidia/src/kernel/gpu/bif/kernel_bif.c:878:        pCl->setProperty(pCl, PDB_PROP_CL_ROOTPORT_NEEDS_NOSNOOP_WAR, NV_TRUE);
src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c:115:        pCl->setProperty(pCl, PDB_PROP_CL_DISABLE_IOMAP_WC, NV_TRUE);
 * SPDX-FileCopyrightText: Copyright (c) 2014 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
 * SPDX-License-Identifier: MIT
 *
 * Permission is hereby granted, free of charge, to any person obtaining a
 * copy of this software and associated documentation files (the "Software"),
 * to deal in the Software without restriction, including without limitation
 * the rights to use, copy, modify, merge, publish, distribute, sublicense,
 * and/or sell copies of the Software, and to permit persons to whom the
 * Software is furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in
 * all copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
 * THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
 * FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
 * DEALINGS IN THE SOFTWARE.
 */

/*!
 * @file
 * @brief KVM hypervisor support
 */

#include "virtualization/hypervisor/hypervisor.h"

static NvBool _dummyKvmIsP2PSupported(NvU32 gpuMask)
{
    return NV_FALSE;
}

//
// For hypervisors other than HyperV we support, we do not need special detection
// for identification of Child partition. Just to keep consistency in
// _hypervisor_ops structure, we keep this function which always returns true
// for Child partition.
//
static NV_STATUS _dummyKvmChildPartitionDetection(OBJOS *pOS, NvBool *result)
{
    *result = NV_TRUE;
    return NV_OK;
}

HYPERVISOR_OPS kvmHypervisorOps =
{
    SFINIT(.hypervisorName, "KVM"),
    SFINIT(.hypervisorSig, "KVMKVMKVM\0\0\0"),
    SFINIT(.hypervisorPostDetection, _dummyKvmChildPartitionDetection),
    SFINIT(.hypervisorIsPcieP2PSupported, _dummyKvmIsP2PSupported),
};

  4419	                  version, gpuGetInstance(pGpu));
  4420	        return;
  4421	    }
  4422	
  4423	    pGpu->pciePeerClique.id = (NvU8)DRF_VAL(_PCI, _VIRTUAL_P2P_APPROVAL_CAP_1,
  4424	                                            _PEER_CLIQUE_ID, data32);
  4425	    pGpu->pciePeerClique.bValid = NV_TRUE;
  4426	
  4427	    NV_PRINTF(LEVEL_INFO,
  4428	              "Hypervisor has assigned GPU%u to peer clique %u\n",
  4429	              gpuGetInstance(pGpu), pGpu->pciePeerClique.id);
  4430	}
  4431	
  4432	static void
  4433	objClLoadPcieVirtualConfigBits(OBJGPU *pGpu)
  4434	{
  4435	    void *handle;
  4436	    NvU32 data32;
  4437	    NvU8  cap;
  4438	    NvU8  bus    = gpuGetBus(pGpu);
  4439	    NvU8  device = gpuGetDevice(pGpu);
  4440	    NvU32 domain = gpuGetDomain(pGpu);
  4441	    NvU32 offset = 0;
  4442	    NvU32 sig    = 0;
  4443	
  4444	    if (!IS_PASSTHRU(pGpu))
  4445	    {
  4446	        NV_PRINTF(LEVEL_INFO,
  4447	                  "Skipping non-pass-through GPU%u\n", gpuGetInstance(pGpu));
  4448	        return;
  4449	    }
  4450	
  4451	    handle = osPciInitHandle(domain, bus, device, 0, NULL, NULL);
  4452	
  4453	    //
  4454	    // Walk the list and find enable bits
  4455	    //
  4456	    cap = osPciReadByte(handle, PCI_CAPABILITY_LIST);
  4457	    while ((cap != 0) && (sig != NV_PCI_VIRTUAL_CONFIG_BITS_SIGNATURE))
  4458	    {
  4459	        offset = cap;
  4460	        data32 = osPciReadDword(handle, offset);
  4461	        cap = (NvU8)((data32 >> 8) & 0xFF);
  4462	
  4463	        if ((data32 & CAP_ID_MASK) != CAP_ID_VENDOR_SPECIFIC)
  4464	            continue;
  4465	
  4466	        sig = DRF_VAL(_PCI, _VIRTUAL_CONFIG_BITS_CAP_0, _SIG_LO, data32);
  4467	        data32 = osPciReadDword(handle, offset + 4);
  4468	        sig |= (DRF_VAL(_PCI, _VIRTUAL_CONFIG_BITS_CAP_1, _SIG_HI, data32) << 8);
  4469	    }
  4470	
  4471	    if (sig == NV_PCI_VIRTUAL_CONFIG_BITS_SIGNATURE)
  4472	    {
  4473	        // data32 now contains the second dword of the capability structure.
  4474	        pGpu->virtualConfigBits =
  4475	            (NvU16) DRF_VAL(_PCI, _VIRTUAL_CONFIG_BITS_CAP_1, _VALUE, data32);
  4476	
  4477	        NV_PRINTF(LEVEL_INFO,
  4478	                  "Hypervisor has specified config bits %u for GPU%u\n",
  4479	                  pGpu->virtualConfigBits, gpuGetInstance(pGpu));
  4480	    }
  4481	}
  4482	
  4483	/*!

codex
I found two blockers in the offline checks. The guest leaves a tab in the device minor, and the comparator reads stock’s RPC length and function in reverse order. I’ll check how those failures affect the verdict and which chipset bits stock sets on this guest.
exec
/bin/bash -c "python3 -B - <<'PY'
import runpy,struct,io,contextlib
from unittest.mock import patch
d=runpy.run_path(\"tools/blackwell/oracle_diff.py\")
ours=d['registry_ours']()
data=bytearray(8+16*len(ours))
for i,(name,v) in enumerate(ours):
    struct.pack_into('<IB3xII',data,8+16*i,len(data),1,v,4)
    data.extend(name.encode()+b'\\0')
struct.pack_into('<II',data,0,len(data),len(ours))
body=bytearray(0x3b0)
for off,sz,k in d['SYSINFO']:
    v=d['OURS'].get(k,0)
    if isinstance(v,int): body[off:off+sz]=v.to_bytes(sz,'little')
def run(label,parts,swap=False,outcome=''):
    lines=['NVORACLE wpr %03x %s'%(i,bytes(32).hex()) for i in range(0,256,32)]
    for i,fn,p,seq,gpu in parts:
        length=len(p)+32
        a,b=(fn,length) if swap else (length,fn)
        buf=bytearray(48)+struct.pack('<8I',0x3000000,0x43505256,a,b,0,0,seq,0)+p
        struct.pack_into('<II',buf,36,seq,1)
        lines.append(f'NVORACLE tx {i} len {len(buf)} fn 0x{fn:x} seq {seq} gpu {gpu}')
        lines.extend(f'NVORACLE {i} {j:05x} {buf[j:j+32].ljust(32,bytes(1)).hex()}' for j in range(0,len(buf),32))
    s=io.StringIO()
    with patch('builtins.open',return_value=io.StringIO('\\n'.join(lines)+'\\n'+outcome)), contextlib.redirect_stdout(s):
        try: status=d['main']('fixture')
        except Exception as e: status=type(e).__name__+' '+str(e)
    print(label,status,s.getvalue().splitlines()[-1])
parts=[(0,72,body,0,0),(1,73,data,1,0)]
run('stock header',parts,outcome='GB202_ORACLE_STAGE=open_ok\\nNVORACLE initdone result 0x0 private 0x0')
run('swapped header, missing outcome',parts,True)
run('misassociated fragment',[(0,72,body,0,0),(1,73,data[:700],1,0),(3,71,data[700:],17,1)],True)
run('malformed registry',[(0,72,body,0,0),(1,73,data[:-1],1,0)],True)
x=bytearray(body); x[0x38c]=1
run('stock preserve=1',[(0,72,x,0,0),(1,73,data,1,0)],True)
PY" in /mnt/6tb/nvdriver
 succeeded in 0ms:
stock header 2 INCOMPLETE ORACLE EVIDENCE: message 0: header fn 0x3d0/len 72 disagree with the dump (fn 0x48, len 1024)
swapped header, missing outcome 0 0 difference(s) in policy fields and registry
misassociated fragment 0 0 difference(s) in policy fields and registry
malformed registry Incomplete registry header size 1454/count 39 vs 1453 bytes sent    0x3ac pf0DeviceControl2Reg                   0x0   ours: host-derived
stock preserve=1 0 0 difference(s) in policy fields and registry

exec
/bin/bash -c "nl -ba kernel-open/nvidia/pci_adapter.c | sed -n '617,668p'; grep -nE 'BOOT|config|RMMOD|Device Minor' target/vm-gb202-oracle/root/init; cmp -s <(sed -n '/"'^cat > .*<<.INIT.$/,/''^INIT$/{ /''^cat >/d; /''^INIT$/d; p; }'"' tools/blackwell/build_gb202_oracle_initramfs.sh) target/vm-gb202-oracle/root/init; echo staged_init_cmp="'$?' in /mnt/6tb/nvdriver
 succeeded in 0ms:
   617	        u64 *dst[3] = { &out->bar0, &out->bar1, &out->bar2 };
   618	        unsigned int i, j = 0;
   619	#define NV_RS_BAR_OK(n) (pci_resource_start(d, n) != 0 && pci_resource_len(d, n) != 0 && \
   620	                         (pci_resource_flags(d, n) & PCI_BASE_ADDRESS_SPACE) == \
   621	                             PCI_BASE_ADDRESS_SPACE_MEMORY)
   622	        for (i = 0; i < PCI_STD_NUM_BARS; i++) {
   623	            if (NV_RS_BAR_OK(i)) {
   624	                out->bar0 = pci_resource_start(d, i);
   625	                break;
   626	            }
   627	        }
   628	        for (i = 0, j = 0; i < PCI_STD_NUM_BARS && j < 3; i++) {
   629	            if (j == 0) { j++; continue; } /* REGS slot, as in nv_pci_probe */
   630	            if (NV_RS_BAR_OK(i))
   631	                *dst[j++] = pci_resource_start(d, i);
   632	        }
   633	#undef NV_RS_BAR_OK
   634	    }
   635	    out->bar0_is_64bit = !!(pci_resource_flags(d, 0) & PCI_BASE_ADDRESS_MEM_TYPE_64);
   636	    out->max_user_va = TASK_SIZE;
   637	    out->page_size = PAGE_SIZE;
   638	    out->domain = pci_domain_nr(d->bus);
   639	    out->bus = d->bus->number;
   640	    out->slot = PCI_SLOT(d->devfn);
   641	    out->vendor = d->vendor;
   642	    out->device = d->device;
   643	    out->subsystem_vendor = d->subsystem_vendor;
   644	    out->subsystem_device = d->subsystem_device;
   645	    out->revision = d->revision;
   646	    if (pcie_capability_read_dword(d, PCI_EXP_LNKCAP, &v) == 0) out->link_cap = v;
   647	    v = 0;
   648	    /* NV_PF0_DEVICE_CONTROL_2 is the DEVCTL2/DEVSTA2 dword. */
   649	    if (pcie_capability_read_dword(d, PCI_EXP_DEVCTL2, &v) == 0) out->device_control2 = v;
   650	    v = 0;
   651	    /* pcie_has_flr() is not exported; its core test is DEVCAP.FLR. */
   652	    if (pcie_capability_read_dword(d, PCI_EXP_DEVCAP, &v) == 0)
   653	        out->flr_supported = !!(v & PCI_EXP_DEVCAP_FLR);
   654	    out->is_primary = (vga_default_device() == d);
   655	#ifdef CONFIG_X86
   656	    out->kvm_guest = hypervisor_is_type(X86_HYPER_KVM);
   657	#endif
   658	    return 0;
   659	}
   660	#else
   661	int nv_rs_pci_host_info(struct nv_rs_pci *p, struct nv_rs_host_pci_info *out)
   662	{
   663	    (void)p; (void)out;
   664	    return -ENODEV;
   665	}
   666	#endif
15:    # The device as this guest presents it: config space (capability chain), resources.
17:    hexdump -C /sys/bus/pci/devices/$bdf/config
25:        minor=$(sed -n 's/^Device Minor: *//p' /proc/driver/nvidia/gpus/$bdf/information 2>/dev/null)
38:            if rmmod nvidia; then echo GB202_ORACLE_RMMOD_OK; else echo GB202_ORACLE_RMMOD_FAIL; fi
staged_init_cmp=0

exec
/bin/bash -c "grep -n 'rpcRecvPoll\\|rpc_result_private\\|GSP_INIT_DONE' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -75; sed -n '195,230p' src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c; nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '1430,1464p'; grep -n 'pci.*0x\\|vendorID\\|{0' src/nvidia/src/kernel/platform/chipset/chipset_info.c | tail -12" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
1439:            case NV_VGPU_MSG_EVENT_GSP_INIT_DONE:
1599:        case NV_VGPU_MSG_EVENT_GSP_INIT_DONE:   // Handled by _kgspRpcRecvPoll.
2706:        || (expectedFunc == NV_VGPU_MSG_EVENT_GSP_INIT_DONE)
2711:    if (expectedFunc == NV_VGPU_MSG_EVENT_GSP_INIT_DONE)
3024:    rpcRecvPoll_FNPTR(pRpc)    = _kgspRpcRecvPoll;
6106:        rpcRecvPoll(pGpu, pRpc, NV_VGPU_MSG_EVENT_GSP_INIT_DONE, 0));
)
{
    MESSAGE_QUEUE_COLLECTION *pMQCollection = NULL;
    MESSAGE_QUEUE_INFO  *pRmQueueInfo = NULL;
    RmPhysAddr  *pPageTbl;
    NvP64        pVaKernel;
    NvP64        pPrivKernel;
    NV_STATUS    nvStatus         = NV_OK;
    NvLength     sharedBufSize;
    NvP64        lastQueueVa;
    NvLength     lastQueueSize;
    NvU64 flags = MEMDESC_FLAGS_NONE;

    if (*ppMQCollection != NULL)
    {
        NV_PRINTF(LEVEL_ERROR, "GSP message queue was already initialized.\n");
        return NV_ERR_INVALID_STATE;
    }

    pMQCollection = portMemAllocNonPaged(sizeof *pMQCollection);
    if (pMQCollection == NULL)
    {
        NV_PRINTF(LEVEL_ERROR, "Error allocating queue info area.\n");
        nvStatus = NV_ERR_NO_MEMORY;
        goto done;
    }
    portMemSet(pMQCollection, 0, sizeof *pMQCollection);

    _getMsgQueueParams(pGpu, pMQCollection);

    pRmQueueInfo      = &pMQCollection->rpcQueues[RPC_TASK_RM_QUEUE_IDX];

    sharedBufSize = pMQCollection->pageTableSize +
                    pRmQueueInfo->commandQueueSize +
                    pRmQueueInfo->statusQueueSize;

  1430	        //
  1431	
  1432	        switch(vendorID)
  1433	        {
  1434	            case PCI_VENDOR_ID_INTEL:
  1435	                switch(deviceID)
  1436	                {
  1437	                    case INTEL_LYNNFIELD_ROOTPORT_CPU1:
  1438	                        // Bug 706926: Intel H57 Chipset (based on LPC D31 F0 PCI DevID 3B08h )
  1439	                        // need to remove from ASPM POR
  1440	                        if (pCl->getProperty(pCl, PDB_PROP_CL_INTEL_CPU_ROOTPORT1_NEEDS_H57_WAR))
  1441	                            break;
  1442	
  1443	                    case INTEL_LYNNFIELD_ROOTPORT_CPU2:
  1444	                        pGpu->setProperty(pGpu, PDB_PROP_GPU_UPSTREAM_PORT_L1_POR_SUPPORTED, NV_TRUE);
  1445	                        break;
  1446	
  1447	                    default:
  1448	                        // This device id is not in our per-root-port POR.
  1449	                        break;
  1450	                }
  1451	                break;
  1452	
  1453	            default:
  1454	                // This vendor has no devices in our per-root-port POR.
  1455	                break;
  1456	        }
  1457	    }
  1458	
  1459	    return NV_TRUE;
  1460	}
  1461	
  1462	//
  1463	// Find out the P2P Bridge(port) which bridges to the secondary bus
  1464	//
540:            const NvU64 sad_pciexbar_high = osPciReadDword(pHandle, 0x54);
543:            const NvU64 address      = sad_pciexbar & 0xfffff00000ULL;
544:            const NvU32 size         = (sad_pciexbar_low >> 1) & 0x7;
763:    if (pCl->chipsetIDInfo.subvendorID == NV_PCI_SUBID_VENDOR_GIGABYTE)
890:    if (pCl->chipsetIDInfo.subvendorID == PCI_VENDOR_ID_ASUS)
1410:        if ((pCl->chipsetIDInfo.vendorID == chipsetInfo[i].vendorID) &&
1426:    for (i = 0; vendorName[i].vendorID; i++)
1428:        if (pCl->chipsetIDInfo.vendorID == vendorName[i].vendorID)
1437:    if (!vendorName[i].vendorID)
1443:    for (i = 0; vendorName[i].vendorID; i++)
1445:        if (pCl->chipsetIDInfo.subvendorID == vendorName[i].vendorID)
1454:    if (!vendorName[i].vendorID)

exec
/bin/bash -c "grep -n 'gpuSetupVirtualGuestOwnedHW\\|gpuInit.*Virtual\\|gpuDetermine\\|gpu.*Sriov' src/nvidia/src/kernel/gpu/gpu.c | head -65; grep -n 'PCIE_CONFIG_ACCESSIBLE\\|BUG_3562968\\|UNSUPPORTED_CHIPSET' src/nvidia/src/kernel/platform/chipset/chipset.c; grep -n 'gpuSetupVirtualization\\|gpuInit.*Virtual\\|gpuInitSriov\\|gpuDetermine' src/nvidia/arch/nvalloc/unix/src/osinit.c; grep -Rn 'PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE' src/nvidia --include='*.c' | grep -v -E 'chipset|kernel_bif|hwbc' | head -30" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
98:static void      gpuSetupVirtualGuestOwnedHW(OBJHYPERVISOR *, OBJGPU *);
100:static NV_STATUS gpuDetermineVirtualMode(OBJGPU *);
404:    // gpuDetermineVirtualMode will be using these overrides
415:    rmStatus = gpuDetermineVirtualMode(pGpu);
422:    // gpuDetermineVirtualMode inits hPci but only for virtualization case. So if
490:    gpuDeterminePersistantIllumSettings(pGpu);
526:        // gpuDetermineSelfHostedMode must be called after gpuDetermineVirtualMode
533:        gpuDetermineSelfHostedMode_HAL(pGpu);
2165:    // gpuDetermineSelfHostedMode must be called after gpuDetermineVirtualMode/kgspInitRm
2169:    // For Kernel-RM, gpuDetermineSelfHostedMode_HAL should be called in
2174:    gpuDetermineSelfHostedMode_HAL(pGpu);
2535:    status = gpuInitSriov_HAL(pGpu);
3913:    gpuDeinitSriov_HAL(pGpu);
4314:gpuDetermineVirtualMode
4361:    gpuSetupVirtualGuestOwnedHW(pHypervisor, pGpu);
4823:gpuSetupVirtualGuestOwnedHW
5777:    if (!gpuIsSriovEnabled(pGpu))
738:    CL_SYNC_PDB(PDB_PROP_CL_PCIE_CONFIG_ACCESSIBLE);
769:    CL_SYNC_PDB(PDB_PROP_CL_UNSUPPORTED_CHIPSET);
774:    CL_SYNC_PDB(PDB_PROP_CL_BUG_3562968_WAR_ALLOW_PCIE_ATOMICS);

exec
/bin/bash -c "grep -RnE 'clFindFHBAndGetChipsetInfoIndex\\(|clGetChipsetInfo\\(|clFindFHB\\(' src/nvidia --include='*.c' | head -60; nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '2699,2765p;2824,2880p'; nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '4717,4758p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:294:        if (clFindFHBAndGetChipsetInfoIndex(pCl, &chipsetInfoIndex) == NV_OK)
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
  2756	            //
  2757	            // We should only ever timeout this when GSP is in really bad state, so if it just
  2758	            // happens to timeout on default timeout it should be OK for us to give it a little
  2759	            // more time - make this timeout 1.5 of the default to allow some leeway.
  2760	            //
  2761	            timeoutUs = defaultus + defaultus / 2;
  2762	        }
  2763	    }
  2764	    
  2765	#if RMCFG_FEATURE_GSPRM_BULLSEYE || defined(GSPRM_BULLSEYE_ENABLE)
  2824	        if (rpcStatus != NV_OK)
  2825	        {
  2826	            if (!pRpc->bQuietPrints)
  2827	            {
  2828	                _kgspLogRpcSanityCheckFailure(pGpu, pRpc, rpcStatus, expectedFunc, expectedSequence);
  2829	                pRpc->bQuietPrints = NV_TRUE;
  2830	            }
  2831	            goto done;
  2832	        }
  2833	
  2834	        // 
  2835	        // Today, we will soldier on if GSP times out. This can cause future issues if the action
  2836	        // requested never actually occurs.
  2837	        // 
  2838	        if (timeoutStatus == NV_ERR_TIMEOUT)
  2839	        {
  2840	            NvU32 errorNum;
  2841	            NvBool bIsFatalTimeout;
  2842	            NvBool isGspRmHeartbeatTimedOut;
  2843	            NvBool isLibosHeartbeatTimedOut;
  2844	
  2845	            rpcStatus = timeoutStatus;
  2846	
  2847	            _kgspRpcIncrementTimeoutCountAndRateLimitPrints(pGpu, pRpc);
  2848	
  2849	            if(_kgspCheckGspFatalHwError(pGpu, pKernelGsp))
  2850	            {
  2851					// We don't have to classify timeouts since we know for sure it is a fatal HW error.
  2852	                goto done;
  2853	            }
  2854	
  2855	            isGspRmHeartbeatTimedOut = _kgspHeartbeatIsGspRmHeartbeatTimedOut(pGpu, pKernelGsp);
  2856	            isLibosHeartbeatTimedOut = _kgspHeartbeatIsLibosHeartbeatTimedOut(pGpu, pKernelGsp);
  2857	
  2858	            errorNum = _kgspClassifyGspTimeout(pGpu, 
  2859	                                               pKernelGsp, 
  2860	                                               pRpc, 
  2861	                                               expectedFunc, 
  2862	                                               expectedSequence, 
  2863	                                               isGspRmHeartbeatTimedOut, 
  2864	                                               isLibosHeartbeatTimedOut);
  2865	            bIsFatalTimeout  = _kgspIsTimeoutFatal(pKernelGsp, 
  2866	                                                   pRpc, 
  2867	                                                   errorNum,
  2868	                                                   isGspRmHeartbeatTimedOut, 
  2869	                                                   isLibosHeartbeatTimedOut);
  2870	
  2871	            if (!pRpc->bQuietPrints)
  2872	            {
  2873	                _kgspLogRpcTimeout(
  2874	                    pGpu,
  2875	                    pRpc,
  2876	                    expectedFunc,
  2877	                    expectedSequence,
  2878	                    errorNum,
  2879	                    bIsFatalTimeout
  2880	                );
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

exec
/bin/bash -c "grep -n 'regTableSize\\|pRegTable' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -32; nl -ba src/nvidia/generated/g_chipset_nvoc.c | sed -n '152,188p'; grep -Rn 'ASPM_L1_UPSTREAM_PORT_SUPPORTED\\|WAR_4802761_ENABLED' src/nvidia | grep -v 'nvoc.h\\|chipset.c' | head -35" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
4569:    status = osPackageRegistry(pGpu, NULL, &pKernelGsp->regTableSize);
4573:    pKernelGsp->pRegTable = portMemAllocPaged(pKernelGsp->regTableSize);
4574:    if (pKernelGsp->pRegTable == NULL)
4577:    status = osPackageRegistry(pGpu, pKernelGsp->pRegTable, &pKernelGsp->regTableSize);
4580:        portMemFree(pKernelGsp->pRegTable);
4581:        pKernelGsp->pRegTable = NULL;
5234:    portMemFree(pKernelGsp->pRegTable);
5235:    pKernelGsp->pRegTable = NULL;
   152	
   153	    // Initialize per-object vtables.
   154	    __nvoc_init_funcTable_OBJCL(pThis);
   155	}
   156	
   157	NV_STATUS __nvoc_objCreate_OBJCL(OBJCL **__nvoc_ppThis, Dynamic *__nvoc_pParent, NvU32 __nvoc_createFlags)
   158	{
   159	    NV_STATUS __nvoc_status;
   160	    Object *__nvoc_pParentObj = NULL;
   161	    OBJCL *__nvoc_pThis;
   162	
   163	    // Don't allocate memory if the caller has already done so.
   164	    if (__nvoc_createFlags & NVOC_OBJ_CREATE_FLAGS_IN_PLACE_CONSTRUCT)
   165	    {
   166	        NV_CHECK_OR_RETURN(LEVEL_ERROR, __nvoc_ppThis != NULL && *__nvoc_ppThis != NULL, NV_ERR_INVALID_PARAMETER);
   167	        __nvoc_pThis = *__nvoc_ppThis;
   168	    }
   169	
   170	    // Allocate memory
   171	    else
   172	    {
   173	        __nvoc_pThis = portMemAllocNonPaged(sizeof(OBJCL));
   174	        NV_CHECK_OR_RETURN(LEVEL_ERROR, __nvoc_pThis != NULL, NV_ERR_NO_MEMORY);
   175	    }
   176	
   177	    // Zero is the initial value for everything.
   178	    portMemSet(__nvoc_pThis, 0, sizeof(OBJCL));
   179	
   180	    __nvoc_pThis->__nvoc_base_Object.createFlags = __nvoc_createFlags;
   181	
   182	    // Link the child into the parent if there is one unless flagged not to do so.
   183	    if (__nvoc_pParent != NULL && !(__nvoc_createFlags & NVOC_OBJ_CREATE_FLAGS_PARENT_HALSPEC_ONLY))
   184	    {
   185	        __nvoc_pParentObj = dynamicCast(__nvoc_pParent, Object);
   186	        objAddChild(__nvoc_pParentObj, &__nvoc_pThis->__nvoc_base_Object);
   187	    }
   188	    else

exec
/bin/bash -c "grep -nE 'return.*rpc_result|rpc_result' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -50; grep -RInE 'chipsetIDInfo[.]|FHBBusInfo[.]' src/nvidia/src/kernel/platform | grep -E ' = |,&|, &pCl' | head -30" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
1423:              gpuGetInstance(pGpu), event, _getRpcName(event), pMsgHdr->rpc_result, pMsgHdr->length);
6112:    NV_ASSERT_OK_OR_RETURN(RPC_HDR->rpc_result);
src/nvidia/src/kernel/platform/chipset/chipset.c:292:    pCl->chipsetIDInfo.deviceID    = PCI_INVALID_DEVICEID;
src/nvidia/src/kernel/platform/chipset/chipset.c:293:    pCl->chipsetIDInfo.vendorID    = PCI_INVALID_VENDORID;
src/nvidia/src/kernel/platform/chipset/chipset.c:294:    pCl->chipsetIDInfo.subdeviceID = PCI_INVALID_SUBDEVICEID;
src/nvidia/src/kernel/platform/chipset/chipset.c:295:    pCl->chipsetIDInfo.subvendorID = PCI_INVALID_SUBVENDORID;
src/nvidia/src/kernel/platform/chipset/chipset.c:335:                pCl->FHBBusInfo.deviceID    = pBusTopologyInfo->busInfo.deviceID;
src/nvidia/src/kernel/platform/chipset/chipset.c:336:                pCl->FHBBusInfo.vendorID    = pBusTopologyInfo->busInfo.vendorID;
src/nvidia/src/kernel/platform/chipset/chipset.c:337:                pCl->FHBBusInfo.subdeviceID = pBusTopologyInfo->busInfo.subdeviceID;
src/nvidia/src/kernel/platform/chipset/chipset.c:338:                pCl->FHBBusInfo.subvendorID = pBusTopologyInfo->busInfo.subvendorID;
src/nvidia/src/kernel/platform/chipset/chipset.c:339:                pCl->FHBBusInfo.revisionID  = pBusTopologyInfo->busInfo.revisionID;
src/nvidia/src/kernel/platform/chipset/chipset.c:349:                pCl->chipsetIDInfo.deviceID    = pBusTopologyInfo->busInfo.deviceID;
src/nvidia/src/kernel/platform/chipset/chipset.c:350:                pCl->chipsetIDInfo.vendorID    = pBusTopologyInfo->busInfo.vendorID;
src/nvidia/src/kernel/platform/chipset/chipset.c:351:                pCl->chipsetIDInfo.subdeviceID = pBusTopologyInfo->busInfo.subdeviceID;
src/nvidia/src/kernel/platform/chipset/chipset.c:352:                pCl->chipsetIDInfo.subvendorID = pBusTopologyInfo->busInfo.subvendorID;
src/nvidia/src/kernel/platform/chipset/chipset.c:365:                pCl->chipsetIDInfo.deviceID    = pBusTopologyInfo->busInfo.deviceID;
src/nvidia/src/kernel/platform/chipset/chipset.c:366:                pCl->chipsetIDInfo.vendorID    = pBusTopologyInfo->busInfo.vendorID;
src/nvidia/src/kernel/platform/chipset/chipset.c:367:                pCl->chipsetIDInfo.subdeviceID = pBusTopologyInfo->busInfo.subdeviceID;
src/nvidia/src/kernel/platform/chipset/chipset.c:368:                pCl->chipsetIDInfo.subvendorID = pBusTopologyInfo->busInfo.subvendorID;
src/nvidia/src/kernel/platform/chipset/chipset.c:411:                pCl->FHBBusInfo.deviceID    = pBusTopologyInfo->busInfo.deviceID;
src/nvidia/src/kernel/platform/chipset/chipset.c:412:                pCl->FHBBusInfo.vendorID    = pBusTopologyInfo->busInfo.vendorID;
src/nvidia/src/kernel/platform/chipset/chipset.c:413:                pCl->FHBBusInfo.subdeviceID = pBusTopologyInfo->busInfo.subdeviceID;
src/nvidia/src/kernel/platform/chipset/chipset.c:414:                pCl->FHBBusInfo.subvendorID = pBusTopologyInfo->busInfo.subvendorID;
src/nvidia/src/kernel/platform/chipset/chipset.c:415:                pCl->FHBBusInfo.revisionID  = pBusTopologyInfo->busInfo.revisionID;
src/nvidia/src/kernel/platform/chipset/chipset.c:427:                    pCl->chipsetIDInfo.deviceID    = pBusTopologyInfo->busInfo.deviceID;
src/nvidia/src/kernel/platform/chipset/chipset.c:428:                    pCl->chipsetIDInfo.vendorID    = pBusTopologyInfo->busInfo.vendorID;
src/nvidia/src/kernel/platform/chipset/chipset.c:429:                    pCl->chipsetIDInfo.subdeviceID = pBusTopologyInfo->busInfo.subdeviceID;
src/nvidia/src/kernel/platform/chipset/chipset.c:430:                    pCl->chipsetIDInfo.subvendorID = pBusTopologyInfo->busInfo.subvendorID;
src/nvidia/src/kernel/platform/chipset/chipset.c:517:                pCl->FHBBusInfo.deviceID    = deviceID;
src/nvidia/src/kernel/platform/chipset/chipset.c:518:                pCl->FHBBusInfo.vendorID    = vendorID;
src/nvidia/src/kernel/platform/chipset/chipset.c:519:                pCl->FHBBusInfo.subdeviceID = subdeviceID;
src/nvidia/src/kernel/platform/chipset/chipset.c:520:                pCl->FHBBusInfo.subvendorID = subvendorID;

exec
/bin/bash -c "grep -RInE 'OS_HYPERVISOR_KVM[ ,=]|HYPERVISOR_KVM[[:blank:]]+\\(' src/common src/nvidia/inc kernel-open/common | head -25; grep -Rn 'PDB_PROP_CL_UNSUPPORTED_CHIPSET' . --include='*.c' --include='*.h' | grep -v 'BASE_\\|NvBool ' | head -35; nl -ba src/nvidia/arch/nvalloc/unix/src/osinit.c | sed -n '2092,2129p'" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
src/common/sdk/nvidia/inc/nv-hypervisor.h:36:    OS_HYPERVISOR_KVM,
kernel-open/common/inc/nv-hypervisor.h:36:    OS_HYPERVISOR_KVM,
./src/nvidia/src/kernel/platform/chipset/chipset.c:769:    CL_SYNC_PDB(PDB_PROP_CL_UNSUPPORTED_CHIPSET);
./src/nvidia/src/kernel/gpu/bif/kernel_bif.c:131:    if (pCl->getProperty(pCl, PDB_PROP_CL_UNSUPPORTED_CHIPSET))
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

exec
/bin/bash -c "nl -ba src/nvidia/src/kernel/platform/chipset/chipset.c | sed -n '265,312p;461,489p'; grep -nE '(clFind|clGet).*FHB' src/nvidia/src/kernel/platform/chipset/chipset.c; nl -ba src/common/sdk/nvidia/inc/nv-hypervisor.h | sed -n '29,39p'; sed -n '200,225p' src/nvidia/src/kernel/virtualization/hypervisor/hypervisor.c" in /home/darask/src/open-gpu-kernel-modules-595.99.02
 succeeded in 0ms:
   265	    NvU8      device, func;
   266	    NvU16     vendorID, deviceID, subvendorID, subdeviceID;
   267	    PBUSTOPOLOGYINFO pBusTopologyInfo;
   268	    //
   269	    // PC motherboards have a host bridge to connect PCIE root complex to rest of the system.
   270	    // However, Tegra devices only have a PCI-to-PCI bridge.
   271	    // So allow Tegra chipset initialization, even if a host bridge is not found (SUBBASECLASS_P2P).
   272	    // See bug 1547160 comment#17 for more details (dGPU connected with Tegra device through PCIe).
   273	    // There is no host bridge or PCI-to-PCI bridge present in between
   274	    // Tegra iGPUs and PCIe-RC. Tegra iGPUs are directly connected to endpoint.
   275	    // PCI config for Sub Base Class code will always be programmed as
   276	    // PCI_COMMON_CLASS_SUBBASECLASS_3DCTRL for Tegra iGPUs.
   277	    //
   278	    NvU16    pciSubBaseClass[] = {PCI_COMMON_CLASS_SUBBASECLASS_HOST,
   279	        PCI_COMMON_CLASS_SUBBASECLASS_P2P, PCI_COMMON_CLASS_SUBBASECLASS_3DCTRL};
   280	
   281	    // return it, if we've got it already
   282	    if (pCl->chipsetIDBusAddr.valid)
   283	        return NV_OK;
   284	
   285	    // Initialize to 0
   286	    pCl->chipsetIDBusAddr.domain = 0x0;
   287	    pCl->chipsetIDBusAddr.bus    = 0x0;
   288	    pCl->chipsetIDBusAddr.device = 0x0;
   289	    pCl->chipsetIDBusAddr.func   = 0x0;
   290	    pCl->chipsetIDBusAddr.valid  = 0x0;
   291	    pCl->chipsetIDBusAddr.handle = NULL;
   292	    pCl->chipsetIDInfo.deviceID    = PCI_INVALID_DEVICEID;
   293	    pCl->chipsetIDInfo.vendorID    = PCI_INVALID_VENDORID;
   294	    pCl->chipsetIDInfo.subdeviceID = PCI_INVALID_SUBDEVICEID;
   295	    pCl->chipsetIDInfo.subvendorID = PCI_INVALID_SUBVENDORID;
   296	
   297	    for (i = 0; chipsetInfo[i].vendorID; i++)
   298	    {
   299	        pBusTopologyInfo = pCl->pBusTopologyInfo;
   300	        while (pBusTopologyInfo)
   301	        {
   302	            if ((pBusTopologyInfo->busInfo.vendorID == chipsetInfo[i].vendorID) &&
   303	                (pBusTopologyInfo->busInfo.deviceID == chipsetInfo[i].deviceID))
   304	            {
   305	                matchFound = NV_TRUE;
   306	                break;
   307	            }
   308	            pBusTopologyInfo = pBusTopologyInfo->next;
   309	        }
   310	
   311	        if (matchFound)
   312	        {
   461	    // HB/P2P/3DCTRL is not present in cached bus topology.
   462	    NV_ASSERT(0);
   463	
   464	    //
   465	    // Don't bother scanning all domains, which takes approximately forever.
   466	    // If we can't find it in domain 0, we're probably not going to anyway
   467	    // (and something is already wrong).
   468	    //
   469	    domain = 0;
   470	
   471	    for (bus = 0; bus < PCI_MAX_BUSES; bus++)
   472	    {
   473	        for (device = 0; device < PCI_MAX_DEVICES; device++)
   474	        {
   475	            for (func = 0; func < PCI_MAX_FUNCTION; func++)
   476	            {
   477	                // read at domain, bus, device, func
   478	                handle = osPciInitHandle(domain, (NvU8)bus, device, func, &vendorID, &deviceID);
   479	                if (!handle)
   480	                {
   481	                    if (func == 0)
   482	                    {
   483	                        // If a read to function zero of a specified bus/device master aborts,
   484	                        // then it is assumed that no such device exists on the bus since
   485	                        // devices are required to implement function number zero.
   486	                        // In this case reads to the remaining functions are not necessary.
   487	                        break;
   488	                    }
   489	                    else
253:clFindFHBAndGetChipsetInfoIndex_IMPL
    29	// Enums for supported hypervisor types.
    30	// New hypervisor type should be added before OS_HYPERVISOR_UNKNOWN
    31	typedef enum _HYPERVISOR_TYPE
    32	{
    33	    OS_HYPERVISOR_XEN = 0,
    34	    OS_HYPERVISOR_VMWARE,
    35	    OS_HYPERVISOR_HYPERV,
    36	    OS_HYPERVISOR_KVM,
    37	    OS_HYPERVISOR_UNKNOWN
    38	} HYPERVISOR_TYPE;
    39	
        // Each SMBIOS struct has a formatted section followed by optional strings section.
        // type of struct is at byte offset 0.
        // length of formatted section is at byte offset 1.
        // optional strings section starts at byte offset structLength.
        // struct end is marked with two null bytes.

        if ((i + 2ULL) <= totalLength)
        {
            structStart  = &tableStart[i];
            structType   = structStart[0];
            structLength = structStart[1];
        }
        else
        {
            break;
        }

        if (structType == 0x7f)
        {
            // 'End-of-Table (Type 127)' struct reached, stop traversing further.
            break;
        }

        // traverse formatted section
        i += structLength;


codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| Blocker | **The guest loses the GPU minor.** Stock prints `Device Minor: \t 0`. The guest’s `sed` strips only spaces. I reproduced the retained tab and space with BusyBox. They split the node path and prevent the intended first open of `/dev/nvidia0`. | [stock nv-procfs.c:158](/home/darask/src/open-gpu-kernel-modules-595.99.02/kernel-open/nvidia/nv-procfs.c:158) · [guest init:60](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_oracle_initramfs.sh:60) · [open:68](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_oracle_initramfs.sh:68) | Extract the numeric field with `awk`, validate it, quote the node path, and check `mknod` before opening. Report config-read and node-creation failures separately. Emit the unload result on every path after successful `insmod`. |
| Blocker | **The comparator rejects valid stock headers.** Stock places `length` at RPC `+8` and `function` at `+12`. The parser reverses them. A valid 1,024-byte system-info fixture returned exit **2**, reading function `0x3d0` and length `0x48`. | [stock g_rpc-message-header.h:45](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-message-header.h:45) · [oracle_diff.py:108](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:108) | Check for the full `0x50`-byte combined header, then unpack `length, fn_hdr` and verify both against the announcement. |
| High | **Bit 0 is extra for this guest.** The corrected indices 17/27/31/32 match stock. For a fresh, default KVM passthrough guest with the recorded i9-12900KS and no root or upstream port, the source predicts **`0x100020000`** (bits 17 and 32). HVM detection skips the host-bridge block that sets bit 0. `upstreamAddressValid=1` is correct. `UNSUPPORTED_CHIPSET`, upstream LTR, the upstream ASPM flags and `bGpuBehindBridge` stay clear. The CPU also misses stock’s bit-36 atomics allowlist. This is a static prediction. | [Rust mask:273](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:273) · [stock bit order:738](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset.c:738) · [HVM gate:4848](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gpu.c:4848) · [chipset gate:281](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:281) · [passthrough:998](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:998) · [missing port:1223](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1223) · [bridge test:1352](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1352) · [guest CPU:177](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:177) | Gate bit 0 on stock’s chipset initialization path. Check the prediction against the stock `0x48` capture before claiming parity. |
| High | **A continuation can attach to the wrong RPC.** The patch filters the three requested function IDs and prints TX sequence and GPU, but captures before submission. The parser discards both tags and appends every `0x47` to the preceding retained payload. An in-memory fixture accepted a continuation from another GPU across a sequence gap. The `INIT_DONE` result print itself is correctly placed. | [TX patch:52](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:52) · [stock submission:589](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:589) · [oracle_diff.py:130](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:130) · [INIT_DONE patch:34](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:34) | Correlate by GPU and boot attempt, record submission status, and require contiguous queue sequences through the declared payload size. Reject conflicting duplicates and flag capture truncation. |
| High | **Exit 2 does not reliably identify incomplete evidence.** With the reversed-header bug isolated, matching payloads returned **0** without a stage, `INIT_DONE`, or unload record. A truncated registry raised uncaught `Incomplete`. Oversized system-info and trailing registry bytes also pass the length checks. | [outcome handling:176](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:176) · [system-info length:189](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:189) · [registry length:154](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:154) · [uncaught decode:212](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:212) | Require a terminal stage and stage-appropriate evidence, including `INIT_DONE` for `open_ok`. Enforce exact reassembled lengths and route all decode failures to exit 2. |
| Medium | **Ordered DWORD registry comparison is fixed. One fixed policy value is still skipped.** Rust sends `bPreserveVideoMemoryAllocations=false`, but `OURS` labels it host-derived. A fixture with stock value 1 produced zero differences. | [Rust boot path:2415](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2415) · [OURS:75](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:75) · [ordered comparison:215](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:215) | Set this `OURS` entry to `0` for the reviewed boot path. |

**Oracle run NOT READY to propose to the operator.**
tokens used
95,807
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| Blocker | **The guest loses the GPU minor.** Stock prints `Device Minor: \t 0`. The guest’s `sed` strips only spaces. I reproduced the retained tab and space with BusyBox. They split the node path and prevent the intended first open of `/dev/nvidia0`. | [stock nv-procfs.c:158](/home/darask/src/open-gpu-kernel-modules-595.99.02/kernel-open/nvidia/nv-procfs.c:158) · [guest init:60](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_oracle_initramfs.sh:60) · [open:68](/mnt/6tb/nvdriver/tools/blackwell/build_gb202_oracle_initramfs.sh:68) | Extract the numeric field with `awk`, validate it, quote the node path, and check `mknod` before opening. Report config-read and node-creation failures separately. Emit the unload result on every path after successful `insmod`. |
| Blocker | **The comparator rejects valid stock headers.** Stock places `length` at RPC `+8` and `function` at `+12`. The parser reverses them. A valid 1,024-byte system-info fixture returned exit **2**, reading function `0x3d0` and length `0x48`. | [stock g_rpc-message-header.h:45](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_rpc-message-header.h:45) · [oracle_diff.py:108](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:108) | Check for the full `0x50`-byte combined header, then unpack `length, fn_hdr` and verify both against the announcement. |
| High | **Bit 0 is extra for this guest.** The corrected indices 17/27/31/32 match stock. For a fresh, default KVM passthrough guest with the recorded i9-12900KS and no root or upstream port, the source predicts **`0x100020000`** (bits 17 and 32). HVM detection skips the host-bridge block that sets bit 0. `upstreamAddressValid=1` is correct. `UNSUPPORTED_CHIPSET`, upstream LTR, the upstream ASPM flags and `bGpuBehindBridge` stay clear. The CPU also misses stock’s bit-36 atomics allowlist. This is a static prediction. | [Rust mask:273](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:273) · [stock bit order:738](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset.c:738) · [HVM gate:4848](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gpu.c:4848) · [chipset gate:281](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:281) · [passthrough:998](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:998) · [missing port:1223](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1223) · [bridge test:1352](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1352) · [guest CPU:177](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-serial.log:177) | Gate bit 0 on stock’s chipset initialization path. Check the prediction against the stock `0x48` capture before claiming parity. |
| High | **A continuation can attach to the wrong RPC.** The patch filters the three requested function IDs and prints TX sequence and GPU, but captures before submission. The parser discards both tags and appends every `0x47` to the preceding retained payload. An in-memory fixture accepted a continuation from another GPU across a sequence gap. The `INIT_DONE` result print itself is correctly placed. | [TX patch:52](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:52) · [stock submission:589](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c:589) · [oracle_diff.py:130](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:130) · [INIT_DONE patch:34](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:34) | Correlate by GPU and boot attempt, record submission status, and require contiguous queue sequences through the declared payload size. Reject conflicting duplicates and flag capture truncation. |
| High | **Exit 2 does not reliably identify incomplete evidence.** With the reversed-header bug isolated, matching payloads returned **0** without a stage, `INIT_DONE`, or unload record. A truncated registry raised uncaught `Incomplete`. Oversized system-info and trailing registry bytes also pass the length checks. | [outcome handling:176](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:176) · [system-info length:189](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:189) · [registry length:154](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:154) · [uncaught decode:212](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:212) | Require a terminal stage and stage-appropriate evidence, including `INIT_DONE` for `open_ok`. Enforce exact reassembled lengths and route all decode failures to exit 2. |
| Medium | **Ordered DWORD registry comparison is fixed. One fixed policy value is still skipped.** Rust sends `bPreserveVideoMemoryAllocations=false`, but `OURS` labels it host-derived. A fixture with stock value 1 produced zero differences. | [Rust boot path:2415](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2415) · [OURS:75](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:75) · [ordered comparison:215](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:215) | Set this `OURS` entry to `0` for the reviewed boot path. |

**Oracle run NOT READY to propose to the operator.**
